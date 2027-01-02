//! Draws each screen on its own thread.

use std::ffi::{c_char, c_void};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use cartigan_gl::Renderer;
use cartigan_ui::Screen;
use cartigan_ui::app::View;
use cartigan_ui::geometry::Rect;
use cartigan_ui::pace::{Meter, Pace};
use jni::JNIEnv;
use jni::objects::JClass;
use jni::sys::{jboolean, jdouble, jfloat, jint, jstring};

use super::{CORE, Core, DRAWN, Side, guard, java, lock, screen};

#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetProcAddress(name: *const c_char) -> *const c_void;
}

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(priority: i32, tag: *const c_char, text: *const c_char) -> i32;
}

/// Writes down a problem with the graphics driver. Nothing about the player ever goes here.
pub(super) fn log(problem: &str) {
    const ERROR: i32 = 6;
    let Ok(text) = std::ffi::CString::new(problem.replace('\0', " ")) else { return };
    // SAFETY: both texts end in a zero and live until the call returns.
    unsafe { __android_log_write(ERROR, c"Cartigan".as_ptr(), text.as_ptr()) };
}

/// A new context is current. Everything from an older one is gone.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_surfaceCreated(
    mut env: JNIEnv,
    _: JClass,
    index: jint,
    view: jint,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let Some(core) = CORE.get() else { return std::ptr::null_mut() };
        let mut problem = None;
        for half in halves(index) {
            let mut side = lock(&core.sides[*half as usize]);
            if view < side.view {
                continue;
            }
            side.view = view;
            side.painter.reset_textures();
            // SAFETY: GLSurfaceView makes its context current on this thread before calling, and
            // all later drawing for this view happens on the same thread.
            let renderer = unsafe {
                let context = glow::Context::from_loader_function_cstr(|name| {
                    eglGetProcAddress(name.as_ptr())
                });
                Renderer::new(context, side.painter.art_rows())
            };
            match renderer {
                Ok(renderer) => side.renderer = Some(renderer),
                Err(text) => {
                    side.renderer = None;
                    problem = Some(text);
                }
            }
        }
        problem.map_or(std::ptr::null_mut(), |text| java(&mut env, &text))
    })
}

/// The view that has both halves of Cartigan, on a device with one screen.
const BOTH: jint = 2;

/// What a view shows.
fn halves(index: jint) -> &'static [Screen] {
    match index {
        BOTH => &[Screen::Upper, Screen::Lower],
        0 => &[Screen::Upper],
        _ => &[Screen::Lower],
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_surfaceChanged(
    _: JNIEnv,
    _: JClass,
    index: jint,
    view: jint,
    width: jint,
    height: jint,
    hertz: jfloat,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            for half in halves(index) {
                let mut side = lock(&core.sides[*half as usize]);
                if side.view != view {
                    return;
                }
                side.pace = Pace::new(hertz.into());
            }
            let size = (width as f32, height as f32);
            let mut app = lock(&core.app);
            if index == BOTH {
                app.stand_alone(Some(size));
            } else {
                app.stand_alone(None);
                app.resize(screen(index), size.0, size.1);
            }
        }
    })
}

/// Draws a frame. Returns the seconds until the next one is needed, or -1 for none.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_draw(
    _: JNIEnv,
    _: JClass,
    index: jint,
    view: jint,
    now: jdouble,
) -> jdouble {
    guard(-1.0, || {
        let Some(core) = CORE.get() else { return -1.0 };
        if index == BOTH {
            return draw_both(core, view, now);
        }
        let screen = screen(index);
        let mut side = lock(&core.sides[screen as usize]);
        if side.view != view {
            return -1.0;
        }
        let Side { painter, pace, waited, meters, renderer: Some(renderer), .. } = &mut *side
        else {
            return -1.0;
        };
        // The shared state is free again before the slower work on the graphics driver.
        let (next, playing, measured, start, interval) = {
            let time = pace.frame(now, *waited);
            let mut app = lock(&core.app);
            // Not before, or the other screen's work would count here.
            let start = Instant::now();
            app.rates[screen as usize] = pace.rate();
            app.costs[screen as usize] = meters.each_ref().map(Meter::cost);
            app.read_picture_stats(screen, pace);
            app.totals[screen as usize] = pace.total();
            app.hertz[screen as usize] = pace.hertz();
            if app.chip.is_empty() {
                app.chip = renderer.chip();
            }
            app.tick(now);
            app.draw(screen, painter, time);
            let next = app.next_frame(screen, now);
            let interval = app.companion_interval(screen);
            (next, app.view() == View::Playing, app.prefs.show_rate, start, interval)
        };
        let costs = renderer.costs(measured);
        let mut pictures = Duration::ZERO;
        let drawn = renderer.draw_timed(painter, 0, 0, measured.then_some(&mut pictures));
        renderer.end_cost();
        if let Err(problem) = drawn {
            log(&problem);
            return -1.0;
        }
        measure(meters, now, measured.then_some((start, costs)));
        pace.submitted_pictures(pictures);
        DRAWN.store(true, Ordering::Relaxed);
        if let Some(problem) = renderer.take_problem() {
            log(&problem);
        }
        if playing {
            renderer.rest();
        }
        if painter.take_spoiled() {
            *waited = false;
            return 0.0;
        }
        let next = if painter.drifts() { Some(now) } else { next };
        let next = next.map_or(-1.0, |time| (time - now).max(0.0));
        *waited = next != 0.0;
        // Enough frames follow for what is sent again.
        let next = if renderer.unsettled() && !(0.0..0.03).contains(&next) { 0.03 } else { next };
        match interval {
            Some(interval) if next >= 0.0 => {
                *waited = true;
                next.max(interval)
            }
            _ => next,
        }
    })
}

/// Notes what a frame that began at `start` cost the processor, and what the graphics chip told
/// about earlier ones. Without anything to note, it forgets.
fn measure(meters: &mut [Meter; 2], now: f64, costs: Option<(Instant, Vec<f32>)>) {
    let Some((start, chip)) = costs else {
        *meters = Default::default();
        return;
    };
    meters[0].add(now, start.elapsed().as_secs_f32());
    chip.into_iter().for_each(|seconds| meters[1].add(now, seconds));
}

/// Draws both halves into one window.
fn draw_both(core: &Core, view: jint, now: f64) -> f64 {
    let (mut upper, mut lower) = (lock(&core.sides[0]), lock(&core.sides[1]));
    if upper.view != view || lower.view != view {
        return -1.0;
    }
    // The shared state is free again before the slower work on the graphics driver.
    let (places, window, next, playing, measured, start) = {
        let mut app = lock(&core.app);
        let start = Instant::now();
        let waited = upper.waited;
        let time = upper.pace.frame(now, waited);
        app.rates = [upper.pace.rate(); 2];
        app.costs = [upper.meters.each_ref().map(Meter::cost); 2];
        app.read_picture_stats(Screen::Upper, &mut upper.pace);
        app.totals = [upper.pace.total(); 2];
        app.hertz = [upper.pace.hertz(); 2];
        app.tick(now);
        let (Some(halves), Some(window)) = (app.halves(now), app.window()) else { return -1.0 };
        let seen = |half: Rect| {
            half.w > 0.0
                && half.h > 0.0
                && half.x < window.0
                && half.x + half.w > 0.0
                && half.y < window.1
                && half.y + half.h > 0.0
        };
        for (side, (screen, half)) in [&mut upper, &mut lower]
            .into_iter()
            .zip([Screen::Upper, Screen::Lower].iter().zip(halves))
        {
            if seen(half) {
                app.draw(*screen, &mut side.painter, time);
            }
        }
        let places = halves.map(|half| seen(half).then_some(half));
        (
            places,
            window,
            app.next_alone(now),
            app.view() == View::Playing,
            app.prefs.show_rate,
            start,
        )
    };
    let (mut spoiled, mut unsettled, mut drifts) = (false, false, false);
    let mut pictures = Duration::ZERO;
    // Both halves are one frame for the chip, so one of them measures for both.
    let costs = upper.renderer.as_mut().map_or(Vec::new(), |renderer| renderer.costs(measured));
    for (side, half) in [&mut upper, &mut lower].into_iter().zip(places) {
        let Side { painter, renderer: Some(renderer), .. } = &mut **side else { return -1.0 };
        if let Some(half) = half {
            // OpenGL counts from the lower left corner.
            let below = window.1 - half.y - half.h;
            let timing = measured.then_some(&mut pictures);
            if let Err(problem) = renderer.draw_timed(painter, half.x as i32, below as i32, timing)
            {
                log(&problem);
                return -1.0;
            }
        }
        if let Some(problem) = renderer.take_problem() {
            log(&problem);
        }
        if playing {
            renderer.rest();
        }
        spoiled |= painter.take_spoiled();
        drifts |= half.is_some() && painter.drifts();
        // A half that doesn't show sends nothing, so it must not keep the other one awake.
        unsettled |= half.is_some() && renderer.unsettled();
    }
    if let Some(renderer) = &mut upper.renderer {
        renderer.end_cost();
    }
    measure(&mut upper.meters, now, measured.then_some((start, costs)));
    upper.pace.submitted_pictures(pictures);
    if spoiled {
        upper.waited = false;
        return 0.0;
    }
    DRAWN.store(true, Ordering::Relaxed);
    let next = if drifts { Some(now) } else { next };
    let next = next.map_or(-1.0, |time| (time - now).max(0.0));
    upper.waited = next != 0.0;
    if unsettled && !(0.0..0.03).contains(&next) { 0.03 } else { next }
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_drawn(_: JNIEnv, _: JClass) -> jboolean {
    DRAWN.load(Ordering::Relaxed).into()
}

/// Tells whether the shared state changed since `seen`, so the other screen can follow.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_revision(_: JNIEnv, _: JClass) -> jni::sys::jlong {
    guard(0, || {
        CORE.get().map_or(0, |core| {
            core.revision.load(std::sync::atomic::Ordering::Relaxed) as jni::sys::jlong
        })
    })
}

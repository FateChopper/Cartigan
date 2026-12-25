//! Draws each screen on its own thread.

use std::ffi::{c_char, c_void};

use cartigan_gl::Renderer;
use cartigan_ui::app::View;
use cartigan_ui::pace::Pace;
use jni::JNIEnv;
use jni::objects::JClass;
use jni::sys::{jdouble, jfloat, jint, jstring};

use super::{CORE, Side, guard, java, lock, screen};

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
        let mut side = lock(&core.sides[screen(index) as usize]);
        if view < side.view {
            return std::ptr::null_mut();
        }
        side.view = view;
        side.painter.reset_textures();
        // SAFETY: GLSurfaceView makes its context current on this thread before calling, and all
        // later drawing for this screen happens on the same thread.
        let renderer = unsafe {
            Renderer::new(glow::Context::from_loader_function_cstr(|name| {
                eglGetProcAddress(name.as_ptr())
            }))
        };
        match renderer {
            Ok(renderer) => {
                side.renderer = Some(renderer);
                std::ptr::null_mut()
            }
            Err(problem) => {
                side.renderer = None;
                java(&mut env, &problem)
            }
        }
    })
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
            let mut side = lock(&core.sides[screen(index) as usize]);
            if side.view != view {
                return;
            }
            side.pace = Pace::new(hertz.into());
            drop(side);
            lock(&core.app).resize(screen(index), width as f32, height as f32);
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
        let screen = screen(index);
        let mut side = lock(&core.sides[screen as usize]);
        if side.view != view {
            return -1.0;
        }
        let Side { painter, pace, renderer: Some(renderer), .. } = &mut *side else { return -1.0 };
        // The shared state is free again before the slower work on the graphics driver.
        let (next, playing) = {
            let time = pace.frame(now);
            let mut app = lock(&core.app);
            app.rates[screen as usize] = pace.rate();
            app.tick(now);
            app.draw(screen, painter, time);
            let next = app.next_frame(screen, now);
            (next, app.view() == View::Playing)
        };
        if let Err(problem) = renderer.draw(painter, 0, 0) {
            log(&problem);
            return -1.0;
        }
        if let Some(problem) = renderer.take_problem() {
            log(&problem);
        }
        if playing {
            renderer.rest();
        }
        if painter.take_spoiled() {
            return 0.0;
        }
        let next = next.map_or(-1.0, |time| (time - now).max(0.0));
        // Enough frames follow for what is sent again.
        if renderer.unsettled() && !(0.0..0.03).contains(&next) { 0.03 } else { next }
    })
}

/// Tells whether the shared state changed since `seen`, so the other screen can follow.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_revision(_: JNIEnv, _: JClass) -> jni::sys::jlong {
    guard(0, || CORE.get().map_or(0, |core| lock(&core.app).revision() as jni::sys::jlong))
}

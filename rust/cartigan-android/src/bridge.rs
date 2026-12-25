use std::collections::HashMap;
use std::ffi::{c_char, c_void};
use std::io::{self, Read};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

use cartigan_core::scan::{Document, ScanError, scan};
use cartigan_core::systems;
use cartigan_gl::{BEST, Renderer};
use cartigan_ui::app::{Access, Any, LibraryState, Status, System, View};
use cartigan_ui::art::{Image, Request, Source, printed};
use cartigan_ui::audio::numbered;
use cartigan_ui::finds::{Answer, Reading};
use cartigan_ui::mixer::Levels;
use cartigan_ui::music::Player;
use cartigan_ui::notices::Notice;
use cartigan_ui::pace::Pace;
use cartigan_ui::text::Fonts;
use cartigan_ui::widgets::Offer;
use cartigan_ui::{App, AppEntry, Button, Effect, Painter, Screen, Touch};
use jni::objects::{
    GlobalRef, JByteArray, JClass, JFloatArray, JObject, JObjectArray, JString, JValue,
};
use jni::sys::{jboolean, jdouble, jfloat, jfloatArray, jint, jlong, jstring};
use jni::{JNIEnv, JavaVM};
use serde_json::json;

use crate::files::Files;
use crate::tree::{Provider, Tree, Trees, file_path};
use crate::trial::Trial;

/// One per screen, used only on that screen's drawing thread.
struct Side {
    painter: Painter,
    pace: Pace,
    renderer: Option<Renderer>,
}

struct Core {
    app: Mutex<App>,
    sides: [Mutex<Side>; 2],
    fonts: Fonts,
    files: Files,
    /// Requests handed to Java, by key, for when the picture can't be decoded.
    loading: Mutex<HashMap<u64, Request>>,
    /// Makes the music, a block at a time, on the thread that plays it.
    player: Mutex<Player>,
    /// Goes up with every scan, so an older scan stops.
    scan: AtomicU64,
    /// Whether the graphics driver survives the light.
    trial: Mutex<Trial>,
}

/// The number of this version, from `build.sh`.
const VERSION: &str = match option_env!("VERSION_CODE") {
    Some(code) => code,
    None => "0",
};

static CORE: OnceLock<Core> = OnceLock::new();

/// Opens a lock even if a thread panicked while it held it.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Runs the body of a function that Java calls. A panic must not cross into Java, because that would
/// close the Home screen.
fn guard<T>(otherwise: T, body: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(body)).unwrap_or(otherwise)
}

fn text(env: &mut JNIEnv, value: &JString) -> String {
    env.get_string(value).map(Into::into).unwrap_or_default()
}

fn java(env: &mut JNIEnv, value: &str) -> jstring {
    env.new_string(value).map_or(std::ptr::null_mut(), |value| value.into_raw())
}

fn screen(index: jint) -> Screen {
    if index == 0 { Screen::Upper } else { Screen::Lower }
}

/// Fonts for scripts that the bundled font doesn't cover, most useful first.
fn system_font(index: usize) -> Option<Vec<u8>> {
    const FONTS: [&str; 5] = [
        "NotoSansCJK-Regular.ttc",
        "NotoSansSymbols-Regular-Subsetted.ttf",
        "NotoSansThai-Regular.ttf",
        "NotoNaskhArabic-Regular.ttf",
        "Roboto-Regular.ttf",
    ];
    FONTS.iter().filter_map(|name| std::fs::read(format!("/system/fonts/{name}")).ok()).nth(index)
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_start(
    mut env: JNIEnv,
    _: JClass,
    root: JString,
    secrets: JString,
    boot: jint,
    day: jlong,
    minute: jint,
    now: jdouble,
) {
    guard((), || {
        let root = text(&mut env, &root);
        let secrets = text(&mut env, &secrets);
        CORE.get_or_init(|| {
            let fonts = Fonts::new(Some(Box::new(system_font)));
            let files = Files::new(&root, &secrets);
            // Before anything else reads or writes them.
            let kept = files.keep_before(VERSION, day);
            let mut app = App::new(files.prefs(), fonts.clone());
            app.kept = kept;
            app.returned = kept.is_some() && files.undo().is_some();
            // Before the games, because the time of an interrupted one is written down with them.
            app.status.day = day;
            app.status.minute = u32::try_from(minute).unwrap_or(0);
            app.booted(boot.into());
            app.account = files.account();
            app.grid_key = files.grid_key();
            app.set_steam(files.steam());
            app.set_finds(files.finds(), |file| files.has_art(file));
            app.art_root = files.art_root();
            files.sweep_art(|file| app.uses_art(file));
            if let Some(games) = files.games() {
                app.settled();
                app.set_games(games, now);
                app.welcome(now);
            } else {
                app.gather(now);
            }
            let side = || {
                Mutex::new(Side {
                    painter: Painter::new(fonts.clone()),
                    pace: Pace::new(120.0),
                    renderer: None,
                })
            };
            let trial = Mutex::new(Trial::new(files.light().as_deref(), VERSION));
            Core {
                trial,
                app: Mutex::new(app),
                sides: [side(), side()],
                fonts: fonts.clone(),
                files,
                loading: Mutex::default(),
                player: Mutex::default(),
                scan: AtomicU64::new(0),
            }
        });
    })
}

// Drawing ---------------------------------------------------------------------------------------

#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetProcAddress(name: *const c_char) -> *const c_void;
}

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(priority: i32, tag: *const c_char, text: *const c_char) -> i32;
}

/// Writes down a problem with the graphics driver. Nothing about the player ever goes here.
fn log(problem: &str) {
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
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let Some(core) = CORE.get() else { return std::ptr::null_mut() };
        let mut side = lock(&core.sides[screen(index) as usize]);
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
    width: jint,
    height: jint,
    hertz: jfloat,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.sides[screen(index) as usize]).pace = Pace::new(hertz.into());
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
    now: jdouble,
) -> jdouble {
    guard(-1.0, || {
        let Some(core) = CORE.get() else { return -1.0 };
        let screen = screen(index);
        let mut side = lock(&core.sides[screen as usize]);
        let Side { painter, pace, renderer: Some(renderer) } = &mut *side else { return -1.0 };
        // The shared state is free again before the slower work on the graphics driver.
        let (next, playing) = {
            let time = pace.frame(now);
            let mut app = lock(&core.app);
            app.rates[screen as usize] = pace.rate();
            app.tick(now);
            app.draw(screen, painter, time);
            let next = app.next_frame(screen, now);
            app.drawn(screen, now, next.is_some_and(|time| time <= now));
            (next, app.view() == View::Playing)
        };
        let trial = lock(&core.trial).most();
        if let Some(most) = trial {
            renderer.limit(most);
            if painter.best && most < BEST {
                lock(&core.app).best_failed(now);
            }
        }
        if let Some(level) = renderer.untried(painter.best)
            && let Some(note) = lock(&core.trial).begin(level, VERSION)
        {
            // Without it a crash only comes back, like it would have before.
            let _ = core.files.save_light(Some(&note));
        }
        if renderer.draw(painter, 0, 0).is_err() {
            return -1.0;
        }
        if lock(&core.trial).done() {
            let _ = core.files.save_light(None);
        }
        if let Some((best, problem)) = renderer.take_problem() {
            log(&problem);
            if best {
                lock(&core.app).best_failed(now);
            }
        }
        if playing {
            renderer.rest();
        }
        if painter.take_spoiled() {
            return 0.0;
        }
        next.map_or(-1.0, |time| (time - now).max(0.0))
    })
}

/// Tells whether the shared state changed since `seen`, so the other screen can follow.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_revision(_: JNIEnv, _: JClass) -> jni::sys::jlong {
    guard(0, || CORE.get().map_or(0, |core| lock(&core.app).revision() as jni::sys::jlong))
}

/// Pixels that are drawn for each one on the screen, across and down.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_fineness(_: JNIEnv, _: JClass) -> jint {
    guard(1, || CORE.get().map_or(1, |core| lock(&core.app).prefs.quality.fineness().cast_signed()))
}

// Input -----------------------------------------------------------------------------------------

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_button(
    _: JNIEnv,
    _: JClass,
    button: jint,
    down: jboolean,
    now: jdouble,
) {
    guard((), || {
        use Button::*;
        // The order of the constants in Native.java.
        const BUTTONS: [Button; 15] =
            [Up, Down, Left, Right, A, B, X, Y, L1, R1, L2, R2, Start, Select, R3];
        let (Some(core), Some(button)) = (CORE.get(), BUTTONS.get(button as usize)) else { return };
        let mut app = lock(&core.app);
        if down != 0 { app.button(*button, now) } else { app.button_up(*button, now) }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_touch(
    _: JNIEnv,
    _: JClass,
    index: jint,
    phase: jint,
    x: jfloat,
    y: jfloat,
    now: jdouble,
) {
    guard((), || {
        let touch = match phase {
            0 => Touch::Down,
            1 => Touch::Move,
            2 => Touch::Up,
            _ => Touch::Cancel,
        };
        if let Some(core) = CORE.get() {
            lock(&core.app).touch(screen(index), touch, x, y, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_stick(
    _: JNIEnv,
    _: JClass,
    x: jfloat,
    y: jfloat,
    seconds: jfloat,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).stick(x, y, seconds, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_type(_: JNIEnv, _: JClass, c: jint, now: jdouble) {
    guard((), || {
        if let (Some(core), Some(c)) = (CORE.get(), char::from_u32(c as u32)) {
            lock(&core.app).type_char(c, now);
        }
    })
}

// Life cycle ------------------------------------------------------------------------------------

/// Cartigan is in front again. `pressed` is true when the Home button did it, and `rebuilt` when
/// Android made a new window.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_front(
    _: JNIEnv,
    _: JClass,
    pressed: jboolean,
    rebuilt: jboolean,
    now: jdouble,
) {
    guard((), || {
        let Some(core) = CORE.get() else { return };
        let mut app = lock(&core.app);
        if rebuilt != 0 {
            app.rebuilt(now);
        } else if pressed != 0 {
            app.home(now);
        } else {
            app.returned(now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_sleep(
    _: JNIEnv,
    _: JClass,
    asleep: jboolean,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).sleep(asleep != 0, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_wanted(
    _: JNIEnv,
    _: JClass,
    launch: jint,
) -> jboolean {
    guard(0, || CORE.get().is_some_and(|core| lock(&core.app).wanted(launch as u32)).into())
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_started(_: JNIEnv, _: JClass, launch: jint) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).started(launch as u32);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_letGo(_: JNIEnv, _: JClass) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).let_go();
        }
    })
}

/// Another app is in front on this screen.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_behind(_: JNIEnv, _: JClass) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).behind();
        }
    })
}

/// `problem` is null when the game can start.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_checked(
    mut env: JNIEnv,
    _: JClass,
    launch: jint,
    problem: JString,
    now: jdouble,
) {
    guard((), || {
        let problem = (!problem.is_null()).then(|| text(&mut env, &problem));
        if let Some(core) = CORE.get() {
            lock(&core.app).checked(launch as u32, problem.as_deref(), now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_launchFailed(
    mut env: JNIEnv,
    _: JClass,
    launch: jint,
    reason: JString,
    now: jdouble,
) {
    guard((), || {
        let reason = text(&mut env, &reason);
        if let Some(core) = CORE.get() {
            lock(&core.app).launch_failed(launch as u32, &reason, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_say(
    mut env: JNIEnv,
    _: JClass,
    message: JString,
    now: jdouble,
) {
    guard((), || {
        let message = text(&mut env, &message);
        if let Some(core) = CORE.get() {
            lock(&core.app).say(message, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_status(
    mut env: JNIEnv,
    _: JClass,
    clock: JString,
    date: JString,
    battery: jint,
    charging: jboolean,
    day: jlong,
    minute: jint,
) {
    guard((), || {
        let status = Status {
            clock: text(&mut env, &clock),
            date: text(&mut env, &date),
            battery: u8::try_from(battery).ok(),
            charging: charging != 0,
            day,
            minute: u32::try_from(minute).unwrap_or(0),
        };
        let Some(core) = CORE.get() else { return };
        lock(&core.app).set_status(status);
    })
}

/// What Android says about the battery, the screens and the storage.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_device(
    mut env: JNIEnv,
    _: JClass,
    facts: JString,
    now: jdouble,
) {
    guard((), || {
        let facts = text(&mut env, &facts);
        if let (Some(core), Ok(device)) = (CORE.get(), serde_json::from_str(&facts)) {
            lock(&core.app).set_device(device, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_refused(_: JNIEnv, _: JClass, now: jdouble) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).refused(now);
        }
    })
}

/// Whether Android did what the equalizer asked for.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_toned(
    _: JNIEnv,
    _: JClass,
    worked: jboolean,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).toned(worked != 0, now);
        }
    })
}

/// `rows` holds package, label, and the number of the category in turn.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_setApps(
    mut env: JNIEnv,
    _: JClass,
    rows: JObjectArray,
    now: jdouble,
) {
    guard((), || {
        let rows = strings(&mut env, &rows).unwrap_or_default();
        let apps = rows.chunks_exact(4).map(|row| AppEntry {
            package: row[0].clone(),
            label: row[1].clone(),
            media: matches!(row[2].as_str(), "1" | "2"),
            category: row[2].parse().unwrap_or(-1),
            built_in: row[3] == "1",
        });
        if let Some(core) = CORE.get() {
            lock(&core.app).set_apps(apps.collect(), now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_manualOpened(
    _: JNIEnv,
    _: JClass,
    pages: jint,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).manual_opened(pages.max(0) as usize, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_swapped(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || CORE.get().is_some_and(|core| lock(&core.app).prefs.swap_screens).into())
}

/// Takes the work that is waiting, as a JSON list, or null if there is none.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_effects(mut env: JNIEnv, _: JClass) -> jstring {
    guard(std::ptr::null_mut(), || {
        let Some(core) = CORE.get() else { return std::ptr::null_mut() };
        let (effects, clicks) = {
            let mut app = lock(&core.app);
            (app.take_effects(), app.prefs.clicks)
        };
        if effects.is_empty() {
            return std::ptr::null_mut();
        }
        let list: Vec<_> = effects
        .into_iter()
        .map(|effect| match effect {
            Effect::Sound(sound, loudness) => {
                let index = sound.index(clicks);
                json!({"do": "sound", "index": index, "loudness": loudness})
            }
            Effect::Haptic(strength) => json!({"do": "haptic", "strength": strength}),
            Effect::Launch { launch, uri, system, player, core, both_screens, resume } => json!({
                "do": "launch", "launch": launch, "uri": uri, "system": system, "player": player,
                "both": both_screens, "resume": resume, "core": systems::core_file(&system, core.as_deref().unwrap_or("")),
            }),
            Effect::Check { launch, uri, system, player } => json!({
                "do": "check", "launch": launch, "uri": uri, "system": system, "player": player,
            }),
            Effect::ComeForward => json!({"do": "forward"}),
            Effect::OpenApp(package) => json!({"do": "app", "package": package}),
            Effect::OpenBeside(package) => json!({"do": "beside", "package": package}),
            Effect::OpenAny(any) => {
                let kind = match any {
                    Any::Browser => "browser",
                    Any::Achievements => "achievements",
                    Any::AutoEq => "autoeq",
                    Any::SteamKey => "steam",
                    Any::DeviceSettings => "settings",
                    Any::BatterySaver => "saver",
                };
                json!({"do": "any", "kind": kind})
            }
            Effect::SavePrefs => json!({"do": "save"}),
            Effect::PickRomFolder => json!({"do": "pick", "kind": "roms"}),
            Effect::PickEsDeFolder => json!({"do": "pick", "kind": "esde"}),
            Effect::AddRomFolder => json!({"do": "pick", "kind": "more"}),
            Effect::Backup => json!({"do": "backup"}),
            Effect::Restore => json!({"do": "restore"}),
            Effect::GoBack { undo } => json!({"do": "go_back", "undo": undo}),
            Effect::Rescan => json!({"do": "scan"}),
            Effect::ChooseHomeApp => json!({"do": "home"}),
            Effect::Level { stream, level } => {
                json!({"do": "level", "stream": stream, "level": level})
            }
            Effect::Allow(access) => {
                let what = match access {
                    Access::Notices => "notices",
                    Access::Ayn => "ayn",
                    Access::Keys => "keys",
                    Access::Change => "change",
                };
                json!({"do": "allow", "what": what})
            }
            Effect::Device => json!({"do": "device"}),
            Effect::SameLight(on) => json!({"do": "same_light", "on": on}),
            Effect::Light(level) => json!({"do": "light", "level": level}),
            Effect::Timeout(seconds) => json!({"do": "timeout", "seconds": seconds}),
            Effect::Tone(shape) => {
                let (edges, gains) = shape.iter().flat_map(|shape| &shape.bands).copied().unzip::<f32, f32, Vec<_>, Vec<_>>();
                let gain = shape.map_or(0.0, |shape| shape.gain);
                json!({"do": "tone", "edges": edges, "gains": gains, "gain": gain})
            }
            Effect::Widgets(place) => json!({"do": "widgets", "place": place}),
            Effect::WidgetOffers => json!({"do": "widget_offers"}),
            Effect::AddWidget(key) => json!({"do": "add_widget", "key": key}),
            Effect::RemoveWidget(at) => json!({"do": "remove_widget", "at": at}),
            Effect::PickFit => json!({"do": "fit"}),
            Effect::Report => json!({"do": "report"}),
            Effect::System(system) => {
                let what = match system {
                    System::Wifi => "wifi",
                    System::Bluetooth => "bluetooth",
                    System::Screenshot => "screenshot",
                    System::Recents => "recents",
                    System::Sleep => "sleep",
                };
                json!({"do": "system", "what": what})
            }
            Effect::AppInfo(package) => json!({"do": "about", "package": package}),
            Effect::Uninstall(package) => json!({"do": "uninstall", "package": package}),
            Effect::Notice { key, open } => json!({"do": "notice", "key": key, "open": open}),
            Effect::Music { tune, seek, polite } => {
                let quiet = tune.is_none();
                lock(&core.player).set(tune, seek);
                json!({"do": "music", "on": !quiet, "polite": polite})
            }
            Effect::SaveAccount => json!({"do": "account"}),
            Effect::SaveSteam => json!({"do": "steam"}),
            Effect::Ask { round, part, url } => {
                json!({"do": "ask", "round": round, "part": part, "url": url.0})
            }
            Effect::Fetch { id, url, key, reading, file } => json!({
                "do": "fetch", "id": id, "url": url, "key": key.map_or(String::new(), |key| key.0),
                "reading": reading.number(), "file": file.unwrap_or_default(),
            }),
            Effect::SaveFinds => json!({"do": "finds"}),
            Effect::SaveGridKey => json!({"do": "gridkey"}),
            Effect::DropArt(files) => {
                core.files.drop_art(&files);
                json!({"do": ""})
            }
            Effect::Paste => json!({"do": "paste"}),
            Effect::OpenManual(uri) => json!({"do": "manual", "uri": uri}),
        })
        .collect();
        java(&mut env, &json!(list).to_string())
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_save(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let json = lock(&core.app).prefs.to_json();
        core.files.save_prefs(&json).is_ok().into()
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_backup(mut env: JNIEnv, _: JClass) -> jstring {
    guard(std::ptr::null_mut(), || {
        let Some(core) = CORE.get() else { return std::ptr::null_mut() };
        let backup = lock(&core.app).backup();
        java(&mut env, &backup)
    })
}

/// Brings back a backup and keeps what it replaces in a file beside the preferences.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_restore(
    mut env: JNIEnv,
    _: JClass,
    backup: JString,
    now: jdouble,
) {
    guard((), || {
        let backup = text(&mut env, &backup);
        let Some(core) = CORE.get() else { return };
        let before = lock(&core.app).prefs.to_json();
        if App::read_backup(&backup).is_some() && core.files.keep_replaced(&before).is_err() {
            lock(&core.app).say("Storage is full, so nothing changed.", now);
            return;
        }
        lock(&core.app).restore(&backup, now);
    })
}

/// Brings back the choices from before the last update, or undoes that.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_goBack(
    _: JNIEnv,
    _: JClass,
    undo: jboolean,
    now: jdouble,
) {
    guard((), || {
        let Some(core) = CORE.get() else { return };
        let undo = undo != 0;
        let mut app = lock(&core.app);
        let Some(prefs) = (if undo { core.files.undo() } else { core.files.kept() }) else {
            app.say("That copy can't be read, so nothing changed.", now);
            return;
        };
        let before = app.prefs.to_json();
        let kept =
            if undo { core.files.keep_replaced(&before) } else { core.files.keep_undo(&before) };
        if kept.is_err() {
            app.say("Storage is full, so nothing changed.", now);
            return;
        }
        app.go_back(prefs, undo, now);
        // The copy goes only once what it holds is safe.
        if undo && core.files.save_prefs(&app.prefs.to_json()).is_ok() {
            core.files.drop_undo();
        }
    })
}

/// The names of the chosen folders, for Settings.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_folders(
    mut env: JNIEnv,
    _: JClass,
    roms: JObjectArray,
    es_de: JObjectArray,
) {
    guard((), || {
        let names = [&roms, &es_de].map(|rows| strings(&mut env, rows).unwrap_or_default());
        if let Some(core) = CORE.get() {
            let mut app = lock(&core.app);
            app.folders = names;
            app.touch_state();
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_sound(
    env: JNIEnv,
    _: JClass,
    index: jint,
) -> jfloatArray {
    guard(std::ptr::null_mut(), || {
        let samples = usize::try_from(index).map(numbered).unwrap_or_default();
        let Ok(array) = env.new_float_array(samples.len() as i32) else {
            return std::ptr::null_mut();
        };
        let _ = env.set_float_array_region(&array, 0, &samples);
        array.into_raw()
    })
}

/// Fills `out` with music for both ears. Returns whether anything still sounds.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_music(
    env: JNIEnv,
    _: JClass,
    out: JFloatArray,
) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let length = env.get_array_length(&out).unwrap_or(0).clamp(0, 1 << 16) as usize;
        let mut samples = vec![0.0f32; length];
        let sounds = lock(&core.player).fill(&mut samples);
        (sounds && env.set_float_array_region(&out, 0, &samples).is_ok()).into()
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_musicLost(_: JNIEnv, _: JClass, now: jdouble) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).music_lost(now);
        }
    })
}

/// Keeps the Steam account and library in a file of their own, or removes that file.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_saveSteam(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let kept = lock(&core.app).steam_kept().cloned();
        core.files.save_steam(kept.as_ref()).is_ok().into()
    })
}

/// Keeps the RetroAchievements account in a file of its own, or removes that file.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_saveAccount(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let account = lock(&core.app).account.clone();
        core.files.save_account(account.as_ref()).is_ok().into()
    })
}

/// What RetroAchievements said. `status` is 0 without a connection.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_answered(
    mut env: JNIEnv,
    _: JClass,
    round: jint,
    part: jint,
    status: jint,
    body: JString,
    now: jdouble,
) {
    guard((), || {
        let body = text(&mut env, &body);
        let Some(core) = CORE.get() else { return };
        let status = u16::try_from(status).unwrap_or(0);
        lock(&core.app).answered(round as u32, part.max(0) as usize, status, &body, now);
    })
}

/// An answer for the search for covers and facts.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_fetched(
    mut env: JNIEnv,
    _: JClass,
    id: jint,
    reading: jint,
    status: jint,
    body: JString,
    now: jdouble,
) {
    guard((), || {
        let body = text(&mut env, &body);
        let reading = Reading::numbered(usize::try_from(reading).unwrap_or(0));
        // A long list takes a while, and the screens go on meanwhile.
        let status = u16::try_from(status).unwrap_or(0);
        // The search has to hear back in any case, or it would wait forever.
        let answer = guard(Answer::Failed(500), || reading.read(status, &body));
        let Some(core) = CORE.get() else { return };
        lock(&core.app).fetched(id as u32, answer, now);
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_saveFinds(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let finds = lock(&core.app).finds.clone();
        core.files.save_finds(&finds).is_ok().into()
    })
}

/// Keeps the key for SteamGridDB in a file of its own, or removes that file.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_saveGridKey(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let key = lock(&core.app).grid_key.clone();
        core.files.save_grid_key(key.as_ref()).is_ok().into()
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_levels(
    mut env: JNIEnv,
    _: JClass,
    levels: JByteArray,
    min: JByteArray,
    max: JByteArray,
    output: JString,
    now: jdouble,
) {
    guard((), || {
        let read = |array: &JByteArray| -> [u8; 3] {
            let bytes = env.convert_byte_array(array).unwrap_or_default();
            std::array::from_fn(|at| bytes.get(at).copied().unwrap_or(0))
        };
        let (levels, min, max) = (read(&levels), read(&min), read(&max));
        let levels = Levels { now: levels, min, max, output: text(&mut env, &output) };
        if let Some(core) = CORE.get() {
            lock(&core.app).set_levels(levels, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_rocker(
    _: JNIEnv,
    _: JClass,
    step: jint,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            let mut app = lock(&core.app);
            // 2 when the button came up again.
            if step == 2 { app.release_volume() } else { app.rocker(step, now) }
        }
    })
}

/// The AYN button, or with `state` 1 or 0 whether it belongs to Cartigan.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_ayn(
    _: JNIEnv,
    _: JClass,
    state: jint,
    now: jdouble,
) {
    guard((), || {
        let Some(core) = CORE.get() else { return };
        let mut app = lock(&core.app);
        match state {
            0 | 1 => app.set_ayn(state == 1, now),
            3 => app.beside_over(now),
            _ => app.ayn(now),
        }
    })
}

/// The names of the widgets on their page.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_widgets(
    mut env: JNIEnv,
    _: JClass,
    names: JObjectArray,
    now: jdouble,
) {
    guard((), || {
        let names = strings(&mut env, &names).unwrap_or_default();
        if let Some(core) = CORE.get() {
            lock(&core.app).set_widgets(names, now);
        }
    })
}

/// The views below the widgets went away.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_widgetsGone(_: JNIEnv, _: JClass) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).forget_widgets();
        }
    })
}

/// Key, name, app and package of each widget that can be added.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_widgetOffers(
    mut env: JNIEnv,
    _: JClass,
    rows: JObjectArray,
    now: jdouble,
) {
    guard((), || {
        let rows = strings(&mut env, &rows).unwrap_or_default();
        let offers = rows.chunks_exact(4).map(|row| Offer {
            key: row[0].clone(),
            label: row[1].clone(),
            app: row[2].clone(),
            package: row[3].clone(),
        });
        if let Some(core) = CORE.get() {
            lock(&core.app).set_widget_offers(offers.collect(), now);
        }
    })
}

/// The file with a correction for headphones that the player picked.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_fit(
    mut env: JNIEnv,
    _: JClass,
    file: JString,
    body: JString,
    now: jdouble,
) {
    guard((), || {
        let (file, body) = (text(&mut env, &file), text(&mut env, &body));
        if let Some(core) = CORE.get() {
            lock(&core.app).set_fit(&file, &body, now);
        }
    })
}

/// Notifications of other apps. They are only ever held in memory.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_notices(
    mut env: JNIEnv,
    _: JClass,
    allowed: jboolean,
    list: JString,
    now: jdouble,
) {
    guard((), || {
        let list = text(&mut env, &list);
        let Some(core) = CORE.get() else { return };
        if list.is_empty() {
            // Android let Cartigan look, but isn't ready.
            return lock(&core.app).await_notices(allowed != 0, now);
        }
        let rows: Vec<serde_json::Value> = serde_json::from_str(&list).unwrap_or_default();
        let all = rows
            .iter()
            .map(|row| {
                let word = |name: &str| row[name].as_str().unwrap_or_default().to_owned();
                Notice {
                    key: word("key"),
                    package: word("package"),
                    app: word("app"),
                    title: word("title"),
                    text: word("text"),
                    when: word("when"),
                    silent: row["silent"].as_bool().unwrap_or(false),
                    once: row["once"].as_bool().unwrap_or(false),
                }
            })
            .collect();
        lock(&core.app).set_notices(allowed != 0, all, now);
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_paste(
    mut env: JNIEnv,
    _: JClass,
    clip: JString,
    now: jdouble,
) {
    guard((), || {
        let clip = text(&mut env, &clip);
        if let Some(core) = CORE.get() {
            lock(&core.app).paste(&clip, now);
        }
    })
}

/// The path of a document in Android's own storage, or null.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_path(
    mut env: JNIEnv,
    _: JClass,
    document: JString,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let document = text(&mut env, &document);
        file_path(&document).map_or(std::ptr::null_mut(), |path| java(&mut env, &path))
    })
}

// Pictures --------------------------------------------------------------------------------------

/// The next picture that Java must decode, as JSON, or null when nothing is waiting. Printed
/// labels never leave Rust.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_nextPicture(
    mut env: JNIEnv,
    _: JClass,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let Some(core) = CORE.get() else { return std::ptr::null_mut() };
        loop {
            let Some(request) = lock(&core.app).art.next_request() else {
                return std::ptr::null_mut();
            };
            let (kind, uri, page) = match &request.source {
                Source::Label { .. } | Source::Back { .. } => {
                    print(core, &request);
                    continue;
                }
                Source::Uri(uri) => ("image", uri.clone(), 0),
                Source::App(package) => ("app", package.clone(), 0),
                Source::Page(uri, page) => ("page", uri.clone(), *page),
            };
            let (width, height) = request.max;
            let row = json!({
                "key": request.id.to_string(), "kind": kind, "uri": uri, "page": page, "width": width, "height": height,
            });
            lock(&core.loading).insert(request.id, request);
            return java(&mut env, &row.to_string());
        }
    })
}

fn print(core: &Core, request: &Request) {
    let source = request.fallback.as_ref().unwrap_or(&request.source);
    let image = printed(&core.fonts, source, request.max);
    store(core, request, image);
}

fn store(core: &Core, request: &Request, image: Option<Image>) {
    let mut app = lock(&core.app);
    app.art.put(request, image);
    app.touch_state();
}

/// Stores a decoded picture. A missing or wrong one is replaced by the printed label.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_putPicture(
    mut env: JNIEnv,
    _: JClass,
    key: JString,
    width: jint,
    height: jint,
    pixels: JByteArray,
) {
    guard((), || {
        let Some(core) = CORE.get() else { return };
        let key = text(&mut env, &key);
        let Ok(id) = key.parse() else { return };
        let Some(request) = lock(&core.loading).remove(&id) else { return };
        let fits = (1..=request.max.0 as i32).contains(&width)
            && (1..=request.max.1 as i32).contains(&height);
        let pixels =
            if pixels.is_null() || !fits { None } else { env.convert_byte_array(&pixels).ok() };
        match pixels.and_then(|pixels| Image::new(width as u32, height as u32, pixels)) {
            // A scan that shows nothing is worth less than a printed label.
            Some(image) if request.fallback.is_none() || !image.is_blank() => {
                store(core, &request, Some(image));
            }
            _ => print(core, &request),
        }
    })
}

// Library ---------------------------------------------------------------------------------------

fn strings(env: &mut JNIEnv, array: &JObjectArray) -> jni::errors::Result<Vec<String>> {
    let count = env.get_array_length(array)?;
    let mut out = Vec::with_capacity(count as usize);
    for index in 0..count {
        // Freed one by one, because a large folder would overflow the table of references.
        let value = env.get_object_array_element(array, index)?;
        let value = env.auto_local(JString::from(value));
        out.push(env.get_string(&value)?.into());
    }
    Ok(out)
}

fn failed(env: &JNIEnv, problem: impl std::fmt::Display) -> io::Error {
    // A pending Java exception would break every later call.
    let _ = env.exception_clear();
    io::Error::other(problem.to_string())
}

struct JavaFolders {
    vm: JavaVM,
    folders: GlobalRef,
}

impl Provider for JavaFolders {
    fn list(&self, tree: &str, folder: &str) -> io::Result<Vec<Document>> {
        let mut env = self.vm.get_env().map_err(io::Error::other)?;
        let rows = env.with_local_frame(16, |env| {
            let (tree, folder) = (env.new_string(tree)?, env.new_string(folder)?);
            let arguments = [JValue::Object(&tree), JValue::Object(&folder)];
            let signature = "(Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;";
            let rows = env.call_method(&self.folders, "list", signature, &arguments)?.l()?;
            if rows.is_null() {
                return Err(jni::errors::Error::NullPtr("listing"));
            }
            strings(env, &JObjectArray::from(rows))
        });
        let rows = rows.map_err(|problem| failed(&env, problem))?;
        let documents = rows.chunks_exact(3);
        Ok(documents
            .map(|row| Document {
                id: row[0].clone(),
                name: row[1].clone(),
                is_folder: row[2] == "d",
            })
            .collect())
    }

    fn open(&self, uri: &str) -> io::Result<Box<dyn Read>> {
        let mut env = self.vm.get_env().map_err(io::Error::other)?;
        let stream = env.with_local_frame(8, |env| -> jni::errors::Result<GlobalRef> {
            let uri = env.new_string(uri)?;
            let signature = "(Ljava/lang/String;)Ljava/io/InputStream;";
            let stream =
                env.call_method(&self.folders, "open", signature, &[JValue::Object(&uri)])?.l()?;
            if stream.is_null() {
                return Err(jni::errors::Error::NullPtr("stream"));
            }
            env.new_global_ref(stream)
        });
        let stream = stream.map_err(|problem| failed(&env, problem))?;
        let vm = env.get_java_vm().map_err(io::Error::other)?;
        Ok(Box::new(JavaStream { vm, stream }))
    }
}

struct JavaStream {
    vm: JavaVM,
    stream: GlobalRef,
}

impl Read for JavaStream {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let mut env = self.vm.get_env().map_err(io::Error::other)?;
        let want = out.len().min(64 * 1024);
        let bytes = env.with_local_frame(4, |env| {
            let block = env.new_byte_array(want as i32)?;
            let count =
                env.call_method(&self.stream, "read", "([B)I", &[JValue::Object(&block)])?.i()?;
            let mut bytes = vec![0i8; count.clamp(0, want as i32) as usize];
            env.get_byte_array_region(&block, 0, &mut bytes)?;
            jni::errors::Result::Ok(bytes)
        });
        let bytes = bytes.map_err(|problem| failed(&env, problem))?;
        for (to, from) in out.iter_mut().zip(&bytes) {
            *to = *from as u8;
        }
        Ok(bytes.len())
    }
}

impl Drop for JavaStream {
    fn drop(&mut self) {
        if let Ok(mut env) = self.vm.get_env() {
            if env.call_method(&self.stream, "close", "()V", &[]).is_err() {
                let _ = env.exception_clear();
            }
        }
    }
}

/// Reads the picked folders. Runs on its own thread. `trees` holds link, document id and name in
/// turn. The old library stays if anything goes wrong. Returns whether it was replaced, or that a newer
/// scan took over.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_scan(
    mut env: JNIEnv,
    _: JClass,
    folders: JObject,
    trees: JObjectArray,
    now: jdouble,
    date: jni::sys::jlong,
) -> jint {
    const KEPT: jint = 0;
    const REPLACED: jint = 1;
    const CANCELLED: jint = 2;
    guard(KEPT, || {
        let Some(core) = CORE.get() else { return KEPT };
        let run = core.scan.fetch_add(1, Ordering::SeqCst) + 1;
        let rows = strings(&mut env, &trees).unwrap_or_default();
        let trees: Vec<Tree> = rows
            .chunks_exact(3)
            .map(|row| Tree { uri: row[0].clone(), id: row[1].clone(), name: row[2].clone() })
            .collect();
        // Folders that had games until now.
        let mut filled = vec![false; trees.len()];
        let added: HashMap<String, i64> = {
            let mut app = lock(&core.app);
            app.library = LibraryState::Scanning;
            app.touch_state();
            for (tree, filled) in trees.iter().zip(&mut filled) {
                *filled = app.scanned().iter().any(|game| tree.holds(game.document()));
            }
            app.scanned().iter().map(|game| (game.id.clone(), game.added_at)).collect()
        };
        let (Ok(vm), Ok(folders)) = (env.get_java_vm(), env.new_global_ref(folders)) else {
            return KEPT;
        };
        let provider = JavaFolders { vm, folders };
        let cancelled = || core.scan.load(Ordering::SeqCst) != run;
        let library = Trees::new(&provider, trees.clone());
        let result = scan(&library, &core.files.user_systems(), &added, date, &cancelled);
        if matches!(result, Err(ScanError::Cancelled)) {
            return CANCELLED;
        }
        // A card that isn't ready can list as empty, so an empty result never replaces a library.
        // The same goes for one of several folders.
        let emptied = result.as_ref().ok().and_then(|games| {
            let mut had = trees.iter().zip(&filled).filter(|(_, filled)| **filled);
            had.find(|(tree, _)| !games.iter().any(|game| tree.holds(game.document())))
        });
        let empty = emptied.is_some()
            || matches!(&result, Ok(games) if games.is_empty()) && !added.is_empty();
        // Slow work comes first, because both screens wait for the lock.
        let saved =
            !empty && result.as_ref().is_ok_and(|games| core.files.save_games(games).is_ok());
        let unreadable = match &result {
            Err(ScanError::Io(_)) => trees.iter().find(|t| provider.list(&t.uri, &t.id).is_err()),
            _ => None,
        };
        let mut app = lock(&core.app);
        app.library = LibraryState::Ready;
        let answer = if result.is_ok() && !empty { REPLACED } else { KEPT };
        match result {
            Ok(_) if empty => app.say(
                format!(
                    "No games in the {} folder, so your collection stays as it was. Check the card.",
                    emptied.map_or("chosen", |(tree, _)| &tree.name)
                ),
                now,
            ),
            Ok(games) => {
                let message = match games.len() {
                    0 => {
                        "No games found. Pick the folder that holds your system folders.".to_owned()
                    }
                    1 => "Found 1 game".to_owned(),
                    count => format!("Found {count} games"),
                };
                app.set_games(games, now);
                let message = if saved { message } else { format!("{message}, but storage is full") };
                let message = if app.search_first(now) {
                    format!("{message}. Looking for their covers now.")
                } else {
                    message
                };
                app.welcome(now);
                app.say(&message, now);
            }
            Err(ScanError::TooLarge) => {
                app.say("That library is too large. Pick a smaller folder.", now)
            }
            Err(_) => {
                let folder = unreadable.map_or("whole", |tree| &tree.name);
                app.say(
                    format!(
                        "Couldn't read the {folder} folder, so nothing changed. Check the card, or \
                     choose the folder again in Settings."
                    ),
                    now,
                )
            }
        }
        answer
    })
}

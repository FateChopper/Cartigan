mod discord;
mod draw;
mod effects;
mod follow;
mod input;
mod library;
mod life;
mod pictures;
mod sound;
mod store;

use std::collections::HashMap;
use std::ffi::c_void;
use std::os::fd::AsRawFd;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Mutex, MutexGuard, OnceLock};

use cartigan_core::book::Book;
use cartigan_gl::Renderer;
use cartigan_ui::art::Request;
use cartigan_ui::music::Player;
use cartigan_ui::pace::{Meter, Pace};
use cartigan_ui::paint::ART_ROWS;
use cartigan_ui::text::Fonts;
use cartigan_ui::{App, Painter, Screen};
use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{jdouble, jint, jlong, jstring};

use crate::files::Files;

/// One per screen, used only on that screen's drawing thread.
struct Side {
    painter: Painter,
    pace: Pace,
    /// Whether the next frame isn't due right after the last one.
    waited: bool,
    /// What a frame costs the processor and the graphics chip.
    meters: [Meter; 2],
    renderer: Option<Renderer>,
    /// The latest view for this screen. An older one that still draws has another context.
    view: jint,
}

struct Core {
    app: Mutex<App>,
    /// The revision of the app, read every frame without its lock.
    revision: std::sync::Arc<AtomicU64>,
    sides: [Mutex<Side>; 2],
    fonts: Fonts,
    files: Files,
    /// Requests handed to Java, by key, for when the picture can't be decoded.
    loading: Mutex<HashMap<u64, Request>>,
    /// The book of LaunchBox that is read now, by the number of its question.
    book: Mutex<Option<(u32, Box<Book>)>>,
    /// Makes the music, a block at a time, on the thread that plays it.
    player: Mutex<Player>,
    /// Goes up with every scan, so an older scan stops.
    scan: AtomicU64,
}

/// The number of this version, from `build.sh`.
const VERSION: &str = match option_env!("VERSION_CODE") {
    Some(code) => code,
    None => "0",
};
static CORE: OnceLock<Core> = OnceLock::new();
/// Whether any screen ever got a picture.
static DRAWN: AtomicBool = AtomicBool::new(false);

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

pub(super) fn java(env: &mut JNIEnv, value: &str) -> jstring {
    env.new_string(value).map_or(std::ptr::null_mut(), |value| value.into_raw())
}

fn screen(index: jint) -> Screen {
    if index == 0 { Screen::Upper } else { Screen::Lower }
}

unsafe extern "C" {
    fn mmap(
        at: *mut c_void,
        size: usize,
        access: i32,
        kind: i32,
        file: i32,
        from: i64,
    ) -> *mut c_void;
}

/// Shows a file of the system as if it were in memory. Only the parts that are read take any, and
/// Android can take those back. The fonts for Japanese and Chinese alone are over 15 MB.
fn map(path: &str) -> Option<&'static [u8]> {
    const READ: i32 = 1;
    const PRIVATE: i32 = 2;
    let file = std::fs::File::open(path).ok()?;
    let size = usize::try_from(file.metadata().ok()?.len()).ok().filter(|size| *size > 0)?;
    // SAFETY: the file is open and that long. Nothing changes or shortens a file of the system
    // while Android runs, and nothing ever takes this place in memory back.
    unsafe {
        let start = mmap(std::ptr::null_mut(), size, READ, PRIVATE, file.as_raw_fd(), 0);
        // -1 stands for a failure.
        (start as isize != -1).then(|| std::slice::from_raw_parts(start.cast::<u8>(), size))
    }
}

/// Fonts for scripts that the bundled font doesn't cover, most useful first.
fn system_font(index: usize) -> Option<&'static [u8]> {
    const FONTS: [&str; 5] = [
        "NotoSansCJK-Regular.ttc",
        "NotoSansSymbols-Regular-Subsetted.ttf",
        "NotoSansThai-Regular.ttf",
        "NotoNaskhArabic-Regular.ttf",
        "Roboto-Regular.ttf",
    ];
    FONTS.iter().filter_map(|name| map(&format!("/system/fonts/{name}"))).nth(index)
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
            // Only the place in the code, because a message could hold something private.
            let report = std::path::Path::new(&secrets).join("problem.txt");
            std::panic::set_hook(Box::new(move |problem| {
                if let Some(place) = problem.location() {
                    let place = format!("{}:{}", place.file(), place.line());
                    draw::log(&format!("Problem at {place}"));
                    let _ = std::fs::write(&report, place);
                }
                cartigan_ui::error::note_panic();
            }));
            let fonts = Fonts::new(Some(Box::new(system_font)));
            let files = Files::new(&root, &secrets);
            // Before anything else reads or writes them.
            let kept = files.keep_before(VERSION, day);
            let prefs = files.prefs();
            files.keep_over(&prefs);
            let mut app = App::new(prefs, fonts.clone());
            app.kept = kept;
            app.returned = files.undo().is_some();
            // Before the games, because the time of an interrupted one is written down with them.
            app.status.day = day;
            app.status.minute = u32::try_from(minute).unwrap_or(0);
            app.booted(boot.into());
            app.account = files.account();
            app.grid_key = files.grid_key();
            app.igdb = files.igdb();
            files.forget_steam();
            let there = files.all_art();
            app.set_finds(files.finds(), |file| there.contains(file));
            app.art_root = files.art_root();
            // Going back to an older copy of the choices brings back its wallpaper too.
            let older: Vec<_> = [files.kept(), files.undo()].into_iter().flatten().collect();
            let mut used = app.used_art();
            used.extend(older.iter().flat_map(|prefs| prefs.wallpaper_files()).map(String::as_str));
            files.sweep_art(|file| used.contains(file));
            drop(used);
            if let Some(games) = files.games() {
                app.settled();
                app.set_games(games, now);
                app.welcome(now);
            }
            let side = |rows| {
                Mutex::new(Side {
                    painter: Painter::with_rows(fonts.clone(), rows).build_ahead(),
                    pace: Pace::new(120.0),
                    waited: false,
                    meters: Default::default(),
                    renderer: None,
                    view: 0,
                })
            };
            Core {
                revision: app.shared_revision(),
                app: Mutex::new(app),
                sides: ART_ROWS.map(side),
                fonts: fonts.clone(),
                files,
                loading: Mutex::default(),
                book: Mutex::default(),
                player: Mutex::default(),
                scan: AtomicU64::new(0),
            }
        });
    })
}

/// QA only: shows the error card for the reason the trigger names.
#[cfg(feature = "qa")]
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_QaTriggers_fail(
    mut env: JNIEnv,
    _: JClass,
    reason: JString,
    now: jdouble,
) {
    guard((), || {
        let reason = text(&mut env, &reason);
        if let Some(core) = CORE.get() {
            lock(&core.app).qa_fail(&reason, now);
        }
    })
}

/// QA only: panics through the real panic hook.
#[cfg(feature = "qa")]
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_QaTriggers_panic(_: JNIEnv, _: JClass) {
    guard((), || cartigan_ui::App::qa_panic());
}

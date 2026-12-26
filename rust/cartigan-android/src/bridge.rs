mod discord;
mod draw;
mod effects;
mod input;
mod library;
mod life;
mod pictures;
mod sound;
mod store;

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Mutex, MutexGuard, OnceLock};

use cartigan_core::book::Book;
use cartigan_gl::Renderer;
use cartigan_ui::art::Request;
use cartigan_ui::music::Player;
use cartigan_ui::pace::Pace;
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
    renderer: Option<Renderer>,
    /// The latest view for this screen. An older one that still draws has another context.
    view: jint,
}

struct Core {
    app: Mutex<App>,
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
            // Only the place in the code, because a message could hold something private.
            let report = std::path::Path::new(&secrets).join("problem.txt");
            std::panic::set_hook(Box::new(move |problem| {
                if let Some(place) = problem.location() {
                    let place = format!("{}:{}", place.file(), place.line());
                    draw::log(&format!("Problem at {place}"));
                    let _ = std::fs::write(&report, place);
                }
            }));
            let fonts = Fonts::new(Some(Box::new(system_font)));
            let files = Files::new(&root, &secrets);
            // Before anything else reads or writes them.
            let kept = files.keep_before(VERSION, day);
            let mut app = App::new(files.prefs(), fonts.clone());
            app.kept = kept;
            app.returned = files.undo().is_some();
            // Before the games, because the time of an interrupted one is written down with them.
            app.status.day = day;
            app.status.minute = u32::try_from(minute).unwrap_or(0);
            app.booted(boot.into());
            app.account = files.account();
            app.grid_key = files.grid_key();
            app.igdb = files.igdb();
            app.set_steam(files.steam());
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
            } else {
                app.gather(now);
            }
            let side = || {
                Mutex::new(Side {
                    painter: Painter::new(fonts.clone()),
                    pace: Pace::new(120.0),
                    renderer: None,
                    view: 0,
                })
            };
            Core {
                app: Mutex::new(app),
                sides: [side(), side()],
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

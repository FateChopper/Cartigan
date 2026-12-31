//! Files that keep the player's choices, and answers from servers.

use cartigan_core::saves::{Mode, sync_tree};
use cartigan_core::words;
use cartigan_ui::App;
use cartigan_ui::app::Screen;
use cartigan_ui::finds::{Answer, Reading};
use jni::JNIEnv;
use jni::objects::{JByteArray, JClass, JObjectArray, JString};
use jni::sys::{jboolean, jdouble, jint, jstring};

use super::library::strings;
use super::{CORE, guard, java, lock, text};

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_save(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let prefs = lock(&core.app).prefs.clone();
        core.files.keep_over(&prefs);
        core.files.save_prefs(&prefs.to_json()).is_ok().into()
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

/// The look as text, without its pictures.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_look(mut env: JNIEnv, _: JClass) -> jstring {
    guard(std::ptr::null_mut(), || {
        let Some(core) = CORE.get() else { return std::ptr::null_mut() };
        let look = lock(&core.app).look_file();
        java(&mut env, &look)
    })
}

/// The unfinished word at the end of a text and what it could be, one in each line. For the
/// keyboard, which also runs while nothing else of Cartigan does. Nothing of it is kept.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_words(
    mut env: JNIEnv,
    _: JClass,
    before: JString,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let before = text(&mut env, &before);
        let part = words::fragment(&before);
        let lines: Vec<String> =
            std::iter::once(part.to_owned()).chain(words::suggest(part)).collect();
        java(&mut env, &lines.join("\n"))
    })
}

/// Takes on a look. An empty name stands for no picture.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_openLook(
    mut env: JNIEnv,
    _: JClass,
    look: JString,
    upper: JString,
    lower: JString,
    now: jdouble,
) {
    guard((), || {
        let look = text(&mut env, &look);
        let papers = [text(&mut env, &upper), text(&mut env, &lower)];
        if let Some(core) = CORE.get() {
            let papers = papers.map(|file| (!file.is_empty()).then_some(file));
            lock(&core.app).open_look(&look, papers, now);
        }
    })
}

/// A picture that the player picked for the wallpaper of one screen. 0 is the upper one.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_paper(
    mut env: JNIEnv,
    _: JClass,
    screen: jint,
    file: JString,
    now: jdouble,
) {
    guard((), || {
        let file = text(&mut env, &file);
        let screen = if screen == 0 { Screen::Upper } else { Screen::Lower };
        if let Some(core) = CORE.get() {
            lock(&core.app).set_paper(screen, &file, now);
        }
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
        // Both screens go on while the files are read and written.
        let Some(prefs) = (if undo { core.files.undo() } else { core.files.kept() }) else {
            lock(&core.app).say("That copy can't be read, so nothing changed.", now);
            return;
        };
        let before = lock(&core.app).prefs.to_json();
        let kept =
            if undo { core.files.keep_replaced(&before) } else { core.files.keep_undo(&before) };
        if kept.is_err() {
            lock(&core.app).say("Storage is full, so nothing changed.", now);
            return;
        }
        let after = {
            let mut app = lock(&core.app);
            app.go_back(prefs, undo, now);
            app.prefs.to_json()
        };
        // The copy goes only once what it holds is safe.
        if undo && core.files.save_prefs(&after).is_ok() {
            core.files.drop_undo();
        }
    })
}

/// Whether carrying saves is on.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_saveSync(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || CORE.get().is_some_and(|core| lock(&core.app).prefs.save_sync).into())
}

/// Whether a game is in the console, playing or paused.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_inConsole(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || CORE.get().is_some_and(|core| lock(&core.app).in_console()).into())
}

/// File name of the ROM in the console, or an empty string.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_consolePath(
    mut env: JNIEnv,
    _: JClass,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let path = CORE.get().map(|core| lock(&core.app).console_path()).unwrap_or_default();
        java(&mut env, &path)
    })
}

/// System of the ROM in the console, or an empty string.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_consoleSystem(
    mut env: JNIEnv,
    _: JClass,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let system = CORE.get().map(|core| lock(&core.app).console_system()).unwrap_or_default();
        java(&mut env, &system)
    })
}

/// Names of the emulator saves folder and the sync folder.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_saveFolders(
    mut env: JNIEnv,
    _: JClass,
    saves: JString,
    sync: JString,
) {
    guard((), || {
        let saves = text(&mut env, &saves);
        let sync = text(&mut env, &sync);
        if let Some(core) = CORE.get() {
            lock(&core.app).set_save_folders(saves, sync);
        }
    })
}

/// Sync cache copies of the two folders. Java copies SAF trees in and out around this.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_syncCache(
    mut env: JNIEnv,
    _: JClass,
    local: JString,
    remote: JString,
    system: JString,
    path: JString,
    pull: jboolean,
    push: jboolean,
    now: jdouble,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let local = text(&mut env, &local);
        let remote = text(&mut env, &remote);
        let system = text(&mut env, &system);
        let path = text(&mut env, &path);
        let Some(core) = CORE.get() else { return std::ptr::null_mut() };
        let mode = match (pull != 0, push != 0) {
            (true, true) => Mode::Both,
            (true, false) => Mode::Pull,
            (false, true) => Mode::Push,
            (false, false) => return java(&mut env, ""),
        };
        let game = (!path.is_empty()).then_some((system.as_str(), path.as_str()));
        let library = lock(&core.app).save_library();
        let library: Vec<_> = library.iter().map(|(s, p)| (s.as_str(), p.as_str())).collect();
        let mut last = core.files.last_sync();
        let report = sync_tree(
            std::path::Path::new(&local),
            std::path::Path::new(&remote),
            &library,
            game,
            &mut last,
            now.max(0.0) as u64,
            mode,
            &[],
        );
        let message = match report {
            Ok(report) => {
                *lock(&core.pending_sync) = Some(last);
                let skipped = sync_skipped(&report.skipped);
                let report = report.applied;
                let conflicts = report.iter().filter(|item| item.message.is_some()).count();
                let moved = report
                    .iter()
                    .filter(|item| {
                        matches!(
                            item.decision,
                            cartigan_core::saves::Decision::Pull
                                | cartigan_core::saves::Decision::Push
                        )
                    })
                    .count();
                let said: String = if conflicts > 0 {
                    format!(
                        "Two copies of {conflicts} save{} changed. Cartigan kept both.",
                        if conflicts == 1 { "" } else { "s" }
                    )
                } else if moved == 0 {
                    "Saves are already the same on both sides.".into()
                } else if moved == 1 {
                    "1 save was carried across.".into()
                } else {
                    format!("{moved} saves were carried across.")
                };
                said + &skipped
            }
            Err(_) => {
                *lock(&core.pending_sync) = None;
                "Saves couldn't be carried. Check the two folders.".into()
            }
        };
        java(&mut env, &message)
    })
}

/// What to add about saves that weren't carried, naming the first.
fn sync_skipped(skipped: &[cartigan_core::saves::Skipped]) -> String {
    let Some(first) = skipped.first() else { return String::new() };
    let name = first.path.file_name().map(|name| name.to_string_lossy()).unwrap_or_default();
    match skipped.len() {
        1 => format!(" {name} was left out. {}", first.why),
        more => format!(" {more} saves were left out, such as {name}. {}", first.why),
    }
}

/// Writes the hashes from the last sync, after the folders have the new files.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_commitSync(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let Some(last) = lock(&core.pending_sync).take() else { return 0 };
        core.files.save_last_sync(&last).is_ok().into()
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

/// The cards with a chosen folder, each followed by whether it is in or out.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_cards(
    mut env: JNIEnv,
    _: JClass,
    rows: JObjectArray,
    now: jdouble,
) {
    guard((), || {
        let rows = strings(&mut env, &rows).unwrap_or_default();
        let cards = rows.chunks_exact(2).map(|row| (row[0].clone(), row[1] == "in")).collect();
        if let Some(core) = CORE.get() {
            lock(&core.app).set_cards(cards, now);
        }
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

/// The next piece of the book that a question asked for. Returns whether more is wanted.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_leaf(
    env: JNIEnv,
    _: JClass,
    id: jint,
    piece: JByteArray,
    size: jint,
) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let Ok(piece) = env.convert_byte_array(&piece) else { return 0 };
        let size = usize::try_from(size).unwrap_or(0).min(piece.len());
        let mut book = lock(&core.book);
        let book = book.as_mut().filter(|(own, _)| *own == id as u32);
        book.is_some_and(|(_, book)| book.read(&piece[..size])).into()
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
        let Some(core) = CORE.get() else { return };
        // The search has to hear back in any case, or it would wait forever.
        let answer = guard(Answer::Failed(500), || match reading {
            Reading::Book => {
                let book = lock(&core.book).take_if(|(own, _)| *own == id as u32);
                match book {
                    Some((_, book)) if status == 200 => Answer::Book(book.close()),
                    _ => Answer::Failed(if status == 200 { 500 } else { status }),
                }
            }
            _ => reading.read(status, &body),
        });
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

/// Keeps the keys for SteamGridDB and IGDB in files of their own, or removes those files.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_saveKeys(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || {
        let Some(core) = CORE.get() else { return 0 };
        let (key, igdb) = {
            let app = lock(&core.app);
            (app.grid_key.clone(), app.igdb.clone())
        };
        let kept = [core.files.save_grid_key(key.as_ref()), core.files.save_igdb(igdb.as_ref())];
        kept.iter().all(Result::is_ok).into()
    })
}

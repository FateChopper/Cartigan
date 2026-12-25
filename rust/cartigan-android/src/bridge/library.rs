//! Reads the picked folders through Java.

use std::collections::HashMap;
use std::io::{self, Read};
use std::sync::atomic::Ordering;

use cartigan_core::scan::{Document, ScanError, scan};
use cartigan_ui::app::LibraryState;
use jni::objects::{GlobalRef, JClass, JObject, JObjectArray, JString, JValue};
use jni::sys::{jdouble, jint, jstring};
use jni::{JNIEnv, JavaVM};

use super::{CORE, guard, java, lock, text};
use crate::tree::{Provider, Tree, Trees, file_path};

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

pub(super) fn strings(env: &mut JNIEnv, array: &JObjectArray) -> jni::errors::Result<Vec<String>> {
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

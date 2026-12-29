//! Sounds and music.

use cartigan_core::albums;
use cartigan_ui::App;
use cartigan_ui::app::View;
use cartigan_ui::audio::numbered;
use cartigan_ui::songs::{MusicKey, Shelf};
use jni::JNIEnv;
use jni::objects::{JClass, JFloatArray, JString};
use jni::sys::{jboolean, jdouble, jfloatArray, jint, jstring};
use serde_json::json;

use super::{CORE, guard, java, lock, text};

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_sound(
    env: JNIEnv,
    _: JClass,
    number: jint,
) -> jfloatArray {
    guard(std::ptr::null_mut(), || {
        let samples = usize::try_from(number).map(numbered).unwrap_or_default();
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

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_musicHeld(
    _: JNIEnv,
    _: JClass,
    alone: jboolean,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).music_held(alone != 0, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_musicFree(_: JNIEnv, _: JClass, now: jdouble) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).music_free(now);
        }
    })
}

/// A button on the headphones: 0 plays, 1 pauses, 2 is the next song and 3 the one before.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_musicKey(
    _: JNIEnv,
    _: JClass,
    key: jint,
    now: jdouble,
) {
    guard((), || {
        let key = match key {
            0 => MusicKey::Play,
            1 => MusicKey::Pause,
            2 => MusicKey::Next,
            _ => MusicKey::Previous,
        };
        if let Some(core) = CORE.get() {
            lock(&core.app).music_key(key, now);
        }
    })
}

/// The song for the display of a Bluetooth speaker as JSON, or null while a game has the speakers.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_heard(
    mut env: JNIEnv,
    _: JClass,
    now: jdouble,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let heard = CORE.get().and_then(|core| lock(&core.app).heard(now));
        let Some(heard) = heard else { return std::ptr::null_mut() };
        let row = json!({
            "title": heard.title, "maker": heard.maker, "place": heard.place, "length": heard.length,
            "plays": heard.plays, "own": heard.own,
        });
        java(&mut env, &row.to_string())
    })
}

/// The songs in the player's folder, or null instead of its name if there is none.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_songs(
    mut env: JNIEnv,
    _: JClass,
    folder: JString,
    rows: JString,
    now: jdouble,
) {
    guard((), || {
        let folder = (!folder.is_null()).then(|| text(&mut env, &folder));
        let songs = Shelf::read(&text(&mut env, &rows));
        if let Some(core) = CORE.get() {
            lock(&core.app).set_songs(folder, songs, now);
        }
    })
}

/// Covers that were found since, by the address of the song.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_songCovers(
    mut env: JNIEnv,
    _: JClass,
    covers: JString,
    now: jdouble,
) {
    guard((), || {
        let covers = serde_json::from_str(&text(&mut env, &covers)).unwrap_or_default();
        if let Some(core) = CORE.get() {
            lock(&core.app).set_song_covers(&covers, now);
        }
    })
}

/// Whether a game runs, so that everything else can wait.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_plays(_: JNIEnv, _: JClass) -> jboolean {
    guard(0, || CORE.get().is_some_and(|core| lock(&core.app).view() == View::Playing).into())
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_songsLooked(
    _: JNIEnv,
    _: JClass,
    count: jint,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).songs_looked(usize::try_from(count).ok(), now);
        }
    })
}

/// Tells the app something about the file that plays.
fn about(mut env: JNIEnv, uri: &JString, tell: impl FnOnce(&mut App, &str)) {
    guard((), || {
        let uri = text(&mut env, uri);
        if let Some(core) = CORE.get() {
            tell(&mut lock(&core.app), &uri);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_songAt(
    env: JNIEnv,
    _: JClass,
    uri: JString,
    at: jdouble,
    seconds: jdouble,
    now: jdouble,
) {
    about(env, &uri, |app, uri| app.song_at(uri, at, seconds, now));
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_songWaits(
    env: JNIEnv,
    _: JClass,
    uri: JString,
    at: jdouble,
) {
    about(env, &uri, |app, uri| app.song_waits(uri, at));
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_songEnded(
    env: JNIEnv,
    _: JClass,
    uri: JString,
    now: jdouble,
) {
    about(env, &uri, |app, uri| app.song_ended(uri, now));
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_songFailed(
    env: JNIEnv,
    _: JClass,
    uri: JString,
    now: jdouble,
) {
    about(env, &uri, |app, uri| app.song_failed(uri, now));
}

/// The address that looks for an album, or null if there is too little to go by.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_albumQuestion(
    mut env: JNIEnv,
    _: JClass,
    artist: JString,
    album: JString,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let (artist, album) = (text(&mut env, &artist), text(&mut env, &album));
        albums::question(&artist, &album)
            .map_or(std::ptr::null_mut(), |address| java(&mut env, &address))
    })
}

/// Where the cover of the album can be, one address in each line.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_albumCovers(
    mut env: JNIEnv,
    _: JClass,
    answer: JString,
    artist: JString,
    album: JString,
) -> jstring {
    guard(std::ptr::null_mut(), || {
        let [answer, artist, album] = [answer, artist, album].map(|value| text(&mut env, &value));
        java(&mut env, &albums::covers(&answer, &artist, &album).join("\n"))
    })
}

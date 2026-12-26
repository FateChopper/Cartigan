//! Sounds and music.

use cartigan_ui::audio::numbered;
use jni::JNIEnv;
use jni::objects::{JClass, JFloatArray};
use jni::sys::{jboolean, jdouble, jfloatArray, jint};

use super::{CORE, guard, lock};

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

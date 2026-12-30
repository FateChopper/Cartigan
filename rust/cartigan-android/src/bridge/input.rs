//! Buttons, fingers, sticks and text.

use cartigan_ui::mixer::Levels;
use cartigan_ui::{Button, Touch};
use jni::JNIEnv;
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jboolean, jdouble, jfloat, jint};

use super::{CORE, guard, lock, screen, text};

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
        const BUTTONS: [Button; 16] =
            [Up, Down, Left, Right, A, B, X, Y, L1, R1, L2, R2, Start, Select, R3, L3];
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
            let mut app = lock(&core.app);
            // The view with both halves.
            if index == 2 {
                app.touch_alone(touch, x, y, now);
            } else {
                app.touch(screen(index), touch, x, y, now);
            }
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_stick(
    _: JNIEnv,
    _: JClass,
    x: jfloat,
    y: jfloat,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).stick(x, y, now);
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
            // The numbers of Levels.java.
            match step {
                2 => app.release_volume(),
                3 => app.volume_above(now),
                _ => app.rocker(step, now),
            }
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

//! Pictures that Java decodes.

use cartigan_ui::art::{Image, Request, Source, printed};
use cartigan_ui::gallery::{Reach, Shot};
use jni::JNIEnv;
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jdouble, jint, jstring};
use serde_json::json;

use super::{CORE, Core, guard, java, lock, text};

/// The pictures of the screen that Android knows, as far as the player lets Cartigan see them.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_shots(
    mut env: JNIEnv,
    _: JClass,
    reach: jint,
    rows: JString,
    now: jdouble,
) {
    guard((), || {
        let reach = match reach {
            2 => Reach::Some,
            3 => Reach::All,
            _ => Reach::Nothing,
        };
        let shots: Vec<Shot> = serde_json::from_str(&text(&mut env, &rows)).unwrap_or_default();
        if let Some(core) = CORE.get() {
            lock(&core.app).set_shots(reach, shots, now);
        }
    })
}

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
            let Some(request) = lock(&core.app).next_picture() else {
                return std::ptr::null_mut();
            };
            let (kind, uri, page) = match &request.source {
                Source::Label { .. } | Source::Back { .. } | Source::Sleeve { .. } => {
                    print(core, &request);
                    continue;
                }
                Source::Uri(uri) => ("image", uri.clone(), 0),
                Source::Song { uri, inside } => ("song", uri.clone(), usize::from(*inside)),
                Source::App(package) => ("app", package.clone(), 0),
                Source::Guest(number) => ("guest", number.to_string(), 0),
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

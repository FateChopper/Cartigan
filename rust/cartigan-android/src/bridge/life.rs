//! What Android tells about games, apps, screens and permissions.

use cartigan_ui::AppEntry;
use cartigan_ui::app::Status;
use cartigan_ui::charge::Port;
use cartigan_ui::guest::Guest;
use cartigan_ui::notices::Notice;
use cartigan_ui::widgets::Offer;
use jni::JNIEnv;
use jni::objects::{JClass, JObjectArray, JString};
use jni::sys::{jboolean, jdouble, jfloat, jint, jlong};

use super::library::strings;
use super::{CORE, guard, java, lock, text};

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
extern "system" fn Java_dev_thor_cartigan_Native_started(
    _: JNIEnv,
    _: JClass,
    launch: jint,
    covers: jboolean,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            let mut app = lock(&core.app);
            app.started(launch as u32);
            app.set_covered(covers != 0);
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

/// Android's folder picker opened on the other screen or came back.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_picker(
    _: JNIEnv,
    _: JClass,
    open: jboolean,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).show_picker(open != 0, now);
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
    port: jint,
    now: jdouble,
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
        let port = usize::try_from(port).ok().and_then(|port| Port::ALL.get(port));
        lock(&core.app).set_status(status, port.copied().unwrap_or_default(), now);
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

/// What a report of an issue needs to know, see `Reports.java`.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_issueFacts(
    mut env: JNIEnv,
    _: JClass,
    facts: JString,
    now: jdouble,
) {
    guard((), || {
        let facts = text(&mut env, &facts);
        if let (Some(core), Ok(facts)) = (CORE.get(), serde_json::from_str(&facts)) {
            lock(&core.app).set_issue_facts(facts, now);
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

/// Packages of emulators that should still hold a waiting game, one `package kept` line each.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_waiting(
    mut env: JNIEnv,
    _: JClass,
) -> jni::sys::jstring {
    guard(std::ptr::null_mut(), || {
        let Some(core) = CORE.get() else { return std::ptr::null_mut() };
        let rows = lock(&core.app)
            .waiting_emulators()
            .into_iter()
            .map(|(package, kept)| format!("{package} {kept}"))
            .collect::<Vec<_>>()
            .join("\n");
        java(&mut env, &rows)
    })
}

/// Emulators that Android could see are gone.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_emulatorsGone(
    mut env: JNIEnv,
    _: JClass,
    packages: JObjectArray,
    now: jdouble,
) {
    guard((), || {
        let packages = strings(&mut env, &packages).unwrap_or_default();
        let gone: Vec<(String, i64)> = packages
            .into_iter()
            .map(|row| {
                let mut parts = row.splitn(2, ' ');
                let package = parts.next().unwrap_or_default().to_owned();
                let kept = parts.next().and_then(|kept| kept.parse().ok()).unwrap_or(0);
                (package, kept)
            })
            .collect();
        if let Some(core) = CORE.get() {
            lock(&core.app).emulators_gone(&gone, now);
        }
    })
}

/// What a RetroArch answered about its cores, or null.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_setCores(
    mut env: JNIEnv,
    _: JClass,
    package: JString,
    files: JObjectArray,
) {
    guard((), || {
        let package = text(&mut env, &package);
        let files = (!files.is_null()).then(|| strings(&mut env, &files).ok()).flatten();
        if let Some(core) = CORE.get() {
            lock(&core.app).set_cores(&package, files.as_deref());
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

/// What the player wants on a TV: 0 for automatic, 1 for everything and 2 for the upper screen.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_tv(_: JNIEnv, _: JClass) -> jint {
    guard(0, || CORE.get().map_or(0, |core| lock(&core.app).prefs.tv as jint))
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_docked(
    _: JNIEnv,
    _: JClass,
    docked: jboolean,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).set_docked(docked != 0, now);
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

/// A newer build, or none.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_updateFound(
    mut env: JNIEnv,
    _: JClass,
    version: JString,
    size: jint,
    now: jdouble,
) {
    guard((), || {
        let version = text(&mut env, &version);
        if let Some(core) = CORE.get() {
            lock(&core.app).update_found(&version, size.max(0) as u32, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_updateLoads(
    _: JNIEnv,
    _: JClass,
    part: jint,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).update_loads(part.clamp(0, 100) as u8, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_updateFailed(
    mut env: JNIEnv,
    _: JClass,
    reason: JString,
    now: jdouble,
) {
    guard((), || {
        let reason = text(&mut env, &reason);
        if let Some(core) = CORE.get() {
            lock(&core.app).update_failed(&reason, now);
        }
    })
}

/// Where the website on the upper screen is.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_web(
    mut env: JNIEnv,
    _: JClass,
    url: JString,
    title: JString,
    progress: jint,
    past: jboolean,
    ahead: jboolean,
    now: jdouble,
) {
    guard((), || {
        let (url, title) = (text(&mut env, &url), text(&mut env, &title));
        if let Some(core) = CORE.get() {
            let ways = (past != 0, ahead != 0);
            lock(&core.app).web_state(&url, &title, progress.clamp(0, 100) as u8, ways, now);
        }
    })
}

/// A field of that website wants text.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_webField(
    mut env: JNIEnv,
    _: JClass,
    kind: JString,
    value: JString,
    now: jdouble,
) {
    guard((), || {
        let (kind, value) = (text(&mut env, &kind), text(&mut env, &value));
        if let Some(core) = CORE.get() {
            lock(&core.app).web_field(&kind, &value, now);
        }
    })
}

/// It can't be on both screens.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_webFlat(_: JNIEnv, _: JClass, now: jdouble) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).web_flat(now);
        }
    })
}

/// A finger is on its close-up, or pressed there.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_webTouch(
    _: JNIEnv,
    _: JClass,
    pressed: jboolean,
    now: jdouble,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).web_touch(pressed != 0, now);
        }
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_webEnded(
    mut env: JNIEnv,
    _: JClass,
    reason: JString,
    now: jdouble,
) {
    guard((), || {
        let reason = text(&mut env, &reason);
        if let Some(core) = CORE.get() {
            lock(&core.app).web_ended(&reason, now);
        }
    })
}

/// The views below the widgets went away.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_widgetsGone(_: JNIEnv, _: JClass) {
    guard((), || {
        if let Some(core) = CORE.get() {
            let mut app = lock(&core.app);
            app.forget_widgets();
            app.forget_film();
            app.forget_surf();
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

/// What another app plays, or an empty text. It is only ever held in memory.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_guest(
    mut env: JNIEnv,
    _: JClass,
    row: JString,
    now: jdouble,
) {
    guard((), || {
        let row = text(&mut env, &row);
        let Some(core) = CORE.get() else { return };
        let row: Option<serde_json::Value> = serde_json::from_str(&row).ok();
        let guest = row.map(|row| {
            let word = |name: &str| row[name].as_str().unwrap_or_default().to_owned();
            let number = |name: &str| row[name].as_f64().unwrap_or(0.0);
            let is = |name: &str| row[name].as_bool().unwrap_or(false);
            Guest {
                app: word("app"),
                title: word("title"),
                maker: word("maker"),
                cover: row["cover"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or(0),
                plays: is("plays"),
                back: is("back"),
                next: is("next"),
                place: number("place"),
                length: number("length"),
                speed: number("speed"),
            }
        });
        lock(&core.app).set_guest(guest, now);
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

/// Runtime display density for single-window size-class and split-threshold calculation.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_density(_: JNIEnv, _: JClass, density: jfloat) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).set_density(density);
        }
    })
}

/// Jetpack WindowManager folding feature in surface pixel coordinates.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
extern "system" fn Java_dev_thor_cartigan_Native_hinge(
    _: JNIEnv,
    _: JClass,
    present: jboolean,
    vertical: jboolean,
    half_opened: jboolean,
    separating: jboolean,
    occluding: jboolean,
    x: jint,
    y: jint,
    width: jint,
    height: jint,
) {
    guard((), || {
        let Some(core) = CORE.get() else { return };
        let hinge = (present != 0).then(|| cartigan_ui::fold::Hinge {
            orientation: if vertical != 0 {
                cartigan_ui::fold::FoldOrientation::Vertical
            } else {
                cartigan_ui::fold::FoldOrientation::Horizontal
            },
            state: if half_opened != 0 {
                cartigan_ui::fold::FoldState::HalfOpened
            } else {
                cartigan_ui::fold::FoldState::Flat
            },
            separating: separating != 0,
            occluding: occluding != 0,
            bounds: cartigan_ui::geometry::Rect::new(
                x as f32,
                y as f32,
                width.max(0) as f32,
                height.max(0) as f32,
            ),
        });
        lock(&core.app).set_hinge(hinge);
    })
}

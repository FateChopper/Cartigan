//! Hands the work that Rust wants done to Java.

use cartigan_core::{live, systems};
use cartigan_ui::Effect;
use cartigan_ui::about::Film;
use cartigan_ui::app::{Access, Any, System};
use cartigan_ui::finds::Reading;
use cartigan_ui::guest::Order;
use cartigan_ui::haptics::Beat;
use cartigan_ui::prefs::Seat;
use cartigan_ui::songs::Play;
use cartigan_ui::surf::Web;
use jni::JNIEnv;
use jni::objects::JClass;
use jni::sys::jstring;
use serde_json::json;

use super::{CORE, guard, java, lock};

/// How many seconds RetroArch has to answer after a game starts.
const PROBES: u32 = 20;

/// Takes the work that is waiting, as a JSON list, or null if there is none.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_effects(mut env: JNIEnv, _: JClass) -> jstring {
    guard(std::ptr::null_mut(), || {
        let Some(core) = CORE.get() else { return std::ptr::null_mut() };
        let (effects, mut sounds, book, strength) = {
            let mut app = lock(&core.app);
            let effects = app.take_effects();
            let heard = effects.iter().filter_map(|effect| match effect {
                Effect::Sound(sound, _) => Some(app.number(*sound)),
                _ => None,
            });
            let heard = heard.collect::<Vec<_>>();
            let strength = app.prefs.rumble.index();
            (effects, (heard.into_iter(), app.next_sounds()), app.book.take(), strength)
        };
        let asks = |effect: &Effect| match effect {
            Effect::Fetch { id, reading: Reading::Book, .. } => Some(*id),
            _ => None,
        };
        if let (Some(id), Some(book)) = (effects.iter().find_map(asks), book) {
            *lock(&core.book) = Some((id, book));
        }
        // RetroArch hears these straight from here.
        let effects: Vec<_> = effects
            .into_iter()
            .filter(|effect| match effect {
                Effect::RetroArch(command) => {
                    if live::tell(command, live::PORT).is_err() {
                        lock(&core.app).retroarch_unheard();
                    }
                    false
                }
                Effect::ProbeRetroArch { launch, file } => {
                    // RetroArch may take seconds to start, and nobody waits for it.
                    let (launch, file) = (*launch, file.clone());
                    std::thread::spawn(move || {
                        let heard = live::probe(live::PORT, PROBES, &file);
                        if let Some(core) = CORE.get() {
                            lock(&core.app).retroarch_heard(launch, heard);
                        }
                    });
                    false
                }
                _ => true,
            })
            .collect();
        if effects.is_empty() && sounds.1.is_empty() {
            return std::ptr::null_mut();
        }
        let mut list: Vec<_> = effects
        .into_iter()
        .map(|effect| match effect {
            Effect::Sound(_, loudness) => {
                json!({"do": "sound", "number": sounds.0.next(), "loudness": loudness})
            }
            Effect::Haptic(feel) => {
                let beat = |beat: &Beat| json!([beat.at, beat.kind.index(), beat.force]);
                json!({
                    "do": "haptic", "beats": feel.0.iter().map(beat).collect::<Vec<_>>(),
                    "strength": strength,
                })
            }
            Effect::Launch { launch, uri, system, player, core, seat, resume } => json!({
                "do": "launch", "launch": launch, "uri": uri, "system": system, "player": player,
                "both": seat == Seat::Both, "lower": seat == Seat::Lower, "resume": resume, "core": systems::core_file(&system, core.as_deref().unwrap_or("")),
            }),
            Effect::Check { launch, uri, system, player } => json!({
                "do": "check", "launch": launch, "uri": uri, "system": system, "player": player,
            }),
            Effect::ComeForward => json!({"do": "forward"}),
            Effect::RetroArch(_) | Effect::ProbeRetroArch { .. } => {
                unreachable!("handled above")
            }
            Effect::OpenApp(package) => json!({"do": "app", "package": package}),
            Effect::OpenBeside(package) => json!({"do": "beside", "package": package}),
            Effect::OpenAny(any) => {
                let kind = match any {
                    Any::Browser => "browser",
                    Any::Achievements => "achievements",
                    Any::AutoEq => "autoeq",
                    Any::JamesDsp => "jamesdsp",
                    Any::TrophyKey => "trophykey",
                    Any::GridKey => "gridkey",
                    Any::IgdbKey => "igdbkey",
                    Any::DeviceSettings => "settings",
                    Any::Developer => "developer",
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
            Effect::PickPaper(screen) => json!({"do": "paper", "screen": screen as usize}),
            Effect::SaveLook => json!({"do": "save_look"}),
            Effect::OpenLook => json!({"do": "open_look"}),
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
                    Access::Below => "below",
                };
                json!({"do": "allow", "what": what})
            }
            Effect::Mend => json!({"do": "mend"}),
            Effect::Device => json!({"do": "device"}),
            Effect::SameLight(on) => json!({"do": "same_light", "on": on}),
            Effect::Light(level) => json!({"do": "light", "level": level}),
            Effect::Timeout(seconds) => json!({"do": "timeout", "seconds": seconds}),
            Effect::Knob(knob, value) => {
                json!({"do": "knob", "name": knob.name(), "value": value})
            }
            Effect::DeepRest(on) => json!({"do": "deep_rest", "on": on}),
            Effect::Underclock(level) => json!({"do": "underclock", "level": level}),
            Effect::Tone(shape) => {
                let (edges, gains) = shape.iter().flat_map(|shape| &shape.bands).copied().unzip::<f32, f32, Vec<_>, Vec<_>>();
                let presses = shape.iter().flat_map(|shape| &shape.presses);
                let presses: Vec<_> = presses.map(|part| [part.edge, part.threshold, part.ratio, part.gain]).collect();
                let gain = shape.map_or(0.0, |shape| shape.gain);
                json!({"do": "tone", "edges": edges, "gains": gains, "gain": gain, "presses": presses})
            }
            Effect::Widgets(place) => json!({"do": "widgets", "place": place}),
            Effect::Web(web) => match web {
                Web::Ready => json!({"do": "web", "what": "ready"}),
                Web::Open { url, wide } => {
                    json!({"do": "web", "what": "open", "url": url.0, "wide": wide})
                },
                Web::Past => json!({"do": "web", "what": "past"}),
                Web::Ahead => json!({"do": "web", "what": "ahead"}),
                Web::Reload => json!({"do": "web", "what": "reload"}),
                Web::Wide(on) => json!({"do": "web", "what": "wide", "on": on}),
                Web::Lens(lens) => json!({
                    "do": "web",
                    "what": "lens",
                    "place": lens.map(|(place, _)| [place.x, place.y, place.w, place.h]),
                    "round": lens.map(|(_, round)| round),
                }),
                Web::Show { shown, pointer } => {
                    json!({"do": "web", "what": "show", "shown": shown, "pointer": pointer})
                }
                Web::Move(x, y) => json!({"do": "web", "what": "move", "x": x, "y": y}),
                Web::Scroll(by) => json!({"do": "web", "what": "scroll", "by": by}),
                Web::Click => json!({"do": "web", "what": "click"}),
                Web::Write { text, enter } => {
                    json!({"do": "web", "what": "write", "text": text.0, "enter": enter})
                }
                Web::Outside(url) => json!({"do": "web", "what": "outside", "url": url.0}),
                Web::Forget => json!({"do": "web", "what": "forget"}),
                Web::Close => json!({"do": "web", "what": "close"}),
            },
            Effect::Update { get } => json!({"do": "update", "get": get}),
            Effect::Film(film) => match film {
                Some(Film { uri, place, round }) => {
                    json!({"do": "film", "uri": uri, "place": place, "round": round})
                }
                None => json!({"do": "film"}),
            },
            Effect::Presence(None) => json!({"do": "presence"}),
            Effect::Presence(Some(shown)) => json!({
                "do": "presence", "game": shown.game, "system": shown.system, "played": shown.played,
            }),
            Effect::Follow(wish) => json!({"do": "follow", "on": super::follow::follow(wish)}),
            Effect::WidgetOffers => json!({"do": "widget_offers"}),
            Effect::AddWidget(key) => json!({"do": "add_widget", "key": key}),
            Effect::RemoveWidget(at) => json!({"do": "remove_widget", "at": at}),
            Effect::PickFit => json!({"do": "fit"}),
            Effect::Report => json!({"do": "report"}),
            Effect::IssueFacts => json!({"do": "issue_facts"}),
            Effect::Issue { title, body } => json!({"do": "issue", "title": title, "body": body}),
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
            Effect::Guest(order) => {
                let what = match order {
                    Order::Open => "open",
                    Order::Back => "back",
                    Order::Toggle => "toggle",
                    Order::Next => "next",
                };
                json!({"do": "guest", "what": what})
            }
            Effect::Music { tune, seek, polite } => {
                let score = match &tune {
                    Some(Play::Score(tune)) => Some(*tune),
                    _ => None,
                };
                lock(&core.player).set(score, seek);
                match tune {
                    // Java plays files by itself.
                    Some(Play::File { uri, at, volume }) => json!({
                        "do": "music", "uri": uri, "at": at, "volume": volume, "seek": seek, "polite": polite,
                    }),
                    tune => json!({"do": "music", "on": tune.is_some(), "polite": polite}),
                }
            }
            Effect::Shots(order) => {
                use cartigan_ui::gallery::Order;
                match order {
                    Order::Look => json!({"do": "shots", "what": "look"}),
                    Order::Rest => json!({"do": "shots", "what": "rest"}),
                    Order::Ask => json!({"do": "shots", "what": "ask"}),
                    Order::Share(uri) => json!({"do": "shots", "what": "share", "uri": uri}),
                    Order::Drop(uri) => json!({"do": "shots", "what": "drop", "uri": uri}),
                }
            }
            Effect::PickSongs => json!({"do": "songs", "pick": true}),
            Effect::LookForSongs => json!({"do": "songs", "pick": false}),
            Effect::SaveAccount => json!({"do": "account"}),
            Effect::Ask { round, part, url } => {
                json!({"do": "ask", "round": round, "part": part, "url": url.0})
            }
            Effect::Fetch { id, url, key, reading, file, room } => json!({
                "do": "fetch", "id": id, "url": url, "key": key.map_or(String::new(), |key| key.0),
                "reading": reading.number(), "file": file.unwrap_or_default(), "room": room,
            }),
            Effect::SaveFinds => json!({"do": "finds"}),
            Effect::SaveKeys => json!({"do": "keys"}),
            Effect::DropArt(files) => {
                core.files.drop_art(&files);
                json!({"do": ""})
            }
            Effect::Paste => json!({"do": "paste"}),
            Effect::OpenManual(uri) => json!({"do": "manual", "uri": uri}),
        })
        .collect();
        if !sounds.1.is_empty() {
            list.push(json!({"do": "sounds", "numbers": sounds.1}));
        }
        java(&mut env, &json!(list).to_string())
    })
}

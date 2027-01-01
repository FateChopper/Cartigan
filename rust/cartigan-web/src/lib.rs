#![cfg(target_arch = "wasm32")]
//! Browser preview of both screens. The library is made up and nothing is read from disk.

mod library;
mod screens;

use std::sync::Arc;

use cartigan_gl::Renderer;
use cartigan_ui::app::{LibraryState, Panel, Status, Tab, View};
use cartigan_ui::art::{Image, Request, Source, label, printed};
use cartigan_ui::audio::{SAMPLE_RATE, numbered};
use cartigan_ui::charge::Port;
use cartigan_ui::clocks::Clocks;
use cartigan_ui::discord::Reach;
use cartigan_ui::finds::Reading;
use cartigan_ui::gallery::{self, Order};
use cartigan_ui::guest::Guest;
use cartigan_ui::issue::Facts;
use cartigan_ui::mixer::Levels;
use cartigan_ui::music::Player;
use cartigan_ui::notices::Notice;
use cartigan_ui::paint::ART_ROWS;
use cartigan_ui::power::Device;
use cartigan_ui::prefs::Prefs;
use cartigan_ui::rest::Rest;
use cartigan_ui::songs::Play;
use cartigan_ui::surf::Web;
use cartigan_ui::text::Fonts;
use cartigan_ui::thor::Thor;
use cartigan_ui::trophies::Account;
use cartigan_ui::{App, AppEntry, Button, Effect, Painter, Screen, Touch};
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext, WebGlContextAttributes};

struct Side {
    canvas: HtmlCanvasElement,
    // No graphics handles survive a browser context loss.
    renderer: Option<Renderer>,
    painter: Painter,
    drawn: u64,
    /// The last drawn frame said nothing changes before this time.
    wake: Option<f64>,
    /// The pictures that the last drawn frame had to leave out, if it kept count.
    lacks: Option<Vec<String>>,
}

#[wasm_bindgen]
pub struct Preview {
    app: App,
    sides: [Side; 2],
    /// Both sides draw on the same canvas, like on a device with one screen.
    alone: bool,
    log: Vec<String>,
    player: Player,
    sounds: Vec<f32>,
    /// Made-up screenshots, and what the player lets Cartigan see of them.
    shots: (gallery::Reach, usize),
    /// Made-up answers, and when they arrive.
    later: Vec<(f64, u32, Reading)>,
    /// Pictures that are made in one frame. More would hold up what moves.
    batch: usize,
    // The offline Player sheet covers the shelf while its remaining art loads.
    player_presented: bool,
    /// The Guestbook is on both displays. Its idle frames get the covers of
    /// the shelf behind it onto the lower display's graphics chip.
    book_presented: bool,
    /// What the lower display had to leave out of the shelf, in the order it draws.
    shelf: Vec<String>,
    /// Those covers. Their pixels weren't kept, so other pages still need them.
    ahead: Vec<Request>,
}

/// Like Android, finish recovery uploads on a still page, then let it sleep.
/// An animation that wants a frame sooner keeps its own pace.
fn wake(next: Option<f64>, now: f64, unsettled: bool) -> Option<f64> {
    if unsettled { Some(next.unwrap_or(f64::INFINITY).min(now + 0.03)) } else { next }
}

/// Gets the one context of a canvas.
fn context(canvas: &HtmlCanvasElement) -> Result<WebGl2RenderingContext, JsValue> {
    let options = WebGlContextAttributes::new();
    options.set_alpha(false);
    options.set_antialias(true);
    options.set_preserve_drawing_buffer(true);
    let context = canvas
        .get_context_with_context_options("webgl2", &options)?
        .ok_or("This browser has no WebGL 2")?;
    Ok(context.dyn_into()?)
}

fn renderer(canvas: &HtmlCanvasElement, rows: u32) -> Result<Renderer, JsValue> {
    let context = context(canvas)?;
    if context.is_context_lost() {
        return Err("WebGL context is unavailable".into());
    }
    // SAFETY: WebGL calls target the context object itself on this browser
    // thread. No native current-context binding or thread handoff is involved.
    // We discard the renderer on loss and never reuse its handles on restore.
    let gl = glow::Context::from_webgl2_context(context);
    Ok(unsafe { Renderer::new(gl, rows) }?)
}

fn side(canvas: HtmlCanvasElement, fonts: &Fonts, rows: u32) -> Result<Side, JsValue> {
    let renderer = Some(renderer(&canvas, rows)?);
    let painter = Painter::with_rows(fonts.clone(), rows);
    Ok(Side { canvas, renderer, painter, drawn: u64::MAX, wake: None, lacks: None })
}

#[wasm_bindgen]
impl Preview {
    /// `prefs` is what [`Preview::prefs`] returned before, or empty.
    #[wasm_bindgen(constructor)]
    pub fn new(
        upper: HtmlCanvasElement,
        lower: HtmlCanvasElement,
        prefs: &str,
    ) -> Result<Self, JsValue> {
        let fonts = Fonts::new(None);
        let alone = upper == lower;
        let sides = [side(upper, &fonts, ART_ROWS[0])?, side(lower, &fonts, ART_ROWS[1])?];
        let own = Prefs::parse(prefs).unwrap_or_default();
        let mut app = App::new(own, fonts);
        app.art_root = "art/".into();
        if let Some(renderer) = &sides[0].renderer {
            app.chip = renderer.chip();
        }
        app.set_songs(None, Vec::new(), 0.0);
        let (log, sounds, later) = (Vec::new(), Vec::new(), Vec::new());
        Ok(Self {
            app,
            sides,
            alone,
            log,
            player: Player::default(),
            sounds,
            later,
            shots: (gallery::Reach::All, usize::MAX),
            batch: 1,
            player_presented: false,
            book_presented: false,
            shelf: Vec::new(),
            ahead: Vec::new(),
        })
    }

    /// One canvas can own both halves. Rebuild only the renderers that
    /// belonged to this context. Keep the same App, clock, input and audio.
    pub fn display_context(&mut self, lower: bool, restored: bool) -> Result<(), JsValue> {
        for (i, side) in self.sides.iter_mut().enumerate() {
            if !self.alone && i != usize::from(lower) {
                continue;
            }
            if !restored {
                side.renderer = None;
                side.painter.reset_textures();
            } else if side.renderer.is_none() {
                side.renderer = Some(renderer(&side.canvas, side.painter.art_rows())?);
                // A motionless page can sleep indefinitely without this wake.
                side.wake = Some(0.);
            }
        }
        Ok(())
    }

    /// Fills the library with made-up games.
    pub fn load(&mut self, count: usize, now: f64) {
        self.app.set_apps(
            library::APPS
                .iter()
                .map(|(package, label)| AppEntry {
                    package: (*package).into(),
                    label: (*label).into(),
                    media: matches!(*label, "Music" | "Video"),
                    category: -1,
                    built_in: matches!(*label, "Music" | "Settings" | "Phone"),
                })
                .collect(),
            0.0,
        );
        self.app.set_games(library::games(count), now);
        self.app.library = LibraryState::Ready;
    }

    /// Fills it with a few games of one system instead.
    pub fn load_system(&mut self, system: &str, now: f64) {
        self.load(6, now);
        self.app.set_games(library::games_of(system), now);
    }

    /// A made-up folder with music.
    pub fn songs(&mut self, now: f64) {
        self.app.set_songs(Some("Music".into()), library::songs(), now);
    }

    /// How many screenshots there are, and what Android would say about them: 1 for no access, 2 for
    /// some, and 3 for all.
    pub fn shots(&mut self, reach: u8, count: usize) {
        let reach = match reach {
            1 => gallery::Reach::Nothing,
            2 => gallery::Reach::Some,
            _ => gallery::Reach::All,
        };
        self.shots = (reach, count);
    }

    fn look_for_shots(&mut self, now: f64) {
        let (reach, count) = self.shots;
        let (mut shots, stretches) =
            screens::shots(self.app.games(), self.app.status.day, self.alone);
        shots.truncate(if reach == gallery::Reach::Nothing { 0 } else { count });
        self.app.prefs.stretches = stretches;
        self.app.set_shots(reach, shots, now);
    }

    /// Signs a made-up player in to RetroAchievements.
    pub fn trophies(&mut self) {
        self.app.account = Some(Account { user: "a".into(), key: "made-up".into() });
    }

    /// Makes every picture at once, so that a test sees the finished page.
    pub fn at_once(&mut self) {
        self.batch = usize::MAX;
    }

    /// Draws consoles as on a handheld that can't keep up with all their detail.
    pub fn lite(&mut self) {
        self.app.eases.lite = true;
    }

    /// Starts like the app does on the device, with the animation.
    pub fn boot(&mut self) {
        self.app.booted(1);
    }

    /// The tour, as it comes up by itself after the first scan.
    pub fn welcome(&mut self, now: f64) {
        self.app.welcome(now);
    }

    /// Makes up four weeks of play time, so that the activity log has something to show.
    pub fn play_history(&mut self) {
        let today = self.app.status.day;
        self.app.kept = Some(today - 3);
        let ids: Vec<String> = self.app.games().iter().map(|game| game.id.clone()).collect();
        if !self.app.prefs.play_seconds.is_empty() || ids.is_empty() {
            return;
        }
        let prefs = &mut self.app.prefs;
        for back in (0..28).rev() {
            // A few games a day, less on some days, and the first ones more often.
            for turn in 0..back * 5 % 4 {
                let id = &ids[((back * back + turn * 4) % 11) as usize % ids.len()];
                let seconds = 900 + (back * 37 + turn * 53) as u64 % 90 * 60;
                *prefs.play_seconds.entry(id.clone()).or_default() += seconds;
                *prefs.starts.entry(id.clone()).or_default() += 1;
                prefs.note_play(id, seconds, today - back, 1300);
            }
        }
        self.app.touch_state();
    }

    /// Volumes and a few messages, as a device would report them.
    pub fn samples(&mut self, now: f64) {
        let levels =
            Levels { now: [9, 5, 6], min: [0, 0, 1], max: [15, 7, 7], output: "Speakers".into() };
        self.app.set_levels(levels, now);
        let device = Device {
            watts: Some(4.6),
            celsius: Some(33.0),
            minutes: Some(312),
            free: 402_000_000_000,
            total: 512_000_000_000,
            timeout: 120,
            brightness: Some(131),
            may_change: true,
            keys: 2,
            build: 1,
            below: 2,
            home: true,
            no_ayn: false,
            thor: Thor {
                state: 2,
                speed: 0,
                fan: Some(4),
                sticks: Some(true),
                glow: Some(20),
                tint: Some(0x00e0c6),
            },
            clocks: Clocks { there: true, refused: 0, now: 3187, full: 3187 },
            rest: Rest { there: true, refused: false, lost: 4, minutes: 510 },
            discord: Reach::Ready,
        };
        self.app.set_device(device, now);
        self.app.set_ayn(true, now);
        let notice = |at: usize, app: &str, title: &str, text: &str, when: &str| Notice {
            key: format!("sample-{at}"),
            package: format!("sample.{}", app.to_lowercase()),
            app: app.into(),
            title: title.into(),
            text: text.into(),
            when: when.into(),
            silent: false,
            once: false,
        };
        let all = vec![
            notice(
                1,
                "Messages",
                "Mira",
                "Are you still stuck on the lighthouse level?",
                "3:09 PM",
            ),
            notice(2, "Mail", "Your order has shipped", "The parcel arrives on Friday.", "2:41 PM"),
            notice(3, "Calendar", "Game night", "Tomorrow at 7 PM, at Jonah's", "1:30 PM"),
        ];
        self.app.set_notices(true, all, now);
    }

    /// One more message, for its banner.
    pub fn message(&mut self, now: f64) {
        let mut all = self.app.notices().to_vec();
        all.insert(
            0,
            Notice {
                key: format!("later-{}", all.len()),
                package: "sample.messages".into(),
                app: "Messages".into(),
                title: "Jonah".into(),
                text: "Bring the second controller tomorrow!".into(),
                when: "3:13 PM".into(),
                silent: false,
                once: false,
            },
        );
        self.app.set_notices(true, all, now);
    }

    /// Music in a made-up app.
    pub fn guest(&mut self, now: f64) {
        self.app.set_guest(
            Some(Guest {
                app: "Tunes".into(),
                title: "Lanterns on the Water".into(),
                maker: "The Paper Oceans".into(),
                cover: 0,
                plays: true,
                back: true,
                next: true,
                place: 71.0,
                length: 214.0,
                speed: 1.0,
            }),
            now,
        );
    }

    /// The Thor's AYN button.
    pub fn ayn(&mut self, now: f64) {
        self.app.ayn(now);
    }

    /// The volume buttons of the device.
    pub fn rocker(&mut self, step: i32, now: f64) {
        // 2 when the button came up again.
        if step == 2 { self.app.release_volume() } else { self.app.rocker(step, now) }
    }

    pub fn status(&mut self, clock: String, date: String, battery: u8, day: i32) {
        let day = i64::from(day);
        let charging = self.app.status.charging;
        self.app.status =
            Status { clock, date, battery: Some(battery), charging, day, minute: 913 };
        self.app.touch_state();
    }

    /// The charger goes in at one of the edges, or out again with any other number.
    pub fn charge(&mut self, port: usize, now: f64) {
        let port = Port::ALL.get(port).copied();
        let status = Status { charging: port.is_some(), ..self.app.status.clone() };
        self.app.set_status(status, port.unwrap_or_default(), now);
        self.app.touch_state();
    }

    /// The memory card with every third game goes out or comes back.
    pub fn card(&mut self, inside: bool, now: f64) {
        self.app.set_cards(vec![(library::CARD.into(), inside)], now);
    }

    pub fn button_deadline(&self) -> Option<f64> {
        self.app.button_deadline()
    }

    pub fn settle_button(&mut self, now: f64) {
        self.app.settle_button(now);
    }

    pub fn button(&mut self, name: &str, down: bool, now: f64) {
        let button = match name {
            "Up" => Button::Up,
            "Down" => Button::Down,
            "Left" => Button::Left,
            "Right" => Button::Right,
            "A" => Button::A,
            "B" => Button::B,
            "X" => Button::X,
            "Y" => Button::Y,
            "L1" => Button::L1,
            "R1" => Button::R1,
            "L2" => Button::L2,
            "R2" => Button::R2,
            "Start" => Button::Start,
            "Select" => Button::Select,
            "R3" => Button::R3,
            "L3" => Button::L3,
            _ => return,
        };
        if down {
            self.app.button(button, now);
        } else {
            self.app.button_up(button, now);
        }
    }

    /// `phase` is 0 for down, 1 for move, 2 for up and 3 for cancel.
    pub fn touch(&mut self, lower: bool, phase: u8, x: f32, y: f32, now: f64) {
        let screen = if lower { Screen::Lower } else { Screen::Upper };
        let touch = [Touch::Down, Touch::Move, Touch::Up, Touch::Cancel][usize::from(phase.min(3))];
        if self.alone {
            self.app.touch_alone(touch, x, y, now);
        } else {
            self.app.touch(screen, touch, x, y, now);
        }
    }

    pub fn home(&mut self, now: f64) {
        self.player_presented = false;
        self.app.home(now);
    }

    pub fn in_guestbook(&self) -> bool {
        self.app.in_guestbook()
    }

    /// Scripted return from a stationary Guestbook. Keep the warm cells and
    /// lay out missing lower-screen tiles before their staggered uploads.
    pub fn resume_shelf(&mut self) {
        if !self.alone && self.sides[1].renderer.is_some() {
            self.sides[1].painter.reserve_next_layout();
        }
    }

    /// Only the fixed two-screen demo has this sheet over the Home folders.
    /// Keep normal invalidation during the initial presentation and on exit.
    pub fn player_presented(&mut self) {
        self.player_presented = !self.alone && self.app.prefs.reduced_motion;
    }

    /// The two-screen demo finished opening the Guestbook. Before that, covers
    /// of the shelf would only make the opening longer.
    pub fn book_presented(&mut self) {
        self.book_presented = !self.alone && self.app.in_guestbook();
        if self.book_presented {
            // The same places as if the covers came with the shelf.
            self.sides[1].painter.reserve(&self.shelf);
        }
    }

    pub fn game_closed(&mut self, now: f64) {
        self.app.returned(now);
    }

    /// Advance timers, effects and the usual artwork batch without drawing a hidden screen.
    pub fn advance(&mut self, now: f64) {
        if self.alone {
            let canvas = &self.sides[0].canvas;
            let size = (canvas.width() as f32, canvas.height() as f32);
            self.app.stand_alone(Some(size));
        }
        self.app.tick(now);
        for effect in self.app.take_effects() {
            if let Effect::Sound(sound, loudness) = effect {
                let number = self.app.number(sound);
                self.sounds.extend([number as f32, loudness]);
            } else {
                if let Effect::Music { tune, seek, .. } = &effect {
                    // There are no real files here, so those play in silence.
                    let tune = match tune {
                        Some(Play::Score(tune)) => Some(*tune),
                        _ => None,
                    };
                    self.player.set(tune, *seek);
                }
                if matches!(effect, Effect::PickSongs) {
                    self.songs(now);
                }
                if let Effect::Shots(order) = &effect {
                    match order {
                        Order::Look => self.look_for_shots(now),
                        Order::Ask => {
                            self.shots.0 = gallery::Reach::All;
                            self.look_for_shots(now);
                        }
                        _ => {}
                    }
                }
                if matches!(effect, Effect::PickRomFolder) {
                    self.load(140, now);
                }
                if let Effect::PickPaper(screen) = effect {
                    let number = 1 + self.log.len() % 4;
                    self.app.set_paper(screen, &format!("paper-{number}.webp"), now);
                }
                if let Effect::Check { launch, .. } = effect {
                    self.app.checked(launch, None, now);
                }
                if let Effect::Launch { launch, .. } = effect {
                    self.app.started(launch);
                }
                if let Effect::Ask { round, part, url } = &effect {
                    let (round, part) = (*round, *part);
                    let answer = library::trophy_answer(part, &url.0);
                    self.app.answered(round, part, 200, &answer, now);
                }
                if let Effect::Fetch { id, reading, .. } = &effect {
                    // Nothing goes online here. The answers are made up and take their time.
                    self.later.push((now + 0.18 + f64::from(id % 5) * 0.05, *id, *reading));
                }
                if effect == Effect::IssueFacts {
                    let facts = Facts {
                        device: "Made-up Handheld".into(),
                        android: "13".into(),
                        firmware: "TEST.1.0.42".into(),
                        screens: "0 type 1 1920 by 1080 upper, 4 type 1 1240 by 1080 lower".into(),
                        problem: "cartigan-ui/src/example.rs:120".into(),
                        crash: "IllegalStateException, Example.show(Example.java:88)".into(),
                        ended: "crash 2 times".into(),
                    };
                    self.app.set_issue_facts(facts, now);
                }
                if let Effect::Update { get } = effect {
                    match get {
                        true => self.app.update_loads(42, now),
                        false => self.app.update_found("9.9.9", 18, now),
                    }
                }
                if let Effect::Web(web) = &effect {
                    // No website opens here either, only what Android says about one.
                    match web {
                        Web::Open { url, .. } => {
                            self.app.web_state(
                                &url.0,
                                "A guide for every game",
                                100,
                                (true, false),
                                now,
                            );
                        }
                        Web::Click => self.app.web_field("search", "", now),
                        _ => {}
                    }
                }
                if matches!(effect, Effect::OpenManual(_)) {
                    self.app.manual_opened(12, now);
                }
                self.log.push(format!("{effect:?}"));
            }
        }
        let (due, later) = std::mem::take(&mut self.later).into_iter().partition(|l| now >= l.0);
        self.later = later;
        let due: Vec<(f64, u32, Reading)> = due;
        for (_, id, reading) in due {
            let answer = reading.read(200, &self.made_up(reading));
            self.app.fetched(id, answer, now);
        }
        if self.book_presented && !self.app.in_guestbook() {
            self.book_presented = false;
            self.app.art.ask_again(std::mem::take(&mut self.ahead));
        }
        if self.player_presented {
            self.player_presented = self.app.panel() == Panel::Passport
                && self.app.view() == View::Tab(Tab::Home)
                && self.app.prefs.reduced_motion;
        }
        for _ in 0..self.batch {
            let Some(request) = self.app.next_picture() else {
                self.cover_ahead();
                break;
            };
            let source = request.fallback.as_ref().unwrap_or(&request.source);
            let image = match (&request.source, source) {
                (Source::Uri(uri), _) if uri.contains("paper-") => library::paper(uri),
                // A cover that was found looks different from a printed one.
                (Source::Uri(uri), Source::Label { title, system, .. })
                    if uri.starts_with("art/") =>
                {
                    let (w, h) = (request.max.0, request.max.1.min(request.max.0 * 7 / 5));
                    label(&self.app.fonts, &format!("{title} "), system, false, false, w, h)
                }
                (Source::Uri(uri), _)
                    if uri.starts_with("demo:shot") || uri.starts_with("demo:wide") =>
                {
                    library::view(uri, request.max)
                }
                (Source::Uri(uri), _)
                    if uri.starts_with("demo:screen") || uri.starts_with("demo:both") =>
                {
                    screens::paint(uri, request.max)
                }
                (Source::Uri(uri), _) if uri.contains("badge-") => library::badge(uri),
                (Source::Uri(uri), _) if uri.contains("try-") => {
                    let place = uri.len() + uri.bytes().map(usize::from).sum::<usize>() % 7;
                    let title = format!("{}{}", self.app.game_name(), " ".repeat(place));
                    label(&self.app.fonts, &title, "", false, false, request.max.0, request.max.1)
                }
                _ => self.stand_in(source, request.max),
            };
            self.app.art.put(&request, image);
            // Continue one picture per tick. Only the covered shelf can wait
            // for the next ordinary redraw. Wallpaper and banners stay live.
            let covered = self.player_presented
                && (matches!(source, Source::Label { .. })
                    || matches!(source, Source::App(_)) && self.app.notices().is_empty());
            if covered {
                continue;
            }
            // A printed cover changes only the displays that miss it. Anything
            // else can also change what the app does.
            let counted = !self.alone && self.sides.iter().all(|side| side.lacks.is_some());
            if !(counted && matches!(source, Source::Label { .. })) {
                self.app.touch_state();
                continue;
            }
            self.show_cover(&request.key, now);
        }
    }

    /// Wakes only the displays that had to leave this cover out.
    fn show_cover(&mut self, key: &str, now: f64) {
        let image = self.app.art.kept(key);
        let [upper, lower] = &mut self.sides;
        // The Guestbook may have sent it to the lower display already.
        let there = image.is_some_and(|image| lower.painter.adopt(key, &image));
        for (side, there) in [(upper, false), (lower, there)] {
            if !there && side.lacks.iter().flatten().any(|lacked| lacked == key) {
                side.wake = Some(now);
            }
        }
    }

    /// Everything that shows is there, and a still Guestbook hides the shelf.
    /// Send one of its covers to the lower display. Keeping the pixels here as
    /// well would make the page's memory grow while nothing happens.
    fn cover_ahead(&mut self) {
        if !self.book_presented {
            return;
        }
        let side = &mut self.sides[1];
        let Some(renderer) = &side.renderer else { return };
        let Some(request) = self.app.art.next_cover_ahead() else { return };
        if let Some(image) = printed(&self.app.fonts, &request.source, request.max)
            && let Some(upload) = side.painter.place_ahead(&request.key, &Arc::new(image))
        {
            renderer.send_ahead(&upload);
        }
        self.ahead.push(request);
    }

    /// Lay out a hidden two-screen page without submitting its geometry.
    /// Keep glyph placement and artwork requests in the same order as a real
    /// visit. The next frame consumes the painter's queued texture updates.
    pub fn prepare_scene(&mut self, now: f64) -> Result<(), JsValue> {
        if self.alone {
            self.frame(now)?;
            return Ok(());
        }
        self.advance(now);
        for (side, screen) in self.sides.iter_mut().zip([Screen::Upper, Screen::Lower]) {
            if side.renderer.is_none() {
                continue;
            }
            self.app.resize(screen, side.canvas.width() as f32, side.canvas.height() as f32);
            self.app.draw(screen, &mut side.painter, now);
            side.lacks = self.app.art.take_missed();
            side.wake = Some(now);
        }
        Ok(())
    }

    /// Draws what changed. Returns how many screens were drawn.
    pub fn frame(&mut self, now: f64) -> Result<u32, JsValue> {
        self.advance(now);
        if self.alone {
            return self.frame_alone(now);
        }
        let mut drawn = 0;
        for (side, screen) in self.sides.iter_mut().zip([Screen::Upper, Screen::Lower]) {
            let Some(renderer) = &mut side.renderer else { continue };
            let size = (side.canvas.width() as f32, side.canvas.height() as f32);
            self.app.resize(screen, size.0, size.1);
            let due = side.wake.is_some_and(|wake| now >= wake);
            if side.drawn == self.app.revision() && !due {
                continue;
            }
            side.drawn = self.app.revision();
            self.app.draw(screen, &mut side.painter, now);
            renderer.draw(&mut side.painter, 0, 0)?;
            side.lacks = self.app.art.take_missed();
            if screen == Screen::Lower && !self.app.in_guestbook() {
                self.shelf = side.painter.vacant().to_vec();
            }
            let next = self.app.next_frame(screen, now);
            // Words that just stopped get sharp with one more frame.
            let next = if side.painter.drifts() { Some(now) } else { next };
            side.wake = wake(next, now, renderer.unsettled());
            drawn += 1;
        }
        Ok(drawn)
    }

    /// Draws both halves into the only canvas.
    fn frame_alone(&mut self, now: f64) -> Result<u32, JsValue> {
        // A single canvas cannot present just one renderer while recovering.
        if self.sides.iter().any(|side| side.renderer.is_none()) {
            return Ok(0);
        }
        let due = self.sides[0].wake.is_some_and(|wake| now >= wake);
        let Some(halves) = self.app.halves(now) else { return Ok(0) };
        if self.sides[0].drawn == self.app.revision() && !due {
            return Ok(0);
        }
        self.sides[0].drawn = self.app.revision();
        let (wide, high) = (self.sides[0].canvas.width() as f32, self.sides[0].canvas.height());
        let (mut unsettled, mut drifts) = (false, false);
        for ((side, half), screen) in
            self.sides.iter_mut().zip(halves).zip([Screen::Upper, Screen::Lower])
        {
            let Some(renderer) = &mut side.renderer else { continue };
            if half.x >= wide || half.x + half.w <= 0.0 {
                continue;
            }
            self.app.draw(screen, &mut side.painter, now);
            let below = high as f32 - half.y - half.h;
            renderer.draw(&mut side.painter, half.x as i32, below as i32)?;
            unsettled |= renderer.unsettled();
            drifts |= side.painter.drifts();
        }
        let next = if drifts { Some(now) } else { self.app.next_alone(now) };
        self.sides[0].wake = wake(next, now, unsettled);
        Ok(2)
    }

    fn stand_in(&self, source: &Source, max: (u32, u32)) -> Option<Image> {
        match source {
            Source::Page(_, page) => page_image(&self.app.fonts, *page),
            // There are no real icons here, so each app gets a made-up one.
            Source::App(name) => {
                let name = name.rsplit('.').next().unwrap_or(name);
                label(&self.app.fonts, name, "", false, true, 192, 192)
            }
            source => printed(&self.app.fonts, source, max),
        }
    }

    /// What a server could say. Most games are on the list, but not all.
    fn made_up(&self, reading: Reading) -> String {
        let games = self.app.games().iter().enumerate().filter(|(index, _)| index % 9 != 4);
        let titles = games.map(|(_, game)| &game.title);
        match reading {
            Reading::Pictures | Reading::Facts => titles
                .map(|title| {
                    format!(
                        "game (\nname \"{title} (USA)\"\ngenre \"Adventure\"\n\
                         developer \"Tidewater\"\nreleaseyear 2004\n)\n"
                    )
                })
                .collect(),
            Reading::Ids => {
                titles.enumerate().map(|(at, title)| format!("A{at:04} = {title}\n")).collect()
            }
            _ => "{}".into(),
        }
    }

    /// The next pairs of left and right samples of the music.
    pub fn music(&mut self, pairs: usize) -> Vec<f32> {
        let mut out = vec![0.0; 2 * pairs];
        self.player.fill(&mut out);
        out
    }

    pub fn prefs(&self) -> String {
        self.app.prefs.to_json()
    }

    /// Work a device would have done since the last call, one entry per line.
    pub fn log(&mut self) -> String {
        std::mem::take(&mut self.log).join("\n")
    }

    /// Pairs of sound number and loudness since the last call.
    pub fn sounds(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.sounds)
    }

    /// What is on screen, for tests.
    pub fn state(&self) -> String {
        let view = match self.app.view() {
            View::Tab(tab) => tab.label().to_owned(),
            View::Manual { page, .. } => format!("Manual {page}"),
            View::Ritual { .. } => "Ritual".to_owned(),
            view => format!("{view:?}"),
        };
        format!("{view}|{}|{}", self.app.shown_count(), self.app.game_name())
    }
}

/// Pairs of left and right samples.
#[wasm_bindgen]
pub fn sound_samples(number: usize) -> Vec<f32> {
    numbered(number)
}

#[wasm_bindgen]
pub fn sample_rate() -> u32 {
    SAMPLE_RATE
}

/// Stands in for a scanned page.
fn page_image(fonts: &Fonts, page: usize) -> Option<Image> {
    let mut image =
        label(fonts, &format!("Page {}", page + 1), "Made-up manual", false, false, 700, 1000)?;
    for (i, pixel) in image.pixels.chunks_exact_mut(4).enumerate() {
        let (x, y) = (i % 700, i / 700);
        if y < 640 {
            let line = y > 70 && y % 34 < 13 && x > 60 && x < 640 - (y / 34 * 97) % 240;
            pixel[..3].copy_from_slice(&if line { [70, 68, 74] } else { [238, 234, 222] });
        }
    }
    Some(image)
}

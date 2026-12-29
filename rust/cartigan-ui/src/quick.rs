//! Quick resume: the last game stands in front of the folders, one press away.
//!
//! A game that is still in the console goes on. Any other one starts from its beginning, and every
//! word here says which of the two it will be.

use crate::app::{App, Button, Filter, Panel, Tab, View};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::home;
use crate::hub;
use crate::layout::{self, Action, Page};
use crate::paint::{Align, Painter};
use crate::skin_data as data;
use crate::stage::{self, Cart};
use crate::theme::{Color, Theme};
use crate::tween::Tween;

/// Seconds that the large game gets to come out of its folder before it goes in.
const COMES: f64 = stage::TO_GAME;
/// How long a press waits for Android's list of apps right after the start.
const WAITS: f64 = 3.0;
/// The least width of the card, in units of the lower screen.
const LEAST: f32 = 96.0;
/// Cells that it is wide where everything stands in one row.
const WIDE: usize = 2;
/// Room for the longest word of what a press does, in units of the card.
const LONG: f32 = 86.0;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Quick {
    /// The buttons are on it and not on a folder. Only counts while there is a last game.
    pub chosen: bool,
    /// How much of its light has come out.
    mark: Tween,
    /// It was pressed, and the game goes in at the first of these times. If Cartigan doesn't know the
    /// emulators yet, it waits for them until the second one.
    due: Option<(f64, f64)>,
}

impl Default for Quick {
    fn default() -> Self {
        Self { chosen: true, mark: Tween::still(1.0), due: None }
    }
}

/// How many lines of cells the card takes in front of the first folder. Without a card it is 0, and
/// then nothing on the page is any different.
pub(crate) fn lines(app: &App) -> usize {
    if app.quick_game().is_some() { lines_on(app, &layout::home(app)) } else { 0 }
}

fn lines_on(app: &App, page: &Page) -> usize {
    match () {
        _ if app.is_wide() => WIDE,
        // One of the systems on the left, or one of the folders that turn past.
        _ if app.railed() || app.is_carousel() => 1,
        // As many whole columns as its words need.
        _ => (LEAST * layout::lower(app) / page.pitch()).ceil().max(1.0) as usize,
    }
}

/// Where it is on a page of folders.
fn on_page(app: &App, page: &Page, scroll: f32) -> Rect {
    let c = layout::lower(app);
    let lines = lines_on(app, page) as f32;
    let left = page.area.x + page.pad - (lines + scroll) * page.pitch();
    let whole = Rect::new(left, page.area.y, lines * page.pitch(), page.area.h);
    let (aside, above) = if app.is_wide() { (7.0, 2.0) } else { (6.0, 5.0) };
    let rect = Rect::new(
        whole.x + aside * c,
        whole.y + above * c,
        whole.w - 2.0 * aside * c,
        whole.h - 2.0 * above * c,
    );
    // On a tall page it doesn't get longer than its words need.
    let high = rect.h.min(3.0 * rect.w);
    Rect { y: rect.center().1 - high / 2.0, h: high, ..rect }
}

/// Where a finger finds it, if it shows.
pub(crate) fn place(app: &App, now: f64) -> Option<Rect> {
    app.quick_game()?;
    if app.lower_page() != View::Tab(Tab::Home) {
        return None;
    }
    let (page, scroll) = (layout::home(app), app.rail.at(now));
    if app.railed() {
        return app.is_quick().then(|| pane(app));
    }
    if app.is_carousel() {
        let ((x, y), wide) = home::turned_to(app, &page, -1.0, scroll);
        return Some(Rect::new(x - 0.46 * wide, y - 0.46 * wide, 0.92 * wide, 0.92 * wide));
    }
    Some(on_page(app, &page, scroll).intersect(&page.area)).filter(|rect| rect.w > 0.0)
}

/// Beside the systems it has the room of the games.
fn pane(app: &App) -> Rect {
    let (tray, c) = (layout::tray(app), layout::lower(app));
    Rect::new(tray.x + 18.0 * c, tray.y + 8.0 * c, tray.w - 30.0 * c, tray.h - 18.0 * c)
}

/// The parts of the card: how large its words are, where the game stands and how large it is, and
/// the room for the words, with those in the middle or not.
struct Parts {
    k: f32,
    game: ((f32, f32), f32),
    words: Rect,
    centered: bool,
}

/// `share` is how much of the width of its square the game takes, because a disc is wider than a
/// cartridge.
fn parts(rect: Rect, c: f32, share: f32) -> Parts {
    if rect.w > 1.15 * rect.h {
        let k = (rect.h / 92.0).clamp(0.72 * c, 1.5 * c);
        // The words need so much, whatever the game looks like.
        let room = rect.w - (13.0 + LONG + 8.0) * k;
        let size = (0.8 * rect.h).min(0.9 * room / share);
        let wide = share * size;
        let edge = (0.5 * (rect.h - size) + 5.0 * k).min(room - wide);
        let left = rect.x + edge + wide + 13.0 * k;
        let words = Rect::new(left, rect.y, rect.x + rect.w - left - 8.0 * k, rect.h);
        let game = ((rect.x + edge + wide / 2.0, rect.center().1), size);
        return Parts { k, game, words, centered: false };
    }
    let k = (rect.w / 109.0).clamp(0.72 * c, 1.8 * c);
    // Two lines for the name and one for what a press does.
    let (gap, low) = (9.0 * k, 48.0 * k);
    let size = (0.9 * rect.w).min(rect.h - gap - low - 14.0 * k);
    // What is left over goes above and below, a little more of it below.
    let top = rect.y + 0.46 * (rect.h - size - gap - low);
    let words = Rect::new(rect.x + 7.0 * k, top + size + gap, rect.w - 14.0 * k, low);
    Parts { k, game: ((rect.center().0, top + size / 2.0), size), words, centered: true }
}

fn share(app: &App, game: usize) -> f32 {
    stage::outline(app, Cart::Game(game), (0.0, 0.0), 1.0).0.w
}

/// The game itself.
pub(crate) fn piece(
    app: &mut App,
    p: &mut Painter,
    game: usize,
    (at, size): ((f32, f32), f32),
    (near, alpha): (f32, f32),
    now: f64,
) {
    let sways = near > 0.0 && !app.prefs.reduced_motion && app.prefs.waves;
    let push = app.push(Action::BackIn, now);
    let size = size * (1.0 - 0.06 * push);
    let detail = home::piece_detail(size, app.is_quick());
    stage::cart(app, p, Cart::Game(game), at, size, home::leaning(near, sways, now), alpha, detail);
}

/// Its name, and what a press does.
fn words(app: &App, p: &mut Painter, t: &Theme, game: usize, parts: &Parts, alpha: f32) {
    let Parts { k, words: room, centered, .. } = *parts;
    let (px, line) = (12.6 * k, 15.4 * k);
    let names = p.fonts.wrap(px.round(), &app.names[game], room.w, 2);
    let low = 17.0 * k;
    let high = names.len() as f32 * line + low;
    let top = room.y + if centered { 0.0 } else { (room.h - high) / 2.0 };
    let align = if centered { Align::Center } else { Align::Left };
    for (at, name) in names.iter().enumerate() {
        let row = Rect::new(room.x, top + at as f32 * line, room.w, line);
        p.text_fit(px, row, align, t.ink.alpha(alpha), name);
    }
    let row = Rect::new(room.x, top + high - low + 3.0 * k, room.w, low);
    verb(app, p, t, k, row, centered, alpha);
}

/// The sign and the word of what a press does.
fn verb(app: &App, p: &mut Painter, t: &Theme, k: f32, row: Rect, centered: bool, alpha: f32) {
    let (px, side) = (11.4 * k, 11.0 * k);
    let word = if app.quick_resumes() { "Resume" } else { "Start again" };
    let long = p.fonts.width(px.round(), word);
    let whole = side + 4.0 * k + long;
    let left = if centered { row.center().0 - whole / 2.0 } else { row.x };
    let ink = t.accent.alpha(alpha);
    p.icon(&data::LINE_PLAY, Rect::new(left, row.center().1 - side / 2.0, side, side), ink);
    let room = Rect::new(left + side + 4.0 * k, row.y, long + 2.0 * k, row.h);
    p.text_fit(px, room, Align::Left, ink, word);
}

/// The card in front of the folders, in two parts, because its words go over the game.
pub(crate) struct Card {
    game: usize,
    parts: Parts,
}

/// Draws the plate and the game, if the card shows.
pub(crate) fn behind(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    (page, scroll): (&Page, f32),
    now: f64,
) -> Option<Card> {
    let game = app.quick_game()?;
    let goal = on_page(app, page, scroll);
    let rect = app.glided(goal, |page, scroll| on_page(app, page, scroll), now);
    if rect.x + rect.w + 16.0 * c < page.area.x {
        return None;
    }
    let near = app.quick_mark(now);
    let rect = rect.scaled(1.0 - 0.03 * app.push(Action::BackIn, now));
    let parts = parts(rect, c, share(app, game));
    // Quiet glass, like the names above it, and in the light of what is chosen like every row.
    hub::glass(p, c, rect, hub::CARD * c, hub::quiet_glass(t).alpha(0.84), 0.0);
    hub::lit(p, t, c, rect, hub::CARD * c, near);
    piece(app, p, game, parts.game, (near, 1.0), now);
    Some(Card { game, parts })
}

impl Card {
    pub(crate) fn front(&self, app: &App, p: &mut Painter, t: &Theme) {
        words(app, p, t, self.game, &self.parts, 1.0);
    }
}

/// The page of the card beside the systems.
pub(crate) fn beside(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let Some(game) = app.quick_game() else { return };
    let (shift, alpha) = app.arrival(0.0, now);
    let rect = pane(app).offset(0.0, 26.0 * shift * c);
    let push = app.push(Action::BackIn, now);
    let rect = rect.scaled(1.0 - 0.03 * push);
    let parts = parts(rect, c, share(app, game));
    hub::card(p, t, c, rect, alpha);
    piece(app, p, game, parts.game, (alpha, alpha), now);
    p.foreground();
    words(app, p, t, game, &parts, alpha);
}

/// The words below a game that turns past with the folders.
pub(crate) fn below(app: &App, p: &mut Painter, t: &Theme, c: f32, at: (f32, f32), alpha: f32) {
    let row = Rect::new(at.0 - 90.0 * c, at.1, 180.0 * c, 20.0 * c);
    verb(app, p, t, 1.25 * c, row, true, alpha);
}

/// The sign on a small one, so nobody takes it for a folder.
pub(crate) fn badge(p: &mut Painter, t: &Theme, k: f32, (x, y): (f32, f32), alpha: f32) {
    let disc = Rect::new(x - 9.0 * k, y - 9.0 * k, 18.0 * k, 18.0 * k);
    p.soft(disc.offset(0.0, 1.2 * k), 9.0 * k, 2.0 * k, Color::BLACK.alpha(0.24 * alpha));
    p.fill(disc, 9.0 * k, t.panel.alpha(t.panel.0[3] * alpha));
    p.icon(&data::LINE_PLAY, disc.inset(4.2 * k), t.accent.alpha(alpha));
}

impl App {
    /// The game that a press brings back: the one in the console, or else the last one that was
    /// played and is still in the library.
    pub(crate) fn quick_game(&self) -> Option<usize> {
        if !self.prefs.quick_resume {
            return None;
        }
        self.session_game().or_else(|| self.prefs.recent.iter().find_map(|id| self.index_of(id)))
    }

    /// Whether the last game is what is chosen on the first page.
    pub(crate) fn holds_quick(&self) -> bool {
        self.quick.chosen && !self.inside && self.quick_game().is_some()
    }

    /// The same while that page shows.
    pub(crate) fn is_quick(&self) -> bool {
        self.holds_quick() && self.lower_page() == View::Tab(Tab::Home)
    }

    /// Whether a press goes on where the player was. Nobody can promise that for a game that isn't in
    /// the console any more, or that was there before the device restarted.
    fn quick_resumes(&self) -> bool {
        self.session_game().is_some() && !self.fresh()
    }

    /// What a press does, for the large key.
    pub(crate) fn quick_verb(&self) -> &'static str {
        if self.quick_resumes() { "Resume" } else { "Start" }
    }

    /// The line below its name on the upper screen.
    pub(crate) fn quick_line(&self, index: usize) -> String {
        if self.quick_resumes() {
            "Carries on if it is still open".into()
        } else if self.is_out(index) && self.session_game().is_none() {
            self.game_line(index)
        } else {
            "Starts from the beginning".into()
        }
    }

    /// Whether the upper screen shows it as the last game, and not as one of a folder or a room.
    pub(crate) fn shows_quick(&self, index: usize) -> bool {
        self.lower_page() == View::Tab(Tab::Home)
            && matches!(self.panel, Panel::Closed | Panel::Menu(_))
            && self.quick_game() == Some(index)
    }

    /// How much of the light around it has come out.
    pub(crate) fn quick_mark(&mut self, now: f64) -> f32 {
        if self.quick_game().is_none() {
            self.quick.mark = Tween::still(0.0);
            return 0.0;
        }
        let to = f32::from(u8::from(self.is_quick() && self.dock.is_none()));
        let time = self.seconds(0.22);
        self.follow(|app| &mut app.quick.mark, to, time, now)
    }

    /// The buttons go to it.
    pub(crate) fn choose_quick(&mut self, now: f64) {
        if self.is_quick() || self.quick_game().is_none() {
            return self.sound(Sound::Edge);
        }
        self.quick.chosen = true;
        self.forward = false;
        self.show(now);
        self.swap(now);
        self.follow_folder(now, false);
        self.sound(Sound::Move);
    }

    /// The buttons go from it to a folder.
    fn leave_quick(&mut self, button: Button, now: f64) {
        // Back to the folder that they came from, if that is next to it.
        let near = layout::home(self).columns;
        let to = if self.filter < near && button != Button::R1 { self.filter } else { 0 };
        self.choose_folder(to, now);
    }

    /// Buttons on the first page that are about the last game. Returns whether this was one.
    pub(crate) fn quick_button(&mut self, button: Button, now: f64) -> bool {
        use Button::{A, B, Down, L1, L2, Left, R1, R2, Right, Up, Y};
        // Beside the systems it is above them, and everywhere else to the left of the folders.
        let (back, on) = if self.railed() { (Up, Down) } else { (Left, Right) };
        if !self.is_quick() {
            let first = match button {
                B | L1 => self.filter == 0,
                _ if button == back && self.railed() => self.filter == 0,
                _ if button == back => self.filter < layout::home(self).columns,
                _ => false,
            };
            if first && self.quick_game().is_some() {
                self.choose_quick(now);
                return true;
            }
            return false;
        }
        match button {
            A => self.quick_play(now),
            Y => self.quick_details(now),
            R1 => self.leave_quick(button, now),
            _ if button == on => self.leave_quick(button, now),
            Up | Down => self.leave_list(button),
            Left | Right | B | L1 | L2 | R2 => self.sound(Sound::Edge),
            _ => return false,
        }
        true
    }

    /// A finger on the card. The large game comes out of its folder first if it wasn't chosen yet.
    pub(crate) fn quick_tap(&mut self, now: f64) {
        let here = self.lower_page() == View::Tab(Tab::Home);
        if here && !self.is_quick() && !self.quick_resumes() && self.quick_game().is_some() {
            self.choose_quick(now);
            if !self.prefs.reduced_motion {
                self.quick.due = Some((now + COMES, now + COMES + WAITS));
                return self.animate(now, COMES + 0.05);
            }
        }
        self.quick_play(now);
    }

    /// One press: a game in the console goes on, and any other one goes in.
    pub(crate) fn quick_play(&mut self, now: f64) {
        self.quick.due = None;
        if self.session_game().is_some() {
            return self.resume(now);
        }
        if !self.apps_ready && self.quick_game().is_some() {
            // Right after the start. It goes in as soon as Cartigan knows the emulators.
            self.quick.due = Some((now, now + WAITS));
            return self.animate(now, WAITS + 0.05);
        }
        self.quick_start(now);
    }

    fn quick_start(&mut self, now: f64) {
        self.quick.due = None;
        let Some(game) = self.quick_game() else { return self.sound(Sound::Edge) };
        // Everything about a start is about the chosen game of the open folder. The page stays the
        // first one, so the way back leads there.
        let id = self.games[game].id.clone();
        self.filter = self.place_of(&Filter::All);
        self.apply_filter(Some(&id), now);
        self.play(now);
    }

    /// Its own page.
    fn quick_details(&mut self, now: f64) {
        let Some(game) = self.quick_game() else { return self.sound(Sound::Edge) };
        let id = self.games[game].id.clone();
        self.reveal(&Filter::All, &id, now);
        self.inspect(now);
    }

    /// Something else was pressed, or another page came.
    pub(crate) fn forget_quick(&mut self) {
        self.quick.due = None;
    }

    pub(crate) fn keep_quick(&mut self, now: f64) {
        let Some((_, until)) = self.quick.due.filter(|(due, _)| now >= *due) else { return };
        if self.view != View::Tab(Tab::Home) || self.panel != Panel::Closed || !self.is_quick() {
            return self.forget_quick();
        }
        if self.apps_ready || now >= until {
            self.quick_start(now);
        }
    }

    /// How far a finger can pull the folders to the right.
    pub(crate) fn quick_room(&self) -> f32 {
        lines(self) as f32
    }
}

#[cfg(test)]
mod tests {
    use cartigan_core::game::Game;

    use super::*;
    use crate::app::{AppEntry, Effect, Screen, Touch};
    use crate::prefs::{Face, Prefs, Ritual, Session};
    use crate::text::Fonts;

    /// The size of the only screen, or else that of the lower one.
    type Size = (Option<(f32, f32)>, (f32, f32));

    /// The Thor, a small pair, and single screens that are wide, squarer, square and tall.
    const SCREENS: [Size; 7] = [
        (None, (1240.0, 1080.0)),
        (None, (640.0, 480.0)),
        (Some((1920.0, 1080.0)), (0.0, 0.0)),
        (Some((1280.0, 960.0)), (0.0, 0.0)),
        (Some((640.0, 480.0)), (0.0, 0.0)),
        (Some((720.0, 720.0)), (0.0, 0.0)),
        (Some((1080.0, 2400.0)), (0.0, 0.0)),
    ];

    fn cartigan(prefs: Prefs, (alone, size): Size) -> App {
        let prefs = Prefs { recent: vec!["gone".into(), "7".into(), "3".into()], ..prefs };
        let mut app = App::new(Prefs { ritual: Ritual::Off, ..prefs }, Fonts::new(None));
        match alone {
            Some(_) => app.stand_alone(alone),
            None => app.resize(Screen::Lower, size.0, size.1),
        }
        app.set_apps(
            vec![AppEntry { package: "com.retroarch.aarch64".into(), ..AppEntry::default() }],
            0.0,
        );
        let games = (0..24).map(|at| Game {
            id: at.to_string(),
            title: format!("The Long Name of Game {at}"),
            system: ["GBA", "NDS", "PSP", "PS1", "N64", "GBC", "SNES", "Switch"][at % 8].into(),
            uri: format!("uri-{at}"),
            ..Game::default()
        });
        app.set_games(games.collect(), 0.0);
        app
    }

    /// What was started, and whether it was to go on.
    fn started(app: &mut App, now: f64) -> Vec<(String, bool)> {
        let mut found = Vec::new();
        for _ in 0..4 {
            for effect in app.take_effects() {
                match effect {
                    Effect::Check { launch, .. } => app.checked(launch, None, now),
                    Effect::Launch { launch, uri, resume, .. } => {
                        app.started(launch);
                        found.push((uri, resume));
                    }
                    _ => {}
                }
            }
        }
        found
    }

    fn press(app: &mut App, button: Button, now: f64) {
        app.button(button, now);
        app.button_up(button, now);
    }

    fn run(app: &mut App, from: f64, seconds: f64) {
        (0..=(seconds * 60.0) as usize).for_each(|frame| app.tick(from + frame as f64 / 60.0));
    }

    fn ways() -> impl Iterator<Item = (Face, usize, Size)> {
        let faces = [(Face::Tiles, 0), (Face::Carousel, 0), (Face::Together, 0)];
        let sizes = (1..=5).map(|rows| (Face::Tiles, rows));
        let looks: Vec<_> = faces.into_iter().chain(sizes).collect();
        SCREENS.into_iter().flat_map(move |screen| {
            looks.clone().into_iter().map(move |(face, rows)| (face, rows, screen))
        })
    }

    #[test]
    fn the_last_game_is_one_press_away_on_every_screen() {
        for (face, folder_rows, screen) in ways() {
            let own = format!("{face:?} {folder_rows} {screen:?}");
            let prefs = Prefs { face, folder_rows, ..Prefs::default() };
            let mut app = cartigan(prefs, screen);
            assert!(app.is_quick() && app.piece == stage::Piece::Game(app.quick_game().unwrap()));
            press(&mut app, Button::A, 1.0);
            assert_eq!(started(&mut app, 1.0), [("uri-7".to_owned(), false)], "{own}");
            assert_eq!(app.view, View::Playing);
            // It waits in the console, and goes on from there.
            app.home(20.0);
            app.home(21.0);
            assert!(app.is_quick(), "{own}");
            press(&mut app, Button::A, 22.0);
            assert_eq!(started(&mut app, 22.0), [("uri-7".to_owned(), true)], "{own}");
        }
    }

    #[test]
    fn a_finger_starts_it_with_one_tap_from_anywhere_on_the_page() {
        for (face, folder_rows, screen) in ways() {
            let own = format!("{face:?} {folder_rows} {screen:?}");
            let prefs = Prefs { face, folder_rows, ..Prefs::default() };
            for elsewhere in [false, true] {
                let mut app = cartigan(prefs.clone(), screen);
                run(&mut app, 0.0, 1.0);
                if elsewhere {
                    let on = if app.railed() { Button::Down } else { Button::Right };
                    press(&mut app, on, 1.0);
                    assert!(!app.is_quick());
                    run(&mut app, 1.0, 1.0);
                }
                let Some(rect) = place(&app, 2.0).filter(|rect| rect.w > 40.0) else {
                    // Beside the systems it has no page of its own then, and a large folder covers it.
                    assert!(elsewhere && (app.railed() || folder_rows == 1), "{own}");
                    continue;
                };
                let (x, y) = rect.center();
                let y = if app.is_carousel() { y - 0.2 * rect.h } else { y };
                let x = if app.is_carousel() { x - 0.2 * rect.w } else { x };
                app.touch(Screen::Lower, Touch::Down, x, y, 2.0);
                app.touch(Screen::Lower, Touch::Up, x, y, 2.05);
                run(&mut app, 2.05, 1.0);
                assert_eq!(started(&mut app, 3.1), [("uri-7".to_owned(), false)], "{own}");
            }
        }
    }

    #[test]
    fn every_button_finds_the_way_to_it_and_back() {
        for (face, folder_rows, screen) in ways() {
            let mut app = cartigan(Prefs { face, folder_rows, ..Prefs::default() }, screen);
            let (back, on) = if app.railed() {
                (Button::Up, Button::Down)
            } else {
                (Button::Left, Button::Right)
            };
            press(&mut app, on, 1.0);
            assert!(!app.is_quick() && app.filter == 0);
            press(&mut app, on, 2.0);
            assert!(app.filter > 0);
            press(&mut app, Button::B, 3.0);
            assert!(app.filter == 0 && !app.is_quick());
            press(&mut app, Button::B, 4.0);
            assert!(app.is_quick());
            press(&mut app, back, 5.0);
            assert!(app.is_quick(), "there is nothing before it");
            // Above the systems are the bubbles, as they always were.
            assert_eq!(app.dock.take().is_some(), app.railed());
            press(&mut app, on, 6.0);
            press(&mut app, back, 7.0);
            assert!(app.is_quick());
            // A folder still opens with A, and closing it leads back to that folder.
            press(&mut app, on, 8.0);
            assert!(!app.is_quick(), "{face:?} {folder_rows} {screen:?}");
            press(&mut app, Button::A, 9.0);
            assert_eq!(app.view, View::Tab(Tab::Collection));
            press(&mut app, Button::B, 10.0);
            assert!(app.view == View::Tab(Tab::Home) && !app.is_quick());
        }
    }

    #[test]
    fn without_a_last_game_or_switched_off_the_page_is_as_it_was() {
        for (face, folder_rows, screen) in ways() {
            let look = Prefs { face, folder_rows, ..Prefs::default() };
            let mut off = cartigan(Prefs { quick_resume: false, ..look.clone() }, screen);
            assert_eq!((lines(&off), off.rail.at(0.0), off.is_quick()), (0, 0.0, false));
            assert_eq!(off.piece, stage::Piece::Folder(0));
            press(&mut off, Button::A, 1.0);
            assert_eq!(off.view, View::Tab(Tab::Collection));
            let mut new = cartigan(look, screen);
            new.prefs.recent.clear();
            assert_eq!((lines(&new), new.quick_game()), (0, None));
            assert_eq!(new.quick_mark(1.0), 0.0, "its folder has the light at once");
        }
    }

    #[test]
    fn no_word_promises_more_than_a_press_does() {
        let mut app = cartigan(Prefs::default(), SCREENS[0]);
        let game = app.quick_game().unwrap();
        assert_eq!(
            (app.quick_verb(), &*app.quick_line(game)),
            ("Start", "Starts from the beginning")
        );
        press(&mut app, Button::A, 1.0);
        started(&mut app, 1.0);
        app.home(9.0);
        assert_eq!(
            (app.quick_verb(), &*app.quick_line(game)),
            ("Resume", "Carries on if it is still open")
        );
        // Nothing runs any more after a restart of the device.
        let old = Session {
            boot: app.prefs.session.as_ref().unwrap().boot + 1,
            ..app.prefs.session.clone().unwrap()
        };
        app.prefs.session = Some(old);
        assert_eq!(
            (app.quick_verb(), &*app.quick_line(game)),
            ("Start", "Starts from the beginning")
        );
        // Out of the console it is still the last one, but it starts over.
        app.put_away(12.0);
        assert_eq!((app.quick_game(), app.quick_verb()), (Some(game), "Start"));
    }

    #[test]
    fn a_press_right_after_the_start_waits_for_the_emulators() {
        let mut app = cartigan(Prefs::default(), SCREENS[0]);
        app.apps_ready = false;
        press(&mut app, Button::A, 1.0);
        run(&mut app, 1.0, 1.0);
        assert!(started(&mut app, 2.0).is_empty() && app.toast().is_none());
        app.apps_ready = true;
        app.tick(2.1);
        assert_eq!(started(&mut app, 2.1).len(), 1);
        // Any other button takes it back, and it doesn't wait forever.
        let mut app = cartigan(Prefs::default(), SCREENS[0]);
        app.apps_ready = false;
        press(&mut app, Button::A, 1.0);
        press(&mut app, Button::Right, 1.2);
        app.apps_ready = true;
        run(&mut app, 1.3, 4.0);
        assert!(started(&mut app, 6.0).is_empty());
        app.apps_ready = false;
        press(&mut app, Button::Left, 7.0);
        press(&mut app, Button::A, 8.0);
        run(&mut app, 8.0, 4.0);
        assert!(started(&mut app, 12.0).is_empty() && app.toast().is_some());
    }

    #[test]
    fn a_game_taken_back_leads_to_the_card_again() {
        let mut app = cartigan(Prefs::default(), SCREENS[0]);
        app.prefs.ritual = Ritual::Full;
        press(&mut app, Button::A, 1.0);
        assert!(matches!(app.view, View::Ritual { .. }));
        press(&mut app, Button::B, 1.5);
        assert!(app.is_quick() && app.view == View::Tab(Tab::Home));
        assert!(started(&mut app, 1.5).is_empty() && app.prefs.session.is_none());
    }

    #[test]
    fn its_words_stay_on_the_card() {
        for (face, folder_rows, screen) in ways() {
            let app = cartigan(Prefs { face, folder_rows, ..Prefs::default() }, screen);
            if app.is_carousel() {
                continue;
            }
            let (page, c) = (layout::home(&app), layout::lower(&app));
            let rect =
                if app.railed() { pane(&app) } else { on_page(&app, &page, app.rail.at(9.0)) };
            let (w, h) = app.size(Screen::Lower);
            let own = format!("{face:?} {folder_rows} {screen:?} {rect:?}");
            assert!(rect.x >= 0.0 && rect.x + rect.w <= w && rect.y + rect.h <= h, "{own}");
            for share in [0.7, 1.0, 1.1] {
                let Parts { k, game, words, centered } = parts(rect, c, share);
                let long = app.fonts.width((11.4 * k).round(), "Start again") + 15.0 * k;
                assert!(long <= words.w + 1.0, "{own}: {long} in {}", words.w);
                assert!(
                    words.x + words.w <= rect.x + rect.w
                        && words.y + words.h <= rect.y + rect.h + 0.5
                );
                let ((x, y), size) = game;
                assert!(size > 0.3 * rect.w.min(rect.h), "{own}: {size}");
                assert!(y - size / 2.0 >= rect.y && y + size / 2.0 <= rect.y + rect.h, "{own}");
                assert!(centered || x + share * size / 2.0 < words.x, "{own}");
            }
        }
    }
}

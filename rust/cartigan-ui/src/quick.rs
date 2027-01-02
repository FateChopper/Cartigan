//! Quick resume: the last game has a folder of its own before all others, one press away.
//!
//! A game that is still in the console goes on. Any other one starts from its beginning, and every
//! word here says which of the two it will be.

use crate::app::{App, Button, Filter, Panel, Tab, View};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::home;
use crate::hub;
use crate::layout::{self, Action};
use crate::paint::{Align, Painter};
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage;
use crate::theme::{Color, Theme};

/// Seconds that the large game gets to come out of its folder before it goes in.
const COMES: f64 = stage::TO_GAME;
/// How long a press waits for Android's list of apps right after the start.
const WAITS: f64 = 3.0;
/// The folder of the last game, wherever the number of a folder is asked for.
pub(crate) const LAST: usize = usize::MAX;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Quick {
    /// The buttons are on it and not on another folder. Only counts while there is a last game.
    pub chosen: bool,
    /// It was pressed, and the game goes in at the first of these times. If Cartigan doesn't know the
    /// emulators yet, it waits for them until the second one.
    due: Option<(f64, f64)>,
}

impl Default for Quick {
    fn default() -> Self {
        Self { chosen: true, due: None }
    }
}

/// What is on the front of its folder.
pub(crate) fn sign() -> &'static Skin {
    &data::LINE_PLAY
}

/// Where a finger finds it, if it shows and isn't one of the folders on a grid.
pub(crate) fn place(app: &App, now: f64) -> Option<Rect> {
    app.quick_game()?;
    // The systems stay beside an open folder, and its bubble with them.
    let open = app.railed() && app.inside;
    if app.lower_page() != View::Tab(Tab::Home) && !open {
        return None;
    }
    let (page, scroll) = (layout::home(app), app.rail.at(now));
    if app.railed() {
        if app.is_quick() {
            return Some(pane(app));
        }
        let above = page.area.y + page.pad - (1.0 + scroll) * page.cell.1;
        let bubble = Rect::new(page.area.x, above, page.area.w, page.cell.1);
        return Some(bubble.intersect(&page.area)).filter(|rect| rect.h > 0.0);
    }
    if let Some(blade) = crate::console::last_place(app, scroll) {
        return Some(blade);
    }
    // Folders further away than that aren't drawn.
    if app.is_carousel() && (scroll + 1.0).abs() < 2.9 {
        let ((x, y), wide) = home::turned_to(app, &page, -1.0, scroll);
        return Some(Rect::new(x - 0.46 * wide, y - 0.46 * wide, 0.92 * wide, 0.92 * wide));
    }
    None
}

/// Beside the systems it has the room of the games.
fn pane(app: &App) -> Rect {
    let (tray, c) = (layout::tray(app), layout::lower(app));
    Rect::new(tray.x + 18.0 * c, tray.y + 8.0 * c, tray.w - 30.0 * c, tray.h - 18.0 * c)
}

/// The middle of its folder in that room and how wide it is, and the size of the words below it.
fn stands(rect: Rect, c: f32) -> (((f32, f32), f32), f32) {
    let k = (rect.h / 210.0).clamp(0.72 * c, 1.5 * c);
    // Its game looks out above, and its name and what a press does are below.
    let wide = (0.62 * rect.w).min((rect.h - 58.0 * k) / 0.84);
    let top = rect.y + (rect.h - 0.84 * wide - 58.0 * k) / 2.0;
    (((rect.center().0, top + 0.52 * wide), wide), k)
}

/// The sign and the word of what a press does.
fn verb(app: &App, p: &mut Painter, t: &Theme, k: f32, row: Rect, alpha: f32) {
    let (px, side) = (11.4 * k, 11.0 * k);
    let word = app.quick_word();
    let long = p.fonts.width(px.round(), word);
    let left = row.center().0 - (side + 4.0 * k + long) / 2.0;
    let ink = t.accent.alpha(alpha);
    p.icon(sign(), Rect::new(left, row.center().1 - side / 2.0, side, side), ink);
    let room = Rect::new(left + side + 4.0 * k, row.y, long + 2.0 * k, row.h);
    p.text_fit(px, room, Align::Left, ink, word);
}

/// The page of its folder beside the systems.
pub(crate) fn beside(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let Some(game) = app.quick_game() else { return };
    let (shift, alpha) = app.arrival(0.0, now);
    let ((at, wide), k) = stands(pane(app).offset(0.0, 26.0 * shift * c), c);
    let push = app.push(Action::BackIn, now);
    home::standing(app, p, t, c, LAST, (at, wide * (1.0 - 0.05 * push)), (alpha, alpha), now);
    p.foreground();
    let room = pane(app);
    let line = Rect::new(room.x, at.1 + 0.36 * wide, room.w, 24.0 * k);
    let name = app.names[game].clone();
    if app.is_alone() && !p.is_paper() {
        // A wallpaper of a big theme goes on behind it there.
        let long = p.fonts.width((17.0 * k).round(), &name).min(line.w);
        let ends = (line.y - 5.0 * k, line.y + 52.0 * k);
        hub::label(p, t, k, (line.center().0, long.max(90.0 * k)), ends, alpha);
    }
    p.text_fit(17.0 * k, line, Align::Center, t.ink.alpha(alpha), &name);
    verb(app, p, t, 1.15 * k, line.offset(0.0, 25.0 * k), alpha);
}

/// The words below its folder while that is the large one.
pub(crate) fn below(app: &App, p: &mut Painter, t: &Theme, c: f32, at: (f32, f32), alpha: f32) {
    let row = Rect::new(at.0 - 90.0 * c, at.1, 180.0 * c, 20.0 * c);
    let k = 1.25 * c;
    if app.is_alone() {
        // A wallpaper of a big theme goes on behind it there.
        let long = p.fonts.width((11.4 * k).round(), app.quick_word()) + 15.0 * k;
        hub::tag(p, t, k, row, long, alpha);
    }
    verb(app, p, t, k, row, alpha);
}

/// Where other folders tell how many games they have, this one tells that its game is only paused.
/// `at` is the upper right corner.
pub(crate) fn badge(app: &App, p: &mut Painter, t: &Theme, k: f32, at: (f32, f32), alpha: f32) {
    if !app.quick_resumes() {
        return;
    }
    let disc = Rect::new(at.0 - 20.0 * k, at.1 - k, 20.0 * k, 20.0 * k);
    p.soft(disc.offset(0.0, 1.2 * k), 10.0 * k, 2.0 * k, Color::BLACK.alpha(0.24 * alpha));
    p.fill(disc, 10.0 * k, t.accent.alpha(alpha));
    for x in [6.4, 11.2] {
        let bar = Rect::new(disc.x + x * k, disc.y + 6.0 * k, 2.4 * k, 8.0 * k);
        p.fill(bar, 1.2 * k, t.on_accent.alpha(alpha));
    }
}

impl App {
    /// The game that a press brings back: the one in the console, or else the last one that was
    /// played and is still in the library.
    pub(crate) fn quick_game(&self) -> Option<usize> {
        // A pinned game stays on Home even with quick resume off.
        if !self.prefs.quick_resume {
            return self.pinned_game();
        }
        self.session_game()
            .or_else(|| self.shelf.others().iter().find_map(|session| self.index_of(&session.id)))
            .or_else(|| self.pinned_game())
            .or_else(|| self.prefs.recent.iter().find_map(|id| self.index_of(id)))
    }

    /// The game pinned to Home, while it is in the library.
    pub(crate) fn pinned_game(&self) -> Option<usize> {
        self.index_of(self.prefs.pinned.as_deref()?)
    }

    /// Pins a game to Home, or lets it go again.
    pub(crate) fn toggle_pin(&mut self, id: String, now: f64) {
        if self.prefs.pinned.as_ref() == Some(&id) {
            self.prefs.pinned = None;
            self.say("Unpinned. Home shows the last game again.", now);
        } else {
            self.prefs.pinned = Some(id);
            self.say("Pinned. It's one press away on Home.", now);
        }
        self.save();
        self.sound(Sound::Toggle);
        self.animate(now, 0.05);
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
    pub(crate) fn quick_resumes(&self) -> bool {
        (self.session_game().is_some() || !self.shelf.others().is_empty()) && !self.fresh()
    }

    /// What a press does, for the large key.
    pub(crate) fn quick_verb(&self) -> &'static str {
        if self.quick_resumes() { "Resume" } else { "Start" }
    }

    /// The same beside its name, where there is room for more.
    pub(crate) fn quick_word(&self) -> &'static str {
        match self.quick_game() {
            _ if self.quick_resumes() => "Resume",
            Some(game) if self.pinned_game() == Some(game) => "Start",
            _ => "Start again",
        }
    }

    /// Its system among the folders, if that has one. Its folder has the same color.
    pub(crate) fn quick_system(&self) -> usize {
        let system = self.quick_game().map(|game| &self.games[game].system);
        let own = |filter: &Filter| matches!(filter, Filter::System(name) if Some(name) == system);
        self.filters.iter().position(own).unwrap_or(LAST)
    }

    /// How many places on the grid of folders come before the first of them.
    fn quick_places(&self) -> usize {
        usize::from(!self.railed() && !self.is_carousel() && self.quick_game().is_some())
    }

    /// How many folders the first page has, with that of the last game if it is on the same grid.
    pub(crate) fn home_count(&self) -> usize {
        self.filters.len() + self.quick_places()
    }

    /// The place of a folder among them.
    pub(crate) fn place_on_home(&self, folder: usize) -> usize {
        folder + self.quick_places()
    }

    /// The place of the chosen one.
    pub(crate) fn home_place(&self) -> usize {
        match self.quick_places() {
            0 => self.filter,
            _ if self.holds_quick() => 0,
            before => self.filter + before,
        }
    }

    /// The folder at a place, or nothing for that of the last game.
    pub(crate) fn home_folder(&self, place: usize) -> Option<usize> {
        place.checked_sub(self.quick_places())
    }

    pub(crate) fn choose_place(&mut self, place: usize, now: f64) {
        match self.home_folder(place) {
            Some(folder) => self.choose_folder(folder, now),
            None => self.choose_quick(now),
        }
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

    /// The buttons go to it.
    pub(crate) fn choose_quick(&mut self, now: f64) {
        if self.is_quick() || self.quick_game().is_none() {
            return self.sound(Sound::Edge);
        }
        self.glide(self.home_place(), now);
        self.quick.chosen = true;
        self.forward = false;
        self.show(now);
        self.swap(now);
        self.follow_folder(now, false);
        self.sound(Sound::Move);
    }

    /// Buttons on the first page that are about the last game. Returns whether this was one.
    pub(crate) fn quick_button(&mut self, button: Button, now: f64) -> bool {
        use Button::{A, B, Down, L1, L2, Left, R1, R2, Right, Up, Y};
        // Beside the systems it is above them. A page that turns past has it on the left, and on a
        // grid the buttons go the way they point, as with every folder.
        let (back, on) = if self.railed() { (Up, Down) } else { (Left, Right) };
        let grid = self.quick_places() > 0;
        if !self.is_quick() {
            let back = matches!(button, B | L1) || button == back && !grid;
            if back && self.filter == 0 && self.quick_game().is_some() {
                self.choose_quick(now);
                return true;
            }
            return false;
        }
        match button {
            A => self.quick_play(now),
            Y => self.quick_details(now),
            Up | Down | Left | Right | R1 if grid => return false,
            R1 => self.choose_folder(0, now),
            _ if button == on => self.choose_folder(0, now),
            Up | Down => self.leave_list(button),
            Left | Right | B | L1 | L2 | R2 => self.sound(Sound::Edge),
            _ => return false,
        }
        true
    }

    /// A finger on its folder. The large game comes out of its folder first if it wasn't chosen yet.
    pub(crate) fn quick_tap(&mut self, now: f64) {
        if self.railed() && self.inside {
            // As with every other bubble, the open folder closes and this one has the light.
            self.close_folder(now);
            return self.choose_quick(now);
        }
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
        if let Some(id) = self.shelf.others().first().map(|session| session.id.clone()) {
            return self.resume_waiting(&id, now);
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

    /// How far a finger can pull the folders back to it where it isn't on their grid.
    pub(crate) fn quick_room(&self) -> f32 {
        f32::from(u8::from(self.quick_game().is_some() && self.quick_places() == 0))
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

    /// Where its folder shows, on whichever kind of page.
    fn seen(app: &App, now: f64) -> Option<Rect> {
        place(app, now).or_else(|| {
            let page = layout::home(app);
            Some(page.rect(0, app.rail.at(now)).intersect(&page.area)).filter(|rect| rect.w > 0.0)
        })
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
                let Some(rect) = seen(&app, 2.0).filter(|rect| rect.w > 40.0) else {
                    // One folder at a time leaves no room for another.
                    assert!(elsewhere && folder_rows == 1, "{own}");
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
            let own = format!("{face:?} {folder_rows} {screen:?}");
            let mut app = cartigan(Prefs { face, folder_rows, ..Prefs::default() }, screen);
            let (back, on) = if app.railed() {
                (Button::Up, Button::Down)
            } else {
                (Button::Left, Button::Right)
            };
            app.choose_folder(0, 1.0);
            assert!(!app.is_quick() && app.filter == 0, "{own}");
            press(&mut app, on, 2.0);
            assert!(app.filter > 0, "{own}");
            press(&mut app, Button::B, 3.0);
            assert!(app.filter == 0 && !app.is_quick());
            press(&mut app, Button::B, 4.0);
            assert!(app.is_quick());
            press(&mut app, back, 5.0);
            assert!(app.is_quick(), "there is nothing before it");
            // Above the systems are the bubbles, as they always were.
            assert_eq!(app.dock.take().is_some(), app.railed());
            press(&mut app, on, 6.0);
            assert!(!app.is_quick(), "{own}");
            press(&mut app, back, 7.0);
            assert!(app.is_quick(), "{own}");
            // A folder still opens with A, and closing it leads back to that folder.
            press(&mut app, on, 8.0);
            let folder = app.filter;
            press(&mut app, Button::A, 9.0);
            assert_eq!(app.view, View::Tab(Tab::Collection));
            press(&mut app, Button::B, 10.0);
            assert!(app.view == View::Tab(Tab::Home) && !app.is_quick() && app.filter == folder);
        }
    }

    #[test]
    fn a_page_further_counts_from_its_folder_and_back_to_it() {
        let mut app = cartigan(Prefs { face: Face::Tiles, ..Prefs::default() }, SCREENS[0]);
        let home = layout::home(&app);
        let page = (home.columns * (home.visible as usize).max(3)).min(app.home_count() - 1);
        press(&mut app, Button::R1, 1.0);
        assert_eq!(app.home_place(), page);
        press(&mut app, Button::L1, 2.0);
        assert!(app.is_quick());
    }

    #[test]
    fn a_tap_on_the_first_folder_chooses_it_before_it_opens() {
        let mut app = cartigan(Prefs { face: Face::Tiles, ..Prefs::default() }, SCREENS[0]);
        assert!(app.is_quick() && app.filter == 0);
        app.act(Action::Folder(0), 1.0);
        assert!(!app.is_quick() && !app.inside && app.filter == 0);
        app.act(Action::Folder(0), 2.0);
        assert!(app.inside);
    }

    #[test]
    fn its_bubble_closes_an_open_folder() {
        let mut app = cartigan(Prefs { face: Face::Together, ..Prefs::default() }, SCREENS[0]);
        app.choose_folder(0, 1.0);
        press(&mut app, Button::A, 2.0);
        run(&mut app, 2.0, 1.0);
        assert!(app.inside);
        let (x, y) = place(&app, 3.0).expect("a bubble").center();
        app.touch(Screen::Lower, Touch::Down, x, y, 3.0);
        app.touch(Screen::Lower, Touch::Up, x, y, 3.05);
        run(&mut app, 3.05, 2.0);
        assert!(app.is_quick() && !app.inside && started(&mut app, 5.1).is_empty());
    }

    #[test]
    fn no_finger_finds_it_where_a_page_that_turns_does_not_draw_it() {
        let mut app = cartigan(Prefs { face: Face::Carousel, ..Prefs::default() }, SCREENS[0]);
        app.choose_folder(0, 1.0);
        assert!(place(&app, 3.0).is_some());
        app.choose_folder(2, 3.0);
        assert!(place(&app, 5.0).is_none());
    }

    #[test]
    fn on_a_grid_the_buttons_go_the_way_they_point() {
        let mut app = cartigan(Prefs { face: Face::Tiles, ..Prefs::default() }, SCREENS[0]);
        assert_eq!((layout::home(&app).columns, app.home_place()), (2, 0));
        for (step, (button, place)) in
            [(Button::Down, 1), (Button::Right, 3), (Button::Up, 2), (Button::Left, 0)]
                .into_iter()
                .enumerate()
        {
            press(&mut app, button, 1.0 + step as f64);
            assert_eq!(app.home_place(), place, "{button:?}");
            assert_eq!(app.is_quick(), place == 0);
        }
        // Every folder has a place, and the last one can be seen.
        let last = app.filters.len() - 1;
        app.choose_folder(last, 9.0);
        let (page, place) = (layout::home(&app), app.home_place());
        assert_eq!((place, app.home_folder(place)), (app.home_count() - 1, Some(last)));
        let cell = page.rect(place, app.rail.target());
        assert!(cell.x + cell.w <= page.area.x + page.area.w + 1.0);
    }

    #[test]
    fn without_a_last_game_or_switched_off_the_page_is_as_it_was() {
        for (face, folder_rows, screen) in ways() {
            let look = Prefs { face, folder_rows, ..Prefs::default() };
            let mut off = cartigan(Prefs { quick_resume: false, ..look.clone() }, screen);
            assert_eq!((off.home_count(), off.home_place()), (off.filters.len(), 0));
            assert_eq!((off.quick_room(), off.rail.at(0.0), off.is_quick()), (0.0, 0.0, false));
            assert_eq!(off.piece, stage::Piece::Folder(0));
            press(&mut off, Button::A, 1.0);
            assert_eq!(off.view, View::Tab(Tab::Collection));
            let mut new = cartigan(look, screen);
            new.prefs.recent.clear();
            assert_eq!((new.home_count(), new.quick_game()), (new.filters.len(), None));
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
    fn a_game_taken_back_leads_to_its_folder_again() {
        let mut app = cartigan(Prefs::default(), SCREENS[0]);
        app.prefs.ritual = Ritual::Full;
        press(&mut app, Button::A, 1.0);
        assert!(matches!(app.view, View::Ritual { .. }));
        press(&mut app, Button::B, 1.5);
        assert!(app.is_quick() && app.view == View::Tab(Tab::Home));
        assert!(started(&mut app, 1.5).is_empty() && app.prefs.session.is_none());
    }

    #[test]
    fn its_folder_and_words_have_their_room_on_every_screen() {
        for (face, folder_rows, screen) in ways() {
            let app = cartigan(Prefs { face, folder_rows, ..Prefs::default() }, screen);
            let own = format!("{face:?} {folder_rows} {screen:?}");
            let (w, h) = app.size(Screen::Lower);
            let rect = seen(&app, 9.0).expect("a place");
            assert!(rect.x >= 0.0 && rect.x + rect.w <= w + 0.5, "{own}: {rect:?}");
            assert!(rect.y >= 0.0 && rect.y + rect.h <= h + 0.5, "{own}: {rect:?}");
            if app.railed() {
                let c = layout::lower(&app);
                let (((_, y), wide), k) = stands(rect, c);
                // The game above it, the folder, its name and what a press does.
                assert!(y - 0.52 * wide >= rect.y - 0.5, "{own}");
                assert!(y + 0.36 * wide + 49.0 * k <= rect.y + rect.h + 0.5, "{own}");
                assert!(wide > 0.4 * rect.w.min(rect.h), "{own}: {wide}");
            } else if !app.is_carousel() {
                let whole = layout::home(&app).rect(0, app.rail.at(9.0));
                assert!((whole.w - rect.w).abs() < 0.5, "{own}: it shows as a whole");
            }
        }
    }

    #[test]
    fn its_folder_has_the_color_of_its_system() {
        let mut app = cartigan(Prefs::default(), SCREENS[0]);
        let game = app.quick_game().unwrap();
        let system = Filter::System(app.games[game].system.clone());
        let place = app.place_of(&system);
        assert!(app.filters[place] == system);
        assert_eq!(app.folder_color(LAST), app.folder_color(place));
        assert_eq!(app.folder_carts(LAST), [stage::Cart::Game(game)]);
        // A system without a folder still has a color.
        app.filters.retain(|filter| *filter != system);
        assert_eq!(app.quick_system(), LAST);
        app.folder_color(LAST);
    }

    #[test]
    fn a_pinned_game_is_one_press_away_until_it_is_unpinned() {
        let mut app = cartigan(Prefs { quick_resume: false, ..Prefs::default() }, SCREENS[0]);
        assert_eq!(app.quick_game(), None);
        app.toggle_pin("12".into(), 1.0);
        assert!(!app.prefs.quick_resume, "the player's choice stays");
        assert_eq!(app.quick_game(), app.index_of("12"), "a pin shows on Home anyway");
        assert_eq!(app.quick_word(), "Start");
        assert!(app.take_effects().iter().any(|effect| matches!(effect, Effect::SavePrefs)));
        let saved = Prefs::parse(&app.prefs.to_json()).unwrap();
        assert_eq!(saved.pinned.as_deref(), Some("12"));
        app.choose_quick(2.0);
        press(&mut app, Button::A, 3.0);
        assert_eq!(started(&mut app, 3.0), [("uri-12".to_owned(), false)]);
        app.toggle_pin("12".into(), 30.0);
        assert_eq!(app.prefs.pinned, None);
        assert_eq!(app.quick_game(), None, "with quick resume off, Home is as it was");
    }

    #[test]
    fn a_pinned_game_that_left_the_library_gives_way_to_the_last_one() {
        let prefs = Prefs { pinned: Some("missing".into()), ..Prefs::default() };
        let app = cartigan(prefs, SCREENS[0]);
        assert_eq!(app.quick_game(), app.index_of("7"));
    }

    /// Opens the first folder from Home and chooses the game after its first one.
    fn game_in_folder(app: &mut App) -> String {
        press(app, Button::A, 1.0);
        assert_eq!(app.view, View::Tab(Tab::Collection));
        press(app, Button::Right, 1.5);
        app.game().expect("a game in the folder").id.clone()
    }

    /// In the game's own menu (Y), moves to the tool with this label and uses it.
    fn use_menu_tool(app: &mut App, label: &str, now: f64) {
        press(app, Button::Y, now);
        assert_eq!(app.view, View::Inspect, "Y opens the game's own menu");
        let tools = app.tools();
        let at = tools
            .iter()
            .position(|tool| app.tool_label(*tool) == label)
            .unwrap_or_else(|| panic!("no {label} in the game's menu"));
        app.tool_selected = at;
        press(app, Button::A, now + 0.5);
    }

    #[test]
    fn a_game_in_a_folder_can_be_pinned_to_home_from_its_own_menu() {
        let mut app = cartigan(Prefs { quick_resume: false, ..Prefs::default() }, SCREENS[0]);
        let id = game_in_folder(&mut app);
        assert_eq!(app.quick_game(), None);
        use_menu_tool(&mut app, "Pin to Home", 2.0);
        assert_eq!(app.prefs.pinned.as_deref(), Some(id.as_str()));
        assert_eq!(app.quick_game(), app.index_of(&id), "the pinned game shows on Home");
        assert!(app.take_effects().iter().any(|effect| matches!(effect, Effect::SavePrefs)));
        // Back in the folder, the same entry now offers to unpin.
        if app.view == View::Inspect {
            press(&mut app, Button::B, 4.0);
        }
        assert_eq!(app.view, View::Tab(Tab::Collection));
        press(&mut app, Button::Y, 4.5);
        let labels: Vec<String> = app.tools().iter().map(|tool| app.tool_label(*tool)).collect();
        assert!(labels.iter().any(|label| label == "Unpin from Home"), "{labels:?}");
        assert!(!labels.iter().any(|label| label == "Pin to Home"), "{labels:?}");
    }

    #[test]
    fn unpin_from_home_in_the_game_menu_lets_the_pinned_game_go() {
        let mut app = cartigan(Prefs { quick_resume: false, ..Prefs::default() }, SCREENS[0]);
        let id = game_in_folder(&mut app);
        app.prefs.pinned = Some(id.clone());
        use_menu_tool(&mut app, "Unpin from Home", 2.0);
        assert_eq!(app.prefs.pinned, None);
        assert_eq!(app.quick_game(), None, "with quick resume off, Home is as it was");
    }

    #[test]
    fn a_pin_from_inside_a_folder_is_still_there_after_a_restart() {
        let mut app = cartigan(Prefs { quick_resume: false, ..Prefs::default() }, SCREENS[0]);
        let id = game_in_folder(&mut app);
        use_menu_tool(&mut app, "Pin to Home", 2.0);
        let saved = Prefs::parse(&app.prefs.to_json()).unwrap();
        assert_eq!(saved.pinned.as_deref(), Some(id.as_str()));
        let again = cartigan(saved, SCREENS[0]);
        assert_eq!(again.prefs.pinned.as_deref(), Some(id.as_str()));
        assert_eq!(again.quick_game(), again.index_of(&id), "Home still shows it after a restart");
    }
}

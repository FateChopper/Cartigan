//! Draws both screens from the current state.
mod lower;
mod upper;
use lower::*;
use upper::*;
pub(crate) use upper::{TITLE, side_room, title};

use std::sync::Arc;

use crate::app::change::is_choice;
use crate::app::{
    App, Button, LibraryState, Menu, Naming, Panel, PlayTool, RITUAL_FULL, Row, SETTINGS, Screen,
    Tab, Tool, View, duration,
};
use crate::art::{Image, Source};
use crate::companion;
use crate::geometry::Rect;
use crate::guide;
use crate::home;
use crate::hub;
use crate::layout::{self, unit};
use crate::lively;
use crate::machines::LONG;
use crate::pace::Cost;
use crate::paint::{Align, Painter, Studio};
use crate::passage::MENU_DIM;
use crate::prefs::{Motion, Progress, Ritual};
use crate::profile;
use crate::rooms;
use crate::scene::{Scene, Wallpaper};
use crate::sheets;
use crate::shelf;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage::{self, Piece};
use crate::text::{self, Weight};
use crate::theme::{Color, NIGHT_INK, NIGHT_MUTED, SHADOW, Theme, ThemeName, VEIL};
use crate::tween::{mix, phase, swing};
use crate::{
    about, ayn, charge, entry, finds, gallery, mixer, notices, saver, stamps, store, tones, typing,
};

use Align::{Center, Left, Right};

impl App {
    /// The size from which letters are titles. On a Thor it is 42 pixels on both screens.
    fn lead(&self, screen: Screen) -> f32 {
        let (own, thor) = match screen {
            Screen::Upper => (layout::upper(self), layout::base((1920.0, 1080.0), screen)),
            Screen::Lower => (layout::lower(self), layout::base((1240.0, 1080.0), screen)),
        };
        text::TITLE * own / thor
    }

    /// Draws one screen into its painter. The painter then holds everything the GPU needs.
    pub fn draw(&mut self, screen: Screen, painter: &mut Painter, now: f64) {
        let (w, h) = self.size(screen);
        painter.begin(w, h);
        painter.fonts.lead = self.lead(screen);
        painter.unit =
            if screen == Screen::Upper { layout::upper(self) } else { layout::lower(self) };
        self.follow_dress(now);
        self.follow_water(now);
        painter.wear(&self.theme());
        if let (Some((stage, _)), Screen::Upper) = (self.stand(), screen) {
            (painter.stage, painter.caption) = (stage, self.caption());
        }
        painter.over_all = self.is_alone() && screen == Screen::Lower;
        if painter.over_all && self.entry.is_some() {
            // One window has the whole animation, and it is on the other half.
            return painter.foreground();
        }
        if saver::draw(self, painter, screen, now) {
            if self.prefs.show_rate {
                rate(self, painter, screen);
            }
            return;
        }
        match screen {
            Screen::Upper => upper(self, painter, now),
            Screen::Lower => lower(self, painter, now),
        }
        if painter.split == usize::MAX {
            painter.foreground();
        }
        self.pass(screen, painter, now);
        let bare = !painter.has_wallpaper() && !painter.over_all;
        if painter.passage.is_some() && bare {
            // Around a page that is still growing.
            self.wallpaper(painter, screen, now);
        }
        let t = self.theme();
        painter.wear(&t);
        let u = if screen == Screen::Upper { layout::upper(self) } else { layout::lower(self) };
        // After the passage from one page to another, so it stays where it is meanwhile.
        if screen == Screen::Lower {
            toast(self, painter, &t, u, now);
        }
        saver::veil(self, painter, now);
        // Below, only where the upper screen belongs to a game.
        if screen == Screen::Upper || self.view == View::Playing {
            notices::banner(self, painter, screen, &t, u, now);
            mixer::bar(self, painter, screen, &t, u, now);
        }
        store::draw(self, painter, screen, now);
        ayn::draw(self, painter, screen, &t, now);
        charge::draw(self, painter, screen, &t, now);
        let covered = entry::draw(self, painter, screen, now);
        let own_light = !self.prefs.same_light && !self.is_alone();
        if screen == Screen::Lower && own_light && self.prefs.lower_light < 100 {
            // The Thor's lower screen is an OLED too, so darker pixels really take less.
            let dark = 1.0 - f32::from(self.prefs.lower_light) / 100.0;
            if !covered {
                painter.above_figures();
            }
            painter.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK.alpha(dark));
        }
        if self.prefs.show_rate {
            rate(self, painter, screen);
        }
    }

    /// The wallpaper. Both screens show the same moment, so they line up.
    fn wallpaper(&mut self, painter: &mut Painter, screen: Screen, now: f64) {
        let theme = self.theme();
        self.wallpaper_in(painter, screen, &theme, false, now);
    }

    /// The wallpaper in the colors of any theme. `night` is for a game, in the dark theme.
    pub(crate) fn wallpaper_in(
        &mut self,
        painter: &mut Painter,
        screen: Screen,
        theme: &Theme,
        night: bool,
        now: f64,
    ) {
        // Where they stand still, they stand like this.
        let moves = self.prefs.waves && !self.prefs.reduced_motion;
        let time = if moves { now } else { 3.2 };
        let lower = screen == Screen::Lower;
        let all = theme.waves;
        let mood = self.mood(now);
        painter.studio = Studio::new(all.sky, all.deep, all.glint, mood);
        if self.wallpaper_now() == Wallpaper::Picture {
            painter.paper = self.paper(screen, theme.name, moves, now);
            if let Some(paper) = &painter.paper {
                // Glass and varnish take on its colors.
                let [ink, ..] = paper.image.inks;
                let sky = all.sky.mix(paper.image.tint, 0.4);
                painter.studio = Studio::new(sky, all.deep.mix(ink, 0.4), all.glint, mood);
                if paper.shown >= 1.0 {
                    return;
                }
            }
        } else {
            self.put_papers_away();
        }
        // Behind a picture too, until it is there.
        let (scene, leaving) = if night {
            (self.night_scene(theme.name, time, now), [None; 2])
        } else {
            self.scenes(lower, time, now)
        };
        let (walk, rings) = self.water(now);
        let beside = self.is_alone() && !self.is_stacked();
        let stirred = |scene: Scene| Scene { walk, rings, beside, ..scene };
        (painter.scene, painter.leaving) =
            (Some(stirred(scene)), leaving.map(|old| old.map(stirred)));
        if !lower && let Some(room) = self.room(time, now) {
            if room.shown < 1.0 {
                painter.room = Some(room);
            } else {
                (painter.scene, painter.leaving) = (Some(room), [None; 2]);
            }
        }
    }
}

/// The pages of the folders stand before the same moving wallpaper as the upper screen.
fn floor(app: &mut App, p: &mut Painter, t: &Theme, now: f64) {
    if app.is_alone() {
        // The scene is there already, but its light falls on the small pieces too. Only a page of
        // its own needs a card.
        app.wallpaper(p, Screen::Lower, now);
        (p.scene, p.leaving, p.paper) = (None, [None; 2], None);
        if app.is_card() {
            // In a tall window its lower corners are below the edge.
            let ((w, h), c) = (p.size, layout::lower(app));
            let below = if app.is_stacked() { 30.0 * c } else { 0.0 };
            p.fill(Rect::new(0.0, 0.0, w, h + below), 18.0 * c, t.panel.alpha(0.94));
        }
        return;
    }
    app.wallpaper(p, Screen::Lower, now);
    home::veil(app, p, t, now);
}

/// The same behind a page full of text, under a thicker haze.
fn quiet_floor(app: &mut App, p: &mut Painter, t: &Theme, now: f64) {
    floor(app, p, t, now);
    if app.is_alone() {
        return;
    }
    let much = if t.name == ThemeName::Light { 0.5 } else { 0.42 };
    p.fill(Rect::new(0.0, 0.0, p.size.0, p.size.1), 0.0, t.back.alpha(much));
}

/// How smoothly the screen really runs.
fn rate(app: &App, p: &mut Painter, screen: Screen) {
    let u = if screen == Screen::Upper { layout::upper(app) } else { layout::lower(app) };
    let (frames, missed) = app.rates[screen as usize];
    let mut text = format!("{frames} fps, {missed} missed");
    if let Some(all) = app.insert_rate {
        let (drawn, late) = all[screen as usize];
        text += &format!(". Insert: {drawn} of {} frames", drawn + late);
    }
    // What one frame costs, and what it may cost.
    let part = |name: &str, cost: Option<Cost>| {
        cost.map(|cost| format!("{name} {:.1} ms, worst {:.1}", cost.typical, cost.worst))
    };
    let [processor, chip] = app.costs[screen as usize];
    let parts: Vec<String> =
        [part("Frame", processor), part("GPU", chip)].into_iter().flatten().collect();
    let mut lines = vec![text];
    if !parts.is_empty() {
        let room = 1000.0 / app.hertz[screen as usize].max(1.0);
        lines.push(format!("{}. Limit {room:.1} ms", parts.join(". ")));
    }
    p.above_figures();
    let px = 11.0 * u;
    let wide = lines.iter().map(|line| p.fonts.width(px.round(), line)).fold(0.0, f32::max);
    let tall = 15.0 * u * lines.len() as f32;
    let rect = Rect::new(8.0 * u, p.size.1 - 11.0 * u - tall, wide + 16.0 * u, tall + 3.0 * u);
    p.fill(rect, 9.0 * u, Color::BLACK.alpha(0.72));
    for (i, line) in lines.iter().enumerate() {
        let y = rect.y + (1.5 + 15.0 * i as f32) * u;
        p.text_fit(px, Rect::new(rect.x + 8.0 * u, y, wide, 15.0 * u), Left, Color::WHITE, line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_air_behind_the_name_comes_gently_and_only_on_one_screen() {
        let shapes = [(1920.0, 1080.0), (960.0, 720.0), (720.0, 720.0), (1080.0, 2400.0)];
        for window in shapes.into_iter().map(Some).chain([None]) {
            let wallpaper = Wallpaper::Balloons;
            let prefs = crate::prefs::Prefs { wallpaper, ..Default::default() };
            let mut app = App::new(prefs, crate::text::Fonts::new(None));
            app.stand_alone(window);
            app.resize(Screen::Upper, 1920.0, 1080.0);
            let game = cartigan_core::game::Game {
                id: "a".into(),
                title: "Cedar".into(),
                system: "SNES".into(),
                uri: "uri".into(),
                ..Default::default()
            };
            app.set_games(vec![game], 0.0);
            let mut p = Painter::new(crate::text::Fonts::new(None));
            let mut frames = |app: &mut App, from: f64, count: u32| {
                let mut seen = Vec::new();
                for frame in 0..count {
                    let now = from + f64::from(frame) / 120.0;
                    app.tick(now);
                    app.draw(Screen::Upper, &mut p, now);
                    seen.push(app.haze.at(now));
                }
                seen
            };
            let come = frames(&mut app, 1.0, 120);
            let (much, _) = wallpaper.air(ThemeName::Light, None);
            let own = if window.is_some() { much } else { 0.0 };
            assert_eq!(come.last(), Some(&own), "{window:?}");
            // It goes with the name while a game goes in.
            app.view = View::Ritual { start: 2.0 };
            let goes = frames(&mut app, 2.0, 60);
            assert_eq!(goes.last(), Some(&0.0), "{window:?}");
            app.view = app.page();
            assert_eq!(frames(&mut app, 2.5, 120).pop(), Some(own), "{window:?}");
            // A calm wallpaper doesn't need it.
            app.prefs.wallpaper = Wallpaper::Waves;
            let gone = frames(&mut app, 6.0, 120);
            assert_eq!(gone.last(), Some(&0.0), "{window:?}");
            for pair in come.windows(2).chain(goes.windows(2)).chain(gone.windows(2)) {
                assert!((pair[1] - pair[0]).abs() < 0.08, "{window:?} jumps: {pair:?}");
            }
        }
    }

    #[test]
    fn a_message_slides_in_and_out_and_then_the_screen_rests() {
        for reduced_motion in [false, true] {
            let prefs = crate::prefs::Prefs { reduced_motion, waves: false, ..Default::default() };
            let mut app = App::new(prefs, crate::text::Fonts::new(None));
            app.resize(Screen::Lower, 1240.0, 1080.0);
            app.tick(1.0);
            app.say("Saved", 10.0);
            let mut p = Painter::new(crate::text::Fonts::new(None));
            // How far the glass has come, on every frame that is drawn.
            let mut seen = Vec::new();
            for frame in 0..(4.5 * 120.0) as u32 {
                let now = 10.0 + f64::from(frame) / 120.0;
                app.tick(now);
                app.draw(Screen::Lower, &mut p, now);
                let share = app.toast().map_or(0.0, |_| app.said.at(now));
                seen.push(share);
                assert!((0.0..=1.0).contains(&share));
            }
            let steps = seen.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            let most = steps.fold(0.0, f32::max);
            if reduced_motion {
                assert_eq!(seen[0], 1.0, "at once");
            } else {
                assert!(most < 0.13, "it jumps: {most}");
            }
            assert_eq!((seen[120], seen[seen.len() - 1]), (1.0, 0.0));
            assert_eq!(app.toast(), None);
        }
        // Another message takes its place without coming in again.
        let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
        app.say("One", 1.0);
        app.say("Two", 2.0);
        assert_eq!((app.toast(), app.said.at(2.0)), (Some("Two"), 1.0));
    }

    #[test]
    fn a_chosen_button_has_the_same_light_as_everything_else() {
        for name in [ThemeName::Light, ThemeName::Dark, ThemeName::Amoled] {
            let t = crate::theme::theme(name);
            for (focused, primary) in [(true, false), (true, true), (false, false)] {
                let mut p = Painter::new(crate::text::Fonts::new(None));
                p.begin(1240.0, 1080.0);
                let rect = Rect::new(20.0, 20.0, 280.0, 50.0);
                button(&mut p, &t, 1.5, rect, None, "Play", focused, primary);
                let lit = p.sprites.iter().any(|sprite| sprite.top == t.rim().0);
                assert_eq!(lit, focused, "{name:?}");
            }
        }
    }

    #[test]
    fn the_clock_is_as_wide_at_every_time() {
        let mut p = Painter::new(crate::text::Fonts::new(None));
        let mut wide = |text: &str| reading(&mut p, 2.35, None, Weight::Plain, text);
        for (one, other) in [("11:11 PM", "08:58 AM"), ("21:11", "00:48"), ("11%", "80%")] {
            let (one, other) = (wide(one), wide(other));
            assert!((one - other).abs() < 0.12 * READING * 2.35, "{one} and {other}");
        }
        // A sign is smaller than its number, and a date has no signs.
        assert!(wide("3:13 PM") < wide("3:13 3P"));
    }

    #[test]
    fn the_day_and_the_time_never_meet() {
        // How Android writes them in some languages. No space is that of a line.
        let long = [
            ("Wed, Sep 30", "12:59 PM"),
            ("dom, 27 de sept", "12:59 p. m."),
            ("28 A\u{11f}ustos Cum", "10:08 \u{d6}\u{d6}"),
            ("ceturtd., 26. marts", "10:08"),
            ("domingo, 27/12", "10:08 da manh\u{e3}"),
            ("a very long name of a day, 27 of a very long month", "10:08 in the morning"),
        ];
        for size in [(720.0, 720.0), (1240.0, 1080.0), (1080.0, 2400.0), (640.0, 480.0)] {
            let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
            app.library = LibraryState::Ready;
            app.stand_alone(Some(size));
            app.arrange_halves(1.0);
            let mut p = Painter::new(crate::text::Fonts::new(None));
            app.draw(Screen::Lower, &mut p, 2.0);
            for ((date, clock), battery) in
                long.into_iter().flat_map(|l| [(l, None), (l, Some(100))])
            {
                (app.status.date, app.status.clock) = (date.into(), clock.into());
                app.status.battery = battery;
                let from = p.sprites.len();
                let (t, u) = (app.theme(), layout::upper(&app));
                status(&app, &mut p, &t, u, 2.0);
                let new = &p.sprites[from..];
                let ends =
                    |s: &crate::paint::Sprite| (s.rect[0] - s.rect[2], s.rect[0] + s.rect[2]);
                let plates: Vec<_> = new
                    .iter()
                    .filter(|s| s.shape[3] == crate::paint::KIND_PLATE)
                    .map(ends)
                    .collect();
                let [left, right] = plates[..] else { panic!("{} plates", plates.len()) };
                assert!(
                    left.1 + 8.0 * u <= right.0,
                    "{size:?}, {date}, {clock}: {left:?} {right:?}"
                );
                assert!(left.0 > 0.0 && right.1 < size.0, "{size:?}, {date}, {clock}");
                // Every letter lies on one of them.
                for s in new.iter().filter(|s| s.shape[3] == crate::paint::KIND_GLYPH) {
                    let (a, b) = ends(s);
                    let on = |plate: (f32, f32)| a >= plate.0 && b <= plate.1;
                    assert!(on(left) || on(right), "{size:?}, {date}, {clock}");
                }
            }
        }
    }

    #[test]
    fn a_finger_finds_every_key_at_the_top_of_a_page() {
        for (one, tab) in [
            (None, Tab::Settings),
            (None, Tab::Search),
            (Some((720.0, 720.0)), Tab::Settings),
            (Some((640.0, 480.0)), Tab::Settings),
        ] {
            let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
            app.library = LibraryState::Ready;
            app.stand_alone(one);
            app.view = View::Tab(tab);
            [1.0, 3.0].into_iter().for_each(|now| app.arrange_halves(now));
            let c = layout::lower(&app);
            let mut p = Painter::new(crate::text::Fonts::new(None));
            let t = app.theme();
            let (wide, high) = app.size(Screen::Lower);
            p.begin(wide, high);
            match tab {
                Tab::Settings => settings(&mut app, &mut p, &t, c, 3.0),
                _ => search(&mut app, &mut p, &t, c, c, 3.0),
            }
            let high = |s: &&crate::paint::Sprite| s.rect[1] < 42.0 * c;
            let plates = p.sprites.iter().filter(|s| s.shape[3] == crate::paint::KIND_PLATE);
            let mut found = vec![];
            for s in plates.filter(high) {
                let [x, y, wide, _] = s.rect;
                let ends = [x - 0.98 * wide, x, x + 0.98 * wide];
                let hits = ends.map(|x| layout::hit(&app, Screen::Lower, x, y, 3.0));
                assert!(hits[0].is_some() && hits.iter().all(|hit| *hit == hits[0]), "{hits:?}");
                found.push(hits[0]);
            }
            let next = Some(crate::layout::Action::Group((app.settings_tab + 1) % 6));
            let back = Some(crate::layout::Action::Back);
            assert_eq!(found, if tab == Tab::Settings { vec![back, next] } else { vec![back] });
        }
    }
}

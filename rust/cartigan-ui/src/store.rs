//! The round button that opens one app of the player's choice, such as a store, and how it does
//! that: the button grows over both screens, its bag comes to the middle, and the app opens.

use crate::app::{App, Dock, Effect, Menu, Row, Screen};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::kinds::Kind;
use crate::layout;
use crate::paint::{Align, Painter};
use crate::skin_data as data;
use crate::theme::Color;
use crate::tween::{ease_back, ease_in_out, ease_out, mix, phase};

/// Seconds until the color covers both screens, until the app is asked for, until the color begins
/// to go again below it, and until it is gone.
const GROWN: f32 = 0.46;
const OPENS: f64 = 0.66;
const LEAVES: f64 = 1.15;
const END: f64 = 1.45;
/// The colors of the button, from top to bottom. White stands out from them.
const GROUND: [Color; 2] = [Color::hex(0xf07f20), Color::hex(0xb94e06)];

/// The app on its way in.
#[derive(Debug, Clone)]
pub(crate) struct Opening {
    since: f64,
    package: String,
    asked: bool,
    /// When it was called off. The color goes back into the button from there.
    back: Option<f64>,
}

impl Opening {
    fn age(&self, now: f64) -> f64 {
        self.back.map_or(now - self.since, |back| 2.0 * back - self.since - now)
    }
}

impl App {
    /// The chosen app, if it is on the device.
    pub(crate) fn store_app(&self) -> Option<usize> {
        let own = self.prefs.store.as_ref()?;
        self.apps.iter().position(|app| app.package == *own)
    }

    /// Every app to choose from, stores first.
    pub(crate) fn store_rows(&self) -> Vec<Row> {
        if self.apps.is_empty() {
            return vec![Row::Fact("No apps yet", String::new())];
        }
        let mut all: Vec<usize> = (0..self.apps.len()).collect();
        all.sort_by_key(|index| match self.kinds[*index] {
            Kind::Stores => 0,
            Kind::Games => 1,
            Kind::Emulators => 2,
            Kind::Media => 3,
            Kind::Social => 4,
            Kind::Internet => 5,
            Kind::Tools => 6,
        });
        all.into_iter().map(Row::StoreChoice).collect()
    }

    /// The list of apps, on the one that the button opens now.
    pub(crate) fn choose_store(&mut self, now: f64) {
        self.open_menu(Menu::Store, now);
        let own = self.store_app().map(Row::StoreChoice);
        let place = self.store_rows().iter().position(|row| Some(row) == own.as_ref());
        self.panel_row = place.unwrap_or(0);
        self.follow_menu(now);
    }

    /// Opens the chosen app. Without one, or when it is gone, it asks for one.
    pub(crate) fn open_store(&mut self, now: f64) {
        // Right after the start the list of apps isn't there yet.
        let here = !self.apps_ready || self.store_app().is_some();
        match self.prefs.store.clone().filter(|_| here) {
            Some(package) if self.prefs.reduced_motion => {
                self.effects.push(Effect::OpenApp(package));
                self.sound(Sound::Game);
            }
            Some(package) => {
                self.opening = Some(Opening { since: now, package, asked: false, back: None });
                self.sound(Sound::Open);
                self.animate(now, END + 0.05);
            }
            None => self.choose_store(now),
        }
    }

    pub(crate) fn use_store_choice(&mut self, index: usize, now: f64) {
        let Some(app) = self.apps.get(index) else { return };
        self.prefs.store = Some(app.package.clone());
        self.save();
        self.close_panel(now);
        self.sound(Sound::Select);
    }

    pub(crate) fn keep_opening(&mut self, now: f64) {
        let Some(opening) = &mut self.opening else { return };
        let age = opening.age(now);
        let over = age >= END || (age <= 0.0 && opening.back.is_some());
        if age >= OPENS && !opening.asked && opening.back.is_none() {
            opening.asked = true;
            let package = opening.package.clone();
            self.effects.push(Effect::OpenApp(package));
            self.sound(Sound::Game);
        }
        if over {
            self.opening = None;
            self.animate(now, 0.05);
        }
    }

    /// Whether the color covers everything, so nothing below it can be meant. `back` calls it off
    /// as long as the app wasn't asked for.
    pub(crate) fn hold_opening(&mut self, back: bool, now: f64) -> bool {
        let Some(opening) = &mut self.opening else { return false };
        if back && !opening.asked {
            if opening.back.is_none() {
                opening.back = Some(now);
                self.sound(Sound::Back);
            }
        } else if opening.age(now) >= LEAVES {
            return false;
        }
        true
    }
}

pub(crate) fn draw(app: &App, p: &mut Painter, screen: Screen, now: f64) {
    let Some(opening) = &app.opening else { return };
    let age = opening.age(now);
    let shown = 1.0 - phase(age as f32, LEAVES as f32, END as f32);
    if !(0.0..END).contains(&age) || shown <= 0.0 {
        return;
    }
    let age = age as f32;
    let (w, h) = p.size;
    let c = layout::unit(p.size, screen);
    let halves = app.halves(now);
    if halves.is_some() && screen == Screen::Upper && app.is_row() {
        // The other half is as large as the window.
        return;
    }
    // Where the button is, on this screen or below it.
    let place = app.dock_items().iter().position(|item| *item == Dock::Store);
    let ((x, y), side) = match place {
        Some(place) => {
            let key = layout::primary(app).center().1;
            ((layout::dock(app, place).center().0, key), 36.0 * layout::lower(app))
        }
        None => (app.source.center(), app.source.h),
    };
    let from = match (screen, halves) {
        (Screen::Lower, _) => (x, y),
        (Screen::Upper, Some([upper, lower])) => (x + lower.x - upper.x, y + lower.y - upper.y),
        // From the middle of the edge that is next to the other screen.
        (Screen::Upper, None) if app.upside_down() => (w / 2.0, -0.05 * h),
        (Screen::Upper, None) => (w / 2.0, 1.05 * h),
    };
    // The other screen comes a moment later.
    let late = if screen == Screen::Upper && halves.is_none() { 0.1 } else { 0.0 };
    let grown = ease_in_out(phase(age, late, GROWN + late));
    if grown <= 0.0 {
        return;
    }
    p.above_figures();
    // Both halves of one window show parts of the same circle.
    let whole = halves.map_or(Rect::new(0.0, 0.0, w, h), |halves| {
        let (whole, half) = (halves[0], halves[screen as usize]);
        whole.offset(-half.x, -half.y)
    });
    let far = |at: f32, edge: f32, long: f32| (at - edge).abs().max((edge + long - at).abs());
    let reach = far(from.0, whole.x, whole.w).hypot(far(from.1, whole.y, whole.h)) * 1.02;
    let starts = screen == Screen::Lower || halves.is_some();
    let r = mix(if starts { side / 2.0 } else { 0.0 }, reach, grown);
    let ring = |r: f32| Rect::new(from.0 - r, from.1 - r, 2.0 * r, 2.0 * r);
    if grown < 1.0 {
        let left = shown * (1.0 - grown);
        p.stroke(ring(r + 9.0 * c), r + 9.0 * c, 18.0 * c, GROUND[0].alpha(0.35 * left));
        p.fill(ring(r), r, GROUND[0].alpha(shown));
        p.stroke(ring(r), r, 3.0 * c, Color::WHITE.alpha(0.55 * left));
    }
    // The shades come in once the color is everywhere.
    let shade = phase(age, GROWN + late, GROWN + late + 0.16);
    if grown >= 1.0 && shade < 1.0 {
        p.fill(Rect::new(0.0, 0.0, w, h), 0.0, GROUND[0].alpha(shown));
    }
    let [high, deep] = GROUND.map(|color| color.alpha(shown * shade));
    p.gradient(whole, 0.0, high, deep);
    bubbles(p, whole, c, age - GROWN - late, shown);
    let one = halves.is_some();
    if one && screen == Screen::Upper {
        return;
    }
    let size = if screen == Screen::Upper { 150.0 } else { 116.0 } * c;
    let goal = (w / 2.0, 0.44 * h);
    let along = phase(age, late, GROWN + late);
    let (at, wide) = if screen == Screen::Lower {
        // The bag of the button itself goes there, in a small arc.
        let way = ease_in_out(along);
        let arc = (way * std::f32::consts::PI).sin() * 26.0 * c;
        let at = (mix(from.0, goal.0, way), mix(from.1, goal.1, way) - arc);
        (at, mix(0.56 * side, size, ease_back(along)))
    } else {
        (goal, size * ease_back(phase(age, 0.26, 0.58)))
    };
    if wide <= 0.0 {
        return;
    }
    // It goes up a little when the app comes.
    let lift = 10.0 * c * ease_out(phase(age, LEAVES as f32, END as f32));
    let bag = Rect::new(at.0 - wide / 2.0, at.1 - wide / 2.0 - lift, wide, wide);
    p.icon(&data::LINE_BAG, bag.offset(0.0, 0.03 * wide), GROUND[1].alpha(0.6 * shown));
    p.icon(&data::LINE_BAG, bag, Color::WHITE.alpha(shown));
    if screen == Screen::Upper || one {
        let entry = app.apps.iter().find(|entry| entry.package == opening.package);
        let Some(entry) = entry else { return };
        let comes = phase(age, 0.36, 0.6);
        let px = if one { 24.0 } else { 34.0 } * c;
        let line = Rect::new(0.08 * w, goal.1 + 0.62 * size, 0.84 * w, 1.4 * px);
        let line = line.offset(0.0, 12.0 * c * (1.0 - ease_out(comes)) - lift);
        p.text_fit(px, line, Align::Center, Color::WHITE.alpha(comes * shown), &entry.label);
    }
}

/// A few clear bubbles that rise behind the bag.
fn bubbles(p: &mut Painter, whole: Rect, c: f32, age: f32, shown: f32) {
    if age <= 0.0 {
        return;
    }
    let seen = shown * phase(age, 0.0, 0.3);
    for (x, y, size) in [
        (0.09, 0.72, 34.0),
        (0.2, 0.3, 18.0),
        (0.3, 0.88, 22.0),
        (0.68, 0.9, 30.0),
        (0.78, 0.24, 24.0),
        (0.91, 0.62, 42.0),
    ] {
        let up = (30.0 + 0.8 * size) * c * age;
        let side = size * c;
        let (x, y) = (whole.x + x * whole.w, whole.y + y * whole.h - up);
        let place = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
        p.ball(place, 1.0, GROUND[0].mix(Color::WHITE, 0.25).alpha(0.55 * seen));
    }
}

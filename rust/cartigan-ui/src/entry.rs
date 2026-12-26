//! The animation while Cartigan starts: the upper half of the logo falls from the upper screen onto
//! its lower half on the other one, both click together, and the name comes up. Home is already there
//! behind it, so nothing waits.

use crate::app::{App, Screen};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::layout;
use crate::paint::{Align, Painter};
use crate::theme::Color;
use crate::tween::{ease_back, ease_out, mix, phase};

const NAME: &str = "Cartigan";
/// Seconds until both halves click together.
const LAND: f32 = 0.72;
/// Seconds until Home begins to show, and until all of it does.
const LEAVE: f32 = 1.6;
const END: f32 = 2.0;
/// Seconds that one screen waits for the first picture of the other.
const PATIENCE: f64 = 0.6;
/// The colors of the icon, from top to bottom, see icon_back.xml and icon_mark.xml. They are the same
/// in every theme.
const GROUND: [Color; 3] = [Color::hex(0x1c4a72), Color::hex(0x13264f), Color::hex(0x0b1230)];
const CASE: [Color; 2] = [Color::hex(0x8bffea), Color::hex(0x3fe0cb)];
const GLASS: [Color; 2] = [Color::hex(0x0b1536), Color::hex(0x17607a)];
const SHADOW: Color = Color::hex(0x050a1e);
/// The two halves of the logo are alike. In the units of the icon: the size of one, that of its
/// screen, and how far its middle is from the middle of the logo.
const HALF: (f32, f32) = (46.0, 24.5);
const OPEN: (f32, f32) = (37.0, 15.5);
const APART: f32 = 14.25;

/// Where the animation is.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Entry {
    /// When it began. It waits until both screens can draw.
    since: Option<f64>,
    /// When each screen drew its first picture.
    seen: [Option<f64>; 2],
    landed: bool,
}

impl Entry {
    fn age(&self, now: f64) -> f32 {
        self.since.map_or(0.0, |since| (now - since) as f32).max(0.0)
    }
}

impl App {
    /// Cartigan starts. A game that waits is more important than any animation.
    pub(crate) fn start_entry(&mut self) {
        if self.prefs.mark && !self.prefs.reduced_motion && self.prefs.session.is_none() {
            self.entry = Some(Entry::default());
        } else {
            self.sound(Sound::Welcome);
        }
    }

    pub(crate) fn keep_entry(&mut self, now: f64) {
        let alone = self.is_alone();
        let Some(entry) = &mut self.entry else { return };
        if entry.since.is_none() {
            let first = entry.seen.iter().flatten().copied().reduce(f64::min);
            let ready = alone || entry.seen.iter().all(Option::is_some);
            if first.is_some_and(|first| ready || now - first >= PATIENCE) {
                entry.since = Some(now);
            }
        }
        let age = entry.age(now);
        if age >= LAND && !entry.landed {
            entry.landed = true;
            // Skipping it leaves out the click, but not the greeting.
            if age < LEAVE {
                self.sound(Sound::Insert);
            }
            self.sound(Sound::Welcome);
        }
        if age >= END {
            self.entry = None;
            self.come_in(now);
            self.animate(now, 0.1);
        }
    }

    /// Goes on to Home. Returns whether that was all that a press did.
    pub(crate) fn skip_entry(&mut self, now: f64) -> bool {
        let Some(entry) = &mut self.entry else { return false };
        if entry.age(now) >= LEAVE {
            return false;
        }
        entry.since = Some(now - f64::from(LEAVE));
        true
    }
}

/// Covers a screen with the animation. Returns whether it is there.
pub(crate) fn draw(app: &mut App, p: &mut Painter, screen: Screen, now: f64) -> bool {
    let (alone, upside_down) = (app.is_alone(), app.upside_down());
    let Some(entry) = &mut app.entry else { return false };
    entry.seen[screen as usize].get_or_insert(now);
    let age = entry.age(now);
    p.above_figures();
    let (w, h) = p.size;
    let u = layout::unit(p.size, screen);
    let shown = 1.0 - phase(age, LEAVE, END);
    let [high, middle, deep] = GROUND.map(|color| color.alpha(shown));
    let bend = (0.55 * h).round();
    p.gradient(Rect::new(0.0, 0.0, w, bend), 0.0, high, middle);
    p.gradient(Rect::new(0.0, bend, w, h - bend), 0.0, middle, deep);
    // The screen that is really above the other one.
    let above = (screen == Screen::Upper) != upside_down;
    let size = if alone { 3.0 } else { 4.4 } * u;
    if alone || !above {
        let y = if alone { 0.4 } else { 0.5 } * h;
        join(p, (w / 2.0, y), size, age, if alone { 0.25 } else { 0.48 }, shown);
    } else {
        // It falls out of this screen and into the other one.
        let fall = ((age - 0.32) / 0.2).clamp(0.0, 1.0);
        let y = h * 0.5 + fall * fall * (h * 0.5 + HALF.1 * size);
        half(p, (w / 2.0, y), size * ease_back(age / 0.3), 0.0, shown);
    }
    if alone || above {
        let y = if alone { h * 0.4 + 130.0 * u } else { h * 0.5 };
        name(p, (w / 2.0, y), u * if alone { 1.1 } else { 1.5 }, age, shown);
    }
    true
}

/// The letters come up one after the other.
fn name(p: &mut Painter, (x, y): (f32, f32), u: f32, age: f32, shown: f32) {
    let px = (66.0 * u).round();
    let left = x - p.fonts.width(px, NAME) / 2.0;
    for (i, letter) in NAME.char_indices() {
        let along = (age - LAND - 0.04 - 0.035 * i as f32) / 0.34;
        if along <= 0.0 {
            return;
        }
        let before = p.fonts.width(px, &NAME[..i]);
        let up = (1.0 - ease_back(along)) * 34.0 * u;
        let color = Color::WHITE.alpha(ease_out(along) * shown);
        let text = letter.to_string();
        p.text(px, left + before, y + 0.35 * px + up, Align::Left, color, &text);
    }
}

/// The lower half waits, and the upper one falls onto it. `from` is when that comes into view.
fn join(p: &mut Painter, (x, y): (f32, f32), size: f32, age: f32, from: f32, shown: f32) {
    let after = (age - LAND).max(0.0);
    // The click goes through everything around it, and turns both screens on for a moment.
    let ring = ease_out(after / 0.6);
    let lit = if ring > 0.0 { 1.0 - ring } else { 0.0 };
    if ring > 0.0 {
        let around = Rect::new(x, y, 0.0, 0.0).inset(-(34.0 + 40.0 * ring) * size);
        p.stroke(around, around.w / 2.0, 1.1 * size, CASE[0].alpha(0.6 * lit * shown));
        let glow = Rect::new(x, y, 0.0, 0.0).inset(-32.0 * size);
        p.soft(glow, 32.0 * size, 20.0 * size, CASE[0].alpha(0.35 * lit * shown));
    }
    // Both give way a little and come back.
    let give = 2.2 * size * (after * 26.0).sin() * (-after * 13.0).exp();
    let comes = ease_back(age / 0.3);
    half(p, (x, y + APART * size + give), size * comes, lit, shown);
    let fall = ((age - from) / (LAND - from)).clamp(0.0, 1.0);
    if fall > 0.0 {
        let rest = y - APART * size;
        half(p, (x, mix(-HALF.1 * size, rest, fall) + give), size, lit, shown);
    }
}

/// One half of the logo: a case with its screen.
fn half(p: &mut Painter, at: (f32, f32), size: f32, lit: f32, shown: f32) {
    if size <= 0.0 {
        return;
    }
    let around = |(w, h): (f32, f32)| {
        Rect::new(at.0 - w * size / 2.0, at.1 - h * size / 2.0, w * size, h * size)
    };
    let case = around(HALF);
    p.fill(case.offset(0.0, 1.8 * size), 8.0 * size, SHADOW.alpha(0.35 * shown));
    let [top, low] = CASE.map(|color| color.alpha(shown));
    p.gradient(case, 8.0 * size, top, low);
    let [top, low] = GLASS.map(|color| color.mix(Color::WHITE, 0.8 * lit).alpha(shown));
    p.gradient(around(OPEN), 3.5 * size, top, low);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Button;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    fn app(prefs: Prefs) -> App {
        let mut app = App::new(prefs, Fonts::new(None));
        app.booted(1);
        app
    }

    #[test]
    fn it_waits_for_both_screens_and_ends_by_itself() {
        let mut app = app(Prefs::default());
        let mut p = [Painter::new(Fonts::new(None)), Painter::new(Fonts::new(None))];
        app.tick(10.0);
        assert!(app.entry.is_some_and(|entry| entry.since.is_none()), "nothing is drawn yet");
        app.draw(Screen::Upper, &mut p[0], 10.0);
        app.tick(10.1);
        assert!(app.entry.is_some_and(|entry| entry.since.is_none()), "one screen is late");
        app.draw(Screen::Lower, &mut p[1], 10.1);
        app.tick(10.2);
        assert_eq!(app.next_frame(Screen::Lower, 10.2), Some(10.2));
        app.tick(12.1);
        assert!(app.entry.is_some());
        app.tick(12.3);
        assert!(app.entry.is_none());
    }

    #[test]
    fn a_screen_that_never_comes_holds_nothing_up() {
        let mut app = app(Prefs::default());
        app.draw(Screen::Upper, &mut Painter::new(Fonts::new(None)), 5.0);
        app.tick(5.7);
        app.tick(8.0);
        assert!(app.entry.is_none());
    }

    #[test]
    fn a_press_only_skips_it() {
        let mut app = app(Prefs::default());
        app.tick(1.0);
        let view = app.view();
        app.button(Button::Start, 1.0);
        assert_eq!(app.view(), view);
        app.tick(1.5);
        assert!(app.entry.is_none());
    }

    #[test]
    fn it_can_be_off() {
        assert!(app(Prefs { mark: false, ..Prefs::default() }).entry.is_none());
        assert!(app(Prefs { reduced_motion: true, ..Prefs::default() }).entry.is_none());
    }
}

//! Both halves of Cartigan on a device with one screen.
//!
//! In a wide window they stand side by side, in a tall one the upper half is above the lower one.
//! The halves don't know about it: each gets a part of the window as its screen.

use crate::app::{App, Panel, Row, Screen, Tab, Touch, View};
use crate::geometry::Rect;
use crate::layout;
use crate::tween::Tween;

/// Seconds that the upper half takes to fill the window, or to make room again.
const SPREAD: f64 = 0.42;
/// Seconds that a game gets to cover Cartigan before the lower half comes back.
const HOLD: f64 = 3.0;
/// Width of the lower half for its height, as on the Thor.
const LOWER: f32 = 1240.0 / 1080.0;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Alone {
    size: (f32, f32),
    /// 1 when the upper half has a wide window to itself.
    spread: Tween,
    /// The half that a finger went down on, and where that was then. It keeps the finger until
    /// that comes up.
    finger: Option<(Screen, Rect)>,
    /// Until when a game that started may still cover the window.
    held: Option<f64>,
}

/// Whether the halves are above each other.
fn is_tall((w, h): (f32, f32)) -> bool {
    w < 1.15 * h
}

/// Where both halves are, the upper one first. `spread` is how far the upper one has taken over.
fn split(size: (f32, f32), spread: f32, swapped: bool) -> [Rect; 2] {
    let (w, h) = size;
    if is_tall(size) {
        let high = (0.6 * w).min(0.36 * h).round();
        let (upper, lower) = if swapped { (h - high, 0.0) } else { (0.0, high) };
        return [Rect::new(0.0, upper, w, high), Rect::new(0.0, lower, w, h - high)];
    }
    // As large as on the Thor if there is room, but the game always keeps a part of the window.
    let lower = (h * LOWER).min(0.7 * w).round();
    let upper = (w - lower + lower * spread).round();
    if swapped {
        [Rect::new(w - upper, 0.0, upper, h), Rect::new(w - upper - lower, 0.0, lower, h)]
    } else {
        [Rect::new(0.0, 0.0, upper, h), Rect::new(upper, 0.0, lower, h)]
    }
}

impl App {
    /// Whether both halves share one screen.
    pub(crate) fn is_alone(&self) -> bool {
        self.alone.is_some()
    }

    /// Whether the window is wide enough for one scene with everything on it.
    pub(crate) fn is_solo(&self) -> bool {
        self.alone.is_some_and(|alone| !is_tall(alone.size))
    }

    /// Whether the folders or games stand in a row on that scene. Other pages are cards on it.
    pub(crate) fn has_row(&self) -> bool {
        matches!(self.lower_page(), View::Tab(Tab::Home | Tab::Collection | Tab::Apps))
            && matches!(self.panel, Panel::Closed | Panel::Menu(_))
            && !self.needs_setup()
    }

    /// The part of the scene where the large piece stands.
    pub(crate) fn stage(&self) -> Rect {
        let (w, h) = self.size(Screen::Upper);
        if !self.is_solo() || self.wants_all() > 0.0 {
            return Rect::new(0.0, 0.0, w, h);
        }
        if self.has_row() {
            return Rect::new(0.52 * w, 0.06 * h, 0.44 * w, 0.56 * h);
        }
        let card = self.halves(self.clock).map_or(w, |halves| halves[1].x);
        Rect::new(0.0, 0.0, card, h)
    }

    /// Whether the upper half is really below the lower one, so games leave it at the top.
    pub(crate) fn upside_down(&self) -> bool {
        self.prefs.swap_screens && self.alone.is_none_or(|alone| is_tall(alone.size))
    }

    /// Leaves out what only makes sense with two screens.
    pub(crate) fn fitting(&self, mut rows: Vec<Row>) -> Vec<Row> {
        if self.is_alone() {
            rows.retain(|row| {
                !matches!(row, Row::Ayn | Row::Dim | Row::SameLight | Row::LowerLight | Row::Below)
            });
        }
        rows
    }

    /// What a row says instead, where its usual words are about two screens.
    pub(crate) fn alone_text(&self, row: &Row) -> Option<&'static str> {
        self.alone?;
        Some(match row {
            Row::Theme => "The colors of everything in Cartigan.",
            Row::Motion => "How the large game or folder moves while you look at it.",
            Row::Power => {
                "Time left, brightness, when the screen turns off, and what each game takes from \
                 the battery."
            }
            Row::Swap => "Puts your collection on the other side of the large game.",
            Row::Guide => "A short tour of Cartigan.",
            Row::Timeout if self.power.device.may_change => {
                "How long Android waits before the screen turns off. A game can keep it on."
            }
            Row::Light | Row::Timeout | Row::MayChange if !self.power.device.may_change => {
                "Lets Cartigan set Android's brightness and the time until the screen turns off. \
                 Android opens a page with a switch for it."
            }
            Row::SleepNow if self.strip_allowed() => "Turns the screen off, like the power button.",
            _ => return None,
        })
    }

    /// The only window has this size now, or `None` when each half has a screen of its own.
    pub fn stand_alone(&mut self, size: Option<(f32, f32)>) {
        let size = size.filter(|(w, h)| *w > 0.0 && *h > 0.0);
        if self.alone.map(|alone| alone.size) == size {
            return;
        }
        self.alone = size.map(|size| {
            // Only a device that changed its mind keeps what was there.
            let spread = Tween::still(self.wants_all());
            Alone { size, spread, finger: None, held: None }
        });
        // Another arrangement has other places for everything.
        self.forget_finger();
        self.revision += 1;
        self.arrange_halves(self.clock);
        self.end_lists();
    }

    /// Another window can show more rows, so a list may have to end sooner.
    fn end_lists(&mut self) {
        let end = |scroll: &mut Tween, limit: f32| {
            if scroll.target() > limit {
                *scroll = Tween::still(limit);
            }
        };
        let apps = layout::apps(self).limit(self.apps_shown().len());
        end(&mut self.app_scroll, apps);
        let rows = match self.panel {
            Panel::Menu(open) => layout::menu(self, open).limit(self.menu_rows(open).len()),
            Panel::Shelves => layout::shelves(self).limit(self.shelf_rows()),
            Panel::Closed if self.view == View::Tab(Tab::Settings) => {
                layout::settings(self).limit(self.rows().len())
            }
            _ => return,
        };
        end(&mut self.page_scroll, rows);
    }

    /// Whether the lower half has nothing to say: 1 while a game goes in, and for the screen saver.
    fn wants_all(&self) -> f32 {
        let all = self.saver.is_some() || matches!(self.view, View::Ritual { .. });
        f32::from(u8::from(all))
    }

    /// Whether the upper half has the window to itself, or soon will.
    pub(crate) fn is_spread(&self) -> bool {
        self.alone.is_some_and(|alone| !is_tall(alone.size) && alone.spread.target() > 0.5)
    }

    /// The size of the only window.
    pub fn window(&self) -> Option<(f32, f32)> {
        self.alone.map(|alone| alone.size)
    }

    /// Where both halves are in the only window. A part of the lower one can be beyond its edge.
    pub fn halves(&self, now: f64) -> Option<[Rect; 2]> {
        let alone = self.alone?;
        if self.is_solo() {
            let (w, h) = alone.size;
            let full = Rect::new(0.0, 0.0, w, h);
            let lower = if self.wants_all() > 0.0 {
                full.offset(w, 0.0)
            } else if self.has_row() {
                full
            } else {
                let high = 0.84 * h;
                let wide = (high * LOWER).min(0.56 * w);
                Rect::new(w - wide - 0.025 * h, 0.135 * h, wide, high)
            };
            return Some([full, lower]);
        }
        Some(split(alone.size, alone.spread.at(now), self.prefs.swap_screens))
    }

    /// A place on the lower half, as shares of the window that it is in.
    pub(crate) fn in_window(&self, place: [f32; 4]) -> [f32; 4] {
        let (Some(alone), Some([_, half])) = (self.alone, self.halves(self.clock)) else {
            return place;
        };
        let ([x, y, w, h], (wide, high)) = (place, alone.size);
        let along = |from: f32, share: f32, long: f32, whole: f32| (from + share * long) / whole;
        [
            along(half.x, x, half.w, wide),
            along(half.y, y, half.h, high),
            w * half.w / wide,
            h * half.h / high,
        ]
    }

    /// Gives both halves their size at this moment.
    pub(crate) fn arrange_halves(&mut self, now: f64) {
        let (playing, away) = (self.view == View::Playing, self.is_away());
        let (all, time) = (self.wants_all(), self.seconds(SPREAD));
        let Some(alone) = &mut self.alone else { return };
        // A game that starts is about to cover everything, so nothing moves back before that. In a
        // split screen it never does, and then the player needs the other half again.
        let fresh = playing && alone.held.is_none();
        let until = playing.then(|| alone.held.unwrap_or(now + HOLD));
        alone.held = until;
        let stays = until.is_some_and(|until| away || now < until);
        if fresh {
            self.animate(now, HOLD + 0.03);
        }
        let Some(alone) = &mut self.alone else { return };
        if !stays && alone.spread.target().to_bits() != all.to_bits() {
            alone.spread.go(now, all, time);
            self.animate(now, time + 0.03);
        }
        let Some(halves) = self.halves(now) else { return };
        for (screen, half) in [Screen::Upper, Screen::Lower].into_iter().zip(halves) {
            self.resize(screen, half.w, half.h);
        }
    }

    /// Handles a finger on the only window. Positions are in its pixels.
    pub fn touch_alone(&mut self, touch: Touch, x: f32, y: f32, now: f64) {
        let Some(halves) = self.halves(now) else { return };
        let over = if halves[1].contains(x, y) { Screen::Lower } else { Screen::Upper };
        // A half that slides below a finger doesn't move the finger.
        let over = (over, halves[over as usize]);
        let Some(alone) = &mut self.alone else { return };
        let (screen, half) = match touch {
            Touch::Down => *alone.finger.insert(over),
            Touch::Move => alone.finger.unwrap_or(over),
            Touch::Up | Touch::Cancel => alone.finger.take().unwrap_or(over),
        };
        self.touch(screen, touch, x - half.x, y - half.y, now);
    }

    /// When the only window must be drawn again. See [`App::next_frame`].
    pub fn next_alone(&self, now: f64) -> Option<f64> {
        let [upper, lower] = [Screen::Upper, Screen::Lower].map(|half| self.next_frame(half, now));
        upper.into_iter().chain(lower).reduce(f64::min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A phone, a television, a handheld with 4:3, a square one, a foldable and a tablet.
    const WINDOWS: [(f32, f32); 7] = [
        (2400.0, 1080.0),
        (1920.0, 1080.0),
        (1280.0, 960.0),
        (640.0, 480.0),
        (720.0, 720.0),
        (1812.0, 2176.0),
        (1080.0, 2400.0),
    ];

    #[test]
    fn the_halves_fill_every_window_without_a_gap() {
        for (w, h) in WINDOWS {
            for swapped in [false, true] {
                let [upper, lower] = split((w, h), 0.0, swapped);
                assert!((upper.w * upper.h + lower.w * lower.h - w * h).abs() < 1.0, "{w} x {h}");
                for half in [upper, lower] {
                    assert!(half.x >= 0.0 && half.y >= 0.0, "{w} x {h}: {half:?}");
                    assert!(half.x + half.w <= w && half.y + half.h <= h, "{w} x {h}: {half:?}");
                    assert!(half.w > 0.28 * w && half.h > 0.24 * h, "{w} x {h}: {half:?}");
                }
            }
        }
    }

    #[test]
    fn a_game_that_goes_in_has_a_wide_window_to_itself() {
        for swapped in [false, true] {
            let [upper, lower] = split((1920.0, 1080.0), 1.0, swapped);
            assert_eq!((upper.x, upper.w), (0.0, 1920.0));
            assert!(lower.x >= 1920.0 || lower.x + lower.w <= 0.0);
        }
    }
}

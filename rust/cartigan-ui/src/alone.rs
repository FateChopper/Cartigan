//! Cartigan on a device with one screen: one scene with everything on it.
//!
//! The upper half fills the window with the wallpaper and the large piece. The lower half goes over
//! it without a wallpaper of its own. Folders and games stand in a row in front of the scene, and
//! any other page is a card on it. In a window that is about square, the card is as large as the
//! window lets it, and the words about a choice go above it. In a tall one both keep the lower part to
//! themselves.

use crate::app::{App, Dock, Panel, Row, Screen, Tab, Touch, View};
use crate::geometry::Rect;
use crate::layout;
use crate::prefs::Face;
use crate::stage::Piece;
use crate::tween::{Tween, mix};

/// Seconds that a card or the row takes to come in.
const COMES: f64 = 0.34;
/// Seconds that a game gets to cover Cartigan before the lower half comes back.
const HOLD: f64 = 3.0;
/// Width of a card for its height, as on the Thor.
const LOWER: f32 = 1240.0 / 1080.0;
/// How much of the height a card takes, and how far down it begins.
const HIGH: f32 = 0.84;
pub(crate) const DOWN: f32 = 0.135;
/// What a card leaves free at the edge of the window, as a share of its height.
const EDGE: f32 = 0.025;
/// The least room for the large piece next to a card, or for words about a choice, for the height.
const ASIDE: f32 = 0.33;
/// The part of a wide window without the row, where a finger can reach the large piece.
const ABOVE: f32 = 0.49;

/// What stands in front of the scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Front {
    /// The folders, or what is in one.
    Row,
    /// Any other page.
    Card,
    /// A page about the large piece, which has to be seen well next to it.
    Pair,
    /// The text of a report, which is there to read, so it gets all of the window.
    Whole,
    /// A picture of the screen fills the window, and its page leaves to the side.
    Aside,
    /// A game goes in.
    Nothing,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Alone {
    size: (f32, f32),
    front: Front,
    /// From 0 to 1 while that comes in.
    enter: Tween,
    /// Where the large piece stood before that, and how many units that place was high.
    before: (Rect, f32),
    /// The half that a finger went down on, and where that was then. It keeps the finger until
    /// that comes up.
    finger: Option<(Screen, Rect)>,
    /// Until when a game that started may still cover the window.
    held: Option<f64>,
}

/// Whether the lower half is below the large piece, and not in front of the whole scene.
fn is_tall((w, h): (f32, f32)) -> bool {
    w < 0.95 * h
}

/// Whether a wide window has no room for anything next to a card, like that of a handheld with a
/// square screen.
fn is_square((w, h): (f32, f32)) -> bool {
    !is_tall((w, h)) && w < 1.29 * h
}

/// Whether the page is below the large piece.
fn is_stacked(size: (f32, f32), front: Front) -> bool {
    match front {
        Front::Whole => false,
        Front::Pair | Front::Aside => is_tall(size) || is_square(size),
        _ => is_tall(size),
    }
}

/// How much of a window belongs to the large piece above a page.
fn top((w, h): (f32, f32)) -> f32 {
    (0.6 * w).min(if is_tall((w, h)) { 0.36 } else { 0.32 } * h).round()
}

/// Where the lower half is. `enter` is how far it came in.
fn place(size: (f32, f32), front: Front, enter: f32) -> Rect {
    let (w, h) = size;
    let out = 1.0 - enter;
    match front {
        Front::Nothing => Rect::new(w, 0.0, w, h),
        Front::Whole => Rect::new(0.0, 0.0, w, h),
        Front::Aside => {
            // From where it stood to beyond the edge.
            let own = place(size, Front::Pair, 1.0);
            if is_stacked(size, front) {
                own.offset(0.0, (enter * (h - own.y)).round())
            } else {
                own.offset((enter * (w - own.x)).round(), 0.0)
            }
        }
        _ if is_stacked(size, front) => {
            let top = top(size);
            Rect::new(0.0, top + (out * 0.5 * (h - top)).round(), w, h - top)
        }
        Front::Row => Rect::new(0.0, (out * 0.42 * h).round(), w, h),
        Front::Card if is_square(size) => {
            let (wide, high) = ((w - 2.0 * EDGE * h).round(), (HIGH * h).round());
            let x = ((w - wide) / 2.0).round();
            Rect::new(x + (out * (w - x)).round(), (DOWN * h).round(), wide, high)
        }
        Front::Card | Front::Pair => {
            let high = (HIGH * h).round();
            let most = if front == Front::Card { w - (EDGE + ASIDE) * h } else { 0.64 * w };
            let wide = (high * LOWER).min(most).round();
            let x = (w - wide - EDGE * h).round();
            Rect::new(x + (out * (w - x)).round(), (DOWN * h).round(), wide, high)
        }
    }
}

/// Where the large piece stands, and how many of its units fit in there from top to bottom.
fn stand(size: (f32, f32), front: Front) -> (Rect, f32) {
    let (w, h) = size;
    match front {
        Front::Nothing | Front::Aside => (Rect::new(0.0, 0.0, w, h), 394.0),
        // It comes over a card and goes again, and what is behind stays.
        Front::Whole => stand(size, Front::Card),
        // The page has the name already, so the piece gets its room.
        Front::Pair if is_square(size) => {
            let down = (0.03 * h).round();
            (Rect::new(0.0, down, w, top(size) - down), 300.0)
        }
        _ if is_tall(size) => {
            let high = top(size);
            // Without room at its sides, a game must not reach the line at the top.
            let units = mix(426.0, 394.0, crate::tween::phase(w / high, 1.1, 1.6));
            (Rect::new(0.0, 0.0, w, high), units)
        }
        // The name is beside it. The tallest cartridge stays below the clock.
        // A card that covers it leaves it where it was.
        Front::Card if is_square(size) => stand(size, Front::Row),
        Front::Row => (Rect::new(0.52 * w, 0.085 * h, 0.44 * w, 0.56 * h), 350.0),
        Front::Card | Front::Pair => {
            (Rect::new(0.0, 0.07 * h, place(size, front, 1.0).x, 0.93 * h), 394.0)
        }
    }
}

/// The unit of the large piece there. Glide.java has the same numbers for what stands on other apps.
fn row_unit(size: (f32, f32)) -> f32 {
    let (stage, high) = stand(size, Front::Row);
    (stage.w / crate::layout::NARROW).min(stage.h / high)
}

impl App {
    /// Whether a foldable hinge splits the single window into two independent logical screens.
    pub(crate) fn is_split(&self) -> bool {
        matches!(
            self.fold_layout,
            Some(
                crate::fold::FoldLayout::BookSplit { .. }
                    | crate::fold::FoldLayout::TabletopSplit { .. }
            )
        )
    }

    /// Whether both halves share one screen.
    pub(crate) fn is_alone(&self) -> bool {
        self.alone.is_some()
    }

    /// Whether the lower half is laid over the upper one in that single window.
    /// A foldable split draws the two halves as separate screens instead.
    pub(crate) fn is_overlay(&self) -> bool {
        self.is_alone() && !self.is_split()
    }

    /// What stands in front of the scene comes in once more.
    pub(crate) fn come_in(&mut self, now: f64) {
        if let Some(alone) = &mut self.alone {
            alone.enter = Tween::still(0.0);
            alone.enter.go(now, 1.0, COMES);
            self.animate(now, COMES);
        }
    }

    /// Whether the folders and games stand in one row in front of a wide scene.
    pub(crate) fn is_wide(&self) -> bool {
        !self.is_split() && self.alone.is_some_and(|alone| !is_tall(alone.size))
    }

    /// Whether a wide window is one of those that are hardly wider than high.
    pub(crate) fn is_slim(&self) -> bool {
        !self.is_split()
            && self.alone.is_some_and(|Alone { size, .. }| !is_tall(size) && size.0 < 1.55 * size.1)
    }

    /// Whether that row has no room for its keys beside the bubbles below it.
    pub(crate) fn is_narrow_row(&self) -> bool {
        self.is_row() && self.is_slim()
    }

    /// Whether the open page is a card on the scene, and has to bring its own background.
    pub(crate) fn is_card(&self) -> bool {
        self.is_alone() && !matches!(self.front(), Front::Row | Front::Nothing)
    }

    /// Whether the open page is below the large piece, with its lower corners beyond the edge.
    pub(crate) fn is_stacked(&self) -> bool {
        !self.is_split() && self.alone.is_some_and(|alone| is_stacked(alone.size, self.front()))
    }

    /// Whether a card, or the menu, covers the large piece and leaves only a strip above it.
    pub(crate) fn is_covered(&self) -> bool {
        let front = self.front();
        let menu = front == Front::Row && matches!(self.panel, Panel::Menu(_));
        (menu || front == Front::Card) && self.is_square()
    }

    /// Whether the only window is about square.
    pub(crate) fn is_square(&self) -> bool {
        !self.is_split() && self.alone.is_some_and(|alone| is_square(alone.size))
    }

    /// Whether the other half is as large as the window, with the scene behind it.
    pub(crate) fn is_row(&self) -> bool {
        self.is_wide() && self.front() == Front::Row
    }

    /// Whether nothing is in front of the scene, or soon will be.
    pub(crate) fn is_bare(&self) -> bool {
        !self.is_split()
            && self.alone.is_some_and(|alone| {
                let stays = alone.held.is_some() || self.front() == Front::Nothing;
                alone.front == Front::Nothing && stays
            })
    }

    /// Whether what belongs in front of the scene is there and no longer moves.
    pub(crate) fn has_arrived(&self) -> bool {
        self.is_split()
            || self.alone.is_none_or(|alone| {
                alone.front == self.front() && alone.enter.at(self.clock) >= 1.0
            })
    }

    /// Whether the folders turn past a large one. One row in front of a wide scene never does.
    pub(crate) fn is_carousel(&self) -> bool {
        let plan = self.scheme().is_some_and(|plan| plan.turns());
        plan || self.prefs.face == Face::Carousel && !self.is_wide()
    }

    /// What belongs in front of the scene now.
    fn front(&self) -> Front {
        if matches!(self.view, View::Ritual { .. }) {
            return Front::Nothing;
        }
        if self.issue_covers() {
            return Front::Whole;
        }
        if self.fills_shot() {
            return Front::Aside;
        }
        let page = matches!(self.view, View::Tab(Tab::Home | Tab::Collection | Tab::Apps));
        let open = matches!(self.panel, Panel::Closed | Panel::Menu(_));
        if page && open && !self.needs_setup() {
            return Front::Row;
        }
        let hand = self.view == View::Inspect && self.panel == Panel::Closed;
        let about = matches!(
            self.panel,
            Panel::About
                | Panel::Guestbook
                | Panel::Passport
                | Panel::Studio
                | Panel::Covers
                | Panel::Looks
                | Panel::Gallery
        );
        if hand || about { Front::Pair } else { Front::Card }
    }

    /// Where the large piece stands on the upper half, and how many of its units fit in there from
    /// top to bottom. It moves there when something else comes in front of the scene.
    pub(crate) fn stand(&self) -> Option<(Rect, f32)> {
        if self.is_split() {
            return None;
        }
        let alone = self.alone?;
        let e = alone.enter.at(self.clock);
        let ((a, high), (b, to)) = (alone.before, stand(alone.size, alone.front));
        let rect =
            Rect::new(mix(a.x, b.x, e), mix(a.y, b.y, e), mix(a.w, b.w, e), mix(a.h, b.h, e));
        Some((rect, mix(high, to, e)))
    }

    /// Pixels in a unit beside the row of folders, whatever else is in front of the scene now.
    pub(crate) fn alone_unit(&self) -> Option<f32> {
        (!self.is_split()).then_some(self.alone).flatten().map(|alone| row_unit(alone.size))
    }

    /// How the name of the large piece shows: beside it if there is room, and how much of it.
    pub(crate) fn caption(&self) -> (bool, f32) {
        if self.is_split() {
            return (false, 1.0);
        }
        let Some(alone) = self.alone.filter(|alone| !is_tall(alone.size)) else {
            return (false, 1.0);
        };
        let shown = alone.enter.at(self.clock);
        match alone.front {
            Front::Row => (true, shown),
            // The card has the name.
            Front::Card | Front::Pair | Front::Whole | Front::Aside => (true, 0.0),
            Front::Nothing => (false, 1.0),
        }
    }

    /// Whether the name of the large piece stands on the wallpaper of a single screen.
    pub(crate) fn names_piece(&self) -> bool {
        !self.is_split()
            && self.alone.is_some_and(|alone| {
                // The character has a room of its own.
                let tall = is_tall(alone.size) && self.piece != Piece::Avatar;
                let free = !is_tall(alone.size) && alone.front == Front::Row;
                free || tall && alone.front != Front::Nothing && !self.seated()
            })
    }

    /// Whether games leave the upper screen at its top, because it is really below the other one.
    pub(crate) fn upside_down(&self) -> bool {
        self.prefs.swap_screens && !self.is_alone()
    }

    /// Leaves out what only makes sense with two screens.
    pub(crate) fn fitting(&self, mut rows: Vec<Row>) -> Vec<Row> {
        if self.alone.is_some() {
            // The Thor on a TV still has its other screen.
            rows.retain(|row| self.docked || *row != Row::Tv);
            rows.retain(|row| {
                !matches!(
                    row,
                    Row::Ayn
                        | Row::Dim
                        | Row::Follow
                        | Row::SameLight
                        | Row::LowerLight
                        | Row::Below
                )
            });
            if self.is_overlay() {
                rows.retain(|row| *row != Row::Swap);
            }
        }
        if self.is_wide() {
            // One row is all there is, so nothing about it can be chosen. Pictures have no room.
            rows.retain(|row| {
                !matches!(
                    row,
                    Row::Face
                        | Row::Columns
                        | Row::Grid
                        | Row::FolderRows
                        | Row::Arrange
                        | Row::FolderView
                        | Row::Prints
                )
            });
        }
        rows
    }

    /// What a row says instead, where its usual words are about two screens.
    pub(crate) fn alone_text(&self, row: &Row) -> Option<&'static str> {
        self.alone?;
        Some(match row {
            Row::Night => "A light theme can be dark in the evening and at night.",
            Row::Motion => "How the large game or folder moves while you look at it.",
            Row::Power => {
                "Time left, brightness, when the screen turns off, and what each game takes from \
                 the battery."
            }
            Row::Guide => "A short tour of Cartigan.",
            Row::Keys => {
                "Turn it on in Android's list once, then come back and choose it. What you type \
                 only goes to the app that you type in."
            }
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

    /// What a place in the menu is good for.
    pub(crate) fn dock_text(&self, room: Dock) -> &'static str {
        match room {
            Dock::Quick if self.is_alone() => "Volume, theme and sounds.",
            Dock::Browser if self.is_alone() => "Opens the web browser of this device.",
            _ => room.about(),
        }
    }

    /// The only window has this size now, or `None` when each half has a screen of its own.
    pub fn stand_alone(&mut self, size: Option<(f32, f32)>) {
        let size = size.filter(|(w, h)| *w > 0.0 && *h > 0.0);
        if self.alone.map(|alone| alone.size) == size {
            return;
        }
        let front = self.front();
        self.alone = size.map(|size| {
            // What was there stays, only in another place.
            let before = stand(size, front);
            Alone { size, front, enter: Tween::still(1.0), before, finger: None, held: None }
        });
        if let (true, View::Manual { page, count }) = (self.is_alone(), self.view) {
            self.view = View::Inspect;
            self.panel = Panel::Manual { page, count };
        }
        // Another arrangement has other places for everything.
        self.forget_finger(self.clock);
        self.refresh_fold();
        self.touch_state();
        self.arrange_halves(self.clock);
        self.end_lists();
    }

    /// Recomputes foldable layout for single-window mode.
    pub(crate) fn refresh_fold(&mut self) {
        let Some(alone) = self.alone else {
            self.fold_layout = None;
            return;
        };
        let posture = crate::fold::Posture::from_hinge(self.hinge.as_ref());
        self.fold_layout =
            Some(crate::fold::FoldLayout::choose(alone.size, self.window_density, posture));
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

    /// Everything went to a TV, or came back to both screens. Not called where there is only one.
    pub fn set_docked(&mut self, docked: bool, now: f64) {
        if self.docked == docked {
            return;
        }
        self.docked = docked;
        let text = if docked {
            "Everything is on the TV now. Settings, Device can change that."
        } else {
            "Cartigan is back on both screens."
        };
        self.say(text, now);
        self.wake(now);
    }

    /// The size of the only window.
    pub fn window(&self) -> Option<(f32, f32)> {
        self.alone.map(|alone| alone.size)
    }

    /// Where both halves are in the only window. The upper one always fills it. A part of the lower
    /// one can be beyond its edge.
    pub fn halves(&self, now: f64) -> Option<[Rect; 2]> {
        let alone = self.alone?;
        match self.fold_layout {
            Some(crate::fold::FoldLayout::BookSplit { left, right }) => {
                if self.prefs.swap_screens {
                    Some([right, left])
                } else {
                    Some([left, right])
                }
            }
            Some(crate::fold::FoldLayout::TabletopSplit { top, bottom }) => Some([top, bottom]),
            _ => {
                let (w, h) = alone.size;
                let enter = alone.enter.at(now);
                Some([Rect::new(0.0, 0.0, w, h), place(alone.size, alone.front, enter)])
            }
        }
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

    /// Brings in what belongs in front of the scene, and gives both halves their size.
    pub(crate) fn arrange_halves(&mut self, now: f64) {
        let (playing, away) = (self.view == View::Playing, self.is_away());
        let (front, time) = (self.front(), self.seconds(COMES));
        if self.is_split() {
            if let Some(halves) = self.halves(now) {
                for (screen, half) in [Screen::Upper, Screen::Lower].into_iter().zip(halves) {
                    self.resize(screen, half.w, half.h);
                }
            }
            return;
        }
        let before = self.stand();
        let (Some(alone), Some(before)) = (&mut self.alone, before) else { return };
        // A game that starts is about to cover everything, so nothing comes back before that. In a
        // split screen it never does, and then the player needs the other half again.
        let fresh = playing && alone.held.is_none();
        alone.held = playing.then(|| alone.held.unwrap_or(now + HOLD));
        let stays = alone.held.is_some_and(|until| away || now < until);
        let changes = !stays && alone.front != front;
        if changes && (alone.front == Front::Whole || front == Front::Whole) {
            // The text of a report is there at once, and so is the menu after it.
            (alone.front, alone.before, alone.enter) = (front, before, Tween::still(1.0));
        } else if changes {
            (alone.front, alone.before) = (front, before);
            alone.enter = Tween::still(0.0);
            alone.enter.go(now, 1.0, time);
        }
        if fresh || changes {
            self.animate(now, if fresh { HOLD } else { time } + 0.03);
        }
        let Some(halves) = self.halves(now) else { return };
        for (screen, half) in [Screen::Upper, Screen::Lower].into_iter().zip(halves) {
            self.resize(screen, half.w, half.h);
        }
    }

    /// Handles a finger on the only window. Positions are in its pixels.
    pub fn touch_alone(&mut self, touch: Touch, x: f32, y: f32, now: f64) {
        let Some(halves) = self.halves(now) else { return };
        if self.is_split() {
            let hit = if halves[0].contains(x, y) {
                Some((Screen::Upper, halves[0]))
            } else if halves[1].contains(x, y) {
                Some((Screen::Lower, halves[1]))
            } else {
                None
            };
            let Some(alone) = &mut self.alone else { return };
            let target = match touch {
                Touch::Down => {
                    alone.finger = hit;
                    hit
                }
                Touch::Move => alone.finger,
                Touch::Up | Touch::Cancel => alone.finger.take(),
            };
            if let Some((screen, half)) = target {
                self.touch(screen, touch, x - half.x, y - half.y, now);
            }
            return;
        }
        // The large piece stands behind the free part of the lower half.
        let row = self.is_wide() && self.front() == Front::Row && self.panel == Panel::Closed;
        let free = row && !self.strip_open() && y < ABOVE * halves[1].h;
        let over = if halves[1].contains(x, y) && !free { Screen::Lower } else { Screen::Upper };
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

    /// A phone, a television, handhelds with 3:2, 4:3, 31:27 and a square, a foldable and a phone
    /// that stands.
    const WINDOWS: [(f32, f32); 9] = [
        (2400.0, 1080.0),
        (1920.0, 1080.0),
        (1280.0, 960.0),
        (640.0, 480.0),
        (720.0, 720.0),
        (960.0, 640.0),
        (1240.0, 1080.0),
        (1812.0, 2176.0),
        (1080.0, 2400.0),
    ];

    /// Pixels in a unit of it on one screen of that size.
    const SLIDERS: [((f32, f32), f32); 6] = [
        ((1920.0, 1080.0), 1.728),
        ((1280.0, 960.0), 1.536),
        ((640.0, 480.0), 0.768),
        ((720.0, 720.0), 0.86557),
        ((1812.0, 2176.0), 1.98731),
        ((1080.0, 2340.0), 1.64467),
    ];

    #[test]
    fn everything_in_front_of_the_scene_stays_in_the_window() {
        for (w, h) in WINDOWS {
            for front in [Front::Row, Front::Card, Front::Pair, Front::Whole] {
                let half = place((w, h), front, 1.0);
                assert!(half.x >= 0.0 && half.y >= 0.0, "{w} x {h}: {half:?}");
                assert!(half.x + half.w <= w && half.y + half.h <= h, "{w} x {h}: {half:?}");
                assert!(half.w > 0.4 * w && half.h > 0.6 * h, "{w} x {h}: {half:?}");
                let (piece, _) = stand((w, h), front);
                assert!(piece.x + piece.w <= w && piece.y + piece.h <= h, "{w} x {h}: {piece:?}");
                if front == Front::Pair || front == Front::Card && !is_square((w, h)) {
                    let beside = piece.x + piece.w <= half.x || piece.y + piece.h <= half.y;
                    assert!(beside, "{w} x {h}: {piece:?} and {half:?}");
                }
            }
            assert!(place((w, h), Front::Nothing, 1.0).x >= w);
        }
    }

    #[test]
    fn a_slider_over_a_game_is_as_large_as_over_the_folders() {
        // SliderCheck.java has the same numbers for Glide.java.
        for ((w, h), unit) in SLIDERS {
            let found = row_unit((w, h));
            assert!((found - unit).abs() < 0.001, "{w} x {h}: {found}");
        }
    }

    #[test]
    fn the_tallest_piece_stays_below_the_clock() {
        use crate::stage::{HEIGHT, SHELF};
        // A standard cartridge with its contacts, and how much an edge that turns to the front grows.
        const TALL: f32 = 237.0 + 15.0;
        // Where the clock ends, in shares of the window.
        const LINE: f32 = 33.0 / 460.0;
        for (w, h) in WINDOWS.into_iter().filter(|size| !is_tall(*size)) {
            for front in [Front::Row, Front::Card, Front::Pair] {
                if is_stacked((w, h), front) {
                    // It stands between the date and the clock there.
                    continue;
                }
                let (piece, high) = stand((w, h), front);
                let unit = (piece.w / layout::NARROW).min(piece.h / high);
                let top = piece.center().1 + (SHELF - TALL - HEIGHT / 2.0) * unit;
                assert!(top > LINE * h, "{w} x {h}, {front:?}: {top}");
            }
        }
    }

    #[test]
    fn the_dock_leaves_room_for_the_keys_beside_it() {
        for (w, h) in WINDOWS.into_iter().chain([(2176.0, 1812.0), (1180.0, 1024.0)]) {
            let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
            app.stand_alone(Some((w, h)));
            let (items, keys) = (app.dock_items().len(), app.actions().len());
            if !app.is_wide() || items == 0 || keys == 0 {
                continue;
            }
            let last = layout::dock(&app, items - 1);
            let key = layout::action(&app, keys - 1);
            assert!(last.x + last.w <= key.x + 0.5, "{w} x {h}: {last:?} {key:?}");
        }
    }

    #[test]
    fn a_list_on_one_screen_is_nearly_as_large_as_on_a_lower_screen_of_that_size() {
        for (w, h) in WINDOWS.into_iter().filter(|size| !is_tall(*size)) {
            let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
            app.library = crate::app::LibraryState::Ready;
            app.stand_alone(Some((w, h)));
            app.view = View::Tab(Tab::Settings);
            app.arrange_halves(1.0);
            app.arrange_halves(3.0);
            assert!(app.is_card() && app.has_arrived());
            let share = layout::lower(&app) / layout::base((w, h), Screen::Lower);
            assert!(share > 0.83, "{w} x {h}: {share}");
            // The words about a row have their place, too.
            let (piece, _) = app.stand().expect("a stage");
            assert!(app.is_covered() || piece.w > 0.3 * h, "{w} x {h}: {piece:?}");
        }
    }

    #[test]
    fn a_tv_gets_everything_and_the_choice_stays_within_reach() {
        let has_tv = |app: &App| app.rows().contains(&Row::Tv);
        let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
        app.settings_tab = 2;
        assert!(has_tv(&app));
        app.set_docked(true, 1.0);
        app.stand_alone(Some((1920.0, 1080.0)));
        assert!(app.toast().is_some_and(|text| text.contains("TV")));
        assert!(has_tv(&app) && !app.rows().contains(&Row::Swap));
        app.set_docked(false, 2.0);
        app.stand_alone(None);
        assert!(app.rows().contains(&Row::Swap));
        // A phone has no other screen, so there is nothing to choose.
        app.stand_alone(Some((2340.0, 1080.0)));
        assert!(!has_tv(&app));
    }
}

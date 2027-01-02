//! The screensaver: games jump over both screens like rubber balls, and leave light where they
//! land. Every place follows from the time alone, so both screens always agree.

use std::f32::consts::TAU;

use crate::app::{App, Menu, Panel, Screen, View};
use crate::art::hash;
use crate::geometry::Rect;
use crate::paint::{Painter, Studio};
use crate::stage::{self, Cart, Detail};
use crate::theme::{Color, FOLDERS};
use crate::tween::{ease_back, ease_in_out, ease_out, mix, phase};

/// Seconds without input until it starts. 0 is never.
pub(crate) const SAVERS: [u16; 4] = [0, 60, 120, 300];

/// Seconds until the page is dark, until the first game falls in, and until the page is back.
const DARKENS: f64 = 0.5;
const STARTS: f32 = 0.6;
const LIGHTENS: f64 = 0.25;
/// Units that something falls per second, in each second. The shorter side of a screen has 394.
const PULL: f32 = 520.0;
/// Seconds that a game stays before another one takes its place, and that the change takes.
const STAYS: f32 = 27.0;
const CHANGES: f32 = 0.35;
/// Seconds until the light of a landing is gone.
const GLOWS: f32 = 0.8;
/// Glass balls between the games.
const BALLS: usize = 7;

pub(crate) fn saver(seconds: u16) -> String {
    match seconds {
        0 => "Off".into(),
        60 => "After 1 minute".into(),
        _ => format!("After {} minutes", seconds / 60),
    }
}

#[derive(Debug, Default)]
pub(crate) struct Saver {
    /// Cartigan's first moment. Nothing was pressed before it.
    first: Option<f64>,
    /// It is on since then.
    since: Option<f64>,
    /// It was on until then.
    left: Option<f64>,
}

/// The part of both screens that something jumps in, in units.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Room {
    left: f32,
    right: f32,
    top: f32,
    floor: f32,
}

/// Something that jumps, at one moment. Its middle is in units.
#[derive(Debug, Clone, Copy)]
struct Jump {
    x: f32,
    y: f32,
    /// How many times it has landed, and how far it is into the jump after that.
    landings: u32,
    along: f32,
    /// Seconds since it landed, and where that was.
    since: f32,
    spot: f32,
}

/// Back and forth between 0 and 1 at an even pace.
fn between(t: f32) -> f32 {
    1.0 - (t.rem_euclid(2.0) - 1.0).abs()
}

/// A share from 0 to 1 that is always the same for the same number.
fn chance(number: usize, about: &str) -> f32 {
    (hash(&format!("{about}{number}")) % 1000) as f32 / 1000.0
}

impl Room {
    /// Where something of this size is after `t` seconds. It falls in from above, and then a high
    /// jump and a low one take turns.
    fn jump(&self, number: usize, size: f32, t: f32) -> Option<Jump> {
        if t < 0.0 {
            return None;
        }
        let rest = self.floor - size / 2.0;
        let start = self.top - size;
        let falls = (2.0 * (rest - start) / PULL).sqrt();
        let room = (rest - self.top - size / 2.0).max(1.0);
        let highs = [room * mix(0.72, 0.98, chance(number, "high")), room * 0.3];
        let times = highs.map(|high| 2.0 * (2.0 * high / PULL).sqrt());
        let round = times[0] + times[1];
        let (y, landings, along, since) = if t < falls {
            (start + PULL * t * t / 2.0, 0, t / falls, f32::MAX)
        } else {
            let after = t - falls;
            let rounds = (after / round).floor();
            let within = after - rounds * round;
            let low = usize::from(within >= times[0]);
            let since = within - low as f32 * times[0];
            let along = (since / times[low]).min(1.0);
            let y = rest - 4.0 * highs[low] * along * (1.0 - along);
            (y, 2 * rounds as u32 + low as u32 + 1, along, since)
        };
        let wide = (self.right - self.left - size).max(1.0);
        let pace = mix(34.0, 74.0, chance(number, "pace"));
        // Next to each other in the list, far from each other on the screen.
        let from = (number as f32 * 0.618).fract() * 2.0;
        let across = |t: f32| self.left + size / 2.0 + wide * between(from + t * pace / wide);
        let spot = across(t - if since < f32::MAX { since } else { 0.0 });
        Some(Jump { x: across(t), y, landings, along, since, spot })
    }
}

impl Jump {
    /// How it is turned, in degrees: once around in every high jump, and a wobble in a low one. It always
    /// lands upright.
    fn turn(&self, number: usize) -> [f32; 3] {
        let way = if number % 2 == 0 { 1.0 } else { -1.0 };
        let swing = (self.along * TAU).sin();
        match self.landings {
            0 => [0.0, 0.0, way * 28.0 * (1.0 - self.along)],
            n if n % 2 == 1 => {
                [way * 360.0 * ease_in_out(self.along), 8.0 * swing, way * 10.0 * swing]
            }
            _ => [way * 26.0 * swing, 0.0, -way * 17.0 * swing],
        }
    }

    /// It gives way a little where it lands.
    fn give(&self) -> f32 {
        if self.since > 1.0 {
            return 1.0;
        }
        1.0 - 0.09 * (-self.since * 9.0).exp() * (self.since * 24.0).cos()
    }
}

/// Both screens as one place, in units, with 0 in the middle at the top.
#[derive(Debug, Clone, Copy)]
struct Field {
    /// Half the width and the height of the screens, the one on top first. One window is only one.
    above: (f32, f32),
    below: Option<(f32, f32)>,
}

impl Field {
    fn of(app: &App) -> Self {
        let units = |screen: Screen| {
            let (w, h) = app.size(screen);
            let c = unit((w, h));
            (w / c / 2.0, h / c)
        };
        if let Some([(w, h), _]) = app.halves(0.0).map(|halves| halves.map(|half| (half.w, half.h)))
        {
            let c = unit((w, h));
            return Self { above: (w / c / 2.0, h / c), below: None };
        }
        let (above, below) = (units(Screen::Upper), units(Screen::Lower));
        let (above, below) = if app.upside_down() { (below, above) } else { (above, below) };
        Self { above, below: Some(below) }
    }

    /// The rooms of everything that jumps. Some games fall from one screen to the other.
    fn rooms(&self) -> Vec<Room> {
        let room = |half: f32, top: f32, floor: f32| Room { left: -half, right: half, top, floor };
        let (wide, high) = self.above;
        let Some((half, low)) = self.below else {
            return vec![room(wide, 0.0, high); 6];
        };
        let both = room(half.min(wide), 0.0, high + low);
        let (upper, lower) = (room(wide, 0.0, high), room(half, high, high + low));
        vec![both, upper, upper, lower, both, upper, both, lower]
    }
}

/// Pixels per unit.
fn unit((w, h): (f32, f32)) -> f32 {
    w.min(h) / 394.0
}

impl App {
    /// Whether the page may go away for it. Android draws some pages, and others are for reading.
    fn may_save(&self) -> bool {
        let page = matches!(self.view, View::Tab(_) | View::Inspect | View::Paused);
        let panel = match self.panel {
            Panel::Closed | Panel::Hub | Panel::Looks | Panel::Stamps | Panel::Activity => true,
            Panel::Menu(menu) => menu != Menu::Issue,
            // Someone may be looking at a picture that fills the screen.
            Panel::Gallery => !self.fills_shot(),
            _ => false,
        };
        let busy = self.entry.is_some() || self.strip_open() || self.is_erasing();
        page && panel && !busy && !self.absent() && !self.prefs.reduced_motion
    }

    /// When it starts by itself, if nothing is pressed until then.
    pub(crate) fn saver_due(&self) -> Option<f64> {
        if self.prefs.saver == 0 || self.saver.since.is_some() || !self.may_save() {
            return None;
        }
        let from = self.saver.first?.max(self.last_input);
        Some(from + f64::from(self.prefs.saver))
    }

    pub(crate) fn keep_saver(&mut self, now: f64) {
        self.saver.first.get_or_insert(now);
        if let Some(since) = self.saver.since {
            if !self.may_save() || self.last_input > since {
                self.end_saver(now);
            }
        } else if self.saver_due().is_some_and(|due| now >= due) {
            self.start_saver(now);
        }
    }

    pub(crate) fn start_saver(&mut self, now: f64) {
        if self.may_save() {
            (self.saver.since, self.saver.left) = (Some(now), None);
            self.animate(now, 0.05);
        }
    }

    /// Goes back to the page. Returns whether it was on.
    pub(crate) fn end_saver(&mut self, now: f64) -> bool {
        let Some(since) = self.saver.since.take() else { return false };
        // The page may not have been dark yet.
        let dark = ((now - since) / DARKENS).clamp(0.0, 1.0);
        self.saver.left = Some(now - LIGHTENS * (1.0 - dark));
        self.animate(now, LIGHTENS + 0.05);
        true
    }

    pub(crate) fn is_saving(&self) -> bool {
        self.saver.since.is_some()
    }

    /// How dark the page is.
    fn darkness(&self, now: f64) -> f32 {
        match (self.saver.since, self.saver.left) {
            (Some(since), _) => ((now - since) / DARKENS).clamp(0.0, 1.0) as f32,
            (None, Some(left)) => 1.0 - ((now - left) / LIGHTENS).clamp(0.0, 1.0) as f32,
            _ => 0.0,
        }
    }

    /// The game in one of the places. Another one comes after a while, never two at once.
    fn saved_game(&self, place: usize, places: usize, t: f32) -> (usize, f32) {
        let count = self.games.len();
        let own = t + place as f32 * STAYS / places as f32;
        let turn = (own / STAYS).floor();
        let within = own - turn * STAYS;
        // Any step without a common factor visits every game before one comes again.
        let common = |mut a: usize, mut b: usize| {
            while b > 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        let step = (count * 5 / 13 + 1..).find(|step| common(*step, count) == 1).unwrap_or(1);
        let start = self.saver.since.map_or(0, |since| since as usize);
        let index = (start + (turn as usize * places + place) * step) % count;
        // Those that fall in first are whole.
        let comes = if turn > 0.0 { ease_back(within / CHANGES) } else { 1.0 };
        (index, comes * (1.0 - phase(within, STAYS - CHANGES, STAYS)))
    }
}

/// The page goes dark, or comes back.
pub(crate) fn veil(app: &App, p: &mut Painter, now: f64) {
    let dark = app.darkness(now);
    if dark > 0.0 {
        p.above_figures();
        p.fill(Rect::new(0.0, 0.0, p.size.0, p.size.1), 0.0, Color::BLACK.alpha(dark));
    }
}

/// Takes the place of the page once that is dark. Returns whether it did, and then the page isn't
/// drawn at all.
pub(crate) fn draw(app: &mut App, p: &mut Painter, screen: Screen, now: f64) -> bool {
    let Some(since) = app.saver.since.filter(|_| app.darkness(now) >= 1.0) else { return false };
    if app.is_overlay() && screen == Screen::Lower {
        // One window has all of it, and this half would lie on top.
        p.foreground();
        return true;
    }
    let waves = app.theme().waves;
    p.studio = Studio::new(waves.sky, waves.deep, waves.glint, waves.accent);
    let ((w, h), c) = (p.size, unit(p.size));
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK);
    let field = Field::of(app);
    let below = !app.is_alone() && (screen == Screen::Upper) == app.upside_down();
    // From the place in both screens to the pixels of this one.
    let top = if below { field.above.1 } else { 0.0 };
    let at = |x: f32, y: f32| (w / 2.0 + x * c, (y - top) * c);
    let t = (now - since) as f32 - STARTS;
    let rooms = field.rooms();
    let color = |number: usize| Color::hex(FOLDERS[number * 5 % FOLDERS.len()].1);
    let sizes = |place: usize| mix(92.0, 124.0, chance(place, "size"));

    // Light on the floor first, so that everything else is in front of it.
    let places = rooms.len().min(app.games.len());
    let games: Vec<_> = (0..places)
        .filter_map(|n| Some((n, rooms[n].jump(n, sizes(n), t - 0.35 * n as f32)?)))
        .collect();
    let balls: Vec<_> = (0..BALLS)
        .filter_map(|n| {
            let (number, size) = (n + 20, mix(13.0, 26.0, chance(n, "ball")));
            let room = &rooms[n % rooms.len()];
            Some((number, size, room.jump(number, size, t - 0.2 - 0.5 * n as f32)?, room.floor))
        })
        .collect();
    let landings = games
        .iter()
        .map(|(n, jump)| (*n, sizes(*n), jump, rooms[*n].floor))
        .chain(balls.iter().map(|(n, size, jump, floor)| (*n, *size, jump, *floor)));
    for (number, size, jump, floor) in landings {
        if jump.since < GLOWS {
            let gone = jump.since / GLOWS;
            let (x, y) = at(jump.spot, floor);
            let wide = size * mix(0.8, 2.6, ease_out(gone)) * c;
            let rect = Rect::new(x - wide / 2.0, y - 0.05 * wide, wide, 0.1 * wide);
            let much = 0.8 * (1.0 - gone) * (1.0 - gone);
            p.soft(rect, rect.h / 2.0, 0.16 * wide, color(number).alpha(much));
        }
    }
    for (number, size, jump, _) in &balls {
        let (x, y) = at(jump.x, jump.y);
        let side = size * jump.give() * c;
        let rect = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
        p.ball(rect, 0.6, color(*number));
    }
    for (n, jump) in &games {
        let ((x, y), side) = (at(jump.x, jump.y), 1.5 * sizes(*n) * c);
        let halo = Rect::new(x, y, 0.0, 0.0).inset(-0.2 * side);
        p.soft(halo, 0.2 * side, 0.3 * side, color(*n).alpha(0.32));
    }
    p.foreground();
    for (n, jump) in games {
        let (x, y) = at(jump.x, jump.y);
        let (index, whole) = app.saved_game(n, places, t.max(0.0));
        let size = sizes(n) * jump.give() * whole * c;
        // Nothing to draw while it is on the other screen.
        if size > 1.0 && y > -size && y < h + size {
            let turn = jump.turn(n);
            stage::cart(app, p, Cart::Game(index), (x, y), size, turn, 1.0, Detail::Small);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    #[test]
    fn everything_stays_in_its_room_and_never_leaps() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.resize(Screen::Upper, 1920.0, 1080.0);
        app.resize(Screen::Lower, 1240.0, 1080.0);
        for (number, room) in Field::of(&app).rooms().into_iter().enumerate() {
            let size = 110.0;
            let mut before: Option<Jump> = None;
            for step in 0..60 * 120 {
                let now = room.jump(number, size, step as f32 / 60.0).unwrap();
                assert!(now.y <= room.floor - size / 2.0 + 0.5, "{number} at {step}");
                assert!(now.x >= room.left + size / 2.0 - 0.5, "{number} at {step}");
                assert!(now.x <= room.right - size / 2.0 + 0.5, "{number} at {step}");
                if let Some(old) = before {
                    let far = (now.x - old.x).hypot(now.y - old.y);
                    assert!(far < 20.0, "{number} at {step}: {far}");
                }
                if now.landings > 0 {
                    assert!(now.y >= room.top + size / 2.0 - 0.5, "{number} at {step}");
                }
                before = Some(now);
            }
        }
    }

    #[test]
    fn some_fall_from_one_screen_to_the_other() {
        let app = App::new(Prefs::default(), Fonts::new(None));
        let field = Field::of(&app);
        let hinge = field.above.1;
        let rooms = field.rooms();
        assert!(rooms.iter().any(|room| room.top < hinge && room.floor > hinge));
    }
}

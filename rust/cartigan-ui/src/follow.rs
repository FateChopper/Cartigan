//! The lower screen that follows the game: a map, drawn as it is explored, with energy and what the
//! player carries below it. Games without a map show their team or their numbers there, see [`page`].
//!
//! What is there comes from [`cartigan_core::live`]. All of it is drawn here from numbers, and
//! nothing is taken from the game's own pictures. A picture is only made when something changed, so
//! the game has the device to itself.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::TAU;

use cartigan_core::live::{AREAS, Chart, Heard, Known, Lines, MAP, Metroid, Page, Stock, Wish};
use cartigan_core::systems;

use crate::app::{App, Effect, Screen, View, beat};
use crate::geometry::Rect;
use crate::layout;
use crate::paint::{Align, Painter};
use crate::prefs::Seat;
use crate::theme::{Color, HEART, Theme, ThemeName};
use crate::tween::{Tween, ease_in_out, mix};

/// Pictures each second while the light on the map glides.
const LIT: f64 = 1.0 / 60.0;
/// Seconds that the light needs for the way between two answers, a little more than there are
/// between them, so it never stops on the way.
const GLIDE: f64 = 0.28;
/// Farther than this many squares is no way on foot.
const LEAP: f32 = 3.0;
/// Seconds until the map comes, goes, and changes its size.
const COMES: f64 = 0.6;
const ZOOMS: f64 = 0.4;
/// Seconds that the map stays where a finger moved it.
const HELD: f64 = 4.0;
/// Seconds that lost energy stays red.
const HURT: f64 = 0.6;
/// Below this much energy the number stays red. The game itself warns there, too.
const LOW: u16 = 30;
/// How large a square is up close, in units of the page.
const NEAR: f32 = 17.0;
/// How large it can get when only little is explored.
const LARGEST: f32 = 26.0;
/// Empty squares around what is explored.
const AROUND: f32 = 1.5;
/// Seconds without an answer until the panel says what to do.
const HINT: f64 = 15.0;
/// At so many starts, of all games together, that comes before the other cards. After that it only
/// takes its turn, once for each start.
const TIPS: u8 = 3;

/// The largest map, on each side.
const SIDE: usize = 64;
const SQUARES: usize = SIDE * SIDE;
/// The most maps of one game that are remembered.
const MAPS: usize = 64;

mod page;

/// What the game said last.
#[derive(Debug, Clone, PartialEq)]
enum Look {
    Metroid(Box<Metroid>),
    Page(Box<Page>),
}

impl Look {
    fn paused(&self) -> bool {
        match self {
            Self::Metroid(look) => look.paused,
            Self::Page(page) => page.paused,
        }
    }

    /// Where it says the player is, if it has a map.
    fn chart(&self) -> Option<Chart> {
        match self {
            Self::Page(page) => page.chart.clone(),
            Self::Metroid(look) => {
                let line = |y| (0..MAP.0).fold(0, |line, x| line | u64::from(look.seen(x, y)) << x);
                Some(Chart {
                    key: look.area.into(),
                    size: (MAP.0 as u8, MAP.1 as u8),
                    at: look.at,
                    seen: Some((0..MAP.1).map(line).collect()),
                    room: Some(look.room),
                    land: false,
                })
            }
        }
    }

    /// Whether it takes the whole panel. A few numbers go below the floating game instead.
    fn covers(&self) -> bool {
        match self {
            Self::Metroid(_) => true,
            Self::Page(page) => !page::is_small(page),
        }
    }

    /// The number whose loss is worth a warning.
    fn health(&self) -> Option<u32> {
        match self {
            Self::Metroid(look) => Some(look.energy.now.into()),
            Self::Page(page) => page::health(page),
        }
    }
}
/// The most rooms of one area.
const ROOMS: usize = 256;

/// The rooms that Samus has been in while Cartigan watched, one number for each square. The game's
/// map says which squares she has seen, but not where one room ends.
#[derive(Debug, Clone)]
struct Rooms {
    of: Box<[u16; SQUARES]>,
    known: Vec<[u8; 4]>,
}

impl Default for Rooms {
    fn default() -> Self {
        Self { of: Box::new([0; SQUARES]), known: Vec::new() }
    }
}

impl Rooms {
    /// The number of a room, from 1 up. An area has far fewer than [`ROOMS`]. Whatever claims more
    /// isn't the game, and its rooms count as one.
    fn number(&mut self, room: [u8; 4]) -> u16 {
        let place = self.known.iter().position(|known| *known == room).unwrap_or_else(|| {
            if self.known.len() < ROOMS {
                self.known.push(room);
            }
            self.known.len() - 1
        });
        place as u16 + 1
    }

    fn at(&self, x: usize, y: usize) -> u16 {
        self.of.get(y * SIDE + x).copied().unwrap_or(0)
    }

    /// Takes in where she is, and the squares of this room that are new since the last look.
    fn learn(&mut self, look: &Chart, room: [u8; 4], last: Option<&Chart>) {
        let number = self.number(room);
        self.of[look.at.1 as usize * SIDE + look.at.0 as usize] = number;
        let Some(last) = last.filter(|last| last.key == look.key && last.room == look.room) else {
            return;
        };
        let [left, top, wide, high] = room.map(usize::from);
        for y in top..(top + high).min(look.size.1.into()) {
            for x in left..(left + wide).min(look.size.0.into()) {
                if look.seen(x, y) && !last.seen(x, y) {
                    self.of[y * SIDE + x] = number;
                }
            }
        }
    }
}

/// The advice of the usual panel, during one start of a game.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Tip {
    Due,
    /// It came first, and stays one of the cards.
    First,
    /// It only takes its turn, and wasn't there yet.
    Waits,
    /// It is there now, as the card with this number.
    Shows(usize),
    Past,
}

#[derive(Debug)]
pub struct Follow {
    /// What the platform was asked for last. The outer level is empty until then.
    told: Option<Option<Wish>>,
    /// The names of the game that was looked up last, and what it is. Most games are none of these,
    /// and that is asked after every picture.
    known: RefCell<Option<([String; 4], Option<Known>)>>,
    /// The game that this was about.
    game: String,
    since: f64,
    look: Option<Look>,
    /// The map in it, with what Cartigan remembers where the game doesn't.
    chart: Option<Chart>,
    /// The last answer without a map.
    trouble: Option<Heard>,
    /// Whether this game ever showed its map.
    met: bool,
    tip: Tip,
    /// The game whose start `met`, `tip`, `rooms` and `trails` belong to. They outlast its pauses.
    stays: String,
    rooms: HashMap<u16, Rooms>,
    /// Where the player has been on maps that the game doesn't keep, while Cartigan watched.
    trails: HashMap<u16, Lines>,
    /// When a number changed last, by its place on the page.
    changed: Vec<f64>,
    /// From 0 for the usual panel to 1 for the map.
    shown: Tween,
    /// The same for a few numbers below the floating game.
    small: Tween,
    /// Where the light comes from, and when it left.
    from: ((f32, f32), f64),
    /// When this area came.
    arrived: f64,
    hurt: f64,
    /// From 0 for everything that is explored to 1 for up close.
    near: Tween,
    /// What is in the middle of the page up close, in squares.
    close: [Tween; 2],
    /// The same for everything, and how large a square is then, in units of the page.
    wide: [Tween; 3],
    /// How far a finger moved the map, in squares, and when it did last.
    pan: ((f32, f32), f64),
}

impl Follow {
    /// A game starts from its beginning, so nothing of the last time counts.
    pub(crate) fn starts_over(&mut self) {
        self.stays.clear();
    }

    /// What outlasts a pause of the game.
    fn paused(self) -> Self {
        let Self { met, tip, stays, rooms, trails, .. } = self;
        let tip = if let Tip::Shows(_) = tip { Tip::Past } else { tip };
        Self { met, tip, stays, rooms, trails, ..Self::default() }
    }
}

impl Default for Follow {
    fn default() -> Self {
        Self {
            told: None,
            known: RefCell::new(None),
            game: String::new(),
            since: 0.0,
            look: None,
            chart: None,
            trouble: None,
            met: false,
            tip: Tip::Due,
            stays: String::new(),
            rooms: HashMap::new(),
            trails: HashMap::new(),
            changed: Vec::new(),
            shown: Tween::still(0.0),
            small: Tween::still(0.0),
            from: ((0.0, 0.0), f64::MIN),
            arrived: f64::MIN,
            hurt: f64::MIN,
            near: Tween::still(1.0),
            close: [Tween::still(0.0); 2],
            wide: [Tween::still(NEAR); 3],
            pan: ((0.0, 0.0), f64::MIN),
        }
    }
}

/// Where the map is. Once nobody touches the panel its keys go, and the map takes their place.
pub(crate) fn map_place(app: &App, settled: f32) -> Rect {
    let ((w, h), c) = (app.size(Screen::Lower), layout::lower(app));
    let top = 42.0 * c;
    Rect::new(12.0 * c, top, w - 24.0 * c, h - top - mix(151.0, 94.0, settled) * c)
}

fn stock_place(app: &App, settled: f32) -> Rect {
    let ((w, h), c) = (app.size(Screen::Lower), layout::lower(app));
    Rect::new(12.0 * c, h - mix(143.0, 86.0, settled) * c, w - 24.0 * c, 74.0 * c)
}

impl App {
    /// The game to follow, if the running one is known and its emulator can answer.
    fn follow_wish(&self) -> Option<Wish> {
        let plays = self.view == View::Playing && self.begun && !self.asleep;
        if !plays || !self.prefs.follow || self.is_alone() || self.plays_below() {
            return None;
        }
        let session = self.prefs.session.as_ref()?;
        if let (Some(wish), true) = (&self.follow.told, self.follow.game == session.id) {
            // This is asked after every picture, and the answer stays for the whole game.
            return wish.clone();
        }
        let (package, _) = systems::split(session.player.as_deref()?);
        let index = self.session_game()?;
        let game = &self.games[index];
        if !package.starts_with("com.retroarch")
            || self.seat(&game.system, Some(&game.id)) != Seat::Upper
        {
            return None;
        }
        let file = game.path.rsplit('/').next().unwrap_or_default();
        let file = file.rsplit_once('.').map_or(file, |(name, _)| name);
        let known = self.follow_known([&game.system, &self.names[index], &game.title, file])?;
        Some(Wish { game: known, file: file.to_owned() })
    }

    /// Looks a game up by its system and names, but only once.
    fn follow_known(&self, own: [&str; 4]) -> Option<Known> {
        let mut last = self.follow.known.borrow_mut();
        if let Some((names, known)) = &*last
            && *names == own
        {
            return *known;
        }
        let known = Known::of(own[0], own[1..].iter().copied());
        *last = Some((own.map(str::to_owned), known));
        known
    }

    /// Tells the platform which game to listen to, whenever that changed.
    pub(crate) fn sync_follow(&mut self) {
        let wish = self.follow_wish();
        if self.follow.told.as_ref() == Some(&wish) {
            return;
        }
        let first = self.follow.told.is_none();
        let session = self.prefs.session.as_ref().filter(|_| wish.is_some());
        let game = session.map(|session| session.id.clone()).unwrap_or_default();
        if wish.is_some() {
            let old = std::mem::take(&mut self.follow);
            let near = old.near;
            // Often it only slept, or the player was on Home.
            let kept = if old.stays == game { old.paused() } else { Follow::default() };
            self.follow = Follow { since: self.clock, near, stays: game.clone(), ..kept };
        }
        self.follow.game = game;
        self.follow.told = Some(wish.clone());
        if !first || wish.is_some() {
            self.effects.push(Effect::Follow(wish));
        }
    }

    /// The platform starts over.
    pub(crate) fn forget_follow(&mut self) {
        self.follow = std::mem::take(&mut self.follow).paused();
    }

    /// Whether the panel shows the map of the game, or is on the way there.
    pub(crate) fn follows(&self) -> bool {
        self.follow.look.is_some() && self.follow.shown.target() > 0.0
    }

    /// Whether a finger on it moves a map.
    pub(crate) fn follows_map(&self) -> bool {
        self.follows() && self.follow.chart.is_some()
    }

    /// How much of a few numbers is there below the floating game, from 0 to 1.
    pub(crate) fn follow_small(&self, now: f64) -> f32 {
        if self.follow.look.is_some() { self.follow.small.at(now) } else { 0.0 }
    }

    /// How much of the map is there, from 0 to 1.
    pub(crate) fn follow_shown(&self, now: f64) -> f32 {
        if self.follow.look.is_some() { self.follow.shown.at(now) } else { 0.0 }
    }

    /// What the game answered.
    pub fn followed(&mut self, heard: Heard, now: f64) {
        if !matches!(self.follow.told, Some(Some(_))) || self.view != View::Playing {
            return;
        }
        match heard {
            Heard::Live(look) => self.follow_look(Look::Metroid(look), now),
            Heard::Page(page) => self.follow_look(Look::Page(page), now),
            other => {
                self.show_follow([0.0, 0.0], now);
                if self.follow.trouble.as_ref() != Some(&other) {
                    self.follow.trouble = Some(other);
                    self.revision += 1;
                }
            }
        }
    }

    /// The name of the game that is followed.
    fn follow_name(&self) -> &str {
        match &self.follow.told {
            Some(Some(wish)) => wish.game.name(),
            _ => "",
        }
    }

    /// Lets the page and the few numbers come or go.
    fn show_follow(&mut self, to: [f32; 2], now: f64) {
        let time = self.seconds(COMES);
        let Follow { shown, small, .. } = &mut self.follow;
        let left = shown.target() > to[0];
        let mut moves = false;
        for (tween, to) in [(shown, to[0]), (small, to[1])] {
            if (tween.target() - to).abs() > 0.001 {
                tween.go(now, to, time);
                moves = true;
            }
        }
        if left {
            self.begin_company(now);
        }
        if moves {
            self.animate(now, time + 0.02);
        }
    }

    fn follow_look(&mut self, look: Look, now: f64) {
        let calm = self.prefs.reduced_motion;
        let light = self.follow_light(now);
        let follow = &mut self.follow;
        let there = follow.shown.target() > 0.0 || follow.small.target() > 0.0;
        let last = follow.look.take().filter(|_| there);
        let before = follow.chart.take().filter(|_| there);
        let mut chart = look.chart();
        if let Some(chart) = &mut chart {
            let own = chart.key;
            if let Some(room) = chart.room {
                if follow.rooms.len() < MAPS || follow.rooms.contains_key(&own) {
                    follow.rooms.entry(own).or_default().learn(chart, room, before.as_ref());
                }
            }
            if chart.seen.is_none() {
                if follow.trails.len() >= MAPS && !follow.trails.contains_key(&own) {
                    follow.trails.clear();
                }
                let trail = follow.trails.entry(own).or_default();
                trail.resize(chart.size.1.into(), 0);
                if let Some(line) = trail.get_mut(chart.at.1 as usize) {
                    *line |= 1u64.checked_shl(chart.at.0 as u32).unwrap_or(0);
                }
                chart.seen = Some(trail.clone());
            }
        }
        let same = match (&chart, &before) {
            (Some(chart), Some(before)) => chart.key == before.key && chart.size == before.size,
            (None, None) => last.is_some(),
            _ => false,
        };
        let at = chart.as_ref().map_or((0.0, 0.0), |chart| chart.at);
        let far = (at.0 - light.0).hypot(at.1 - light.1);
        let glides = same && !calm && far < LEAP;
        follow.from = (if glides { light } else { at }, now);
        if !same {
            follow.arrived = now;
            follow.pan = ((0.0, 0.0), f64::MIN);
        }
        if let (Some(last), Some(health)) = (&last, look.health()) {
            if last.health().is_some_and(|last| health < last) {
                follow.hurt = now;
            }
        }
        page::note(&mut follow.changed, last.as_ref(), &look, now);
        let changed = last.as_ref() != Some(&look);
        // A team beside the map takes some of its room.
        let part = match &look {
            Look::Page(page) if !page.team.is_empty() => page::MAP_PART,
            _ => 1.0,
        };
        if let Some(chart) = &chart {
            self.frame_follow(chart, (same && !calm, part), now);
        }
        let moved = same && far > 0.01;
        let covers = look.covers();
        let follow = &mut self.follow;
        (follow.look, follow.chart) = (Some(look), chart);
        follow.trouble = None;
        follow.met = true;
        let to = if covers { [1.0, 0.0] } else { [0.0, 1.0] };
        if follow.shown.target() == to[0] && follow.small.target() == to[1] {
            if changed || moved {
                self.revision += 1;
            }
        } else {
            self.show_follow(to, now);
        }
    }

    /// Moves the page over the map, so that the player stays on it.
    fn frame_follow(&mut self, chart: &Chart, (moves, part): (bool, f32), now: f64) {
        let c = layout::lower(self);
        let place = map_place(self, 0.0);
        let (wide, high) = (part * place.w / c, place.h / c);
        let [left, top, right, low] = ends(chart);
        let (across, down) = (right - left + 2.0 * AROUND, low - top + 2.0 * AROUND);
        let side = (wide / across).min(high / down).min(LARGEST);
        let own = middle(chart, (wide / NEAR, high / NEAR));
        let all = ((left + right) / 2.0, (top + low) / 2.0);
        let time = if moves { ZOOMS } else { 0.0 };
        let Follow { close: [x, y], wide: [a, b, size], .. } = &mut self.follow;
        for (tween, to) in [(x, own.0), (y, own.1), (a, all.0), (b, all.1), (size, side)] {
            if !moves {
                *tween = Tween::still(to);
            } else if (tween.target() - to).abs() > 0.001 {
                tween.go(now, to, time);
            }
        }
    }

    /// The square in the middle of the page, and how large a square is, in pixels.
    fn follow_view(&self, now: f64) -> ((f32, f32), f32) {
        let follow = &self.follow;
        let near = follow.near.at(now);
        let [x, y] = follow.close.map(|tween| tween.at(now));
        let [a, b, size] = follow.wide.map(|tween| tween.at(now));
        let pan = self.follow_pan(now);
        let middle = (mix(a, x, near) + pan.0, mix(b, y, near) + pan.1);
        (middle, mix(size, NEAR, near) * layout::lower(self))
    }

    /// Where the light on the map is now, in squares.
    fn follow_light(&self, now: f64) -> (f32, f32) {
        let Some(look) = &self.follow.chart else { return (0.0, 0.0) };
        let (from, left) = self.follow.from;
        let way = ((now - left) / GLIDE).clamp(0.0, 1.0) as f32;
        (mix(from.0, look.at.0, way), mix(from.1, look.at.1, way))
    }

    /// When the map needs its next picture by itself. `settles` is when the panel goes dark.
    pub(crate) fn follow_wake(&self, now: f64, settles: Option<f64>) -> f64 {
        let follow = &self.follow;
        let came = follow.arrived.max(follow.shown.end()) + COMES;
        let ends = [follow.near.end(), came];
        let held = follow.pan.1 + HELD;
        // What a finger does gets every picture.
        if ends.iter().any(|end| now < *end) || (held..held + ZOOMS).contains(&now) {
            return now;
        }
        let glides = follow.chart.as_ref().is_some_and(|chart| chart.at != follow.from.0);
        let moves = follow.close.iter().chain(&follow.wide).any(|tween| now < tween.end());
        if glides && now < follow.from.1 + GLIDE || moves || page::moves(follow, now) {
            return beat(now, LIT);
        }
        let times = [Some(held), settles].into_iter().flatten().filter(|time| *time > now);
        // The place of everything moves a little with each minute.
        times.fold(now + 60.0, f64::min)
    }

    /// A press on the map shows everything that is explored, or goes back up close.
    pub(crate) fn zoom_follow(&mut self, now: f64) {
        if !self.follows_map() {
            return;
        }
        let near = 1.0 - self.follow.near.target().round();
        let time = self.seconds(ZOOMS);
        self.follow.near.go(now, near, time);
        self.follow.pan = ((0.0, 0.0), f64::MIN);
        self.animate_screen(Screen::Lower, now, time + 0.02);
    }

    pub(crate) fn drag_follow(&mut self, (dx, dy): (f32, f32), now: f64) {
        if !self.follows_map() {
            return;
        }
        let (_, side) = self.follow_view(now);
        let pan = self.follow_pan(now);
        let far = (SIDE as f32, SIDE as f32);
        let to = (pan.0 - dx / side, pan.1 - dy / side);
        self.follow.pan = ((to.0.clamp(-far.0, far.0), to.1.clamp(-far.1, far.1)), now);
        self.animate_screen(Screen::Lower, now, 0.02);
    }

    /// The map goes back to where Samus is by itself.
    fn follow_pan(&self, now: f64) -> (f32, f32) {
        let ((x, y), at) = self.follow.pan;
        let back = ((now - at - HELD) / ZOOMS).clamp(0.0, 1.0) as f32;
        let left = 1.0 - ease_in_out(back);
        (x * left, y * left)
    }

    /// The advice comes first when it is there, not whenever its turn is.
    pub(crate) fn say_follow_hint(&mut self, now: f64) -> bool {
        if self.follow.tip != Tip::Due || self.follow_hint(now).is_none() {
            return false;
        }
        let first = self.prefs.follow_tips < TIPS;
        self.follow.tip = if first { Tip::First } else { Tip::Waits };
        if first {
            self.prefs.follow_tips += 1;
            self.save();
        }
        first
    }

    /// The advice as a card, and whether it goes before the others.
    pub(crate) fn follow_tip(&self, now: f64) -> Option<(bool, &'static str)> {
        let hint = self.follow_hint(now)?;
        match (self.follow.tip, &self.follow.trouble) {
            (Tip::Due | Tip::Past, _) => None,
            (Tip::First, _) => Some((true, hint)),
            (_, Some(Heard::Nobody)) => Some((
                false,
                "Turn on Network Commands in RetroArch, under Settings, Network. Others on your \
                 Wi-Fi could then control it. Or turn this off in Settings, Device.",
            )),
            _ => Some((
                false,
                "This RetroArch can't tell what happens in the game, and an update can help. Or turn \
                 this off in Settings, Device.",
            )),
        }
    }

    /// The card with this number shows, and it is the advice or another one. Returns whether the
    /// advice had its turn and goes.
    pub(crate) fn note_follow_tip(&mut self, card: usize, own: bool) -> bool {
        match self.follow.tip {
            Tip::Waits if own => self.follow.tip = Tip::Shows(card),
            Tip::Shows(at) if at != card => {
                self.follow.tip = Tip::Past;
                return true;
            }
            _ => {}
        }
        false
    }

    /// Whether RetroArch didn't answer, as with Network Commands off.
    pub(crate) fn retroarch_deaf(&self) -> bool {
        matches!(self.follow.trouble, Some(Heard::Nobody))
    }

    /// What the usual panel says while a game that could show its map doesn't.
    pub(crate) fn follow_hint(&self, now: f64) -> Option<&'static str> {
        let follow = &self.follow;
        let waits = matches!(follow.told, Some(Some(_))) && !follow.met;
        if !waits || now - follow.since < HINT {
            return None;
        }
        match follow.trouble.as_ref()? {
            Heard::Nobody => Some(
                "Turn on Network Commands in RetroArch, under Settings, Network, and start it again. \
                 While it's on, others on your Wi-Fi could control RetroArch.",
            ),
            Heard::Blind => {
                Some(if follow.told.iter().flatten().any(|wish| wish.game.system() == "SNES") {
                    "This RetroArch can't tell what happens in the game. Update it, or pick the \
                     core Snes9x 2010 for this game."
                } else {
                    "This RetroArch can't tell what happens in the game. Update it to 1.19 or a \
                     newer version, or pick another core for this game."
                })
            }
            _ => None,
        }
    }
}

/// The colors of the maps, so that each is known at a glance.
fn tint(key: u16) -> Color {
    const TINTS: [u32; AREAS.len()] =
        [0x6f86d6, 0x4fae72, 0xd5705a, 0x9a90b8, 0x3f9ed0, 0xc7a04e, 0x7fa6b8];
    Color::hex(TINTS[usize::from(key) % TINTS.len()])
}

/// Draws the page over the usual panel. `settled` is how far its keys are gone, from 0 to 1.
pub(crate) fn draw(app: &App, p: &mut Painter, settled: f32, now: f64) {
    let shown = ease_in_out(app.follow_shown(now));
    let Some(look) = app.follow.look.as_ref().filter(|_| shown > 0.0) else { return };
    let (w, h) = p.size;
    let c = layout::lower(app);
    let night =
        if app.theme_name() == ThemeName::Amoled { ThemeName::Amoled } else { ThemeName::Dark };
    let t = app.dyed(night);
    let color = tint(app.follow.chart.as_ref().map_or(0, |chart| chart.key));
    // Still, so it costs nothing while the game runs.
    let whole = Rect::new(0.0, 0.0, w, h);
    if night == ThemeName::Amoled {
        p.fill(whole, 0.0, Color::BLACK.alpha(shown));
    } else {
        let back = |much: f32| t.back.mix(color, much).mix(Color::BLACK, 0.45).alpha(shown);
        p.gradient(whole, 0.0, back(0.16), back(0.04));
    }
    // Nothing stays in one place for hours, so nothing burns in.
    let turn = ((now / 60.0).floor() / 17.0).rem_euclid(1.0) as f32 * TAU;
    let much = 3.0 * c * settled;
    let drift = (much * turn.sin(), much * (2.0 * turn).cos());
    let rise = 22.0 * c * (1.0 - shown);
    heading(app, p, (&t, c), (look, color), (drift, shown));
    let place = map_place(app, settled).offset(drift.0, drift.1 + rise);
    let below = stock_place(app, settled).offset(drift.0, drift.1 + 1.6 * rise);
    match look {
        Look::Metroid(look) => {
            map(app, p, (&t, c), color, (place, shown), now);
            stocks(app, p, (&t, c), look, (below, shown), now);
        }
        Look::Page(page) => {
            page::draw(app, p, (&t, c), (page, color), ([place, below], shown), now);
        }
    }
}

/// Draws a few numbers on the card below the floating game.
pub(crate) fn draw_small(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    (place, shown): (Rect, f32),
    now: f64,
) {
    if let Some(Look::Page(page)) = &app.follow.look {
        page::small(app, p, (t, c), page, (place, shown), now);
    }
}

/// Where the player is, the time and the battery.
fn heading(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    (look, color): (&Look, Color),
    (drift, shown): ((f32, f32), f32),
) {
    let base = 28.0 * c + drift.1;
    let left = 16.0 * c + drift.0;
    let name = match look {
        Look::Metroid(look) => AREAS[usize::from(look.area).min(AREAS.len() - 1)],
        Look::Page(page) if page.place.is_empty() => app.follow_name(),
        Look::Page(page) => &page.place,
    };
    // The time and the battery stay free, and so does the word behind the name.
    let paused = look.paused();
    let room = p.size.0 - if paused { 196.0 } else { 136.0 } * c;
    let name = p.fonts.fit((21.0 * c).round(), name, room);
    let mut wide = p.text(21.0 * c, left, base, Align::Left, t.ink.alpha(shown), &name);
    if paused {
        let ink = color.mix(t.ink, 0.5).alpha(shown);
        wide +=
            10.0 * c + p.quiet(12.4 * c, left + wide + 10.0 * c, base, Align::Left, ink, "Paused");
    }
    if let Look::Page(page) = look {
        page::pips(p, (t, c), page, (left + wide + 12.0 * c, base - 7.0 * c), (room - wide, shown));
    }
    let mut x = p.size.0 - 16.0 * c + drift.0;
    let base = base - 8.0 * c;
    if let Some(level) = app.status.battery {
        let text = format!("{level}%");
        x -= p.quiet(12.0 * c, x, base, Align::Right, t.muted.alpha(shown), &text) + 9.0 * c;
    }
    p.text(12.0 * c, x, base, Align::Right, t.ink.alpha(shown), &app.status.clock);
}

/// The left, upper, right and lower end of what is explored. An open land always shows whole,
/// because where the player is in it is what there is to see.
fn ends(chart: &Chart) -> [f32; 4] {
    let (wide, high) = (chart.size.0, chart.size.1);
    if chart.land {
        return [0.0, 0.0, wide.into(), high.into()];
    }
    let (x, y) = (chart.at.0.floor(), chart.at.1.floor());
    let mut ends = [x, y, x + 1.0, y + 1.0];
    for y in 0..usize::from(high) {
        for x in (0..usize::from(wide)).filter(|x| chart.seen(*x, y)) {
            let (x, y) = (x as f32, y as f32);
            let [left, top, right, low] = ends;
            ends = [left.min(x), top.min(y), right.max(x + 1.0), low.max(y + 1.0)];
        }
    }
    ends
}

/// The middle of a page with room for so many squares. The player is on it, with as little as possible
/// of the empty space around what is explored.
fn middle(look: &Chart, (across, down): (f32, f32)) -> (f32, f32) {
    let [left, top, right, low] = ends(look);
    let along = |at: f32, from: f32, to: f32, wide: f32| {
        let (from, to) = (from - AROUND, to + AROUND);
        if to - from <= wide {
            (from + to) / 2.0
        } else {
            at.clamp(from + wide / 2.0, to - wide / 2.0)
        }
    };
    (along(look.at.0, left, right, across), along(look.at.1, top, low, down))
}

fn map(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    color: Color,
    (place, shown): (Rect, f32),
    now: f64,
) {
    let Some(look) = &app.follow.chart else { return };
    let round = 16.0 * c;
    let glass = t.panel.mix(color, 0.1).mix(Color::BLACK, 0.5);
    let ground = [glass, glass.mix(Color::BLACK, 0.18)];
    p.gradient(place, round, ground[0].alpha(shown), ground[1].alpha(shown));
    // A new map comes out of the dark. The bars overlap, so they can't be faint themselves.
    let since = app.follow.arrived.max(app.follow.shown.end());
    let came = ((now - since) / COMES).clamp(0.0, 1.0) as f32;
    let came = if app.prefs.reduced_motion { 1.0 } else { ease_in_out(came) };
    // On the way out it goes first, and the page after it.
    let leaves = app.follow.shown.target() < 1.0;
    let came = if leaves { (2.0 * shown - 1.0).max(0.0) } else { came };
    let border = Color::WHITE.alpha(0.14 * shown);
    if came <= 0.0 {
        return p.stroke(place.inset(0.6 * c), round - 0.6 * c, 1.1 * c, border);
    }
    let before = p.clip(place.inset(1.2 * c));
    let light = app.follow_light(now);
    let (center, side) = app.follow_view(now);
    let (across, down) = (place.w / side, place.h / side);
    let (cx, cy) = place.center();
    let at = |x: f32, y: f32| (cx + (x - center.0) * side, cy + (y - center.1) * side);
    let square = |x: f32, y: f32, w: f32, h: f32| {
        let (x, y) = at(x, y);
        Rect::new(x, y, w * side, h * side)
    };
    // Faint squares, so that the way still to go has a shape.
    let hair = (0.5 * c).max(1.0);
    let line = Color::WHITE.alpha(0.045 * shown);
    for x in (center.0 - across / 2.0).ceil() as i32..=(center.0 + across / 2.0) as i32 {
        p.fill(Rect::new(at(x as f32, 0.0).0 - hair / 2.0, place.y, hair, place.h), 0.0, line);
    }
    for y in (center.1 - down / 2.0).ceil() as i32..=(center.1 + down / 2.0) as i32 {
        p.fill(Rect::new(place.x, at(0.0, y as f32).1 - hair / 2.0, place.w, hair), 0.0, line);
    }
    let runs = runs(look);
    let r = 0.2 * side;
    let edge = (0.09 * side).max(1.0);
    if look.land {
        // The whole land lies there, and gets brighter where the player has been.
        let land = square(0.0, 0.0, look.size.0.into(), look.size.1.into());
        p.fill(land, r, color.mix(glass, 0.8).alpha(0.8 * shown));
        p.stroke(
            land.inset(-edge),
            r + edge,
            edge,
            color.mix(Color::WHITE, 0.3).alpha(0.4 * shown),
        );
    }
    // The same shape twice, a little larger below, which leaves a line around all of it.
    let rim = color.mix(Color::WHITE, 0.55);
    let body = color.mix(glass, 0.52);
    for (grow, ink) in [(edge, rim), (0.0, body)] {
        for (y, left, right) in &runs {
            let bar = square(*left as f32, *y as f32, (right - left) as f32, 1.0);
            p.fill(bar.inset(-grow), r + grow, ink.alpha(shown));
        }
        for (y, left, right) in seams(&runs) {
            let bar = square(left as f32, y as f32, (right - left) as f32, 0.0);
            let bar = Rect::new(bar.x - grow, bar.y - r, bar.w + 2.0 * grow, 2.0 * r);
            p.fill(bar, 0.0, ink.alpha(shown));
        }
    }
    let own = (light.0 as usize, light.1 as usize);
    let rooms = app.follow.rooms.get(&look.key).filter(|_| look.room.is_some());
    let number = |x: usize, y: usize| match rooms {
        Some(rooms) => rooms.at(x, y),
        // Without rooms, the square that the player is on counts as one.
        None => u16::from((x, y) == own),
    };
    let here = number(own.0, own.1);
    // The room that the player is in is lit.
    for (y, left, right) in &runs {
        let mut x = *left;
        while x < *right {
            let start = x;
            while x < *right && here > 0 && number(x, *y) == here {
                x += 1;
            }
            if x > start {
                let bar = square(start as f32, *y as f32, (x - start) as f32, 1.0);
                p.fill(bar, 0.0, rim.alpha(0.42 * shown));
            } else {
                x += 1;
            }
        }
    }
    // Where one room ends and the next begins, as far as Cartigan saw it.
    let wall = rim.alpha(if rooms.is_some() { 0.8 } else { 0.2 } * shown);
    for (y, left, right) in &runs {
        for x in *left..*right {
            let own = number(x, *y);
            let ends = |next: u16| rooms.is_none() || own != next;
            if x + 1 < *right && ends(number(x + 1, *y)) {
                let (x, y) = at(x as f32 + 1.0, *y as f32);
                p.fill(Rect::new(x - edge / 2.0, y, edge, side), 0.0, wall);
            }
            if look.seen(x, y + 1) && ends(number(x, y + 1)) {
                let (x, y) = at(x as f32, *y as f32 + 1.0);
                p.fill(Rect::new(x, y - edge / 2.0, side, edge), 0.0, wall);
            }
        }
    }
    // The one cyan light.
    let (x, y) = at(light.0, light.1);
    let half = (0.24 * side).max(3.4 * c);
    let spot = |half: f32| Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
    p.soft(spot(1.3 * half), 1.3 * half, 2.6 * half, t.cursor.alpha(0.75 * shown));
    p.fill(spot(half), half, Color::WHITE.alpha(shown));
    p.fill(spot(0.72 * half), 0.72 * half, t.cursor.alpha(shown));
    if came < 1.0 {
        let veil = ground.map(|color| color.alpha(shown * (1.0 - came)));
        p.gradient(place, round, veil[0], veil[1]);
    }
    p.unclip(before);
    p.stroke(place.inset(0.6 * c), round - 0.6 * c, 1.1 * c, border);
}

/// The explored squares, as bars from left to right: the line, where it begins and where it ends.
fn runs(look: &Chart) -> Vec<(usize, usize, usize)> {
    let mut runs = Vec::new();
    for y in 0..usize::from(look.size.1) {
        let mut x = 0;
        while x < usize::from(look.size.0) {
            let start = x;
            while look.seen(x, y) {
                x += 1;
            }
            if x > start {
                runs.push((y, start, x));
            } else {
                x += 1;
            }
        }
    }
    runs
}

/// Where a bar lies right below another one, their round corners would leave notches.
fn seams(runs: &[(usize, usize, usize)]) -> Vec<(usize, usize, usize)> {
    let mut seams = Vec::new();
    for (y, left, right) in runs {
        for (_, a, b) in runs.iter().filter(|(line, ..)| line + 1 == *y) {
            let (from, to) = (*left.max(a), *right.min(b));
            if from < to {
                seams.push((*y, from, to));
            }
        }
    }
    seams
}

/// Energy with its tanks, and what is left of each kind of ammunition.
fn stocks(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    look: &Metroid,
    (place, shown): (Rect, f32),
    now: f64,
) {
    use Align::Left;
    let glass = t.panel.mix(Color::BLACK, 0.25);
    p.gradient(place, 16.0 * c, glass.alpha(0.9 * shown), glass.alpha(0.76 * shown));
    p.stroke(place.inset(0.6 * c), 15.4 * c, 1.1 * c, Color::WHITE.alpha(0.14 * shown));
    let kinds =
        [(1, "Missiles", look.missiles), (2, "Super", look.supers), (3, "Power", look.bombs)];
    let kinds: Vec<_> = kinds.into_iter().filter(|(.., stock)| stock.most > 0).collect();
    let each = 72.0 * c;
    let left = place.x + 14.0 * c;
    // The part of the last tank is the number, as in the game, and full tanks stand beside it.
    let hurt = 1.0 - ((now - app.follow.hurt) / HURT).clamp(0.0, 1.0) as f32;
    let low = look.energy.now < LOW;
    let red = HEART.mix(Color::WHITE, 0.3);
    let ink = t.ink.mix(red, if low { 1.0 } else { hurt });
    p.quiet(11.4 * c, left, place.y + 19.0 * c, Left, t.muted.alpha(shown), "Energy");
    let number = format!("{:02}", look.energy.now % 100);
    // Two digits always take the same room.
    let px = 38.0 * c;
    let digit = (0..10).map(|n| p.fonts.width(px.round(), &n.to_string())).fold(0.0, f32::max);
    for (index, digit_text) in number.chars().enumerate() {
        let x = left + (index as f32 + 0.5) * digit;
        let y = place.y + 57.0 * c;
        p.text(px, x, y, Align::Center, ink.alpha(shown), &digit_text.to_string());
    }
    let tanks = usize::from(look.energy.most / 100);
    let full = usize::from(look.energy.now / 100);
    let first = left + 2.0 * digit + 12.0 * c;
    let end = place.x + place.w - 10.0 * c - each * kinds.len() as f32;
    let columns = 7;
    let step = (13.0 * c).min((end - first - 4.0 * c) / columns as f32);
    let half = 0.38 * step;
    for tank in 0..tanks.min(3 * columns) {
        let (line, column) = (tank / columns, tank % columns);
        let x = first + (column as f32 + 0.5) * step;
        // One line stands in the middle of the number.
        let lines = tanks.min(3 * columns).div_ceil(columns);
        let y = place.y + 43.0 * c - (line as f32 - (lines - 1) as f32 / 2.0) * step;
        let spot = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
        if tank < full {
            p.fill(spot, 0.32 * half, ink.alpha(shown));
        } else {
            p.stroke(spot, 0.32 * half, 1.1 * c, t.muted.alpha(0.55 * shown));
        }
    }
    if look.reserve.most > 0 {
        let text = format!("Reserve {}", look.reserve.now);
        let line = Rect::new(first, place.y + 8.0 * c, end - first, 15.0 * c);
        p.quiet_fit(11.4 * c, line, Left, t.muted.alpha(shown), &text);
    }
    for (index, (number, name, stock)) in kinds.iter().enumerate() {
        let x = end + index as f32 * each;
        let key = Rect::new(x + 3.0 * c, place.y + 7.0 * c, each - 6.0 * c, place.h - 14.0 * c);
        let chosen = look.chosen == *number;
        let top = if chosen { t.chosen() } else { t.row };
        p.fill(key, 11.0 * c, top.alpha(if chosen { 0.95 } else { 0.5 } * shown));
        if chosen {
            p.stroke(key.inset(0.8 * c), 10.2 * c, 1.7 * c, t.cursor.alpha(shown));
        }
        let line = Rect::new(key.x + 7.0 * c, key.y + 4.0 * c, key.w - 14.0 * c, 15.0 * c);
        p.quiet_fit(11.4 * c, line, Left, t.muted.alpha(shown), name);
        amount(p, (t, c), key, *stock, shown);
        shape(p, *number, (key.x + 14.0 * c, key.y + 39.0 * c), c, t.ink.alpha(0.9 * shown));
    }
}

/// What is left, and the most of it in small below.
fn amount(p: &mut Painter, (t, c): (&Theme, f32), key: Rect, stock: Stock, shown: f32) {
    let x = key.x + key.w - 7.0 * c;
    let ink = if stock.now == 0 { t.muted } else { t.ink };
    let text = stock.now.to_string();
    let px = if text.len() > 2 { 17.0 * c } else { 20.0 * c };
    p.text(px, x, key.y + 38.0 * c, Align::Right, ink.alpha(shown), &text);
    let most = format!("of {}", stock.most);
    p.quiet(10.4 * c, x, key.y + 52.0 * c, Align::Right, t.muted.alpha(shown), &most);
}

/// Simple shapes of our own: a slim missile, a heavy one, and a bomb with light around it.
fn shape(p: &mut Painter, number: u8, (x, y): (f32, f32), c: f32, ink: Color) {
    if number == 3 {
        let ball = |half: f32| Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
        p.fill(ball(4.4 * c), 4.4 * c, ink);
        p.stroke(ball(7.6 * c), 7.6 * c, 1.3 * c, ink.alpha(0.6));
        return;
    }
    let wide = if number == 2 { 3.6 } else { 2.3 } * c;
    let high = if number == 2 { 9.0 } else { 8.4 } * c;
    p.fill(Rect::new(x - wide, y - high, 2.0 * wide, 1.72 * high), wide, ink);
    // Its fins.
    let fin = Rect::new(x - 1.9 * wide, y + 0.42 * high, 3.8 * wide, 0.3 * high);
    p.fill(fin, 0.12 * high, ink.alpha(0.75));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Row;
    use crate::outfit::Outfit;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    #[test]
    fn a_game_is_looked_up_once() {
        let app = App::new(Prefs::default(), Fonts::new(None));
        let metroid = ["SNES", "Super Metroid", "Super Metroid", "Super Metroid (USA)"];
        let other = ["SNES", "Another Game", "Another Game", "Another Game (USA)"];
        for names in [other, other, metroid, metroid, other] {
            let known = app.follow_known(names);
            assert_eq!(known, (names == metroid).then_some(Known::SuperMetroid));
            let last = app.follow.known.borrow();
            assert!(last.as_ref().is_some_and(|(own, last)| *own == names && *last == known));
        }
    }

    #[test]
    fn rooms_that_never_end_take_no_memory() {
        let mut rooms = Rooms::default();
        for place in 0..70_000u32 {
            let [a, b, c, _] = place.to_le_bytes();
            let number = rooms.number([a, b, c, 1]);
            assert!((1..=ROOMS as u16).contains(&number));
        }
        assert_eq!(rooms.known.len(), ROOMS);
        assert_eq!(rooms.number([0, 0, 0, 1]), 1, "it still knows the first");
    }

    /// Whoever turns this on has to read all of it, and what it means for the Wi-Fi comes last.
    #[test]
    fn the_word_about_the_wifi_is_never_cut() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        let mut fonts = Fonts::new(None);
        let sonic = Known::of("Genesis", ["Sonic the Hedgehog"]).expect("a known game");
        let games = [Known::SuperMetroid, sonic].into_iter();
        for (game, outfit) in games.flat_map(|game| Outfit::ALL.map(|outfit| (game, outfit))) {
            app.follow.told = Some(Some(Wish { game, file: String::new() }));
            fonts.outfit = outfit;
            let (_, _, text) = app.tells(&Row::Follow);
            assert!(text.contains("Wi-Fi"));
            let lines = fonts.wrap(16.0, text, 470.0, 5);
            assert!(lines.len() <= 4, "{outfit:?} {lines:?}");
            for (w, h) in [(1240.0, 1080.0), (1024.0, 768.0), (640.0, 480.0), (1920.0, 1080.0)] {
                app.resize(Screen::Lower, w, h);
                let c = layout::lower(&app);
                for trouble in [Heard::Nobody, Heard::Blind] {
                    let nobody = trouble == Heard::Nobody;
                    app.follow.trouble = Some(trouble);
                    let text = app.follow_hint(60.0).expect("it says what to do");
                    assert!(!nobody || text.contains("Wi-Fi"));
                    let lines = fonts.wrap(11.4 * c, text, w - 110.0 * c, 4);
                    assert!(lines.len() <= 3, "{outfit:?} {w} {lines:?}");
                    app.follow.tip = Tip::Waits;
                    let (_, text) = app.follow_tip(60.0).expect("it is one of the cards");
                    assert!(!nobody || text.contains("Wi-Fi"));
                    assert!(text.contains("Settings, Device"));
                    let lines = fonts.wrap(11.4 * c, text, w - 110.0 * c, 4);
                    assert!(lines.len() <= 3, "{outfit:?} {w} {lines:?}");
                }
            }
        }
    }
}

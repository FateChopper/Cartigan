//! The stamp book: what the player did, as stamps that turn from bronze to silver and gold. They
//! raise the level of the character, and that brings frames for its picture.

use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::TAU;

use crate::app::{App, Panel, View};
use crate::audio::Sound;
use crate::diary::weekday;
use crate::geometry::Rect;
use crate::lively::Mood;
use crate::paint::{Align, Painter};
use crate::prefs::Progress;
use crate::profile;
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::{Color, Theme};
use crate::tween::{Tween, ease_out, phase};

const COLUMNS: usize = 4;
/// A game counts from here on, not when it was only started by mistake.
const PLAYED: u64 = 60;
const HOUR: u64 = 3600;

struct Stamp {
    /// Its name in the saved choices.
    key: &'static str,
    name: &'static str,
    icon: &'static Skin,
    /// What bronze, silver and gold take.
    goals: [u64; 3],
    /// What is counted: one of them, and more.
    what: [&'static str; 2],
}

const STAMPS: [Stamp; 12] = [
    Stamp {
        key: "hours",
        name: "Playtime",
        icon: &data::LINE_CLOCK,
        goals: [1, 10, 100],
        what: ["hour played", "hours played"],
    },
    Stamp {
        key: "games",
        name: "Explorer",
        icon: &data::LINE_GAMEPAD,
        goals: [3, 15, 50],
        what: ["game tried", "different games played"],
    },
    Stamp {
        key: "devoted",
        name: "Devoted",
        icon: &data::LINE_HEART,
        goals: [2, 15, 60],
        what: ["hour in one game", "hours in one game"],
    },
    Stamp {
        key: "systems",
        name: "Traveler",
        icon: &data::LINE_GLOBE,
        goals: [2, 5, 10],
        what: ["system played", "systems played"],
    },
    Stamp {
        key: "finished",
        name: "Finisher",
        icon: &data::LINE_TROPHY,
        goals: [1, 5, 20],
        what: ["game marked as finished", "games marked as finished"],
    },
    Stamp {
        key: "row",
        name: "On a roll",
        icon: &data::LINE_BOLT,
        goals: [3, 7, 21],
        what: ["day in a row", "days in a row"],
    },
    Stamp {
        key: "days",
        name: "Regular",
        icon: &data::LINE_CHART,
        goals: [5, 30, 150],
        what: ["day with a game", "days with a game"],
    },
    Stamp {
        key: "weekends",
        name: "Weekender",
        icon: &data::LINE_SUN,
        goals: [2, 12, 40],
        what: ["Saturday or Sunday", "Saturdays and Sundays"],
    },
    Stamp {
        key: "mix",
        name: "Mixtape",
        icon: &data::LINE_SHUFFLE,
        goals: [3, 5, 8],
        what: ["game in one day", "games in one day"],
    },
    Stamp {
        key: "favorites",
        name: "Fan",
        icon: &data::LINE_STAR,
        goals: [3, 10, 30],
        what: ["favorite", "favorites"],
    },
    Stamp {
        key: "notes",
        name: "Notebook",
        icon: &data::LINE_NOTE,
        goals: [1, 5, 20],
        what: ["note about a game", "notes about games"],
    },
    Stamp {
        key: "shelves",
        name: "Librarian",
        icon: &data::LINE_SHELF,
        goals: [1, 3, 6],
        what: ["shelf of your own", "shelves of your own"],
    },
];
const METALS: [&str; 3] = ["bronze", "silver", "gold"];

/// A frame around the profile picture, and the level that brings it.
const FRAMES: [(&str, u32); 5] =
    [("Plain", 1), ("Bronze", 4), ("Silver", 10), ("Gold", 18), ("Rainbow", 28)];

/// What isn't saved about the book.
#[derive(Debug, Clone, Default)]
pub(crate) struct Stamps {
    /// Something happened that can bring a stamp.
    pub(crate) due: bool,
    /// Stamps that the player hasn't seen on the page yet.
    pub(crate) fresh: BTreeSet<usize>,
    /// Those that come down while the page opens, and since when.
    pub(crate) lands: (BTreeSet<usize>, f64),
}

/// How many of the goals are reached.
fn reached(goals: [u64; 3], count: u64) -> u8 {
    goals.iter().filter(|goal| count >= **goal).count() as u8
}

/// The longest row of days that follow each other.
fn longest(days: impl Iterator<Item = i64>) -> u64 {
    let (mut best, mut row, mut last) = (0, 0, None);
    for day in days {
        row = if last == Some(day - 1) { row + 1 } else { 1 };
        last = Some(day);
        best = best.max(row);
    }
    best
}

/// The lighter and the darker color of a metal, from 1.
fn metal(tier: u8) -> [Color; 2] {
    match tier {
        1 => [Color::hex(0xe9a877), Color::hex(0xa8623a)],
        2 => [Color::hex(0xf0f5f9), Color::hex(0x93a4b4)],
        _ => [Color::hex(0xffe48a), Color::hex(0xdc9a1c)],
    }
}

impl App {
    /// What the player reached so far, by stamp.
    fn stamp_counts(&self) -> [u64; STAMPS.len()] {
        let prefs = &self.prefs;
        let played = |seconds: &u64| *seconds >= PLAYED;
        let systems: BTreeSet<&str> = self
            .games
            .iter()
            .filter(|game| prefs.play_seconds.get(&game.id).is_some_and(played))
            .map(|game| game.system.as_str())
            .collect();
        let days = || prefs.diary.iter().filter(|(_, games)| games.values().sum::<u64>() >= PLAYED);
        let finished = prefs.progress.values().filter(|stage| **stage == Progress::Finished);
        let own = |name: &str| match name {
            "hours" => prefs.play_seconds.values().sum::<u64>() / HOUR,
            "games" => prefs.play_seconds.values().filter(|seconds| played(seconds)).count() as u64,
            "devoted" => prefs.play_seconds.values().max().copied().unwrap_or(0) / HOUR,
            "systems" => systems.len() as u64,
            "finished" => finished.clone().count() as u64,
            "row" => longest(days().map(|(day, _)| *day)),
            "days" => days().count() as u64,
            "weekends" => days().filter(|(day, _)| weekday(**day) >= 5).count() as u64,
            "mix" => {
                let most =
                    |games: &BTreeMap<String, u64>| games.values().filter(|s| played(s)).count();
                prefs.diary.values().map(most).max().unwrap_or(0) as u64
            }
            "favorites" => prefs.favorites.len() as u64,
            "notes" => prefs.notes.values().filter(|note| !note.trim().is_empty()).count() as u64,
            _ => prefs.shelves.len() as u64,
        };
        std::array::from_fn(|index| own(STAMPS[index].key))
    }

    fn stamp(&self, index: usize) -> u8 {
        let kept = self.prefs.stamps.as_ref();
        kept.and_then(|kept| kept.get(STAMPS[index].key)).copied().unwrap_or(0).min(3)
    }

    /// Every stamp raises it by one, and so does every better metal.
    pub(crate) fn level_of_player(&self) -> u32 {
        1 + (0..STAMPS.len()).map(|index| u32::from(self.stamp(index))).sum::<u32>()
    }

    /// The frame that the player chose, if it is theirs.
    pub(crate) fn picture_frame(&self) -> usize {
        let own = self.prefs.picture_frame;
        FRAMES
            .get(own)
            .map_or(0, |(_, level)| if self.level_of_player() >= *level { own } else { 0 })
    }

    /// How many stamps wait to be looked at.
    pub(crate) fn fresh_stamps(&self) -> usize {
        self.stamps.fresh.len()
    }

    /// Looks for new stamps, but never while a game or anything else has the player's attention.
    pub(crate) fn keep_stamps(&mut self, now: f64) {
        let free = matches!(self.view, View::Tab(_) | View::Paused | View::Inspect)
            && matches!(self.panel, Panel::Closed)
            && self.entry.is_none()
            && self.saver.is_none()
            && !self.absent();
        if !self.stamps.due || !free || self.games.is_empty() {
            return;
        }
        self.stamps.due = false;
        let first = self.prefs.stamps.is_none();
        let before = self.level_of_player();
        let counts = self.stamp_counts();
        let mut new = Vec::new();
        for (index, stamp) in STAMPS.iter().enumerate() {
            let tier = reached(stamp.goals, counts[index]);
            // A stamp stays, also when a favorite or a game goes.
            if tier > self.stamp(index) {
                self.prefs.stamps.get_or_insert_default().insert(stamp.key.into(), tier);
                new.push((index, tier));
            }
        }
        if new.is_empty() {
            return;
        }
        self.save();
        self.stamps.fresh.extend(new.iter().map(|(index, _)| *index));
        let level = self.level_of_player();
        let frame = FRAMES.iter().rev().find(|(_, needs)| (before + 1..=level).contains(needs));
        let text = match (new.as_slice(), frame) {
            _ if first => format!("Your new stamp book starts at level {level}"),
            (_, Some((name, _))) => {
                format!("Level {level}! The {} frame is yours", name.to_lowercase())
            }
            ([(index, tier)], _) => {
                format!("New stamp: {}, {}", STAMPS[*index].name, METALS[usize::from(*tier) - 1])
            }
            _ => format!("{} new stamps", new.len()),
        };
        self.say(text, now);
        if !first {
            self.sound(Sound::Welcome);
            self.feel(Mood::Proud, now);
        }
        self.animate(now, 0.4);
    }

    pub(crate) fn open_stamps(&mut self, now: f64) {
        let fresh = std::mem::take(&mut self.stamps.fresh);
        let first = fresh.first().copied().unwrap_or(0);
        self.stamps.lands = (fresh, now);
        // The page itself says it better.
        self.toast = None;
        self.maker = 0;
        self.closeup = Tween::still(0.0);
        self.open_room(Panel::Stamps, Spot::Stamp(first), now);
        self.animate(now, 0.5 + 0.12 * STAMPS.len() as f64);
    }

    pub(crate) fn use_stamp(&mut self, spot: Spot, now: f64) {
        match spot {
            Spot::Frame(index) => {
                let (name, needs) = FRAMES[index.min(FRAMES.len() - 1)];
                if self.level_of_player() < needs {
                    self.say(
                        format!("The {} frame comes with level {needs}", name.to_lowercase()),
                        now,
                    );
                    return self.sound(Sound::Edge);
                }
                self.prefs.picture_frame = index;
                self.save();
                self.sound(Sound::Select);
            }
            // It comes down once more, only for fun.
            Spot::Stamp(index) if self.stamp(index) > 0 => {
                self.stamps.lands = (BTreeSet::from([index]), now);
                self.sound(Sound::Insert);
                self.feel(Mood::Hop, now);
            }
            _ => self.sound(Sound::Edge),
        }
        self.animate(now, 0.6);
    }

    /// How far a stamp has come down, from 0 to 1.
    fn landed(&self, index: usize, now: f64) -> f32 {
        let (lands, since) = &self.stamps.lands;
        let Some(place) = lands.iter().position(|own| *own == index) else { return 1.0 };
        if self.prefs.reduced_motion {
            return 1.0;
        }
        let wait = if lands.len() > 1 || self.changed == *since { 0.25 } else { 0.0 };
        phase((now - since) as f32, wait + 0.1 * place as f32, wait + 0.1 * place as f32 + 0.3)
    }
}

pub(crate) fn spots(at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 10.0, 82.0, 34.0), Spot::Back)];
    all.extend((0..STAMPS.len()).map(|index| {
        let (column, row) = ((index % COLUMNS) as f32, (index / COLUMNS) as f32);
        (at(14.0 + 98.0 * column, 54.0 + 70.0 * row, 94.0, 66.0), Spot::Stamp(index))
    }));
    all.extend(
        (0..FRAMES.len())
            .map(|index| (at(100.0 + 62.0 * index as f32, 296.0, 58.0, 62.0), Spot::Frame(index))),
    );
    all
}

/// The ring around the profile picture. The picture goes on top, a little smaller.
pub(crate) fn frame(p: &mut Painter, rect: Rect, index: usize) {
    let round = rect.h / 2.0;
    match index {
        1..=3 => {
            let [light, dark] = metal(index as u8);
            p.gradient(rect, round, light, dark);
            // The inner edge catches the light from the other side.
            let edge = rect.inset(rect.h * 0.035);
            p.gradient(edge, edge.h / 2.0, dark, light);
        }
        4 => {
            const BEADS: usize = 60;
            p.fill(rect, round, Color::WHITE);
            let side = rect.h * 0.13;
            for bead in 0..BEADS {
                let turn = bead as f32 / BEADS as f32;
                let (sin, cos) = (turn * TAU).sin_cos();
                let far = round - side / 2.0;
                let (x, y) = rect.center();
                let place =
                    Rect::new(x + far * sin - side / 2.0, y - far * cos - side / 2.0, side, side);
                p.fill(place, side / 2.0, rainbow(turn));
            }
        }
        _ => p.fill(rect, round, Color::WHITE),
    }
}

fn rainbow(turn: f32) -> Color {
    let wave = |shift: f32| 0.62 + 0.36 * ((turn + shift) * TAU).cos();
    Color([wave(0.0), wave(-1.0 / 3.0), wave(1.0 / 3.0), 1.0])
}

/// One stamp, or its empty place.
fn stamp(p: &mut Painter, t: &Theme, c: f32, disc: Rect, icon: &Skin, tier: u8, down: f32) {
    let round = disc.h / 2.0;
    let mark = |p: &mut Painter, rect: Rect, ink: Color| {
        let ((x, y), half) = (rect.center(), rect.h * 0.25);
        p.icon(icon, Rect::new(x - half, y - half, 2.0 * half, 2.0 * half), ink);
    };
    if tier == 0 || down < 1.0 {
        p.fill(disc, round, t.row);
        p.stroke(disc, round, 1.1 * c, t.edge);
        mark(p, disc, t.muted.alpha(0.55));
    }
    if tier == 0 || down <= 0.0 {
        return;
    }
    // It comes from above and presses down a little further than it stays.
    let press = (down * std::f32::consts::PI).sin();
    let disc = disc.scaled(1.0 + 0.7 * (1.0 - ease_out(down)) - 0.06 * press * down);
    let (round, alpha) = (disc.h / 2.0, (down * 3.0).min(1.0));
    let [light, dark] = metal(tier).map(|color| color.alpha(alpha));
    let far = 1.6 + 7.0 * (1.0 - down);
    p.soft(disc.offset(0.0, far * c), round, 2.0 * far * c, dark.alpha(0.5));
    p.gradient(disc, round, light, dark);
    let inner = disc.inset(disc.h * 0.075);
    p.gradient(inner, inner.h / 2.0, dark.mix(light, 0.3), light.mix(dark, 0.12));
    let line = disc.inset(disc.h * 0.12);
    p.stroke(line, line.h / 2.0, 0.8 * c, Color::WHITE.alpha(0.5 * alpha));
    let ink = dark.mix(Color::BLACK.alpha(alpha), 0.62);
    mark(p, disc.offset(0.0, 0.8 * c), Color::WHITE.alpha(0.55 * alpha));
    mark(p, disc, ink);
}

pub(crate) fn draw(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    use Align::{Center, Left, Right};
    let (t, c) = (desk.t, desk.c);
    let at =
        |left: f32, top: f32, w: f32, h: f32| Rect::new(x + left * c, y + top * c, w * c, h * c);
    let level = app.level_of_player();
    p.text_fit(18.0 * c, at(20.0, 7.0, 130.0, 24.0), Left, t.ink, "Stamp book");
    p.text_fit(12.4 * c, at(160.0, 9.0, 152.0, 20.0), Right, t.ink, &format!("Level {level}"));
    // How far it is to the next frame.
    let next = FRAMES.iter().find(|(_, needs)| *needs > level);
    let from =
        FRAMES.iter().rev().find(|(_, needs)| *needs <= level).map_or(1, |(_, level)| *level);
    let part = next.map_or(1.0, |(_, needs)| (level - from) as f32 / (needs - from) as f32);
    let track = at(20.0, 34.0, 292.0, 6.0);
    p.fill(track, 3.0 * c, t.edge.alpha(0.6));
    if part > 0.0 {
        p.fill(Rect { w: (track.w * part).max(track.h), ..track }, 3.0 * c, t.accent);
    }
    let counts = app.stamp_counts();
    // About the chosen one.
    let hint = match desk.spot {
        Spot::Stamp(index) => {
            let (stamp, tier) = (&STAMPS[index], app.stamp(index));
            let count = counts[index];
            let what = |count: u64| stamp.what[usize::from(count != 1)];
            match stamp.goals.get(usize::from(tier)) {
                Some(goal) => {
                    let metal = METALS[usize::from(tier)];
                    format!("{count} of {goal} {} for {metal}", what(*goal))
                }
                None => {
                    let count = count.max(stamp.goals[2]);
                    format!("{count} {}. All yours!", what(count))
                }
            }
        }
        Spot::Frame(index) if level < FRAMES[index].1 => {
            format!("{} comes with level {}", FRAMES[index].0, FRAMES[index].1)
        }
        Spot::Frame(index) => format!("{} frame for your picture", FRAMES[index].0),
        _ => String::new(),
    };
    p.text_fit(12.4 * c, at(14.0, 268.0, 390.0, 20.0), Center, t.ink, &hint);
    p.text_fit(12.0 * c, at(20.0, 306.0, 76.0, 20.0), Left, t.ink, "Picture");
    p.text_fit(12.0 * c, at(20.0, 322.0, 76.0, 20.0), Left, t.ink, "frame");
    let held = app.held(now);
    for (rect, spot) in spots {
        let near = desk.near(*spot);
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Stamp(index) => {
                let (own, tier) = (&STAMPS[index], app.stamp(index));
                let round = 14.0 * c;
                desk.ring(p, *rect, round, near);
                p.fill(rect.offset(0.0, 1.2 * c), round, t.edge.alpha(0.8));
                p.fill(*rect, round, t.panel);
                let side = 43.0 * c;
                let middle = rect.center().0;
                let disc = Rect::new(middle - side / 2.0, rect.y + 5.0 * c, side, side);
                stamp(p, t, c, disc, own.icon, tier, app.landed(index, now));
                let line =
                    Rect::new(rect.x + 3.0 * c, rect.y + 49.5 * c, rect.w - 6.0 * c, 14.0 * c);
                p.text_fit(
                    10.2 * c,
                    line,
                    Center,
                    if tier > 0 { t.ink } else { t.muted },
                    own.name,
                );
                // How far it is to the next metal.
                if let Some(goal) = own.goals.get(usize::from(tier)) {
                    let before = if tier == 0 { 0 } else { own.goals[usize::from(tier) - 1] };
                    let count = counts[index].clamp(before, *goal);
                    let part = (count - before) as f32 / (goal - before) as f32;
                    let track =
                        Rect::new(rect.x + 6.0 * c, disc.y + 6.0 * c, 3.0 * c, side - 12.0 * c);
                    p.fill(track, 1.5 * c, t.edge.alpha(0.6));
                    let high = track.h * part;
                    let done = Rect { y: track.y + track.h - high, h: high, ..track };
                    if high >= track.w {
                        p.fill(done, 1.5 * c, t.accent);
                    }
                }
            }
            Spot::Frame(index) => {
                let (name, needs) = FRAMES[index];
                let side = 42.0 * c;
                let disc = Rect::new(rect.center().0 - side / 2.0, rect.y + 2.0 * c, side, side);
                if near > 0.0 {
                    let far = 3.4 * c * near;
                    let line = disc.inset(-far);
                    p.stroke(line, side / 2.0 + far, 2.2 * c, t.cursor.alpha(near));
                }
                p.soft(disc.offset(0.0, 1.4 * c), side / 2.0, 3.0 * c, Color::BLACK.alpha(0.2));
                frame(p, disc, index);
                let inside = disc.inset(3.4 * c);
                if level < needs {
                    p.fill(inside, inside.h / 2.0, t.row);
                    p.text_fit(13.0 * c, inside, Center, t.muted, &needs.to_string());
                } else {
                    profile::face(app, p, inside, held);
                }
                let worn = app.picture_frame() == index;
                let line = Rect::new(rect.x, disc.y + side + 2.5 * c, rect.w, 14.0 * c);
                p.text_fit(10.2 * c, line, Center, if worn { t.ink } else { t.muted }, name);
                if worn {
                    let mark =
                        Rect::new(disc.x + side - 13.0 * c, disc.y - 1.0 * c, 14.0 * c, 14.0 * c);
                    p.fill(mark, 7.0 * c, t.accent);
                    p.stroke(mark, 7.0 * c, 0.9 * c, t.on_accent);
                    desk.icon(p, mark, &data::LINE_CHECK, 9.0, t.on_accent);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_of_days_are_counted() {
        assert_eq!(longest([].into_iter()), 0);
        assert_eq!(longest([4].into_iter()), 1);
        assert_eq!(longest([1, 2, 5, 6, 7, 9].into_iter()), 3);
    }

    #[test]
    fn every_stamp_gets_harder_and_every_frame_can_be_reached() {
        for stamp in &STAMPS {
            assert!(stamp.goals.is_sorted_by(|a, b| a < b), "{}", stamp.name);
            assert_eq!(reached(stamp.goals, stamp.goals[1]), 2);
        }
        let keys: BTreeSet<_> = STAMPS.iter().map(|stamp| stamp.key).collect();
        assert_eq!(keys.len(), STAMPS.len());
        assert!(FRAMES.iter().all(|(_, level)| *level <= 1 + 3 * STAMPS.len() as u32));
    }
}

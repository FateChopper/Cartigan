//! The pictures that the device took of its screen: a page with all of them, whose upper screen
//! shows the chosen one large. On a device with two screens, one picture can hold both of them. Then
//! each half goes back to the screen that it came from.
//!
//! Android finds the pictures and knows what the player lets Cartigan see. They stay where they are,
//! and nothing here sends one anywhere. Which game one belongs to follows from its name, or from what
//! ran in that minute. Otherwise nobody guesses.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::app::{App, Button, Effect, Panel, Screen};
use crate::art::{Image, Source};
use crate::audio::Sound;
use crate::diary;
use crate::draw::title;
use crate::geometry::{Mat4, Rect};
use crate::hub;
use crate::layout::{self, Action};
use crate::paint::{ART_CELL, Align, Camera, LAYER_PICTURE, Paint, Painter};
use crate::rooms::{self, Spot};
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::theme::{Color, SHADOW, Theme};
use crate::tween::{Tween, ease_out, mix, phase};

/// Pictures side by side, their size, and the free units between them.
const COLUMNS: usize = 3;
const TILE: (f32, f32) = (127.0, 71.4);
const GAP: f32 = 7.5;
const PITCH: f32 = TILE.1 + GAP;
/// Where the pictures begin: from the left, and from the top of the page.
const LEFT: f32 = 11.0;
const TOP: f32 = 84.0;
/// Free units above the first row and below the last one, for the light around the chosen one.
const PAD: f32 = 6.0;
/// The keys below them.
const KEYS: (f32, f32) = (314.0, 38.0);
/// Seconds that a choice rests before its picture loads in full, so that nobody who only passes by
/// has to wait for it, and seconds until that has taken the place of the small one.
const RESTS: f64 = 0.16;
const CLEARS: f64 = 0.16;
/// Seconds to the next picture, and until one fills the screen.
const GOES: f64 = 0.34;
const GROWS: f64 = 0.34;
/// Seconds that the words stay on a picture that fills the screen, and in which they go.
const TOLD: f64 = 2.4;
const FADES: f64 = 0.4;
/// Seconds in which the pictures of another game come in.
const ARRIVES: f64 = 0.26;
/// Stretches of play that Cartigan remembers.
const STRETCHES: usize = 300;
/// The largest number of pictures on the page. The oldest ones stay in Android's own gallery.
const MOST: usize = 5_000;

/// What the player lets Cartigan see.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Reach {
    /// Nobody asked Android yet.
    #[default]
    Unknown,
    Nothing,
    /// Only those that the player picked.
    Some,
    All,
}

/// What Android does with these pictures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Order {
    /// Tell [`App::set_shots`] what there is, now and whenever that changes.
    Look,
    /// Nobody looks at them any more.
    Rest,
    /// Ask the player for access to them.
    Ask,
    /// Let the player choose an app that gets this one.
    Share(String),
    /// Ask the player whether this one may go.
    Drop(String),
}

/// One picture.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Shot {
    pub uri: String,
    /// Its folder, such as `Pictures/Screenshots/`, and the name of the file.
    pub path: String,
    pub name: String,
    /// When the file came, in minutes since January 1, 1970, where the player is.
    pub at: i64,
    /// Its size in pixels, or 0 if Android doesn't know it.
    pub width: u32,
    pub height: u32,
}

/// A time in which one game ran, in minutes since January 1, 1970, where the player is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stretch {
    pub id: String,
    pub from: i64,
    pub to: i64,
}

/// Which pictures show.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Group {
    All,
    /// Those of one game, by its ID.
    Game(String),
    Others,
}

/// What a finger moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    /// The small pictures, up and down.
    Page,
    /// The large one, to the next.
    Belt,
}

#[derive(Debug)]
pub(crate) struct Gallery {
    reach: Reach,
    /// All pictures, the newest first, and the game of each.
    all: Vec<Shot>,
    games: Vec<Option<String>>,
    groups: Vec<Group>,
    group: usize,
    /// Those of the open group, by their place among all.
    shown: Vec<usize>,
    /// The chosen one, by its place among those.
    chosen: usize,
    since: f64,
    /// Where the upper screen is on its way through them.
    belt: Tween,
    /// How much of the screen the large one takes: 0 for its frame, 1 for everything.
    whole: Tween,
    /// How far the page moved up, in units.
    scroll: Tween,
    held: Option<Held>,
    /// When the pictures of another group came, and from which side.
    turned: (f64, f32),
    /// When the player last did something while one filled the screen.
    touched: f64,
    /// The large pictures on the graphics chip, and since when they are sharp.
    slots: [String; 2],
    clear: [Option<f64>; 2],
    slot: usize,
    /// Which way the player went last, because the next one there gets ready.
    forward: bool,
    /// How often something else took the place of all that showed.
    turns: usize,
    /// The lower screen has such a picture, too.
    lent: bool,
    /// What Android was told last.
    told: bool,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            reach: Reach::Unknown,
            all: Vec::new(),
            games: Vec::new(),
            groups: vec![Group::All],
            group: 0,
            shown: Vec::new(),
            chosen: 0,
            since: 0.0,
            belt: Tween::still(0.0),
            whole: Tween::still(0.0),
            scroll: Tween::still(0.0),
            held: None,
            turned: (f64::MIN, 0.0),
            touched: 0.0,
            slots: Default::default(),
            clear: [None; 2],
            slot: 0,
            forward: true,
            turns: 0,
            lent: false,
            told: false,
        }
    }
}

// What a file says -------------------------------------------------------------------------------

/// Whether a picture shows a screen that somebody played on. Programs that look for covers have
/// folders with that name too, and what is in there came from the internet.
fn is_shot(path: &str, name: &str) -> bool {
    const FOUND: [&str; 7] =
        ["downloaded_media", "downloaded_images", "media", "skraper", "launchbox", "roms", "rom"];
    let path = path.to_lowercase();
    let own = path.strip_prefix("android/media/").unwrap_or(&path);
    let mut parts = own.split('/');
    let taken = path.contains("screenshot") || name.to_lowercase().starts_with("screenshot");
    taken && !parts.any(|part| FOUND.contains(&part))
}

/// The groups of digits in a name, as text, with the place where each starts.
fn digits(name: &str) -> Vec<(usize, &str)> {
    let mut all = Vec::new();
    let mut from = None;
    for (at, c) in name.char_indices().chain([(name.len(), ' ')]) {
        match (c.is_ascii_digit(), from) {
            (true, None) => from = Some(at),
            (false, Some(start)) => {
                all.push((start, &name[start..at]));
                from = None;
            }
            _ => {}
        }
    }
    all
}

/// The day of a date, counted from January 1, 1970.
fn day_of(year: i64, month: i64, day: i64) -> Option<i64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || !(2000..2100).contains(&year) {
        return None;
    }
    // Years that start in March have their odd day at the end.
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let era = y.div_euclid(400);
    let of_era = y.rem_euclid(400);
    let days = of_era * 365 + of_era / 4 - of_era / 100 + (153 * m + 2) / 5 + day - 1;
    Some(era * 146_097 + days - 719_468)
}

/// The minute that a file name tells, and where in the name it starts. It is better than the time
/// of the file, which changes when somebody copies it. Android, RetroArch and Dolphin write
/// `20261224-151300`, `261224-151300` and `2026-12-24_15-13-00`.
fn minute_in(name: &str) -> Option<(i64, usize)> {
    let all = digits(name);
    let number = |text: &str| text.parse::<i64>().ok();
    let minute = |date: Option<i64>, time: &str| {
        let (hour, minute) = (number(time.get(0..2)?)?, number(time.get(2..4)?)?);
        (hour < 24 && minute < 60).then(|| Some(date? * 1440 + hour * 60 + minute))?
    };
    // The last one counts, because the title of a game can have numbers.
    (0..all.len()).rev().find_map(|first| {
        let (start, date) = all[first];
        let rest = &all[first + 1..];
        let found = match (date.len(), rest) {
            (8, [(_, time), ..]) if time.len() >= 6 => {
                let [y, m, d] = [&date[..4], &date[4..6], &date[6..]].map(number);
                minute(day_of(y?, m?, d?), time)
            }
            (6, [(_, time), ..]) if time.len() == 6 => {
                let [y, m, d] = [&date[..2], &date[2..4], &date[4..]].map(number);
                minute(day_of(2000 + y?, m?, d?), time)
            }
            (4, [(_, m), (_, d), (_, hour), (_, minutes), ..])
                if [m, d, hour, minutes].iter().all(|part| part.len() == 2) =>
            {
                let [y, m, d] = [date, m, d].map(number);
                minute(day_of(y?, m?, d?), &format!("{hour}{minutes}"))
            }
            _ => None,
        };
        found.map(|minute| (minute, start))
    })
}

/// The file of a game without what is behind its last dot.
fn stem(path: &str) -> &str {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
}

/// What took it, if its folder tells.
fn maker(path: &str) -> Option<&'static str> {
    let path = path.to_lowercase();
    [("retroarch", "RetroArch"), ("psp/", "PPSSPP"), ("dolphin", "Dolphin")]
        .into_iter()
        .find_map(|(part, name)| path.contains(part).then_some(name))
}

impl Shot {
    /// The size of the picture, or the usual one until that is known.
    fn shape(&self) -> (f32, f32) {
        match (self.width, self.height) {
            (0, _) | (_, 0) => (16.0, 9.0),
            (w, h) => (w as f32, h as f32),
        }
    }
}

impl crate::prefs::Prefs {
    /// Writes down that a game ran until this minute.
    pub(crate) fn note_stretch(&mut self, id: &str, seconds: f64, to: i64) {
        let from = to - (seconds / 60.0).ceil() as i64;
        match self.stretches.last_mut() {
            // It went on after a pause.
            Some(last) if last.id == id && from <= last.to + 1 && to >= last.to => last.to = to,
            _ => self.stretches.push(Stretch { id: id.to_owned(), from, to }),
        }
        let extra = self.stretches.len().saturating_sub(STRETCHES);
        self.stretches.drain(..extra);
    }

    /// The game that ran in a minute, unless there were two.
    fn played_at(&self, minute: i64) -> Option<&str> {
        let mut ran = self.stretches.iter().filter(|own| (own.from..=own.to).contains(&minute));
        let first = ran.next()?;
        ran.all(|other| other.id == first.id).then_some(&first.id)
    }
}

// The page ---------------------------------------------------------------------------------------

impl App {
    /// The minute it is now, where the player is. The clock at the top can be older than this.
    pub(crate) fn minute_now(&self, now: f64) -> Option<i64> {
        let since = self.status_at.map_or(0.0, |at| (now - at).max(0.0));
        let known = i64::from(self.status.minute) + 1440 * self.status.day;
        (self.status.day >= diary::CLOCK_SET).then_some(known + (since / 60.0) as i64)
    }

    pub(crate) fn open_gallery(&mut self, now: f64) {
        let kept = std::mem::take(&mut self.gallery);
        self.gallery = Gallery { told: kept.told, since: now, ..Gallery::default() };
        // What was there the last time shows until Android has looked again.
        (self.gallery.reach, self.gallery.all) = (kept.reach, kept.all);
        self.sort_shots();
        let spot = self.first_shot();
        self.open_room(Panel::Gallery, spot, now);
        self.keep_shots();
        self.animate(now, 0.5);
    }

    fn first_shot(&self) -> Spot {
        match self.gallery.reach {
            _ if !self.gallery.shown.is_empty() => Spot::Shot(self.gallery.chosen),
            Reach::Nothing | Reach::Some => Spot::ShotAccess,
            _ => Spot::Back,
        }
    }

    /// Tells Android to look for pictures while the page is open, and to stop after that.
    pub(crate) fn keep_shots(&mut self) {
        let wanted = self.panel == Panel::Gallery && !self.absent();
        if wanted != self.gallery.told {
            self.gallery.told = wanted;
            let order = if wanted { Order::Look } else { Order::Rest };
            self.effects.push(Effect::Shots(order));
        }
    }

    /// The window is new, and with the old one went whoever looked for them.
    pub(crate) fn forget_shots(&mut self) {
        self.gallery.told = false;
    }

    /// The pictures on this device, as far as the player lets Cartigan see them.
    pub fn set_shots(&mut self, reach: Reach, all: Vec<Shot>, now: f64) {
        let mut all: Vec<Shot> =
            all.into_iter().filter(|shot| is_shot(&shot.path, &shot.name)).collect();
        for shot in &mut all {
            if let Some((at, _)) = minute_in(&shot.name) {
                shot.at = at;
            }
        }
        // The name has the seconds, for those of the same minute.
        all.sort_by(|a, b| (b.at, &b.name).cmp(&(a.at, &a.name)));
        all.truncate(MOST);
        if reach == self.gallery.reach && all == self.gallery.all {
            return;
        }
        let before = self.chosen_shot().map(|shot| shot.uri.clone());
        let group = self.gallery.groups.get(self.gallery.group).cloned();
        let place = self.gallery.chosen;
        (self.gallery.reach, self.gallery.all) = (reach, all);
        self.sort_shots();
        let gallery = &mut self.gallery;
        gallery.group =
            gallery.groups.iter().position(|own| Some(own) == group.as_ref()).unwrap_or(0);
        self.fill_group();
        let gallery = &mut self.gallery;
        let same = before
            .as_ref()
            .and_then(|uri| gallery.shown.iter().position(|index| gallery.all[*index].uri == *uri));
        gallery.chosen = same.unwrap_or(place).min(gallery.shown.len().saturating_sub(1));
        gallery.belt = Tween::still(gallery.chosen as f32);
        if same.is_none() {
            // The next one takes the place of the one that is gone.
            gallery.since = now;
            gallery.turns += 1;
        }
        if gallery.shown.is_empty() {
            gallery.whole = Tween::still(0.0);
        }
        self.seat_shot();
        if self.panel == Panel::Gallery {
            let known = matches!(self.spot, Spot::Shot(_) | Spot::ShotAccess | Spot::Back);
            if known {
                self.spot = self.first_shot();
                self.choice.stay(self.spot);
            }
            self.follow_shot(now);
        }
        self.animate(now, 0.5);
    }

    /// Finds the game of every picture, and the groups that follow from that.
    fn sort_shots(&mut self) {
        let mut stems: BTreeMap<String, Option<&str>> = BTreeMap::new();
        for game in &self.games {
            for path in [Some(&game.path), game.file.as_ref()].into_iter().flatten() {
                let own = stems.entry(stem(path).to_lowercase()).or_insert(Some(&game.id));
                if *own != Some(&*game.id) {
                    // The same game for two systems.
                    *own = None;
                }
            }
        }
        let by_name = |shot: &Shot| {
            let (_, start) = minute_in(&shot.name)?;
            let name = shot.name[..start].trim_end_matches(['-', '_', ' ']).to_lowercase();
            stems.get(&name).copied().flatten().map(str::to_owned)
        };
        let by_time = |shot: &Shot| {
            let id = self.prefs.played_at(shot.at)?;
            self.index_of(id).map(|_| id.to_owned())
        };
        let games: Vec<Option<String>> =
            self.gallery.all.iter().map(|shot| by_name(shot).or_else(|| by_time(shot))).collect();
        let mut groups = vec![Group::All];
        for id in games.iter().flatten() {
            let group = Group::Game(id.clone());
            if !groups.contains(&group) {
                groups.push(group);
            }
        }
        // One group more with the same pictures helps nobody.
        if groups.len() > 1 && games.contains(&None) {
            groups.push(Group::Others);
        }
        if groups.len() == 2 {
            groups.truncate(1);
        }
        (self.gallery.games, self.gallery.groups) = (games, groups);
        self.fill_group();
    }

    fn fill_group(&mut self) {
        let gallery = &mut self.gallery;
        gallery.group = gallery.group.min(gallery.groups.len() - 1);
        let group = &gallery.groups[gallery.group];
        let own = |index: &usize| match (group, &gallery.games[*index]) {
            (Group::All, _) | (Group::Others, None) => true,
            (Group::Game(id), Some(game)) => id == game,
            _ => false,
        };
        gallery.shown = (0..gallery.all.len()).filter(own).collect();
        gallery.chosen = gallery.chosen.min(gallery.shown.len().saturating_sub(1));
    }

    fn shot_at(&self, place: usize) -> Option<&Shot> {
        self.gallery.shown.get(place).map(|index| &self.gallery.all[*index])
    }

    fn chosen_shot(&self) -> Option<&Shot> {
        self.shot_at(self.gallery.chosen)
    }

    /// Whether the upper screen shows one of them.
    pub(crate) fn shows_shots(&self) -> bool {
        self.panel == Panel::Gallery && !self.gallery.shown.is_empty()
    }

    /// Changes whenever others take the place of all that showed. Then the upper screen fades.
    pub(crate) fn shot_turns(&self) -> usize {
        self.gallery.turns
    }

    /// Whether one of them has the whole upper screen, or soon will.
    pub(crate) fn fills_shot(&self) -> bool {
        self.shows_shots() && self.gallery.whole.target() > 0.0
    }

    /// How much of the upper screen it has, from its frame at 0 to everything at 1.
    pub(crate) fn shot_whole(&self, now: f64) -> f32 {
        self.gallery.whole.at(now).clamp(0.0, 1.0)
    }

    /// Whether the chosen one fills this screen and nothing there moves.
    pub(crate) fn rests_on_shot(&self, screen: Screen, now: f64) -> bool {
        let full = self.fills_shot() && self.gallery.whole.at(now) >= 1.0;
        full && (screen == Screen::Upper || self.covers_both())
    }

    /// Whether the chosen one is there with a half on each screen. Then a finger anywhere is on it.
    pub(crate) fn covers_both(&self) -> bool {
        self.fills_shot() && self.chosen_shot().is_some_and(|shot| self.halves_of(shot).is_some())
    }

    /// When the words on it go, or `now` while they do.
    pub(crate) fn shot_wake(&self, now: f64) -> Option<f64> {
        if !self.fills_shot() {
            return None;
        }
        let since = now - self.gallery.touched;
        match since {
            since if since < TOLD => Some(self.gallery.touched + TOLD),
            since if since < TOLD + FADES => Some(now),
            _ => None,
        }
    }

    /// The parts of a picture that show the upper and the lower screen, if it has both. Android
    /// puts one above the other, and the narrower one in the middle.
    fn halves_of(&self, shot: &Shot) -> Option<[[f32; 4]; 2]> {
        if self.is_alone() || shot.width == 0 || shot.height == 0 {
            return None;
        }
        let ((above, high), (below, low)) = (self.size(Screen::Upper), self.size(Screen::Lower));
        let (wide, tall) = (above.max(below), high + low);
        let own = shot.width as f32 / shot.height as f32;
        let same = (own / (wide / tall) - 1.0).abs() < 0.03;
        if !same || (shot.height as f32) < 0.6 * tall {
            return None;
        }
        let across = |own: f32| (0.5 - 0.5 * own / wide, 0.5 + 0.5 * own / wide);
        let ((a, b), (c, d)) = (across(above), across(below));
        let seam = high / tall;
        Some([[a, 0.0, b, seam], [c, seam, d, 1.0]])
    }

    /// The name of its game, and when and where it was taken.
    fn shot_words(&self, place: usize) -> (String, String) {
        let Some(shot) = self.shot_at(place) else { return Default::default() };
        let id = self.gallery.games[self.gallery.shown[place]].as_ref();
        let game = id.and_then(|id| self.index_of(id)).map(|index| self.names[index].clone());
        let name = game.unwrap_or_else(|| "Screenshot".into());
        let (day, minute) = (shot.at.div_euclid(1440), shot.at.rem_euclid(1440));
        let (year, ..) = diary::date(day);
        let date = match self.status.day - day {
            0 => "Today".into(),
            1 => "Yesterday".into(),
            _ if year == diary::date(self.status.day).0 => diary::date_text(day),
            _ => format!("{}, {year}", diary::date_text(day)),
        };
        let (hour, minute) = (minute / 60, minute % 60);
        // The way the clock at the top does it.
        let time = if self.status.clock.chars().any(char::is_alphabetic) {
            let half = if hour < 12 { "AM" } else { "PM" };
            format!("{}:{minute:02} {half}", (hour + 11) % 12 + 1)
        } else {
            format!("{hour:02}:{minute:02}")
        };
        let maker = maker(&shot.path).map_or(String::new(), |maker| format!(" · {maker}"));
        (name, format!("{date}, {time}{maker}"))
    }

    fn group_label(&self) -> String {
        match &self.gallery.groups[self.gallery.group] {
            Group::All => "All screenshots".into(),
            Group::Game(id) => {
                self.index_of(id).map_or_else(String::new, |index| self.names[index].clone())
            }
            Group::Others => "Everything else".into(),
        }
    }

    // Moving through them ------------------------------------------------------------------------

    /// How far the page can move, in units.
    fn shots_end(&self) -> f32 {
        let rows = self.gallery.shown.len().div_ceil(COLUMNS) as f32;
        let (top, low) = window(self);
        (rows * PITCH - GAP + 2.0 * PAD - (low - top)).max(0.0)
    }

    /// Brings the chosen one into sight.
    fn follow_shot(&mut self, now: f64) {
        let row = (self.gallery.chosen / COLUMNS) as f32;
        let (top, low) = window(self);
        let (from, to) = (row * PITCH, row * PITCH + TILE.1 + 2.0 * PAD - (low - top));
        // A part of the row behind it shows too.
        let scroll = self.gallery.scroll.target().max(to + 14.0).min((from - 14.0).max(0.0));
        let (scroll, time) = (scroll.clamp(0.0, self.shots_end()), self.seconds(0.22));
        self.gallery.scroll.go(now, scroll, time);
        self.animate_screen(Screen::Lower, now, time + 0.02);
    }

    /// Gives the chosen one a place on the graphics chip, and keeps the one before it there.
    fn seat_shot(&mut self) {
        let Some(uri) = self.chosen_shot().map(|shot| shot.uri.clone()) else { return };
        let gallery = &mut self.gallery;
        match gallery.slots.iter().position(|own| *own == uri) {
            Some(slot) => gallery.slot = slot,
            None => {
                gallery.slot = 1 - gallery.slot;
                gallery.slots[gallery.slot] = uri;
                gallery.clear[gallery.slot] = None;
            }
        }
    }

    fn choose_shot(&mut self, place: usize, now: f64) {
        let gallery = &mut self.gallery;
        gallery.touched = now;
        if place != gallery.chosen {
            gallery.forward = place > gallery.chosen;
            gallery.chosen = place;
            gallery.since = now;
        }
        if (gallery.belt.target() - place as f32).abs() > 0.001 {
            // From far away it only passes the last few.
            let from = gallery.belt.at(now);
            let near = (place as f32 - from).clamp(-2.0, 2.0);
            if (place as f32 - from).abs() > 2.0 {
                gallery.belt = Tween::still(place as f32 - near);
            }
            let time = self.seconds(GOES);
            self.gallery.belt.go(now, place as f32, time);
        }
        self.seat_shot();
        self.spot = Spot::Shot(place);
        self.follow_shot(now);
        self.animate(now, GOES + RESTS + 0.1);
    }

    /// The next group, or the one before.
    fn turn_group(&mut self, forward: bool, now: f64) {
        let count = self.gallery.groups.len();
        if count < 2 {
            return self.sound(Sound::Edge);
        }
        self.gallery.group = (self.gallery.group + if forward { 1 } else { count - 1 }) % count;
        self.gallery.chosen = 0;
        self.fill_group();
        let time = if self.prefs.reduced_motion { f64::MIN } else { now };
        let gallery = &mut self.gallery;
        gallery.turned = (time, if forward { 1.0 } else { -1.0 });
        gallery.since = now;
        gallery.turns += 1;
        (gallery.belt, gallery.scroll) = (Tween::still(0.0), Tween::still(0.0));
        self.seat_shot();
        self.spot = Spot::Shot(0);
        self.choice.stay(self.spot);
        self.sound(Sound::Slide);
        self.animate(now, 0.5);
    }

    fn change_shot_size(&mut self, now: f64) {
        let to = 1.0 - self.gallery.whole.target();
        let time = self.seconds(GROWS);
        self.gallery.whole.go(now, to, time);
        // Most go on to the next one from here.
        self.gallery.forward = self.gallery.chosen + 1 < self.gallery.shown.len();
        self.gallery.touched = now;
        self.sound(if to > 0.0 { Sound::Open } else { Sound::Back });
        self.animate(now, GROWS + 0.05);
    }

    /// B leads from the whole screen to the page first. Returns whether that was it.
    pub(crate) fn leave_shot(&mut self, now: f64) -> bool {
        let full = self.fills_shot();
        if full {
            self.change_shot_size(now);
        }
        full
    }

    /// The buttons of this page. Returns whether it was one of them.
    pub(crate) fn gallery_button(&mut self, button: Button, now: f64) -> bool {
        use Button::{Down, L1, Left, R1, Right, Up, X, Y};
        self.gallery.touched = now;
        let (count, place) = (self.gallery.shown.len(), self.gallery.chosen);
        if count == 0 {
            return false;
        }
        let whole = self.fills_shot();
        let to = match button {
            X => {
                self.use_gallery(Spot::ShotShare, now);
                return true;
            }
            Y => {
                self.use_gallery(Spot::ShotDrop, now);
                return true;
            }
            L1 | R1 if !whole => {
                self.turn_group(button == R1, now);
                return true;
            }
            Left | L1 => place.checked_sub(1),
            Right | R1 => Some(place + 1),
            // On the whole screen there is only one row.
            Up | Down if whole => None,
            Up | Down if self.spot == Spot::ShotAccess => (button == Up).then_some(place),
            Up => place.checked_sub(COLUMNS),
            // The last row can be shorter.
            Down if place / COLUMNS < (count - 1) / COLUMNS => {
                Some((place + COLUMNS).min(count - 1))
            }
            Down if self.gallery.reach == Reach::Some => {
                // The key for more of them has no button of its own.
                self.spot = Spot::ShotAccess;
                self.sound(Sound::Move);
                self.animate(now, 0.2);
                return true;
            }
            Down => None,
            _ => return false,
        };
        match to.filter(|to| *to < count) {
            Some(to) => {
                self.choose_shot(to, now);
                self.sound(if whole { Sound::Slide } else { Sound::Move });
            }
            None => {
                self.animate(now, 0.05);
                self.sound(Sound::Edge);
            }
        }
        true
    }

    pub(crate) fn use_gallery(&mut self, spot: Spot, now: f64) {
        self.gallery.touched = now;
        let uri = self.chosen_shot().map(|shot| shot.uri.clone());
        match (spot, uri) {
            (Spot::ShotAccess, _) => {
                self.effects.push(Effect::Shots(Order::Ask));
                self.sound(Sound::Select);
            }
            (Spot::ShotGroup(forward), _) => self.turn_group(forward, now),
            (Spot::Shot(place), Some(_)) if place != self.gallery.chosen => {
                self.choose_shot(place.min(self.gallery.shown.len() - 1), now);
                self.sound(Sound::Move);
            }
            (Spot::Shot(_) | Spot::ShotWhole, Some(_)) => self.change_shot_size(now),
            (Spot::ShotShare, Some(uri)) => {
                self.effects.push(Effect::Shots(Order::Share(uri)));
                self.sound(Sound::Select);
            }
            (Spot::ShotDrop, Some(uri)) => {
                self.effects.push(Effect::Shots(Order::Drop(uri)));
                self.sound(Sound::Select);
            }
            _ => self.sound(Sound::Edge),
        }
        if self.panel == Panel::Gallery && self.shows_shots() {
            // The keys below are for fingers. The buttons stay among the pictures.
            self.spot = Spot::Shot(self.gallery.chosen);
        }
        self.animate(now, 0.3);
    }

    // Fingers ------------------------------------------------------------------------------------

    /// What a finger on the upper screen is on.
    pub(crate) fn hit_shot(&self, x: f32, y: f32) -> Option<Action> {
        if !self.shows_shots() {
            return None;
        }
        let (w, _) = self.size(Screen::Upper);
        let room = if self.fills_shot() { Rect::new(0.0, 0.0, w, f32::MAX) } else { room(self) };
        let place = self.gallery.chosen;
        if room.contains(x, y) {
            return Some(Action::Spot(Spot::ShotWhole));
        }
        let beside = if x < room.x { place.checked_sub(1) } else { Some(place + 1) };
        let level = (room.y..room.y + room.h).contains(&y);
        beside
            .filter(|place| level && *place < self.gallery.shown.len())
            .map(|place| Action::Spot(Spot::Shot(place)))
    }

    /// A finger came down. It stops what moves there.
    pub(crate) fn hold_shots(&mut self, screen: Screen, x: f32, y: f32, now: f64) {
        self.gallery.held = None;
        if !self.shows_shots() {
            return;
        }
        self.gallery.touched = now;
        if screen == Screen::Upper || self.covers_both() {
            self.gallery.held = Some(Held::Belt);
        } else if area(self).contains(x, y) {
            self.gallery.scroll = Tween::still(self.gallery.scroll.at(now));
            self.gallery.held = Some(Held::Page);
        }
    }

    /// `velocity` is in units per second for the page, and in pictures per second for the large one.
    pub(crate) fn drag_shots(
        &mut self,
        (dx, dy): (f32, f32),
        now: f64,
        velocity: &mut f32,
        elapsed: f64,
    ) {
        let (step, limit) = match self.gallery.held {
            None => return,
            Some(Held::Page) => (-dy / rooms::origin(self).0, self.shots_end()),
            Some(Held::Belt) => {
                let last = self.gallery.shown.len().saturating_sub(1) as f32;
                (-dx / stride(self, self.gallery.whole.at(now)), last)
            }
        };
        if elapsed > 0.0 {
            *velocity = *velocity * 0.4 + 0.6 * step / elapsed as f32;
        }
        let page = self.gallery.held == Some(Held::Page);
        let tween = if page { &mut self.gallery.scroll } else { &mut self.gallery.belt };
        let from = tween.at(now);
        // Beyond the end it follows the finger only a little.
        let out = from + step < 0.0 || from + step > limit;
        let slack = if page { 0.5 * PITCH } else { 0.3 };
        let to = from + if out { 0.35 * step } else { step };
        *tween = Tween::still(to.clamp(-slack, limit + slack));
        self.gallery.touched = now;
        self.animate(now, 0.02);
    }

    /// The finger let go, and it rolls on.
    pub(crate) fn fling_shots(&mut self, velocity: f32, now: f64) {
        match self.gallery.held.take() {
            None => {}
            Some(Held::Page) => {
                let (from, limit) = (self.gallery.scroll.at(now), self.shots_end());
                let to = (from + velocity * 0.8 / 3.0).clamp(0.0, limit);
                if (to - from).abs() > 0.1 {
                    self.gallery.scroll.go(now, to, 0.8);
                    self.animate(now, 0.82);
                }
            }
            Some(Held::Belt) => {
                let last = self.gallery.shown.len().saturating_sub(1);
                let (from, own) = (self.gallery.belt.at(now), self.gallery.chosen as f32);
                // A flick turns one, however short it is, and a slow finger the one it got to.
                let to = match velocity {
                    fast if fast > 1.2 => from.floor() + 1.0,
                    fast if fast < -1.2 => from.ceil() - 1.0,
                    _ => from.round(),
                };
                let to = to.clamp(0.0, last as f32);
                if to != own {
                    self.sound(Sound::Slide);
                } else if (from - own).abs() < 0.001 {
                    return;
                }
                self.choose_shot(to as usize, now);
            }
        }
    }
}

// Where everything is ----------------------------------------------------------------------------

/// The part of the page where the pictures move, in units from its top.
fn window(app: &App) -> (f32, f32) {
    let foot = if words_below(app) || app.gallery.reach == Reach::Some { 22.0 } else { 0.0 };
    (TOP, KEYS.0 - 8.0 - foot)
}

/// Whether the words about the chosen one have no place beside the large picture.
fn words_below(app: &App) -> bool {
    app.is_square() && app.is_stacked()
}

/// The same part in pixels, and as wide as the page.
fn area(app: &App) -> Rect {
    let ((c, x, y), (top, low)) = (rooms::origin(app), window(app));
    Rect::new(x, y + top * c, 418.0 * c, (low - top) * c)
}

/// Where one picture is on the page, in units, before the page moves.
fn tile(place: usize) -> (f32, f32) {
    let (column, row) = ((place % COLUMNS) as f32, (place / COLUMNS) as f32);
    (LEFT + column * (TILE.0 + GAP), TOP + PAD + row * PITCH)
}

/// The places that show, with a part of the rows above and below.
fn seen(app: &App, scroll: f32) -> std::ops::Range<usize> {
    let (top, low) = window(app);
    let first = ((scroll - PAD) / PITCH).floor().max(0.0) as usize;
    let last = ((scroll + low - top) / PITCH).ceil().max(0.0) as usize;
    let count = app.gallery.shown.len();
    (first * COLUMNS).min(count)..(last * COLUMNS).min(count)
}

/// Every place on the page that can be pressed.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 10.0, 82.0, 34.0), Spot::Back)];
    if app.gallery.shown.is_empty() {
        if matches!(app.gallery.reach, Reach::Nothing | Reach::Some) {
            all.push((at(99.0, 250.0, 220.0, 44.0), Spot::ShotAccess));
        }
        return all;
    }
    if app.gallery.groups.len() > 1 {
        all.push((at(LEFT, 50.0, 44.0, 28.0), Spot::ShotGroup(false)));
        all.push((at(363.0, 50.0, 44.0, 28.0), Spot::ShotGroup(true)));
    }
    let area = area(app);
    let scroll = app.gallery.scroll.at(app.clock);
    all.extend(seen(app, scroll).filter_map(|place| {
        let (x, y) = tile(place);
        // Only the part in sight takes a finger.
        let rect = at(x, y - scroll, TILE.0, TILE.1).intersect(&area);
        (rect.w > 0.0 && rect.h > 0.0).then_some((rect, Spot::Shot(place)))
    }));
    if app.gallery.reach == Reach::Some {
        all.push((at(287.0, KEYS.0 - 27.0, 120.0, 21.0), Spot::ShotAccess));
    }
    let keys = [Spot::ShotWhole, Spot::ShotShare, Spot::ShotDrop];
    all.extend(keys.into_iter().enumerate().map(|(index, spot)| {
        (at(LEFT + (TILE.0 + GAP) * index as f32, KEYS.0, TILE.0, KEYS.1), spot)
    }));
    all
}

/// Room for the large picture on the upper screen while it has a frame, in pixels.
fn room(app: &App) -> Rect {
    let (w, h) = app.size(Screen::Upper);
    let u = layout::upper(app);
    let Some((stage, _)) = app.stand() else {
        // Below the line at the top, and above the words.
        let top = h / 2.0 - 197.0 * u;
        return Rect::new(w / 2.0 - 240.0 * u, top + 53.0 * u, 480.0 * u, 270.0 * u);
    };
    if words_below(app) {
        let edge = 0.025 * h;
        return Rect::new(edge, stage.y, w - 2.0 * edge, stage.h - edge);
    }
    if app.is_stacked() {
        // A tall window has its words below the picture.
        return Rect::new(0.05 * w, 0.05 * stage.h, 0.9 * w, 0.73 * stage.h);
    }
    let edge = 0.035 * h;
    let wide = stage.w - 2.0 * edge;
    let high = (wide * 0.75).min(0.62 * h);
    Rect::new(stage.x + edge, 0.475 * h - high / 2.0, wide, high)
}

/// How far it is from one large picture to the next, in pixels. `whole` is how much of the screen
/// one takes.
fn stride(app: &App, whole: f32) -> f32 {
    let (w, room) = (app.size(Screen::Upper).0, room(app));
    mix(0.9 * room.w + 0.05 * w, 1.03 * w, whole)
}

/// The largest size of a shape in a room, in its middle.
fn within((w, h): (f32, f32), room: Rect) -> Rect {
    let scale = (room.w / w).min(room.h / h);
    let ((x, y), (w, h)) = (room.center(), (w * scale, h * scale));
    Rect::new(x - w / 2.0, y - h / 2.0, w, h)
}

fn between(a: Rect, b: Rect, share: f32) -> Rect {
    let [x, y, w, h] = [(a.x, b.x), (a.y, b.y), (a.w, b.w), (a.h, b.h)];
    let at = |(from, to): (f32, f32)| mix(from, to, share);
    Rect::new(at(x), at(y), at(w), at(h))
}

// Drawing ----------------------------------------------------------------------------------------

/// Planes that lie flat on the screen, in its pixels.
const FLAT: Camera = Camera { x: 0.0, y: 0.0, distance: 0.0, scale: 1.0 };
const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const DARK: Color = Color::hex(0x10151c);

fn small(app: &mut App, uri: &str) -> (String, Option<Arc<Image>>) {
    let key = format!("shot:{uri}");
    let image = app.art.get(&key, || (Source::Uri(uri.to_owned()), None, ART_CELL));
    (key, image)
}

/// The picture as large as a screen can show it, once it is there. Only what the player looks at
/// loads.
fn large(app: &mut App, uri: &str, loads: bool) -> Option<Arc<Image>> {
    let key = format!("large:shot:{uri}");
    if !loads {
        return app.art.kept(&key);
    }
    let (w, h) = app.size(Screen::Upper);
    let high = if app.is_alone() { h } else { h + app.size(Screen::Lower).1 };
    let max = (w.max(640.0) as u32, high.max(640.0) as u32);
    app.art.get(&key, || (Source::Uri(uri.to_owned()), None, max))
}

/// How to draw one picture.
#[derive(Clone, Copy)]
struct Print {
    rect: Rect,
    /// The part of the picture that shows.
    part: [f32; 4],
    round: f32,
    /// Width of the rim.
    rim: f32,
    alpha: f32,
}

/// Draws a large picture, or the small one until that is there.
fn print(app: &mut App, p: &mut Painter, screen: Screen, shot: &Shot, how: Print, now: f64) {
    let Print { rect, part, round, rim, alpha } = how;
    let (w, _) = p.size;
    if alpha <= 0.0 || rect.x > w || rect.x + rect.w < 0.0 || rect.y + rect.h < 0.0 {
        return;
    }
    let at = Mat4::translate(rect.x, rect.y, 0.0);
    let size = (rect.w, rect.h);
    let mut object = p.object(FLAT);
    object.opacity = alpha;
    if rim > 0.0 {
        let around = Mat4::translate(rect.x - rim, rect.y - rim, 0.0);
        let light = Color::WHITE.alpha(0.42);
        let paint = Paint::Fill(light, light, round + rim);
        p.plane(
            &mut object,
            &around,
            (size.0 + 2.0 * rim, size.1 + 2.0 * rim),
            false,
            paint,
            light,
        );
        p.finish(object);
        object = p.object(FLAT);
        object.opacity = alpha;
    }
    let (key, image) = small(app, &shot.uri);
    let paint = p.art_part(&key, image.as_ref(), part, round);
    let paint = paint.unwrap_or(Paint::Fill(DARK, DARK, round));
    let slot = app.gallery.slots.iter().position(|uri| *uri == shot.uri);
    let own = slot == Some(app.gallery.slot);
    let rested = own && now - app.gallery.since >= RESTS;
    let sharp = slot.and_then(|slot| Some((slot, large(app, &shot.uri, rested)?)));
    let mut clear = 0.0;
    if let Some((slot, image)) = &sharp {
        // Sending a large one takes time that a movement doesn't have.
        let rests = now >= app.gallery.belt.end() && now >= app.gallery.whole.end();
        if p.holds(*slot, image) || rests && p.takes(*slot, image) {
            let early = now - app.gallery.since < RESTS || app.prefs.reduced_motion;
            let since = app.gallery.clear[*slot].get_or_insert(if early { f64::MIN } else { now });
            clear = ease_out(((now - *since) / CLEARS) as f32);
            p.picture(*slot, Some(image));
            app.gallery.lent |= screen == Screen::Lower;
        }
        if clear < 1.0 {
            app.animate_screen(screen, now, 0.05);
        }
    }
    if clear < 1.0 {
        p.plane(&mut object, &at, size, false, paint, Color::WHITE);
        p.finish(object);
        object = p.object(FLAT);
        object.opacity = alpha * clear;
    }
    if let (Some((slot, _)), true) = (sharp, clear > 0.0) {
        let paint = Paint::Raw { layer: LAYER_PICTURE + slot, uv: part, radius: round };
        p.plane(&mut object, &at, size, false, paint, Color::WHITE);
        p.finish(object);
    }
}

/// The upper screen: the chosen picture, and a part of those beside it. The line at the top is there
/// already, and a picture that fills the screen covers it.
pub(crate) fn upper(app: &mut App, p: &mut Painter, t: &Theme, now: f64) {
    let ((w, h), u) = (p.size, layout::upper(app));
    let screen = Rect::new(0.0, 0.0, w, h);
    let whole = app.shot_whole(now);
    p.fill(screen, 0.0, Color::BLACK.alpha(whole));
    let (room, belt) = (room(app), app.gallery.belt.at(now));
    let step = stride(app, whole);
    let count = app.gallery.shown.len() as i64;
    let near = belt.round() as i64;
    // The one in the middle is the last, so it lies on the others.
    for place in [near - 2, near + 2, near - 1, near + 1, near] {
        if !(0..count).contains(&place) {
            continue;
        }
        let shot = app.shot_at(place as usize).cloned().unwrap_or_default();
        let away = place as f32 - belt;
        let aside = away.abs().min(1.0);
        let halves = app.halves_of(&shot);
        let shape = match halves {
            Some(_) => app.size(Screen::Upper),
            None => shot.shape(),
        };
        let part = halves.map_or(WHOLE, |halves| halves[0]);
        let framed = within(shape, room).scaled(1.0 - 0.2 * ease_out(aside));
        let rect = between(framed, within(shape, screen), whole).offset(away * step, 0.0);
        // Those beside it step back, and are gone at the end of the row.
        let beside = 1.0 - 0.55 * aside - 0.45 * phase(away.abs(), 1.2, 1.9);
        let alpha = mix(beside, 1.0, whole);
        let soft = 1.0 - whole;
        let round = 13.0 * u * soft;
        p.soft(rect.offset(0.0, 5.0 * u), round, 15.0 * u, SHADOW.alpha(0.34 * soft * alpha));
        let how = Print { rect, part, round, rim: 1.5 * u * soft, alpha };
        print(app, p, Screen::Upper, &shot, how, now);
        if let Some([_, below]) = halves {
            // The lower screen lies on its corner, and goes down to where it belongs.
            let (wide, tall) = app.size(Screen::Lower);
            let high = 0.44 * framed.h;
            let small = Rect::new(
                rect.x + rect.w - high * wide / tall + 15.0 * u * soft,
                rect.y + rect.h - high + 5.0 * u * soft + 1.2 * high * whole,
                high * wide / tall,
                high,
            );
            let alpha = alpha * (1.0 - phase(aside, 0.0, 0.6)) * (1.0 - phase(whole, 0.6, 1.0));
            let how = Print { rect: small, part: below, round: 9.0 * u, rim: 1.8 * u, alpha };
            print(app, p, Screen::Upper, &shot, how, now);
        }
    }
    p.foreground();
    let place = near.clamp(0, (count - 1).max(0)) as usize;
    let words = app.shot_words(place);
    // The words change while neither picture is in the middle.
    let shown = 1.0 - phase((belt - near as f32).abs(), 0.12, 0.42);
    if whole < 1.0 && !words_below(app) {
        let soft = shown * (1.0 - phase(whole, 0.0, 0.5));
        let (x, wide) = (room.center().0, if app.is_alone() { room.w } else { w - 90.0 * u });
        let unit = if app.is_alone() && !app.is_stacked() { h / 460.0 } else { u };
        let (px, small) = (22.0 * unit, 14.6 * unit);
        // Below the picture, wherever that ends.
        let base = if app.is_alone() {
            let shape = app.shot_at(place).map_or((16.0, 9.0), Shot::shape);
            let rect = within(shape, room);
            rect.y + rect.h + 29.0 * unit
        } else {
            room.y + room.h + 27.0 * unit
        };
        // Beside a page there is little room from side to side, but some below.
        let most = if app.is_alone() && !app.is_stacked() { 2 } else { 1 };
        let names = p.fonts.wrap(px, &words.0, wide, most);
        let lines = p.fonts.wrap(small, &words.1, wide, most);
        for (row, name) in names.iter().enumerate() {
            let name = p.fonts.fit(px.round(), name, wide);
            let base = base + 25.0 * unit * row as f32;
            title(p, t, px, x, base, Align::Center, soft, &name);
        }
        let below = base + (22.0 + 25.0 * (names.len().max(1) - 1) as f32) * unit;
        for (row, line) in lines.iter().enumerate() {
            let line = p.fonts.fit(small.round(), line, wide);
            let base = below + 18.0 * unit * row as f32;
            title(p, t, small, x, base, Align::Center, 0.78 * soft, &line);
        }
    }
    if whole > 0.0 {
        let told = phase((now - app.gallery.touched) as f32, TOLD as f32, (TOLD + FADES) as f32);
        full_words(p, u, &words, (place + 1, count as usize), whole * shown * (1.0 - told));
    }
    prepare(app, p, Screen::Upper, now);
}

/// Sends the next picture to the graphics chip while nothing moves, so that it is sharp on its way.
fn prepare(app: &mut App, p: &mut Painter, screen: Screen, now: f64) {
    let gallery = &app.gallery;
    let rests = now >= gallery.belt.end() && now >= gallery.whole.end();
    if !rests || gallery.held.is_some() || gallery.clear[gallery.slot].is_none() {
        return;
    }
    let (place, other) = (gallery.chosen, 1 - gallery.slot);
    let next = if gallery.forward { Some(place + 1) } else { place.checked_sub(1) };
    let Some(shot) = next.and_then(|place| app.shot_at(place)).cloned() else { return };
    if screen == Screen::Lower && app.halves_of(&shot).is_none() {
        return;
    }
    let Some(image) = large(app, &shot.uri, true) else { return };
    if app.gallery.slots[other] != shot.uri {
        app.gallery.slots[other].clone_from(&shot.uri);
        app.gallery.clear[other] = Some(f64::MIN);
    }
    if p.holds(other, &image) {
        return;
    }
    if p.takes(other, &image) {
        p.picture(other, Some(&image));
        app.gallery.lent |= screen == Screen::Lower;
    }
    app.animate_screen(Screen::Upper, now, 0.05);
    app.animate_screen(Screen::Lower, now, 0.05);
}

/// What to know about a picture that fills the screen, on its lower edge.
fn full_words(
    p: &mut Painter,
    u: f32,
    (name, line): &(String, String),
    (own, all): (usize, usize),
    shown: f32,
) {
    if shown <= 0.0 {
        return;
    }
    let (w, h) = p.size;
    let high = 86.0 * u;
    let shade = Rect::new(0.0, h - high, w, high);
    p.gradient(shade, 0.0, Color::BLACK.alpha(0.0), Color::BLACK.alpha(0.72 * shown));
    let (left, ink) = (24.0 * u, Color::WHITE.alpha(shown));
    let count = format!("{own} of {all}");
    let long = p.fonts.width((14.0 * u).round(), &count);
    let room = w - 2.0 * left - long - 20.0 * u;
    let name = p.fonts.fit((20.0 * u).round(), name, room);
    p.text(20.0 * u, left, h - 34.0 * u, Align::Left, ink, &name);
    let line = p.fonts.fit((13.4 * u).round(), line, room);
    p.quiet(13.4 * u, left, h - 15.0 * u, Align::Left, ink.alpha(0.86 * shown), &line);
    p.quiet(14.0 * u, w - left, h - 15.0 * u, Align::Right, ink.alpha(0.86 * shown), &count);
}

/// Two screens, one above the other: this picture holds both.
fn both_mark(p: &mut Painter, c: f32, tile: Rect, shown: f32) {
    let plate = Rect::new(tile.x + tile.w - 23.0 * c, tile.y + 5.0 * c, 18.0 * c, 18.0 * c);
    p.fill(plate, 5.5 * c, Color::BLACK.alpha(0.5 * shown));
    let ink = Color::WHITE.alpha(0.95 * shown);
    let x = plate.center().0;
    p.fill(Rect::new(x - 5.4 * c, plate.y + 3.7 * c, 10.8 * c, 5.6 * c), 1.4 * c, ink);
    p.fill(Rect::new(x - 3.7 * c, plate.y + 10.4 * c, 7.4 * c, 4.6 * c), 1.4 * c, ink);
}

/// One small picture. `near` is how much it is chosen.
fn small_print(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (place, rect): (usize, Rect),
    shown: f32,
    now: f64,
) {
    let c = desk.c;
    let spot = Spot::Shot(place);
    let rect = rect.scaled(1.0 - 0.05 * app.push(Action::Spot(spot), now).max(0.0));
    let round = 9.0 * c;
    let near = desk.near(spot) * shown;
    desk.ring(p, rect, round, near);
    if near < 1.0 {
        p.soft(rect.offset(0.0, 1.6 * c), round, 4.0 * c, SHADOW.alpha(0.26 * shown));
    }
    p.fill(rect, round, DARK.alpha(shown));
    let Some(shot) = app.shot_at(place).cloned() else { return };
    let halves = app.halves_of(&shot);
    let (key, image) = small(app, &shot.uri);
    let part = halves.map_or(WHOLE, |halves| halves[0]);
    p.art_cut(&key, image.as_ref(), part, rect, round, shown);
    if halves.is_some() {
        both_mark(p, c, rect, shown);
    }
}

pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    let whole = app.shot_whole(now);
    if !app.rests_on_shot(Screen::Lower, now) {
        page(app, p, desk, (x, y), spots, now);
    }
    if whole <= 0.0 || app.is_alone() {
        return;
    }
    // The lower half of a picture with both screens comes down from the upper one.
    p.foreground();
    let ((w, h), belt) = (p.size, app.gallery.belt.at(now));
    let near = belt.round() as i64;
    for place in near - 1..=near + 1 {
        let away = place as f32 - belt;
        let shot = usize::try_from(place).ok().and_then(|place| app.shot_at(place)).cloned();
        let Some(shot) = shot.filter(|_| away.abs() < 1.0) else { continue };
        let Some([_, part]) = app.halves_of(&shot) else { continue };
        let rect = Rect::new(away * 1.03 * w, -(1.0 - whole) * h, w, h);
        let how = Print { rect, part, round: 0.0, rim: 0.0, alpha: 1.0 };
        print(app, p, Screen::Lower, &shot, how, now);
    }
    if whole >= 1.0 {
        prepare(app, p, Screen::Lower, now);
    }
}

fn page(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    use Align::{Center, Left, Right};
    let (t, c) = (desk.t, desk.c);
    let line = Rect::new(x + 14.0 * c, y + 12.0 * c, 300.0 * c, 30.0 * c);
    p.text_fit(20.0 * c, line, Left, t.ink, "Screenshots");
    let count = app.gallery.shown.len();
    if count == 0 {
        nothing(app, p, desk, (x, y));
    } else {
        // Which ones, on the groove between the keys that change that.
        let groove = Rect::new(x + LEFT * c, y + 50.0 * c, 396.0 * c, 28.0 * c);
        hub::groove(p, t, c, groove, groove.h / 2.0);
        let label = app.group_label();
        let many = if count == 1 { "1 picture".into() } else { format!("{count} pictures") };
        let (px, small) = (13.0 * c, 11.0 * c);
        let long = p.fonts.width(small.round(), &many);
        let label = p.fonts.fit(px.round(), &label, 296.0 * c - long - 9.0 * c);
        let wide = p.fonts.width(px.round(), &label) + 9.0 * c + long;
        let left = groove.center().0 - wide / 2.0;
        p.text_fit(px, Rect { x: left, w: wide, ..groove }, Left, t.ink, &label);
        let line = Rect { x: left, w: wide, ..groove };
        p.quiet_fit(small, line.offset(0.0, 0.7 * c), Right, t.muted, &many);
        tiles(app, p, desk, (x, y), now);
    }
    for (rect, spot) in spots {
        let key = |text: &str, name: &str, p: &mut Painter| {
            let push = app.push(Action::Spot(*spot), now).max(0.0);
            let ink = desk.key(p, rect.scaled(1.0 - 0.05 * push), *spot, false);
            hub::lettered(p, t, c, *rect, (12.6 * c, ink), (text, name));
        };
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::ShotAccess if count == 0 => {
                let ink = desk.key(p, *rect, *spot, true);
                let label = match app.gallery.reach {
                    Reach::Some => "Choose which ones",
                    _ => "Show my screenshots",
                };
                p.text_fit(13.4 * c, *rect, Center, ink, label);
            }
            Spot::ShotAccess => {
                let ink = desk.key(p, *rect, *spot, false);
                p.text_fit(11.0 * c, *rect, Center, ink, "Choose more");
            }
            Spot::ShotGroup(forward) => {
                let ink = desk.key(p, rect.inset(2.0 * c), *spot, false);
                let text = if forward { "R1" } else { "L1" };
                p.text_fit(11.4 * c, *rect, Center, ink, text);
            }
            Spot::ShotWhole if app.fills_shot() => key("A", "Smaller", p),
            Spot::ShotWhole => key("A", "Full screen", p),
            Spot::ShotShare => key("X", "Share", p),
            Spot::ShotDrop => key("Y", "Delete", p),
            _ => {}
        }
    }
    if count == 0 {
        return;
    }
    let foot = Rect::new(x + 14.0 * c, y + (KEYS.0 - 27.0) * c, 390.0 * c, 20.0 * c);
    if app.gallery.reach == Reach::Some {
        let line = Rect { w: 266.0 * c, ..foot };
        p.quiet_fit(11.0 * c, line, Left, t.muted, "These are the ones you let Cartigan see.");
    } else if words_below(app) {
        let (name, when) = app.shot_words(app.gallery.chosen);
        p.text_fit(12.4 * c, foot, Center, t.ink, &format!("{name} · {when}"));
    }
}

fn tiles(app: &mut App, p: &mut Painter, desk: &Desk, (x, y): (f32, f32), now: f64) {
    let (t, c) = (desk.t, desk.c);
    let scroll = app.gallery.scroll.at(now);
    let area = area(app).offset(0.0, desk.lift);
    // Those of another game come from the side where it is.
    let (since, side) = app.gallery.turned;
    let come = |place: usize| {
        let late = 0.02 * (place % COLUMNS + 2 * (place / COLUMNS).min(3)) as f64;
        ease_out(((now - since - late) / ARRIVES) as f32)
    };
    let place = |place: usize| {
        let (left, top) = tile(place);
        let rect = Rect::new(x + left * c, y + (top - scroll) * c, TILE.0 * c, TILE.1 * c);
        rect.offset(side * 26.0 * c * (1.0 - come(place)), 0.0)
    };
    let before = p.clip(area);
    let chosen = app.gallery.chosen;
    // The light around the chosen one lies on its neighbors.
    for index in seen(app, scroll).filter(|index| *index != chosen).chain([chosen]) {
        small_print(app, p, desk, (index, place(index)), come(index), now);
    }
    p.unclip(before);
    let end = app.shots_end();
    if end > 0.0 {
        let track = Rect::new(x + 411.0 * c, area.y + 5.0 * c, 3.0 * c, area.h - 10.0 * c);
        p.fill(track, 1.5 * c, t.edge.alpha(0.5));
        let high = (track.h * area.h / (area.h + end * c)).max(16.0 * c);
        let at = (scroll / end).clamp(0.0, 1.0);
        let thumb = Rect { y: mix(track.y, track.y + track.h - high, at), h: high, ..track };
        p.fill(thumb, 1.5 * c, t.accent);
    }
    // The rows beyond the window are ready before the page gets there.
    let count = app.gallery.shown.len();
    let range = seen(app, scroll);
    for place in (range.end..(range.end + COLUMNS).min(count))
        .chain(range.start.saturating_sub(COLUMNS)..range.start)
    {
        let Some(uri) = app.shot_at(place).map(|shot| shot.uri.clone()) else { continue };
        small(app, &uri);
    }
}

/// What the page says while it is empty.
fn nothing(app: &App, p: &mut Painter, desk: &Desk, (x, y): (f32, f32)) {
    let (t, c) = (desk.t, desk.c);
    let (title, text) = match app.gallery.reach {
        Reach::Unknown => return,
        Reach::Nothing => (
            "Your screenshots, all in one place",
            "Android asks you first. Cartigan only shows them here, and they never leave this \
             device unless you share one.",
        ),
        Reach::Some => (
            "None of the ones you chose is a screenshot",
            "Choose some more, or let Cartigan see all of them.",
        ),
        Reach::All => (
            "No screenshots yet",
            "Take one the way you always do on this device. It shows up here by itself.",
        ),
    };
    let place = (x + 209.0 * c, y + 104.0 * c, 330.0 * c);
    hub::empty(p, t, c, place, (&data::LINE_CAMERA, title, text));
}

/// Whether the lower screen still holds a large picture that it doesn't show any more.
pub(crate) fn give_back(app: &mut App, p: &mut Painter, now: f64) {
    if app.gallery.lent && (app.panel != Panel::Gallery || app.gallery.whole.at(now) <= 0.0) {
        app.gallery.lent = false;
        p.drop_pictures();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::Prefs;

    #[test]
    fn a_name_tells_when_a_picture_was_taken() {
        // Christmas Eve 2026, 15:13.
        let at = 20_811 * 1440 + 15 * 60 + 13;
        for name in [
            "Screenshot_20261224-151300.png",
            "Screenshot_20261224-151300-display-2.png",
            "Screenshot_20261224_151300_Dolphin.jpg",
            "Screenshot_20261224-151300123.png",
            "Screenshot_2026-12-24-15-13-00-12_abc.jpg",
            "Game 2 - The 2nd (USA)-261224-151300.png",
            "GALE01_2026-12-24_15-13-00.png",
        ] {
            assert_eq!(minute_in(name).map(|(minute, _)| minute), Some(at), "{name}");
        }
        for name in
            ["ULUS10041_00012.png", "Screenshot_1.png", "1942-991399-256161.png", "", "日本"]
        {
            assert_eq!(minute_in(name), None, "{name}");
        }
        let name = "Game 2 (USA)-261224-151300.png";
        assert_eq!(minute_in(name).map(|(_, start)| &name[..start]), Some("Game 2 (USA)-"));
    }

    #[test]
    fn days_are_counted_like_in_the_diary() {
        for day in [0, 11_016, 19_782, 19_783, 20_811, 25_000] {
            let (year, month, date) = diary::date(day);
            let counted = day_of(year.max(2000), month as i64 + 1, date);
            assert_eq!(counted, Some(if day == 0 { 10_957 } else { day }));
        }
        assert_eq!(
            (day_of(2026, 13, 1), day_of(1999, 1, 1), day_of(2026, 1, 32)),
            (None, None, None)
        );
    }

    #[test]
    fn only_pictures_of_the_own_screen_count() {
        for (path, name) in [
            ("Pictures/Screenshots/", "Screenshot_20261224-151300.png"),
            ("DCIM/Screenshots/", "a.jpg"),
            ("RetroArch/screenshots/", "a.png"),
            ("PSP/SCREENSHOT/", "ULUS10041_00012.png"),
            ("Android/media/org.example/Screenshots/", "a.png"),
            ("Pictures/", "Screenshot_1.png"),
        ] {
            assert!(is_shot(path, name), "{path}{name}");
        }
        for (path, name) in [
            ("ES-DE/downloaded_media/psx/screenshots/", "Game.png"),
            ("ROMs/psx/media/screenshots/", "Game.png"),
            ("LaunchBox/Images/Screenshots/", "Game.png"),
            ("DCIM/Camera/", "20261224_151300.jpg"),
            ("Pictures/", "Wallpaper.png"),
        ] {
            assert!(!is_shot(path, name), "{path}{name}");
        }
    }

    #[test]
    fn a_stretch_goes_on_after_a_pause_and_two_games_in_one_minute_say_nothing() {
        let mut prefs = Prefs::default();
        prefs.note_stretch("a", 600.0, 1010);
        assert_eq!(prefs.stretches, [Stretch { id: "a".into(), from: 1000, to: 1010 }]);
        prefs.note_stretch("a", 60.0, 1012);
        assert_eq!(prefs.stretches.len(), 1, "it only went on");
        prefs.note_stretch("b", 90.0, 1014);
        assert_eq!(prefs.stretches[1], Stretch { id: "b".into(), from: 1012, to: 1014 });
        let at = [999, 1005, 1012, 1014, 1015].map(|minute| prefs.played_at(minute));
        assert_eq!(at, [None, Some("a"), None, Some("b"), None]);
        for turn in 0..2 * STRETCHES as i64 {
            prefs.note_stretch(["a", "b"][turn as usize % 2], 60.0, 2000 + 10 * turn);
        }
        assert_eq!(prefs.stretches.len(), STRETCHES);
        let written = serde_json::to_string(&prefs).expect("it can be written");
        assert_eq!(Prefs::parse(&written).expect("it can be read").stretches, prefs.stretches);
    }
}

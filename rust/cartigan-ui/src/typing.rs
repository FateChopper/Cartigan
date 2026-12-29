//! The on-screen keyboard: its layouts, the cursor, accents and the words it suggests.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use cartigan_core::words::{self, fragment};

use crate::app::Screen;
use crate::app::{App, Button, Naming, Panel, Tab, View};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::layout::{self, Action, DONE, ERASE};
use crate::outfit::{self, Outfit};
use crate::paint::{Align, Painter};
use crate::skin_data as data;
use crate::theme::{Color, Theme, ThemeName};
use crate::tween::{Tween, ease_out};

pub const SHIFT: char = '\u{e}';
pub const SIGNS: char = '\u{f}';
pub const LEFT: char = '\u{11}';
pub const RIGHT: char = '\u{12}';
/// The row of suggestions, for the choice.
pub const GUESSES: usize = usize::MAX;

/// Seconds before a held Delete repeats, and between two letters then.
const WAIT: f64 = 0.42;
const AGAIN: f64 = 0.055;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Letters {
    #[default]
    Qwerty,
    Qwertz,
    Azerty,
    Alphabet,
}

impl Letters {
    pub const ALL: [Self; 4] = [Self::Qwerty, Self::Qwertz, Self::Azerty, Self::Alphabet];

    pub fn label(self) -> &'static str {
        match self {
            Self::Qwerty => "QWERTY",
            Self::Qwertz => "QWERTZ",
            Self::Azerty => "AZERTY",
            Self::Alphabet => "A to Z",
        }
    }

    fn rows(self) -> [&'static str; 3] {
        match self {
            Self::Qwerty => ["qwertyuiop", "asdfghjkl", "\u{e}zxcvbnm\u{8}"],
            Self::Qwertz => ["qwertzuiop", "asdfghjkl", "\u{e}yxcvbnm\u{8}"],
            Self::Azerty => ["azertyuiop", "qsdfghjklm", "\u{e}wxcvbn'\u{8}"],
            Self::Alphabet => ["abcdefghij", "klmnopqrs", "\u{e}tuvwxyz\u{8}"],
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Shift {
    #[default]
    Off,
    /// For one letter.
    Once,
    Locked,
}

#[derive(Debug, Clone, Default)]
pub struct Typing {
    pub(crate) shift: Shift,
    /// Signs instead of letters. With shift they are letters with accents.
    pub(crate) signs: bool,
    /// Letters behind the cursor.
    pub(crate) behind: usize,
    pub(crate) guesses: Vec<String>,
    /// The last keys and when they went down.
    struck: [(char, f64); 4],
    /// Where the frame around the chosen key is on its way.
    frame: Option<[Tween; 4]>,
    /// When a held Delete takes the next letter.
    erase: Option<f64>,
    /// Words from the names of the games.
    words: BTreeSet<String>,
}

/// Letters that share a base. The first one of each is the plain one.
const ACCENTS: [&str; 9] =
    ["aáàâäãåæ", "cç", "eéèêë", "iíìîï", "nñ", "oóòôöõøœ", "sß", "uúùûü", "yýÿ"];

/// Words worth finishing in a note about a game, the most common first.
const COMMON: &str = "the and you that this with have for not are was but from they then when what \
    level boss game world castle dungeon temple save secret door key button jump attack weapon \
    sword shield magic potion health enemy enemies quest map left right behind after before again \
    down there here need find found finish finished start started stage star coin coins upgrade \
    unlock character party team battle fight weak weakness fire water ice electric grass poison \
    talk speak town village forest cave mountain bridge tower hidden chest treasure item items \
    remember tomorrow today better best easy hard password code chapter mission next last first \
    second collect collected complete completed return favorite awesome beautiful music controls";

/// The next letter with the same base, for a button that walks through accents.
fn accent(letter: char) -> Option<char> {
    let small = letter.to_lowercase().next()?;
    let row = ACCENTS.iter().find(|row| row.contains(small))?;
    let at = row.chars().position(|c| c == small)?;
    let next = row.chars().nth((at + 1) % row.chars().count())?;
    // Some letters have no single capital.
    let mut large = next.to_uppercase();
    match (small == letter, large.next(), large.next()) {
        (false, Some(large), None) => Some(large),
        _ => Some(next),
    }
}

/// The byte where the letters behind the cursor begin.
fn cut(text: &str, behind: usize) -> usize {
    let mut from_end = text.char_indices().rev().map(|(at, _)| at);
    behind.checked_sub(1).map_or(text.len(), |skip| from_end.nth(skip).unwrap_or(0))
}

impl App {
    pub(crate) fn is_typing(&self) -> bool {
        matches!(self.panel, Panel::Notes { writing: true } | Panel::Name)
            || self.panel == Panel::Closed && self.view == View::Tab(Tab::Search)
    }

    /// Whether the text has to be exact, like the name of an account.
    pub(crate) fn exact(&self) -> bool {
        self.panel == Panel::Name
            && !matches!(
                self.naming,
                Naming::Shelf | Naming::Folder | Naming::Nickname | Naming::Visitor | Naming::Issue
            )
    }

    /// The five rows of keys that are showing.
    pub(crate) fn keys(&self) -> [&'static str; 5] {
        const LAST: &str = "\u{f},\u{11} \u{12}.\n";
        match (self.typing.signs, self.typing.shift) {
            (false, _) => {
                let [a, b, c] = self.prefs.letters.rows();
                ["1234567890", a, b, c, LAST]
            }
            (true, Shift::Off) => {
                ["1234567890", "!?@#%&*()/", "-+=_:;'\"~|", "\u{e}<>[]€$^\u{8}", LAST]
            }
            (true, _) => ["áàâäãåæçñß", "éèêëíìîïýÿ", "óòôöõøœúùû", "\u{e}ü¿¡°£¥…\u{8}", LAST],
        }
    }

    /// Everything that is typed so far, wherever it goes.
    fn typed(&self) -> &str {
        match self.panel {
            Panel::Name => &self.draft,
            Panel::Closed => &self.query,
            _ => self.note(),
        }
    }

    /// The part in front of the cursor.
    pub(crate) fn before_cursor(&self) -> &str {
        let text = self.typed();
        &text[..cut(text, self.typing.behind)]
    }

    fn typed_mut(&mut self) -> Option<&mut String> {
        match self.panel {
            Panel::Name => Some(&mut self.draft),
            Panel::Closed => Some(&mut self.query),
            _ => {
                let id = self.games[self.subject()?].id.clone();
                Some(self.prefs.notes.entry(id).or_default())
            }
        }
    }

    /// Whether the next letter is a capital one, because the player or the sentence wants it.
    pub(crate) fn capital(&self) -> bool {
        if self.typing.shift != Shift::Off {
            return !self.typing.signs;
        }
        if self.exact() || self.panel == Panel::Closed {
            return false;
        }
        let text = self.before_cursor();
        let start = text.trim_end_matches(' ');
        let sentence = text.is_empty()
            || text.ends_with('\n')
            || start.len() < text.len() && start.ends_with(['.', '!', '?']);
        let name = self.panel == Panel::Name && self.naming != Naming::Issue;
        sentence || name && text.ends_with(' ')
    }

    /// Whether the open page is the search for games.
    pub(crate) fn is_searching(&self) -> bool {
        self.panel == Panel::Closed && self.view == View::Tab(Tab::Search)
    }

    /// Starts a new text with the cursor at its end.
    pub(crate) fn begin_typing(&mut self) {
        let words = std::mem::take(&mut self.typing.words);
        self.typing = Typing { words, ..Typing::default() };
        self.key = (1, 0);
        self.typing.frame = None;
        self.guess();
    }

    /// Collects the words from the names of the games.
    pub(crate) fn learn_words(&mut self) {
        let words = self.names.iter().flat_map(|name| name.split(|c: char| !c.is_alphanumeric()));
        self.typing.words = words
            .filter(|word| word.chars().count() > 3 && !word.starts_with(|c: char| c.is_numeric()))
            .map(str::to_lowercase)
            .collect();
    }

    /// Looks for words that could finish what is typed.
    pub(crate) fn guess(&mut self) {
        self.typing.guesses = self.find_guesses();
        if self.key.0 == GUESSES && self.key.1 >= self.typing.guesses.len() {
            self.key = (0, 0);
        }
    }

    fn find_guesses(&self) -> Vec<String> {
        if !self.is_typing() || self.exact() {
            return Vec::new();
        }
        if self.panel == Panel::Closed {
            if self.query.is_empty() {
                return Vec::new();
            }
            return self.shown.iter().take(3).map(|game| self.names[*game].clone()).collect();
        }
        let part = fragment(self.before_cursor()).to_lowercase();
        if part.chars().count() < 2 {
            return Vec::new();
        }
        let mut found: Vec<String> = Vec::new();
        let common = COMMON.split_whitespace().filter(|word| word.starts_with(&part));
        let own =
            self.typing.words.range(part.clone()..).take_while(|word| word.starts_with(&part));
        let mut add = |word: &str, most: usize| {
            let new = word != part && !found.iter().any(|other| other.eq_ignore_ascii_case(word));
            if new && found.len() < most {
                found.push(word.to_owned());
            }
        };
        // Each of the three lists has a place that the ones before it can't take.
        common.for_each(|word| add(word, 1));
        own.for_each(|word| add(word, 2));
        words::suggest(&part).iter().for_each(|word| add(word, words::MOST));
        found
    }

    /// Puts a suggested word in place of the unfinished one.
    pub(crate) fn take_guess(&mut self, index: usize, now: f64) {
        let Some(word) = self.typing.guesses.get(index).cloned() else { return };
        if self.panel == Panel::Closed {
            // One of the games that were found.
            self.open_folder(now);
            if index != self.selected {
                self.select(index, now);
            }
            return;
        }
        let part = fragment(self.before_cursor()).chars().count();
        let large = fragment(self.before_cursor()).starts_with(char::is_uppercase);
        for _ in 0..part {
            self.erase(now);
        }
        for (at, c) in word.chars().chain([' ']).enumerate() {
            let c = if at == 0 && large { c.to_uppercase().next().unwrap_or(c) } else { c };
            if !self.insert(c) {
                break;
            }
        }
        self.key = (4, 3);
        self.sound(Sound::Select);
        self.typed_something(now);
    }

    fn insert(&mut self, c: char) -> bool {
        let (limit, behind) = (self.typing_limit(), self.typing.behind);
        let Some(text) = self.typed_mut() else { return false };
        if text.chars().count() >= limit {
            return false;
        }
        text.insert(cut(text, behind), c);
        true
    }

    fn erase(&mut self, now: f64) -> bool {
        let behind = self.typing.behind;
        let Some(text) = self.typed_mut() else { return false };
        let at = cut(text, behind);
        let Some(last) = text[..at].chars().next_back() else { return false };
        text.remove(at - last.len_utf8());
        if self.panel == Panel::Closed {
            self.search(now);
        }
        true
    }

    fn typed_something(&mut self, now: f64) {
        self.guess();
        self.animate(now, 0.16);
    }

    /// Presses a key of the keyboard, by whatever means.
    pub(crate) fn write(&mut self, c: char, now: f64) {
        self.typing.struck.rotate_right(1);
        self.typing.struck[0] = (c, now);
        self.animate(now, 0.42);
        let exact = self.exact();
        let searching = self.panel == Panel::Closed;
        let changed = match c {
            SHIFT => {
                self.typing.shift = match self.typing.shift {
                    Shift::Off => Shift::Once,
                    Shift::Once => Shift::Locked,
                    Shift::Locked => Shift::Off,
                };
                self.sound(Sound::Toggle);
                self.clamp_key();
                return self.animate(now, 0.16);
            }
            SIGNS => {
                (self.typing.signs, self.typing.shift) = (!self.typing.signs, Shift::Off);
                self.clamp_key();
                self.sound(Sound::Toggle);
                return self.animate(now, 0.16);
            }
            LEFT | RIGHT => {
                let count = self.typed().chars().count();
                let behind = self.typing.behind;
                let next = if c == LEFT { behind + 1 } else { behind.wrapping_sub(1) };
                let moved = next <= count;
                self.typing.behind = if moved { next } else { behind };
                self.sound(if moved { Sound::Move } else { Sound::Edge });
                return self.typed_something(now);
            }
            DONE if self.panel == Panel::Name => return self.finish_name(now),
            DONE if searching => {
                if self.shown.is_empty() || self.query.is_empty() {
                    return self.sound(Sound::Edge);
                }
                return self.open_folder(now);
            }
            ERASE => self.erase(now),
            DONE => self.insert('\n'),
            c if c.is_control() => false,
            ' ' if self.panel == Panel::Name && self.naming == Naming::Field => self.insert(' '),
            ' ' if exact && self.naming != Naming::Address || self.before_cursor().is_empty() => {
                false
            }
            c => {
                let mut large = c.to_uppercase();
                let c = match (self.capital(), large.next(), large.next()) {
                    (true, Some(large), None) => large,
                    _ => c,
                };
                let done = self.insert(c);
                if self.typing.shift == Shift::Once && !self.typing.signs {
                    self.typing.shift = Shift::Off;
                }
                if done && searching {
                    self.search(now);
                }
                done
            }
        };
        // Often enough that little is lost if Android closes Cartigan.
        if changed && matches!(self.panel, Panel::Notes { .. }) && matches!(c, ' ' | DONE) {
            self.save();
        }
        self.sound(if changed { Sound::Type } else { Sound::Edge });
        self.typed_something(now);
    }

    /// The buttons while the keyboard is open. Returns whether it was one of its own.
    pub(crate) fn typing_button(&mut self, button: Button, now: f64) -> bool {
        match button {
            Button::A => match self.key {
                (GUESSES, index) => self.take_guess(index, now),
                (row, column) => {
                    let key = self.keys()[row].chars().nth(column).unwrap_or(' ');
                    self.write(key, now);
                }
            },
            Button::X => {
                self.write(ERASE, now);
                self.typing.erase = Some(now + WAIT);
            }
            Button::Y => self.write(' ', now),
            Button::L1 => self.write(LEFT, now),
            Button::R1 => self.write(RIGHT, now),
            Button::L2 => self.write(SIGNS, now),
            Button::R2 => self.write(SHIFT, now),
            Button::R3 => self.next_accent(now),
            Button::Up | Button::Down | Button::Left | Button::Right => {
                let moved = self.move_key(button);
                self.sound(if moved { Sound::Move } else { Sound::Edge });
                self.animate(now, 0.1);
            }
            _ => return false,
        }
        true
    }

    /// Gives the letter before the cursor its next accent.
    fn next_accent(&mut self, now: f64) {
        let next = self.before_cursor().chars().next_back().and_then(accent);
        let Some(next) = next.filter(|_| !self.exact()) else { return self.sound(Sound::Edge) };
        self.erase(now);
        self.insert(next);
        if self.panel == Panel::Closed {
            self.search(now);
        }
        self.sound(Sound::Type);
        self.typed_something(now);
    }

    /// Other signs can come in shorter rows.
    fn clamp_key(&mut self) {
        if let Some(keys) = self.keys().get(self.key.0) {
            self.key.1 = self.key.1.min(keys.chars().count() - 1);
        }
    }

    /// Moves over the keys. Returns whether there was one in that direction.
    fn move_key(&mut self, button: Button) -> bool {
        let (row, column) = self.key;
        let guesses = self.typing.guesses.len();
        if row == GUESSES {
            match button {
                Button::Left if column > 0 => self.key.1 -= 1,
                Button::Right if column + 1 < guesses => self.key.1 += 1,
                Button::Down => self.key = (0, (column * 10 / guesses.max(1) + 1).min(9)),
                _ => return false,
            }
            return true;
        }
        let keys = self.keys();
        let count = |row: usize| keys[row].chars().count();
        // Between rows the finger stays where it is, whatever the keys are called there.
        let across = |to: usize| {
            let x = layout::key(self, row, column).center().0;
            let away = |at: &usize| (layout::key(self, to, *at).center().0 - x).abs();
            (0..count(to)).min_by(|a, b| away(a).total_cmp(&away(b))).unwrap_or(0)
        };
        self.key = match button {
            Button::Left if column > 0 => (row, column - 1),
            Button::Right if column + 1 < count(row) => (row, column + 1),
            Button::Up if row > 0 => (row - 1, across(row - 1)),
            Button::Up if guesses > 0 => (GUESSES, (column * guesses / 10).min(guesses - 1)),
            Button::Down if row + 1 < keys.len() => (row + 1, across(row + 1)),
            _ => return false,
        };
        true
    }

    /// A finger on Delete works like the button: at once, and again while it stays.
    pub(crate) fn hold_erase(&mut self, now: f64) {
        self.write(ERASE, now);
        self.typing.erase = Some(now + WAIT);
    }

    pub(crate) fn stop_erase(&mut self) {
        self.typing.erase = None;
    }

    pub(crate) fn is_erasing(&self) -> bool {
        self.typing.erase.is_some()
    }

    pub(crate) fn keep_erasing(&mut self, now: f64) {
        if !self.is_typing() {
            self.typing.erase = None;
        }
        if self.before_cursor().is_empty() {
            self.typing.erase = None;
        }
        // Never a whole word at once after a slow frame.
        if self.typing.erase.is_some_and(|at| now >= at) {
            self.write(ERASE, now);
            self.typing.erase = Some(now + AGAIN);
        }
    }
}

impl App {
    /// The frame runs from key to key.
    pub(crate) fn follow_key(&mut self, now: f64) {
        let (row, column) = self.key;
        let to = if row == GUESSES {
            layout::guess(self, column)
        } else {
            layout::key(self, row, column)
        };
        let time = self.seconds(0.13);
        let wanted = [to.x, to.y, to.w, to.h];
        let frame = self.typing.frame.get_or_insert(wanted.map(Tween::still));
        for (tween, to) in frame.iter_mut().zip(wanted) {
            if (tween.target() - to).abs() > 0.01 {
                tween.go(now, to, time);
            }
        }
        let until = frame.iter().map(|tween| tween.end()).fold(f64::MIN, f64::max);
        if until > now {
            self.animate_screen(Screen::Lower, now, until - now);
        }
    }

    /// How deep a key is, from 1 for all the way down to a little below 0 when it springs back,
    /// and how much of the letter above it shows.
    fn strike(&self, key: char, now: f64) -> (f32, f32) {
        if self.prefs.reduced_motion {
            return (0.0, 0.0);
        }
        let held = self.push(Action::Key(key), now);
        let last = self.typing.struck.iter().filter(|(c, _)| *c == key);
        let since = last.map(|(_, at)| (now - at) as f32).fold(f32::MAX, f32::min);
        if !(0.0..0.42).contains(&since) {
            return (held, held);
        }
        // Down at once, and back with a little too much.
        let spring = (-9.0 * since).exp() * (17.0 * since).cos();
        let rises = (since / 0.05).min(1.0).max(held);
        let fades = 1.0 - ((since - 0.16) / 0.14).clamp(0.0, 1.0);
        (spring.max(held), rises * fades)
    }
}

const SHIFTS: Color = Color::hex(0xff9d3c);
const SIGNED: Color = Color::hex(0x3f97f0);
const ERASES: Color = Color::hex(0xf2618f);

/// A key of the same glossy plastic as the bubbles of HOME. One with a color shows all of it, or
/// only a breath of it while it is off.
fn cap(
    p: &mut Painter,
    t: &Theme,
    u: f32,
    rect: Rect,
    round: f32,
    color: Option<(Color, bool)>,
    push: f32,
) {
    if !p.coat.is_classic() {
        let (fill, _) = outfit::key(t, color);
        let fill = if color.is_none() { fill.mix(t.cursor, 0.3 * push) } else { fill };
        if p.is_paper() {
            return crate::hub::strip(p, u, rect, round, fill, push);
        }
        return p.plate(rect, round, 1.0, fill);
    }
    let light = t.name == ThemeName::Light;
    let (plain_top, plain_low) = if light {
        (Color::WHITE, Color::hex(0xe6f1f9))
    } else {
        (t.row.mix(Color::WHITE, 0.13), t.row.mix(Color::BLACK, 0.12))
    };
    let (top, low, gloss) = match color {
        Some((color, true)) => (
            color.mix(Color::WHITE, 0.26 - 0.16 * push),
            color.mix(Color::BLACK, 0.03 + 0.1 * push),
            0.42 - 0.2 * push,
        ),
        Some((color, false)) if light => {
            (color.mix(Color::WHITE, 0.74), color.mix(Color::WHITE, 0.46), 0.42)
        }
        Some((color, false)) => (plain_top.mix(color, 0.26), plain_low.mix(color, 0.42), 0.3),
        None => (plain_top.mix(t.cursor, 0.3 * push), plain_low.mix(t.cursor, 0.45 * push), 0.0),
    };
    let shadow = match color {
        Some((color, true)) => color.alpha(0.42),
        _ if light => Color::hex(0x4d86ad).alpha(0.3),
        _ => Color::BLACK.alpha(0.34),
    };
    let near = 1.0 - 0.7 * push;
    p.soft(rect.offset(0.0, 2.6 * near * u), round, 5.0 * near * u, shadow);
    p.gradient(rect, round, top, low);
    if gloss > 0.0 {
        let gloss = if light { gloss } else { gloss * 0.6 };
        // Brightest at the upper edge: a shine that begins below it leaves a dark rim.
        p.gradient(rect, round, Color::WHITE.alpha(0.8 * gloss), Color::WHITE.alpha(0.0));
    }
}

/// What the written text stands on.
pub fn card(p: &mut Painter, t: &Theme, u: f32, rect: Rect) {
    cap(p, t, u, rect, 18.0 * u, None, 0.0);
}

/// The first games that were found, with their pictures.
pub fn finds(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    for index in 0..app.typing.guesses.len() {
        let Some(game) = app.shown.get(index).copied() else { break };
        let rect = layout::guess(app, index);
        let rect = rect.scaled(1.0 - 0.06 * app.push(Action::Guess(index), now));
        cap(p, t, u, rect, 13.0 * u, None, 0.0);
        let side = rect.h - 10.0 * u;
        let place = Rect::new(rect.x + 5.0 * u, rect.y + 5.0 * u, side, side);
        crate::stage::flat(app, p, crate::stage::Cart::Game(game), place.center(), side, 0.0, 1.0);
        let left = place.x + side + 7.0 * u;
        let room = rect.x + rect.w - left - 5.0 * u;
        let px = 14.0 * u;
        let lines = p.fonts.wrap(px, &app.names[game], room, 2);
        let top = rect.center().1 - 8.0 * u * lines.len() as f32;
        for (at, line) in lines.iter().enumerate() {
            let line_rect = Rect::new(left, top + 16.0 * u * at as f32, room, 16.0 * u);
            p.text_fit(px, line_rect, Align::Left, t.ink, line);
        }
    }
}

/// The keyboard with its suggestions. `done` names its last key, which stands out if `finishes`.
pub fn draw(app: &App, p: &mut Painter, t: &Theme, u: f32, done: &str, finishes: bool, now: f64) {
    let finds = app.is_searching();
    for (index, word) in app.typing.guesses.iter().enumerate().filter(|_| !finds) {
        let rect = layout::guess(app, index);
        let rect = rect.scaled(1.0 - 0.06 * app.push(Action::Guess(index), now));
        cap(p, t, u, rect, rect.h / 2.0, Some((t.accent, false)), 0.0);
        p.text_fit(16.0 * u, rect.inset(5.0 * u), Align::Center, t.ink, word);
    }
    let capital = app.capital();
    let mut above = Vec::new();
    for (row, keys) in app.keys().iter().enumerate() {
        for (column, key) in keys.chars().enumerate() {
            let (deep, seen) = app.strike(key, now);
            let rect = layout::key(app, row, column);
            let round = 13.0 * u;
            let special = matches!(key, SHIFT | SIGNS | ERASE | LEFT | RIGHT);
            let on = key == DONE && finishes
                || key == SHIFT && app.typing.shift != Shift::Off
                || key == SIGNS && app.typing.signs;
            let own = match key {
                DONE => Some(t.accent),
                SHIFT => Some(SHIFTS),
                SIGNS => Some(SIGNED),
                ERASE => Some(ERASES),
                _ => None,
            };
            let face = rect.scaled(1.0 - 0.055 * deep).offset(0.0, 2.4 * deep * u);
            let round = if key == DONE { face.h / 2.0 } else { round };
            let full = on || key == ERASE;
            cap(p, t, u, face, round, own.map(|color| (color, full)), deep.max(0.0));
            let ink = match own {
                _ if !p.coat.is_classic() => outfit::key(t, own.map(|color| (color, full))).1,
                Some(color) if color == t.accent && on => t.on_accent,
                Some(_) if full => Color::WHITE,
                Some(color) => color.mix(t.ink, 0.72),
                None => t.ink,
            };
            let side = 24.0 * u;
            let icon = match key {
                SHIFT if app.typing.shift == Shift::Locked => Some(&data::LINE_CHECK),
                SHIFT => Some(&data::LINE_UP),
                LEFT => Some(&data::LINE_PREV),
                RIGHT => Some(&data::LINE_NEXT),
                _ => None,
            };
            if let Some(icon) = icon {
                let ((x, y), half) = (face.center(), side / 2.0);
                let place = crate::geometry::Rect::new(x - half, y - half, side, side);
                p.icon(icon, place, ink);
                continue;
            }
            let label = match key {
                ' ' => "Space".to_owned(),
                ERASE => "Delete".to_owned(),
                DONE => done.to_owned(),
                SIGNS if app.typing.signs => "ABC".to_owned(),
                SIGNS => "?123".to_owned(),
                key if capital && key != 'ß' => key.to_uppercase().to_string(),
                key => key.to_string(),
            };
            let size = if label.chars().count() > 1 { 16.0 } else { 23.0 };
            // Titles of the comic have no small letters.
            let lead = p.fonts.lead;
            if p.coat.outfit == Outfit::Pop {
                p.fonts.lead = f32::INFINITY;
            }
            p.text_fit(size * u, face.inset(2.0 * u), Align::Center, ink, &label);
            p.fonts.lead = lead;
            if seen > 0.0 && !special && key != ' ' && key != DONE {
                above.push((rect, seen, label));
            }
        }
    }
    if let Some(frame) = &app.typing.frame {
        let [x, y, w, h] = frame.each_ref().map(|tween| tween.at(now));
        let round = if app.key.0 == GUESSES && !finds { h / 2.0 + 3.6 * u } else { 16.6 * u };
        p.stroke(Rect::new(x, y, w, h).inset(-3.6 * u), round, 3.2 * u, t.cursor);
    }
    // The letter rises above the key, where no thumb is in the way.
    for (rect, seen, label) in above {
        let grow = 0.7 + 0.3 * ease_out(seen);
        let (w, h) = (rect.w * 1.24 * grow, rect.h * 1.22 * grow);
        let y = rect.y - 7.0 * u - h * ease_out(seen);
        let card = Rect::new(rect.center().0 - w / 2.0, y, w, h);
        let round = 14.0 * u;
        p.soft(card.offset(0.0, 3.0 * u), round, 8.0 * u, Color::BLACK.alpha(0.3 * seen));
        let top = t.accent.mix(Color::WHITE, 0.24);
        p.gradient(card, round, top.alpha(seen), t.accent.alpha(seen));
        p.text_fit(33.0 * grow * u, card, Align::Center, t.on_accent.alpha(seen), &label);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_brings_whole_keys_that_a_finger_reaches() {
        type Ask = fn(&mut App);
        let asks: [Ask; 8] = [
            |app| {
                app.use_dock(crate::app::Dock::Keyboard, 1.0);
                app.finish_bounce(1.0);
            },
            |app| app.ask_name(Naming::Folder, String::new(), 1.0),
            |app| app.ask_name(Naming::Shelf, String::new(), 1.0),
            |app| app.ask_name(Naming::Nickname, String::new(), 1.0),
            |app| app.ask_name(Naming::Visitor, String::new(), 1.0),
            |app| app.ask_name(Naming::Key, String::new(), 1.0),
            |app| app.ask_name(Naming::Address, String::new(), 1.0),
            |app| app.ask_name(Naming::Field, String::new(), 1.0),
        ];
        // The lower screen of a Thor, and both halves on one screen, wide or upright.
        for (w, h) in [(1240.0, 1080.0), (1920.0, 1080.0), (1080.0, 2400.0)] {
            for (place, ask) in asks.iter().enumerate() {
                let mut app =
                    App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
                app.resize(Screen::Lower, w, h);
                ask(&mut app);
                assert!(app.is_typing(), "{place}");
                for (row, keys) in app.keys().iter().enumerate() {
                    for (column, key) in keys.chars().enumerate() {
                        let rect = layout::key(&app, row, column);
                        let inside = rect.x >= 0.0
                            && rect.y >= 0.0
                            && rect.x + rect.w <= w
                            && rect.y + rect.h <= h;
                        assert!(inside && rect.w > 20.0, "{place} {key:?} on {w}x{h}: {rect:?}");
                        let (x, y) = rect.center();
                        let hit = layout::hit(&app, Screen::Lower, x, y, 2.0);
                        assert_eq!(hit, Some(Action::Key(key)), "{place} {key:?} on {w}x{h}");
                    }
                }
                let (x, y) = layout::key(&app, 2, 0).center();
                app.touch(Screen::Lower, crate::app::Touch::Down, x, y, 2.0);
                app.touch(Screen::Lower, crate::app::Touch::Up, x, y, 2.05);
                assert_eq!(app.typed().to_lowercase(), "a", "{place} on {w}x{h}");
            }
        }
    }

    #[test]
    fn accents_go_around_and_keep_their_size() {
        assert_eq!(accent('e'), Some('é'));
        assert_eq!(accent('ë'), Some('e'));
        assert_eq!(accent('A'), Some('Á'));
        assert_eq!(accent('S'), Some('ß'));
        assert_eq!(accent('k'), None);
    }

    #[test]
    fn the_cursor_never_lands_inside_a_letter() {
        let text = "añb";
        assert_eq!((0..5).map(|n| cut(text, n)).collect::<Vec<_>>(), [4, 3, 1, 0, 0]);
        assert_eq!(fragment("the bo"), "bo");
        assert_eq!(fragment("don't"), "don't");
        assert_eq!(fragment("done "), "");
    }

    #[test]
    fn every_layout_has_every_letter_once() {
        for letters in Letters::ALL {
            let mut all: Vec<char> = letters.rows().concat().chars().collect();
            all.retain(char::is_ascii_lowercase);
            all.sort_unstable();
            assert_eq!(all, ('a'..='z').collect::<Vec<_>>(), "{letters:?}");
        }
    }
}

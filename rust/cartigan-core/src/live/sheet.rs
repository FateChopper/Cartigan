//! What Cartigan knows about the memory of one game, and the page that comes out of it.
//!
//! A [`Sheet`] says which bytes to ask for and what they mean. It has no part of the game, only
//! places in the memory of its console, and where each of them was read about.

use crate::titles;

use super::Stock;

/// Bytes that are asked for together, by the console's own address and how many.
pub type Part = (u32, usize);

/// The most that one question asks for. The answer has to fit into one letter.
pub const MOST: usize = 512;

/// How a console counts its memory, and in which order RetroArch hands it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bus {
    /// `0000` to `07ff`, and `6000` to `7fff` on the cartridge.
    Nes,
    /// `7e0000` to `7fffff`.
    Snes,
    /// `c000` to `dfff` and `ff80` to `fffe`. The banks of the color one from 2 up follow from
    /// `10000`, as RetroAchievements counts them.
    GameBoy,
    /// `02000000` and `03000000`.
    Advance,
    /// `ff0000` to `ffffff`, larger half of a number first.
    Mega,
    /// `c000` to `dfff`.
    Master,
    /// `80000000` and up.
    Station,
    /// `80000000` and up, larger half of a number first.
    N64,
}

impl Bus {
    /// Where RetroAchievements has this address.
    pub(super) fn ram(self, at: u32) -> Option<u32> {
        let from = |start: u32, size: u32, to: u32| {
            let own = at.checked_sub(start)?;
            (own < size).then_some(to + own)
        };
        match self {
            Self::Nes => from(0, 0x800, 0).or_else(|| from(0x6000, 0x2000, 0x6000)),
            Self::Snes => from(0x7e_0000, 0x2_0000, 0),
            Self::GameBoy => from(0xa000, 0x4000, 0xa000)
                .or_else(|| from(0xff80, 0x7f, 0xff80))
                .or_else(|| from(0x1_0000, 0x6000, 0x1_0000)),
            Self::Advance => {
                from(0x0300_0000, 0x8000, 0).or_else(|| from(0x0200_0000, 0x4_0000, 0x8000))
            }
            Self::Mega => from(0xff_0000, 0x1_0000, 0),
            Self::Master => from(0xc000, 0x2000, 0),
            Self::Station => from(0x8000_0000, 0x20_0000, 0),
            Self::N64 => from(0x8000_0000, 0x80_0000, 0),
        }
    }

    /// Where a core that tells its own addresses has it. Some have none for these consoles.
    pub(super) fn map(self, at: u32) -> Option<u32> {
        match self {
            Self::Mega | Self::Master | Self::Station | Self::N64 => None,
            _ => Some(at),
        }
    }

    /// So many bytes stand in the order of the device and not in that of the console.
    pub(super) fn swaps(self) -> usize {
        match self {
            Self::Mega => 2,
            Self::N64 => 4,
            _ => 1,
        }
    }

    /// Whether the larger half of a number comes first.
    fn large_first(self) -> bool {
        matches!(self, Self::Mega | Self::N64)
    }

    /// Where the four letters are that tell the edition of a game.
    pub(super) fn code(self) -> Option<Part> {
        (self == Self::Advance).then_some((0x0800_00ac, 4))
    }
}

/// The bytes that came back.
#[derive(Debug, Default)]
pub struct Memory {
    pub(super) bus: Option<Bus>,
    /// The four letters of the edition, where the console has them and the core shows them.
    pub code: Option<[u8; 4]>,
    pub(super) parts: Vec<(u32, Vec<u8>)>,
}

impl Memory {
    pub fn new(bus: Bus) -> Self {
        Self { bus: Some(bus), ..Self::default() }
    }

    /// So many bytes from there. Outside of what was asked for there are none.
    pub fn bytes(&self, at: u32, count: usize) -> Option<&[u8]> {
        self.parts.iter().find_map(|(start, bytes)| {
            let from = at.checked_sub(*start)? as usize;
            bytes.get(from..from.checked_add(count)?)
        })
    }

    /// Whether these bytes are there, for a sheet that asks more than once.
    pub fn has(&self, at: u32) -> bool {
        self.bytes(at, 1).is_some()
    }

    pub fn byte(&self, at: u32) -> Option<u8> {
        self.bytes(at, 1).map(|bytes| bytes[0])
    }

    /// A number of up to four bytes in the console's own order.
    pub fn number(&self, at: u32, count: usize) -> Option<u32> {
        let bytes = self.bytes(at, count.min(4))?;
        let add = |sum: u32, byte: &u8| sum << 8 | u32::from(*byte);
        Some(if self.bus.is_some_and(Bus::large_first) {
            bytes.iter().fold(0, add)
        } else {
            bytes.iter().rev().fold(0, add)
        })
    }

    pub fn word(&self, at: u32) -> Option<u16> {
        self.number(at, 2).map(|number| number as u16)
    }

    pub fn long(&self, at: u32) -> Option<u32> {
        self.number(at, 4)
    }

    /// The same with the larger half first, whatever the console does. Some games keep it so.
    pub fn large_first(&self, at: u32, count: usize) -> Option<u32> {
        let bytes = self.bytes(at, count.min(4))?;
        Some(bytes.iter().fold(0, |sum, byte| sum << 8 | u32::from(*byte)))
    }

    /// Two decimal digits in each byte, the larger ones first.
    pub fn decimal(&self, at: u32, count: usize) -> Option<u32> {
        decimal(self.bytes(at, count.min(4))?.iter())
    }

    /// The same with the smaller ones first.
    pub fn decimal_back(&self, at: u32, count: usize) -> Option<u32> {
        decimal(self.bytes(at, count.min(4))?.iter().rev())
    }

    /// One decimal digit in each byte, the largest first.
    pub fn digits(&self, at: u32, count: usize) -> Option<u32> {
        self.bytes(at, count.min(9))?
            .iter()
            .try_fold(0, |sum: u32, digit| (*digit < 10).then(|| sum * 10 + u32::from(*digit)))
    }
}

fn decimal<'a>(mut bytes: impl Iterator<Item = &'a u8>) -> Option<u32> {
    bytes.try_fold(0, |sum: u32, byte| {
        let (tens, ones) = (byte >> 4, byte & 15);
        (tens < 10 && ones < 10).then(|| sum * 100 + u32::from(tens * 10 + ones))
    })
}

/// The squares of a map that were visited, as bits: the lowest one of a line is at its left.
pub type Lines = Vec<u64>;

/// A map of squares, as a game keeps it or as Cartigan watches it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chart {
    /// Which map it is. Another number is another map.
    pub key: u16,
    /// Columns, up to 64, and rows.
    pub size: (u8, u8),
    /// Where the player is, in squares.
    pub at: (f32, f32),
    /// What the game says was visited. With nothing here Cartigan remembers it on its own.
    pub seen: Option<Lines>,
    /// Left, top, width and height of the room, if the game says so.
    pub room: Option<[u8; 4]>,
    /// Whether every square of it is a place, as in an open land, and not only some, as in a
    /// building.
    pub land: bool,
}

impl Chart {
    pub fn seen(&self, x: usize, y: usize) -> bool {
        x < 64
            && self
                .seen
                .as_ref()
                .is_some_and(|lines| lines.get(y).is_some_and(|line| line >> x & 1 != 0))
    }
}

/// How an amount is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shape {
    /// A number, with the most of it if there is one.
    #[default]
    Count,
    /// Hearts, each worth so much.
    Hearts(u16),
    /// A bar next to the number.
    Bar,
    /// Seconds, as minutes and seconds.
    Clock,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gauge {
    pub name: &'static str,
    pub now: u32,
    /// 0 for no limit that matters.
    pub most: u32,
    pub shape: Shape,
}

impl Gauge {
    pub fn count(name: &'static str, now: impl Into<u32>) -> Self {
        Self { name, now: now.into(), most: 0, shape: Shape::Count }
    }

    /// So much of so much.
    pub fn of(name: &'static str, now: impl Into<u32>, most: impl Into<u32>) -> Self {
        Self { name, now: now.into(), most: most.into(), shape: Shape::Count }
    }

    pub fn bar(name: &'static str, now: impl Into<u32>, most: impl Into<u32>) -> Self {
        Self { shape: Shape::Bar, ..Self::of(name, now, most) }
    }

    /// Hearts, and how much one of them is.
    pub fn hearts(now: impl Into<u32>, most: impl Into<u32>, each: u16) -> Self {
        Self { shape: Shape::Hearts(each.max(1)), ..Self::of("Hearts", now, most) }
    }

    pub fn clock(name: &'static str, seconds: impl Into<u32>) -> Self {
        Self { shape: Shape::Clock, ..Self::count(name, seconds) }
    }
}

/// Somebody in the player's team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mate {
    /// As the player named them, or whatever the game's memory has.
    pub name: String,
    /// 0 for none.
    pub level: u16,
    pub health: Stock,
}

/// Something that is collected once, such as a badge or a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    pub name: &'static str,
    pub done: bool,
}

/// Everything the lower screen shows about a game.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Page {
    /// Where the player is, or nothing for the name of the game.
    pub place: String,
    pub chart: Option<Chart>,
    /// The first one is the largest: health, if there is any.
    pub gauges: Vec<Gauge>,
    pub team: Vec<Mate>,
    pub goals: Vec<Goal>,
    /// The game rests on a page of its own.
    pub paused: bool,
}

impl Page {
    /// Whether a page can be drawn as it is. Numbers can be wrong while a game loads, and a sheet
    /// can miss that.
    pub(super) fn is_sound(&self) -> bool {
        let chart = self.chart.as_ref().is_none_or(|chart| {
            let (wide, high) = chart.size;
            let ((x, y), rows) = (chart.at, usize::from(high));
            (1..=64).contains(&wide)
                && (1..=64).contains(&high)
                && (0.0..f32::from(wide)).contains(&x)
                && (0.0..f32::from(high)).contains(&y)
                && chart.seen.as_ref().is_none_or(|lines| lines.len() == rows)
        });
        let gauges = self
            .gauges
            .iter()
            .all(|gauge| gauge.now < 1_000_000_000 && (gauge.most == 0 || gauge.now <= gauge.most));
        let team = self.team.iter().all(|mate| mate.health.now <= mate.health.most);
        // A page with nothing on it would only take the usual card away.
        let some = self.chart.is_some()
            || !(self.gauges.is_empty() && self.team.is_empty() && self.goals.is_empty());
        some && chart && gauges && team && self.team.len() <= 8 && self.gauges.len() <= 12
    }
}

/// Where a copy of a game was sold. Its memory can differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    America,
    Europe,
    Japan,
}

#[derive(Debug)]
pub struct Sheet {
    /// The name of the game.
    pub name: &'static str,
    /// Cartigan's names of the systems that it runs on.
    pub systems: &'static [&'static str],
    /// Other names, as [`plain`] writes them. That of the game itself is always one.
    pub titles: &'static [&'static str],
    pub bus: Bus,
    /// Editions that keep things at the same places. A file that names none counts as American.
    pub regions: &'static [Region],
    /// The first three letters of the edition's code on consoles that have one, or none for any.
    pub codes: &'static [&'static str],
    /// What to ask for next, going by what is there already. Nothing means that all of it is.
    pub ask: fn(&Memory) -> Vec<Part>,
    pub read: fn(&Memory) -> Option<Page>,
    /// Where the places in the memory were read about.
    pub source: &'static str,
}

impl PartialEq for Sheet {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for Sheet {}

impl Sheet {
    pub(super) fn is_called(&self, name: &str) -> bool {
        self.is_plainly(&plain(name))
    }

    /// The same for a name that [`plain`] wrote.
    pub(super) fn is_plainly(&self, name: &str) -> bool {
        !name.is_empty() && (self.titles.contains(&name) || name == plain(self.name))
    }

    /// Whether an edition with these letters keeps things where this sheet says.
    pub(super) fn takes(&self, code: Option<[u8; 4]>) -> bool {
        self.codes.is_empty()
            || code.is_none_or(|code| self.codes.iter().any(|own| code.starts_with(own.as_bytes())))
    }

    pub(super) fn sold_in(&self, file: &str) -> bool {
        let sold = regions(file);
        sold.is_empty() && self.regions.contains(&Region::America)
            || sold.iter().any(|region| self.regions.contains(region))
    }
}

/// A title without region, signs and small words, so that `Legend of Zelda, The - A Link to the
/// Past (USA)` is `legend of zelda link to past`.
pub fn plain(name: &str) -> String {
    let key = titles::key(&without_console(name))
        .replace(['.', '!', '?', '-', '/', '_', '(', ')', '&', '+'], " ");
    let small = |word: &&str| !matches!(*word, "the" | "a" | "an" | "and");
    key.split_whitespace().filter(small).collect::<Vec<_>>().join(" ")
}

/// Game Boy files also say what else the cartridge can do, as in `(SGB Enhanced)`. A title is the
/// same without that.
fn without_console(name: &str) -> String {
    let (mut title, mut rest) = (String::new(), name);
    while let Some((before, after)) = rest.split_once('(') {
        let Some((tag, after)) = after.split_once(')') else { break };
        title.push_str(before);
        if !["Enhanced", "Compatible", "Rumble Version"].iter().any(|own| tag.ends_with(own)) {
            title.extend(["(", tag, ")"]);
        }
        rest = after;
    }
    title + rest
}

/// Where a file says that it was sold. Not many do in the same way.
fn regions(file: &str) -> Vec<Region> {
    let mut found = Vec::new();
    for part in file.split(['(', '[']).skip(1) {
        let part = part.split([')', ']']).next().unwrap_or_default();
        for word in part.split(',').map(str::trim) {
            found.extend_from_slice(match word {
                "USA" | "U" | "US" | "Canada" => &[Region::America],
                "Europe" | "E" | "Australia" | "Germany" | "France" | "Spain" | "Italy" | "UK"
                | "Netherlands" | "Sweden" => &[Region::Europe],
                "Japan" | "J" | "JP" => &[Region::Japan],
                "World" | "W" => &[Region::America, Region::Europe, Region::Japan],
                _ => &[],
            });
        }
    }
    found
}

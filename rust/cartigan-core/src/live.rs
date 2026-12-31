//! What a game that runs in RetroArch says about itself.
//!
//! RetroArch answers questions from the same device once its "Network Commands" are on. Cartigan
//! only ever reads: it asks what runs, and for the few bytes of the game's memory where the map and
//! the energy are. Where those are is known for each game in [`Known`]. A game that isn't known is
//! never asked for anything.

use std::io::{ErrorKind, Result};
use std::net::{Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant};

use crate::titles;

mod games;
mod sheet;

pub use sheet::{
    Bus, Chart, Gauge, Goal, Lines, MOST, Mate, Memory, Page, Part, Region, Shape, Sheet, plain,
};

/// Where RetroArch listens unless the player chose another place.
pub const PORT: u16 = 55355;

/// Whether RetroArch on this device answers network commands while it plays the game in `file`,
/// named without its end. It may still be starting, or still have the game before, so it is
/// asked up to `tries` times, a second apart. Blocks meanwhile.
pub fn probe(port: u16, tries: u32, file: &str) -> bool {
    let a_try = Duration::from_secs(1);
    let Ok(socket) = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)) else { return false };
    if socket.set_read_timeout(Some(a_try)).is_err() {
        return false;
    }
    let mut answer = [0; 512];
    for _ in 0..tries {
        let began = Instant::now();
        let asked = socket.send_to(b"GET_STATUS", (Ipv4Addr::LOCALHOST, port));
        if let (Ok(_), Ok((size, _))) = (asked, socket.recv_from(&mut answer)) {
            let status = String::from_utf8_lossy(&answer[..size]);
            if running(status.trim_end()).is_some_and(|name| name.eq_ignore_ascii_case(file)) {
                return true;
            }
        }
        // Nobody listening can end the wait early, and the next try still waits its turn.
        std::thread::sleep(a_try.saturating_sub(began.elapsed()));
    }
    false
}

/// Tells RetroArch on this device to do something, such as `SAVE_STATE`, without an answer.
pub fn tell(command: &str, port: u16) -> Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
    socket.send_to(command.as_bytes(), (Ipv4Addr::LOCALHOST, port))?;
    Ok(())
}
/// RetroArch answers between two frames of the game, so this is plenty.
const PATIENCE: Duration = Duration::from_millis(150);
/// The largest answer: a hexadecimal map and what stands before it.
const LETTER: usize = 2048;
/// So many answers can still lie there from before, and a few more.
const LEFT: usize = 64;

/// Seconds until the next questions while the game is played, while it rests, and while nobody
/// answers.
const PLAYING: f64 = 0.25;
const RESTING: f64 = 1.0;
const ALONE: f64 = 5.0;
/// An emulator needs a moment to open, so at first Cartigan asks this often, and this many times.
const SOON: f64 = 1.0;
const TRIES: u8 = 20;
/// Seconds between two looks at the whole map, and at which game runs.
const WHOLE: f64 = 2.0;
const WHICH: f64 = 3.0;
/// How often a sheet can ask for more, going by what it read. Each time waits for the game.
const ROUNDS: usize = 4;

/// The games whose memory Cartigan can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Known {
    SuperMetroid,
    Listed(&'static Sheet),
}

impl Known {
    /// Tells a game by its system and any of its names.
    pub fn of<'a>(system: &str, names: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let names: Vec<_> = names.into_iter().collect();
        let metroid = |name: &&str| titles::key(name).starts_with("super metroid");
        if system == "SNES" && names.iter().any(metroid) {
            return Some(Self::SuperMetroid);
        }
        // The last name is that of the file, which says where the game was sold.
        let file = names.last()?;
        let plain: Vec<_> = names.iter().map(|name| plain(name)).collect();
        let sheet = Self::sheets().find(|sheet| {
            sheet.systems.contains(&system)
                && plain.iter().any(|name| sheet.is_plainly(name))
                && sheet.sold_in(file)
        })?;
        Some(Self::Listed(sheet))
    }

    /// Every sheet there is. A game can have more than one, for editions that differ.
    pub fn sheets() -> impl Iterator<Item = &'static Sheet> {
        games::ALL.iter().flat_map(|games| games.iter())
    }

    /// Every game that Cartigan can follow, by its system and name.
    pub fn all() -> Vec<(&'static str, &'static str)> {
        let own = |sheet: &'static Sheet| (sheet.systems[0], sheet.name);
        let mut all: Vec<_> = Self::sheets().map(own).collect();
        all.push(("SNES", "Super Metroid"));
        all.sort_unstable();
        all.dedup();
        all
    }

    /// Cartigan's name of the system that it was made for.
    pub fn system(self) -> &'static str {
        match self {
            Self::SuperMetroid => "SNES",
            Self::Listed(sheet) => sheet.systems.first().copied().unwrap_or_default(),
        }
    }

    /// The name of the game.
    pub fn name(self) -> &'static str {
        match self {
            Self::SuperMetroid => "Super Metroid",
            Self::Listed(sheet) => sheet.name,
        }
    }
}

/// What Cartigan wants to follow: a game, and the name of its file without the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wish {
    pub game: Known,
    pub file: String,
}

impl Wish {
    /// Whether RetroArch means this game. It says the name of the file, or of the one in an archive.
    fn is(&self, name: &str) -> bool {
        name.eq_ignore_ascii_case(&self.file)
            || match self.game {
                Known::SuperMetroid => Known::of("SNES", [name]) == Some(self.game),
                Known::Listed(sheet) => sheet.is_called(name),
            }
    }
}

/// An amount and the most of it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stock {
    pub now: u16,
    pub most: u16,
}

/// Columns and rows of the map of one area.
pub const MAP: (usize, usize) = (64, 32);
const MAP_BYTES: usize = MAP.0 * MAP.1 / 8;

/// One look at Super Metroid.
#[derive(Debug, Clone, PartialEq)]
pub struct Metroid {
    /// From 0 to 6, in the order of [`AREAS`].
    pub area: u8,
    /// Left, top, width and height of the room on the map, in squares.
    pub room: [u8; 4],
    /// Where Samus is on the map, in squares.
    pub at: (f32, f32),
    pub energy: Stock,
    pub reserve: Stock,
    pub missiles: Stock,
    pub supers: Stock,
    pub bombs: Stock,
    /// What is chosen on the upper screen: 0 for nothing, then missiles, super missiles, power
    /// bombs, the grapple beam and the X-ray scope.
    pub chosen: u8,
    /// The squares of the area that she has been to, as the game keeps them.
    pub map: [u8; MAP_BYTES],
    /// The game shows its own pause screen.
    pub paused: bool,
}

pub const AREAS: [&str; 7] =
    ["Crateria", "Brinstar", "Norfair", "Wrecked Ship", "Maridia", "Tourian", "Ceres"];

impl Metroid {
    /// Whether Samus has been to a square of the map.
    pub fn seen(&self, x: usize, y: usize) -> bool {
        x < MAP.0 && y < MAP.1 && self.map[place(x, y)] & (0x80 >> (x % 8)) != 0
    }
}

/// The map is two pages of 32 by 32 squares, one after the other, with one bit for a square.
fn place(x: usize, y: usize) -> usize {
    x / 32 * 128 + y * 4 + x % 32 / 8
}

/// How it went.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// Nobody listens there. RetroArch isn't open, or its Network Commands are off.
    Nobody,
    /// Somebody listens but says nothing, like RetroArch while it is in the background.
    Silence,
    /// RetroArch runs something else, or nothing.
    Other,
    /// This emulator core keeps the game's memory to itself.
    Blind,
    /// The game is there, but on its title or another page without a map.
    Waits,
    Live(Box<Metroid>),
    /// The same for a game with a [`Sheet`].
    Page(Box<Page>),
}

/// How the working memory of the console can be read. Cores offer one, the other, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// As RetroAchievements counts, which needs no account. Snes9x answers this since RetroArch
    /// 1.19.
    Ram,
    /// At the addresses of the console, for cores that tell where these are.
    Map,
}

impl Way {
    fn question(self, start: u16, count: usize) -> String {
        match self {
            Self::Ram => format!("READ_CORE_RAM {start:x} {count}"),
            Self::Map => format!("READ_CORE_MEMORY 7e{start:04x} {count}"),
        }
    }

    fn ask(self, start: u32, count: usize) -> String {
        match self {
            Self::Ram => format!("READ_CORE_RAM {start:x} {count}"),
            Self::Map => format!("READ_CORE_MEMORY {start:x} {count}"),
        }
    }

    /// Where to ask for a part, for how many bytes, and how many of them to skip.
    fn reach(self, bus: Bus, (at, count): Part) -> Option<(u32, usize, usize)> {
        if count == 0 || count > MOST {
            return None;
        }
        // The last byte has to be there as well.
        let end = at.checked_add(count as u32 - 1)?;
        match self {
            Self::Map => bus.map(at).map(|at| (at, count, 0)),
            Self::Ram => {
                let (from, to) = (bus.ram(at)?, bus.ram(end)?);
                if to.checked_sub(from)? as usize != count - 1 {
                    return None;
                }
                // Bytes that come in another order only make sense as whole numbers.
                let step = bus.swaps() as u32;
                let start = from / step * step;
                let whole = (to / step + 1) * step - start;
                Some((start, whole as usize, (from - start) as usize))
            }
        }
    }
}

/// The parts of the memory that matter, where each begins and how long it is.
const ROOM: (u16, usize) = (0x079f, 14);
const STATE: (u16, usize) = (0x0998, 64);
const SAMUS: (u16, usize) = (0x0af6, 6);
const SQUARES: (u16, usize) = (0x07f7, MAP_BYTES);

/// The line to RetroArch.
#[derive(Debug)]
pub struct Link {
    socket: UdpSocket,
    wish: Wish,
    way: Option<Way>,
    /// Whether the right game ran when that was asked last, and when.
    runs: Option<Instant>,
    /// The last good look, and when its map was read.
    last: Option<(Box<Metroid>, Instant)>,
    wait: f64,
    /// How often nothing useful came in a row.
    tries: u8,
    /// The edition of the game, once that was asked, and whether it was.
    code: Option<Option<[u8; 4]>>,
}

impl Link {
    pub fn open(wish: Wish, port: u16) -> Result<Self> {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        // From now on only RetroArch's own answers arrive, and it shows when nobody is there.
        socket.connect((Ipv4Addr::LOCALHOST, port))?;
        socket.set_read_timeout(Some(PATIENCE))?;
        Ok(Self {
            socket,
            wish,
            way: None,
            runs: None,
            last: None,
            wait: 0.0,
            tries: 0,
            code: None,
        })
    }

    pub fn wish(&self) -> &Wish {
        &self.wish
    }

    /// Seconds until [`Self::look`] is worth another call.
    pub fn wait(&self) -> f64 {
        self.wait
    }

    /// Asks once. This takes a moment, so it belongs on a thread of its own.
    pub fn look(&mut self) -> Heard {
        let heard = self.try_look().unwrap_or_else(|problem| match problem.kind() {
            ErrorKind::WouldBlock | ErrorKind::TimedOut => Heard::Silence,
            _ => Heard::Nobody,
        });
        let there = matches!(heard, Heard::Live(_) | Heard::Page(_) | Heard::Waits);
        self.tries = if there { 0 } else { self.tries.saturating_add(1) };
        self.wait = match &heard {
            Heard::Live(look) if !look.paused => PLAYING,
            Heard::Page(page) if !page.paused => PLAYING,
            _ if there => RESTING,
            _ if self.tries <= TRIES => SOON,
            _ => ALONE,
        };
        if !there {
            (self.way, self.runs, self.last, self.code) = (None, None, None, None);
        }
        heard
    }

    fn try_look(&mut self) -> Result<Heard> {
        // Answers to earlier questions may still have come.
        self.socket.set_nonblocking(true)?;
        let mut old = [0; LETTER];
        // Never more than a few, or whoever keeps sending would keep Cartigan here for good.
        let mut most = LEFT;
        while most > 0 && self.socket.recv(&mut old).is_ok() {
            most -= 1;
        }
        self.socket.set_nonblocking(false)?;
        if self.runs.is_none_or(|then| then.elapsed().as_secs_f64() > WHICH) {
            self.socket.send(b"GET_STATUS")?;
            let status = self.hear("GET_STATUS")?;
            if !running(&status).is_some_and(|name| self.wish.is(name)) {
                return Ok(Heard::Other);
            }
            self.runs = Some(Instant::now());
        }
        if let Known::Listed(sheet) = self.wish.game {
            return self.look_at(sheet);
        }
        let way = match self.way {
            Some(way) => way,
            None => match self.find_way()? {
                Some(way) => way,
                None => return Ok(Heard::Blind),
            },
        };
        self.way = Some(way);
        // Sent together, they are answered between the same two frames.
        for (start, count) in [STATE, ROOM, SAMUS] {
            self.socket.send(way.question(start, count).as_bytes())?;
        }
        let state = self.bytes(way, STATE)?;
        let room = self.bytes(way, ROOM)?;
        let samus = self.bytes(way, SAMUS)?;
        let (Some(state), Some(room), Some(samus)) = (state, room, samus) else {
            // The core lost the game, or started over.
            self.way = None;
            return Ok(Heard::Waits);
        };
        let step = Step::of(word(&state, 0x0998 - STATE.0));
        if step == Step::Elsewhere {
            self.last = None;
            return Ok(Heard::Waits);
        }
        let Some(mut look) = read(&state, &room, &samus) else { return Ok(Heard::Waits) };
        look.paused = step == Step::Paused;
        if let Some((last, _)) = self.last.as_ref().filter(|_| step == Step::Door) {
            // Between two rooms the numbers of both are mixed.
            (look.area, look.room, look.at) = (last.area, last.room, last.at);
        }
        let square = |look: &Metroid| (look.area, look.at.0 as u8, look.at.1 as u8);
        let kept = self.last.take().filter(|(last, read)| {
            square(last) == square(&look) && read.elapsed().as_secs_f64() < WHOLE
        });
        let read = match kept {
            Some((last, read)) => {
                look.map = last.map;
                read
            }
            None => {
                self.socket.send(way.question(SQUARES.0, SQUARES.1).as_bytes())?;
                let Some(map) = self.bytes(way, SQUARES)? else { return Ok(Heard::Waits) };
                look.map.copy_from_slice(&map);
                Instant::now()
            }
        };
        let look = Box::new(look);
        self.last = Some((look.clone(), read));
        Ok(Heard::Live(look))
    }

    /// Reads a game by its sheet.
    fn look_at(&mut self, sheet: &'static Sheet) -> Result<Heard> {
        let bus = sheet.bus;
        let code = match (self.code, bus.code()) {
            (Some(code), _) => code,
            (None, None) => None,
            (None, Some(part)) => {
                self.ask(Way::Map, bus, part)?;
                let code = self.answer(Way::Map, bus, part)?;
                code.and_then(|code| code.try_into().ok())
            }
        };
        self.code = Some(code);
        // Another edition of the same game can have a sheet of its own.
        let same = |other: &&Sheet| other.name == sheet.name && other.systems == sheet.systems;
        let Some(sheet) = Some(sheet)
            .filter(|sheet| sheet.takes(code))
            .or_else(|| Known::sheets().filter(same).find(|sheet| sheet.takes(code)))
        else {
            return Ok(Heard::Waits);
        };
        let mut memory = Memory { code, ..Memory::new(bus) };
        for _ in 0..ROUNDS {
            let parts = (sheet.ask)(&memory);
            if parts.is_empty() {
                break;
            }
            let way = match self.way {
                Some(way) => way,
                None => match self.find_way_to(bus, parts[0])? {
                    Some(way) => way,
                    None => return Ok(Heard::Blind),
                },
            };
            self.way = Some(way);
            for part in &parts {
                self.ask(way, bus, *part)?;
            }
            for part in parts {
                let Some(bytes) = self.answer(way, bus, part)? else {
                    // The core lost the game, or a place that was read makes no sense yet.
                    self.way = None;
                    return Ok(Heard::Waits);
                };
                memory.parts.push((part.0, bytes));
            }
        }
        let page = (sheet.read)(&memory).filter(Page::is_sound);
        Ok(page.map_or(Heard::Waits, |page| Heard::Page(Box::new(page))))
    }

    /// Asks for a part of the memory by the console's own address. An address that this way doesn't
    /// have asks nothing, and [`Self::answer`] knows it too.
    fn ask(&self, way: Way, bus: Bus, part: Part) -> Result<()> {
        if let Some((start, count, _)) = way.reach(bus, part) {
            self.socket.send(way.ask(start, count).as_bytes())?;
        }
        Ok(())
    }

    fn answer(&self, way: Way, bus: Bus, part: Part) -> Result<Option<Vec<u8>>> {
        let Some((start, count, skip)) = way.reach(bus, part) else { return Ok(None) };
        let question = way.ask(start, count);
        let same = question.rfind(' ').map_or(question.as_str(), |end| &question[..end]);
        let answer = self.hear(same)?;
        let bytes = bytes(&answer[same.len()..]).filter(|bytes| bytes.len() == count);
        Ok(bytes.map(|mut bytes| {
            if way == Way::Ram && bus.swaps() > 1 {
                bytes.chunks_exact_mut(bus.swaps()).for_each(<[u8]>::reverse);
            }
            bytes[skip..skip + part.1].to_vec()
        }))
    }

    fn find_way_to(&self, bus: Bus, part: Part) -> Result<Option<Way>> {
        for way in [Way::Ram, Way::Map] {
            self.ask(way, bus, part)?;
            if self.answer(way, bus, part)?.is_some() {
                return Ok(Some(way));
            }
        }
        Ok(None)
    }

    /// The first way that gives the state of the game.
    fn find_way(&mut self) -> Result<Option<Way>> {
        for way in [Way::Ram, Way::Map] {
            self.socket.send(way.question(STATE.0, STATE.1).as_bytes())?;
            if self.bytes(way, STATE)?.is_some() {
                return Ok(Some(way));
            }
        }
        Ok(None)
    }

    /// The answer about a part of the memory, or nothing if the core doesn't have it.
    fn bytes(&self, way: Way, (start, count): (u16, usize)) -> Result<Option<Vec<u8>>> {
        let question = way.question(start, count);
        let same = question.rfind(' ').map_or(question.as_str(), |end| &question[..end]);
        let answer = self.hear(same)?;
        Ok(bytes(&answer[same.len()..]).filter(|bytes| bytes.len() == count))
    }

    /// Waits for the answer that starts like this, and leaves out others.
    fn hear(&self, start: &str) -> Result<String> {
        let until = Instant::now() + PATIENCE;
        let mut letter = [0; LETTER];
        loop {
            let count = self.socket.recv(&mut letter)?;
            let text = String::from_utf8_lossy(&letter[..count]);
            if text.strip_prefix(start).is_some_and(|rest| rest.starts_with([' ', '\n'])) {
                return Ok(text.trim_end().to_owned());
            }
            if Instant::now() > until {
                return Err(ErrorKind::TimedOut.into());
            }
        }
    }
}

/// The file that runs, from an answer such as `GET_STATUS PLAYING super_nes,Name,crc32=0`. A name
/// can have commas of its own, and newer versions leave the last part out.
fn running(status: &str) -> Option<&str> {
    let rest = status.strip_prefix("GET_STATUS ")?;
    let rest = rest.strip_prefix("PLAYING ").or_else(|| rest.strip_prefix("PAUSED "))?;
    let (_, name) = rest.split_once(',')?;
    Some(name.rfind(",crc32=").map_or(name, |end| &name[..end]))
}

/// Bytes such as ` 0A FF`. A refusal such as ` -1 no memory map defined` gives nothing.
fn bytes(text: &str) -> Option<Vec<u8>> {
    let byte = |part: &str| (part.len() == 2).then(|| u8::from_str_radix(part, 16).ok())?;
    text.split_ascii_whitespace().map(byte).collect()
}

/// The console puts the lower half of a number first.
fn word(bytes: &[u8], at: u16) -> u16 {
    let at = usize::from(at);
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Plays,
    Door,
    Paused,
    Elsewhere,
}

impl Step {
    fn of(state: u16) -> Self {
        match state {
            // Coming in, playing, losing all energy, and a reserve tank that fills it up.
            0x07 | 0x08 | 0x13..=0x19 | 0x1b => Self::Plays,
            0x09..=0x0b => Self::Door,
            0x0c..=0x12 => Self::Paused,
            _ => Self::Elsewhere,
        }
    }
}

/// Reads the numbers, and refuses what this game can't have. The map comes later.
fn read(state: &[u8], room: &[u8], samus: &[u8]) -> Option<Metroid> {
    let of = |at: u16| word(state, at - STATE.0);
    let stock = |now: u16| Stock { now: of(now), most: of(now + 2) };
    let here = |at: u16| word(room, at - ROOM.0);
    let small = |at: u16| u8::try_from(here(at)).ok();
    let (energy, missiles) = (stock(0x09c2), stock(0x09c6));
    let (supers, bombs) = (stock(0x09ca), stock(0x09ce));
    // These two are the other way around.
    let reserve = Stock { now: of(0x09d6), most: of(0x09d4) };
    let area = small(0x079f)?;
    let place = [small(0x07a1)?, small(0x07a3)?, small(0x07a9)?, small(0x07ab)?];
    let [left, top, wide, high] = place.map(usize::from);
    let fits = left < MAP.0 && top < MAP.1 && (1..=16).contains(&wide) && (1..=16).contains(&high);
    let sound = |stock: Stock| stock.most <= 999 && stock.now <= stock.most;
    let whole = (99..=2099).contains(&energy.most) && energy.now <= energy.most;
    if usize::from(area) >= AREAS.len()
        || !fits
        || !whole
        || ![missiles, supers, bombs, reserve].map(sound).iter().all(|sound| *sound)
    {
        return None;
    }
    // Samus can be a little outside of the room while she goes through a door.
    let along = |at: u16, size: usize| {
        (f32::from(word(samus, at - SAMUS.0) as i16) / 256.0).clamp(0.0, size as f32 - 0.01)
    };
    // The map has an empty line above the first room.
    let at = (left as f32 + along(0x0af6, wide), top as f32 + 1.0 + along(0x0afa, high));
    Some(Metroid {
        area,
        room: [place[0], place[1] + 1, place[2], place[3]],
        at: (at.0.min(MAP.0 as f32 - 0.01), at.1.min(MAP.1 as f32 - 0.01)),
        energy,
        reserve,
        missiles,
        supers,
        bombs,
        chosen: u8::try_from(of(0x09d2)).unwrap_or(0),
        map: [0; MAP_BYTES],
        paused: false,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;

    use super::*;

    #[test]
    fn a_game_is_known_by_its_name_and_system() {
        let of = |system, name| Known::of(system, [name]);
        for name in ["Super Metroid", "Super Metroid (Japan, USA) (En,Ja)", "super_metroid"] {
            assert_eq!(of("SNES", name), Some(Known::SuperMetroid), "{name}");
        }
        assert_eq!(of("GBA", "Super Metroid"), None);
        assert_eq!(of("SNES", "Another Game"), None);
        assert_eq!(of("SNES", ""), None);
    }

    #[test]
    fn the_name_of_the_file_survives_commas() {
        let name = "Super Metroid (Japan, USA) (En,Ja)";
        for end in [",crc32=d63ed5f8", ""] {
            for state in ["PLAYING", "PAUSED"] {
                let status = format!("GET_STATUS {state} super_nes,{name}{end}");
                assert_eq!(running(&status), Some(name));
            }
        }
        assert_eq!(running("GET_STATUS CONTENTLESS"), None);
        assert_eq!(running(""), None);
    }

    #[test]
    fn refusals_are_no_bytes() {
        assert_eq!(bytes(" 0A ff"), Some(vec![10, 255]));
        for refusal in [" -1", " -1 no memory map defined", " 0A F"] {
            assert_eq!(bytes(refusal), None, "{refusal}");
        }
    }

    /// The memory of a game that never was: a room of 3 by 2 squares in Norfair.
    fn memory() -> Vec<u8> {
        let mut memory = vec![0; 0x20000];
        let mut put = |at: usize, value: u16| {
            memory[at..at + 2].copy_from_slice(&value.to_le_bytes());
        };
        put(0x079f, 2);
        put(0x07a1, 30);
        put(0x07a3, 4);
        put(0x07a9, 3);
        put(0x07ab, 2);
        put(0x0998, 8);
        put(0x09c2, 87);
        put(0x09c4, 299);
        put(0x09c6, 12);
        put(0x09c8, 25);
        put(0x09d2, 1);
        put(0x09d4, 100);
        put(0x09d6, 40);
        // In the last of the three columns, and in the upper line.
        put(0x0af6, 2 * 256 + 128);
        put(0x0afa, 64);
        // The square to the left of where the second page begins, and the one to the right.
        memory[0x07f7 + 5 * 4 + 3] = 0x01;
        memory[0x07f7 + 128 + 5 * 4] = 0x80;
        memory
    }

    /// Something that answers like RetroArch.
    struct Fake {
        port: u16,
        memory: Arc<Mutex<Vec<u8>>>,
        name: Arc<Mutex<String>>,
        over: Arc<AtomicBool>,
        thread: Option<thread::JoinHandle<()>>,
    }

    #[test]
    fn a_probe_hears_whether_retroarch_answers() {
        let retroarch = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = retroarch.local_addr().unwrap().port();
        // Still without a game, then with the one before, then with this one.
        let answers = thread::spawn(move || {
            for status in ["CONTENTLESS", "PLAYING snes,Zelda,crc32=0", "PAUSED snes,Mario"] {
                let mut heard = [0; 32];
                let (size, from) = retroarch.recv_from(&mut heard).unwrap();
                assert_eq!(&heard[..size], b"GET_STATUS");
                retroarch.send_to(format!("GET_STATUS {status}\n").as_bytes(), from).unwrap();
            }
        });
        assert!(super::probe(port, 3, "mario"));
        answers.join().unwrap();
        let wrong = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = wrong.local_addr().unwrap().port();
        let answers = thread::spawn(move || {
            for _ in 0..2 {
                let mut heard = [0; 32];
                let (_, from) = wrong.recv_from(&mut heard).unwrap();
                wrong.send_to(b"GET_STATUS PLAYING snes,Zelda,crc32=0", from).unwrap();
            }
        });
        assert!(!super::probe(port, 2, "Mario"), "another game doesn't count");
        answers.join().unwrap();
        // A RetroArch that doesn't answer. Asking a port nobody holds could reach another test.
        let mute = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        assert!(!super::probe(mute.local_addr().unwrap().port(), 1, "Mario"));
    }

    #[test]
    fn a_command_reaches_retroarch() {
        let retroarch = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        retroarch.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        super::tell("SAVE_STATE", retroarch.local_addr().unwrap().port()).unwrap();
        let mut heard = [0; 32];
        let (size, _) = retroarch.recv_from(&mut heard).unwrap();
        assert_eq!(&heard[..size], b"SAVE_STATE");
    }

    impl Fake {
        fn new(way: Option<Way>) -> Self {
            let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            socket.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
            let port = socket.local_addr().unwrap().port();
            let memory = Arc::new(Mutex::new(memory()));
            let name = Arc::new(Mutex::new("Super Metroid (Japan, USA)".to_owned()));
            let over = Arc::new(AtomicBool::new(false));
            let (bytes, own, end) = (memory.clone(), name.clone(), over.clone());
            let thread = thread::spawn(move || {
                let mut letter = [0; 256];
                while !end.load(Ordering::Relaxed) {
                    let Ok((count, from)) = socket.recv_from(&mut letter) else { continue };
                    let text = String::from_utf8_lossy(&letter[..count]).into_owned();
                    let mut parts = text.split(' ');
                    let (what, at) = (parts.next().unwrap(), parts.next().unwrap_or(""));
                    let answer = if what == "GET_STATUS" {
                        format!("GET_STATUS PLAYING super_nes,{},crc32=0\n", own.lock().unwrap())
                    } else {
                        let count: usize = parts.next().unwrap().parse().unwrap();
                        let start = usize::from_str_radix(at, 16).unwrap();
                        let ram = what == "READ_CORE_RAM";
                        let start = if ram { start } else { start - 0x7e0000 };
                        let own = if ram { Way::Ram } else { Way::Map };
                        let mut answer = format!("{what} {at}");
                        if way == Some(own) {
                            for byte in &bytes.lock().unwrap()[start..start + count] {
                                answer += &format!(" {byte:02X}");
                            }
                        } else {
                            answer += " -1 no memory map defined";
                        }
                        answer + "\n"
                    };
                    socket.send_to(answer.as_bytes(), from).unwrap();
                }
            });
            Self { port, memory, name, over, thread: Some(thread) }
        }

        fn put(&self, at: usize, value: u16) {
            self.memory.lock().unwrap()[at..at + 2].copy_from_slice(&value.to_le_bytes());
        }

        fn link(&self) -> Link {
            Link::open(wish(), self.port).unwrap()
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            self.over.store(true, Ordering::Relaxed);
            self.thread.take().unwrap().join().unwrap();
        }
    }

    fn wish() -> Wish {
        Wish { game: Known::SuperMetroid, file: "Super Metroid (Japan, USA)".into() }
    }

    fn live(link: &mut Link) -> Metroid {
        match link.look() {
            Heard::Live(look) => *look,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn both_ways_give_the_same_game() {
        for way in [Way::Ram, Way::Map] {
            let fake = Fake::new(Some(way));
            let mut link = fake.link();
            let look = live(&mut link);
            assert_eq!(link.way, Some(way));
            assert_eq!(AREAS[usize::from(look.area)], "Norfair");
            assert_eq!(look.room, [30, 5, 3, 2]);
            assert_eq!(look.at, (32.5, 5.25));
            assert_eq!(look.energy, Stock { now: 87, most: 299 });
            assert_eq!(look.reserve, Stock { now: 40, most: 100 });
            assert_eq!((look.missiles, look.chosen), (Stock { now: 12, most: 25 }, 1));
            assert!(look.seen(31, 5) && look.seen(32, 5));
            assert!(!look.seen(30, 5) && !look.seen(33, 5) && !look.seen(31, 6));
            assert!(!look.seen(64, 5) && !look.seen(3, 32));
            assert_eq!(link.wait(), PLAYING);
        }
    }

    #[test]
    fn nobody_and_other_games_are_told_apart() {
        // A port that was free a moment ago.
        let free = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap().local_addr().unwrap().port();
        let mut link = Link::open(wish(), free).unwrap();
        for _ in 0..TRIES {
            assert_eq!(link.look(), Heard::Nobody);
            assert_eq!(link.wait(), SOON);
        }
        assert_eq!(link.look(), Heard::Nobody);
        assert_eq!(link.wait(), ALONE);

        let blind = Fake::new(None);
        assert_eq!(blind.link().look(), Heard::Blind);

        let fake = Fake::new(Some(Way::Ram));
        *fake.name.lock().unwrap() = "Another Game".into();
        assert_eq!(fake.link().look(), Heard::Other);
        // Its file can have any name, as long as it is the one that Cartigan started.
        let own = Wish { file: "another game".into(), ..wish() };
        assert!(matches!(Link::open(own, fake.port).unwrap().look(), Heard::Live(_)));

        // Something else on that port never answers.
        let mute = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let mut link = Link::open(wish(), mute.local_addr().unwrap().port()).unwrap();
        assert_eq!(link.look(), Heard::Silence);
    }

    #[test]
    fn whoever_answers_too_much_or_nonsense_keeps_nobody_waiting() {
        let words: [&[u8]; 6] = [
            b"GET_STATUS PLAYING super_nes,Super Metroid,crc32=0",
            b"READ_CORE_RAM 998",
            b"READ_CORE_RAM 998 08 00",
            b"READ_CORE_RAM 998 \xff\xfe \xc3\xa4 +8",
            b"",
            &[0xc3; 6000],
        ];
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = socket.local_addr().unwrap().port();
        let mut link = Link::open(wish(), port).unwrap();
        let to = link.socket.local_addr().unwrap();
        let over = Arc::new(AtomicBool::new(false));
        let end = over.clone();
        let flood = thread::spawn(move || {
            while !end.load(Ordering::Relaxed) {
                for word in words {
                    let _ = socket.send_to(word, to);
                }
            }
        });
        for _ in 0..5 {
            let then = Instant::now();
            assert!(!matches!(link.look(), Heard::Live(_)));
            assert!(then.elapsed() < Duration::from_secs(2), "{:?}", then.elapsed());
        }
        over.store(true, Ordering::Relaxed);
        flood.join().unwrap();
    }

    #[test]
    fn doors_pauses_and_the_title_are_no_places() {
        let fake = Fake::new(Some(Way::Ram));
        let mut link = fake.link();
        let before = live(&mut link);
        // Halfway through a door the new room is there, but Samus still counts from the old one.
        fake.put(0x0998, 0x0b);
        fake.put(0x07a1, 10);
        fake.put(0x079f, 4);
        let door = live(&mut link);
        assert_eq!((door.area, door.room, door.at), (before.area, before.room, before.at));
        fake.put(0x0998, 0x08);
        assert_eq!(live(&mut link).area, 4);

        fake.put(0x0998, 0x0f);
        assert!(live(&mut link).paused);
        assert_eq!(link.wait(), RESTING);
        for state in [0x00, 0x01, 0x04, 0x05, 0x1a, 0x27, 0x2a, 0xffff] {
            fake.put(0x0998, state);
            assert_eq!(link.look(), Heard::Waits, "{state:x}");
        }
    }

    #[test]
    fn numbers_that_the_game_cant_have_are_refused() {
        let fake = Fake::new(Some(Way::Ram));
        for (at, bad) in [(0x079f, 9), (0x07a1, 70), (0x07a9, 0), (0x09c2, 900), (0x09c4, 5)] {
            let good = word(&fake.memory.lock().unwrap(), at);
            fake.put(at.into(), bad);
            assert_eq!(fake.link().look(), Heard::Waits, "{at:x}");
            fake.put(at.into(), good);
        }
        // Whatever is in the memory, nothing breaks.
        for seed in 0..300u32 {
            let mut now = seed.wrapping_mul(2_654_435_761) | 1;
            let mut next = || {
                now ^= now << 13;
                now ^= now >> 17;
                now ^= now << 5;
                now as u8
            };
            let state: Vec<u8> = (0..STATE.1).map(|_| next()).collect();
            let room: Vec<u8> = (0..ROOM.1).map(|_| next() % 20).collect();
            let samus: Vec<u8> = (0..SAMUS.1).map(|_| next()).collect();
            if let Some(look) = read(&state, &room, &samus) {
                assert!(look.at.0 < 64.0 && look.at.1 < 32.0);
            }
        }
    }

    #[test]
    fn the_map_is_only_read_again_when_it_can_have_changed() {
        let fake = Fake::new(Some(Way::Ram));
        let mut link = fake.link();
        live(&mut link);
        fake.memory.lock().unwrap()[0x07f7] = 0x80;
        assert!(!live(&mut link).seen(0, 0));
        // One square further.
        fake.put(0x0af6, 256);
        assert!(live(&mut link).seen(0, 0));
    }

    /// Answers like RetroArch does for a core that hands out these bytes, as RetroAchievements
    /// counts them. The code of a cartridge is only there with a memory map.
    fn asked(system: &str, name: &str, ram: &[(usize, &[u8])], code: Option<&[u8]>) -> Heard {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = socket.local_addr().unwrap().port();
        socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let game = Known::of(system, [name]).unwrap();
        let mut link = Link::open(Wish { game, file: name.to_owned() }, port).unwrap();
        thread::scope(|scope| {
            scope.spawn(|| {
                let mut letter = [0; 256];
                while let Ok((count, from)) = socket.recv_from(&mut letter) {
                    let text = String::from_utf8_lossy(&letter[..count]).into_owned();
                    let parts: Vec<_> = text.split(' ').collect();
                    let mut answer = format!("{} {}", parts[0], parts.get(1).unwrap_or(&""));
                    match parts[0] {
                        "over" => return,
                        "GET_STATUS" => answer = format!("GET_STATUS PLAYING it,{name}"),
                        "READ_CORE_RAM" => {
                            let start = usize::from_str_radix(parts[1], 16).unwrap();
                            for at in start..start + parts[2].parse::<usize>().unwrap() {
                                let put = ram.iter().rev().find_map(|(from, bytes)| {
                                    bytes.get(at.checked_sub(*from)?).copied()
                                });
                                answer += &format!(" {:02X}", put.unwrap_or(0));
                            }
                        }
                        _ => match code.filter(|_| parts[1] == "80000ac") {
                            Some(code) => code.iter().for_each(|byte| {
                                answer += &format!(" {byte:02x}");
                            }),
                            None => answer += " -1 no memory map defined",
                        },
                    }
                    socket.send_to((answer + "\n").as_bytes(), from).unwrap();
                }
            });
            let heard = link.look();
            link.socket.send(b"over").unwrap();
            heard
        })
    }

    #[test]
    fn numbers_come_out_right_from_every_order_of_bytes() {
        let first = |heard: Heard| match heard {
            Heard::Page(page) => page.gauges[0].now,
            other => panic!("{other:?}"),
        };
        // The Mega Drive's bytes stand in pairs, the wrong way around: 0x0123 rings.
        let sonic = "Sonic The Hedgehog (USA, Europe)";
        let ram: &[(usize, &[u8])] =
            &[(0xf600, &[0, 0x0c]), (0xfe12, &[0, 3]), (0xfe20, &[0x23, 0x01])];
        assert_eq!(first(asked("Genesis", sonic, ram, None)), 0x123);
    }

    #[test]
    fn an_edition_goes_by_its_code_where_there_is_one() {
        let name = "Pokemon - Emerald Version (USA, Europe)";
        // Another edition is no game that is known, and an empty memory is no game at all.
        assert_eq!(asked("GBA", name, &[], Some(b"BPED")), Heard::Waits);
        assert_eq!(asked("GBA", name, &[], Some(b"BPEE")), Heard::Waits);
        assert_eq!(asked("GBA", name, &[], None), Heard::Waits);
    }

    #[test]
    fn every_part_is_reached_on_every_console() {
        for (bus, at, ram, map) in [
            (Bus::Nes, 0x6010, Some(0x6010), Some(0x6010)),
            (Bus::Snes, 0x7f_0001, Some(0x1_0001), Some(0x7f_0001)),
            (Bus::GameBoy, 0x1_0002, Some(0x1_0002), Some(0x1_0002)),
            (Bus::Advance, 0x0200_0003, Some(0x8003), Some(0x0200_0003)),
            (Bus::Advance, 0x0300_7fff, Some(0x7fff), Some(0x0300_7fff)),
            (Bus::Master, 0xc005, Some(5), None),
            (Bus::Station, 0x8001_0000, Some(0x1_0000), None),
        ] {
            let reach = |way: Way| way.reach(bus, (at, 1)).map(|(start, ..)| start);
            assert_eq!((reach(Way::Ram), reach(Way::Map)), (ram, map), "{bus:?} {at:x}");
        }
        // Whole numbers around what is needed, and how much of them to skip.
        assert_eq!(Way::Ram.reach(Bus::Mega, (0xff_0003, 2)), Some((2, 4, 1)));
        assert_eq!(Way::Ram.reach(Bus::N64, (0x8000_0006, 3)), Some((4, 8, 2)));
        // Beyond the end, over a gap, and nothing at all.
        assert_eq!(Way::Ram.reach(Bus::Nes, (0x7ff, 2)), None);
        assert_eq!(Way::Ram.reach(Bus::GameBoy, (0xdfff, 2)), None);
        assert_eq!(Way::Ram.reach(Bus::Snes, (0x7e_0000, 0)), None);
        assert_eq!(Way::Ram.reach(Bus::Snes, (0x7e_0000, MOST + 1)), None);
    }
}

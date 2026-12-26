//! The LaunchBox Games Database, which its makers offer to other apps as one large file every day.
//! It goes by in pieces, and only what is about the player's games stays.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use memchr::memmem;

use crate::scrape::{ABOUT, Details, Names, SHOTS, Wanted, clean, prose};

/// Where its pictures are.
pub const PICTURES: &str = "https://images.launchbox-app.com/";
/// Longest record that can be real.
const LONGEST: usize = 1 << 20;
/// Pictures of the same kind to try after another.
const SPARE: usize = 3;

/// What LaunchBox calls a system. More than one if it keeps models or media apart.
pub fn shelves(system: &str) -> &'static [&'static str] {
    match system {
        "3DS" => &["Nintendo 3DS"],
        "NDS" => &["Nintendo DS"],
        "Switch" | crate::systems::PEANUTS => &["Nintendo Switch"],
        "GameCube" => &["Nintendo GameCube"],
        "Wii" => &["Nintendo Wii"],
        "Wii U" => &["Nintendo Wii U"],
        "PS1" => &["Sony Playstation"],
        "PS2" => &["Sony Playstation 2"],
        "PS3" => &["Sony Playstation 3"],
        "PSP" => &["Sony PSP", "Sony PSP Minis"],
        crate::systems::VITA => &["Sony Playstation Vita"],
        "Xbox" => &["Microsoft Xbox"],
        crate::systems::XBOX_360 => &["Microsoft Xbox 360"],
        "Dreamcast" => &["Sega Dreamcast"],
        "NES" => &["Nintendo Entertainment System", "Nintendo Famicom Disk System"],
        "SNES" => &["Super Nintendo Entertainment System", "Nintendo Satellaview"],
        "N64" => &["Nintendo 64", "Nintendo 64DD"],
        "GB" => &["Nintendo Game Boy"],
        "GBC" => &["Nintendo Game Boy Color"],
        "GBA" => &["Nintendo Game Boy Advance"],
        "Genesis" => &["Sega Genesis"],
        "Master System" => &["Sega Master System"],
        "Game Gear" => &["Sega Game Gear"],
        "Sega CD" => &["Sega CD"],
        "Saturn" => &["Sega Saturn"],
        "PC Engine" => &["NEC TurboGrafx-16"],
        "PC Engine CD" => &["NEC TurboGrafx-CD"],
        "SuperGrafx" => &["PC Engine SuperGrafx"],
        "PC-FX" => &["NEC PC-FX"],
        "Atari 2600" => &["Atari 2600"],
        "Atari 5200" => &["Atari 5200"],
        "Atari 7800" => &["Atari 7800"],
        "Atari 800" => &["Atari 800", "Atari XEGS"],
        "Atari ST" => &["Atari ST"],
        "Atari Jaguar" => &["Atari Jaguar", "Atari Jaguar CD"],
        "Lynx" => &["Atari Lynx"],
        "WonderSwan" => &["WonderSwan", "WonderSwan Color"],
        "Virtual Boy" => &["Nintendo Virtual Boy"],
        "Neo Geo Pocket" => &["SNK Neo Geo Pocket", "SNK Neo Geo Pocket Color"],
        "Sega 32X" => &["Sega 32X"],
        "SG-1000" => &["Sega SG-1000"],
        "3DO" => &["3DO Interactive Multiplayer"],
        "CD-i" => &["Philips CD-i"],
        "Amiga" => &["Commodore Amiga", "Commodore Amiga CD32"],
        "C64" => &["Commodore 64"],
        "MSX" => &["Microsoft MSX", "Microsoft MSX2", "Microsoft MSX2+"],
        "ZX Spectrum" => &["Sinclair ZX Spectrum"],
        "Amstrad CPC" => &["Amstrad CPC"],
        "ColecoVision" => &["ColecoVision"],
        "Intellivision" => &["Mattel Intellivision"],
        "Vectrex" => &["GCE Vectrex"],
        "Odyssey 2" => &["Magnavox Odyssey 2"],
        "Pokémon Mini" => &["Nintendo Pokemon Mini"],
        "Game & Watch" => &["Nintendo Game & Watch"],
        "DOS" => &["MS-DOS"],
        "ScummVM" => &["ScummVM", "MS-DOS"],
        "Sharp X68000" => &["Sharp X68000"],
        "PC-88" => &["NEC PC-8801"],
        "PC" => &["Windows"],
        _ => &[],
    }
}

/// What the book says about one of the player's games. Pictures are full addresses, best first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    pub details: Details,
    /// Genre, maker and year.
    pub facts: [Option<String>; 3],
    pub covers: Vec<String>,
    pub shots: Vec<String>,
    pub logos: Vec<String>,
    pub backdrops: Vec<String>,
}

/// Kinds of pictures, in the order of the lists in [`Page`].
const KINDS: [&[&str]; 4] = [
    &["Box - Front", "Box - Front - Reconstructed", "Fanart - Box - Front"],
    &["Screenshot - Gameplay", "Screenshot - Game Title"],
    &["Clear Logo"],
    &["Fanart - Background"],
];

struct Reader {
    id: String,
    wanted: Wanted,
    /// Its file is from this part of the world.
    home: Home,
    /// Every picture with its place among those of its kind.
    pictures: [Vec<((usize, usize), String)>; 4],
    /// The number of the game in the book.
    number: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Home {
    America,
    Europe,
    Japan,
}

impl Home {
    fn of(tags: &str) -> Self {
        let has = |word| tags.contains(word);
        match () {
            () if has("usa") || has("world") => Self::America,
            () if has("japan") => Self::Japan,
            () if has("europe") => Self::Europe,
            () => Self::America,
        }
    }

    /// How far a picture's region is from home.
    fn distance(self, region: &str) -> usize {
        let of = match region {
            "" | "World" => return 1,
            "North America" | "United States" | "Canada" => Self::America,
            "Europe" | "United Kingdom" | "Australia" | "Oceania" => Self::Europe,
            "Japan" => Self::Japan,
            _ => return 3,
        };
        match of {
            _ if of == self => 0,
            Self::Japan => 4,
            _ => 2,
        }
    }
}

/// Reads the file while it comes in.
pub struct Book {
    text: Vec<u8>,
    /// Up to here, no record ends.
    seen: usize,
    shelves: HashMap<&'static str, BTreeMap<String, Names>>,
    readers: BTreeMap<String, Vec<Reader>>,
    entries: HashMap<u32, (Details, [Option<String>; 3])>,
    /// Which systems an entry belongs to, for its other names.
    places: HashMap<u32, &'static str>,
    /// The games that were found, by their number in the book.
    found: Option<HashMap<u32, Vec<(String, usize)>>>,
    stop: Arc<AtomicBool>,
}

impl Book {
    /// Looks for these games, each with its system. `stop` ends it early.
    pub fn new(games: Vec<(String, &str, Wanted)>, stop: Arc<AtomicBool>) -> Self {
        let mut shelves: HashMap<_, BTreeMap<String, Names>> = HashMap::new();
        let mut readers: BTreeMap<String, Vec<Reader>> = BTreeMap::new();
        for (id, system, wanted) in games {
            for shelf in self::shelves(system) {
                shelves.entry(*shelf).or_default().entry(system.to_owned()).or_default();
            }
            let home = Home::of(wanted.tags());
            let reader = Reader { id, wanted, home, pictures: Default::default(), number: None };
            readers.entry(system.to_owned()).or_default().push(reader);
        }
        Self {
            text: Vec::new(),
            seen: 0,
            shelves,
            readers,
            entries: HashMap::new(),
            places: HashMap::new(),
            found: None,
            stop,
        }
    }

    /// Takes the next piece. Returns false if no more is wanted.
    pub fn read(&mut self, piece: &[u8]) -> bool {
        if self.stop.load(Ordering::Relaxed) {
            return false;
        }
        self.text.extend_from_slice(piece);
        let text = std::mem::take(&mut self.text);
        let mut start = 0;
        let mut from = self.seen;
        // Records are indented by two spaces, and what is in them by four.
        while let Some(end) = memmem::find(&text[from..], b"\n  </").map(|at| from + at) {
            let Some(close) = memchr::memchr(b'>', &text[end..]).map(|at| end + at) else { break };
            self.record(&text[end + 5..close], &text[start..end]);
            (start, from) = (close + 1, close + 1);
        }
        self.text = text[start..].to_vec();
        // The next mark may have begun already.
        self.seen = self.text.len().saturating_sub(64);
        self.text.len() < LONGEST
    }

    fn record(&mut self, kind: &[u8], text: &[u8]) {
        match kind {
            b"Game" => self.game(text),
            b"GameAlternateName" => self.other_name(text),
            b"GameImage" => self.picture(text),
            _ => {}
        }
    }

    fn game(&mut self, text: &[u8]) {
        let Some(platform) = field(text, "Platform") else { return };
        let Some((shelf, names)) = self
            .shelves
            .iter_mut()
            .find_map(|(shelf, names)| (**shelf == *platform).then_some((*shelf, names)))
        else {
            return;
        };
        let (Some(name), Some(number)) = (field(text, "Name"), number(text)) else { return };
        for names in names.values_mut() {
            names.call(&name, &number.to_string());
        }
        self.places.insert(number, shelf);
        let raw = |name: &str| field(text, name);
        let votes = raw("CommunityRatingCount").and_then(|count| count.parse::<u32>().ok());
        let rating = raw("CommunityRating").and_then(|share| share.parse::<f64>().ok());
        let rating = rating.filter(|share| votes >= Some(5) && (0.05..=5.0).contains(share));
        let players = match raw("MaxPlayers").and_then(|most| most.parse::<u32>().ok()) {
            Some(1) => Some("1 player".into()),
            Some(most @ 2..=99) => Some(format!("1 to {most} players")),
            _ => None,
        };
        let date = raw("ReleaseDate").filter(|date| date.len() >= 10);
        let day = date.as_deref().and_then(day);
        let year = raw("ReleaseYear").or_else(|| Some(date?.get(..4)?.to_owned()));
        let genre = raw("Genres").and_then(|all| Some(all.split(';').next()?.trim().to_owned()));
        let facts = [genre, raw("Developer"), year];
        let mut at = 0..;
        let facts = facts.map(|fact| clean(at.next()?, &fact?));
        let details = Details {
            about: raw("Overview").and_then(|text| prose(&text, ABOUT)),
            players,
            rating: rating.map(|share| (20.0 * share).round() as u8),
            day,
            ..Details::default()
        };
        self.entries.insert(number, (details, facts));
    }

    /// Other names come after all games, so the one that is really called so wins.
    fn other_name(&mut self, text: &[u8]) {
        let Some(number) = number(text) else { return };
        let Some(names) = self.places.get(&number).and_then(|shelf| self.shelves.get_mut(shelf))
        else {
            return;
        };
        if let Some(name) = field(text, "AlternateName") {
            for names in names.values_mut() {
                names.call(&name, &number.to_string());
            }
        }
    }

    /// All names are in, so the player's games are looked up.
    fn look_up(&mut self) {
        let mut found: HashMap<u32, Vec<(String, usize)>> = HashMap::new();
        let shelves = std::mem::take(&mut self.shelves);
        let shelves: HashMap<_, BTreeMap<String, Names>> = shelves
            .into_iter()
            .map(|(shelf, all)| {
                (shelf, all.into_iter().map(|(system, names)| (system, names.sorted())).collect())
            })
            .collect();
        for (system, readers) in &mut self.readers {
            for (at, reader) in readers.iter_mut().enumerate() {
                let names = || {
                    let all = self::shelves(system).iter();
                    all.filter_map(|shelf| shelves.get(shelf)?.get(system))
                };
                names().for_each(|names| names.settle(&mut reader.wanted));
                let number = names().find_map(|names| names.find(&reader.wanted)?.parse().ok());
                reader.number = number;
                if let Some(number) = number {
                    found.entry(number).or_default().push((system.clone(), at));
                }
            }
        }
        self.entries.retain(|number, _| found.contains_key(number));
        self.places = HashMap::new();
        self.found = Some(found);
    }

    fn picture(&mut self, text: &[u8]) {
        if self.found.is_none() {
            self.look_up();
        }
        let games = self.found.as_ref().and_then(|found| found.get(&number(text)?));
        let Some(games) = games else { return };
        let (Some(kind), Some(file)) = (field(text, "Type"), field(text, "FileName")) else {
            return;
        };
        let place = KINDS
            .iter()
            .enumerate()
            .find_map(|(list, kinds)| Some((list, kinds.iter().position(|one| **one == *kind)?)));
        let Some((list, rank)) = place else { return };
        let fits = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_');
        if file.is_empty() || file.starts_with('.') || !file.bytes().all(fits) {
            return;
        }
        let region = field(text, "Region").unwrap_or_default();
        for (system, at) in games {
            let Some(reader) = self.readers.get_mut(system).and_then(|all| all.get_mut(*at)) else {
                continue;
            };
            let place = (rank, reader.home.distance(&region));
            reader.pictures[list].push((place, format!("{PICTURES}{file}")));
        }
    }

    /// The end of the file. Says what it knows about each game that it has.
    pub fn close(mut self) -> Vec<(String, Page)> {
        if self.found.is_none() {
            self.look_up();
        }
        let mut pages = Vec::new();
        for mut reader in self.readers.into_values().flatten() {
            let Some(number) = reader.number else { continue };
            let (details, facts) = self.entries.get(&number).cloned().unwrap_or_default();
            // The first ones of the same rank stay in front.
            reader.pictures.iter_mut().for_each(|all| all.sort_by_key(|(place, _)| *place));
            let [covers, shots, logos, backdrops] = reader.pictures.map(|all| {
                all.into_iter().map(|(_, url)| url).take(SHOTS.max(SPARE)).collect::<Vec<_>>()
            });
            let page = Page { details, facts, covers, shots, logos, backdrops };
            pages.push((reader.id, page));
        }
        pages
    }
}

/// What stands in a field of a record.
fn field(record: &[u8], name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let start = memmem::find(record, open.as_bytes())? + open.len();
    let end = start + memmem::find(&record[start..], format!("</{name}>").as_bytes())?;
    let text = String::from_utf8_lossy(&record[start..end]);
    let plain = text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"");
    let plain = plain.replace("&apos;", "'").replace("&#39;", "'").replace("&amp;", "&");
    Some(plain.trim().to_owned())
}

fn number(record: &[u8]) -> Option<u32> {
    field(record, "DatabaseID")?.parse().ok()
}

/// Days since 1970 of a date such as `2001-03-21`.
fn day(date: &str) -> Option<i64> {
    let mut parts = date.get(..10)?.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if !(1950..2100).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Years begin in March here, so the odd day is the last one.
    let (year, month) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let days = 365 * year + year / 4 - year / 100 + year / 400;
    Some(days + (153 * month + 2) / 5 + day - 1 - 719_468)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = include_str!("../tests/data/book.xml");

    fn read(size: usize, games: &[(&str, &str)]) -> BTreeMap<String, Page> {
        let wanted = games.iter().map(|(system, file)| {
            ((*file).to_owned(), *system, Wanted::new(file, file.split(" (").next().unwrap()))
        });
        let mut book = Book::new(wanted.collect(), Arc::default());
        for piece in TEXT.as_bytes().chunks(size) {
            assert!(book.read(piece));
        }
        book.close().into_iter().collect()
    }

    #[test]
    fn finds_the_games_of_the_player() {
        let games = [
            ("GBA", "Harbor Lights (USA).gba"),
            ("GBA", "Minato no Akari (Japan).gba"),
            ("NES", "Harbor Lights.nes"),
            ("SNES", "Harbor Lights.sfc"),
        ];
        let pages = read(4096, &games);
        let page = &pages["Harbor Lights (USA).gba"];
        let about = page.details.about.as_deref().unwrap();
        assert_eq!(about, "Row & light the lamps. All of them.");
        assert_eq!(page.details.players.as_deref(), Some("1 to 4 players"));
        assert_eq!((page.details.rating, page.details.day), (Some(80), Some(11_402)));
        let facts = ["Puzzle", "Tidewater", "2001"].map(|fact| Some(fact.to_owned()));
        assert_eq!(page.facts, facts);
        let files = |urls: &[String]| {
            urls.iter()
                .map(|url| url.strip_prefix(PICTURES).unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(files(&page.covers), ["us.jpg", "eu.jpg", "jp.jpg", "made.png"]);
        assert_eq!(files(&page.shots), ["game.png", "title.png"]);
        assert_eq!((files(&page.logos), page.backdrops.len()), (vec!["logo.png".into()], 0));
        // By its other name, and with the box of its own country.
        assert_eq!(files(&pages["Minato no Akari (Japan).gba"].covers)[0], "jp.jpg");
        assert_eq!(files(&pages["Harbor Lights.nes"].covers), ["nes.jpg"]);
        assert!(!pages.contains_key("Harbor Lights.sfc"), "another system has another game");
        // It doesn't matter where one piece ends and the next begins.
        for size in [1, 7, 100] {
            assert_eq!(read(size, &games), pages);
        }
    }

    #[test]
    fn stops_when_nobody_waits() {
        let stop = Arc::new(AtomicBool::new(false));
        let mut book = Book::new(Vec::new(), stop.clone());
        assert!(book.read(b"<LaunchBox>"));
        stop.store(true, Ordering::Relaxed);
        assert!(!book.read(b"  <Game>"));
    }
}

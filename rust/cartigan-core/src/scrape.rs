//! Finds artwork and facts for games by name in the public lists of the libretro project.
//!
//! Nothing here goes online. The caller fetches a list, and this matches the library against it on
//! the device, so no list of the player's games leaves it.

use std::collections::HashMap;

use crate::titles;

/// Entries kept from one list. The longest real one has about half of this.
const LIMIT: usize = 60_000;

/// What the libretro project calls a system. Two if it keeps the color models apart.
pub fn libraries(system: &str) -> &'static [&'static str] {
    match system {
        "3DS" => &["Nintendo - Nintendo 3DS"],
        "NDS" => &["Nintendo - Nintendo DS"],
        "GameCube" => &["Nintendo - GameCube"],
        "Wii" => &["Nintendo - Wii"],
        "Wii U" => &["Nintendo - Wii U"],
        "Switch" => &["Nintendo - Switch"],
        "PS1" => &["Sony - PlayStation"],
        "PS2" => &["Sony - PlayStation 2"],
        "PS3" => &["Sony - PlayStation 3"],
        "PSP" => &["Sony - PlayStation Portable"],
        "Dreamcast" => &["Sega - Dreamcast"],
        "NAOMI" => &["Sega - Naomi"],
        "NES" => &["Nintendo - Nintendo Entertainment System"],
        "SNES" => &["Nintendo - Super Nintendo Entertainment System"],
        "N64" => &["Nintendo - Nintendo 64"],
        "GB" => &["Nintendo - Game Boy"],
        "GBC" => &["Nintendo - Game Boy Color"],
        "GBA" => &["Nintendo - Game Boy Advance"],
        "Genesis" => &["Sega - Mega Drive - Genesis"],
        "Master System" => &["Sega - Master System - Mark III"],
        "Game Gear" => &["Sega - Game Gear"],
        "Sega CD" => &["Sega - Mega-CD - Sega CD"],
        "Saturn" => &["Sega - Saturn"],
        "Arcade" => &["MAME", "FBNeo - Arcade Games"],
        "PC Engine" => &["NEC - PC Engine - TurboGrafx 16"],
        "Atari 2600" => &["Atari - 2600"],
        "Atari 7800" => &["Atari - 7800"],
        "Lynx" => &["Atari - Lynx"],
        "WonderSwan" => &["Bandai - WonderSwan", "Bandai - WonderSwan Color"],
        "Virtual Boy" => &["Nintendo - Virtual Boy"],
        "Neo Geo Pocket" => &["SNK - Neo Geo Pocket", "SNK - Neo Geo Pocket Color"],
        "Sega 32X" => &["Sega - 32X"],
        "SG-1000" => &["Sega - SG-1000"],
        "PC Engine CD" => &["NEC - PC Engine CD - TurboGrafx-CD"],
        "SuperGrafx" => &["NEC - PC Engine SuperGrafx"],
        "PC-FX" => &["NEC - PC-FX"],
        "3DO" => &["The 3DO Company - 3DO"],
        "CD-i" => &["Philips - CD-i"],
        "Atari 5200" => &["Atari - 5200"],
        "Atari Jaguar" => &["Atari - Jaguar"],
        "Atari ST" => &["Atari - ST"],
        "Atari 800" => &["Atari - 8-bit Family"],
        "Amiga" => &["Commodore - Amiga"],
        "C64" => &["Commodore - 64"],
        "MSX" => &["Microsoft - MSX", "Microsoft - MSX2"],
        "ZX Spectrum" => &["Sinclair - ZX Spectrum", "Sinclair - ZX Spectrum +3"],
        "Amstrad CPC" => &["Amstrad - CPC"],
        "ColecoVision" => &["Coleco - ColecoVision"],
        "Intellivision" => &["Mattel - Intellivision"],
        "Vectrex" => &["GCE - Vectrex"],
        "Odyssey 2" => &["Magnavox - Odyssey2"],
        "Pokémon Mini" => &["Nintendo - Pokemon Mini"],
        "Game & Watch" => &["Handheld Electronic Game"],
        "DOS" => &["DOS"],
        "ScummVM" => &["ScummVM"],
        "Doom" => &["DOOM"],
        "Sharp X68000" => &["Sharp - X68000"],
        _ => &[],
    }
}

/// The folder with the list of a library's games.
pub fn list_folder(library: &str) -> &'static str {
    match library {
        "MAME" => "metadat/mame",
        "FBNeo - Arcade Games" => "metadat/fbneo-split",
        "Sharp - X68000" => "metadat/tosec",
        "Nintendo - Wii U"
        | "DOS"
        | "ScummVM"
        | "DOOM"
        | "Handheld Electronic Game"
        | "Sinclair - ZX Spectrum"
        | "Amstrad - CPC" => "dat",
        "Nintendo - GameCube"
        | "Nintendo - Wii"
        | "Sony - PlayStation"
        | "Sony - PlayStation 2"
        | "Sony - PlayStation 3"
        | "Sony - PlayStation Portable"
        | "Sega - Dreamcast"
        | "Sega - Naomi"
        | "Sega - Mega-CD - Sega CD"
        | "Sega - Saturn"
        | "NEC - PC Engine CD - TurboGrafx-CD"
        | "NEC - PC-FX"
        | "The 3DO Company - 3DO"
        | "Philips - CD-i" => "metadat/redump",
        _ => "metadat/no-intro",
    }
}

/// The facts that are looked up, as the lists call them.
pub const FIELDS: [&str; 3] = ["genre", "developer", "releaseyear"];

/// Where a library keeps its facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facts {
    Nowhere,
    /// One list in this folder has all of them.
    Together(&'static str),
    /// A list for each of these fields.
    Apart(&'static [usize]),
}

pub fn facts_of(library: &str) -> Facts {
    match library {
        "Nintendo - Nintendo 3DS"
        | "Nintendo - GameCube"
        | "Nintendo - Wii"
        | "Sony - PlayStation 3" => Facts::Together("dat"),
        "MAME"
        | "FBNeo - Arcade Games"
        | "Sharp - X68000"
        | "Nintendo - Wii U"
        | "DOS"
        | "ScummVM"
        | "DOOM"
        | "Handheld Electronic Game"
        | "Sinclair - ZX Spectrum" => Facts::Together(list_folder(library)),
        "Sony - PlayStation Portable" => Facts::Apart(&[0, 2]),
        "Sega - Dreamcast" => Facts::Apart(&[1]),
        "Sony - PlayStation"
        | "Sony - PlayStation 2"
        | "Sega - Naomi"
        | "Sega - Mega-CD - Sega CD"
        | "Sega - Saturn"
        | "NEC - PC-FX"
        | "The 3DO Company - 3DO"
        | "Philips - CD-i"
        | "Atari - ST"
        | "Atari - 8-bit Family"
        | "Commodore - Amiga"
        | "Commodore - 64"
        | "Nintendo - Switch"
        | "Amstrad - CPC"
        | "Nintendo - Pokemon Mini" => Facts::Nowhere,
        _ => Facts::Apart(&[0, 1, 2]),
    }
}

#[derive(Debug)]
struct Item {
    /// What stands in brackets after the title.
    tags: String,
    value: String,
    /// The number on the disc, or nothing.
    serial: String,
    /// The title as it's written, for arcade games.
    title: String,
}

/// The number that Wikidata gave a system.
pub fn platform(system: &str) -> Option<&'static str> {
    Some(match system {
        "3DS" => "Q203597",
        "NDS" => "Q170323",
        "GameCube" => "Q182172",
        "Wii" => "Q8079",
        "Wii U" => "Q56942",
        "Switch" => "Q19610114",
        "PS1" => "Q10677",
        "PS2" => "Q10680",
        "PS3" => "Q10683",
        "PSP" => "Q170325",
        "Dreamcast" => "Q184198",
        "NAOMI" => "Q1369174",
        "NES" => "Q172742",
        "SNES" => "Q183259",
        "N64" => "Q184839",
        "GB" => "Q186437",
        "GBC" => "Q203992",
        "GBA" => "Q188642",
        "Genesis" => "Q10676",
        "Master System" => "Q209868",
        "Game Gear" => "Q751719",
        "Sega CD" => "Q1047516",
        "Saturn" => "Q200912",
        "Arcade" => "Q192851",
        "PC Engine" => "Q1057377",
        "PC Engine CD" => "Q10854461",
        "Atari 2600" => "Q206261",
        "Atari 5200" => "Q743222",
        "Atari 7800" => "Q753600",
        "Lynx" => "Q753657",
        "WonderSwan" => "Q1065792",
        "Virtual Boy" => "Q164651",
        "Neo Geo Pocket" => "Q1977455",
        "Sega 32X" => "Q1063978",
        "SG-1000" => "Q1136956",
        "PC-FX" => "Q1136902",
        "3DO" => "Q229429",
        "CD-i" => "Q1023103",
        "Atari Jaguar" => "Q650601",
        "Atari ST" => "Q627302",
        "Atari 800" => "Q249075",
        "Amiga" => "Q100047",
        "C64" => "Q99775",
        "MSX" => "Q853547",
        "ZX Spectrum" => "Q23882",
        "Amstrad CPC" => "Q478829",
        "ColecoVision" => "Q1046862",
        "Intellivision" => "Q1061441",
        "Vectrex" => "Q767631",
        "Odyssey 2" => "Q576932",
        "Game & Watch" => "Q215034",
        "DOS" => "Q170434",
        "Sharp X68000" => "Q1758277",
        "PC-88" => "Q1338888",
        _ => return None,
    })
}

/// Asks Wikidata for all video games on a system, with their genres, a developer and the first
/// year. Names are under "mul" there if they are the same in every language.
pub fn question(platform: &str) -> String {
    let name = |of: &str, to: &str| {
        format!("?{of} rdfs:label ?{to} . FILTER(LANG(?{to}) IN (\"en\",\"mul\"))")
    };
    format!(
        "SELECT ?name (GROUP_CONCAT(DISTINCT ?kind;separator=\"|\") AS ?genre) \
         (MIN(?maker) AS ?developer) (MIN(YEAR(?day)) AS ?year) WHERE {{ \
         ?game wdt:P400 wd:{platform} ; wdt:P31 wd:Q7889 . {} \
         OPTIONAL {{ ?game wdt:P136 ?g . {} }} OPTIONAL {{ ?game wdt:P178 ?d . {} }} \
         OPTIONAL {{ ?game wdt:P577 ?day }} }} GROUP BY ?game ?name",
        name("game", "name"),
        name("g", "kind"),
        name("d", "maker"),
    )
}

/// One plain word for the many kinds of games that Wikidata knows, or nothing for those that only
/// say what a game is about.
fn plain_genre(kinds: &str) -> Option<&'static str> {
    const WORDS: [(&str, &str); 38] = [
        ("role-playing", "Role-playing"),
        ("dungeon crawl", "Role-playing"),
        ("survival horror", "Horror"),
        ("fighting", "Fighting"),
        ("beat 'em up", "Beat 'em up"),
        ("wrestling", "Sports"),
        ("racing", "Racing"),
        ("kart", "Racing"),
        ("puzzle", "Puzzle"),
        ("pinball", "Pinball"),
        ("metroidvania", "Platform"),
        ("platform", "Platform"),
        ("shoot 'em up", "Shooter"),
        ("shooter", "Shooter"),
        ("run and gun", "Shooter"),
        ("bullet hell", "Shooter"),
        ("rhythm", "Music"),
        ("music", "Music"),
        ("strategy", "Strategy"),
        ("tactic", "Strategy"),
        ("tower defense", "Strategy"),
        ("visual novel", "Visual novel"),
        ("dating sim", "Visual novel"),
        ("football", "Sports"),
        ("basketball", "Sports"),
        ("hockey", "Sports"),
        ("golf", "Sports"),
        ("tennis", "Sports"),
        ("baseball", "Sports"),
        ("sports", "Sports"),
        ("simulation", "Simulation"),
        ("party", "Party"),
        ("board", "Board game"),
        ("card game", "Card game"),
        ("action-adventure", "Action adventure"),
        ("adventure", "Adventure"),
        ("educational", "Educational"),
        ("action", "Action"),
    ];
    let kinds = kinds.to_lowercase();
    WORDS.iter().find(|(word, _)| kinds.contains(word)).map(|(_, plain)| *plain)
}

/// A list of names, each with something that belongs to it.
#[derive(Debug, Default)]
pub struct Names {
    whole: HashMap<String, usize>,
    /// By title alone. Several releases can share one.
    titles: HashMap<String, Vec<usize>>,
    entries: Vec<Item>,
}

/// A game to look for in one or more lists, with its names in the form that the lists use.
pub struct Wanted {
    stem: String,
    /// The title of the file, then the title on the screen.
    keys: [String; 2],
}

impl Wanted {
    pub fn new(file: &str, title: &str) -> Self {
        let stem = stem(file);
        let keys = [title_key(parts(&stem).0), title_key(parts(&plain(title)).0)];
        Self { stem, keys }
    }
}

/// The title before the first tag, and the tags.
fn parts(name: &str) -> (&str, &str) {
    let cut = [" (", " ["].iter().filter_map(|open| name.find(open)).min().unwrap_or(name.len());
    name.split_at(cut)
}

/// The name of a file without its folder and ending, as the lists would have it.
pub fn stem(file: &str) -> String {
    let file = file.rsplit('/').next().unwrap_or(file);
    plain(file.rsplit_once('.').map_or(file, |(stem, _)| stem))
}

/// Only letters and digits count, and small words don't, because lists disagree about them.
fn title_key(title: &str) -> String {
    let key = titles::key(title);
    let words = key
        .split(|c: char| !c.is_alphanumeric() && c != '+')
        .filter(|word| !word.is_empty() && !matches!(*word, "the" | "a" | "an" | "and"));
    words.collect::<Vec<_>>().join(" ")
}

/// The name as a file can have it.
fn file_name(name: &str) -> String {
    name.trim().replace(['&', '*', '/', ':', '`', '<', '>', '?', '\\', '|', '"'], "_")
}

fn plain(name: &str) -> String {
    file_name(name).to_lowercase()
}

const REGIONS: [&str; 14] = [
    "usa",
    "world",
    "europe",
    "japan",
    "australia",
    "asia",
    "brazil",
    "canada",
    "china",
    "france",
    "germany",
    "italy",
    "korea",
    "spain",
];
const UNFINISHED: [&str; 11] = [
    "beta",
    "proto",
    "demo",
    "sample",
    "kiosk",
    "pirate",
    "hack",
    "unl",
    "aftermarket",
    "program",
    "bios",
];

/// Lower is better: the player's own region, then the usual ones, and last what isn't a release.
fn rank(tags: &str, own: &str) -> usize {
    let has = |tags: &str, word: &str| {
        tags.split(|c: char| !c.is_alphanumeric()).any(|part| part == word)
    };
    let region = REGIONS.iter().position(|region| has(tags, region)).unwrap_or(REGIONS.len());
    let same = REGIONS.iter().any(|region| has(own, region) && has(tags, region));
    let unfinished = UNFINISHED.iter().any(|word| has(tags, word) && !has(own, word));
    // Without a region, the plain title comes before special editions.
    let edition = region == REGIONS.len() && !tags.is_empty();
    usize::from(unfinished) * 100 + usize::from(!same) * 20 + region + usize::from(edition)
}

/// One game in a list.
#[derive(Default)]
struct Entry<'a> {
    name: Option<&'a str>,
    /// The short file name that an arcade game goes by.
    set: Option<&'a str>,
    serial: Option<&'a str>,
    facts: [Option<&'a str>; 3],
}

/// The text between quotation marks, or all of it.
fn value(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix('"').and_then(|text| text.strip_suffix('"')).unwrap_or(text)
}

/// Text from a server for a line on the screen: not endless, and without signs that turn it around.
pub fn printable(text: &str, most: usize) -> String {
    let odd = |c: char| {
        c.is_control()
            || matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    text.chars().filter(|c| !odd(*c)).take(most).collect()
}

/// A fact that can be shown, or nothing if it doesn't look like one.
fn clean(field: usize, fact: &str) -> Option<String> {
    let fact = printable(fact, 60);
    let year = fact.len() == 4 && fact.bytes().all(|b| b.is_ascii_digit());
    let fits = !fact.is_empty() && !fact.starts_with("<unknown") && (field != 2 || year);
    fits.then_some(fact)
}

/// Goes through a clrmamepro list, where every game is a block of lines.
fn entries<'a>(list: &'a str, mut each: impl FnMut(Entry<'a>)) {
    let mut open: Option<Entry> = None;
    for line in list.lines().map(str::trim) {
        if line == ")" {
            open.take().into_iter().for_each(&mut each);
            continue;
        }
        let Some((word, rest)) = line.split_once(' ') else { continue };
        if word == "game" || word == "machine" {
            open = Some(Entry::default());
            continue;
        }
        let Some(entry) = &mut open else { continue };
        match word {
            "name" => entry.name = Some(value(rest)),
            // The lists with only one kind of facts have the name here.
            "comment" => entry.name = entry.name.or(Some(value(rest))),
            "serial" => entry.serial = Some(value(rest)),
            "genre" => entry.facts[0] = Some(value(rest)),
            "developer" | "manufacturer" => entry.facts[1] = Some(value(rest)),
            "releaseyear" | "year" => entry.facts[2] = Some(value(rest)),
            "rom" if entry.set.is_none() => {
                let file = rest.trim_start_matches(['(', ' ']).strip_prefix("name ");
                let file = file.and_then(|file| file.split_whitespace().next());
                entry.set = file.and_then(|file| file.strip_suffix(".zip"));
            }
            _ => {}
        }
    }
}

impl Names {
    fn add(&mut self, entry: &Entry, value: impl FnOnce(&str) -> String) {
        let Some(full) = entry.name else { return };
        let name = plain(full);
        let (title, tags) = parts(&name);
        let key = title_key(title);
        // Some lists have an entry for every version or file of a game.
        let known = self.whole.get(&name).copied();
        if known.is_none() && (key.is_empty() || self.entries.len() >= LIMIT) {
            return;
        }
        let at = known.unwrap_or(self.entries.len());
        if let Some(set) = entry.set {
            self.whole.entry(set.to_lowercase()).or_insert(at);
        }
        if known.is_none() {
            let serial = entry.serial.unwrap_or_default().to_owned();
            let title = entry.set.map_or(String::new(), |_| printable(parts(full).0, 120));
            self.entries.push(Item { tags: tags.to_owned(), value: value(full), serial, title });
            self.titles.entry(key).or_default().push(at);
            self.whole.insert(name, at);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The games in a list. The value is the picture's file, escaped for a link.
    pub fn pictures(list: &str) -> Self {
        let mut names = Self::default();
        entries(list, |entry| {
            names.add(&entry, |name| format!("{}.png", escaped(&file_name(name))));
        });
        names
    }

    /// The facts in a list, in the order of [`FIELDS`].
    pub fn facts(list: &str) -> [Self; 3] {
        let mut all: [Self; 3] = Default::default();
        entries(list, |entry| {
            for (field, names) in all.iter_mut().enumerate() {
                if let Some(fact) = entry.facts[field].and_then(|fact| clean(field, fact)) {
                    names.add(&entry, |_| fact);
                }
            }
        });
        all
    }

    /// The games in a GameTDB list, where every line is `ID = title`. The value is the ID.
    pub fn titles(list: &str) -> Self {
        let mut names = Self::default();
        for line in list.lines() {
            let Some((id, name)) = line.split_once(" = ") else { continue };
            let code = (4..=6).contains(&id.len())
                && id.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
            if code {
                names.add(&Entry { name: Some(name), ..Entry::default() }, |_| id.to_owned());
            }
        }
        names
    }

    /// The facts in an answer to [`question`], in the order of [`FIELDS`].
    pub fn answers(answer: &serde_json::Value) -> [Self; 3] {
        let mut all: [Self; 3] = Default::default();
        for row in answer["results"]["bindings"].as_array().into_iter().flatten() {
            let text = |field: &str| row[field]["value"].as_str().unwrap_or_default();
            let entry = Entry { name: Some(text("name")), ..Entry::default() };
            if let Some(genre) = plain_genre(text("genre")) {
                all[0].add(&entry, |_| genre.to_owned());
            }
            for (field, key) in [(1, "developer"), (2, "year")] {
                if let Some(fact) = clean(field, text(key)) {
                    all[field].add(&entry, |_| fact);
                }
            }
        }
        all
    }

    /// The entry for a game: the same file name first, then the same title in the best release.
    pub fn find(&self, game: &Wanted) -> Option<&str> {
        self.all(game).first().map(|(value, _)| *value)
    }

    /// The real title of an arcade game, whose file only has a short name such as `mslug.zip`.
    pub fn arcade_title(&self, file: &str) -> Option<&str> {
        let item = &self.entries[*self.whole.get(&stem(file))?];
        Some(item.title.as_str()).filter(|title| !title.is_empty())
    }

    /// The value and the serial number of every entry with the title of a game, best first.
    pub fn all(&self, game: &Wanted) -> Vec<(&str, &str)> {
        let whole = self.whole.get(&game.stem).copied();
        let own_tags = parts(&game.stem).1;
        let found = game.keys.iter().find_map(|key| self.titles.get(key));
        let mut places: Vec<usize> = found.into_iter().flatten().copied().collect();
        places.extend(whole.filter(|at| !places.contains(at)));
        places.sort_by_key(|at| (Some(*at) != whole, rank(&self.entries[*at].tags, own_tags), *at));
        let items = places.into_iter().map(|at| &self.entries[at]);
        items.map(|item| (item.value.as_str(), item.serial.as_str())).collect()
    }
}

/// The start of a PlayStation serial such as `SLUS-20312GH`, without what only this print has.
pub fn disc_number(serial: &str) -> Option<&str> {
    let number = serial.get(..10)?;
    let (maker, digits) = number.split_once('-')?;
    let fits = maker.len() == 4 && maker.bytes().all(|b| b.is_ascii_uppercase());
    (fits && digits.bytes().all(|b| b.is_ascii_digit())).then_some(number)
}

/// Text for a link.
pub fn escaped(text: &str) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(names: &[&str]) -> String {
        let games = names.iter().map(|name| format!("game (\n\tname \"{name}\"\n)\n"));
        format!("clrmamepro (\n\tname \"All\"\n)\n{}", games.collect::<String>())
    }

    #[test]
    fn pictures_match_by_file_then_title_then_region() {
        let names = Names::pictures(&list(&[
            "Harbor Lights (Japan)",
            "Harbor Lights (USA) (Beta)",
            "Harbor Lights (Europe)",
            "Harbor Lights (USA)",
            "Harbor Lights (USA)",
            "Legend of Copper, The - Tom & Ann (World)",
        ]));
        assert_eq!(names.entries.len(), 5);
        let find = |file, title| names.find(&Wanted::new(file, title));
        assert_eq!(
            find("gba/Harbor Lights (Japan).gba", ""),
            Some("Harbor%20Lights%20%28Japan%29.png")
        );
        assert_eq!(find("Harbor Lights.zip", ""), Some("Harbor%20Lights%20%28USA%29.png"));
        assert_eq!(
            find("Harbor Lights (Europe) (Rev 1).zip", ""),
            Some("Harbor%20Lights%20%28Europe%29.png")
        );
        assert_eq!(
            find("x1.zip", "The Legend of Copper: Tom & Ann"),
            Some("Legend%20of%20Copper%2C%20The%20-%20Tom%20_%20Ann%20%28World%29.png")
        );
        // Another number is another game.
        assert_eq!(find("Harbor Lights 2.zip", "Harbor Lights 2"), None);
        assert_eq!(find("", ""), None);
    }

    #[test]
    fn arcade_games_go_by_their_short_name() {
        let list = "game (\n\tname \"Harbor Patrol (World, set 1)\"\n\tyear \"1984\"\n\t\
            developer \"Tidewater\"\n\trom ( name hpatrol.zip size 9 crc 1 )\n)\n";
        let cover = "Harbor%20Patrol%20%28World%2C%20set%201%29.png";
        assert_eq!(
            Names::pictures(list).find(&Wanted::new("arcade/hpatrol.zip", "hpatrol")),
            Some(cover)
        );
        assert_eq!(Names::pictures(list).arcade_title("hpatrol.zip"), Some("Harbor Patrol"));
        let [genre, developer, year] = Names::facts(list);
        assert!(genre.is_empty());
        assert_eq!(developer.find(&Wanted::new("HPATROL.zip", "")), Some("Tidewater"));
        assert_eq!(year.find(&Wanted::new("hpatrol.zip", "")), Some("1984"));
    }

    #[test]
    fn odd_titles_from_a_server_are_left_out() {
        for (name, fits) in [
            ("Harbor Patrol".to_owned(), true),
            ("ab ".repeat(2000), false),
            ("Harbor\u{7} Patrol".to_owned(), false),
        ] {
            let list = format!("game (\nname \"{name}\"\nrom ( name hpatrol.zip size 9 )\n)\n");
            let names = Names::pictures(&list);
            assert_eq!(names.arcade_title("hpatrol.zip").is_some(), fits);
        }
        assert_eq!(printable("a\u{202e}b\u{7}cd", 3), "abc");
    }

    #[test]
    fn facts_come_from_the_list() {
        let list = "clrmamepro (\n\tname \"Genres\"\n)\n\ngame (\n\tcomment \"Orbital (USA)\"\n\t\
            genre \"Puzzle\"\n\treleaseyear 199?\n\trom ( crc 1 )\n)\n\ngame (\n\tgenre \"Lost\"\n)\n";
        let [genre, _, year] = Names::facts(list);
        assert_eq!(genre.find(&Wanted::new("Orbital (Europe).gba", "")), Some("Puzzle"));
        assert_eq!(genre.entries.len(), 1);
        assert!(year.is_empty());
    }

    #[test]
    fn discs_have_numbers() {
        let list = "game (\n\tname \"Orbital (USA)\"\n\tserial \"SLUS-20312GH\"\n)\n";
        let names = Names::pictures(list);
        let found = names.all(&Wanted::new("Orbital.chd", ""));
        assert_eq!(found, [("Orbital%20%28USA%29.png", "SLUS-20312GH")]);
        assert_eq!(disc_number(found[0].1), Some("SLUS-20312"));
        for other in ["", "ASVP52", "SLUS-2031", "SLUS-2031/../", "slus-20312", "SLÜS-20312"] {
            assert_eq!(disc_number(other), None, "{other}");
        }
    }

    #[test]
    fn wikidata_and_gametdb_fill_the_gaps() {
        let list = "TITLES = https://example.org (type: Switch)\n\
            AAAC3 = Orbital Drift [Starter Pack]\nAAACA = Orbital Drift\nnot a line\n";
        let names = Names::titles(list);
        let ids: Vec<&str> = names
            .all(&Wanted::new("Orbital Drift [0100000].nsp", ""))
            .iter()
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(ids, ["AAACA", "AAAC3"]);

        let answer = serde_json::json!({"results": {"bindings": [
            {"name": {"value": "Orbital Drift"}, "year": {"value": "1998"},
             "genre": {"value": "cyberpunk video game|action role-playing game"},
             "developer": {"value": "Tidewater"}},
            {"name": {"value": "Night Ferry"}, "genre": {"value": "fantasy video game"},
             "year": {"value": "-1"}},
        ]}});
        let facts = Names::answers(&answer);
        let found =
            facts.each_ref().map(|names| names.find(&Wanted::new("Orbital Drift (USA).chd", "")));
        assert_eq!(found, [Some("Role-playing"), Some("Tidewater"), Some("1998")]);
        assert!(facts.iter().all(|names| names.find(&Wanted::new("Night Ferry", "")).is_none()));
        // Whatever it is, it's no list of games.
        assert!(Names::answers(&serde_json::Value::Null)[0].is_empty());
    }

    /// Takes the real lists from a folder, if there is one, and checks what they give.
    #[test]
    #[ignore = "needs the lists of the libretro project"]
    fn real_lists() {
        let folder = std::env::var("LISTS").expect("a folder");
        for file in std::fs::read_dir(folder).expect("readable").flatten() {
            let text =
                String::from_utf8_lossy(&std::fs::read(file.path()).expect("a file")).into_owned();
            let started = std::time::Instant::now();
            let names = Names::pictures(&text);
            let facts = Names::facts(&text).map(|names| names.entries.len());
            println!(
                "{:?} {} {facts:?} {:?}",
                file.file_name(),
                names.entries.len(),
                started.elapsed()
            );
        }
    }

    #[test]
    fn every_library_belongs_to_a_known_system() {
        let without: Vec<_> =
            crate::systems::names().filter(|name| libraries(name).is_empty()).collect();
        assert_eq!(without, ["Peanuts Native", "Steam", "PC", "PC-88"]);
    }
}

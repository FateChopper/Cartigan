//! Finds artwork and facts for games by name in the public lists of the libretro project.
//!
//! Nothing here goes online. The caller fetches a list, and this matches the library against it on
//! the device, so no list of the player's games leaves it.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::systems::{VITA, XBOX_360};
use crate::{systems, titles};

/// Entries kept from one list. The longest real one is LaunchBox's for Windows, with less than half
/// of this.
const LIMIT: usize = 200_000;

/// What the libretro project calls a system. More than one if it keeps models or media apart.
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
        VITA => &["Sony - PlayStation Vita"],
        "Xbox" => &["Microsoft - Xbox"],
        XBOX_360 => &["Microsoft - Xbox 360"],
        "Dreamcast" => &["Sega - Dreamcast"],
        "NAOMI" => &["Sega - Naomi", "Atomiswave", "MAME"],
        "NES" => {
            &["Nintendo - Nintendo Entertainment System", "Nintendo - Family Computer Disk System"]
        }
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
        "Amiga" => &["Commodore - Amiga", "Commodore - CD32", "Commodore - CDTV"],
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
        "PC-88" => &["NEC - PC-8001 - PC-8801"],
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
        | "Atomiswave"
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
        | "Microsoft - Xbox"
        | "Microsoft - Xbox 360"
        | "Sega - Dreamcast"
        | "Sega - Naomi"
        | "Sega - Mega-CD - Sega CD"
        | "Sega - Saturn"
        | "NEC - PC Engine CD - TurboGrafx-CD"
        | "NEC - PC-FX"
        | "The 3DO Company - 3DO"
        | "Philips - CD-i"
        | "Commodore - CD32"
        | "Commodore - CDTV" => "metadat/redump",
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
        | "Atomiswave"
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
        | "Commodore - CD32"
        | "Commodore - CDTV"
        | "NEC - PC-8001 - PC-8801"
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
    /// The title in the form of [`title_key`].
    key: String,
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
        VITA => "Q188808",
        "Xbox" => "Q132020",
        XBOX_360 => "Q48263",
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

/// The numbers that RetroAchievements gave a system.
pub fn medal_numbers(system: &str) -> &'static [u32] {
    match system {
        "Genesis" => &[1],
        "N64" => &[2],
        "SNES" => &[3],
        "GB" => &[4],
        "GBA" => &[5],
        "GBC" => &[6],
        "NES" => &[7, 81],
        "PC Engine" | "SuperGrafx" => &[8],
        "Sega CD" => &[9],
        "Sega 32X" => &[10],
        "Master System" => &[11],
        "PS1" => &[12],
        "Lynx" => &[13],
        "Neo Geo Pocket" => &[14],
        "Game Gear" => &[15],
        "GameCube" => &[16],
        "Atari Jaguar" => &[17, 77],
        "NDS" => &[18, 78],
        "Wii" => &[19],
        "PS2" => &[21],
        "Odyssey 2" => &[23],
        "Pokémon Mini" => &[24],
        "Atari 2600" => &[25],
        "Arcade" => &[27],
        "Virtual Boy" => &[28],
        "MSX" => &[29],
        "SG-1000" => &[33],
        "Amstrad CPC" => &[37],
        "Saturn" => &[39],
        "Dreamcast" => &[40],
        "PSP" => &[41],
        "3DO" => &[43],
        "ColecoVision" => &[44],
        "Intellivision" => &[45],
        "Vectrex" => &[46],
        "PC-88" => &[47],
        "PC-FX" => &[49],
        "Atari 7800" => &[51],
        "WonderSwan" => &[53],
        "PC Engine CD" => &[76],
        _ => &[],
    }
}

/// The numbers that IGDB gave a system. Games for a computer are too many to go through.
pub fn igdb_numbers(system: &str) -> &'static [u32] {
    match system {
        "N64" => &[4],
        "Wii" => &[5, 56],
        "PS1" => &[7],
        "PS2" => &[8],
        "PS3" => &[9, 45],
        "Xbox" => &[11],
        XBOX_360 => &[12],
        "DOS" => &[13],
        "C64" => &[15],
        "Amiga" => &[16, 114, 158],
        "NES" => &[18, 99, 51],
        "SNES" => &[19, 58],
        "NDS" => &[20, 159],
        "GameCube" => &[21],
        "GBC" => &[22],
        "Dreamcast" => &[23],
        "GBA" => &[24],
        "Amstrad CPC" => &[25],
        "ZX Spectrum" => &[26],
        "MSX" => &[27, 53],
        "Genesis" => &[29],
        "Sega 32X" => &[30],
        "Saturn" => &[32],
        "GB" => &[33],
        "Game Gear" => &[35],
        "3DS" => &[37, 137],
        "PSP" => &[38],
        VITA => &[46],
        "Wii U" => &[41],
        "3DO" => &[50],
        "Arcade" => &[52, 79],
        "NAOMI" => &[52],
        "WonderSwan" => &[57, 123],
        "Atari 2600" => &[59],
        "Atari 7800" => &[60],
        "Lynx" => &[61],
        "Atari Jaguar" => &[62],
        "Atari ST" => &[63],
        "Master System" => &[64],
        "Atari 800" => &[65],
        "Atari 5200" => &[66],
        "Intellivision" => &[67],
        "ColecoVision" => &[68],
        "Vectrex" => &[70],
        "Sega CD" => &[78],
        "SG-1000" => &[84],
        "PC Engine" => &[86],
        "Virtual Boy" => &[87],
        "CD-i" => &[117],
        "Neo Geo Pocket" => &[119, 120],
        "Sharp X68000" => &[121],
        "PC-88" => &[125],
        "SuperGrafx" => &[128],
        "Switch" | systems::PEANUTS => &[130],
        "Odyssey 2" => &[133],
        "PC Engine CD" => &[150],
        "Pokémon Mini" => &[166],
        _ => &[],
    }
}

/// Games on one page of a list from IGDB, which is the most it gives.
pub const PAGE: usize = 500;

/// Asks Wikidata for all video games on a system, with their genres, a developer and the first year.
/// Names are under "mul" there if they are the same in every language.
pub fn question(platform: &str) -> String {
    format!(
        "SELECT ?name (GROUP_CONCAT(DISTINCT ?kind;separator=\"|\") AS ?genre) \
         (MIN(?maker) AS ?developer) (MIN(YEAR(?day)) AS ?year) WHERE {{ \
         ?game wdt:P400 wd:{platform} ; wdt:P31 wd:Q7889 . {} \
         OPTIONAL {{ ?game wdt:P136 ?g . {} }} OPTIONAL {{ ?game wdt:P178 ?d . {} }} \
         OPTIONAL {{ ?game wdt:P577 ?day }} }} GROUP BY ?game ?name",
        named("game", "name"),
        named("g", "kind"),
        named("d", "maker"),
    )
}

/// Asks for the articles about the same games, and how many can play. On its own, because one
/// question for everything takes Wikidata too long for the large systems.
pub fn article_question(platform: &str) -> String {
    format!(
        "SELECT ?name (MAX(?most) AS ?players) (SAMPLE(?page) AS ?article) WHERE {{ \
         ?game wdt:P400 wd:{platform} ; wdt:P31 wd:Q7889 . {} \
         OPTIONAL {{ ?game wdt:P1873 ?most }} OPTIONAL {{ ?page schema:about ?game ; \
         schema:isPartOf <https://en.wikipedia.org/> }} }} GROUP BY ?game ?name",
        named("game", "name"),
    )
}

fn named(of: &str, to: &str) -> String {
    format!("?{of} rdfs:label ?{to} . FILTER(LANG(?{to}) IN (\"en\",\"mul\"))")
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

/// Finds entries by a text. A long list has many thousands, so it's one block of numbers.
#[derive(Debug, Default)]
struct Index(Vec<(u64, u32)>);

impl Index {
    fn hash(text: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        hasher.finish()
    }

    fn add(&mut self, text: &str, at: usize) {
        self.0.push((Self::hash(text), u32::try_from(at).unwrap_or(u32::MAX)));
    }

    /// The entries of a text in the order of the list. Only works once everything is sorted.
    fn get(&self, text: &str) -> Option<Vec<usize>> {
        let hash = Self::hash(text);
        let from = self.0.partition_point(|(other, _)| *other < hash);
        let found = self.0[from..].iter().take_while(|(other, _)| *other == hash);
        let found: Vec<usize> = found.map(|(_, at)| *at as usize).collect();
        (!found.is_empty()).then_some(found)
    }
}

/// A list of names, each with something that belongs to it.
#[derive(Debug, Default)]
pub struct Names {
    whole: HashMap<String, usize>,
    /// By title alone. Several releases can share one.
    titles: Index,
    /// The same by [`loose_key`], for names that people wrote themselves.
    loose: Index,
    /// By the title in front of a subtitle, and by the subtitle.
    heads: Index,
    tails: Index,
    /// By [`serial_key`].
    serials: Index,
    /// The values of a folder.
    files: HashSet<String>,
    entries: Vec<Item>,
}

/// A game to look for in one or more lists, with its names in the form that the lists use.
pub struct Wanted {
    stem: String,
    tags: String,
    /// The number of the game in the name of its file, such as `SLUS20312` or `GALE`.
    serial: Option<String>,
    /// The title of the file, then the title on the screen, then guesses at what the file means.
    titles: Vec<String>,
    /// Another list has the game under its very title, so nothing has to be guessed any more.
    certain: bool,
}

impl Wanted {
    pub fn new(file: &str, title: &str) -> Self {
        let stem = stem(file);
        let screen = plain(title);
        let mut titles = vec![parts(&stem).0.to_owned(), parts(&screen).0.to_owned()];
        // Some collections count their games, and some put the number of the disc first.
        let bare = LEAD.replace(&stem, "");
        titles.push(bare.split(['(', '[']).next().unwrap_or_default().to_owned());
        if UNNAMED.contains(&stem.as_str()) {
            titles.extend(file.rsplit('/').nth(1).map(|folder| parts(&plain(folder)).0.to_owned()));
        }
        let open = stem.find(['(', '[']).unwrap_or(stem.len());
        Self {
            tags: with_regions(&stem[open..]),
            serial: serial_in(file),
            titles,
            stem,
            certain: false,
        }
    }

    /// Whether a list has the game under its very title.
    pub fn is_certain(&self) -> bool {
        self.certain
    }

    /// The regions and other marks of its file.
    pub(crate) fn tags(&self) -> &str {
        &self.tags
    }

    /// The number of the game that its file is marked with.
    pub fn serial(&self) -> Option<&str> {
        self.serial.as_deref()
    }
}

/// Files that are called the same in every game, so only their folder says which one it is.
const UNNAMED: [&str; 6] = ["eboot", "game", "disc", "main", "default", "boot"];

/// A place in a collection such as `0123 - `, or the number of a disc such as `slus_203.12.`.
static LEAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A(?:[0-9]{3,4} - |[a-z]{4}[-_ ]?[0-9]{3}[.]?[0-9]{2}(?:[ ._-]+|\z))")
        .expect("a valid pattern")
});

/// The number of a disc anywhere in a name, or the ID of a Nintendo game in brackets.
fn serial_in(file: &str) -> Option<String> {
    static DISC: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(?:\A|[^a-z])([a-z]{4})[-_ ]?([0-9]{3})[.]?([0-9]{2})(?:[^0-9]|\z)")
            .expect("a valid pattern")
    });
    static CODE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"[\[(](?:[A-Z]{3}-[A-Z]-)?([A-Z0-9]{3}[A-Z])(?:[A-Z0-9]{2})?[\])]")
            .expect("a valid pattern")
    });
    // The folder of a game can have it too.
    let names = file.rsplit('/').take(2);
    names.into_iter().find_map(|name| {
        let disc = DISC.captures(name).map(|c| format!("{}{}{}", &c[1], &c[2], &c[3]));
        let disc = disc.map(|disc| disc.to_uppercase());
        disc.or_else(|| Some(CODE.captures(name)?[1].to_owned()))
    })
}

/// What a serial number in a list has in common with one in a file name.
fn serial_key(serial: &str) -> Option<String> {
    if let Some(number) = disc_number(serial) {
        return Some(number.replace('-', ""));
    }
    let code = |part: &&str| {
        part.len() == 4 && part.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    };
    serial.split('-').rfind(code).map(str::to_owned)
}

/// Older collections shorten the regions to one letter.
fn with_regions(tags: &str) -> String {
    let mut all = tags.to_owned();
    for word in tags.split(|c: char| !c.is_alphanumeric()) {
        all.push_str(match word {
            "u" | "us" | "ntsc" => " usa",
            "e" | "eu" | "eur" | "pal" | "uk" => " europe",
            "j" | "jp" | "jpn" => " japan",
            "ue" => " usa europe",
            "ju" => " japan usa",
            "w" | "jue" => " world",
            "k" | "kr" => " korea",
            "g" => " germany",
            "f" => " france",
            "s" => " spain",
            "i" => " italy",
            _ => "",
        });
    }
    all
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

/// A key for names that people wrote themselves. Spaces don't count, Roman numbers are the same as
/// others, and a few words can be written in two ways.
fn loose_key(title: &str) -> String {
    let key = title_key(title);
    let mut words: Vec<&str> = key.split(' ').collect();
    if words.len() > 1 && words.last() == Some(&"version") {
        words.pop();
    }
    let mut out = String::new();
    for word in words {
        let word = match word {
            "ii" => "2",
            "iii" => "3",
            "iv" => "4",
            "v" => "5",
            "vi" => "6",
            "vii" => "7",
            "viii" => "8",
            "ix" => "9",
            "xi" => "11",
            "xii" => "12",
            "xiii" => "13",
            "brothers" => "bros",
            "versus" => "vs",
            word => word,
        };
        // Two numbers next to each other stay two.
        let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        if digit(out.chars().next_back()) && digit(word.chars().next()) {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// A title and its subtitle, in the way that the lists write them.
fn subtitle(title: &str) -> Option<(&str, &str)> {
    title.split_once(" - ")
}

/// Another part of a series, not a longer name of the same game.
fn is_sequel(subtitle: &str) -> bool {
    subtitle.trim_start().starts_with(|c: char| c.is_ascii_digit())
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

/// A description for the screen: one paragraph that ends with a whole sentence if it's too long.
pub fn prose(text: &str, most: usize) -> Option<String> {
    let mut plain = text.to_owned();
    for (code, sign) in
        [("&quot;", "\""), ("&#39;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")]
    {
        plain = plain.replace(code, sign);
    }
    let words: Vec<&str> = plain.split_whitespace().collect();
    let mut text = printable(&words.join(" "), usize::MAX);
    if let Some((cut, _)) = text.char_indices().nth(most) {
        text.truncate(cut);
        let end = text.rfind(". ").filter(|end| *end > cut / 3);
        text.truncate(end.map_or_else(|| text.rfind(' ').unwrap_or(cut), |end| end + 1));
    }
    (!text.is_empty()).then_some(text)
}

/// What a site knows about a game besides its cover.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Details {
    pub about: Option<String>,
    /// In words, such as `1 player`.
    pub players: Option<String>,
    /// From 0 to 100.
    pub rating: Option<u8>,
    /// Days since 1970 when it came out.
    pub day: Option<i64>,
    /// The names of pictures from the game, and of a wide one for behind it.
    pub shots: Vec<String>,
    pub backdrop: Option<String>,
}

/// Longest description that a search keeps.
pub const ABOUT: usize = 900;
/// Pictures from the game that a search keeps.
pub const SHOTS: usize = 4;

/// In words, how many can play.
pub fn players(alone: bool, together: bool) -> Option<String> {
    let text = match (alone, together) {
        (true, true) => "1 or more players",
        (true, false) => "1 player",
        (false, true) => "2 or more players",
        (false, false) => return None,
    };
    Some(text.into())
}

fn picture_id(value: &serde_json::Value) -> Option<String> {
    let id = value["image_id"].as_str()?;
    let fits = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    fits.then(|| id.to_owned())
}

/// What an entry from IGDB says.
fn details_of(game: &serde_json::Value) -> Details {
    let list = |name: &str| game[name].as_array().map_or(&[][..], Vec::as_slice);
    let mode = |word: &str| {
        list("game_modes").iter().filter_map(|mode| mode["name"].as_str()).any(|m| m == word)
    };
    let together = ["Multiplayer", "Co-operative", "Split screen", "Battle Royale"];
    // A few votes say little.
    let voted = game["total_rating_count"].as_u64().is_some_and(|count| count >= 5);
    let rating =
        game["total_rating"].as_f64().filter(|share| voted && (1.0..=100.0).contains(share));
    Details {
        about: game["summary"].as_str().and_then(|text| prose(text, ABOUT)),
        players: players(mode("Single player"), together.into_iter().any(mode)),
        rating: rating.map(|share| share.round() as u8),
        day: game["first_release_date"].as_i64().map(|seconds| seconds.div_euclid(86_400)),
        shots: list("screenshots").iter().filter_map(picture_id).take(SHOTS).collect(),
        backdrop: list("artworks").iter().find_map(picture_id),
    }
}

/// A fact that can be shown, or nothing if it doesn't look like one.
pub fn clean(field: usize, fact: &str) -> Option<String> {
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
            "id" => entry.set = Some(value(rest)),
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
    /// Everything is in, so it can be looked up from now on.
    pub(crate) fn sorted(mut self) -> Self {
        let Self { titles, loose, heads, tails, serials, .. } = &mut self;
        for index in [titles, loose, heads, tails, serials] {
            index.0.sort_unstable();
        }
        self
    }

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
            if let Some(key) = serial_key(&serial) {
                self.serials.add(&key, at);
            }
            let written = entry.set.map_or(String::new(), |_| printable(parts(full).0, 120));
            let tags = tags.to_owned();
            self.entries.push(Item {
                tags,
                value: value(full),
                serial,
                key: key.clone(),
                title: written,
            });
            self.titles.add(&key, at);
            self.loose.add(&loose_key(title), at);
            if let Some((head, tail)) = subtitle(title) {
                if !is_sequel(tail) {
                    self.heads.add(&loose_key(head), at);
                }
                self.tails.add(&loose_key(tail), at);
            }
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
        names.sorted()
    }

    /// The pictures that are really there, from GitHub's list of a folder. The value is the file,
    /// escaped for a link.
    pub fn folder(list: &str) -> Self {
        #[derive(Deserialize)]
        struct Folder {
            tree: Vec<File>,
        }
        #[derive(Deserialize)]
        struct File {
            path: String,
        }
        let mut names = Self::default();
        let files =
            serde_json::from_str::<Folder>(list).map_or_else(|_| Vec::new(), |all| all.tree);
        for File { path } in &files {
            if let Some(name) = path.strip_suffix(".png") {
                names.files.insert(escaped(path));
                names.add(&Entry { name: Some(name), ..Entry::default() }, |_| escaped(path));
            }
        }
        names.sorted()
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
        all.map(Self::sorted)
    }

    /// The games in a GameTDB list, where every line is `ID = title`. The value is the ID.
    pub fn titles(list: &str) -> Self {
        let mut names = Self::default();
        for line in list.lines() {
            let Some((id, name)) = line.split_once(" = ") else { continue };
            let code = matches!(id.len(), 4..=6 | 9)
                && id != "TITLES"
                && id.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
            if code {
                // One list has both Wii and GameCube, and some games are on both.
                let cube = id.len() == 6 && id.starts_with('G');
                let name = if cube { format!("{name} (GameCube)") } else { name.to_owned() };
                names.add(&Entry { name: Some(&name), ..Entry::default() }, |_| id.to_owned());
            }
        }
        names.sorted()
    }

    /// A title from a website, which has a colon where the lists have a dash.
    pub(crate) fn call(&mut self, title: &str, value: &str) {
        let name = title.replace(": ", " - ");
        self.add(&Entry { name: Some(&name), ..Entry::default() }, |_| value.to_owned());
    }

    /// The games of a system at RetroAchievements. The value is the number of the game.
    pub fn medals(list: &serde_json::Value) -> Self {
        let mut names = Self::default();
        for game in list.as_array().into_iter().flatten() {
            let (Some(title), Some(number)) = (game["Title"].as_str(), game["ID"].as_u64()) else {
                continue;
            };
            // Another set of achievements for a game that has its own place in the list.
            if title.contains("[Subset") {
                continue;
            }
            // What isn't a release is marked like `~Hack~ Title`.
            let mut tags = String::new();
            let mut rest = title.trim();
            while let Some((tag, after)) = rest.strip_prefix('~').and_then(|t| t.split_once('~')) {
                tags.push_str(&format!(" ({tag})"));
                rest = after.trim();
            }
            // A game with several names has all of them.
            for title in rest.split(" | ") {
                names.call(&format!("{title}{tags}"), &number.to_string());
            }
        }
        names.sorted()
    }

    /// A page of games from IGDB, and whether it was full. The value is the name of the picture.
    pub fn covers(list: &serde_json::Value) -> (Self, bool) {
        let full = list.as_array().is_some_and(|games| games.len() >= PAGE);
        (Self::listed(list, |game| picture_id(&game["cover"])), full)
    }

    /// The same page with what else it says about the games. The value is [`Details`] as JSON.
    pub fn details(list: &serde_json::Value) -> Self {
        Self::listed(list, |game| {
            let details = details_of(game);
            (details != Details::default()).then(|| serde_json::to_string(&details).ok())?
        })
    }

    fn listed(
        list: &serde_json::Value,
        value: impl Fn(&serde_json::Value) -> Option<String>,
    ) -> Self {
        let mut names = Self::default();
        let games = list.as_array().map_or(&[][..], Vec::as_slice);
        for game in games {
            if let (Some(title), Some(id)) = (game["name"].as_str(), value(game)) {
                names.call(title, &id);
            }
        }
        // Other names come last, so the game that is really called so wins.
        for game in games {
            let others = game["alternative_names"].as_array().map_or(&[][..], Vec::as_slice).iter();
            if others.len() > 0
                && let Some(id) = value(game)
            {
                others
                    .filter_map(|other| other["name"].as_str())
                    .for_each(|title| names.call(title, &id));
            }
        }
        names.sorted()
    }

    /// The facts in an answer to [`question`], in the order of [`FIELDS`]. Then the names of the
    /// articles, and how many can play, from [`article_question`].
    pub fn answers(answer: &serde_json::Value) -> ([Self; 3], [Self; 2]) {
        let mut all: [Self; 3] = Default::default();
        let [mut articles, mut crowds] = <[Self; 2]>::default();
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
            let article = text("article").strip_prefix("https://en.wikipedia.org/wiki/");
            let fits = |name: &&str| {
                !name.is_empty()
                    && name.bytes().all(|b| b.is_ascii_graphic() && b != b'?' && b != b'#')
            };
            if let Some(name) = article.filter(fits) {
                articles.add(&entry, |_| name.replace('/', "%2F"));
            }
            match text("players").parse::<u32>() {
                Ok(1) => crowds.add(&entry, |_| "1 player".into()),
                Ok(most @ 2..=99) => crowds.add(&entry, |_| format!("1 to {most} players")),
                _ => {}
            }
        }
        (all.map(Self::sorted), [articles, crowds].map(Self::sorted))
    }

    /// The value of the first entry.
    pub fn first(&self) -> Option<&str> {
        self.entries.first().map(|item| item.value.as_str())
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

    /// Whether one of the pictures has this file.
    pub fn has_value(&self, file: &str) -> bool {
        self.files.contains(file)
    }

    /// The value and the serial number of every entry with the title of a game, best first.
    pub fn all(&self, game: &Wanted) -> Vec<(&str, &str)> {
        let whole = self.whole.get(&game.stem).copied();
        let marked = game.serial.as_ref().and_then(|serial| self.serials.get(serial));
        let first = |at: &usize| marked.as_ref().is_some_and(|all| all.contains(at));
        let mut places = self.titled(game);
        if let Some(marked) =
            marked.as_ref().filter(|all| !places.iter().any(|at| all.contains(at)))
        {
            // The number is certain, so a name that says something else is wrong.
            let title = |at: &usize| self.entries[*at].key.as_str();
            places = marked.iter().filter_map(|at| self.titles.get(title(at))).flatten().collect();
            places.sort_unstable();
            places.dedup();
        }
        places.extend(whole.filter(|at| !places.contains(at)));
        places.sort_by_key(|at| {
            let rank = rank(&self.entries[*at].tags, &game.tags);
            (!first(at), Some(*at) != whole, rank, *at)
        });
        let items = places.into_iter().map(|at| &self.entries[at]);
        items.map(|item| (item.value.as_str(), item.serial.as_str())).collect()
    }

    /// The entries with the title of a game: the very same one, one that only is written in another
    /// way, or one that has or lacks a part, if no other game could be meant.
    fn titled(&self, game: &Wanted) -> Vec<usize> {
        let strict = |title: &String| self.titles.get(&title_key(title));
        let loose = |title: &String| self.loose.get(&loose_key(title));
        let found = game.titles.iter().find_map(strict);
        if let Some(places) = found.or_else(|| game.titles.iter().find_map(loose)) {
            return places;
        }
        if game.certain {
            return Vec::new();
        }
        let part = |title: &String| {
            let whole = loose_key(title);
            let head = self.heads.get(&whole).filter(|all| self.is_one_game(all));
            head.or_else(|| {
                let (series, tail) = subtitle(title).unwrap_or(("", title));
                // A short one such as "Gold" can belong to anything.
                let tail = Some(loose_key(tail)).filter(|tail| tail.chars().count() >= TELLING)?;
                let all = self.tails.get(&tail).filter(|all| self.is_one_game(all))?;
                let own = title_key(series);
                let theirs = &self.entries[all[0]].key;
                own.split(' ')
                    .all(|word| word.is_empty() || theirs.split(' ').any(|other| other == word))
                    .then_some(all)
            })
        };
        game.titles.iter().find_map(part).unwrap_or_default()
    }

    /// Tells a game what this list says about it, before it's looked up in another one: the title
    /// that the list has for it, and that nothing has to be guessed then.
    pub fn settle(&self, game: &mut Wanted) {
        let title = |title: &String| {
            let places = self.titles.get(&title_key(title));
            places.or_else(|| self.loose.get(&loose_key(title)))
        };
        let marked = game.serial.as_ref().and_then(|serial| self.serials.get(serial));
        let whole = self.whole.get(&game.stem).map(|at| vec![*at]);
        let found = marked.or(whole).or_else(|| game.titles.iter().find_map(title));
        if let Some(places) = found {
            game.certain = true;
            game.titles.insert(0, self.entries[places[0]].key.clone());
        }
    }

    fn is_one_game(&self, places: &[usize]) -> bool {
        places.iter().all(|at| self.entries[*at].key == self.entries[places[0]].key)
    }
}

/// Letters from which a subtitle alone says which game it is.
const TELLING: usize = 10;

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
    fn lists_of_websites_match_too() {
        let list = serde_json::json!([
            {"Title": "Legend of Copper, The: Night Ferry | Copper Densetsu", "ID": 7},
            {"Title": "Tide Pool [Subset - Bonus]", "ID": 8},
            {"Title": "~Hack~ Harbor Lights", "ID": 9},
            {"Title": "Harbor Lights", "ID": 10},
            {"Title": 5, "ID": "x"},
        ]);
        let names = Names::medals(&list);
        let find = |title: &str| names.find(&Wanted::new(&format!("{title}.zip"), title));
        assert_eq!(find("The Legend of Copper - Night Ferry"), Some("7"));
        assert_eq!(find("Copper Densetsu"), Some("7"));
        assert_eq!(find("Harbor Lights"), Some("10"));
        assert_eq!(find("Tide Pool"), None);

        let list = serde_json::json!([
            {"name": "Tidewater", "cover": {"image_id": "co1"},
             "alternative_names": [{"name": "Night Ferry"}, {"name": "Umi"}]},
            {"name": "Night Ferry", "cover": {"image_id": "co2"}},
            {"name": "Low Water", "cover": {"image_id": "../x"}},
            {"name": "High Water"},
        ]);
        let (names, full) = Names::covers(&list);
        let find = |title: &str| names.find(&Wanted::new(&format!("{title}.zip"), title));
        assert_eq!((find("Night Ferry"), find("Umi")), (Some("co2"), Some("co1")));
        assert_eq!((find("Low Water"), find("High Water"), full), (None, None, false));
    }

    #[test]
    fn websites_only_have_systems_that_exist() {
        let count = |numbers: fn(&str) -> &'static [u32]| {
            systems::names().filter(|system| !numbers(system).is_empty()).count()
        };
        // A typing error in a name would lower these.
        assert_eq!((count(medal_numbers), count(igdb_numbers)), (41, 58));
    }

    fn folder(names: &[&str]) -> Names {
        let files: Vec<_> =
            names.iter().map(|name| serde_json::json!({"path": format!("{name}.png")})).collect();
        Names::folder(&serde_json::json!({"tree": files, "truncated": false}).to_string())
    }

    #[test]
    fn names_that_people_wrote_themselves_match() {
        let names = folder(&[
            "Harbor Lights II - Night Ferry (USA)",
            "Harbor Lights II - Night Ferry (Japan)",
            "Mega Kiln (Europe)",
            "Pocket Kiln - Amber Version (USA)",
            "Legend of Copper, The - The Sunken Orchard (USA)",
            "Tide 1 2 (USA)",
        ]);
        let find = |file: &str| {
            let found = names.find(&Wanted::new(file, ""));
            found.map(|file| file.replace("%20", " ").replace("%28", "(").replace("%29", ")"))
        };
        let ferry = Some("Harbor Lights II - Night Ferry (USA).png".to_owned());
        assert_eq!(find("Harbor Lights 2 Night Ferry.zip"), ferry);
        assert_eq!(find("harbor_lights_2_-_night_ferry_(U)_[!].zip"), ferry);
        assert_eq!(find("0123 - Harbor Lights II - Night Ferry (U)(Group).zip"), ferry);
        assert_eq!(find("Harbor Lights 2(USA).zip"), ferry, "only one game goes on like this");
        assert!(find("Harbor Lights 2 - Night Ferry (J).zip").unwrap().contains("(Japan)"));
        assert!(find("MegaKiln.zip").is_some());
        assert!(find("Pocket Kiln Amber.zip").is_some());
        assert!(find("Copper - The Sunken Orchard.zip").is_some());
        // Other games.
        assert_eq!(find("Harbor Lights.zip"), None);
        assert_eq!(find("Harbor Lights 3 - Night Ferry.zip"), None);
        assert_eq!(find("Silver - The Sunken Orchard.zip"), None);
        assert_eq!(find("Tide 12.zip"), None);
        assert!(Names::folder("no list").is_empty());
    }

    #[test]
    fn a_part_of_a_title_is_only_a_guess() {
        let names = folder(&["Orbital - Second Dawn (USA)"]);
        let mut game = Wanted::new("Orbital (USA).zip", "");
        assert!(names.find(&game).is_some());
        // The list has a game with just that name, so the picture belongs to another one.
        Names::pictures(&list(&["Orbital (USA)", "Orbital - Second Dawn (USA)"])).settle(&mut game);
        assert!(names.find(&game).is_none());
        let two = folder(&["Orbital - Second Dawn (USA)", "Orbital - Dusk (USA)"]);
        assert!(two.find(&Wanted::new("Orbital (USA).zip", "")).is_none());
    }

    #[test]
    fn a_number_in_the_file_name_is_certain() {
        let games = [
            ("Orbital (USA)", "SLUS-20312GH"),
            ("Orbital (Japan)", "SLPS-20001"),
            ("Kiln (USA)", "DL-DOL-GKLE-USA"),
        ];
        let list: String = games
            .iter()
            .map(|(name, serial)| format!("game (\nname \"{name}\"\nserial \"{serial}\"\n)\n"))
            .collect();
        let names = Names::pictures(&list);
        let first = |file: &str| names.find(&Wanted::new(file, "")).map(str::to_owned);
        let usa = Some("Orbital%20%28USA%29.png".to_owned());
        assert_eq!(first("SLUS_203.12.iso"), usa);
        assert_eq!(first("SLUS_203.12.Something.iso"), usa);
        assert_eq!(first("Orbital [SLPS-20001].chd"), Some("Orbital%20%28Japan%29.png".into()));
        assert_eq!(first("ps2/Orbital [SLUS-20312]/game.iso"), usa);
        assert_eq!(first("Oven [GKLE01].rvz"), Some("Kiln%20%28USA%29.png".into()));
        assert_eq!(first("Oven (LONG).rvz"), None);
        // Files without a name of their own go by their folder.
        assert_eq!(first("psp/Orbital/EBOOT.PBP"), usa);
        assert_eq!(first("psp/Oven/EBOOT.PBP"), None);
        assert_eq!(Wanted::new("Orbital [BLUS30443].iso", "").serial(), Some("BLUS30443"));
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
             "year": {"value": "-1"}, "players": {"value": "4"},
             "article": {"value": "https://en.wikipedia.org/wiki/Night/Ferry"}},
        ]}});
        let (facts, [articles, crowds]) = Names::answers(&answer);
        let ferry = Wanted::new("Night Ferry.chd", "");
        assert_eq!(articles.find(&ferry), Some("Night%2FFerry"));
        assert_eq!(crowds.find(&ferry), Some("1 to 4 players"));
        let found =
            facts.each_ref().map(|names| names.find(&Wanted::new("Orbital Drift (USA).chd", "")));
        assert_eq!(found, [Some("Role-playing"), Some("Tidewater"), Some("1998")]);
        assert!(facts.iter().all(|names| names.find(&Wanted::new("Night Ferry", "")).is_none()));
        // Whatever it is, it's no list of games.
        assert!(Names::answers(&serde_json::Value::Null).0[0].is_empty());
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
        assert_eq!(without, ["Peanuts Native", "Steam", "PC"]);
    }
}

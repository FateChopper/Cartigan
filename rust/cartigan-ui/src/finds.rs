//! Finds covers and facts for games online. The public collections come first and need no account:
//! libretro for most systems, two more for PlayStation discs and for Switch and Wii U, and Wikidata
//! for facts. Then come the places in [`crate::sources`], and SteamGridDB once the player entered
//! a key of their own. The first search starts by itself, right after the very first scan. Later
//! ones only start when the player asks.

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};

use cartigan_core::book::Page;
use cartigan_core::game::Game;
use cartigan_core::scrape::{self, Facts, Names, Wanted, escaped, libraries};
use cartigan_core::systems;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::app::{App, Effect, Naming, Panel, View, display_name};
use crate::art::{self, Image, Source};
use crate::audio::Sound;
use crate::book::Shelf;
use crate::details::{BOOK, Kind, More};
use crate::draw::{self, side_room};
use crate::geometry::Rect;
use crate::guide::{self, BLUE, GREEN, ORANGE, PINK, PURPLE};
use crate::paint::{ART_CELL, Align, Painter};
use crate::prefs::NO_LIMIT;
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::sources::{self, Site, TURNS, Turn};
use crate::stage;
use crate::steam;
use crate::theme::{Color, Theme};
use crate::trophies::{Account, Secret};
use crate::tween::{Tween, ease_out};

const THUMBS: &str = "https://raw.githubusercontent.com/libretro-thumbnails/";
const LISTS: &str = "https://raw.githubusercontent.com/libretro/libretro-database/master/";
/// What is really in a folder of that collection, so nothing is asked for that isn't there.
const FOLDERS: &str = "https://api.github.com/repos/libretro-thumbnails/";
/// Another public collection, which goes by the number on the disc.
const DISCS: &str = "https://raw.githubusercontent.com/xlenore/";
/// Covers of Nintendo's games by their ID, and the list of the IDs of Switch games.
const CASES: &str = "https://art.gametdb.com/";
/// The systems with large scans there, and their folders. The other collection has their covers
/// with 512 pixels at most.
const SHARP: [(&str, &str); 5] =
    [("Switch", "switch"), ("3DS", "3ds"), ("NDS", "ds"), ("Wii U", "wiiu"), ("PS3", "ps3")];
const IDS: [(&str, &str); 2] = [
    ("Switch", "https://www.gametdb.com/switchtdb.txt?LANG=EN"),
    ("PS3", "https://www.gametdb.com/ps3tdb.txt?LANG=EN"),
];
const WIKI: &str = "https://query.wikidata.org/sparql?format=json&query=";
const GRIDS: &str = "https://www.steamgriddb.com/api/v2/";
/// Upright covers without motion, and nothing for adults.
const UPRIGHT: &str = "?dimensions=600x900,342x482,660x930&types=static&nsfw=false&humor=false";
/// Logos and wide art.
const STATIC: &str = "?types=static&nsfw=false&humor=false";
/// Questions on their way at the same time.
const LANES: usize = 16;
/// What Android answers when a file would need more than its share of the storage.
const NO_ROOM: u16 = 409;
/// Seconds that a server gets when it is asked too often, and how often in a row.
const REST: f64 = 61.0;
const RESTS: u8 = 3;
/// Failures in a row after which nothing more is asked.
const PATIENCE: u32 = 3;
/// Seconds between two times that a running search is saved.
const SAVES: f64 = 5.0;
/// Covers after which the results are written down, in case the battery gives up.
const KEEP_EVERY: usize = 20;
/// Covers next to each other on the upper screen.
const ROW: usize = 5;
/// Pictures to choose from for one game.
pub const CHOICES: usize = 8;
/// Not every game in a list has a picture, so this many releases are tried.
const TRIES: usize = 4;
/// Pictures of IGDB on that page, so there is room for others.
const SOME: usize = 2;

/// What was found for a game. It stays apart from the library, so a scan never loses it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Find {
    /// The picture's file in Cartigan's own folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    /// The player picked it, so it also replaces a cover from their own folders.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub chosen: bool,
    /// The large scans were looked through for it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sharp: bool,
    /// The cover is a picture of the game's screen, because nobody had its box.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub screen: bool,
    /// The title of an arcade game, which its file doesn't have.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub developer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<String>,
    /// Everything that isn't about the cover.
    #[serde(skip_serializing_if = "More::is_empty")]
    pub more: More,
}

impl Find {
    /// Its files in Cartigan's own folder.
    fn files(&self) -> impl Iterator<Item = &String> {
        self.cover.iter().chain(self.more.files())
    }
}

pub type Finds = BTreeMap<String, Find>;

/// How to read an answer. That happens before the shared state is locked, because a list can be
/// long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    Pictures,
    Facts,
    /// A GameTDB list of IDs and titles.
    Ids,
    /// Facts from Wikidata.
    Wiki,
    Json,
    /// A picture that the platform wrote to a file.
    File,
    /// GitHub's list of a folder with pictures.
    Folder,
    /// The games of a system at RetroAchievements.
    Medals,
    /// A page of games from IGDB.
    Covers,
    /// The book of LaunchBox, which [`App::book`] reads while it comes in.
    Book,
}

#[derive(Debug)]
pub enum Answer {
    Names(Box<Names>),
    /// A part of a list with covers and details, and whether it was full, so there may be another
    /// one.
    Page(Box<[Names; 2]>, bool),
    /// Genre, maker and year.
    Facts(Box<[Names; 3]>),
    /// The same, with articles and numbers of players.
    Wiki(Box<([Names; 3], [Names; 2])>),
    Json(Value),
    /// What the book says about each game that it has.
    Book(Vec<(String, Page)>),
    Saved,
    /// The HTTP status, or 0 without a connection.
    Failed(u16),
}

impl Reading {
    /// Its number for the platform, and back.
    pub fn number(self) -> usize {
        match self {
            Self::Pictures => 0,
            Self::Json => 1,
            Self::File => 2,
            Self::Facts => 3,
            Self::Ids => 4,
            Self::Wiki => 5,
            Self::Folder => 6,
            Self::Medals => 7,
            Self::Covers => 8,
            Self::Book => 9,
        }
    }

    pub fn numbered(number: usize) -> Self {
        match number {
            0 => Self::Pictures,
            1 => Self::Json,
            2 => Self::File,
            3 => Self::Facts,
            4 => Self::Ids,
            6 => Self::Folder,
            7 => Self::Medals,
            8 => Self::Covers,
            9 => Self::Book,
            _ => Self::Wiki,
        }
    }

    pub fn read(self, status: u16, body: &str) -> Answer {
        if status != 200 {
            return Answer::Failed(status);
        }
        let json = || serde_json::from_str(body).unwrap_or(Value::Null);
        match self {
            Self::Pictures => Answer::Names(Box::new(Names::pictures(body))),
            Self::Facts => Answer::Facts(Box::new(Names::facts(body))),
            Self::Ids => Answer::Names(Box::new(Names::titles(body))),
            Self::Folder => Answer::Names(Box::new(Names::folder(body))),
            Self::Medals => Answer::Names(Box::new(Names::medals(&json()))),
            Self::Covers => {
                let page = json();
                let (names, full) = Names::covers(&page);
                Answer::Page(Box::new([names, Names::details(&page)]), full)
            }
            Self::Wiki => Answer::Wiki(Box::new(Names::answers(&json()))),
            Self::Json => Answer::Json(json()),
            Self::File => Answer::Saved,
            // Its pieces went to the book itself.
            Self::Book => Answer::Failed(500),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Task {
    /// The pictures of a library that are there. Its shelf comes next.
    Stock {
        system: String,
        library: usize,
    },
    /// The games of a system, by its place in the list of libraries.
    Shelf {
        system: String,
        library: usize,
    },
    Facts {
        system: String,
        library: usize,
        /// `None` for a list with all of them.
        field: Option<usize>,
    },
    /// What Wikidata knows about the games of a system: facts, or where their articles are.
    Wiki {
        system: String,
        articles: bool,
    },
    /// Look up a game at SteamGridDB, then its covers.
    Search {
        game: String,
    },
    Grids {
        game: String,
        /// Such as `game/12`, or `steam/620` for a number that Steam gave.
        id: String,
    },
    /// A page of a system's list at one of the other sites.
    List {
        site: Site,
        system: String,
        page: usize,
    },
    /// The box of a game at RetroAchievements, by its number there.
    Medal {
        game: String,
        number: String,
    },
    /// A pass for IGDB, which its questions wait for.
    Pass,
    /// Look for a game of another system in Steam's store by its name, then for its cover.
    Named {
        game: String,
    },
    Boxed {
        game: String,
        number: u32,
    },
    /// What Steam's store knows about some of its games, with their numbers there.
    Store {
        games: Vec<(String, u32)>,
    },
    /// The first of these pictures that is there.
    Cover {
        game: String,
        urls: VecDeque<String>,
    },
    // What isn't about covers, see [`crate::details`].
    /// The games of a system in a library, for pictures of the screen and logos.
    Album {
        system: String,
        library: usize,
    },
    /// The article about a game.
    Article {
        game: String,
        name: String,
    },
    /// A game of another system in Steam's store: by its name, then what the store says.
    Sought {
        game: String,
    },
    Known {
        game: String,
        number: u32,
    },
    /// Everything about all games at LaunchBox.
    Book,
    /// What ArcadeDB says about an arcade game.
    Cabinet {
        game: String,
    },
    /// Look up a game at SteamGridDB for its logo and wide art, then these.
    Dress {
        game: String,
    },
    Dresses {
        game: String,
        kind: Kind,
        id: String,
    },
    /// The first of these that is there.
    Media {
        game: String,
        kind: Kind,
        urls: VecDeque<String>,
    },
    // For the page of a single game. The pictures that are there come first, then the list.
    Stocks {
        library: usize,
    },
    Shelves {
        library: usize,
    },
    Lookup,
    /// The same at IGDB, and in Steam's store.
    Cases,
    Shop,
    Offers {
        id: String,
    },
    /// Pictures of one game from Steam's store.
    StoreItem {
        number: u32,
    },
    Sample {
        from: &'static str,
        url: String,
        small: String,
    },
    Take {
        url: String,
    },
}

/// How many questions a server gets at once. Some count what they are asked, some are slow, and all
/// of them are free, so none gets as many as it could take.
fn width(host: &str) -> usize {
    match host {
        // Its pictures are small, and most of a search is about them.
        "raw.githubusercontent.com" => 8,
        "images.launchbox-app.com" => 6,
        "shared.akamai.steamstatic.com" | "images.igdb.com" => 4,
        // It answers four times a second, and `Web.java` keeps the time.
        "api.igdb.com" => 3,
        // Its limit for one address is five.
        "query.wikidata.org" => 2,
        "en.wikipedia.org" | "art.gametdb.com" | "www.steamgriddb.com" => 3,
        "store.steampowered.com" | "id.twitch.tv" | "gamesdb.launchbox-app.com" => 1,
        // It asks for a single connection.
        sources::CABINETS => 1,
        _ if host.ends_with(".steamgriddb.com") => 4,
        _ => 2,
    }
}

fn host_of(url: &str) -> &str {
    url.strip_prefix("https://").and_then(|rest| rest.split('/').next()).unwrap_or_default()
}

impl Task {
    /// The server that a question goes to.
    fn host(&self) -> &str {
        match self {
            Self::Stock { .. } | Self::Stocks { .. } => "api.github.com",
            Self::Shelf { system, .. } | Self::Album { system, .. } => IDS
                .iter()
                .find(|(own, _)| own == system)
                .map_or(host_of(LISTS), |ids| host_of(ids.1)),
            Self::Shelves { .. } | Self::Facts { .. } => host_of(LISTS),
            Self::Wiki { .. } => host_of(WIKI),
            Self::Book => "gamesdb.launchbox-app.com",
            Self::Cabinet { .. } => sources::CABINETS,
            Self::Article { .. } => "en.wikipedia.org",
            Self::List { site: Site::Igdb, .. } | Self::Cases => host_of(sources::IGDB),
            Self::List { site: Site::Medals, .. } | Self::Medal { .. } => host_of(sources::MEDALS),
            Self::List { site: Site::Small, .. } => "www.gametdb.com",
            Self::Pass => host_of(sources::PASS),
            Self::Named { .. } | Self::Shop | Self::Sought { .. } => "store.steampowered.com",
            Self::Boxed { .. }
            | Self::Store { .. }
            | Self::Known { .. }
            | Self::StoreItem { .. } => "api.steampowered.com",
            Self::Search { .. }
            | Self::Grids { .. }
            | Self::Dress { .. }
            | Self::Dresses { .. }
            | Self::Lookup
            | Self::Offers { .. } => host_of(GRIDS),
            Self::Cover { urls, .. } | Self::Media { urls, .. } => {
                urls.front().map_or("", |url| host_of(url))
            }
            Self::Sample { small: url, .. } | Self::Take { url } => host_of(url),
        }
    }

    /// The search is also of use without these, so a server that is out of reach doesn't end it.
    fn is_extra(&self) -> bool {
        matches!(self, Self::Media { .. } | Self::Cabinet { .. })
    }

    /// Whether it can wait until a busy server had a rest. The player waits for the others, the
    /// next site can have a cover too, and the lists of GitHub's own service, which counts by the
    /// hour, can be done without.
    fn is_patient(&self) -> bool {
        self.site().is_none()
            && !matches!(
                self,
                Self::Stock { .. }
                    | Self::Stocks { .. }
                    | Self::Shelves { .. }
                    | Self::Lookup
                    | Self::Shop
                    | Self::Offers { .. }
                    | Self::StoreItem { .. }
                    | Self::Sample { .. }
                    | Self::Take { .. }
            )
    }

    /// The site that a question goes to.
    fn site(&self) -> Option<Site> {
        match self {
            Self::List { site, .. } => Some(*site),
            Self::Medal { .. } => Some(Site::Medals),
            Self::Pass | Self::Cases => Some(Site::Igdb),
            _ => None,
        }
    }
}

/// A picture to choose from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Offer {
    pub from: &'static str,
    url: String,
    /// The number in the name of its sample.
    pub number: u32,
}

/// The page where the player picks the cover of one game.
#[derive(Debug, Clone, Default)]
pub(crate) struct Picker {
    pub game: String,
    pub offers: Vec<Offer>,
    /// Samples that were asked for.
    asked: usize,
    /// The offer that is on its way in full size.
    pub taking: Option<usize>,
}

#[derive(Debug)]
pub struct Scraper {
    pub(crate) running: bool,
    pub(crate) tasks: VecDeque<Task>,
    flying: BTreeMap<u32, Task>,
    next: u32,
    /// The file of every question for a picture, until its answer comes.
    files: BTreeMap<u32, String>,
    /// SteamGridDB didn't accept the key.
    refused: bool,
    /// Games that still have no cover and no way to one.
    wanted: BTreeSet<String>,
    /// The answers to [`Task::Stock`], until the shelf that they belong to is through.
    stock: BTreeMap<&'static str, Names>,
    /// Pictures of the screen, for games whose box nobody has.
    screens: BTreeMap<String, VecDeque<String>>,
    /// Games that the free collections don't have, and which of [`TURNS`] is next for them.
    turns: BTreeMap<String, usize>,
    /// The lists of the other sites, by system, and the games that wait for them.
    books: BTreeMap<(Site, String), Vec<Names>>,
    pub(crate) waiting: BTreeMap<(Site, String), Vec<String>>,
    /// Games that this search wants to know more about, and what is on its way for them.
    pub(crate) more: BTreeSet<String>,
    pub(crate) planned: BTreeMap<(String, Kind), usize>,
    /// Lists of the libretro project that were looked through for that.
    pub(crate) albums: BTreeSet<(String, usize)>,
    /// What IGDB says about the games of a system.
    pub(crate) tomes: BTreeMap<String, Vec<Names>>,
    /// The book of LaunchBox, and what it said.
    pub(crate) book: Shelf,
    /// Pictures and videos that came in.
    pub(crate) media: usize,
    /// Videos are wanted, and there is room for them.
    pub(crate) films: bool,
    /// SteamGridDB was asked for logos.
    pub(crate) dressed: bool,
    /// Sites that don't answer or don't accept the key.
    pub(crate) closed: BTreeSet<Site>,
    /// Steam's store doesn't want to look for names any more.
    store_shut: bool,
    /// Games whose details may be there, but some answer about them got lost.
    pub(crate) lost: BTreeSet<String>,
    /// The space for pictures, and for videos, is used up.
    pub(crate) full: [bool; 2],
    /// When a server may be asked again, and how often in a row it wanted a rest.
    rests: BTreeMap<String, (f64, u8)>,
    /// GitHub can't be reached for the lists of boxes.
    boxes_shut: bool,
    /// When the finds were saved last.
    saved: f64,
    /// The new ID for IGDB, while its secret is typed.
    igdb_id: Option<String>,
    /// What IGDB wants to see with every question, and whether an old one was replaced already.
    pass: Option<Secret>,
    renewed: bool,
    /// Questions that are still on their way with the old one.
    stale: usize,
    /// How often in a row a server for extras didn't answer. After [`PATIENCE`] times this search
    /// goes on without it.
    silent: BTreeMap<String, u32>,
    /// Games for which a server didn't answer, so a later search looks again.
    pub(crate) unsure: BTreeSet<String>,
    /// The last search went through all games.
    pub(crate) done: bool,
    pub(crate) total: usize,
    pub(crate) covers: usize,
    /// Lists of facts that were asked for, and those that are through.
    lists: (usize, usize),
    /// Games that got to know more.
    pub(crate) facts: BTreeSet<String>,
    failures: u32,
    pub(crate) problem: Option<&'static str>,
    /// The latest covers, newest last.
    pub(crate) latest: Vec<(String, f64)>,
    pub(crate) picker: Picker,
    /// The bar, which follows the share.
    bar: Tween,
    /// Counts up, so an old sample never shows up for another game.
    samples: u32,
}

impl Default for Scraper {
    fn default() -> Self {
        Self {
            running: false,
            tasks: VecDeque::new(),
            flying: BTreeMap::new(),
            next: 0,
            files: BTreeMap::new(),
            refused: false,
            wanted: BTreeSet::new(),
            stock: BTreeMap::new(),
            screens: BTreeMap::new(),
            turns: BTreeMap::new(),
            books: BTreeMap::new(),
            waiting: BTreeMap::new(),
            more: BTreeSet::new(),
            planned: BTreeMap::new(),
            albums: BTreeSet::new(),
            tomes: BTreeMap::new(),
            book: Shelf::default(),
            media: 0,
            films: false,
            dressed: false,
            closed: BTreeSet::new(),
            store_shut: false,
            lost: BTreeSet::new(),
            full: [false; 2],
            rests: BTreeMap::new(),
            boxes_shut: false,
            saved: 0.0,
            igdb_id: None,
            pass: None,
            renewed: false,
            stale: 0,
            silent: BTreeMap::new(),
            unsure: BTreeSet::new(),
            done: false,
            total: 0,
            covers: 0,
            lists: (0, 0),
            facts: BTreeSet::new(),
            failures: 0,
            problem: None,
            latest: Vec::new(),
            picker: Picker::default(),
            bar: Tween::still(0.0),
            samples: 0,
        }
    }
}

impl Scraper {
    /// Another list was read.
    pub(crate) fn lists_through(&mut self) {
        self.lists.1 += 1;
    }

    /// How much is done, from 0 to 1.
    pub(crate) fn share(&self) -> f32 {
        let open = self.wanted.len() + self.turns.len() + self.on_the_way();
        let done = self.total.saturating_sub(open) + self.lists.1;
        let all = self.total + self.lists.0;
        if all == 0 { 1.0 } else { done as f32 / all as f32 }
    }

    fn on_the_way(&self) -> usize {
        let all = self.tasks.iter().chain(self.flying.values());
        let sure = |task: &&Task| matches!(task, Task::Cover { game, .. } if !self.turns.contains_key(game));
        all.filter(sure).count()
    }
}

/// The file for a cover. The number changes with every new one, so nothing old stays in memory.
pub(crate) fn file_name(game: &str, number: u32) -> String {
    // FNV-1a. Only has to be the same for the same game.
    let hash = game.bytes().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}-{number}.webp")
}

/// The list of a library's games.
fn list_link(system: &str, library: usize) -> Option<(String, Reading, Option<String>)> {
    let name = libraries(system).get(library)?;
    if let Some((_, ids)) = IDS.iter().find(|(own, _)| *own == system) {
        return Some(((*ids).into(), Reading::Ids, None));
    }
    let link = format!("{LISTS}{}/{}.dat", scrape::list_folder(name), escaped(name));
    Some((link, Reading::Pictures, None))
}

/// The list of the boxes that a library has.
fn stock_link(system: &str, library: usize) -> Option<String> {
    let name = libraries(system).get(library)?.replace(' ', "_");
    Some(format!("{FOLDERS}{name}/git/trees/master:Named_Boxarts"))
}

pub(crate) fn picture_link(system: &str, library: usize, kind: &str, file: &str) -> Option<String> {
    let name = libraries(system).get(library)?.replace(' ', "_");
    Some(format!("{THUMBS}{name}/master/{kind}/{file}"))
}

/// Whether a library's list has only the IDs of GameTDB in it, and no names of pictures.
pub(crate) fn by_id(system: &str) -> bool {
    IDS.iter().any(|(own, _)| *own == system)
}

/// GameTDB's name for the region of a game, from its ID.
pub(crate) fn region_of(id: &str) -> &'static str {
    // `BLUS30443` has it third, where E is Europe. `AXCE` has it last, where E is America.
    match (id.len(), id.as_bytes()) {
        (9, [_, _, b'U', ..]) | (4 | 6, [_, _, _, b'E', ..]) => "US",
        (9, [_, _, b'J', ..]) | (4 | 6, [_, _, _, b'J', ..]) => "JA",
        (9, [_, _, b'K', ..]) | (4 | 6, [_, _, _, b'K', ..]) => "KO",
        _ => "EN",
    }
}

/// The links for a game that goes by its ID in GameTDB, the large scans first.
fn case_links(system: &str, game: &Wanted, releases: &[(&str, &str)]) -> VecDeque<String> {
    let Some((_, shelf)) = SHARP.iter().find(|(name, _)| *name == system) else {
        return VecDeque::new();
    };
    let own = game.serial().filter(|id| id.len() == 9);
    let ids = own.into_iter().chain(releases.iter().map(|(id, _)| *id));
    let mut some: Vec<&str> = Vec::new();
    for id in ids {
        if some.len() < TRIES && !some.contains(&id) {
            some.push(id);
        }
    }
    // Older discs have no large scan, and downloads only a small one.
    let sizes: &[&str] =
        if system == "PS3" { &["coverHQ", "coverM", "cover"] } else { &["coverHQ", "coverM"] };
    let mut links = VecDeque::new();
    for size in sizes {
        for id in &some {
            let all = ["US", "EN", "JA"];
            let regions = if id.len() == 9 { vec![region_of(id)] } else { all.to_vec() };
            links.extend(regions.iter().map(|to| format!("{CASES}{shelf}/{size}/{to}/{id}.jpg")));
        }
    }
    links
}

/// The covers for a game, best first, from the free collections. `stock` are the pictures that are
/// there. Without it, every release in the list is worth a try.
fn cover_links(
    system: &str,
    library: usize,
    game: &mut Wanted,
    list: &Names,
    stock: Option<&Names>,
) -> VecDeque<String> {
    let releases = list.all(game);
    if by_id(system) {
        return case_links(system, game, &releases);
    }
    let discs = match system {
        "PS1" => Some("psx-covers"),
        "PS2" => Some("ps2-covers"),
        _ => None,
    };
    let shelf = SHARP.iter().find(|(name, _)| *name == system).map(|(_, shelf)| *shelf);
    let case = |serial: &str, size: &str| {
        // Cards have a number such as `CTR-P-AXCJ`, and only its end counts here.
        let id = serial.rsplit('-').next().unwrap_or_default();
        let fits = matches!(id.len(), 4 | 6) && id.bytes().all(|b| b.is_ascii_alphanumeric());
        let shelf = shelf.filter(|_| fits)?;
        Some(format!("{CASES}{shelf}/{size}/{}/{id}.jpg", region_of(id)))
    };
    // The large scans come first. Where one is missing, the smaller pictures step in.
    let mut links = VecDeque::new();
    for (file, serial) in releases.iter().take(TRIES) {
        links.extend(case(serial, "coverHQ"));
        if stock.is_none_or(|stock| stock.has_value(file)) {
            links.extend(picture_link(system, library, "Named_Boxarts", file));
        }
    }
    if let Some(stock) = stock {
        // Some pictures belong to a release that the list doesn't have, or writes in another way.
        list.settle(game);
        for (file, _) in stock.all(game).into_iter().take(TRIES) {
            links.extend(picture_link(system, library, "Named_Boxarts", file));
        }
    }
    for (_, serial) in releases.iter().take(TRIES) {
        if let (Some(discs), Some(number)) = (discs, scrape::disc_number(serial)) {
            links.push_back(format!("{DISCS}{discs}/main/covers/default/{number}.jpg"));
        }
        links.extend(case(serial, "coverM"));
    }
    let mut seen = BTreeSet::new();
    links.retain(|link| seen.insert(link.clone()));
    links
}

/// Pictures of the screen, the title first, for the two best releases.
fn screen_links(system: &str, library: usize, releases: &[(&str, &str)]) -> VecDeque<String> {
    if by_id(system) {
        return VecDeque::new();
    }
    let links = ["Named_Titles", "Named_Snaps"].into_iter().flat_map(|kind| {
        let files = releases.iter().take(2);
        files.filter_map(move |(file, _)| picture_link(system, library, kind, file))
    });
    links.collect()
}

/// Whether a link leads to a picture of the screen.
fn is_screen(url: &str) -> bool {
    url.contains("/Named_Titles/") || url.contains("/Named_Snaps/")
}

/// The file that holds a sample for a page. Every page has its own number.
fn sample_file(page: u32, number: u32) -> String {
    format!("try-{page}-{number}.webp")
}

/// Only pictures from SteamGridDB's own servers count.
pub(crate) fn grid_url(value: &Value) -> Option<String> {
    let url = value.as_str()?;
    let host = url.strip_prefix("https://")?.split(['/', '?', '#']).next()?;
    let number = host.strip_prefix("cdn")?.strip_suffix(".steamgriddb.com")?;
    number.bytes().all(|b| b.is_ascii_digit()).then(|| url.to_owned())
}

/// Only the letters and digits of a title.
pub(crate) fn bare_key(title: &str) -> String {
    cartigan_core::titles::key(title).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// The first game with exactly this title.
fn best_match(answer: &Value, title: &str) -> Option<u64> {
    let own = bare_key(title);
    let games = answer["data"].as_array()?;
    let named = |game: &&Value| game["name"].as_str().is_some_and(|name| bare_key(name) == own);
    games.iter().find(named)?["id"].as_u64()
}

impl App {
    /// Takes over what earlier searches found. A cover whose file is gone counts as missing.
    pub fn set_finds(&mut self, mut finds: Finds, there: impl Fn(&str) -> bool) {
        for find in finds.values_mut() {
            find.cover.take_if(|file| !there(file));
            find.chosen &= find.cover.is_some();
            find.more.check(&there);
            let number =
                |file: &String| file.rsplit_once('.')?.0.rsplit_once('-')?.1.parse::<u32>().ok();
            let last = find.files().filter_map(number).max();
            // New files must not get the name of one that is in use.
            self.scraper.next = self.scraper.next.max(last.unwrap_or(0));
        }
        self.finds = finds;
    }

    /// Android rebuilt the window, and with it went questions and files that were on their way.
    pub(crate) fn ask_again(&mut self) {
        let lost = std::mem::take(&mut self.scraper.flying);
        self.scraper.tasks = lost.into_values().chain(self.scraper.tasks.drain(..)).collect();
    }

    pub(crate) fn grids_work(&self) -> bool {
        self.grid_key.is_some() && !self.scraper.refused
    }

    /// The files in the art folder that belong to a game or are a wallpaper.
    pub fn used_art(&self) -> HashSet<&str> {
        let found = self.finds.values().flat_map(Find::files);
        found.chain(self.prefs.wallpaper_files()).map(String::as_str).collect()
    }

    /// The place of a game in the library.
    pub(crate) fn index_of(&self, id: &str) -> Option<usize> {
        self.games.iter().position(|game| game.id == id)
    }

    pub(crate) fn find_of(&self, index: usize) -> Option<&Find> {
        self.finds.get(&self.games[index].id)
    }

    /// The cover: what the player picked, their own files, or what was found online.
    pub(crate) fn cover_uri(&self, index: usize) -> Option<String> {
        let find = self.find_of(index);
        let online = find.and_then(|find| find.cover.as_ref());
        let own = self.games[index].adjacent.clone();
        if find.is_some_and(|find| find.chosen) {
            return online.map(|file| self.art_uri(file)).or(own);
        }
        own.or_else(|| online.map(|file| self.art_uri(file)))
    }

    pub(crate) fn has_cover(&self, index: usize) -> bool {
        self.games[index].adjacent.is_some()
            || self.find_of(index).is_some_and(|find| find.cover.is_some())
    }

    pub(crate) fn art_uri(&self, file: &str) -> String {
        format!("{}{file}", self.art_root)
    }

    /// Where a sample for the open page is kept.
    pub(crate) fn sample_uri(&self, number: u32) -> String {
        self.art_uri(&sample_file(self.scraper.samples, number))
    }

    pub(crate) fn genre_of(&self, index: usize) -> Option<&str> {
        let own = self.games[index].genre.as_deref();
        own.or_else(|| self.find_of(index)?.genre.as_deref())
    }

    pub(crate) fn developer_of(&self, index: usize) -> Option<&str> {
        let own = self.games[index].developer.as_deref();
        own.or_else(|| self.find_of(index)?.developer.as_deref())
    }

    pub(crate) fn year_of(&self, index: usize) -> Option<&str> {
        let own = self.games[index].release_date.as_deref().and_then(|date| date.get(..4));
        own.filter(|year| *year != "0000").or_else(|| self.find_of(index)?.year.as_deref())
    }

    /// Games without any cover.
    pub(crate) fn bare(&self) -> usize {
        self.counts()[0]
    }

    /// Games without a cover, with one that may get sharper, and with more to find. The pages that
    /// show them are drawn all the time, so they are only counted when something changed.
    pub(crate) fn counts(&self) -> [usize; 3] {
        let state = [self.revision, self.games.len() as u64, self.finds.len() as u64];
        if let Some((_, counts)) = self.counted.get().filter(|(known, _)| *known == state) {
            return counts;
        }
        let count = |fits: &dyn Fn(usize) -> bool| {
            (0..self.games.len()).filter(|index| fits(*index)).count()
        };
        let counts = [
            count(&|index| !self.has_cover(index)),
            count(&|index| self.blurry(index)),
            count(&|index| self.wants_more(index)),
        ];
        self.counted.set(Some((state, counts)));
        counts
    }

    /// Its cover comes from an older version, which didn't know the large scans.
    fn blurry(&self, index: usize) -> bool {
        let game = &self.games[index];
        SHARP.iter().any(|(system, _)| *system == game.system)
            && game.adjacent.is_none()
            && self
                .finds
                .get(&game.id)
                .is_some_and(|find| find.cover.is_some() && !find.chosen && !find.sharp)
    }

    /// Its cover is only a picture of the screen, so every search looks for the box again.
    pub(crate) fn makes_do(&self, index: usize) -> bool {
        let game = &self.games[index];
        let find = self.finds.get(&game.id);
        game.adjacent.is_none()
            && find.is_some_and(|find| find.cover.is_some() && find.screen && !find.chosen)
    }

    /// Games whose cover may be there in a sharper print.
    pub(crate) fn dull(&self) -> usize {
        self.counts()[1]
    }

    /// Every collection was asked, and the game keeps the cover that it has. Says if it has one.
    fn keeps(&mut self, game: &str) -> bool {
        let sure = !self.scraper.unsure.contains(game);
        let find = self.finds.get_mut(game).filter(|find| find.cover.is_some());
        find.map(|find| find.sharp = sure).is_some()
    }

    /// Whether a game misses the genre, the maker or the year.
    fn lacks(&self, index: usize, field: usize) -> bool {
        [self.genre_of(index), self.developer_of(index), self.year_of(index)][field].is_none()
    }

    pub(crate) fn open_finds(&mut self, now: f64) {
        self.scraper.problem = None;
        self.open_room(Panel::Finds, Spot::Scrape, now);
    }

    // The search --------------------------------------------------------------------------------

    pub(crate) fn toggle_search(&mut self, now: f64) {
        if self.scraper.running {
            self.stop_search(None, now);
            return self.sound(Sound::Back);
        }
        self.start_search(None, true, now);
    }

    /// The player had a library before this start, so nothing goes online by itself any more.
    pub fn settled(&mut self) {
        self.prefs.searched = true;
    }

    /// Looks for missing art after the very first scan, without being asked. Later it only does so
    /// when the player wants it.
    pub fn search_first(&mut self, now: f64) -> bool {
        let idle = self.prefs.session.is_none() && !self.scraper.running;
        if self.prefs.searched || self.games.is_empty() || !idle {
            return false;
        }
        self.prefs.searched = true;
        self.save();
        // Nobody said yet that videos may use that much of a connection.
        self.start_search(None, false, now);
        self.scraper.running
    }

    /// Looks for more about one game.
    pub(crate) fn search_for(&mut self, index: usize, now: f64) {
        if self.scraper.running {
            return self.say("A search is running. Stop it first, or wait for it.", now);
        }
        if let Some(find) = self.finds.get_mut(&self.games[index].id) {
            // The player asks, so everybody is asked again.
            find.more.looked &= BOOK;
        }
        self.start_search(Some(index), true, now);
        if !self.scraper.running {
            self.say("There is nothing left to look for.", now);
        }
    }

    /// Looks for what all games lack, or only one of them.
    fn start_search(&mut self, only: Option<usize>, films: bool, now: f64) {
        self.drop_picker();
        let old = std::mem::take(&mut self.scraper);
        // Answers to an older search must not be taken for this one.
        self.scraper.next = old.next;
        self.scraper.samples = old.samples;
        self.scraper.files = old.files;
        self.scraper.pass = old.pass;
        self.scraper.full = old.full;
        self.scraper.films = films && self.prefs.clips > 0 && !old.full[1];
        self.scraper.running = true;
        self.open_book(only);
        let mut systems: BTreeMap<String, (bool, [bool; 3], bool)> = BTreeMap::new();
        let mut store = Vec::new();
        for index in only.map_or(0..self.games.len(), |only| only..only + 1) {
            let bare = !self.has_cover(index);
            let vague = [0, 1, 2].map(|field| self.lacks(index, field));
            let more = self.wants_more(index);
            if more {
                self.scraper.more.insert(self.games[index].id.clone());
            }
            let game = &self.games[index];
            let bare = bare || self.blurry(index) || self.makes_do(index);
            if bare {
                self.scraper.wanted.insert(game.id.clone());
            }
            if let Some(number) = systems::steam_number(&game.uri) {
                // Its store has everything but the genre.
                if bare || more || vague[1] || vague[2] {
                    store.push((game.id.clone(), number));
                }
                continue;
            }
            let system = systems.entry(game.system.clone()).or_default();
            system.0 |= bare;
            system.2 |= more;
            for (all, one) in system.1.iter_mut().zip(vague) {
                *all |= one;
            }
        }
        self.scraper.total = self.scraper.wanted.len();
        let store = store.chunks(steam::BATCH).map(|games| Task::Store { games: games.to_vec() });
        let mut facts: VecDeque<Task> = store.collect();
        // After the lists, so it only fills what they leave open.
        let mut wiki = VecDeque::new();
        for (system, (bare, vague, more)) in systems {
            if more {
                self.plan_details(&system);
            }
            if bare {
                self.next_shelf(&system, 0);
            }
            if scrape::platform(&system).is_some() {
                for (wanted, articles) in [(vague.contains(&true), false), (more, true)] {
                    if wanted {
                        wiki.push_back(Task::Wiki { system: system.clone(), articles });
                    }
                }
            }
            for (library, name) in libraries(&system).iter().enumerate() {
                let fields: Vec<Option<usize>> = match scrape::facts_of(name) {
                    Facts::Nowhere => Vec::new(),
                    Facts::Together(_) if vague.contains(&true) => vec![None],
                    Facts::Together(_) => Vec::new(),
                    Facts::Apart(fields) => {
                        fields.iter().filter(|field| vague[**field]).copied().map(Some).collect()
                    }
                };
                for field in fields {
                    facts.push_back(Task::Facts { system: system.clone(), library, field });
                }
            }
        }
        if self.scraper.book.is_open() {
            facts.push_front(Task::Book);
        }
        facts.append(&mut wiki);
        self.scraper.lists.0 = facts.len();
        self.scraper.tasks.append(&mut facts);
        if self.scraper.tasks.is_empty() {
            self.scraper.running = false;
            self.scraper.wanted.clear();
            self.scraper.more.clear();
            self.scraper.problem = Some("Nothing is missing that Cartigan could look for.");
            return self.sound(Sound::Edge);
        }
        self.sound(Sound::Open);
        self.pump(now);
        self.animate(now, 0.3);
    }

    /// What the last search found, in a sentence.
    fn outcome(&self) -> String {
        let count = |count: usize, one: &str, many: &str| {
            format!("{count} {}", if count == 1 { one } else { many })
        };
        let Scraper { covers, facts, media, .. } = &self.scraper;
        let mut parts = Vec::new();
        for (many, one, more) in
            [(*covers, "cover", "covers"), (*media, "other picture", "other pictures")]
        {
            if many > 0 {
                parts.push(count(many, one, more));
            }
        }
        let found =
            if parts.is_empty() { None } else { Some(format!("{} found", parts.join(" and "))) };
        let known = (!facts.is_empty())
            .then(|| format!("{} filled in", count(facts.len(), "game", "games")));
        match (found, known) {
            (None, None) => "Nothing new was found.".into(),
            (Some(found), Some(known)) => format!("{found}, {known}."),
            (Some(one), None) | (None, Some(one)) => format!("{one}."),
        }
    }

    fn stop_search(&mut self, problem: Option<&'static str>, now: f64) {
        self.scraper.running = false;
        self.scraper.tasks.clear();
        self.scraper.stock.clear();
        self.scraper.screens.clear();
        self.scraper.turns.clear();
        self.scraper.books.clear();
        self.scraper.waiting.clear();
        self.scraper.more.clear();
        self.scraper.planned.clear();
        self.scraper.albums.clear();
        self.scraper.tomes.clear();
        self.scraper.flying.clear();
        self.close_book();
        self.scraper.problem = problem.or(self.scraper.problem);
        self.effects.push(Effect::SaveFinds);
        self.animate(now, 0.3);
    }

    /// Asks for the next list of covers, or searches for what is still missing.
    fn next_shelf(&mut self, system: &str, library: usize) {
        let wanted = |app: &Self, game: &Game| {
            game.system == system && app.scraper.wanted.contains(&game.id)
        };
        if !self.games.iter().any(|game| wanted(self, game)) {
            return;
        }
        if library < libraries(system).len() {
            // Covers before facts, because they are what the player sees.
            let system = system.to_owned();
            self.scraper.tasks.push_front(if by_id(&system) || self.scraper.boxes_shut {
                Task::Shelf { system, library }
            } else {
                Task::Stock { system, library }
            });
            return;
        }
        let rest: Vec<String> = self
            .games
            .iter()
            .filter(|game| wanted(self, game))
            .map(|game| game.id.clone())
            .collect();
        for game in rest {
            self.nobody_has(game);
        }
    }

    /// The free collections have no box for a game, so the other places get their turns.
    fn nobody_has(&mut self, game: String) {
        self.scraper.wanted.remove(&game);
        let keeps = self.keeps(&game);
        let screen = self.finds.get(&game).is_some_and(|find| find.screen);
        if !keeps || screen {
            self.next_turn(game);
        }
    }

    /// Asks the next place for a game, until one has it.
    pub(crate) fn next_turn(&mut self, game: String) {
        let Some(index) = self.index_of(&game) else {
            self.scraper.turns.remove(&game);
            return;
        };
        let system = self.games[index].system.clone();
        loop {
            let place = self.scraper.turns.entry(game.clone()).or_default();
            let turn = TURNS.get(*place).copied().unwrap_or(Turn::Screen);
            *place += 1;
            match turn {
                Turn::Listed(site) => {
                    if self.wait_for_list(site, &system, &game) || self.take_from(site, index) {
                        return;
                    }
                }
                Turn::Book => {
                    if self.ask_book(&game) {
                        return;
                    }
                }
                Turn::Grids if self.grids_work() => return self.search_grids(game),
                Turn::Store if sources::on_steam(&system) && !self.scraper.store_shut => {
                    return self.scraper.tasks.push_front(Task::Named { game });
                }
                Turn::Grids | Turn::Store => {}
                Turn::Screen => return self.show_screen(game),
            }
        }
    }

    /// Asks for the list of a system if it isn't there yet. The game goes on once it is.
    fn wait_for_list(&mut self, site: Site, system: &str, game: &str) -> bool {
        let key = (site, system.to_owned());
        if let Some(games) = self.scraper.waiting.get_mut(&key) {
            games.push(game.to_owned());
            return true;
        }
        let there = self.scraper.books.contains_key(&key);
        if there || !self.site_works(site) || site.link(system, 0, false).is_none() {
            return false;
        }
        self.scraper.tasks.push_front(Task::List { site, system: system.to_owned(), page: 0 });
        self.scraper.waiting.insert(key, vec![game.to_owned()]);
        true
    }

    /// Looks a game up in a list that is there, and asks for its cover.
    fn take_from(&mut self, site: Site, index: usize) -> bool {
        let Game { id, system, path, .. } = &self.games[index];
        if self.scraper.closed.contains(&site) && site == Site::Medals {
            // It would have to be asked for the cover.
            return false;
        }
        let Some(pages) = self.scraper.books.get(&(site, system.clone())) else { return false };
        let mut wanted = Wanted::new(path, &self.names[index]);
        let Some(found) = site.find(system, pages, &mut wanted) else { return false };
        let game = id.clone();
        self.scraper.tasks.push_front(match site {
            Site::Medals => Task::Medal { game, number: found },
            Site::Igdb => Task::Cover { game, urls: [sources::igdb_cover(&found)].into() },
            Site::Small => Task::Cover { game, urls: [sources::small_cover(&found)].into() },
        });
        true
    }

    /// A list is through, or as much of it as came. The games that waited for it go on.
    fn end_list(&mut self, site: Site, system: &str) {
        let key = (site, system.to_owned());
        self.scraper.books.entry(key.clone()).or_default();
        if site == Site::Igdb {
            self.learn_from_igdb(system);
        }
        for game in self.scraper.waiting.remove(&key).unwrap_or_default() {
            let index = self.index_of(&game);
            if !index.is_some_and(|index| self.take_from(site, index)) {
                self.next_turn(game);
            }
        }
    }

    /// A site isn't asked any more. What waited for it goes on without it.
    fn give_up(&mut self, site: Site) {
        self.scraper.closed.insert(site);
        let of_site = |task: &Task| task.site() == Some(site);
        let (gone, rest): (VecDeque<Task>, _) =
            self.scraper.tasks.drain(..).partition(|task| of_site(task));
        self.scraper.tasks = rest;
        let lists: Vec<String> = self
            .scraper
            .waiting
            .keys()
            .filter(|(of, _)| *of == site)
            .map(|(_, system)| system.clone())
            .collect();
        for system in lists {
            self.doubt(&system);
            self.end_list(site, &system);
        }
        for task in gone {
            if let Task::Medal { game, .. } = task {
                self.next_turn(game);
            }
        }
    }

    /// The last resort for a game without any cover: a picture of its screen, if there is one.
    fn show_screen(&mut self, game: String) {
        self.scraper.wanted.remove(&game);
        self.scraper.turns.remove(&game);
        let urls = self.scraper.screens.remove(&game).unwrap_or_default();
        if !urls.is_empty() && !self.keeps(&game) {
            self.scraper.tasks.push_front(Task::Cover { game, urls });
        }
    }

    /// Looks for a cover at SteamGridDB, which knows the games of Steam by their number.
    fn search_grids(&mut self, game: String) {
        let task = match self.steam_number_of(&game) {
            Some(number) => Task::Grids { game, id: format!("steam/{number}") },
            None => Task::Search { game },
        };
        self.scraper.tasks.push_front(task);
    }

    pub(crate) fn steam_number_of(&self, id: &str) -> Option<u32> {
        systems::steam_number(&self.games[self.index_of(id)?].uri)
    }

    /// The store had its turn. Games without a cover there are looked for elsewhere.
    fn after_store(&mut self, games: Vec<(String, u32)>) {
        self.scraper.lists.1 += 1;
        for (game, _) in games {
            if self.scraper.wanted.contains(&game) {
                self.nobody_has(game);
            }
        }
    }

    /// The place of the first question that can go now. The others wait for their server, while
    /// the rest of them are asked.
    fn next_task(&self) -> Option<usize> {
        let mut busy: BTreeMap<&str, usize> = BTreeMap::new();
        for task in self.scraper.flying.values() {
            *busy.entry(task.host()).or_default() += 1;
        }
        let rests = self.scraper.rests.iter().filter(|(_, rest)| self.clock < rest.0);
        busy.extend(rests.map(|(host, _)| (host.as_str(), usize::MAX)));
        // The questions of IGDB wait for their pass.
        let no_pass = self.scraper.pass.is_none() && busy.contains_key(host_of(sources::PASS));
        self.scraper.tasks.iter().position(|task| {
            let host = task.host();
            busy.get(host).is_none_or(|count| *count < width(host))
                && !(no_pass && host == host_of(sources::IGDB))
                // The book may answer what they would ask.
                && !(self.scraper.book.is_open() && matches!(task, Task::Wiki { .. }))
        })
    }

    /// The key that goes along with a question. Everyone only gets their own.
    fn key_for(&self, url: &str) -> Option<Secret> {
        let pair = |one: &str, two: &str| Secret(format!("{one}:{two}"));
        match url {
            _ if url.starts_with(GRIDS) => self.grid_key.clone(),
            _ if url.starts_with(sources::MEDALS) => {
                self.account.as_ref().map(|account| Secret(account.key.clone()))
            }
            sources::PASS => self.igdb.as_ref().map(|igdb| pair(&igdb.user, &igdb.key)),
            _ if url.starts_with(sources::IGDB) => {
                Some(pair(&self.igdb.as_ref()?.user, &self.scraper.pass.as_ref()?.0))
            }
            _ => None,
        }
    }

    /// Sends the next questions. Nothing is asked while a game or another app is in front.
    pub(crate) fn pump(&mut self, now: f64) {
        if self.view == View::Playing || self.is_away() {
            return;
        }
        self.clock = now;
        while self.scraper.flying.len() < LANES {
            let Some(mut task) =
                self.next_task().and_then(|place| self.scraper.tasks.remove(place))
            else {
                break;
            };
            if task.host() == host_of(sources::IGDB) && self.scraper.pass.is_none() {
                self.scraper.tasks.push_front(std::mem::replace(&mut task, Task::Pass));
            }
            let Some((url, reading, file)) = self.question(&task) else { continue };
            self.scraper.next += 1;
            let id = self.scraper.next;
            self.scraper.flying.insert(id, task);
            self.scraper.files.extend(file.clone().map(|file| (id, file)));
            let key = self.key_for(&url);
            let room = match self.scraper.flying.get(&id) {
                Some(Task::Media { kind: Kind::Clip, .. }) => self.prefs.clips,
                Some(Task::Media { .. }) if self.prefs.stills != NO_LIMIT => self.prefs.stills,
                _ => 0,
            };
            self.effects.push(Effect::Fetch { id, url, key, reading, file, room });
        }
        let through = self.scraper.flying.is_empty() && self.scraper.tasks.is_empty();
        if self.scraper.running && through && self.last_round() {
            return self.pump(now);
        }
        if self.scraper.running && self.scraper.flying.is_empty() && self.scraper.tasks.is_empty() {
            self.scraper.wanted.clear();
            self.end_details();
            self.stop_search(None, now);
            self.scraper.bar.go(now, 1.0, 0.4);
            self.scraper.done = true;
            self.sound(Sound::Favorite);
            if self.panel != Panel::Finds {
                let text = self.outcome();
                self.say(&text, now);
            }
        }
    }

    /// The name to show for a game: its own, or the found one if it only has a short file name.
    pub(crate) fn name_for(&self, game: &Game) -> String {
        let own = display_name(game);
        let title = self.finds.get(&game.id).and_then(|find| find.title.as_ref());
        match title {
            Some(title) if scrape::stem(&game.path) == own.to_lowercase() => title.clone(),
            _ => own,
        }
    }

    /// Gives arcade games their titles. Their places stay until the library is read again.
    fn learn_titles(&mut self, system: &str, names: &Names) {
        for index in 0..self.games.len() {
            let game = &self.games[index];
            if game.system != system {
                continue;
            }
            let Some(title) = names.arcade_title(&game.path) else { continue };
            if scrape::stem(&game.path) != self.names[index].to_lowercase() {
                continue;
            }
            self.finds.entry(game.id.clone()).or_default().title = Some(title.to_owned());
            let id = game.id.clone();
            self.names[index] = self.name_for(&self.games[index]);
            self.keys[index] = cartigan_core::titles::key(&self.names[index]);
            self.art.forget(&id);
        }
    }

    /// Writes down a fact in the order of [`scrape::FIELDS`], if the game doesn't have it yet.
    pub(crate) fn learn_fact(&mut self, index: usize, field: usize, value: String) {
        if !self.lacks(index, field) {
            return;
        }
        let id = &self.games[index].id;
        let find = self.finds.entry(id.clone()).or_default();
        *[&mut find.genre, &mut find.developer, &mut find.year][field] = Some(value);
        self.scraper.facts.insert(id.clone());
    }

    fn title_of(&self, id: &str) -> Option<String> {
        let index = self.index_of(id)?;
        let name = cartigan_core::titles::clean(&self.names[index]);
        Some(if name.is_empty() { self.names[index].clone() } else { name })
    }

    /// The address for a task, how to read the answer, and the file for a picture.
    fn question(&mut self, task: &Task) -> Option<(String, Reading, Option<String>)> {
        let search = |title: String| format!("{GRIDS}search/autocomplete/{}", escaped(&title));
        let covers = |id: &String| format!("{GRIDS}grids/{id}{UPRIGHT}");
        let gone = self.scraper.silent.get(task.host()).is_some_and(|count| *count >= PATIENCE);
        if let Task::Media { game, .. } | Task::Cabinet { game } = task
            && gone
        {
            if let Task::Media { kind, urls, .. } = task {
                self.media_failed(game, *kind, urls.clone(), 0);
            } else {
                self.scraper.lost.insert(game.clone());
            }
            return None;
        }
        Some(match task {
            Task::Stock { system, library } => {
                (stock_link(system, *library)?, Reading::Folder, None)
            }
            Task::Stocks { library } => {
                let index = self.picked_game()?;
                (stock_link(&self.games[index].system, *library)?, Reading::Folder, None)
            }
            Task::Shelf { system, library } => list_link(system, *library)?,
            Task::List { site, system, page } => {
                let reading = match site {
                    Site::Medals => Reading::Medals,
                    Site::Igdb => Reading::Covers,
                    Site::Small => Reading::Ids,
                };
                (site.link(system, *page, true)?, reading, None)
            }
            Task::Medal { number, .. } => (sources::medal_question(number), Reading::Json, None),
            Task::Pass => (sources::PASS.into(), Reading::Json, None),
            Task::Album { system, library } => {
                if !self.wants_album(system, *library) {
                    return None;
                }
                list_link(system, *library)?
            }
            Task::Article { game, name } => {
                if self.about_of(self.index_of(game)?).is_some() {
                    return None;
                }
                (sources::article(name), Reading::Json, None)
            }
            Task::Sought { game } if self.scraper.store_shut => {
                self.scraper.lost.insert(game.clone());
                return None;
            }
            Task::Sought { game } => {
                (sources::store_search(&self.title_of(game)?), Reading::Json, None)
            }
            Task::Known { number, .. } => (steam::store_question(&[*number]), Reading::Json, None),
            Task::Dress { game } => (search(self.title_of(game)?), Reading::Json, None),
            Task::Dresses { kind, id, .. } => {
                let shelf = if *kind == Kind::Logo { "logos" } else { "heroes" };
                (format!("{GRIDS}{shelf}/{id}{STATIC}"), Reading::Json, None)
            }
            Task::Media { game, kind, urls } => {
                let file = Self::media_file(game, *kind, self.scraper.next + 1);
                (urls.front()?.clone(), Reading::File, Some(file))
            }
            Task::Named { game } => {
                (sources::store_search(&self.title_of(game)?), Reading::Json, None)
            }
            Task::Shop => {
                let game = self.scraper.picker.game.clone();
                (sources::store_search(&self.title_of(&game)?), Reading::Json, None)
            }
            Task::Cases => {
                let index = self.picked_game()?;
                let title = self.title_of(&self.games[index].id.clone())?;
                (sources::igdb_search(&self.games[index].system, &title)?, Reading::Json, None)
            }
            Task::Book => (self.next_book(), Reading::Book, None),
            Task::Cabinet { game } => {
                (sources::cabinet(&self.games[self.index_of(game)?].path)?, Reading::Json, None)
            }
            Task::Wiki { system, articles } => {
                if !self.wants_wiki(system, *articles) {
                    self.scraper.lists.1 += 1;
                    return None;
                }
                let platform = scrape::platform(system)?;
                let ask = if *articles { scrape::article_question } else { scrape::question };
                let question = ask(platform);
                (format!("{WIKI}{}", escaped(&question)), Reading::Wiki, None)
            }
            Task::Facts { system, library, field } => {
                let name = libraries(system).get(*library)?;
                let folder = match (field, scrape::facts_of(name)) {
                    (Some(field), _) => format!("metadat/{}", scrape::FIELDS[*field]),
                    (None, Facts::Together(folder)) => folder.to_owned(),
                    _ => return None,
                };
                (format!("{LISTS}{folder}/{}.dat", escaped(name)), Reading::Facts, None)
            }
            Task::Search { game } => (search(self.title_of(game)?), Reading::Json, None),
            Task::Grids { id, .. } | Task::Offers { id } => (covers(id), Reading::Json, None),
            Task::Cover { game, urls } => {
                (urls.front()?.clone(), Reading::File, Some(file_name(game, self.scraper.next + 1)))
            }
            Task::Take { url } => {
                let file = file_name(&self.scraper.picker.game, self.scraper.next + 1);
                (url.clone(), Reading::File, Some(file))
            }
            Task::Shelves { library } => {
                let index = self.picked_game()?;
                list_link(&self.games[index].system, *library)?
            }
            Task::Store { games } => {
                let numbers: Vec<u32> = games.iter().map(|(_, number)| *number).collect();
                (steam::store_question(&numbers), Reading::Json, None)
            }
            Task::StoreItem { number } | Task::Boxed { number, .. } => {
                (steam::store_question(&[*number]), Reading::Json, None)
            }
            Task::Lookup => {
                let game = self.scraper.picker.game.clone();
                (search(self.title_of(&game)?), Reading::Json, None)
            }
            Task::Sample { small, .. } => {
                let number = self.scraper.next + 1;
                let file = sample_file(self.scraper.samples, number);
                (small.clone(), Reading::File, Some(file))
            }
        })
    }

    /// The number of the next picture or list that is asked for.
    pub(crate) fn next_question(&mut self) -> u32 {
        self.scraper.next += 1;
        self.scraper.next
    }

    /// Takes the answer to [`Effect::Fetch`].
    pub fn fetched(&mut self, id: u32, answer: Answer, now: f64) {
        if self.badge_fetched(id, &answer, now) {
            return;
        }
        let file = self.scraper.files.remove(&id);
        let Some(task) = self.scraper.flying.remove(&id) else {
            // Nobody waits for this picture any more.
            if let (Answer::Saved, Some(file)) = (answer, file) {
                self.effects.push(Effect::DropArt(vec![file]));
            }
            return;
        };
        if let Answer::Failed(status) = answer {
            if status != 0 {
                self.scraper.failures = 0;
            }
            self.fetch_failed(&task, status, now);
        } else {
            self.scraper.failures = 0;
            self.scraper.silent.remove(task.host());
            if let Some(rest) = self.scraper.rests.get_mut(task.host()) {
                rest.1 = 0;
            }
            self.take_answer(id, task, answer, now);
        }
        self.pump(now);
        // A search can take minutes, and the device may turn off before its end. Behind another app
        // only the last few answers still come, and Android may close Cartigan right after them.
        let due = !(0.0..SAVES).contains(&(now - self.scraper.saved));
        if self.scraper.running && (due || self.absent()) {
            self.save_finds(now);
        }
        let share = self.scraper.share();
        // What it finds can add questions, but the bar never goes back.
        if share > self.scraper.bar.target() {
            self.scraper.bar.go(now, share, 0.4);
        }
        self.animate(now, 0.5);
    }

    fn save_finds(&mut self, now: f64) {
        self.scraper.saved = now;
        self.effects.push(Effect::SaveFinds);
    }

    /// Keeps what a search found so far, when Android may close Cartigan soon.
    pub(crate) fn keep_finds(&mut self, now: f64) {
        if self.scraper.running {
            self.save_finds(now);
        }
    }

    /// One of the other sites didn't answer. The search goes on without it.
    fn site_failed(&mut self, task: &Task, site: Site, status: u16) {
        // A pass gets old. A new one costs a single question.
        if site == Site::Igdb && status == 401 && *task != Task::Pass && !self.scraper.renewed {
            self.scraper.renewed = true;
            self.scraper.pass = None;
            // Others are on their way with the same old one.
            let old =
                self.scraper.flying.values().filter(|task| task.host() == host_of(sources::IGDB));
            self.scraper.stale = old.count();
            return self.scraper.tasks.push_front(task.clone());
        }
        if site == Site::Igdb && status == 401 && self.scraper.stale > 0 && *task != Task::Pass {
            self.scraper.stale -= 1;
            return self.scraper.tasks.push_front(task.clone());
        }
        // One game or one system that a site can't tell something about says nothing about others.
        if matches!(status, 404 | 500) && *task != Task::Pass {
            match task {
                Task::List { system, .. } => {
                    if status != 404 {
                        self.lose(system);
                    }
                    self.end_list(site, system);
                }
                Task::Medal { game, .. } => self.next_turn(game.clone()),
                _ => {}
            }
            return;
        }
        let denied = matches!(status, 401 | 403) || (*task == Task::Pass && status == 400);
        if denied {
            self.scraper.problem = match site {
                Site::Medals => Some("RetroAchievements doesn't accept the key. Check it."),
                Site::Igdb => Some("IGDB doesn't accept the ID or the secret. Check both."),
                Site::Small => None,
            };
        }
        self.scraper.tasks.push_front(task.clone());
        self.give_up(site);
    }

    /// Some servers only answer so many questions a minute. The rest of the search goes on
    /// meanwhile. Returns false if that happened too often.
    fn give_rest(&mut self, task: &Task, now: f64) -> bool {
        if !task.is_patient() {
            return false;
        }
        let host = task.host().to_owned();
        let rest = self.scraper.rests.entry(host.clone()).or_default();
        if now >= rest.0 {
            // Others were on their way already, and say nothing new.
            *rest = (now + REST * f64::from(1_u32 << rest.1.min(RESTS)), rest.1 + 1);
        }
        if rest.1 <= RESTS {
            self.scraper.tasks.push_back(task.clone());
            return true;
        }
        // The next search can ask about these.
        for task in std::mem::take(&mut self.scraper.tasks) {
            match &task {
                Task::Article { game, .. } | Task::Media { game, .. } | Task::Cabinet { game }
                    if task.host() == host =>
                {
                    self.scraper.lost.insert(game.clone());
                }
                _ => self.scraper.tasks.push_back(task),
            }
        }
        false
    }

    /// When the search goes on, if all it has left waits for a server.
    pub(crate) fn search_wake(&self, now: f64) -> Option<f64> {
        if !self.scraper.running || !self.scraper.flying.is_empty() {
            return None;
        }
        let rests = self.scraper.rests.values().map(|rest| rest.0 + 0.01);
        rests.filter(|at| now < *at).min_by(f64::total_cmp)
    }

    fn fetch_failed(&mut self, task: &Task, status: u16, now: f64) {
        let of_grids = |task: &Task| {
            matches!(
                task,
                Task::Search { .. }
                    | Task::Lookup
                    | Task::Grids { .. }
                    | Task::Offers { .. }
                    | Task::Dress { .. }
                    | Task::Dresses { .. }
            )
        };
        let on_grids = of_grids(task);
        // The slowest of the sources, and the search does well without it.
        let extra = matches!(task, Task::Wiki { .. })
            // GitHub counts these lists, and the search also works without them.
            || matches!(task, Task::Stock { .. } | Task::Stocks { .. })
            || status != 0 && (task.site().is_some() || task.host() == "store.steampowered.com" || matches!(task, Task::Article { .. }))
            || matches!(task, Task::Boxed { .. }) && status != 0
            || task.is_extra() && status == 0
            || matches!(task, Task::Cabinet { .. })
            // The same goes for a picture that somebody else has.
            || matches!(task, Task::Cover { game, .. } if self.scraper.turns.contains_key(game))
                && status == 429;
        if *task == Task::Book {
            return self.book_failed(status);
        }
        if task.is_extra() {
            if status == 0 || status >= 500 && status != 507 {
                *self.scraper.silent.entry(task.host().to_owned()).or_default() += 1;
            } else {
                self.scraper.silent.remove(task.host());
            }
        }
        if status == 429 && self.give_rest(task, now) {
            return;
        }
        if let Task::Media { game, kind, .. } = task
            && status == NO_ROOM
        {
            let game = game.clone();
            self.space_full(*kind == Kind::Clip);
            self.scraper.lost.insert(game);
            return;
        }
        // A busy server only keeps its own share back.
        let small = status == 429
            && matches!(task, Task::Media { .. } | Task::Known { .. } | Task::Dress { .. })
            || status == 429 && matches!(task, Task::Dresses { .. } | Task::Album { .. });
        let extra = extra || small;
        let problem = match status {
            _ if extra => None,
            0 => {
                self.scraper.failures += 1;
                (self.scraper.failures >= PATIENCE)
                    .then_some("No connection. What was found so far stays.")
            }
            429 => Some("Asked too often. Try again in a few minutes."),
            401 | 403 if on_grids => {
                // The free sources go on without it.
                self.scraper.refused = true;
                let all = self.scraper.tasks.drain(..);
                let (gone, rest): (VecDeque<Task>, _) = all.partition(|task| of_grids(task));
                self.scraper.tasks = rest;
                for task in gone {
                    if let Task::Search { game } | Task::Grids { game, .. } = task {
                        self.next_turn(game);
                    }
                }
                self.scraper.problem =
                    Some("SteamGridDB doesn't accept the key. Check it and try again.");
                None
            }
            507 => Some("The storage is full. Free up some space and try again."),
            _ => None,
        };
        if problem.is_some() {
            if let Some(place) = self.scraper.picker.taking.take() {
                self.spot = Spot::Offer(place);
            }
            return self.stop_search(problem, now);
        }
        if let Some(site) = task.site() {
            return self.site_failed(task, site, status);
        }
        match task {
            Task::Named { game } => {
                self.scraper.store_shut |= status != 404;
                self.next_turn(game.clone());
            }
            Task::Sought { game } => {
                self.scraper.store_shut |= status != 404;
                self.scraper.lost.insert(game.clone());
            }
            Task::Article { game, .. }
            | Task::Cabinet { game }
            | Task::Known { game, .. }
            | Task::Dress { game }
            | Task::Dresses { game, .. } => {
                if status != 404 {
                    self.scraper.lost.insert(game.clone());
                }
            }
            Task::Album { system, .. } if status != 404 => self.lose(&system.clone()),
            Task::Media { game, kind, urls } => {
                self.media_failed(&game.clone(), *kind, urls.clone(), status);
            }
            Task::Boxed { game, .. } => self.next_turn(game.clone()),
            Task::Stock { system, library } => {
                let (system, library) = (system.clone(), *library);
                if status == 0 {
                    // The other systems needn't wait for the same silence.
                    self.scraper.failures += u32::from(!self.scraper.boxes_shut);
                    self.scraper.boxes_shut = true;
                    for task in &mut self.scraper.tasks {
                        if let Task::Stock { system, library } = task {
                            *task = Task::Shelf { system: system.clone(), library: *library };
                        }
                    }
                }
                self.scraper.tasks.push_front(Task::Shelf { system, library });
            }
            Task::Stocks { library } => {
                self.scraper.tasks.push_front(Task::Shelves { library: *library });
            }
            Task::Shelves { library } => self.offer_boxes(*library, &Names::default()),
            // A system without a list there, or a list that got lost. The names of the pictures
            // are often enough.
            Task::Shelf { system, library } if self.has_stock(system, *library) => {
                if status != 404 {
                    self.doubt(system);
                }
                self.fill_shelf(system, *library, &Names::default());
            }
            Task::Shelf { system, library } => {
                if status != 404 {
                    self.doubt(system);
                }
                self.next_shelf(system, library + 1);
            }
            Task::Wiki { system, articles } => {
                self.scraper.lists.1 += 1;
                if *articles && status != 404 {
                    self.lose(system);
                }
            }
            Task::Facts { .. } => self.scraper.lists.1 += 1,
            Task::Store { games } => {
                self.scraper.unsure.extend(games.iter().map(|(game, _)| game.clone()));
                self.after_store(games.clone());
            }
            Task::Cover { game, urls } => {
                let mut urls = urls.clone();
                let last = urls.pop_front().unwrap_or_default();
                let game = game.clone();
                if status != 404 {
                    self.scraper.unsure.insert(game.clone());
                }
                if !urls.is_empty() {
                    self.scraper.tasks.push_front(Task::Cover { game, urls });
                } else if is_screen(&last) {
                    self.keeps(&game);
                } else if self.scraper.turns.contains_key(&game) {
                    self.next_turn(game);
                } else {
                    self.nobody_has(game);
                }
            }
            Task::Search { game } | Task::Grids { game, .. } => self.next_turn(game.clone()),
            // The small print of the same cover.
            Task::Sample { from, url, .. } if url.contains("/coverHQ/") => {
                let system = self.picked_game().map(|index| self.games[index].system.as_str());
                if system.is_some() {
                    let url = url.replace("/coverHQ/", "/coverM/");
                    self.scraper.tasks.push_front(Task::Sample { from, small: url.clone(), url });
                }
            }
            Task::Take { .. } => {
                self.scraper.picker.taking = None;
                self.say("That picture didn't arrive. Try another one.", now);
            }
            _ => {}
        }
    }

    fn take_answer(&mut self, id: u32, task: Task, answer: Answer, now: f64) {
        match (task, answer) {
            (Task::Stock { system, library }, Answer::Names(names)) => {
                // An answer that nobody can read is as good as none.
                if let Some(name) = libraries(&system).get(library).filter(|_| !names.is_empty()) {
                    self.scraper.stock.insert(name, *names);
                }
                self.scraper.tasks.push_front(Task::Shelf { system, library });
            }
            (Task::Stocks { library }, Answer::Names(names)) => {
                let index = self.picked_game();
                let system = index.map_or("", |index| self.games[index].system.as_str());
                if let Some(name) = libraries(system).get(library).filter(|_| !names.is_empty()) {
                    self.scraper.stock.insert(name, *names);
                }
                self.scraper.tasks.push_front(Task::Shelves { library });
            }
            (Task::Album { system, library }, Answer::Names(names)) => {
                self.learn_titles(&system, &names);
                self.fill_album(&system, library, &names);
            }
            (Task::Article { game, .. }, Answer::Json(found)) => {
                self.read_article(&game, &found);
            }
            (Task::Sought { game }, Answer::Json(found)) => {
                let title = self.title_of(&game).unwrap_or_default();
                if let Some(number) = sources::store_match(&found, &title) {
                    self.scraper.tasks.push_front(Task::Known { game, number });
                }
            }
            (Task::Known { game, .. }, Answer::Json(found)) => self.learn_known(&game, &found),
            (Task::Book, Answer::Book(pages)) => self.read_book(pages),
            (Task::Cabinet { game }, Answer::Json(found)) => self.read_cabinet(&game, &found),
            (Task::Dress { game }, Answer::Json(found)) => {
                let title = self.title_of(&game).unwrap_or_default();
                if let Some(id) = best_match(&found, &title) {
                    self.ask_dresses(&game, &format!("game/{id}"));
                }
            }
            (Task::Dresses { game, kind, .. }, Answer::Json(found)) => {
                self.dress(&game, kind, &found);
            }
            (Task::Media { game, kind, .. }, Answer::Saved) => self.keep_media(&game, kind, id),
            (Task::Shelf { system, library }, Answer::Names(names)) => {
                self.learn_titles(&system, &names);
                self.fill_album(&system, library, &names);
                self.fill_shelf(&system, library, &names);
            }
            (Task::Wiki { system, articles }, Answer::Wiki(all)) => {
                let (lists, others) = *all;
                if articles {
                    self.learn_articles(&system, &others);
                }
                let answer = Answer::Facts(Box::new(lists));
                self.take_answer(id, Task::Facts { system, library: 0, field: None }, answer, now);
            }
            (Task::Facts { system, .. }, Answer::Facts(lists)) => {
                self.scraper.lists.1 += 1;
                self.learn_titles(&system, &lists[1]);
                for index in 0..self.games.len() {
                    if self.games[index].system != system
                        || !(0..3).any(|field| self.lacks(index, field))
                    {
                        continue;
                    }
                    let wanted = Wanted::new(&self.games[index].path, &self.names[index]);
                    for (field, names) in lists.iter().enumerate() {
                        if let Some(value) = names.find(&wanted) {
                            self.learn_fact(index, field, value.to_owned());
                        }
                    }
                }
            }
            (Task::List { site, system, page }, answer) => {
                let (names, full) = match answer {
                    Answer::Names(names) => (*names, false),
                    Answer::Page(both, full) => {
                        let [names, details] = *both;
                        self.scraper.tomes.entry(system.clone()).or_default().push(details);
                        (names, full)
                    }
                    _ => return self.end_list(site, &system),
                };
                self.scraper.books.entry((site, system.clone())).or_default().push(names);
                if site.link(&system, page + 1, full).is_some() {
                    self.scraper.tasks.push_front(Task::List { site, system, page: page + 1 });
                } else {
                    self.end_list(site, &system);
                }
            }
            (Task::Medal { game, .. }, Answer::Json(found)) => match sources::medal_cover(&found) {
                Some(url) => {
                    self.scraper.tasks.push_front(Task::Cover { game, urls: [url].into() });
                }
                None => self.next_turn(game),
            },
            (Task::Pass, Answer::Json(found)) => match sources::pass_in(&found) {
                Some(pass) => self.scraper.pass = Some(Secret(pass)),
                None => self.give_up(Site::Igdb),
            },
            (Task::Named { game }, Answer::Json(found)) => {
                let title = self.title_of(&game).unwrap_or_default();
                match sources::store_match(&found, &title) {
                    Some(number) => {
                        self.scraper.tasks.push_front(Task::Boxed { game, number });
                    }
                    None => self.next_turn(game),
                }
            }
            (Task::Boxed { game, .. }, Answer::Json(found)) => {
                let item = steam::store_items(&found).into_iter().next();
                let urls = item.map(|item| item.covers).unwrap_or_default();
                if urls.is_empty() {
                    self.next_turn(game);
                } else {
                    self.scraper.tasks.push_front(Task::Cover { game, urls });
                }
            }
            (Task::Shop, Answer::Json(found)) => {
                let title = self.title_of(&self.scraper.picker.game).unwrap_or_default();
                if let Some(number) = sources::store_match(&found, &title) {
                    self.scraper.tasks.push_front(Task::StoreItem { number });
                }
            }
            (Task::Cases, Answer::Json(found)) => {
                for game in found.as_array().into_iter().flatten().take(SOME) {
                    let one = Value::Array(vec![game.clone()]);
                    if let Some(picture) = Names::covers(&one).0.first() {
                        let url = sources::igdb_cover(picture);
                        self.offer("IGDB", url.clone(), url);
                    }
                }
            }
            (Task::Store { games }, Answer::Json(found)) => {
                let mut items = steam::store_items(&found);
                for (game, number) in &games {
                    let Some(item) = items.iter_mut().find(|item| item.number == *number) else {
                        continue;
                    };
                    let Some(index) = self.index_of(game) else {
                        continue;
                    };
                    self.learn_from_store(index, item);
                    let facts = [None, item.developer.take(), item.year.take()];
                    for (field, value) in facts.into_iter().enumerate() {
                        if let Some(value) = value {
                            self.learn_fact(index, field, value);
                        }
                    }
                    let urls = std::mem::take(&mut item.covers);
                    if !urls.is_empty() && self.scraper.wanted.remove(game) {
                        self.scraper.tasks.push_front(Task::Cover { game: game.clone(), urls });
                    }
                }
                self.after_store(games);
            }
            (Task::StoreItem { .. }, Answer::Json(found)) => {
                for item in steam::store_items(&found) {
                    for url in item.covers.into_iter().take(1).chain(item.wide) {
                        self.offer("Steam", url.clone(), url);
                    }
                }
            }
            (Task::Search { game }, Answer::Json(found)) => {
                let title = self.title_of(&game).unwrap_or_default();
                match best_match(&found, &title) {
                    Some(id) => {
                        let id = format!("game/{id}");
                        self.scraper.tasks.push_front(Task::Grids { game, id });
                    }
                    None => self.next_turn(game),
                }
            }
            (Task::Grids { game, .. }, Answer::Json(found)) => {
                let first = found["data"]
                    .as_array()
                    .and_then(|all| all.iter().find_map(|one| grid_url(&one["url"])));
                match first {
                    Some(url) => {
                        self.scraper.tasks.push_front(Task::Cover { game, urls: [url].into() });
                    }
                    None => self.next_turn(game),
                }
            }
            (Task::Cover { game, urls }, Answer::Saved) => {
                self.keep_cover(&game, id, false);
                let screen = urls.front().is_some_and(|url| is_screen(url));
                self.scraper.screens.remove(&game);
                self.scraper.wanted.remove(&game);
                self.scraper.turns.remove(&game);
                self.finds.entry(game.clone()).or_default().screen = screen;
                self.scraper.covers += 1;
                self.scraper.latest.push((game, now));
                if self.scraper.latest.len() > 7 {
                    self.scraper.latest.remove(0);
                }
                if self.scraper.covers % KEEP_EVERY == 0 {
                    self.effects.push(Effect::SaveFinds);
                }
            }
            (Task::Shelves { library }, Answer::Names(names)) => {
                self.offer_boxes(library, &names);
            }
            (Task::Lookup, Answer::Json(found)) => {
                let title = self.title_of(&self.scraper.picker.game).unwrap_or_default();
                if let Some(id) = best_match(&found, &title) {
                    self.scraper.tasks.push_front(Task::Offers { id: format!("game/{id}") });
                }
            }
            (Task::Offers { .. }, Answer::Json(found)) => {
                for one in found["data"].as_array().into_iter().flatten().take(CHOICES) {
                    if let Some(url) = grid_url(&one["url"]) {
                        let small = grid_url(&one["thumb"]).unwrap_or_else(|| url.clone());
                        self.offer("SteamGridDB", url, small);
                    }
                }
            }
            (Task::Sample { from, url, .. }, Answer::Saved) => {
                if self.scraper.picker.offers.len() >= CHOICES {
                    let file = sample_file(self.scraper.samples, id);
                    return self.effects.push(Effect::DropArt(vec![file]));
                }
                self.scraper.picker.offers.push(Offer { from, url, number: id });
                let first = self.scraper.picker.offers.len() == 1;
                if first && self.panel == Panel::Picker && self.spot == Spot::Back {
                    self.spot = Spot::Offer(0);
                }
            }
            (Task::Take { .. }, Answer::Saved) => {
                let game = self.scraper.picker.game.clone();
                self.keep_cover(&game, id, true);
                self.effects.push(Effect::SaveFinds);
                self.leave_room(now);
                self.sound(Sound::Favorite);
            }
            _ => {}
        }
    }

    /// An answer about more than the covers of a system got lost, so a later search looks again.
    fn lose(&mut self, system: &str) {
        let games = self.games.iter().filter(|game| game.system == system);
        self.scraper.lost.extend(games.map(|game| game.id.clone()));
    }

    /// The same for its covers.
    fn doubt(&mut self, system: &str) {
        let games = self.games.iter().filter(|game| game.system == system);
        self.scraper.unsure.extend(games.map(|game| game.id.clone()));
    }

    fn has_stock(&self, system: &str, library: usize) -> bool {
        libraries(system).get(library).is_some_and(|name| self.scraper.stock.contains_key(name))
    }

    /// Looks up the games of a system in one library, and asks for the pictures that it has.
    fn fill_shelf(&mut self, system: &str, library: usize, names: &Names) {
        let stock = libraries(system).get(library).and_then(|name| self.scraper.stock.remove(name));
        let mut covers = VecDeque::new();
        for (index, game) in self.games.iter().enumerate() {
            if game.system != system || !self.scraper.wanted.contains(&game.id) {
                continue;
            }
            let mut wanted = Wanted::new(&game.path, &self.names[index]);
            let mut urls = cover_links(system, library, &mut wanted, names, stock.as_ref());
            let old = self.finds.get(&game.id).filter(|find| find.cover.is_some());
            if old.is_some_and(|find| !find.screen) {
                // It has the small print already.
                urls.retain(|url| url.contains("/coverHQ/"));
            }
            if old.is_none() && !self.scraper.screens.contains_key(&game.id) {
                let screens = screen_links(system, library, &names.all(&wanted));
                if !screens.is_empty() {
                    self.scraper.screens.insert(game.id.clone(), screens);
                }
            }
            if !urls.is_empty() {
                covers.push_back(Task::Cover { game: game.id.clone(), urls });
            }
        }
        for cover in &covers {
            if let Task::Cover { game, .. } = cover {
                self.scraper.wanted.remove(game);
            }
        }
        self.next_shelf(system, library + 1);
        covers.append(&mut self.scraper.tasks);
        self.scraper.tasks = covers;
    }

    /// `number` is the one in the name of the file.
    fn keep_cover(&mut self, game: &str, number: u32, chosen: bool) {
        let find = self.finds.entry(game.to_owned()).or_default();
        let file = file_name(game, number);
        let old = find.cover.replace(file.clone()).filter(|old| *old != file);
        find.chosen = chosen;
        find.screen = false;
        find.sharp = !self.scraper.unsure.contains(game);
        self.effects.extend(old.map(|old| Effect::DropArt(vec![old])));
        self.art.forget(game);
    }

    // One game ----------------------------------------------------------------------------------

    fn picked_game(&self) -> Option<usize> {
        self.index_of(&self.scraper.picker.game)
    }

    pub(crate) fn open_picker(&mut self, now: f64) {
        let Some(index) = self.subject() else { return self.sound(Sound::Edge) };
        if self.scraper.running {
            return self.say("A search is running. Stop it first, or wait for it.", now);
        }
        self.drop_picker();
        self.scraper.samples += 1;
        self.scraper.problem = None;
        self.scraper.failures = 0;
        self.scraper.refused = false;
        self.scraper.closed.clear();
        let game = &self.games[index];
        self.scraper.picker.game.clone_from(&game.id);
        let number = systems::steam_number(&game.uri);
        self.scraper.tasks.extend(number.map(|number| Task::StoreItem { number }));
        if self.site_works(Site::Igdb) && sources::igdb_search(&game.system, "").is_some() {
            self.scraper.tasks.push_back(Task::Cases);
        }
        if sources::on_steam(&game.system) {
            self.scraper.tasks.push_back(Task::Shop);
        }
        if self.grid_key.is_some() {
            self.scraper.tasks.push_back(match number {
                Some(number) => Task::Offers { id: format!("steam/{number}") },
                None => Task::Lookup,
            });
        }
        for library in 0..libraries(&game.system).len() {
            self.scraper.tasks.push_back(if by_id(&game.system) {
                Task::Shelves { library }
            } else {
                Task::Stocks { library }
            });
        }
        self.open_room(Panel::Picker, Spot::Back, now);
        self.pump(now);
    }

    /// Offers what a library has for the open page.
    fn offer_boxes(&mut self, library: usize, names: &Names) {
        let Some(index) = self.picked_game() else { return };
        let game = &self.games[index];
        let system = game.system.clone();
        let stock =
            libraries(&system).get(library).and_then(|name| self.scraper.stock.remove(name));
        let mut wanted = Wanted::new(&game.path, &self.names[index]);
        let links = cover_links(&system, library, &mut wanted, names, stock.as_ref());
        // A small print is only asked for when the large scan isn't there.
        let small = |url: &String| url.contains("/coverM/") || url.contains("/ps3/cover/");
        for url in links.into_iter().filter(|url| !small(url)) {
            self.offer("Box", url.clone(), url);
        }
        let releases = names.all(&wanted);
        for url in screen_links(&system, library, &releases[..releases.len().min(1)]) {
            let from = if url.contains("/Named_Titles/") { "Title screen" } else { "In the game" };
            self.offer(from, url.clone(), url);
        }
    }

    /// Forgets the page and the samples that were made for it.
    pub(crate) fn drop_picker(&mut self) {
        if self.scraper.picker.game.is_empty() {
            return;
        }
        let sample = self.scraper.samples;
        let offers = &self.scraper.picker.offers;
        if !offers.is_empty() {
            let name = |offer: &Offer| sample_file(sample, offer.number);
            self.effects.push(Effect::DropArt(offers.iter().map(name).collect()));
        }
        self.scraper.picker = Picker::default();
        self.scraper.stock.clear();
        if !self.scraper.running {
            self.scraper.tasks.clear();
            self.scraper.flying.clear();
        }
    }

    /// Asks for a small picture. It shows up on the page once it's there.
    fn offer(&mut self, from: &'static str, url: String, small: String) {
        let picker = &mut self.scraper.picker;
        // More than fit, because not all of them are there.
        if picker.asked < 2 * CHOICES {
            self.scraper.tasks.push_back(Task::Sample { from, url, small });
            picker.asked += 1;
        }
    }

    pub(crate) fn picker_waits(&self) -> bool {
        !(self.scraper.tasks.is_empty() && self.scraper.flying.is_empty())
    }

    pub(crate) fn use_offer(&mut self, place: usize, now: f64) {
        let Some(offer) = self.scraper.picker.offers.get(place) else { return };
        if self.scraper.picker.taking.is_some() {
            return self.sound(Sound::Edge);
        }
        let url = offer.url.clone();
        self.scraper.picker.taking = Some(place);
        self.scraper.tasks.push_front(Task::Take { url });
        self.sound(Sound::Select);
        self.pump(now);
        self.animate(now, 0.2);
    }

    /// Goes back to the cover in the player's own files, or to a printed one.
    pub(crate) fn use_own_cover(&mut self, now: f64) {
        let game = self.scraper.picker.game.clone();
        if let Some(find) = self.finds.get_mut(&game) {
            find.chosen = false;
            if let Some(old) = find.cover.take() {
                self.effects.push(Effect::DropArt(vec![old]));
            }
            self.art.forget(&game);
            self.effects.push(Effect::SaveFinds);
        }
        self.sound(Sound::Toggle);
        self.leave_room(now);
    }

    /// What the player entered as their key, or an empty text to forget it.
    pub(crate) fn set_grid_key(&mut self, key: &str) {
        self.grid_key = (!key.is_empty()).then(|| Secret(key.to_owned()));
        self.scraper.problem = None;
        self.effects.push(Effect::SaveKeys);
    }

    /// The ID for IGDB, or an empty text to forget the account there. The secret follows.
    /// Remembers the ID until its secret is there too, so that a change that is given up keeps the
    /// old pair. Returns whether the secret is needed.
    pub(crate) fn set_igdb_id(&mut self, id: &str) -> bool {
        self.scraper.igdb_id = (!id.is_empty()).then(|| id.to_owned());
        if id.is_empty() {
            self.igdb = None;
            self.scraper.pass = None;
            self.scraper.problem = None;
            self.effects.push(Effect::SaveKeys);
        }
        !id.is_empty()
    }

    pub(crate) fn set_igdb_secret(&mut self, secret: &str) {
        let Some(user) = self.scraper.igdb_id.take() else { return };
        self.igdb = (!secret.is_empty()).then(|| Account { user, key: secret.to_owned() });
        self.scraper.pass = None;
        self.scraper.problem = None;
        self.effects.push(Effect::SaveKeys);
    }

    /// What the page says about the account at IGDB.
    pub(crate) fn igdb_ready(&self) -> bool {
        self.igdb.as_ref().is_some_and(|igdb| !igdb.key.is_empty())
    }
}

/// Every place on both pages that can be pressed.
pub(crate) fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 12.0, 82.0, 34.0), Spot::Back)];
    if app.panel == Panel::Finds {
        let rows = [Spot::Stills, Spot::Clips, Spot::Medals, Spot::IgdbKey, Spot::GridKey];
        for (row, spot) in rows.into_iter().enumerate() {
            all.push((at(11.0, 141.0 + 27.5 * row as f32, 396.0, 25.5), spot));
        }
        all.push((at(11.0, 314.0, 396.0, 40.0), Spot::Scrape));
        return all;
    }
    for place in 0..app.scraper.picker.offers.len() {
        let (column, row) = ((place % 4) as f32, (place / 4) as f32);
        all.push((at(13.0 + 99.0 * column, 60.0 + 122.0 * row, 95.0, 116.0), Spot::Offer(place)));
    }
    let game = &app.scraper.picker.game;
    if app.finds.get(game).is_some_and(|find| find.cover.is_some()) {
        all.push((at(11.0, 312.0, 396.0, 40.0), Spot::OwnCover));
    }
    all
}

impl App {
    pub(crate) fn ask_key(&mut self, naming: Naming, now: f64) {
        if self.scraper.running {
            return self.say("Stop the search first.", now);
        }
        self.ask_name(naming, String::new(), now);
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
    use Align::{Center, Left, Right};
    let (t, c) = (desk.t, desk.c);
    let at =
        |left: f32, top: f32, w: f32, h: f32| Rect::new(x + left * c, y + top * c, w * c, h * c);
    if app.panel == Panel::Picker {
        return picker(app, p, desk, (x, y), spots);
    }
    p.text(16.0 * c, x + 14.0 * c, y + 35.0 * c, Left, t.ink, "Game art and info");
    let running = app.scraper.running;
    let numbers = if running || app.scraper.done {
        [
            (app.scraper.covers.to_string(), format!("of {} covers found", app.scraper.total)),
            (app.scraper.facts.len().to_string(), "games with new facts".to_owned()),
        ]
    } else {
        [
            match (app.bare(), app.dull()) {
                (0, dull) if dull > 0 => (dull.to_string(), "covers may get sharper".to_owned()),
                (bare, _) => (bare.to_string(), "games without a cover".to_owned()),
            },
            (app.plain().to_string(), "games with more to find".to_owned()),
        ]
    };
    for (index, (number, label)) in numbers.iter().enumerate() {
        let card = at(11.0 + 202.0 * index as f32, 53.0, 194.0, 56.0);
        p.fill(card, 14.0 * c, t.panel);
        p.stroke(card, 14.0 * c, 0.9 * c, t.edge);
        let (middle, _) = card.center();
        p.text(26.0 * c, middle, card.y + 29.0 * c, Center, t.ink, number);
        let line = Rect::new(card.x + 8.0 * c, card.y + 34.0 * c, card.w - 16.0 * c, 18.0 * c);
        p.quiet_fit(11.4 * c, line, Center, t.muted, label);
    }
    let row = at(11.0, 114.0, 396.0, 25.5);
    // The sources lie on one sheet, like the rows of the settings.
    let listed = |spot: &Spot| {
        matches!(spot, Spot::Stills | Spot::Clips | Spot::Medals | Spot::IgdbKey | Spot::GridKey)
    };
    let own: Vec<Rect> =
        spots.iter().filter(|(_, spot)| listed(spot)).map(|(rect, _)| *rect).collect();
    let end = own.iter().map(|rect| rect.y + rect.h).fold(row.y + row.h, f32::max);
    let sheet = Rect { h: end - row.y, ..row };
    p.soft(sheet.offset(0.0, 1.5 * c), 13.0 * c, 6.0 * c, Color::BLACK.alpha(0.12));
    p.fill(sheet, 13.0 * c, t.panel);
    for rect in own {
        let line = Rect::new(rect.x + 37.0 * c, rect.y - 2.0 * c, rect.w - 49.0 * c, 0.8 * c);
        p.fill(line, 0.0, t.edge.alpha(0.5));
    }
    let mark = |p: &mut Painter, rect: Rect, color: u32, icon: &Skin| {
        let side = 20.0 * c;
        let tile = Rect::new(rect.x + 9.0 * c, rect.center().1 - side / 2.0, side, side);
        guide::chip(p, tile, color, icon);
        Rect::new(rect.x + 37.0 * c, rect.y, rect.w - 49.0 * c, rect.h)
    };
    let inside = mark(p, row, GREEN, &data::LINE_GLOBE);
    p.text_fit(13.0 * c, inside, Left, t.ink, "libretro, LaunchBox and more");
    p.quiet_fit(11.4 * c, inside, Right, t.muted, "On, no account needed");
    let text = match (app.scraper.problem, running) {
        (Some(problem), _) => problem.to_owned(),
        (None, true) if app.search_wake(now).is_some() => {
            "A server asked for a short break. The search goes on by itself.".into()
        }
        // Everything else can be through by then, and nothing would move.
        (None, true) if app.scraper.flying.values().all(|task| *task == Task::Book) => {
            "Reading LaunchBox's list of all games, 110 MB. You can leave this page.".into()
        }
        (None, true) => {
            "You can leave this page. The search goes on and waits during games.".into()
        }
        (None, false) if app.scraper.done => app.outcome(),
        (None, false) => "Servers see systems and pictures. Steam, Wikipedia, ArcadeDB and \
             SteamGridDB also see titles. Lists take up to 110 MB."
            .into(),
    };
    let lines = p.fonts.wrap(11.4 * c, &text, 380.0 * c, 2);
    for (index, line) in lines.iter().enumerate() {
        p.quiet(
            11.4 * c,
            x + 209.0 * c,
            y + (289.0 + 12.5 * index as f32) * c,
            Center,
            t.muted,
            line,
        );
    }
    if running || app.scraper.done {
        let bar = at(11.0, 305.5, 396.0, 5.0);
        p.fill(bar, 3.0 * c, t.edge);
        let share = app.scraper.bar.at(now).clamp(0.0, 1.0);
        p.fill(Rect { w: (bar.w * share).max(bar.h), ..bar }, 3.0 * c, t.accent);
    }
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Stills | Spot::Clips | Spot::Medals | Spot::IgdbKey | Spot::GridKey => {
                let chosen = desk.spot == *spot;
                if chosen {
                    desk.ring(p, *rect, 12.0 * c);
                }
                if chosen {
                    p.fill(*rect, 12.0 * c, t.accent);
                }
                let (ink, soft) =
                    if chosen { (t.on_accent, t.on_accent) } else { (t.ink, t.muted) };
                let (color, icon) = match *spot {
                    Spot::Stills => (PINK, &data::LINE_IMAGE),
                    Spot::Clips => (PURPLE, &data::LINE_MEDIA),
                    Spot::Medals => (GREEN, &data::LINE_TROPHY),
                    Spot::IgdbKey => (BLUE, &data::LINE_GAMEPAD),
                    _ => (ORANGE, &data::LINE_STAR),
                };
                let inside = mark(p, *rect, color, icon);
                let room = match *spot {
                    Spot::Stills => Some(("Pictures besides covers", app.prefs.stills)),
                    Spot::Clips => Some(("Videos", app.prefs.clips)),
                    _ => None,
                };
                if let Some((name, size)) = room {
                    p.text_fit(13.0 * c, inside, Left, ink, name);
                    p.text_fit(11.4 * c, inside, Right, soft, &App::room_text(size));
                    continue;
                }
                let (name, on, off) = match *spot {
                    Spot::Medals => ("RetroAchievements", app.signed_in(), "Sign in"),
                    Spot::IgdbKey => ("IGDB", app.igdb_ready(), "Add your free key"),
                    _ => ("SteamGridDB", app.grid_key.is_some(), "Add your free key"),
                };
                p.text_fit(13.0 * c, inside, Left, ink, name);
                let own = if *spot == Spot::Medals { "account" } else { "key" };
                let value = if on { format!("On, with your {own}") } else { off.to_owned() };
                let value = &value;
                p.text_fit(11.4 * c, inside, Right, soft, value);
            }
            Spot::Scrape => {
                let ink = desk.key(p, *rect, *spot, !running);
                let icon = if running { &data::LINE_STOP } else { &data::LINE_IMAGE };
                let label = if running { "Stop" } else { "Find covers and info" };
                let wide = p.fonts.width((15.0 * c).round(), label) + 28.0 * c;
                let left = rect.x + (rect.w - wide) / 2.0;
                desk.icon(p, Rect { x: left, w: 20.0 * c, ..*rect }, icon, 20.0, ink);
                let line = Rect::new(left + 28.0 * c, rect.y, wide, rect.h);
                p.text_fit(15.0 * c, line, Left, ink, label);
            }
            _ => {}
        }
    }
}

fn picker(app: &mut App, p: &mut Painter, desk: &Desk, (x, y): (f32, f32), spots: &[(Rect, Spot)]) {
    use Align::{Center, Left};
    let (t, c) = (desk.t, desk.c);
    p.text(16.0 * c, x + 14.0 * c, y + 35.0 * c, Left, t.ink, "Choose a cover");
    let offers = app.scraper.picker.offers.clone();
    let waits = app.picker_waits();
    if offers.is_empty() {
        let text = match (app.scraper.problem, waits, app.grid_key.is_some()) {
            (Some(problem), ..) => problem,
            (None, true, _) => "Looking for covers",
            (None, false, true) => "Nobody has a cover under this title.",
            (None, false, false) => {
                "Nothing under this title in the free lists. SteamGridDB may have one. Add your key \
                 in Settings, Games, Game art and info."
            }
        };
        for (index, line) in p.fonts.wrap(13.0 * c, text, 330.0 * c, 4).iter().enumerate() {
            let y = y + (170.0 + 18.0 * index as f32) * c;
            p.quiet(13.0 * c, x + 209.0 * c, y, Center, t.muted, line);
        }
    }
    if (1..=4).contains(&offers.len()) {
        let text = match (waits, app.grid_key.is_some()) {
            (true, _) => "Still looking",
            _ if app.scraper.problem.is_some() => app.scraper.problem.unwrap_or_default(),
            (false, true) => "That is all there is under this title.",
            (false, false) => {
                "SteamGridDB has more. Add your free key in Settings, Games, Game art and info."
            }
        };
        for (index, line) in p.fonts.wrap(12.0 * c, text, 330.0 * c, 3).iter().enumerate() {
            let y = y + (232.0 + 17.0 * index as f32) * c;
            p.quiet(12.0 * c, x + 209.0 * c, y, Center, t.muted, line);
        }
    }
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::OwnCover => {
                let ink = desk.key(p, *rect, *spot, false);
                p.text_fit(12.6 * c, *rect, Center, ink, "Back to my own files");
            }
            Spot::Offer(place) => {
                let Some(offer) = offers.get(place) else { continue };
                let chosen = desk.spot == *spot;
                let round = 11.0 * c;
                if chosen {
                    desk.ring(p, *rect, round);
                }
                p.fill(*rect, round, if chosen { t.accent } else { t.panel });
                let art =
                    Rect::new(rect.x + 15.0 * c, rect.y + 6.0 * c, rect.w - 30.0 * c, 88.0 * c);
                let busy = app.scraper.picker.taking == Some(place);
                let key = format!("try:{}:{}", app.scraper.samples, offer.number);
                let uri = app.sample_uri(offer.number);
                let image = app.art.get(&key, || (Source::Uri(uri), None, ART_CELL));
                let art = image.as_ref().map_or(art, |image| standing(art, image));
                p.art(&key, image.as_ref(), art, 7.0 * c, if busy { 0.4 } else { 1.0 });
                let ink = if chosen { t.on_accent } else { t.muted };
                let line =
                    Rect::new(rect.x + 3.0 * c, rect.y + 96.0 * c, rect.w - 6.0 * c, 17.0 * c);
                p.text_fit(9.8 * c, line, Center, ink, if busy { "Loading" } else { offer.from });
            }
            _ => {}
        }
    }
}

/// A place for the whole picture. Boxes are tall, square or wide, and all stand on the same line.
fn standing(place: Rect, image: &Image) -> Rect {
    let (w, h) = (image.width as f32, image.height as f32);
    let fit = (place.w / w).min(place.h / h);
    // A sliver around the edge comes from rounding the small picture, and isn't worth a gap.
    let (w, h) = ((w * fit).max(1.0), (h * fit).max(1.0));
    let (w, h) = if w > place.w * 0.94 && h > place.h * 0.94 { (place.w, place.h) } else { (w, h) };
    Rect::new(place.x + (place.w - w) / 2.0, place.y + place.h - h, w, h)
}

impl App {
    /// Whether the upper screen shows the covers that came in.
    pub(crate) fn shows_finds(&self) -> bool {
        let done = self.scraper.done && !self.scraper.latest.is_empty();
        let explained = matches!(
            self.spot,
            Spot::Stills | Spot::Clips | Spot::Medals | Spot::IgdbKey | Spot::GridKey
        );
        self.panel == Panel::Finds && !explained && (self.scraper.running || done)
    }
}

/// The upper screen during a search: the covers that came in, newest on the right.
pub(crate) fn upper(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let w = p.stage.w;
    let (_, top) = stage::corner(p, u);
    let still = app.prefs.reduced_motion;
    let latest = app.scraper.latest.clone();
    // All of them fit, also next to the lower half.
    let k = (w / (ROW as f32 * 114.0)).min(u);
    let (wide, high, step) = (100.0 * k, 140.0 * k, 114.0 * k);
    let since = latest.last().map_or(1.0, |(_, came)| ((now - came) / 0.4) as f32);
    let glide = if still { 1.0 } else { ease_out(since.clamp(0.0, 1.0)) };
    // Up to five in the middle. Once the row is full, the oldest leaves on the left.
    let first = latest.len().saturating_sub(ROW + 1);
    let row = &latest[first..];
    let full = row.len() > ROW;
    let half = |count: usize| (count.min(ROW) as f32 - 1.0) / 2.0;
    let before = if full { half(ROW) } else { half(row.len()) - 0.5 };
    let from = before + (half(row.len()) - before) * glide;
    let moved = if full { glide } else { 0.0 };
    for (place, (id, _)) in row.iter().enumerate() {
        let Some(index) = app.index_of(id) else { continue };
        let x = (w - wide) / 2.0 + step * (place as f32 - moved - from);
        let shown = match place {
            _ if place + 1 == row.len() => glide,
            0 if full => 1.0 - glide,
            _ => 1.0,
        };
        let rect = Rect::new(x, (top + 76.0) * u, wide, high)
            .offset(0.0, -30.0 * u * if place > 0 { 1.0 - shown } else { 0.0 })
            .scaled(0.8 + 0.2 * shown);
        let Some(cover) = app.cover(index, false) else { continue };
        let rect = standing(rect, &cover);
        p.soft(rect.offset(0.0, 4.0 * u), 12.0 * u, 12.0 * u, t.title.alpha(0.16 * shown));
        p.art(&art::small(id), Some(&cover), rect, 11.0 * u, shown);
    }
    let (head, line) = match latest.last() {
        _ if !app.scraper.running => ("All done".to_owned(), app.outcome()),
        Some((id, _)) => {
            let name = app.index_of(id);
            (name.map_or(String::new(), |index| app.names[index].clone()), "New cover".into())
        }
        None => ("Looking for your games".to_owned(), "This can take a few minutes".into()),
    };
    let y = (top + 262.0) * u;
    let px = draw::TITLE * u;
    let name = p.fonts.fit(px.round(), &head, side_room(p, u, 120.0));
    draw::title(p, t, px, w / 2.0, y, Align::Center, 1.0, &name);
    p.text(16.0 * u, w / 2.0, y + 27.0 * u, Align::Center, t.title.alpha(0.86), &line);
}

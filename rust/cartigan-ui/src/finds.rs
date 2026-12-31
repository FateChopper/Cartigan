//! Finds covers and facts for games online. The public collections come first and need no account:
//! libretro for most systems, two more for PlayStation discs and for Switch and Wii U, and Wikidata
//! for facts. Then come the places in [`crate::sources`], and SteamGridDB once the player entered
//! a key of their own. The first search starts by itself, right after the very first scan. Later
//! ones only start when the player asks.
mod pick;
mod search;
pub(crate) use pick::{draw, spots, upper};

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
use crate::hub;
use crate::paint::{ART_CELL, Align, Painter};
use crate::prefs::NO_LIMIT;
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::sources::{self, Site, TURNS, Turn};
use crate::stage;
use crate::steam;
use crate::theme::Theme;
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

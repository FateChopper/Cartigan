//! State shared by both screens, and everything the player can do to it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use cartigan_core::game::Game;
use cartigan_core::{systems, titles};

use crate::art::{ArtStore, Image, Source};
use crate::audio::Sound;
use crate::avatar::Stance;
use crate::ayn::{Grip, Strip};
use crate::diary::date_text;
use crate::finds::{Finds, Reading, Scraper};
use crate::geometry::Rect;
use crate::hub::BUBBLES;
use crate::kinds::Kind;
use crate::layout::{self, Action, Page};
use crate::media::{FINISHES, die, needs_both_screens};
use crate::mixer::{Fader, Mixer};
use crate::music::{TRACKS, Tune};
use crate::notices::Notices;
use crate::paint::ART_CELL;
use crate::passage::{Page as PageKind, Place, Way};
use crate::power::Power;
use crate::prefs::{
    Arrange, Face, Motion, Prefs, Progress, Quality, Ritual, Session, Sort, VOLUMES,
};
use crate::profile::MAX_NICKNAME;
use crate::rooms::{self, Draft, Music, SWATCHES, Spot};
use crate::scene::Wallpaper;
use crate::stage::Piece;
use crate::steam::{self, Steam};
use crate::text::Fonts;
use crate::theme::{Color, FOLDERS, Theme, ThemeName, theme};
use crate::tones::{Shape, Tones};
use crate::tray::Tray;
use crate::trophies::{Account, PARTS, Secret, State, Trophies};
use crate::tween::Tween;
use crate::typing::{Letters, Typing};
use crate::widgets::Widgets;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Upper = 0,
    Lower = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    X,
    Y,
    L1,
    R1,
    L2,
    R2,
    Start,
    Select,
    /// The right stick, pressed.
    R3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    Down,
    Move,
    Up,
    Cancel,
}

/// Work for the platform.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// A sound and its loudness, from 0 to 1.
    Sound(Sound, f32),
    /// Bring Cartigan to the front of the upper screen, over the game.
    ComeForward,
    /// A short vibration, from 0 to 1.
    Haptic(f32),
    /// If it can't, call [`App::launch_failed`] with the same number.
    Launch {
        launch: u32,
        uri: String,
        system: String,
        player: Option<String>,
        /// What RetroArch should load.
        core: Option<String>,
        both_screens: bool,
        /// The game should still be running, so bring it back instead of starting it over.
        resume: bool,
    },
    /// Check that the game and its emulator are there while the case opens, then call
    /// [`App::checked`]. Nothing starts before that.
    Check {
        launch: u32,
        uri: String,
        system: String,
        player: Option<String>,
    },
    OpenApp(String),
    /// Open an app on the lower screen, below the running game.
    OpenBeside(String),
    /// Open whatever the player uses for this.
    OpenAny(Any),
    SavePrefs,
    PickRomFolder,
    PickEsDeFolder,
    /// Pick one more ROMs folder and keep the others.
    AddRomFolder,
    Rescan,
    ChooseHomeApp,
    /// Write [`App::backup`] to a file that the player picks.
    Backup,
    /// Read a file that the player picks and hand it to [`App::restore`].
    Restore,
    /// Hand the copy from before the last update to [`App::go_back`]. `undo` asks for what that
    /// replaced instead.
    GoBack {
        undo: bool,
    },
    /// Set one of the volumes in [`crate::mixer::Levels`].
    Level {
        stream: usize,
        level: u8,
    },
    /// Open the page of Android where the player allows this.
    Allow(Access),
    /// Tell [`App::set_device`] about the device.
    Device,
    /// Android's brightness, from 1 to 255.
    Light(u8),
    /// Whether that counts for both screens, also when something else changes it.
    SameLight(bool),
    /// Seconds until Android turns the screens off.
    Timeout(u32),
    /// What to do to all sound, then call [`App::toned`]. Without it, everything sounds as usual.
    Tone(Option<Shape>),
    /// Show the widgets here, as parts of the lower screen: left, top, width and height. Without
    /// that, take them away.
    Widgets(Option<[f32; 4]>),
    /// Tell [`App::set_widget_offers`] what the apps have.
    WidgetOffers,
    /// Add the one with this key, or remove one by its place, then call [`App::set_widgets`].
    AddWidget(String),
    RemoveWidget(usize),
    /// Read a file with a correction for headphones and hand it to [`App::set_fit`].
    PickFit,
    /// Write what the device calls its fan, modes and lights to a file that the player picks.
    Report,
    /// Something that Android itself does.
    System(System),
    /// Android's page about an app, or the question whether to remove it.
    AppInfo(String),
    Uninstall(String),
    /// Open or remove a notification. An empty key means all of them.
    Notice {
        key: String,
        open: bool,
    },
    /// Play this from now on, or nothing. Without `seek`, a track that plays already goes on.
    Music {
        tune: Option<Tune>,
        seek: bool,
        /// Nobody asked for it just now, so music of another app goes on.
        polite: bool,
    },
    /// Keep [`App::account`] in a file of its own, or remove the file.
    SaveAccount,
    /// Keep [`App::steam_kept`] in a file of its own, or remove the file.
    SaveSteam,
    /// Ask retroachievements.org or Steam, then call [`App::answered`] with the same numbers.
    Ask {
        round: u32,
        part: usize,
        url: Secret,
    },
    /// Get this address and call [`App::fetched`] with the same number. The key goes along in the
    /// header, to SteamGridDB only. With a file, the answer is a picture for the art folder.
    Fetch {
        id: u32,
        url: String,
        key: Option<Secret>,
        reading: Reading,
        file: Option<String>,
    },
    /// Write down [`App::finds`].
    SaveFinds,
    /// Remove these files from the art folder.
    DropArt(Vec<String>),
    /// Keep [`App::grid_key`] in a file of its own, or remove the file.
    SaveGridKey,
    /// Type what is on the clipboard with [`App::paste`].
    Paste,
    /// Count the pages of a manual, then call [`App::manual_opened`].
    OpenManual(String),
}

/// What Android only gives after the player turned it on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Notices,
    /// The AYN button.
    Ayn,
    /// The keyboard in other apps.
    Keys,
    /// Brightness and the time until the screens turn off.
    Change,
}

/// Things that Android does for the strip of the AYN button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    Wifi,
    Bluetooth,
    Screenshot,
    Recents,
    Sleep,
}

/// Things that some other app does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Any {
    Browser,
    /// The RetroAchievements website.
    Achievements,
    /// Where corrections for headphones come from.
    AutoEq,
    /// Where Steam gives the player a key of their own.
    SteamKey,
    DeviceSettings,
    BatterySaver,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppEntry {
    pub package: String,
    pub label: String,
    /// It plays music or videos.
    pub media: bool,
    /// What it says it is, as Android numbers it. -1 for nothing.
    pub category: i32,
    /// It came with the device, so it can't be removed.
    pub built_in: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// The folders.
    Home,
    /// An open folder of games.
    Collection,
    /// An open folder of apps.
    Apps,
    Search,
    Settings,
}

impl Tab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Collection => "Collection",
            Self::Apps => "Apps",
            Self::Search => "Search",
            Self::Settings => "Settings",
        }
    }
}

/// A button in the bar at the bottom of the lower screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dock {
    Quick,
    Keyboard,
    Profile,
    Music,
    Browser,
    Trophies,
    /// The player's Steam library and friends.
    Steam,
    Settings,
    /// What was played, and when.
    Activity,
    /// Notifications of other apps.
    Notices,
    /// The cartridges that were played last.
    Tray,
    /// Three games that wait for the player.
    Pull,
    /// Battery, light and sleep.
    Power,
    /// Widgets of other apps.
    Widgets,
    /// One kind of apps, or `None` for all.
    Kind(Option<Kind>),
}

impl Dock {
    pub fn label(self) -> &'static str {
        match self {
            Self::Tray => "Recent games",
            Self::Pull => "Pull one",
            Self::Quick => "Quick controls",
            Self::Keyboard => "Search",
            Self::Profile => "Avatar",
            Self::Music => "Music",
            Self::Browser => "Web",
            Self::Trophies => "Trophies",
            Self::Steam => "Steam",
            Self::Settings => "Settings",
            Self::Activity => "Activity log",
            Self::Power => "Battery",
            Self::Widgets => "Widgets",
            Self::Notices => "Notifications",
            Self::Kind(kind) => kind.map_or("All apps", Kind::label),
        }
    }
}

/// A card with a short list, over the lower screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Quick,
    /// About the chosen folder.
    Folder,
    /// Every folder, to go straight to another one.
    Folders,
    Profile,
    Trophies,
    Steam,
    /// The widgets that apps offer, and those on the page.
    WidgetAdd,
    WidgetEdit,
    /// A correction for headphones.
    Fit,
    /// Apps for the lower screen while a game runs.
    Beside,
    /// About the chosen app.
    App,
    /// Everything that can open a system's games, or one of them.
    Runs,
    /// Battery, light and sleep.
    Power,
    /// What Android lets Cartigan do.
    Access,
}

/// An emulator and its core, each by itself.
fn apart(choice: Option<String>) -> (Option<String>, Option<String>) {
    let Some(choice) = choice else { return (None, None) };
    let (package, core) = systems::split(&choice);
    (Some(package.to_owned()), core.map(str::to_owned))
}

/// Whether a file is a game that Peanuts Native prepared for itself.
fn is_prepared(game: &Game) -> bool {
    let path = game.path.to_ascii_lowercase();
    path.ends_with(".nup") || path.ends_with(".nutshell")
}

/// Puts the games of Peanuts Native among the Switch games. One that is there as a file of its own
/// too shows up once. The first answer says where its prepared version is, by the id that stays,
/// and the second which id each one that left had.
fn pair_prepared(games: &mut Vec<Game>) -> (BTreeMap<String, String>, Vec<(String, String)>) {
    let title = |game: &Game| titles::key(&titles::clean(&display_name(game)));
    // How often each title is there, among the files and among the prepared games.
    let mut counts: BTreeMap<(bool, String), usize> = BTreeMap::new();
    let mut files = Vec::new();
    for game in games.iter() {
        let prepared = is_prepared(game);
        if prepared || game.system == "Switch" {
            *counts.entry((prepared, title(game))).or_default() += 1;
        }
        if !prepared && game.system == "Switch" {
            files.push((titles::switch_id(&game.path), title(game), game.id.clone()));
        }
    }
    let twin = |game: &Game| {
        let (id, title) = (titles::switch_id(&game.path), title(game));
        if id.is_some()
            && let Some((.., file)) = files.iter().find(|(other, ..)| *other == id)
        {
            return Some(file.clone());
        }
        // Without a number on both sides, the title decides, if it can only mean one game.
        let once = |prepared| counts.get(&(prepared, title.clone())) == Some(&1);
        if title.is_empty() || !once(true) || !once(false) {
            return None;
        }
        let (other, _, file) = files.iter().find(|(_, name, _)| *name == title)?;
        (id.is_none() || other.is_none()).then(|| file.clone())
    };
    let (mut pairs, mut left) = (BTreeMap::new(), Vec::new());
    games.retain_mut(|game| {
        if !is_prepared(game) {
            return true;
        }
        game.system = "Switch".into();
        let Some(file) = twin(game) else { return true };
        left.push((game.id.clone(), file.clone()));
        pairs.insert(file, game.uri.clone());
        false
    });
    (pairs, left)
}

/// One of the discs in a case.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Disc {
    /// What its file would be called if it was alone.
    id: String,
    uri: String,
    number: usize,
}

/// The discs of each game that has more than one, in order.
type Discs = BTreeMap<String, Vec<Disc>>;

/// Puts the discs of a game in one case, if no playlist did that already. The first disc stays, and
/// the second answer says which id each one that left had, and the one it belongs to now.
fn stack_discs(games: &mut Vec<Game>) -> (Discs, Vec<(String, String)>) {
    let mut cases: BTreeMap<(String, String), Vec<(usize, usize)>> = BTreeMap::new();
    for (index, game) in games.iter().enumerate() {
        if let Some((number, rest)) = titles::disc_of(&game.path) {
            cases.entry((game.system.clone(), rest)).or_default().push((number, index));
        }
    }
    let (mut discs, mut left) = (Discs::new(), Vec::new());
    for case in cases.values_mut() {
        case.sort_unstable();
        // Two files with one number are two versions, and nobody can tell which belong together.
        if case.len() < 2 || case.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            continue;
        }
        let first = games[case[0].1].id.clone();
        let others = case[1..].iter().map(|(_, index)| (games[*index].id.clone(), first.clone()));
        left.extend(others);
        games[case[0].1].disc_count = Some(case.len());
        let disc = |(number, index): &(usize, usize)| {
            let Game { id, uri, .. } = &games[*index];
            Disc { id: id.clone(), uri: uri.clone(), number: *number }
        };
        discs.insert(first, case.iter().map(disc).collect());
    }
    let gone: BTreeSet<&String> = left.iter().map(|(from, _)| from).collect();
    games.retain(|game| !gone.contains(&game.id));
    (discs, left)
}

/// Groups of settings.
pub const SETTINGS: [(&str, &str); 5] = [
    ("Home", "Appearance and layout"),
    ("Games", "Library and launch"),
    ("Device", "Sound, touch and screens"),
    ("Apps", "Emulators"),
    ("System", "This device, choices and notes"),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum View {
    Tab(Tab),
    Inspect,
    Manual {
        page: usize,
        count: usize,
    },
    Ritual {
        start: f64,
    },
    /// A game is on the upper screen.
    Playing,
    /// Home was pressed during a game. The game is still in the console.
    Paused,
}

/// A page over the lower screen, opened from a game that is taken out or in the console.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Closed,
    Notes {
        writing: bool,
    },
    /// Which shelves the game stands on.
    Shelves,
    /// Typing a name, for whatever [`Naming`] says.
    Name,
    Menu(Menu),
    /// The avatar studio.
    Passport,
    /// The music room.
    Music,
    /// Color and cover of the chosen folder.
    Studio,
    /// A game for the front of the chosen folder.
    Covers,
    /// What was played, and when.
    Activity,
    /// Everything else, behind Menu.
    Hub,
    /// Recent cartridges, and a few that wait for the player.
    Tray,
    /// Widgets of other apps.
    Widgets,
    /// Every volume.
    Mixer,
    /// Ten bands for all sound.
    Equalizer,
    /// Notifications of other apps.
    Notices,
    /// The search for covers and facts.
    Finds,
    /// Covers to choose from for one game.
    Picker,
    /// The tour of both screens.
    Guide,
    /// The track that plays in the chosen folder.
    FolderMusic,
    /// The manual, while the game has the upper screen.
    Manual {
        page: usize,
        count: usize,
    },
}

/// What the text on the page with the keyboard is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Naming {
    /// A new shelf.
    Shelf,
    Folder,
    Nickname,
    /// A folder color, like in a drawing program.
    Color,
    /// The RetroAchievements account.
    User,
    Key,
    /// The key for SteamGridDB.
    GridKey,
    /// The Steam account.
    SteamUser,
    SteamKey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    All,
    Favorites,
    /// The games played last.
    Recent,
    /// Apps that play music or videos.
    Media,
    /// How far the player got.
    Progress(Progress),
    /// A group that the player made.
    Shelf(String),
    System(String),
    /// Every app.
    Android,
    Search,
}

/// What a closed folder shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Folder {
    pub count: usize,
    /// The games that stick out when it is chosen, by index. In a folder of apps, the apps.
    pub inside: Vec<usize>,
    pub color: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    Quality,
    Wear,
    Theme,
    Wallpaper,
    Waves,
    ShowRate,
    Columns,
    /// How the first page looks.
    Face,
    Ritual,
    /// The media volume. A opens the page with all of them.
    Mixer,
    /// The order of the letters on the keyboard.
    Letters,
    MusicOn,
    Clicks,
    Sounds,
    Haptics,
    Motion,
    ReducedMotion,
    Saver,
    Dim,
    Swap,
    RomFolder,
    AddRomFolder,
    EsDeFolder,
    Rescan,
    /// Covers and facts from the internet.
    Scrape,
    HomeApp,
    Backup,
    Restore,
    /// To the copy from before the last update, or away from it again.
    GoBack,
    Player(String),
    /// One of the choices for it. Nothing means that Cartigan picks.
    Runs(Option<String>),
    FolderName,
    FolderStudio,
    FolderMusic,
    FolderSort,
    FolderView,
    /// How the folders without a choice of their own open.
    Arrange,
    MusicRoom,
    SignIn,
    SignOut,
    Refresh,
    /// Move the chosen folder toward the front or the back.
    FolderEarlier,
    FolderLater,
    /// Go to a folder by its place.
    Folder(usize),
    AllApps,
    AllSettings,
    DeviceSettings,
    /// The tour of both screens.
    Guide,
    Achievements,
    /// Whether the AYN button belongs to Cartigan.
    Ayn,
    OpenApp,
    AppInfo,
    Uninstall,
    /// Battery, light and sleep, and what is on that page.
    Power,
    Light,
    LowerLight,
    /// Both screens at one brightness.
    SameLight,
    Timeout,
    SleepNow,
    BatterySaver,
    Equalizer,
    /// What Android lets Cartigan do, and what is on that page.
    Access,
    MayChange,
    MayRead,
    /// The keyboard in other apps.
    Keys,
    Report,
    /// A widget that an app offers, and one on the page, by their places.
    WidgetAdd(usize),
    WidgetRemove(usize),
    /// A correction for headphones, and what is on that page.
    FitOpen,
    FitSite,
    FitRemove,
    /// An app for the lower screen, by its place among all of them.
    Beside(usize),
    /// The Steam library, and what is on that page.
    SteamLibrary,
    SteamSignIn,
    SteamSignOut,
    SteamRefresh,
    SteamSite,
    /// Someone on Steam, and what they are doing.
    Friend(String, String),
    /// Something to read, with nothing to change.
    Fact(&'static str, String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Play,
    Flip,
    Finish,
    Favorite,
    Shelves,
    Notes,
    Cover,
    Runs,
    Manual,
    /// Which disc of the game goes in.
    Disc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayTool {
    Resume,
    Browse,
    /// To the tray of recent cartridges.
    Swap,
    Volume,
    Manual,
    Notes,
    /// Another app on the lower screen.
    Beside,
    Dim,
    Eject,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryState {
    /// Nobody has picked a folder yet.
    Missing,
    Scanning,
    Ready,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    /// Such as "3:13 PM".
    pub clock: String,
    /// Such as "Thu, Dec 24".
    pub date: String,
    pub battery: Option<u8>,
    pub charging: bool,
    /// Days since January 1, 1970, and minutes since midnight, where the player is.
    pub day: i64,
    pub minute: u32,
}

/// A game on its way into the console. It starts once the ritual is over and the platform found
/// the file and the emulator.
struct Pending {
    launch: u32,
    id: String,
    player: Option<String>,
    checked: bool,
    due: bool,
    /// When to stop waiting for the check.
    until: f64,
}

/// The lists on the lower screen that a finger can move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum List {
    Folders,
    Games,
    Apps,
    Rows,
}

struct Drag {
    x: f32,
    y: f32,
    last: (f32, f32),
    time: f64,
    velocity: f32,
    moved: bool,
    action: Option<Action>,
}

/// Seconds without input before the Now Playing panel dims.
const DIM_AFTER: f64 = 8.0;
/// The same while a page is open on it, because reading takes longer.
const DIM_READING: f64 = 120.0;
/// Both lists in one: the first in its order, and what only the second has behind its neighbor there.
fn joined(first: &[String], second: &[String]) -> Vec<String> {
    let mut all = first.to_vec();
    let mut at = 0;
    for key in second {
        if let Some(place) = all.iter().position(|k| k == key) {
            at = place + 1;
        } else {
            all.insert(at, key.clone());
            at += 1;
        }
    }
    all
}

/// Seconds that the screen saver shows each game.
const SAVER_EACH: f64 = 12.0;
const MAX_NOTE: usize = 2000;
const MAX_SHELVES: usize = 40;
const MAX_SHELF_NAME: usize = 20;
const MAX_FOLDER_NAME: usize = 32;
/// Characters of an account name or key.
const MAX_KEY: usize = 64;
/// ROMs folders that Cartigan reads.
pub const MAX_ROM_FOLDERS: usize = 4;
/// How long a game takes to go from the upper screen into the slot at the hinge.
pub(crate) const RITUAL_FULL: f32 = 1.1;
/// Where the quick insert joins the full one: the game faces the player.
pub(crate) const RITUAL_INSERT: f32 = 0.4;
const RITUAL_SOUNDS: [(f32, Sound); 2] = [(0.86, Sound::Insert), (1.02, Sound::PowerOn)];
/// Seconds for a folder to open and to close.
/// How long A must be held to eject a paused game.
const HOLD: f64 = 0.65;
/// How long the game takes to come out of the slot.
pub(crate) const EJECT: f64 = 0.6;
/// Seconds that a card may take to answer before the game goes back in its case.
const PATIENCE: f64 = 10.0;
/// Seconds in which a second press swaps the inserted game for another one.
const SWAP: f64 = 6.0;
/// Games in the Recent folder.
const RECENT: usize = 12;

pub struct App {
    pub prefs: Prefs,
    pub status: Status,
    pub library: LibraryState,
    pub apps: Vec<AppEntry>,
    /// Installed packages, to offer emulators that exist.
    pub installed: std::collections::HashSet<String>,
    /// Names of the chosen ROMs folders and ES-DE folder.
    pub folders: [Vec<String>; 2],
    pub art: ArtStore,
    pub fonts: Fonts,
    pub(crate) games: Vec<Game>,
    pub(crate) names: Vec<String>,
    pub(crate) keys: Vec<String>,
    pub(crate) filters: Vec<Filter>,
    pub(crate) filter: usize,
    /// What each filter looks like as a folder.
    pub(crate) closed: Vec<Folder>,
    /// Indexes into `games` that match the filter.
    pub(crate) shown: Vec<usize>,
    pub(crate) selected: usize,
    pub(crate) view: View,
    /// A folder is open, or was before the page that is showing now.
    pub(crate) inside: bool,
    pub(crate) panel: Panel,
    pub(crate) panel_row: usize,
    pub(crate) typing: Typing,
    pub(crate) mixer: Mixer,
    pub(crate) tones: Tones,
    pub(crate) power: Power,
    pub(crate) notices: Notices,
    pub(crate) strip: Strip,
    /// The page of the tour.
    pub(crate) guide: usize,
    /// What the upper screen explains, and since when.
    pub(crate) explained: (String, f64),
    /// The name of a new shelf while it is typed.
    pub(crate) draft: String,
    pub(crate) naming: Naming,
    /// What is chosen on a page of [`rooms`].
    pub(crate) spot: Spot,
    pub(crate) music: Music,
    /// All, favorites or the playlist.
    pub(crate) music_shelf: usize,
    pub(crate) cover_page: usize,
    pub(crate) draft_folder: Draft,
    /// The open page of the avatar maker, and how close the upper screen is to the face.
    pub(crate) maker: usize,
    pub(crate) closeup: Tween,
    pub(crate) look_changed: f64,
    /// How far a finger went sideways since it last chose a game.
    swipe: f32,
    /// The time of the last call that had one.
    clock: f64,
    /// The RetroAchievements account. Not part of the choices, so no backup has it.
    pub account: Option<Account>,
    /// The player's own key for SteamGridDB. Not part of the choices either.
    pub grid_key: Option<Secret>,
    /// The day of the copy from before the last update, if there is one.
    pub kept: Option<i64>,
    /// That copy is back, and what it replaced is still there.
    pub returned: bool,
    /// What was found online, by game.
    pub finds: Finds,
    /// Where the pictures are, as an address that ends in a slash.
    pub art_root: String,
    pub(crate) scraper: Scraper,
    pub(crate) trophies: Trophies,
    pub(crate) steam: Steam,
    pub(crate) widgets: Widgets,
    /// What the scan of the folders found. The library has the player's Steam games too.
    scanned: Vec<Game>,
    /// Answers to older questions are late.
    round: u32,
    /// The game whose manual was asked for.
    reading: Option<String>,
    /// How far the open manual page reaches past the screen, in pixels.
    pub(crate) page_overflow: f32,
    away: bool,
    /// When the screen saver started.
    pub(crate) saver: Option<f64>,
    /// The bar at the bottom has focus instead of the page above it.
    pub(crate) dock: Option<usize>,
    /// Where the frame around the choice comes from, and how far it has got.
    pub(crate) glide_from: usize,
    pub(crate) glide: Tween,
    /// What stands on the upper screen, what stood there before, and since when.
    pub(crate) piece: Piece,
    pub(crate) before: Option<Piece>,
    pub(crate) changed: f64,
    /// Folders and games follow each other on a belt. This is how far it has come, in pieces.
    pub(crate) belt: Tween,
    /// Swaps with every game, so the one that leaves keeps its picture.
    pub(crate) other_slot: bool,
    /// Which way the newest piece came from.
    pub(crate) forward: bool,
    /// The scroll position of the folders while one of them is open.
    /// Where the list of the folders is.
    pub(crate) rail: Tween,
    pub(crate) mark: Tween,
    pub(crate) focus: Tween,
    /// When other games came in.
    pub(crate) swapped: f64,
    pub(crate) touched: Option<crate::hub::Touched>,
    /// The list that the last finger moved.
    list: Option<List>,
    pub(crate) settings_tab: usize,
    pub(crate) app_selected: usize,
    pub(crate) row_selected: usize,
    pub(crate) tool_selected: usize,
    pub(crate) play_selected: usize,
    pub(crate) setup_selected: usize,
    pub query: String,
    pub(crate) key: (usize, usize),
    pub(crate) scroll: Tween,
    pub(crate) page_scroll: Tween,
    /// The apps have a place of their own, because settings and menus open over them.
    pub(crate) app_scroll: Tween,
    /// The bubble that had the buttons when a finger came down.
    left_dock: Option<usize>,
    /// The kind of apps that shows.
    pub(crate) app_kind: Option<Kind>,
    /// The kind of each app.
    pub(crate) kinds: Vec<Kind>,
    pub(crate) lift: Tween,
    /// How far a sheet still has to come in, from 1 to 0.
    sheet: Tween,
    pub(crate) yaw: Tween,
    pub(crate) pitch: Tween,
    pub(crate) last_input: f64,
    pub(crate) toast: Option<(String, f64)>,
    /// When the light last changed, and its color.
    pub(crate) mood: (f64, Color),
    /// What Peanuts Native prepared for a Switch game, by the game's id.
    prepared: BTreeMap<String, String>,
    /// What the open list of emulators is about: a system, or one game of it.
    pub(crate) runs: (String, Option<String>),
    sizes: [(f32, f32); 2],
    /// What each screen showed last, and how it gets from there to the next page.
    pub(crate) places: [Option<Place>; 2],
    pub(crate) passages: [Option<(f64, Way)>; 2],
    /// What was pressed last, and what each open page came from.
    pub(crate) source: Rect,
    pub(crate) origins: Vec<(PageKind, Rect)>,
    /// The place of the last card, and what it came from.
    pub(crate) last_card: (Rect, Rect),
    /// Where the mark on the groups of settings is.
    pub(crate) group_mark: Tween,
    /// When a folder was opened last.
    opened: f64,
    /// The page that the chosen row is on, and where the frame around it is.
    pub(crate) pointer: (Option<Place>, Tween),
    pub(crate) shade: [Tween; 3],
    pub(crate) ring: (Tween, Tween),
    /// The pose that the character comes from, and how far it is.
    pub(crate) stance: (Stance, Tween),
    /// The activity log: the chosen line, the first one that shows, weeks back, and since when it
    /// shows that.
    pub(crate) log_line: usize,
    pub(crate) log_top: usize,
    pub(crate) log_week: i64,
    pub(crate) log_since: f64,
    /// How much of each day was the game before this one, and since when it is another.
    pub(crate) log_from: [f32; 7],
    pub(crate) log_moved: f64,
    /// When A went down last.
    pub(crate) pressed: f64,
    /// Frames per second and missed refreshes of each screen.
    pub rates: [(u32, u32); 2],
    /// How long the best quality takes: when the last picture of a movement was drawn on each
    /// screen, how many there were, and their seconds together.
    strain: [(Option<f64>, u32, f64); 2],
    pub(crate) tray: Tray,
    /// Every disc of the games that have more than one file.
    discs: Discs,
    /// Entries that went into another one at the last scan, from Peanuts Native and other discs.
    joined: [Vec<(String, String)>; 3],
    /// The player knows that it is slow here.
    warned: bool,
    /// When A went down on a paused game.
    pub(crate) hold: Option<f64>,
    /// When a paused game started to come out.
    pub(crate) eject: Option<f64>,
    ritual_sound: usize,
    ritual_quick: bool,
    pending: Option<Pending>,
    /// Number of the latest attempt to start or resume a game. Answers about older ones are late.
    launch: u32,
    /// That attempt resumes the game in the console.
    resuming: bool,
    /// The platform handed that attempt to the emulator.
    begun: bool,
    /// The game that the latest one replaced. It goes back in if the new one doesn't start.
    replaced: Option<Session>,
    /// The game that a second press puts in the console, and until when.
    swap: Option<(String, f64)>,
    pub(crate) apps_ready: bool,
    /// Changes with every restart of the device, because the clock starts over.
    boot: i64,
    pub(crate) asleep: bool,
    drag: Option<Drag>,
    pub(crate) effects: Vec<Effect>,
    pub(crate) active_until: [f64; 2],
    pub(crate) revision: u64,
}

/// The largest a cover gets: enough for a cartridge that fills a 4K screen.
const LARGE: (u32, u32) = (1408, 2048);
/// The same while the screen's own pixels are drawn. It takes a quarter of the memory.
const LARGE_SMOOTH: (u32, u32) = (704, 1024);

impl App {
    pub fn new(prefs: Prefs, fonts: Fonts) -> Self {
        let mut music = Music::default();
        music.on = prefs.music_on;
        Self {
            prefs,
            status: Status::default(),
            library: LibraryState::Missing,
            apps: Vec::new(),
            installed: Default::default(),
            folders: Default::default(),
            art: ArtStore::default(),
            fonts,
            games: Vec::new(),
            names: Vec::new(),
            keys: Vec::new(),
            filters: vec![Filter::All],
            filter: 0,
            closed: vec![Folder::default()],
            shown: Vec::new(),
            selected: 0,
            view: View::Tab(Tab::Home),
            inside: false,
            panel: Panel::Closed,
            panel_row: 0,
            typing: Typing::default(),
            mixer: Mixer::default(),
            tones: Tones::default(),
            power: Power::default(),
            notices: Notices::default(),
            strip: Strip::default(),
            draft: String::new(),
            naming: Naming::Shelf,
            spot: Spot::Back,
            music,
            music_shelf: 0,
            cover_page: 0,
            draft_folder: Draft::default(),
            maker: 0,
            closeup: Tween::still(0.0),
            look_changed: f64::NEG_INFINITY,
            swipe: 0.0,
            clock: 0.0,
            account: None,
            kept: None,
            returned: false,
            grid_key: None,
            finds: Finds::new(),
            art_root: String::new(),
            scraper: Scraper::default(),
            trophies: Trophies::default(),
            steam: Steam::default(),
            widgets: Widgets::default(),
            scanned: Vec::new(),
            round: 0,
            reading: None,
            page_overflow: 0.0,
            away: false,
            saver: None,
            dock: None,
            glide_from: 0,
            glide: Tween::still(1.0),
            piece: Piece::Nothing,
            before: None,
            changed: f64::MIN,
            belt: Tween::still(0.0),
            other_slot: false,
            forward: true,
            rail: Tween::still(0.0),
            mark: Tween::still(0.0),
            focus: Tween::still(0.0),
            swapped: f64::MIN,
            touched: None,
            list: None,
            settings_tab: 0,
            app_selected: 0,
            row_selected: 0,
            tool_selected: 0,
            play_selected: 0,
            setup_selected: 0,
            query: String::new(),
            key: (1, 0),
            scroll: Tween::still(0.0),
            page_scroll: Tween::still(0.0),
            app_scroll: Tween::still(0.0),
            left_dock: None,
            app_kind: None,
            kinds: Vec::new(),
            lift: Tween::still(1.0),
            sheet: Tween::still(0.0),
            yaw: Tween::still(0.0),
            pitch: Tween::still(0.0),
            last_input: 0.0,
            toast: None,
            mood: (0.0, Color::WHITE),
            prepared: BTreeMap::new(),
            runs: Default::default(),
            sizes: [(1920.0, 1080.0), (1240.0, 1080.0)],
            places: [None; 2],
            passages: [None; 2],
            source: Rect::default(),
            origins: Vec::new(),
            last_card: Default::default(),
            group_mark: Tween::still(0.0),
            opened: f64::MIN,
            pointer: (None, Tween::still(0.0)),
            shade: Color::hex(FOLDERS[0].1).0[..3]
                .try_into()
                .map_or([Tween::still(0.0); 3], |c: [f32; 3]| c.map(Tween::still)),
            stance: (Stance::default(), Tween::still(1.0)),
            ring: (Tween::still(0.0), Tween::still(0.0)),
            log_line: 0,
            log_top: 0,
            log_week: 0,
            log_since: f64::MIN,
            log_from: [0.0; 7],
            log_moved: f64::MIN,
            guide: 0,
            explained: (String::new(), f64::MIN),
            pressed: f64::MIN,
            rates: [(0, 0); 2],
            strain: Default::default(),
            tray: Tray::default(),
            discs: Discs::new(),
            joined: Default::default(),
            warned: false,
            hold: None,
            eject: None,
            ritual_sound: 0,
            ritual_quick: false,
            pending: None,
            launch: 0,
            resuming: false,
            begun: false,
            replaced: None,
            swap: None,
            apps_ready: false,
            boot: 0,
            asleep: false,
            drag: None,
            effects: Vec::new(),
            active_until: [0.0; 2],
            revision: 0,
        }
    }

    pub fn theme(&self) -> Theme {
        theme(self.prefs.theme)
    }
    pub fn view(&self) -> View {
        self.view
    }
    /// There is nothing to play yet, so the home page asks for the folders.
    pub(crate) fn needs_setup(&self) -> bool {
        self.games.is_empty()
    }
    /// Where the way back leads: the open folder, or the folders.
    pub(crate) fn page(&self) -> View {
        let apps = matches!(self.filters[self.filter], Filter::Media | Filter::Android);
        View::Tab(match (self.inside, apps) {
            (false, _) => Tab::Home,
            (true, false) => Tab::Collection,
            (true, true) => Tab::Apps,
        })
    }
    pub fn panel(&self) -> Panel {
        self.panel
    }
    pub fn size(&self, screen: Screen) -> (f32, f32) {
        self.sizes[screen as usize]
    }
    pub fn games(&self) -> &[Game] {
        &self.games
    }
    pub fn game(&self) -> Option<&Game> {
        self.shown.get(self.selected).map(|index| &self.games[*index])
    }
    pub fn game_name(&self) -> &str {
        self.shown.get(self.selected).map_or("", |index| &self.names[*index])
    }
    pub fn shown_count(&self) -> usize {
        self.shown.len()
    }
    pub fn toast(&self) -> Option<&str> {
        self.toast.as_ref().map(|(text, _)| text.as_str())
    }
    pub fn is_favorite(&self, id: &str) -> bool {
        self.prefs.favorites.contains(id)
    }

    /// Takes the work that piled up since the last call.
    pub fn take_effects(&mut self) -> Vec<Effect> {
        // Whatever changed the choices, the sound follows.
        self.sync_tone();
        self.sync_widgets();
        self.sync_light();
        std::mem::take(&mut self.effects)
    }

    /// Changes whenever something other than time changed what the screens show.
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn touch_state(&mut self) {
        self.revision += 1;
    }

    /// When a screen must be drawn again if nothing else happens. `now` or earlier means the next
    /// frame. A still screen costs nothing.
    pub fn next_frame(&self, screen: Screen, now: f64) -> Option<f64> {
        if self.asleep {
            return None;
        }
        if now < self.active_until[screen as usize] || self.is_erasing() || self.is_holding_volume()
        {
            return Some(now);
        }
        if let Some(since) = self.saver {
            if screen == Screen::Lower {
                return None;
            }
            let next = SAVER_EACH - (now - since).max(0.0) % SAVER_EACH;
            // Half the usual pace is plenty for a slow turn.
            return Some(now + if self.prefs.reduced_motion { next } else { 1.0 / 60.0 });
        }
        if self.moving(screen) {
            return Some(now);
        }
        let mut wake: Option<f64> = None;
        let mut at = |time: f64| {
            if time > now {
                wake = Some(wake.map_or(time, |w| w.min(time)));
            }
        };
        if let Some(pending) = &self.pending {
            at(pending.until);
        }
        for (_, until) in self.toast.iter().chain(&self.swap) {
            at(*until);
        }
        if self.view == View::Playing {
            let played = self.session_seconds(now);
            if self.dim(now) < 1.0 {
                if self.prefs.dim_while_playing {
                    at(self.last_input + self.dim_after());
                }
                at(now + 1.0 - played.fract());
            } else if !self.prefs.black_when_dim {
                at(now + 60.0 - played % 60.0);
            }
        }
        if let Some(time) = self.saver_at() {
            at(time);
        }
        if let Some(time) = self.music_wake(now) {
            at(time);
        }
        if let Some(time) = self.device_wake() {
            at(time);
        }
        wake
    }

    /// Whether something on a screen never stops: the waves, or the game that turns.
    pub(crate) fn is_away(&self) -> bool {
        self.away
    }

    fn moving(&self, screen: Screen) -> bool {
        if self.away || self.prefs.reduced_motion {
            return false;
        }
        let pages = matches!(self.view, View::Tab(_) | View::Inspect | View::Paused);
        match screen {
            Screen::Upper => pages && (self.prefs.waves || self.prefs.motion != Motion::Still),
            Screen::Lower => {
                let open = matches!(self.view, View::Tab(Tab::Home | Tab::Collection | Tab::Apps));
                open && self.panel == Panel::Closed && self.prefs.waves
            }
        }
    }

    /// When the screen saver starts if nothing happens until then.
    fn saver_at(&self) -> Option<f64> {
        let resting = matches!(self.view, View::Tab(_) | View::Inspect | View::Paused)
            && self.panel == Panel::Closed
            && !self.away
            && self.toast.is_none()
            && self.hold.is_none()
            && self.eject.is_none()
            && self.library != LibraryState::Scanning;
        let after = 60.0 * f64::from(self.prefs.saver_minutes);
        (resting && after > 0.0 && !self.games.is_empty()).then_some(self.last_input + after)
    }

    /// The game that the screen saver shows, and for how many seconds it has been there.
    pub(crate) fn saver_game(&self, now: f64) -> Option<(usize, f32)> {
        let time = (now - self.saver?).max(0.0);
        // A folder of apps has no games to show, so all of them take turns.
        let all: Vec<usize>;
        let games = if self.shown.is_empty() {
            all = (0..self.games.len()).collect();
            &all
        } else {
            &self.shown
        };
        let count = games.len();
        // A stride that visits every game before it repeats one.
        let stride = [7, 5, 3].into_iter().find(|n| count % n != 0).unwrap_or(1);
        let place =
            (self.selected + (time / SAVER_EACH) as usize % count.max(1) * stride) % count.max(1);
        Some((*games.get(place)?, (time % SAVER_EACH) as f32))
    }

    /// Notes that the player is here. Returns whether that only woke a dark screen.
    pub(crate) fn wake(&mut self, now: f64) -> bool {
        let dark = self.dim(now) >= 1.0 || self.saver.is_some();
        self.last_input = now;
        if self.saver.take().is_some() {
            self.show(now);
        } else if dark {
            self.animate(now, 0.05);
        }
        dark
    }

    pub(crate) fn animate(&mut self, now: f64, seconds: f64) {
        self.revision += 1;
        for until in &mut self.active_until {
            *until = until.max(now + seconds);
        }
    }
    /// Keeps one screen drawing. The other one has nothing new to show.
    pub(crate) fn animate_screen(&mut self, screen: Screen, now: f64, seconds: f64) {
        let until = &mut self.active_until[screen as usize];
        *until = until.max(now + seconds);
    }
    fn animate_upper(&mut self, now: f64, seconds: f64) {
        self.revision += 1;
        self.active_until[0] = self.active_until[0].max(now + seconds);
    }
    pub(crate) fn seconds(&self, seconds: f64) -> f64 {
        if self.prefs.reduced_motion { 0.0 } else { seconds }
    }
    pub(crate) fn sound(&mut self, sound: Sound) {
        if self.prefs.volume > 0 {
            let loudness = f32::from(self.prefs.volume) / f32::from(VOLUMES);
            self.effects.push(Effect::Sound(sound, loudness * loudness));
        }
    }
    pub(crate) fn haptic(&mut self, strength: f32) {
        if self.prefs.haptics {
            self.effects.push(Effect::Haptic(strength));
        }
    }
    pub(crate) fn save(&mut self) {
        self.effects.push(Effect::SavePrefs);
    }
    pub fn say(&mut self, text: impl Into<String>, now: f64) {
        self.toast = Some((text.into(), now + 4.0));
        self.revision += 1;
    }

    pub fn resize(&mut self, screen: Screen, width: f32, height: f32) {
        if self.sizes[screen as usize] != (width, height) && width > 0.0 && height > 0.0 {
            let old = std::mem::replace(&mut self.sizes[screen as usize], (width, height));
            if screen == Screen::Lower {
                // Another picture quality has other pixels for the same places.
                let (x, y) = (width / old.0, height / old.1);
                let scale = |r: &mut Rect| *r = Rect::new(r.x * x, r.y * y, r.w * x, r.h * y);
                self.origins.iter_mut().for_each(|(_, place)| scale(place));
                scale(&mut self.source);
                scale(&mut self.last_card.0);
                scale(&mut self.last_card.1);
            }
            self.follow_selection(0.0, true);
            self.follow_folder(0.0, true);
            self.revision += 1;
        }
    }

    // Library -----------------------------------------------------------------------------------

    pub fn set_games(&mut self, games: Vec<Game>, now: f64) {
        self.scanned = games;
        self.arrange_games(now);
    }

    /// What the scan of the folders found.
    pub fn scanned(&self) -> &[Game] {
        &self.scanned
    }

    pub(crate) fn arrange_games(&mut self, now: f64) {
        let mut games = self.scanned.clone();
        let owned = self.steam_games(&games);
        let same = self.same_on_steam(&games, &owned);
        games.extend(owned);
        let (prepared, left) = pair_prepared(&mut games);
        self.prepared = prepared;
        let (discs, others) = stack_discs(&mut games);
        self.discs = discs;
        self.joined = [left, others, same];
        self.join();
        let is_there = |id: &String| games.iter().any(|game| game.id == *id);
        if let Some(session) = &mut self.prefs.session
            && !is_there(&session.id)
            && let Some(disc) = session.disc.clone().filter(is_there)
        {
            // The other discs are gone, so the one in the console stands alone.
            session.id = disc;
        }
        let held = self.tray_choice().map(|game| game.id.clone());
        let first = self.games.is_empty();
        let current = self.game().map(|game| game.id.clone());
        games.sort_by_cached_key(|game| {
            (titles::key(&self.name_for(game)), game.system.clone(), game.id.clone())
        });
        self.names = games.iter().map(|game| self.name_for(game)).collect();
        self.keys = self.names.iter().map(|name| titles::key(name)).collect();
        self.learn_words();
        self.games = games;
        self.library = LibraryState::Ready;
        self.clamp_log();
        self.art.clear();
        self.rebuild_filters();
        if first {
            self.filter = 0;
        }
        // The saver waits until the player saw what the scan found.
        self.last_input = now;
        // Everything has a new place, so what stood there can't leave in style.
        self.piece = Piece::Nothing;
        self.show_game(current.as_deref(), now);
        self.follow_folder(now, true);
        self.before = None;
        if self.pending.as_ref().is_some_and(|p| !self.games.iter().any(|g| g.id == p.id)) {
            self.pending = None;
            self.view = self.page();
        }
        if let Some(id) = held {
            self.refill_tray(&id);
        }
        // Android can close Cartigan while a game runs. The game is still in the console then.
        if self.session_game().is_none() {
            self.stop_clock(now);
            self.prefs.session = None;
            if matches!(self.view, View::Playing | View::Paused) {
                self.panel = Panel::Closed;
                self.eject = None;
                self.view = self.page();
            }
        } else if first && matches!(self.view, View::Tab(Tab::Home | Tab::Collection)) {
            self.pause(now);
        }
    }

    /// Hands on what is written down about entries that are part of another one now.
    fn join(&mut self) {
        let joined = std::mem::take(&mut self.joined);
        for (from, to) in &joined[0] {
            // It ran in Peanuts Native, where its saves are.
            if self.prefs.play_seconds.contains_key(from) {
                let own = self.prefs.players.get(systems::PEANUTS).cloned();
                let own = own.filter(|choice| systems::is_peanuts(choice));
                let own = own.unwrap_or_else(|| systems::PEANUTS_APP.into());
                self.prefs.game_players.entry(to.clone()).or_insert(own);
            }
            self.hand_on(from, to);
        }
        for (from, to) in &joined[1] {
            if let Some(session) = self.prefs.session.as_mut().filter(|session| session.id == *from)
            {
                // The disc in the console stays the one that goes in.
                let disc = session.disc.get_or_insert_with(|| from.clone()).clone();
                self.prefs.discs.insert(to.clone(), disc);
            }
            self.hand_on(from, to);
        }
        for (from, to) in &joined[2] {
            self.hand_on(from, to);
        }
        self.joined = joined;
    }

    /// Everything that is written down about one entry goes to another one of the same game.
    fn hand_on(&mut self, from: &str, to: &str) {
        fn give<T>(map: &mut BTreeMap<String, T>, from: &str, to: &str) {
            if let Some(value) = map.remove(from) {
                map.entry(to.to_owned()).or_insert(value);
            }
        }
        let prefs = &mut self.prefs;
        let before = prefs.clone();
        if let Some(seconds) = prefs.play_seconds.remove(from) {
            *prefs.play_seconds.entry(to.to_owned()).or_default() += seconds;
        }
        if let Some(count) = prefs.starts.remove(from) {
            *prefs.starts.entry(to.to_owned()).or_default() += count;
        }
        for games in prefs.diary.values_mut() {
            if let Some(seconds) = games.remove(from) {
                *games.entry(to.to_owned()).or_default() += seconds;
            }
        }
        for games in std::iter::once(&mut prefs.favorites).chain(prefs.shelves.values_mut()) {
            if games.remove(from) {
                games.insert(to.to_owned());
            }
        }
        if let Some(at) = prefs.recent.iter().position(|id| id == from) {
            prefs.recent[at] = to.to_owned();
            let mut seen = BTreeSet::new();
            prefs.recent.retain(|id| seen.insert(id.clone()));
        }
        if let Some(note) = prefs.notes.remove(from) {
            let kept = prefs.notes.entry(to.to_owned()).or_default();
            if !kept.is_empty() {
                kept.push('\n');
            }
            kept.push_str(&note);
        }
        give(&mut prefs.finishes, from, to);
        give(&mut prefs.discs, from, to);
        give(&mut prefs.progress, from, to);
        give(&mut prefs.pages, from, to);
        give(&mut prefs.game_players, from, to);
        for id in prefs.folder_covers.values_mut().filter(|id| *id == from) {
            to.clone_into(id);
        }
        if let Some(session) = prefs.session.as_mut().filter(|session| session.id == from) {
            to.clone_into(&mut session.id);
        }
        if *prefs != before {
            self.save();
        }
        if self.finds.contains_key(from) {
            give(&mut self.finds, from, to);
            self.effects.push(Effect::SaveFinds);
        }
    }

    pub fn set_apps(&mut self, apps: Vec<AppEntry>, now: f64) {
        let open = self.filters[self.filter].clone();
        self.installed.extend(apps.iter().map(|app| app.package.clone()));
        self.installed.retain(|package| apps.iter().any(|app| app.package == *package));
        self.kinds = apps.iter().map(Kind::of).collect();
        self.apps = apps;
        // Its last app can be gone.
        self.app_kind = self.app_kind.filter(|kind| self.kinds.contains(kind));
        self.apps_ready = true;
        self.rebuild_filters();
        // The open folder can lose its last app.
        if self.filters[self.filter] != open {
            if matches!(self.view, View::Tab(Tab::Apps)) {
                self.view = self.page();
            }
            self.apply_filter(None, now);
        }
        self.app_selected = self.app_selected.min(self.apps_shown().len().saturating_sub(1));
        self.follow_folder(now, true);
        self.follow_apps(now);
        self.revision += 1;
    }

    /// Lists the folders again after the games, the apps or the player's groups changed.
    pub(crate) fn rebuild_filters(&mut self) {
        let current = self.filters.get(self.filter).cloned();
        let standing = match self.piece {
            Piece::Folder(index) => self.filters.get(index).cloned(),
            _ => None,
        };
        let present: BTreeSet<&str> = self.games.iter().map(|game| game.system.as_str()).collect();
        let known = |id: &String| self.games.iter().any(|game| game.id == *id);
        let mut filters = vec![Filter::All];
        if self.prefs.favorites.iter().any(known) {
            filters.push(Filter::Favorites);
        }
        if self.prefs.recent.iter().any(known) {
            filters.push(Filter::Recent);
        }
        if self.apps.iter().any(|app| app.media) {
            filters.push(Filter::Media);
        }
        let stands = |stage: &Progress| {
            self.prefs.progress.iter().any(|(id, own)| own == stage && known(id))
        };
        filters.extend(Progress::ALL.into_iter().filter(stands).map(Filter::Progress));
        let shelves = self.prefs.shelves.iter().filter(|(_, games)| games.iter().any(known));
        filters.extend(shelves.map(|(name, _)| Filter::Shelf(name.clone())));
        // Systems by name, whether Cartigan knows them or the player imported them.
        let mut names: Vec<&str> = present.into_iter().collect();
        names.sort_by_cached_key(|name| name.to_lowercase());
        filters.extend(names.into_iter().map(|name| Filter::System(name.to_owned())));
        if !self.apps.is_empty() {
            filters.push(Filter::Android);
        }
        // Folders go in the player's order. New ones join behind their usual neighbor.
        let usual: Vec<String> = filters.iter().filter_map(folder_key).collect();
        let order = joined(&self.prefs.folder_order, &usual);
        let place = |filter: &Filter| {
            let key = folder_key(filter);
            order.iter().position(|k| Some(k) == key.as_ref()).unwrap_or(order.len())
        };
        filters.sort_by_key(place);
        if !self.query.is_empty() {
            filters.push(Filter::Search);
        }
        self.filter =
            filters.iter().position(|filter| Some(filter) == current.as_ref()).unwrap_or(0);
        self.filters = filters;
        // The upper screen knows its folder by place too.
        if let Piece::Folder(index) = &mut self.piece {
            let place = self.filters.iter().position(|filter| Some(filter) == standing.as_ref());
            *index = place.unwrap_or(self.filter);
            self.before = None;
        }
        self.closed = (0..self.filters.len()).map(|index| self.close(index)).collect();
        self.app_selected = self.app_selected.min(self.apps_shown().len().saturating_sub(1));
    }

    /// What a folder looks like while it is closed.
    fn close(&self, index: usize) -> Folder {
        let filter = &self.filters[index];
        let games = self.matching(filter);
        let key = folder_key(filter);
        let count = match filter {
            Filter::Media => self.apps.iter().filter(|app| app.media).count(),
            Filter::Android => self.apps.len(),
            _ => games.len(),
        };
        let of = |map: &BTreeMap<String, usize>| map.get(key.as_ref()?).copied();
        let chosen = of(&self.prefs.folder_colors);
        let tint = key.as_ref().and_then(|key| self.prefs.folder_tints.get(key).copied());
        // Colors go by the usual order, so moving a folder doesn't change its color.
        let usual = match filter {
            Filter::All | Filter::Search => 0,
            Filter::Favorites => 1,
            Filter::Recent => 2,
            Filter::Media => 3,
            Filter::Android => 11,
            Filter::Progress(stage) => 5 + *stage as usize,
            Filter::Shelf(name) => 5 + name.bytes().map(usize::from).sum::<usize>(),
            Filter::System(name) => {
                let before = |f: &&Filter| matches!(f, Filter::System(other) if other < name);
                4 + self.filters.iter().filter(before).count()
            }
        };
        let color = tint.unwrap_or(FOLDERS[chosen.unwrap_or(usual) % FOLDERS.len()].1);
        // The game that the player put in front comes first.
        let front = key.as_ref().and_then(|key| self.prefs.folder_covers.get(key));
        let front = games.iter().copied().find(|game| Some(&self.games[*game].id) == front);
        let inside = match filter {
            Filter::Media => (0..self.apps.len()).filter(|i| self.apps[*i].media).take(3).collect(),
            Filter::Android => (0..self.apps.len()).take(3).collect(),
            _ => front
                .into_iter()
                .chain(games.into_iter().filter(|game| Some(*game) != front))
                .take(3)
                .collect(),
        };
        Folder { count, inside, color }
    }

    /// The games in a folder, in the order they are shown.
    fn matching(&self, filter: &Filter) -> Vec<usize> {
        let mut games = self.members(filter);
        let id = |game: &usize| &self.games[*game].id;
        match self.sort_of(filter) {
            Sort::Original => {}
            // The library is sorted by title.
            Sort::Title => games.sort_unstable(),
            Sort::TitleBack => games.sort_unstable_by(|a, b| b.cmp(a)),
            Sort::Recent => {
                let recent = &self.prefs.recent;
                let place = |game: &usize| recent.iter().position(|other| other == id(game));
                games.sort_by_cached_key(|game| place(game).unwrap_or(usize::MAX));
            }
            Sort::MostPlayed => {
                let played = |game: &usize| self.prefs.play_seconds.get(id(game)).copied();
                games.sort_by_cached_key(|game| std::cmp::Reverse(played(game).unwrap_or(0)));
            }
            Sort::System => games.sort_by_key(|game| &self.games[*game].system),
        }
        if self.arrange_of(filter) == Arrange::Categories {
            games.sort_by_key(|game| &self.games[*game].system);
        }
        games
    }

    fn sort_of(&self, filter: &Filter) -> Sort {
        let key = folder_key(filter);
        key.and_then(|key| self.prefs.folder_sorts.get(&key).copied()).unwrap_or_default()
    }

    fn arrange_of(&self, filter: &Filter) -> Arrange {
        // Search results are few and change with every letter.
        let Some(key) = folder_key(filter) else { return Arrange::Grid };
        self.prefs.folder_views.get(&key).copied().unwrap_or(self.prefs.arrange)
    }

    /// How the open folder shows its games.
    pub(crate) fn arrange(&self) -> Arrange {
        self.arrange_of(&self.filters[self.filter])
    }

    /// The systems in the open folder, with the games of each. Only in order when the folder shows
    /// them as categories.
    pub(crate) fn categories(&self) -> Vec<(&str, std::ops::Range<usize>)> {
        let mut all: Vec<(&str, std::ops::Range<usize>)> = Vec::new();
        for (place, game) in self.shown.iter().enumerate() {
            let system = self.games[*game].system.as_str();
            match all.last_mut() {
                Some((name, range)) if *name == system => range.end = place + 1,
                _ => all.push((system, place..place + 1)),
            }
        }
        all
    }

    /// The games that the page lists: all of them, or those of one system.
    pub(crate) fn span(&self) -> std::ops::Range<usize> {
        if self.arrange() == Arrange::Categories {
            let all = self.categories();
            if let Some((_, range)) = all.into_iter().find(|(_, r)| r.contains(&self.selected)) {
                return range;
            }
        }
        0..self.shown.len()
    }

    pub(crate) fn folder_key(&self) -> Option<String> {
        folder_key(&self.filters[self.filter])
    }

    fn members(&self, filter: &Filter) -> Vec<usize> {
        let all = 0..self.games.len();
        match filter {
            Filter::All => all.collect(),
            Filter::Favorites => {
                all.filter(|i| self.prefs.favorites.contains(&self.games[*i].id)).collect()
            }
            Filter::Recent => {
                let place = |id: &String| self.games.iter().position(|game| game.id == *id);
                self.prefs.recent.iter().filter_map(place).take(RECENT).collect()
            }
            Filter::Progress(stage) => {
                let on = |i: &usize| self.prefs.progress.get(&self.games[*i].id) == Some(stage);
                all.filter(on).collect()
            }
            Filter::Shelf(name) => {
                let games = self.prefs.shelves.get(name);
                let on = |i: &usize| games.is_some_and(|ids| ids.contains(&self.games[*i].id));
                all.filter(on).collect()
            }
            Filter::System(name) => all.filter(|i| self.games[*i].system == *name).collect(),
            Filter::Search => {
                let query = titles::key(&self.query);
                all.filter(|i| self.keys[*i].contains(&query)).collect()
            }
            Filter::Media | Filter::Android => Vec::new(),
        }
    }

    /// The apps in the open folder.
    pub(crate) fn apps_shown(&self) -> Vec<usize> {
        let media = self.filters[self.filter] == Filter::Media;
        let fits = |index: &usize| match self.app_kind {
            _ if media => self.apps[*index].media,
            Some(kind) => self.kinds[*index] == kind,
            None => true,
        };
        (0..self.apps.len()).filter(fits).collect()
    }

    pub(crate) fn chosen_app(&self) -> Option<&AppEntry> {
        self.apps.get(*self.apps_shown().get(self.app_selected)?)
    }

    pub(crate) fn folder_color(&self, index: usize) -> Color {
        Color::hex(self.closed.get(index).map_or(FOLDERS[0].1, |folder| folder.color))
    }

    fn apply_filter(&mut self, keep: Option<&str>, now: f64) {
        self.shown = self.matching(&self.filters[self.filter]);
        self.selected = keep
            .and_then(|id| self.shown.iter().position(|index| self.games[*index].id == id))
            .unwrap_or(0);
        self.follow_selection(now, true);
        self.show(now);
    }

    /// Keeps a game selected after the library changed. A game in the player's hand stays there,
    /// if need be by going to the page of all games.
    fn show_game(&mut self, id: Option<&str>, now: f64) {
        self.apply_filter(id, now);
        let in_hand = matches!(self.view, View::Inspect | View::Manual { .. });
        let shows = |app: &Self| app.game().map(|game| game.id.as_str()) == id;
        if !in_hand || shows(self) {
            return;
        }
        self.filter = self.place_of(&Filter::All);
        self.apply_filter(id, now);
        if !shows(self) {
            self.panel = Panel::Closed;
            self.view = self.page();
        }
    }

    pub(crate) fn filter_label(&self, index: usize) -> String {
        let name = folder_key(&self.filters[index]);
        if let Some(name) = name.and_then(|key| self.prefs.folder_names.get(&key)) {
            return name.clone();
        }
        self.usual_label(index)
    }

    fn usual_label(&self, index: usize) -> String {
        match &self.filters[index] {
            Filter::All => "All games".into(),
            Filter::Favorites => "Favorites".into(),
            Filter::Recent => "Recent".into(),
            Filter::Media => "Media".into(),
            Filter::Android => "Android".into(),
            Filter::Progress(stage) => stage.label().into(),
            Filter::Shelf(name) | Filter::System(name) => name.clone(),
            Filter::Search => format!("“{}”", self.query),
        }
    }

    pub(crate) fn place_of(&self, filter: &Filter) -> usize {
        self.filters.iter().position(|f| f == filter).unwrap_or(0)
    }

    /// Chooses a folder on the home page without opening it.
    fn choose_folder(&mut self, index: usize, now: f64) {
        if index == self.filter || index >= self.filters.len() {
            return self.sound(Sound::Edge);
        }
        self.glide(self.filter, now);
        self.forward = index > self.filter;
        self.filter = index;
        self.app_selected = 0;
        self.app_scroll = Tween::still(0.0);
        self.apply_filter(None, now);
        self.swap(now);
        self.follow_folder(now, false);
        self.sound(Sound::Move);
    }

    /// Goes from one open folder to another.
    fn change_folder(&mut self, index: usize, now: f64) {
        if index == self.filter || index >= self.filters.len() {
            return self.sound(Sound::Edge);
        }
        let keep = self.game().map(|game| game.id.clone());
        self.forward = index > self.filter;
        self.filter = index;
        self.inside = true;
        self.view = self.page();
        self.app_scroll = Tween::still(0.0);
        self.app_selected = 0;
        self.apply_filter(keep.as_deref(), now);
        self.swap(now);
        self.follow_folder(now, false);
        self.sound(Sound::Slide);
    }

    /// Goes to a game in a folder, from wherever the player is.
    pub(crate) fn reveal(&mut self, filter: &Filter, id: &str, now: f64) {
        self.filter = self.place_of(filter);
        self.inside = true;
        self.dock = None;
        self.view = self.page();
        self.apply_filter(Some(id), now);
        self.follow_folder(now, true);
    }

    pub(crate) fn open_folder(&mut self, now: f64) {
        self.inside = true;
        self.dock = None;
        if !self.railed() {
            self.opened = now;
        }
        self.view = self.page();
        self.follow_folder(now, true);
        self.show(now);
        self.sound(Sound::CaseOpen);
    }

    fn close_folder(&mut self, now: f64) {
        self.inside = false;
        self.dock = None;
        self.view = View::Tab(Tab::Home);
        if self.filters[self.filter] == Filter::Search {
            self.query.clear();
            self.rebuild_filters();
            self.apply_filter(None, now);
        }
        self.follow_folder(now, true);
        self.show(now);
        self.sound(Sound::CaseClose);
    }

    /// Lets a sheet come in.
    fn unfold(&mut self, now: f64) {
        self.sheet = Tween::still(1.0);
        let time = self.seconds(0.22);
        self.sheet.go(now, 0.0, time);
        self.animate(now, 0.24);
    }

    pub(crate) fn sheet_shift(&self, now: f64) -> f32 {
        self.sheet.at(now)
    }

    /// Lets the frame around the choice travel from where it is.
    fn glide(&mut self, from: usize, now: f64) {
        self.glide_from = from;
        self.glide = Tween::still(0.0);
        let time = self.seconds(0.2);
        self.glide.go(now, 1.0, time);
        self.lift = Tween::still(0.0);
        let time = self.seconds(0.26);
        self.lift.go(now, 1.0, time);
        self.animate(now, 0.28);
    }

    /// Keeps the chosen folder on screen.
    fn follow_folder(&mut self, now: f64, jump: bool) {
        let home = layout::home(self);
        let row = (self.filter / home.columns) as f32;
        // The one before and the one behind stay in sight.
        let near = if home.visible > 3.0 && !home.across { 0.6 } else { 0.0 };
        let low = (row + 1.0 + near - home.visible).max(0.0);
        let scroll = self.rail.target().clamp(low, (row - near).max(low));
        let scroll = scroll.min(home.limit(self.filters.len()));
        let time = if jump { 0.0 } else { self.seconds(0.28) };
        self.rail.go(now, scroll, time);
    }

    // Selection ---------------------------------------------------------------------------------

    /// Moves the belt on by one piece if a piece of the same kind follows. Holding a direction keeps
    /// it running evenly.
    fn roll(&mut self, now: f64) {
        let alike = match (self.before, self.piece) {
            (Some(Piece::Game(_)), Piece::Game(_)) => {
                self.other_slot = !self.other_slot;
                true
            }
            (Some(Piece::Folder(_)), Piece::Folder(_)) => true,
            _ => false,
        };
        if !alike || now >= self.belt.end() {
            self.belt = Tween::still(0.0);
        }
        if alike {
            let next = self.belt.target() + if self.forward { 1.0 } else { -1.0 };
            let time = self.seconds(0.44);
            self.belt.go(now, next, time);
        }
    }

    /// Puts what the pages are about on the upper screen.
    pub(crate) fn show(&mut self, now: f64) {
        let folder = matches!(self.view, View::Tab(Tab::Home | Tab::Apps | Tab::Settings));
        let game = match self.view {
            View::Paused | View::Playing => self.session_game(),
            _ => self.shown.get(self.selected).copied(),
        };
        let piece = match game {
            _ if self.panel == Panel::Passport => Piece::Avatar,
            _ if self.panel == Panel::Name && self.naming == Naming::Nickname => Piece::Avatar,
            _ if self.panel == Panel::Music => Piece::Record(self.track()),
            _ if self.panel == Panel::FolderMusic => {
                Piece::Record(self.music.trial.unwrap_or_else(|| self.track()))
            }
            _ if self.panel == Panel::Menu(Menu::Folders) => {
                Piece::Folder(self.panel_row.min(self.filters.len() - 1))
            }
            _ if self.panel == Panel::Tray => self.tray_game().map_or(Piece::Nothing, Piece::Game),
            _ if self.panel == Panel::Activity && self.logged_game().is_some() => {
                self.logged_game().map_or(Piece::Nothing, Piece::Game)
            }
            Some(game) if !folder => Piece::Game(game),
            _ if self.needs_setup() => Piece::Nothing,
            _ => Piece::Folder(self.filter),
        };
        for tween in [&mut self.yaw, &mut self.pitch] {
            *tween = Tween::still(0.0);
        }
        if piece != self.piece {
            self.before = Some(std::mem::replace(&mut self.piece, piece));
            self.roll(now);
            self.changed = if self.prefs.reduced_motion { f64::MIN } else { now };
        }
        self.animate(now, 0.46);
    }

    fn follow_selection(&mut self, now: f64, jump: bool) {
        if matches!(self.arrange(), Arrange::Shelf | Arrange::Physical) {
            let time = if jump { 0.0 } else { self.seconds(0.26) };
            return self.scroll.go(now, self.selected as f32, time);
        }
        let (grid, span) = (layout::grid(self), self.span());
        let row = ((self.selected - span.start.min(self.selected)) / grid.columns) as f32;
        let last = (grid.rows(span.len()) as f32 - grid.visible).max(0.0);
        let scroll = self.scroll.target().clamp((row + 1.0 - grid.visible).max(0.0), row).min(last);
        let time = if jump { 0.0 } else { self.seconds(0.2) };
        self.scroll.go(now, scroll, time);
    }

    fn select(&mut self, index: usize, now: f64) {
        if index >= self.shown.len() || index == self.selected {
            self.sound(Sound::Edge);
            return;
        }
        self.glide(self.selected, now);
        self.forward = index > self.selected;
        let before = self.span();
        self.selected = index;
        // Another category is another list.
        self.follow_selection(now, self.span() != before);
        self.show(now);
        self.sound(Sound::Move);
    }

    pub(crate) fn toggle_favorite(&mut self, now: f64) {
        let Some(id) = self.game().map(|game| game.id.clone()) else { return };
        let name = self.game_name().to_owned();
        if self.prefs.favorites.remove(&id) {
            self.say(format!("Removed {name} from Favorites"), now);
        } else {
            self.prefs.favorites.insert(id.clone());
            self.say(format!("Added {name} to Favorites"), now);
        }
        let loved = self.prefs.favorites.contains(&id);
        self.sound(if loved { Sound::Favorite } else { Sound::Toggle });
        self.save();
        let (place, filter) = (self.selected, self.filters[self.filter].clone());
        self.rebuild_filters();
        // A game in the player's hand stays there. The page behind it changes when it goes back.
        if self.view != View::Inspect && matches!(filter, Filter::Favorites) {
            self.apply_filter(Some(&id), now);
            if self.game().is_none_or(|game| game.id != id) {
                // It left this page, so its neighbor takes its place.
                self.selected = place.min(self.shown.len().saturating_sub(1));
                self.follow_selection(now, true);
                self.show(now);
            }
        }
        if self.shown.is_empty() && self.view == View::Tab(Tab::Collection) {
            self.close_folder(now);
        }
    }

    /// Jumps between favorites. Without any in this view, moves by a screenful.
    fn jump(&mut self, forward: bool, now: f64) {
        let favorite = |i: &usize| self.prefs.favorites.contains(&self.games[self.shown[*i]].id);
        let any = (0..self.shown.len()).any(|i| favorite(&i));
        let target = if any {
            if forward {
                (self.selected + 1..self.shown.len()).find(favorite)
            } else {
                (0..self.selected).rev().find(favorite)
            }
        } else {
            let grid = layout::grid(self);
            let page = grid.columns * (grid.visible as usize).max(1);
            Some(if forward {
                (self.selected + page).min(self.shown.len().saturating_sub(1))
            } else {
                self.selected.saturating_sub(page)
            })
        };
        self.select(target.unwrap_or(self.selected), now);
    }

    // Playing -----------------------------------------------------------------------------------

    pub(crate) fn play(&mut self, now: f64) {
        let Some(game) = self.game().cloned() else { return self.sound(Sound::Edge) };
        if let Some(inserted) = self.session_game() {
            let same = self.games[inserted].id == game.id;
            let other_disc = same && !self.fresh() && self.disc_in() != self.disc_of(&game.id);
            if same && !other_disc {
                return self.resume(now);
            }
            // The inserted game may hold unsaved progress, so it only leaves on a second press.
            let sure = self.swaps_to(&game.id, now);
            self.swap = None;
            if !sure {
                self.arm_swap(game.id, now);
                let name = match self.disc_in().filter(|_| other_disc) {
                    Some(disc) => format!("Disc {}", disc.number),
                    None => self.names[inserted].clone(),
                };
                self.say(format!("{name} is still inserted. Play again to swap it."), now);
                self.tray.asked = name;
                return self.sound(Sound::Edge);
            }
        }
        if !self.apps_ready {
            self.say("Still looking for your emulators. Try again in a moment.", now);
            return self.sound(Sound::Edge);
        }
        self.ritual_quick = self.prefs.ritual == Ritual::Quick;
        let skipped = match self.prefs.ritual {
            _ if self.prefs.reduced_motion => RITUAL_FULL,
            Ritual::Off => RITUAL_FULL,
            Ritual::Quick => RITUAL_INSERT,
            Ritual::Full => 0.0,
        };
        self.view = View::Ritual { start: now - f64::from(skipped) };
        self.ritual_sound = RITUAL_SOUNDS.iter().take_while(|(at, _)| *at < skipped).count();
        self.sound(Sound::Select);
        self.launch += 1;
        let player = self.player_of(&game);
        self.pending = Some(Pending {
            launch: self.launch,
            id: game.id.clone(),
            player: player.clone(),
            checked: false,
            until: now + PATIENCE,
            due: skipped >= RITUAL_FULL,
        });
        let uri = self.hand_over(&game, player.as_deref());
        let (launch, system) = (self.launch, game.system);
        let player = player.map(|choice| systems::split(&choice).0.to_owned());
        self.effects.push(Effect::Check { launch, uri, system, player });
        self.animate(now, f64::from(RITUAL_FULL - skipped) + 0.05);
    }

    /// Whether one more press puts this game in, although another one is there.
    pub(crate) fn swaps_to(&self, id: &str, now: f64) -> bool {
        self.swap.as_ref().is_some_and(|(other, until)| other == id && now < *until)
    }

    pub(crate) fn arm_swap(&mut self, id: String, now: f64) {
        self.swap = Some((id, now + SWAP));
        self.animate(now, 0.05);
    }

    /// Ends the ritual. The game starts now, or as soon as it has been checked.
    fn finish_ritual(&mut self, now: f64) {
        let Some(pending) = &mut self.pending else { return };
        pending.due = true;
        self.ritual_sound = RITUAL_SOUNDS.len();
        if pending.checked {
            self.start(now);
        } else {
            self.view = View::Ritual { start: now - f64::from(RITUAL_FULL) };
            self.animate(now, 0.05);
        }
    }

    fn cancel_ritual(&mut self, now: f64) {
        self.pending = None;
        self.put_back(now);
        self.changed = f64::MIN;
    }

    /// Shows the page that the current game came from, or its neighbor if the game left that page.
    fn put_back(&mut self, now: f64) {
        self.close_panel(now);
        self.view = self.page();
        let id = self.game().map(|game| game.id.clone());
        let place = self.selected;
        self.apply_filter(id.as_deref(), now);
        if self.game().map(|game| &game.id) != id.as_ref() {
            self.selected = place.min(self.shown.len().saturating_sub(1));
            self.follow_selection(now, true);
            self.show(now);
        }
    }

    /// The platform looked for the game's file and its emulator.
    pub fn checked(&mut self, launch: u32, problem: Option<&str>, now: f64) {
        let Some(pending) = self.pending.as_mut().filter(|p| p.launch == launch) else { return };
        if let Some(problem) = problem {
            return self.launch_failed(launch, problem, now);
        }
        pending.checked = true;
        if pending.due {
            self.start(now);
        }
    }

    fn start(&mut self, now: f64) {
        let Some(pending) = self.pending.take() else { return };
        let Some(game) = self.games.iter().find(|game| game.id == pending.id).cloned() else {
            return self.cancel_ritual(now);
        };
        self.prefs.recent.retain(|id| *id != game.id);
        self.prefs.recent.insert(0, game.id.clone());
        self.prefs.recent.truncate(30);
        if self.prefs.progress.get(&game.id) == Some(&Progress::Someday) {
            // Someday is today.
            self.prefs.progress.insert(game.id.clone(), Progress::Playing);
        }
        self.rebuild_filters();
        let session = Session {
            id: game.id.clone(),
            since: Some(now),
            played: 0.0,
            player: pending.player.clone(),
            disc: self.disc_of(&game.id).map(|disc| disc.id.clone()),
            boot: self.boot,
        };
        self.start_meter();
        self.replaced = self.prefs.session.replace(session);
        self.resuming = false;
        self.begun = false;
        self.show_playing(now);
        let uri = self.hand_over(&game, pending.player.as_deref());
        let (player, core) = apart(pending.player);
        self.effects.push(Effect::Launch {
            launch: pending.launch,
            player,
            core,
            both_screens: needs_both_screens(&game.system),
            uri,
            system: game.system,
            resume: false,
        });
    }

    fn show_playing(&mut self, now: f64) {
        self.save();
        self.panel = Panel::Closed;
        // The game needs the memory more than the pictures of the upper screen do.
        self.art.drop_large();
        self.view = View::Playing;
        self.play_selected = 0;
        self.last_input = now;
        self.hold = None;
        self.animate(now, 0.3);
    }

    /// The game that is in the console.
    pub(crate) fn session_game(&self) -> Option<usize> {
        let session = self.prefs.session.as_ref()?;
        self.games.iter().position(|game| game.id == session.id)
    }

    /// How long the game in the console has been played since it went in.
    pub(crate) fn session_seconds(&self, now: f64) -> f64 {
        self.prefs.session.as_ref().map_or(0.0, |session| {
            session.played + session.since.map_or(0.0, |since| (now - since).max(0.0))
        })
    }

    /// Adds the time since the game started or resumed to its total.
    pub(crate) fn stop_clock(&mut self, now: f64) {
        let Some(session) = &mut self.prefs.session else { return };
        // The clock restarts with the device, so an older start can lie in the future.
        let seconds = session.since.take().map_or(0.0, |since| (now - since).max(0.0));
        let before = session.played;
        session.played += seconds;
        let whole = session.played as u64 - before as u64;
        *self.prefs.play_seconds.entry(session.id.clone()).or_default() += whole;
        let id = session.id.clone();
        self.stop_meter(&id, seconds);
        self.prefs.note_play(&id, whole, self.status.day, self.status.minute);
        self.save();
    }

    /// Home was pressed. A running game stays in the console. Otherwise this is the way back to
    /// the first page.
    pub fn home(&mut self, now: f64) {
        self.away = false;
        self.drop_strip();
        // Another app may have had the speakers. It keeps them if it still plays.
        self.music.on |= self.prefs.music_on;
        self.wake(now);
        self.close_panel(now);
        self.dock = None;
        self.withdraw(now);
        self.hold = None;
        self.eject = None;
        if self.session_game().is_some() && self.view != View::Paused {
            self.pause(now);
            return;
        }
        // Only the first folder can close here, because home chooses it.
        let open = self.inside && self.filter == 0;
        self.inside = false;
        self.query.clear();
        self.rebuild_filters();
        self.view = View::Tab(Tab::Home);
        self.filter = 0;
        self.app_selected = 0;
        self.rail = Tween::still(0.0);
        self.app_scroll = Tween::still(0.0);
        self.apply_filter(None, now);
        if open {}
    }

    fn pause(&mut self, now: f64) {
        self.close_panel(now);
        self.last_input = now;
        self.stop_clock(now);
        self.view = View::Paused;
        self.dock = None;
        self.play_selected = 0;
        self.hold = None;
        self.eject = None;
        self.show(now);
        self.rise(now);
    }

    /// The game comes up from the slot instead of from where the last one stood.
    fn rise(&mut self, now: f64) {
        self.before = None;
        self.changed = if self.prefs.reduced_motion { f64::MIN } else { now };
        self.animate(now, 0.45);
    }

    /// The device restarted since the game in the console ran, so it will start from the beginning.
    pub(crate) fn fresh(&self) -> bool {
        self.prefs.session.as_ref().is_some_and(|session| session.boot != self.boot)
    }

    pub(crate) fn resume(&mut self, now: f64) {
        let Some(game) = self.session_game().map(|index| self.games[index].clone()) else { return };
        // After a restart nothing runs any more, so the game starts from the beginning, in the
        // emulator that is chosen now.
        let running = !self.fresh();
        let player = self.prefs.session.as_ref().and_then(|session| session.player.clone());
        let player = player.filter(|_| running).or_else(|| self.player_of(&game));
        let disc = if running { self.disc_in() } else { self.disc_of(&game.id) };
        let disc = disc.map(|disc| disc.id.clone());
        if let Some(session) = &mut self.prefs.session {
            session.since = Some(now);
            session.boot = self.boot;
            session.player.clone_from(&player);
            session.disc = disc;
        }
        self.start_meter();
        self.launch += 1;
        self.resuming = true;
        self.begun = false;
        self.show_playing(now);
        self.sound(Sound::Select);
        let uri = self.hand_over(&game, player.as_deref());
        let (player, core) = apart(player);
        self.effects.push(Effect::Launch {
            launch: self.launch,
            player,
            core,
            both_screens: needs_both_screens(&game.system),
            uri,
            system: game.system,
            resume: running,
        });
    }

    /// Whether the player still wants this attempt. Asked right before the emulator opens.
    pub fn wanted(&self, launch: u32) -> bool {
        launch == self.launch && self.view == View::Playing
    }

    /// The emulator took the game.
    pub fn started(&mut self, launch: u32) {
        if launch == self.launch {
            let id = self.prefs.session.as_ref().map(|session| session.id.clone());
            if let Some(id) = id.filter(|_| !self.begun && !self.resuming) {
                *self.prefs.starts.entry(id).or_default() += 1;
                self.save();
            }
            self.begun = true;
            self.replaced = None;
        }
    }

    /// Takes back an attempt that never reached the emulator.
    fn withdraw(&mut self, now: f64) {
        self.pending = None;
        if matches!(self.view, View::Ritual { .. }) {
            self.view = self.page();
            self.show(now);
        }
        if self.view != View::Playing || self.begun {
            return;
        }
        self.effects.retain(|effect| !matches!(effect, Effect::Launch { .. }));
        if !self.resuming {
            self.prefs.session = self.replaced.take();
            self.view = self.page();
            self.show(now);
        }
    }

    fn start_eject(&mut self, now: f64) {
        self.hold = None;
        self.sound(Sound::Eject);
        self.haptic(0.6);
        if self.prefs.reduced_motion {
            self.put_away(now);
        } else if self.eject.is_none() {
            self.eject = Some(now);
            self.animate(now, EJECT);
        }
    }

    /// Takes the game out of the console and goes back to the collection.
    fn put_away(&mut self, now: f64) {
        self.stop_clock(now);
        self.close_panel(now);
        self.last_input = now;
        self.eject = None;
        self.view = self.page();
        if let Some(session) = self.prefs.session.take() {
            self.save();
            self.rebuild_filters();
            self.apply_filter(Some(&session.id), now);
        }
        self.show(now);
    }

    /// The emulator for a system: the player's choice if it is still installed, or the best match.
    /// See [`systems::split`].
    pub fn player(&self, system: &str) -> Option<String> {
        let chosen = self.prefs.players.get(system).filter(|choice| self.can_use(choice));
        chosen.cloned().or_else(|| systems::choices(system, &self.installed).into_iter().next())
    }

    fn can_use(&self, choice: &str) -> bool {
        self.installed.contains(systems::split(choice).0)
    }

    /// The emulator for one game.
    pub fn player_of(&self, game: &Game) -> Option<String> {
        let own = self.prefs.game_players.get(&game.id);
        let native = own.map_or(is_prepared(game), |choice| systems::is_peanuts(choice));
        let own = own.filter(|choice| self.can_use(choice));
        if is_prepared(game) {
            let own = own.filter(|choice| systems::is_peanuts(choice));
            return own.cloned().or_else(|| self.usual_player(&game.system, true));
        }
        // Another version of Peanuts Native is still nearer than another emulator.
        let near = || self.usual_player(&game.system, true).filter(|_| native);
        own.cloned().or_else(near).or_else(|| self.player(&game.system))
    }

    /// The emulator of a system, for its own files or for what Peanuts Native prepared.
    fn usual_player(&self, system: &str, prepared: bool) -> Option<String> {
        if !prepared {
            return self.player(system);
        }
        // Before 0.7.1 these games had a line of their own in the settings.
        let mut chosen = [system, systems::PEANUTS]
            .into_iter()
            .filter_map(|system| self.prefs.players.get(system))
            .filter(|choice| systems::is_peanuts(choice) && self.can_use(choice));
        chosen.next().cloned().or_else(|| {
            let all = systems::choices(system, &self.installed);
            all.into_iter().find(|choice| systems::is_peanuts(choice))
        })
    }

    /// Whether the open list of emulators is about a game that only Peanuts Native can open.
    fn runs_prepared(&self) -> bool {
        let id = self.runs.1.as_ref();
        id.is_some_and(|id| self.games.iter().any(|game| game.id == *id && is_prepared(game)))
    }

    /// What to hand to the emulator. Peanuts Native gets the game that it prepared itself.
    fn hand_over(&self, game: &Game, player: Option<&str>) -> String {
        let nut = self.prepared.get(&game.id).filter(|_| player.is_some_and(systems::is_peanuts));
        // The one in the console, which is the chosen one unless that changed since.
        let inserted = self.prefs.session.as_ref().is_some_and(|session| session.id == game.id);
        let disc = if inserted { self.disc_in() } else { self.disc_of(&game.id) };
        nut.or(disc.map(|disc| &disc.uri)).unwrap_or(&game.uri).clone()
    }

    /// The disc of a game that goes in. Nothing if it has only one.
    fn disc_of(&self, id: &str) -> Option<&Disc> {
        self.disc(id, self.prefs.discs.get(id))
    }

    /// The disc that is in the console.
    fn disc_in(&self) -> Option<&Disc> {
        let session = self.prefs.session.as_ref()?;
        self.disc(&session.id, session.disc.as_ref())
    }

    fn disc(&self, game: &str, own: Option<&String>) -> Option<&Disc> {
        let all = self.discs.get(game)?;
        all.iter().find(|disc| Some(&disc.id) == own).or_else(|| all.first())
    }

    fn next_disc(&mut self, now: f64) {
        let Some(id) = self.game().map(|game| game.id.clone()) else { return };
        let (Some(all), Some(own)) = (self.discs.get(&id), self.disc_of(&id)) else { return };
        let mut after = all.iter().skip_while(|disc| disc.id != own.id).skip(1);
        let next = after.next().or_else(|| all.first()).map(|disc| disc.id.clone());
        self.prefs.discs.extend(next.map(|next| (id, next)));
        self.save();
        self.sound(Sound::Slide);
        self.animate(now, 0.05);
    }

    /// An emulator and its core as text.
    pub(crate) fn player_label(&self, system: &str, choice: &str) -> String {
        let (package, core) = systems::split(choice);
        let name = match self.app_label(package) {
            name if name != package => name,
            _ if systems::is_peanuts(package) => systems::PEANUTS.into(),
            name => name,
        };
        let Some(core) = core else { return name };
        let known = systems::cores(system).iter().find(|(file, _)| *file == core);
        let core = known.map_or(core, |(_, name)| name);
        // Two installed versions of RetroArch would look the same.
        let twin = match package {
            "com.retroarch.aarch64" if self.installed.contains("com.retroarch") => " (64-bit)",
            "com.retroarch.ra32" => " (32-bit)",
            _ => "",
        };
        format!("RetroArch{twin}, {core}")
    }

    /// The platform couldn't start the game. A game that was in the console before stays there.
    pub fn launch_failed(&mut self, launch: u32, reason: &str, now: f64) {
        if launch != self.launch {
            return;
        }
        if self.pending.is_some() {
            self.cancel_ritual(now);
        } else if self.resuming && self.prefs.session.is_some() {
            self.pause(now);
        } else {
            self.prefs.session = self.replaced.take();
            self.save();
            self.cancel_ritual(now);
        }
        self.say(reason, now);
        self.sound(Sound::Edge);
    }

    /// The device restarted if `boot` changed. Its clock started over, so time since the game began
    /// means nothing.
    pub fn booted(&mut self, boot: i64) {
        self.sound(Sound::Welcome);
        self.boot = boot;
        if let Some(session) = self.prefs.session.as_mut().filter(|s| s.boot != boot) {
            session.since = None;
        }
    }

    /// The device went to sleep or woke up. Sleep doesn't count as playing.
    pub fn sleep(&mut self, asleep: bool, now: f64) {
        if self.asleep == asleep {
            return;
        }
        self.asleep = asleep;
        self.sync_music(now);
        self.revision += 1;
        self.saver = None;
        self.last_input = now;
        if self.view != View::Playing {
            return;
        }
        if asleep {
            self.stop_clock(now);
        } else if let Some(session) = &mut self.prefs.session {
            session.since = Some(now);
            self.start_meter();
            self.save();
        }
    }

    /// Android rebuilt the window. A game that ran until then stays in the console.
    pub fn rebuilt(&mut self, now: f64) {
        self.away = false;
        self.forget_tone();
        self.forget_widgets();
        self.forget_light();
        self.forget_steam_question();
        if self.trophies.state == State::Asking {
            // The answer went to the old window.
            self.trophies.state = State::Unknown;
        }
        self.wake(now);
        self.withdraw(now);
        self.ask_again();
        if self.view == View::Playing {
            self.pause(now);
        }
    }

    /// Another app covers the upper screen, so the lower one must not go dark by itself.
    pub fn behind(&mut self) {
        self.away = true;
        self.drop_strip();
        self.music.asked = false;
        self.sync_music(self.clock);
    }

    /// Nobody can see Cartigan.
    pub(crate) fn absent(&self) -> bool {
        self.away || self.asleep
    }

    /// Cartigan is in front again without the Home button. A running game closed by itself then.
    pub fn returned(&mut self, now: f64) {
        self.away = false;
        self.wake(now);
        if self.view == View::Playing && self.begun {
            self.sound(Sound::Eject);
            self.haptic(0.6);
            self.put_away(now);
        }
    }

    /// 0 when the Now Playing panel is fully lit, 1 when it is dimmed.
    pub fn dim(&self, now: f64) -> f32 {
        if self.view != View::Playing || !self.prefs.dim_while_playing {
            return 0.0;
        }
        if now - self.last_input >= self.dim_after() { 1.0 } else { 0.0 }
    }

    fn dim_after(&self) -> f64 {
        if self.panel == Panel::Closed { DIM_AFTER } else { DIM_READING }
    }

    /// Advances whatever runs by itself. Call before drawing.
    pub fn tick(&mut self, now: f64) {
        self.clock = now;
        self.sync_music(now);
        self.keep_erasing(now);
        self.keep_nudging(now);
        self.watch_device(now);
        if self.scraper.running {
            // It waited while a game ran.
            self.pump(now);
        }
        if self.toast.as_ref().is_some_and(|(_, until)| now >= *until) {
            self.toast = None;
            self.revision += 1;
        }
        if self.saver.is_none() && !self.asleep && self.saver_at().is_some_and(|at| now >= at) {
            self.saver = Some(now);
            self.revision += 1;
        }
        if self.view != View::Paused {
            self.hold = None;
        }
        if self.hold.is_some_and(|since| now - since >= HOLD) {
            self.start_eject(now);
        }
        if self.eject.is_some_and(|since| now - since >= EJECT) {
            self.put_away(now);
        }
        if let Some(late) = self.pending.as_ref().filter(|p| now >= p.until) {
            self.launch_failed(late.launch, "The card didn't answer. Check it and try again.", now);
        }
        if let View::Ritual { start } = self.view {
            let t = (now - start) as f32;
            while let Some((at, sound)) =
                RITUAL_SOUNDS.get(self.ritual_sound).filter(|(at, _)| t >= *at)
            {
                let _ = at;
                let disc = self.game().is_some_and(|game| die(&game.system).is_disc());
                self.sound(if disc && *sound == Sound::PowerOn { Sound::DiscSpin } else { *sound });
                if *sound == Sound::Insert {
                    self.haptic(1.0);
                }
                self.ritual_sound += 1;
            }
            if t >= RITUAL_FULL && self.pending.as_ref().is_some_and(|p| !p.due) {
                self.finish_ritual(now);
            }
        }
    }

    // Inspecting --------------------------------------------------------------------------------

    pub(crate) fn tools(&self) -> Vec<Tool> {
        let mut tools = vec![
            Tool::Play,
            Tool::Flip,
            Tool::Finish,
            Tool::Favorite,
            Tool::Shelves,
            Tool::Notes,
            Tool::Cover,
            Tool::Runs,
        ];
        if self.game().is_some_and(|game| self.discs.contains_key(&game.id)) {
            tools.push(Tool::Disc);
        }
        if self.game().is_some_and(|game| game.manual.is_some()) {
            tools.push(Tool::Manual);
        }
        tools
    }

    pub(crate) fn tool_label(&self, tool: Tool) -> String {
        match tool {
            Tool::Play => "Play".into(),
            Tool::Flip => "Turn over".into(),
            Tool::Finish => format!("Color: {}", FINISHES[self.finish()].0),
            Tool::Favorite if self.game().is_some_and(|game| self.is_favorite(&game.id)) => {
                "Remove favorite".into()
            }
            Tool::Favorite => "Add to favorites".into(),
            Tool::Shelves => match (self.shelves_of_game(), self.progress()) {
                (1, Some(stage)) => format!("Shelf: {}", stage.label()),
                (0, _) => "Put on a shelf".into(),
                (1, _) => "On 1 shelf".into(),
                (count, _) => format!("On {count} shelves"),
            },
            Tool::Notes if self.note().is_empty() => "Write a note".into(),
            Tool::Notes => "Read your note".into(),
            Tool::Cover => "Change cover".into(),
            Tool::Runs => {
                let game = self.game();
                game.and_then(|game| Some(self.player_label(&game.system, &self.player_of(game)?)))
                    .unwrap_or_else(|| "No emulator".into())
            }
            Tool::Disc => self.game().map_or_else(String::new, |game| {
                let last = self.discs.get(&game.id).and_then(|all| all.last());
                let number = |disc: Option<&Disc>| disc.map_or(1, |disc| disc.number);
                format!("Disc {} of {}", number(self.disc_of(&game.id)), number(last))
            }),
            Tool::Manual => "Read manual".into(),
        }
    }

    pub(crate) fn finish(&self) -> usize {
        self.shown.get(self.selected).map_or(0, |index| self.finish_of(*index))
    }

    pub(crate) fn finish_of(&self, index: usize) -> usize {
        self.prefs
            .finishes
            .get(&self.games[index].id)
            .copied()
            .filter(|index| *index < FINISHES.len())
            .unwrap_or(0)
    }

    fn change_finish(&mut self, step: usize, now: f64) {
        let Some(id) = self.game().map(|game| game.id.clone()) else { return };
        let finish = (self.finish() + step) % FINISHES.len();
        if finish == 0 {
            self.prefs.finishes.remove(&id);
        } else {
            self.prefs.finishes.insert(id, finish);
        }
        self.save();
        self.sound(Sound::Select);
        self.animate(now, 0.05);
    }

    fn turn(&mut self, yaw: f32, pitch: f32, seconds: f64, now: f64) {
        let time = self.seconds(seconds);
        let (yaw, pitch) =
            (self.yaw.target() + yaw, (self.pitch.target() + pitch).clamp(-1.1, 1.1));
        self.yaw.go(now, yaw, time);
        self.pitch.go(now, pitch, time);
        self.animate_upper(now, seconds + 0.02);
    }

    fn use_tool(&mut self, tool: Tool, now: f64) {
        match tool {
            Tool::Play => self.play(now),
            Tool::Flip => {
                self.turn(std::f32::consts::PI, 0.0, 0.5, now);
                self.sound(Sound::Move);
            }
            Tool::Finish => self.change_finish(1, now),
            Tool::Favorite => self.toggle_favorite(now),
            Tool::Shelves => self.open_panel(Panel::Shelves, now),
            Tool::Notes => self.open_notes(now),
            Tool::Cover => self.open_picker(now),
            Tool::Runs => self.open_runs(None, now),
            Tool::Disc => self.next_disc(now),
            Tool::Manual => self.open_manual(),
        }
    }

    /// Lists the emulators and cores for a system, or for the chosen game.
    fn open_runs(&mut self, system: Option<&str>, now: f64) {
        self.runs = match (system, self.game()) {
            (Some(system), _) => (system.to_owned(), None),
            (None, Some(game)) => (game.system.clone(), Some(game.id.clone())),
            _ => return self.sound(Sound::Edge),
        };
        self.open_menu(Menu::Runs, now);
        let rows = self.menu_rows(Menu::Runs);
        self.panel_row = rows.iter().position(|row| self.is_running_with(row)).unwrap_or(0);
        self.follow_menu(now);
    }

    /// Whether a row of that list is the choice right now.
    pub(crate) fn is_running_with(&self, row: &Row) -> bool {
        let Row::Runs(choice) = row else { return false };
        let (system, game) = &self.runs;
        match game {
            Some(game) => self.prefs.game_players.get(game) == choice.as_ref(),
            None => self.prefs.players.get(system) == choice.as_ref(),
        }
    }

    fn open_manual(&mut self) {
        let Some(game) = self.subject().map(|index| &self.games[index]) else { return };
        if let Some(uri) = game.manual.clone() {
            self.reading = Some(game.id.clone());
            self.effects.push(Effect::OpenManual(uri));
            self.sound(Sound::Select);
        }
    }

    /// The platform counted a manual's pages, or couldn't open it.
    pub fn manual_opened(&mut self, count: usize, now: f64) {
        let id = self.subject().map(|index| self.games[index].id.clone());
        let Some(id) = self.reading.take().filter(|asked| Some(asked) == id.as_ref()) else {
            return;
        };
        let over_game = matches!(self.view, View::Playing | View::Paused);
        if !over_game && self.view != View::Inspect {
            return;
        }
        if count == 0 {
            self.say("This manual can't be opened. Check the PDF in your ES-DE folder.", now);
            return;
        }
        // It opens where the player left it.
        let page = self.prefs.pages.get(&id).copied().unwrap_or(0).min(count - 1);
        if over_game {
            self.panel = Panel::Manual { page, count };
        } else {
            self.panel = Panel::Closed;
            self.view = View::Manual { page, count };
        }
        self.page_scroll = Tween::still(0.0);
        self.animate(now, 0.05);
    }

    fn turn_page(&mut self, forward: bool, now: f64) {
        let (page, count) = match (&mut self.view, &mut self.panel) {
            (View::Manual { page, count }, _) | (_, Panel::Manual { page, count }) => (page, count),
            _ => return,
        };
        let next = if forward { *page + 1 } else { page.wrapping_sub(1) };
        if next < *count {
            *page = next;
            self.page_scroll = Tween::still(0.0);
            if let Some(index) = self.subject() {
                self.prefs.pages.insert(self.games[index].id.clone(), next);
                self.save();
            }
            self.sound(Sound::Move);
        } else {
            self.sound(Sound::Edge);
        }
        self.animate(now, 0.05);
    }

    fn scroll_page(&mut self, down: bool, now: f64) {
        let to = self.page_scroll.target() + if down { 0.34 } else { -0.34 };
        let time = self.seconds(0.2);
        self.page_scroll.go(now, to.clamp(0.0, 1.0), time);
        self.animate(now, 0.22);
    }

    // Pages over the lower screen ---------------------------------------------------------------

    /// The game that a page is about: the one in the console, or the one taken out.
    pub(crate) fn subject(&self) -> Option<usize> {
        match self.view {
            View::Playing | View::Paused => self.session_game(),
            _ => self.shown.get(self.selected).copied(),
        }
    }

    pub(crate) fn note(&self) -> &str {
        let note = self.subject().and_then(|index| self.prefs.notes.get(&self.games[index].id));
        note.map_or("", String::as_str)
    }

    /// Whether the game stands on a shelf.
    pub(crate) fn on_shelf(&self, name: &str) -> bool {
        let Some(id) = self.subject().map(|index| &self.games[index].id) else { return false };
        self.prefs.shelves.get(name).is_some_and(|games| games.contains(id))
    }

    fn shelves_of_game(&self) -> usize {
        let own = self.prefs.shelves.keys().filter(|name| self.on_shelf(name)).count();
        own + usize::from(self.progress().is_some())
    }

    /// How far the player got with the game.
    pub(crate) fn progress(&self) -> Option<Progress> {
        let id = &self.games[self.subject()?].id;
        self.prefs.progress.get(id).copied()
    }

    /// Rows on the page of shelves: how far the player got, every shelf, then a new one.
    pub(crate) fn shelf_rows(&self) -> usize {
        Progress::ALL.len() + self.prefs.shelves.len() + 1
    }

    pub(crate) fn open_panel(&mut self, panel: Panel, now: f64) {
        self.panel = panel;
        self.panel_row = 0;
        self.begin_typing();
        self.page_scroll = Tween::still(0.0);
        self.sound(Sound::Open);
        self.unfold(now);
    }

    fn open_notes(&mut self, now: f64) {
        let writing = self.note().is_empty();
        self.open_panel(Panel::Notes { writing }, now);
    }

    pub(crate) fn open_menu(&mut self, menu: Menu, now: f64) {
        self.open_panel(Panel::Menu(menu), now);
        self.dock = None;
        if menu == Menu::Folders {
            self.panel_row = self.filter;
            self.follow_menu(now);
        }
    }

    pub(crate) fn close_panel(&mut self, now: f64) {
        self.music.trial = None;
        self.drop_draft();
        match std::mem::replace(&mut self.panel, Panel::Closed) {
            Panel::Closed => return,
            Panel::Menu(_) => self.show(now),
            Panel::Passport
            | Panel::Music
            | Panel::Studio
            | Panel::Covers
            | Panel::FolderMusic
            | Panel::Activity
            | Panel::Mixer
            | Panel::Equalizer
            | Panel::Hub
            | Panel::Tray
            | Panel::Widgets
            | Panel::Guide
            | Panel::Notices
            | Panel::Finds => {
                self.show(now);
            }
            Panel::Picker => {
                self.drop_picker();
                self.show(now);
            }
            Panel::Shelves | Panel::Name => {
                // A shelf disappears when its last game is taken off.
                self.prefs.shelves.retain(|_, games| !games.is_empty());
                self.rebuild_filters();
            }
            Panel::Notes { .. } => {
                if let Some(id) = self.subject().map(|index| self.games[index].id.clone()) {
                    if self.note().trim().is_empty() {
                        self.prefs.notes.remove(&id);
                    }
                }
            }
            Panel::Manual { .. } => self.art.keep_page(None),
        }
        self.save();
        self.animate(now, 0.05);
    }

    /// Labels of the buttons below a page.
    pub(crate) fn bar(&self) -> &'static [&'static str] {
        match self.panel {
            Panel::Closed
            | Panel::Menu(_)
            | Panel::Passport
            | Panel::Music
            | Panel::Studio
            | Panel::Covers
            | Panel::FolderMusic
            | Panel::Activity
            | Panel::Mixer
            | Panel::Equalizer
            | Panel::Hub
            | Panel::Tray
            | Panel::Widgets
            | Panel::Guide
            | Panel::Notices
            | Panel::Finds
            | Panel::Picker => &[],
            Panel::Notes { writing: false } => &["Close", "Write"],
            Panel::Notes { writing: true } => &["Done"],
            Panel::Shelves => &["Done"],
            Panel::Name => match self.naming {
                Naming::User
                | Naming::Key
                | Naming::GridKey
                | Naming::SteamUser
                | Naming::SteamKey => &["Cancel", "Paste"],
                _ => &["Cancel"],
            },
            Panel::Manual { .. } => &["Previous", "Close", "Next"],
        }
    }

    fn use_bar(&mut self, index: usize, now: f64) {
        match (self.panel, index) {
            (Panel::Notes { writing: false }, 1) => {
                self.panel = Panel::Notes { writing: true };
                self.begin_typing();
                self.sound(Sound::Select);
                self.animate(now, 0.05);
            }
            (Panel::Name, 0) => {
                self.named(now);
                self.sound(Sound::Back);
            }
            (Panel::Name, _) => self.effects.push(Effect::Paste),
            (Panel::Manual { .. }, 0) => self.turn_page(false, now),
            (Panel::Manual { .. }, 2) => self.turn_page(true, now),
            _ => {
                self.close_panel(now);
                self.sound(Sound::Back);
            }
        }
    }

    fn use_shelf(&mut self, row: usize, now: f64) {
        let Some(id) = self.subject().map(|index| self.games[index].id.clone()) else { return };
        self.panel_row = row;
        if let Some(stage) = Progress::ALL.get(row) {
            // A game stands on one of the three at most.
            if self.prefs.progress.remove(&id) != Some(*stage) {
                self.prefs.progress.insert(id, *stage);
            }
            self.save();
            self.sound(Sound::Select);
            return self.animate(now, 0.05);
        }
        let row = row - Progress::ALL.len();
        if let Some((_, games)) = self.prefs.shelves.iter_mut().nth(row) {
            if !games.remove(&id) {
                games.insert(id);
            }
            self.save();
            self.sound(Sound::Select);
            self.animate(now, 0.05);
        } else if row >= MAX_SHELVES {
            self.say("That's as many shelves as fit.", now);
            self.sound(Sound::Edge);
        } else {
            self.ask_name(Naming::Shelf, String::new(), now);
        }
    }

    /// Opens the keyboard for a short text that starts out as `draft`.
    pub(crate) fn ask_name(&mut self, naming: Naming, draft: String, now: f64) {
        self.naming = naming;
        self.draft = draft;
        self.open_panel(Panel::Name, now);
    }

    /// Leaves the keyboard for the page that opened it.
    fn named(&mut self, now: f64) {
        self.draft.clear();
        match self.naming {
            Naming::Shelf => self.open_panel(Panel::Shelves, now),
            Naming::Folder => self.open_menu(Menu::Folder, now),
            Naming::Nickname => self.open_room(Panel::Passport, Spot::Nickname, now),
            Naming::Color => self.open_room(Panel::Studio, Spot::Custom, now),
            Naming::User | Naming::Key => self.open_menu(Menu::Trophies, now),
            Naming::GridKey => self.open_room(Panel::Finds, Spot::GridKey, now),
            Naming::SteamUser | Naming::SteamKey => self.open_menu(Menu::Steam, now),
        }
    }

    /// Takes the text from the keyboard. What isn't right yet stays there.
    pub(crate) fn finish_name(&mut self, now: f64) {
        let text = self.draft.trim().to_owned();
        match self.naming {
            Naming::Shelf => {
                let game = self.subject().map(|index| self.games[index].id.clone());
                let Some(id) = game.filter(|_| !text.is_empty()) else {
                    return self.sound(Sound::Edge);
                };
                self.prefs.shelves.entry(text).or_default().insert(id);
            }
            Naming::Folder => {
                let Some(key) = self.folder_key() else { return self.named(now) };
                if text.is_empty() || text == self.usual_label(self.filter) {
                    self.prefs.folder_names.remove(&key);
                } else {
                    self.prefs.folder_names.insert(key, text);
                }
            }
            Naming::Nickname => self.prefs.nickname = text,
            Naming::Color => {
                let digits = text.trim_start_matches('#');
                match u32::from_str_radix(digits, 16) {
                    Ok(color) if digits.len() == 6 => self.tint_folder(Some(color)),
                    _ => {
                        self.say("Enter a color such as 359ACC", now);
                        return self.sound(Sound::Edge);
                    }
                }
            }
            Naming::GridKey => {
                self.set_grid_key(&text);
                return self.named(now);
            }
            Naming::User | Naming::Key | Naming::SteamUser | Naming::SteamKey
                if text.is_empty() =>
            {
                return self.sound(Sound::Edge);
            }
            Naming::SteamUser | Naming::SteamKey => {
                if let Some(next) = self.steam_named(self.naming, &text) {
                    self.sound(Sound::Select);
                    return self.ask_name(next, String::new(), now);
                }
                self.named(now);
                return self.ask_steam(now);
            }
            Naming::User => {
                // The key follows, and only both together are an account.
                self.trophies = Trophies::default();
                self.account = Some(Account { user: text, key: String::new() });
                return self.ask_name(Naming::Key, String::new(), now);
            }
            Naming::Key => {
                if let Some(account) = &mut self.account {
                    account.key = text;
                }
                self.effects.push(Effect::SaveAccount);
                self.named(now);
                return self.ask_trophies(now);
            }
        }
        self.save();
        self.named(now);
    }

    /// Types into the note, or the name that was asked for.
    /// How many letters fit into the text that is open.
    pub(crate) fn typing_limit(&self) -> usize {
        match (self.panel, self.naming) {
            (Panel::Closed, _) => 40,
            (Panel::Name, Naming::Shelf) => MAX_SHELF_NAME,
            (Panel::Name, Naming::Folder) => MAX_FOLDER_NAME,
            (Panel::Name, Naming::Nickname) => MAX_NICKNAME,
            (Panel::Name, Naming::Color) => 7,
            (Panel::Name, _) => MAX_KEY,
            _ => MAX_NOTE,
        }
    }

    /// Adds what was on the clipboard to the open text.
    pub fn paste(&mut self, text: &str, now: f64) {
        if self.panel != Panel::Name {
            return;
        }
        let room = MAX_KEY.saturating_sub(self.draft.chars().count());
        let text = text.trim().chars().filter(|c| !c.is_control() && !c.is_whitespace());
        self.draft.extend(text.take(room));
        self.typing.behind = 0;
        self.sound(Sound::Move);
        self.animate(now, 0.05);
    }

    // RetroAchievements -------------------------------------------------------------------------

    /// Whether there is a whole account. Without one, nobody is asked anything.
    fn signed_in(&self) -> bool {
        self.account.as_ref().is_some_and(|account| !account.key.is_empty())
    }

    fn ask_trophies(&mut self, now: f64) {
        if !self.signed_in() || self.trophies.state == State::Asking {
            return;
        }
        self.round += 1;
        self.trophies.state = State::Asking;
        self.ask_part(0);
        self.animate(now, 0.05);
    }

    fn ask_part(&mut self, part: usize) {
        if let Some(account) = &self.account {
            let url = account.url(part);
            self.effects.push(Effect::Ask { round: self.round, part, url });
        }
    }

    /// Takes an answer from RetroAchievements. `status` is the HTTP status, or 0 if there was no
    /// connection.
    pub fn answered(&mut self, round: u32, part: usize, status: u16, body: &str, now: f64) {
        if part >= steam::FIRST {
            return self.steam_answered(round, part, status, body, now);
        }
        let Some(account) = self.account.as_ref().filter(|_| round == self.round) else { return };
        if self.trophies.state != State::Asking {
            return;
        }
        self.trophies.answer(account, part, status, body);
        if self.trophies.state == State::Asking && part + 1 < PARTS {
            self.ask_part(part + 1);
        }
        self.animate(now, 0.05);
    }

    fn sign_out(&mut self, now: f64) {
        self.round += 1;
        self.account = None;
        self.trophies = Trophies::default();
        self.panel_row = 0;
        self.page_scroll = Tween::still(0.0);
        self.effects.push(Effect::SaveAccount);
        self.say("Your account is gone from this device", now);
    }

    fn panel_button(&mut self, button: Button, now: f64) {
        use Button::{A, B, Down, L1, Left, R1, Right, Start, Up, Y};
        if rooms::is_room(self.panel) {
            return self.room_button(button, now);
        }
        match (self.panel, button) {
            (Panel::Closed, _) => {}
            (Panel::Manual { .. }, Left | L1) => self.turn_page(false, now),
            (Panel::Manual { .. }, Right | R1 | A) => self.turn_page(true, now),
            (Panel::Manual { .. }, Up | Down) => self.scroll_page(button == Down, now),
            (Panel::Notes { writing: false }, Up | Down) => self.scroll_page(button == Down, now),
            (Panel::Notes { writing: false }, A | Y) => self.use_bar(1, now),
            (Panel::Shelves, Up | Down) => {
                match Self::step(self.panel_row, self.shelf_rows(), 1, button) {
                    Some(next) => {
                        self.panel_row = next;
                        let page = layout::shelves(self);
                        let row = next as f32;
                        let top = (row + 1.0 - page.visible).max(0.0);
                        let time = self.seconds(0.18);
                        self.page_scroll.go(now, self.page_scroll.target().clamp(top, row), time);
                        self.sound(Sound::Move);
                        self.animate(now, 0.2);
                    }
                    None => self.sound(Sound::Edge),
                }
            }
            (Panel::Menu(menu), Up | Down | Left | Right | A) => {
                let rows = self.menu_rows(menu);
                match (button, Self::step(self.panel_row, rows.len(), 1, button)) {
                    (Up | Down, Some(next)) => {
                        self.panel_row = next;
                        self.follow_menu(now);
                        self.sound(Sound::Move);
                    }
                    (Up | Down, None) => self.sound(Sound::Edge),
                    _ => self.use_row(&rows[self.panel_row.min(rows.len() - 1)], button, now),
                }
            }
            (Panel::Shelves, A) => self.use_shelf(self.panel_row, now),
            (Panel::Name, B) => self.use_bar(0, now),
            (_, B) => {
                self.sound(Sound::Back);
                // These belong to a page, and lead back to it.
                match self.panel {
                    Panel::Menu(Menu::Fit) => self.open_tones(now),
                    Panel::Menu(Menu::WidgetAdd | Menu::WidgetEdit) => self.open_widgets(now),
                    _ => self.close_panel(now),
                }
            }
            (Panel::Notes { writing: true }, Start) => self.use_bar(0, now),
            (Panel::Name, Start) => self.write(layout::DONE, now),
            (Panel::Name, Button::Select) if self.bar().len() > 1 => self.use_bar(1, now),
            (Panel::Notes { writing: true } | Panel::Name, _)
                if self.typing_button(button, now) => {}
            _ => self.sound(Sound::Edge),
        }
    }

    // Settings ----------------------------------------------------------------------------------

    /// The settings in the group that is showing.
    pub(crate) fn rows(&self) -> Vec<Row> {
        match self.settings_tab {
            0 => {
                vec![
                    Row::HomeApp,
                    Row::Face,
                    Row::Theme,
                    Row::Wallpaper,
                    Row::Waves,
                    Row::Quality,
                    Row::Motion,
                    Row::Wear,
                    Row::Arrange,
                    Row::Columns,
                ]
            }
            1 => {
                let mut rows = vec![Row::Ritual, Row::RomFolder];
                if (1..MAX_ROM_FOLDERS).contains(&self.folders[0].len()) {
                    rows.push(Row::AddRomFolder);
                }
                rows.extend([Row::EsDeFolder, Row::Scrape, Row::Rescan]);
                rows
            }
            2 => vec![
                Row::Power,
                Row::MusicOn,
                Row::Mixer,
                Row::Equalizer,
                Row::Sounds,
                Row::Clicks,
                Row::Letters,
                Row::Haptics,
                Row::ReducedMotion,
                Row::Saver,
                Row::Dim,
                Row::Swap,
                Row::ShowRate,
                Row::Ayn,
                Row::DeviceSettings,
            ],
            3 => {
                let systems = self.filters.iter().filter_map(|filter| match filter {
                    Filter::System(name) => Some(Row::Player(name.clone())),
                    _ => None,
                });
                let mut rows: Vec<Row> = systems.collect();
                rows.push(Row::AllApps);
                rows
            }
            _ => {
                let mut rows =
                    vec![Row::Guide, Row::Access, Row::Report, Row::Backup, Row::Restore];
                rows.extend(self.kept.map(|_| Row::GoBack));
                rows
            }
        }
    }

    pub(crate) fn menu_title(&self, menu: Menu) -> (String, String) {
        let count = self.closed.get(self.filter).map_or(0, |folder| folder.count);
        let titles = if count == 1 { "1 title".to_owned() } else { format!("{count} titles") };
        match menu {
            Menu::Quick => ("Quick controls".into(), "Left and right change a choice".into()),
            Menu::Folder => (self.filter_label(self.filter), titles),
            Menu::Folders => ("Folders".into(), "Go straight to another folder".into()),
            Menu::App => self.chosen_app().map_or_else(Default::default, |app| {
                let kind = self.kinds[self.apps_shown()[self.app_selected]].label();
                (app.label.clone(), kind.to_owned())
            }),
            Menu::Runs => {
                let (system, game) = &self.runs;
                let game = game.as_ref().and_then(|id| self.games.iter().position(|g| g.id == *id));
                match game {
                    Some(game) => (self.names[game].clone(), "Opens with".into()),
                    None => (format!("{system} games"), "Open with".into()),
                }
            }
            Menu::Power => ("Battery and screen".into(), self.power_line()),
            Menu::Access => {
                ("What Cartigan may do".into(), "Android asks you for each of them".into())
            }
            Menu::Profile => ("Your play time".into(), "Counted by Cartigan on this device".into()),
            Menu::Steam => ("Steam".into(), self.steam_line()),
            Menu::WidgetAdd => ("Add a widget".into(), "What your apps offer".into()),
            Menu::WidgetEdit => ("Your widgets".into(), "Press A to remove one".into()),
            Menu::Fit => (
                "Headphone correction".into(),
                "Lies under your own bands, on headphones only".into(),
            ),
            Menu::Beside => {
                let back = if self.strip.allowed {
                    "AYN button, then Close app, brings you back"
                } else {
                    "Tap the game, then press Home to come back"
                };
                ("App below the game".into(), back.into())
            }
            Menu::Trophies => {
                let text = match (&self.account, &self.trophies.state) {
                    _ if !self.signed_in() => "Optional. Nothing connects until you sign in.",
                    (_, State::Asking) => "Asking RetroAchievements",
                    (_, State::Failed(why)) => why,
                    (Some(account), _) => &account.user,
                    _ => "",
                };
                ("RetroAchievements".into(), text.into())
            }
        }
    }

    pub(crate) fn menu_rows(&self, menu: Menu) -> Vec<Row> {
        match menu {
            Menu::App => {
                let kept = self.chosen_app().is_some_and(|app| app.built_in);
                let last = if kept {
                    Row::Fact("Uninstall", "It came with the device".into())
                } else {
                    Row::Uninstall
                };
                vec![Row::OpenApp, Row::AppInfo, last]
            }
            Menu::Quick => {
                // As long as it does nothing, it comes first.
                let mut rows = if self.strip.allowed { vec![] } else { vec![Row::Ayn] };
                rows.extend([
                    Row::Mixer,
                    Row::Equalizer,
                    Row::Power,
                    Row::MusicRoom,
                    Row::Face,
                    Row::Theme,
                    Row::Sounds,
                    Row::Dim,
                    Row::Swap,
                    Row::AllApps,
                    Row::DeviceSettings,
                    Row::AllSettings,
                ]);
                rows
            }
            Menu::Folder => {
                let mut rows = vec![Row::FolderName, Row::FolderStudio, Row::FolderMusic];
                if !self.shown.is_empty() {
                    rows.extend([Row::FolderSort, Row::FolderView, Row::Columns]);
                }
                rows.extend([Row::FolderEarlier, Row::FolderLater]);
                rows
            }
            Menu::Power => self.power_rows(),
            Menu::Access => {
                vec![
                    Row::HomeApp,
                    Row::Ayn,
                    Row::Keys,
                    Row::MayRead,
                    Row::MayChange,
                    Row::DeviceSettings,
                ]
            }
            Menu::Folders => (0..self.filters.len()).map(Row::Folder).collect(),
            Menu::Runs => {
                let mut all = systems::choices(&self.runs.0, &self.installed);
                if self.runs_prepared() {
                    all.retain(|choice| systems::is_peanuts(choice));
                }
                std::iter::once(None).chain(all.into_iter().map(Some)).map(Row::Runs).collect()
            }
            Menu::Steam => self.steam_rows(),
            Menu::Beside => self.beside_rows(),
            Menu::Fit => self.fit_rows(),
            Menu::WidgetAdd | Menu::WidgetEdit => self.widget_rows(menu),
            Menu::Trophies if !self.signed_in() => vec![Row::SignIn, Row::Achievements],
            Menu::Trophies => {
                let trophies = &self.trophies;
                let mut rows = Vec::new();
                if trophies.state == State::Ready {
                    rows.push(Row::Fact("Hardcore points", trophies.points.to_string()));
                    if trophies.softcore > 0 {
                        rows.push(Row::Fact("Softcore points", trophies.softcore.to_string()));
                    }
                    rows.extend(trophies.games.iter().map(|game| {
                        Row::Fact("Played", format!("{}, {} of {}", game.title, game.got, game.of))
                    }));
                    rows.extend(
                        trophies
                            .latest
                            .iter()
                            .map(|(name, game)| Row::Fact("Unlocked", format!("{name}, {game}"))),
                    );
                }
                rows.extend([Row::Refresh, Row::Achievements, Row::SignOut]);
                rows
            }
            Menu::Profile => {
                let time = |seconds| duration(seconds).unwrap_or_else(|| "Under a minute".into());
                let played = &self.prefs.play_seconds;
                let mut rows = vec![Row::Fact("All games", time(played.values().sum()))];
                let mut most: Vec<(usize, u64)> = (0..self.games.len())
                    .filter_map(|i| Some((i, *played.get(&self.games[i].id)?)))
                    .collect();
                most.sort_by_key(|(_, seconds)| std::cmp::Reverse(*seconds));
                let places = ["Played most", "Second", "Third"];
                rows.extend(places.into_iter().zip(most).map(|(place, (game, seconds))| {
                    Row::Fact(place, format!("{}, {}", self.names[game], time(seconds)))
                }));
                rows.push(Row::Fact("Favorites", self.prefs.favorites.len().to_string()));
                rows
            }
        }
    }

    fn follow_menu(&mut self, now: f64) {
        let Panel::Menu(menu) = self.panel else { return };
        let page = layout::menu(self, menu);
        let row = self.panel_row as f32;
        let scroll = self.page_scroll.target().clamp((row + 1.0 - page.visible).max(0.0), row);
        let time = self.seconds(0.18);
        self.page_scroll.go(now, scroll, time);
        self.animate(now, 0.2);
        if menu == Menu::Folders {
            self.show(now);
        }
    }

    /// Presses a row with A, or moves its choice with left and right.
    fn use_row(&mut self, row: &Row, button: Button, now: f64) {
        let choice = matches!(
            row,
            Row::Quality
                | Row::Wear
                | Row::Theme
                | Row::Wallpaper
                | Row::Waves
                | Row::ShowRate
                | Row::Columns
                | Row::Face
                | Row::Ritual
                | Row::MusicOn
                | Row::Clicks
                | Row::Sounds
                | Row::Haptics
                | Row::Motion
                | Row::ReducedMotion
                | Row::Saver
                | Row::Dim
                | Row::Swap
                | Row::Player(_)
                | Row::FolderSort
                | Row::FolderView
                | Row::Arrange
                | Row::Mixer
                | Row::Letters
                | Row::Light
                | Row::LowerLight
                | Row::SameLight
                | Row::Timeout
                | Row::SteamLibrary
        );
        match (row, button) {
            (Row::Mixer, Button::A) => return self.open_mixer(now),
            (Row::Player(system), Button::A) => return self.open_runs(Some(system), now),
            _ => {}
        }
        if choice || button == Button::A {
            if self.use_power(row, button != Button::Left, button == Button::A, now) {
                return;
            }
            self.change_row(row, button != Button::Left, now);
        } else {
            self.sound(Sound::Edge);
        }
    }

    pub(crate) fn row_text(&self, row: &Row) -> (String, String) {
        let on = |value: bool| if value { "On" } else { "Off" }.to_owned();
        let folder = |kind: usize| match self.folders[kind].join(", ") {
            names if names.is_empty() => "Choose".to_owned(),
            names => names,
        };
        let (label, value): (&str, String) = match row {
            Row::Quality => ("Picture quality", self.prefs.quality.label().into()),
            Row::Wear => ("Wrap and wear on games", on(self.prefs.wear)),
            Row::Theme => ("Theme", self.prefs.theme.label().into()),
            Row::Wallpaper => ("Wallpaper", self.prefs.wallpaper.label().into()),
            Row::Waves => ("Moving wallpaper", on(self.prefs.waves)),
            Row::ShowRate => ("Show frame rate", on(self.prefs.show_rate)),
            Row::Columns => {
                // Next to the systems there is room for one less.
                let count = self.prefs.columns - usize::from(self.railed());
                ("Games per row", count.to_string())
            }
            Row::Face => ("Lower screen", self.prefs.face.label().into()),
            Row::Ritual => (
                "When you press Play",
                match self.prefs.ritual {
                    Ritual::Full => "Insert the game".into(),
                    Ritual::Quick => "Insert it quickly".into(),
                    Ritual::Off => "Start right away".into(),
                },
            ),
            Row::Mixer => ("Volume", self.loudness_text()),
            Row::Letters => ("Keyboard letters", self.prefs.letters.label().into()),
            Row::MusicOn => ("Music while you browse", on(self.prefs.music_on)),
            Row::Clicks => (
                "Sound style",
                if self.prefs.clicks { "Cartridge clicks" } else { "Chimes" }.into(),
            ),
            Row::Sounds => (
                "Sound effects",
                match self.prefs.volume {
                    0 => "Off".into(),
                    1 => "Quiet".into(),
                    2 => "Medium".into(),
                    _ => "Loud".into(),
                },
            ),
            Row::Haptics => ("Vibration", on(self.prefs.haptics)),
            Row::Motion => (
                "Game on the upper screen",
                match self.prefs.motion {
                    Motion::Sway => "Swings slowly".into(),
                    Motion::Turn => "Turns all the way".into(),
                    Motion::Still => "Stands still".into(),
                },
            ),
            Row::ReducedMotion => ("Reduce motion", on(self.prefs.reduced_motion)),
            Row::Saver => (
                "Screen saver",
                match self.prefs.saver_minutes {
                    0 => "Off".into(),
                    1 => "After 1 minute".into(),
                    minutes => format!("After {minutes} minutes"),
                },
            ),
            Row::Dim => (
                "Lower screen while playing",
                match (self.prefs.dim_while_playing, self.prefs.black_when_dim) {
                    (false, _) => "Stays on".into(),
                    (true, false) => "Dims to a clock".into(),
                    (true, true) => "Turns black".into(),
                },
            ),
            Row::Swap => ("Swap screens", on(self.prefs.swap_screens)),
            Row::RomFolder => (
                if self.folders[0].len() > 1 { "Replace ROMs folders" } else { "ROMs folder" },
                folder(0),
            ),
            Row::AddRomFolder => ("Another ROMs folder", "Add".into()),
            Row::EsDeFolder => ("ES-DE folder", folder(1)),
            Row::Scrape => (
                "Game art and info",
                match self.bare() {
                    _ if self.scraper.running => "Searching".into(),
                    0 => match self.dull() {
                        0 => "Every game has a cover".into(),
                        1 => "1 cover may get sharper".into(),
                        dull => format!("{dull} covers may get sharper"),
                    },
                    1 => "1 cover missing".into(),
                    count => format!("{count} covers missing"),
                },
            ),
            Row::Rescan => (
                "Look for new games",
                if self.library == LibraryState::Scanning { "Scanning" } else { "Scan" }.into(),
            ),
            Row::HomeApp => {
                let home = if self.power.device.home { "Cartigan" } else { "Choose" };
                ("Android Home app", home.into())
            }
            Row::Equalizer => ("Equalizer", self.tone_text()),
            Row::Power
            | Row::Light
            | Row::LowerLight
            | Row::SameLight
            | Row::Timeout
            | Row::SleepNow
            | Row::BatterySaver
            | Row::Access
            | Row::MayChange
            | Row::MayRead
            | Row::Keys
            | Row::Report => self.power_text(row),
            Row::Backup => ("Back up your choices and notes", "Save".into()),
            Row::Restore => ("Bring back a backup", "Open".into()),
            Row::GoBack if self.returned => ("Undo going back", "Undo".into()),
            Row::GoBack => {
                ("Go back to before the update", self.kept.map(date_text).unwrap_or_default())
            }
            Row::FolderName => ("Rename", self.filter_label(self.filter)),
            Row::FolderStudio => {
                let tint = self.folder_key().and_then(|key| self.prefs.folder_tints.get(&key));
                let name = SWATCHES.iter().find(|(_, color)| Some(color) == tint);
                let usual = if tint.is_some() { "Custom color" } else { "Color and cover" };
                ("Folder studio", name.map_or(usual, |(name, _)| name).into())
            }
            Row::FolderMusic => {
                let own = self.folder_key().and_then(|key| self.prefs.folder_tracks.get(&key));
                ("Folder music", own.map_or("Main", |track| TRACKS[*track]).into())
            }
            Row::FolderSort => {
                ("Sort games", self.sort_of(&self.filters[self.filter]).label().into())
            }
            Row::FolderView => {
                let own = self.folder_key().and_then(|key| self.prefs.folder_views.get(&key));
                let value = match own {
                    Some(view) => view.label().into(),
                    None => format!("Default ({})", self.prefs.arrange.label()),
                };
                ("Open as", value)
            }
            Row::Arrange => ("Open folders as", self.prefs.arrange.label().into()),
            Row::MusicRoom => (
                "Music room",
                if self.hears_music() { TRACKS[self.track()].into() } else { String::new() },
            ),
            Row::SignIn => ("Sign in", "Name and web API key".into()),
            Row::SignOut => ("Remove the account", "From this device".into()),
            Row::Refresh => ("Look again", String::new()),
            Row::FolderEarlier => ("Move forward", String::new()),
            Row::FolderLater => ("Move back", String::new()),
            Row::Folder(index) => {
                let count = self.closed.get(*index).map_or(0, |folder| folder.count);
                return (self.filter_label(*index), count.to_string());
            }
            Row::AllApps => ("All apps", self.apps.len().to_string()),
            Row::AllSettings => ("All settings", String::new()),
            Row::Guide => ("How Cartigan works", "Take the tour".into()),
            Row::DeviceSettings => ("Android settings", "Open".into()),
            Row::Ayn => ("AYN button", if self.strip.allowed { "On" } else { "Turn on" }.into()),
            Row::OpenApp => ("Open", String::new()),
            Row::AppInfo => ("App info", "Storage and permissions".into()),
            Row::Uninstall => ("Uninstall", "Android asks first".into()),
            Row::Achievements => ("Open the website", "In your browser".into()),
            Row::Fact(label, value) => return ((*label).to_owned(), value.clone()),
            Row::Beside(index) => {
                let name = self.apps.get(*index).map_or_else(String::new, |app| app.label.clone());
                return (name, self.kinds.get(*index).map_or("", |kind| kind.label()).into());
            }
            Row::FitOpen | Row::FitSite | Row::FitRemove => return self.fit_text(row),
            Row::WidgetAdd(_) | Row::WidgetRemove(_) => return self.widget_text(row),
            Row::Friend(name, value) => return (name.clone(), value.clone()),
            Row::SteamLibrary
            | Row::SteamSignIn
            | Row::SteamSignOut
            | Row::SteamRefresh
            | Row::SteamSite => return self.steam_text(row),
            Row::Player(system) => {
                let player = self.player(system);
                let value = player.map(|player| self.player_label(system, &player));
                let label =
                    if system == "Switch" { "Switch games open in".into() } else { system.clone() };
                return (label, value.unwrap_or_else(|| "No emulator found".into()));
            }
            Row::Runs(choice) => {
                let (system, game) = &self.runs;
                let label = match (choice, game) {
                    (Some(choice), _) => self.player_label(system, choice),
                    (None, Some(_)) => format!("Like all {system} games"),
                    (None, None) => "Automatic".into(),
                };
                let on = self.is_running_with(row);
                let value = match choice {
                    _ if on => "Chosen".to_owned(),
                    Some(_) => String::new(),
                    None => {
                        let usual = if game.is_some() {
                            self.usual_player(system, self.runs_prepared())
                        } else {
                            systems::choices(system, &self.installed).into_iter().next()
                        };
                        usual.map_or_else(String::new, |usual| self.player_label(system, &usual))
                    }
                };
                return (label, value);
            }
        };
        (label.to_owned(), value)
    }

    fn app_label(&self, package: &str) -> String {
        self.apps
            .iter()
            .find(|app| app.package == package)
            .map_or(package, |app| &app.label)
            .to_owned()
    }

    fn change_row(&mut self, row: &Row, forward: bool, now: f64) {
        let key = self.folder_key();
        let prefs = &mut self.prefs;
        match row {
            Row::Quality => {
                prefs.quality = next_of(&Quality::ALL, prefs.quality, forward);
                self.art.drop_large();
            }
            Row::Wear => prefs.wear = !prefs.wear,
            Row::Theme => {
                let at = ThemeName::ALL.iter().position(|t| *t == prefs.theme).unwrap_or(0);
                prefs.theme = ThemeName::ALL[(at + if forward { 1 } else { 2 }) % 3];
            }
            Row::Wallpaper => {
                let at = Wallpaper::ALL.iter().position(|w| *w == prefs.wallpaper).unwrap_or(0);
                let count = Wallpaper::ALL.len();
                prefs.wallpaper =
                    Wallpaper::ALL[(at + if forward { 1 } else { count - 1 }) % count];
            }
            Row::Waves => prefs.waves = !prefs.waves,
            Row::ShowRate => prefs.show_rate = !prefs.show_rate,
            Row::Columns => {
                prefs.columns = 3 + (prefs.columns - 3 + if forward { 1 } else { 3 }) % 4;
            }
            Row::Ritual => {
                const ORDER: [Ritual; 3] = [Ritual::Full, Ritual::Quick, Ritual::Off];
                let at = ORDER.iter().position(|r| *r == prefs.ritual).unwrap_or(0);
                prefs.ritual = ORDER[(at + if forward { 1 } else { 2 }) % 3];
            }
            Row::MusicOn => {
                prefs.music_on = !prefs.music_on;
                if prefs.music_on && prefs.music_volume == 0 {
                    prefs.music_volume = 65;
                }
                (self.music.on, self.music.asked) = (prefs.music_on, prefs.music_on);
            }
            Row::Clicks => prefs.clicks = !prefs.clicks,
            Row::Sounds => {
                let step = if forward { 1 } else { VOLUMES };
                prefs.volume = (prefs.volume + step) % (VOLUMES + 1);
            }
            Row::Haptics => prefs.haptics = !prefs.haptics,
            Row::ReducedMotion => prefs.reduced_motion = !prefs.reduced_motion,
            Row::Motion => {
                const ORDER: [Motion; 3] = [Motion::Sway, Motion::Turn, Motion::Still];
                let at = ORDER.iter().position(|m| *m == prefs.motion).unwrap_or(0);
                prefs.motion = ORDER[(at + if forward { 1 } else { 2 }) % 3];
            }
            Row::Saver => {
                const ORDER: [u8; 4] = [0, 1, 3, 10];
                let at = ORDER.iter().position(|m| *m == prefs.saver_minutes).unwrap_or(1);
                prefs.saver_minutes = ORDER[(at + if forward { 1 } else { 3 }) % 4];
            }
            Row::Dim => {
                const ORDER: [(bool, bool); 3] = [(true, false), (true, true), (false, false)];
                let state = (prefs.dim_while_playing, prefs.black_when_dim);
                let at = ORDER.iter().position(|o| *o == state).unwrap_or(2);
                (prefs.dim_while_playing, prefs.black_when_dim) =
                    ORDER[(at + if forward { 1 } else { 2 }) % 3];
            }
            Row::Swap => prefs.swap_screens = !prefs.swap_screens,
            Row::Letters => prefs.letters = next_of(&Letters::ALL, prefs.letters, forward),
            Row::Mixer => return self.nudge(Fader::Media, forward, now),
            Row::FolderName => {
                let own = self.folder_key().and_then(|key| self.prefs.folder_names.get(&key));
                let name = own.cloned().unwrap_or_default();
                return self.ask_name(Naming::Folder, name, now);
            }
            Row::FolderStudio => return self.open_studio(now),
            Row::FolderMusic => {
                let own = self.folder_key().and_then(|key| self.prefs.folder_tracks.get(&key));
                let spot = own.map_or(Spot::MainTrack, |track| Spot::FolderTrack(*track));
                return self.open_room(Panel::FolderMusic, spot, now);
            }
            Row::FolderSort => {
                let Some(key) = self.folder_key() else { return };
                let own = self.sort_of(&self.filters[self.filter]);
                let next = next_of(&Sort::ALL, own, forward);
                self.prefs.folder_sorts.insert(key, next);
                self.rearrange(now);
            }
            Row::FolderView => {
                let Some(key) = key else { return };
                let mut options = vec![None];
                options.extend(Arrange::ALL.map(Some));
                let own = prefs.folder_views.get(&key).copied();
                match next_of(&options, own, forward) {
                    Some(view) => prefs.folder_views.insert(key, view),
                    None => prefs.folder_views.remove(&key),
                };
                self.rearrange(now);
            }
            Row::Face => {
                prefs.face = next_of(&Face::ALL, prefs.face, forward);
                self.follow_folder(now, true);
                self.follow_selection(now, true);
            }
            Row::Arrange => {
                prefs.arrange = next_of(&Arrange::ALL, prefs.arrange, forward);
                self.rearrange(now);
            }
            Row::Guide => return self.open_guide(now),
            Row::MusicRoom => return self.open_room(Panel::Music, Spot::Power, now),
            Row::FitOpen | Row::FitSite | Row::FitRemove => return self.use_fit(row, now),
            Row::WidgetAdd(_) | Row::WidgetRemove(_) => return self.use_widget(row, now),
            Row::Beside(index) => return self.use_beside(*index, now),
            Row::SteamLibrary
            | Row::SteamSignIn
            | Row::SteamSignOut
            | Row::SteamRefresh
            | Row::SteamSite => return self.use_steam(row, now),
            Row::SignIn => return self.ask_name(Naming::User, String::new(), now),
            Row::SignOut => self.sign_out(now),
            Row::Refresh => {
                self.panel_row = 0;
                self.page_scroll = Tween::still(0.0);
                self.trophies.state = State::Unknown;
                self.ask_trophies(now);
            }
            Row::FolderEarlier | Row::FolderLater => {
                return self.move_folder(*row == Row::FolderLater, now);
            }
            Row::Folder(index) => {
                self.close_panel(now);
                return self.change_folder(*index, now);
            }
            Row::AllApps => {
                self.close_panel(now);
                return self.open_apps(now);
            }
            Row::AllSettings => {
                self.close_panel(now);
                return self.open_tab(Tab::Settings, now);
            }
            Row::DeviceSettings => {
                return self.effects.push(Effect::OpenAny(Any::DeviceSettings));
            }
            Row::Achievements => return self.effects.push(Effect::OpenAny(Any::Achievements)),
            Row::Ayn => return self.effects.push(Effect::Allow(Access::Ayn)),
            Row::OpenApp | Row::AppInfo | Row::Uninstall => {
                let Some(app) = self.chosen_app().cloned() else { return };
                self.close_panel(now);
                self.sound(Sound::Select);
                return self.effects.push(match row {
                    Row::OpenApp => Effect::OpenApp(app.package),
                    Row::AppInfo => Effect::AppInfo(app.package),
                    _ => Effect::Uninstall(app.package),
                });
            }
            // They went to [`App::use_power`].
            Row::Fact(..)
            | Row::Friend(..)
            | Row::Equalizer
            | Row::Power
            | Row::Light
            | Row::LowerLight
            | Row::SameLight
            | Row::Timeout
            | Row::SleepNow
            | Row::BatterySaver
            | Row::Access
            | Row::MayChange
            | Row::MayRead
            | Row::Keys
            | Row::Report => return,
            Row::Runs(choice) => {
                let inserted = self.session_game();
                let before = inserted.and_then(|index| self.player_of(&self.games[index]));
                let (system, game) = self.runs.clone();
                let prefs = &mut self.prefs;
                let (map, key) = match game {
                    Some(game) => (&mut prefs.game_players, game),
                    None => (&mut prefs.players, system),
                };
                match choice {
                    Some(choice) => map.insert(key, choice.clone()),
                    None => map.remove(&key),
                };
                let after = inserted.and_then(|index| self.player_of(&self.games[index]));
                if before != after && !self.fresh() {
                    let text = "The game in the console changes over after you take it out.";
                    self.say(text, now);
                }
                self.close_panel(now);
            }
            Row::RomFolder => return self.effects.push(Effect::PickRomFolder),
            Row::AddRomFolder => return self.effects.push(Effect::AddRomFolder),
            Row::EsDeFolder => return self.effects.push(Effect::PickEsDeFolder),
            Row::Backup => return self.effects.push(Effect::Backup),
            Row::Restore => return self.effects.push(Effect::Restore),
            Row::GoBack => return self.effects.push(Effect::GoBack { undo: self.returned }),
            Row::Rescan => return self.effects.push(Effect::Rescan),
            Row::Scrape => return self.open_finds(now),
            Row::HomeApp => return self.effects.push(Effect::ChooseHomeApp),
            Row::Player(system) => {
                let options = systems::choices(system, &self.installed);
                if options.is_empty() {
                    return self.say("Install an emulator for these games first.", now);
                }
                let own = self.player(system);
                let next = next_of(&options, own.unwrap_or_default(), forward);
                self.prefs.players.insert(system.clone(), next);
            }
        }
        self.follow_selection(now, true);
        self.save();
        self.sound(Sound::Toggle);
        self.animate(now, 0.05);
    }

    /// Shows the same game after the folder got another order or layout.
    fn rearrange(&mut self, now: f64) {
        let id = self.game().map(|game| game.id.clone());
        self.rebuild_filters();
        // A closed folder always starts at its first game.
        self.apply_filter(id.as_deref().filter(|_| self.inside), now);
    }

    /// Shows the open folder in the next way there is.
    pub(crate) fn next_layout(&mut self, now: f64) {
        let Some(key) = self.folder_key() else { return self.sound(Sound::Edge) };
        let next = next_of(&Arrange::ALL, self.arrange(), true);
        self.prefs.folder_views.insert(key, next);
        self.rearrange(now);
        self.unfold(now);
        self.say(next.label(), now);
        self.sound(Sound::Select);
        self.save();
    }

    fn move_folder(&mut self, later: bool, now: f64) {
        let last = self.filters.iter().rposition(|f| *f != Filter::Search).unwrap_or(0);
        let to = if later { self.filter + 1 } else { self.filter.wrapping_sub(1) };
        if to > last || self.filter > last {
            return self.sound(Sound::Edge);
        }
        let mut order: Vec<String> = self.filters.iter().filter_map(folder_key).collect();
        order.swap(self.filter, to);
        // A folder whose card is out keeps its place.
        self.prefs.folder_order = joined(&order, &self.prefs.folder_order);
        self.rebuild_filters();
        self.piece = Piece::Folder(self.filter);
        self.before = None;
        self.follow_folder(now, false);
        self.save();
        self.sound(Sound::Move);
        self.animate(now, 0.3);
    }

    /// Opens the folder with every app.
    pub(crate) fn open_apps(&mut self, now: f64) {
        let index = self.place_of(&Filter::Android);
        if self.filters[index] != Filter::Android {
            self.say("Still looking for your apps. Try again in a moment.", now);
            return self.sound(Sound::Edge);
        }
        self.filter = index;
        self.app_kind = None;
        self.app_selected = 0;
        self.app_scroll = Tween::still(0.0);
        self.apply_filter(None, now);
        self.open_folder(now);
    }

    /// Everything the player chose, wrote and played, for a file of their own.
    pub fn backup(&self) -> String {
        format!("{{\"cartigan\":1,\"choices\":{}}}", self.prefs.to_json())
    }

    /// The choices in a backup, or `None` if `text` isn't one.
    pub fn read_backup(text: &str) -> Option<Prefs> {
        let file: serde_json::Value = serde_json::from_str(text).ok()?;
        file.get("cartigan")?;
        Prefs::parse(&file.get("choices")?.to_string())
    }

    /// Brings back a backup. The game in the console and the clock stay as they are. Returns
    /// whether `text` was a backup.
    pub fn restore(&mut self, text: &str, now: f64) -> bool {
        let Some(prefs) = Self::read_backup(text) else {
            self.say("That file isn't a Cartigan backup, so nothing changed.", now);
            return false;
        };
        self.take_over(prefs, now);
        self.say("Your choices and notes are back.", now);
        true
    }

    /// Brings back the copy from before the last update, or undoes that.
    pub fn go_back(&mut self, prefs: Prefs, undo: bool, now: f64) {
        self.returned = !undo;
        self.take_over(prefs, now);
        let text = if undo {
            "Everything is as it was before you went back."
        } else {
            "Everything is as it was before the update."
        };
        self.say(text, now);
    }

    fn take_over(&mut self, mut prefs: Prefs, now: f64) {
        self.close_panel(now);
        prefs.session = self.prefs.session.take();
        let shelf = prefs.steam_library != self.prefs.steam_library;
        if let Some(Session { id, disc: Some(disc), .. }) = &prefs.session {
            prefs.discs.insert(id.clone(), disc.clone());
        }
        self.prefs = prefs;
        // They can be from before the discs of a game shared a case.
        self.join();
        if shelf {
            self.gather(now);
        }
        let id = self.game().map(|game| game.id.clone());
        self.rebuild_filters();
        self.show_game(id.as_deref(), now);
        self.follow_folder(now, true);
        self.save();
    }

    // Input -------------------------------------------------------------------------------------

    fn open_tab(&mut self, tab: Tab, now: f64) {
        self.view = View::Tab(tab);
        self.dock = None;
        self.page_scroll = Tween::still(0.0);
        self.row_selected = 0;
        self.follow_page(now);
        if tab == Tab::Search {
            self.begin_typing();
        }
        self.sound(Sound::Open);
        self.show(now);
        self.unfold(now);
    }

    /// Leaves the settings or the search for the page before it.
    fn leave(&mut self, now: f64) {
        if !self.inside && self.filters[self.filter] == Filter::Search {
            self.query.clear();
            self.rebuild_filters();
            self.apply_filter(None, now);
            self.follow_folder(now, true);
        }
        self.view = self.page();
        self.dock = None;
        self.sound(Sound::Back);
        self.show(now);
    }

    /// The buttons at the bottom of the page that is showing.
    pub(crate) fn dock_items(&self) -> Vec<Dock> {
        // While a game goes in, the page that it came from stays.
        match self.lower_page() {
            View::Tab(Tab::Home | Tab::Collection | Tab::Apps) => BUBBLES.to_vec(),
            _ => Vec::new(),
        }
    }

    /// Whether the open page has something to open or start.
    pub(crate) fn something_chosen(&self) -> bool {
        match self.lower_page() {
            View::Tab(Tab::Home) => true,
            View::Tab(Tab::Collection) => !self.shown.is_empty(),
            View::Tab(Tab::Apps) => !self.apps_shown().is_empty(),
            _ => false,
        }
    }

    fn choose_kind(&mut self, kind: Option<Kind>, now: f64) {
        if kind == self.app_kind {
            return self.sound(Sound::Edge);
        }
        self.app_kind = kind;
        self.app_selected = 0;
        self.app_scroll = Tween::still(0.0);
        self.glide(0, now);
        self.swap(now);
        self.sound(Sound::Slide);
    }

    /// The next kind of apps, or the one before.
    fn next_kind(&mut self, forward: bool, now: f64) {
        let kinds: Vec<_> = self
            .kinds_shown()
            .into_iter()
            .filter_map(|item| if let Dock::Kind(kind) = item { Some(kind) } else { None })
            .collect();
        let Some(own) = kinds.iter().position(|kind| *kind == self.app_kind) else {
            return self.sound(Sound::Edge);
        };
        let step = if forward { 1 } else { kinds.len() - 1 };
        self.choose_kind(kinds[(own + step) % kinds.len()], now);
    }

    pub(crate) fn use_dock(&mut self, item: Dock, now: f64) {
        match item {
            Dock::Quick => self.open_menu(Menu::Quick, now),
            Dock::Keyboard => self.open_tab(Tab::Search, now),
            Dock::Profile => {
                self.maker = 0;
                self.closeup = Tween::still(0.0);
                self.open_room(Panel::Passport, Spot::Nickname, now);
            }
            Dock::Music => self.open_room(Panel::Music, Spot::Power, now),
            Dock::Browser => self.open_any(Any::Browser),
            Dock::Trophies => {
                self.open_menu(Menu::Trophies, now);
                if self.trophies.state != State::Ready {
                    self.ask_trophies(now);
                }
            }
            Dock::Steam => self.open_steam(now),
            Dock::Settings => self.open_tab(Tab::Settings, now),
            Dock::Activity => self.open_diary(now),
            Dock::Power => self.open_menu(Menu::Power, now),
            Dock::Widgets => self.open_widgets(now),
            Dock::Notices => self.open_notices(now),
            Dock::Tray => self.open_tray(now),
            Dock::Pull => {
                self.tray = Tray::default();
                self.pull(now);
            }
            Dock::Kind(kind) => {
                let forward = Kind::ALL.iter().position(|k| Some(*k) == kind)
                    > Kind::ALL.iter().position(|k| Some(*k) == self.app_kind);
                self.forward = forward;
                self.choose_kind(kind, now);
            }
        }
    }

    fn open_any(&mut self, any: Any) {
        self.effects.push(Effect::OpenAny(any));
        self.sound(Sound::Select);
    }

    pub(crate) fn inspect(&mut self, now: f64) {
        if self.game().is_none() {
            return self.sound(Sound::Edge);
        }
        self.view = View::Inspect;
        self.dock = None;
        self.tool_selected = 0;
        self.sound(Sound::Open);
        self.show(now);
    }

    /// Keeps the selected app or setting on screen.
    fn follow_page(&mut self, now: f64) {
        match self.view {
            View::Tab(Tab::Apps) => self.follow_apps(now),
            View::Tab(Tab::Settings) => {
                let page = layout::settings(self);
                let row = self.row_selected as f32;
                let low = (row + 1.0 - page.visible).max(0.0);
                let scroll = self.page_scroll.target().clamp(low, row.max(low));
                let time = self.seconds(0.18);
                self.page_scroll.go(now, scroll, time);
                self.animate(now, 0.2);
            }
            _ => {}
        }
    }

    fn follow_apps(&mut self, now: f64) {
        let page = layout::apps(self);
        let row = (self.app_selected / page.columns) as f32;
        let low = (row + 1.0 - page.visible).max(0.0);
        let limit = page.limit(self.apps_shown().len());
        let scroll = self.app_scroll.target().clamp(low, row.max(low)).min(limit);
        let time = self.seconds(0.18);
        self.app_scroll.go(now, scroll, time);
        self.animate(now, 0.2);
    }

    /// Moves within a list of `count` items in rows of `columns`. `None` means it left the list.
    fn step(selected: usize, count: usize, columns: usize, button: Button) -> Option<usize> {
        let next = match button {
            Button::Left => selected.checked_sub(1)?,
            Button::Right => selected + 1,
            Button::Up => selected.checked_sub(columns)?,
            // From a full row above a short last row, Down still reaches the last item.
            Button::Down if selected / columns < count.saturating_sub(1) / columns => {
                (selected + columns).min(count - 1)
            }
            _ => return None,
        };
        (next < count).then_some(next)
    }

    /// The same on a page of cells. Left and right stop at the edge of a page beside the systems,
    /// and a page that goes on to the side is walked column by column.
    fn step_on(page: &Page, selected: usize, count: usize, button: Button) -> Option<usize> {
        let (place, last) = (selected % page.columns, page.columns - 1);
        let button = match (page.across, button) {
            (false, _) => button,
            (true, Button::Left) => Button::Up,
            (true, Button::Right) => Button::Down,
            (true, Button::Up) if place > 0 => Button::Left,
            (true, Button::Down) if place < last => Button::Right,
            _ => return None,
        };
        if !page.across && button == Button::Left && place == 0 {
            return None;
        }
        Self::step(selected, count, page.columns, button)
    }

    pub fn button(&mut self, button: Button, now: f64) {
        self.revision += 1;
        if self.eject.is_some() {
            return;
        }
        self.press_from(button);
        if button == Button::A {
            self.pressed = now;
            self.animate_screen(Screen::Lower, now, 0.22);
        }
        // The first press only wakes a dark screen.
        if self.wake(now) {
            return;
        }
        if self.strip_open() {
            return self.strip_button(button, now);
        }
        if self.panel != Panel::Closed {
            return self.panel_button(button, now);
        }
        use Button::{A, B, Down, L1, L2, Left, R1, R2, Right, Select, Start, Up, X, Y};
        if let Some(place) = self.dock {
            return self.dock_button(place, button, now);
        }
        match self.view {
            View::Ritual { .. } => match button {
                B => {
                    self.sound(Sound::Back);
                    self.cancel_ritual(now);
                }
                _ => self.finish_ritual(now),
            },
            View::Playing | View::Paused => {
                let tools = self.play_tools();
                match button {
                    Left | Right => {
                        let next = Self::step(self.play_selected, tools.len(), tools.len(), button);
                        self.sound(if next.is_some() { Sound::Move } else { Sound::Edge });
                        self.play_selected = next.unwrap_or(self.play_selected);
                    }
                    // Resuming waits for the release, because holding A ejects.
                    A if tools.get(self.play_selected) == Some(&PlayTool::Resume) => {
                        self.hold = Some(now);
                        self.animate(now, HOLD + 0.05);
                    }
                    A => {
                        if let Some(tool) = tools.get(self.play_selected) {
                            self.use_play_tool(*tool, now);
                        }
                    }
                    B if self.view == View::Paused => self.use_play_tool(PlayTool::Browse, now),
                    _ => {}
                }
            }
            View::Manual { .. } => match button {
                Left | L1 => self.turn_page(false, now),
                Right | R1 | A => self.turn_page(true, now),
                Up | Down => self.scroll_page(button == Down, now),
                B => {
                    self.view = View::Inspect;
                    self.art.keep_page(None);
                    self.sound(Sound::Back);
                    self.animate(now, 0.05);
                }
                _ => {}
            },
            View::Inspect => match button {
                A => {
                    if let Some(tool) = self.tools().get(self.tool_selected) {
                        self.use_tool(*tool, now);
                    }
                }
                B => {
                    self.sound(Sound::Back);
                    self.put_back(now);
                }
                X => self.toggle_favorite(now),
                Y => self.use_tool(Tool::Flip, now),
                L1 => self.turn(-0.5, 0.0, 0.25, now),
                R1 => self.turn(0.5, 0.0, 0.25, now),
                L2 => self.change_finish(FINISHES.len() - 1, now),
                R2 => self.change_finish(1, now),
                Start => self.play(now),
                _ => match Self::step(self.tool_selected, self.tools().len(), 2, button) {
                    Some(next) => {
                        self.tool_selected = next;
                        self.sound(Sound::Move);
                    }
                    None => self.sound(Sound::Edge),
                },
            },
            View::Tab(tab) => match (button, tab) {
                (Start, Tab::Settings) => self.leave(now),
                (Start, Tab::Search) => self.search_button(button, now),
                (Start, _) => self.open_tab(Tab::Settings, now),
                (Select, Tab::Apps) => self.close_folder(now),
                (Select, _) => self.open_apps(now),
                (_, Tab::Home) if self.needs_setup() => self.setup_button(button, now),
                (_, Tab::Home) => match button {
                    A => self.open_folder(now),
                    X => self.open_hub(now),
                    Y => self.open_menu(Menu::Folder, now),
                    Button::R3 => self.open_tray(now),
                    L1 | R1 => {
                        let home = layout::home(self);
                        let page = home.columns * (home.visible as usize).max(3);
                        let last = self.filters.len() - 1;
                        let to = if button == R1 {
                            (self.filter + page).min(last)
                        } else {
                            self.filter.saturating_sub(page)
                        };
                        self.choose_folder(to, now);
                    }
                    L2 | R2 if self.railed() => self.next_kind(button == R2, now),
                    B if self.filter != 0 => self.choose_folder(0, now),
                    Right if self.railed() => self.open_folder(now),
                    Left if self.railed() => self.sound(Sound::Edge),
                    Down if self.prefs.face == Face::Carousel => self.open_folder(now),
                    _ => {
                        let page = layout::home(self);
                        let next = Self::step_on(&page, self.filter, self.filters.len(), button);
                        match next {
                            Some(next) => self.choose_folder(next, now),
                            None => self.leave_list(button),
                        }
                    }
                },
                (_, Tab::Collection) => self.collection_button(button, now),
                (_, Tab::Apps) => match button {
                    A => self.act(Action::App(self.app_selected), now),
                    X => self.open_hub(now),
                    Y if self.chosen_app().is_some() => self.open_menu(Menu::App, now),
                    B => self.close_folder(now),
                    L1 | R1 => self.next_folder(button == R1, now),
                    L2 | R2 => self.next_kind(button == R2, now),
                    _ => {
                        let page = layout::apps(self);
                        let count = self.apps_shown().len();
                        match Self::step_on(&page, self.app_selected, count, button) {
                            Some(next) => {
                                self.glide(self.app_selected, now);
                                self.app_selected = next;
                                self.follow_page(now);
                                self.sound(Sound::Move);
                            }
                            None => self.leave_games(button, now),
                        }
                    }
                },
                (_, Tab::Settings) => {
                    let rows = self.rows();
                    match button {
                        A | Right | Left => {
                            let row = rows[self.row_selected.min(rows.len() - 1)].clone();
                            self.use_row(&row, button, now);
                        }
                        B => self.leave(now),
                        L1 | R1 => {
                            let step = if button == R1 { 1 } else { SETTINGS.len() - 1 };
                            self.act(
                                Action::Group((self.settings_tab + step) % SETTINGS.len()),
                                now,
                            );
                        }
                        _ => match Self::step(self.row_selected, rows.len(), 1, button) {
                            Some(next) => {
                                self.row_selected = next;
                                self.follow_page(now);
                                self.sound(Sound::Move);
                            }
                            None => self.sound(Sound::Edge),
                        },
                    }
                }
                (_, Tab::Search) => self.search_button(button, now),
            },
        }
    }

    /// Buttons that are down no longer count, for example because another window took over.
    pub fn let_go(&mut self) {
        self.hold = None;
        self.stop_erase();
        self.release_volume();
    }

    /// A button came up again. Only a paused game cares, where a short press of A resumes.
    pub fn button_up(&mut self, button: Button, now: f64) {
        if button == Button::X {
            self.stop_erase();
        }
        if button == Button::A && self.hold.take().is_some() && self.view == View::Paused {
            self.resume(now);
        }
    }

    pub(crate) fn play_tools(&self) -> Vec<PlayTool> {
        let paused = self.view == View::Paused;
        let mut tools =
            if paused { vec![PlayTool::Resume, PlayTool::Browse] } else { vec![PlayTool::Volume] };
        if paused && self.prefs.recent.len() > 1 {
            tools.push(PlayTool::Swap);
        }
        if self.subject().is_some_and(|index| self.games[index].manual.is_some()) {
            tools.push(PlayTool::Manual);
        }
        tools.push(PlayTool::Notes);
        if !paused {
            tools.push(PlayTool::Beside);
            tools.push(PlayTool::Dim);
        }
        tools.push(PlayTool::Eject);
        tools
    }

    /// Above the first and below the last one in a list are the bubbles.
    fn leave_list(&mut self, button: Button) {
        if matches!(button, Button::Up | Button::Down) {
            self.dock = Some(0);
            self.sound(Sound::Move);
        } else {
            self.sound(Sound::Edge);
        }
    }

    /// The same for the games and apps, which have the systems on their left.
    fn leave_games(&mut self, button: Button, now: f64) {
        if button == Button::Left && self.railed() {
            self.close_folder(now);
        } else {
            self.leave_list(button);
        }
    }

    /// The first start, before there is anything to show.
    fn setup_button(&mut self, button: Button, now: f64) {
        match button {
            Button::Up | Button::Down
                if self.setup_selected == usize::from(button == Button::Up) =>
            {
                self.setup_selected = 1 - self.setup_selected;
                self.sound(Sound::Move);
            }
            Button::A if self.library != LibraryState::Scanning => {
                self.act(Action::Setup(self.setup_selected), now)
            }
            _ => self.sound(Sound::Edge),
        }
    }

    fn next_folder(&mut self, forward: bool, now: f64) {
        let count = self.filters.len();
        let step = if forward { 1 } else { count - 1 };
        self.change_folder((self.filter + step) % count, now);
    }

    fn collection_button(&mut self, button: Button, now: f64) {
        match button {
            Button::A => self.act(Action::Game(self.selected), now),
            Button::B => self.close_folder(now),
            Button::X => self.open_hub(now),
            Button::Y => self.inspect(now),
            Button::L1 | Button::R1 => self.next_folder(button == Button::R1, now),
            Button::L2 | Button::R2 => self.jump(button == Button::R2, now),
            Button::R3 => self.next_layout(now),
            _ if self.arrange() != Arrange::Grid => self.walk(button, now),
            _ => {
                let page = layout::grid(self);
                match Self::step_on(&page, self.selected, self.shown.len(), button) {
                    Some(next) => self.select(next, now),
                    None => self.leave_games(button, now),
                }
            }
        }
    }

    /// Moves in a folder that isn't shown as a grid.
    fn walk(&mut self, button: Button, now: f64) {
        let sideways = matches!(button, Button::Left | Button::Right);
        let forward = matches!(button, Button::Right | Button::Down);
        let step = |by: usize| {
            if forward { Some(self.selected + by) } else { self.selected.checked_sub(by) }
        };
        let span = self.span();
        let next = match (self.arrange(), sideways) {
            (Arrange::Shelf | Arrange::Physical, true) | (Arrange::List, false) => step(1),
            (Arrange::List, true) => step(5).or(Some(0)).map(|to| to.min(span.len().max(1) - 1)),
            (Arrange::Categories, true) if forward => Some(span.end),
            (Arrange::Categories, true) => span.start.checked_sub(1).and_then(|last| {
                let all = self.categories();
                all.iter().find(|(_, range)| range.contains(&last)).map(|(_, range)| range.start)
            }),
            (Arrange::Categories, false) => step(1).filter(|to| span.contains(to)),
            _ => None,
        };
        match next.filter(|to| *to < self.shown.len()) {
            Some(to) if to != self.selected => self.select(to, now),
            _ => self.leave_games(button, now),
        }
    }

    fn search_button(&mut self, button: Button, now: f64) {
        match button {
            Button::B => {
                self.query.clear();
                let folder = self.filters[self.filter].clone();
                self.rebuild_filters();
                if folder == Filter::Search {
                    self.inside = false;
                    self.apply_filter(None, now);
                }
                self.leave(now);
            }
            Button::Start => self.write(layout::DONE, now),
            _ if self.typing_button(button, now) => {}
            _ => self.sound(Sound::Edge),
        }
    }

    /// Types a character from a hardware keyboard into the search field.
    pub fn type_char(&mut self, c: char, now: f64) {
        let writing = matches!(self.panel, Panel::Notes { writing: true } | Panel::Name);
        if writing || self.view == View::Tab(Tab::Search) {
            self.wake(now);
            self.act(Action::Key(c), now);
        }
    }

    pub(crate) fn search(&mut self, now: f64) {
        self.rebuild_filters();
        let index = self.filters.iter().position(|f| *f == Filter::Search).unwrap_or(0);
        self.filter = index;
        self.apply_filter(None, now);
    }

    fn use_play_tool(&mut self, tool: PlayTool, now: f64) {
        match tool {
            PlayTool::Volume => self.open_mixer(now),
            PlayTool::Beside => self.open_beside(now),
            PlayTool::Dim => {
                self.last_input = now - self.dim_after();
                self.animate(now, 0.02);
            }
            PlayTool::Manual => self.open_manual(),
            PlayTool::Notes => self.open_notes(now),
            PlayTool::Resume => self.resume(now),
            PlayTool::Swap => self.open_tray(now),
            PlayTool::Browse => {
                self.view = self.page();
                if self.inside {
                    self.follow_selection(now, true);
                } else {
                    self.follow_folder(now, true);
                }
                self.show(now);
                self.sound(Sound::Back);
            }
            PlayTool::Eject => {
                if self.view == View::Playing {
                    self.effects.push(Effect::ComeForward);
                    self.stop_clock(now);
                    self.view = View::Paused;
                    self.show(now);
                    self.rise(now);
                }
                self.start_eject(now);
            }
        }
    }

    pub(crate) fn act(&mut self, action: Action, now: f64) {
        match action {
            // Nobody aims at a game while its folder still opens.
            Action::Game(_) | Action::App(_) if now < self.opened + 0.3 => {}
            // Beside the systems a finger goes straight to the games.
            Action::Game(index) if !self.inside => {
                self.open_folder(now);
                if index != self.selected {
                    self.select(index, now);
                }
            }
            Action::Game(index) if index == self.selected => self.play(now),
            Action::Game(index) => self.select(index, now),
            Action::Folder(index) if self.inside => {
                let wanted = self.filters.get(index).cloned();
                self.close_folder(now);
                let place = self.filters.iter().position(|filter| Some(filter) == wanted.as_ref());
                if let Some(place) = place.filter(|place| *place != self.filter) {
                    self.choose_folder(place, now);
                }
            }
            Action::Folder(index) if index == self.filter => self.open_folder(now),
            Action::Folder(index) => self.choose_folder(index, now),
            Action::Dock(item) => self.use_dock(item, now),
            // While a bubble has the buttons, the large key opens that one.
            Action::Primary => match self.left_dock.take() {
                Some(place) if place < self.dock_items().len() => {
                    self.use_dock(self.dock_items()[place], now);
                }
                _ => self.button(Button::A, now),
            },
            Action::Press(button) => self.button(button, now),
            Action::Group(index) => {
                self.settings_tab = index;
                self.row_selected = 0;
                self.page_scroll = Tween::still(0.0);
                self.sound(Sound::Slide);
                self.animate(now, 0.05);
            }
            Action::Menu(row) => {
                let Panel::Menu(menu) = self.panel else { return };
                self.panel_row = row;
                if let Some(row) = self.menu_rows(menu).get(row).cloned() {
                    self.use_row(&row, Button::A, now);
                }
            }
            Action::App(index) => {
                let app = self.apps_shown().get(index).map(|app| self.apps[*app].clone());
                if let Some(app) = app {
                    self.app_selected = index;
                    if !self.inside {
                        self.open_folder(now);
                    }
                    self.effects.push(Effect::OpenApp(app.package.clone()));
                    self.sound(Sound::Select);
                }
            }
            Action::Row(index) => {
                self.row_selected = index;
                if let Some(row) = self.rows().get(index).cloned() {
                    self.use_row(&row, Button::A, now);
                }
            }
            Action::Tool(index) => {
                self.tool_selected = index;
                if let Some(tool) = self.tools().get(index) {
                    self.use_tool(*tool, now);
                }
            }
            Action::Play(tool) => self.use_play_tool(tool, now),
            Action::Setup(index) => {
                let effect =
                    if index == 0 { Effect::PickRomFolder } else { Effect::PickEsDeFolder };
                self.effects.push(effect);
                self.sound(Sound::Select);
            }
            Action::Bar(index) => self.use_bar(index, now),
            Action::Shelf(row) => self.use_shelf(row, now),
            Action::Key(c) => self.write(c, now),
            Action::Guess(index) => self.take_guess(index, now),
            // A finger on it already did that.
            Action::Strip(Grip::Step(..)) => {}
            Action::Strip(grip) => self.use_grip(grip, now),
            Action::Fader(index, share) => {
                self.set_loudness(Fader::ALL[index], share, now);
                self.save();
            }
            // The finger set it on its way.
            Action::Band(..) => self.save(),
            Action::Spot(spot) => self.use_spot(spot, now),
            Action::Seek(share) => {
                self.seek(f64::from(share) * crate::music::duration(self.track()), now);
            }
            Action::Page(forward) => self.turn_page(forward, now),
            Action::Back => self.button(Button::B, now),
            Action::Skip => self.finish_ritual(now),
        }
    }

    /// Lets go of a message under a finger, because another one may be there now.
    pub(crate) fn forget_notice_press(&mut self) {
        if let Some(drag) = &mut self.drag {
            if matches!(drag.action, Some(Action::Spot(Spot::Notice(_) | Spot::Dismiss(_)))) {
                drag.action = None;
            }
        }
    }

    /// Handles a finger. Positions are in pixels of the touched screen.
    pub fn touch(&mut self, screen: Screen, touch: Touch, x: f32, y: f32, now: f64) {
        self.revision += 1;
        if self.eject.is_some() {
            self.drag = None;
            return;
        }
        let unit = layout::unit(self.size(screen), screen);
        if screen == Screen::Lower {
            let side = 52.0 * layout::lower(self);
            self.source = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
        }
        match touch {
            Touch::Down => {
                if self.wake(now) {
                    return;
                }
                if self.strip_open() {
                    (self.drag, self.list) = (None, None);
                    match self.grip(screen, x, y) {
                        Err(()) => self.close_strip(now),
                        Ok(None) => {}
                        Ok(Some(grip)) => {
                            self.touch_down(Some(Action::Strip(grip)), now);
                            if let Grip::Level(..) | Grip::Step(..) = grip {
                                self.use_grip(grip, now);
                            }
                            self.drag = Some(Drag {
                                x,
                                y,
                                last: (x, y),
                                time: now,
                                velocity: 0.0,
                                moved: false,
                                action: Some(Action::Strip(grip)),
                            });
                        }
                    }
                    return;
                }
                if screen == Screen::Lower && self.tap_banner(x, y, now) {
                    self.drag = None;
                    return;
                }
                self.left_dock = self.dock.take();
                self.swipe = 0.0;
                let action = layout::hit(self, screen, x, y, now);
                // A finger on a moving list stops it.
                for tween in
                    [&mut self.scroll, &mut self.page_scroll, &mut self.app_scroll, &mut self.rail]
                {
                    *tween = Tween::still(tween.at(now));
                }
                let action = match action {
                    Some(Action::Key(layout::ERASE)) => {
                        self.hold_erase(now);
                        None
                    }
                    Some(Action::Spot(Spot::Nudge(index, up))) => {
                        self.spot = Spot::Fader(index);
                        self.hold_volume(Fader::ALL[index], up, now);
                        action
                    }
                    Some(Action::Band(index, share)) => {
                        self.spot = Spot::Band(index);
                        self.set_band(index, share, now);
                        action
                    }
                    Some(Action::Fader(index, share)) => {
                        self.spot = Spot::Fader(index);
                        self.set_loudness(Fader::ALL[index], share, now);
                        action
                    }
                    _ => action,
                };
                self.list = (screen == Screen::Lower).then(|| self.list_at(x, y)).flatten();
                self.touch_down(action, now);
                self.drag = Some(Drag {
                    x,
                    y,
                    last: (x, y),
                    time: now,
                    velocity: 0.0,
                    moved: false,
                    action,
                });
            }
            Touch::Move => {
                let Some(mut drag) = self.drag.take() else { return };
                self.last_input = now;
                if let Some(Action::Fader(index, _)) = drag.action {
                    if let Some(share) = crate::mixer::follow(self, index, x) {
                        drag.action = Some(Action::Fader(index, share));
                        self.set_loudness(Fader::ALL[index], share, now);
                    }
                    self.drag = Some(drag);
                    return;
                }
                if let Some(Action::Band(index, _)) = drag.action {
                    if let Some(share) = crate::tones::follow(self, index, y) {
                        self.set_band(index, share, now);
                    }
                    self.drag = Some(drag);
                    return;
                }
                if let Some(Action::Strip(Grip::Level(fader, _))) = drag.action {
                    let grip = Grip::Level(fader, self.along_strip(screen, x));
                    drag.action = Some(Action::Strip(grip));
                    self.use_grip(grip, now);
                    self.drag = Some(drag);
                    return;
                }
                if let Some(Action::Seek(share)) = &mut drag.action {
                    let bar = layout::seek_bar(self);
                    *share = ((x - bar.x) / bar.w).clamp(0.0, 0.999);
                    self.drag = Some(drag);
                    return;
                }
                if (x - drag.x).hypot(y - drag.y) > 10.0 * unit {
                    drag.moved = true;
                    self.touch_up(now);
                }
                if drag.moved && !matches!(drag.action, Some(Action::Strip(_))) {
                    let (dx, dy) = (x - drag.last.0, y - drag.last.1);
                    self.drag_by(screen, dx, dy, now, &mut drag.velocity, now - drag.time);
                    drag.last = (x, y);
                    drag.time = now;
                }
                self.drag = Some(drag);
            }
            Touch::Up => {
                self.stop_erase();
                self.release_volume();
                self.touch_up(now);
                let Some(drag) = self.drag.take() else { return };
                if !drag.moved {
                    // The finger may have stopped a list between two rows.
                    if self.list == Some(List::Folders) {
                        self.follow_folder(now, false);
                    } else {
                        self.fling(0.0, now);
                    }
                    if let Some(action) = drag.action {
                        self.act(action, now);
                    }
                } else {
                    self.fling(if now - drag.time < 0.08 { drag.velocity } else { 0.0 }, now);
                }
            }
            Touch::Cancel => {
                self.stop_erase();
                self.release_volume();
                self.touch_up(now);
                let drag = self.drag.take().and_then(|drag| drag.action);
                if matches!(drag, Some(Action::Band(..) | Action::Fader(..))) {
                    // The slider moved already.
                    self.save();
                }
                self.fling(0.0, now);
            }
        }
    }

    fn drag_by(
        &mut self,
        screen: Screen,
        dx: f32,
        dy: f32,
        now: f64,
        velocity: &mut f32,
        elapsed: f64,
    ) {
        let on_lower = screen == Screen::Lower;
        match (self.view, self.panel) {
            (View::Manual { .. }, _) if !on_lower => return self.drag_page(dy, now),
            (_, Panel::Manual { .. } | Panel::Notes { writing: false }) if on_lower => {
                return self.drag_page(dy, now);
            }
            (_, Panel::Shelves) if on_lower => {
                let page = layout::shelves(self);
                let limit = (self.shelf_rows() as f32 - page.visible).max(0.0);
                let to = (self.page_scroll.at(now) - dy / page.cell.1).clamp(0.0, limit);
                self.page_scroll = Tween::still(to);
                return;
            }
            (_, Panel::Menu(menu)) if on_lower => {
                let page = layout::menu(self, menu);
                let limit = (self.menu_rows(menu).len() as f32 - page.visible).max(0.0);
                let to = (self.page_scroll.at(now) - dy / page.cell.1).clamp(0.0, limit);
                self.page_scroll = Tween::still(to);
                return;
            }
            (_, Panel::Closed) => {}
            _ if on_lower => return,
            _ => {}
        }
        if self.view == View::Inspect {
            let size = self.size(screen);
            self.turn(dx / size.1 * 4.0, dy / size.1 * 3.0, 0.0, now);
            self.animate(now, 0.02);
            return;
        }
        if screen == Screen::Upper {
            return;
        }
        let Some(list) = self.list else { return };
        if self.walks(list) {
            if !self.inside {
                self.open_folder(now);
            }
            self.swipe -= dx / layout::lower(self);
            // The finger takes the next game along after a part of the way.
            let far = if self.arrange() == Arrange::Shelf { 62.0 } else { 90.0 };
            if self.swipe.abs() >= far {
                let step = if self.swipe > 0.0 { Button::Right } else { Button::Left };
                self.swipe -= far.copysign(self.swipe);
                let last = self.shown.len().saturating_sub(1);
                if self.selected != if step == Button::Right { last } else { 0 } {
                    self.walk(step, now);
                }
            }
            return;
        }
        let (page, count, scroll) = self.moves(list);
        let limit = page.limit(count);
        let mut rows = -(if page.across { dx } else { dy }) / page.pitch();
        if elapsed > 0.0 {
            *velocity = *velocity * 0.4 + 0.6 * rows / elapsed as f32;
        }
        // Beyond the end it follows the finger only a little.
        let from = scroll.at(now);
        if from + rows < 0.0 || from + rows > limit {
            rows *= 0.35;
        }
        *scroll = Tween::still((from + rows).clamp(-0.5, limit + 0.5));
    }

    /// Whether a finger goes through the games one by one, instead of moving a list.
    fn walks(&self, list: List) -> bool {
        list == List::Games && matches!(self.arrange(), Arrange::Shelf | Arrange::Physical)
    }

    /// The list under a finger.
    fn list_at(&self, x: f32, y: f32) -> Option<List> {
        let View::Tab(tab) = self.view else { return None };
        let inside = if self.holds_apps() { List::Apps } else { List::Games };
        match tab {
            Tab::Settings => Some(List::Rows),
            Tab::Search => None,
            _ if self.needs_setup() => None,
            _ if self.railed() => {
                let rail = layout::rail(self).area.contains(x, y);
                Some(if rail { List::Folders } else { inside })
            }
            Tab::Home => Some(List::Folders),
            _ => Some(inside),
        }
    }

    /// The page of a list, how much is in it, and where it is.
    fn moves(&mut self, list: List) -> (Page, usize, &mut Tween) {
        match list {
            List::Folders => (layout::home(self), self.filters.len(), &mut self.rail),
            List::Games => (layout::grid(self), self.span().len(), &mut self.scroll),
            List::Apps => (layout::apps(self), self.apps_shown().len(), &mut self.app_scroll),
            List::Rows => (layout::settings(self), self.rows().len(), &mut self.page_scroll),
        }
    }

    fn drag_page(&mut self, dy: f32, now: f64) {
        if self.page_overflow > 0.0 {
            let to = (self.page_scroll.at(now) - dy / self.page_overflow).clamp(0.0, 1.0);
            self.page_scroll = Tween::still(to);
        }
    }

    fn fling(&mut self, velocity: f32, now: f64) {
        let Some(list) = self.list.filter(|list| !self.walks(*list)) else { return };
        if self.panel != Panel::Closed {
            return;
        }
        let one = list == List::Folders && self.prefs.face == Face::Carousel;
        let (page, count, scroll) = self.moves(list);
        let limit = page.limit(count);
        let from = scroll.at(now);
        let out = !(-0.001..=limit + 0.001).contains(&from);
        // An ease-out cubic leaves at three times its average speed, so motion continues smoothly.
        let mut to = from + velocity * 0.8 / 3.0;
        // Pages with whole rows also stop on one.
        let whole = page.across || (page.visible - page.visible.round()).abs() < 0.01;
        if whole && (to - limit).abs() > (to - to.round()).abs() {
            to = to.round();
        } else if velocity.abs() < 0.5 && !out {
            return;
        }
        let to = to.clamp(0.0, limit);
        let time = if velocity.abs() < 0.5 { 0.24 } else { 0.8 };
        let time = if one { 0.4 } else { time };
        scroll.go(now, to, time);
        if one && to as usize != self.filter {
            self.choose_folder(to as usize, now);
        }
        self.animate(now, time + 0.02);
    }

    /// Turns the inspected game with an analog stick. `dt` is the time since the last call.
    pub fn stick(&mut self, x: f32, y: f32, dt: f32, now: f64) {
        if x.hypot(y) <= 0.15 {
            return;
        }
        if self.saver.is_some() || self.view == View::Inspect {
            self.wake(now);
        }
        if self.view == View::Inspect {
            self.turn(x * dt * 3.5, y * dt * 2.5, 0.0, now);
            self.animate_upper(now, 0.05);
        }
    }

    // Pictures ----------------------------------------------------------------------------------

    /// The size of the pictures for the upper screen.
    fn large(&self) -> (u32, u32) {
        match self.prefs.quality {
            Quality::Best => LARGE,
            Quality::Smooth => LARGE_SMOOTH,
        }
    }

    /// A picture was drawn at `now`, and the next one follows at once if `moving`. Says it once
    /// if the best quality is too slow for smooth movement here.
    pub fn drawn(&mut self, screen: Screen, now: f64, moving: bool) {
        /// Seconds of movement to look at, and pictures per second that are enough.
        const LOOK: f64 = 4.0;
        const ENOUGH: f64 = 50.0;
        /// After this long, Cartigan was away and not slow.
        const PAUSE: f64 = 2.0;
        let strain = &mut self.strain[screen as usize];
        if self.prefs.quality != Quality::Best || self.warned {
            return *strain = Default::default();
        }
        if let Some(last) = strain.0.replace(now).filter(|last| now - last < PAUSE) {
            strain.1 += 1;
            strain.2 += (now - last).max(0.0);
        }
        if !moving {
            strain.0 = None;
        }
        let (_, count, seconds) = *strain;
        if seconds < LOOK {
            return;
        }
        *strain = Default::default();
        let rate = f64::from(count) / seconds;
        if rate < ENOUGH {
            self.warned = true;
            let rate = rate.round().max(1.0);
            let text = format!(
                "Best draws {rate} pictures a second here. Smooth is in Settings, Picture quality."
            );
            self.say(text, now);
        }
    }

    /// The light of the best quality doesn't work on this device.
    pub fn best_failed(&mut self, now: f64) {
        if self.prefs.quality == Quality::Best {
            self.prefs.quality = Quality::Smooth;
            self.art.drop_large();
            self.save();
            self.say("This device can't draw the best quality, so it is on Smooth again.", now);
        }
    }

    pub(crate) fn cover(&mut self, index: usize, large: bool) -> Option<Arc<Image>> {
        let most = self.large();
        let own = self.cover_uri(index);
        let game = &self.games[index];
        let key = if large { format!("large:{}", game.id) } else { format!("small:{}", game.id) };
        self.art.get(&key, || {
            let max = if large { most } else { ART_CELL };
            let printed = Source::Label {
                title: self.names[index].clone(),
                system: game.system.clone(),
                on_disc: false,
            };
            match own {
                Some(uri) => (Source::Uri(uri), Some(printed), max),
                None => (printed, None, max),
            }
        })
    }

    /// The picture on the front of the cartridge or disc: its own scan, or else the cover.
    pub(crate) fn label_art(&mut self, index: usize, large: bool) -> Option<Arc<Image>> {
        let own = self.cover_uri(index);
        let game = &self.games[index];
        let on_disc = die(&game.system).is_disc();
        let most = self.large();
        let scan = match (&game.media_image, &own) {
            // Cartridges have a label, and a photo of a whole cartridge doesn't belong on it.
            (Some(scan), own) if on_disc || own.is_none() => Some(scan.clone()),
            // Printed for its round shape.
            (None, None) if on_disc => None,
            _ => return self.cover(index, large),
        };
        let key = format!("{}:label:{}", if large { "large" } else { "small" }, game.id);
        self.art.get(&key, || {
            let max = match (large, on_disc) {
                (true, true) => (most.0, most.0),
                (true, false) => most,
                (false, _) => ART_CELL,
            };
            let printed = Source::Label {
                title: self.names[index].clone(),
                system: game.system.clone(),
                on_disc,
            };
            match scan {
                Some(scan) => (Source::Uri(scan), Some(printed), max),
                None => (printed, None, max),
            }
        })
    }

    pub(crate) fn app_icon(&mut self, index: usize) -> Option<Arc<Image>> {
        let package = self.apps[index].package.clone();
        self.package_icon(&package)
    }

    pub(crate) fn package_icon(&mut self, package: &str) -> Option<Arc<Image>> {
        let source = || (Source::App(package.to_owned()), None, (384, 384));
        self.art.get(&format!("app:{package}"), source)
    }

    pub(crate) fn back_cover(&mut self, index: usize) -> Option<Arc<Image>> {
        let most = self.large();
        let game = &self.games[index];
        self.art.get(&format!("large:back:{}", game.id), || {
            let printed = Source::Back {
                title: self.names[index].clone(),
                text: game.description.clone().unwrap_or_default(),
            };
            match &game.back_cover {
                Some(uri) => (Source::Uri(uri.clone()), Some(printed), most),
                None => (printed, None, (1056, 1408)),
            }
        })
    }

    /// Total play time by game, for tests and exports.
    pub fn play_seconds(&self) -> &BTreeMap<String, u64> {
        &self.prefs.play_seconds
    }
}

/// The choice after or before one, around the end.
fn next_of<T: Clone + PartialEq>(options: &[T], own: T, forward: bool) -> T {
    let at = options.iter().position(|option| *option == own).unwrap_or(0);
    options[(at + if forward { 1 } else { options.len() - 1 }) % options.len()].clone()
}

/// Names a folder in the saved choices. Search results aren't a folder.
fn folder_key(filter: &Filter) -> Option<String> {
    Some(match filter {
        Filter::All => "all".into(),
        Filter::Favorites => "favorites".into(),
        Filter::Recent => "recent".into(),
        Filter::Media => "media".into(),
        Filter::Android => "android".into(),
        Filter::Progress(stage) => format!("progress:{}", stage.label()),
        Filter::Shelf(name) => format!("shelf:{name}"),
        Filter::System(name) => format!("system:{name}"),
        Filter::Search => return None,
    })
}

/// "2 h 5 min", or `None` for less than a minute.
pub fn duration(seconds: u64) -> Option<String> {
    match (seconds / 3600, seconds / 60 % 60) {
        (0, 0) => None,
        (0, minutes) => Some(format!("{minutes} min")),
        (hours, 0) => Some(format!("{hours} h")),
        (hours, minutes) => Some(format!("{hours} h {minutes} min")),
    }
}

pub(crate) fn display_name(game: &Game) -> String {
    let cleaned = || Some(titles::clean(&game.title)).filter(|name| !name.is_empty());
    game.library_title.clone().or_else(cleaned).unwrap_or_else(|| game.title.clone())
}

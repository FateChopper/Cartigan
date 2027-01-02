use std::collections::{BTreeMap, BTreeSet};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

use crate::app::Dock;
use crate::avatar::{self, Look};
use crate::diary::Diary;
use crate::fit::Fit;
use crate::hub::BUBBLES;
use crate::outfit::Outfit;
use crate::paper::is_paper;
use crate::profile::MAX_NICKNAME;
use crate::scene::Wallpaper;
use crate::songs::Song;
use crate::style::Style;
use crate::theme::{FOLDERS, ThemeName};
use crate::tones::Tone;
use crate::typing::Letters;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Ritual {
    /// The game turns to the player and slides into the slot.
    #[default]
    Full,
    /// Only the insert.
    Quick,
    Off,
}

/// How strong the vibration is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Rumble {
    Light,
    #[default]
    Medium,
    Strong,
}

impl Rumble {
    /// Android asks for steps like these. Closer ones feel alike.
    pub(crate) fn share(self) -> f32 {
        match self {
            Self::Light => 0.5,
            Self::Medium => 0.7,
            Self::Strong => 1.0,
        }
    }

    /// The number that `Haptics.java` knows it by.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// How Cartigan shows while a TV or monitor is connected. Android shows the upper screen there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Tv {
    /// Everything in one picture as soon as a controller is connected too, because nobody holds the
    /// lower screen then.
    #[default]
    Automatic,
    /// Everything in one picture.
    Whole,
    /// Like without a TV. The lower screen stays in the player's hands.
    Both,
}

impl Tv {
    pub(crate) const ALL: [Self; 3] = [Self::Automatic, Self::Whole, Self::Both];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Whole => "All in one picture",
            Self::Both => "Upper screen only",
        }
    }
}

/// What the selected game does on the upper screen while nothing happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Motion {
    /// Swings slowly from side to side, like in R370.
    Sway,
    /// Turns all the way around.
    #[default]
    Turn,
    Still,
}

/// What the first page on the lower screen looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Face {
    /// The systems on the left and their games on the right.
    Together,
    /// Large folders in two rows that go on to the side.
    #[default]
    Tiles,
    /// One large folder, with its games below.
    Carousel,
    /// As the theme has it. Only those that are made like a console do: see [`crate::console`].
    Own,
}

impl Face {
    pub const ALL: [Self; 3] = [Self::Tiles, Self::Together, Self::Carousel];

    pub fn label(self) -> &'static str {
        match self {
            Self::Together => "All in one",
            Self::Tiles => "HOME menu",
            Self::Carousel => "Carousel",
            Self::Own => "Like the theme",
        }
    }

    /// What there is to choose from in a theme.
    pub(crate) fn choices(outfit: Outfit) -> Vec<Self> {
        let own = crate::console::Plan::of(outfit).map(|_| Self::Own);
        own.into_iter().chain(Self::ALL).collect()
    }
}

/// How an open folder shows its games.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Arrange {
    #[default]
    Grid,
    /// One row to walk along.
    Shelf,
    List,
    /// A list for every system in the folder.
    Categories,
    /// One game at a time, as large as it fits.
    Physical,
}

impl Arrange {
    pub const ALL: [Self; 5] =
        [Self::Grid, Self::Shelf, Self::List, Self::Categories, Self::Physical];

    pub fn label(self) -> &'static str {
        match self {
            Self::Grid => "Grid",
            Self::Shelf => "Horizontal shelf",
            Self::List => "Vertical list",
            Self::Categories => "XMB categories",
            Self::Physical => "Physical",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Sort {
    #[default]
    Original,
    Title,
    TitleBack,
    /// Played last comes first.
    Recent,
    MostPlayed,
    System,
}

impl Sort {
    pub const ALL: [Self; 6] = [
        Self::Original,
        Self::Title,
        Self::TitleBack,
        Self::Recent,
        Self::MostPlayed,
        Self::System,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Original => "Original",
            Self::Title => "Title A–Z",
            Self::TitleBack => "Title Z–A",
            Self::Recent => "Recently played",
            Self::MostPlayed => "Most played",
            Self::System => "System",
        }
    }
}

pub const VOLUMES: u8 = 3;
/// Sizes that the right stick goes through, from one large piece to five by five.
pub(crate) const SIZES: usize = 5;
/// Loudness of the music to choose from, in percent.
/// The present [`Prefs::look_version`].
const LOOK: u8 = 7;

/// What [`Prefs::stills`] says when pictures may take all the space they need.
pub const NO_LIMIT: u16 = u16::MAX;
pub const MUSIC_VOLUMES: [u8; 7] = [0, 15, 35, 50, 65, 80, 100];

/// A game that was started and not taken out yet. Saved, so it survives Android closing Cartigan.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub id: String,
    /// When it started or resumed, on a clock that keeps running until the device restarts.
    /// `None` while paused.
    pub since: Option<f64>,
    /// Seconds played before that.
    pub played: f64,
    /// The emulator it runs in, so it goes back to the same one.
    pub player: Option<String>,
    /// The disc that is in, by its own id, for a game with more than one.
    pub disc: Option<String>,
    /// Which start of the device `since` belongs to.
    pub boot: i64,
    /// Wall-clock milliseconds when this emulator was last started or resumed. 0 if unknown.
    pub kept: i64,
}

/// The Thor's own performance mode, from before a game brought another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsualSpeed {
    pub speed: u8,
    /// Only if the fan had to change too.
    pub fan: Option<u8>,
    /// The mode of the game. If the Thor runs in another one by then, the player chose that.
    pub game: u8,
}

/// How far the player got with a game, as they see it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Progress {
    Playing,
    Finished,
    Someday,
}

impl Progress {
    pub const ALL: [Self; 3] = [Self::Playing, Self::Finished, Self::Someday];

    pub fn label(self) -> &'static str {
        match self {
            Self::Playing => "Playing",
            Self::Finished => "Finished",
            Self::Someday => "Someday",
        }
    }
}

/// The screen that a game opens on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Seat {
    /// The large one. Cartigan stays on the other.
    Upper,
    Lower,
    /// The large one, and Cartigan leaves the other to the emulator.
    Both,
}

impl Seat {
    pub(crate) const ALL: [Self; 3] = [Self::Upper, Self::Lower, Self::Both];

    /// Where the games of a system open if the player didn't choose.
    pub fn usual(system: &str) -> Self {
        if crate::media::needs_both_screens(system) { Self::Both } else { Self::Upper }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Upper => "Upper screen",
            Self::Lower => "Lower screen",
            Self::Both => "Both screens",
        }
    }
}

/// Five different ones, or none for the usual ones.
pub(crate) fn sane_bubbles(own: Vec<Dock>) -> Vec<Dock> {
    let unlike = own.iter().enumerate().all(|(at, item)| !own[..at].contains(item));
    if own.len() == BUBBLES.len() && unlike { own } else { Vec::new() }
}

/// A room that is gone, like Steam after 0.37, gives its place to one of the usual ones.
fn own_bubbles<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Dock>, D::Error> {
    let own: Vec<Option<Dock>> = each(from)?;
    let mut free = BUBBLES.into_iter().filter(|room| !own.contains(&Some(*room)));
    Ok(own.iter().filter_map(|room| room.or_else(|| free.next())).collect())
}

/// A choice from a newer version counts as the default instead of spoiling the whole file.
pub(crate) fn lenient<'de, D: Deserializer<'de>, T: Default + DeserializeOwned>(
    from: D,
) -> Result<T, D::Error> {
    let value = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// The same for every entry of a list, so one that can't be read leaves the others alone.
fn each<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    from: D,
) -> Result<Vec<Option<T>>, D::Error> {
    let all: Vec<serde_json::Value> = lenient(from)?;
    Ok(all.into_iter().map(|value| serde_json::from_value(value).ok()).collect())
}

/// The same for a list or a map as it is, without the entries that can't be read.
fn sane<'de, D: Deserializer<'de>, T: Default + DeserializeOwned>(from: D) -> Result<T, D::Error> {
    use serde_json::Value;
    let reads = |value: &Value| serde_json::from_value::<crate::songs::Song>(value.clone()).is_ok();
    let mut value = Value::deserialize(from)?;
    match &mut value {
        Value::Array(all) => all.retain(reads),
        Value::Object(all) => all.retain(|_, value| reads(value)),
        _ => {}
    }
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// What a game took from the battery while nothing charged it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Drain {
    pub percent: u32,
    pub seconds: u32,
}

/// Everything the player chose or earned. Unknown and missing fields are fine, so an older or
/// newer file still opens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Prefs {
    /// Games that were played a lot show it.
    pub wear: bool,
    #[serde(deserialize_with = "lenient")]
    pub theme: ThemeName,
    /// How things are made. Any but the usual one brings colors of its own, and `theme` waits.
    #[serde(deserialize_with = "lenient")]
    pub outfit: Outfit,
    /// The first page and the way folders open from before an outfit brought its own.
    #[serde(deserialize_with = "lenient")]
    pub plain_layout: Option<(Face, Arrange)>,
    /// The theme from the evening to the morning, if another one.
    #[serde(deserialize_with = "lenient")]
    pub nightfall: Option<ThemeName>,
    /// A color of [`crate::theme::FOLDERS`] for the whole theme, counted from 1, or 0 for mint.
    pub hue: usize,
    #[serde(deserialize_with = "lenient")]
    pub wallpaper: Wallpaper,
    #[serde(deserialize_with = "lenient")]
    pub face: Face,
    /// Whether the player chose the first page with the layout picker.
    #[serde(deserialize_with = "lenient")]
    pub layout_chosen_by_user: bool,
    /// Which version of the look the choices were made for.
    pub look_version: u8,
    /// The wallpaper moves.
    pub waves: bool,
    /// The backgrounds and the lighting follow the hour of the day.
    pub day_night: bool,
    /// The frame rate shows on both screens.
    pub show_rate: bool,
    /// Seconds at full speed without input, or 0 for always.
    pub full_speed: u16,
    /// Seconds without input until the screensaver, or 0 for never.
    pub saver: u16,
    /// Inserts that still get consoles with less detail, after this handheld couldn't keep up.
    pub simpler: u8,
    /// Light from the plug when the charger goes in.
    pub charge_show: bool,
    /// Friends on Discord see the game that runs.
    pub discord: bool,
    pub columns: usize,
    /// As many games next to each other as below each other, or 0 for `columns` and whatever
    /// fits below.
    pub grid: usize,
    /// The same for the folders on the first page.
    pub folder_rows: usize,
    /// A color of [`crate::theme::FOLDERS`] for the keys, counted from 1, or 0 for the theme's own.
    pub accent: usize,
    /// The round buttons at the bottom, or none for the usual ones.
    #[serde(deserialize_with = "own_bubbles")]
    pub bubbles: Vec<Dock>,
    /// The package of the app that [`Dock::Store`] opens, once one is chosen.
    #[serde(deserialize_with = "lenient")]
    pub store: Option<String>,
    #[serde(deserialize_with = "lenient")]
    pub ritual: Ritual,
    /// The last game stands in front of the folders.
    pub quick_resume: bool,
    /// Loudness of the interface, from 0 for off to [`VOLUMES`].
    pub volume: u8,
    /// Buttons and games can be felt.
    pub haptics: bool,
    #[serde(deserialize_with = "lenient")]
    pub rumble: Rumble,
    #[serde(deserialize_with = "lenient")]
    pub motion: Motion,
    pub reduced_motion: bool,
    /// A short animation while Cartigan starts.
    pub mark: bool,
    pub dim_while_playing: bool,
    /// The dimmed screen shows nothing at all, not even a clock.
    pub black_when_dim: bool,
    /// The lower screen shows the map of a running game, if Cartigan knows the game.
    pub follow: bool,
    /// At how many starts of a game the advice for it came first.
    #[serde(deserialize_with = "lenient")]
    pub follow_tips: u8,
    pub swap_screens: bool,
    #[serde(deserialize_with = "lenient")]
    pub tv: Tv,
    pub favorites: BTreeSet<String>,
    /// Most recent first.
    pub recent: Vec<String>,
    /// A game the player keeps one press away on Home, in place of the last one played.
    pub pinned: Option<String>,
    pub play_seconds: BTreeMap<String, u64>,
    /// What was played on which day.
    #[serde(deserialize_with = "lenient")]
    pub diary: Diary,
    /// Which game ran when, for the pictures of the screen from that time.
    #[serde(deserialize_with = "lenient")]
    pub stretches: Vec<crate::gallery::Stretch>,
    /// How often each game was started.
    #[serde(deserialize_with = "lenient")]
    pub starts: BTreeMap<String, u32>,
    /// Finish index by game.
    pub finishes: BTreeMap<String, usize>,
    /// What the player wrote about a game.
    pub notes: BTreeMap<String, String>,
    /// The page a manual was left on, by game.
    pub pages: BTreeMap<String, usize>,
    /// Groups the player made, with the games in them.
    pub shelves: BTreeMap<String, BTreeSet<String>>,
    /// How far the player got, by game.
    #[serde(deserialize_with = "lenient")]
    pub progress: BTreeMap<String, Progress>,
    /// The disc that goes in, by game and by its own id. Without one it is the first.
    #[serde(deserialize_with = "lenient")]
    pub discs: BTreeMap<String, String>,
    /// Folders that the player moved, from front to back.
    pub folder_order: Vec<String>,
    /// The pictures behind the upper and the lower screen, by their names in the art folder.
    #[serde(deserialize_with = "lenient")]
    pub papers: [Option<String>; 2],
    /// The look from before the last file with one.
    #[serde(deserialize_with = "lenient")]
    pub style_before: Option<Box<Style>>,
    /// The best metal of every stamp, by its name. Without any the book was never opened.
    #[serde(deserialize_with = "lenient")]
    pub stamps: Option<BTreeMap<String, u8>>,
    /// The frame around the profile picture.
    pub picture_frame: usize,
    /// Looks that the player keeps, by their place on the page.
    #[serde(deserialize_with = "each")]
    pub looks: Vec<Option<Style>>,
    /// Folder color by folder.
    pub folder_colors: BTreeMap<String, usize>,
    /// Folder color by folder, as RGB. It goes before the one above.
    pub folder_tints: BTreeMap<String, u32>,
    /// Names that the player gave to folders.
    pub folder_names: BTreeMap<String, String>,
    /// The game in front, by folder.
    pub folder_covers: BTreeMap<String, String>,
    /// The track that plays in a folder.
    #[serde(deserialize_with = "sane")]
    pub folder_tracks: BTreeMap<String, Song>,
    #[serde(deserialize_with = "lenient")]
    pub folder_sorts: BTreeMap<String, Sort>,
    /// How a folder opens, if not like the others.
    #[serde(deserialize_with = "lenient")]
    pub folder_views: BTreeMap<String, Arrange>,
    #[serde(deserialize_with = "lenient")]
    pub arrange: Arrange,
    /// Empty until the player chooses one.
    pub nickname: String,
    /// Game recommendations passed between people on this device.
    #[serde(deserialize_with = "crate::guestbook::read", skip_serializing_if = "Vec::is_empty")]
    pub guestbook: Vec<crate::guestbook::Pick>,
    /// Kept websites, and who searches.
    #[serde(deserialize_with = "lenient")]
    pub sites: crate::surf::Sites,
    /// The player's character.
    #[serde(deserialize_with = "look", serialize_with = "look_as_list")]
    pub look: Look,
    /// The pose in the profile picture, and what is behind it.
    #[serde(deserialize_with = "lenient")]
    pub stance: usize,
    #[serde(deserialize_with = "lenient")]
    pub backdrop: usize,
    /// The main track, or `None` for the one that goes with the theme.
    #[serde(deserialize_with = "lenient")]
    pub track: Option<Song>,
    /// Music plays while the player browses.
    pub music_on: bool,
    /// Clicks instead of chimes.
    pub clicks: bool,
    #[serde(deserialize_with = "lenient")]
    pub letters: Letters,
    /// The equalizer, for the speakers and for headphones.
    #[serde(deserialize_with = "lenient")]
    pub tones: [Tone; 2],
    /// JamesDSP does the sound instead.
    pub james_dsp: bool,
    /// Light of the lower screen in percent, on top of Android's.
    #[serde(deserialize_with = "lenient")]
    pub lower_light: u8,
    /// Both screens have one brightness.
    #[serde(deserialize_with = "lenient")]
    pub same_light: bool,
    /// A correction for the player's headphones, from a file.
    pub fit: Option<Fit>,
    /// Apps that stood below a running game, the latest last.
    pub beside: Vec<String>,
    /// What each game took from the battery.
    #[serde(deserialize_with = "lenient")]
    pub drain: BTreeMap<String, Drain>,
    /// New notifications come up for a moment.
    pub banners: bool,
    /// Loudness of the music in percent.
    pub music_volume: u8,
    #[serde(deserialize_with = "sane")]
    pub music_stars: BTreeSet<Song>,
    #[serde(deserialize_with = "sane")]
    pub music_queue: Vec<Song>,
    /// The shelf whose songs follow each other.
    #[serde(deserialize_with = "lenient")]
    pub music_from: usize,
    #[serde(deserialize_with = "lenient")]
    pub shuffle: bool,
    /// One song starts over instead of the next one.
    #[serde(deserialize_with = "lenient")]
    pub repeat_one: bool,
    /// Emulator package by system.
    pub players: BTreeMap<String, String>,
    /// The same for single games, by their id.
    pub game_players: BTreeMap<String, String>,
    /// Where the games of a system open. The others go where Cartigan would put them.
    #[serde(deserialize_with = "lenient")]
    pub seats: BTreeMap<String, Seat>,
    /// The same for single games, by their id.
    #[serde(deserialize_with = "lenient")]
    pub game_seats: BTreeMap<String, Seat>,
    /// The Thor's performance mode for single games, by their id.
    pub game_speeds: BTreeMap<String, u8>,
    /// How much slower the processor may run at most: 0 is not at all, and 3 the most.
    pub underclock: u8,
    /// Wi-Fi and Bluetooth go off with the screens.
    pub deep_rest: bool,
    /// How much is done for small speakers: nothing, clearer or fuller.
    pub speaker_fix: u8,
    /// Cartigan's volume slider shows in every app, and these apps keep the volume buttons.
    pub volume_everywhere: bool,
    #[serde(deserialize_with = "lenient")]
    pub own_buttons: BTreeSet<String>,
    /// What a running game changed on the Thor. It is written down, so that it also goes back after
    /// Android closed Cartigan.
    pub usual_speed: Option<UsualSpeed>,
    /// The tour of both screens was shown.
    pub guided: bool,
    /// The first start went on without a ROMs folder, so an empty library is fine.
    pub skipped_setup: bool,
    /// Every ROMs folder in one library, each file once. Off, every folder is its own.
    pub merge_folders: bool,
    /// Cartigan's keyboard and its AYN button worked once, so it matters if they stop.
    pub used_keys: bool,
    pub used_ayn: bool,
    /// The version of Cartigan that had its keyboard in use last, or 0.
    pub keys_build: u32,
    /// The first scan looked for missing art by itself.
    pub searched: bool,
    /// Megabytes for videos that were found, or 0 for none.
    pub clips: u16,
    /// The same for pictures other than covers, or [`NO_LIMIT`].
    pub stills: u16,
    /// Pictures come out next to the game on the upper screen.
    pub prints: bool,
    /// The game in the console.
    pub session: Option<Session>,
    /// Other games that are still in their emulators. Newest first.
    pub suspended: Vec<Session>,
}

/// Every part that makes sense stays, and the others start over.
fn look<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Look, D::Error> {
    let saved = serde_json::Value::deserialize(from)?;
    let parts = saved
        .as_array()
        .into_iter()
        .flatten()
        .map(|part| part.as_u64().map_or(u8::MAX, |v| v.min(255) as u8));
    Ok(avatar::sane(&parts.collect::<Vec<_>>()))
}

/// A list, because serde writes arrays only up to 32 parts.
fn look_as_list<S: serde::Serializer>(look: &Look, to: S) -> Result<S::Ok, S::Error> {
    look.as_slice().serialize(to)
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            wear: true,
            theme: ThemeName::default(),
            outfit: Outfit::default(),
            plain_layout: None,
            nightfall: None,
            hue: 0,
            wallpaper: Wallpaper::default(),
            layout_chosen_by_user: false,
            look_version: LOOK,
            waves: true,
            day_night: false,
            show_rate: false,
            full_speed: 60,
            saver: 0,
            simpler: 0,
            charge_show: true,
            discord: false,
            columns: 4,
            grid: 0,
            folder_rows: 0,
            accent: 0,
            bubbles: Vec::new(),
            store: None,
            face: Face::default(),
            ritual: Ritual::default(),
            quick_resume: true,
            volume: 2,
            haptics: true,
            rumble: Rumble::default(),
            motion: Motion::default(),
            reduced_motion: false,
            mark: true,
            dim_while_playing: true,
            black_when_dim: false,
            follow: true,
            follow_tips: 0,
            swap_screens: false,
            tv: Tv::default(),
            favorites: BTreeSet::new(),
            recent: Vec::new(),
            pinned: None,
            play_seconds: BTreeMap::new(),
            diary: BTreeMap::new(),
            stretches: Vec::new(),
            starts: BTreeMap::new(),
            finishes: BTreeMap::new(),
            notes: BTreeMap::new(),
            pages: BTreeMap::new(),
            shelves: BTreeMap::new(),
            progress: BTreeMap::new(),
            discs: BTreeMap::new(),
            folder_order: Vec::new(),
            papers: [None, None],
            style_before: None,
            stamps: None,
            picture_frame: 0,
            looks: Vec::new(),
            folder_colors: BTreeMap::new(),
            folder_tints: BTreeMap::new(),
            folder_names: BTreeMap::new(),
            folder_covers: BTreeMap::new(),
            folder_tracks: BTreeMap::new(),
            folder_sorts: BTreeMap::new(),
            folder_views: BTreeMap::new(),
            arrange: Arrange::default(),
            nickname: String::new(),
            guestbook: Vec::new(),
            sites: Default::default(),
            look: avatar::START,
            stance: 1,
            backdrop: 0,
            track: None,
            music_on: true,
            clicks: false,
            letters: Letters::default(),
            tones: [Tone::default(); 2],
            james_dsp: false,
            lower_light: 100,
            same_light: true,
            fit: None,
            beside: Vec::new(),
            drain: BTreeMap::new(),
            banners: true,
            music_volume: 65,
            music_stars: BTreeSet::new(),
            music_queue: Vec::new(),
            music_from: 0,
            shuffle: false,
            repeat_one: false,
            players: BTreeMap::new(),
            game_players: BTreeMap::new(),
            seats: BTreeMap::new(),
            game_seats: BTreeMap::new(),
            game_speeds: BTreeMap::new(),
            underclock: 0,
            deep_rest: false,
            speaker_fix: 0,
            volume_everywhere: true,
            own_buttons: BTreeSet::new(),
            usual_speed: None,
            guided: false,
            skipped_setup: false,
            merge_folders: true,
            used_keys: false,
            used_ayn: false,
            keys_build: 0,
            searched: false,
            clips: 500,
            stills: NO_LIMIT,
            prints: true,
            session: None,
            suspended: Vec::new(),
        }
    }
}

impl Prefs {
    /// Reads saved preferences. A damaged file gives `None`, so the caller can keep a copy of it.
    pub fn parse(text: &str) -> Option<Self> {
        Self::parse_migrating(text).map(|(prefs, _)| prefs)
    }

    /// Reads saved preferences and tells whether they came from an older look version and should be saved.
    pub fn parse_migrating(text: &str) -> Option<(Self, bool)> {
        let mut prefs: Self = serde_json::from_str(text).ok()?;
        // 0.4 and 0.5 put lively bubbles behind everything. The calm waves take over once.
        let saved: serde_json::Value = serde_json::from_str(text).ok()?;
        if saved.get("lookVersion").is_none() {
            prefs.wallpaper = Wallpaper::default();
            prefs.look_version = 0;
        }
        // The HOME menu is the page that stayed. It takes over once, and the others can come back.
        if prefs.look_version < 3 {
            prefs.face = Face::default();
        }
        // The same for games that turn all the way around.
        if prefs.look_version < 4 && prefs.motion == Motion::Sway {
            prefs.motion = Motion::default();
        }
        // 0.15.0 came with a limit for pictures that nobody had asked for.
        if prefs.look_version < 5 && prefs.stills == 1000 {
            prefs.stills = NO_LIMIT;
        }
        // The button for an app took the place of the avatar, also among buttons of one's own.
        if prefs.look_version < 6 && !prefs.bubbles.contains(&Dock::Store) {
            prefs.bubbles.iter_mut().filter(|own| **own == Dock::Profile).for_each(|own| {
                *own = Dock::Store;
            });
        }
        // Nightdrive showed the carousel. Its folder grid takes over once, unless the player chose.
        let version_bumped = prefs.look_version < 7;
        if version_bumped
            && prefs.outfit == Outfit::Nightdrive
            && prefs.face == Face::Carousel
            && !prefs.layout_chosen_by_user
        {
            prefs.face = Face::Tiles;
        }
        prefs.look_version = LOOK;
        prefs.columns = prefs.columns.clamp(3, 6);
        prefs.grid = prefs.grid.min(SIZES);
        prefs.folder_rows = prefs.folder_rows.min(SIZES);
        prefs.accent = prefs.accent.min(FOLDERS.len());
        prefs.hue = prefs.hue.min(FOLDERS.len());
        prefs.nightfall.take_if(|night| *night == ThemeName::Light);
        prefs.looks.truncate(crate::looks::KEPT);
        prefs.bubbles = sane_bubbles(std::mem::take(&mut prefs.bubbles));
        prefs.recent.truncate(30);
        let kept = prefs.looks.iter_mut().flatten().flat_map(|style| &mut style.papers);
        let before = prefs.style_before.iter_mut().flat_map(|style| &mut style.papers);
        for paper in prefs.papers.iter_mut().chain(before).chain(kept) {
            paper.take_if(|file| !is_paper(file));
        }
        prefs.tones = prefs.tones.map(Tone::sane);
        prefs.fit.take_if(|fit| !fit.is_sane());
        if !(20..=100).contains(&prefs.lower_light) {
            prefs.lower_light = 100;
        }
        prefs.volume = prefs.volume.min(VOLUMES);
        prefs.music_volume = prefs.music_volume.min(100);
        prefs.nickname = prefs.nickname.chars().take(MAX_NICKNAME).collect();
        prefs.track.take_if(|song| !song.is_sane());
        prefs.music_stars.retain(Song::is_sane);
        prefs.folder_tracks.retain(|_, song| song.is_sane());
        let mut seen = BTreeSet::new();
        prefs.music_queue.retain(|song| song.is_sane() && seen.insert(song.clone()));
        Some((prefs, version_bumped))
    }

    /// The wallpapers of this look, of the one before it and of those that the player keeps.
    pub fn wallpaper_files(&self) -> impl Iterator<Item = &String> {
        let before = self.style_before.iter().flat_map(|style| &style.papers);
        let kept = self.looks.iter().flatten().flat_map(|style| &style.papers);
        self.papers.iter().chain(before).chain(kept).flatten()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod nightdrive_tests {
    use super::*;
    use crate::app::{App, Button, Effect, Row};
    use crate::text::Fonts;

    fn load(value: serde_json::Value) -> Prefs {
        Prefs::parse(&value.to_string()).unwrap()
    }

    fn old(outfit: &str) -> serde_json::Value {
        serde_json::json!({"lookVersion": 6, "outfit": outfit, "face": "Carousel", "arrange": "Shelf"})
    }

    #[test]
    fn nightdrive_carousel_without_a_user_choice_becomes_the_grid() {
        let prefs = load(old("Nightdrive"));
        assert_eq!(prefs.face, Face::Tiles);
        assert_eq!(prefs.arrange, Arrange::Shelf);
        let mut chosen = old("Nightdrive");
        chosen["layoutChosenByUser"] = false.into();
        assert_eq!(load(chosen).face, Face::Tiles);
    }

    #[test]
    fn nightdrive_carousel_chosen_by_the_user_stays() {
        let mut chosen = old("Nightdrive");
        chosen["layoutChosenByUser"] = true.into();
        assert_eq!(load(chosen).face, Face::Carousel);
    }

    #[test]
    fn nightdrive_migration_leaves_other_themes_and_layouts_alone() {
        for outfit in Outfit::ALL {
            if outfit != Outfit::Nightdrive {
                let prefs = load(old(&format!("{outfit:?}")));
                assert_eq!((prefs.outfit, prefs.face), (outfit, Face::Carousel));
                assert_eq!(prefs.arrange, Arrange::Shelf);
            }
        }
        for face in ["Tiles", "Together", "Own"] {
            let mut value = old("Nightdrive");
            value["face"] = face.into();
            assert_eq!(format!("{:?}", load(value).face), face);
        }
    }

    #[test]
    fn nightdrive_migration_runs_only_once() {
        for outfit in ["Nightdrive", "Gallery"] {
            let mut prefs = load(old(outfit));
            let first = if outfit == "Nightdrive" { Face::Tiles } else { Face::Carousel };
            assert_eq!(prefs.face, first);
            assert_eq!(Prefs::parse(&prefs.to_json()).as_ref(), Some(&prefs));
            // A carousel saved after the migration is not changed again.
            prefs.outfit = Outfit::Nightdrive;
            prefs.face = Face::Carousel;
            assert_eq!(Prefs::parse(&prefs.to_json()).unwrap(), prefs);
        }
    }

    #[test]
    fn the_layout_picker_records_the_user_choice() {
        let marked = |app: &App| {
            let saved: serde_json::Value = serde_json::from_str(&app.prefs.to_json()).unwrap();
            saved.get("layoutChosenByUser") == Some(&serde_json::Value::Bool(true))
        };
        let prefs = Prefs { outfit: Outfit::Nightdrive, face: Face::Tiles, ..Prefs::default() };
        let mut app = App::new(prefs, Fonts::new(None));
        let nightdrive = app.style().in_outfit(Outfit::Nightdrive);
        app.wear_style(nightdrive, 0.0);
        assert!(!marked(&app), "applying a theme is not a layout choice");
        app.use_row(&Row::Arrange, Button::Right, 0.1);
        assert!(!marked(&app));

        app.take_effects();
        app.use_row(&Row::Face, Button::Left, 0.2);
        assert_eq!(app.prefs.face, Face::Carousel);
        assert!(marked(&app));
        assert!(app.take_effects().iter().any(|effect| matches!(effect, Effect::SavePrefs)));
        assert_eq!(Prefs::parse(&app.prefs.to_json()).unwrap().face, Face::Carousel);

        let mut saved: serde_json::Value = serde_json::from_str(&app.prefs.to_json()).unwrap();
        saved["lookVersion"] = 6.into();
        assert_eq!(load(saved).face, Face::Carousel);
    }
}

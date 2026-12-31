//! The words that Cartigan's parts share: buttons, pages, rows, and work for the platform.

use serde::{Deserialize, Serialize};

use crate::audio::Sound;
use crate::finds::Reading;
use crate::haptics::Feel;
use crate::kinds::Kind;
use crate::prefs::{Progress, Seat};
use crate::skin_data as data;
use crate::songs::Play;
use crate::tones::Shape;
use crate::trophies::Secret;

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
    L3,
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
    /// A vibration, or an empty one to stop.
    Haptic(Feel),
    /// If it can't, call [`App::launch_failed`] with the same number.
    Launch {
        launch: u32,
        uri: String,
        system: String,
        player: Option<String>,
        /// What RetroArch should load.
        core: Option<String>,
        seat: Seat,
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
        /// File name of the ROM, so a save can be pulled before the emulator opens it.
        path: String,
    },
    /// Pick the emulator saves folder, or the folder that is mirrored to the other device.
    PickSaveFolder {
        sync: bool,
    },
    /// Copy battery saves. Empty `path` means every save. Never while a game is in the console,
    /// except the pull that runs as the case opens.
    SyncSaves {
        pull: bool,
        push: bool,
        system: String,
        path: String,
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
    /// Let the player pick a picture, save it in the art folder as large as the screens need it and
    /// hand its name to [`App::set_paper`].
    PickPaper(Screen),
    /// Write [`App::look_file`] to a file that the player picks.
    SaveLook,
    /// Read such a file and hand it to [`App::open_look`].
    OpenLook,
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
    /// Turn Cartigan's keyboard on again without asking anything, if the AYN button can do that.
    Mend,
    /// Tell [`App::set_device`] about the device.
    Device,
    /// Android's brightness, from 1 to 255.
    Light(u8),
    /// Whether that counts for both screens, also when something else changes it.
    SameLight(bool),
    /// Seconds until Android turns the screens off.
    Timeout(u32),
    /// One of the Thor's own settings.
    Knob(crate::thor::Knob, u32),
    /// Give the processor a lower top speed: 0 is its own, and 3 the lowest.
    Underclock(u8),
    /// Turn Wi-Fi and Bluetooth off with the screens.
    DeepRest(bool),
    /// What to do to all sound, then call [`App::toned`]. Without it, everything sounds as usual.
    Tone(Option<Shape>),
    /// Show the widgets here, as parts of the lower screen: left, top, width and height. Without
    /// that, take them away.
    Widgets(Option<[f32; 4]>),
    /// Look for a newer Cartigan, or get the one that was found.
    Update {
        get: bool,
    },
    /// Something for the website on the upper screen.
    Web(crate::surf::Web),
    /// Play a video over a part of the upper screen, or stop.
    Film(Option<crate::about::Film>),
    /// Something for the pictures of the screen.
    Shots(crate::gallery::Order),
    /// Show this game on Discord, or none, then call [`App::presence_told`].
    Presence(Option<crate::discord::Presence>),
    /// Listen to this game in RetroArch, or to none, and tell [`App::followed`] what it says.
    Follow(Option<cartigan_core::live::Wish>),
    /// Tell [`App::set_widget_offers`] what the apps have.
    WidgetOffers,
    /// Add the one with this key, or remove one by its place, then call [`App::set_widgets`].
    AddWidget(String),
    RemoveWidget(usize),
    /// Read a file with a correction for headphones and hand it to [`App::set_fit`].
    PickFit,
    /// Write what the device calls its fan, modes and lights to a file that the player picks.
    Report,
    /// Tell [`App::set_issue_facts`] what a report of an issue needs to know.
    IssueFacts,
    /// Open GitHub's page for a new issue with this filled in. The player sends it there.
    Issue {
        title: String,
        body: String,
    },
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
    /// Something for the app that plays what [`App::set_guest`] told.
    Guest(crate::guest::Order),
    /// Play this from now on, or nothing. Without `seek`, a track that plays already goes on.
    Music {
        tune: Option<Play>,
        seek: bool,
        /// Nobody asked for it just now, so music of another app goes on.
        polite: bool,
    },
    /// Let the player choose the folder with their music, then call [`App::set_songs`].
    PickSongs,
    /// Read that folder again, because there may be new files.
    LookForSongs,
    /// Keep [`App::account`] in a file of its own, or remove the file.
    SaveAccount,
    /// Ask retroachievements.org, then call [`App::answered`] with the same numbers.
    Ask {
        round: u32,
        part: usize,
        url: Secret,
    },
    /// Get this address and call [`App::fetched`] with the same number. The key only ever goes
    /// to the site of the address: in a header to SteamGridDB, at the end of the address to
    /// RetroAchievements, as `id:secret` to Twitch for a pass, and as `id:pass` to IGDB. What
    /// follows the question mark for IGDB is the body of the question. With a file, the answer is a picture for the art folder.
    Fetch {
        id: u32,
        url: String,
        key: Option<Secret>,
        reading: Reading,
        file: Option<String>,
        /// Megabytes that all files of this kind may take. One that doesn't fit is answered with
        /// 409. 0 for no limit, like for covers.
        room: u16,
    },
    /// Write down [`App::finds`].
    SaveFinds,
    /// Remove these files from the art folder.
    DropArt(Vec<String>),
    /// Keep [`App::grid_key`] and [`App::igdb`] in files of their own, or remove the files.
    SaveKeys,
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
    /// The volume of the lower screen.
    Below,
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
    /// Where JamesDSP comes from.
    JamesDsp,
    /// Where RetroAchievements and SteamGridDB give the player a key of their own.
    TrophyKey,
    GridKey,
    /// Where Twitch gives out keys for IGDB.
    IgdbKey,
    DeviceSettings,
    /// Android's own page for developers.
    Developer,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Dock {
    Quick,
    Keyboard,
    Profile,
    /// An app of the player's choice.
    Store,
    Music,
    Browser,
    Trophies,
    Settings,
    /// What was played, and when.
    Activity,
    /// Stamps for what the player did.
    Stamps,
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
    /// The pictures that the device took of its screen.
    Gallery,
    /// One kind of apps, or `None` for all.
    #[serde(skip)]
    Kind(Option<Kind>),
}

impl Dock {
    pub fn label(self) -> &'static str {
        match self {
            Self::Tray => "Recent games",
            Self::Pull => "Pull one",
            Self::Quick => "Controls",
            Self::Keyboard => "Search",
            Self::Profile => "Avatar",
            Self::Store => "Store",
            Self::Music => "Music",
            Self::Browser => "Web",
            Self::Trophies => "Trophies",
            Self::Settings => "Settings",
            Self::Activity => "Activity log",
            Self::Stamps => "Stamp book",
            Self::Power => "Battery",
            Self::Widgets => "Widgets",
            Self::Gallery => "Screenshots",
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
    /// The widgets that apps offer, and those on the page.
    WidgetAdd,
    WidgetEdit,
    /// A correction for headphones.
    Fit,
    /// JamesDSP instead of Cartigan's equalizer.
    Dsp,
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
    /// The five round buttons at the bottom.
    Bubbles,
    /// Apps for the round button that opens one.
    Store,
    /// What goes into the report of an issue.
    Issue,
}

/// Groups of settings.
pub const SETTINGS: [(&str, &crate::skin::Skin); 6] = [
    ("Home", &data::LINE_HOUSE),
    ("Games", &data::LINE_GAMEPAD),
    ("Device", &data::LINE_SPEAKER),
    ("Apps", &data::LINE_ANDROID),
    ("System", &data::LINE_SETTINGS),
    ("Developer", &data::LINE_WRENCH),
];
/// The last of them.
pub(crate) const DEVELOPER: usize = SETTINGS.len() - 1;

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
    Guestbook,
    /// The music player.
    Music,
    /// Color and cover of the chosen folder.
    Studio,
    /// A game for the front of the chosen folder.
    Covers,
    /// What was played, and when.
    Activity,
    /// Everything else, behind Menu.
    Hub,
    /// Themes, colors and wallpapers that go together, and the player's own.
    Looks,
    /// The stamp book.
    Stamps,
    /// Recent cartridges, and a few that wait for the player.
    Tray,
    /// The pictures that the device took of its screen.
    Gallery,
    /// Widgets of other apps.
    Widgets,
    /// The web, with its page on the upper screen.
    Surf,
    /// Every volume.
    Mixer,
    /// Ten bands for all sound.
    Equalizer,
    /// Notifications of other apps.
    Notices,
    /// Badges from RetroAchievements.
    Trophies,
    /// The search for covers and facts.
    Finds,
    /// Covers to choose from for one game.
    Picker,
    /// Everything about one game: its description, facts and pictures.
    About,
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
    Visitor,
    /// A folder color, like in a drawing program.
    Color,
    /// The RetroAchievements account.
    User,
    Key,
    /// The key for SteamGridDB.
    GridKey,
    /// The ID and the secret for IGDB.
    IgdbId,
    IgdbSecret,
    /// Where the web goes, and a field of the page there.
    Address,
    Field,
    /// The player's own words in the report of an issue.
    Issue,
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
    Wear,
    Night,
    /// The color of the whole theme.
    Hue,
    /// To the page with looks.
    Looks,
    Wallpaper,
    Waves,
    Prints,
    ShowRate,
    /// Every loading animation, one after another.
    Rehearse,
    /// How long everything moves at full speed without input.
    FullSpeed,
    /// When the screensaver starts, and a look at it.
    Saver,
    SaverNow,
    /// Reads every picture again.
    Reload,
    AndroidDeveloper,
    Discord,
    Columns,
    /// As many next to each other as below each other: games, and the folders on the first page.
    Grid,
    FolderRows,
    /// The color of the keys and chosen rows.
    Accent,
    /// Which round buttons are at the bottom, and one of them by its place.
    Bubbles,
    Bubble(usize),
    /// Light from the plug when the charger goes in.
    ChargeShow,
    /// How the first page looks.
    Face,
    Ritual,
    Quick,
    /// The media volume. A opens the page with all of them.
    Mixer,
    /// Whether the slider for it shows in every app, and whether one app keeps the volume buttons.
    Rocker,
    Buttons,
    /// The order of the letters on the keyboard.
    Letters,
    MusicOn,
    Clicks,
    Sounds,
    Haptics,
    Motion,
    ReducedMotion,
    /// The animation while Cartigan starts.
    Mark,
    Dim,
    /// Whether the lower screen shows the map of a game that Cartigan knows.
    Follow,
    Swap,
    /// What a TV shows.
    Tv,
    RomFolder,
    AddRomFolder,
    EsDeFolder,
    Rescan,
    /// Covers and facts from the internet.
    Scrape,
    HomeApp,
    Backup,
    Restore,
    /// Carry battery saves between devices through a folder.
    SaveSync,
    SavesFolder,
    SyncFolder,
    SyncNow,
    Paper(Screen),
    /// The upper picture on both screens.
    OnePaper,
    SaveLook,
    OpenLook,
    UndoLook,
    /// To the copy from before the last update, or away from it again.
    GoBack,
    Player(String),
    /// One of the choices for it. Nothing means that Cartigan picks.
    Runs(Option<String>),
    /// The screen for the same games.
    Seat,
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
    /// Something that only the Thor has.
    Knob(crate::thor::Knob),
    /// A lower top speed for the processor.
    Underclock,
    /// Wi-Fi and Bluetooth go off with the screens.
    DeepRest,
    /// Small speakers sound clearer or fuller.
    SpeakerFix,
    /// Both screens at one brightness.
    SameLight,
    Timeout,
    SleepNow,
    BatterySaver,
    Equalizer,
    /// What Android lets Cartigan do, and what is on that page.
    Access,
    MayChange,
    Below,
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
    /// JamesDSP: whether it does the sound, the app itself, and where it comes from.
    DspUse,
    DspOpen,
    DspSite,
    /// An app for the lower screen, by its place among all of them.
    Beside(usize),
    /// What the round button for an app opens, and one of the apps for it.
    Store,
    StoreChoice(usize),
    Avatar,
    /// Something to read, with nothing to change.
    Fact(&'static str, String),
    /// This version, and a newer one.
    Update,
    /// Tell that something is wrong, and what is on that page.
    Issue,
    IssueWhat,
    IssuePlace,
    IssueOften,
    IssueWords,
    IssueSend,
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
    /// Its description, pictures and video.
    About,
    /// How fast the Thor runs while this game does.
    Speed,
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

impl PlayTool {
    /// The button that does it at once while a game is paused.
    pub(crate) fn key(self) -> Option<Button> {
        match self {
            Self::Resume => Some(Button::A),
            Self::Browse => Some(Button::B),
            Self::Swap => Some(Button::X),
            Self::Eject => Some(Button::Y),
            _ => None,
        }
    }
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

/// "2 h 5 min", or `None` for less than a minute.
pub fn duration(seconds: u64) -> Option<String> {
    match (seconds / 3600, seconds / 60 % 60) {
        (0, 0) => None,
        (0, minutes) => Some(format!("{minutes} min")),
        (hours, 0) => Some(format!("{hours} h")),
        (hours, minutes) => Some(format!("{hours} h {minutes} min")),
    }
}

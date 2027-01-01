//! What the upper screen says about the choice on the lower one, and the tour of both screens.

use cartigan_core::systems;

use crate::app::{
    Access, App, Button, Dock, Effect, Menu, NIGHTS, Panel, Row, Screen, Tab, View, night_label,
};
use crate::audio::Sound;
use crate::cabinet;
use crate::developer::{
    ABOVE, BELOW, CHIP, FULL_SPEEDS, IN_MEMORY, LAST_INSERT, LOWER, SCREEN, UPLOADS, UPPER,
    full_speed,
};
use crate::draw::{self, side_room};
use crate::geometry::Rect;
use crate::hub::{self, Own};
use crate::layout;
use crate::mixer::Fader;
use crate::outfit::Outfit;
use crate::paint::{Align, Painter};
use crate::prefs::{Arrange, Face, Seat, Tv};
use crate::rooms::Spot;
use crate::saver::{SAVERS, saver};
use crate::sheets::Desk;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage;
use crate::text::Weight;
use crate::theme::{self, Color, Theme};
use crate::thor::Knob;
use crate::tween::ease_out;
use crate::typing::Letters;

use Align::{Center, Left};

/// The colors of the round tiles, from the buttons in the top row.
pub(crate) const ORANGE: u32 = 0xff9d3c;
pub(crate) const PINK: u32 = 0xf2618f;
pub(crate) const BLUE: u32 = 0x3f97f0;
pub(crate) const GREEN: u32 = 0x17b3a2;
pub(crate) const PURPLE: u32 = 0x8f7bf0;
pub(crate) const SLATE: u32 = 0x5f7488;

/// What the upper screen shows next to a list.
#[derive(Debug, Clone)]
pub(crate) struct Card {
    icon: &'static Skin,
    color: u32,
    /// The app whose own icon goes there instead.
    package: Option<String>,
    /// A badge that goes there instead.
    badge: Option<String>,
    pub(crate) title: String,
    pub(crate) text: String,
    /// Everything there is to choose from, and which one it is now.
    options: Vec<String>,
    own: usize,
}

impl Card {
    fn new(icon: &'static Skin, color: u32, title: &str, text: &str) -> Self {
        Self {
            icon,
            color,
            package: None,
            badge: None,
            title: title.into(),
            text: text.into(),
            options: Vec::new(),
            own: 0,
        }
    }
}

/// A page of the tour: what it is about, and the buttons that go with it.
struct Step {
    icon: &'static Skin,
    color: u32,
    title: &'static str,
    text: &'static str,
    keys: &'static [(&'static str, &'static str)],
}

/// The second page of the tour if the systems aren't on the left.
static FOLDERS: Step = Step {
    icon: &data::LINE_FOLDER,
    color: BLUE,
    title: "Every system has a folder",
    text: "Open one to get to its games. Give it its own name, color, cover and music. Your files \
           stay as they are.",
    keys: &[
        ("+", "Left and right for the folders"),
        ("A", "Open the folder"),
        ("Y", "Edit the folder"),
        ("B", "Back to the folders"),
    ],
};

/// Pages of the tour with other words where both halves share one screen.
static ALONE: [Step; 2] = [
    Step {
        icon: &data::BRAND,
        color: GREEN,
        title: "Your games, up close",
        text: "The large game is the one you chose. Choose it in your collection, with a finger or \
               with the buttons of a controller.",
        keys: &[
            ("A", "Open or start"),
            ("B", "Go back"),
            ("+", "Move around"),
            ("Y", "More about what you chose"),
        ],
    },
    Step {
        icon: &data::LINE_GAMEPAD,
        color: ORANGE,
        title: "Put a game in",
        text: "The game slides into the slot and starts. Go to your Home screen or back to \
               Cartigan, and it waits there for you.",
        keys: &[
            ("A", "Start, or resume a waiting game"),
            ("A", "Hold to take a waiting game out"),
            ("Y", "Turn it around, notes and manual"),
            ("R", "The next system"),
        ],
    },
];

/// The page of the tour about the AYN button.
const AYN_STEP: usize = 4;

static TOUR: [Step; 6] = [
    Step {
        icon: &data::BRAND,
        color: GREEN,
        title: "Two screens, one console",
        text: "The upper screen shows what you chose. You choose it on the lower one, with the \
               buttons or with a finger.",
        keys: &[
            ("A", "Open or start"),
            ("B", "Go back"),
            ("+", "Move around"),
            ("Y", "More about what you chose"),
        ],
    },
    Step {
        icon: &data::LINE_FOLDER,
        color: BLUE,
        title: "Every system has a folder",
        text: "Give it its own name, color, cover and music. Your files stay as they are. \
               Cartigan looks for missing covers by itself after the first scan.",
        keys: &[
            ("+", "Move between the folders"),
            ("A", "Open one"),
            ("Y", "Edit the folder"),
            ("B", "Back to the folders"),
        ],
    },
    Step {
        icon: &data::LINE_GAMEPAD,
        color: ORANGE,
        title: "Put a game in",
        text: "The game slides into the slot between the screens and starts. Press Home and it \
               waits there for you.",
        keys: &[
            ("A", "Start, or resume a waiting game"),
            ("A", "Hold to take a waiting game out"),
            ("Y", "Turn it around, notes and manual"),
            ("R", "The next system"),
        ],
    },
    Step {
        icon: &data::LINE_QUICK,
        color: PINK,
        title: "Everything else is behind Menu",
        text: "Your avatar, music, activity log, notifications, search and settings. The ones \
               you need most are also below your games, with a button for any app you like.",
        keys: &[("X", "Menu"), ("≡", "Start opens the settings"), ("−", "Select opens your apps")],
    },
    Step {
        icon: &data::LINE_BOLT,
        color: PURPLE,
        title: "The AYN button",
        text: "Volume, brightness, Wi-Fi and more, on top of any app or game. \
               Android asks you to turn it on once. If it says restricted, open App info for \
               Cartigan, then the menu, then Allow restricted settings.",
        keys: &[("+", "Left and right change a slider"), ("A", "Use what you chose")],
    },
    Step {
        icon: &data::LINE_PALETTE,
        color: GREEN,
        title: "Make it yours",
        text: "Pick a theme, a wallpaper and a main track, and build your avatar. You find this \
               tour again in Settings, under System.",
        keys: &[("≡", "Settings"), ("A", "Start playing")],
    },
];

fn words(options: &[&str]) -> Vec<String> {
    options.iter().map(|option| (*option).to_owned()).collect()
}

impl App {
    /// Whether a row can only be on or off.
    pub(crate) fn is_switch(row: &Row) -> bool {
        matches!(
            row,
            Row::Waves
                | Row::DayNight
                | Row::Quick
                | Row::Prints
                | Row::Wear
                | Row::ShowRate
                | Row::Discord
                | Row::MusicOn
                | Row::ReducedMotion
                | Row::Mark
                | Row::ChargeShow
                | Row::SameLight
                | Row::DspUse
                | Row::Knob(Knob::Sticks)
                | Row::DeepRest
                | Row::Swap
        )
    }

    /// What there is to choose from in a row.
    fn options(&self, row: &Row) -> Vec<String> {
        match row {
            Row::Night => NIGHTS.iter().map(|night| night_label(*night).into()).collect(),
            Row::Hue => std::iter::once("Original".to_owned())
                .chain(theme::FOLDERS.iter().map(|(name, _)| (*name).to_owned()))
                .collect(),
            Row::Accent => std::iter::once("As the theme".to_owned())
                .chain(theme::FOLDERS.iter().map(|(name, _)| (*name).to_owned()))
                .collect(),
            Row::Bubble(place) => {
                self.bubble_choices(*place).iter().map(|room| room.label().to_owned()).collect()
            }
            Row::Wallpaper => self.wallpapers().iter().map(|paper| paper.label().into()).collect(),
            Row::Letters => Letters::ALL.iter().map(|letters| letters.label().into()).collect(),
            Row::Arrange => Arrange::ALL.iter().map(|view| view.label().into()).collect(),
            Row::Columns if self.railed() => words(&["2", "3", "4", "5"]),
            Row::Columns => words(&["3", "4", "5", "6"]),
            Row::Grid | Row::FolderRows => {
                words(&["Automatic", "1 by 1", "2 by 2", "3 by 3", "4 by 4", "5 by 5"])
            }
            Row::Face => {
                Face::choices(self.prefs.outfit).iter().map(|face| face.label().into()).collect()
            }
            Row::Ritual => words(&["Insert the game", "Insert it quickly", "Start right away"]),
            Row::Clicks => words(&["Chimes", "Cartridge clicks"]),
            Row::Timeout if self.power.device.may_change => crate::power::timeouts(),
            Row::Knob(knob) => self.knob_options(*knob),
            Row::SpeakerFix => Self::speaker_options(),
            Row::Rocker if self.strip.allowed => words(&Self::REACH),
            Row::Buttons => words(&["Change the volume", "Left to the app"]),
            Row::Underclock => Self::underclock_options(),
            Row::Haptics => words(&["Off", "Light", "Medium", "Strong"]),
            Row::Sounds => words(&["Off", "Quiet", "Medium", "Loud"]),
            Row::Motion => words(&["Swings slowly", "Turns all the way", "Stands still"]),
            Row::FullSpeed => FULL_SPEEDS.into_iter().map(full_speed).collect(),
            Row::Saver => SAVERS.into_iter().map(saver).collect(),
            Row::Tv => Tv::ALL.iter().map(|tv| tv.label().into()).collect(),
            Row::Dim => words(&["Settles into the dark", "Turns black", "Stays on"]),
            Row::IssueWhat | Row::IssuePlace | Row::IssueOften => self.issue_options(row),
            row if Self::is_switch(row) => words(&["Off", "On"]),
            _ => Vec::new(),
        }
    }

    pub(crate) fn tells(&self, row: &Row) -> (&'static Skin, u32, &str) {
        let (icon, color, text): (&'static Skin, u32, &str) = match row {
            Row::Wear => (
                &data::LINE_FOLDER,
                ORANGE,
                "Games you play a lot get worn edges and fine scratches.",
            ),
            Row::Night => (
                &data::LINE_PALETTE,
                PURPLE,
                "A light theme can be dark from 7 in the evening to 7 in the morning.",
            ),
            Row::Hue => (
                &data::LINE_PALETTE,
                self.prefs.hue.checked_sub(1).map_or(GREEN, |at| theme::FOLDERS[at].1),
                "Turns the pages and the wallpaper into another color. Everything stays as easy to \
                 read.",
            ),
            Row::Looks => (
                &data::LINE_PALETTE,
                PINK,
                "The theme store. Some themes change only colors, and some change everything: letters, \
                 shapes, folders and layout.",
            ),
            Row::Wallpaper => (
                &data::LINE_IMAGE,
                BLUE,
                "What moves behind everything. Waves is the calm one. It changes while you choose.",
            ),
            Row::Waves => {
                (&data::LINE_IMAGE, BLUE, "Off keeps the wallpaper still and saves some battery.")
            }
            Row::DayNight => (
                &data::LINE_IMAGE,
                BLUE,
                "The backgrounds and the lighting follow the hour: warm at dawn and dusk, cooler and dimmer at night.",
            ),
            Row::Prints => (
                &data::LINE_IMAGE,
                PINK,
                "Pictures from a game, and its video, come out beside it when you stay on it for a moment.",
            ),
            Row::ShowRate => (
                &data::LINE_CHART,
                SLATE,
                "Shows how many pictures each screen gets per second, 120 on a smooth one. After a game \
                 went in, it also says how many of all frames of that animation were on time.",
            ),
            Row::Rehearse => (
                &data::LINE_PLAY,
                GREEN,
                "One game of every system goes into its machine, without starting. Afterwards you \
                 see how many frames were on time. B ends it, any other button goes on.",
            ),
            Row::FullSpeed => (
                &data::LINE_BOLT,
                ORANGE,
                "Everything moves with every picture the screens can show. After this time without \
                 a button or a touch, the wallpaper takes half of them to save battery.",
            ),
            Row::Saver => (
                &data::LINE_CLOCK,
                PURPLE,
                "Your games jump over both screens when nobody plays. It shows only if Android \
                 keeps the screens on that long. Battery and screen has that time.",
            ),
            Row::SaverNow => {
                (&data::LINE_PLAY, PURPLE, "Any button or a touch comes back here.")
            }
            Row::Reload => (
                &data::LINE_IMAGE,
                BLUE,
                "Forgets the pictures in memory and reads them from the card again. Nothing is deleted.",
            ),
            Row::AndroidDeveloper => (
                &data::LINE_ANDROID,
                GREEN,
                "Android only has this page after you tapped its build number seven times, in \
                 Android's settings under About.",
            ),
            Row::Fact(UPPER | LOWER | SCREEN, _) => (
                &data::LINE_WINDOWS,
                BLUE,
                "How many points Cartigan draws there, and how often the screen can show a new picture.",
            ),
            Row::Fact(LAST_INSERT, _) => (
                &data::LINE_CHART,
                GREEN,
                "Frames that were on time, of all the frames in it. Both screens count.",
            ),
            Row::Fact(IN_MEMORY, _) => (
                &data::LINE_IMAGE,
                PINK,
                "Covers, icons and other pictures that are ready to be drawn.",
            ),
            Row::Fact(UPLOADS | ABOVE | BELOW, _) => (
                &data::LINE_CHART,
                GREEN,
                "Peak time sending large pictures in one frame. Late counts how often the next \
                 frame missed a refresh when due right away. Other work can also cause a miss.",
            ),
            Row::Fact(CHIP, _) => (&data::LINE_WRENCH, SLATE, "What draws both screens."),
            Row::Discord => (
                &data::LINE_USER,
                PURPLE,
                "Your friends on Discord see the game, its system and how long you play. It goes \
                 through the Discord app on this device, and ends when you pause.",
            ),
            Row::Face => (
                &data::LINE_WINDOWS,
                BLUE,
                "All in one keeps the systems next to their games. HOME menu has large folders to \
                 the side. Carousel shows one large folder and its games.",
            ),
            Row::Accent => (
                &data::LINE_PALETTE,
                self.prefs.accent.checked_sub(1).map_or(PURPLE, |at| theme::FOLDERS[at].1),
                "The color of Start, of chosen rows and of the edges around them.",
            ),
            Row::Bubbles => (
                &data::LINE_ALL,
                BLUE,
                "Which five round buttons are at the bottom. Everything else stays in Menu, on X.",
            ),
            Row::Store => (
                Dock::Store.icon(),
                Dock::Store.color(),
                "What the round store button opens. It can be any app on this device.",
            ),
            Row::StoreChoice(_) => (
                Dock::Store.icon(),
                Dock::Store.color(),
                "The round button opens this app from now on. You can change it in Settings, \
                 under Home.",
            ),
            Row::Avatar => (
                Dock::Profile.icon(),
                Dock::Profile.color(),
                "Build your avatar and pick a pose for your picture. It is in Menu too, on X.",
            ),
            Row::Bubble(place) => {
                let room = self.bubbles().get(*place).copied().unwrap_or(Dock::Settings);
                (room.icon(), room.color(), "Left and right put another one here.")
            }
            Row::Columns => {
                (&data::LINE_ALL, GREEN, "How many games stand next to each other in a folder.")
            }
            Row::Grid => (
                &data::LINE_ALL,
                GREEN,
                "How many games or apps show at once in a folder. Choose Size in its menu to \
                 step through the sizes.",
            ),
            Row::FolderRows => (
                &data::LINE_ALL,
                GREEN,
                "How many folders show at once on the first page. Choose Size in its menu to \
                 step through the sizes.",
            ),
            Row::Quick => (
                &data::LINE_PLAY,
                GREEN,
                "Your last game has a folder of its own before all others, one press away. It goes on if it is \
                 still open, and starts from the beginning if it isn't.",
            ),
            Row::Ritual => (
                &data::LINE_GAMEPAD,
                ORANGE,
                "What you see before a game starts. Any button skips it.",
            ),
            Row::Rocker => (&data::LINE_SPEAKER, BLUE, self.rocker_about()),
            Row::Buttons => (
                &data::LINE_SPEAKER,
                BLUE,
                "Some apps turn pages with them. Left to the app, they do that, and Android's \
                 slider shows there. It counts when you open the app in Cartigan.",
            ),
            Row::Mixer => (
                &data::LINE_SPEAKER,
                PINK,
                "Left and right change it. A opens every volume: games, music, sounds, \
                 notifications and the alarm.",
            ),
            Row::Letters => {
                (&data::LINE_KEYBOARD, SLATE, "The order of the letters on Cartigan's keyboard.")
            }
            Row::MusicOn => {
                (&data::LINE_MUSIC, PINK, "Plays while you browse and stops when a game starts.")
            }
            Row::Clicks => {
                (&data::LINE_MUSIC, PINK, "Warm chimes, or the clicks of a real cartridge.")
            }
            Row::Sounds => (&data::LINE_SPEAKER, PINK, "How loud the buttons and menus are."),
            Row::Haptics => {
                (&data::LINE_BOLT, ORANGE, "Every button and game has a feel of its own.")
            }
            Row::Motion => (
                &data::LINE_FLIP,
                ORANGE,
                "How the game or folder on this screen moves while you look at it.",
            ),
            Row::ReducedMotion => (
                &data::LINE_STOP,
                SLATE,
                "Pages change at once, and nothing swings, floats or flies.",
            ),
            Row::Mark => (
                &data::LINE_PLAY,
                GREEN,
                "A short animation while Cartigan starts. Any button skips it, and it never shows while a game waits.",
            ),
            Row::Dim => (
                &data::LINE_CLOCK,
                PURPLE,
                "What the lower screen does during a game that only needs the upper one.",
            ),
            Row::Follow => (
                &data::LINE_WINDOWS,
                GREEN,
                "Shows a map, your team or your items on the lower screen, for over 200 older games. \
                 RetroArch needs Network Commands on for it, under Settings, Network. Others on \
                 your Wi-Fi could then control RetroArch.",
            ),
            Row::ChargeShow => (
                &data::LINE_BOLT,
                GREEN,
                "When the charger goes in, light spreads from the plug and a battery shows how \
                 full it is.",
            ),
            Row::Tv => (
                &data::LINE_WINDOWS,
                GREEN,
                match self.prefs.tv {
                    Tv::Automatic => {
                        "A connected controller brings everything into one picture on the TV. \
                         Without one you keep the lower screen in your hands."
                    }
                    Tv::Whole => {
                        "The TV shows folders and games in one picture, and the lower screen rests."
                    }
                    Tv::Both => {
                        "The TV shows the upper screen. Folders and games stay on the lower one."
                    }
                },
            ),
            Row::Swap => (
                &data::LINE_WINDOWS,
                BLUE,
                "Turns the pictures around, so the slot is on the other side.",
            ),
            Row::RomFolder | Row::AddRomFolder => (
                &data::LINE_FOLDER,
                BLUE,
                "The folder that holds one folder per system. Cartigan reads it and never changes \
                 it.",
            ),
            Row::MergeFolders => (
                &data::LINE_FOLDER,
                BLUE,
                "On, every ROMs folder is one library and a file in two folders shows once. Off, \
                 each folder gets its own section.",
            ),
            Row::EsDeFolder => (
                &data::LINE_IMAGE,
                BLUE,
                "Covers, titles and manuals that ES-DE already found come from here. Cartigan \
                 never changes them.",
            ),
            Row::Scrape => (
                &data::LINE_IMAGE,
                PINK,
                "Finds covers, genres, makers and years for games that have none. You start it, and it \
                 never touches your own files.",
            ),
            Row::Health => (
                &data::LINE_WRENCH,
                GREEN,
                "Missing covers, games no catalog knows, and copies of one file, in one place. It \
                 never removes anything.",
            ),
            Row::Unknown => (
                &data::LINE_SEARCH,
                PINK,
                "These show only their file name. A looks them up, without touching your files.",
            ),
            Row::Copy(_) => (
                &data::LINE_FOLDER,
                SLATE,
                "The same file is in more than one place. A goes to this copy, so you can choose \
                 which to keep in your files.",
            ),
            Row::Rescan => (
                &data::LINE_SEARCH,
                GREEN,
                "Looks through your folders again. Favorites, notes and play time stay.",
            ),
            Row::HomeApp => (
                &data::BRAND,
                GREEN,
                "Choose Cartigan here, and the Home button and every restart lead to it.",
            ),
            Row::Backup => (
                &data::LINE_NOTE,
                SLATE,
                "Writes your choices, notes and play time to a file. Accounts and keys are never \
                 in it. Neither are wallpaper pictures: those go with your theme.",
            ),
            Row::Restore => (
                &data::LINE_NOTE,
                SLATE,
                "Reads such a file and replaces the choices you have now.",
            ),
            Row::Paper(_) => (
                &data::LINE_IMAGE,
                BLUE,
                "Pick any picture on this device. Cartigan keeps a copy, fills the screen with it and \
                 softens it just enough to keep names readable.",
            ),
            Row::OnePaper => {
                (&data::LINE_IMAGE, BLUE, "The picture of the upper screen, below as well.")
            }
            Row::SaveLook => (
                &data::LINE_PALETTE,
                PURPLE,
                "Theme, wallpaper, your pictures, layout and folder colors in one file. Your games, \
                 names and notes aren't in it.",
            ),
            Row::OpenLook => (
                &data::LINE_PALETTE,
                PURPLE,
                "Puts on a theme from such a file. One press brings back the one you have now.",
            ),
            Row::UndoLook => (
                &data::LINE_PALETTE,
                PURPLE,
                "The theme you had before this one. Another press changes it again.",
            ),
            Row::GoBack => (
                &data::LINE_RECENT,
                SLATE,
                "Every update keeps a copy of your choices, notes and play time from just before it. \
                 This brings that copy back, and a second press undoes it.",
            ),
            Row::Player(_) => (
                &data::LINE_STICK,
                ORANGE,
                "What opens these games: an emulator, or RetroArch with one of its cores. Press A \
                 for the list.",
            ),
            Row::Runs(choice) => (
                &data::LINE_STICK,
                ORANGE,
                match choice.as_deref().map(systems::split) {
                    Some((_, Some(_))) => {
                        "RetroArch loads exactly this core. Download it in RetroArch first, under \
                         Load Core."
                    }
                    Some((package, _)) if systems::is_peanuts(package) => {
                        "Runs the games that Peanuts Native prepared, and others by the title ID in \
                         their file."
                    }
                    Some(_) => "Opens the game in this emulator.",
                    None if self.runs.1.is_some() => "Follows what you chose for the whole system.",
                    None => "The first one on this list that is installed.",
                },
            ),
            Row::Seat => (
                &data::LINE_SHELF,
                GREEN,
                match self.chosen_seat() {
                    Some(Seat::Upper) => {
                        "The game gets the large screen, and Cartigan stays on the lower one."
                    }
                    Some(Seat::Lower) => {
                        "The game gets the lower screen. Tap the upper one to come back to Cartigan."
                    }
                    Some(Seat::Both) => {
                        "The game gets the large screen, and Cartigan leaves the lower one to the \
                         emulator."
                    }
                    None => {
                        "The screen for these games. Left and right change it. DS, 3DS and Wii U \
                         games get both by themselves."
                    }
                },
            ),
            Row::FolderName => (&data::LINE_EDIT, ORANGE, "Only the name you see here changes."),
            Row::FolderStudio => {
                (&data::LINE_PALETTE, PURPLE, "Give the folder a color and a game for its front.")
            }
            Row::FolderMusic => {
                (&data::LINE_MUSIC, PINK, "A song of its own that plays while the folder is open.")
            }
            Row::FolderSort => (&data::LINE_SHUFFLE, GREEN, "The order of the games in it."),
            Row::FolderView => {
                (&data::LINE_SHELF, GREEN, "A grid, a shelf, a list or the real collection.")
            }
            Row::Arrange => (
                &data::LINE_SHELF,
                GREEN,
                "How the folders without a choice of their own open. Choose Layout in the menu to \
                 change it while you look.",
            ),
            Row::MusicRoom => {
                (&data::LINE_RECORD, PINK, "Your own songs, Cartigan's, a playlist and a timer.")
            }
            Row::SignIn => (
                &data::LINE_TROPHY,
                GREEN,
                "Your name and web API key stay on this device. Nothing connects before you enter \
                 them.",
            ),
            Row::SignOut => (&data::LINE_REMOVE, SLATE, "Forgets your name and key right away."),
            Row::Refresh => (&data::LINE_TROPHY, GREEN, "Asks RetroAchievements for news."),
            Row::WidgetAdd(_) => (
                &data::LINE_ALL,
                ORANGE,
                "Stands on your Widgets page. Android may ask you once whether Cartigan may show it.",
            ),
            Row::WidgetRemove(_) => (&data::LINE_REMOVE, SLATE, "Takes it off the page."),
            Row::FitOpen => (
                &data::LINE_MUSIC,
                PINK,
                "A text file that evens out one model of headphones: ParametricEQ or GraphicEQ, as \
                 AutoEq and Equalizer APO write them.",
            ),
            Row::FitSite => (
                &data::LINE_GLOBE,
                BLUE,
                "Pick your model there, choose EqualizerAPO ParametricEq as the app, and download \
                 the file. Then load it here.",
            ),
            Row::FitRemove => (&data::LINE_REMOVE, SLATE, "Your own bands stay as they are."),
            Row::DspUse => (
                &data::LINE_EQUAL,
                PINK,
                "JamesDSP does the sound, and Cartigan's equalizer rests. Games sound a little \
                 later with it. Turn it off here for games without that.",
            ),
            Row::DspOpen => (
                &data::LINE_EQUAL,
                PINK,
                "Start and stop it there, and choose bass, reverb and more. Some apps don't let it \
                 change their sound.",
            ),
            Row::DspSite => (
                &data::LINE_GLOBE,
                BLUE,
                "A free app with bass, reverb, wide sound and more. It is set up once, with Shizuku \
                 or a computer. Games sound a little later with it.",
            ),
            Row::Beside(_) => (
                &data::LINE_WINDOWS,
                BLUE,
                "Opens on the lower screen, and the game goes on above. Touch a screen to give it \
                 the buttons.",
            ),
            Row::FolderEarlier => (&data::LINE_PREV, BLUE, "One place toward the first folder."),
            Row::FolderLater => (&data::LINE_NEXT, BLUE, "One place toward the last folder."),
            Row::Folder(_) => (&data::LINE_FOLDER, BLUE, ""),
            Row::AllApps => {
                (&data::LINE_ANDROID, GREEN, "Every app on the device, sorted into kinds.")
            }
            Row::AllSettings => (&data::LINE_SETTINGS, SLATE, "Everything you can change."),
            Row::DeviceSettings => {
                (&data::LINE_SETTINGS, SLATE, "Opens the settings of Android itself.")
            }
            Row::Achievements => {
                (&data::LINE_TROPHY, GREEN, "Opens RetroAchievements in your browser.")
            }
            Row::Ayn if self.strip.allowed => (
                &data::LINE_BOLT,
                PURPLE,
                self.by_maker(
                    "It is on. In every app and game, the AYN button opens volume, brightness, Wi-Fi, Bluetooth, screenshots, recent \
                     apps and sleep over any game.",
                    "It is on. Both screens can have one brightness in every app and game, Cartigan's \
                     volume slider shows there, its keyboard stands on the lower screen, and Sleep \
                     now works.",
                ),
            ),
            Row::Ayn => (
                &data::LINE_BOLT,
                PURPLE,
                self.by_maker(
                    "Android asks you to turn on Cartigan in a list. If it says restricted, open App \
                     info for Cartigan, then the menu, then Allow restricted settings.",
                    "For one brightness and Cartigan's volume slider in every app, the keyboard on \
                     the lower screen, and Sleep now. Android asks you to turn on Cartigan in a \
                     list. If it says restricted, open App info for Cartigan, then the menu, then \
                     Allow restricted settings.",
                ),
            ),
            Row::Guide => (&data::LINE_STAR, ORANGE, "A short tour of both screens."),
            Row::OpenApp => (&data::LINE_PLAY, GREEN, "Starts the app."),
            Row::AppInfo => {
                (&data::LINE_SETTINGS, SLATE, "Storage, permissions and notifications of the app.")
            }
            Row::Uninstall => (
                &data::LINE_REMOVE,
                PINK,
                "Removes the app and its data from the device. Android asks you once more.",
            ),
            Row::Fact("Battery in an hour", _) => (
                &data::LINE_BATTERY,
                GREEN,
                "Measured while the game ran and nothing charged the device.",
            ),
            Row::Fact("Charges with", _) => {
                (&data::LINE_BOLT, ORANGE, "What goes into the battery at this moment.")
            }
            Row::Fact("Uses now", _) => {
                (&data::LINE_BOLT, ORANGE, "What the whole device takes at this moment.")
            }
            Row::Fact("Battery temperature", _) => {
                (&data::LINE_FAN, BLUE, "Up to about 45 °C is usual while you play and charge.")
            }
            Row::Update => (&data::LINE_FLIP, SLATE, self.update.about()),
            Row::Issue => (
                &data::LINE_CHAT,
                ORANGE,
                "Tell us with a few presses what is wrong. GitHub opens with it filled in, you \
                 read it, and you send it there. It needs a free GitHub account.",
            ),
            Row::IssueWhat => (&data::LINE_CHAT, ORANGE, ""),
            Row::IssuePlace => (&data::LINE_WINDOWS, BLUE, "Where you were when it happened."),
            Row::IssueOften => (&data::LINE_CLOCK, GREEN, "Whether it happens again by itself."),
            Row::IssueWords => (&data::LINE_EDIT, PURPLE, "A sentence helps, but you can skip it."),
            Row::IssueSend => (&data::LINE_GLOBE, SLATE, "Opens GitHub with it filled in. Nothing is sent before you press Submit there."),
            Row::Fact("Free storage", _) => (&data::LINE_FOLDER, SLATE, "Without the memory card."),
            Row::Fact(..) => (&data::LINE_CHART, GREEN, ""),
            Row::Equalizer => (
                &data::LINE_EQUAL,
                PINK,
                "Ten bands and more loudness for games, videos and music in every app. The \
                 speakers and headphones each keep their own.",
            ),
            Row::Power => (
                &data::LINE_BATTERY,
                GREEN,
                "Time left, brightness of each screen, when they turn off, and what each game \
                 takes from the battery.",
            ),
            Row::Light if self.power.device.may_change => (
                &data::LINE_SUN,
                ORANGE,
                "Left and right change it. It turns automatic brightness off and stays after you \
                 leave Cartigan.",
            ),
            Row::Timeout if self.power.device.may_change => (
                &data::LINE_CLOCK,
                BLUE,
                "How long Android waits before both screens turn off and the handheld \
                 sleeps. A game can keep them on.",
            ),
            Row::Light | Row::Timeout | Row::MayChange => (
                &data::LINE_SUN,
                ORANGE,
                "Lets Cartigan set Android's brightness and the time until the screens turn off. \
                 Android opens a page with a switch for it.",
            ),
            Row::Knob(_) if self.power.device.thor.state < 2 => (
                &data::LINE_WRENCH,
                PURPLE,
                "The Thor's performance mode, fan and stick lights. A small helper inside Cartigan \
                 changes them. Android asks a few questions first: allow each of them.",
            ),
            Row::Knob(Knob::Speed) => (
                &data::LINE_BOLT,
                ORANGE,
                "How fast the Thor may run. Standard is enough for most systems. High performance \
                 is for the heaviest games. It gets warmer and the battery empties faster.",
            ),
            Row::Knob(Knob::Fan) => (
                &data::LINE_FAN,
                BLUE,
                "Smart follows the heat. Off and Quiet are only there while the Thor runs slow \
                 enough for them.",
            ),
            Row::Knob(_) => (
                &data::LINE_STICK,
                PURPLE,
                "The lights around both sticks. They take a little of the battery.",
            ),
            Row::SpeakerFix => (
                &data::LINE_SPEAKER,
                PINK,
                "Makes voices and quiet sounds of small speakers clearer or fuller, and holds loud ones \
                 back before they crack. Works in games and most apps. Turn off a similar fix of your \
                 device first. Headphones stay as they are.",
            ),
            Row::DeepRest => (
                &data::LINE_SLEEP,
                PURPLE,
                "Turns Wi-Fi and Bluetooth off when you close the device, and on again when you \
                 open it. Downloads wait until then. Nothing changes on a cable or while music plays.",
            ),
            Row::Underclock => (
                &data::LINE_BOLT,
                GREEN,
                "Gives the processor a lower top speed. The device stays cooler and the battery \
                 lasts longer, but heavy games can slow down. Off brings back the full speed.",
            ),
            Row::Below => (
                &data::LINE_MUSIC,
                BLUE,
                "The Thor has a volume of its own for the lower screen. A small helper keeps it the \
                 same as the upper one. It is part of Cartigan. Android asks a few questions first: allow each of them.",
            ),
            Row::SameLight => (
                &data::LINE_SUN,
                ORANGE,
                self.by_maker(
                    "One brightness and one volume for both screens, also when you move Android's own. Automatic \
                     brightness stays in charge while it is on. With \
                     the AYN button on, this counts in every app and game.",
                    "One brightness for both screens, also when you move Android's own. Automatic \
                     brightness stays in charge while it is on. With the helper for both screens on, \
                     this counts in every app and game.",
                ),
            ),
            Row::LowerLight => (
                &data::LINE_MOON,
                PURPLE,
                "Makes only the lower screen darker, on top of Android's brightness. It counts \
                 wherever Cartigan draws there, also during a game.",
            ),
            Row::SleepNow if self.strip.allowed => {
                (&data::LINE_SLEEP, PURPLE, "Turns both screens off, like the power button.")
            }
            Row::SleepNow => (
                &data::LINE_SLEEP,
                PURPLE,
                self.by_maker(
                    "Android only lets Cartigan do this after you turn on its AYN button.",
                    "Android only lets Cartigan do this after you turn on its helper for both screens.",
                ),
            ),
            Row::BatterySaver => (
                &data::LINE_BATTERY,
                GREEN,
                "Opens Android's battery saver. It slows games down, so it is best for browsing.",
            ),
            Row::Access => (
                &data::LINE_CHECK,
                BLUE,
                "Everything Android can let Cartigan do, what you get for it, and whether it is \
                 on.",
            ),
            Row::Keys => (
                &data::LINE_KEYBOARD,
                BLUE,
                match self.power.device.keys {
                    0 => {
                        "Without this it never comes up in other apps. Press A and turn on \
                         Cartigan keyboard. If Android shows a list, come back after that and \
                         choose it. What you type only goes to that app."
                    }
                    1 => {
                        "It is on, but Android still uses another one. Press A and choose \
                         Cartigan keyboard. What you type only goes to that app."
                    }
                    _ => {
                        self.by_maker(
                            "It comes up when an app asks for text. Press A to choose another one, and \
                             Cartigan leaves it like that. With the AYN button on, it stands on the \
                             lower screen while you type above.",
                            "It comes up when an app asks for text. Press A to choose another one, and \
                             Cartigan leaves it like that. With the helper for both screens on, it \
                             stands on the lower screen while you type above.",
                        )
                    }
                },
            ),
            Row::MayRead => (
                &data::LINE_BELL,
                PINK,
                "Shows messages of your other apps in Cartigan and as a banner while you play. \
                 They stay on this device and are never saved.",
            ),
            Row::Report => (
                &data::LINE_FAN,
                SLATE,
                "Writes down what this device calls its fan, performance modes, lights and \
                 screens, and changes the brightness for two seconds to see what happens. Read it first, then send it to Claude, so Cartigan can learn to control \
                 them.",
            ),
        };
        (icon, color, self.alone_text(row).unwrap_or(text))
    }

    fn about(&self, row: &Row) -> Card {
        let (icon, color, text) = self.tells(row);
        let (label, value) = self.row_text(row);
        let mut card = Card::new(icon, color, &label, text);
        card.options = self.options(row);
        match card.options.iter().position(|option| *option == value) {
            Some(own) => card.own = own,
            None => {
                card.own = 0;
                card.options = if value.is_empty() { Vec::new() } else { vec![value] };
            }
        }
        card
    }

    /// Whether the upper screen has a page that goes with the one below.
    pub(crate) fn has_card(&self) -> bool {
        match self.panel {
            Panel::Menu(Menu::Folders) => false,
            Panel::Equalizer => true,
            Panel::Widgets
            | Panel::Surf
            | Panel::Menu(_)
            | Panel::Mixer
            | Panel::Guide
            | Panel::Hub
            | Panel::Trophies
            | Panel::Finds => true,
            Panel::Notices => self.chosen_notice().is_some() || !self.notices.allowed,
            Panel::Tray => self.tray_games().next().is_none(),
            Panel::Gallery => !self.shows_shots(),
            Panel::Closed => self.view == View::Tab(Tab::Settings),
            Panel::Name => self.shows_issue(),
            _ => false,
        }
    }

    pub(crate) fn card(&self) -> Option<Card> {
        if !self.has_card() {
            return None;
        }
        Some(match self.panel {
            Panel::Finds => match self.spot {
                Spot::Medals => Card::new(
                    &data::LINE_TROPHY,
                    GREEN,
                    "RetroAchievements",
                    "Finds boxes of older games with the account that also shows your trophies. \
                     It is asked for the list of a system, then for the boxes that are missing.",
                ),
                Spot::IgdbKey => Card::new(
                    &data::LINE_IMAGE,
                    BLUE,
                    "IGDB",
                    "Covers for nearly every system. The free key comes from Twitch: press Get \
                     key on the next page, register an application there with the address \
                     https://localhost, then copy its client ID and a new secret.",
                ),
                Spot::Stills => Card::new(
                    &data::LINE_IMAGE,
                    PINK,
                    "Pictures",
                    "Pictures from the games, logos and wide art. Press A to change how much \
                     space they may take. Covers always come in. Off removes the ones that were found when \
                     you leave this page. Your own files stay.",
                ),
                Spot::Clips => Card::new(
                    &data::LINE_MEDIA,
                    PINK,
                    "Videos",
                    "Short trailers from Steam play without sound beside a game that rests on \
                     this screen. Press A for how much space they may take. Off \
                     removes the ones that were found when you leave this page. Your own always play.",
                ),
                Spot::GridKey => Card::new(
                    &data::LINE_IMAGE,
                    BLUE,
                    "SteamGridDB",
                    "More covers to choose from. It needs a free key of your own. Press Get key \
                     on the next page to open the website that has it. It stays on this device.",
                ),
                _ => self.about(&Row::Scrape),
            },
            Panel::Guide => {
                let step = self.lesson();
                Card::new(step.icon, step.color, step.title, step.text)
            }
            Panel::Tray | Panel::Gallery => {
                let room = if self.panel == Panel::Tray { Dock::Tray } else { Dock::Gallery };
                Card::new(room.icon(), room.color(), room.label(), self.dock_text(room))
            }
            Panel::Hub => match self.spot {
                Spot::Room(room) => {
                    let mut card =
                        Card::new(room.icon(), room.color(), room.label(), self.dock_text(room));
                    if room == Dock::Notices && self.notice_count() > 0 {
                        card.options = vec![format!("{} new", self.notice_count())];
                    }
                    card
                }
                Spot::Own(own) => {
                    let (_, label, icon) =
                        self.owns().into_iter().find(|(other, ..)| *other == own)?;
                    let text = match own {
                        Own::Favorite => "Keeps the game in the Favorites folder.",
                        Own::Size => "Shows more or fewer on one page, from 1 by 1 up to 5 by 5.",
                        Own::Pin => "Keeps this game one press away on Home.",
                        Own::Layout => "Shows the games as a grid, a shelf, a list or one by one.",
                        Own::Folder => "Its name, color, cover, music, order and place.",
                        Own::App => "Open it, look at its info, or uninstall it.",
                        Own::Apps => "Every app on the device, sorted into kinds.",
                    };
                    Card::new(icon, BLUE, label, text)
                }
                _ => Card::new(&data::LINE_BACK, SLATE, "Back", "To your games."),
            },
            Panel::Widgets => {
                let room = Dock::Widgets;
                Card::new(room.icon(), room.color(), room.label(), self.dock_text(room))
            }
            Panel::Surf => {
                let room = Dock::Browser;
                let (title, host) = self.web_lines();
                let text = if host.is_empty() { self.dock_text(room) } else { &host };
                Card::new(room.icon(), room.color(), &title, text)
            }
            Panel::Equalizer => self.about(&Row::Equalizer),
            Panel::Mixer => {
                let fader = match self.spot {
                    Spot::Fader(index) => Fader::ALL[index],
                    _ => Fader::Media,
                };
                let own = fader == crate::mixer::Fader::Light && !self.prefs.same_light;
                let about = match fader {
                    _ if self.is_locked(fader) => {
                        "Android first has to let Cartigan change it. Press A or move the slider, \
                         and the page with the switch opens."
                    }
                    Fader::Media if self.power.device.below == 1 => {
                        "How loud games and videos are, on the upper screen. X adds the lower \
                         one. Android asks a few questions for that: allow each of them."
                    }
                    Fader::Light if self.is_alone() => "A makes the screen dim, and bright again.",
                    _ if own => "The brightness of the upper screen.",
                    _ => fader.about(),
                };
                let mut card = Card::new(fader.icon(), PINK, fader.name(), about);
                card.options = vec![self.loudness_label(fader)];
                card
            }
            Panel::Trophies => {
                let room = Dock::Trophies;
                let mut card = Card::new(room.icon(), GREEN, room.label(), self.dock_text(room));
                if let Some((badge, title, text, facts)) = cabinet::told(self) {
                    (card.badge, card.title, card.text) = (badge, title, text);
                    card.own = facts.len();
                    card.options = facts;
                }
                card
            }
            Panel::Notices => {
                let Some(notice) = self.chosen_notice() else {
                    return Some(Card::new(
                        &data::LINE_BELL,
                        PINK,
                        "Notifications",
                        "Messages from your other apps, here and as a banner while you play. They \
                         stay on this device and are never saved.",
                    ));
                };
                let title = if notice.title.is_empty() { &notice.app } else { &notice.title };
                let mut card = Card::new(&data::LINE_BELL, PINK, title, &notice.text);
                card.package = Some(notice.package.clone());
                card.options = vec![format!("{}, {}", notice.app, notice.when)];
                card
            }
            Panel::Menu(menu) => {
                let rows = self.menu_rows(menu);
                let mut card = self.about(rows.get(self.panel_row.min(rows.len() - 1))?);
                card.package = match rows.get(self.panel_row.min(rows.len() - 1)) {
                    Some(Row::Beside(index) | Row::StoreChoice(index)) => {
                        self.apps.get(*index).map(|app| app.package.clone())
                    }
                    Some(Row::WidgetAdd(index)) => {
                        self.widgets.offers.get(*index).map(|offer| offer.package.clone())
                    }
                    _ => None,
                };
                if menu == Menu::App {
                    let app = self.chosen_app()?;
                    card.package = Some(app.package.clone());
                    card.title.clone_from(&app.label);
                    card.options.clear();
                }
                card
            }
            _ => {
                let rows = self.rows();
                self.about(rows.get(self.row_selected.min(rows.len() - 1))?)
            }
        })
    }

    // The tour ----------------------------------------------------------------------------------

    /// Shows the tour by itself, once.
    pub fn welcome(&mut self, now: f64) {
        let resting = self.view == View::Tab(Tab::Home) && self.panel == Panel::Closed;
        if !self.prefs.guided && resting && !self.needs_setup() {
            self.open_guide(now);
        }
    }

    pub(crate) fn open_guide(&mut self, now: f64) {
        self.guide = 0;
        self.prefs.guided = true;
        self.save();
        self.open_room(Panel::Guide, Spot::Page(true), now);
    }

    pub(crate) fn turn_guide(&mut self, forward: bool, now: f64) {
        let next = if forward { self.guide + 1 } else { self.guide.wrapping_sub(1) };
        if next >= self.tour().len() {
            return self.sound(Sound::Edge);
        }
        self.guide = next;
        self.spot = if self.asks_for_ayn() { Spot::TurnOn } else { Spot::Page(true) };
        self.sound(Sound::Slide);
        self.animate(now, 0.3);
    }

    fn lesson(&self) -> &'static Step {
        let tour = self.tour();
        tour[self.guide.min(tour.len() - 1)]
    }

    /// The pages of the tour that fit this device.
    fn tour(&self) -> Vec<&'static Step> {
        let mut tour: Vec<&'static Step> = TOUR.iter().collect();
        if !self.railed() {
            tour[1] = &FOLDERS;
        }
        if self.is_alone() {
            (tour[0], tour[2]) = (&ALONE[0], &ALONE[1]);
        }
        if !self.shows_ayn() {
            tour.remove(AYN_STEP);
        }
        tour
    }

    /// Whether the tour has the page about the AYN button.
    fn shows_ayn(&self) -> bool {
        !self.is_alone() && !self.power.device.no_ayn
    }

    /// What something is called on a handheld from AYN, and on another one with two screens.
    pub(crate) fn by_maker(&self, ayn: &'static str, other: &'static str) -> &'static str {
        if self.power.device.no_ayn { other } else { ayn }
    }

    /// Whether the page about the AYN button can turn it on.
    fn asks_for_ayn(&self) -> bool {
        self.guide == AYN_STEP && self.shows_ayn() && !self.strip.allowed
    }

    pub(crate) fn guide_button(&mut self, button: Button, now: f64) {
        match button {
            Button::Left | Button::L1 => self.turn_guide(false, now),
            Button::Right | Button::R1 => self.turn_guide(true, now),
            Button::Up | Button::Down if self.asks_for_ayn() => {
                let up = button == Button::Up;
                self.spot = if up { Spot::TurnOn } else { Spot::Page(true) };
                self.sound(Sound::Move);
                self.animate(now, 0.1);
            }
            _ => self.sound(Sound::Edge),
        }
    }

    pub(crate) fn use_guide(&mut self, spot: Spot, now: f64) {
        match spot {
            Spot::TurnOn if self.asks_for_ayn() => {
                self.effects.push(Effect::Allow(Access::Ayn));
                self.sound(Sound::Select);
            }
            Spot::Page(true) | Spot::TurnOn if self.guide + 1 == self.tour().len() => {
                self.close_panel(now);
                self.sound(Sound::Select);
            }
            Spot::Page(forward) => self.turn_guide(forward, now),
            _ => self.turn_guide(true, now),
        }
    }
}

/// The icon of a row on a round piece of plastic. Glass like the large one's would be too pale for it.
pub(crate) fn chip(p: &mut Painter, rect: Rect, color: u32, icon: &Skin) {
    let color = Color::hex(color);
    if !p.coat.is_classic() {
        p.ball(rect, 1.0, color);
        let ink = p.coat.button(color).1;
        return p.icon(icon, rect.inset(rect.h * 0.23), ink);
    }
    let (top, low) = (color.mix(Color::WHITE, 0.14), color.mix(Color::BLACK, 0.12));
    p.gradient(rect, rect.h / 2.0, top, low);
    hub::gleam(p, rect, 0.6);
    p.icon(icon, rect.inset(rect.h * 0.21), Color::WHITE);
}

/// The unit for words in the room next to a card.
pub(crate) fn word_unit(p: &Painter, u: f32) -> f32 {
    u.max((p.stage.w / 236.0).min(0.0016 * p.size.1))
}

/// The upper screen next to a list: what the chosen row is, and what it can be.
pub(crate) fn draw(app: &mut App, p: &mut Painter, t: &Theme, u: f32, card: &Card, now: f64) {
    if app.explained.0 != card.title {
        app.explained = (card.title.clone(), now);
        app.animate_screen(Screen::Upper, now, 0.3);
    }
    let beside = app.is_wide() && !app.is_card();
    if let (true, Panel::Menu(menu)) = (beside, app.panel) {
        p.stage = Rect::new(0.0, p.stage.y, layout::card(app, menu).x, p.stage.h);
    }
    let since = ((now - app.explained.1) / 0.26) as f32;
    let shown = if app.prefs.reduced_motion { 1.0 } else { ease_out(since.clamp(0.0, 1.0)) };
    let w = p.stage.w;
    // Words need less width than a large game, so next to a wide card they don't get as small.
    let u = if app.is_card() && !app.is_stacked() { word_unit(p, u) } else { u };
    let narrow = w < 600.0 * u;
    let (_, top) = stage::corner(p, u);
    let middle = w / 2.0;
    let side = 88.0 * u;
    // The bubble settles, the words follow it by a hair.
    let grow = 0.9 + 0.1 * shown;
    let rect = Rect::new(middle - side / 2.0, (top + 62.0) * u, side, side).scaled(grow);
    if let Some(package) = &card.package {
        if let Some(index) = app.apps.iter().position(|entry| entry.package == *package) {
            stage::flat(app, p, stage::Cart::App(index), rect.center(), 1.3 * rect.h, 0.0, shown);
        } else {
            let image = app.package_icon(package);
            p.tilted_art(&format!("app:{package}"), image.as_ref(), rect, 28.0 * u, 0.0, shown);
        }
    } else if let Some((badge, image)) =
        card.badge.as_ref().and_then(|badge| Some((badge, app.badge_image(badge)?)))
    {
        let rect = rect.scaled(1.24);
        let under = Color::BLACK.alpha(0.34 * shown);
        p.soft(rect.offset(0.0, 7.0 * u), 18.0 * u, 16.0 * u, under);
        p.tilted_art(&format!("badge:{badge}"), Some(&image), rect, 18.0 * u, 0.0, shown);
    } else {
        let color = Color::hex(card.color).alpha(shown);
        // As wide as one on the first page is in units, so its shadow is right.
        hub::bubble(p, rect.h / 44.0, rect, (color, card.icon, 23.0), 0.0);
    }
    let drop = 6.0 * u * (1.0 - shown);
    let px = draw::TITLE * u;
    let room = side_room(p, u, 120.0);
    // In a narrow place a long name gets smaller before it is cut.
    let long = p.fonts.width(px.round(), &card.title).max(1.0);
    let px = if narrow && long > room { (px * (room / long).max(0.58)).floor() } else { px };
    let name = p.fonts.fit(px.round(), &card.title, room);
    let y = (top + 193.0) * u + drop;
    let words = 16.0 * u;
    let most = if narrow { 9 } else { 4 };
    let lines = p.fonts.wrap(words, &card.text, side_room(p, u, 40.0).min(470.0 * u), most);
    // The walls of some themes are too lively to read words on.
    let paper = |p: &mut Painter, long: f32, from: f32, to: f32| {
        if !p.coat.is_classic() {
            let long = long + 36.0 * u;
            let rect = Rect::new(middle - long / 2.0, from, long, to - from);
            hub::glass(p, u, rect, 14.0 * u, t.panel.alpha(shown), 0.0);
        }
    };
    let long = lines.iter().map(|line| p.fonts.width(words, line));
    let long = long.fold(p.fonts.width_in(Weight::Title, px, &name), f32::max);
    // The letters of a comic are taller.
    let above = if t.outfit == Outfit::Pop { 37.0 } else { 30.0 };
    paper(p, long, y - above * u, y + (20.0 + 21.5 * lines.len() as f32) * u);
    draw::title(p, t, px, middle, y, Center, shown, &name);
    let px = words;
    let below = y + (27.0 + 21.5 * lines.len() as f32 + 16.0) * u;
    for (index, line) in lines.iter().enumerate() {
        let y = y + (27.0 + 21.5 * index as f32) * u;
        p.text(px, middle, y, Center, t.title.alpha(0.86 * shown), line);
    }
    if beside {
        // The row is where they would be, and the menu has the one that counts.
        return;
    }
    // Everything it can be, in as many rows as it takes.
    let px = 14.6 * u;
    let (gap, high, room) = (8.0 * u, 30.0 * u, side_room(p, u, 40.0).min(600.0 * u));
    let mut rows: Vec<(f32, Vec<(f32, usize)>)> = vec![(0.0, Vec::new())];
    for (index, option) in card.options.iter().enumerate() {
        let long = (p.fonts.width(px.round(), option) + 26.0 * u).min(room);
        let row = rows.len() - 1;
        if rows[row].0 + long > room && !rows[row].1.is_empty() {
            rows.push((0.0, Vec::new()));
        }
        if let Some((width, row)) = rows.last_mut() {
            row.push((long, index));
            *width += long + gap;
        }
    }
    let mut first = (top + 348.0) * u - (rows.len() as f32 - 1.0) * (high + 6.0 * u);
    if narrow {
        first = first.max(below);
    }
    // On a small screen only those around the chosen one fit.
    let fits = ((p.size.1 - first) / (high + 6.0 * u)).max(1.0) as usize;
    let own = rows.iter().position(|(_, row)| row.iter().any(|(_, option)| *option == card.own));
    let skip = own.unwrap_or(0).saturating_sub(fits / 2).min(rows.len().saturating_sub(fits));
    let there = rows.len().saturating_sub(skip).min(fits);
    if !card.options.is_empty() {
        let long = rows.iter().fold(0.0, |long: f32, (width, _)| long.max(width - gap));
        let last = first + (there as f32 - 1.0) * (high + 6.0 * u);
        paper(p, long - 16.0 * u, first - 0.74 * high, last + 0.74 * high);
    }
    for (index, (width, row)) in rows.into_iter().skip(skip).take(fits).enumerate() {
        let mut x = middle - (width - gap) / 2.0;
        for (long, option) in row {
            let pill =
                Rect::new(x, first + index as f32 * (high + 6.0 * u) - high / 2.0, long, high);
            let own = option == card.own;
            let ink = if own {
                p.fill(pill, high / 2.0, t.accent.alpha(shown));
                t.on_accent
            } else {
                t.title.alpha(0.85)
            };
            p.text_fit(px, pill, Center, ink.alpha(ink.0[3] * shown), &card.options[option]);
            x += long + gap;
        }
    }
}

/// Every place on the page of the tour that can be pressed.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![
        (at(12.0, 312.0, 84.0, 36.0), Spot::Back),
        (at(300.0, 312.0, 106.0, 36.0), Spot::Page(true)),
    ];
    if app.asks_for_ayn() {
        all.push((at(109.0, 224.0, 200.0, 44.0), Spot::TurnOn));
    }
    all
}

/// The lower screen of the tour: the buttons that do it.
pub(crate) fn tour(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
) {
    let (t, c) = (desk.t, desk.c);
    let step = app.lesson();
    let gap = 56.0 * c;
    let tall = gap * step.keys.len() as f32;
    let first = if app.asks_for_ayn() { y + 78.0 * c } else { y + 162.0 * c - tall / 2.0 };
    for (index, (key, what)) in step.keys.iter().enumerate() {
        let middle = first + gap * (index as f32 + 0.5);
        let side = 38.0 * c;
        let disc = Rect::new(x + 62.0 * c, middle - side / 2.0, side, side);
        p.soft(disc.offset(0.0, 2.0 * c), side / 2.0, 4.0 * c, Color::BLACK.alpha(0.22));
        p.gradient(disc, side / 2.0, t.ink.mix(Color::WHITE, 0.18), t.ink);
        match *key {
            // The buttons with a sign instead of a letter.
            "+" => {
                let arm = 5.6 * c;
                let (cx, cy) = disc.center();
                let long = 10.0 * c;
                p.fill(Rect::new(cx - long, cy - arm / 2.0, 2.0 * long, arm), 1.6 * c, t.panel);
                p.fill(Rect::new(cx - arm / 2.0, cy - long, arm, 2.0 * long), 1.6 * c, t.panel);
            }
            "≡" | "−" => {
                let count = if *key == "≡" { 3 } else { 1 };
                let (cx, cy) = disc.center();
                for bar in 0..count {
                    let at = cy + (bar as f32 - (count - 1) as f32 / 2.0) * 5.4 * c;
                    let line = Rect::new(cx - 8.0 * c, at - 1.2 * c, 16.0 * c, 2.4 * c);
                    p.fill(line, 1.2 * c, t.panel);
                }
            }
            letter => p.text_fit(18.0 * c, disc, Center, t.panel, letter),
        }
        let line = Rect::new(disc.x + side + 16.0 * c, middle - 14.0 * c, 280.0 * c, 28.0 * c);
        p.text_fit(15.6 * c, line, Left, t.ink, what);
    }
    let middle = (x + 199.0 * c, y + 330.0 * c);
    crate::sheets::dots(p, t, c, middle, app.guide as f32, app.tour().len(), 1.0);
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Page(_) => {
                let last = app.guide + 1 == app.tour().len();
                // Where something can be turned on, that is the main key.
                let ink = desk.key(p, *rect, *spot, !app.asks_for_ayn());
                p.text_fit(14.0 * c, *rect, Center, ink, if last { "Done" } else { "Next" });
            }
            Spot::TurnOn => {
                let ink = desk.key(p, *rect, *spot, true);
                p.text_fit(14.0 * c, *rect, Center, ink, "Turn it on");
            }
            _ => {}
        }
    }
}

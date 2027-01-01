//! What the rows of the menus and Settings say.

use cartigan_core::systems;

use super::{App, DEVELOPER, Dock, Filter, LibraryState, Menu, Panel, Row, duration};
use crate::developer::full_speed;
use crate::diary::date_text;
use crate::discord::Reach;
use crate::layout;
use crate::outfit::Outfit;
use crate::prefs::{Face, Motion, Ritual, Rumble, Seat};
use crate::rooms::SWATCHES;
use crate::saver::saver;
use crate::theme::{FOLDERS, ThemeName};
use crate::trophies::State;

/// ROMs folders that Cartigan reads.
pub const MAX_ROM_FOLDERS: usize = 4;
/// The ROMs folder, the ES-DE folder, and going on without them.
pub const SETUP_CHOICES: usize = 3;

/// What a light theme can turn into from the evening to the morning.
pub(crate) const NIGHTS: [Option<ThemeName>; 3] =
    [None, Some(ThemeName::Dark), Some(ThemeName::Amoled)];

pub(crate) fn night_label(night: Option<ThemeName>) -> &'static str {
    night.map_or("The same", ThemeName::label)
}

impl App {
    /// The settings in the group that is showing.
    pub(crate) fn rows(&self) -> Vec<Row> {
        self.fitting(self.group_rows())
    }

    /// Finds a setting again after others came or went above it.
    pub(crate) fn stay_on(&mut self, row: &Row) {
        if let Some(place) = self.rows().iter().position(|other| other == row) {
            self.row_selected = place;
        }
    }

    /// What the theme that is on leaves to choose. An outfit has colors of its own.
    fn theme_rows(&self) -> Vec<Row> {
        match (self.prefs.outfit, self.prefs.theme) {
            (Outfit::Classic, ThemeName::Light) => vec![Row::Night, Row::Hue],
            (Outfit::Classic, _) => vec![Row::Hue],
            _ => Vec::new(),
        }
    }

    pub(crate) fn group_rows(&self) -> Vec<Row> {
        match self.settings_tab {
            0 => {
                let mut rows = vec![Row::HomeApp, Row::Looks];
                rows.extend(self.theme_rows());
                rows.extend([Row::Accent, Row::Wallpaper, Row::Face]);
                rows.extend(self.paper_rows());
                rows.extend([
                    Row::Waves,
                    Row::DayNight,
                    Row::Motion,
                    Row::Wear,
                    Row::Arrange,
                    Row::Prints,
                    Row::Columns,
                    Row::Grid,
                ]);
                if self.prefs.face == Face::Tiles {
                    rows.push(Row::FolderRows);
                }
                rows.extend([Row::Quick, Row::Bubbles]);
                if self.bubbles().contains(&Dock::Store) {
                    rows.push(Row::Store);
                }
                rows.extend([Row::Avatar, Row::Saver, Row::SaverNow]);
                rows.extend([Row::SaveLook, Row::OpenLook]);
                if self.prefs.style_before.is_some() {
                    rows.push(Row::UndoLook);
                }
                rows
            }
            1 => {
                let mut rows = vec![Row::Ritual];
                let roms = self.folders[0].len();
                if roms > 0 {
                    rows.push(Row::RomFolder);
                }
                if roms < MAX_ROM_FOLDERS {
                    rows.push(Row::AddRomFolder);
                }
                if roms > 1 {
                    rows.push(Row::MergeFolders);
                }
                rows.extend([Row::EsDeFolder, Row::Scrape, Row::Rescan, Row::Health]);
                if self.power.device.discord != Reach::Never {
                    rows.push(Row::Discord);
                }
                rows
            }
            2 => vec![
                Row::Power,
                Row::MusicOn,
                Row::Mixer,
                Row::Rocker,
                Row::Equalizer,
                Row::SpeakerFix,
                Row::Sounds,
                Row::Clicks,
                Row::Letters,
                Row::Haptics,
                Row::ReducedMotion,
                Row::Mark,
                Row::Dim,
                Row::Follow,
                Row::Swap,
                Row::Tv,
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
            DEVELOPER => self.developer_rows(),
            _ => {
                let mut rows =
                    vec![Row::Update, Row::Guide, Row::Access, Row::Backup, Row::Restore];
                rows.push(Row::Issue);
                if self.kept.is_some() || self.returned {
                    rows.push(Row::GoBack);
                }
                rows
            }
        }
    }

    pub(crate) fn menu_title(&self, menu: Menu) -> (String, String) {
        let count = self.closed.get(self.filter).map_or(0, |folder| folder.count);
        let titles = if count == 1 { "1 title".to_owned() } else { format!("{count} titles") };
        match menu {
            Menu::Quick => ("Controls".into(), "Left and right change a choice".into()),
            Menu::Folder => (self.filter_label(self.filter), titles),
            Menu::Folders => ("Folders".into(), "Go straight to another folder".into()),
            Menu::App => self.chosen_app().map_or_else(Default::default, |app| {
                let kind = self.kinds[self.apps_shown()[self.app_selected]].label();
                (app.label.clone(), kind.to_owned())
            }),
            Menu::Runs => {
                let (system, game) = &self.runs;
                let game = game.as_ref().and_then(|id| self.index_of(id));
                match game {
                    Some(game) => (self.names[game].clone(), "Opens with".into()),
                    None => (format!("{system} games"), "Open with".into()),
                }
            }
            Menu::Power => ("Battery and screen".into(), self.power_line()),
            Menu::Health => ("Library health".into(), "Nothing is ever removed for you".into()),
            Menu::Access => {
                ("What Cartigan may do".into(), "Android asks you for each of them".into())
            }
            Menu::Issue => {
                ("Report an issue".into(), "You read all of it before it goes anywhere".into())
            }
            Menu::Bubbles => {
                ("Round buttons".into(), "Whatever isn't here stays in Menu, on X".into())
            }
            Menu::Profile => ("Your play time".into(), "Counted by Cartigan on this device".into()),
            Menu::WidgetAdd => ("Add a widget".into(), "What your apps offer".into()),
            Menu::WidgetEdit => ("Your widgets".into(), "Press A to remove one".into()),
            Menu::Fit => (
                "Headphone correction".into(),
                "Lies under your own bands, on headphones only".into(),
            ),
            Menu::Dsp => {
                let text = if self.dsp_on() {
                    "Does the sound now, Cartigan's equalizer rests"
                } else {
                    "Many more effects, but games sound a little later"
                };
                ("JamesDSP".into(), text.into())
            }
            Menu::Store => ("Store button".into(), "Which app does it open?".into()),
            Menu::Beside => {
                let back = if self.strip.allowed && !self.power.device.no_ayn {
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
        let rows = self.all_menu_rows(menu);
        // The AYN button has a place among what Android allows, on any device.
        if menu == Menu::Access && self.is_alone() {
            return rows.into_iter().filter(|row| *row != Row::Below).collect();
        }
        self.fitting(rows)
    }

    fn all_menu_rows(&self, menu: Menu) -> Vec<Row> {
        match menu {
            Menu::App => {
                let kept = self.chosen_app().is_some_and(|app| app.built_in);
                let last = if kept {
                    Row::Fact("Uninstall", "It came with the device".into())
                } else {
                    Row::Uninstall
                };
                let own = self.buttons_row();
                [Row::OpenApp].into_iter().chain(own).chain([Row::AppInfo, last]).collect()
            }
            Menu::Quick => {
                // As long as it does nothing, it comes first.
                let mut rows = if self.strip.allowed { vec![] } else { vec![Row::Ayn] };
                rows.extend([
                    Row::Mixer,
                    Row::Equalizer,
                    Row::SpeakerFix,
                    Row::Power,
                    Row::MusicRoom,
                    Row::Face,
                    Row::Looks,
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
                    rows.extend([Row::FolderSort, Row::FolderView, Row::Columns, Row::Grid]);
                }
                rows.extend([Row::FolderEarlier, Row::FolderLater]);
                rows
            }
            Menu::Power => self.power_rows(),
            Menu::Health => self.health_rows(),
            Menu::Access => {
                let mut rows =
                    vec![Row::HomeApp, Row::Ayn, Row::Keys, Row::MayRead, Row::MayChange];
                if self.power.device.below > 0 {
                    rows.push(Row::Below);
                }
                rows.push(Row::DeviceSettings);
                rows
            }
            Menu::Folders => (0..self.filters.len()).map(Row::Folder).collect(),
            Menu::Runs => {
                let mut all = systems::choices(&self.runs.0, &self.installed);
                if self.runs_prepared() {
                    all.retain(|choice| systems::is_peanuts(choice));
                }
                let players = std::iter::once(None).chain(all.into_iter().map(Some));
                let mut rows: Vec<Row> = players.map(Row::Runs).collect();
                // A device with one screen has nothing to choose.
                if !self.is_alone() {
                    rows.push(Row::Seat);
                }
                rows
            }
            Menu::Bubbles => {
                let own = self.bubbles();
                let store = own.contains(&Dock::Store).then_some(Row::Store);
                (0..own.len()).map(Row::Bubble).chain(store).collect()
            }
            Menu::Issue => vec![
                Row::IssueWhat,
                Row::IssuePlace,
                Row::IssueOften,
                Row::IssueWords,
                Row::IssueSend,
            ],
            Menu::Beside => self.beside_rows(),
            Menu::Store => self.store_rows(),
            Menu::Fit => self.fit_rows(),
            Menu::Dsp => self.dsp_rows(),
            Menu::WidgetAdd | Menu::WidgetEdit => self.widget_rows(menu),
            Menu::Trophies if !self.signed_in() => vec![Row::SignIn, Row::Achievements],
            Menu::Trophies => vec![Row::Refresh, Row::Achievements, Row::SignOut],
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

    /// How many rows of the open menu are above its place.
    pub(crate) fn menu_scroll(&self, now: f64) -> f32 {
        // Under the text of a report, only the chosen row shows.
        if self.issue_covers() { self.panel_row as f32 } else { self.page_scroll.at(now) }
    }

    pub(crate) fn follow_menu(&mut self, now: f64) {
        let Panel::Menu(menu) = self.panel else { return };
        self.animate(now, 0.2);
        if self.issue_covers() {
            // The list stays where it is, because the only row there is needs no way to it.
            return;
        }
        let page = layout::menu(self, menu);
        let row = self.panel_row as f32;
        let scroll = self.page_scroll.target().clamp((row + 1.0 - page.visible).max(0.0), row);
        // The page can have more room than a moment ago, and then it doesn't stay at its end.
        let scroll = scroll.min(page.limit(self.menu_rows(menu).len()));
        let time = self.seconds(0.18);
        self.page_scroll.go(now, scroll, time);
        if menu == Menu::Folders {
            self.show(now);
        }
    }

    pub(crate) fn row_text(&self, row: &Row) -> (String, String) {
        let on = |value: bool| if value { "On" } else { "Off" }.to_owned();
        let folder = |kind: usize| match self.folders[kind].join(", ") {
            names if names.is_empty() => "Choose".to_owned(),
            names => names,
        };
        let (label, value): (&str, String) = match row {
            Row::Wear => ("Wear on games", on(self.prefs.wear)),
            Row::Night => ("Theme at night", night_label(self.prefs.nightfall).into()),
            Row::Hue => {
                let own = self.prefs.hue.checked_sub(1).and_then(|at| FOLDERS.get(at));
                ("Color of the theme", own.map_or("Original", |(name, _)| *name).into())
            }
            Row::Looks => ("Theme", self.theme_title()),
            Row::Wallpaper => ("Wallpaper", self.prefs.wallpaper.label().into()),
            Row::Waves => ("Moving wallpaper", on(self.prefs.waves)),
            Row::DayNight => ("Day-night cycle", on(self.prefs.day_night)),
            Row::Prints => ("Pictures beside a game", on(self.prefs.prints)),
            Row::ChargeShow => ("Charging animation", on(self.prefs.charge_show)),
            Row::ShowRate => ("Show frame rate", on(self.prefs.show_rate)),
            Row::Rehearse => ("Loading animations", "Play them all".into()),
            Row::FullSpeed => ("Full speed without input", full_speed(self.prefs.full_speed)),
            Row::Saver => ("Screensaver", saver(self.prefs.saver)),
            Row::SaverNow => ("Look at the screensaver", "Show".into()),
            Row::Reload => ("Pictures", "Load again".into()),
            Row::AndroidDeveloper => ("Android's developer options", "Open".into()),
            Row::Discord => ("Show the game on Discord", self.discord_line()),
            Row::Columns => {
                // Next to the systems there is room for one less.
                let count = self.prefs.columns - usize::from(self.railed());
                ("Games per row", count.to_string())
            }
            Row::Grid => ("Size of the grid", grid(self.prefs.grid)),
            Row::Accent => {
                let own = self.prefs.accent.checked_sub(1).and_then(|at| FOLDERS.get(at));
                ("Color of the keys", own.map_or("As the theme", |(name, _)| *name).into())
            }
            Row::Bubbles => ("Round buttons", "Choose".into()),
            Row::Bubble(place) => {
                const PLACES: [&str; 5] = ["First", "Second", "Third", "Fourth", "Fifth"];
                let own = self.bubbles().get(*place).map_or("", |room| room.label());
                (PLACES.get(*place).unwrap_or(&""), own.into())
            }
            Row::Store => {
                let own = self.store_app().map(|index| self.apps[index].label.clone());
                ("Store button", own.unwrap_or_else(|| "Choose an app".into()))
            }
            Row::Avatar => ("Avatar", self.prefs.nickname.clone()),
            Row::FolderRows => ("Size of the folders", grid(self.prefs.folder_rows)),
            Row::Face => (
                if self.is_alone() { "Layout" } else { "Lower screen" },
                self.prefs.face.label().into(),
            ),
            Row::Quick => ("Quick resume", on(self.prefs.quick_resume)),
            Row::Ritual => (
                "When you press Play",
                match self.prefs.ritual {
                    Ritual::Full => "Insert the game".into(),
                    Ritual::Quick => "Insert it quickly".into(),
                    Ritual::Off => "Start right away".into(),
                },
            ),
            Row::Mixer => ("Volume", self.loudness_text()),
            Row::Rocker => ("Volume slider", self.rocker_text()),
            Row::Buttons => ("Volume buttons", self.buttons_text().into()),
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
            Row::Haptics => (
                "Vibration",
                match self.prefs.rumble {
                    _ if !self.prefs.haptics => "Off".into(),
                    Rumble::Light => "Light".into(),
                    Rumble::Medium => "Medium".into(),
                    Rumble::Strong => "Strong".into(),
                },
            ),
            Row::Motion => (
                if self.is_alone() { "Large game" } else { "Game on the upper screen" },
                match self.prefs.motion {
                    Motion::Sway => "Swings slowly".into(),
                    Motion::Turn => "Turns all the way".into(),
                    Motion::Still => "Stands still".into(),
                },
            ),
            Row::ReducedMotion => ("Reduce motion", on(self.prefs.reduced_motion)),
            Row::Mark => ("Startup animation", on(self.prefs.mark)),
            Row::Dim => (
                "Lower screen while playing",
                match (self.prefs.dim_while_playing, self.prefs.black_when_dim) {
                    (false, _) => "Stays on".into(),
                    (true, false) => "Settles into the dark".into(),
                    (true, true) => "Turns black".into(),
                },
            ),
            Row::Follow => ("Live from your game", on(self.prefs.follow)),
            Row::Tv => ("On a TV", self.prefs.tv.label().into()),
            Row::Swap => (
                if self.is_alone() { "Swap sides" } else { "Swap screens" },
                on(self.prefs.swap_screens),
            ),
            Row::RomFolder => (
                if self.folders[0].len() > 1 { "Replace ROMs folders" } else { "ROMs folder" },
                folder(0),
            ),
            Row::AddRomFolder => {
                let label =
                    if self.folders[0].is_empty() { "ROMs folder" } else { "Another ROMs folder" };
                let scanning = self.library == LibraryState::Scanning;
                (label, if scanning { "Looking for games" } else { "Add" }.into())
            }
            Row::MergeFolders => ("Merge into one library", on(self.prefs.merge_folders)),
            Row::EsDeFolder => ("ES-DE folder", folder(1)),
            Row::Scrape => (
                "Game art and info",
                match self.bare() {
                    _ if self.scraper.running => "Searching".into(),
                    0 => match self.dull() {
                        0 => match self.plain() {
                            0 => "Every game has a cover".into(),
                            1 => "1 game with more to find".into(),
                            plain => format!("{plain} games with more to find"),
                        },
                        1 => "1 cover may get sharper".into(),
                        dull => format!("{dull} covers may get sharper"),
                    },
                    1 => "1 cover missing".into(),
                    count => format!("{count} covers missing"),
                },
            ),
            Row::Health => ("Library health", self.health_line()),
            Row::Unknown => ("Not recognized", self.unknown_line()),
            Row::Copy(id) => match self.index_of(id) {
                Some(game) => (self.names[game].as_str(), self.games[game].path.clone()),
                None => ("Copy", "No longer in the library".into()),
            },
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
            | Row::Knob(_)
            | Row::Underclock
            | Row::DeepRest
            | Row::SpeakerFix
            | Row::SameLight
            | Row::Timeout
            | Row::SleepNow
            | Row::BatterySaver
            | Row::Access
            | Row::MayChange
            | Row::Below
            | Row::MayRead
            | Row::Keys
            | Row::Report => self.power_text(row),
            Row::Issue
            | Row::IssueWhat
            | Row::IssuePlace
            | Row::IssueOften
            | Row::IssueWords
            | Row::IssueSend => return self.issue_text(row),
            Row::Backup => ("Back up your choices and notes", "Save".into()),
            Row::Update => ("Version", self.update.value()),
            Row::Restore => ("Bring back a backup", "Open".into()),
            Row::Paper(_) | Row::OnePaper => self.paper_text(row),
            Row::SaveLook => ("Save your theme as a file", "Save".into()),
            Row::OpenLook => ("Open a theme file", "Open".into()),
            Row::UndoLook => ("Back to the theme before", "Undo".into()),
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
                let own = self.folder_song();
                ("Folder music", own.map_or("Main", |song| self.song_title(song)).into())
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
                "Music player",
                if self.hears_music() {
                    self.song_title(self.track()).into()
                } else {
                    String::new()
                },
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
            Row::Ayn => (
                self.by_maker("AYN button", "Helper for both screens"),
                if self.strip.allowed { "On" } else { "Turn on" }.into(),
            ),
            Row::OpenApp => ("Open", String::new()),
            Row::AppInfo => ("App info", "Storage and permissions".into()),
            Row::Uninstall => ("Uninstall", "Android asks first".into()),
            Row::Achievements => ("Open the website", "In your browser".into()),
            Row::Fact(label, value) => return ((*label).to_owned(), value.clone()),
            Row::Beside(index) => {
                let name = self.apps.get(*index).map_or_else(String::new, |app| app.label.clone());
                return (name, self.kinds.get(*index).map_or("", |kind| kind.label()).into());
            }
            Row::StoreChoice(index) => {
                let name = self.apps.get(*index).map_or_else(String::new, |app| app.label.clone());
                let kind = self.kinds.get(*index).map_or("", |kind| kind.label());
                let value = if self.store_app() == Some(*index) { "Chosen" } else { kind };
                return (name, value.into());
            }
            Row::FitOpen | Row::FitSite | Row::FitRemove => return self.fit_text(row),
            Row::DspUse | Row::DspOpen | Row::DspSite => return self.dsp_text(row),
            Row::WidgetAdd(_) | Row::WidgetRemove(_) => return self.widget_text(row),
            Row::Player(system) => {
                let player = self.player(system);
                let value = player.map(|player| self.player_label(system, &player));
                let label =
                    if system == "Switch" { "Switch games open in".into() } else { system.clone() };
                return (label, value.unwrap_or_else(|| "No emulator found".into()));
            }
            Row::Seat => {
                let (system, game) = &self.runs;
                let value = match self.chosen_seat() {
                    Some(seat) => seat.label().to_owned(),
                    None if game.is_some() => {
                        format!("Like all {system} games: {}", self.seat(system, None).label())
                    }
                    None => format!("Automatic: {}", Seat::usual(system).label()),
                };
                return ("Opens on".into(), value);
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
                            systems::usual(system, &self.installed, &self.cores)
                        };
                        usual.map_or_else(String::new, |usual| self.player_label(system, &usual))
                    }
                };
                return (label, value);
            }
        };
        (label.to_owned(), value)
    }
}

/// The words for a size that the right stick goes through.
fn grid(size: usize) -> String {
    if size == 0 { "Automatic".into() } else { format!("{size} by {size}") }
}

#[cfg(test)]
mod folder_tests {
    use crate::app::{App, Button, Effect, Row};
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    #[test]
    fn settings_add_the_first_rom_folder_and_then_more() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.settings_tab = 1;
        let rows = app.group_rows();
        assert!(rows.contains(&Row::AddRomFolder) && !rows.contains(&Row::RomFolder));
        assert_eq!(app.row_text(&Row::AddRomFolder).0, "ROMs folder");
        app.use_row(&Row::AddRomFolder, Button::A, 1.0);
        assert!(app.take_effects().contains(&Effect::PickRomFolder));
        app.folders[0] = vec!["Games".into()];
        let rows = app.group_rows();
        assert!(rows.contains(&Row::RomFolder) && rows.contains(&Row::AddRomFolder));
        app.use_row(&Row::AddRomFolder, Button::A, 2.0);
        assert!(app.take_effects().contains(&Effect::AddRomFolder));
    }
}

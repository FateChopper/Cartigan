//! State shared by both screens, and everything the player can do to it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use cartigan_core::game::Game;
use cartigan_core::{systems, titles};

use crate::art::{ArtStore, Image, Source};
use crate::audio::Sound;
use crate::layout::{self, Action};
use crate::media::{FINISHES, Form, media, needs_both_screens};
use crate::paint::ART_CELL;
use crate::prefs::{Arrangement, Prefs, Ritual, Session, VOLUMES};
use crate::text::Fonts;
use crate::theme::{Theme, ThemeName, theme};
use crate::tween::Tween;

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
    SavePrefs,
    PickRomFolder,
    PickEsDeFolder,
    Rescan,
    ChooseHomeApp,
    Volume(i32),
    /// Count the pages of a manual, then call [`App::manual_opened`].
    OpenManual(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEntry {
    pub package: String,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Collection,
    Apps,
    Search,
    Settings,
}

impl Tab {
    pub const ALL: [Self; 4] = [Self::Collection, Self::Apps, Self::Search, Self::Settings];

    pub fn label(self) -> &'static str {
        match self {
            Self::Collection => "Collection",
            Self::Apps => "Apps",
            Self::Search => "Search",
            Self::Settings => "Settings",
        }
    }
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    /// The games played last, then the favorites. The first page after pressing Home.
    Current,
    All,
    Favorites,
    System(String),
    Search,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    Theme,
    Arrangement,
    Columns,
    Ritual,
    Sounds,
    Haptics,
    ReducedMotion,
    Dim,
    Swap,
    RomFolder,
    EsDeFolder,
    Rescan,
    HomeApp,
    Player(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Play,
    Case,
    Flip,
    Finish,
    Favorite,
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayTool {
    Resume,
    Browse,
    VolumeDown,
    VolumeUp,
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
    pub clock: String,
    pub battery: Option<u8>,
    pub charging: bool,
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
/// How long the selected game keeps swaying before the screens go still to save power.
const SWAY: f64 = 6.0;
pub(crate) const RITUAL_FULL: f32 = 3.4;
/// Where the quick ritual joins the full one: the game is out of its case.
pub(crate) const RITUAL_INSERT: f32 = 1.4;
const RITUAL_SOUNDS: [(f32, Sound); 3] =
    [(0.35, Sound::CaseOpen), (2.24, Sound::Insert), (2.5, Sound::PowerOn)];
/// How long A must be held to eject a paused game.
const HOLD: f64 = 0.65;
/// How long the game takes to come out of the console.
pub(crate) const EJECT: f64 = 0.55;
/// Seconds that a card may take to answer before the game goes back in its case.
const PATIENCE: f64 = 10.0;
/// Seconds in which a second press swaps the inserted game for another one.
const SWAP: f64 = 6.0;
/// Recent games that lead the first page.
const LEADING: usize = 12;

pub struct App {
    pub prefs: Prefs,
    pub status: Status,
    pub library: LibraryState,
    pub apps: Vec<AppEntry>,
    /// Installed packages, to offer emulators that exist.
    pub installed: std::collections::HashSet<String>,
    pub art: ArtStore,
    pub fonts: Fonts,
    pub(crate) games: Vec<Game>,
    pub(crate) names: Vec<String>,
    keys: Vec<String>,
    pub(crate) filters: Vec<Filter>,
    pub(crate) filter: usize,
    /// Indexes into `games` that match the filter.
    pub(crate) shown: Vec<usize>,
    pub(crate) selected: usize,
    pub(crate) view: View,
    /// The tab strip has focus instead of the page above it.
    pub(crate) tabs_focused: Option<usize>,
    pub(crate) app_selected: usize,
    pub(crate) row_selected: usize,
    pub(crate) tool_selected: usize,
    pub(crate) play_selected: usize,
    pub(crate) setup_selected: usize,
    pub(crate) query: String,
    pub(crate) key: (usize, usize),
    pub(crate) scroll: Tween,
    pub(crate) page_scroll: Tween,
    pub(crate) filter_scroll: Tween,
    /// 0 to 1 as a newly selected game arrives on the upper screen.
    pub(crate) arrive: Tween,
    pub(crate) lift: Tween,
    pub(crate) yaw: Tween,
    pub(crate) pitch: Tween,
    pub(crate) open: Tween,
    pub(crate) sway_until: f64,
    pub(crate) last_input: f64,
    pub(crate) toast: Option<(String, f64)>,
    sizes: [(f32, f32); 2],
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
    apps_ready: bool,
    /// Changes with every restart of the device, because the clock starts over.
    boot: i64,
    asleep: bool,
    drag: Option<Drag>,
    effects: Vec<Effect>,
    active_until: [f64; 2],
    revision: u64,
}

impl App {
    pub fn new(prefs: Prefs, fonts: Fonts) -> Self {
        Self {
            prefs,
            status: Status::default(),
            library: LibraryState::Missing,
            apps: Vec::new(),
            installed: Default::default(),
            art: ArtStore::default(),
            fonts,
            games: Vec::new(),
            names: Vec::new(),
            keys: Vec::new(),
            filters: vec![Filter::All],
            filter: 0,
            shown: Vec::new(),
            selected: 0,
            view: View::Tab(Tab::Collection),
            tabs_focused: None,
            app_selected: 0,
            row_selected: 0,
            tool_selected: 0,
            play_selected: 0,
            setup_selected: 0,
            query: String::new(),
            key: (1, 0),
            scroll: Tween::still(0.0),
            page_scroll: Tween::still(0.0),
            filter_scroll: Tween::still(0.0),
            arrive: Tween::still(1.0),
            lift: Tween::still(1.0),
            yaw: Tween::still(0.0),
            pitch: Tween::still(0.0),
            open: Tween::still(0.0),
            sway_until: 0.0,
            last_input: 0.0,
            toast: None,
            sizes: [(1920.0, 1080.0), (1240.0, 1080.0)],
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
        if now < self.active_until[screen as usize] {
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
        if let Some((_, until)) = &self.toast {
            at(*until);
        }
        if self.view == View::Playing {
            let played = self.session_seconds(now);
            if self.dim(now) < 1.0 {
                at(self.last_input + DIM_AFTER);
                at(now + 1.0 - played.fract());
            } else {
                at(now + 60.0 - played % 60.0);
            }
        }
        wake
    }

    fn animate(&mut self, now: f64, seconds: f64) {
        self.revision += 1;
        for until in &mut self.active_until {
            *until = until.max(now + seconds);
        }
    }
    fn animate_upper(&mut self, now: f64, seconds: f64) {
        self.revision += 1;
        self.active_until[0] = self.active_until[0].max(now + seconds);
    }
    fn seconds(&self, seconds: f64) -> f64 {
        if self.prefs.reduced_motion { 0.0 } else { seconds }
    }
    fn sound(&mut self, sound: Sound) {
        if self.prefs.volume > 0 {
            let loudness = f32::from(self.prefs.volume) / f32::from(VOLUMES);
            self.effects.push(Effect::Sound(sound, loudness * loudness));
        }
    }
    fn haptic(&mut self, strength: f32) {
        if self.prefs.haptics {
            self.effects.push(Effect::Haptic(strength));
        }
    }
    fn save(&mut self) {
        self.effects.push(Effect::SavePrefs);
    }
    pub fn say(&mut self, text: impl Into<String>, now: f64) {
        self.toast = Some((text.into(), now + 4.0));
        self.revision += 1;
    }

    pub fn resize(&mut self, screen: Screen, width: f32, height: f32) {
        if self.sizes[screen as usize] != (width, height) && width > 0.0 && height > 0.0 {
            self.sizes[screen as usize] = (width, height);
            self.follow_selection(0.0, true);
            self.revision += 1;
        }
    }

    // Library -----------------------------------------------------------------------------------

    pub fn set_games(&mut self, mut games: Vec<Game>, now: f64) {
        let first = self.games.is_empty();
        let current = self.game().map(|game| game.id.clone());
        games.sort_by_cached_key(|game| {
            (titles::key(&display_name(game)), game.system.clone(), game.id.clone())
        });
        self.names = games.iter().map(display_name).collect();
        self.keys = self.names.iter().map(|name| titles::key(name)).collect();
        self.games = games;
        self.library = LibraryState::Ready;
        self.art.clear();
        self.rebuild_filters();
        if first {
            self.filter = 0;
        }
        self.apply_filter(current.as_deref(), now);
        if self.pending.as_ref().is_some_and(|p| !self.games.iter().any(|g| g.id == p.id)) {
            self.pending = None;
            self.view = View::Tab(Tab::Collection);
        }
        // Android can close Cartigan while a game runs. The game is still in the console then.
        if self.session_game().is_none() {
            self.prefs.session = None;
            if matches!(self.view, View::Playing | View::Paused) {
                self.eject = None;
                self.view = View::Tab(Tab::Collection);
            }
        } else if self.view == View::Tab(Tab::Collection) && current.is_none() {
            self.pause(now);
        }
    }

    pub fn set_apps(&mut self, apps: Vec<AppEntry>) {
        self.installed.extend(apps.iter().map(|app| app.package.clone()));
        self.installed.retain(|package| apps.iter().any(|app| app.package == *package));
        self.app_selected = self.app_selected.min(apps.len().saturating_sub(1));
        self.apps = apps;
        self.apps_ready = true;
        self.revision += 1;
    }

    fn rebuild_filters(&mut self) {
        let current = self.filters.get(self.filter).cloned();
        let present: BTreeSet<&str> = self.games.iter().map(|game| game.system.as_str()).collect();
        let known = |id: &String| self.games.iter().any(|game| game.id == *id);
        let mut filters = Vec::new();
        let favorites = self.prefs.favorites.iter().any(known);
        if favorites || self.prefs.recent.iter().any(known) {
            filters.push(Filter::Current);
        }
        filters.push(Filter::All);
        if favorites {
            filters.push(Filter::Favorites);
        }
        // Built-in order first, then systems the player imported.
        let built_in: Vec<&str> = systems::names().filter(|name| present.contains(name)).collect();
        let imported = present.iter().filter(|name| !built_in.contains(name)).copied();
        filters.extend(
            built_in.iter().copied().chain(imported).map(|name| Filter::System(name.to_owned())),
        );
        if !self.query.is_empty() {
            filters.push(Filter::Search);
        }
        self.filter =
            filters.iter().position(|filter| Some(filter) == current.as_ref()).unwrap_or(0);
        self.filters = filters;
    }

    fn apply_filter(&mut self, keep: Option<&str>, now: f64) {
        let query = titles::key(&self.query);
        let all = 0..self.games.len();
        self.shown = match &self.filters[self.filter] {
            Filter::All => all.collect(),
            Filter::Favorites => {
                all.filter(|i| self.prefs.favorites.contains(&self.games[*i].id)).collect()
            }
            Filter::Current => {
                let recent = self.prefs.recent.iter();
                let mut shown: Vec<usize> = recent
                    .filter_map(|id| self.games.iter().position(|game| game.id == *id))
                    .take(LEADING)
                    .collect();
                let favorites: Vec<usize> = all
                    .filter(|i| self.prefs.favorites.contains(&self.games[*i].id))
                    .filter(|i| !shown.contains(i))
                    .collect();
                shown.extend(favorites);
                shown
            }
            Filter::System(name) => all.filter(|i| self.games[*i].system == *name).collect(),
            Filter::Search => all.filter(|i| self.keys[*i].contains(&query)).collect(),
        };
        self.selected = keep
            .and_then(|id| self.shown.iter().position(|index| self.games[*index].id == id))
            .unwrap_or(0);
        self.follow_selection(now, true);
        self.arrive(now);
    }

    pub(crate) fn filter_label(&self, index: usize) -> String {
        match &self.filters[index] {
            Filter::All => "All games".into(),
            Filter::Favorites => "Favorites".into(),
            Filter::Current => "Recent and favorites".into(),
            Filter::System(name) => name.clone(),
            Filter::Search => format!("“{}”", self.query),
        }
    }

    fn set_filter(&mut self, index: usize, now: f64) {
        if index == self.filter || index >= self.filters.len() {
            self.sound(Sound::Edge);
            return;
        }
        let keep = self.game().map(|game| game.id.clone());
        self.filter = index;
        self.apply_filter(keep.as_deref(), now);
        let target = layout::filter_scroll(self);
        let time = self.seconds(0.22);
        self.filter_scroll.go(now, target, time);
        self.animate(now, 0.25);
        self.sound(Sound::Select);
    }

    // Selection ---------------------------------------------------------------------------------

    fn arrive(&mut self, now: f64) {
        self.arrive = Tween::still(0.0);
        let (arrive, lift) = (self.seconds(0.34), self.seconds(0.16));
        self.arrive.go(now, 1.0, arrive);
        self.lift = Tween::still(0.0);
        self.lift.go(now, 1.0, lift);
        for tween in [&mut self.yaw, &mut self.pitch, &mut self.open] {
            *tween = Tween::still(0.0);
        }
        self.animate(now, 0.36);
        if !self.prefs.reduced_motion {
            self.sway_until = now + SWAY;
            self.animate_upper(now, SWAY);
        }
    }

    fn follow_selection(&mut self, now: f64, jump: bool) {
        let grid = layout::grid(self);
        let row = (self.selected / grid.columns) as f32;
        let last = (grid.rows(self.shown.len()) as f32 - grid.visible).max(0.0);
        let scroll = self.scroll.target().clamp((row + 1.0 - grid.visible).max(0.0), row).min(last);
        let time = if jump { 0.0 } else { self.seconds(0.2) };
        self.scroll.go(now, scroll, time);
    }

    fn select(&mut self, index: usize, now: f64) {
        if index >= self.shown.len() || index == self.selected {
            self.sound(Sound::Edge);
            return;
        }
        self.selected = index;
        self.follow_selection(now, false);
        self.arrive(now);
        self.sound(Sound::Move);
    }

    fn toggle_favorite(&mut self, now: f64) {
        let Some(id) = self.game().map(|game| game.id.clone()) else { return };
        let name = self.game_name().to_owned();
        if self.prefs.favorites.remove(&id) {
            self.say(format!("Removed {name} from Favorites"), now);
        } else {
            self.prefs.favorites.insert(id.clone());
            self.say(format!("Added {name} to Favorites"), now);
        }
        self.sound(Sound::Select);
        self.save();
        let (place, filter) = (self.selected, self.filters[self.filter].clone());
        self.rebuild_filters();
        if matches!(filter, Filter::Favorites | Filter::Current) {
            self.apply_filter(Some(&id), now);
            if self.game().is_none_or(|game| game.id != id) {
                // It left this page, so its neighbor takes its place.
                self.selected = place.min(self.shown.len().saturating_sub(1));
                self.follow_selection(now, true);
            }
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

    fn play(&mut self, now: f64) {
        let Some(game) = self.game().cloned() else { return self.sound(Sound::Edge) };
        if let Some(inserted) = self.session_game() {
            if self.games[inserted].id == game.id {
                return self.resume(now);
            }
            // The inserted game may hold unsaved progress, so it only leaves on a second press.
            let sure = self.swap.take().is_some_and(|(id, until)| id == game.id && now < until);
            if !sure {
                self.swap = Some((game.id, now + SWAP));
                let name = self.names[inserted].clone();
                self.say(format!("{name} is still inserted. Play again to swap it."), now);
                return self.sound(Sound::Edge);
            }
        }
        if !self.apps_ready {
            self.say("Still looking for your emulators. Try again in a moment.", now);
            return self.sound(Sound::Edge);
        }
        self.open = Tween::still(0.0);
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
        let player = self.player(&game.system);
        self.pending = Some(Pending {
            launch: self.launch,
            id: game.id,
            player: player.clone(),
            checked: false,
            until: now + PATIENCE,
            due: skipped >= RITUAL_FULL,
        });
        let (launch, uri, system) = (self.launch, game.uri, game.system);
        self.effects.push(Effect::Check { launch, uri, system, player });
        self.animate(now, f64::from(RITUAL_FULL - skipped) + 0.05);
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
        self.view = View::Tab(Tab::Collection);
        self.arrive(now);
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
        self.rebuild_filters();
        let session = Session {
            id: game.id.clone(),
            since: Some(now),
            played: 0.0,
            player: pending.player.clone(),
            boot: self.boot,
        };
        self.replaced = self.prefs.session.replace(session);
        self.resuming = false;
        self.begun = false;
        self.show_playing(now);
        self.effects.push(Effect::Launch {
            launch: pending.launch,
            player: pending.player,
            both_screens: needs_both_screens(&game.system),
            uri: game.uri,
            system: game.system,
            resume: false,
        });
    }

    fn show_playing(&mut self, now: f64) {
        self.save();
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
    fn stop_clock(&mut self, now: f64) {
        let Some(session) = &mut self.prefs.session else { return };
        // The clock restarts with the device, so an older start can lie in the future.
        let seconds = session.since.take().map_or(0.0, |since| (now - since).max(0.0));
        let before = session.played;
        session.played += seconds;
        let whole = session.played as u64 - before as u64;
        *self.prefs.play_seconds.entry(session.id.clone()).or_default() += whole;
        self.save();
    }

    /// Home was pressed. A running game stays in the console. Otherwise this is the way back to
    /// the first page.
    pub fn home(&mut self, now: f64) {
        self.last_input = now;
        self.tabs_focused = None;
        self.withdraw();
        self.hold = None;
        self.eject = None;
        if self.session_game().is_some() && self.view != View::Paused {
            self.pause(now);
            return;
        }
        self.view = View::Tab(Tab::Collection);
        self.filter = 0;
        self.apply_filter(None, now);
        self.filter_scroll = Tween::still(0.0);
    }

    fn pause(&mut self, now: f64) {
        self.stop_clock(now);
        self.view = View::Paused;
        self.play_selected = 0;
        self.hold = None;
        self.eject = None;
        self.arrive(now);
    }

    fn resume(&mut self, now: f64) {
        let Some(game) = self.session_game().map(|index| self.games[index].clone()) else { return };
        let player = self.prefs.session.as_ref().and_then(|session| session.player.clone());
        let player = player.or_else(|| self.player(&game.system));
        // After a restart nothing runs any more, so the game starts from the beginning.
        let running = self.prefs.session.as_ref().is_some_and(|s| s.boot == self.boot);
        if let Some(session) = &mut self.prefs.session {
            session.since = Some(now);
            session.boot = self.boot;
            session.player.clone_from(&player);
        }
        self.launch += 1;
        self.resuming = true;
        self.begun = false;
        self.show_playing(now);
        self.sound(Sound::Select);
        self.effects.push(Effect::Launch {
            launch: self.launch,
            player,
            both_screens: needs_both_screens(&game.system),
            uri: game.uri,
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
            self.begun = true;
            self.replaced = None;
        }
    }

    /// Takes back an attempt that never reached the emulator.
    fn withdraw(&mut self) {
        self.pending = None;
        if self.view != View::Playing || self.begun {
            return;
        }
        self.effects.retain(|effect| !matches!(effect, Effect::Launch { .. }));
        if !self.resuming {
            self.prefs.session = self.replaced.take();
            self.view = View::Tab(Tab::Collection);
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
        self.eject = None;
        self.view = View::Tab(Tab::Collection);
        if let Some(session) = self.prefs.session.take() {
            self.save();
            self.rebuild_filters();
            self.apply_filter(Some(&session.id), now);
        }
        self.arrive(now);
    }

    /// The emulator for a system: the player's choice if it is still installed, or the best match.
    pub fn player(&self, system: &str) -> Option<String> {
        let chosen =
            self.prefs.players.get(system).filter(|package| self.installed.contains(*package));
        let automatic =
            || systems::players(system, &self.installed, false).first().map(|p| (*p).to_owned());
        chosen.cloned().or_else(automatic)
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
        self.revision += 1;
        if self.view != View::Playing {
            return;
        }
        if asleep {
            self.stop_clock(now);
        } else if let Some(session) = &mut self.prefs.session {
            session.since = Some(now);
            self.save();
        }
    }

    /// Android rebuilt the window. A game that ran until then stays in the console.
    pub fn rebuilt(&mut self, now: f64) {
        self.withdraw();
        if self.view == View::Playing {
            self.pause(now);
        }
    }

    /// The game closed by itself.
    pub fn returned(&mut self, now: f64) {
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
        if now - self.last_input >= DIM_AFTER { 1.0 } else { 0.0 }
    }

    /// Advances whatever runs by itself. Call before drawing.
    pub fn tick(&mut self, now: f64) {
        if self.toast.as_ref().is_some_and(|(_, until)| now >= *until) {
            self.toast = None;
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
                let disc = self.game().is_some_and(|g| media(&g.system).form == Form::Disc);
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
        let mut tools = vec![Tool::Play, Tool::Case, Tool::Flip, Tool::Finish, Tool::Favorite];
        if self.game().is_some_and(|game| game.manual.is_some()) {
            tools.push(Tool::Manual);
        }
        tools
    }

    pub(crate) fn tool_label(&self, tool: Tool) -> String {
        match tool {
            Tool::Play => "Play".into(),
            Tool::Case if self.open.target() > 0.5 => "Close case".into(),
            Tool::Case => "Open case".into(),
            Tool::Flip => "Turn over".into(),
            Tool::Finish => format!("Color: {}", FINISHES[self.finish()].0),
            Tool::Favorite if self.game().is_some_and(|game| self.is_favorite(&game.id)) => {
                "Remove favorite".into()
            }
            Tool::Favorite => "Add to favorites".into(),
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
            Tool::Case => {
                let open = self.open.target() < 0.5;
                // The case opens facing the player.
                let front =
                    (self.yaw.target() / std::f32::consts::TAU).round() * std::f32::consts::TAU;
                let time = self.seconds(0.55);
                self.yaw.go(now, front, time);
                self.pitch.go(now, 0.0, time);
                self.open.go(now, if open { 1.0 } else { 0.0 }, time);
                self.animate(now, 0.6);
                self.sound(if open { Sound::CaseOpen } else { Sound::CaseClose });
            }
            Tool::Flip => {
                if self.open.target() > 0.5 {
                    self.use_tool(Tool::Case, now);
                }
                self.turn(std::f32::consts::PI, 0.0, 0.5, now);
                self.sound(Sound::Move);
            }
            Tool::Finish => self.change_finish(1, now),
            Tool::Favorite => self.toggle_favorite(now),
            Tool::Manual => {
                if let Some(uri) = self.game().and_then(|game| game.manual.clone()) {
                    self.effects.push(Effect::OpenManual(uri));
                    self.sound(Sound::Select);
                }
            }
        }
    }

    /// The platform counted a manual's pages, or couldn't open it.
    pub fn manual_opened(&mut self, count: usize, now: f64) {
        if self.view != View::Inspect {
            return;
        }
        if count == 0 {
            self.say("This manual can't be opened. Check the PDF in your ES-DE folder.", now);
            return;
        }
        self.view = View::Manual { page: 0, count };
        self.page_scroll = Tween::still(0.0);
        self.animate(now, 0.05);
    }

    fn turn_page(&mut self, forward: bool, now: f64) {
        let View::Manual { page, count } = &mut self.view else { return };
        let next = if forward { *page + 1 } else { page.wrapping_sub(1) };
        if next < *count {
            *page = next;
            self.page_scroll = Tween::still(0.0);
            self.sound(Sound::Move);
        } else {
            self.sound(Sound::Edge);
        }
        self.animate(now, 0.05);
    }

    // Settings ----------------------------------------------------------------------------------

    pub(crate) fn rows(&self) -> Vec<Row> {
        let mut rows = vec![
            Row::Theme,
            Row::Arrangement,
            Row::Columns,
            Row::Ritual,
            Row::Sounds,
            Row::Haptics,
            Row::ReducedMotion,
            Row::Dim,
            Row::Swap,
            Row::RomFolder,
            Row::EsDeFolder,
            Row::Rescan,
            Row::HomeApp,
        ];
        rows.extend(self.filters.iter().filter_map(|filter| match filter {
            Filter::System(name) => Some(Row::Player(name.clone())),
            _ => None,
        }));
        rows
    }

    pub(crate) fn row_text(&self, row: &Row) -> (String, String) {
        let on = |value: bool| if value { "On" } else { "Off" }.to_owned();
        let (label, value): (&str, String) = match row {
            Row::Theme => (
                "Theme",
                match self.prefs.theme {
                    ThemeName::Case => "Display case".into(),
                    ThemeName::Shell => "Shell".into(),
                    ThemeName::Midnight => "Midnight".into(),
                },
            ),
            Row::Arrangement => (
                "Collection view",
                match self.prefs.arrangement {
                    Arrangement::Tray => "Cartridges and discs".into(),
                    Arrangement::Spines => "Spines on a shelf".into(),
                },
            ),
            Row::Columns => ("Games per row", self.prefs.columns.to_string()),
            Row::Ritual => (
                "When you press Play",
                match self.prefs.ritual {
                    Ritual::Full => "Open case and insert".into(),
                    Ritual::Quick => "Insert only".into(),
                    Ritual::Off => "Start right away".into(),
                },
            ),
            Row::Sounds => (
                "Cartridge and disc sounds",
                match self.prefs.volume {
                    0 => "Off".into(),
                    1 => "Quiet".into(),
                    2 => "Medium".into(),
                    _ => "Loud".into(),
                },
            ),
            Row::Haptics => ("Vibration", on(self.prefs.haptics)),
            Row::ReducedMotion => ("Reduce motion", on(self.prefs.reduced_motion)),
            Row::Dim => ("Dim lower screen while playing", on(self.prefs.dim_while_playing)),
            Row::Swap => ("Swap screens", on(self.prefs.swap_screens)),
            Row::RomFolder => ("ROMs folder", "Choose".into()),
            Row::EsDeFolder => ("ES-DE folder", "Choose".into()),
            Row::Rescan => (
                "Look for new games",
                if self.library == LibraryState::Scanning { "Scanning" } else { "Scan" }.into(),
            ),
            Row::HomeApp => ("Android Home app", "Choose".into()),
            Row::Player(system) => {
                let value = match (self.prefs.players.get(system), self.player(system)) {
                    (_, None) => "No emulator found".into(),
                    (Some(chosen), Some(player)) if *chosen == player => self.app_label(&player),
                    (_, Some(player)) => format!("Automatic ({})", self.app_label(&player)),
                };
                return (format!("{system} emulator"), value);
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
        let prefs = &mut self.prefs;
        match row {
            Row::Theme => {
                const ORDER: [ThemeName; 3] =
                    [ThemeName::Case, ThemeName::Shell, ThemeName::Midnight];
                let at = ORDER.iter().position(|t| *t == prefs.theme).unwrap_or(0);
                prefs.theme = ORDER[(at + if forward { 1 } else { 2 }) % 3];
            }
            Row::Arrangement => {
                prefs.arrangement = match prefs.arrangement {
                    Arrangement::Tray => Arrangement::Spines,
                    Arrangement::Spines => Arrangement::Tray,
                }
            }
            Row::Columns => {
                prefs.columns = 3 + (prefs.columns - 3 + if forward { 1 } else { 3 }) % 4;
            }
            Row::Ritual => {
                const ORDER: [Ritual; 3] = [Ritual::Full, Ritual::Quick, Ritual::Off];
                let at = ORDER.iter().position(|r| *r == prefs.ritual).unwrap_or(0);
                prefs.ritual = ORDER[(at + if forward { 1 } else { 2 }) % 3];
            }
            Row::Sounds => {
                let step = if forward { 1 } else { VOLUMES };
                prefs.volume = (prefs.volume + step) % (VOLUMES + 1);
            }
            Row::Haptics => prefs.haptics = !prefs.haptics,
            Row::ReducedMotion => prefs.reduced_motion = !prefs.reduced_motion,
            Row::Dim => prefs.dim_while_playing = !prefs.dim_while_playing,
            Row::Swap => prefs.swap_screens = !prefs.swap_screens,
            Row::RomFolder => return self.effects.push(Effect::PickRomFolder),
            Row::EsDeFolder => return self.effects.push(Effect::PickEsDeFolder),
            Row::Rescan => return self.effects.push(Effect::Rescan),
            Row::HomeApp => return self.effects.push(Effect::ChooseHomeApp),
            Row::Player(system) => {
                // Automatic, then every installed emulator that can open this system.
                let options = systems::players(system, &self.installed, true);
                let at =
                    prefs.players.get(system).and_then(|p| options.iter().position(|o| o == p));
                let count = options.len() + 1;
                let next = (at.map_or(0, |i| i + 1) + if forward { 1 } else { count - 1 }) % count;
                match next.checked_sub(1) {
                    Some(index) => prefs.players.insert(system.clone(), options[index].to_owned()),
                    None => prefs.players.remove(system),
                };
            }
        }
        self.follow_selection(now, true);
        self.save();
        self.sound(Sound::Select);
        self.animate(now, 0.05);
    }

    // Input -------------------------------------------------------------------------------------

    fn open_tab(&mut self, tab: Tab, now: f64) {
        self.view = View::Tab(tab);
        self.tabs_focused = None;
        self.page_scroll = Tween::still(0.0);
        self.row_selected = 0;
        self.follow_page(now);
        self.sound(Sound::Select);
        self.animate(now, 0.05);
    }

    /// Keeps the selected app or setting on screen.
    fn follow_page(&mut self, now: f64) {
        let page = match self.view {
            View::Tab(Tab::Apps) => layout::apps(self),
            View::Tab(Tab::Settings) => layout::settings(self),
            _ => return,
        };
        let row = match self.view {
            View::Tab(Tab::Apps) => self.app_selected / page.columns,
            _ => self.row_selected,
        } as f32;
        let scroll = self.page_scroll.target().clamp((row + 1.0 - page.visible).max(0.0), row);
        let time = self.seconds(0.18);
        self.page_scroll.go(now, scroll, time);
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

    pub fn button(&mut self, button: Button, now: f64) {
        self.revision += 1;
        if self.eject.is_some() {
            return;
        }
        let was_dim = self.dim(now) >= 1.0;
        self.last_input = now;
        if was_dim {
            // The first press only wakes the panel.
            self.animate(now, 0.05);
            return;
        }
        use Button::{A, B, Down, L1, L2, Left, R1, R2, Right, Select, Start, Up, X, Y};
        if let Some(tab) = self.tabs_focused {
            match button {
                Left if tab > 0 => self.tabs_focused = Some(tab - 1),
                Right if tab + 1 < Tab::ALL.len() => self.tabs_focused = Some(tab + 1),
                A => return self.open_tab(Tab::ALL[tab], now),
                Up | B => self.tabs_focused = None,
                _ => return self.sound(Sound::Edge),
            }
            return self.sound(Sound::Move);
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
                    A if tools[self.play_selected] == PlayTool::Resume => {
                        self.hold = Some(now);
                        self.animate(now, HOLD + 0.05);
                    }
                    A => self.use_play_tool(tools[self.play_selected], now),
                    B if self.view == View::Paused => self.use_play_tool(PlayTool::Browse, now),
                    _ => {}
                }
            }
            View::Manual { .. } => match button {
                Left | L1 => self.turn_page(false, now),
                Right | R1 | A => self.turn_page(true, now),
                Up | Down => {
                    let to = self.page_scroll.target() + if button == Down { 0.34 } else { -0.34 };
                    let time = self.seconds(0.2);
                    self.page_scroll.go(now, to.clamp(0.0, 1.0), time);
                    self.animate_upper(now, 0.22);
                }
                B => {
                    self.view = View::Inspect;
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
                    self.view = View::Tab(Tab::Collection);
                    self.sound(Sound::Back);
                    self.arrive(now);
                }
                X => self.toggle_favorite(now),
                Y => self.use_tool(Tool::Case, now),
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
                (Start, _) => self.open_tab(
                    if tab == Tab::Settings { Tab::Collection } else { Tab::Settings },
                    now,
                ),
                (Select, _) => {
                    self.open_tab(if tab == Tab::Apps { Tab::Collection } else { Tab::Apps }, now)
                }
                (_, Tab::Collection) if self.games.is_empty() => match button {
                    Up | Down if self.setup_selected == usize::from(button == Up) => {
                        self.setup_selected = 1 - self.setup_selected;
                        self.sound(Sound::Move);
                    }
                    A => self.act(Action::Setup(self.setup_selected), now),
                    Down => self.focus_tabs(tab),
                    _ => self.sound(Sound::Edge),
                },
                (_, Tab::Collection) => self.collection_button(button, now),
                (_, Tab::Apps) => match button {
                    A => self.act(Action::App(self.app_selected), now),
                    B => self.open_tab(Tab::Collection, now),
                    _ => {
                        let columns = layout::apps(self).columns;
                        match Self::step(self.app_selected, self.apps.len(), columns, button) {
                            Some(next) => {
                                self.app_selected = next;
                                self.follow_page(now);
                                self.sound(Sound::Move);
                            }
                            None if button == Down => self.focus_tabs(tab),
                            None => self.sound(Sound::Edge),
                        }
                    }
                },
                (_, Tab::Settings) => {
                    let rows = self.rows();
                    match button {
                        A | Right | Left => {
                            let row = rows[self.row_selected.min(rows.len() - 1)].clone();
                            self.change_row(&row, button != Left, now);
                        }
                        B => self.open_tab(Tab::Collection, now),
                        _ => match Self::step(self.row_selected, rows.len(), 1, button) {
                            Some(next) => {
                                self.row_selected = next;
                                self.follow_page(now);
                                self.sound(Sound::Move);
                            }
                            None if button == Down => self.focus_tabs(tab),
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
    }

    /// A button came up again. Only a paused game cares, where a short press of A resumes.
    pub fn button_up(&mut self, button: Button, now: f64) {
        if button == Button::A && self.hold.take().is_some() && self.view == View::Paused {
            self.resume(now);
        }
    }

    pub(crate) fn play_tools(&self) -> &'static [PlayTool] {
        if self.view == View::Paused {
            &[PlayTool::Resume, PlayTool::Browse, PlayTool::Eject]
        } else {
            &[PlayTool::VolumeDown, PlayTool::VolumeUp, PlayTool::Dim, PlayTool::Eject]
        }
    }

    fn focus_tabs(&mut self, tab: Tab) {
        self.tabs_focused = Tab::ALL.iter().position(|t| *t == tab);
        self.sound(Sound::Move);
    }

    fn collection_button(&mut self, button: Button, now: f64) {
        match button {
            Button::A => self.play(now),
            Button::B if self.filter != 0 => self.set_filter(0, now),
            Button::X => self.toggle_favorite(now),
            Button::Y if self.game().is_some() => {
                self.view = View::Inspect;
                self.tool_selected = 0;
                self.sound(Sound::Select);
                let time = self.seconds(0.35);
                self.arrive = Tween::still(0.0);
                self.arrive.go(now, 1.0, time);
                self.animate(now, 0.4);
            }
            Button::L1 | Button::R1 => {
                let count = self.filters.len();
                let step = if button == Button::R1 { 1 } else { count - 1 };
                self.set_filter((self.filter + step) % count, now);
            }
            Button::L2 | Button::R2 => self.jump(button == Button::R2, now),
            _ => {
                let columns = layout::grid(self).columns;
                match Self::step(self.selected, self.shown.len(), columns, button) {
                    Some(next) => self.select(next, now),
                    None if button == Button::Down => self.focus_tabs(Tab::Collection),
                    None => self.sound(Sound::Edge),
                }
            }
        }
    }

    fn search_button(&mut self, button: Button, now: f64) {
        let (row, column) = self.key;
        let keys = layout::KEYS;
        let width = |row: usize| keys[row].chars().count();
        // Moving between rows keeps the finger's place, not the column number.
        let across = |to: usize| (column * width(to) + width(to) / 2) / width(row);
        match button {
            Button::A => {
                let key = keys[row].chars().nth(column).unwrap_or(' ');
                return self.act(Action::Key(key), now);
            }
            Button::X => return self.act(Action::Key(layout::ERASE), now),
            Button::Y => return self.act(Action::Key(' '), now),
            Button::B => return self.open_tab(Tab::Collection, now),
            Button::R1 | Button::R2 => return self.act(Action::Key(layout::DONE), now),
            Button::Left if column > 0 => self.key.1 -= 1,
            Button::Right if column + 1 < width(row) => self.key.1 += 1,
            Button::Up if row > 0 => self.key = (row - 1, across(row - 1).min(width(row - 1) - 1)),
            Button::Down if row + 1 < keys.len() => {
                self.key = (row + 1, across(row + 1).min(width(row + 1) - 1));
            }
            Button::Down => return self.focus_tabs(Tab::Search),
            _ => return self.sound(Sound::Edge),
        }
        self.sound(Sound::Move);
    }

    /// Types a character from a hardware keyboard into the search field.
    pub fn type_char(&mut self, c: char, now: f64) {
        if self.view == View::Tab(Tab::Search) {
            self.act(Action::Key(c), now);
        }
    }

    fn search(&mut self, now: f64) {
        self.rebuild_filters();
        let index = self.filters.iter().position(|f| *f == Filter::Search).unwrap_or(0);
        self.filter = index;
        self.apply_filter(None, now);
        self.filter_scroll = Tween::still(layout::filter_scroll(self));
    }

    fn use_play_tool(&mut self, tool: PlayTool, now: f64) {
        match tool {
            PlayTool::VolumeDown => self.effects.push(Effect::Volume(-1)),
            PlayTool::VolumeUp => self.effects.push(Effect::Volume(1)),
            PlayTool::Dim => {
                self.last_input = now - DIM_AFTER;
                self.animate(now, 0.02);
            }
            PlayTool::Resume => self.resume(now),
            PlayTool::Browse => {
                self.view = View::Tab(Tab::Collection);
                self.filter = 0;
                self.apply_filter(None, now);
                self.sound(Sound::Back);
            }
            PlayTool::Eject => {
                if self.view == View::Playing {
                    self.effects.push(Effect::ComeForward);
                    self.stop_clock(now);
                    self.view = View::Paused;
                    self.arrive(now);
                }
                self.start_eject(now);
            }
        }
    }

    pub(crate) fn act(&mut self, action: Action, now: f64) {
        match action {
            Action::Game(index) if index == self.selected => self.play(now),
            Action::Game(index) => self.select(index, now),
            Action::Filter(index) => self.set_filter(index, now),
            Action::Tab(tab) => self.open_tab(tab, now),
            Action::App(index) => {
                if let Some(app) = self.apps.get(index) {
                    self.app_selected = index;
                    self.effects.push(Effect::OpenApp(app.package.clone()));
                    self.sound(Sound::Select);
                }
            }
            Action::Row(index) => {
                self.row_selected = index;
                if let Some(row) = self.rows().get(index).cloned() {
                    self.change_row(&row, true, now);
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
            Action::Key(layout::ERASE) => {
                let sound = if self.query.pop().is_some() { Sound::Move } else { Sound::Edge };
                self.sound(sound);
                self.search(now);
            }
            Action::Key(layout::DONE) => self.open_tab(Tab::Collection, now),
            Action::Key(c) => {
                if self.query.chars().count() < 24
                    && !c.is_control()
                    && !(c == ' ' && self.query.is_empty())
                {
                    self.query.push(c);
                    self.sound(Sound::Move);
                    self.search(now);
                }
            }
            Action::Page(forward) => self.turn_page(forward, now),
            Action::Back => self.button(Button::B, now),
            Action::Skip => self.finish_ritual(now),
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
        match touch {
            Touch::Down => {
                let was_dim = self.dim(now) >= 1.0;
                self.last_input = now;
                if was_dim {
                    self.animate(now, 0.05);
                    return;
                }
                self.tabs_focused = None;
                let action = layout::hit(self, screen, x, y, now);
                // A finger on a moving list stops it.
                for tween in [&mut self.scroll, &mut self.page_scroll, &mut self.filter_scroll] {
                    *tween = Tween::still(tween.at(now));
                }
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
                if (x - drag.x).hypot(y - drag.y) > 10.0 * unit {
                    drag.moved = true;
                }
                if drag.moved {
                    let (dx, dy) = (x - drag.last.0, y - drag.last.1);
                    self.drag_by(screen, drag.y, dx, dy, now, &mut drag.velocity, now - drag.time);
                    drag.last = (x, y);
                    drag.time = now;
                }
                self.drag = Some(drag);
            }
            Touch::Up => {
                let Some(drag) = self.drag.take() else { return };
                if !drag.moved {
                    if let Some(action) = drag.action {
                        self.act(action, now);
                    }
                } else if now - drag.time < 0.08 {
                    self.fling(drag.velocity, now);
                }
            }
            Touch::Cancel => self.drag = None,
        }
    }

    fn drag_by(
        &mut self,
        screen: Screen,
        from_y: f32,
        dx: f32,
        dy: f32,
        now: f64,
        velocity: &mut f32,
        elapsed: f64,
    ) {
        if self.view == View::Inspect {
            let size = self.size(screen);
            self.turn(dx / size.1 * 4.0, dy / size.1 * 3.0, 0.0, now);
            self.animate(now, 0.02);
            return;
        }
        if screen == Screen::Upper {
            return;
        }
        let page = match self.view {
            View::Tab(Tab::Collection) => {
                if from_y < layout::grid(self).area.y {
                    let limit = layout::filter_scroll_limit(self);
                    let to = (self.filter_scroll.at(now) - dx).clamp(0.0, limit);
                    self.filter_scroll = Tween::still(to);
                    return;
                }
                layout::grid(self)
            }
            View::Tab(Tab::Apps) => layout::apps(self),
            View::Tab(Tab::Settings) => layout::settings(self),
            _ => return,
        };
        let count = self.page_count();
        let limit = (page.rows(count) as f32 - page.visible).max(0.0);
        let rows = -dy / page.cell.1;
        if elapsed > 0.0 {
            *velocity = *velocity * 0.4 + 0.6 * rows / elapsed as f32;
        }
        let scroll = if self.view == View::Tab(Tab::Collection) {
            &mut self.scroll
        } else {
            &mut self.page_scroll
        };
        *scroll = Tween::still((scroll.at(now) + rows).clamp(0.0, limit));
    }

    fn page_count(&self) -> usize {
        match self.view {
            View::Tab(Tab::Collection) => self.shown.len(),
            View::Tab(Tab::Apps) => self.apps.len(),
            View::Tab(Tab::Settings) => self.rows().len(),
            _ => 0,
        }
    }

    fn fling(&mut self, velocity: f32, now: f64) {
        let page = match self.view {
            View::Tab(Tab::Collection) => layout::grid(self),
            View::Tab(Tab::Apps) => layout::apps(self),
            View::Tab(Tab::Settings) => layout::settings(self),
            _ => return,
        };
        if velocity.abs() < 0.5 {
            return;
        }
        let limit = (page.rows(self.page_count()) as f32 - page.visible).max(0.0);
        let scroll = if self.view == View::Tab(Tab::Collection) {
            &mut self.scroll
        } else {
            &mut self.page_scroll
        };
        // An ease-out cubic leaves at three times its average speed, so motion continues smoothly.
        let to = (scroll.at(now) + velocity * 0.8 / 3.0).clamp(0.0, limit);
        scroll.go(now, to, 0.8);
        self.animate(now, 0.82);
    }

    /// Turns the inspected game with an analog stick. `dt` is the time since the last call.
    pub fn stick(&mut self, x: f32, y: f32, dt: f32, now: f64) {
        if self.view == View::Inspect && x.hypot(y) > 0.15 {
            self.turn(x * dt * 3.5, y * dt * 2.5, 0.0, now);
            self.animate_upper(now, 0.05);
        }
    }

    // Pictures ----------------------------------------------------------------------------------

    pub(crate) fn cover(&mut self, index: usize, large: bool) -> Option<Arc<Image>> {
        let game = &self.games[index];
        let key = if large { format!("large:{}", game.id) } else { format!("small:{}", game.id) };
        self.art.get(&key, || {
            let max = if large { (704, 1024) } else { ART_CELL };
            let printed = Source::Label {
                title: self.names[index].clone(),
                system: game.system.clone(),
                on_disc: false,
            };
            match &game.adjacent {
                Some(uri) => (Source::Uri(uri.clone()), Some(printed), max),
                None => (printed, None, max),
            }
        })
    }

    /// The picture on the cartridge or disc: its own scan, else the cover, else a printed title
    /// in the shape of the label.
    pub(crate) fn label_art(&mut self, index: usize, large: bool) -> Option<Arc<Image>> {
        let game = &self.games[index];
        let kind = media(&game.system);
        let key = format!("{}:label:{}", if large { "large" } else { "small" }, game.id);
        self.art.get(&key, || {
            let max = if large { (512, 656) } else { ART_CELL };
            let printed = Source::Label {
                title: self.names[index].clone(),
                system: game.system.clone(),
                on_disc: kind.form == Form::Disc,
            };
            match game.media_image.as_ref().or(game.adjacent.as_ref()) {
                Some(uri) => (Source::Uri(uri.clone()), Some(printed), max),
                None => {
                    let width = (max.0 as f32).min(max.1 as f32 * kind.label_aspect());
                    (printed, None, (width as u32, (width / kind.label_aspect()) as u32))
                }
            }
        })
    }

    pub(crate) fn back_cover(&mut self, index: usize) -> Option<Arc<Image>> {
        let game = &self.games[index];
        self.art.get(&format!("large:back:{}", game.id), || {
            let printed = Source::Back {
                title: self.names[index].clone(),
                text: game.description.clone().unwrap_or_default(),
            };
            match &game.back_cover {
                Some(uri) => (Source::Uri(uri.clone()), Some(printed), (704, 1024)),
                None => (printed, None, (528, 704)),
            }
        })
    }

    /// Total play time by game, for tests and exports.
    pub fn play_seconds(&self) -> &BTreeMap<String, u64> {
        &self.prefs.play_seconds
    }
}

fn display_name(game: &Game) -> String {
    let cleaned = || Some(titles::clean(&game.title)).filter(|name| !name.is_empty());
    game.library_title.clone().or_else(cleaned).unwrap_or_else(|| game.title.clone())
}

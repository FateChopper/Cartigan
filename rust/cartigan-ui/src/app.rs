//! State shared by both screens, and everything the player can do to it.

mod buttons;
pub(crate) mod change;
mod folders;
mod frame;
mod game;
mod library;
mod navigate;
mod panels;
mod playing;
mod rows;
mod touch;
mod types;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use cartigan_core::game::Game;

use crate::about::About;
use crate::alone::Alone;
use crate::art::ArtStore;
use crate::audio::{Manner, Sound};
use crate::avatar::Stance;
use crate::ayn::Strip;
use crate::cabinet::Cabinet;
use crate::companion::Companion;
use crate::dress::Dress;
use crate::entry::Entry;
use crate::finds::{Finds, Scraper};
use crate::geometry::Rect;
use crate::guest::Guests;
use crate::kinds::Kind;
use crate::layout::Action;
use crate::looks::Looks;
use crate::mixer::Mixer;
use crate::notices::Notices;
use crate::outfit::Outfit;
use crate::pace::{Cost, PictureStats};
use crate::paper::Papers;
use crate::passage::{Page as PageKind, Place, Travel};
use crate::power::Power;
use crate::prefs::{Prefs, Session};
use crate::regrid::Regrid;
use crate::rooms::{Draft, Spot};
use crate::sheets::Choice;
use crate::songs::Music;
use crate::spin::Spin;
use crate::stage::Piece;
use crate::stamps::Stamps;
use crate::text::Fonts;
use crate::theme::{Color, FOLDERS};
use crate::tones::Tones;
use crate::tray::Tray;
use crate::trophies::{Account, Secret, Trophies};
use crate::tween::Tween;
use crate::typing::Typing;
use crate::widgets::Widgets;

pub use frame::Eases;
pub(crate) use frame::beat;
pub(crate) use library::display_name;
pub(crate) use playing::{EJECT, RITUAL_FULL, Rewind};
pub use rows::{MAX_ROM_FOLDERS, SETUP_CHOICES};
pub(crate) use rows::{NIGHTS, night_label};
pub use types::*;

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

pub struct App {
    pub prefs: Prefs,
    pub status: Status,
    pub library: LibraryState,
    pub apps: Vec<AppEntry>,
    /// Installed packages, to offer emulators that exist.
    pub installed: std::collections::HashSet<String>,
    /// What each RetroArch says about its cores.
    cores: cartigan_core::systems::Cores,
    /// The cores that were named after a game that was over at once.
    doubted: std::collections::HashSet<String>,
    /// Names of the chosen ROMs folders and ES-DE folder.
    pub folders: [Vec<String>; 2],
    pub art: ArtStore,
    pub fonts: Fonts,
    pub(crate) games: Vec<Game>,
    /// Positions in the title-sorted list, ordered by ID. Rebuilt with the list.
    by_id: Box<[u32]>,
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
    pub(crate) discord: crate::discord::Discord,
    pub(crate) notices: Notices,
    pub(crate) guests: Guests,
    pub(crate) book_page: crate::guestbook::Book,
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
    /// The open page of the avatar maker, and what goes on there.
    pub(crate) maker: usize,
    pub(crate) making: crate::maker::Making,
    /// How much of the avatar's room is there.
    pub(crate) enters: Tween,
    pub(crate) look_changed: f64,
    pub(crate) life: crate::lively::Life,
    /// How far a finger went sideways since it last chose a game.
    swipe: f32,
    /// The time of the last call that had one.
    pub(crate) clock: f64,
    /// The RetroAchievements account. Not part of the choices, so no backup has it.
    pub account: Option<Account>,
    /// The player's own key for SteamGridDB. Not part of the choices either.
    pub grid_key: Option<Secret>,
    /// The book of LaunchBox that the next [`Effect::Fetch`] with [`Reading::Book`] is for. The
    /// platform takes it and gives it the pieces.
    pub book: Option<Box<cartigan_core::book::Book>>,
    /// Their ID and secret for IGDB, kept the same way.
    pub igdb: Option<Account>,
    /// The day of the copy from before the last update, if there is one.
    pub kept: Option<i64>,
    /// That copy is back, and what it replaced is still there.
    pub returned: bool,
    /// What was found online, by game.
    pub finds: Finds,
    /// Where the pictures are, as an address that ends in a slash.
    pub art_root: String,
    pub(crate) papers: Papers,
    pub(crate) dress: Dress,
    pub(crate) looks: Looks,
    pub(crate) stamps: Stamps,
    pub(crate) scraper: Scraper,
    pub(crate) trophies: Trophies,
    pub(crate) cabinet: Cabinet,
    pub(crate) companion: Companion,
    pub(crate) follow: crate::follow::Follow,
    pub(crate) surf: crate::surf::Surf,
    pub(crate) update: crate::update::Update,
    pub(crate) issue: crate::issue::Issue,
    pub(crate) widgets: Widgets,
    pub(crate) about: About,
    pub(crate) gallery: crate::gallery::Gallery,
    /// When [`Status`] last came, on the clock of [`App::tick`].
    pub(crate) status_at: Option<f64>,
    /// What [`App::counts`] counted, and when.
    pub(crate) counted: Cell<Option<([u64; 3], [usize; 3])>>,
    /// Copies that merged folders show once, by index, each to the copy that stands for it.
    pub(crate) merged_away: std::collections::BTreeMap<usize, usize>,
    /// Each picked folder that has games, by link, with its name, in the order they came.
    pub(crate) sources: Vec<(String, String)>,
    /// What [`App::health`] found, and when.
    pub(crate) checked:
        std::cell::RefCell<Option<([u64; 3], std::sync::Arc<cartigan_core::health::Health>)>>,
    /// What the scan of the folders found.
    scanned: Vec<Game>,
    /// Answers to older questions are late.
    round: u32,
    /// The game whose manual was asked for.
    reading: Option<String>,
    /// How far the open manual page reaches past the screen, in pixels.
    pub(crate) page_overflow: f32,
    away: bool,
    /// The player went to a website for a key, and the keyboard waits for it.
    errand: bool,
    /// The animation while Cartigan starts.
    pub(crate) entry: Option<Entry>,
    /// The bar at the bottom has focus instead of the page above it.
    pub(crate) dock: Option<usize>,
    /// Where the frame around the choice comes from, and how far it has got.
    pub(crate) glide_from: usize,
    pub(crate) glide: Tween,
    /// What else had some of the light at that moment, and how much of it.
    pub(crate) glide_rest: (usize, f32),
    /// What stands on the upper screen, what stood there before, and since when.
    pub(crate) piece: Piece,
    pub(crate) before: Option<Piece>,
    pub(crate) changed: f64,
    /// A game that the player took back while it went in.
    pub(crate) rewind: Option<Rewind>,
    /// Folders and games follow each other on a belt. This is how far it has come, in pieces.
    pub(crate) belt: Tween,
    /// How far the folder on the upper screen stands open because its apps show, and the same for
    /// the folder before it.
    pub(crate) lids: [Tween; 2],
    /// Swaps with every game, so the one that leaves keeps its picture.
    pub(crate) other_slot: bool,
    /// Which way the newest piece came from.
    pub(crate) forward: bool,
    /// The scroll position of the folders while one of them is open.
    /// Where the list of the folders is.
    pub(crate) rail: Tween,
    pub(crate) mark: Tween,
    pub(crate) focus: Tween,
    /// How wide the glass with the name of the folder is.
    pub(crate) label: Tween,
    /// How much of what a theme does on the upper screen of the first page shows.
    pub(crate) apart: Tween,
    /// When other games came in.
    pub(crate) swapped: f64,
    /// Whether that was while the ones before were still coming in, as with a held direction.
    pub(crate) rushes: bool,
    /// The last direction, when it came, and whether that was because it is still held.
    turned: (Option<Button>, f64),
    repeats: bool,
    /// Whether the last sound was the end of a list.
    stuck: bool,
    pub(crate) touched: Option<crate::hub::Touched>,
    /// The round button that still bounces.
    pub(crate) bounces: Option<crate::hub::Bounce>,
    /// What a press sounds like right now, if it isn't only a press.
    pub(crate) voice: Option<Sound>,
    /// How the mark on the page over the lower screen moves on.
    pub(crate) choice: Choice,
    /// The sound of a row, until it is known whether a switch flips. `Some(None)` waits for one.
    pub(crate) withheld: Option<Option<Sound>>,
    /// How the last sound was played, and the manner that the platform is ready for.
    pub(crate) manner: Manner,
    pub(crate) ready: Option<(Manner, Outfit)>,
    /// The press that ejects a game is felt right now.
    pub(crate) felt_hold: bool,
    /// The list that the last finger moved.
    list: Option<List>,
    pub(crate) settings_tab: usize,
    pub(crate) app_selected: usize,
    pub(crate) water: crate::water::Water,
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
    pub(crate) spin: Spin,
    /// The same of the piece before it, and when it left.
    stood: Option<(Spin, f64)>,
    /// When the large folder came to rest before it handed over a game. Its front can still swing.
    pub(crate) rested: f64,
    pub(crate) last_input: f64,
    pub(crate) saver: crate::saver::Saver,
    pub(crate) toast: Option<(String, f64)>,
    /// Android's folder picker is open on the other screen.
    pub(crate) picker_open: bool,
    pub(crate) picker_fade: Tween,
    /// The friendly screen after a game didn't start or its emulator closed right away.
    pub problem: Option<crate::error::Problem>,
    /// Whether a panic has already shown the error screen during this run.
    pub(crate) panic_shown: bool,
    /// How far the message has come in, from 0 to 1.
    pub(crate) said: Tween,
    /// When the light last changed, and its color.
    pub(crate) mood: (f64, Color),
    /// What Peanuts Native prepared for a Switch game, by the game's id.
    prepared: BTreeMap<String, String>,
    /// What the open list of emulators is about: a system, or one game of it.
    pub(crate) runs: (String, Option<String>),
    pub(crate) cards: crate::cards::Cards,
    sizes: [(f32, f32); 2],
    /// Display density and foldable layout state for single-window mode.
    pub(crate) window_density: f32,
    pub(crate) hinge: Option<crate::fold::Hinge>,
    pub(crate) fold_layout: Option<crate::fold::FoldLayout>,
    /// Both halves share one screen.
    pub(crate) alone: Option<Alone>,
    /// Because a TV shows them, and the lower screen rests.
    pub(crate) docked: bool,
    /// The game on the lower screen took the place of the window that has the buttons, not of the other one.
    pub(crate) covered: bool,
    /// What each screen showed last, and how it gets from there to the next page.
    pub(crate) places: [Option<Place>; 2],
    pub(crate) passages: [Option<Travel>; 2],
    /// What was pressed last, and what each open page came from.
    pub(crate) source: Rect,
    pub(crate) origins: Vec<(PageKind, Rect)>,
    /// The place of the last card, and what it came from.
    pub(crate) last_card: (Rect, Rect),
    /// Where the mark on the groups of settings is.
    pub(crate) group_mark: Tween,
    pub(crate) shelf_mark: Tween,
    /// How thick the air is behind the name on a single screen.
    pub(crate) haze: Tween,
    /// When a folder was opened last.
    opened: f64,
    pub(crate) plug: Option<crate::charge::Plug>,
    /// The app behind the store button comes in.
    pub(crate) opening: Option<crate::store::Opening>,
    /// When the size of what is on the page changed, and how large it still looked then.
    pub(crate) regrid: Option<Regrid>,
    /// The folder, leaf and number of things whose neighbors were asked for their pictures.
    pub(crate) beside_leaf: (usize, usize, usize),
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
    /// What a frame of each screen costs the processor and the graphics chip, while that is shown.
    pub costs: [[Option<Cost>; 2]; 2],
    /// Per physical display, only while Android measures picture submissions.
    pub(crate) picture_stats: [Option<PictureStats>; 2],
    pub(crate) picture_run: u64,
    /// All frames and missed refreshes of each screen so far.
    pub totals: [(u32, u32); 2],
    /// Those of the last insert, and what the counts were when it began.
    pub(crate) insert_rate: Option<[(u32, u32); 2]>,
    pub(crate) insert_from: Option<[(u32, u32); 2]>,
    /// Whether consoles are drawn with less detail, so that they move smoothly here.
    pub eases: Eases,
    pub(crate) rehearsal: Option<crate::developer::Rehearsal>,
    /// The switch that was used last, and when.
    pub(crate) flip: Option<(Row, f64)>,
    /// What the graphics chip calls itself.
    pub chip: String,
    /// How often each screen can show a new picture in a second.
    pub hertz: [f64; 2],
    pub(crate) tray: Tray,
    /// Every disc of the games that have more than one file.
    discs: Discs,
    /// Entries that went into another one at the last scan, from Peanuts Native and other discs.
    joined: [Vec<(String, String)>; 3],
    /// When A went down on a paused game.
    pub(crate) hold: Option<f64>,
    /// When Select went down on a page. Held, it swaps the screens; a short press acts on release.
    pub(crate) select_hold: Option<f64>,
    /// The controller works the upper screen, and the lower one dims.
    pub(crate) upper_focus: bool,
    /// When a paused game started to come out.
    pub(crate) eject: Option<f64>,
    pub(crate) ritual_sound: usize,
    pub(crate) ritual_quick: bool,
    pending: Option<Pending>,
    /// Number of the latest attempt to start or resume a game. Answers about older ones are late.
    launch: u32,
    /// That attempt resumes the game in the console.
    resuming: bool,
    pub(crate) quick: crate::quick::Quick,
    /// The platform handed that attempt to the emulator.
    pub(crate) begun: bool,
    /// The game that the latest one replaced. It goes back in if the new one doesn't start.
    replaced: Option<Session>,
    /// Games that wait in other emulators while this one is in the slot.
    pub(crate) shelf: crate::suspend::Shelf,
    /// The game that a second press puts in the console, and until when.
    swap: Option<(String, f64)>,
    pub(crate) apps_ready: bool,
    /// Changes with every restart of the device, because the clock starts over.
    boot: i64,
    pub(crate) asleep: bool,
    drag: Option<Drag>,
    pub(crate) effects: Vec<Effect>,
    pub(crate) active_until: [f64; 2],
    /// One App per process; clones share this signal, so a cloned App would trigger spurious redraws.
    revision: Arc<AtomicU64>,
}

impl App {
    pub fn new(prefs: Prefs, fonts: Fonts) -> Self {
        let mut music = Music::default();
        music.on = prefs.music_on;
        let eases = Eases::kept(prefs.simpler);
        let shelf =
            crate::suspend::Shelf::from_saved(prefs.suspended.clone(), prefs.session.is_some());
        Self {
            prefs,
            status: Status::default(),
            library: LibraryState::Missing,
            apps: Vec::new(),
            installed: Default::default(),
            cores: Default::default(),
            doubted: Default::default(),
            folders: Default::default(),
            art: ArtStore::default(),
            fonts,
            games: Vec::new(),
            by_id: Box::default(),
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
            discord: crate::discord::Discord::default(),
            notices: Notices::default(),
            guests: Guests::default(),
            book_page: crate::guestbook::Book::default(),
            strip: Strip::default(),
            draft: String::new(),
            naming: Naming::Shelf,
            spot: Spot::Back,
            music,
            music_shelf: 0,
            cover_page: 0,
            draft_folder: Draft::default(),
            maker: 0,
            making: Default::default(),
            enters: Tween::still(0.0),
            look_changed: f64::NEG_INFINITY,
            life: crate::lively::Life::default(),
            swipe: 0.0,
            clock: 0.0,
            account: None,
            kept: None,
            returned: false,
            grid_key: None,
            book: None,
            igdb: None,
            finds: Finds::new(),
            art_root: String::new(),
            papers: Papers::default(),
            dress: Dress::default(),
            looks: Looks::default(),
            stamps: Stamps::default(),
            scraper: Scraper::default(),
            trophies: Trophies::default(),
            cabinet: Cabinet::default(),
            companion: Companion::default(),
            follow: Default::default(),
            surf: Default::default(),
            update: Default::default(),
            issue: Default::default(),
            widgets: Widgets::default(),
            about: About::default(),
            gallery: crate::gallery::Gallery::default(),
            status_at: None,
            counted: Cell::new(None),
            checked: std::cell::RefCell::default(),
            merged_away: std::collections::BTreeMap::new(),
            sources: Vec::new(),
            scanned: Vec::new(),
            round: 0,
            reading: None,
            page_overflow: 0.0,
            away: false,
            errand: false,
            entry: None,
            dock: None,
            glide_from: 0,
            glide: Tween::still(1.0),
            glide_rest: (0, 0.0),
            piece: Piece::Nothing,
            before: None,
            changed: f64::MIN,
            rewind: None,
            belt: Tween::still(0.0),
            lids: [Tween::still(0.0); 2],
            other_slot: false,
            forward: true,
            rail: Tween::still(0.0),
            mark: Tween::still(0.0),
            focus: Tween::still(0.0),
            label: Tween::still(0.0),
            apart: Tween::still(0.0),
            swapped: f64::MIN,
            rushes: false,
            turned: (None, f64::MIN),
            repeats: false,
            stuck: false,
            touched: None,
            bounces: None,
            voice: None,
            choice: Choice::default(),
            withheld: None,
            manner: Manner::default(),
            ready: None,
            felt_hold: false,
            list: None,
            settings_tab: 0,
            app_selected: 0,
            water: crate::water::Water::default(),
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
            spin: Spin::new(0.0, [0.0; 3]),
            stood: None,
            rested: f64::MIN,
            last_input: 0.0,
            toast: None,
            picker_open: false,
            picker_fade: Tween::still(0.0),
            problem: None,
            panic_shown: false,
            said: Tween::still(0.0),
            mood: (0.0, Color::WHITE),
            prepared: BTreeMap::new(),
            runs: Default::default(),
            cards: Default::default(),
            sizes: [(1920.0, 1080.0), (1240.0, 1080.0)],
            window_density: 1.0,
            hinge: None,
            fold_layout: None,
            alone: None,
            docked: false,
            covered: false,
            places: [None; 2],
            passages: [None; 2],
            source: Rect::default(),
            origins: Vec::new(),
            last_card: Default::default(),
            group_mark: Tween::still(0.0),
            shelf_mark: Tween::still(0.0),
            haze: Tween::still(0.0),
            opened: f64::MIN,
            plug: None,
            opening: None,
            regrid: None,
            beside_leaf: (0, 0, 0),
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
            costs: [[None; 2]; 2],
            picture_stats: [None; 2],
            picture_run: 0,
            totals: [(0, 0); 2],
            insert_rate: None,
            insert_from: None,
            eases,
            saver: Default::default(),
            rehearsal: None,
            flip: None,
            chip: String::new(),
            hertz: [60.0; 2],
            tray: Tray::default(),
            discs: Discs::new(),
            joined: Default::default(),
            hold: None,
            select_hold: None,
            upper_focus: false,
            eject: None,
            ritual_sound: 0,
            ritual_quick: false,
            pending: None,
            launch: 0,
            resuming: false,
            quick: Default::default(),
            begun: false,
            replaced: None,
            shelf,
            swap: None,
            apps_ready: false,
            boot: 0,
            asleep: false,
            drag: None,
            effects: Vec::new(),
            active_until: [0.0; 2],
            revision: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn view(&self) -> View {
        self.view
    }

    /// Pick artwork for the active displays, including the visitor name editor.
    pub fn next_picture(&mut self) -> Option<crate::art::Request> {
        if self.in_guestbook() {
            let banner = self
                .notices
                .active_banner(self.clock)
                .filter(|_| !self.strip_open())
                .map(|(notice, _)| notice.package.as_str());
            self.art.next_for_guest(banner)
        } else {
            self.art.next_request()
        }
    }

    /// There is nothing to play yet, so the home page asks for the folders, unless the player
    /// chose to go on without them.
    pub(crate) fn needs_setup(&self) -> bool {
        self.games.is_empty() && !self.prefs.skipped_setup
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

    pub fn fold_layout(&self) -> Option<crate::fold::FoldLayout> {
        self.fold_layout
    }

    /// Updates single-window display density without triggering a redundant resize.
    pub fn set_density(&mut self, density: f32) {
        let density = crate::fold::sanitize_density(density);
        if (self.window_density - density).abs() <= f32::EPSILON {
            return;
        }
        self.window_density = density;
        if self.alone.is_some() {
            self.refresh_fold();
            self.arrange_halves(self.clock);
            self.touch_state();
        }
    }

    /// Updates the current foldable hinge feature reported by WindowManager.
    pub fn set_hinge(&mut self, hinge: Option<crate::fold::Hinge>) {
        if self.hinge == hinge {
            return;
        }
        self.hinge = hinge;
        if self.alone.is_some() {
            self.refresh_fold();
            self.arrange_halves(self.clock);
            self.touch_state();
        }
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

    /// Whether the game, or a copy merged into it, is a favorite.
    pub fn is_favorite(&self, id: &str) -> bool {
        self.group_ids(id).iter().any(|own| self.prefs.favorites.contains(own))
    }

    /// Takes the work that piled up since the last call.
    pub fn take_effects(&mut self) -> Vec<Effect> {
        // Whatever changed the choices, the sound follows.
        self.sync_tone();
        self.sync_widgets();
        self.sync_surf();
        self.sync_film();
        self.sync_light();
        self.sync_discord();
        self.sync_follow();
        self.sync_game_speed();
        self.sync_underclock();
        self.sync_rest();
        self.sync_hold();
        std::mem::take(&mut self.effects)
    }

    /// Changes whenever something other than time changed what the screens show.
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Relaxed)
    }

    /// The same counter, for a reader that must not wait for the lock of the app.
    pub fn shared_revision(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.revision)
    }

    /// Notes a change, so that every screen draws again. Every change of the revision goes through here.
    pub fn touch_state(&mut self) {
        // Only a signal to draw again: the state itself is read under the lock of the app.
        self.revision.fetch_add(1, Ordering::Relaxed);
    }
}

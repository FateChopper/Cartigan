//! R370's pages with a layout of their own: the avatar studio, the music room, the folder studio
//! with its covers, and folder music. Everything that can be pressed is a [`Spot`], and the buttons
//! move between spots by where they are.

use crate::app::{
    App, Button, Dock, Effect, Menu, Naming, Panel, Screen, View, duration as duration_text,
};
use crate::audio::Sound;
use crate::avatar::{self, BACKDROPS, Look, PORTRAIT, STANCES, Stance, TABS};
use crate::geometry::Rect;
use crate::hub::Own;
use crate::layout;
use crate::mixer::Fader;
use crate::music::{TRACKS, Tune, duration};
use crate::prefs::MUSIC_VOLUMES;
use crate::theme::ThemeName;
use crate::tween::Tween;
use crate::{
    about, cabinet, diary, finds, guide, hub, looks, mixer, notices, stamps, surf, tones, tray,
    widgets,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Back,
    // The page behind Menu.
    Room(Dock),
    Own(Own),
    // The tray.
    Cart(usize),
    Pull,
    Recent,
    // The avatar studio.
    Nickname,
    /// A page of the maker.
    Tab(usize),
    /// A face to choose from.
    Choice(u8),
    /// A color of one of the parts that have some on this page.
    Tint(usize, u8),
    /// One size or place, and whether it goes up.
    Step(usize, bool),
    Surprise,
    Original,
    History,
    // The music room.
    ThemeTrack,
    Volume,
    Sleep,
    Previous,
    Power,
    Next,
    Shuffle,
    /// All, favorites or the playlist.
    Shelf(usize),
    Track(usize),
    Star(usize),
    Queue(usize),
    Earlier(usize),
    Later(usize),
    /// To the page of the profile picture.
    Portrait,
    // The activity log.
    /// A week back, or forward again.
    Week(bool),
    /// A played game, by its rank.
    Log(usize),
    // The stamp book.
    Stamp(usize),
    /// A frame for the profile picture.
    Frame(usize),
    // The tour.
    Page(bool),
    TurnOn,
    // The volumes.
    Fader(usize),
    Mute(usize),
    /// One step louder or quieter, and on while it is held.
    Nudge(usize, bool),
    /// To the equalizer.
    ToTones,
    WidgetAdd,
    WidgetEdit,
    /// To the correction for headphones.
    ToFit,
    /// To JamesDSP.
    ToDsp,
    // The equalizer.
    Band(usize),
    Preset(usize),
    /// On or off.
    Tones,
    /// Everything louder or quieter.
    Boost(bool),
    // The notifications.
    Allow,
    Banners,
    ClearAll,
    Notice(usize),
    Dismiss(usize),
    /// A pose for it, and what is behind.
    Stance(usize),
    Backdrop(usize),
    // Covers and facts from the internet.
    /// Starts or stops the search.
    Scrape,
    /// How much room pictures and videos may take.
    Stills,
    Clips,
    /// A key of the deck for the web.
    Web(crate::surf::WebKey),
    // The page about a game.
    /// A picture or the video, by its place in the strip.
    Still(usize),
    /// The description.
    Text,
    /// Looks for what is missing online.
    More,
    /// The accounts that find more: RetroAchievements, IGDB and SteamGridDB.
    Medals,
    IgdbKey,
    GridKey,
    Offer(usize),
    OwnCover,
    // The trophy cabinet.
    /// A new badge on the shelf.
    Unlock(usize),
    /// A game, by its place in the list.
    Trophies(usize),
    /// A badge of the open game.
    Badge(usize),
    Again,
    /// To the account.
    Keeper,
    Website,
    // The folder studio.
    Swatch(usize),
    Custom,
    Cover,
    Save,
    /// A game for the front, by its place in the folder.
    Pick(usize),
    Automatic,
    Before,
    After,
    // The looks.
    /// One that Cartigan brings, or one of the player's own.
    Dress(usize),
    Kept(usize),
    LookBefore,
    // Folder music.
    MainTrack,
    FolderTrack(usize),
}

/// R370's folder colors. The first one follows the folder's place.
pub const SWATCHES: [(&str, u32); 8] = [
    ("Auto", 0),
    ("Lagoon", 0x13b8a1),
    ("Ocean", 0x339afa),
    ("Iris", 0x907bff),
    ("Rose", 0xed5482),
    ("Mango", 0xffb547),
    ("Lime", 0x8cbd44),
    ("Copper", 0xe48053),
];
/// Covers on a page to choose from.
pub const COVERS: usize = 6;
/// Minutes until the music fades out.
const SLEEPS: [u8; 7] = [0, 5, 15, 30, 45, 60, 90];
/// Seconds that the fade takes.
const FADE: f64 = 15.0;
/// Left, top, width and lower end of the maker, next to the passport.
const MAKER: (f32, f32, f32, f32) = (172.0, 50.0, 226.0, 342.0);

/// The music that plays or would play.
#[derive(Debug, Clone, Default)]
pub struct Music {
    pub on: bool,
    /// The player asked for it, so it may take the speakers from another app.
    pub asked: bool,
    track: usize,
    /// Seconds into the track at `since`.
    at: f64,
    since: f64,
    /// It is heard right now.
    running: bool,
    /// What the platform was told last.
    told: Option<(usize, u32)>,
    /// When it stops by itself.
    pub until: Option<f64>,
    sleep: usize,
    /// A track that is tried out in folder music.
    pub trial: Option<usize>,
}

/// What a folder looked like before the studio opened.
#[derive(Debug, Clone, Default)]
pub struct Draft {
    key: String,
    tint: Option<u32>,
    color: Option<usize>,
    cover: Option<String>,
}

/// Whether a panel is one of the pages here.
pub fn is_room(panel: Panel) -> bool {
    matches!(
        panel,
        Panel::Passport
            | Panel::Music
            | Panel::Studio
            | Panel::Covers
            | Panel::FolderMusic
            | Panel::Activity
            | Panel::Mixer
            | Panel::Equalizer
            | Panel::Hub
            | Panel::Looks
            | Panel::Stamps
            | Panel::Tray
            | Panel::Widgets
            | Panel::Surf
            | Panel::Guide
            | Panel::Notices
            | Panel::Trophies
            | Panel::Finds
            | Panel::Picker
            | Panel::About
    )
}

/// Pixels per unit, and where R370's page starts on a screen of another shape.
pub fn origin(app: &App) -> (f32, f32, f32) {
    let ((w, h), c) = (app.size(Screen::Lower), layout::lower(app));
    (c, (w - 418.0 * c) / 2.0, (h - 364.0 * c) / 2.0)
}

/// The bar that shows how far the track is.
pub fn seek_bar(app: &App) -> Rect {
    let (c, x, y) = origin(app);
    Rect::new(x + 38.3 * c, y + 327.0 * c, 84.5 * c, 7.0 * c)
}

/// Everything on the open page that can be pressed.
pub fn spots(app: &App) -> Vec<(Rect, Spot)> {
    let (c, x, y) = origin(app);
    let at =
        |left: f32, top: f32, w: f32, h: f32| Rect::new(x + left * c, y + top * c, w * c, h * c);
    let mut all = Vec::new();
    match app.panel {
        Panel::Passport => {
            let (left, top, wide, low) = MAKER;
            let step = wide / TABS.len() as f32;
            for index in 0..TABS.len() {
                all.push((at(left + index as f32 * step, top, step, 23.0), Spot::Tab(index)));
            }
            let tab = &TABS[app.maker];
            let (top, mut low) = (top + 30.0, low);
            // From the lower end up: the steps, the colors, and the faces in what is left.
            for (index, _) in tab.steps.iter().enumerate() {
                let share = wide / tab.steps.len() as f32;
                let x = left + index as f32 * share;
                all.push((at(x + 2.0, low - 22.0, 22.0, 22.0), Spot::Step(index, false)));
                all.push((at(x + share - 24.0, low - 22.0, 22.0, 22.0), Spot::Step(index, true)));
            }
            if !tab.steps.is_empty() {
                low -= 31.0;
            }
            for (row, (_, colors)) in tab.tints.iter().enumerate().rev() {
                let (columns, high) = (8, if tab.tints.len() > 1 { 24.0 } else { 26.0 });
                let rows = colors.len().div_ceil(columns);
                let side = high - 5.0f32;
                let share = wide / columns.min(colors.len()) as f32;
                let first = low - rows as f32 * high;
                for index in 0..colors.len() {
                    let x = left + (index % columns) as f32 * share + (share - side) / 2.0;
                    let y = first + (index / columns) as f32 * high + (high - side) / 2.0;
                    all.push((at(x, y, side, side), Spot::Tint(row, index as u8)));
                }
                low = first - 4.0;
            }
            if let Some(part) = tab.part {
                let count = usize::from(avatar::COUNTS[part]);
                let columns = if count > 20 { 6 } else { 4 };
                let rows = count.div_ceil(columns);
                let (w, h) = (wide / columns as f32, ((low - top) / rows as f32).min(88.0));
                for index in 0..count {
                    let (x, y) = ((index % columns) as f32 * w, (index / columns) as f32 * h);
                    let place = at(left + x + 1.8, top + y + 1.8, w - 3.6, h - 3.6);
                    all.push((place, Spot::Choice(index as u8)));
                }
            }
            if app.maker == PORTRAIT {
                let (w, h) = (wide / 4.0, 74.0);
                for index in 0..STANCES.len() {
                    let (x, y) = ((index % 4) as f32 * w, (index / 4) as f32 * h);
                    let place = at(left + x + 2.0, top + y + 2.0, w - 4.0, h - 4.0);
                    all.push((place, Spot::Stance(index)));
                }
                let share = wide / BACKDROPS.len() as f32;
                for index in 0..BACKDROPS.len() {
                    let x = left + index as f32 * share + (share - 23.0) / 2.0;
                    all.push((at(x, top + 3.0 * h + 8.0, 23.0, 23.0), Spot::Backdrop(index)));
                }
            }
            if app.maker == 0 {
                let rows =
                    [Spot::Nickname, Spot::Portrait, Spot::Surprise, Spot::Original, Spot::History];
                for (index, spot) in rows.into_iter().enumerate() {
                    let top = top + 6.0 + index as f32 * 35.7;
                    all.push((at(left + 4.0, top, wide - 8.0, 27.3), spot));
                }
            }
        }
        Panel::Music => {
            all.extend([
                (at(232.2, 15.5, 33.5, 32.5), Spot::ThemeTrack),
                (at(270.7, 15.5, 35.9, 32.5), Spot::Volume),
                (at(311.6, 15.5, 33.5, 32.5), Spot::Sleep),
                (at(350.1, 15.5, 59.6, 32.5), Spot::Back),
                (at(16.9, 202.8, 57.7, 48.5), Spot::Previous),
                (at(86.5, 202.8, 57.7, 48.5), Spot::Power),
                (at(16.9, 256.1, 57.7, 48.5), Spot::Next),
                (at(86.5, 256.1, 57.7, 48.5), Spot::Shuffle),
            ]);
            let width = 240.2 / 3.0;
            for shelf in 0..3 {
                all.push((at(165.3 + shelf as f32 * width, 67.6, width, 38.0), Spot::Shelf(shelf)));
            }
            for (line, track) in app.music_list().into_iter().enumerate() {
                let top = 107.6 + 41.5 * line as f32;
                let mut right = 404.0;
                let mut buttons = vec![Spot::Queue(track)];
                if app.music_shelf == 2 {
                    buttons.extend([Spot::Later(track), Spot::Earlier(track)]);
                } else {
                    buttons.push(Spot::Star(track));
                }
                let own = 166.8;
                all.push((
                    at(own, top, right - 31.0 * buttons.len() as f32 - own, 39.0),
                    Spot::Track(track),
                ));
                for spot in buttons {
                    right -= 31.0;
                    all.push((at(right, top + 4.0, 31.0, 31.0), spot));
                }
            }
            if app.music_list().is_empty() {
                all.push((at(235.0, 216.0, 100.0, 34.0), Spot::Shelf(0)));
            }
        }
        Panel::Studio => {
            all.push((at(334.0, 40.0, 74.0, 30.0), Spot::Back));
            for index in 0..SWATCHES.len() {
                let (column, row) = ((index % 4) as f32, (index / 4) as f32);
                all.push((
                    at(214.0 + 50.4 * column, 93.0 + 51.0 * row, 42.0, 42.0),
                    Spot::Swatch(index),
                ));
            }
            if app.shown.is_empty() {
                all.push((at(10.4, 208.0, 397.0, 47.5), Spot::Custom));
            } else {
                all.push((at(10.4, 208.0, 194.5, 47.5), Spot::Custom));
                all.push((at(213.0, 208.0, 194.5, 47.5), Spot::Cover));
            }
            all.push((at(10.4, 278.0, 397.0, 46.5), Spot::Save));
        }
        Panel::Covers => {
            all.push((at(334.0, 41.0, 74.0, 30.0), Spot::Back));
            for (index, place) in app.cover_range().enumerate() {
                let (column, row) = ((index % 3) as f32, (index / 3) as f32);
                all.push((
                    at(10.8 + 135.0 * column, 84.0 + 104.0 * row, 126.5, 95.0),
                    Spot::Pick(place),
                ));
            }
            for (index, spot) in
                [Spot::Automatic, Spot::Before, Spot::After].into_iter().enumerate()
            {
                if index == 0 || app.shown.len() > COVERS {
                    all.push((at(10.8 + 135.0 * index as f32, 291.0, 126.5, 32.0), spot));
                }
            }
        }
        Panel::Activity => all = diary::spots(app, at),
        Panel::Mixer => all = mixer::spots(at),
        Panel::Equalizer => all = tones::spots(app, at),
        Panel::Hub => all = hub::spots(app, at),
        Panel::Tray => all = tray::spots(app, at),
        Panel::Widgets => all = widgets::spots(app, at),
        Panel::Surf => all = surf::spots(app, at),
        Panel::Guide => all = guide::spots(app, at),
        Panel::Notices => all = notices::spots(app, at),
        Panel::Trophies => all = cabinet::spots(app, at),
        Panel::Finds | Panel::Picker => all = finds::spots(app, at),
        Panel::About => all = about::spots(app, at),
        Panel::Looks => all = looks::spots(app, at),
        Panel::Stamps => all = stamps::spots(at),
        Panel::FolderMusic => {
            all.push((at(327.0, 8.0, 82.0, 37.0), Spot::Back));
            let rows =
                [Spot::MainTrack].into_iter().chain((0..TRACKS.len()).map(Spot::FolderTrack));
            for (index, spot) in rows.enumerate() {
                all.push((at(164.0, 55.0 + 43.0 * index as f32, 243.0, 40.0), spot));
            }
        }
        _ => {}
    }
    all
}

/// The spot under a finger.
pub fn hit(app: &App, x: f32, y: f32) -> Option<Spot> {
    if app.panel == Panel::Passport {
        // Beside the sheet there is nothing but the way out.
        let (c, left, top) = origin(app);
        let sheet = Rect::new(left + 10.5 * c, top + 10.9 * c, 397.1 * c, 342.2 * c);
        if !sheet.contains(x, y) {
            return Some(Spot::Back);
        }
    }
    if app.panel == Panel::About && !app.reaches(x) {
        return None;
    }
    spots(app).into_iter().find(|(rect, _)| rect.contains(x, y)).map(|(_, spot)| spot)
}

/// Where a press leads from a spot: the closest one that way, and best straight ahead.
fn beside(all: &[(Rect, Spot)], from: Spot, button: Button) -> Option<Spot> {
    let own = all.iter().find(|(_, spot)| *spot == from)?.0;
    let (ox, oy) = own.center();
    let mut best: Option<(f32, Spot)> = None;
    for (rect, spot) in all {
        let (x, y) = rect.center();
        let (ahead, aside) = match button {
            Button::Left => (own.x - (rect.x + rect.w), (y - oy).abs() - (rect.h + own.h) / 2.0),
            Button::Right => (rect.x - (own.x + own.w), (y - oy).abs() - (rect.h + own.h) / 2.0),
            Button::Up => (own.y - (rect.y + rect.h), (x - ox).abs() - (rect.w + own.w) / 2.0),
            Button::Down => (rect.y - (own.y + own.h), (x - ox).abs() - (rect.w + own.w) / 2.0),
            _ => return None,
        };
        // Small buttons on a row are for fingers. The row does the same with a button of its own.
        let small = matches!(spot, Spot::Dismiss(_) | Spot::Mute(_) | Spot::Nudge(..));
        if *spot == from || ahead < -1.0 || small {
            continue;
        }
        let near = if matches!(button, Button::Left | Button::Right) { y - oy } else { x - ox };
        let far = ahead + 4.0 * aside.max(0.0) + 0.05 * near.abs();
        if best.is_none_or(|(other, _)| far < other) {
            best = Some((far, *spot));
        }
    }
    best.map(|(_, spot)| spot)
}

impl App {
    /// Opens one of these pages with a spot chosen.
    pub(crate) fn open_room(&mut self, panel: Panel, spot: Spot, now: f64) {
        self.open_panel(panel, now);
        self.dock = None;
        self.spot = spot;
        self.show(now);
    }

    pub(crate) fn room_button(&mut self, button: Button, now: f64) {
        use Button::{A, B, Down, L1, L2, Left, R1, R2, Right, Start, Up, X, Y};
        match (self.panel, button) {
            (Panel::Surf, _) if self.web_button(button, now) => {}
            (_, B) => self.use_spot(Spot::Back, now),
            (_, A) => self.use_spot(self.spot, now),
            (Panel::Passport, L1 | R1) => {
                let step = if button == R1 { 1 } else { TABS.len() - 1 };
                self.use_spot(Spot::Tab((self.maker + step) % TABS.len()), now);
            }
            (Panel::Passport, X) => {
                let spot = self.spot;
                self.use_spot(Spot::Surprise, now);
                self.spot = spot;
            }
            (Panel::Passport, Y) => self.gesture(now),
            (Panel::About, L1 | R1) => self.turn_still(button == R1, now),
            (Panel::About, Down) if self.enter_strip(now) => {}
            (Panel::Looks, X | Y) => self.look_button(button, now),
            (Panel::Tray, X | Y) => self.tray_button(button, now),
            (Panel::Hub, X) => self.use_spot(Spot::Back, now),
            (Panel::Mixer, _) => self.mixer_button(button, now),
            (Panel::Equalizer, _) => self.tone_button(button, now),
            (Panel::Guide, _) => self.guide_button(button, now),
            (Panel::Notices, _) if self.notice_button(button, now) => {}
            (Panel::Trophies, _) if self.cabinet_button(button, now) => {}
            (Panel::Activity, L1 | R1) => self.turn_week(button == L1, now),
            (Panel::Activity, Up | Down) if self.move_log(button, now) => {}
            (Panel::Music, L1 | R1) => {
                let spot = if button == L1 { Spot::Previous } else { Spot::Next };
                self.use_spot(spot, now);
            }
            (Panel::Music, L2 | R2) => {
                let to = self.music_place(now) + if button == R2 { 5.0 } else { -5.0 };
                self.seek(to.max(0.0), now);
                self.sound(Sound::Move);
            }
            (Panel::Music, X | Y) => {
                let track = match self.spot {
                    Spot::Track(track)
                    | Spot::Star(track)
                    | Spot::Queue(track)
                    | Spot::Earlier(track)
                    | Spot::Later(track) => track,
                    _ => self.track(),
                };
                let spot = if button == X { Spot::Star(track) } else { Spot::Queue(track) };
                self.use_spot(spot, now);
            }
            (Panel::Covers, L1 | R1) if self.shown.len() > COVERS => {
                self.use_spot(if button == L1 { Spot::Before } else { Spot::After }, now);
            }
            (Panel::Studio, Start) => self.use_spot(Spot::Save, now),
            (_, Up | Down | Left | Right) => match beside(&spots(self), self.spot, button) {
                Some(spot) => {
                    let from = std::mem::replace(&mut self.spot, spot);
                    if self.panel == Panel::Tray {
                        self.lean(from, now);
                    }
                    self.follow_spot(now);
                    self.sound(Sound::Move);
                }
                None => self.sound(Sound::Edge),
            },
            _ => self.sound(Sound::Edge),
        }
    }

    /// Keeps the chosen spot in sight, and tries out the track under it.
    fn follow_spot(&mut self, now: f64) {
        self.music.trial = match (self.panel, self.spot) {
            (Panel::FolderMusic, Spot::FolderTrack(track)) => Some(track),
            (Panel::FolderMusic, Spot::MainTrack) => Some(self.main_track()),
            _ => None,
        };
        if let Spot::Log(line) = self.spot {
            self.choose_log(line, now);
        }
        if self.panel == Panel::About {
            self.see_spot(now);
        }
        if self.panel == Panel::Trophies {
            self.follow_badge(now);
        }
        if self.panel == Panel::FolderMusic {
            self.show(now);
        }
        self.animate(now, 0.2);
    }

    /// Opens a page of the maker, and moves the upper screen close to the face if it is about it.
    fn open_tab_of_maker(&mut self, index: usize, now: f64) {
        self.maker = index;
        self.sound(Sound::Slide);
        let time = self.seconds(0.45);
        self.closeup.go(now, f32::from(u8::from(TABS[index].close)), time);
        self.animate(now, 0.5);
    }

    fn change_look(&mut self, look: Look, now: f64) {
        if look != self.prefs.look {
            self.prefs.look = look;
            self.look_changed = now;
        }
        self.animate(now, 0.45);
    }

    pub(crate) fn use_spot(&mut self, spot: Spot, now: f64) {
        if !matches!(spot, Spot::Back | Spot::Cart(_)) {
            self.spot = spot;
        }
        match spot {
            Spot::Back => return self.leave_room(now),
            Spot::Web(key) => return self.use_web_key(key, now),
            Spot::Nickname => {
                let name = self.prefs.nickname.clone();
                return self.ask_name(Naming::Nickname, name, now);
            }
            Spot::Tab(index) => self.open_tab_of_maker(index, now),
            // A finger on it already did that.
            Spot::Nudge(index, _) => {
                self.spot = Spot::Fader(index);
                return self.save();
            }
            Spot::Fader(index) | Spot::Mute(index) => {
                self.spot = Spot::Fader(index);
                self.mute(Fader::ALL[index], now);
                return self.save();
            }
            Spot::ToTones => return self.open_tones(now),
            Spot::WidgetAdd | Spot::WidgetEdit => return self.use_widget_key(spot, now),
            Spot::ToFit => return self.open_fit(now),
            Spot::ToDsp => return self.open_dsp(now),
            Spot::Band(_) | Spot::Preset(_) | Spot::Tones | Spot::Boost(_) => {
                return self.use_tone(spot, now);
            }
            Spot::Allow | Spot::Banners | Spot::ClearAll | Spot::Notice(_) | Spot::Dismiss(_) => {
                return self.use_notice(spot, now);
            }
            Spot::Unlock(_)
            | Spot::Trophies(_)
            | Spot::Badge(_)
            | Spot::Again
            | Spot::Keeper
            | Spot::Website => return self.use_cabinet(spot, now),
            Spot::Scrape => return self.toggle_search(now),
            Spot::Stills | Spot::Clips => return self.change_room(spot == Spot::Clips, now),
            Spot::Still(_) | Spot::Text | Spot::More => return self.use_about(spot, now),
            Spot::Medals => {
                self.open_menu(Menu::Trophies, now);
                return self.sound(Sound::Select);
            }
            Spot::IgdbKey => return self.ask_key(Naming::IgdbId, now),
            Spot::GridKey => return self.ask_key(Naming::GridKey, now),
            Spot::Offer(place) => return self.use_offer(place, now),
            Spot::OwnCover => return self.use_own_cover(now),
            Spot::Room(_) if self.bounce(layout::Action::Spot(spot), now) => return,
            Spot::Room(room) => {
                // What opens next leads back to the games.
                self.close_panel(now);
                return self.use_dock(room, now);
            }
            Spot::Own(own) => return self.use_own(own, now),
            Spot::Cart(place) => return self.take(place, now),
            Spot::Pull => return self.pull(now),
            Spot::Recent => {
                self.sound(Sound::Slide);
                return self.open_tray(now);
            }
            Spot::Page(_) | Spot::TurnOn => return self.use_guide(spot, now),
            Spot::Week(back) => return self.turn_week(back, now),
            Spot::Log(line) => {
                if line != self.log_line {
                    self.choose_log(line, now);
                    return self.sound(Sound::Move);
                }
                return self.find_logged(now);
            }
            Spot::Portrait => self.open_tab_of_maker(PORTRAIT, now),
            Spot::Stance(index) => {
                if index != self.prefs.stance {
                    self.stance = (self.held(now), Tween::still(0.0));
                    self.prefs.stance = index;
                    let time = self.seconds(0.45);
                    self.stance.1.go(now, 1.0, time);
                    self.animate(now, 0.5);
                }
            }
            Spot::Backdrop(index) => self.prefs.backdrop = index,
            Spot::Choice(choice) => {
                if let Some(part) = TABS[self.maker].part {
                    let mut look = self.prefs.look;
                    look[part] = choice;
                    self.change_look(look, now);
                }
            }
            Spot::Tint(row, color) => {
                if let Some(&(part, _)) = TABS[self.maker].tints.get(row) {
                    let mut look = self.prefs.look;
                    look[part] = color;
                    self.change_look(look, now);
                }
            }
            Spot::Step(index, up) => {
                let Some((part, _)) = TABS[self.maker].steps.get(index) else { return };
                let mut look = self.prefs.look;
                let next = if up { look[*part] + 1 } else { look[*part].wrapping_sub(1) };
                if next >= avatar::COUNTS[*part] {
                    return self.sound(Sound::Edge);
                }
                look[*part] = next;
                self.change_look(look, now);
            }
            Spot::Surprise => {
                let mut look = self.surprise(now);
                // A surprise is never what was there.
                if look == self.prefs.look {
                    look[avatar::SHIRT] = (look[avatar::SHIRT] + 1) % avatar::COUNTS[avatar::SHIRT];
                }
                self.change_look(look, now);
            }
            Spot::Original => self.change_look(avatar::START, now),
            Spot::History => return self.open_diary(now),
            Spot::ThemeTrack => {
                self.prefs.track = None;
                self.start_music(true);
            }
            Spot::Volume => {
                let at = MUSIC_VOLUMES.iter().position(|v| *v == self.prefs.music_volume);
                let next = at.map_or(4, |at| (at + 1) % MUSIC_VOLUMES.len());
                self.prefs.music_volume = MUSIC_VOLUMES[next];
            }
            Spot::Sleep => {
                self.music.sleep = (self.music.sleep + 1) % SLEEPS.len();
                let minutes = SLEEPS[self.music.sleep];
                self.music.until = (minutes > 0).then(|| now + 60.0 * f64::from(minutes));
                if minutes == 0 {
                    self.say("The sleep timer is off", now);
                } else {
                    self.start_music(true);
                    self.say(format!("Music fades out in {minutes} minutes"), now);
                }
            }
            Spot::Power => {
                self.start_music(!self.music.on);
                if self.prefs.music_volume == 0 && self.music.on {
                    self.prefs.music_volume = 65;
                }
            }
            Spot::Previous | Spot::Next | Spot::Shuffle => {
                let list = self.music_list();
                if list.is_empty() {
                    self.say("Choose tracks in All first", now);
                    return self.sound(Sound::Edge);
                }
                let (count, own) = (list.len(), self.track());
                let at = list.iter().position(|track| *track == own);
                let next = match spot {
                    Spot::Previous => at.map_or(count - 1, |at| (at + count - 1) % count),
                    Spot::Next => at.map_or(0, |at| (at + 1) % count),
                    // Any but the one that plays.
                    _ if count == 1 => 0,
                    _ => match (self.random(count - usize::from(at.is_some()), now), at) {
                        (next, Some(at)) if next >= at => next + 1,
                        (next, _) => next,
                    },
                };
                self.prefs.track = Some(list[next]);
                self.start_music(true);
            }
            Spot::Track(track) => {
                self.prefs.track = Some(track);
                self.start_music(true);
            }
            Spot::Shelf(shelf) => self.music_shelf = shelf,
            Spot::Star(track) => {
                let stars = &mut self.prefs.music_stars;
                if !stars.remove(&track) {
                    stars.insert(track);
                }
            }
            Spot::Queue(track) => {
                let queue = &mut self.prefs.music_queue;
                match queue.iter().position(|other| *other == track) {
                    Some(at) => {
                        queue.remove(at);
                    }
                    None => queue.push(track),
                }
            }
            Spot::Earlier(track) | Spot::Later(track) => {
                let queue = &mut self.prefs.music_queue;
                let at = queue.iter().position(|other| *other == track).unwrap_or(0);
                let to = if matches!(spot, Spot::Later(_)) { at + 1 } else { at.wrapping_sub(1) };
                if to >= queue.len() {
                    return self.sound(Sound::Edge);
                }
                queue.swap(at, to);
            }
            Spot::Stamp(_) | Spot::Frame(_) => return self.use_stamp(spot, now),
            Spot::Dress(_) | Spot::Kept(_) | Spot::LookBefore => return self.use_look(spot, now),
            Spot::Swatch(index) => {
                self.tint_folder((index > 0).then_some(SWATCHES[index].1));
            }
            Spot::Custom => {
                let color = self.closed[self.filter].color;
                return self.ask_name(Naming::Color, format!("{color:06X}"), now);
            }
            Spot::Cover => {
                self.cover_page = 0;
                self.panel = Panel::Covers;
                self.spot = Spot::Pick(0);
            }
            Spot::Save => {
                self.draft_folder = Draft::default();
                self.close_panel(now);
                self.say("Folder saved", now);
            }
            Spot::Pick(_) | Spot::Automatic => {
                let chosen = match spot {
                    Spot::Pick(place) => self.shown.get(place).copied(),
                    _ => None,
                };
                let id = chosen.map(|game| self.games[game].id.clone());
                self.front_folder(id);
                self.panel = Panel::Studio;
                self.spot = Spot::Cover;
            }
            Spot::Before | Spot::After => {
                let pages = self.shown.len().div_ceil(COVERS).max(1);
                let step = if spot == Spot::After { 1 } else { pages - 1 };
                self.cover_page = (self.cover_page + step) % pages;
                if !spots(self).iter().any(|(_, other)| *other == self.spot) {
                    self.spot = Spot::Automatic;
                }
            }
            Spot::MainTrack | Spot::FolderTrack(_) => {
                if let Some(key) = self.folder_key() {
                    match spot {
                        Spot::FolderTrack(track) => self.prefs.folder_tracks.insert(key, track),
                        _ => self.prefs.folder_tracks.remove(&key),
                    };
                }
                self.close_panel(now);
                self.say("Folder music saved", now);
            }
        }
        // A list can lose the line that was chosen.
        if is_room(self.panel) {
            let all = spots(self);
            if !all.iter().any(|(_, other)| *other == self.spot) {
                let tab = Spot::Shelf(self.music_shelf);
                self.spot = if self.panel == Panel::Music { tab } else { all[0].1 };
            }
            self.follow_spot(now);
        }
        self.sync_music(now);
        self.show(now);
        self.save();
        self.sound(Sound::Select);
        self.animate(now, 0.3);
    }

    pub(crate) fn leave_room(&mut self, now: f64) {
        self.sound(Sound::Back);
        if self.panel == Panel::Trophies && self.leave_badges(now) {
            return;
        }
        if self.panel == Panel::Covers {
            self.panel = Panel::Studio;
            self.spot = Spot::Cover;
            return self.animate(now, 0.05);
        }
        self.close_panel(now);
    }

    /// Puts a folder back to how it was before the studio, unless it was saved.
    pub(crate) fn drop_draft(&mut self) {
        let Draft { key, tint, color, cover } = std::mem::take(&mut self.draft_folder);
        if key.is_empty() {
            return;
        }
        let prefs = &mut self.prefs;
        restore(&mut prefs.folder_tints, &key, tint);
        restore(&mut prefs.folder_colors, &key, color);
        restore(&mut prefs.folder_covers, &key, cover);
        self.rebuild_filters();
    }

    /// Another app took the speakers for good, so the music stays off until it is asked for.
    pub fn music_lost(&mut self, now: f64) {
        (self.music.on, self.music.asked) = (false, false);
        self.sync_music(now);
        self.animate(now, 0.05);
    }

    // The folder studio -------------------------------------------------------------------------

    pub(crate) fn open_studio(&mut self, now: f64) {
        let Some(key) = self.folder_key() else { return self.sound(Sound::Edge) };
        let prefs = &self.prefs;
        self.draft_folder = Draft {
            tint: prefs.folder_tints.get(&key).copied(),
            color: prefs.folder_colors.get(&key).copied(),
            cover: prefs.folder_covers.get(&key).cloned(),
            key,
        };
        let tint = self.draft_folder.tint;
        let at = SWATCHES.iter().skip(1).position(|(_, color)| Some(*color) == tint);
        let spot = match (tint, at) {
            (Some(_), None) => Spot::Custom,
            (_, at) => Spot::Swatch(at.map_or(0, |at| at + 1)),
        };
        self.open_room(Panel::Studio, spot, now);
    }

    /// Colors the chosen folder, or lets its place decide.
    pub(crate) fn tint_folder(&mut self, tint: Option<u32>) {
        let Some(key) = self.folder_key() else { return };
        self.prefs.folder_colors.remove(&key);
        restore(&mut self.prefs.folder_tints, &key, tint);
        self.rebuild_filters();
    }

    fn front_folder(&mut self, id: Option<String>) {
        let Some(key) = self.folder_key() else { return };
        restore(&mut self.prefs.folder_covers, &key, id);
        self.rebuild_filters();
    }

    /// The games on the open page of covers, by their place in the folder.
    pub(crate) fn cover_range(&self) -> std::ops::Range<usize> {
        let first = self.cover_page * COVERS;
        first.min(self.shown.len())..(first + COVERS).min(self.shown.len())
    }

    // Music -------------------------------------------------------------------------------------

    /// Not for secrets. The clock is different enough every time.
    pub(crate) fn random(&self, below: usize, now: f64) -> usize {
        let bits = (now * 1e4).to_bits() ^ self.revision().rotate_left(32);
        let mixed = (bits ^ (bits >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        ((mixed >> 33) % below.max(1) as u64) as usize
    }

    /// The player turns the music on or off, also for the next time.
    pub(crate) fn start_music(&mut self, on: bool) {
        self.music.on = on;
        self.music.asked = on;
        self.prefs.music_on = on;
    }

    /// The tracks on the open shelf of the music room.
    pub(crate) fn music_list(&self) -> Vec<usize> {
        match self.music_shelf {
            0 => (0..TRACKS.len()).collect(),
            1 => (0..TRACKS.len()).filter(|t| self.prefs.music_stars.contains(t)).collect(),
            _ => self.prefs.music_queue.clone(),
        }
    }

    /// The track outside of folders with music of their own.
    pub(crate) fn main_track(&self) -> usize {
        let night = self.theme_name() != ThemeName::Light;
        self.prefs.track.unwrap_or(if night { 5 } else { 3 })
    }

    fn wanted_track(&self) -> usize {
        if let Some(track) = self.music.trial {
            return track;
        }
        let own = || self.prefs.folder_tracks.get(&self.folder_key()?).copied();
        // The music room is about the main track, wherever it was opened.
        let open = self.inside && self.panel != Panel::Music;
        open.then(own).flatten().unwrap_or_else(|| self.main_track())
    }

    /// The track that plays, or would.
    pub(crate) fn track(&self) -> usize {
        self.music.track
    }

    pub(crate) fn hears_music(&self) -> bool {
        self.music.running
    }

    /// Seconds into the track.
    pub(crate) fn music_place(&self, now: f64) -> f64 {
        let ran = if self.music.running { (now - self.music.since).max(0.0) } else { 0.0 };
        (self.music.at + ran) % duration(self.music.track)
    }

    pub(crate) fn seek(&mut self, to: f64, now: f64) {
        self.music.at = to % duration(self.music.track);
        self.music.since = now;
        self.touch_state();
        if self.music.running {
            self.music.told = None;
            self.tell_music(true, now);
        }
    }

    /// Lets the platform follow whatever changed what should be heard.
    pub(crate) fn sync_music(&mut self, now: f64) {
        if self.music.until.is_some_and(|until| now >= until) {
            self.music.on = false;
            self.touch_state();
        }
        if !self.music.on {
            (self.music.until, self.music.sleep) = (None, 0);
        }
        let track = self.wanted_track();
        if track != self.music.track {
            (self.music.track, self.music.at, self.music.since) = (track, 0.0, now);
            if self.panel == Panel::Music {
                self.show(now);
            }
            self.touch_state();
        }
        // A game has the speakers for itself.
        // So does a website.
        let busy = matches!(self.view, View::Playing | View::Ritual { .. }) || self.hears_page();
        let running = self.music.on && self.prefs.music_volume > 0 && !busy && !self.absent();
        if running != self.music.running {
            self.music.at = self.music_place(now);
            self.music.since = now;
            self.music.running = running;
            self.touch_state();
        }
        self.tell_music(false, now);
    }

    fn tell_music(&mut self, seek: bool, now: f64) {
        let left = self.music.until.map_or(FADE, |until| (until - now).clamp(0.0, FADE));
        // One step per second is smooth enough, because the player glides between them.
        let volume = f64::from(self.prefs.music_volume) * left.ceil() / FADE;
        let told = self.music.running.then_some((self.music.track, volume.round() as u32));
        if told == self.music.told && !seek {
            return;
        }
        self.music.told = told;
        let tune = told.map(|(track, volume)| Tune {
            track,
            at: self.music_place(now),
            volume: volume as f32 / 100.0,
        });
        self.effects.push(Effect::Music { tune, seek, polite: !self.music.asked });
    }

    /// When the music needs attention although nobody does anything.
    pub(crate) fn music_wake(&self, now: f64) -> Option<f64> {
        if self.panel == Panel::Music && self.music.running {
            return Some(now + 0.1);
        }
        let until = self.music.until?;
        Some(if until - now > FADE { until - FADE } else { now + 0.5 })
    }

    /// Minutes that the sleep timer has left.
    pub(crate) fn sleep_left(&self, now: f64) -> Option<u32> {
        self.music.until.map(|until| ((until - now).max(0.0) / 60.0).ceil() as u32)
    }

    /// A character by chance. Sizes stay near the middle, and most have no beard or marks.
    fn surprise(&self, now: f64) -> Look {
        let mut look: Look = std::array::from_fn(|part| {
            self.random(usize::from(avatar::COUNTS[part]), now + 1.7 * part as f64) as u8
        });
        for tab in &TABS {
            for (part, _) in tab.steps {
                look[*part] = 2 + look[*part] % 3;
            }
        }
        // People come in the colors of people here. The others are there to be chosen.
        look[avatar::SKIN] %= 12;
        for (part, often) in
            [(avatar::GLASSES, 3), (avatar::BEARD, 4), (avatar::MARKS, 3), (avatar::HAT, 3)]
        {
            if self.random(often, now + 71.0 + part as f64) > 0 {
                look[part] = 0;
            }
        }
        look
    }

    /// The label and the value of a line on the first page of the maker.
    pub(crate) fn maker_text(&self, spot: Spot) -> (&'static str, String) {
        match spot {
            Spot::Nickname => ("Nickname", self.nickname().to_owned()),
            Spot::Portrait => {
                let own = STANCES.get(self.prefs.stance).unwrap_or(&STANCES[0]);
                ("Profile picture", own.0.to_owned())
            }
            Spot::Surprise => ("Surprise me", "X".to_owned()),
            Spot::Original => ("Start over", String::new()),
            _ => {
                let played = duration_text(self.prefs.play_seconds.values().sum());
                ("Play history", played.unwrap_or_default())
            }
        }
    }

    /// How the character holds itself in the picture, also on the way to another pose.
    pub(crate) fn held(&self, now: f64) -> Stance {
        let own = STANCES.get(self.prefs.stance).unwrap_or(&STANCES[0]);
        self.stance.0.toward(&own.1, self.stance.1.at(now))
    }

    pub(crate) fn nickname(&self) -> &str {
        if self.prefs.nickname.is_empty() { "Player" } else { &self.prefs.nickname }
    }
}

fn restore<T>(map: &mut std::collections::BTreeMap<String, T>, key: &str, value: Option<T>) {
    match value {
        Some(value) => map.insert(key.to_owned(), value),
        None => map.remove(key),
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::Prefs;
    use crate::text::Fonts;
    use cartigan_core::game::Game;

    fn tap(app: &mut App, button: Button, now: f64) {
        app.button(button, now);
        app.button_up(button, now);
        app.finish_bounce(now);
    }

    /// Opens the passport from the menu.
    fn enter(app: &mut App, now: f64) {
        tap(app, Button::X, now);
        (0..2).for_each(|_| tap(app, Button::Right, now));
        tap(app, Button::A, now);
        assert_eq!(app.panel(), Panel::Passport);
    }

    #[test]
    fn every_page_of_the_maker_can_be_used() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        let game = |i: usize| Game {
            id: i.to_string(),
            title: format!("Game {i}"),
            system: "SNES".into(),
            ..Game::default()
        };
        app.set_games((0..20).map(game).collect(), 0.0);
        enter(&mut app, 1.0);
        for (page, tab) in avatar::TABS.iter().enumerate() {
            let now = 10.0 * (page + 1) as f64;
            assert_eq!(app.maker, page);
            let spots = spots(&app);
            if let Some(part) = tab.part {
                for choice in 0..avatar::COUNTS[part] {
                    assert!(spots.iter().any(|(_, spot)| *spot == Spot::Choice(choice)));
                    app.use_spot(Spot::Choice(choice), now);
                    assert_eq!(app.prefs.look[part], choice);
                }
            }
            for (index, (part, _)) in tab.steps.iter().enumerate() {
                for up in [true, false] {
                    for _ in 0..12 {
                        app.use_spot(Spot::Step(index, up), now + 1.0);
                    }
                    let end = if up { avatar::COUNTS[*part] - 1 } else { 0 };
                    assert_eq!(app.prefs.look[*part], end);
                }
            }
            // Nothing lies on top of anything else.
            for (i, (a, one)) in spots.iter().enumerate() {
                for (b, other) in &spots[i + 1..] {
                    let apart = a.x + a.w <= b.x + 0.1
                        || b.x + b.w <= a.x + 0.1
                        || a.y + a.h <= b.y + 0.1
                        || b.y + b.h <= a.y + 0.1;
                    assert!(apart, "{} {one:?} {other:?}", tab.name);
                }
            }
            tap(&mut app, Button::R1, now + 2.0);
        }
        (0..2).for_each(|_| tap(&mut app, Button::R1, 199.0));
        app.use_spot(Spot::Choice(3), 199.5);
        let own = app.prefs.look;
        tap(&mut app, Button::X, 200.0);
        assert_eq!((app.maker, app.spot), (2, Spot::Choice(3)));
        assert_ne!(app.prefs.look, own);
        assert_eq!(app.prefs.look, avatar::sane(&app.prefs.look));
        // Leaving and coming back starts at the first page, with the same character.
        let own = app.prefs.look;
        tap(&mut app, Button::B, 201.0);
        enter(&mut app, 203.0);
        assert_eq!((app.maker, app.prefs.look), (0, own));
    }
}

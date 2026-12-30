//! R370's pages with a layout of their own: the avatar studio, the folder studio with its covers,
//! and the ways to all the others. Everything that can be pressed is a [`Spot`], and the buttons
//! move between spots by where they are.

use crate::app::{App, Button, Dock, Menu, Naming, Panel, Screen, duration as duration_text};
use crate::audio::Sound;
use crate::avatar::{self, Look, PORTRAIT, STANCES, Stance, TABS};
use crate::geometry::Rect;
use crate::hub::Own;
use crate::layout;
use crate::mixer::Fader;
use crate::tween::Tween;
use crate::{
    about, cabinet, diary, finds, gallery, guide, hub, looks, maker, mixer, notices, songs, stamps,
    surf, tones, tray, widgets,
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
    /// A size or a place, on its slider.
    Slide(usize),
    /// Some pages of the maker that belong together.
    Group(usize),
    Undo,
    Surprise,
    Original,
    History,
    Guestbook,
    Guest(crate::guestbook::Key),
    // The music player.
    Volume,
    Sleep,
    Previous,
    Power,
    Next,
    Shuffle,
    /// One song over and over.
    Repeat,
    /// A heart for the song that plays.
    Love,
    /// Another folder with songs.
    Songs,
    /// Cartigan's songs, the player's, favorites or the playlist.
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
    /// A part of the theme store.
    Aisle(usize),
    // Folder music.
    MainTrack,
    FolderTrack(usize),
    // The pictures of the screen.
    /// One of them, by its place in the open group.
    Shot(usize),
    /// The next group, or the one before.
    ShotGroup(bool),
    ShotWhole,
    ShotShare,
    ShotDrop,
    /// Lets Cartigan see them, or more of them.
    ShotAccess,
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
            | Panel::Guestbook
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
            | Panel::Gallery
    )
}

/// Pixels per unit, and where R370's page starts on a screen of another shape.
pub fn origin(app: &App) -> (f32, f32, f32) {
    let ((w, h), c) = (app.size(Screen::Lower), layout::lower(app));
    (c, (w - 418.0 * c) / 2.0, (h - 364.0 * c) / 2.0)
}

/// Everything on the open page that can be pressed.
pub fn spots(app: &App) -> Vec<(Rect, Spot)> {
    let (c, x, y) = origin(app);
    let at =
        |left: f32, top: f32, w: f32, h: f32| Rect::new(x + left * c, y + top * c, w * c, h * c);
    let mut all = Vec::new();
    match app.panel {
        Panel::Passport => all = maker::spots(app),
        Panel::Music | Panel::FolderMusic => all = songs::spots(app, &at),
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
        Panel::Guestbook => all = crate::guestbook::spots(app, at),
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
        Panel::Gallery => all = gallery::spots(app, at),
        Panel::Looks => all = looks::spots(app, at),
        Panel::Stamps => all = stamps::spots(at),
        _ => {}
    }
    all
}

/// The spot under a finger.
pub fn hit(app: &App, x: f32, y: f32) -> Option<Spot> {
    if app.panel == Panel::Gallery && app.covers_both() {
        return Some(Spot::ShotWhole);
    }
    if app.panel == Panel::About && !app.reaches(x) {
        return None;
    }
    spots(app).into_iter().find(|(rect, _)| rect.contains(x, y)).map(|(_, spot)| spot)
}

/// What the buttons can go to.
fn reach(app: &App) -> Vec<(Rect, Spot)> {
    if app.panel == Panel::Passport { maker::settled(app) } else { spots(app) }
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
        use Button::{A, B, Down, L1, Left, R1, Right, Start, Up, X, Y};
        match (self.panel, button) {
            (Panel::Surf, _) if self.web_button(button, now) => {}
            (Panel::Gallery, B) if self.leave_shot(now) => {}
            (Panel::Gallery, _) if self.gallery_button(button, now) => {}
            (_, B) => self.use_spot(Spot::Back, now),
            (_, A) => self.use_spot(self.spot, now),
            (Panel::Music, _) if self.music_button(button, now) => {}
            (Panel::FolderMusic, Up | Down) if self.walk_songs(button, now) => {}
            (Panel::Passport, _) if self.maker_button(button, now) => {}
            (Panel::Guestbook, _) if self.guest_button(button, now) => {}
            (Panel::About, L1 | R1) => self.turn_still(button == R1, now),
            (Panel::About, Down) if self.enter_strip(now) => {}
            (Panel::Looks, X | Y | L1 | R1) => self.look_button(button, now),
            (Panel::Tray, X | Y) => self.tray_button(button, now),
            (Panel::Hub, X) => self.use_spot(Spot::Back, now),
            (Panel::Mixer, _) => self.mixer_button(button, now),
            (Panel::Equalizer, _) => self.tone_button(button, now),
            (Panel::Guide, _) => self.guide_button(button, now),
            (Panel::Notices, _) if self.notice_button(button, now) => {}
            (Panel::Trophies, _) if self.cabinet_button(button, now) => {}
            (Panel::Activity, L1 | R1) => self.turn_week(button == L1, now),
            (Panel::Activity, Up | Down) if self.move_log(button, now) => {}
            (Panel::Covers, L1 | R1) if self.shown.len() > COVERS => {
                self.use_spot(if button == L1 { Spot::Before } else { Spot::After }, now);
            }
            (Panel::Studio, Start) => self.use_spot(Spot::Save, now),
            (_, Up | Down | Left | Right) => match beside(&reach(self), self.spot, button) {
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
    pub(crate) fn follow_spot(&mut self, now: f64) {
        self.music.trial = match (self.panel, self.spot) {
            (Panel::FolderMusic, Spot::FolderTrack(track)) => Some(track),
            (Panel::FolderMusic, Spot::MainTrack) => Some(self.main_song()),
            _ => None,
        };
        if let Spot::Aisle(index) = self.spot {
            self.open_aisle(index, now);
        }
        if let Spot::Log(line) = self.spot {
            self.choose_log(line, now);
        }
        if self.panel == Panel::Passport {
            self.see_choice(true, now);
        }
        if self.panel == Panel::About {
            self.see_spot(now);
        }
        if self.panel == Panel::Trophies {
            self.follow_badge(now);
        }
        if matches!(self.panel, Panel::Music | Panel::FolderMusic) {
            self.follow_song(now);
        }
        if self.panel == Panel::FolderMusic {
            self.show(now);
        }
        self.animate(now, 0.2);
    }

    pub(crate) fn use_spot(&mut self, spot: Spot, now: f64) {
        if !matches!(spot, Spot::Back | Spot::Cart(_)) {
            self.spot = spot;
        }
        match spot {
            Spot::Back => return self.leave_room(now),
            Spot::Web(key) => return self.use_web_key(key, now),
            Spot::Shot(_)
            | Spot::ShotGroup(_)
            | Spot::ShotWhole
            | Spot::ShotShare
            | Spot::ShotDrop
            | Spot::ShotAccess => return self.use_gallery(spot, now),
            Spot::Nickname => {
                let name = self.prefs.nickname.clone();
                return self.ask_name(Naming::Nickname, name, now);
            }
            Spot::Tab(index) => return self.open_tab_of_maker(index, now),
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
            Spot::Portrait => return self.open_tab_of_maker(PORTRAIT, now),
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
            Spot::Group(index) => {
                return self.open_tab_of_maker(avatar::GROUPS[index].1.start, now);
            }
            Spot::Undo => return self.undo_avatar(now),
            Spot::Slide(_) => {}
            Spot::Choice(choice) => {
                let look = avatar::with(self.maker, usize::from(choice), &self.prefs.look);
                self.change_look(look, now);
            }
            Spot::Tint(row, color) => {
                if let Some(&(part, ..)) = TABS[self.maker].tints.get(row) {
                    let mut look = self.prefs.look;
                    look[part] = color;
                    self.change_look(look, now);
                }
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
            Spot::Guestbook => return self.open_guestbook(now),
            Spot::Guest(key) => return self.use_guest(key, now),
            Spot::Volume
            | Spot::Sleep
            | Spot::Power
            | Spot::Previous
            | Spot::Next
            | Spot::Shuffle
            | Spot::Repeat
            | Spot::Love
            | Spot::Songs
            | Spot::Track(_)
            | Spot::Shelf(_)
            | Spot::Star(_)
            | Spot::Queue(_)
            | Spot::Earlier(_)
            | Spot::Later(_)
            | Spot::MainTrack
            | Spot::FolderTrack(_) => {
                self.use_song_spot(spot, now);
            }
            Spot::Stamp(_) | Spot::Frame(_) => return self.use_stamp(spot, now),
            Spot::Dress(_) | Spot::Kept(_) | Spot::LookBefore | Spot::Aisle(_) => {
                return self.use_look(spot, now);
            }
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
        }
        // A list can lose the line that was chosen. One that still rolls has it soon.
        if is_room(self.panel) {
            let all = reach(self);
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
        if self.panel == Panel::Guestbook {
            return self.back_from_guestbook(now);
        }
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

    /// Not for secrets. The clock is different enough every time.
    pub(crate) fn random(&self, below: usize, now: f64) -> usize {
        let bits = (now * 1e4).to_bits() ^ self.revision().rotate_left(32);
        let mixed = (bits ^ (bits >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        ((mixed >> 33) % below.max(1) as u64) as usize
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
                ("Picture", own.0.to_owned())
            }
            Spot::Surprise => ("Surprise me", "X".to_owned()),
            Spot::Original => ("Start over", String::new()),
            Spot::Guestbook => (
                "Guestbook",
                if self.prefs.guestbook.is_empty() {
                    "Leave a pick".into()
                } else {
                    self.prefs.guestbook.len().to_string()
                },
            ),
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
    use crate::app::Touch;
    use crate::avatar::FIGURE;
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

    fn with_games() -> App {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        let game = |i: usize| Game {
            id: i.to_string(),
            title: format!("Game {i}"),
            system: "SNES".into(),
            ..Game::default()
        };
        app.set_games((0..20).map(game).collect(), 0.0);
        app
    }

    #[test]
    fn every_page_of_the_maker_can_be_used() {
        let mut app = with_games();
        enter(&mut app, 1.0);
        for (page, tab) in avatar::TABS.iter().enumerate() {
            let now = 10.0 * (page + 1) as f64;
            assert_eq!(app.maker, page);
            for choice in 0..avatar::choices(page) {
                let before = app.prefs.look;
                if page == PORTRAIT {
                    app.use_spot(Spot::Stance(choice), now);
                    assert_eq!(app.prefs.stance, choice);
                } else {
                    app.use_spot(Spot::Choice(choice as u8), now);
                    assert_eq!(app.prefs.look, avatar::with(page, choice, &before));
                }
                // The list rolls to it, so it can be seen and pressed.
                app.clock = now + 1.0;
                assert!(spots(&app).iter().any(|(_, spot)| *spot == app.spot), "{}", tab.name);
            }
            for (index, (part, _)) in tab.steps.iter().enumerate() {
                app.spot = Spot::Slide(index);
                for button in [Button::Right, Button::Left] {
                    (0..12).for_each(|_| tap(&mut app, button, now + 2.0));
                    assert_eq!(app.spot, Spot::Slide(index));
                    let end = if button == Button::Right { avatar::COUNTS[*part] - 1 } else { 0 };
                    assert_eq!(app.prefs.look[*part], end);
                }
            }
            tap(&mut app, Button::R1, now + 3.0);
        }
        (0..2).for_each(|_| tap(&mut app, Button::R1, 299.0));
        app.use_spot(Spot::Choice(3), 299.5);
        let own = app.prefs.look;
        tap(&mut app, Button::X, 300.0);
        assert_eq!((app.maker, app.spot), (2, Spot::Choice(3)));
        assert_ne!(app.prefs.look, own);
        assert_eq!(app.prefs.look, avatar::sane(&app.prefs.look));
        // Whoever doesn't like the surprise takes it back.
        app.use_spot(Spot::Undo, 300.5);
        assert_eq!(app.prefs.look, own);
        // Leaving and coming back starts at the first page, with the same character.
        tap(&mut app, Button::B, 301.0);
        enter(&mut app, 303.0);
        assert_eq!((app.maker, app.prefs.look), (0, own));
    }

    /// Whatever the screen is like, nothing lies on top of anything else or beyond the edge, and the
    /// pad gets to every choice.
    /// Buttons can be faster than the list rolls, and what was chosen stays chosen.
    /// Down and A by accident must not give the player's own character away.
    #[test]
    fn starting_over_takes_more_than_one_step() {
        let mut app = with_games();
        app.open_passport(1.0);
        app.room_button(Button::Down, 1.1);
        assert_eq!(app.spot, Spot::History);
        app.room_button(Button::Left, 1.2);
        assert_eq!(app.spot, Spot::Portrait);
        app.room_button(Button::Down, 1.3);
        assert_eq!(app.spot, Spot::Original);
    }

    #[test]
    fn a_quick_choice_far_down_keeps_its_place() {
        for page in [PORTRAIT, 4] {
            let mut app = with_games();
            enter(&mut app, 0.5);
            app.open_tab_of_maker(page, 1.0);
            let mut now = 3.0;
            for _ in 0..5 {
                tap(&mut app, Button::Down, now);
                now += 0.06;
            }
            let chosen = app.spot;
            tap(&mut app, Button::A, now);
            assert_eq!(app.spot, chosen, "page {page}");
        }
    }

    #[test]
    fn the_maker_fits_every_screen() {
        let two = [(1240.0, 1080.0), (1920.0, 1080.0), (1024.0, 768.0), (640.0, 480.0)];
        let one = [
            (1920.0, 1080.0),
            (1280.0, 720.0),
            (1280.0, 960.0),
            (640.0, 480.0),
            (720.0, 720.0),
            (1080.0, 1080.0),
            (1080.0, 2400.0),
            (3120.0, 1440.0),
        ];
        let all = two.map(|size| (size, false)).into_iter().chain(one.map(|size| (size, true)));
        for (size, alone) in all {
            let mut app = with_games();
            if alone {
                app.stand_alone(Some(size));
            } else {
                app.resize(Screen::Lower, size.0, size.1);
            }
            app.open_passport(1.0);
            let (w, h) = app.size(Screen::Lower);
            for (page, tab) in avatar::TABS.iter().enumerate() {
                let now = 10.0 * (page + 1) as f64;
                app.open_tab_of_maker(page, now);
                app.clock = now + 1.0;
                let what = format!("{size:?} {alone} {}", tab.name);
                let spots = spots(&app);
                for (i, (a, one)) in spots.iter().enumerate() {
                    assert!(a.x >= 0.0 && a.y >= 0.0, "{what} {one:?}");
                    assert!(a.x + a.w <= w + 0.1 && a.y + a.h <= h + 0.1, "{what} {one:?} {a:?}");
                    for (b, other) in &spots[i + 1..] {
                        let apart = a.x + a.w <= b.x + 0.1
                            || b.x + b.w <= a.x + 0.1
                            || a.y + a.h <= b.y + 0.1
                            || b.y + b.h <= a.y + 0.1;
                        assert!(apart, "{what} {one:?} {other:?}");
                    }
                }
                // Row by row through the list, and back up to the keys.
                let own = |index| {
                    if page == PORTRAIT { Spot::Stance(index) } else { Spot::Choice(index as u8) }
                };
                app.spot = own(0);
                let count = avatar::choices(page);
                let mut seen = vec![false; count];
                for step in 0..200 {
                    app.clock = now + 1.0 + 0.3 * f64::from(step);
                    let at = (0..count).find(|index| own(*index) == app.spot);
                    let Some(at) = at else { break };
                    seen[at] = true;
                    // To the right end of a row, then to the start of the next one.
                    app.maker_button(Button::Right, app.clock);
                    if app.spot == own(at) || !(0..count).any(|index| own(index) == app.spot) {
                        app.spot = own((at + 1).min(count - 1));
                        app.see_choice(true, app.clock);
                        if at + 1 == count {
                            break;
                        }
                    }
                }
                assert!(seen.iter().all(|seen| *seen), "{what}");
                app.spot = own(count - 1);
                for _ in 0..40 {
                    tap(&mut app, Button::Up, now + 80.0);
                }
                assert!(!(0..count).any(|index| own(index) == app.spot), "{what}: a way out");
            }
        }
    }

    /// Wherever a finger takes hold of a slider, also right on its knob, and however often.
    #[test]
    fn one_movement_of_a_slider_is_one_step_back() {
        let mut app = with_games();
        app.open_passport(1.0);
        app.open_tab_of_maker(FIGURE, 2.0);
        let (part, _) = TABS[FIGURE].steps[0];
        let last = f32::from(avatar::COUNTS[part] - 1);
        let mut looks = vec![app.prefs.look];
        for round in 0..70 {
            let own = f32::from(app.prefs.look[part]);
            app.slide_look(0, own / last, 3.0);
            for step in 1..=3 {
                app.slide_look(0, (own + step as f32) % (last + 1.0) / last, 3.0);
            }
            app.release_slide(3.0);
            looks.push(app.prefs.look);
            assert!(round > 60 || looks.len() == round + 2);
        }
        for look in looks.iter().rev().skip(1).take(60) {
            app.use_spot(Spot::Undo, 4.0);
            assert_eq!(app.prefs.look, *look);
        }
    }

    /// A finger rolls the list, and moves a slider without anything else.
    #[test]
    fn a_finger_rolls_the_list_and_moves_a_slider() {
        let mut app = with_games();
        app.resize(Screen::Lower, 1240.0, 1080.0);
        app.open_passport(1.0);
        app.open_tab_of_maker(4, 2.0);
        app.clock = 4.0;
        let first = spots(&app);
        let (x, y) = (520.0, 700.0);
        app.touch(Screen::Lower, Touch::Down, x, y, 4.0);
        for step in 1..=10 {
            let step = f64::from(step);
            app.touch(Screen::Lower, Touch::Move, x, y - 40.0 * step as f32, 4.0 + 0.016 * step);
        }
        app.touch(Screen::Lower, Touch::Up, x, y - 400.0, 4.17);
        let look = app.prefs.look;
        app.clock = 6.0;
        assert_ne!(spots(&app), first, "it rolled");
        assert_eq!(app.prefs.look, avatar::START, "and nothing was chosen");
        app.open_tab_of_maker(6, 8.0);
        app.clock = 10.0;
        let all = spots(&app);
        let (rect, _) = all.iter().find(|(_, spot)| *spot == Spot::Slide(0)).expect("a slider");
        let (left, y) = (rect.x + 0.5 * rect.w, rect.y + 0.7 * rect.h);
        app.touch(Screen::Lower, Touch::Down, left, y, 10.0);
        app.touch(Screen::Lower, Touch::Move, rect.x + rect.w, y + 90.0, 10.1);
        app.touch(Screen::Lower, Touch::Up, rect.x + rect.w, y + 90.0, 10.2);
        assert_eq!(app.prefs.look[avatar::EYE_SIZE], avatar::COUNTS[avatar::EYE_SIZE] - 1);
        app.use_spot(Spot::Undo, 11.0);
        assert_eq!(app.prefs.look, look, "one step back is all of it");
    }
}

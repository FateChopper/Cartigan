//! The music player: the songs that it knows, what comes after what, and its two pages.
//!
//! A song is known by its place in the catalog: first Cartigan's own tracks, and then the files of
//! the player's folder. Places change when the folder is read again, so what is kept is a [`Song`].

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::app::{App, Button, Effect, Panel, View};
use crate::art::{self, Source};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::hub;
use crate::layout::Action;
use crate::music::{TRACKS, Tune, bpm, duration};
use crate::outfit::Outfit;
use crate::paint::{Align, Paint, Painter};
use crate::prefs::MUSIC_VOLUMES;
use crate::rooms::{self, Spot, origin};
use crate::sheets::{Desk, PASS_LOW, PASS_TOP};
use crate::skin_data as data;
use crate::stage::Piece;
use crate::theme::{Color, HEART, SHADOW};
use crate::tween::{Tween, ease_in_out, phase};

use Align::{Center, Left, Right};

/// How the player's own songs are numbered: after Cartigan's.
const OWN: usize = TRACKS.len();
/// Minutes until the music fades out.
const SLEEPS: [u8; 7] = [0, 5, 15, 30, 45, 60, 90];
/// Seconds that the fade takes.
const FADE: f64 = 15.0;
/// Seconds after which a file must have ended, if nobody said so.
const LATE: f64 = 2.5;
/// Seconds after an eject in which whatever still sounds counts as the game.
const AFTER_GAME: f64 = 10.0;
/// Later than this, the button for the song before starts this one again.
const AGAIN: f64 = 3.0;
/// So many files in a row that can't be played stop the music.
const BROKEN: usize = 5;
/// The shelves of the player: Cartigan's tracks, the player's folder, favorites and the playlist.
const SHELVES: [&str; 4] = ["Cartigan", "My music", "Favorites", "Playlist"];
const MINE: usize = 1;
const LIST: usize = 3;
/// Height of a line, with the gap below it.
const LINE: f32 = 43.0;
/// The slot of the large cover. Nothing else on the upper screen uses it next to a record.
const SLOT: usize = 2;

/// A song, as it is saved.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Song {
    /// One of Cartigan's own.
    Score(usize),
    /// A file from the player's folder.
    File(String),
}

impl Song {
    /// Whether it can be a song at all.
    pub(crate) fn is_sane(&self) -> bool {
        match self {
            Self::Score(track) => *track < OWN,
            Self::File(uri) => !uri.is_empty(),
        }
    }
}

/// A music file and what is written in it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Tape {
    pub uri: String,
    /// The name of the file, for songs without a title.
    pub file: String,
    pub title: String,
    pub artist: String,
    /// Who made the whole album.
    pub group: String,
    pub album: String,
    pub number: u32,
    /// How long it is, or 0 if nobody knows yet.
    pub seconds: f64,
    /// Where its cover is: "in" the file itself, or in a picture next to it. After "in:" comes
    /// another file of the album that has it inside.
    pub cover: String,
}

/// A song title from the name of a file: "03 - Blue_Hour.mp3" is "Blue Hour".
fn cleaned(file: &str) -> String {
    let name = file.rsplit_once('.').map_or(file, |(name, _)| name).replace('_', " ");
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    let digits = name.len() - rest.len();
    let bare = rest.trim_start_matches([' ', '-', '.', ')']);
    // "99 Luftballons" is a name. "03 - Blue Hour" and "03 Blue Hour" have a number in front.
    let numbered = digits > 0 && (rest.starts_with([' ', '-', '.', ')']));
    let numbered =
        numbered && (name.starts_with('0') || rest.trim_start().starts_with(['-', '.', ')']));
    let title = if numbered && !bare.is_empty() { bare } else { &name };
    title.trim().to_owned()
}

impl Tape {
    /// The album that it is on, if it says so.
    fn record(&self) -> Option<(String, String)> {
        let named = !self.album.is_empty();
        named.then(|| (self.maker().to_lowercase(), self.album.to_lowercase()))
    }
    fn maker(&self) -> &str {
        if self.group.is_empty() { &self.artist } else { &self.group }
    }
    /// Albums stay together, and what has no name comes last.
    fn order(&self) -> (bool, String, bool, String, u32, String) {
        let low = |text: &str| text.to_lowercase();
        let (maker, album) = (self.maker(), &self.album);
        let nameless = (maker.is_empty(), album.is_empty());
        (nameless.0, low(maker), nameless.1, low(album), self.number, low(&self.title))
    }
}

/// Gives songs without a cover the one that another song of their album has.
fn share_covers(tapes: &mut [Tape]) {
    let mut covers = HashMap::new();
    for tape in tapes.iter().filter(|tape| !tape.cover.is_empty()) {
        if let Some(record) = tape.record() {
            covers.entry(record).or_insert_with(|| match tape.cover.as_str() {
                "in" => format!("in:{}", tape.uri),
                cover => cover.to_owned(),
            });
        }
    }
    for tape in tapes.iter_mut().filter(|tape| tape.cover.is_empty()) {
        if let Some(cover) = tape.record().and_then(|record| covers.get(&record)) {
            tape.cover.clone_from(cover);
        }
    }
}

/// The songs of a folder in the order of the shelf. Sorting thousands takes a while, so the platform
/// makes this before it asks for the app.
#[derive(Debug, Default)]
pub struct Shelf(Vec<Tape>);

impl From<Vec<Tape>> for Shelf {
    fn from(mut tapes: Vec<Tape>) -> Self {
        for tape in &mut tapes {
            if tape.title.trim().is_empty() {
                tape.title = cleaned(&tape.file);
            }
        }
        tapes.sort_by_cached_key(Tape::order);
        share_covers(&mut tapes);
        Self(tapes)
    }
}

impl Shelf {
    /// From a list in JSON. A song that can't be read leaves the others alone.
    pub fn read(rows: &str) -> Self {
        let rows: Vec<serde_json::Value> = serde_json::from_str(rows).unwrap_or_default();
        rows.into_iter()
            .filter_map(|row| serde_json::from_value(row).ok())
            .collect::<Vec<Tape>>()
            .into()
    }
}

/// What the platform should play.
#[derive(Debug, Clone, PartialEq)]
pub enum Play {
    Score(Tune),
    File {
        uri: String,
        /// Seconds into the song.
        at: f64,
        /// Loudness from 0 to 1.
        volume: f32,
    },
}

/// The music that plays or would play.
#[derive(Debug, Clone)]
pub struct Music {
    pub on: bool,
    /// The player asked for it, so it may take the speakers from another app.
    pub asked: bool,
    /// It is only off because a game still sounded.
    pub(crate) blocked: bool,
    /// When the last game came out of the console.
    pub(crate) ejected: f64,
    song: usize,
    /// Seconds into the song at `since`.
    at: f64,
    since: f64,
    /// It is heard right now.
    running: bool,
    /// What the platform was told last.
    told: Option<(usize, u32)>,
    /// The platform said where it is in the file, so it also says when that ends.
    spoke: bool,
    /// When it stops by itself.
    pub until: Option<f64>,
    sleep: usize,
    /// A song that is tried out in folder music.
    pub trial: Option<usize>,
    /// A folder's own music or a trial plays, and not the player's list.
    apart: bool,
    /// Where the list waits meanwhile.
    kept: Option<(usize, f64)>,
    /// What came after the track of the theme.
    drift: Option<usize>,
    /// The order of a shuffled list.
    deck: Vec<usize>,
    /// Files in a row that couldn't be played.
    broken: usize,
    tapes: Vec<Tape>,
    places: HashMap<String, usize>,
    /// The name of the player's folder.
    folder: Option<String>,
    /// How many songs were found so far, while someone looks for them.
    looking: Option<usize>,
    /// The songs of the player are known, or there are none.
    ready: bool,
    /// The first line in sight, on both pages.
    scroll: Tween,
    /// The finger is on the list.
    held: bool,
}

impl Default for Music {
    fn default() -> Self {
        Self {
            on: false,
            asked: false,
            blocked: false,
            ejected: f64::NEG_INFINITY,
            song: 0,
            at: 0.0,
            since: 0.0,
            running: false,
            told: None,
            spoke: false,
            until: None,
            sleep: 0,
            trial: None,
            apart: false,
            kept: None,
            drift: None,
            deck: Vec::new(),
            broken: 0,
            tapes: Vec::new(),
            places: HashMap::new(),
            folder: None,
            looking: None,
            ready: false,
            scroll: Tween::still(0.0),
            held: false,
        }
    }
}

/// What a button on headphones asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicKey {
    Play,
    Pause,
    Next,
    Previous,
}

/// A song for the display of a Bluetooth speaker. The times are seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Heard {
    pub title: String,
    pub maker: String,
    pub place: f64,
    pub length: f64,
    pub plays: bool,
    /// One of the player's own songs, and not a track of Cartigan.
    pub own: bool,
}

pub(crate) fn clock(seconds: f64) -> String {
    let all = seconds.max(0.0) as u64;
    let (hours, minutes, seconds) = (all / 3600, all / 60 % 60, all % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// The song that a spot of a list belongs to.
fn song_of(spot: Spot) -> Option<usize> {
    match spot {
        Spot::Track(song)
        | Spot::Star(song)
        | Spot::Queue(song)
        | Spot::Earlier(song)
        | Spot::Later(song)
        | Spot::FolderTrack(song) => Some(song),
        _ => None,
    }
}

/// The same button on the line of another song.
fn with_song(spot: Spot, song: usize) -> Spot {
    match spot {
        Spot::Star(_) => Spot::Star(song),
        Spot::Queue(_) => Spot::Queue(song),
        Spot::Earlier(_) => Spot::Earlier(song),
        Spot::Later(_) => Spot::Later(song),
        Spot::FolderTrack(_) => Spot::FolderTrack(song),
        _ => Spot::Track(song),
    }
}

// The catalog ------------------------------------------------------------------------------------

impl App {
    /// The songs of the player's folder, or `None` without a folder.
    pub fn set_songs(&mut self, folder: Option<String>, shelf: impl Into<Shelf>, now: f64) {
        let old = std::mem::replace(&mut self.music.tapes, shelf.into().0);
        let tapes = &self.music.tapes;
        self.music.places =
            tapes.iter().enumerate().map(|(at, tape)| (tape.uri.clone(), OWN + at)).collect();
        self.music.folder = folder;
        self.music.looking = None;
        self.music.ready = true;
        // Every song that something points to has another place now, or none.
        let places = &self.music.places;
        let moved = |song: usize| match song.checked_sub(OWN) {
            None => Some(song),
            Some(at) => old.get(at).and_then(|tape| places.get(&tape.uri).copied()),
        };
        let (song, told, trial) = (moved(self.music.song), self.music.told, self.music.trial);
        // A shuffled list keeps its order. If songs came or went, it is dealt again.
        let deck = self.music.deck.iter().filter_map(|song| moved(*song)).collect();
        let kept = self.music.kept.and_then(|(song, at)| Some((moved(song)?, at)));
        let drift = self.music.drift.and_then(moved);
        let spot = song_of(self.spot).map(|song| moved(song).map(|to| with_song(self.spot, to)));
        for piece in std::iter::once(&mut self.piece).chain(&mut self.before) {
            if let Piece::Record(song) = piece {
                *song = moved(*song).unwrap_or(0);
            }
        }
        let told = told.map(|(song, volume)| (moved(song).unwrap_or(usize::MAX), volume));
        (self.music.told, self.music.kept, self.music.drift) = (told, kept, drift);
        self.music.trial = trial.and_then(moved);
        self.music.deck = deck;
        match song {
            Some(song) => self.music.song = song,
            None => (self.music.song, self.music.at, self.music.since) = (0, 0.0, now),
        }
        if let Some(spot) = spot {
            let room = if self.panel == Panel::Music { Spot::Power } else { Spot::MainTrack };
            self.spot = spot.unwrap_or(room);
        }
        let last = self.last_line();
        if self.music.scroll.target() > last {
            self.music.scroll = Tween::still(last);
        }
        self.sync_music(now);
        if matches!(self.panel, Panel::Music | Panel::FolderMusic) {
            self.show(now);
        }
        self.animate(now, 0.05);
    }

    /// Covers that were found since, by the address of the song.
    pub fn set_song_covers(&mut self, covers: &HashMap<String, String>, now: f64) {
        for (uri, cover) in covers {
            let Some(place) = self.music.places.get(uri) else { continue };
            if let Some(tape) = self.music.tapes.get_mut(place - OWN) {
                tape.cover.clone_from(cover);
            }
        }
        self.animate(now, 0.05);
    }

    /// Someone looks for songs and has found this many, or is done without news.
    pub fn songs_looked(&mut self, count: Option<usize>, now: f64) {
        self.music.looking = count;
        self.animate(now, 0.05);
    }

    fn tape(&self, song: usize) -> Option<&Tape> {
        self.music.tapes.get(song.checked_sub(OWN)?)
    }

    /// What is kept about a song.
    fn song_id(&self, song: usize) -> Option<Song> {
        if song < OWN {
            return Some(Song::Score(song));
        }
        self.tape(song).map(|tape| Song::File(tape.uri.clone()))
    }

    /// Where a kept song is now, if its file is still there.
    pub(crate) fn song_place(&self, song: &Song) -> Option<usize> {
        match song {
            Song::Score(track) => (*track < OWN).then_some(*track),
            Song::File(uri) => self.music.places.get(uri).copied(),
        }
    }

    pub(crate) fn song_title(&self, song: usize) -> &str {
        match self.tape(song) {
            Some(tape) => &tape.title,
            None => TRACKS.get(song).copied().unwrap_or("Music"),
        }
    }

    /// Who made it, and for which album.
    pub(crate) fn song_line(&self, song: usize) -> String {
        let Some(tape) = self.tape(song) else { return "Cartigan soundtrack".to_owned() };
        match (tape.artist.is_empty(), tape.album.is_empty()) {
            (false, false) => format!("{} · {}", tape.artist, tape.album),
            (false, true) => tape.artist.clone(),
            (true, false) => tape.album.clone(),
            _ => "Unknown artist".to_owned(),
        }
    }

    fn song_length(&self, song: usize) -> f64 {
        self.tape(song).map_or_else(|| duration(song), |tape| tape.seconds)
    }

    /// Beats in a minute. Nobody counts those of a file.
    pub(crate) fn song_beats(&self) -> f64 {
        if self.music.song < OWN { bpm(self.music.song) } else { 104.0 }
    }

    /// Asks for a cover, small for a line, or large for the deck and the upper screen.
    fn ask_cover(
        &mut self,
        song: usize,
        side: u32,
    ) -> (String, Option<std::sync::Arc<art::Image>>) {
        let start = if side > 400 { "large:song" } else { "song" };
        let (name, source, spare) = match self.tape(song) {
            None => {
                let (name, maker) = (String::new(), String::new());
                (format!("{song}"), Source::Sleeve { track: Some(song), name, maker }, None)
            }
            Some(tape) => {
                let print = Source::Sleeve {
                    track: None,
                    name: if tape.album.is_empty() { &tape.title } else { &tape.album }.clone(),
                    maker: tape.maker().to_owned(),
                };
                let source = match tape.cover.as_str() {
                    "" => print.clone(),
                    "in" => Source::Song { uri: tape.uri.clone(), inside: true },
                    cover => match cover.strip_prefix("in:") {
                        Some(uri) => Source::Song { uri: uri.to_owned(), inside: true },
                        None => Source::Song { uri: cover.to_owned(), inside: false },
                    },
                };
                // The songs of an album share its cover, and get another one when it is found.
                let name = match (&source, tape.album.is_empty()) {
                    (Source::Song { uri, .. }, true) => uri.clone(),
                    (Source::Song { .. }, false) => format!("{}|{}", tape.maker(), tape.album),
                    _ => format!("print|{}|{}|{}", tape.maker(), tape.album, tape.title),
                };
                (name, source, Some(print))
            }
        };
        let key = format!("{start}:{side}:{name}");
        let image = self.art.get(&key, || {
            let spare = spare.filter(|spare| *spare != source);
            (source, spare, (side, side))
        });
        (key, image)
    }
}

// What plays -------------------------------------------------------------------------------------

impl App {
    /// The player turns the music on or off, also for the next time.
    pub(crate) fn start_music(&mut self, on: bool) {
        self.music.on = on;
        self.music.asked = on;
        self.music.blocked = false;
        self.prefs.music_on = on;
        self.music.broken = 0;
        if on && self.prefs.music_volume == 0 {
            self.prefs.music_volume = 65;
        }
    }

    /// Whether nothing else has the speakers: no game, website or other app.
    fn has_speakers(&self) -> bool {
        let busy = matches!(self.view, View::Playing | View::Ritual { .. });
        !busy && !self.hears_page() && !self.absent()
    }

    /// A button on the headphones, or of a Bluetooth remote.
    pub fn music_key(&mut self, key: MusicKey, now: f64) {
        if !self.has_speakers() {
            return;
        }
        match key {
            MusicKey::Play => self.start_music(true),
            MusicKey::Pause => self.start_music(false),
            MusicKey::Next => _ = self.use_song_spot(Spot::Next, now),
            MusicKey::Previous => _ = self.use_song_spot(Spot::Previous, now),
        }
        self.sync_music(now);
        self.save();
        self.animate(now, 0.3);
    }

    /// The song that plays, or that rests until one of those buttons is pressed. `None` while a
    /// game or another app has the speakers.
    pub fn heard(&self, now: f64) -> Option<Heard> {
        let song = self.music.song;
        self.has_speakers().then(|| Heard {
            title: self.song_title(song).to_owned(),
            maker: self.tape(song).map_or("Cartigan", |tape| &tape.artist).to_owned(),
            place: self.music_place(now),
            length: self.song_length(song),
            plays: self.music.running,
            own: song >= OWN,
        })
    }

    /// Another app took the speakers for good, so the music stays off until it is asked for.
    pub fn music_lost(&mut self, now: f64) {
        // Unless it is the game that was just started.
        self.music.blocked = self.music.on && self.view == View::Playing;
        (self.music.on, self.music.asked) = (false, false);
        self.sync_music(now);
        self.animate(now, 0.05);
    }

    /// Something still sounds, so the music gives up for now. `alone` if Android says that no app
    /// plays music or a video. Then it is only the game, which some emulators keep open.
    pub fn music_held(&mut self, alone: bool, now: f64) {
        let game = self.prefs.session.is_some() || now - self.music.ejected < AFTER_GAME;
        // Whoever switched it off a moment ago, or the timer, has the last word.
        self.music.blocked |= game && self.music.on;
        self.music.asked = self.music.blocked && alone;
        self.music.on &= self.music.asked;
        if self.music.asked {
            // The same again, and this time it takes the speakers.
            self.music.told = None;
        }
        self.sync_music(now);
        self.animate(now, 0.05);
    }

    /// Whatever sounded is silent now.
    pub fn music_free(&mut self, now: f64) {
        self.after_game();
        self.sync_music(now);
        self.animate(now, 0.05);
    }

    /// The music may try again if a game was in its way, and nothing else.
    pub(crate) fn after_game(&mut self) {
        if std::mem::take(&mut self.music.blocked) {
            self.music.on = self.prefs.music_on;
        }
    }

    fn shelf_songs(&self, shelf: usize) -> Vec<usize> {
        match shelf {
            0 => (0..OWN).collect(),
            MINE => (OWN..OWN + self.music.tapes.len()).collect(),
            LIST => {
                self.prefs.music_queue.iter().filter_map(|song| self.song_place(song)).collect()
            }
            _ => {
                let stars = &self.prefs.music_stars;
                let mut all: Vec<_> =
                    stars.iter().filter_map(|song| self.song_place(song)).collect();
                all.sort_unstable();
                all
            }
        }
    }

    /// The song outside of folders with music of their own.
    pub(crate) fn main_song(&self) -> usize {
        let night = self.is_night();
        let chosen = self.prefs.track.as_ref().and_then(|song| self.song_place(song));
        let own = || {
            let paper = self.prefs.outfit == Outfit::Papercraft;
            crate::music::TRACKS.iter().position(|song| paper && *song == "Paper Kite")
        };
        chosen.or(self.music.drift).or_else(own).unwrap_or(if night { 5 } else { 3 })
    }

    /// What should play, and whether it is something else than the player's list.
    fn wanted_song(&self) -> (usize, bool) {
        if let Some(song) = self.music.trial {
            return (song, true);
        }
        let own = || self.song_place(self.prefs.folder_tracks.get(&self.folder_key()?)?);
        // The player is about the list, wherever it was opened.
        let open = self.inside && self.panel != Panel::Music;
        match open.then(own).flatten() {
            Some(song) => (song, true),
            None => (self.main_song(), false),
        }
    }

    /// The song that plays, or would.
    pub(crate) fn track(&self) -> usize {
        self.music.song
    }

    pub(crate) fn hears_music(&self) -> bool {
        self.music.running
    }

    /// Seconds into the song, also beyond its end.
    fn ran(&self, now: f64) -> f64 {
        let ran = if self.music.running { (now - self.music.since).max(0.0) } else { 0.0 };
        self.music.at + ran
    }

    /// Seconds into the song.
    pub(crate) fn music_place(&self, now: f64) -> f64 {
        let length = self.song_length(self.music.song);
        if length > 0.0 { self.ran(now).min(length) } else { self.ran(now) }
    }

    pub(crate) fn seek(&mut self, to: f64, now: f64) {
        let length = self.song_length(self.music.song);
        self.music.at = if length > 0.0 { to.clamp(0.0, length) } else { to.max(0.0) };
        self.music.spoke = false;
        self.music.since = now;
        self.touch_state();
        if self.music.running {
            self.tell_music(true, now);
        }
    }

    /// A finger let go of the bar.
    pub(crate) fn seek_share(&mut self, share: f32, now: f64) {
        self.seek(f64::from(share) * self.song_length(self.music.song), now);
    }

    /// The list that songs follow each other in.
    fn playing_list(&self) -> Vec<usize> {
        let list = self.shelf_songs(self.prefs.music_from);
        if list.is_empty() { self.shelf_songs(0) } else { list }
    }

    /// Shuffles the list, with `first` in front if it is in it.
    fn deal(&mut self, mut list: Vec<usize>, first: usize, now: f64) {
        let mut dice = self.random(usize::MAX, now) as u64 | 1;
        for at in (1..list.len()).rev() {
            dice = dice.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
            list.swap(at, (dice >> 33) as usize % (at + 1));
        }
        if let Some(at) = list.iter().position(|song| *song == first) {
            list.swap(0, at);
        }
        self.music.deck = list;
    }

    /// The song after this one or before it. After the last one the list starts over.
    fn song_beside(&mut self, forward: bool, now: f64) -> usize {
        let list = self.playing_list();
        let own = self.main_song();
        let list = if self.prefs.shuffle {
            let sorted = |list: &[usize]| {
                let mut list = list.to_vec();
                list.sort_unstable();
                list
            };
            let over = forward && self.music.deck.last() == Some(&own);
            if over || sorted(&self.music.deck) != sorted(&list) {
                self.deal(list.clone(), own, now);
            }
            &self.music.deck
        } else {
            &list
        };
        let count = list.len();
        let next = match (list.iter().position(|song| *song == own), forward) {
            (Some(at), true) => (at + 1) % count,
            (Some(at), false) => (at + count - 1) % count,
            (None, true) => 0,
            (None, false) => count - 1,
        };
        list[next]
    }

    /// Goes on with another song. `asked` if the player did that.
    fn play_song(&mut self, song: usize, asked: bool, now: f64) {
        if self.prefs.track.is_none() && !asked {
            // The track that goes with the theme stays the first one.
            self.music.drift = Some(song);
        } else {
            self.prefs.track = self.song_id(song);
            self.music.drift = None;
        }
        self.music.kept = None;
        if song == self.music.song && !self.music.apart {
            self.seek(0.0, now);
        }
    }

    /// The song came to its end.
    fn song_over(&mut self, now: f64) {
        if self.music.apart || self.prefs.repeat_one {
            if self.music.song < OWN {
                // The composer starts over without a gap.
                self.music.at = self.ran(now) % duration(self.music.song);
                self.music.since = now;
            } else {
                self.seek(0.0, now);
            }
        } else {
            let next = self.song_beside(true, now);
            self.play_song(next, false, now);
            self.save();
        }
        self.animate(now, 0.3);
    }

    /// Whether the platform talks about the song that should play.
    fn plays_file(&self, uri: &str) -> bool {
        self.music.running && self.tape(self.music.song).is_some_and(|tape| tape.uri == uri)
    }

    /// The platform plays a file, and is at this second of it.
    pub fn song_at(&mut self, uri: &str, at: f64, seconds: f64, now: f64) {
        if !self.plays_file(uri) {
            return;
        }
        self.music.broken = 0;
        (self.music.at, self.music.since) = (at.max(0.0), now);
        self.music.spoke = true;
        let place = self.music.song - OWN;
        if let Some(tape) = self.music.tapes.get_mut(place).filter(|_| seconds > 0.0) {
            tape.seconds = seconds;
        }
        self.touch_state();
    }

    /// The file waits at this second, because another app needs quiet for a moment.
    pub fn song_waits(&mut self, uri: &str, at: f64) {
        if self.plays_file(uri) {
            (self.music.at, self.music.since) = (at.max(0.0), f64::INFINITY);
            self.music.spoke = true;
            self.touch_state();
        }
    }

    pub fn song_ended(&mut self, uri: &str, now: f64) {
        if self.plays_file(uri) {
            self.song_over(now);
            self.sync_music(now);
        }
    }

    /// A file is gone, or it is of a kind that the device doesn't know.
    pub fn song_failed(&mut self, uri: &str, now: f64) {
        if !self.plays_file(uri) {
            return;
        }
        let title = self.song_title(self.music.song).to_owned();
        self.say(format!("Can't play {title}"), now);
        self.music.broken += 1;
        let most = self.playing_list().len().min(BROKEN);
        if self.music.apart || self.prefs.repeat_one || self.music.broken >= most {
            // Only for now. The next start of Cartigan tries again.
            (self.music.on, self.music.asked, self.music.blocked) = (false, false, false);
        } else {
            let next = self.song_beside(true, now);
            self.play_song(next, false, now);
        }
        self.sync_music(now);
        self.animate(now, 0.3);
    }

    /// Lets the platform follow whatever changed what should be heard.
    pub(crate) fn sync_music(&mut self, now: f64) {
        if self.music.until.is_some_and(|until| now >= until) {
            (self.music.on, self.music.blocked) = (false, false);
            self.touch_state();
        }
        // The timer runs on while a game is in the way.
        if !self.music.on && !self.music.blocked {
            (self.music.until, self.music.sleep) = (None, 0);
        }
        if self.music.running && self.song_end().is_some_and(|end| now >= end) {
            self.song_over(now);
        }
        let (song, apart) = self.wanted_song();
        if song != self.music.song {
            let before = (self.music.song, self.music_place(now));
            if apart && !self.music.apart {
                self.music.kept = Some(before);
            }
            let kept = self.music.kept.filter(|(kept, _)| !apart && *kept == song);
            if !apart {
                self.music.kept = None;
            }
            (self.music.song, self.music.at, self.music.since) =
                (song, kept.map_or(0.0, |(_, at)| at), now);
            self.music.spoke = false;
            if self.panel == Panel::Music {
                self.show(now);
            }
            self.touch_state();
        }
        self.music.apart = apart;
        // A game has the speakers for itself.
        // So does a website.
        // The player's own song comes first, and not some other one until the card is read.
        let waits = !self.music.ready && !apart && matches!(self.prefs.track, Some(Song::File(_)));
        let quiet = waits || !self.has_speakers();
        let running = self.music.on && self.prefs.music_volume > 0 && !quiet;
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
        let told = self.music.running.then_some((self.music.song, volume.round() as u32));
        if told == self.music.told && !seek {
            return;
        }
        self.music.told = told;
        let at = self.music_place(now);
        let tune = told.map(|(song, volume)| {
            let volume = volume as f32 / 100.0;
            match self.tape(song) {
                Some(tape) => Play::File { uri: tape.uri.clone(), at, volume },
                None => Play::Score(Tune { track: song, at, volume }),
            }
        });
        self.effects.push(Effect::Music { tune, seek, polite: !self.music.asked });
    }

    /// When the song that plays must be over.
    fn song_end(&self) -> Option<f64> {
        // The length of a file is often only an estimate.
        if self.music.spoke && self.music.song >= OWN {
            return None;
        }
        let length = self.song_length(self.music.song);
        let late = if self.music.song < OWN { 0.0 } else { LATE };
        (length > 0.0).then_some(self.music.since + length - self.music.at + late)
    }

    /// When the music needs attention although nobody does anything.
    pub(crate) fn music_wake(&self, now: f64) -> Option<f64> {
        if self.panel == Panel::Music && self.music.running {
            return Some(now + 0.1);
        }
        let fades = self.music.until.map(|u| if u - now > FADE { u - FADE } else { now + 0.5 });
        let ends = self.song_end().filter(|_| self.music.running).map(|end| end.max(now + 0.02));
        match (fades, ends) {
            (Some(one), Some(other)) => Some(one.min(other)),
            (one, other) => one.or(other),
        }
    }

    /// Minutes that the sleep timer has left.
    fn sleep_left(&self, now: f64) -> Option<u32> {
        self.music.until.map(|until| ((until - now).max(0.0) / 60.0).ceil() as u32)
    }
}

// The pages under the fingers --------------------------------------------------------------------

/// Where the list of the open page is, in units: left, top, width and height.
fn window(app: &App) -> (f32, f32, f32, f32) {
    match app.panel {
        Panel::FolderMusic => (164.0, 55.0, 243.0, 301.0),
        _ if app.music_shelf == MINE => (178.4, 94.0, 227.0, 226.0),
        _ => (178.4, 94.0, 227.0, 258.0),
    }
}

/// The lines of the open page, from the first one to the last one.
fn lines(app: &App) -> Vec<Spot> {
    if app.panel == Panel::Music {
        return app.shelf_songs(app.music_shelf).into_iter().map(Spot::Track).collect();
    }
    // All of Cartigan's, and of the player's own the ones with a heart.
    let own = app.shelf_songs(2).into_iter().filter(|song| *song >= OWN);
    let chosen = app.folder_song().filter(|song| *song >= OWN);
    let mut all: Vec<_> = (0..OWN).chain(own).collect();
    all.extend(chosen.filter(|song| !all.contains(song)));
    std::iter::once(Spot::MainTrack).chain(all.into_iter().map(Spot::FolderTrack)).collect()
}

/// The buttons at the end of a line.
fn line_keys(app: &App, song: usize) -> Vec<Spot> {
    if app.music_shelf == LIST {
        vec![Spot::Queue(song), Spot::Later(song), Spot::Earlier(song)]
    } else {
        vec![Spot::Queue(song), Spot::Star(song)]
    }
}

type Place<'a> = &'a dyn Fn(f32, f32, f32, f32) -> Rect;

/// The lines that are in sight, whole.
fn shown_lines(app: &App, at: Place) -> Vec<(Rect, Spot)> {
    let (left, top, wide, high) = window(app);
    let first = app.music.scroll.at(app.clock);
    let place = |line: usize| at(left, top + (line as f32 - first) * LINE, wide, LINE - 3.0);
    let from = first.max(0.0) as usize;
    let seen = (high / LINE) as usize + 2;
    lines(app)
        .into_iter()
        .enumerate()
        .skip(from)
        .take(seen)
        .map(|(line, spot)| (place(line), spot))
        .collect()
}

/// The bar that shows how far the song is.
pub fn seek_bar(app: &App) -> Rect {
    let (c, x, y) = origin(app);
    Rect::new(x + 21.0 * c, y + 235.0 * c, 133.0 * c, 6.0 * c)
}

/// What a finger does to the bar.
pub(crate) fn grab(app: &App, x: f32, y: f32) -> Option<Action> {
    let bar = seek_bar(app);
    let c = origin(app).0;
    let near = Rect::new(bar.x - 9.0 * c, bar.y - 9.0 * c, bar.w + 18.0 * c, bar.h + 20.0 * c);
    let known = app.song_length(app.track()) > 0.0;
    (known && near.contains(x, y)).then(|| Action::Seek(((x - bar.x) / bar.w).clamp(0.0, 0.999)))
}

pub(crate) fn spots(app: &App, at: Place) -> Vec<(Rect, Spot)> {
    let mut all = Vec::new();
    let (left, top, wide, high) = window(app);
    let area = at(left, top, wide, high);
    let c = area.w / wide;
    let mut put = |rect: Rect, spot: Spot| {
        // A line that is nearly gone can't be pressed.
        let seen = rect.intersect(&area);
        if seen.h > 6.0 * c {
            all.push((seen, spot));
        }
    };
    for (rect, spot) in shown_lines(app, at) {
        let Spot::Track(song) = spot else {
            put(rect, spot);
            continue;
        };
        let keys = line_keys(app, song);
        let side = 28.0 * c;
        put(Rect { w: rect.w - side * keys.len() as f32 - 3.0 * c, ..rect }, spot);
        for (index, key) in keys.into_iter().enumerate() {
            let x = rect.x + rect.w - side * (index + 1) as f32 - 3.0 * c;
            put(Rect::new(x, rect.y + 4.0 * c, side, rect.h - 8.0 * c), key);
        }
    }
    if app.panel == Panel::FolderMusic {
        all.push((at(327.0, 8.0, 82.0, 37.0), Spot::Back));
        return all;
    }
    all.extend([
        (at(262.0, 15.5, 44.0, 32.5), Spot::Volume),
        (at(311.6, 15.5, 33.5, 32.5), Spot::Sleep),
        (at(350.1, 15.5, 59.6, 32.5), Spot::Back),
        (at(18.4, 264.0, 40.0, 40.0), Spot::Previous),
        (at(62.4, 259.0, 50.0, 50.0), Spot::Power),
        (at(116.4, 264.0, 40.0, 40.0), Spot::Next),
        (at(18.4, 318.0, 42.0, 30.0), Spot::Shuffle),
        (at(66.4, 318.0, 42.0, 30.0), Spot::Love),
        (at(114.4, 318.0, 42.0, 30.0), Spot::Repeat),
    ]);
    let mut x = 178.4;
    for (shelf, wide) in [56.0, 57.0, 58.0, 56.0].into_iter().enumerate() {
        all.push((at(x, 60.0, wide, 30.0), Spot::Shelf(shelf)));
        x += wide;
    }
    if app.music_shelf == MINE {
        let empty = app.music.tapes.is_empty();
        let place =
            if empty { at(222.0, 252.0, 140.0, 38.0) } else { at(178.4, 323.0, 227.0, 29.0) };
        if !empty || app.music.looking.is_none() {
            all.push((place, Spot::Songs));
        }
    }
    all
}

impl App {
    /// Opens the player.
    pub(crate) fn open_music(&mut self, now: f64) {
        self.open_room(Panel::Music, Spot::Power, now);
        // The list opens where the music is.
        let song = Spot::Track(self.music.song);
        let line = lines(self).iter().position(|spot| *spot == song);
        let first = line.map_or(0.0, |line| line as f32 - 2.0).clamp(0.0, self.last_line());
        self.music.scroll = Tween::still(first);
        if self.music.folder.is_some() && self.music.looking.is_none() {
            // There may be new files since the last time.
            self.effects.push(Effect::LookForSongs);
        }
    }

    /// Opens the page for the music of a folder.
    pub(crate) fn open_folder_music(&mut self, now: f64) {
        let spot = self.folder_song().map_or(Spot::MainTrack, Spot::FolderTrack);
        self.music.scroll = Tween::still(0.0);
        self.open_room(Panel::FolderMusic, spot, now);
        self.follow_song(now);
    }

    /// The song that the open folder has for itself.
    pub(crate) fn folder_song(&self) -> Option<usize> {
        self.song_place(self.prefs.folder_tracks.get(&self.folder_key()?)?)
    }

    /// How far the list can move, in lines.
    fn last_line(&self) -> f32 {
        let (_, _, _, high) = window(self);
        (lines(self).len() as f32 - (high + 3.0) / LINE).max(0.0)
    }

    /// Brings the chosen line into sight.
    pub(crate) fn follow_song(&mut self, now: f64) {
        let spot = match self.spot {
            Spot::MainTrack => Spot::MainTrack,
            Spot::FolderTrack(song) => Spot::FolderTrack(song),
            other => match song_of(other) {
                Some(song) => Spot::Track(song),
                None => return,
            },
        };
        let Some(line) = lines(self).iter().position(|other| *other == spot) else { return };
        let seen = (window(self).3 + 3.0) / LINE;
        let line = line as f32;
        let to = self.music.scroll.target().clamp((line + 1.0 - seen).max(0.0), line);
        let (to, time) = (to.min(self.last_line()), self.seconds(0.2));
        self.music.scroll.go(now, to, time);
    }

    /// A finger came down. It stops the list.
    pub(crate) fn hold_songs(&mut self, x: f32, y: f32, now: f64) {
        self.music.held = false;
        if matches!(self.panel, Panel::Music | Panel::FolderMusic) {
            let ((c, left, top), place) = (origin(self), window(self));
            let area = Rect::new(left + place.0 * c, top + place.1 * c, place.2 * c, place.3 * c);
            self.music.held = area.contains(x, y);
            if self.music.held {
                self.music.scroll = Tween::still(self.music.scroll.at(now));
            }
        }
    }

    pub(crate) fn drag_songs(&mut self, dy: f32, now: f64, velocity: &mut f32, elapsed: f64) {
        if !self.music.held {
            return;
        }
        let mut rows = -dy / (LINE * origin(self).0);
        if elapsed > 0.0 {
            *velocity = *velocity * 0.4 + 0.6 * rows / elapsed as f32;
        }
        let (from, limit) = (self.music.scroll.at(now), self.last_line());
        // Beyond the end it follows the finger only a little.
        if from + rows < 0.0 || from + rows > limit {
            rows *= 0.35;
        }
        self.music.scroll = Tween::still((from + rows).clamp(-0.5, limit + 0.5));
        self.animate(now, 0.02);
    }

    /// The finger let go, and the list rolls on.
    pub(crate) fn fling_songs(&mut self, velocity: f32, now: f64) {
        if !std::mem::take(&mut self.music.held) {
            return;
        }
        let (from, limit) = (self.music.scroll.at(now), self.last_line());
        let to = (from + velocity * 0.8 / 3.0).clamp(0.0, limit);
        if (to - from).abs() > 0.001 {
            self.music.scroll.go(now, to, 0.8);
            self.animate(now, 0.82);
        }
    }

    /// Goes through the lines, also those out of sight. Returns whether that did it.
    pub(crate) fn walk_songs(&mut self, button: Button, now: f64) -> bool {
        let all = lines(self);
        let down = button == Button::Down;
        let to = match (self.spot, button) {
            (Spot::Shelf(_), Button::Down) => {
                // To the song that plays, if it is in sight.
                let first = self.music.scroll.at(now).max(0.0).ceil() as usize;
                let seen = (window(self).3 / LINE) as usize;
                let own = Spot::Track(self.music.song);
                let near = all.iter().skip(first).take(seen);
                near.clone().find(|spot| **spot == own).or(all.get(first)).copied()
            }
            (Spot::Track(_), Button::Left) => Some(Spot::Power),
            (Spot::Previous | Spot::Power | Spot::Next, Button::Up) => {
                Some(Spot::Shelf(self.music_shelf))
            }
            (spot, Button::Up | Button::Down) => {
                let line = match spot {
                    Spot::MainTrack | Spot::FolderTrack(_) => spot,
                    other => match song_of(other) {
                        Some(song) => Spot::Track(song),
                        None => return false,
                    },
                };
                let line = all.iter().position(|other| *other == line);
                let next = line.and_then(|at| if down { Some(at + 1) } else { at.checked_sub(1) });
                match next.and_then(|at| all.get(at)) {
                    Some(line) => Some(song_of(*line).map_or(*line, |song| match spot {
                        Spot::MainTrack => Spot::FolderTrack(song),
                        _ => with_song(spot, song),
                    })),
                    None if self.panel == Panel::FolderMusic => (!down).then_some(Spot::Back),
                    None if down => (self.music_shelf == MINE).then_some(Spot::Songs),
                    None => Some(Spot::Shelf(self.music_shelf)),
                }
            }
            _ => return false,
        };
        self.step_to(to, now);
        true
    }

    fn step_to(&mut self, to: Option<Spot>, now: f64) {
        match to {
            Some(spot) => {
                self.spot = spot;
                self.follow_spot(now);
                self.sound(Sound::Move);
            }
            None => self.sound(Sound::Edge),
        }
    }

    /// L2 and R2: another place in the song, or in the list if a line of it is chosen.
    fn leap(&mut self, forward: bool, now: f64) {
        let Some(song) = song_of(self.spot) else {
            let to = self.music_place(now) + if forward { 10.0 } else { -10.0 };
            self.seek(to, now);
            return self.sound(Sound::Move);
        };
        let all = self.shelf_songs(self.music_shelf);
        let Some(at) = all.iter().position(|other| *other == song) else { return };
        let maker = |at: usize| self.tape(all[at]).map(|tape| tape.maker().to_lowercase());
        let to = if self.music_shelf == MINE {
            // To the next artist, or to the first song of this one and then the one before.
            let own = maker(at);
            if forward {
                (at..all.len()).find(|other| maker(*other) != own)
            } else {
                let before = at.checked_sub(1).map(maker);
                before.and_then(|group| (0..at).find(|other| maker(*other) == group))
            }
        } else if forward {
            (at + 1 < all.len()).then(|| (at + 5).min(all.len() - 1))
        } else {
            (at > 0).then(|| at.saturating_sub(5))
        };
        let spot = to.map(|to| with_song(self.spot, all[to]));
        self.step_to(spot, now);
    }

    /// Buttons that do something of their own in the player. Returns whether that was one.
    pub(crate) fn music_button(&mut self, button: Button, now: f64) -> bool {
        match button {
            Button::L1 => self.use_spot_from_afar(Spot::Previous, now),
            Button::R1 => self.use_spot_from_afar(Spot::Next, now),
            Button::Start => self.use_spot_from_afar(Spot::Power, now),
            Button::L2 | Button::R2 => self.leap(button == Button::R2, now),
            Button::X | Button::Y => {
                let song = song_of(self.spot).unwrap_or(self.music.song);
                let spot = if button == Button::X { Spot::Star(song) } else { Spot::Queue(song) };
                self.use_spot_from_afar(spot, now);
            }
            Button::Up | Button::Down | Button::Left | Button::Right => {
                return self.walk_songs(button, now);
            }
            _ => return false,
        }
        true
    }

    /// Uses a spot and stays on the one that is chosen.
    fn use_spot_from_afar(&mut self, spot: Spot, now: f64) {
        let stay = self.spot;
        self.use_spot(spot, now);
        if self.panel == Panel::Music && rooms::spots(self).iter().any(|(_, spot)| *spot == stay) {
            self.spot = stay;
        }
    }

    fn toggle_star(&mut self, song: usize) {
        let Some(id) = self.song_id(song) else { return };
        if !self.prefs.music_stars.remove(&id) {
            self.prefs.music_stars.insert(id);
        }
    }

    /// Does what a spot of the two pages says. Returns whether the page is still open.
    pub(crate) fn use_song_spot(&mut self, spot: Spot, now: f64) -> bool {
        match spot {
            Spot::Volume => {
                let at = MUSIC_VOLUMES.iter().position(|v| *v == self.prefs.music_volume);
                let next = at.map_or(4, |at| (at + 1) % MUSIC_VOLUMES.len());
                self.prefs.music_volume = MUSIC_VOLUMES[next];
            }
            Spot::Sleep => {
                let next = (self.music.sleep + 1) % SLEEPS.len();
                let minutes = SLEEPS[next];
                if minutes > 0 {
                    self.start_music(true);
                }
                self.music.sleep = next;
                self.music.until = (minutes > 0).then(|| now + 60.0 * f64::from(minutes));
                match minutes {
                    0 => self.say("The sleep timer is off", now),
                    _ => self.say(format!("Music fades out in {minutes} minutes"), now),
                }
            }
            Spot::Power => {
                let on = !(self.music.on && self.prefs.music_volume > 0);
                self.start_music(on);
            }
            Spot::Previous | Spot::Next => {
                if spot == Spot::Previous && self.music_place(now) > AGAIN {
                    self.seek(0.0, now);
                } else {
                    let next = self.song_beside(spot == Spot::Next, now);
                    self.play_song(next, true, now);
                }
                self.start_music(true);
            }
            Spot::Shuffle => {
                self.prefs.shuffle = !self.prefs.shuffle;
                self.music.deck.clear();
            }
            Spot::Repeat => {
                self.prefs.repeat_one = !self.prefs.repeat_one;
            }
            Spot::Track(song) => {
                self.prefs.music_from = self.music_shelf;
                // The song that plays pauses, and goes on from there.
                let pauses = song == self.music.song && self.music.running;
                if song == self.music.song {
                    self.prefs.track = self.song_id(song);
                } else {
                    self.play_song(song, true, now);
                }
                self.start_music(!pauses);
            }
            Spot::Shelf(shelf) => {
                if shelf != self.music_shelf {
                    self.music_shelf = shelf;
                    self.music.scroll = Tween::still(0.0);
                }
            }
            Spot::Love => self.toggle_star(self.music.song),
            Spot::Star(song) => self.toggle_star(song),
            Spot::Queue(song) => {
                let Some(id) = self.song_id(song) else { return true };
                let queue = &mut self.prefs.music_queue;
                let at = queue.iter().position(|other| *other == id);
                match at {
                    Some(at) => {
                        queue.remove(at);
                    }
                    None => queue.push(id),
                }
                // A line shows it by itself.
                if !lines(self).contains(&Spot::Track(song)) {
                    let text = ["Added to the playlist", "Removed from the playlist"];
                    self.say(text[usize::from(at.is_some())], now);
                }
            }
            Spot::Earlier(song) | Spot::Later(song) => {
                let list = self.shelf_songs(LIST);
                let Some(at) = list.iter().position(|other| *other == song) else { return true };
                let to = if matches!(spot, Spot::Later(_)) { at + 1 } else { at.wrapping_sub(1) };
                let pair = [Some(song), list.get(to).copied()].map(|song| {
                    let id = self.song_id(song?)?;
                    self.prefs.music_queue.iter().position(|other| *other == id)
                });
                match pair {
                    [Some(one), Some(other)] => self.prefs.music_queue.swap(one, other),
                    _ => self.sound(Sound::Edge),
                }
            }
            Spot::Songs => self.effects.push(Effect::PickSongs),
            Spot::MainTrack | Spot::FolderTrack(_) => {
                if let Some(key) = self.folder_key() {
                    let song = song_of(spot).and_then(|song| self.song_id(song));
                    match song {
                        Some(song) => self.prefs.folder_tracks.insert(key, song),
                        None => self.prefs.folder_tracks.remove(&key),
                    };
                }
                self.close_panel(now);
                self.say("Folder music saved", now);
                return false;
            }
            _ => {}
        }
        true
    }
}

// Drawing ----------------------------------------------------------------------------------------

/// A cover, or its place until it is there.
fn cover(
    app: &mut App,
    p: &mut Painter,
    song: usize,
    rect: Rect,
    round: f32,
    (side, shown): (u32, f32),
) {
    let (key, image) = app.ask_cover(song, side);
    if !p.art(&key, image.as_ref(), rect, round, shown) {
        p.fill(rect, round, Color::hex(0x7f95a8).alpha(0.35 * shown));
    }
}

/// Two bars for a pause.
pub(crate) fn pause(p: &mut Painter, (x, y): (f32, f32), c: f32, ink: Color) {
    for side in [-1.0, 1.0] {
        let (w, h) = (5.0 * c, 17.0 * c);
        p.fill(Rect::new(x + side * 5.0 * c - w / 2.0, y - h / 2.0, w, h), 1.8 * c, ink);
    }
}

/// A loop with an arrow, and a 1 in it if only one song repeats.
fn repeat(p: &mut Painter, (x, y): (f32, f32), c: f32, ink: Color, face: Color, one: bool) {
    const STRIPS: usize = 16;
    let high = if one { 13.6 } else { 11.6 } * c;
    let ring = Rect::new(x - 8.5 * c, y - high / 2.0, 17.0 * c, high);
    p.stroke(ring, 4.6 * c, 1.7 * c, ink);
    for (way, top) in [(1.0, ring.y + 0.85 * c), (-1.0, ring.y + ring.h - 0.85 * c)] {
        // Room for the arrow, and its head out of thinner and thinner strips.
        let gap = Rect::new(x + way * 1.5 * c - 3.2 * c, top - 1.8 * c, 6.4 * c, 3.6 * c);
        p.fill(gap, 0.0, face);
        for strip in 0..STRIPS {
            let part = strip as f32 / STRIPS as f32;
            let high = if one { 4.6 } else { 6.0 } * c * (1.0 - part);
            let left = x + way * (-1.2 + 4.8 * part) * c;
            let wide = 0.5 * c;
            p.fill(Rect::new(left - wide / 2.0, top - high / 2.0, wide, high), 0.0, ink);
        }
    }
    if one {
        let middle = Rect::new(x - 5.0 * c, y - 5.0 * c, 10.0 * c, 10.0 * c);
        p.text_fit(7.4 * c, middle, Center, ink, "1");
    }
}

/// Three bars that dance while a song plays.
fn bars(p: &mut Painter, (x, y): (f32, f32), c: f32, ink: Color, now: f64) {
    for (index, speed) in [2.3, 3.1, 2.7].into_iter().enumerate() {
        let wave = (now * speed * 2.0 + index as f64).sin() as f32;
        let high = (8.0 + 5.0 * wave) * c;
        let left = x + (index as f32 * 4.6 - 6.2) * c;
        p.fill(Rect::new(left, y + 6.5 * c - high, 3.2 * c, high), 1.5 * c, ink);
    }
}

fn panel(p: &mut Painter, desk: &Desk, rect: Rect) {
    let (t, c) = (desk.t, desk.c);
    hub::card(p, t, c, rect, 1.0);
}

/// The list of the open page, with a mark at its side that says where it is.
fn list(app: &mut App, p: &mut Painter, desk: &Desk, at: Place, now: f64) {
    let (t, c) = (desk.t, desk.c);
    let (left, top, wide, high) = window(app);
    let area = at(left, top, wide, high);
    let before = p.clip(area.inset(-0.6 * c));
    let folder = app.panel == Panel::FolderMusic;
    let saved = app.folder_song();
    for (rect, spot) in shown_lines(app, at) {
        let song = song_of(spot).unwrap_or_else(|| app.main_song());
        let chosen = desk.spot == spot;
        let current = if folder {
            spot == saved.map_or(Spot::MainTrack, Spot::FolderTrack)
        } else {
            song == app.track()
        };
        let round = 11.0 * c;
        if current {
            p.fill(rect, round, t.row.mix(t.accent, 0.16));
        }
        let near = desk.near(spot);
        hub::lit(p, t, c, rect, round, near);
        let (ink, quiet) = (t.ink, t.quiet(near));
        let side = 32.0 * c;
        let art = Rect::new(rect.x + 4.0 * c, rect.y + 4.0 * c, side, side);
        cover(app, p, song, art, 6.0 * c, (128, 1.0));
        if song == app.track() && app.hears_music() && (!folder || chosen) {
            p.fill(art, 6.0 * c, Color::BLACK.alpha(0.46));
            bars(p, art.center(), c, Color::WHITE, now);
        }
        let keys = if folder { Vec::new() } else { line_keys(app, song) };
        let end = if folder { 30.0 } else { 28.0 * keys.len() as f32 + 6.0 };
        let text = Rect::new(rect.x + 43.0 * c, rect.y, rect.w - (43.0 + end) * c, rect.h);
        let (title, line) = if spot == Spot::MainTrack {
            ("Main music".to_owned(), "Whatever plays everywhere else".to_owned())
        } else {
            let length = app.song_length(song);
            let maker = app.tape(song).map(|tape| tape.artist.as_str()).unwrap_or_default();
            let time = if length > 0.0 { clock(length) } else { String::new() };
            let apart = if maker.is_empty() || time.is_empty() { "" } else { " · " };
            (app.song_title(song).to_owned(), format!("{time}{apart}{maker}"))
        };
        let upper = Rect::new(text.x, text.y + 5.0 * c, text.w, 16.0 * c);
        p.text_fit(12.4 * c, upper, Left, ink, &title);
        let lower = Rect::new(text.x, text.y + 21.5 * c, text.w, 13.0 * c);
        p.quiet_fit(9.8 * c, lower, Left, quiet, &line);
        if folder && current {
            let mark = Rect::new(rect.x + rect.w - 28.0 * c, rect.y, 22.0 * c, rect.h);
            desk.icon(p, mark, &data::LINE_CHECK, 14.0, ink);
        }
        for (index, key) in keys.into_iter().enumerate() {
            let x = rect.x + rect.w - (28.0 * (index + 1) as f32 + 3.0) * c;
            let place = Rect::new(x, rect.y + 6.0 * c, 28.0 * c, 28.0 * c);
            line_key(app, p, desk, place, key, near);
        }
    }
    p.unclip(before);
    let (last, all) = (app.last_line(), lines(app).len() as f32);
    if last > 0.0 {
        let long = (high * (all - last) / all).max(22.0);
        let part = (app.music.scroll.at(now) / last).clamp(0.0, 1.0);
        let mark = at(left + wide + 0.8, top + (high - long) * part, 2.2, long);
        p.fill(mark, 1.1 * c, t.ink.alpha(0.28));
    }
}

/// A heart, a plus or an arrow at the end of a line.
fn line_key(app: &App, p: &mut Painter, desk: &Desk, rect: Rect, spot: Spot, on_line: f32) {
    let (t, c) = (desk.t, desk.c);
    let Some(id) = song_of(spot).and_then(|song| app.song_id(song)) else { return };
    let near = desk.near(spot);
    hub::lit(p, t, c, rect, 9.0 * c, near);
    // Its line is as bright as the key itself.
    let bright = near.max(on_line);
    let ink = t.quiet(bright);
    let icon = match spot {
        Spot::Star(_) if app.prefs.music_stars.contains(&id) => {
            return heart(p, rect.center(), c, HEART);
        }
        Spot::Star(_) => &data::LINE_HEART,
        Spot::Earlier(_) => &data::LINE_UP,
        Spot::Later(_) => &data::LINE_DOWN,
        _ if app.music_shelf == LIST => &data::LINE_REMOVE,
        _ if app.prefs.music_queue.contains(&id) => {
            let ink = t.accent;
            return desk.icon(p, rect, &data::LINE_CHECK, 16.0, ink);
        }
        _ => &data::LINE_PLUS,
    };
    desk.icon(p, rect, icon, 16.0, ink);
}

fn heart(p: &mut Painter, (x, y): (f32, f32), c: f32, ink: Color) {
    let half = 7.4 * c;
    p.icon(&data::POCKET_FAVORITE, Rect::new(x - half, y - half, 2.0 * half, 2.0 * half), ink);
}

/// The player: the song and its buttons on the left, and the shelves on the right.
pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    let (t, c) = (desk.t, desk.c);
    let at =
        |left: f32, top: f32, w: f32, h: f32| Rect::new(x + left * c, y + top * c, w * c, h * c);
    p.text(16.0 * c, x + 8.4 * c, y + 37.0 * c, Left, t.ink, "Music");
    panel(p, desk, at(8.4, 56.0, 158.0, 300.0));
    panel(p, desk, at(174.0, 56.0, 235.7, 300.0));
    let (song, on) = (app.track(), app.hears_music());
    let art = at(27.4, 66.0, 120.0, 120.0);
    p.soft(art.offset(0.0, 3.0 * c), 10.0 * c, 7.0 * c, Color::BLACK.alpha(0.24));
    cover(app, p, song, art, 10.0 * c, (400, 1.0));
    // The one before melts away. One text goes before the other comes, so both can be read.
    let time = ((now - app.changed) / 0.32).clamp(0.0, 1.0) as f32;
    let before = match (app.before, app.piece) {
        (Some(Piece::Record(old)), Piece::Record(_)) if time < 1.0 && old != song => Some(old),
        _ => None,
    };
    if let Some(old) = before {
        cover(app, p, old, art, 10.0 * c, (400, 1.0 - ease_in_out(time)));
    }
    let come = if before.is_some() { phase(time, 0.45, 1.0) } else { 1.0 };
    let texts = before.map(|old| (old, 1.0 - phase(time, 0.0, 0.45)));
    for (song, shown) in texts.into_iter().chain([(song, come)]).filter(|text| text.1 > 0.0) {
        let title = app.song_title(song);
        let long = p.fonts.width((14.5 * c).round(), title) > 142.0 * c;
        let size = if long { 12.0 } else { 14.5 };
        let (ink, muted) = (t.ink.alpha(shown), t.muted.alpha(shown));
        p.text_fit(size * c, at(16.4, 191.0, 142.0, 19.0), Center, ink, title);
        p.quiet_fit(10.4 * c, at(16.4, 210.5, 142.0, 14.0), Center, muted, &app.song_line(song));
    }
    progress(app, p, desk, now);
    list(app, p, desk, &at, now);
    // The mark glides to the open list.
    let open = app.music_shelf as f32;
    if app.shelf_mark.target().to_bits() != open.to_bits() {
        let time = app.seconds(0.3);
        app.shelf_mark.go(now, open, time);
    }
    if let Some((first, _)) = spots.iter().find(|(_, spot)| *spot == Spot::Shelf(0)) {
        let tab = first.offset(first.w * app.shelf_mark.at(now), 0.0).inset(1.6 * c);
        hub::light(p, t, c, tab, 9.0 * c, desk.near(Spot::Shelf(app.music_shelf)));
        hub::glass(p, c, tab, 9.0 * c, t.accent, 0.0);
    }
    for (rect, spot) in spots {
        key(app, p, desk, *rect, *spot, on, now);
    }
    shelf_text(app, p, desk, &at);
}

/// One of the buttons around the list.
fn key(app: &App, p: &mut Painter, desk: &Desk, rect: Rect, spot: Spot, on: bool, now: f64) {
    let (t, c) = (desk.t, desk.c);
    let face = |on: bool| if on { t.accent } else { t.row.mix(t.edge, 0.16) };
    match spot {
        Spot::Back => desk.back(p, rect),
        Spot::Volume => {
            let ink = desk.key(p, rect, spot, false);
            let text = match app.prefs.music_volume {
                0 => "Muted".to_owned(),
                volume => format!("{volume}%"),
            };
            p.text_fit(11.6 * c, rect.inset(2.0 * c), Center, ink, &text);
        }
        Spot::Sleep => {
            let ink = desk.key(p, rect, spot, app.music.until.is_some());
            match app.sleep_left(now) {
                Some(left) => {
                    p.text_fit(11.6 * c, rect.inset(2.0 * c), Center, ink, &format!("{left}m"));
                }
                None => desk.icon(p, rect, &data::LINE_SLEEP, 18.0, ink),
            }
        }
        Spot::Power => {
            let ink = desk.key(p, rect, spot, true);
            if on {
                pause(p, rect.center(), c, ink);
            } else {
                desk.icon(p, rect.offset(1.0 * c, 0.0), &data::LINE_GO, 25.0, ink);
            }
        }
        Spot::Previous | Spot::Next => {
            let ink = desk.key(p, rect, spot, false);
            let back = spot == Spot::Previous;
            let icon = if back { &data::LINE_PREVIOUS } else { &data::LINE_FORWARD };
            desk.icon(p, rect, icon, 19.0, ink);
        }
        Spot::Shuffle => {
            let ink = desk.key(p, rect, spot, app.prefs.shuffle);
            desk.icon(p, rect, &data::LINE_SHUFFLE, 17.0, ink);
        }
        Spot::Repeat => {
            let one = app.prefs.repeat_one;
            let ink = desk.key(p, rect, spot, one);
            repeat(p, rect.center(), c, ink, face(one), one);
        }
        Spot::Love => {
            let ink = desk.key(p, rect, spot, false);
            let id = app.song_id(app.track());
            if id.is_some_and(|id| app.prefs.music_stars.contains(&id)) {
                heart(p, rect.center(), c, HEART);
            } else {
                desk.icon(p, rect, &data::LINE_HEART, 17.0, ink);
            }
        }
        Spot::Shelf(shelf) => {
            let inside = rect.inset(1.6 * c);
            let away = (app.shelf_mark.at(now) - shelf as f32).abs().min(1.0);
            let ink = t.on_accent.mix(t.ink.alpha(0.85), away);
            p.text_fit(10.4 * c, inside.inset(1.0 * c), Center, ink, SHELVES[shelf]);
        }
        Spot::Songs if app.music.tapes.is_empty() => {
            let ink = desk.key(p, rect, spot, true);
            p.text_fit(12.4 * c, rect.inset(4.0 * c), Center, ink, "Choose a folder");
        }
        Spot::Songs => {
            let ink = desk.key(p, rect, spot, false);
            let inside = rect.inset(1.0 * c);
            let icon = Rect::new(inside.x + 6.0 * c, inside.y, 18.0 * c, inside.h);
            desk.icon(p, icon, &data::LINE_FOLDER, 15.0, ink);
            let change = Rect::new(inside.x + inside.w - 56.0 * c, inside.y, 48.0 * c, inside.h);
            p.text_fit(10.6 * c, change, Right, ink, "Change");
            let count = app.music.looking.unwrap_or(0).max(app.music.tapes.len());
            let name = app.music.folder.as_deref().unwrap_or("Music");
            let songs = if count == 1 { "song" } else { "songs" };
            let line =
                Rect::new(icon.x + 23.0 * c, inside.y, change.x - icon.x - 27.0 * c, inside.h);
            p.quiet_fit(10.4 * c, line, Left, t.muted, &format!("{name} · {count} {songs}"));
        }
        _ => {}
    }
}

/// How far the song is, and under a finger how far it would be.
fn progress(app: &App, p: &mut Painter, desk: &Desk, now: f64) {
    let (t, c) = (desk.t, desk.c);
    let (bar, long) = (seek_bar(app).offset(0.0, desk.lift), app.song_length(app.track()));
    let held = app.seeks();
    let place = held.map_or_else(|| app.music_place(now), |share| f64::from(share) * long);
    let share = if long > 0.0 { (place / long) as f32 } else { 0.0 };
    let half = if held.is_some() { 7.5 } else { 5.5 } * c;
    let reach = bar.x + half + (bar.w - 2.0 * half) * share.clamp(0.0, 1.0);
    hub::tube(p, t, c, bar, (reach - bar.x) / bar.w, t.accent);
    let knob = Rect::new(reach - half, bar.center().1 - half, 2.0 * half, 2.0 * half);
    p.soft(knob.offset(0.0, c), half, 2.4 * c, SHADOW.alpha(0.3));
    p.gradient(knob, half, t.accent.mix(Color::WHITE, 0.24), t.accent);
    let line = Rect::new(bar.x, bar.y + 8.0 * c, bar.w, 13.0 * c);
    p.quiet_fit(9.6 * c, line, Left, t.muted, &clock(place));
    if long > 0.0 {
        p.quiet_fit(9.6 * c, line, Right, t.muted, &clock(long));
    }
}

/// What an empty shelf is for.
fn shelf_text(app: &App, p: &mut Painter, desk: &Desk, at: Place) {
    if !app.shelf_songs(app.music_shelf).is_empty() {
        return;
    }
    let (t, c) = (desk.t, desk.c);
    let own = format!("No songs in {}", app.music.folder.as_deref().unwrap_or_default());
    let found = app.music.looking.map(|count| format!("{count} found so far")).unwrap_or_default();
    let (icon, title, text) = match (app.music_shelf, &app.music.folder) {
        (MINE, _) if app.music.looking.is_some() => {
            (&data::LINE_SEARCH, "Looking for songs", found.as_str())
        }
        (MINE, Some(_)) => {
            (&data::LINE_FOLDER, own.as_str(), "MP3, FLAC, M4A, OGG, Opus and WAV files work.")
        }
        (MINE, None) => (
            &data::LINE_MUSIC,
            "Play your own music",
            "Choose the folder with your songs. Covers that are missing are looked up online.",
        ),
        (LIST, _) => {
            (&data::LINE_PLAYLIST, "Your playlist is empty", "Press Y on a song, or tap its plus.")
        }
        _ => (&data::LINE_HEART, "No favorites yet", "Press X on a song, or tap its heart."),
    };
    let place = at(186.0, 124.0, 212.0, 0.0);
    hub::empty(p, t, c, (place.center().0, place.y, place.w), (icon, title, text));
}

/// The music of one folder.
pub(crate) fn draw_folder(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    let (t, c) = (desk.t, desk.c);
    let (w, h) = p.size;
    let at =
        |left: f32, top: f32, w: f32, h: f32| Rect::new(x + left * c, y + top * c, w * c, h * c);
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.panel);
    p.text(15.5 * c, x + 8.4 * c, y + 32.0 * c, Left, t.ink, "Folder music");
    p.gradient(at(8.0, 52.0, 147.0, 304.0), 14.0 * c, PASS_TOP.mix(Color::BLACK, 0.12), PASS_LOW);
    let song = song_of(desk.spot).unwrap_or_else(|| app.main_song());
    let line = |top: f32, high: f32| at(16.0, top, 131.0, high);
    let folder = app.filter_label(app.filter);
    p.text_fit(12.0 * c, line(78.0, 18.0), Center, Color::WHITE, &folder);
    let art = at(23.5, 108.0, 116.0, 116.0);
    p.soft(art.offset(0.0, 3.0 * c), 10.0 * c, 7.0 * c, Color::BLACK.alpha(0.35));
    cover(app, p, song, art, 10.0 * c, (400, 1.0));
    p.text_fit(14.0 * c, line(236.0, 20.0), Center, Color::WHITE, app.song_title(song));
    let soft = Color::hex(0xd2faf1);
    p.quiet_fit(10.4 * c, line(255.0, 15.0), Center, soft, &app.song_line(song));
    let hint = match (app.hears_music(), desk.spot) {
        (_, Spot::Back) => "Back without saving",
        (true, _) => "A saves it for this folder",
        _ => "Music is off, A saves",
    };
    p.text_fit(10.4 * c, line(292.0, 16.0), Center, soft, hint);
    if !app.music.tapes.is_empty() {
        p.quiet_fit(9.4 * c, line(312.0, 13.0), Center, soft, "Your songs with a heart");
        p.quiet_fit(9.4 * c, line(324.0, 13.0), Center, soft, "are in this list too");
    }
    list(app, p, desk, &at, now);
    for (rect, spot) in spots.iter().filter(|(_, spot)| *spot == Spot::Back) {
        let _ = spot;
        desk.back(p, *rect);
    }
}

/// The front of a record on the upper screen, its label, and the color of its spine.
/// The large picture has only one place, so a record that `leaves` goes without it.
pub(crate) fn sleeve(
    app: &mut App,
    p: &mut Painter,
    song: usize,
    leaves: bool,
) -> (Paint, Paint, Color) {
    let (key, small) = app.ask_cover(song, 400);
    let large = if leaves { None } else { app.ask_cover(song, 768).1 };
    let plain = Paint::Fill(Color::hex(0x5b7186), Color::hex(0x3b4d5f), 2.5);
    let tint = small.as_ref().or(large.as_ref()).map_or(Color::hex(0x5b7186), |image| image.tint);
    let few = p.art_paint(&key, small.as_ref(), 1.0, 2.5).unwrap_or(plain);
    let front = p.picture(SLOT, large.as_ref()).map_or(few, |slot| Paint::Slot(slot, 2.5));
    (front, p.art_paint(&key, small.as_ref(), 1.0, 1e3).unwrap_or(plain), tint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    fn tape(artist: &str, album: &str, number: u32) -> Tape {
        Tape {
            uri: format!("{artist}/{album}/{number}"),
            title: format!("{album} {number}"),
            artist: artist.into(),
            album: album.into(),
            number,
            seconds: 100.0,
            ..Tape::default()
        }
    }

    /// Two albums in the wrong order.
    fn shelf() -> Vec<Tape> {
        let mut all: Vec<_> = (1..=3).map(|number| tape("Zoe", "Waves", number)).collect();
        all.extend((1..=9).rev().map(|number| tape("Abe", "Trees", number)));
        all
    }

    fn player(prefs: Prefs) -> App {
        let mut app = App::new(prefs, Fonts::new(None));
        app.set_songs(Some("Music".into()), shelf(), 0.0);
        app.open_music(0.5);
        app.tick(1.0);
        app.take_effects();
        app
    }

    /// What the platform was told to play last.
    fn heard(app: &mut App) -> Option<Play> {
        let effects = app.take_effects().into_iter();
        let mut tunes = effects.filter_map(|effect| match effect {
            Effect::Music { tune, .. } => Some(tune),
            _ => None,
        });
        tunes.next_back().flatten()
    }

    fn uri(play: Option<Play>) -> String {
        match play {
            Some(Play::File { uri, .. }) => uri,
            other => format!("{other:?}"),
        }
    }

    #[test]
    fn the_sleep_timer_goes_on_while_a_game_is_in_the_way() {
        // Five minutes from here. The game comes out before that, or after it.
        for (out, plays) in [(200.0, true), (400.0, false)] {
            let mut app = player(Prefs::default());
            app.use_spot(Spot::Sleep, 2.0);
            app.tick(3.0);
            app.prefs.session = Some(crate::prefs::Session::default());
            app.music_held(false, 100.0);
            assert_eq!((heard(&mut app), app.sleep_left(100.0)), (None, Some(4)));
            app.tick(out - 1.0);
            assert_eq!(app.music.until.is_some(), plays, "nothing wakes for a timer that is over");
            app.after_game();
            app.tick(out);
            assert_eq!(heard(&mut app).is_some(), plays, "out at {out}");
            app.tick(420.0);
            // Android's word for it can come after that.
            app.music_held(true, 420.1);
            app.music_free(430.0);
            assert_eq!((heard(&mut app), app.music.on), (None, false), "the time is over");
        }
    }

    #[test]
    fn a_file_plays_to_its_real_end_and_waits_for_other_apps() {
        let mut app = player(Prefs::default());
        app.use_spot(Spot::Shelf(MINE), 2.0);
        app.use_spot(Spot::Track(OWN), 2.0);
        app.tick(2.0);
        let own = app.music.tapes[0].uri.clone();
        app.song_at(&own, 0.0, 100.0, 2.0);
        app.tick(160.0);
        assert_eq!(app.track(), OWN, "it is longer than it said");
        app.song_waits(&own, 130.0);
        assert_eq!(app.ran(1000.0), 130.0);
        app.song_at(&own, 130.0, 170.0, 1000.0);
        assert_eq!(app.ran(1005.0), 135.0);
        app.song_ended(&own, 1040.0);
        assert_eq!(app.track(), OWN + 1);
    }

    #[test]
    fn a_bad_row_and_news_about_covers_leave_the_rest_alone() {
        let rows = r#"[{"uri": "a", "title": "A", "number": -5}, 3, {"uri": "b", "title": "B"}]"#;
        assert_eq!(Shelf::read(rows).0.len(), 1);
        let mut app = player(Prefs { shuffle: true, ..Prefs::default() });
        app.use_song_spot(Spot::Track(OWN), 2.0);
        app.use_song_spot(Spot::Next, 3.0);
        let deck = app.music.deck.clone();
        assert!(!deck.is_empty());
        app.set_songs(Some("Music".into()), shelf(), 4.0);
        assert_eq!(app.music.deck, deck);
        let own = app.music.tapes[2].uri.clone();
        app.set_song_covers(
            &HashMap::from([(own, "file:c".into()), ("gone".into(), "d".into())]),
            5.0,
        );
        assert_eq!(app.music.tapes[2].cover, "file:c");
    }

    #[test]
    fn one_song_with_a_cover_is_enough_for_its_album() {
        let mut songs = shelf();
        songs[1].cover = "in".into();
        songs[3].album = String::new();
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.set_songs(Some("Music".into()), songs, 0.0);
        let cover = |uri: &str| {
            let tape = app.music.tapes.iter().find(|tape| tape.uri == uri).expect("a song");
            tape.cover.clone()
        };
        assert_eq!(cover("Zoe/Waves/1"), "in:Zoe/Waves/2");
        assert_eq!(cover("Zoe/Waves/2"), "in");
        assert_eq!(cover("Abe/Trees/1"), "");
    }

    #[test]
    fn a_file_without_a_title_is_called_by_its_name() {
        for (file, title) in [
            ("03 - Blue_Hour.mp3", "Blue Hour"),
            ("03 Blue Hour.flac", "Blue Hour"),
            ("7. Seven.ogg", "Seven"),
            ("99 Luftballons.mp3", "99 Luftballons"),
            ("1979.mp3", "1979"),
            ("Mr. Moon.m4a", "Mr. Moon"),
            ("nothing", "nothing"),
        ] {
            assert_eq!(cleaned(file), title);
        }
    }

    #[test]
    fn songs_follow_each_other_through_the_shelf_they_were_started_from() {
        let mut app = player(Prefs::default());
        app.use_spot(Spot::Shelf(MINE), 2.0);
        app.use_spot(Spot::Track(OWN + 8), 2.0);
        assert_eq!(uri(heard(&mut app)), "Abe/Trees/9", "albums are in order");
        app.song_at("Abe/Trees/9", 0.0, 50.0, 2.5);
        app.tick(52.0);
        assert_eq!(heard(&mut app), None, "it isn't over yet");
        app.song_ended("Abe/Trees/9", 52.6);
        assert_eq!(uri(heard(&mut app)), "Zoe/Waves/1");
        app.song_ended("Abe/Trees/9", 52.7);
        assert_eq!(heard(&mut app), None, "news about a song from before");
        // Without any news from the platform the clock is enough.
        app.tick(52.6 + 100.0 + LATE + 0.1);
        assert_eq!(uri(heard(&mut app)), "Zoe/Waves/2");
        app.use_spot(Spot::Next, 200.0);
        app.take_effects();
        app.use_spot(Spot::Next, 201.0);
        assert_eq!(uri(heard(&mut app)), "Abe/Trees/1", "the list starts over");
        app.use_spot(Spot::Previous, 210.0);
        assert!(
            matches!(heard(&mut app), Some(Play::File { at: 0.0, uri, .. }) if uri == "Abe/Trees/1")
        );
        app.use_spot(Spot::Previous, 211.0);
        assert_eq!(uri(heard(&mut app)), "Zoe/Waves/3");
        app.use_spot(Spot::Repeat, 212.0);
        app.song_ended("Zoe/Waves/3", 300.0);
        assert_eq!(uri(heard(&mut app)), "Zoe/Waves/3");
    }

    #[test]
    fn cartigans_tracks_follow_each_other_but_the_theme_keeps_its_own() {
        let mut app = player(Prefs::default());
        assert_eq!(app.track(), 3);
        app.tick(1.0 + duration(3));
        assert_eq!((app.track(), app.prefs.track.clone()), (4, None));
        app.use_spot(Spot::Next, 3.0 + duration(3));
        assert_eq!((app.track(), app.prefs.track.clone()), (5, Some(Song::Score(5))));
        let end = app.song_end().expect("an end");
        assert_eq!(
            app.next_frame(crate::Screen::Lower, end - 0.05).map(|at| at <= end + 0.1),
            Some(true)
        );
    }

    #[test]
    fn headphones_pause_and_skip_but_never_disturb_a_game() {
        let mut app = player(Prefs::default());
        app.use_song_spot(Spot::Shelf(MINE), 2.0);
        app.use_song_spot(Spot::Track(OWN), 2.0);
        app.tick(2.0);
        app.music_key(MusicKey::Pause, 7.0);
        assert!(!app.hears_music());
        let rests = app.heard(9.0).expect("a song that rests");
        assert_eq!(rests.title, app.song_title(OWN));
        assert!((rests.place - 5.0).abs() < 0.01);
        app.music_key(MusicKey::Play, 9.0);
        app.music_key(MusicKey::Next, 10.0);
        assert!(app.hears_music());
        assert_eq!(app.track(), OWN + 1);
        app.view = View::Playing;
        app.sync_music(11.0);
        assert_eq!(app.heard(11.0), None);
        app.music_key(MusicKey::Next, 12.0);
        assert_eq!(app.track(), OWN + 1);
    }

    #[test]
    fn a_shuffled_list_plays_every_song_once_before_any_comes_back() {
        let mut app = player(Prefs { shuffle: true, music_from: MINE, ..Prefs::default() });
        app.use_spot(Spot::Shelf(MINE), 2.0);
        app.use_spot(Spot::Track(OWN + 4), 2.0);
        let mut order = vec![app.track()];
        for step in 0..11 {
            app.use_spot(Spot::Next, 3.0 + f64::from(step));
            order.push(app.track());
        }
        let straight = order.windows(2).filter(|pair| pair[1] == pair[0] + 1).count();
        assert!(straight < 8, "{order:?}");
        let last = order[10];
        app.use_spot(Spot::Previous, 14.0);
        assert_eq!(app.track(), last, "the way back is the same");
        order.sort_unstable();
        assert_eq!(order, (OWN..OWN + 12).collect::<Vec<_>>());
    }

    #[test]
    fn songs_that_are_gone_or_broken_are_passed_over() {
        let kept = r#"{"track": "Zoe/Waves/2", "musicFrom": 1, "musicStars": [0, "gone", "Zoe/Waves/1"],
            "musicQueue": [4, 99, 4, "Abe/Trees/2"], "folderTracks": {"SNES": 2}}"#;
        let prefs = Prefs::parse(kept).expect("prefs");
        assert_eq!(prefs.music_queue, [Song::Score(4), Song::File("Abe/Trees/2".into())]);
        assert_eq!(prefs.folder_tracks["SNES"], Song::Score(2));
        assert_eq!(Prefs::parse(&prefs.to_json()).as_ref().map(|p| &p.track), Some(&prefs.track));
        let mut app = App::new(prefs, Fonts::new(None));
        app.tick(0.1);
        assert_eq!(heard(&mut app), None, "it waits for the card");
        app.set_songs(Some("Music".into()), shelf(), 1.0);
        assert_eq!(uri(heard(&mut app)), "Zoe/Waves/2");
        assert_eq!(app.shelf_songs(2), [0, OWN + 9]);
        // More songs in front of it change nothing about what plays.
        let mut more = shelf();
        more.push(tape("Aaron", "First", 1));
        app.set_songs(Some("Music".into()), more, 5.0);
        assert_eq!((heard(&mut app), app.song_title(app.track())), (None, "Waves 2"));
        assert!((app.music_place(6.0) - 5.0).abs() < 0.01);
        app.song_failed("Zoe/Waves/2", 7.0);
        assert_eq!(uri(heard(&mut app)), "Zoe/Waves/3");
        for uri in ["Zoe/Waves/3", "Aaron/First/1", "Abe/Trees/1", "Abe/Trees/2"] {
            app.song_failed(uri, 8.0);
        }
        assert_eq!((heard(&mut app), app.music.on), (None, false), "it gives up");
        // Without the card, Cartigan's own music plays.
        app.set_songs(None, Vec::new(), 9.0);
        app.start_music(true);
        app.tick(10.0);
        assert!(matches!(heard(&mut app), Some(Play::Score(Tune { track: 3, .. }))));
        assert_eq!(app.prefs.track, Some(Song::File("Abe/Trees/2".into())));
    }

    #[test]
    fn the_list_goes_on_where_it_was_after_the_music_of_a_folder() {
        let mut app = player(Prefs::default());
        app.close_panel(1.0);
        app.music.trial = Some(0);
        app.sync_music(31.0);
        assert_eq!(app.track(), 0);
        app.sync_music(31.0 + duration(0) + 1.0);
        assert!(
            (app.track(), app.music_place(32.0 + duration(0)) < 3.0) == (0, true),
            "it repeats"
        );
        app.music.trial = None;
        let now = 40.0 + 2.0 * duration(0);
        app.sync_music(now);
        assert_eq!(app.track(), 3);
        assert!((app.music_place(now) - 30.0).abs() < 1.1);
    }

    #[test]
    fn every_line_can_be_reached_and_nothing_overlaps() {
        let mut app = player(Prefs::default());
        app.music.tapes.clear();
        app.set_songs(None, Vec::new(), 1.0);
        for songs in [Vec::new(), shelf()] {
            app.set_songs(Some("Music".into()), songs, 2.0);
            let all: Vec<_> = (0..OWN + app.music.tapes.len()).collect();
            app.prefs.music_queue = all.iter().filter_map(|song| app.song_id(*song)).collect();
            app.prefs.music_stars = app.prefs.music_queue.iter().cloned().collect();
            for shelf in 0..SHELVES.len() {
                app.use_spot(Spot::Shelf(shelf), 3.0);
                let spots = rooms::spots(&app);
                for (i, (a, one)) in spots.iter().enumerate() {
                    for (b, other) in &spots[i + 1..] {
                        let both = a.intersect(b);
                        assert!(both.w < 0.2 || both.h < 0.2, "{one:?} {other:?}");
                    }
                }
                let count = app.shelf_songs(shelf).len();
                let Some(first) = app.shelf_songs(shelf).first().copied() else { continue };
                app.spot = Spot::Track(first);
                let mut now = 4.0;
                let mut seen = vec![first];
                for _ in 1..count {
                    app.button(Button::Down, now);
                    app.button_up(Button::Down, now);
                    now += 1.0;
                    app.tick(now);
                    let on_page = rooms::spots(&app).iter().any(|(_, spot)| *spot == app.spot);
                    assert!(on_page, "{:?}", app.spot);
                    seen.extend(song_of(app.spot));
                }
                assert_eq!(seen, app.shelf_songs(shelf));
            }
        }
        // The lists move with a finger, and stop at their ends.
        app.use_spot(Spot::Shelf(MINE), 50.0);
        let (c, x, y) = origin(&app);
        let (x, mut y) = (x + 250.0 * c, y + 300.0 * c);
        app.touch(crate::Screen::Lower, crate::Touch::Down, x, y, 51.0);
        for step in 1..=40 {
            y -= 20.0 * c;
            app.touch(
                crate::Screen::Lower,
                crate::Touch::Move,
                x,
                y,
                51.0 + 0.01 * f64::from(step),
            );
        }
        app.touch(crate::Screen::Lower, crate::Touch::Up, x, y, 51.41);
        app.tick(53.0);
        assert_eq!(app.music.scroll.at(53.0), app.last_line());
        assert_eq!(app.spot, Spot::Shelf(MINE), "a moving finger presses nothing");
    }
}

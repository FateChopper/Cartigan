//! The music player: the songs that it knows, what comes after what, and its two pages.
//!
//! A song is known by its place in the catalog: first Cartigan's own tracks, and then the files of
//! the player's folder. Places change when the folder is read again, so what is kept is a [`Song`].
mod catalog;
mod pages;
mod paint;
mod play;
pub use pages::seek_bar;
use pages::*;
pub(crate) use pages::{grab, spots};
pub(crate) use paint::{draw, draw_folder, pause, sleeve};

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

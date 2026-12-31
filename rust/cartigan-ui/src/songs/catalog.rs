//! Split from `songs.rs` so this part can be read on its own.

use super::*;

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

    pub(super) fn tape(&self, song: usize) -> Option<&Tape> {
        self.music.tapes.get(song.checked_sub(OWN)?)
    }

    /// What is kept about a song.
    pub(super) fn song_id(&self, song: usize) -> Option<Song> {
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

    pub(super) fn song_length(&self, song: usize) -> f64 {
        self.tape(song).map_or_else(|| duration(song), |tape| tape.seconds)
    }

    /// Beats in a minute. Nobody counts those of a file.
    pub(crate) fn song_beats(&self) -> f64 {
        if self.music.song < OWN { bpm(self.music.song) } else { 104.0 }
    }

    /// Asks for a cover, small for a line, or large for the deck and the upper screen.
    pub(super) fn ask_cover(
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

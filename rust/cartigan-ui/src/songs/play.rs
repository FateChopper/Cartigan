//! Split from `songs.rs` so this part can be read on its own.

use super::*;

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
    pub(super) fn has_speakers(&self) -> bool {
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

    pub(super) fn shelf_songs(&self, shelf: usize) -> Vec<usize> {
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
    pub(super) fn wanted_song(&self) -> (usize, bool) {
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
    pub(super) fn ran(&self, now: f64) -> f64 {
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
    pub(super) fn playing_list(&self) -> Vec<usize> {
        let list = self.shelf_songs(self.prefs.music_from);
        if list.is_empty() { self.shelf_songs(0) } else { list }
    }

    /// Shuffles the list, with `first` in front if it is in it.
    pub(super) fn deal(&mut self, mut list: Vec<usize>, first: usize, now: f64) {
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
    pub(super) fn song_beside(&mut self, forward: bool, now: f64) -> usize {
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
    pub(super) fn play_song(&mut self, song: usize, asked: bool, now: f64) {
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
    pub(super) fn song_over(&mut self, now: f64) {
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
    pub(super) fn plays_file(&self, uri: &str) -> bool {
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

    pub(super) fn tell_music(&mut self, seek: bool, now: f64) {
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
    pub(super) fn song_end(&self) -> Option<f64> {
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
    pub(super) fn sleep_left(&self, now: f64) -> Option<u32> {
        self.music.until.map(|until| ((until - now).max(0.0) / 60.0).ceil() as u32)
    }
}

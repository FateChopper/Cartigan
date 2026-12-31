//! Split from `songs.rs` so this part can be read on its own.

use super::*;

// The pages under the fingers --------------------------------------------------------------------

/// Where the list of the open page is, in units: left, top, width and height.
pub(super) fn window(app: &App) -> (f32, f32, f32, f32) {
    match app.panel {
        Panel::FolderMusic => (164.0, 55.0, 243.0, 301.0),
        _ if app.music_shelf == MINE => (178.4, 94.0, 227.0, 226.0),
        _ => (178.4, 94.0, 227.0, 258.0),
    }
}

/// The lines of the open page, from the first one to the last one.
pub(super) fn lines(app: &App) -> Vec<Spot> {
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
pub(super) fn line_keys(app: &App, song: usize) -> Vec<Spot> {
    if app.music_shelf == LIST {
        vec![Spot::Queue(song), Spot::Later(song), Spot::Earlier(song)]
    } else {
        vec![Spot::Queue(song), Spot::Star(song)]
    }
}

pub(super) type Place<'a> = &'a dyn Fn(f32, f32, f32, f32) -> Rect;

/// The lines that are in sight, whole.
pub(super) fn shown_lines(app: &App, at: Place) -> Vec<(Rect, Spot)> {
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
    pub(super) fn last_line(&self) -> f32 {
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

    pub(super) fn step_to(&mut self, to: Option<Spot>, now: f64) {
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
    pub(super) fn leap(&mut self, forward: bool, now: f64) {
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
    pub(super) fn use_spot_from_afar(&mut self, spot: Spot, now: f64) {
        let stay = self.spot;
        self.use_spot(spot, now);
        if self.panel == Panel::Music && rooms::spots(self).iter().any(|(_, spot)| *spot == stay) {
            self.spot = stay;
        }
    }

    pub(super) fn toggle_star(&mut self, song: usize) {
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

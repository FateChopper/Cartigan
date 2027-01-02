//! When each screen draws, dims and sleeps, and what happens as time passes.

use super::buttons::HOLD;
use super::playing::EJECT;
use super::{App, Effect, Panel, Screen, View};
use crate::audio::{Manner, Sound, TAKES, foley};
use crate::geometry::Rect;
use crate::haptics::Feel;
use crate::machines::machine;
use crate::music::TRACKS;
use crate::outfit::Outfit;
use crate::prefs::{Motion, VOLUMES};
use crate::trophies::State;
use crate::tween::Tween;

/// Seconds without input before the Now Playing panel dims.
const DIM_AFTER: f64 = 45.0;
/// The same while a page is open on it, because reading takes longer.
const DIM_READING: f64 = 120.0;

/// A screen this quick can take every other frame while nobody touches it. Half of anything slower would show.
const QUICK: f64 = 100.0;

/// Seconds after an input until the lower screen is calm during an insert.
const REST: f64 = 0.4;

/// The next beat of a steady pace. Beats don't depend on how long the last picture took, so what
/// is drawn less often than the screen shows still moves evenly.
pub(crate) fn beat(now: f64, step: f64) -> f64 {
    let next = ((now / step).floor() + 1.0) * step;
    if next - now < 0.2 * step { next + step } else { next }
}

/// Seconds that a message needs to go away again.
const LEAVES: f64 = 0.22;

/// Decides when consoles need less detail. It counts how often a new picture came too late, and not
/// by how much, because one long wait has other causes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Eases {
    pub lite: bool,
    late: [u32; 2],
    /// The counts when it began, and those of the last frame.
    from: [(u32, u32); 2],
    last: [(u32, u32); 2],
}

impl Eases {
    /// So many late pictures in an insert are no coincidence, if they are also one in [`OFTEN`].
    const LATE: u32 = 6;
    const OFTEN: u32 = 7;
    /// Seconds of an insert that don't count. The mesh and the cover arrive then, which can make a
    /// few pictures late anywhere.
    const SETTLES: f64 = 0.3;
    /// Inserts until a handheld that couldn't keep up gets all the detail again. Something else may
    /// have kept it busy.
    const REMEMBERS: u8 = 40;

    /// Goes on from what [`Prefs::simpler`](crate::prefs::Prefs::simpler) kept.
    pub(crate) fn kept(simpler: u8) -> Self {
        Self { lite: simpler > 0, ..Self::default() }
    }

    fn begin(&mut self, totals: [(u32, u32); 2]) {
        (self.late, self.from, self.last) = ([0; 2], totals, totals);
    }

    fn count(&mut self, totals: [(u32, u32); 2]) {
        for (i, (frames, missed)) in totals.into_iter().enumerate() {
            let before = std::mem::replace(&mut self.last[i], (frames, missed));
            let drawn = frames.wrapping_sub(before.0);
            // A screen counts several pictures at once if the other one is drawn more often.
            self.late[i] += missed.wrapping_sub(before.1).min(drawn);
            let all = frames.wrapping_sub(self.from[i].0);
            self.lite |= self.late[i] >= Self::LATE && self.late[i] * Self::OFTEN >= all;
        }
    }
}

impl App {
    /// The shortest time between two scheduled pictures of a screen that accompanies a game.
    /// A finger that is down moves it directly, so then nothing waits longer than before.
    pub fn companion_interval(&self, screen: Screen) -> Option<f64> {
        let finger = self.drag.is_some() || self.holds_character();
        (screen == Screen::Lower && self.accompanies() && !finger)
            .then_some(crate::companion::THROTTLED)
    }

    /// When a screen must be drawn again if nothing else happens. `now` or earlier means the next
    /// frame. A still screen costs nothing.
    pub fn next_frame(&self, screen: Screen, now: f64) -> Option<f64> {
        let next = self.scheduled_frame(screen, now)?;
        Some(match self.companion_interval(screen) {
            Some(interval) => next.max(now + interval),
            None => next,
        })
    }

    fn scheduled_frame(&self, screen: Screen, now: f64) -> Option<f64> {
        if self.asleep {
            return None;
        }
        if screen == Screen::Lower && self.rests_below(now) {
            return Some(beat(now, 2.0 / self.hertz[screen as usize]));
        }
        if self.entry.is_some()
            || now < self.active_until[screen as usize]
            || self.is_erasing()
            || self.is_holding_volume()
        {
            return Some(now);
        }
        if self.moving(screen) || self.is_saving() {
            let hertz = self.hertz[screen as usize];
            let calm = hertz >= QUICK && self.slows_down(now);
            return Some(if calm { beat(now, 2.0 / hertz) } else { now });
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
        for (_, until) in self.toast.iter().chain(&self.swap) {
            at(*until);
            at(*until - LEAVES);
        }
        if let Some(time) = self.saver_due() {
            // Whichever screen draws first then wakes the other one.
            at(time.max(now + 0.001));
        }
        if let Some(time) = self.company_wake(now) {
            return Some(time);
        }
        if self.view == View::Playing {
            let played = self.session_seconds(now);
            if self.dim(now) < 1.0 {
                if self.prefs.dim_while_playing {
                    at(self.last_input + self.dim_after());
                }
                at(now + 1.0 - played.fract());
            } else if !self.prefs.black_when_dim {
                at(now + 60.0 - played % 60.0);
            }
        }
        if let Some(time) = self.prints_wake(now).filter(|_| screen == Screen::Upper) {
            if time <= now {
                return Some(now);
            }
            at(time);
        }
        if let Some(time) = self.shot_wake(now).filter(|_| screen == Screen::Upper) {
            if time <= now {
                return Some(now);
            }
            at(time);
        }
        if let Some(time) = self.search_wake(now).filter(|_| self.view != View::Playing) {
            at(time);
        }
        if let Some(time) = self.music_wake(now) {
            at(time);
        }
        if let Some(time) = self.guest_wake(now) {
            at(time);
        }
        if let Some(time) = self.device_wake() {
            at(time);
        }
        wake
    }

    /// Whether the lower screen takes every other frame. Everyone looks at the machine above, and only
    /// the calm wallpaper moves below. But both screens share one graphics chip, and a frame below
    /// costs nearly as much as one above. A handheld that keeps up shows all of them.
    fn rests_below(&self, now: f64) -> bool {
        let View::Ritual { start } = self.view else { return false };
        // The page needs a moment to come to rest after the press, and so does any other input.
        let calm = now - start >= REST && now - self.last_input >= REST && now >= self.said.end();
        let busy = self.is_alone() || self.entry.is_some() || self.is_holding_volume();
        self.eases.lite && calm && !busy && now - start < f64::from(self.ritual_long())
    }

    /// Counts the frames of an insert, for the display of the frame rate.
    fn count_insert(&mut self, now: f64) {
        let View::Ritual { start } = self.view else {
            self.insert_from = None;
            return;
        };
        // The very first frame can follow on a pause.
        if now - start < 0.05 || now - start >= f64::from(self.ritual_long()) {
            return;
        }
        let Some(from) = self.insert_from else {
            self.insert_from = Some(self.totals);
            self.insert_rate = None;
            self.eases.begin(self.totals);
            return;
        };
        if now - start < Eases::SETTLES {
            self.eases.begin(self.totals);
        } else {
            let before = self.eases.lite;
            self.eases.count(self.totals);
            if self.eases.lite && !before {
                // Android often ends Cartigan while a game runs. Without this, the first insert
                // after every game would stutter again. Starting the game saves it.
                self.prefs.simpler = Eases::REMEMBERS;
            }
        }
        self.insert_rate = Some(std::array::from_fn(|i| {
            let ((frames, missed), (old, gone)) = (self.totals[i], from[i]);
            (frames.wrapping_sub(old), missed.wrapping_sub(gone))
        }));
    }

    pub(crate) fn is_away(&self) -> bool {
        self.away
    }

    /// Whether something on a screen never stops: the waves, or the game that turns.
    fn moving(&self, screen: Screen) -> bool {
        if self.away || self.prefs.reduced_motion || self.rests_on_shot(screen, self.clock) {
            return false;
        }
        let pages = matches!(self.view, View::Tab(_) | View::Inspect | View::Paused);
        match screen {
            // Its page is a still picture, and a video on it isn't ours to draw.
            Screen::Upper if self.shows_about() => false,
            // A card lies over the large piece, so only the waves around it move.
            Screen::Upper if self.issue_covers() || self.is_covered() && self.has_arrived() => {
                pages && self.prefs.waves
            }
            Screen::Upper => pages && (self.prefs.waves || self.prefs.motion != Motion::Still),
            Screen::Lower => {
                // A manual stays still, and a running game has a pace of its own.
                let still =
                    matches!(self.panel, Panel::Manual { .. }) || self.view == View::Playing;
                let lives = self.panel == Panel::Passport && self.prefs.motion != Motion::Still;
                !still && !matches!(self.view, View::Ritual { .. }) && (self.prefs.waves || lives)
            }
        }
    }

    /// Notes that the player is here. Returns whether that only woke a dark screen.
    pub(crate) fn wake(&mut self, now: f64) -> bool {
        let saved = self.end_saver(now);
        let dark = self.dim(now) >= 1.0;
        self.last_input = now;
        if dark {
            self.animate(now, 0.05);
        }
        dark || saved
    }

    pub(crate) fn animate(&mut self, now: f64, seconds: f64) {
        self.touch_state();
        for until in &mut self.active_until {
            *until = until.max(now + seconds);
        }
    }

    /// Keeps one screen drawing. The other one has nothing new to show.
    pub(crate) fn animate_screen(&mut self, screen: Screen, now: f64, seconds: f64) {
        let until = &mut self.active_until[screen as usize];
        *until = until.max(now + seconds);
    }

    pub(super) fn animate_upper(&mut self, now: f64, seconds: f64) {
        self.touch_state();
        self.active_until[0] = self.active_until[0].max(now + seconds);
    }

    pub(crate) fn seconds(&self, seconds: f64) -> f64 {
        if self.prefs.reduced_motion { 0.0 } else { seconds }
    }

    pub(crate) fn sound(&mut self, sound: Sound) {
        self.sound_of(sound, 1.0, f32::MAX);
    }

    /// A sound of something that weighs from 0 to 1. Its vibration ends within these seconds.
    fn sound_of(&mut self, sound: Sound, heft: f32, seconds: f32) {
        let plain = matches!(sound, Sound::Select | Sound::Open);
        let sound = self.voice.filter(|_| plain).unwrap_or(sound);
        // A round button was heard when it went down.
        let heard = self.voice == Some(Sound::Bubble) && matches!(sound, Sound::Bubble);
        // Held at the end of a list, it was heard and felt once.
        let stuck = self.repeats && self.stuck && sound == Sound::Edge;
        self.stuck = sound == Sound::Edge;
        if heard || stuck {
            return;
        }
        if let (Some(withheld), Sound::Row | Sound::Toggle) = (&mut self.withheld, sound) {
            *withheld = Some(sound);
            return;
        }
        let mut feel = Feel::new(sound, self.prefs.clicks).hefted(heft).within(seconds);
        if self.repeats && matches!(sound, Sound::Move | Sound::Slide) {
            feel = feel.again();
        }
        // An empty one would stop what is felt now.
        if !feel.0.is_empty() {
            self.haptic(feel);
        }
        if self.prefs.volume > 0 {
            let loudness = f32::from(self.prefs.volume) / f32::from(VOLUMES);
            self.effects.push(Effect::Sound(sound, loudness * loudness * heft));
        }
    }

    fn plain_manner(&self) -> Manner {
        // Without music, or with a song of the player, the chimes stay where they were written.
        let own = self.hears_music() && self.track() < TRACKS.len();
        let tuning = if own { crate::music::tuning(self.track()) } else { 0 };
        Manner { clicks: self.prefs.clicks, tuning, take: 0 }
    }

    /// The number of a sound that is heard now. It fits the music, and never comes twice in a row.
    pub fn number(&mut self, sound: Sound) -> usize {
        let take = (self.manner.take + 1) % TAKES;
        self.manner = Manner { take, ..self.plain_manner() };
        foley::number(sound, self.manner, self.foley())
    }

    /// Whose sounds the buttons make. With clicks instead of chimes, they stay clicks.
    fn foley(&self) -> Outfit {
        if self.prefs.clicks { Outfit::Classic } else { self.prefs.outfit }
    }

    /// Numbers of the sounds that are heard most, whenever they changed. A platform that makes them
    /// now answers the next button at once.
    pub fn next_sounds(&mut self) -> Vec<usize> {
        let manner = self.plain_manner();
        let foley = self.foley();
        if self.ready == Some((manner, foley)) || self.prefs.volume == 0 {
            return Vec::new();
        }
        self.ready = Some((manner, foley));
        use Sound::{Back, Key, Move, Open, Row, Select, Slide, Toggle};
        let often = [Move, Row, Key, Back, Select, Open, Slide, Toggle];
        let takes = |sound: Sound| {
            (0..TAKES).map(move |take| foley::number(sound, Manner { take, ..manner }, foley))
        };
        often.into_iter().flat_map(takes).collect()
    }

    /// Vibrates. When several things happen at once, only the strongest is felt.
    pub(crate) fn haptic(&mut self, feel: Feel) {
        if !self.prefs.haptics {
            return;
        }
        let feel = feel.scaled(self.prefs.rumble);
        let waits =
            |effect: &&mut Effect| matches!(effect, Effect::Haptic(old) if !old.0.is_empty());
        match self.effects.iter_mut().find(waits) {
            Some(Effect::Haptic(old)) if old.peak() < feel.peak() => *old = feel,
            Some(_) => {}
            None => self.effects.push(Effect::Haptic(feel)),
        }
    }

    /// While A stays down to eject a game, the vibration grows. It ends with the press.
    pub(super) fn sync_hold(&mut self) {
        let held = self.hold.is_some();
        if held == self.felt_hold {
            return;
        }
        self.felt_hold = held;
        if held {
            self.haptic(Feel::hold(HOLD));
        } else {
            self.stop_haptic();
        }
    }

    /// Ends a vibration that belongs to something that is over. Before whatever comes next, or it
    /// would stop that.
    pub(super) fn stop_haptic(&mut self) {
        if self.prefs.haptics {
            self.effects.insert(0, Effect::Haptic(Feel::default()));
        }
    }

    pub(crate) fn save(&mut self) {
        self.prefs.suspended = self.shelf.others().to_vec();
        self.effects.push(Effect::SavePrefs);
    }

    /// Whether the folder picker locks Cartigan's input. A single screen is never locked.
    pub(crate) fn picker_locked(&self) -> bool {
        self.picker_open && !self.is_alone()
    }

    /// Shows or clears the lower screen's overlay while Android's folder picker is open above.
    pub fn show_picker(&mut self, open: bool, now: f64) {
        if self.picker_open != open {
            self.picker_open = open;
            if self.picker_locked() {
                self.cancel_picker_touch(now);
            }
            let time = self.seconds(0.22);
            self.picker_fade.go(now, if open { 1.0 } else { 0.0 }, time);
            self.touch_state();
            self.animate_screen(Screen::Lower, now, time + 0.02);
        }
    }

    pub fn say(&mut self, text: impl Into<String>, now: f64) {
        self.say_for(4.0, text, now);
    }

    /// A message for a few seconds. It slides in, unless it takes the place of another one.
    pub(crate) fn say_for(&mut self, seconds: f64, text: impl Into<String>, now: f64) {
        self.toast = Some((text.into(), now + seconds));
        let time = self.seconds(0.3);
        self.said.go(now, 1.0, time);
        self.animate(now, time + 0.02);
    }

    pub fn resize(&mut self, screen: Screen, width: f32, height: f32) {
        if self.sizes[screen as usize] != (width, height) && width > 0.0 && height > 0.0 {
            let old = std::mem::replace(&mut self.sizes[screen as usize], (width, height));
            if screen == Screen::Lower {
                // Another picture quality has other pixels for the same places.
                let (x, y) = (width / old.0, height / old.1);
                let scale = |r: &mut Rect| *r = Rect::new(r.x * x, r.y * y, r.w * x, r.h * y);
                self.origins.iter_mut().for_each(|(_, place)| scale(place));
                scale(&mut self.source);
                scale(&mut self.last_card.0);
                scale(&mut self.last_card.1);
            }
            self.follow_selection(0.0, true);
            self.follow_folder(0.0, true);
            self.touch_state();
        }
    }

    /// The device restarted if `boot` changed. Its clock started over, so time since the game began
    /// means nothing.
    pub fn booted(&mut self, boot: i64) {
        self.start_entry();
        self.boot = boot;
        if let Some(session) = self.prefs.session.as_mut().filter(|s| s.boot != boot) {
            session.since = None;
        }
        // After a restart no emulator is still running, so nothing from the last boot can wait.
        let (kept, gone): (Vec<_>, Vec<_>) =
            self.shelf.others().iter().cloned().partition(|session| session.boot == boot);
        if !gone.is_empty() {
            self.shelf = crate::suspend::Shelf::from_saved(kept, self.prefs.session.is_some());
            for session in gone {
                self.after_eject(&session.id);
            }
            self.save();
        }
        // Cartigan may have been closed between a start and the emulator taking the game.
        self.settle();
    }

    /// The device went to sleep or woke up. Sleep doesn't count as playing.
    pub fn sleep(&mut self, asleep: bool, now: f64) {
        if self.asleep == asleep {
            return;
        }
        if self.is_rehearsing() {
            self.cancel_ritual(now);
        }
        self.asleep = asleep;
        self.opening = None;
        if !asleep {
            self.forget_underclock();
        }
        self.sync_music(now);
        self.touch_state();
        self.last_input = now;
        if self.view != View::Playing {
            return;
        }
        if asleep {
            self.stop_clock(now);
        } else if let Some(session) = &mut self.prefs.session {
            session.since = Some(now);
            self.start_meter();
            self.save();
        }
    }

    /// Android rebuilt the window. A game that ran until then stays in the console.
    pub fn rebuilt(&mut self, now: f64) {
        self.clock = now;
        self.away = false;
        self.forget_tone();
        self.forget_widgets();
        self.forget_film();
        self.forget_shots();
        self.forget_light();
        self.forget_discord();
        self.forget_follow();
        self.forget_badge_questions();
        if self.trophies.state == State::Asking {
            // The answer went to the old window.
            self.trophies.state = State::Unknown;
        }
        self.wake(now);
        self.withdraw(now);
        self.ask_again();
        if self.view == View::Playing {
            self.pause(now);
        }
    }

    /// Another app covers the upper screen, so nothing here moves by itself.
    pub fn behind(&mut self) {
        if self.is_rehearsing() {
            self.cancel_ritual(self.clock);
        }
        self.away = true;
        self.unread_issue();
        self.scraper.book.hold();
        self.keep_finds(self.clock);
        self.drop_strip();
        self.music.asked = false;
        // What plays when the player comes back may be music.
        self.music.blocked &= self.prefs.session.is_some();
        self.sync_music(self.clock);
    }

    /// Nobody can see Cartigan.
    pub(crate) fn absent(&self) -> bool {
        self.away || self.asleep
    }

    /// Cartigan is in front again without the Home button. A running game closed by itself then.
    pub fn returned(&mut self, now: f64) {
        self.clock = now;
        self.away = false;
        self.errand = false;
        self.wake(now);
        if self.view == View::Playing && self.begun {
            let since = self.prefs.session.as_ref().and_then(|session| session.since);
            let early = crate::error::closed_early(since, now);
            if self.is_alone() && !self.power.device.home {
                // The way back leads past another Home screen, so the game may well still run.
                return self.pause(now);
            }
            self.sound(Sound::Eject);
            self.put_away(now);
            if early {
                let detail = format!(
                    "The emulator came back {:.1} s after the launch.",
                    now - since.unwrap_or(now)
                );
                self.show_problem(crate::error::Failure::ClosedEarly, detail, now);
            }
            // It is one press away, in case that was too early.
            self.quick.chosen = true;
            self.follow_folder(now, true);
            self.show(now);
        }
    }

    /// 0 when the Now Playing panel is fully lit, 1 when it is dimmed.
    pub fn dim(&self, now: f64) -> f32 {
        if self.view != View::Playing || !self.prefs.dim_while_playing {
            return 0.0;
        }
        if now - self.last_input >= self.dim_after() { 1.0 } else { 0.0 }
    }

    pub(crate) fn dim_after(&self) -> f64 {
        if self.panel == Panel::Closed { DIM_AFTER } else { DIM_READING }
    }

    /// Advances whatever runs by itself. Call before drawing.
    pub fn tick(&mut self, now: f64) {
        self.clock = now;
        self.check_panic(now);
        self.settle_button(now);
        self.sync_music(now);
        self.keep_erasing(now);
        self.keep_quick(now);
        self.keep_nudging(now);
        self.keep_alive(now);
        self.watch_device(now);
        self.keep_company(now);
        self.keep_shots();
        self.keep_stamps(now);
        if self.scraper.running {
            // It waited while a game ran.
            self.pump(now);
        }
        if let Some((_, until)) = self.toast {
            if now >= until {
                self.toast = None;
                self.said = Tween::still(0.0);
                self.touch_state();
            } else if now >= until - LEAVES && self.said.target() > 0.0 {
                let time = self.seconds(LEAVES);
                self.said.go(now, 0.0, time);
                self.animate_screen(Screen::Lower, now, time + 0.02);
            }
        }
        self.keep_entry(now);
        self.keep_saver(now);
        self.keep_opening(now);
        self.keep_choice(now);
        self.keep_strip(now);
        self.arrange_halves(now);
        if self.view != View::Paused && !self.holds_waiting() {
            self.hold = None;
        }
        if self.hold.is_some_and(|since| now - since >= HOLD) {
            self.start_eject(now);
        }
        if !matches!(self.view, View::Tab(_)) {
            self.select_hold = None;
        }
        if self.upper_focus && !self.can_focus_upper() {
            self.upper_focus = false;
        }
        if self.select_hold.is_some_and(|since| now - since >= HOLD) {
            self.select_hold = None;
            self.swap_screens(now);
        }
        if self.eject.is_some_and(|since| now - since >= EJECT) {
            self.put_away(now);
        }
        if let Some(late) = self.pending.as_ref().filter(|p| now >= p.until) {
            self.launch_failed(late.launch, "The card didn't answer. Check it and try again.", now);
        }
        self.count_insert(now);
        if let View::Ritual { start } = self.view {
            let t = (now - start) as f32;
            let sounds = self.ritual_sounds();
            while let Some((_, sound)) = sounds.get(self.ritual_sound).filter(|(at, _)| t >= *at) {
                if self.ritual_quick {
                    self.sound(*sound);
                } else {
                    let heft = self.game().map_or(1.0, |game| machine(&game.system).heft());
                    self.sound_of(*sound, heft, self.ritual_long() - t);
                }
                self.ritual_sound += 1;
            }
            if t >= self.ritual_long() && self.is_rehearsing() {
                return self.next_rehearsal(now);
            }
            if t >= self.ritual_long() && self.pending.as_ref().is_some_and(|p| !p.due) {
                self.finish_ritual(now);
            }
        }
    }
}

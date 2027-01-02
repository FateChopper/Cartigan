//! From the insert to the eject: starting, pausing and resuming a game.

use cartigan_core::systems;

use super::{App, Effect, Panel, Pending, PlayTool, Tab, View};
use crate::audio::Sound;
use crate::layout::Action;
use crate::lively::Mood;
use crate::machines;
use crate::media::die;
use crate::prefs::{Progress, Ritual, Session};
use crate::stage::Piece;
use crate::suspend;
use crate::tween::{Tween, ease_in_out};

fn wall_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_millis()).ok())
        .unwrap_or(0)
}

/// An emulator and its core, each by itself.
fn apart(choice: Option<String>) -> (Option<String>, Option<String>) {
    let Some(choice) = choice else { return (None, None) };
    let (package, core) = systems::split(&choice);
    (Some(package.to_owned()), core.map(str::to_owned))
}

/// How long a game takes to go from the upper screen into the slot at the hinge, where it doesn't
/// go into the machine of its system first.
pub(crate) const RITUAL_FULL: f32 = 1.1;
/// Where the quick insert joins the full one: the game faces the player.
pub(crate) const RITUAL_INSERT: f32 = 0.4;
/// What there is to hear then, and when.
const RITUAL_SOUNDS: [(f32, Sound); 2] = [(0.86, Sound::Insert), (1.02, Sound::PowerOn)];
const DISC_SOUNDS: [(f32, Sound); 1] = [(0.86, Sound::Insert)];
/// How long the game takes to come out of the slot.
pub(crate) const EJECT: f64 = 0.6;
/// Seconds that a card may take to answer before the game goes back in its case.
const PATIENCE: f64 = 10.0;
/// Seconds in which a second press swaps the inserted game for another one.
const SWAP: f64 = 6.0;

/// A game that comes back out, the way it went in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Rewind {
    pub game: usize,
    /// Whether it went in without its machine.
    pub quick: bool,
    /// How many seconds it was on its way.
    from: f32,
    since: f64,
    /// When it stands there again.
    pub end: f64,
}

impl Rewind {
    /// How many seconds of the way in are left. It stops, turns around and comes to rest gently.
    pub fn at(&self, now: f64) -> f32 {
        let part = (now - self.since) / (self.end - self.since);
        self.from * (1.0 - ease_in_out(part.clamp(0.0, 1.0) as f32))
    }
}

impl App {
    /// The game that is on its way back out.
    pub(crate) fn rewinding(&self, now: f64) -> Option<Rewind> {
        self.rewind.filter(|rewind| now < rewind.end)
    }

    /// Lets the game come back out from where it is.
    fn rewind(&mut self, now: f64) {
        self.rewind = None;
        let (View::Ritual { start }, Piece::Game(game)) = (self.view, self.piece) else { return };
        let from = ((now - start) as f32).min(self.ritual_long());
        if self.prefs.reduced_motion || self.prefs.ritual == Ritual::Off || from <= 0.0 {
            return;
        }
        let end = now + 0.2 + 0.2 * f64::from(from);
        self.rewind = Some(Rewind { game, quick: self.ritual_quick, from, since: now, end });
        // It goes on turning from how it stood when it left.
        self.spin = self.spin.resumed(start, end, self.spin.left);
        self.animate(now, end - now + 0.05);
    }

    /// When the next piece may come: now, or as soon as the game before it is back. If something
    /// else already waits for that, it makes room.
    pub(super) fn stay_until_back(&mut self, now: f64) -> f64 {
        let Some(rewind) = self.rewinding(now) else { return now };
        let own = Piece::Game(rewind.game);
        if self.piece != own {
            if matches!(self.piece, Piece::Game(_)) {
                self.other_slot = !self.other_slot;
            }
            if let Some((spin, _)) = self.stood.take() {
                self.spin = spin;
            }
            (self.piece, self.before, self.changed) = (own, None, f64::MIN);
            self.belt = Tween::still(0.0);
        }
        rewind.end
    }

    pub(crate) fn play(&mut self, now: f64) {
        let Some(game) = self.game().cloned() else { return self.sound(Sound::Edge) };
        let own = self.shown.get(self.selected).copied();
        if own.is_some_and(|index| self.is_out(index)) && self.session_game() != own {
            self.say("This game is on a card that is out. Put the card back in to play.", now);
            return self.sound(Sound::Edge);
        }
        if self.shelf.holds(&game.id) {
            return self.resume_waiting(&game.id, now);
        }
        if let Some(inserted) = self.session_game() {
            let same = self.games[inserted].id == game.id;
            let other_disc = same && !self.fresh() && self.disc_in() != self.disc_of(&game.id);
            if same && !other_disc {
                return self.resume(now);
            }
        }
        if !self.apps_ready {
            self.say("Still looking for your emulators. Try again in a moment.", now);
            return self.sound(Sound::Edge);
        }
        let next = self.player_of(&game);
        let waiting_same =
            self.waiting_in_emulator(next.as_deref()).map(|session| session.id.clone());
        if let Some(inserted) = self.session_game() {
            let other_disc =
                self.games[inserted].id == game.id && self.disc_in() != self.disc_of(&game.id);
            let current = self.prefs.session.as_ref().and_then(|session| session.player.clone());
            let same_emu = suspend::same_emulator(current.as_deref(), next.as_deref())
                || waiting_same.is_some();
            if !same_emu && !self.shelf.room_for_another(true) {
                self.say("Three games are already waiting. Hold A on one to close it.", now);
                return self.sound(Sound::Edge);
            }
            // The inserted game may hold unsaved progress, so another one starts only on a second press.
            let sure = self.swaps_to(&game.id, now);
            self.swap = None;
            if !sure {
                self.arm_swap(game.id, now);
                let name = match self.disc_in().filter(|_| other_disc) {
                    Some(disc) => format!("Disc {}", disc.number),
                    None if waiting_same.is_some()
                        && !suspend::same_emulator(current.as_deref(), next.as_deref()) =>
                    {
                        waiting_same
                            .as_ref()
                            .and_then(|id| self.index_of(id))
                            .map(|index| self.names[index].clone())
                            .unwrap_or_else(|| self.names[inserted].clone())
                    }
                    None => self.names[inserted].clone(),
                };
                let word = if same_emu {
                    format!("{name} is still inserted. Play again to swap it.")
                } else {
                    format!("{name} is still open. Play again to leave it waiting.")
                };
                self.say(word, now);
                self.tray.asked = name;
                return self.sound(Sound::Edge);
            }
        } else if let Some(id) = waiting_same {
            let sure = self.swaps_to(&game.id, now);
            self.swap = None;
            if !sure {
                self.arm_swap(game.id, now);
                let name = self.index_of(&id).map(|index| self.names[index].clone()).unwrap_or(id);
                self.say(format!("{name} is still inserted. Play again to swap it."), now);
                self.tray.asked = name;
                return self.sound(Sound::Edge);
            }
        } else if !self.shelf.others().is_empty() && !self.shelf.room_for_another(false) {
            self.say("Three games are already waiting. Hold A on one to close it.", now);
            return self.sound(Sound::Edge);
        }
        self.ritual_quick = self.prefs.ritual == Ritual::Quick;
        let long = self.ritual_long();
        let skipped = match self.prefs.ritual {
            _ if self.prefs.reduced_motion => long,
            Ritual::Off => long,
            Ritual::Quick => RITUAL_INSERT,
            Ritual::Full => 0.0,
        };
        if skipped < long && !self.ritual_quick && self.prefs.simpler > 0 {
            self.prefs.simpler -= 1;
            self.eases.lite = self.prefs.simpler > 0;
        }
        let skipped = self.goes_in_again(&game.id, now).unwrap_or(skipped);
        self.view = View::Ritual { start: now - f64::from(skipped) };
        self.ritual_sound = self.ritual_sounds().iter().take_while(|(at, _)| *at < skipped).count();
        self.sound(Sound::Game);
        self.launch += 1;
        let player = self.player_of(&game);
        self.pending = Some(Pending {
            launch: self.launch,
            id: game.id.clone(),
            player: player.clone(),
            checked: false,
            until: now + PATIENCE,
            due: skipped >= long,
        });
        let uri = self.hand_over(&game, player.as_deref());
        let (launch, system) = (self.launch, game.system);
        let player = player.map(|choice| systems::split(&choice).0.to_owned());
        self.effects.push(Effect::Check { launch, uri, system, player });
        self.animate(now, f64::from(long - skipped) + 0.05);
        self.feel(Mood::Ready, now);
    }

    /// Whoever takes a game back and starts it again right away sees it turn around once more: how
    /// many seconds of the way in are behind it already.
    fn goes_in_again(&mut self, id: &str, now: f64) -> Option<f32> {
        let rewind = self.rewinding(now)?;
        self.rewind = None;
        let same = self.piece == Piece::Game(rewind.game) && self.games[rewind.game].id == id;
        if !same || rewind.quick != self.ritual_quick {
            return None;
        }
        let gone = rewind.at(now);
        self.spin = self.spin.resumed(rewind.end, now - f64::from(gone), self.spin.left);
        Some(gone)
    }

    /// Whether one more press puts this game in, although another one is there.
    pub(crate) fn swaps_to(&self, id: &str, now: f64) -> bool {
        self.swap.as_ref().is_some_and(|(other, until)| other == id && now < *until)
    }

    pub(crate) fn arm_swap(&mut self, id: String, now: f64) {
        self.swap = Some((id, now + SWAP));
        self.animate(now, 0.05);
    }

    /// Seconds from the press until the game is in.
    pub(crate) fn ritual_long(&self) -> f32 {
        if self.ritual_quick { RITUAL_FULL } else { machines::LONG }
    }

    /// What there is to hear on the way, and when.
    pub(super) fn ritual_sounds(&self) -> &'static [(f32, Sound)] {
        let system = self.game().map_or("", |game| &game.system);
        match (self.ritual_quick, die(system).is_disc()) {
            (false, _) => machines::sounds(system),
            (true, true) => &DISC_SOUNDS,
            (true, false) => &RITUAL_SOUNDS,
        }
    }

    /// Ends the ritual. The game starts now, or as soon as it has been checked.
    pub(super) fn finish_ritual(&mut self, now: f64) {
        let long = self.ritual_long();
        self.leave_ritual(now);
        if self.is_rehearsing() {
            return self.next_rehearsal(now);
        }
        let Some(pending) = &mut self.pending else { return };
        pending.due = true;
        self.ritual_sound = usize::MAX;
        if pending.checked {
            self.start(now);
        } else {
            self.view = View::Ritual { start: now - f64::from(long) };
            self.animate(now, 0.05);
        }
    }

    /// A machine that goes away early isn't felt any longer.
    fn leave_ritual(&mut self, now: f64) {
        if let View::Ritual { start } = self.view {
            let early = now - start < f64::from(self.ritual_long());
            if early && !self.ritual_quick && self.ritual_sound > 0 {
                // Nor is what nobody has taken yet.
                self.effects.retain(|effect| !matches!(effect, Effect::Haptic(_)));
                self.stop_haptic();
            }
        }
    }

    pub(super) fn cancel_ritual(&mut self, now: f64) {
        self.leave_ritual(now);
        if self.is_rehearsing() {
            return self.end_rehearsal(now);
        }
        self.pending = None;
        self.rewind(now);
        self.put_back(now);
        if self.rewind.is_none() {
            self.changed = f64::MIN;
        }
    }

    /// Shows the page that the current game came from, or its neighbor if the game left that page.
    pub(super) fn put_back(&mut self, now: f64) {
        self.close_panel(now);
        self.view = self.page();
        let id = self.game().map(|game| game.id.clone());
        let place = self.selected;
        self.apply_filter(id.as_deref(), now);
        if self.game().map(|game| &game.id) != id.as_ref() {
            self.selected = place.min(self.shown.len().saturating_sub(1));
            self.follow_selection(now, true);
            self.show(now);
        }
        self.read_cards();
    }

    /// The platform looked for the game's file and its emulator.
    pub fn checked(&mut self, launch: u32, problem: Option<&str>, now: f64) {
        let Some(pending) = self.pending.as_mut().filter(|p| p.launch == launch) else { return };
        if let Some(problem) = problem {
            return self.launch_failed(launch, problem, now);
        }
        let (id, player) = (pending.id.clone(), pending.player.clone());
        // RetroArch may only just have said which cores it has.
        if player.is_some_and(|player| self.cores.has(&player) == Some(false)) {
            let game = self.index_of(&id).map(|index| self.games[index].clone());
            let player = game.as_ref().and_then(|game| self.player_of(game));
            let system = game.map_or_else(String::new, |game| game.system);
            if let Some(problem) = player.as_ref().and_then(|own| self.core_missing(&system, own)) {
                return self.launch_failed(launch, &problem, now);
            }
            self.pending.as_mut().expect("it was there above").player = player;
        }
        let Some(pending) = &mut self.pending else { return };
        pending.checked = true;
        if pending.due {
            self.start(now);
        }
    }

    pub(super) fn start(&mut self, now: f64) {
        let Some(pending) = self.pending.take() else { return };
        let Some(index) = self.index_of(&pending.id) else {
            return self.cancel_ritual(now);
        };
        let game = self.games[index].clone();
        self.prefs.recent.retain(|id| *id != game.id);
        self.prefs.recent.insert(0, game.id.clone());
        self.prefs.recent.truncate(30);
        if self.progress_of(&game.id) == Some(Progress::Someday) {
            // Someday is today.
            for own in self.group_ids(&game.id) {
                self.prefs.progress.remove(&own);
            }
            self.prefs.progress.insert(game.id.clone(), Progress::Playing);
        }
        self.rebuild_filters();
        let session = Session {
            id: game.id.clone(),
            since: Some(now),
            played: 0.0,
            player: pending.player.clone(),
            disc: self.disc_of(&game.id).map(|disc| disc.id.clone()),
            boot: self.boot,
            kept: wall_ms(),
        };
        self.start_meter();
        let old = self.prefs.session.replace(session);
        self.leave_waiting(old);
        self.resuming = false;
        self.begun = false;
        self.follow.starts_over();
        self.show_playing(now);
        let uri = self.hand_over(&game, pending.player.as_deref());
        self.launch_with(game.system, uri, pending.player, pending.launch, false);
    }

    /// Asks for the emulator to open.
    fn launch_with(
        &mut self,
        system: String,
        uri: String,
        player: Option<String>,
        launch: u32,
        resume: bool,
    ) {
        let id = self.prefs.session.as_ref().map(|session| session.id.as_str());
        let seat = self.seat(&system, id);
        let (player, core) = apart(player);
        self.effects.push(Effect::Launch { launch, player, core, seat, uri, system, resume });
    }

    fn show_playing(&mut self, now: f64) {
        self.save();
        self.panel = Panel::Closed;
        // The game needs the memory more than the pictures do.
        self.art.rest();
        self.view = View::Playing;
        self.scraper.book.hold();
        self.play_selected = 0;
        self.last_input = now;
        self.hold = None;
        self.begin_company(now);
        self.animate(now, 1.4);
    }

    /// The game that is in the console.
    pub(crate) fn session_game(&self) -> Option<usize> {
        let session = self.prefs.session.as_ref()?;
        self.index_of(&session.id)
    }

    /// Whether this game is waiting in its emulator, besides the one in the slot.
    pub fn is_waiting(&self, id: &str) -> bool {
        self.shelf.holds(id)
    }

    /// Whether this game is paused in the slot or waiting in another emulator.
    pub(crate) fn is_parked(&self, id: &str) -> bool {
        self.prefs.session.as_ref().is_some_and(|session| session.id == id) || self.shelf.holds(id)
    }

    /// The packages of emulators that should still hold a waiting game, with when each was kept.
    pub fn waiting_emulators(&self) -> Vec<(String, i64)> {
        let mut found = Vec::new();
        let mut push = |session: &Session| {
            if let Some(player) = session.player.as_deref() {
                let package = suspend::package(player).to_owned();
                if !found.iter().any(|(own, _)| own == &package) {
                    found.push((package, session.kept));
                }
            }
        };
        if self.view != View::Playing
            && let Some(session) = &self.prefs.session
        {
            push(session);
        }
        for session in self.shelf.others() {
            push(session);
        }
        found
    }

    /// Android, or a later check, found that these emulators are no longer running.
    pub fn emulators_gone(&mut self, packages: &[(String, i64)], now: f64) {
        if packages.is_empty() {
            return;
        }
        let gone = |session: &Session| {
            session.player.as_deref().is_some_and(|player| {
                packages.iter().any(|(package, kept)| {
                    package == suspend::package(player)
                        && (*kept == 0 || session.kept == 0 || session.kept == *kept)
                })
            })
        };
        let mut names = Vec::new();
        if self.view != View::Playing
            && self.prefs.session.as_ref().is_some_and(gone)
            && let Some(session) = self.prefs.session.take()
        {
            if let Some(index) = self.index_of(&session.id) {
                names.push(self.names[index].clone());
            }
            self.after_eject(&session.id);
            if matches!(self.view, View::Paused) {
                self.view = self.page();
            }
        }
        let stale: Vec<String> = self
            .shelf
            .others()
            .iter()
            .filter(|session| gone(session))
            .map(|session| session.id.clone())
            .collect();
        for id in stale {
            if let Some(session) = self.shelf.drop_id(&id) {
                if let Some(index) = self.index_of(&session.id) {
                    names.push(self.names[index].clone());
                }
                self.after_eject(&session.id);
            }
        }
        if names.is_empty() {
            return;
        }
        self.save();
        self.touch_state();
        let text = if names.len() == 1 {
            format!("{} is no longer waiting. Android closed its emulator.", names[0])
        } else {
            "Some games are no longer waiting. Android closed their emulators.".into()
        };
        self.say(text, now);
    }

    /// Puts a waiting game back in the slot and brings its emulator forward.
    pub(crate) fn resume_waiting(&mut self, id: &str, now: f64) {
        let Some(waiting) = self.shelf.take(id) else { return };
        if let Some(current) = self.prefs.session.take() {
            // It waits in its own emulator, unless it shares this one or there is no room.
            let same = suspend::same_emulator(current.player.as_deref(), waiting.player.as_deref());
            if same || self.shelf.park(current.clone(), true).is_err() {
                self.after_eject(&current.id);
            }
        }
        self.prefs.session = Some(waiting);
        self.save();
        self.resume(now);
    }

    /// Closes a waiting game. The emulator itself stays until Android or the player ends it.
    pub(crate) fn close_waiting(&mut self, id: &str, now: f64) {
        let Some(session) = self.shelf.drop_id(id) else { return };
        self.after_eject(&session.id);
        self.save();
        self.touch_state();
        self.sound(Sound::Eject);
        if let Some(index) = self.index_of(id) {
            self.say(format!("{} is closed.", self.names[index]), now);
        }
    }

    /// The one place where a game has left its emulator for good: closed, replaced in the same
    /// emulator, closed by Android, or gone from the library. Save sync pushes its battery save
    /// here. A game that only waits on the shelf hasn't left.
    pub(super) fn after_eject(&mut self, _id: &str) {}

    /// Whether A is being held on a waiting game in the folder.
    pub(crate) fn holds_waiting(&self) -> bool {
        self.view == View::Tab(crate::app::Tab::Collection)
            && self.game().is_some_and(|game| self.is_parked(&game.id) && self.hold.is_some())
    }

    /// How long the game in the console has been played since it went in.
    pub(crate) fn session_seconds(&self, now: f64) -> f64 {
        self.prefs.session.as_ref().map_or(0.0, |session| {
            session.played + session.since.map_or(0.0, |since| (now - since).max(0.0))
        })
    }

    /// Adds the time since the game started or resumed to its total.
    pub(crate) fn stop_clock(&mut self, now: f64) {
        let Some(session) = &mut self.prefs.session else { return };
        // The clock restarts with the device, so an older start can lie in the future.
        let seconds = session.since.take().map_or(0.0, |since| (now - since).max(0.0));
        let before = session.played;
        session.played += seconds;
        let whole = session.played as u64 - before as u64;
        *self.prefs.play_seconds.entry(session.id.clone()).or_default() += whole;
        let id = session.id.clone();
        self.stop_meter(&id, seconds);
        self.prefs.note_play(&id, whole, self.status.day, self.status.minute);
        if let Some(minute) = self.minute_now(now).filter(|_| seconds > 0.0) {
            self.prefs.note_stretch(&id, seconds, minute);
        }
        self.stamps.due = true;
        self.save();
    }

    /// Home was pressed. A running game stays in the console. Otherwise this is the way back to
    /// the first page.
    pub fn home(&mut self, now: f64) {
        self.clock = now;
        self.problem = None;
        // Home wins over whatever was pressed just before.
        self.bounces = None;
        self.opening = None;
        self.away = false;
        self.drop_strip();
        // Another app may have had the speakers. It keeps them if it still plays.
        self.music.on |= self.prefs.music_on;
        self.wake(now);
        if std::mem::take(&mut self.errand) && self.panel == Panel::Name {
            // Back from the website, with the key to paste.
            return self.animate(now, 0.05);
        }
        self.close_panel(now);
        self.dock = None;
        self.withdraw(now);
        self.hold = None;
        self.eject = None;
        if self.session_game().is_some() && self.view != View::Paused {
            self.pause(now);
            return;
        }
        self.inside = false;
        self.query.clear();
        self.rebuild_filters();
        self.view = View::Tab(Tab::Home);
        self.filter = 0;
        self.app_selected = 0;
        self.app_scroll = Tween::still(0.0);
        // The last game comes before the folders.
        self.quick.chosen = true;
        self.forget_quick();
        self.apply_filter(None, now);
        self.follow_folder(now, true);
    }

    pub(super) fn pause(&mut self, now: f64) {
        self.close_panel(now);
        // Whoever goes on to the folders from here wants something else.
        self.quick.chosen = false;
        self.last_input = now;
        let doubt = self.stayed_black(now);
        self.stop_clock(now);
        self.view = View::Paused;
        self.dock = None;
        self.play_selected = 0;
        self.hold = None;
        self.eject = None;
        self.show(now);
        self.rise(now);
        self.welcome_back(now);
        self.read_cards();
        if let Some(doubt) = doubt {
            self.say_for(8.0, doubt, now);
        }
    }

    /// The game comes up from the slot instead of from where the last one stood.
    fn rise(&mut self, now: f64) {
        self.before = None;
        self.changed = if self.prefs.reduced_motion { f64::MIN } else { now };
        self.animate(now, 0.45);
    }

    /// The device restarted since the game in the console ran, so it will start from the beginning.
    pub(crate) fn fresh(&self) -> bool {
        self.prefs.session.as_ref().is_some_and(|session| session.boot != self.boot)
    }

    pub(crate) fn resume(&mut self, now: f64) {
        let Some(game) = self.session_game().map(|index| self.games[index].clone()) else { return };
        // After a restart nothing runs any more, so the game starts from the beginning, in the
        // emulator that is chosen now.
        let running = !self.fresh();
        let player = self.prefs.session.as_ref().and_then(|session| session.player.clone());
        let player = player.filter(|_| running).or_else(|| self.player_of(&game));
        let disc = if running { self.disc_in() } else { self.disc_of(&game.id) };
        let disc = disc.map(|disc| disc.id.clone());
        if let Some(session) = &mut self.prefs.session {
            session.since = Some(now);
            session.boot = self.boot;
            session.player.clone_from(&player);
            session.disc = disc;
            session.kept = wall_ms();
        }
        self.start_meter();
        self.launch += 1;
        self.resuming = true;
        self.begun = false;
        self.show_playing(now);
        self.sound(Sound::Select);
        let uri = self.hand_over(&game, player.as_deref());
        self.launch_with(game.system, uri, player, self.launch, running);
    }

    /// Whether the player still wants this attempt. Asked right before the emulator opens.
    pub fn wanted(&self, launch: u32) -> bool {
        launch == self.launch && self.view == View::Playing
    }

    /// The emulator took the game.
    pub fn started(&mut self, launch: u32) {
        if launch == self.launch {
            let id = self.prefs.session.as_ref().map(|session| session.id.clone());
            if let Some(id) = id.filter(|_| !self.begun && !self.resuming) {
                *self.prefs.starts.entry(id).or_default() += 1;
                self.save();
            }
            self.begun = true;
            // A resume may come before the game it replaced was settled.
            self.settle();
        }
    }

    /// The game that leaves the slot for a new one waits on the shelf at once, which is saved,
    /// so it isn't lost if Android closes Cartigan before the emulator takes the new game. It
    /// stays in `replaced` too, to go back in if the new one doesn't start.
    fn leave_waiting(&mut self, old: Option<Session>) {
        self.replaced = None;
        let Some(old) = old else { return };
        let again = self.prefs.session.as_ref().is_some_and(|slot| slot.id == old.id);
        if !again && self.shelf.park(old.clone(), true).is_err() {
            // It can't wait, so it has left.
            self.after_eject(&old.id);
        }
        self.replaced = Some(old);
    }

    /// The emulator in the slot can run only one game, so any other game left in it is gone.
    pub(super) fn settle(&mut self) {
        self.replaced = None;
        let Some(slot) = self.prefs.session.clone() else { return };
        if let Some(player) = slot.player.as_deref() {
            for session in self.shelf.drop_package(suspend::package(player)) {
                if session.id != slot.id {
                    self.after_eject(&session.id);
                }
            }
        }
        self.save();
    }

    /// Puts back the game that a start replaced, after that start didn't happen.
    fn roll_back(&mut self) {
        let old = self.replaced.take();
        if let Some(old) = &old {
            self.shelf.drop_id(&old.id);
        }
        self.prefs.session = old;
        self.save();
    }

    /// A waiting game that already sits in this emulator, if there is one.
    fn waiting_in_emulator(&self, player: Option<&str>) -> Option<&crate::prefs::Session> {
        self.shelf
            .others()
            .iter()
            .find(|session| suspend::same_emulator(session.player.as_deref(), player))
    }

    /// Whether the lower screen is Android's main one, so that a game there covers Cartigan as usual.
    pub fn set_covered(&mut self, covered: bool) {
        if self.covered != covered {
            self.covered = covered;
            self.touch_state();
        }
    }

    /// Takes back an attempt that never reached the emulator.
    pub(super) fn withdraw(&mut self, now: f64) {
        self.leave_ritual(now);
        self.end_rehearsal(now);
        self.pending = None;
        if matches!(self.view, View::Ritual { .. }) {
            self.view = self.page();
            self.show(now);
        }
        if self.view != View::Playing || self.begun {
            return;
        }
        self.effects.retain(|effect| !matches!(effect, Effect::Launch { .. }));
        if !self.resuming {
            self.roll_back();
            self.view = self.page();
            self.show(now);
        }
    }

    pub(super) fn start_eject(&mut self, now: f64) {
        self.hold = None;
        if self.view == View::Tab(crate::app::Tab::Collection)
            && let Some(game) = self.game()
            && self.shelf.holds(&game.id)
        {
            return self.close_waiting(&game.id.clone(), now);
        }
        self.sound(Sound::Eject);
        if self.prefs.reduced_motion {
            self.put_away(now);
        } else if self.eject.is_none() {
            self.eject = Some(now);
            self.animate(now, EJECT);
        }
    }

    /// Takes the game out of the console and goes back to the collection.
    pub(crate) fn put_away(&mut self, now: f64) {
        self.stop_clock(now);
        self.close_panel(now);
        self.last_input = now;
        self.eject = None;
        self.view = self.page();
        self.quick.chosen = false;
        self.after_game();
        self.music.ejected = now;
        if let Some(session) = self.prefs.session.take() {
            self.after_eject(&session.id);
            self.save();
            self.rebuild_filters();
            self.apply_filter(Some(&session.id), now);
        }
        self.follow_folder(now, true);
        self.show(now);
        self.welcome_back(now);
        self.read_cards();
    }

    /// The platform couldn't start the game. A game that was in the console before another one
    /// was tried stays there; a game whose resume failed comes out.
    pub fn launch_failed(&mut self, launch: u32, reason: &str, now: f64) {
        if launch != self.launch {
            return;
        }
        if self.pending.is_some() {
            self.cancel_ritual(now);
        } else if self.resuming && self.prefs.session.is_some() {
            self.resuming = false;
            self.put_away(now);
        } else {
            self.roll_back();
            self.cancel_ritual(now);
        }
        // The error screen says why, so no toast repeats it.
        self.sound(Sound::Edge);
        self.show_problem(crate::error::Failure::of(reason), reason, now);
    }

    pub(crate) fn play_tools(&self) -> Vec<PlayTool> {
        let paused = self.view == View::Paused;
        let mut tools =
            if paused { vec![PlayTool::Resume, PlayTool::Browse] } else { vec![PlayTool::Volume] };
        if paused && self.prefs.recent.len() > 1 {
            tools.push(PlayTool::Swap);
        }
        if self.subject().is_some_and(|index| self.games[index].manual.is_some()) {
            tools.push(PlayTool::Manual);
        }
        tools.push(PlayTool::Notes);
        // On the only screen the game is in front of this page.
        if !paused && !self.is_alone() {
            tools.push(PlayTool::Beside);
            tools.push(PlayTool::Dim);
        }
        tools.push(PlayTool::Eject);
        tools
    }

    pub(super) fn use_play_tool(&mut self, tool: PlayTool, now: f64) {
        let round = self.view == View::Playing && tool != PlayTool::Eject;
        if round && self.bounce(Action::Play(tool), now) {
            return;
        }
        match tool {
            PlayTool::Volume => self.open_mixer(now),
            PlayTool::Beside => self.open_beside(now),
            PlayTool::Dim => {
                self.last_input = now - self.dim_after();
                self.animate(now, 0.02);
            }
            PlayTool::Manual => self.open_manual(),
            PlayTool::Notes => self.open_notes(now),
            PlayTool::Resume => self.resume(now),
            PlayTool::Swap => self.open_tray(now),
            PlayTool::Browse => {
                self.view = self.page();
                if self.inside {
                    self.follow_selection(now, true);
                } else {
                    self.follow_folder(now, true);
                }
                self.show(now);
                self.sound(Sound::Back);
            }
            PlayTool::Eject => {
                if self.view == View::Playing {
                    self.effects.push(Effect::ComeForward);
                    self.stop_clock(now);
                    self.view = View::Paused;
                    self.show(now);
                    self.rise(now);
                }
                self.start_eject(now);
            }
        }
    }
}

#[cfg(feature = "qa")]
impl App {
    /// QA only: shows the card for the reason, as a launch that failed would.
    pub fn qa_fail(&mut self, reason: &str, now: f64) {
        self.launch = self.launch.wrapping_add(1);
        let launch = self.launch;
        self.launch_failed(launch, reason, now);
    }

    /// QA only: panics inside a catch, so the real panic hook notes it.
    pub fn qa_panic() {
        let _ = std::panic::catch_unwind(|| panic!("QA forced panic"));
    }
}

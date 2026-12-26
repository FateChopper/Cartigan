//! Takes over a new library or a backup, and joins copies of the same game.

use std::collections::{BTreeMap, BTreeSet};

use cartigan_core::game::Game;
use cartigan_core::{systems, titles};

use super::{App, AppEntry, Disc, Discs, Effect, LibraryState, Panel, Tab, View};
use crate::kinds::Kind;
use crate::prefs::{Prefs, Session};
use crate::stage::Piece;
use crate::stamps::Stamps;

/// Whether a file is a game that Peanuts Native prepared for itself.
pub(super) fn is_prepared(game: &Game) -> bool {
    let path = game.path.to_ascii_lowercase();
    path.ends_with(".nup") || path.ends_with(".nutshell")
}

/// Puts the games of Peanuts Native among the Switch games. One that is there as a file of its own
/// too shows up once. The first answer says where its prepared version is, by the id that stays,
/// and the second which id each one that left had.
fn pair_prepared(games: &mut Vec<Game>) -> (BTreeMap<String, String>, Vec<(String, String)>) {
    let title = |game: &Game| titles::key(&titles::clean(&display_name(game)));
    // How often each title is there, among the files and among the prepared games.
    let mut counts: BTreeMap<(bool, String), usize> = BTreeMap::new();
    let mut files = Vec::new();
    for game in games.iter() {
        let prepared = is_prepared(game);
        if prepared || game.system == "Switch" {
            *counts.entry((prepared, title(game))).or_default() += 1;
        }
        if !prepared && game.system == "Switch" {
            files.push((titles::switch_id(&game.path), title(game), game.id.clone()));
        }
    }
    let twin = |game: &Game| {
        let (id, title) = (titles::switch_id(&game.path), title(game));
        if id.is_some()
            && let Some((.., file)) = files.iter().find(|(other, ..)| *other == id)
        {
            return Some(file.clone());
        }
        // Without a number on both sides, the title decides, if it can only mean one game.
        let once = |prepared| counts.get(&(prepared, title.clone())) == Some(&1);
        if title.is_empty() || !once(true) || !once(false) {
            return None;
        }
        let (other, _, file) = files.iter().find(|(_, name, _)| *name == title)?;
        (id.is_none() || other.is_none()).then(|| file.clone())
    };
    let (mut pairs, mut left) = (BTreeMap::new(), Vec::new());
    games.retain_mut(|game| {
        if !is_prepared(game) {
            return true;
        }
        game.system = "Switch".into();
        let Some(file) = twin(game) else { return true };
        left.push((game.id.clone(), file.clone()));
        pairs.insert(file, game.uri.clone());
        false
    });
    (pairs, left)
}

/// Puts the discs of a game in one case, if no playlist did that already. The first disc stays, and
/// the second answer says which id each one that left had, and the one it belongs to now.
fn stack_discs(games: &mut Vec<Game>) -> (Discs, Vec<(String, String)>) {
    let mut cases: BTreeMap<(String, String), Vec<(usize, usize)>> = BTreeMap::new();
    for (index, game) in games.iter().enumerate() {
        if let Some((number, rest)) = titles::disc_of(&game.path) {
            cases.entry((game.system.clone(), rest)).or_default().push((number, index));
        }
    }
    let (mut discs, mut left) = (Discs::new(), Vec::new());
    for case in cases.values_mut() {
        case.sort_unstable();
        // Two files with one number are two versions, and nobody can tell which belong together.
        if case.len() < 2 || case.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            continue;
        }
        let first = games[case[0].1].id.clone();
        let others = case[1..].iter().map(|(_, index)| (games[*index].id.clone(), first.clone()));
        left.extend(others);
        games[case[0].1].disc_count = Some(case.len());
        let disc = |(number, index): &(usize, usize)| {
            let Game { id, uri, .. } = &games[*index];
            Disc { id: id.clone(), uri: uri.clone(), number: *number }
        };
        discs.insert(first, case.iter().map(disc).collect());
    }
    let gone: BTreeSet<&String> = left.iter().map(|(from, _)| from).collect();
    games.retain(|game| !gone.contains(&game.id));
    (discs, left)
}

pub(crate) fn display_name(game: &Game) -> String {
    let cleaned = || Some(titles::clean(&game.title)).filter(|name| !name.is_empty());
    game.library_title.clone().or_else(cleaned).unwrap_or_else(|| game.title.clone())
}

impl App {
    pub fn set_games(&mut self, games: Vec<Game>, now: f64) {
        self.scanned = games;
        self.arrange_games(now);
    }

    /// What the scan of the folders found.
    pub fn scanned(&self) -> &[Game] {
        &self.scanned
    }

    pub(crate) fn arrange_games(&mut self, now: f64) {
        let mut games = self.scanned.clone();
        let owned = self.steam_games(&games);
        let same = self.same_on_steam(&games, &owned);
        games.extend(owned);
        let (prepared, left) = pair_prepared(&mut games);
        self.prepared = prepared;
        let (discs, others) = stack_discs(&mut games);
        self.discs = discs;
        self.joined = [left, others, same];
        self.join();
        let is_there = |id: &String| games.iter().any(|game| game.id == *id);
        if let Some(session) = &mut self.prefs.session
            && !is_there(&session.id)
            && let Some(disc) = session.disc.clone().filter(is_there)
        {
            // The other discs are gone, so the one in the console stands alone.
            session.id = disc;
        }
        let held = self.tray_choice().map(|game| game.id.clone());
        let first = self.games.is_empty();
        let current = self.game().map(|game| game.id.clone());
        // The keys are most of the work, so each is made once.
        let mut lined: Vec<_> = games
            .into_iter()
            .map(|game| {
                let name = self.name_for(&game);
                (titles::key(&name), name, game)
            })
            .collect();
        lined.sort_by(|(a, _, one), (b, _, other)| {
            (a, &one.system, &one.id).cmp(&(b, &other.system, &other.id))
        });
        let mut games = Vec::with_capacity(lined.len());
        (self.names, self.keys) = (Vec::new(), Vec::new());
        for (key, name, game) in lined {
            self.keys.push(key);
            self.names.push(name);
            games.push(game);
        }
        self.learn_words();
        self.games = games;
        self.library = LibraryState::Ready;
        self.stamps.due = true;
        self.clamp_log();
        self.art.clear();
        self.rebuild_filters();
        if first {
            self.filter = 0;
        }
        // The saver waits until the player saw what the scan found.
        self.last_input = now;
        // Everything has a new place, so what stood there can't leave in style.
        self.piece = Piece::Nothing;
        self.show_game(current.as_deref(), now);
        self.follow_folder(now, true);
        self.before = None;
        if self.pending.as_ref().is_some_and(|p| !self.games.iter().any(|g| g.id == p.id)) {
            self.pending = None;
            self.view = self.page();
        }
        if let Some(id) = held {
            self.refill_tray(&id);
        }
        // Android can close Cartigan while a game runs. The game is still in the console then.
        if self.session_game().is_none() {
            self.stop_clock(now);
            self.prefs.session = None;
            if matches!(self.view, View::Playing | View::Paused) {
                self.panel = Panel::Closed;
                self.eject = None;
                self.view = self.page();
            }
        } else if first && matches!(self.view, View::Tab(Tab::Home | Tab::Collection)) {
            self.pause(now);
        }
    }

    /// Hands on what is written down about entries that are part of another one now.
    pub(super) fn join(&mut self) {
        let joined = std::mem::take(&mut self.joined);
        for (from, to) in &joined[0] {
            // It ran in Peanuts Native, where its saves are.
            if self.prefs.play_seconds.contains_key(from) {
                let own = self.prefs.players.get(systems::PEANUTS).cloned();
                let own = own.filter(|choice| systems::is_peanuts(choice));
                let own = own.unwrap_or_else(|| systems::PEANUTS_APP.into());
                self.prefs.game_players.entry(to.clone()).or_insert(own);
            }
            self.hand_on(from, to);
        }
        for (from, to) in &joined[1] {
            if let Some(session) = self.prefs.session.as_mut().filter(|session| session.id == *from)
            {
                // The disc in the console stays the one that goes in.
                let disc = session.disc.get_or_insert_with(|| from.clone()).clone();
                self.prefs.discs.insert(to.clone(), disc);
            }
            self.hand_on(from, to);
        }
        for (from, to) in &joined[2] {
            self.hand_on(from, to);
        }
        self.joined = joined;
    }

    /// Everything that is written down about one entry goes to another one of the same game.
    fn hand_on(&mut self, from: &str, to: &str) {
        fn give<T>(map: &mut BTreeMap<String, T>, from: &str, to: &str) {
            if let Some(value) = map.remove(from) {
                map.entry(to.to_owned()).or_insert(value);
            }
        }
        let prefs = &mut self.prefs;
        let before = prefs.clone();
        if let Some(seconds) = prefs.play_seconds.remove(from) {
            *prefs.play_seconds.entry(to.to_owned()).or_default() += seconds;
        }
        if let Some(count) = prefs.starts.remove(from) {
            *prefs.starts.entry(to.to_owned()).or_default() += count;
        }
        for games in prefs.diary.values_mut() {
            if let Some(seconds) = games.remove(from) {
                *games.entry(to.to_owned()).or_default() += seconds;
            }
        }
        for games in std::iter::once(&mut prefs.favorites).chain(prefs.shelves.values_mut()) {
            if games.remove(from) {
                games.insert(to.to_owned());
            }
        }
        if let Some(at) = prefs.recent.iter().position(|id| id == from) {
            prefs.recent[at] = to.to_owned();
            let mut seen = BTreeSet::new();
            prefs.recent.retain(|id| seen.insert(id.clone()));
        }
        if let Some(note) = prefs.notes.remove(from) {
            let kept = prefs.notes.entry(to.to_owned()).or_default();
            if !kept.is_empty() {
                kept.push('\n');
            }
            kept.push_str(&note);
        }
        give(&mut prefs.finishes, from, to);
        give(&mut prefs.discs, from, to);
        give(&mut prefs.progress, from, to);
        give(&mut prefs.pages, from, to);
        give(&mut prefs.game_players, from, to);
        give(&mut prefs.game_seats, from, to);
        give(&mut prefs.game_speeds, from, to);
        for id in prefs.folder_covers.values_mut().filter(|id| *id == from) {
            to.clone_into(id);
        }
        if let Some(session) = prefs.session.as_mut().filter(|session| session.id == from) {
            to.clone_into(&mut session.id);
        }
        if *prefs != before {
            self.save();
        }
        if self.finds.contains_key(from) {
            give(&mut self.finds, from, to);
            self.effects.push(Effect::SaveFinds);
        }
    }

    pub fn set_apps(&mut self, apps: Vec<AppEntry>, now: f64) {
        let open = self.filters[self.filter].clone();
        self.installed.extend(apps.iter().map(|app| app.package.clone()));
        self.installed.retain(|package| apps.iter().any(|app| app.package == *package));
        self.kinds = apps.iter().map(Kind::of).collect();
        self.apps = apps;
        // Its last app can be gone.
        self.app_kind = self.app_kind.filter(|kind| self.kinds.contains(kind));
        self.apps_ready = true;
        self.rebuild_filters();
        // The open folder can lose its last app.
        if self.filters[self.filter] != open {
            if matches!(self.view, View::Tab(Tab::Apps)) {
                self.view = self.page();
            }
            self.apply_filter(None, now);
        }
        self.app_selected = self.app_selected.min(self.apps_shown().len().saturating_sub(1));
        self.follow_folder(now, true);
        self.follow_apps(now);
        self.revision += 1;
    }

    /// Everything the player chose, wrote and played, for a file of their own.
    pub fn backup(&self) -> String {
        format!("{{\"cartigan\":1,\"choices\":{}}}", self.prefs.to_json())
    }

    /// The choices in a backup, or `None` if `text` isn't one.
    pub fn read_backup(text: &str) -> Option<Prefs> {
        let file: serde_json::Value = serde_json::from_str(text).ok()?;
        file.get("cartigan")?;
        Prefs::parse(&file.get("choices")?.to_string())
    }

    /// Brings back a backup. The game in the console and the clock stay as they are. Returns
    /// whether `text` was a backup.
    pub fn restore(&mut self, text: &str, now: f64) -> bool {
        let Some(prefs) = Self::read_backup(text) else {
            self.say("That file isn't a Cartigan backup, so nothing changed.", now);
            return false;
        };
        self.take_over(prefs, now);
        self.say("Your choices and notes are back.", now);
        true
    }

    /// Brings back the copy from before the last update, or undoes that.
    pub fn go_back(&mut self, prefs: Prefs, undo: bool, now: f64) {
        self.returned = !undo;
        self.take_over(prefs, now);
        let text = if undo {
            "Everything is as it was before you went back."
        } else {
            "Everything is as it was before the update."
        };
        self.say(text, now);
    }

    fn take_over(&mut self, mut prefs: Prefs, now: f64) {
        self.close_panel(now);
        prefs.session = self.prefs.session.take();
        prefs.usual_speed = self.prefs.usual_speed.take();
        let shelf = prefs.steam_library != self.prefs.steam_library;
        if let Some(Session { id, disc: Some(disc), .. }) = &prefs.session {
            prefs.discs.insert(id.clone(), disc.clone());
        }
        self.prefs = prefs;
        self.stamps = Stamps { due: true, ..Stamps::default() };
        // They can be from before the discs of a game shared a case.
        self.join();
        if shelf {
            self.gather(now);
        }
        let id = self.game().map(|game| game.id.clone());
        self.rebuild_filters();
        self.show_game(id.as_deref(), now);
        self.follow_folder(now, true);
        self.save();
    }
}

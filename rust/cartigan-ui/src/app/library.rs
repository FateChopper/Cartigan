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

// One position per game, without a second copy of each ID. Keep the first
// position for duplicate IDs, just as a forward search through the list does.
fn positions_by_id(games: &[Game]) -> Box<[u32]> {
    let Ok(count) = u32::try_from(games.len()) else { return Box::default() };
    if count <= 32 {
        return Box::default();
    }
    let mut positions: Vec<_> = (0..count).collect();
    positions.sort_unstable_by_key(|&i| (&games[i as usize].id, i));
    positions.into_boxed_slice()
}

/// Up to 0.37, Cartigan listed the player's Steam library, under IDs of its own. What was written
/// down about such a game goes to a file of the same game.
fn once_owned(files: &[Game]) -> Vec<(String, String)> {
    let files = files.iter().filter(|game| game.system == systems::STEAM);
    let mut same: Vec<(String, String)> = files
        .filter_map(|game| {
            let number = systems::steam_number(&game.uri)?;
            Some((format!("steam:{number}"), game.id.clone()))
        })
        .collect();
    // Only the first of two files with the same number gets it.
    same.sort();
    same.dedup_by(|b, a| a.0 == b.0);
    same
}

impl App {
    /// Resolve saved IDs against the current library. Small collections need no index.
    pub(crate) fn index_of(&self, id: &str) -> Option<usize> {
        if self.by_id.is_empty() {
            return self.games.iter().position(|game| game.id == id);
        }
        let at = self.by_id.partition_point(|&i| self.games[i as usize].id.as_str() < id);
        let i = *self.by_id.get(at)? as usize;
        (self.games[i].id == id).then_some(i)
    }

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
        let same = once_owned(&games);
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
        self.names = Vec::with_capacity(lined.len());
        self.keys = Vec::with_capacity(lined.len());
        for (key, name, game) in lined {
            self.keys.push(key);
            self.names.push(name);
            games.push(game);
        }
        self.learn_words();
        self.games = games;
        self.by_id = positions_by_id(&self.games);
        self.refresh_guest_game();
        self.library = LibraryState::Ready;
        // Once there are games, an empty library later asks for the folders again.
        if self.prefs.skipped_setup && !self.games.is_empty() {
            self.prefs.skipped_setup = false;
            self.save();
        }
        self.stamps.due = true;
        self.clamp_log();
        self.art.clear();
        self.sources = self.find_sources();
        self.merged_away = self.copies_to_merge();
        self.rebuild_filters();
        if first {
            self.filter = 0;
        }
        // What the scan found is news, so the screens are lit and quick again.
        self.last_input = now;
        // Everything has a new place, so what stood there can't leave in style.
        self.piece = Piece::Nothing;
        self.rewind = None;
        self.show_game(current.as_deref(), now);
        self.follow_folder(now, true);
        self.before = None;
        if self.pending.as_ref().is_some_and(|p| self.index_of(&p.id).is_none()) {
            self.pending = None;
            self.view = self.page();
        }
        if let Some(id) = held {
            self.refill_tray(&id);
        }
        let gone: Vec<String> = self
            .shelf
            .others()
            .iter()
            .filter(|session| self.index_of(&session.id).is_none())
            .map(|session| session.id.clone())
            .collect();
        for id in gone {
            self.shelf.drop_id(&id);
            self.after_eject(&id);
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
        self.book_page.hand_on(&mut prefs.guestbook, from, to);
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
        if let Some(Session { id, disc: Some(disc), .. }) = &prefs.session {
            prefs.discs.insert(id.clone(), disc.clone());
        }
        self.prefs = prefs;
        self.stamps = Stamps { due: true, ..Stamps::default() };
        // They can be from before the discs of a game shared a case.
        self.join();
        let id = self.game().map(|game| game.id.clone());
        self.rebuild_filters();
        self.show_game(id.as_deref(), now);
        self.follow_folder(now, true);
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Filter;
    use crate::prefs::{Arrange, Sort};
    use crate::text::Fonts;

    // Deliberately give the file IDs, titles and systems different orders.
    fn games(count: usize) -> Vec<Game> {
        (0..count)
            .map(|i| Game {
                id: format!("file-{:08}", (i * 7919) % 100_003),
                title: format!("Tide {:06}", count - i),
                system: if i % 2 == 0 { "GBA" } else { "SNES" }.into(),
                ..Game::default()
            })
            .collect()
    }

    #[test]
    fn lookup_matches_first_visible_copy_across_rescans() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        for count in [0, 1, 32, 33, 129, 65, 12, 0] {
            let mut rows = games(count);
            if count > 2 {
                rows[0].id = "共同".into();
                rows[count - 1].id = "共同".into();
            }
            app.set_games(rows, 0.);
            assert_eq!(app.by_id.len(), if count > 32 { count } else { 0 });
            for id in app.games.iter().map(|g| g.id.as_str()).chain(["", "file-00000001", "🟠"]) {
                let first = app.games.iter().position(|game| game.id == id);
                assert_eq!(app.index_of(id), first);
            }
        }
    }

    #[test]
    fn tray_and_inserted_game_survive_reordering_and_a_smaller_scan() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        let mut rows = games(101);
        let id = rows[3].id.clone();
        let second = rows[50].id.clone();
        app.prefs.recent = vec!["removed".into(), id.clone(), second.clone()];
        app.set_games(rows.clone(), 0.);
        let session = Session {
            id: id.clone(),
            since: None,
            played: 12.,
            player: None,
            disc: None,
            boot: 1,
            kept: 0,
        };
        app.prefs.session = Some(session.clone());
        app.open_tray(1.);
        assert_eq!(app.tray_choice().unwrap().id, second);
        rows[3].title = "A new first title".into();
        rows[50].title = "Z last title".into();
        app.set_games(rows, 2.);
        assert_eq!(app.session_game(), Some(0));
        assert_eq!(app.tray_games().collect::<Vec<_>>(), [0, 100]);
        assert_eq!(app.tray_choice().unwrap().id, second);
        app.close_panel(3.);
        for sort in Sort::ALL {
            app.prefs.folder_sorts.insert("all".into(), sort);
            for view in [Arrange::Grid, Arrange::Categories] {
                app.prefs.arrange = view;
                app.reveal(&Filter::All, &second, 4.);
                assert_eq!(app.game().unwrap().id, second);
                assert_eq!(app.prefs.session.as_ref(), Some(&session));
            }
        }
        app.reveal(&Filter::Recent, &second, 5.);
        assert_eq!(app.game().unwrap().id, second);
        app.open_tray(6.);
        app.set_games(games(20), 7.);
        assert!(app.by_id.is_empty());
        assert_eq!(app.tray_choice().unwrap().id, id);
        assert_eq!(app.prefs.session.as_ref(), Some(&session));
    }

    // Run separately, in an optimized build. These are lookup times, not device frame times.
    #[test]
    #[ignore = "host timing sample for 30,000 games"]
    fn measure_tray_lookups() {
        use std::hint::black_box;
        use std::time::Instant;

        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.set_games(games(30_000), 0.);
        // One ID from each eighth of the collection, plus a paused title near the end.
        app.prefs.recent = (0..8).map(|n| app.games[n * 3750 + 1875].id.clone()).collect();
        app.prefs.session = Some(Session {
            id: app.games[28_500].id.clone(),
            since: None,
            played: 10.,
            player: None,
            disc: None,
            boot: 1,
            kept: 0,
        });
        app.open_tray(1.);
        let sample = |app: &App| {
            let mut times = [0u128; 101];
            for t in &mut times {
                let start = Instant::now();
                let sum = black_box(app).tray_games().sum::<usize>();
                let inserted = black_box(app).session_game();
                *t = start.elapsed().as_nanos();
                assert_eq!((sum, inserted), (120_000, Some(28_500)));
            }
            times.sort_unstable();
            (times[50], times[95])
        };
        app.by_id = Box::default();
        let linear = sample(&app);
        let start = Instant::now();
        app.by_id = positions_by_id(&app.games);
        let build = start.elapsed();
        let indexed = sample(&app);
        eprintln!(
            "8 tray + 1 session, ns (median, p95): linear {linear:?}, indexed {indexed:?}, build {build:?}, {} index bytes",
            std::mem::size_of_val(&*app.by_id)
        );
    }
}

//! What is in each folder, in which order, and how folders open and close.

use std::collections::{BTreeMap, BTreeSet};

use cartigan_core::titles;

use super::change::next_of;
use super::{App, AppEntry, Filter, Folder, Panel, Tab, View};
use crate::audio::Sound;
use crate::layout;
use crate::prefs::{Arrange, Progress, Sort};
use crate::quick;
use crate::stage::Piece;
use crate::theme::{Color, FOLDERS};
use crate::tween::Tween;

/// Both lists in one: the first in its order, and what only the second has behind its neighbor there.
pub(super) fn joined(first: &[String], second: &[String]) -> Vec<String> {
    let mut all = first.to_vec();
    let mut at = 0;
    for key in second {
        if let Some(place) = all.iter().position(|k| k == key) {
            at = place + 1;
        } else {
            all.insert(at, key.clone());
            at += 1;
        }
    }
    all
}

/// Games in the Recent folder.
const RECENT: usize = 12;
/// The saved name of a folder: a word, or a prefix and the rest. Search results aren't a folder.
enum SavedKey<'a> {
    Word(&'static str),
    Prefixed(&'static str, &'a str),
}

fn saved_key(filter: &Filter) -> Option<SavedKey<'_>> {
    Some(match filter {
        Filter::All => SavedKey::Word("all"),
        Filter::Favorites => SavedKey::Word("favorites"),
        Filter::Recent => SavedKey::Word("recent"),
        Filter::Media => SavedKey::Word("media"),
        Filter::Android => SavedKey::Word("android"),
        Filter::Progress(stage) => SavedKey::Prefixed("progress:", stage.label()),
        Filter::Shelf(name) => SavedKey::Prefixed("shelf:", name),
        Filter::System(name) => SavedKey::Prefixed("system:", name),
        Filter::Source(link) => SavedKey::Prefixed("source:", link),
        Filter::Search => return None,
    })
}

/// Whether a saved key names this folder, without building the key.
fn key_is(key: &str, filter: &Filter) -> bool {
    match saved_key(filter) {
        Some(SavedKey::Word(word)) => key == word,
        Some(SavedKey::Prefixed(prefix, rest)) => key.strip_prefix(prefix) == Some(rest),
        None => false,
    }
}

/// Names a folder in the saved choices. Search results aren't a folder.
fn folder_key(filter: &Filter) -> Option<String> {
    Some(match saved_key(filter)? {
        SavedKey::Word(word) => word.into(),
        SavedKey::Prefixed(prefix, rest) => format!("{prefix}{rest}"),
    })
}

impl App {
    /// Lists the folders again after the games, the apps or the player's groups changed.
    pub(crate) fn rebuild_filters(&mut self) {
        let current = self.filters.get(self.filter).cloned();
        let standing = match self.piece {
            Piece::Folder(index) => self.filters.get(index).cloned(),
            _ => None,
        };
        let present: BTreeSet<&str> = self.games.iter().map(|game| game.system.as_str()).collect();
        let known = |id: &String| self.index_of(id).is_some();
        let mut filters = vec![Filter::All];
        if self.prefs.favorites.iter().any(known) {
            filters.push(Filter::Favorites);
        }
        if self.prefs.recent.iter().any(known) {
            filters.push(Filter::Recent);
        }
        if self.apps.iter().any(|app| app.media) {
            filters.push(Filter::Media);
        }
        let stands = |stage: &Progress| {
            self.prefs.progress.iter().any(|(id, own)| own == stage && known(id))
        };
        filters.extend(Progress::ALL.into_iter().filter(stands).map(Filter::Progress));
        let shelves = self.prefs.shelves.iter().filter(|(_, games)| games.iter().any(known));
        filters.extend(shelves.map(|(name, _)| Filter::Shelf(name.clone())));
        // Systems by name, whether Cartigan knows them or the player imported them.
        let mut names: Vec<&str> = present.into_iter().collect();
        names.sort_by_cached_key(|name| name.to_lowercase());
        filters.extend(names.into_iter().map(|name| Filter::System(name.to_owned())));
        if !self.prefs.merge_folders && self.sources.len() > 1 {
            filters.extend(self.sources.iter().map(|(link, _)| Filter::Source(link.clone())));
        }
        if !self.apps.is_empty() {
            filters.push(Filter::Android);
        }
        // Folders go in the player's order. New ones join behind their usual neighbor.
        let usual: Vec<String> = filters.iter().filter_map(folder_key).collect();
        let order = joined(&self.prefs.folder_order, &usual);
        let place = |filter: &Filter| {
            let key = folder_key(filter);
            order.iter().position(|k| Some(k) == key.as_ref()).unwrap_or(order.len())
        };
        filters.sort_by_key(place);
        if !self.query.is_empty() {
            filters.push(Filter::Search);
        }
        self.filter =
            filters.iter().position(|filter| Some(filter) == current.as_ref()).unwrap_or(0);
        self.filters = filters;
        // The upper screen knows its folder by place too.
        if let Piece::Folder(index) = &mut self.piece {
            let place = self.filters.iter().position(|filter| Some(filter) == standing.as_ref());
            *index = place.unwrap_or(self.filter);
            self.before = None;
        }
        self.closed = (0..self.filters.len()).map(|index| self.close(index)).collect();
        self.app_selected = self.app_selected.min(self.apps_shown().len().saturating_sub(1));
    }

    /// What a folder looks like while it is closed.
    fn close(&self, index: usize) -> Folder {
        let filter = &self.filters[index];
        let games = self.matching(filter);
        let key = folder_key(filter);
        let count = match filter {
            Filter::Media => self.apps.iter().filter(|app| app.media).count(),
            Filter::Android => self.apps.len(),
            _ => games.len(),
        };
        let of = |map: &BTreeMap<String, usize>| map.get(key.as_ref()?).copied();
        let chosen = of(&self.prefs.folder_colors);
        let tint = key.as_ref().and_then(|key| self.prefs.folder_tints.get(key).copied());
        // Colors go by the usual order, so moving a folder doesn't change its color.
        let usual = match filter {
            Filter::All | Filter::Search => 0,
            Filter::Favorites => 1,
            Filter::Recent => 2,
            Filter::Media => 3,
            Filter::Android => 11,
            Filter::Progress(stage) => 5 + *stage as usize,
            Filter::Shelf(name) => 5 + name.bytes().map(usize::from).sum::<usize>(),
            Filter::System(name) => {
                let before = |f: &&Filter| matches!(f, Filter::System(other) if other < name);
                4 + self.filters.iter().filter(before).count()
            }
            Filter::Source(link) => {
                12 + self.sources.iter().position(|(own, _)| own == link).unwrap_or(0)
            }
        };
        let color = tint.unwrap_or(FOLDERS[chosen.unwrap_or(usual) % FOLDERS.len()].1);
        // The game that the player put in front comes first.
        let front = key.as_ref().and_then(|key| self.prefs.folder_covers.get(key));
        let front = front.and_then(|id| games.iter().copied().find(|i| self.games[*i].id == *id));
        let inside = match filter {
            Filter::Media => (0..self.apps.len()).filter(|i| self.apps[*i].media).take(3).collect(),
            Filter::Android => (0..self.apps.len()).take(3).collect(),
            _ => front
                .into_iter()
                .chain(games.into_iter().filter(|game| Some(*game) != front))
                .take(3)
                .collect(),
        };
        Folder { count, inside, color }
    }

    /// The games in a folder, in the order they are shown.
    pub(crate) fn matching(&self, filter: &Filter) -> Vec<usize> {
        let mut games = self.members(filter);
        let id = |game: &usize| &self.games[*game].id;
        match self.sort_of(filter) {
            Sort::Original => {}
            // The library is sorted by title.
            Sort::Title => games.sort_unstable(),
            Sort::TitleBack => games.sort_unstable_by(|a, b| b.cmp(a)),
            Sort::Recent => {
                let recent = &self.prefs.recent;
                let place = |game: &usize| recent.iter().position(|other| other == id(game));
                games.sort_by_cached_key(|game| place(game).unwrap_or(usize::MAX));
            }
            Sort::MostPlayed => {
                let played = |game: &usize| self.prefs.play_seconds.get(id(game)).copied();
                games.sort_by_cached_key(|game| std::cmp::Reverse(played(game).unwrap_or(0)));
            }
            Sort::System => games.sort_by_key(|game| &self.games[*game].system),
        }
        if self.arrange_of(filter) == Arrange::Categories {
            games.sort_by_key(|game| &self.games[*game].system);
        }
        games
    }

    pub(super) fn sort_of(&self, filter: &Filter) -> Sort {
        let key = folder_key(filter);
        key.and_then(|key| self.prefs.folder_sorts.get(&key).copied()).unwrap_or_default()
    }

    fn arrange_of(&self, filter: &Filter) -> Arrange {
        // A wide scene has one row for them.
        if self.is_wide() {
            return Arrange::Grid;
        }
        // Search results are few and change with every letter.
        let Some(key) = folder_key(filter) else { return Arrange::Grid };
        self.prefs.folder_views.get(&key).copied().unwrap_or(self.prefs.arrange)
    }

    /// How the open folder shows its games.
    pub(crate) fn arrange(&self) -> Arrange {
        self.arrange_of(&self.filters[self.filter])
    }

    /// The systems in the open folder, with the games of each. Only in order when the folder shows
    /// them as categories.
    pub(crate) fn categories(&self) -> Vec<(&str, std::ops::Range<usize>)> {
        let mut all: Vec<(&str, std::ops::Range<usize>)> = Vec::new();
        for (place, game) in self.shown.iter().enumerate() {
            let system = self.games[*game].system.as_str();
            match all.last_mut() {
                Some((name, range)) if *name == system => range.end = place + 1,
                _ => all.push((system, place..place + 1)),
            }
        }
        all
    }

    /// The games that the page lists: all of them, or those of one system.
    pub(crate) fn span(&self) -> std::ops::Range<usize> {
        if self.arrange() == Arrange::Categories {
            let all = self.categories();
            if let Some((_, range)) = all.into_iter().find(|(_, r)| r.contains(&self.selected)) {
                return range;
            }
        }
        0..self.shown.len()
    }

    pub(crate) fn folder_key(&self) -> Option<String> {
        folder_key(&self.filters[self.filter])
    }

    fn members(&self, filter: &Filter) -> Vec<usize> {
        let all = (0..self.games.len()).filter(|i| !self.merged_away.contains_key(i));
        // What the player marked on any copy shows on the copy that stands for it, once.
        let marked = |on: &dyn Fn(&usize) -> bool| self.stand_ins((0..self.games.len()).filter(on));
        match filter {
            Filter::All => all.collect(),
            Filter::Favorites => marked(&|i| self.prefs.favorites.contains(&self.games[*i].id)),
            Filter::Recent => {
                let recent = self.prefs.recent.iter().filter_map(|id| self.index_of(id));
                let mut found = self.stand_ins(recent);
                found.truncate(RECENT);
                found
            }
            Filter::Progress(stage) => {
                marked(&|i| self.prefs.progress.get(&self.games[*i].id) == Some(stage))
            }
            Filter::Shelf(name) => {
                let games = self.prefs.shelves.get(name);
                marked(&|i| games.is_some_and(|ids| ids.contains(&self.games[*i].id)))
            }
            Filter::System(name) => all.filter(|i| self.games[*i].system == *name).collect(),
            Filter::Source(link) => {
                all.filter(|i| crate::merge::source_of_game(&self.games[*i]) == link).collect()
            }
            Filter::Search => {
                let query = titles::key(&self.query);
                let systems: BTreeMap<&str, String> = self
                    .games
                    .iter()
                    .map(|game| game.system.as_str())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .map(|system| (system, titles::key(system)))
                    .collect();
                let words: Vec<&str> = query.split(' ').filter(|word| !word.is_empty()).collect();
                // Every word counts, wherever it is: "mario 64" and "zelda snes" both work.
                let mut found: Vec<usize> = all
                    .filter(|i| {
                        let system = &systems[self.games[*i].system.as_str()];
                        let fits = |word: &&str| {
                            self.keys[*i].contains(word)
                                || system.split(' ').any(|own| own == *word)
                        };
                        self.keys[*i].contains(&query) || words.iter().all(fits)
                    })
                    .collect();
                // Titles that start with it come first, then those with a word that does.
                found.sort_by_key(|i| {
                    let title = &self.keys[*i];
                    let inside =
                        title.split(' ').any(|word| words.iter().any(|w| word.starts_with(w)));
                    (!title.starts_with(&query), !inside)
                });
                found
            }
            Filter::Media | Filter::Android => Vec::new(),
        }
    }

    /// The apps in the open folder.
    pub(crate) fn apps_shown(&self) -> Vec<usize> {
        let media = self.filters[self.filter] == Filter::Media;
        let fits = |index: &usize| match self.app_kind {
            _ if media => self.apps[*index].media,
            Some(kind) => self.kinds[*index] == kind,
            None => true,
        };
        (0..self.apps.len()).filter(fits).collect()
    }

    pub(crate) fn chosen_app(&self) -> Option<&AppEntry> {
        self.apps.get(*self.apps_shown().get(self.app_selected)?)
    }

    pub(crate) fn folder_color(&self, index: usize) -> Color {
        // The folder of the last game is like the one of its system.
        let index = if index == quick::LAST { self.quick_system() } else { index };
        Color::hex(self.closed.get(index).map_or(FOLDERS[0].1, |folder| folder.color))
    }

    pub(crate) fn apply_filter(&mut self, keep: Option<&str>, now: f64) {
        let filter = &self.filters[self.filter];
        self.shown = self.matching(filter);
        self.selected = keep
            .and_then(|id| {
                let game = self.index_of(id)?;
                // A copy merged away is shown as the copy that stands for it.
                let game = *self.merged_away.get(&game).unwrap_or(&game);
                self.shown.iter().position(|index| *index == game)
            })
            .unwrap_or(0);
        self.follow_selection(now, true);
        self.show(now);
    }

    /// Keeps a game selected after the library changed. A game in the player's hand stays there,
    /// if need be by going to the page of all games.
    pub(super) fn show_game(&mut self, id: Option<&str>, now: f64) {
        // Another game can have its place in the list now.
        self.rewind = None;
        self.apply_filter(id, now);
        let in_hand = matches!(self.view, View::Inspect | View::Manual { .. });
        let shows = |app: &Self| app.game().map(|game| game.id.as_str()) == id;
        if !in_hand || shows(self) {
            return;
        }
        self.filter = self.place_of(&Filter::All);
        self.apply_filter(id, now);
        if !shows(self) {
            self.panel = Panel::Closed;
            self.view = self.page();
        }
    }

    /// The name the player gave a folder, found without building its key.
    pub(crate) fn custom_label(&self, index: usize) -> Option<&str> {
        let filter = &self.filters[index];
        self.prefs
            .folder_names
            .iter()
            .find(|(key, _)| key_is(key, filter))
            .map(|(_, name)| name.as_str())
    }

    pub(crate) fn filter_label(&self, index: usize) -> String {
        let name = folder_key(&self.filters[index]);
        if let Some(name) = name.and_then(|key| self.prefs.folder_names.get(&key)) {
            return name.clone();
        }
        self.usual_label(index)
    }

    pub(crate) fn usual_label(&self, index: usize) -> String {
        self.usual_title(index).into_owned()
    }

    /// The usual name of a folder, borrowed unless it is a search.
    pub(crate) fn usual_title(&self, index: usize) -> std::borrow::Cow<'_, str> {
        use std::borrow::Cow;
        match &self.filters[index] {
            Filter::All => Cow::Borrowed("All games"),
            Filter::Favorites => Cow::Borrowed("Favorites"),
            Filter::Recent => Cow::Borrowed("Recent"),
            Filter::Media => Cow::Borrowed("Media"),
            Filter::Android => Cow::Borrowed("Android"),
            Filter::Progress(stage) => Cow::Borrowed(stage.label()),
            Filter::Shelf(name) | Filter::System(name) => Cow::Borrowed(name),
            Filter::Source(link) => Cow::Owned(self.source_label(link)),
            Filter::Search => Cow::Owned(format!("“{}”", self.query)),
        }
    }

    pub(crate) fn place_of(&self, filter: &Filter) -> usize {
        self.filters.iter().position(|f| f == filter).unwrap_or(0)
    }

    /// Chooses a folder on the home page without opening it.
    pub(crate) fn choose_folder(&mut self, index: usize, now: f64) {
        let quick = self.is_quick();
        if index == self.filter && !quick || index >= self.filters.len() {
            return self.sound(Sound::Edge);
        }
        self.glide(self.home_place(), now);
        self.quick.chosen = false;
        self.forward = quick || index > self.filter;
        self.filter = index;
        self.app_selected = 0;
        self.app_scroll = Tween::still(0.0);
        self.apply_filter(None, now);
        self.swap(now);
        self.follow_folder(now, false);
        self.sound(Sound::Move);
    }

    /// Goes from one open folder to another.
    pub(super) fn change_folder(&mut self, index: usize, now: f64) {
        if index == self.filter || index >= self.filters.len() {
            return self.sound(Sound::Edge);
        }
        let keep = self.game().map(|game| game.id.clone());
        self.forward = index > self.filter;
        self.filter = index;
        self.inside = true;
        self.view = self.page();
        self.app_scroll = Tween::still(0.0);
        self.app_selected = 0;
        self.apply_filter(keep.as_deref(), now);
        self.swap(now);
        self.follow_folder(now, false);
        self.sound(Sound::Slide);
    }

    /// Goes to a game in a folder, from wherever the player is.
    pub(crate) fn reveal(&mut self, filter: &Filter, id: &str, now: f64) {
        self.quick.chosen = false;
        self.filter = self.place_of(filter);
        self.inside = true;
        self.dock = None;
        self.view = self.page();
        self.apply_filter(Some(id), now);
        self.follow_folder(now, true);
    }

    pub(crate) fn open_folder(&mut self, now: f64) {
        self.inside = true;
        self.quick.chosen = false;
        self.dock = None;
        if !self.railed() {
            self.opened = now;
        }
        self.view = self.page();
        self.follow_folder(now, true);
        self.show(now);
        self.sound(Sound::CaseOpen);
    }

    pub(crate) fn close_folder(&mut self, now: f64) {
        self.inside = false;
        self.dock = None;
        self.view = View::Tab(Tab::Home);
        if self.filters[self.filter] == Filter::Search {
            self.query.clear();
            self.rebuild_filters();
            self.apply_filter(None, now);
        }
        self.follow_folder(now, true);
        self.show(now);
        self.sound(Sound::CaseClose);
    }

    /// Keeps the chosen folder on screen.
    pub(crate) fn follow_folder(&mut self, now: f64, jump: bool) {
        let home = layout::home(self);
        let step =
            if home.has_leaves() && self.scheme().is_some() { home.step() } else { home.columns };
        let row = (self.home_place() / step) as f32;
        // The one before and the one behind stay in sight.
        let near: f32 = if home.visible > 3.0 && !home.across { 0.6 } else { 0.0 };
        // While a direction is held the page runs behind, so it goes on by one more and a little
        // faster. Else the chosen folder would be over the edge all the way.
        let runs = !jump && now < self.rail.end();
        let near = if runs { near.max(((home.visible - 1.0) / 2.0).clamp(0.0, 1.0)) } else { near };
        // The last game can stand before the first folder.
        let room = self.quick_room();
        let low = (row + 1.0 + near - home.visible).max(-room);
        let scroll = match self.rail.target().clamp(low, (row - near).max(low)) {
            _ if room > 0.0 && self.holds_quick() => -room,
            // It stays in sight next to the first folders if both have room.
            _ if room > 0.0 && row == 0.0 => low.min(0.0),
            scroll => scroll,
        };
        let scroll = scroll.min(home.limit(self.home_count()));
        let time = match runs {
            _ if jump => 0.0,
            true if home.visible < 2.0 => 0.12,
            true => 0.2,
            false => 0.28,
        };
        self.rail.go(now, scroll, self.seconds(time));
    }

    /// Shows the same game after the folder got another order or layout.
    pub(super) fn rearrange(&mut self, now: f64) {
        let id = self.game().map(|game| game.id.clone());
        self.rebuild_filters();
        // A closed folder always starts at its first game.
        self.apply_filter(id.as_deref().filter(|_| self.inside), now);
    }

    /// Shows the open folder in the next way there is.
    pub(crate) fn next_layout(&mut self, now: f64) {
        if self.is_wide() {
            return self.sound(Sound::Edge);
        }
        let Some(key) = self.folder_key() else { return self.sound(Sound::Edge) };
        let next = next_of(&Arrange::ALL, self.arrange(), true);
        self.prefs.folder_views.insert(key, next);
        self.rearrange(now);
        // The passage brings the games, so they don't come in by themselves, too.
        self.swapped = f64::MIN;
        self.animate(now, 0.05);
        self.say(next.label(), now);
        self.sound(Sound::Select);
        self.save();
    }

    pub(super) fn move_folder(&mut self, later: bool, now: f64) {
        let last = self.filters.iter().rposition(|f| *f != Filter::Search).unwrap_or(0);
        let to = if later { self.filter + 1 } else { self.filter.wrapping_sub(1) };
        if to > last || self.filter > last {
            return self.sound(Sound::Edge);
        }
        let mut order: Vec<String> = self.filters.iter().filter_map(folder_key).collect();
        order.swap(self.filter, to);
        // A folder whose card is out keeps its place.
        self.prefs.folder_order = joined(&order, &self.prefs.folder_order);
        self.rebuild_filters();
        self.piece = Piece::Folder(self.filter);
        self.before = None;
        self.follow_folder(now, false);
        self.save();
        self.sound(Sound::Move);
        self.animate(now, 0.3);
    }

    /// Opens the folder with every app.
    pub(crate) fn open_apps(&mut self, now: f64) {
        let index = self.place_of(&Filter::Android);
        if self.filters[index] != Filter::Android {
            self.say("Still looking for your apps. Try again in a moment.", now);
            return self.sound(Sound::Edge);
        }
        self.filter = index;
        self.app_kind = None;
        self.app_selected = 0;
        self.app_scroll = Tween::still(0.0);
        self.apply_filter(None, now);
        self.open_folder(now);
    }
}

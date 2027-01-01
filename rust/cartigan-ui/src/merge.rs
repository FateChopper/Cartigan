//! Several ROMs folders as one library, where a file that is in two of them shows once, or each
//! folder on its own.

use std::collections::{BTreeMap, BTreeSet};

use cartigan_core::health;

use crate::app::App;
use crate::prefs::Progress;

/// The link of the picked folder that a game was found in, or nothing for a game that came
/// from no picked folder.
pub(crate) fn source_of(uri: &str) -> &str {
    uri.split_once("/document/").map_or("", |(tree, _)| tree)
}

/// A picked folder's own name, such as `ROMs`, and its storage, from its link.
fn folder_name(link: &str) -> (String, String) {
    let id = decode(link.rsplit_once("/tree/").map_or(link, |(_, id)| id));
    let (volume, path) = id.split_once(':').unwrap_or(("", id.as_str()));
    let name = path.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
    let volume = if volume == "primary" { "Internal" } else { volume };
    (if name.is_empty() { volume.to_owned() } else { name.to_owned() }, volume.to_owned())
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let pair = bytes.get(at + 1..at + 3).and_then(|pair| std::str::from_utf8(pair).ok());
        match (bytes[at], pair.and_then(|pair| u8::from_str_radix(pair, 16).ok())) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

impl App {
    /// The picked folders that have games, in the order their games came, each with its name,
    /// and its storage beside it when two have the same name. Worked out once per scan.
    pub(crate) fn find_sources(&self) -> Vec<(String, String)> {
        let mut seen = BTreeSet::new();
        let links = self.games.iter().map(|game| source_of(&game.uri));
        let links: Vec<&str> =
            links.filter(|link| !link.is_empty() && seen.insert(*link)).collect();
        let names: Vec<(String, String)> = links.iter().map(|link| folder_name(link)).collect();
        let label = |(name, volume): &(String, String)| {
            let twins = names.iter().filter(|(other, _)| other == name).count();
            if twins > 1 && !volume.is_empty() {
                format!("{name} ({volume})")
            } else {
                name.clone()
            }
        };
        links.iter().zip(&names).map(|(link, name)| ((*link).to_owned(), label(name))).collect()
    }

    /// The name of a picked folder.
    pub(crate) fn source_label(&self, link: &str) -> String {
        let own = self.sources.iter().find(|(other, _)| other == link);
        own.map_or_else(String::new, |(_, label)| label.clone())
    }

    /// The ids of a game and every copy merged into the same shown game, the shown one first.
    /// Apart, or for a game with no merged copies, only its own id.
    pub(crate) fn group_ids(&self, id: &str) -> Vec<String> {
        let Some(game) = self.index_of(id).filter(|_| !self.merged_away.is_empty()) else {
            return vec![id.to_owned()];
        };
        let kept = *self.merged_away.get(&game).unwrap_or(&game);
        let copies =
            self.merged_away.iter().filter(|(_, own)| **own == kept).map(|(copy, _)| *copy);
        std::iter::once(kept).chain(copies).map(|index| self.games[index].id.clone()).collect()
    }

    /// How far the player got with a game, counting a copy merged into it.
    pub(crate) fn progress_of(&self, id: &str) -> Option<Progress> {
        self.group_ids(id).iter().find_map(|own| self.prefs.progress.get(own).copied())
    }

    /// Games as they show: a merged copy as the copy that stands for it, each once, in order.
    pub(crate) fn stand_ins(&self, games: impl Iterator<Item = usize>) -> Vec<usize> {
        let mut seen = BTreeSet::new();
        let shown = games.map(|game| *self.merged_away.get(&game).unwrap_or(&game));
        shown.filter(|game| seen.insert(*game)).collect()
    }

    /// The copies of a file in other folders than its first copy, while folders are merged.
    /// Copies inside one folder stay, as they were before there was more than one folder.
    pub(crate) fn copies_to_merge(&self) -> BTreeMap<usize, usize> {
        if !self.prefs.merge_folders {
            return BTreeMap::new();
        }
        let source = |game: usize| source_of(&self.games[game].uri);
        let groups = health::check(&self.games, |_| true).duplicates;
        let apart = |group: &Vec<usize>| {
            let kept = source(group[0]);
            let others = group.iter().copied().filter(move |copy| source(*copy) != kept);
            others.map(|copy| (copy, group[0])).collect::<Vec<_>>()
        };
        groups.iter().flat_map(apart).collect()
    }

    /// Shows the folders merged or apart, as the player just chose.
    pub(crate) fn remerge(&mut self, now: f64) {
        let id = self.game().map(|game| game.id.clone());
        self.sources = self.find_sources();
        self.merged_away = self.copies_to_merge();
        self.rebuild_filters();
        self.apply_filter(id.as_deref(), now);
    }
}

#[cfg(test)]
mod tests {
    use cartigan_core::game::Game;

    use super::*;
    use crate::app::{Button, Filter, Row};
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    const ONE: &str = "content://a/tree/primary%3AROMs";
    const TWO: &str = "content://a/tree/1234-ABCD%3AGames%2FROMs";

    fn game(id: &str, tree: &str, path: &str) -> Game {
        Game {
            id: id.into(),
            title: path.rsplit('/').next().unwrap_or(path).into(),
            system: "SNES".into(),
            uri: format!("{tree}/document/{id}"),
            path: path.into(),
            ..Game::default()
        }
    }

    fn library(prefs: Prefs) -> App {
        let mut app = App::new(prefs, Fonts::new(None));
        app.folders[0] = vec!["ROMs".into(), "ROMs".into()];
        app.set_games(
            vec![
                game("a", ONE, "ROMs/snes/Far Shore.sfc"),
                game("b", ONE, "ROMs/snes/Night Run.sfc"),
                game("c", TWO, "2/ROMs/snes/Far Shore.sfc"),
                game("d", TWO, "2/ROMs/snes/Low Tide.sfc"),
            ],
            0.0,
        );
        app.settings_tab = 1;
        app
    }

    fn ids(app: &App, filter: &Filter) -> Vec<String> {
        let mut ids: Vec<String> =
            app.matching(filter).iter().map(|i| app.games[*i].id.clone()).collect();
        ids.sort();
        ids
    }

    fn source_filters(app: &App) -> Vec<usize> {
        (0..app.filters.len()).filter(|i| matches!(app.filters[*i], Filter::Source(_))).collect()
    }

    #[test]
    fn names_a_folder_by_its_link() {
        assert_eq!(folder_name(ONE), ("ROMs".into(), "Internal".into()));
        assert_eq!(folder_name(TWO), ("ROMs".into(), "1234-ABCD".into()));
        assert_eq!(source_of(&format!("{TWO}/document/x")), TWO);
    }

    #[test]
    fn merged_folders_show_each_file_once_and_no_folder_sections() {
        let app = library(Prefs::default());
        assert_eq!(ids(&app, &Filter::All), ["a", "b", "d"]);
        assert!(source_filters(&app).is_empty());
        assert!(app.group_rows().contains(&Row::MergeFolders));
    }

    #[test]
    fn apart_each_folder_is_its_own_section_with_every_copy() {
        let app = library(Prefs { merge_folders: false, ..Prefs::default() });
        assert_eq!(ids(&app, &Filter::All), ["a", "b", "c", "d"]);
        let sources = source_filters(&app);
        let labels: Vec<String> = sources.iter().map(|i| app.filter_label(*i)).collect();
        assert_eq!(labels, ["ROMs (Internal)", "ROMs (1234-ABCD)"]);
        assert_eq!(ids(&app, &app.filters[sources[1]]), ["c", "d"]);
    }

    #[test]
    fn the_setting_switches_between_them_at_once() {
        let mut app = library(Prefs::default());
        app.use_row(&Row::MergeFolders, Button::A, 1.0);
        assert!(!app.prefs.merge_folders);
        assert_eq!(ids(&app, &Filter::All).len(), 4);
        assert_eq!(source_filters(&app).len(), 2);
        app.use_row(&Row::MergeFolders, Button::Right, 2.0);
        assert!(app.prefs.merge_folders);
        assert_eq!(ids(&app, &Filter::All), ["a", "b", "d"]);
    }

    #[test]
    fn copies_inside_one_folder_all_stay() {
        let mut app = library(Prefs::default());
        let copy = game("e", ONE, "ROMs/backup/Night Run.sfc");
        let games = [app.games.clone(), vec![copy]].concat();
        app.set_games(games, 1.0);
        assert_eq!(ids(&app, &Filter::All), ["a", "b", "d", "e"]);
    }

    #[test]
    fn a_favorite_or_shelved_copy_stays_in_its_folder_once() {
        let mut prefs = Prefs::default();
        prefs.favorites.insert("c".into());
        prefs.favorites.insert("a".into());
        prefs.recent = vec!["c".into(), "b".into(), "a".into()];
        let app = library(prefs);
        assert_eq!(ids(&app, &Filter::Favorites), ["a"]);
        assert_eq!(ids(&app, &Filter::Recent), ["a", "b"]);
        let apart = library(Prefs { merge_folders: false, ..app.prefs.clone() });
        assert_eq!(ids(&apart, &Filter::Favorites), ["a", "c"]);
    }

    #[test]
    fn the_heart_on_the_shown_copy_unfavorites_every_copy() {
        let mut prefs = Prefs::default();
        prefs.favorites.insert("c".into());
        let mut app = library(prefs);
        assert!(app.is_favorite("a"));
        app.apply_filter(Some("a"), 1.0);
        app.toggle_favorite(2.0);
        assert!(ids(&app, &Filter::Favorites).is_empty());
        assert!(app.prefs.favorites.is_empty());
        app.toggle_favorite(3.0);
        assert_eq!(app.prefs.favorites.iter().collect::<Vec<_>>(), ["a"]);
    }

    #[test]
    fn a_stage_on_either_copy_puts_the_game_in_one_stage_folder() {
        let mut prefs = Prefs::default();
        prefs.progress.insert("c".into(), Progress::Someday);
        let mut app = library(prefs);
        assert_eq!(app.progress_of("a"), Some(Progress::Someday));
        app.apply_filter(Some("a"), 1.0);
        let playing = Progress::ALL.iter().position(|stage| *stage == Progress::Playing);
        app.use_shelf(playing.unwrap_or_default(), 2.0);
        assert_eq!(ids(&app, &Filter::Progress(Progress::Someday)), Vec::<String>::new());
        assert_eq!(ids(&app, &Filter::Progress(Progress::Playing)), ["a"]);
        assert!(!app.prefs.progress.contains_key("c"));
    }

    #[test]
    fn apart_every_copy_keeps_only_its_own_marks() {
        let mut prefs = Prefs { merge_folders: false, ..Prefs::default() };
        prefs.favorites.insert("c".into());
        let mut app = library(prefs);
        assert!(!app.is_favorite("a"));
        assert_eq!(app.group_ids("c"), ["c"]);
        app.apply_filter(Some("a"), 1.0);
        app.toggle_favorite(2.0);
        let favorites: Vec<&String> = app.prefs.favorites.iter().collect();
        assert_eq!(favorites, ["a", "c"]);
    }

    #[test]
    fn games_from_no_picked_folder_make_no_nameless_section() {
        let mut app = library(Prefs { merge_folders: false, ..Prefs::default() });
        let loose = Game { uri: "uri-e".into(), ..game("e", ONE, "e.sfc") };
        let games = [app.games.clone(), vec![loose]].concat();
        app.set_games(games, 1.0);
        assert_eq!(app.sources.len(), 2);
        assert!(app.sources.iter().all(|(link, label)| !link.is_empty() && !label.is_empty()));
    }

    #[test]
    fn one_folder_has_no_merge_setting() {
        let mut app = library(Prefs::default());
        app.folders[0].truncate(1);
        assert!(!app.group_rows().contains(&Row::MergeFolders));
    }

    #[test]
    fn a_merged_copy_on_the_health_page_is_still_listed_but_not_revealed() {
        let mut app = library(Prefs::default());
        assert!(app.health_rows().contains(&Row::Copy("c".into())));
        app.go_to_copy("c", 1.0);
        assert_ne!(app.game().map(|game| game.id.as_str()), Some("c"));
    }
}

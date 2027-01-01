//! The page about what needs care in the library: missing covers, games no catalog knows, and
//! copies of one file. Every row leads to a fix, and nothing is removed for the player.

use std::sync::Arc;

use cartigan_core::health::{self, Health};

use crate::app::{App, Filter, Row};

impl App {
    /// What needs care, counted again only when the library or what was found changed.
    pub(crate) fn health(&self) -> Arc<Health> {
        let state = [self.revision(), self.games.len() as u64, self.finds.len() as u64];
        if let Some((known, health)) = &*self.checked.borrow()
            && *known == state
        {
            return Arc::clone(health);
        }
        let health = Arc::new(health::check(&self.games, |index| self.has_cover(index)));
        *self.checked.borrow_mut() = Some((state, Arc::clone(&health)));
        health
    }

    /// The short answer beside the row that leads to the page.
    pub(crate) fn health_line(&self) -> String {
        let health = self.health();
        let count = health.missing_covers.len()
            + health.unidentified.len()
            + health.duplicates.iter().map(Vec::len).sum::<usize>();
        match count {
            0 => "All good".into(),
            1 => "1 thing to look at".into(),
            count => format!("{count} things to look at"),
        }
    }

    pub(crate) fn unknown_line(&self) -> String {
        match self.health().unidentified.len() {
            0 => "None".into(),
            1 => "1 game".into(),
            count => format!("{count} games"),
        }
    }

    pub(crate) fn health_rows(&self) -> Vec<Row> {
        let health = self.health();
        let mut rows = vec![Row::Scrape];
        if !health.unidentified.is_empty() {
            rows.push(Row::Unknown);
        }
        let copies = health.duplicates.iter().flatten();
        rows.extend(copies.map(|game| Row::Copy(self.games[*game].id.clone())));
        if health.is_clear() {
            rows.push(Row::Fact("Copies of a file", "None".into()));
        }
        rows
    }

    /// Goes to one copy among all games, where its own menu decides what happens to it.
    pub(crate) fn go_to_copy(&mut self, id: &str, now: f64) {
        let Some(game) = self.index_of(id) else {
            return self.say("That copy is no longer in the library.", now);
        };
        if self.merged_away.contains_key(&game) {
            let why = "Merged into one library, so it shows once. Turn Merge off to see each copy.";
            return self.say(why, now);
        }
        self.close_panel(now);
        self.reveal(&Filter::All, id, now);
    }
}

#[cfg(test)]
mod tests {
    use cartigan_core::game::Game;

    use crate::app::{App, Row};
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    fn game(id: &str, title: &str, path: &str) -> Game {
        Game {
            id: id.into(),
            title: title.into(),
            system: "SNES".into(),
            uri: format!("uri-{id}"),
            path: path.into(),
            adjacent: Some("cover.png".into()),
            library_title: Some(title.into()),
            ..Game::default()
        }
    }

    fn library(games: Vec<Game>) -> App {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.set_games(games, 0.0);
        app
    }

    fn copies(app: &App) -> Vec<(String, String)> {
        let rows = app.health_rows();
        let copies = rows.iter().filter(|row| matches!(row, Row::Copy(_)));
        copies.map(|row| app.row_text(row)).collect()
    }

    #[test]
    fn each_copy_shows_its_whole_path_and_other_regions_stay_out() {
        let app = library(vec![
            game("a", "Far Shore (USA)", "snes/Far Shore (USA).sfc"),
            game("b", "Far Shore (Japan)", "snes/Far Shore (Japan).sfc"),
            game("c", "Far Shore (USA)", "backup/old/Far Shore (USA).sfc"),
        ]);
        let paths: Vec<String> = copies(&app).into_iter().map(|(_, path)| path).collect();
        assert_eq!(paths.len(), 2);
        assert!(paths.contains(&"snes/Far Shore (USA).sfc".to_owned()));
        assert!(paths.contains(&"backup/old/Far Shore (USA).sfc".to_owned()));
        assert_eq!(app.health_line(), "2 things to look at");
    }

    #[test]
    fn a_tidy_library_says_so_and_still_offers_the_cover_search() {
        let app = library(vec![game("a", "Far Shore", "a.sfc"), game("b", "Night Run", "b.sfc")]);
        assert_eq!(app.health_line(), "All good");
        let rows = app.health_rows();
        assert_eq!(rows[0], Row::Scrape);
        assert!(!rows.contains(&Row::Unknown));
        assert!(copies(&app).is_empty());
    }

    #[test]
    fn games_no_catalog_knows_get_a_row_that_looks_them_up() {
        let mut bare = game("b", "xk_dump_07", "b.sfc");
        bare.library_title = None;
        let app = library(vec![game("a", "Far Shore", "a.sfc"), bare]);
        assert!(app.health_rows().contains(&Row::Unknown));
        assert_eq!(app.unknown_line(), "1 game");
    }

    #[test]
    fn a_copy_leads_to_its_own_game_and_removes_nothing() {
        let mut app = library(vec![
            game("a", "Far Shore", "snes/Far Shore.sfc"),
            game("b", "Night Run", "snes/Night Run.sfc"),
            game("c", "Far Shore", "backup/Far Shore.sfc"),
        ]);
        app.go_to_copy("c", 1.0);
        assert_eq!(app.game().map(|game| game.id.as_str()), Some("c"));
        assert_eq!(app.games.len(), 3);
    }

    #[test]
    fn a_copy_row_follows_its_game_when_the_library_is_read_again() {
        let far = |id: &str, path: &str| game(id, "Far Shore", path);
        let mut app = library(vec![far("a", "snes/Far Shore.sfc"), far("c", "old/Far Shore.sfc")]);
        let rows = app.health_rows();
        let row = rows.iter().find(|row| **row == Row::Copy("c".into())).expect("a row").clone();
        app.set_games(vec![far("c", "old/Far Shore.sfc"), far("a", "snes/Far Shore.sfc")], 2.0);
        assert_eq!(app.row_text(&row).1, "old/Far Shore.sfc");
        app.set_games(vec![far("a", "snes/Far Shore.sfc")], 3.0);
        assert_eq!(app.row_text(&row).1, "No longer in the library");
    }
}

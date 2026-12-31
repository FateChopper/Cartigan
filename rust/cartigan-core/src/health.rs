//! One look at what needs care in the library: games without covers, games no catalog matched,
//! and copies of the same file. It only reports; fixing or removing is always the player's choice.

use std::collections::BTreeMap;

use crate::game::Game;

/// Problems found in a library, as indexes into the games that were checked.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Health {
    /// Games with no picture to show.
    pub missing_covers: Vec<usize>,
    /// Games that no catalog matched, so they show only their file name.
    pub unidentified: Vec<usize>,
    /// Groups of two or more copies of one file on one system, in library order. Other regions or
    /// revisions of a game have other file names, so they are never counted as copies.
    pub duplicates: Vec<Vec<usize>>,
    /// How many games each system has, by system id.
    pub per_system: BTreeMap<String, usize>,
}

impl Health {
    /// Whether nothing needs care.
    pub fn is_clear(&self) -> bool {
        self.missing_covers.is_empty() && self.unidentified.is_empty() && self.duplicates.is_empty()
    }
}

/// Whether a catalog has filled in the game.
pub fn identified(game: &Game) -> bool {
    game.library_title.is_some() || game.description.is_some()
}

/// Checks the games. `has_cover` says whether the game at an index has a picture from any source.
pub fn check(games: &[Game], has_cover: impl Fn(usize) -> bool) -> Health {
    let mut health = Health::default();
    let mut copies: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    for (index, game) in games.iter().enumerate() {
        if !has_cover(index) {
            health.missing_covers.push(index);
        }
        if !identified(game) {
            health.unidentified.push(index);
        }
        *health.per_system.entry(game.system.clone()).or_default() += 1;
        if let Some(stem) = copy_key(&game.path) {
            copies.entry((game.system.clone(), stem)).or_default().push(index);
        }
    }
    health.duplicates = copies.into_values().filter(|group| group.len() > 1).collect();
    health.duplicates.sort_unstable();
    health
}

/// The file name without its folder or extension, so a zipped and an unzipped copy match. A
/// playlist names its discs, so it is never a copy of one of them.
fn copy_key(path: &str) -> Option<String> {
    let name = path.rsplit(['/', '\\']).next()?;
    let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
    let stem = stem.trim().to_lowercase();
    (!stem.is_empty() && !extension.eq_ignore_ascii_case("m3u")).then_some(stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(title: &str, system: &str, path: &str) -> Game {
        Game {
            id: path.into(),
            title: title.into(),
            system: system.into(),
            path: path.into(),
            ..Game::default()
        }
    }

    fn named(mut game: Game) -> Game {
        game.library_title = Some(game.title.clone());
        game
    }

    #[test]
    fn reports_games_without_covers() {
        let mut covered = game("Far Shore", "snes", "snes/Far Shore.sfc");
        covered.adjacent = Some("cover.png".into());
        let bare = game("Night Run", "snes", "snes/Night Run.sfc");
        let games = [covered, bare];
        let health = check(&games, |index| games[index].adjacent.is_some());
        assert_eq!(health.missing_covers, [1]);
    }

    #[test]
    fn reports_games_no_catalog_matched() {
        let games =
            [named(game("Far Shore", "snes", "a.sfc")), game("xk_dump_07", "snes", "b.sfc")];
        assert_eq!(check(&games, |_| true).unidentified, [1]);
    }

    #[test]
    fn groups_copies_of_one_file_on_one_system() {
        let games = [
            game("Far Shore (USA)", "snes", "snes/Far Shore (USA).sfc"),
            game("Night Run", "snes", "snes/Night Run.sfc"),
            game("Far Shore (USA)", "snes", "backup/Far Shore (USA).zip"),
            game("Far Shore (USA)", "gba", "gba/Far Shore (USA).gba"),
        ];
        assert_eq!(check(&games, |_| true).duplicates, [vec![0, 2]]);
    }

    #[test]
    fn other_regions_and_revisions_are_not_copies() {
        let games = [
            game("Far Shore (USA)", "snes", "snes/Far Shore (USA).sfc"),
            game("Far Shore (Japan)", "snes", "snes/Far Shore (Japan).sfc"),
            game("Far Shore (USA) (Rev 1)", "snes", "snes/Far Shore (USA) (Rev 1).sfc"),
        ];
        assert!(check(&games, |_| true).duplicates.is_empty());
    }

    #[test]
    fn discs_and_their_playlist_are_not_copies() {
        let games = [
            game("Far Shore", "psx", "psx/Far Shore.m3u"),
            game("Far Shore", "psx", "psx/Far Shore.cue"),
            game("Far Shore", "psx", "psx/Far Shore (Disc 1).cue"),
            game("Far Shore", "psx", "psx/Far Shore (Disc 2).cue"),
        ];
        assert!(check(&games, |_| true).duplicates.is_empty());
    }

    #[test]
    fn counts_games_per_system_and_says_when_all_is_well() {
        let games = [
            named(game("Far Shore", "snes", "a.sfc")),
            named(game("Night Run", "gba", "b.gba")),
            named(game("Low Tide", "snes", "c.sfc")),
        ];
        let health = check(&games, |_| true);
        assert_eq!(health.per_system.get("snes"), Some(&2));
        assert_eq!(health.per_system.get("gba"), Some(&1));
        assert!(health.is_clear());
    }
}

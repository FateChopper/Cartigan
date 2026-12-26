//! Walks a library folder and builds its index.

use std::collections::{HashMap, HashSet};
use std::io::{self, Read};

use crate::collections::Collections;
use crate::companion::CompanionIndex;
use crate::covers::Covers;
use crate::fingerprint::rom_id;
use crate::game::{Game, json_len};
use crate::offline_catalog::OfflineCatalog;
use crate::user_systems::UserSystems;
use crate::{Cancelled, systems};

/// Largest index that can be saved.
pub const MAX_INDEX_BYTES: usize = 48 * 1024 * 1024;
/// Cartigan's own profile folder. It never holds games.
const PROFILE_FOLDER: &str = "ThorHomeV2";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    /// Identifier that is stable within the provider.
    pub id: String,
    pub name: String,
    pub is_folder: bool,
}

/// Read access to the folder that the user picked.
pub trait Library {
    /// Name of the provider. It is part of every game's ID.
    fn authority(&self) -> &str;
    fn root(&self) -> Document;
    /// Lists a folder completely or fails. A partial listing would drop games.
    fn list(&self, folder: &str) -> io::Result<Vec<Document>>;
    /// The link that opens a document from this library.
    fn uri(&self, document: &str) -> String;
    fn open(&self, uri: &str) -> io::Result<Box<dyn Read>>;
}

#[derive(Debug)]
pub enum ScanError {
    Cancelled,
    /// The index would exceed [`MAX_INDEX_BYTES`]. The user should pick a smaller folder.
    TooLarge,
    Io(io::Error),
}

impl std::fmt::Display for ScanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cancelled => f.write_str("scan cancelled"),
            Self::TooLarge => f.write_str("index exceeds 48 MiB"),
            Self::Io(error) => write!(f, "folder listing failed: {error}"),
        }
    }
}

impl std::error::Error for ScanError {}

impl From<Cancelled> for ScanError {
    fn from(_: Cancelled) -> Self {
        Self::Cancelled
    }
}

impl From<io::Error> for ScanError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// The link to a game for a computer, whose file only has a number in its first line.
fn pc_game(library: &dyn Library, name: &str, uri: &str) -> io::Result<Option<String>> {
    let mut text = Vec::new();
    library.open(uri)?.take(65).read_to_end(&mut text)?;
    if text.len() > 64 {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&text);
    let number = text.trim_start_matches('\u{feff}').lines().next().unwrap_or_default().trim();
    let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
    Ok(systems::pc_link(extension, number))
}

/// What a game is called before anything better is known.
fn title<'a>(system: &str, name: &'a str, path: &'a str) -> &'a str {
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let folder = path.rsplit('/').nth(1).filter(|folder| !folder.is_empty());
    match folder {
        Some(folder) if system == systems::XBOX_360 && systems::is_unpacked(stem) => folder,
        _ => stem,
    }
}

/// Builds the library index.
///
/// `added` holds the time each known game was first seen. New games get `now`, in milliseconds.
pub fn scan(
    library: &dyn Library,
    user_systems: &UserSystems,
    added: &HashMap<String, i64>,
    now: i64,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<Game>, ScanError> {
    let root = library.root();
    let mut companion = CompanionIndex::default();
    let mut collections = Collections::default();
    let mut catalog = OfflineCatalog::default();
    let mut pending = vec![(root.id, String::new())];
    let mut seen = HashSet::new();
    let mut games: Vec<Game> = Vec::new();
    let mut size = 1;

    while let Some((folder, prefix)) = pending.pop() {
        crate::check(cancelled)?;
        if !seen.insert(folder.clone()) {
            continue;
        }
        let mut covers = Covers::default();
        let start = games.len();
        for Document { id, name, is_folder } in library.list(&folder)? {
            crate::check(cancelled)?;
            if name.starts_with('.') {
                continue;
            }
            let path = format!("{prefix}{name}");
            if is_folder {
                if name != PROFILE_FOLDER {
                    pending.push((id, path + "/"));
                }
                continue;
            }
            let uri = library.uri(&id);
            if catalog.offer(&path, &uri) || companion.offer(&path, &uri) {
                continue;
            }
            companion.note(&path, &uri);
            if collections.offer(&path, &uri) {
                continue;
            }
            if Covers::is_image(&name) {
                covers.add(&name, &uri);
                continue;
            }
            let system = systems::detect(&format!("{}/{path}", root.name))
                .or_else(|| user_systems.detect(&root.name, &path));
            let Some(system) = system else { continue };
            if !seen.insert(id.clone()) {
                continue;
            }
            let mut file = None;
            let uri = if systems::is_pc(system) {
                match pc_game(library, &name, &uri) {
                    // It holds something else.
                    Ok(None) => continue,
                    Ok(Some(link)) => {
                        file = Some(uri);
                        link
                    }
                    // It stays, so one file that can't be read now doesn't cost its notes.
                    Err(_) => uri,
                }
            } else {
                uri
            };
            let id = rom_id(library.authority(), &id);
            let game = Game {
                added_at: added.get(&id).copied().unwrap_or(now),
                id,
                title: title(system, &name, &path).to_owned(),
                system: system.to_owned(),
                uri,
                path,
                file,
                ..Game::default()
            };
            size += json_len(&game) + 1;
            if size > MAX_INDEX_BYTES {
                return Err(ScanError::TooLarge);
            }
            games.push(game);
        }
        for game in &mut games[start..] {
            let file = game.path.rsplit('/').next().unwrap_or_default();
            game.adjacent = covers.find(file).map(str::to_owned);
        }
    }

    let open = |uri: &str| library.open(uri);
    let mut games = companion.merge(games, &open, cancelled)?;
    collections.merge(&mut games, companion.files(), &open, cancelled)?;
    lighten(&mut games, MAX_INDEX_BYTES);
    catalog.merge(&mut games, &open, cancelled, MAX_INDEX_BYTES)?;
    crate::check(cancelled)?;
    if json_len(&games) > MAX_INDEX_BYTES {
        return Err(ScanError::TooLarge);
    }
    Ok(games)
}

/// The games matter more than what other launchers know about them. If all of it is too much, the
/// least important parts go first.
fn lighten(games: &mut [Game], limit: usize) {
    let steps: [fn(&mut Game); 4] = [
        |game| game.shots.clear(),
        |game| (game.back_cover, game.media_image) = (None, None),
        |game| (game.logo, game.video, game.manual, game.backdrop) = (None, None, None, None),
        |game| game.description = None,
    ];
    for step in steps {
        if json_len(&games) <= limit {
            return;
        }
        games.iter_mut().for_each(step);
    }
}

#[cfg(test)]
mod tests {
    use super::{Game, json_len, lighten};

    #[test]
    fn a_library_that_is_too_large_loses_pictures_and_never_games() {
        let game = Game {
            title: "Alpha".into(),
            description: Some("Text".into()),
            shots: vec!["content://a".repeat(20); 12],
            ..Game::default()
        };
        let mut games = vec![game; 40];
        let whole = json_len(&games);
        lighten(&mut games, whole);
        assert_eq!(games[0].shots.len(), 12);
        lighten(&mut games, whole / 2);
        assert!(games.len() == 40 && games.iter().all(|game| game.shots.is_empty()));
        assert!(games[0].description.is_some());
    }
}

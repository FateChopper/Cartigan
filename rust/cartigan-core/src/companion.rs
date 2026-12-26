//! ES-DE metadata, media folders and M3U playlists found during a scan.
//!
//! A playlist or gamelist can only describe games that the same scan found. A file that can't be
//! read never removes a game.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::LazyLock;

use regex::Regex;

use crate::collections::{Files, Slot, place};
use crate::game::Game;
use crate::text::{len16, library_relative, stem, trim, truncate16};
use crate::{Cancelled, Open, check};

/// What all gamelists together, and all playlists together, may hold.
const MAX_GAMELISTS_BYTES: usize = 64 * 1024 * 1024;
const MAX_PLAYLISTS_BYTES: usize = 8 * 1024 * 1024;
const MAX_GAMELIST_BYTES: usize = 16 * 1024 * 1024;
const MAX_PLAYLIST_BYTES: usize = 65536;
/// Pictures, videos and manuals. A game can have ten, so this is enough for 20,000 games.
const MAX_ART: usize = 200_000;
const MAX_ROWS: usize = 20000;
const MAX_DEPTH: usize = 10;
const MAX_GAMELISTS: usize = 128;
/// Media folders in order of preference.
const ART_KINDS: [&str; 4] = ["covers", "miximages", "titlescreens", "screenshots"];
/// Media folders for the physical collection. They never stand in for a cover.
const MEDIA_IMAGES: &str = "physicalmedia";
const BACK_COVERS: &str = "backcovers";
const MANUALS: &str = "manuals";
const LOGOS: &str = "marquees";
const BACKDROPS: &str = "fanart";
/// Pictures from the game itself, the most telling first.
const SHOTS: [&str; 2] = ["screenshots", "titlescreens"];
const VIDEOS: &str = "videos";
/// What Android plays without help.
const VIDEO_TYPES: [&str; 4] = [".mp4", ".m4v", ".webm", ".mkv"];
/// Longest description, which is about two pages.
pub(crate) const MAX_DESCRIPTION: usize = 1600;

static ALTERNATIVE_EMULATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)\A\s*(?:<\?xml.*?\?>)?\s*<alternativeEmulator>.*?</alternativeEmulator>")
        .expect("valid pattern")
});

#[derive(Debug, Default)]
pub struct CompanionIndex {
    /// Gamelists in scan order. `None` marks a path that two documents claim.
    gamelists: Vec<(String, Option<String>)>,
    art: HashMap<String, Option<String>>,
    /// Pictures, videos and manuals that a list can point at, by their folded path.
    files: Files,
}

pub(crate) fn folder(path: &str) -> &str {
    &path[..path.rfind('/').map_or(0, |slash| slash + 1)]
}

/// A folded relative path from an imported file, or `None` if it could leave its folder.
fn safe(path: &str) -> Option<String> {
    if len16(path) > 1024 {
        return None;
    }
    let path = trim(path).replace('\\', "/");
    let path = path.trim_start_matches("./");
    let escapes = path.is_empty()
        || path.starts_with('/')
        || path.contains(':')
        || path.contains("//")
        || path.contains('\0')
        || path.split('/').any(|part| part == ".." || part == ".");
    (!escapes).then(|| path.to_lowercase())
}

#[derive(Default)]
struct Row {
    path: String,
    name: String,
    description: String,
    genre: String,
    developer: String,
    release_date: String,
    minutes: String,
    players: String,
    rating: String,
    /// What other EmulationStations name in the list. ES-DE finds media by the name of the game.
    media: Vec<(Slot, String)>,
}

fn parse_gamelist(text: &str) -> Option<Vec<Row>> {
    // The parser lets an empty prefix pass, so a damaged tag like `<:path>` is refused here.
    if ["<!DOCTYPE", "<!ENTITY", "<:"].iter().any(|bad| text.contains(bad)) {
        return None;
    }
    // ES-DE writes a second root element ahead of the list when a system has its own emulator.
    let text = ALTERNATIVE_EMULATOR.replace(text, "");
    let document = roxmltree::Document::parse(&text).ok()?;
    let root = document.root_element();
    if root.tag_name().name() != "gameList" {
        return None;
    }
    // The document node is an ancestor too, so the root element is at depth 1.
    let mut pending = vec![(root, 1)];
    while let Some((node, depth)) = pending.pop() {
        if depth > MAX_DEPTH {
            return None;
        }
        pending.extend(node.children().filter(|n| n.is_element()).map(|n| (n, depth + 1)));
    }
    let mut rows = Vec::new();
    for game in root.children().filter(|node| node.is_element()) {
        if rows.len() >= MAX_ROWS {
            return None;
        }
        if game.tag_name().name() != "game" {
            continue;
        }
        let mut row = Row::default();
        for field in game.children().filter(|node| node.is_element()) {
            let media = Slot::of_list(field.tag_name().name());
            let mut named = String::new();
            let slot = match field.tag_name().name() {
                "path" => &mut row.path,
                "name" => &mut row.name,
                "desc" => &mut row.description,
                "genre" => &mut row.genre,
                "developer" => &mut row.developer,
                "releasedate" => &mut row.release_date,
                "timeToBeatMinutes" => &mut row.minutes,
                "players" => &mut row.players,
                "rating" => &mut row.rating,
                _ if media.is_some() => &mut named,
                _ => continue,
            };
            let mut value = String::new();
            for child in field.children() {
                if child.is_element() {
                    value.clear();
                } else if child.is_text() {
                    value.push_str(child.text().unwrap_or_default());
                }
            }
            *slot = trim(truncate16(&value, 2048)).to_owned();
            if let Some(kind) = media.filter(|_| !named.is_empty()) {
                row.media.push((kind, named));
            }
        }
        // Whether there is a box of its own decides what the main picture is.
        row.media.sort_by_key(|(slot, _)| *slot == Slot::Main);
        rows.push(row);
    }
    Some(rows)
}

pub(crate) fn fill(slot: &mut Option<String>, value: &str) {
    if !value.is_empty() && len16(value) <= 128 {
        *slot = Some(value.to_owned());
    }
}

fn describe(game: &mut Game, row: Row) {
    if !row.name.is_empty() && len16(&row.name) <= 160 {
        game.library_title = Some(row.name);
    }
    if !row.description.is_empty() {
        game.description = Some(truncate16(&row.description, MAX_DESCRIPTION).to_owned());
    }
    let digits = row.minutes.bytes().all(|b| b.is_ascii_digit());
    if digits && row.minutes.len() <= 6 && !row.minutes.starts_with('0') {
        if let Ok(minutes) = row.minutes.parse() {
            game.time_to_beat_minutes = Some(minutes);
        }
    }
    // ES-DE writes a share of five stars, and 0 when nobody rated the game.
    if let Ok(rating) = row.rating.parse::<f32>() {
        if rating > 0.0 && rating <= 1.0 {
            game.rating = Some((rating * 100.0).round() as u8);
        }
    }
    let count = |c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | ' ');
    if len16(&row.players) <= 12 && row.players.chars().all(count) {
        fill(&mut game.players, &row.players);
    }
    fill(&mut game.genre, &row.genre);
    fill(&mut game.developer, &row.developer);
    fill(&mut game.release_date, &row.release_date);
}

/// Reads a text file of at most `limit` bytes and takes them from what is `left` for its kind.
pub(crate) fn read(
    open: &Open<'_>,
    uri: &str,
    limit: usize,
    left: &mut usize,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<String>, Cancelled> {
    if *left == 0 {
        return Ok(None);
    }
    let Ok(mut file) = open(uri) else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    let mut block = [0; 8192];
    loop {
        check(cancelled)?;
        let count = match file.read(&mut block) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Ok(None),
        };
        *left = left.saturating_sub(count);
        if bytes.len() + count > limit || *left == 0 {
            return Ok(None);
        }
        bytes.extend_from_slice(&block[..count]);
    }
    Ok(String::from_utf8(bytes)
        .ok()
        .map(|text| text.strip_prefix('\u{feff}').map(str::to_owned).unwrap_or(text)))
}

impl CompanionIndex {
    /// Takes a document if it is a gamelist or belongs to a media folder.
    pub fn offer(&mut self, path: &str, uri: &str) -> bool {
        if len16(path) > 1200 || len16(uri) > 4096 {
            return false;
        }
        let key = path.to_lowercase();
        if key == "gamelist.xml" || key.ends_with("/gamelist.xml") {
            if let Some((_, known)) = self.gamelists.iter_mut().find(|(seen, _)| *seen == key) {
                if known.as_deref() != Some(uri) {
                    *known = None;
                }
            } else if self.gamelists.len() < MAX_GAMELISTS {
                self.gamelists.push((key, Some(uri.to_owned())));
            }
            return true;
        }
        const MEDIA: &str = "/downloaded_media/";
        let rooted = format!("/{key}");
        let Some(at) = rooted.rfind(MEDIA) else {
            return false;
        };
        let image = [".png", ".jpg", ".jpeg", ".webp"].iter().any(|end| key.ends_with(end));
        let manual = key.ends_with(".pdf");
        let video = VIDEO_TYPES.iter().any(|end| key.ends_with(end));
        if self.art.len() >= MAX_ART || !(image || manual || video) {
            return true;
        }
        let mut parts = rooted[at + MEDIA.len()..].splitn(3, '/');
        if let (Some(system), Some(kind), Some(name)) = (parts.next(), parts.next(), parts.next()) {
            let wanted = if manual {
                kind == MANUALS
            } else if video {
                kind == VIDEOS
            } else {
                ART_KINDS.contains(&kind)
                    || [MEDIA_IMAGES, BACK_COVERS, LOGOS, BACKDROPS].contains(&kind)
            };
            if wanted {
                self.art
                    .entry(format!("{kind}/{system}/{}", stem(name)))
                    .and_modify(|known| {
                        if known.as_deref() != Some(uri) {
                            *known = None;
                        }
                    })
                    .or_insert_with(|| Some(uri.to_owned()));
            }
        }
        true
    }

    /// Remembers a picture, video or manual in case a list names it.
    pub(crate) fn note(&mut self, path: &str, uri: &str) {
        self.files.add(path, uri);
    }

    pub(crate) fn files(&self) -> &Files {
        &self.files
    }

    /// Adds metadata and covers, and folds the discs of a playlist into one entry.
    pub fn merge(
        &self,
        mut games: Vec<Game>,
        open: &Open<'_>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<Game>, Cancelled> {
        let files: Vec<String> = games.iter().map(|game| library_relative(&game.path)).collect();
        // Two games with the same folded path are ambiguous, so neither can be matched.
        let mut by_path: HashMap<&str, Option<usize>> = HashMap::new();
        for (index, file) in files.iter().enumerate() {
            by_path.entry(file).and_modify(|known| *known = None).or_insert(Some(index));
            let find =
                |kind: &str| self.art.get(&format!("{kind}/{}", stem(file))).cloned().flatten();
            let game = &mut games[index];
            game.adjacent = game.adjacent.take().or_else(|| ART_KINDS.iter().find_map(|k| find(k)));
            game.media_image = find(MEDIA_IMAGES);
            game.back_cover = find(BACK_COVERS);
            game.manual = find(MANUALS);
            game.logo = find(LOGOS);
            game.backdrop = find(BACKDROPS);
            game.shots = SHOTS.iter().filter_map(|kind| find(kind)).collect();
            game.video = find(VIDEOS);
        }
        let find = |path: &str| by_path.get(path).copied().flatten();

        let mut left = MAX_GAMELISTS_BYTES;
        for (path, uri) in &self.gamelists {
            check(cancelled)?;
            let Some(uri) = uri else { continue };
            let text = read(open, uri, MAX_GAMELIST_BYTES, &mut left, cancelled)?;
            let Some(rows) = text.as_deref().and_then(parse_gamelist) else {
                continue;
            };
            let relative = library_relative(path);
            let mut prefix = folder(&relative);
            if let Some(at) = format!("/{prefix}").rfind("/gamelists/") {
                prefix = &prefix[at + 10..];
            }
            for mut row in rows {
                let media = std::mem::take(&mut row.media);
                let game = safe(&row.path).and_then(|path| find(&format!("{prefix}{path}")));
                if let Some(index) = game {
                    describe(&mut games[index], row);
                    for (slot, file) in media {
                        if let Some(uri) = self.files.find(folder(&relative), &file) {
                            place(&mut games[index], slot, uri);
                        }
                    }
                }
            }
        }

        let mut left = MAX_PLAYLISTS_BYTES;
        let mut grouped = HashSet::new();
        for (index, file) in files.iter().enumerate() {
            check(cancelled)?;
            if !file.ends_with(".m3u") || find(file) != Some(index) {
                continue;
            }
            let uri = games[index].uri.clone();
            let Some(text) = read(open, &uri, MAX_PLAYLIST_BYTES, &mut left, cancelled)? else {
                continue;
            };
            let track = |line: &str| {
                let part = safe(line).filter(|part| !part.ends_with(".m3u"))?;
                let track = find(&format!("{}{part}", folder(file)))?;
                (games[track].system == games[index].system).then_some(track)
            };
            let lines = text
                .split(['\r', '\n'])
                .map(trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'));
            // One unknown track makes the whole playlist unusable.
            let Some(tracks) = lines.map(track).collect::<Option<HashSet<usize>>>() else {
                continue;
            };
            if (2..=64).contains(&tracks.len()) {
                games[index].disc_count = Some(tracks.len());
                grouped.extend(tracks);
            }
        }
        let mut index = 0;
        games.retain(|_| {
            index += 1;
            !grouped.contains(&(index - 1))
        });
        Ok(games)
    }
}

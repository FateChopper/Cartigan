//! Collections that were set up for another launcher.
//!
//! Pegasus, and what writes for it, keeps a text file next to the games and a folder of pictures
//! for each of them. The other EmulationStations name every picture in their gamelist. All of it
//! only fills what ES-DE's own files left open, and nothing here is ever changed.

use std::collections::HashMap;

use crate::companion::{MAX_DESCRIPTION, fill, folder, read};
use crate::game::Game;
use crate::text::{len16, library_relative, stem, trim, truncate16};
use crate::{Cancelled, Open, check};

/// What all text files together may hold, and one of them.
const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_SHEET_BYTES: usize = 8 * 1024 * 1024;
const MAX_SHEETS: usize = 128;
const MAX_FILES: usize = 200_000;
/// Folders that one collection can name.
const MAX_FOLDERS: usize = 64;
const MAX_ENTRIES: usize = 20_000;
/// Pictures of the screen that one game can have.
const MAX_SHOTS: usize = 12;
const ENDINGS: [&str; 9] =
    [".png", ".jpg", ".jpeg", ".webp", ".mp4", ".m4v", ".webm", ".mkv", ".pdf"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    Cover,
    /// The box, or a picture of the game where the box has a place of its own.
    Main,
    Back,
    Media,
    Logo,
    Backdrop,
    Shot,
    Video,
    Manual,
}

impl Slot {
    /// What an element of a gamelist points at.
    pub(crate) fn of_list(name: &str) -> Option<Self> {
        Some(match name {
            "thumbnail" => Self::Cover,
            "boxback" => Self::Back,
            "cartridge" => Self::Media,
            "marquee" => Self::Logo,
            "fanart" => Self::Backdrop,
            "image" => Self::Main,
            "titleshot" => Self::Shot,
            "video" => Self::Video,
            "manual" => Self::Manual,
            _ => return None,
        })
    }

    /// What Pegasus calls it, as `assets.boxFront` or as the name of a file.
    fn of_asset(name: &str) -> Option<Self> {
        let name: String = name.chars().filter(char::is_ascii_alphanumeric).collect();
        let name = name.to_ascii_lowercase();
        Some(match name.trim_end_matches(|c: char| c.is_ascii_digit()) {
            "boxfront" | "boxart" | "boxartfront" | "poster" => Self::Cover,
            // The digit in the middle stays: `boxart2D`.
            "boxart2d" | "box2dfront" => Self::Cover,
            "boxback" | "boxartback" | "boxart2dback" | "box2dback" => Self::Back,
            "cartridge" | "cart" | "disc" | "support" => Self::Media,
            "logo" | "wheel" | "clearlogo" => Self::Logo,
            "background" | "fanart" => Self::Backdrop,
            "screenshot" | "screenshots" | "titlescreen" => Self::Shot,
            "video" | "videos" => Self::Video,
            "manual" => Self::Manual,
            _ => return None,
        })
    }

    fn takes(self, path: &str) -> bool {
        let is = |endings: &[&str]| endings.iter().any(|ending| path.ends_with(ending));
        match self {
            Self::Video => is(&ENDINGS[4..8]),
            Self::Manual => is(&ENDINGS[8..]),
            _ => is(&ENDINGS[..4]),
        }
    }
}

/// Puts a file where nothing is yet.
pub(crate) fn place(game: &mut Game, slot: Slot, uri: &str) {
    let space = match slot {
        Slot::Shot | Slot::Main if slot == Slot::Shot || game.adjacent.is_some() => {
            if game.shots.len() < MAX_SHOTS && !game.shots.iter().any(|shot| shot == uri) {
                game.shots.push(uri.to_owned());
            }
            return;
        }
        Slot::Cover | Slot::Main | Slot::Shot => &mut game.adjacent,
        Slot::Back => &mut game.back_cover,
        Slot::Media => &mut game.media_image,
        Slot::Logo => &mut game.logo,
        Slot::Backdrop => &mut game.backdrop,
        Slot::Video => &mut game.video,
        Slot::Manual => &mut game.manual,
    };
    space.get_or_insert_with(|| uri.to_owned());
}

/// Files that a list can point at. Everything is only looked up, so no path can lead out.
#[derive(Debug, Default)]
pub(crate) struct Files(HashMap<String, Option<String>>);

impl Files {
    pub(crate) fn add(&mut self, path: &str, uri: &str) {
        let key = library_relative(path);
        if self.0.len() >= MAX_FILES || !ENDINGS.iter().any(|ending| key.ends_with(ending)) {
            return;
        }
        // Two files with the same path in two folders are ambiguous.
        self.0
            .entry(key)
            .and_modify(|known| {
                if known.as_deref() != Some(uri) {
                    *known = None;
                }
            })
            .or_insert_with(|| Some(uri.to_owned()));
    }

    /// The file that a list in the folder `base` means.
    pub(crate) fn find(&self, base: &str, path: &str) -> Option<&str> {
        self.0.get(&resolve(base, path)?)?.as_deref()
    }
}

/// The folded path from the ROMs folder on. `base` is empty or ends with a slash.
fn resolve(base: &str, path: &str) -> Option<String> {
    let path = trim(path).replace('\\', "/");
    if path.is_empty() || len16(&path) > 1024 {
        return None;
    }
    // A whole path is from some device. What comes after its ROMs folder is the same here.
    let whole = path.starts_with('/') || path.contains(':');
    if whole && !path.to_lowercase().contains("/roms/") {
        return None;
    }
    let joined = if whole { library_relative(&path) } else { format!("{base}{path}") };
    let mut parts = Vec::new();
    for part in joined.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/").to_lowercase())
}

/// One `key: value` of a text file, with the lines that belong to it.
struct Entry<'a> {
    key: String,
    lines: Vec<&'a str>,
}

impl Entry<'_> {
    fn first(&self) -> &str {
        self.lines.first().copied().unwrap_or_default()
    }

    /// Lines of one paragraph belong together. A line with a dot stands between two.
    fn flowing(&self) -> String {
        let mut text = String::new();
        for line in &self.lines {
            if *line == "." {
                text.push_str("\n\n");
                continue;
            }
            if !text.is_empty() && !text.ends_with('\n') {
                text.push(' ');
            }
            text.push_str(&line.replace("\\n", "\n"));
        }
        trim(&text).to_owned()
    }

    fn list(&self) -> String {
        self.lines.join(", ")
    }
}

fn entries(text: &str) -> Vec<Entry<'_>> {
    let mut entries: Vec<Entry<'_>> = Vec::new();
    for line in text.lines() {
        let value = trim(line);
        if value.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with([' ', '\t']) {
            if let Some(entry) = entries.last_mut() {
                entry.lines.push(value);
            }
        } else if let Some((key, value)) = line.split_once(':') {
            let value = trim(value);
            let lines = if value.is_empty() { Vec::new() } else { vec![value] };
            entries.push(Entry { key: trim(key).to_lowercase(), lines });
        }
    }
    entries
}

/// A share as `70%` or `0.7`, from 0 to 100.
fn rating(text: &str) -> Option<u8> {
    let share = match text.strip_suffix('%') {
        Some(percent) => trim(percent).parse::<f32>().ok()?,
        None => text.parse::<f32>().ok()? * 100.0,
    };
    (share > 0.0 && share <= 100.0).then_some(share.round() as u8)
}

/// `1995-11-21` as the gamelists write it, or nothing for a date with only a part of it.
fn date(text: &str) -> Option<String> {
    let digits: String = text.split('-').collect();
    let whole = digits.len() == 8 && digits.bytes().all(|b| b.is_ascii_digit());
    whole.then(|| format!("{digits}T000000"))
}

fn describe(game: &mut Game, entry: &Entry<'_>) {
    let open = |slot: &mut Option<String>, value: &str| {
        if slot.is_none() {
            fill(slot, value);
        }
    };
    match entry.key.as_str() {
        "game" => open(&mut game.library_title, entry.first()),
        "developer" | "developers" => open(&mut game.developer, &entry.list()),
        "genre" | "genres" => open(&mut game.genre, &entry.list()),
        "players" => {
            let count = |c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | ' ');
            if entry.first().len() <= 12 && entry.first().chars().all(count) {
                open(&mut game.players, entry.first());
            }
        }
        "release" => open(&mut game.release_date, &date(entry.first()).unwrap_or_default()),
        "rating" => game.rating = game.rating.or_else(|| rating(entry.first())),
        "description" | "summary" => {
            let text = entry.flowing();
            if game.description.is_none() && !text.is_empty() {
                game.description = Some(truncate16(&text, MAX_DESCRIPTION).to_owned());
            }
        }
        _ => {}
    }
}

#[derive(Debug, Default)]
pub(crate) struct Collections {
    /// Text files with their folded paths.
    sheets: Vec<(String, String)>,
    /// What lies in `media/<name of the game>/`, by the folder up to that name.
    media: HashMap<String, Vec<(Slot, String)>>,
    count: usize,
}

impl Collections {
    /// Takes a document if it belongs to a collection and is nothing else.
    pub(crate) fn offer(&mut self, path: &str, uri: &str) -> bool {
        if len16(path) > 1200 || len16(uri) > 4096 {
            return false;
        }
        let key = library_relative(path);
        let name = key.rsplit('/').next().unwrap_or_default();
        let sheet = |ending: &str| {
            name.strip_suffix(ending).is_some_and(|start| start.is_empty() || start.ends_with('.'))
        };
        if sheet("metadata.pegasus.txt") || sheet("metadata.txt") {
            if self.sheets.len() < MAX_SHEETS {
                self.sheets.push((key, uri.to_owned()));
            }
            return true;
        }
        let home = folder(&key).trim_end_matches('/');
        let Some((above, _)) = home.rsplit_once('/') else { return false };
        if above != "media" && !above.ends_with("/media") {
            return false;
        }
        let Some(slot) = Slot::of_asset(stem(name)).filter(|slot| slot.takes(&key)) else {
            return false;
        };
        if self.count < MAX_FILES {
            self.count += 1;
            self.media.entry(home.to_owned()).or_default().push((slot, uri.to_owned()));
        }
        true
    }

    pub(crate) fn merge(
        &self,
        games: &mut [Game],
        files: &Files,
        open: &Open<'_>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), Cancelled> {
        if self.sheets.is_empty() && self.media.is_empty() {
            return Ok(());
        }
        // Two games with the same folded path are ambiguous, so neither can be matched.
        let mut by_path: HashMap<String, Option<usize>> = HashMap::new();
        for (index, game) in games.iter().enumerate() {
            by_path
                .entry(library_relative(&game.path))
                .and_modify(|known| *known = None)
                .or_insert(Some(index));
        }
        let mut left = MAX_BYTES;
        for (path, uri) in &self.sheets {
            check(cancelled)?;
            let Some(text) = read(open, uri, MAX_SHEET_BYTES, &mut left, cancelled)? else {
                continue;
            };
            let base = folder(path);
            let entries = entries(&text);
            // The folders of the collection come before its games.
            let mut folders = vec![base.to_owned()];
            for (at, first) in entries.iter().enumerate().take(MAX_ENTRIES * 16) {
                if first.key == "collection" {
                    folders.truncate(1);
                }
                if first.key == "directory" || first.key == "directories" {
                    let more = first.lines.iter().filter_map(|line| resolve(base, line));
                    let room = MAX_FOLDERS.saturating_sub(folders.len());
                    folders.extend(more.map(|folder| folder + "/").take(room));
                }
                if first.key != "game" {
                    continue;
                }
                check(cancelled)?;
                let rest = &entries[at + 1..];
                let end = rest.iter().position(|e| e.key == "game" || e.key == "collection");
                let own = &entries[at..=at + end.unwrap_or(rest.len())];
                let named = own.iter().filter(|e| e.key == "file" || e.key == "files");
                let found = named.flat_map(|e| &e.lines).find_map(|line| {
                    folders
                        .iter()
                        .find_map(|folder| by_path.get(&resolve(folder, line)?).copied().flatten())
                });
                let Some(game) = found.map(|index| &mut games[index]) else { continue };
                // The long text goes before the short one.
                for entry in own.iter().filter(|e| e.key != "summary") {
                    describe(game, entry);
                }
                for entry in own.iter().filter(|e| e.key == "summary") {
                    describe(game, entry);
                }
                for entry in own {
                    let asset = entry.key.strip_prefix("assets.").and_then(Slot::of_asset);
                    let Some(slot) = asset else { continue };
                    for line in &entry.lines {
                        if let Some(uri) =
                            files.find(base, line).filter(|_| slot.takes(&line.to_lowercase()))
                        {
                            place(game, slot, uri);
                        }
                    }
                }
                let title = trim(first.first()).to_lowercase();
                self.dress(game, &format!("{base}media/{title}"));
            }
        }
        for (path, index) in by_path {
            let Some(index) = index else { continue };
            let name = stem(&path);
            let name = &name[folder(name).len()..];
            self.dress(&mut games[index], &format!("{}media/{name}", folder(&path)));
        }
        Ok(())
    }

    fn dress(&self, game: &mut Game, home: &str) {
        for (slot, uri) in self.media.get(home).into_iter().flatten() {
            place(game, *slot, uri);
        }
    }
}

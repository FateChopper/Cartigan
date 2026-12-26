//! Optional read-only RomM and S3 exports placed beside a local library.
//!
//! A catalog can describe a game that the scan found, but can never supply a link to open.

use std::collections::{HashMap, HashSet};
use std::io::{self, Read};
use std::sync::LazyLock;

use regex::Regex;
use serde::de::{Deserialize, Deserializer, Error as _, MapAccess, SeqAccess, Visitor};
use serde_json::value::RawValue;
use unicode_normalization::UnicodeNormalization;

use crate::game::{Game, json_len};
use crate::text::{len16, library_relative, stem, trim, truncate16};
use crate::{Cancelled, Open, check};

const ROMM: &str = "cartigan-romm.json";
const S3: &str = "cartigan-s3.json";
const ART: &str = "cartigan-covers/";
const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_ROWS: usize = 12000;
const MAX_FIELDS: usize = 256;
const MAX_ART: usize = 12000;
const MAX_DEPTH: usize = 24;

static CONTROL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\p{Cc}\p{Cf}]").expect("valid pattern"));

/// Values by normalized path. `None` marks a path with more than one claim, even if they agree.
type Unique<T> = HashMap<String, Option<T>>;

fn insert_unique<T>(map: &mut Unique<T>, key: String, value: T) {
    map.entry(key).and_modify(|known| *known = None).or_insert(Some(value));
}

fn get<'a, T>(map: &'a Unique<T>, key: &str) -> Option<&'a T> {
    map.get(key).and_then(Option::as_ref)
}

/// The path of a sidecar file. A catalog sits at the selected root or directly inside `ROMs/`.
fn sidecar(path: &str) -> String {
    if len16(path) > 1200 { String::new() } else { library_relative(path) }
}

/// Normalized `platform/file` path, or `None` if it isn't a plain relative path.
fn identity(path: &str) -> Option<String> {
    if path.is_empty()
        || len16(path) > 1024
        || path.contains(['\\', ':', '?', '#', '%'])
        || CONTROL.is_match(path)
    {
        return None;
    }
    let path = path.strip_prefix("./").unwrap_or(path);
    if path.split('/').any(|part| part.is_empty() || part.starts_with('.')) {
        return None;
    }
    let key: String = library_relative(path).nfc().collect();
    key.contains('/').then_some(key)
}

/// Display text without control characters. Drops anything that could hold a link or credential.
fn label(value: &str, limit: usize) -> Option<String> {
    if len16(value) > 16384 {
        return None;
    }
    let value = CONTROL.replace_all(value, " ");
    let value = trim(&value);
    let lower = value.to_lowercase();
    let private = ["://", "bearer ", "x-amz-", "data:", "token="];
    if value.is_empty() || private.iter().any(|mark| lower.contains(mark)) {
        return None;
    }
    Some(truncate16(value, limit).to_owned())
}

/// A string field. Other types and broken escapes count as empty, so they cost one field at most.
fn string(value: &RawValue) -> String {
    serde_json::from_str(value.get()).unwrap_or_default()
}

fn positive(value: &RawValue) -> Option<u64> {
    let text = value.get();
    let plain = text.len() <= 15 && text.bytes().all(|b| b.is_ascii_digit());
    if plain { text.parse().ok().filter(|n| *n > 0) } else { None }
}

/// Calls a function for each field of an object, in order.
struct EachField<F>(F);

impl<'de, F> Visitor<'de> for EachField<F>
where
    F: FnMut(String, &'de RawValue) -> serde_json::Result<()>,
{
    type Value = ();

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("an object")
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut map: A) -> Result<(), A::Error> {
        while let Some((name, value)) = map.next_entry()? {
            (self.0)(name, value).map_err(A::Error::custom)?;
        }
        Ok(())
    }
}

fn each_field<'de>(
    object: &'de str,
    visit: impl FnMut(String, &'de RawValue) -> serde_json::Result<()>,
) -> serde_json::Result<()> {
    let mut input = serde_json::Deserializer::from_str(object);
    input.deserialize_map(EachField(visit))?;
    input.end()
}

/// Array elements, up to [`MAX_ROWS`].
struct Rows<'a>(Vec<&'a RawValue>);

impl<'de: 'a, 'a> Deserialize<'de> for Rows<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RowsVisitor;
        impl<'de> Visitor<'de> for RowsVisitor {
            type Value = Rows<'de>;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "at most {MAX_ROWS} records")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut rows = Vec::new();
                while let Some(row) = seq.next_element()? {
                    if rows.len() == MAX_ROWS {
                        return Err(A::Error::custom("too many records"));
                    }
                    rows.push(row);
                }
                Ok(Rows(rows))
            }
        }
        deserializer.deserialize_seq(RowsVisitor)
    }
}

#[derive(Default)]
struct Entry {
    name: Option<String>,
    summary: Option<String>,
    genre: Option<String>,
    path: String,
    file: String,
    folder: String,
    platform: String,
    slug: String,
    bytes: Option<u64>,
    seconds: Option<u64>,
    unavailable: bool,
}

impl Entry {
    fn parse(row: &RawValue, inventory: bool) -> serde_json::Result<Self> {
        let mut entry = Self::default();
        let mut seen = HashSet::new();
        each_field(row.get(), |field, value| {
            if seen.len() >= MAX_FIELDS || seen.contains(&field) {
                return Err(serde_json::Error::custom("ambiguous record"));
            }
            match (inventory, field.as_str()) {
                (true, "Key") => entry.path = string(value),
                (true, "Size") => entry.bytes = positive(value),
                (true, _) => {}
                (false, "full_path") => entry.path = string(value),
                (false, "fs_path") => entry.folder = string(value),
                (false, "fs_name") => entry.file = string(value),
                (false, "platform_fs_slug") => entry.platform = string(value),
                (false, "platform_slug") => entry.slug = string(value),
                (false, "name") => entry.name = label(&string(value), 160),
                (false, "summary") => entry.summary = label(&string(value), 820),
                (false, "metadatum") if value.get().starts_with('{') => {
                    each_field(value.get(), |field, value| {
                        if field == "genres" && value.get().starts_with('[') {
                            for genre in serde_json::from_str::<Vec<&RawValue>>(value.get())? {
                                if entry.genre.is_none() {
                                    entry.genre = label(&string(genre), 128);
                                }
                            }
                        }
                        Ok(())
                    })?;
                }
                (false, "hltb_metadata") if value.get().starts_with('{') => {
                    each_field(value.get(), |field, value| {
                        if field == "main_story" {
                            entry.seconds = positive(value);
                        }
                        Ok(())
                    })?;
                }
                (false, "is_physical" | "is_metadata_only" | "missing_from_fs") => {
                    entry.unavailable |= serde_json::from_str::<bool>(value.get())?;
                }
                (false, "has_file_on_disk") => {
                    entry.unavailable |= !serde_json::from_str::<bool>(value.get())?;
                }
                (false, _) => {}
            }
            seen.insert(field);
            Ok(())
        })?;
        Ok(entry)
    }

    /// The library file this record describes, if its own fields agree on one.
    fn key(&self, inventory: bool) -> Option<String> {
        if self.unavailable {
            return None;
        }
        if inventory {
            return identity(&self.path);
        }
        if self.file.contains('/') {
            return None;
        }
        let fold = |value: &str| value.to_lowercase().nfc().collect::<String>();
        let folder = [&self.folder, &self.platform, &self.slug]
            .into_iter()
            .find(|folder| !folder.is_empty())
            .map_or("", |folder| folder.strip_suffix('/').unwrap_or(folder));
        let built = format!("{folder}/{}", self.file);
        let key = identity(if self.path.is_empty() { &built } else { &self.path })?;
        let agrees = (self.file.is_empty() || key.ends_with(&format!("/{}", fold(&self.file))))
            && (self.folder.is_empty()
                || self.file.is_empty()
                || identity(&built).as_deref() == Some(&key))
            && (self.platform.is_empty() || key.starts_with(&format!("{}/", fold(&self.platform))));
        agrees.then_some(key)
    }
}

/// Reads a bounded file and checks its nesting before the parser skips unknown fields.
fn read(mut file: impl Read, cancelled: &dyn Fn() -> bool) -> io::Result<Vec<u8>> {
    let invalid = |reason| io::Error::new(io::ErrorKind::InvalidData, reason);
    let mut bytes = Vec::new();
    let mut block = [0; 8192];
    let (mut depth, mut quoted, mut escaped) = (0usize, false, false);
    loop {
        if cancelled() {
            return Err(invalid("cancelled"));
        }
        let count = match file.read(&mut block) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if bytes.len() + count > MAX_BYTES {
            return Err(invalid("file too large"));
        }
        for &byte in &block[..count] {
            match byte {
                _ if escaped => escaped = false,
                b'\\' if quoted => escaped = true,
                b'"' => quoted = !quoted,
                _ if quoted => {}
                b'{' | b'[' => depth += 1,
                b'}' | b']' => {
                    depth = depth.checked_sub(1).ok_or_else(|| invalid("invalid depth"))?;
                }
                _ => {}
            }
            if depth > MAX_DEPTH {
                return Err(invalid("invalid depth"));
            }
        }
        bytes.extend_from_slice(&block[..count]);
    }
    if depth != 0 || quoted {
        return Err(invalid("truncated catalog"));
    }
    Ok(bytes)
}

fn parse(text: &str, inventory: bool, cancelled: &dyn Fn() -> bool) -> io::Result<Unique<Entry>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows = None;
    if !inventory && text.trim_start().starts_with('[') {
        rows = Some(serde_json::from_str::<Rows<'_>>(text)?);
    } else {
        let list = if inventory { "Contents" } else { "items" };
        each_field(text, |field, value| {
            if field == list {
                if rows.is_some() {
                    return Err(serde_json::Error::custom("ambiguous catalog"));
                }
                rows = Some(serde_json::from_str(value.get())?);
            }
            Ok(())
        })?;
    }
    let mut entries = HashMap::new();
    for row in rows.map_or_else(Vec::new, |Rows(rows)| rows) {
        if cancelled() {
            break;
        }
        let entry = Entry::parse(row, inventory)?;
        if let Some(key) = entry.key(inventory) {
            insert_unique(&mut entries, key, entry);
        }
    }
    Ok(entries)
}

/// Sidecar files found during a scan.
#[derive(Debug, Default)]
pub struct OfflineCatalog {
    romm: Vec<String>,
    s3: Vec<String>,
    covers: Unique<String>,
}

impl OfflineCatalog {
    /// Takes a document if it is a catalog or an imported cover.
    pub fn offer(&mut self, path: &str, uri: &str) -> bool {
        let key = sidecar(path);
        if uri.is_empty() || len16(uri) > 4096 {
            return false;
        }
        match key.as_str() {
            ROMM => self.romm.push(uri.to_owned()),
            S3 => self.s3.push(uri.to_owned()),
            _ => {
                let Some(image) = key.strip_prefix(ART) else {
                    return false;
                };
                let Some((name, "jpg" | "jpeg" | "png" | "webp")) = image.rsplit_once('.') else {
                    return false;
                };
                if let Some(id) = identity(name) {
                    if self.covers.len() < MAX_ART || self.covers.contains_key(&id) {
                        insert_unique(&mut self.covers, id, uri.to_owned());
                    }
                }
            }
        }
        true
    }

    fn load(
        manifests: &[String],
        inventory: bool,
        open: &Open<'_>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Unique<Entry>, Cancelled> {
        // With two copies there is no way to tell which one is current.
        let [uri] = manifests else {
            return Ok(HashMap::new());
        };
        let entries = open(uri).and_then(|file| read(file, cancelled)).and_then(|bytes| {
            let text = std::str::from_utf8(&bytes).map_err(io::Error::other)?;
            parse(text, inventory, cancelled)
        });
        check(cancelled)?;
        // An optional file that can't be read must not invalidate the local scan.
        Ok(entries.unwrap_or_default())
    }

    /// Fills in fields that the games don't have yet.
    ///
    /// Changes nothing if the saved index would grow past `index_limit` bytes.
    pub fn merge(
        &self,
        games: &mut [Game],
        open: &Open<'_>,
        cancelled: &dyn Fn() -> bool,
        index_limit: usize,
    ) -> Result<(), Cancelled> {
        let romm = Self::load(&self.romm, false, open, cancelled)?;
        let s3 = Self::load(&self.s3, true, open, cancelled)?;
        if romm.is_empty() && s3.is_empty() {
            return Ok(());
        }
        let mut files = HashMap::new();
        let mut stems = HashMap::new();
        let mut size = 1;
        for (index, game) in games.iter().enumerate() {
            check(cancelled)?;
            size += json_len(game) + 1;
            if size > index_limit {
                return Ok(());
            }
            let Some(key) = identity(&game.path) else { continue };
            let base = stem(&key).to_owned();
            if base != key && self.covers.contains_key(&base) {
                insert_unique(&mut stems, base, index);
            }
            if self.covers.contains_key(&key) {
                insert_unique(&mut stems, key.clone(), index);
            }
            if romm.contains_key(&key) || s3.contains_key(&key) {
                insert_unique(&mut files, key, index);
            }
        }
        // Stage every change and check the total size before touching a game.
        let mut changes = Vec::new();
        for (key, index) in &files {
            check(cancelled)?;
            let Some(index) = *index else { continue };
            let (record, object) = (get(&romm, key), get(&s3, key));
            if record.is_none() && object.is_none() {
                continue;
            }
            let before = &games[index];
            let mut game = before.clone();
            let source = if record.is_some() { "RomM" } else { "S3" };
            game.offline_catalog.get_or_insert_with(|| source.to_owned());
            if let Some(record) = record {
                game.library_title = game.library_title.or_else(|| record.name.clone());
                game.description = game.description.or_else(|| record.summary.clone());
                game.genre = game.genre.or_else(|| record.genre.clone());
                game.time_to_beat_minutes = game
                    .time_to_beat_minutes
                    .or_else(|| record.seconds.filter(|s| *s < 60_000_000).map(|s| s.div_ceil(60)));
            }
            game.offline_bytes = game.offline_bytes.or_else(|| object.and_then(|o| o.bytes));
            // A cover named after the full file name wins over one without the extension.
            let name = if self.covers.contains_key(key) { key } else { stem(key) };
            if get(&stems, name) == Some(&index) {
                game.adjacent = game.adjacent.or_else(|| get(&self.covers, name).cloned());
            }
            size += json_len(&game) - json_len(before);
            if size > index_limit {
                return Ok(());
            }
            changes.push((index, game));
        }
        check(cancelled)?;
        for (index, game) in changes {
            games[index] = game;
        }
        Ok(())
    }
}

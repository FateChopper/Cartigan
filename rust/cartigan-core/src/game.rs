use std::io;

use serde::{Deserialize, Serialize};

/// One row of the library index. Field names match the index that R370 saves.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub title: String,
    pub system: String,
    pub uri: String,
    pub path: String,
    /// The document that names the game, if `uri` is something else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default)]
    pub added_at: i64,
    /// Cover image found next to the game or in an imported media folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adjacent: Option<String>,
    /// Picture of the cartridge or disc itself, the back of the box, and a scanned manual.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back_cover: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manual: Option<String>,
    /// The name as a drawing, a wide picture for behind it, pictures of the screen, and a video.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shots: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub developer: Option<String>,
    /// How many can play, such as `1-4`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub players: Option<String>,
    /// From 0 to 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    #[serde(default, rename = "releasedate", skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_to_beat_minutes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disc_count: Option<usize>,
    /// Which offline export matched this game: `RomM` or `S3`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offline_catalog: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offline_bytes: Option<u64>,
}

impl Game {
    /// The document that the scan found.
    pub fn document(&self) -> &str {
        self.file.as_deref().unwrap_or(&self.uri)
    }
}

/// Counts what is written to it and keeps nothing.
struct Counter(usize);

impl io::Write for Counter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 += bytes.len();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Size of a value in the saved index.
pub(crate) fn json_len(value: &impl Serialize) -> usize {
    let mut counter = Counter(0);
    serde_json::to_writer(&mut counter, value).map_or(usize::MAX, |()| counter.0)
}

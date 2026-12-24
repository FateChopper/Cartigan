use std::collections::{BTreeMap, BTreeSet};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

use crate::theme::ThemeName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Ritual {
    /// The game turns to the player and slides into the slot.
    #[default]
    Full,
    /// Only the insert.
    Quick,
    Off,
}

/// What the selected game does on the upper screen while nothing happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Motion {
    /// Swings slowly from side to side, like in R370.
    #[default]
    Sway,
    /// Turns all the way around.
    Turn,
    Still,
}

pub const VOLUMES: u8 = 3;

/// A game that was started and not taken out yet. Saved, so it survives Android closing Cartigan.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub id: String,
    /// When it started or resumed, on a clock that keeps running until the device restarts.
    /// `None` while paused.
    pub since: Option<f64>,
    /// Seconds played before that.
    pub played: f64,
    /// The emulator it runs in, so it goes back to the same one.
    pub player: Option<String>,
    /// Which start of the device `since` belongs to.
    pub boot: i64,
}

/// A choice from a newer version counts as the default instead of spoiling the whole file.
fn lenient<'de, D: Deserializer<'de>, T: Default + DeserializeOwned>(
    from: D,
) -> Result<T, D::Error> {
    let value = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// Everything the player chose or earned. Unknown and missing fields are fine, so an older or
/// newer file still opens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Prefs {
    #[serde(deserialize_with = "lenient")]
    pub theme: ThemeName,
    /// The wallpaper moves.
    pub waves: bool,
    pub columns: usize,
    #[serde(deserialize_with = "lenient")]
    pub ritual: Ritual,
    /// Loudness of the interface, from 0 for off to [`VOLUMES`].
    pub volume: u8,
    pub haptics: bool,
    #[serde(deserialize_with = "lenient")]
    pub motion: Motion,
    pub reduced_motion: bool,
    /// Minutes without input before the screen saver starts. 0 turns it off.
    pub saver_minutes: u8,
    pub dim_while_playing: bool,
    /// The dimmed screen shows nothing at all, not even a clock.
    pub black_when_dim: bool,
    pub swap_screens: bool,
    pub favorites: BTreeSet<String>,
    /// Most recent first.
    pub recent: Vec<String>,
    pub play_seconds: BTreeMap<String, u64>,
    /// Finish index by game.
    pub finishes: BTreeMap<String, usize>,
    /// What the player wrote about a game.
    pub notes: BTreeMap<String, String>,
    /// The page a manual was left on, by game.
    pub pages: BTreeMap<String, usize>,
    /// Groups the player made, with the games in them.
    pub shelves: BTreeMap<String, BTreeSet<String>>,
    /// Folders that the player moved, from front to back.
    pub folder_order: Vec<String>,
    /// Folder color by folder.
    pub folder_colors: BTreeMap<String, usize>,
    /// Emulator package by system.
    pub players: BTreeMap<String, String>,
    /// The game in the console.
    pub session: Option<Session>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeName::default(),
            waves: true,
            columns: 4,
            ritual: Ritual::default(),
            volume: 2,
            haptics: true,
            motion: Motion::default(),
            reduced_motion: false,
            saver_minutes: 1,
            dim_while_playing: true,
            black_when_dim: false,
            swap_screens: false,
            favorites: BTreeSet::new(),
            recent: Vec::new(),
            play_seconds: BTreeMap::new(),
            finishes: BTreeMap::new(),
            notes: BTreeMap::new(),
            pages: BTreeMap::new(),
            shelves: BTreeMap::new(),
            folder_order: Vec::new(),
            folder_colors: BTreeMap::new(),
            players: BTreeMap::new(),
            session: None,
        }
    }
}

impl Prefs {
    /// Reads saved preferences. A damaged file gives `None`, so the caller can keep a copy of it.
    pub fn parse(text: &str) -> Option<Self> {
        let mut prefs: Self = serde_json::from_str(text).ok()?;
        prefs.columns = prefs.columns.clamp(3, 6);
        prefs.recent.truncate(30);
        prefs.volume = prefs.volume.min(VOLUMES);
        Some(prefs)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

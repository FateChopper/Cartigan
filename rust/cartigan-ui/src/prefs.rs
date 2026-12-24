use std::collections::{BTreeMap, BTreeSet};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

use crate::theme::ThemeName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Ritual {
    /// Open the case, take the game out and load the console.
    #[default]
    Full,
    /// Only the insert.
    Quick,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Arrangement {
    /// Cartridges and discs in a tray.
    #[default]
    Tray,
    /// Cases on a shelf, spines out.
    Spines,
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
    #[serde(deserialize_with = "lenient")]
    pub arrangement: Arrangement,
    pub columns: usize,
    #[serde(deserialize_with = "lenient")]
    pub ritual: Ritual,
    /// Loudness of the interface, from 0 for off to [`VOLUMES`].
    pub volume: u8,
    pub haptics: bool,
    pub reduced_motion: bool,
    pub dim_while_playing: bool,
    pub swap_screens: bool,
    pub favorites: BTreeSet<String>,
    /// Most recent first.
    pub recent: Vec<String>,
    pub play_seconds: BTreeMap<String, u64>,
    /// Finish index by game.
    pub finishes: BTreeMap<String, usize>,
    /// Emulator package by system.
    pub players: BTreeMap<String, String>,
    /// The game in the console.
    pub session: Option<Session>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeName::default(),
            arrangement: Arrangement::default(),
            columns: 4,
            ritual: Ritual::default(),
            volume: 2,
            haptics: true,
            reduced_motion: false,
            dim_while_playing: true,
            swap_screens: false,
            favorites: BTreeSet::new(),
            recent: Vec::new(),
            play_seconds: BTreeMap::new(),
            finishes: BTreeMap::new(),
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

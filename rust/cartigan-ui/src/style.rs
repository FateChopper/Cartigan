//! How Cartigan looks, as a file that the player can keep or give to someone.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::app::{App, Dock, Screen};
use crate::dress::Key;
use crate::outfit::Outfit;
use crate::paper::is_paper;
use crate::prefs::{Arrange, Face, SIZES, lenient, sane_bubbles};
use crate::scene::Wallpaper;
use crate::theme::{FOLDERS, ThemeName};

/// What a look has. Everything but the pictures, which go into the file on their own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Style {
    #[serde(deserialize_with = "lenient")]
    theme: ThemeName,
    #[serde(deserialize_with = "lenient")]
    outfit: Outfit,
    /// As in the choices.
    #[serde(deserialize_with = "lenient")]
    plain_layout: Option<(Face, Arrange)>,
    #[serde(deserialize_with = "lenient")]
    nightfall: Option<ThemeName>,
    hue: usize,
    #[serde(deserialize_with = "lenient")]
    wallpaper: Wallpaper,
    waves: bool,
    #[serde(deserialize_with = "lenient")]
    face: Face,
    #[serde(deserialize_with = "lenient")]
    arrange: Arrange,
    columns: usize,
    /// These are missing in looks from before 0.21, which leave them as they are.
    grid: Option<usize>,
    folder_rows: Option<usize>,
    accent: Option<usize>,
    #[serde(deserialize_with = "lenient")]
    bubbles: Option<Vec<Dock>>,
    /// As in the choices, but without the groups that the player made: their names are private.
    #[serde(deserialize_with = "lenient")]
    folder_colors: BTreeMap<String, usize>,
    #[serde(deserialize_with = "lenient")]
    folder_tints: BTreeMap<String, u32>,
    /// Never in a file for others, where the platform puts the pictures instead.
    #[serde(deserialize_with = "lenient")]
    pub(crate) papers: [Option<String>; 2],
}

/// Nobody has more folders than this.
const MAX_FOLDERS: usize = 400;

fn is_own(key: &str) -> bool {
    key.starts_with("shelf:")
}

impl Style {
    /// All that decides about its colors, for a small picture of it.
    pub(crate) fn colors(&self) -> Key {
        let name = self.outfit.base().unwrap_or(self.theme);
        (name, self.hue, self.accent.unwrap_or(0), self.wallpaper, self.outfit)
    }
    /// Whether the wallpaper is a picture of the player's own.
    pub(crate) fn has_picture(&self) -> bool {
        self.wallpaper == Wallpaper::Picture
    }
    /// The same layout and folders in other colors.
    pub(crate) fn in_colors(self, theme: ThemeName, hue: usize, wallpaper: Wallpaper) -> Self {
        let own = self.plain_layout.unwrap_or((self.face, self.arrange));
        Self {
            theme,
            // Only a light one can turn dark at night.
            nightfall: self.nightfall.filter(|_| theme == ThemeName::Light),
            outfit: Outfit::Classic,
            plain_layout: None,
            hue,
            accent: Some(0),
            wallpaper,
            waves: true,
            face: own.0,
            arrange: own.1,
            ..self
        }
    }
    /// The same folders in an outfit, with the layout that it brings. The one from before waits.
    pub(crate) fn in_outfit(self, outfit: Outfit) -> Self {
        let (Some(wallpaper), Some((face, arrange))) = (outfit.wallpaper(), outfit.layout()) else {
            return self;
        };
        let plain_layout = self.plain_layout.or(Some((self.face, self.arrange)));
        Self {
            outfit,
            plain_layout,
            wallpaper,
            face,
            arrange,
            accent: Some(0),
            waves: true,
            ..self
        }
    }
}

impl Style {
    /// What the player made since a look was kept stays: the colors of their own groups, and their
    /// pictures if the look has none.
    pub(crate) fn beside(mut self, now: Self) -> Self {
        fn own<T>(kept: &mut BTreeMap<String, T>, now: BTreeMap<String, T>) {
            kept.retain(|key, _| !is_own(key));
            kept.extend(now.into_iter().filter(|(key, _)| is_own(key)));
        }
        own(&mut self.folder_colors, now.folder_colors);
        own(&mut self.folder_tints, now.folder_tints);
        if self.papers.iter().all(Option::is_none) {
            self.papers = now.papers;
        }
        self
    }
}

impl App {
    pub(crate) fn style(&self) -> Style {
        let prefs = &self.prefs;
        Style {
            theme: prefs.theme,
            outfit: prefs.outfit,
            plain_layout: prefs.plain_layout,
            nightfall: prefs.nightfall,
            hue: prefs.hue,
            wallpaper: prefs.wallpaper,
            waves: prefs.waves,
            face: prefs.face,
            arrange: prefs.arrange,
            columns: prefs.columns,
            grid: Some(prefs.grid),
            folder_rows: Some(prefs.folder_rows),
            accent: Some(prefs.accent),
            bubbles: Some(prefs.bubbles.clone()),
            folder_colors: prefs.folder_colors.clone(),
            folder_tints: prefs.folder_tints.clone(),
            papers: prefs.papers.clone(),
        }
    }

    pub(crate) fn wear_style(&mut self, style: Style, now: f64) {
        let row = self.rows().get(self.row_selected).cloned();
        let prefs = &mut self.prefs;
        prefs.theme = style.theme;
        prefs.outfit = style.outfit;
        prefs.plain_layout = style.plain_layout;
        prefs.nightfall = style.nightfall.filter(|night| *night != ThemeName::Light);
        prefs.hue = style.hue.min(FOLDERS.len());
        prefs.wallpaper = style.wallpaper;
        prefs.waves = style.waves;
        prefs.face = style.face;
        prefs.arrange = style.arrange;
        prefs.columns = style.columns.clamp(3, 6);
        prefs.grid = style.grid.unwrap_or(prefs.grid).min(SIZES);
        prefs.folder_rows = style.folder_rows.unwrap_or(prefs.folder_rows).min(SIZES);
        prefs.accent = style.accent.unwrap_or(prefs.accent).min(FOLDERS.len());
        if let Some(bubbles) = style.bubbles {
            prefs.bubbles = sane_bubbles(bubbles);
        }
        prefs.folder_colors = style.folder_colors;
        prefs.folder_tints = style.folder_tints;
        prefs.papers = style.papers;
        if let Some(row) = row {
            self.stay_on(&row);
        }
        self.rebuild_filters();
        self.follow_pages(now);
        self.save();
        self.animate(now, 0.6);
    }

    /// The look as text. The platform puts the pictures themselves, as a list called `pictures`, in
    /// place of their names in `papers`.
    pub fn look_file(&self) -> String {
        let mut style = self.style();
        style.folder_colors.retain(|key, _| !is_own(key));
        style.folder_tints.retain(|key, _| !is_own(key));
        let mut papers = std::mem::take(&mut style.papers);
        if style.wallpaper != Wallpaper::Picture {
            papers = [None, None];
        } else if self.is_alone() {
            // The other one is nowhere to be seen here, so it doesn't get out by surprise.
            papers = [self.paper_file(Screen::Upper).cloned(), None];
        }
        serde_json::json!({ "cartiganLook": 1, "look": style, "papers": papers }).to_string()
    }

    /// Takes on the look in a file. `papers` are the names under which the platform saved its
    /// pictures. Returns whether it was one.
    pub fn open_look(&mut self, text: &str, papers: [Option<String>; 2], now: f64) -> bool {
        let read = || {
            let mut file: serde_json::Value = serde_json::from_str(text).ok()?;
            file.get("cartiganLook")?;
            serde_json::from_value::<Style>(file.get_mut("look")?.take()).ok()
        };
        let Some(mut style) = read() else {
            self.say("That file isn't a Cartigan theme, so nothing changed.", now);
            return false;
        };
        let before = self.style();
        let known = |key: &String| !is_own(key) && key.len() <= 80;
        style.folder_colors = std::mem::take(&mut style.folder_colors)
            .into_iter()
            .filter(|(key, _)| known(key))
            .take(MAX_FOLDERS)
            .collect();
        style.folder_tints = std::mem::take(&mut style.folder_tints)
            .into_iter()
            .filter(|(key, _)| known(key))
            .map(|(key, color)| (key, color & 0xff_ffff))
            .take(MAX_FOLDERS)
            .collect();
        style.papers = papers.map(|file| file.filter(|file| is_paper(file)));
        let mut text = "Your new theme is on. Settings can bring back the one before it.";
        if style.wallpaper == Wallpaper::Picture && style.papers.iter().all(Option::is_none) {
            style.wallpaper = Wallpaper::default();
            text = "Your new theme is on, but its picture can't be read.";
        }
        let style = style.beside(before.clone());
        self.prefs.style_before = Some(Box::new(before));
        self.wear_style(style, now);
        self.say(text, now);
        true
    }

    /// Changes back to the look from before the last file, and again to that one.
    pub(crate) fn undo_look(&mut self, now: f64) {
        if let Some(before) = self.prefs.style_before.take() {
            self.prefs.style_before = Some(Box::new(self.style()));
            self.wear_style(*before, now);
        }
    }
}

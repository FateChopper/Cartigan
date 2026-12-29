//! Whole themes. One of them changes the buttons, icons, folders, wallpaper, sounds and letters, and
//! not only the colors.
//!
//! A theme is data: colors and names in a small file, three fonts and one font with the icons. What
//! those names stand for is drawn by Cartigan, so a theme never brings anything that runs. It lies
//! over the choices of the player and changes none of them, so taking it off brings all of them back.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Deserializer};

use crate::scene::Wallpaper;
use crate::skin::{Picture, Skin};
use crate::skin_data as data;
use crate::theme::{Color, FOLDERS, Theme, ThemeName, Waves};

/// The files of one theme.
struct Bundle {
    sheet: &'static str,
    /// In the order of [`crate::text::Weight`].
    faces: [&'static [u8]; 3],
    icons: &'static [u8],
}

macro_rules! bundle {
    ($name:literal) => {
        Bundle {
            sheet: include_str!(concat!("../themes/", $name, "/theme.json")),
            faces: [
                include_bytes!(concat!("../themes/", $name, "/Quiet.ttf")),
                include_bytes!(concat!("../themes/", $name, "/Plain.ttf")),
                include_bytes!(concat!("../themes/", $name, "/Title.ttf")),
            ],
            icons: include_bytes!(concat!("../themes/", $name, "/Icons.ttf")),
        }
    };
}

/// Every theme that comes with the app, in the order of the store.
const BUNDLES: [Bundle; 1] = [bundle!("papercraft")];

/// The version of the files that this app understands.
const FORMAT: u32 = 1;

/// What keys, cards and rows are made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Keys {
    Paper,
}

/// What a folder is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Case {
    Paper,
}

/// What the buttons sound like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Foley {
    Paper,
}

/// The place behind everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Backdrop {
    Paper,
}

/// The colors of one hour of the day, as a theme writes them down.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Shades {
    #[serde(deserialize_with = "color")]
    back: Color,
    #[serde(deserialize_with = "color")]
    panel: Color,
    #[serde(deserialize_with = "color")]
    row: Color,
    #[serde(deserialize_with = "color")]
    ink: Color,
    #[serde(deserialize_with = "color")]
    muted: Color,
    #[serde(deserialize_with = "color")]
    accent: Color,
    #[serde(deserialize_with = "color")]
    on_accent: Color,
    #[serde(deserialize_with = "color")]
    edge: Color,
    #[serde(deserialize_with = "color")]
    cursor: Color,
    #[serde(deserialize_with = "color")]
    reading: Color,
    #[serde(deserialize_with = "color")]
    title: Color,
    #[serde(deserialize_with = "color")]
    title_shadow: Color,
    #[serde(deserialize_with = "color")]
    sky: Color,
    #[serde(deserialize_with = "color")]
    base: Color,
    #[serde(deserialize_with = "color")]
    deep: Color,
    #[serde(deserialize_with = "color")]
    crest: Color,
    #[serde(deserialize_with = "color")]
    glint: Color,
    #[serde(deserialize_with = "color")]
    glow: Color,
}

/// What stands in `theme.json`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Sheet {
    format: u32,
    id: String,
    name: String,
    line: String,
    about: String,
    light: Shades,
    dark: Shades,
    black: Shades,
    #[serde(deserialize_with = "papers")]
    papers: [u32; FOLDERS.len()],
    corner: f32,
    pill: f32,
    keys: Keys,
    folder: Case,
    scene: Backdrop,
    sounds: Foley,
    song: String,
}

/// One theme, ready to wear.
pub struct Outfit {
    /// What the choice of the player is saved as.
    pub id: String,
    pub(crate) name: String,
    /// A few words for its card.
    pub(crate) line: String,
    pub(crate) about: String,
    /// In the order of [`ThemeName::ALL`].
    colors: [Theme; 3],
    /// The colors of its folders and round buttons, in the order of [`FOLDERS`].
    pub(crate) papers: [u32; FOLDERS.len()],
    /// How much of the usual rounding is left on a card, and on something as round as it is high.
    pub(crate) corner: f32,
    pub(crate) pill: f32,
    pub(crate) keys: Keys,
    pub(crate) folder: Case,
    pub(crate) scene: Wallpaper,
    pub(crate) sounds: Foley,
    /// What plays as long as the player chose no song.
    pub(crate) song: Option<usize>,
    pub(crate) faces: [&'static [u8]; 3],
    pub(crate) icons: &'static [u8],
    /// Its place among all themes, from 1. Letters of different themes are told apart by it.
    pub(crate) number: usize,
}

impl std::fmt::Debug for Outfit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.id)
    }
}

impl PartialEq for Outfit {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Outfit {
    pub(crate) fn colors(&self, name: ThemeName) -> Theme {
        self.colors[name as usize]
    }

    /// One of Cartigan's folder colors, as this theme has it. A color that the player mixed stays.
    pub(crate) fn dye(&self, rgb: u32) -> u32 {
        FOLDERS.iter().position(|(_, own)| *own == rgb).map_or(rgb, |at| self.papers[at])
    }

    /// The paper that comes closest to any color.
    pub(crate) fn tone(&self, rgb: u32) -> u32 {
        if FOLDERS.iter().any(|(_, own)| *own == rgb) {
            return self.dye(rgb);
        }
        let part = |rgb: u32, by: u32| f64::from((rgb >> by) & 255);
        let far = |other: u32| -> f64 {
            [16, 8, 0].into_iter().map(|by| (part(rgb, by) - part(other, by)).powi(2)).sum()
        };
        let nearest =
            FOLDERS.iter().zip(self.papers).min_by(|(a, _), (b, _)| far(a.1).total_cmp(&far(b.1)));
        nearest.map_or(rgb, |(_, paper)| paper)
    }
}

fn hex(text: &str) -> Option<u32> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    u32::from_str_radix(digits, 16).ok()
}

fn color<'de, D: Deserializer<'de>>(from: D) -> Result<Color, D::Error> {
    let text = std::borrow::Cow::<str>::deserialize(from)?;
    hex(&text).map(Color::hex).ok_or_else(|| serde::de::Error::custom("not a color"))
}

fn papers<'de, D: Deserializer<'de>>(from: D) -> Result<[u32; FOLDERS.len()], D::Error> {
    let all = Vec::<String>::deserialize(from)?;
    let all: Option<Vec<u32>> = all.iter().map(|text| hex(text)).collect();
    all.and_then(|all| all.try_into().ok())
        .ok_or_else(|| serde::de::Error::custom("not twelve colors"))
}

impl Shades {
    fn theme(&self, name: ThemeName) -> Theme {
        let shadow = if name == ThemeName::Light { 0.6 } else { 0.8 };
        Theme {
            name,
            back: self.back,
            panel: self.panel,
            row: self.row,
            ink: self.ink,
            muted: self.muted,
            accent: self.accent,
            on_accent: self.on_accent,
            edge: self.edge,
            cursor: self.cursor,
            reading: self.reading,
            title: self.title,
            title_shadow: self.title_shadow.alpha(shadow),
            waves: Waves {
                sky: self.sky,
                base: self.base,
                deep: self.deep,
                crest: self.crest,
                glint: self.glint,
                accent: self.glow,
            },
        }
    }
}

/// Reads one theme, or says no if anything about it is wrong.
fn read(bundle: &Bundle, number: usize) -> Option<Outfit> {
    let sheet: Sheet = serde_json::from_str(bundle.sheet).ok()?;
    let whole = |share: f32| (0.0..=1.0).contains(&share);
    if sheet.format != FORMAT || !whole(sheet.corner) || !whole(sheet.pill) {
        return None;
    }
    let fonts = bundle.faces.into_iter().chain([bundle.icons]);
    if !fonts.into_iter().all(|font| ab_glyph::FontRef::try_from_slice(font).is_ok()) {
        return None;
    }
    let [light, dark, black] = ThemeName::ALL;
    Some(Outfit {
        colors: [sheet.light.theme(light), sheet.dark.theme(dark), sheet.black.theme(black)],
        song: crate::music::TRACKS.iter().position(|song| *song == sheet.song),
        scene: match sheet.scene {
            Backdrop::Paper => Wallpaper::Paper,
        },
        id: sheet.id,
        name: sheet.name,
        line: sheet.line,
        about: sheet.about,
        papers: sheet.papers,
        corner: sheet.corner,
        pill: sheet.pill,
        keys: sheet.keys,
        folder: sheet.folder,
        sounds: sheet.sounds,
        faces: bundle.faces,
        icons: bundle.icons,
        number,
    })
}

/// Every theme that can be worn. One that can't be read isn't offered.
pub(crate) fn all() -> &'static [Outfit] {
    static ALL: OnceLock<Vec<Outfit>> = OnceLock::new();
    ALL.get_or_init(|| {
        BUNDLES.iter().enumerate().filter_map(|(at, bundle)| read(bundle, at + 1)).collect()
    })
}

pub(crate) fn find(id: &str) -> Option<&'static Outfit> {
    all().iter().find(|outfit| outfit.id == id)
}

/// Where the icons of a theme begin in its font.
const FIRST: u32 = 0xe000;

/// The letter that stands for an icon in the font of a theme.
pub(crate) fn letter(picture: &Picture) -> Option<char> {
    static PLACES: OnceLock<HashMap<[u32; 4], char>> = OnceLock::new();
    let key = |picture: &Picture| picture.uv.map(f32::to_bits);
    let places = PLACES.get_or_init(|| {
        let place = |(at, skin): (usize, &&Skin)| {
            char::from_u32(FIRST + at as u32).map(|letter| (key(&skin.picture), letter))
        };
        ICONS.iter().enumerate().filter_map(place).collect()
    });
    places.get(&key(picture)).copied()
}

/// In the order of the font.
const ICONS: [&Skin; 90] = [
    &data::POCKET_SWITCH,
    &data::POCKET_CAST,
    &data::POCKET_DS,
    &data::POCKET_PS2,
    &data::POCKET_GBA,
    &data::POCKET_GB,
    &data::POCKET_ALL,
    &data::POCKET_FAVORITE,
    &data::POCKET_RECENT,
    &data::POCKET_MEDIA,
    &data::POCKET_ANDROID,
    &data::POCKET_PSP,
    &data::POCKET_CUBE,
    &data::POCKET_WII,
    &data::POCKET_GAMEPAD,
    &data::POCKET_THREE,
    &data::LINE_EDIT,
    &data::LINE_BACK,
    &data::LINE_SHELF,
    &data::LINE_MEDIA,
    &data::LINE_QUICK,
    &data::LINE_PREV,
    &data::LINE_NEXT,
    &data::LINE_GAMEPAD,
    &data::LINE_KEYBOARD,
    &data::LINE_SEARCH,
    &data::LINE_SETTINGS,
    &data::LINE_ANDROID,
    &data::LINE_FOLDER,
    &data::LINE_ALL,
    &data::LINE_FAVORITE,
    &data::LINE_RECENT,
    &data::LINE_PLAY,
    &data::LINE_USER,
    &data::LINE_MUSIC,
    &data::LINE_DOWN,
    &data::LINE_CHECK,
    &data::LINE_NOTE,
    &data::LINE_FLIP,
    &data::LINE_VOLUME_DOWN,
    &data::LINE_VOLUME_UP,
    &data::LINE_EJECT,
    &data::LINE_MOON,
    &data::LINE_PALETTE,
    &data::LINE_PLUS,
    &data::LINE_PREVIOUS,
    &data::LINE_FORWARD,
    &data::LINE_STOP,
    &data::LINE_GO,
    &data::LINE_SHUFFLE,
    &data::LINE_HEART,
    &data::LINE_PLAYLIST,
    &data::LINE_RECORD,
    &data::LINE_REMOVE,
    &data::LINE_UP,
    &data::LINE_SLEEP,
    &data::LINE_STAR,
    &data::LINE_FACE,
    &data::LINE_HAIR,
    &data::LINE_BROW,
    &data::LINE_EYE,
    &data::LINE_NOSE,
    &data::LINE_MOUTH,
    &data::LINE_GLASSES,
    &data::LINE_BEARD,
    &data::LINE_MARKS,
    &data::LINE_BODY,
    &data::LINE_MINUS,
    &data::LINE_GLOBE,
    &data::LINE_TROPHY,
    &data::LINE_STICK,
    &data::LINE_BAG,
    &data::LINE_CHAT,
    &data::LINE_WRENCH,
    &data::LINE_WIFI,
    &data::LINE_BLUETOOTH,
    &data::LINE_CAMERA,
    &data::LINE_WINDOWS,
    &data::LINE_BELL,
    &data::LINE_BATTERY,
    &data::LINE_CHART,
    &data::LINE_CLOCK,
    &data::LINE_IMAGE,
    &data::LINE_FAN,
    &data::LINE_SUN,
    &data::LINE_HOUSE,
    &data::LINE_EQUAL,
    &data::LINE_BOLT,
    &data::LINE_SPEAKER,
    &data::BRAND,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_can_be_read_and_has_a_name_of_its_own() {
        assert_eq!(all().len(), BUNDLES.len());
        for outfit in all() {
            assert_eq!(find(&outfit.id), Some(outfit));
            assert_eq!(BUNDLES[outfit.number - 1].faces, outfit.faces);
            assert!(outfit.song.is_some(), "{outfit:?} names a song that there is");
            assert!(!outfit.name.is_empty() && !outfit.line.is_empty() && !outfit.about.is_empty());
        }
    }

    #[test]
    fn a_damaged_theme_is_not_offered() {
        let whole = &BUNDLES[0];
        let with = |sheet: String| Bundle { sheet: sheet.leak(), ..*whole };
        for (from, to) in [
            ("\"format\": 1", "\"format\": 2"),
            ("#f3e7d3", "red"),
            ("\"corner\": 0.5", "\"corner\": 5"),
            ("\"keys\": \"paper\"", "\"keys\": \"script\""),
            ("\"id\"", "\"run\": \"me\", \"id\""),
        ] {
            assert!(whole.sheet.contains(from), "{from}");
            assert!(read(&with(whole.sheet.replacen(from, to, 1)), 1).is_none(), "{to}");
        }
        assert!(read(&Bundle { icons: b"no font", ..with(whole.sheet.to_owned()) }, 1).is_none());
    }

    #[test]
    fn every_icon_is_in_the_font_of_every_theme() {
        use ab_glyph::{Font, FontRef};
        for outfit in all() {
            let font = FontRef::try_from_slice(outfit.icons).unwrap();
            for skin in ICONS {
                let letter = letter(&skin.picture).expect("it has a letter");
                assert_ne!(font.glyph_id(letter).0, 0, "{outfit:?} {letter:?}");
            }
        }
    }

    #[test]
    fn everything_can_be_read_in_every_theme() {
        for outfit in all() {
            for name in ThemeName::ALL {
                let t = outfit.colors(name);
                for (text, surface) in [
                    (t.ink, t.panel),
                    (t.ink, t.row),
                    (t.muted, t.panel),
                    (t.muted, t.row),
                    (t.on_accent, t.accent),
                    (t.panel, t.ink),
                    (t.reading, t.panel),
                ] {
                    let contrast = text.contrast(surface);
                    assert!(contrast >= 4.5, "{outfit:?} {name:?}: {contrast:.2}");
                }
                assert!(t.accent.contrast(t.panel) >= 3.0, "{outfit:?} {name:?} focus");
                assert!(t.rim().contrast(t.panel) >= 3.0, "{outfit:?} {name:?} light");
                assert!(t.ink.contrast(t.chosen()) >= 7.0, "{outfit:?} {name:?} words");
                assert!(t.quiet(1.0).contrast(t.chosen()) >= 4.5, "{outfit:?} {name:?} quiet");
                let [_, ground, ..] = crate::scene::colors(outfit.scene, name, None);
                assert!(t.title.contrast(ground) >= 7.0, "{outfit:?} {name:?} title");
            }
            for paper in outfit.papers {
                // The white signs on folders and round buttons are large.
                let contrast = Color::hex(paper).contrast(Color::WHITE);
                assert!(contrast >= 3.0, "{outfit:?} {paper:06x}: {contrast:.2}");
            }
        }
    }

    #[test]
    fn a_color_that_the_player_mixed_is_near_one_of_its_papers() {
        for outfit in all() {
            for (at, (_, own)) in FOLDERS.iter().enumerate() {
                assert_eq!(outfit.tone(*own), outfit.papers[at]);
            }
            assert_eq!(outfit.tone(0xe74a60), outfit.papers[6]);
            assert_eq!(outfit.dye(0xe74a60), 0xe74a60);
        }
    }
}

//! What Java needs to know to look like Cartigan on top of other apps: the keyboard, the quick menu
//! and the page for when Cartigan can't start. They run without this library, so they read a file.

use serde_json::{Value, json};

use crate::dress::{color, dressed};
use crate::outfit::{self, Outfit};
use crate::papercraft;
use crate::prefs::Prefs;
use crate::skin_data as data;
use crate::theme::{Color, Theme, ThemeName};

/// The name of that file, beside the preferences. Look.java reads it.
pub const FILE: &str = "over.json";

/// The colors that keys have in Keys.java.
const KEYS: [u32; 6] = [0xff9d3c, 0x3f97f0, 0xf2618f, 0x8f7bf0, 0x64748b, 0xe5484d];

fn hex(color: Color) -> String {
    let [r, g, b] = [0, 1, 2].map(|part| (color.0[part].clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// The font of the keys among the assets, and how much larger its letters have to be set.
fn letters(outfit: Outfit) -> (&'static str, f32) {
    match outfit {
        Outfit::Classic => ("Title", 1.0),
        Outfit::Nightdrive => ("ChakraPetch-Bold", 1.0),
        Outfit::Pixel => ("Jersey10-Regular", 1.32),
        Outfit::Notebook => ("PatrickHand-Regular", 1.14),
        Outfit::Terminal => ("VT323-Regular", 1.26),
        // Its titles have no small letters, and a keyboard needs them.
        Outfit::Pop => ("ComicNeue-Bold", 1.04),
        Outfit::Gallery => ("Poppins-Medium", 0.92),
        Outfit::Papercraft => ("Papercraft-Title", 1.0),
        Outfit::Drops => ("VarelaRound-Regular", 1.0),
        Outfit::Crossbar => ("Hind-Regular", 1.1),
        Outfit::Blades => ("Rajdhani-SemiBold", 1.12),
        Outfit::Rails => ("FiraSans-Medium", 1.0),
        Outfit::Channel | Outfit::Square => ("Title", 1.0),
    }
}

/// The same for a number that stands out, such as how loud it is.
fn numbers(outfit: Outfit) -> (&'static str, f32) {
    match outfit {
        Outfit::Pop => ("Bangers-Regular", 1.12),
        Outfit::Gallery => ("DMSerifDisplay-Regular", 1.08),
        _ => letters(outfit),
    }
}

/// Icons that a theme draws in its own way, as letters of its font. They have the names of the
/// pictures among the assets.
fn signs(outfit: Outfit) -> serde_json::Map<String, Value> {
    let own = [
        ("loud", &data::LINE_VOLUME_UP),
        ("quiet", &data::LINE_VOLUME_DOWN),
        ("sun", &data::LINE_SUN),
    ];
    let paper = outfit == Outfit::Papercraft;
    let all = own.into_iter().filter(|_| paper);
    all.filter_map(|(name, skin)| {
        Some((name.into(), papercraft::letter(&skin.picture)?.to_string().into()))
    })
    .collect()
}

/// From the top of a page to its end, the empty part of a slider, and a round button.
fn grounds(t: &Theme, dye: Option<Color>) -> [Color; 4] {
    if t.outfit != Outfit::Classic {
        return [t.back, t.back, t.panel.mix(t.muted, 0.35), t.row];
    }
    let [sky, ground, groove] = match t.name {
        ThemeName::Light => [0xfbfdfe, 0xcfe5f6, 0xcfe6e2],
        ThemeName::Dark => [0x17273f, 0x0e2140, 0x2b4c66],
        ThemeName::Amoled => [0x000000, 0x0b1118, 0x454c53],
    }
    .map(|rgb| Color::hex(rgb).dyed(dye));
    [sky, ground, groove, groove]
}

fn described(t: &Theme, dye: Option<Color>) -> Value {
    let [sky, ground, groove, disc] = grounds(t, dye);
    let mut keys = serde_json::Map::new();
    if t.outfit != Outfit::Classic {
        for rgb in KEYS {
            let pair = |on| {
                let (fill, ink) = outfit::key(t, Some((Color::hex(rgb), on)));
                [hex(fill), hex(ink)]
            };
            keys.insert(hex(Color::hex(rgb)), json!([pair(false), pair(true)].concat()));
        }
    }
    json!({
        "bright": t.name == ThemeName::Light,
        "panel": hex(t.panel),
        "row": hex(t.row),
        "ink": hex(t.ink),
        "muted": hex(t.muted),
        "accent": hex(t.accent),
        "onAccent": hex(t.on_accent),
        "edge": hex(t.edge),
        "cursor": hex(t.cursor),
        "chosen": hex(t.chosen()),
        "rim": hex(t.rim()),
        "sky": hex(sky),
        "ground": hex(ground),
        "groove": hex(groove),
        "disc": hex(disc),
        "keys": keys,
    })
}

/// The file for these choices.
pub fn text(prefs: &Prefs) -> String {
    let worn = |name| {
        let key = (name, prefs.hue, prefs.accent, prefs.wallpaper, prefs.outfit);
        described(&dressed(key), color(prefs.hue))
    };
    let outfit = prefs.outfit;
    let day = outfit.base().unwrap_or(prefs.theme);
    let night = prefs.nightfall.filter(|_| outfit == Outfit::Classic);
    let (font, grow) = letters(outfit);
    let (number, swell) = numbers(outfit);
    let bend = outfit::bend(outfit);
    json!({
        "outfit": outfit,
        "font": font,
        "grow": grow,
        "bend": if outfit == Outfit::Papercraft { 0.45 } else { bend },
        "day": worn(day),
        "night": night.map(worn),
        "volume": {
            "everywhere": prefs.volume_everywhere,
            "apart": prefs.own_buttons,
            "font": number,
            "grow": swell,
            "signs": signs(outfit),
        },
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(prefs: &Prefs) -> Value {
        serde_json::from_str(&text(prefs)).unwrap()
    }

    #[test]
    fn the_usual_themes_look_as_they_did_before_there_was_a_file() {
        // The same as in Look.java, which uses them without a file.
        for (theme, sky, panel, accent, rim, groove) in [
            (ThemeName::Light, "#fbfdfe", "#fcffff", "#006c62", "#0095a4", "#cfe6e2"),
            (ThemeName::Dark, "#17273f", "#172c47", "#62f6dc", "#00c6da", "#2b4c66"),
            (ThemeName::Amoled, "#000000", "#292d32", "#a9e6de", "#00c6da", "#454c53"),
        ] {
            let file = read(&Prefs { theme, ..Prefs::default() });
            let day = &file["day"];
            let found = ["sky", "panel", "accent", "rim", "groove"].map(|name| &day[name]);
            assert_eq!(found, [sky, panel, accent, rim, groove], "{theme:?}");
            assert_eq!((&file["outfit"], &file["night"]), (&json!("Classic"), &Value::Null));
        }
        let nightfall = Some(ThemeName::Dark);
        let file = read(&Prefs { nightfall, ..Prefs::default() });
        assert_eq!(
            (&file["day"]["bright"], &file["night"]["bright"]),
            (&json!(true), &json!(false))
        );
    }

    #[test]
    fn the_slider_in_every_app_gets_its_letters_and_signs() {
        let volume = |outfit| read(&Prefs { outfit, ..Prefs::default() })["volume"].clone();
        let usual = volume(Outfit::Classic);
        assert_eq!((&usual["everywhere"], &usual["apart"]), (&json!(true), &json!([])));
        assert_eq!(usual["signs"], json!({}));
        let paper = volume(Outfit::Papercraft);
        for name in ["loud", "quiet", "sun"] {
            let sign = paper["signs"][name].as_str().unwrap_or_default();
            assert_eq!(sign.chars().count(), 1, "{name}");
        }
    }

    #[test]
    fn every_outfit_has_its_font_and_keys_that_can_be_read() {
        let fonts = concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/themes/");
        for outfit in Outfit::ALL {
            let (font, _) = letters(outfit);
            let known = outfit == Outfit::Classic || font == "Title";
            for font in [font, numbers(outfit).0] {
                assert!(known || std::path::Path::new(&format!("{fonts}{font}.ttf")).exists());
            }
            let Some(t) = outfit.theme() else { continue };
            for rgb in KEYS {
                for on in [false, true] {
                    let (fill, ink) = outfit::key(&t, Some((Color::hex(rgb), on)));
                    let contrast = ink.contrast(fill);
                    assert!(contrast >= 3.0, "{outfit:?} {rgb:06x} {on}: {contrast:.2}");
                }
            }
            let [.., groove, disc] = grounds(&t, None);
            assert!(t.accent.contrast(groove) >= 2.0, "{outfit:?} slider");
            assert!(t.ink.contrast(disc) >= 4.5, "{outfit:?} button");
        }
    }
}

//! The theme Papercraft: what its icons, folders and colors are cut from.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::geometry::Mat4;
use crate::paint::{Cut, Matter, Object, Painter, Soft};
use crate::skin::{FOLIO, Picture, Skin};
use crate::skin_data as data;
use crate::stage::POCKET;
use crate::theme::{Color, FOLDERS};

/// The colors of its folders and round buttons, in the order of [`FOLDERS`].
const PAPERS: [u32; FOLDERS.len()] = [
    0x2f73b8, 0xdf6a7c, 0x8f78bd, 0x3f9a80, 0xdc7a2e, 0x4059ad, 0xcb402b, 0x3c93a8, 0x65559b,
    0x6d8d3a, 0xad5487, 0x21707b,
];

/// The paper that comes closest to a color, as see-through as it was.
pub(crate) fn tone(color: Color) -> Color {
    let far = |rgb: u32| -> f32 {
        let other = Color::hex(rgb);
        (0..3).map(|part| (color.0[part] - other.0[part]).powi(2)).sum()
    };
    let nearest = FOLDERS.iter().zip(PAPERS).min_by(|(a, _), (b, _)| far(a.1).total_cmp(&far(b.1)));
    nearest.map_or(color, |(_, paper)| Color::hex(paper).alpha(color.0[3]))
}

/// A sheet of card for a folder that is cut out of paper.
const SHEET: Soft = Soft {
    depth: 4.0,
    radius: 0.0,
    edge: 0.8,
    color: Color::WHITE,
    gloss: 0.0,
    matter: Matter::Paper,
    wear: 0.0,
};
/// Paper that nothing is printed on.
pub(crate) const CREAM: Color = Color::hex(0xfffaf0);

/// The back of a paper folder: a sheet with a tab, and the lining in front of it.
pub(crate) fn paper_back(p: &mut Painter, object: &mut Object, at: &Mat4, tint: Color) {
    let (w, h) = FOLIO.size;
    let back = Soft { color: tint.mix(Color::hex(0x2a1c33), 0.24), ..SHEET };
    let cut = |corners: [f32; 4]| Cut { corners, ..Cut::default() };
    // The tab has straight corners, as scissors leave them.
    let tab = *at * Mat4::translate(12.0, -9.0, -31.0);
    p.mold(object, &tab, (122.0, 60.0), back, cut([-17.0, -17.0, 0.0, 0.0]));
    let sheet = *at * Mat4::translate(0.0, 12.0, -30.0);
    p.mold(object, &sheet, (w, h - 12.0), back, cut([7.0, 12.0, 10.0, 10.0]));
    // A lighter lining, a little smaller all around.
    let lining = Soft { depth: 2.0, color: CREAM.mix(tint, 0.1), ..SHEET };
    let inner = *at * Mat4::translate(9.0, 22.0, -24.0);
    p.mold(object, &inner, (w - 18.0, h - 30.0), lining, cut([5.0; 4]));
}

/// Its front: a pocket with a folded edge, and a label. Returns the color of the sign on it.
pub(crate) fn paper_front(p: &mut Painter, object: &mut Object, at: &Mat4, tint: Color) -> Color {
    let (w, h) = POCKET;
    let cut = |corners: [f32; 4]| Cut { corners, ..Cut::default() };
    let pocket = Soft { depth: 6.0, color: tint, ..SHEET };
    p.mold(object, at, POCKET, pocket, cut([-13.0, -13.0, 11.0, 11.0]));
    // The upper edge is folded over to the front.
    let fold = Soft { depth: 2.6, color: tint.mix(Color::WHITE, 0.2), ..SHEET };
    let strip = *at * Mat4::translate(6.0, 7.0, 3.0);
    p.mold(object, &strip, (w - 12.0, 15.0), fold, cut([-8.0, -8.0, 2.0, 2.0]));
    let side = 74.0;
    let label = Soft { depth: 3.0, color: CREAM, ..SHEET };
    let place = *at * Mat4::translate((w - side) / 2.0, (h - side) / 2.0 + 1.0, 3.4);
    p.mold(object, &place, (side, side), label, cut([19.0; 4]));
    tint.mix(Color::hex(0x2a1c33), 0.12)
}

/// Where the icons of the theme begin in its font.
const FIRST: u32 = 0xe000;

/// The letter that stands for an icon in the font of the theme.
pub(crate) fn letter(picture: &Picture) -> Option<char> {
    static PLACES: OnceLock<HashMap<[u32; 4], char>> = OnceLock::new();
    let key = |picture: &Picture| picture.uv.map(f32::to_bits);
    let places = PLACES.get_or_init(|| {
        let place = |(at, skin): (usize, &&Skin)| {
            char::from_u32(FIRST + at as u32).map(|letter| (key(&skin.picture), letter))
        };
        // Its heart is full, and that is a favorite. One that isn't keeps the usual outline.
        let full =
            |(_, skin): &(usize, &&Skin)| key(&skin.picture) != key(&data::LINE_HEART.picture);
        ICONS.iter().enumerate().filter(full).filter_map(place).collect()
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
    fn every_icon_is_in_the_font() {
        let fonts = crate::text::Fonts::new(None);
        for skin in ICONS {
            if skin.picture.uv == data::LINE_HEART.picture.uv {
                assert_eq!(letter(&skin.picture), None, "an empty heart isn't a full one");
                continue;
            }
            let letter = letter(&skin.picture).expect("it has a letter");
            assert!(fonts.icon(letter).is_some(), "{letter:?}");
        }
    }

    #[test]
    fn white_signs_can_be_seen_on_every_paper() {
        for (at, (name, own)) in FOLDERS.iter().enumerate() {
            let paper = tone(Color::hex(*own));
            assert_eq!(paper, Color::hex(PAPERS[at]), "{name}");
            assert!(paper.contrast(Color::WHITE) >= 3.0, "{name}");
        }
    }
}

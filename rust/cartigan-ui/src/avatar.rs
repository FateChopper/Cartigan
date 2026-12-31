//! The player's character: a big round head with a simple face on a small body, in the spirit of
//! the ones people made on the Wii. Every shape here is our own and is built from formulas, so any
//! mix of choices gives a whole character. The renderer keeps the meshes and only moves them.

pub(crate) mod builder;
mod face;
pub mod grain;
mod mesh;
mod model;
mod parts;
mod pose;
mod wear;

use face::*;
use mesh::*;
pub use mesh::{BONES, Corner, Figure, Model, QUIET, SCULPTED};
use model::*;
#[cfg(test)]
use pose::*;
pub use pose::{
    ASLEEP, BACKDROPS, DANCING, Footprint, HELLO, HERO, HOORAY, JUMPING, LAMP, LAUGHING, PEACE,
    Part, Pose, STANCES, STRONG, SURPRISED, Stance, TADA, figure, footprint, over, part_at, seen,
    whole,
};

use grain::Kind;
use parts::{Dot, Sculpt};

// What can be chosen ------------------------------------------------------------------------------

/// The places of the choices in a [`Look`].
pub const SHIRT: usize = 0;
pub const HEIGHT: usize = 1;
pub const BUILD: usize = 2;
pub const FACE: usize = 3;
pub const SKIN: usize = 4;
pub const HAIR: usize = 5;
pub const HAIR_COLOR: usize = 6;
pub const BROWS: usize = 7;
pub const BROW_SIZE: usize = 8;
pub const BROW_HEIGHT: usize = 9;
pub const BROW_GAP: usize = 10;
pub const EYES: usize = 11;
pub const EYE_COLOR: usize = 12;
pub const EYE_SIZE: usize = 13;
pub const EYE_HEIGHT: usize = 14;
pub const EYE_GAP: usize = 15;
pub const NOSE: usize = 16;
pub const NOSE_SIZE: usize = 17;
pub const NOSE_HEIGHT: usize = 18;
pub const MOUTH: usize = 19;
pub const MOUTH_COLOR: usize = 20;
pub const MOUTH_SIZE: usize = 21;
pub const MOUTH_HEIGHT: usize = 22;
pub const GLASSES: usize = 23;
pub const GLASSES_COLOR: usize = 24;
pub const BEARD: usize = 25;
pub const MARKS: usize = 26;
pub const OUTFIT: usize = 27;
pub const TROUSERS: usize = 28;
pub const HAT: usize = 29;
pub const HAT_COLOR: usize = 30;
/// How the trousers are cut.
pub const CUT: usize = 31;
pub const SHOES: usize = 32;
pub const SHOE_COLOR: usize = 33;
pub const PARTS: usize = 34;

/// One choice for every part. Sizes and places go from 0 to 6, with 3 in the middle.
pub type Look = [u8; PARTS];

const STEPS: u8 = 7;
/// How many hairstyles there are.
pub(super) const HAIRS_COUNT: usize = 44;
/// How many choices every part has.
pub const COUNTS: Look = [
    24,
    STEPS,
    STEPS,
    12,
    16,
    HAIRS_COUNT as u8,
    24,
    18,
    STEPS,
    STEPS,
    STEPS,
    24,
    12,
    STEPS,
    STEPS,
    STEPS,
    14,
    STEPS,
    STEPS,
    24,
    12,
    STEPS,
    STEPS,
    16,
    12,
    14,
    16,
    20,
    16,
    25,
    24,
    6,
    10,
    16,
];
/// The character before anything is chosen.
pub const START: Look = [
    5, 3, 3, 0, 1, 2, 1, 0, 3, 3, 3, 1, 0, 3, 3, 3, 0, 3, 3, 0, 0, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0,
];

// New colors go to the end, because a saved character knows them by their place.
pub const SHIRTS: [u32; 24] = [
    0xe0393e, 0xf0822e, 0xf7cf3c, 0x94cf3f, 0x219a58, 0x2f62cf, 0x47b7ea, 0xf27ba6, 0x8450c4,
    0x7d5237, 0xf3f5f6, 0x31363f, 0x7fd9c4, 0xb9a4ee, 0x8d1f3c, 0x8b95a3, 0x1f3b73, 0xd9b48a,
    0xffa58f, 0x5c6b2f, 0xc2e86b, 0xc73a86, 0x187f86, 0xffe7a3,
];
pub const SKINS: [u32; 16] = [
    0xffe1c9, 0xfbcfa6, 0xf0b684, 0xdc9a66, 0xb97747, 0x8f5834, 0x653a24, 0xf6c3b5, 0xfff0e2,
    0xe6ab84, 0xa5673c, 0x4a2b1e, 0x9bd48a, 0x8cc4f0, 0xc3a8ee, 0xb9c3cc,
];
pub const HAIRS: [u32; 24] = [
    0x2a2530, 0x5b3826, 0x8d5732, 0xc4884a, 0xf0cd74, 0xb0b5bd, 0xc24a34, 0x3b72c4, 0xf4f1ea,
    0xe5813a, 0xf08ab4, 0x8a5bc8, 0x35b3a6, 0x5fb04a, 0x7a2436, 0x39414f, 0x3b2a22, 0xa8663c,
    0xe3b877, 0x7c6a5c, 0xd8323c, 0x7cc4f2, 0xc9a7f0, 0xbfe07a,
];
pub const IRISES: [u32; 12] = [
    0x37231c, 0x7a4a26, 0x3c8a4c, 0x3a7fd0, 0x7d8894, 0x8a57c4, 0xc78a22, 0x1fa3a0, 0xd64550,
    0x9a6b2e, 0x7fb84a, 0xe07ab0,
];
pub const LIPS: [u32; 12] = [
    0xc4574a, 0xe0768a, 0xa5333f, 0x8e5641, 0xf0a08c, 0xd6336c, 0x6d2f4f, 0x5a3a34, 0xe23b3b,
    0xf28a4b, 0x7a4fb0, 0x2b2730,
];
pub const FRAMES: [u32; 12] = [
    0x26282e, 0x8a5430, 0xd33b41, 0x2f66c9, 0xe2b13f, 0xe9edf0, 0x2f9a6a, 0xf08ab4, 0x8450c4,
    0xf0822e, 0x47b7ea, 0x8b95a3,
];
pub const TROUSERS_COLORS: [u32; 16] = [
    0x4a5160, 0x3f66a8, 0x25282f, 0xc9ab7c, 0x5f6b3c, 0x7c3b46, 0xe4e7ea, 0x6d5546, 0xd8434a,
    0xf0bf3e, 0x2f9a6a, 0x7a55b8, 0xf08ab4, 0x6fb7e6, 0x2b3f74, 0xa9b0ba,
];
pub const SHOE_COLORS: [u32; 16] = [
    0x39404e, 0xe0393e, 0x2f62cf, 0xf2f4f6, 0x7d5237, 0x219a58, 0xf7cf3c, 0xf27ba6, 0x8450c4,
    0x47b7ea, 0xf0822e, 0xc9ab7c, 0x7fd9c4, 0x8d1f3c, 0x8b95a3, 0x1f232b,
];
/// Of a hat, or whatever else is on the head.
pub const HATS: [u32; 24] = [
    0xe0393e, 0xf2c23e, 0xf0822e, 0x94cf3f, 0x219a58, 0x2f62cf, 0x47b7ea, 0xf27ba6, 0x8450c4,
    0x7d5237, 0xf3f5f6, 0x31363f, 0x7fd9c4, 0xb9a4ee, 0x8d1f3c, 0x8b95a3, 0x1f3b73, 0xd9b48a,
    0xffa58f, 0x5c6b2f, 0xc2e86b, 0xc73a86, 0x187f86, 0xffe7a3,
];

/// What a page of the maker is about. The upper screen goes there, and so does every picture of a
/// choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Focus {
    #[default]
    Whole,
    /// The head with all of its hair.
    Hair,
    Hat,
    Head,
    Beard,
    /// From the forehead to the mouth.
    Face,
    Eyes,
    Nose,
    Mouth,
    /// From the chin down.
    Clothes,
    /// From the belly down.
    Legs,
    /// From the knees down.
    Feet,
}

/// A page of the maker.
pub struct Tab {
    pub name: &'static str,
    /// The part whose choices are shown as faces.
    pub part: Option<usize>,
    /// The parts that are a color, with their names and colors.
    pub tints: &'static [(usize, &'static str, &'static [u32])],
    /// Parts that go up and down a step.
    pub steps: &'static [(usize, &'static str)],
    pub focus: Focus,
}

/// The pages without a part of their own: where everything begins, the size of the body, and the
/// picture.
pub const ME: usize = 0;
pub const FIGURE: usize = 2;
pub const PORTRAIT: usize = 15;
const HAIR_TINT: (usize, &str, &[u32]) = (HAIR_COLOR, "Hair color", &HAIRS);
const SKIN_TINT: (usize, &str, &[u32]) = (SKIN, "Skin", &SKINS);
pub const TABS: [Tab; 16] = [
    Tab { name: "My avatar", part: None, tints: &[], steps: &[], focus: Focus::Whole },
    Tab { name: "Shape", part: Some(FACE), tints: &[SKIN_TINT], steps: &[], focus: Focus::Head },
    Tab {
        name: "Body",
        part: None,
        tints: &[SKIN_TINT],
        steps: &[(HEIGHT, "Height"), (BUILD, "Build")],
        focus: Focus::Whole,
    },
    Tab { name: "Marks", part: Some(MARKS), tints: &[], steps: &[], focus: Focus::Face },
    Tab { name: "Style", part: Some(HAIR), tints: &[HAIR_TINT], steps: &[], focus: Focus::Hair },
    Tab { name: "Beard", part: Some(BEARD), tints: &[HAIR_TINT], steps: &[], focus: Focus::Beard },
    Tab {
        name: "Eyes",
        part: Some(EYES),
        tints: &[(EYE_COLOR, "Color", &IRISES)],
        steps: &[(EYE_SIZE, "Size"), (EYE_HEIGHT, "Height"), (EYE_GAP, "Space")],
        focus: Focus::Eyes,
    },
    Tab {
        name: "Eyebrows",
        part: Some(BROWS),
        tints: &[HAIR_TINT],
        steps: &[(BROW_SIZE, "Size"), (BROW_HEIGHT, "Height"), (BROW_GAP, "Space")],
        focus: Focus::Eyes,
    },
    Tab {
        name: "Glasses",
        part: Some(GLASSES),
        tints: &[(GLASSES_COLOR, "Frame", &FRAMES)],
        steps: &[],
        focus: Focus::Face,
    },
    Tab {
        name: "Mouth",
        part: Some(MOUTH),
        tints: &[(MOUTH_COLOR, "Color", &LIPS)],
        steps: &[(MOUTH_SIZE, "Size"), (MOUTH_HEIGHT, "Height")],
        focus: Focus::Mouth,
    },
    Tab {
        name: "Nose",
        part: Some(NOSE),
        tints: &[],
        steps: &[(NOSE_SIZE, "Size"), (NOSE_HEIGHT, "Height")],
        focus: Focus::Nose,
    },
    Tab {
        name: "Top",
        part: Some(OUTFIT),
        tints: &[(SHIRT, "Color", &SHIRTS)],
        steps: &[],
        focus: Focus::Clothes,
    },
    Tab {
        name: "Legs",
        part: Some(CUT),
        tints: &[(TROUSERS, "Color", &TROUSERS_COLORS)],
        steps: &[],
        focus: Focus::Legs,
    },
    Tab {
        name: "Shoes",
        part: Some(SHOES),
        tints: &[(SHOE_COLOR, "Color", &SHOE_COLORS)],
        steps: &[],
        focus: Focus::Feet,
    },
    Tab {
        name: "Hats",
        part: Some(HAT),
        tints: &[(HAT_COLOR, "Color", &HATS)],
        steps: &[],
        focus: Focus::Hat,
    },
    Tab { name: "Pose", part: None, tints: &[], steps: &[], focus: Focus::Whole },
];

/// The pages that belong together, in the order of [`TABS`].
pub const GROUPS: [(&str, std::ops::Range<usize>); 7] = [
    ("Me", 0..1),
    ("Face", 1..4),
    ("Hair", 4..6),
    ("Eyes", 6..9),
    ("Mouth", 9..11),
    ("Clothes", 11..15),
    ("Pose", 15..16),
];

/// Bodies to begin with: their height and build.
const BODIES: [[u8; 2]; 9] =
    [[1, 1], [1, 3], [1, 5], [3, 1], [3, 3], [3, 5], [5, 1], [5, 3], [5, 5]];

/// Characters to begin with. Each one says only what isn't usual.
const PEOPLE: [&[(usize, u8)]; 16] = [
    &[],
    &[
        (HAIR, 8),
        (HAIR_COLOR, 9),
        (OUTFIT, 6),
        (SHIRT, 2),
        (TROUSERS, 1),
        (EYES, 7),
        (EYE_COLOR, 2),
        (MARKS, 3),
    ],
    &[
        (SKIN, 5),
        (HAIR, 14),
        (HAIR_COLOR, 0),
        (OUTFIT, 3),
        (SHIRT, 1),
        (EYES, 2),
        (MOUTH, 1),
        (NOSE, 1),
        (BROWS, 1),
    ],
    &[
        (SKIN, 0),
        (HAIR, 23),
        (HAIR_COLOR, 4),
        (OUTFIT, 5),
        (SHIRT, 10),
        (TROUSERS, 2),
        (EYE_COLOR, 3),
        (GLASSES, 1),
        (FACE, 5),
    ],
    &[
        (SKIN, 6),
        (HAIR, 13),
        (HAIR_COLOR, 0),
        (OUTFIT, 7),
        (SHIRT, 7),
        (EYES, 7),
        (MOUTH, 8),
        (FACE, 1),
    ],
    &[
        (SKIN, 2),
        (HAIR, 3),
        (HAIR_COLOR, 0),
        (OUTFIT, 4),
        (SHIRT, 0),
        (TROUSERS, 2),
        (EYES, 8),
        (BROWS, 3),
        (FACE, 3),
    ],
    &[
        (SKIN, 7),
        (HAIR, 11),
        (HAIR_COLOR, 10),
        (OUTFIT, 2),
        (SHIRT, 12),
        (EYES, 11),
        (EYE_COLOR, 5),
        (HEIGHT, 1),
        (FACE, 4),
    ],
    &[
        (SKIN, 1),
        (HAIR, 0),
        (HAIR_COLOR, 5),
        (OUTFIT, 1),
        (SHIRT, 14),
        (BEARD, 4),
        (BUILD, 5),
        (HEIGHT, 4),
        (EYES, 0),
        (FACE, 7),
    ],
    &[
        (SKIN, 4),
        (HAIR, 20),
        (HAIR_COLOR, 1),
        (OUTFIT, 3),
        (SHIRT, 8),
        (EYES, 2),
        (EYE_COLOR, 1),
        (FACE, 2),
        (HEIGHT, 5),
    ],
    &[
        (SKIN, 3),
        (HAIR, 1),
        (HAIR_COLOR, 0),
        (HAT, 3),
        (HAT_COLOR, 1),
        (OUTFIT, 4),
        (SHIRT, 4),
        (TROUSERS, 3),
        (GLASSES, 6),
    ],
    &[
        (SKIN, 1),
        (HAIR, 28),
        (HAIR_COLOR, 6),
        (OUTFIT, 9),
        (SHIRT, 6),
        (CUT, 1),
        (TROUSERS, 14),
        (SHOES, 6),
        (SHOE_COLOR, 1),
        (EYES, 12),
        (EYE_COLOR, 2),
        (MARKS, 10),
        (MOUTH, 19),
    ],
    &[
        (SKIN, 5),
        (HAIR, 33),
        (HAIR_COLOR, 0),
        (OUTFIT, 13),
        (SHIRT, 1),
        (CUT, 4),
        (TROUSERS, 2),
        (SHOES, 1),
        (SHOE_COLOR, 4),
        (EYES, 15),
        (BEARD, 9),
        (BROWS, 13),
        (FACE, 9),
    ],
    &[
        (SKIN, 0),
        (HAIR, 37),
        (HAIR_COLOR, 10),
        (OUTFIT, 18),
        (SHIRT, 8),
        (SHOES, 7),
        (SHOE_COLOR, 3),
        (EYES, 22),
        (EYE_COLOR, 5),
        (HAT, 19),
        (HAT_COLOR, 7),
        (FACE, 8),
        (HEIGHT, 2),
    ],
    &[
        (SKIN, 2),
        (HAIR, 25),
        (HAIR_COLOR, 0),
        (OUTFIT, 11),
        (SHIRT, 11),
        (TROUSERS, 2),
        (SHOES, 3),
        (SHOE_COLOR, 15),
        (GLASSES, 11),
        (GLASSES_COLOR, 0),
        (EYES, 14),
        (BROWS, 17),
        (HEIGHT, 5),
    ],
    &[
        (SKIN, 6),
        (HAIR, 43),
        (HAIR_COLOR, 0),
        (OUTFIT, 17),
        (SHIRT, 12),
        (CUT, 2),
        (TROUSERS, 9),
        (SHOES, 8),
        (SHOE_COLOR, 7),
        (EYES, 19),
        (EYE_COLOR, 1),
        (MOUTH, 13),
        (FACE, 1),
        (HEIGHT, 1),
    ],
    &[
        (SKIN, 1),
        (HAIR, 41),
        (HAIR_COLOR, 8),
        (OUTFIT, 16),
        (SHIRT, 16),
        (BEARD, 8),
        (EYES, 16),
        (GLASSES, 5),
        (GLASSES_COLOR, 4),
        (BUILD, 5),
        (HEIGHT, 2),
        (SHOES, 4),
        (SHOE_COLOR, 4),
        (FACE, 4),
    ],
];

/// How many choices a page shows as pictures.
pub fn choices(page: usize) -> usize {
    match (page, TABS[page].part) {
        (_, Some(part)) => usize::from(COUNTS[part]),
        (ME, _) => PEOPLE.len(),
        (FIGURE, _) => BODIES.len(),
        _ => STANCES.len(),
    }
}

/// The character with one of those choices.
pub fn with(page: usize, choice: usize, look: &Look) -> Look {
    let mut look = *look;
    match (page, TABS[page].part) {
        (_, Some(part)) => look[part] = choice as u8,
        (ME, _) => {
            look = START;
            for &(part, value) in PEOPLE[choice] {
                look[part] = value;
            }
        }
        (FIGURE, _) => [look[HEIGHT], look[BUILD]] = BODIES[choice],
        _ => {}
    }
    look
}

/// Makes a saved look safe, whatever is in it.
pub fn sane(saved: &[u8]) -> Look {
    std::array::from_fn(|part| {
        saved.get(part).copied().filter(|v| *v < COUNTS[part]).unwrap_or(START[part])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every choice of every part gives a whole character within its space.
    #[test]
    fn every_choice_builds() {
        for part in 0..PARTS {
            for choice in 0..COUNTS[part] {
                let mut look = START;
                look[part] = choice;
                for large in [false, true] {
                    let model = Model::new(&look, large);
                    assert!(model.points.len() < 90_000, "{}", model.points.len());
                    assert!(model.triangles.iter().all(|t| (*t as usize) < model.points.len()));
                    for point in &model.points {
                        assert!(
                            point.at.iter().all(|v| v.abs() < 4.0),
                            "part {part}, choice {choice}"
                        );
                        let long: f32 = point.normal[..3]
                            .iter()
                            .map(|v| (f32::from(*v) / 32767.0).powi(2))
                            .sum();
                        assert!((long - 1.0).abs() < 0.01, "part {part}, choice {choice}: {long}");
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "prints how large and how slow a character is"]
    fn cost() {
        for large in [true, false] {
            let start = std::time::Instant::now();
            let made: Vec<_> = (0..COUNTS[HAIR])
                .map(|hair| {
                    let mut look = START;
                    (look[HAIR], look[OUTFIT], look[HAT]) = (hair, hair % 20, hair % 25);
                    (look[CUT], look[SHOES]) = (hair % 6, hair % 10);
                    Model::new(&look, large)
                })
                .collect();
            let time = start.elapsed().as_secs_f64() * 1000.0 / made.len() as f64;
            let most = |size: fn(&Model) -> usize| made.iter().map(size).max().unwrap_or_default();
            let (points, corners) = (most(|m| m.points.len()), most(|m| m.triangles.len()));
            println!("large {large}: {time:.2} ms, {points} points, {} triangles", corners / 3);
        }
        let start = std::time::Instant::now();
        grain::pictures();
        println!("pictures: {:.1} ms", start.elapsed().as_secs_f64() * 1000.0);
    }

    /// What somebody chose before there were more choices is the same character now.
    #[test]
    fn an_older_look_stays_what_it_was() {
        let old: Vec<u8> = vec![
            7, 5, 1, 7, 11, 23, 15, 11, 6, 0, 2, 11, 7, 4, 1, 6, 7, 2, 5, 11, 7, 0, 6, 7, 7, 7, 7,
            7, 7, 11, 15,
        ];
        let look = sane(&old);
        assert_eq!(look[..old.len()], old[..]);
        assert_eq!(look[old.len()..], [0; 3], "with the shoes and trousers that everybody had");
    }

    /// Whoever sits or lies rests on the ground, and shows with all of the body in a small picture.
    #[test]
    fn every_pose_touches_the_ground_and_fits() {
        for (height, build) in [(0, 0), (3, 3), (6, 6)] {
            for face in 0..COUNTS[FACE] {
                let mut look = START;
                (look[HEIGHT], look[BUILD], look[FACE]) = (height, build, face);
                let frame = wear::Frame::new(&look);
                for (name, stance) in STANCES {
                    let ground = Ground::new(&frame, neck(&look), &stance, 0.0);
                    assert!(ground.head.1 > 0.98, "{name}: the head is above the ground");
                    for aspect in [0.6, 0.85, 1.8] {
                        let (high, middle) = whole(&look, &stance, aspect, false);
                        assert!(middle - high / 2.0 < 0.0, "{name}: its feet show");
                        let top = ground.head.1 + 1.0;
                        assert!(middle + high / 2.0 > top, "{name}: its head shows");
                        assert!(high * aspect / 2.0 > ground.wide.min(1.45), "{name} at {aspect}");
                    }
                    // Nothing jumps on the way there.
                    let mut last = RELAXED;
                    for step in 1..=40 {
                        let next = RELAXED.toward(&stance, step as f32 / 40.0);
                        let [a, b] = [last, next]
                            .map(|stance| Ground::new(&frame, neck(&look), &stance, 0.0).head);
                        assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.35, "{name} at {step}");
                        last = next;
                    }
                }
            }
        }
    }

    #[test]
    fn a_damaged_look_becomes_a_whole_one() {
        assert_eq!(sane(&[]), START);
        assert_eq!(sane(&[255; 40]), START);
        let mut odd = START.to_vec();
        odd[HAIR] = 7;
        odd[SKIN] = 99;
        // A character from before there were hats and other clothes.
        odd.truncate(OUTFIT);
        let look = sane(&odd);
        assert_eq!((look[OUTFIT], look[HAT]), (0, 0));
        assert_eq!((look[HAIR], look[SKIN]), (7, START[SKIN]));
    }
}

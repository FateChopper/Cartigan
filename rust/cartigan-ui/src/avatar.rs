//! The player's character: a big round head with a simple face on a small body, in the spirit of
//! the ones people made on the Wii. Every shape here is our own and is built from formulas, so any
//! mix of choices gives a whole character. The renderer keeps the meshes and only moves them.

pub(crate) mod builder;
pub mod grain;
mod parts;
mod wear;

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use grain::Kind;
use parts::{Dot, Sculpt};

use crate::geometry::{Mat4, Rect};
use crate::theme::Color;
use crate::tween::mix;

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
const HAIRS_COUNT: usize = 44;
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

// Meshes ------------------------------------------------------------------------------------------

/// The parts that move by themselves.
pub const BONES: usize = 22;
const BODY: usize = 0;
const HEAD: usize = 1;
const LIDS: usize = 2;
const ARMS: [usize; 2] = [3, 4];
const FORES: [usize; 2] = [5, 6];
const LEGS: usize = 7;
/// What looks around in the eyes.
const GAZE: usize = 8;
const FOREHEAD: usize = 9;
const MOUTHS: usize = 10;
/// An open smile and eyes that laugh. They have no size until they take the place of the others.
const SMILE: usize = 11;
const GLAD: usize = 12;
/// For a sculpted part that brings its own bones.
const ANY: usize = usize::MAX;
/// Hair that hangs free.
const TAIL: usize = 13;
const THIGHS: [usize; 2] = [14, 15];
const SHINS: [usize; 2] = [16, 17];
const FEET: [usize; 2] = [18, 19];
/// What lies over both legs, like a skirt.
const LAP: usize = 20;
/// Eyes that sleep. They take the place of the others, too.
const SHUT: usize = 21;
/// The bones as the sculpted parts number them.
const ORDER: [usize; 14] = [
    BODY, HEAD, ARMS[0], ARMS[1], FORES[0], FORES[1], THIGHS[0], THIGHS[1], SHINS[0], SHINS[1],
    FEET[0], FEET[1], TAIL, LAP,
];

/// A point of a mesh while it is made.
#[derive(Clone, Copy)]
struct Point {
    at: V3,
    normal: V3,
    color: V3,
    bone: usize,
    shine: f32,
    kind: Kind,
    /// Its place on the picture of its surface, across and along. For an eye it is the place in it,
    /// and for sculpted hair the way that the strands run there. Sculpted clothes have their place
    /// in space, with the arms down.
    grain: V3,
    /// How open it lies: less light gets to a fold.
    open: f32,
    /// Another bone, and how much it follows that one.
    other: (usize, f32),
    sculpted: bool,
    /// It throws no shadow.
    quiet: bool,
}

/// A point of a finished mesh, as small as the graphics chip takes it.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Corner {
    pub at: [f32; 3],
    pub grain: [f32; 3],
    /// From -1 to 1. The last one is how much it follows its second bone, from 0 to 1.
    pub normal: [i16; 4],
    /// The last one is how open it lies.
    pub color: [u8; 4],
    /// Bone, how much it shines, its [`Kind`] with [`SCULPTED`] and [`QUIET`], and its second bone.
    pub info: [u8; 4],
}

impl From<Point> for Corner {
    fn from(point: Point) -> Self {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let [x, y, z] = point.normal.map(|v| (v * f32::from(i16::MAX)).round() as i16);
        let [r, g, b] = point.color.map(byte);
        let more = |has: bool, flag: u8| if has { flag } else { 0 };
        let kind = point.kind as u8 + more(point.sculpted, SCULPTED) + more(point.quiet, QUIET);
        Self {
            at: point.at,
            grain: point.grain,
            normal: [x, y, z, (point.other.1 * f32::from(i16::MAX)).round() as i16],
            color: [r, g, b, byte(point.open)],
            info: [point.bone as u8, byte(point.shine), kind, point.other.0 as u8],
        }
    }
}

/// Added to the number of a material on a part that was sculpted.
pub const SCULPTED: u8 = 32;
/// Added on what throws no shadow, like a nose, whose shadow would be longer than itself.
pub const QUIET: u8 = 64;

/// A finished character, ready to be moved around.
#[derive(Debug)]
pub struct Model {
    pub points: Vec<Corner>,
    pub triangles: Vec<u32>,
    /// Where the head sits on the body, and the height of the eyes in the head.
    neck: f32,
    eyes: f32,
    mouth: f32,
    /// How much the face leans there, so that what closes stays on it.
    slopes: [f32; 2],
    brows: f32,
    frame: wear::Frame,
    tail: V3,
}

/// A character in a part of the screen.
#[derive(Debug, Clone)]
pub struct Figure {
    pub model: Arc<Model>,
    /// Where it shows, in pixels.
    pub area: Rect,
    pub bones: [Mat4; BONES],
    pub view: Mat4,
    /// How the lamp sees it, for the shadows.
    pub lamp: Mat4,
    /// In pixels, from the lower end of the area.
    pub fade: f32,
    /// Its space is cut to these corners, in pixels. Nothing is cut at 0.
    pub corner: f32,
    /// The part of the screen that it stays in.
    pub clip: Rect,
}

type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn unit([x, y, z]: V3) -> V3 {
    let long = (x * x + y * y + z * z).sqrt();
    if long < 1e-9 { [0.0, 0.0, 1.0] } else { [x / long, y / long, z / long] }
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What a piece is made of.
#[derive(Clone, Copy)]
struct Stuff {
    color: Color,
    bone: usize,
    shine: f32,
    kind: Kind,
}

#[derive(Default)]
struct Mesh {
    points: Vec<Point>,
    triangles: Vec<u32>,
}

impl Mesh {
    fn point(&mut self, at: V3, normal: V3, [u, v]: [f32; 2], stuff: Stuff) -> u32 {
        let [r, g, b, _] = stuff.color.0;
        let Stuff { bone, shine, kind, .. } = stuff;
        let (open, other) = (1.0, (bone, 0.0));
        let (color, grain, sculpted) = ([r, g, b], [u, v, 0.0], false);
        self.points.push(Point {
            at,
            normal,
            color,
            bone,
            shine,
            kind,
            grain,
            open,
            other,
            sculpted,
            quiet: false,
        });
        (self.points.len() - 1) as u32
    }

    /// Adds a sculpted part. `stuffs` are for its slots, and `put` says where a point of it goes,
    /// which way it looks there, and its place on the picture of its surface.
    fn put(&mut self, part: &Sculpt, stuffs: &[Stuff], put: impl Fn(&Dot) -> (V3, V3, V3)) {
        let start = self.points.len() as u32;
        for dot in &part.dots {
            let Some(stuff) = stuffs.get(dot.slot).or(stuffs.last()) else { return };
            let (at, normal, grain) = put(dot);
            let [r, g, b, _] = stuff.color.0;
            let [bone, second] = dot.bones.map(|bone| ORDER[bone.min(ORDER.len() - 1)]);
            // The own bone of a piece wins over the one that it was sculpted with.
            let own = stuff.bone != ANY;
            self.points.push(Point {
                at,
                normal: unit(normal),
                color: [r, g, b],
                bone: if own { stuff.bone } else { bone },
                shine: stuff.shine,
                kind: stuff.kind,
                grain,
                open: dot.open,
                other: if own { (stuff.bone, 0.0) } else { (second, dot.share) },
                sculpted: true,
                quiet: false,
            });
        }
        self.triangles.extend(part.triangles.iter().map(|t| t + start));
    }

    /// Changes the color of every point since `from`.
    fn paint(&mut self, from: usize, change: impl FnMut(&mut Point)) {
        self.points[from..].iter_mut().for_each(change);
    }

    /// A surface from a formula. `across` goes from 0 to 1 and meets itself again if it is `round`.
    fn sheet(
        &mut self,
        (columns, rows): (usize, usize),
        round: bool,
        stuff: Stuff,
        at: impl Fn(f32, f32) -> V3,
    ) {
        let start = self.points.len();
        let wide = columns + 1;
        for row in 0..=rows {
            for column in 0..wide {
                let place = at(column as f32 / columns as f32, row as f32 / rows as f32);
                self.point(place, [0.0; 3], [0.0; 2], stuff);
            }
        }
        let index = |column: usize, row: usize| start + row * wide + column;
        self.lay(start, (columns, rows), round, stuff.kind);
        for row in 0..rows {
            for column in 0..columns {
                let [a, b] = [index(column, row), index(column + 1, row)];
                let [c, d] = [index(column, row + 1), index(column + 1, row + 1)];
                for corners in [[a, b, c], [b, d, c]] {
                    let [p, q, r] = corners.map(|corner| self.points[corner].at);
                    let (u, v) = (sub(q, p), sub(r, p));
                    let normal = [
                        u[1] * v[2] - u[2] * v[1],
                        u[2] * v[0] - u[0] * v[2],
                        u[0] * v[1] - u[1] * v[0],
                    ];
                    for corner in corners {
                        for (sum, part) in self.points[corner].normal.iter_mut().zip(normal) {
                            *sum += part;
                        }
                        self.triangles.push(corner as u32);
                    }
                }
            }
        }
        if round {
            // Both ends of a row are the same place.
            for row in 0..=rows {
                let [first, last] = [index(0, row), index(columns, row)];
                let sum: V3 = std::array::from_fn(|i| {
                    self.points[first].normal[i] + self.points[last].normal[i]
                });
                (self.points[first].normal, self.points[last].normal) = (sum, sum);
            }
        }
        // The points at a pole share one place, so they share one normal too.
        for row in [0, rows] {
            let ring = start + row * wide..start + (row + 1) * wide;
            let first = self.points[start + row * wide].at;
            if self.points[ring.clone()]
                .iter()
                .all(|p| sub(p.at, first).iter().all(|d| d.abs() < 1e-5))
            {
                let sum = self.points[ring.clone()].iter().fold([0.0; 3], |sum: V3, p| {
                    [sum[0] + p.normal[0], sum[1] + p.normal[1], sum[2] + p.normal[2]]
                });
                self.points[ring].iter_mut().for_each(|p| p.normal = sum);
            }
        }
        // Whichever way the formula runs, normals point outward.
        let count = (self.points.len() - start) as f32;
        let middle: V3 = std::array::from_fn(|i| {
            self.points[start..].iter().map(|p| p.at[i]).sum::<f32>() / count
        });
        let out: f32 = self.points[start..]
            .iter()
            .map(|p| (0..3).map(|i| p.normal[i] * (p.at[i] - middle[i])).sum::<f32>())
            .sum();
        let way = if out < 0.0 { -1.0 } else { 1.0 };
        self.points[start..].iter_mut().for_each(|p| p.normal = unit(p.normal.map(|v| v * way)));
    }

    /// Lays the picture of a surface over a sheet, so that it is as large everywhere on average.
    fn lay(&mut self, start: usize, (columns, rows): (usize, usize), round: bool, kind: Kind) {
        let far = |a: usize, b: usize| {
            let [x, y, z] = sub(self.points[a].at, self.points[b].at);
            (x * x + y * y + z * z).sqrt()
        };
        let index = |column: usize, row: usize| start + row * (columns + 1) + column;
        let (across, along) = kind.tile();
        let around: f32 = (0..=rows)
            .flat_map(|row| (0..columns).map(move |column| (column, row)))
            .map(|(column, row)| far(index(column, row), index(column + 1, row)))
            .sum();
        let mut around = around / (rows + 1) as f32 / across;
        if round {
            // It has to meet itself.
            around = around.round().max(1.0);
        }
        let mut places = vec![0.0; rows + 1];
        for row in 0..rows {
            let step: f32 =
                (0..=columns).map(|column| far(index(column, row), index(column, row + 1))).sum();
            places[row + 1] = places[row] + step / (columns + 1) as f32 / along;
        }
        for (row, place) in places.into_iter().enumerate() {
            for column in 0..=columns {
                let across = around * column as f32 / columns as f32;
                self.points[index(column, row)].grain = [across, place, 0.0];
            }
        }
    }

    fn ball(&mut self, detail: usize, middle: V3, size: V3, stuff: Stuff) {
        self.sheet((2 * detail, detail), true, stuff, |u, v| {
            let ((su, cu), (sv, cv)) = ((u * TAU).sin_cos(), (v * PI).sin_cos());
            [middle[0] + size[0] * su * sv, middle[1] + size[1] * cv, middle[2] + size[2] * cu * sv]
        });
    }

    /// A round tube along a line that gets thinner or thicker. Its ends are balls.
    fn limb(&mut self, detail: usize, from: V3, to: V3, (thick, thin): (f32, f32), stuff: Stuff) {
        let along = unit(sub(to, from));
        let side = unit([along[1], -along[0], 0.0]);
        let front = [
            side[1] * along[2] - side[2] * along[1],
            side[2] * along[0] - side[0] * along[2],
            side[0] * along[1] - side[1] * along[0],
        ];
        let rows = if detail > 9 { 20 } else { 10 };
        self.sheet((2 * detail, rows), true, stuff, |u, v| {
            let (sin, cos) = (u * TAU).sin_cos();
            // Round caps take the first and the last part.
            let (share, ahead, radius) = if v < 0.3 {
                let (s, c) = (v / 0.3 * PI / 2.0).sin_cos();
                (0.0, -c * thick, s * thick)
            } else if v > 0.7 {
                let (s, c) = ((1.0 - v) / 0.3 * PI / 2.0).sin_cos();
                (1.0, c * thin, s * thin)
            } else {
                let t = (v - 0.3) / 0.4;
                (t, 0.0, mix(thick, thin, t))
            };
            std::array::from_fn(|i| {
                mix(from[i], to[i], share)
                    + along[i] * ahead
                    + (side[i] * cos + front[i] * sin) * radius
            })
        });
    }
}

// The head ----------------------------------------------------------------------------------------

/// The shape of a head. Its middle is 0, its top 1 and its chin -1, before `high`.
#[derive(Clone, Copy)]
struct Skull {
    wide: f32,
    high: f32,
    /// Width at the chin compared to the cheeks.
    jaw: f32,
    /// How square the lower half is. 2 is round.
    square: f32,
    /// How far the cheeks stand out.
    cheeks: f32,
}

const SKULLS: [Skull; 12] = [
    Skull { wide: 0.99, high: 1.03, jaw: 0.93, square: 2.25, cheeks: 0.02 },
    Skull { wide: 0.93, high: 1.08, jaw: 0.84, square: 2.15, cheeks: 0.0 },
    Skull { wide: 0.98, high: 1.05, jaw: 0.66, square: 2.15, cheeks: 0.01 },
    Skull { wide: 0.97, high: 1.02, jaw: 1.0, square: 3.0, cheeks: 0.0 },
    Skull { wide: 1.07, high: 0.97, jaw: 1.0, square: 2.5, cheeks: 0.05 },
    Skull { wide: 0.88, high: 1.14, jaw: 0.92, square: 2.5, cheeks: 0.0 },
    Skull { wide: 1.01, high: 1.04, jaw: 0.52, square: 2.05, cheeks: 0.0 },
    Skull { wide: 0.95, high: 1.05, jaw: 1.1, square: 2.8, cheeks: 0.05 },
    Skull { wide: 1.03, high: 1.0, jaw: 0.98, square: 2.05, cheeks: 0.0 },
    Skull { wide: 0.96, high: 1.03, jaw: 0.8, square: 2.0, cheeks: 0.10 },
    Skull { wide: 1.05, high: 1.02, jaw: 1.02, square: 3.6, cheeks: 0.0 },
    Skull { wide: 0.90, high: 1.09, jaw: 0.62, square: 2.35, cheeks: 0.03 },
];
const DEEP: f32 = 0.96;

impl Skull {
    /// Half the width of the head and half its depth at a height from -1 to 1.
    fn ring(&self, y: f32) -> (f32, f32) {
        let power = if y < 0.0 { self.square } else { 2.1 };
        let round = (1.0 - y.abs().min(1.0).powf(power)).max(0.0).powf(1.0 / power);
        let low = smooth(0.05, 1.0, -y);
        let cheeks = self.cheeks * (-((y + 0.42) / 0.28).powi(2)).exp();
        let wide = self.wide * mix(1.0, self.jaw, low) + cheeks;
        (round * wide, round * DEEP * mix(1.0, mix(1.0, self.jaw, 0.35), low))
    }

    /// The surface in a direction: around from the nose, and down from the top.
    fn at(&self, around: f32, down: f32) -> V3 {
        let y = down.cos();
        // Even steps in the angle keep the chin smooth.
        let (wide, deep) = self.ring(y);
        let (sin, cos) = around.sin_cos();
        [sin * wide, y * self.high, cos * deep]
    }

    /// The front of the head at a place in the face.
    fn front(&self, x: f32, y: f32) -> f32 {
        let (wide, deep) = self.ring((y / self.high).clamp(-0.995, 0.995));
        let side = (x / wide.max(0.05)).clamp(-0.985, 0.985);
        deep * (1.0 - side * side).sqrt()
    }

    /// Where something on a plain round head lies on this one, and which way it looks there.
    fn fit(&self, [x, y, z]: V3, [nx, ny, nz]: V3) -> (V3, V3) {
        let height = y.clamp(-0.7, 0.92);
        let (wide, deep) = self.ring(height);
        let plain = (1.0 - height * height).sqrt();
        let (wide, deep) = (wide / plain, deep / (0.96 * plain));
        let up = self.high;
        ([x * wide, y * up, z * deep], unit([nx / wide, ny / up, nz / deep]))
    }

    fn normal(&self, x: f32, y: f32) -> V3 {
        let step = 0.02;
        let slope = |dx: f32, dy: f32| {
            (self.front(x + dx, y + dy) - self.front(x - dx, y - dy)) / (2.0 * step)
        };
        unit([-slope(step, 0.0), -slope(0.0, step), 1.0])
    }
}

// The face ----------------------------------------------------------------------------------------

type P = (f32, f32);

/// Draws flat shapes onto the front of the head.
struct Pen<'a> {
    mesh: &'a mut Mesh,
    skull: Skull,
    bone: usize,
    /// Every shape lies a hair in front of the one before it.
    layer: f32,
    middle: P,
    size: f32,
    /// -1 mirrors it for the other side.
    side: f32,
    tilt: f32,
    detail: usize,
    kind: Kind,
}

const LAYER: f32 = 0.0045;

impl Pen<'_> {
    fn dot(&mut self, (x, y): P, grain: [f32; 2], color: Color, shine: f32) -> u32 {
        let (sin, cos) = self.tilt.sin_cos();
        let (x, y) = (x * cos - y * sin, x * sin + y * cos);
        let x = self.middle.0 + x * self.size * self.side;
        let y = self.middle.1 + y * self.size;
        let normal = self.skull.normal(x, y);
        let mut at = [x, y, self.skull.front(x, y)];
        (0..3).for_each(|i| at[i] += normal[i] * self.layer);
        let stuff = Stuff { color, bone: self.bone, shine, kind: self.kind };
        self.mesh.point(at, normal, grain, stuff)
    }

    fn next(&mut self) {
        self.layer += LAYER;
    }

    /// What follows belongs to a part that moves over the ones before it, so it needs some room.
    fn on(&mut self, bone: usize) {
        self.bone = bone;
        self.next();
    }

    fn oval(&mut self, (x, y): P, (rx, ry): P, color: Color, shine: f32) {
        let around = 2 * self.detail;
        let middle = self.dot((x, y), [0.0; 2], color, shine);
        for ring in 1..=2 {
            for step in 0..around {
                let (sin, cos) = (step as f32 / around as f32 * TAU).sin_cos();
                let share = ring as f32 / 2.0;
                let place = (x + rx * cos * share, y + ry * sin * share);
                self.dot(place, [cos * share, sin * share], color, shine);
            }
        }
        let count = around as u32;
        for step in 0..count {
            let (a, b) = (middle + 1 + step, middle + 1 + (step + 1) % count);
            self.mesh.triangles.extend([middle, a, b, a, a + count, b, b, a + count, b + count]);
        }
        self.next();
    }

    /// An oval that is a part of an eye.
    fn part(&mut self, kind: Kind, middle: P, size: P, color: Color) {
        self.kind = kind;
        self.oval(middle, size, color, 0.4);
        self.kind = Kind::Paint;
    }

    /// The area between two bends that share their ends.
    fn lens(&mut self, from: P, upper: P, to: P, lower: P, color: Color) {
        let columns = 2 * self.detail as u32;
        let rows = 4u32;
        let start = self.mesh.points.len() as u32;
        for column in 0..=columns {
            let t = column as f32 / columns as f32;
            let (a, b) = (bend(from, upper, to, t), bend(from, lower, to, t));
            for row in 0..=rows {
                let s = row as f32 / rows as f32;
                let place = (mix(a.0, b.0, s), mix(a.1, b.1, s));
                self.dot(place, [2.0 * t - 1.0, 1.0 - 2.0 * s], color, 0.0);
            }
        }
        for column in 0..columns {
            for row in 0..rows {
                let a = start + column * (rows + 1) + row;
                let b = a + rows + 1;
                self.mesh.triangles.extend([a, b, a + 1, b, b + 1, a + 1]);
            }
        }
        self.next();
    }

    /// A line with round ends. It can get thinner toward its end.
    fn line(&mut self, from: P, over: P, to: P, (thick, thin): P, color: Color) {
        let steps = 2 * self.detail as u32;
        let caps = 5u32;
        let rows = steps + 2 * caps;
        let start = self.mesh.points.len() as u32;
        for row in 0..=rows {
            // Rows before and after the line itself round off its ends.
            let along = (row as f32 - caps as f32) / steps as f32;
            let t = along.clamp(0.0, 1.0);
            let at = bend(from, over, to, t);
            let (before, after) = (
                bend(from, over, to, (t - 0.02).max(0.0)),
                bend(from, over, to, (t + 0.02).min(1.0)),
            );
            let (dx, dy) = (after.0 - before.0, after.1 - before.1);
            let long = (dx * dx + dy * dy).sqrt().max(1e-6);
            let (dx, dy) = (dx / long, dy / long);
            let half = mix(thick, thin, t) / 2.0;
            let (ahead, half) = if (1..rows).contains(&row) || half > 0.0 {
                let beyond = if row < caps {
                    (caps - row) as f32 / caps as f32
                } else if row > steps + caps {
                    (row - steps - caps) as f32 / caps as f32
                } else {
                    0.0
                };
                let (sin, cos) = (beyond * PI / 2.0).sin_cos();
                (if row < caps { -sin * half } else { sin * half }, cos * half)
            } else {
                (0.0, half)
            };
            for side in [-1.0, 0.0, 1.0] {
                let place =
                    (at.0 + dx * ahead - dy * half * side, at.1 + dy * ahead + dx * half * side);
                // Hair of a brow follows the line.
                let grain = [side * half * 0.6, t * 0.4];
                self.dot(place, grain, color, 0.0);
            }
        }
        for row in 0..rows {
            for side in 0..2 {
                let a = start + row * 3 + side;
                self.mesh.triangles.extend([a, a + 1, a + 3, a + 1, a + 4, a + 3]);
            }
        }
        self.next();
    }
}

/// A point on a bend from one end over a point to the other end.
fn bend(from: P, over: P, to: P, t: f32) -> P {
    let mix =
        |a: f32, b: f32, c: f32| (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * b + t * t * c;
    (mix(from.0, over.0, to.0), mix(from.1, over.1, to.1))
}

const INK: Color = Color::hex(0x231c22);
const LIGHT: Color = Color::hex(0xffffff);

/// One eye. Its outer side is on the right.
fn eye(pen: &mut Pen, design: u8, iris: Color, skin: Color) {
    let shine =
        |pen: &mut Pen, x: f32, y: f32, r: f32| pen.part(Kind::Spark, (x, y), (r, r), LIGHT);
    match design {
        0 => {
            pen.on(GAZE);
            pen.part(Kind::Pupil, (0.0, 0.0), (0.42, 0.66), INK);
            shine(pen, -0.1, 0.24, 0.13);
        }
        1 => {
            pen.on(GAZE);
            pen.part(Kind::Pupil, (0.0, 0.0), (0.46, 0.94), INK);
            pen.part(Kind::Iris, (0.0, -0.28), (0.33, 0.52), iris);
            shine(pen, -0.12, 0.42, 0.17);
        }
        2 | 7 => {
            pen.part(Kind::White, (0.0, 0.0), (0.86, 1.0), LIGHT);
            pen.on(GAZE);
            pen.part(Kind::Iris, (-0.05, -0.04), (0.56, 0.74), iris);
            pen.part(Kind::Pupil, (-0.05, -0.04), (0.3, 0.42), INK);
            shine(pen, -0.22, 0.3, 0.17);
            pen.on(LIDS);
            pen.line((-0.92, 0.35), (0.0, 1.62), (0.95, 0.35), (0.2, 0.26), INK);
            if design == 7 {
                for (x, y, dx, dy) in
                    [(0.9, 0.42, 0.38, 0.26), (0.62, 0.82, 0.32, 0.36), (0.24, 1.0, 0.16, 0.38)]
                {
                    let end = (x + dx, y + dy);
                    pen.line(
                        (x, y),
                        ((x + end.0) / 2.0 + 0.04, (y + end.1) / 2.0 - 0.05),
                        end,
                        (0.17, 0.08),
                        INK,
                    );
                }
            }
        }
        3 => {
            pen.kind = Kind::White;
            pen.lens((-1.0, -0.12), (-0.1, 1.15), (1.05, 0.22), (0.1, -1.1), LIGHT);
            pen.kind = Kind::Paint;
            pen.on(GAZE);
            pen.part(Kind::Iris, (0.02, 0.03), (0.42, 0.48), iris);
            pen.part(Kind::Pupil, (0.02, 0.03), (0.22, 0.27), INK);
            shine(pen, -0.12, 0.18, 0.12);
            pen.on(LIDS);
            pen.line((-1.0, -0.12), (-0.1, 1.15), (1.1, 0.24), (0.14, 0.24), INK);
        }
        4 => pen.line((-0.8, -0.3), (0.0, 1.15), (0.8, -0.3), (0.26, 0.26), INK),
        5 => {
            pen.part(Kind::White, (0.0, -0.08), (0.84, 0.72), LIGHT);
            pen.on(GAZE);
            pen.part(Kind::Iris, (0.0, -0.14), (0.46, 0.6), iris);
            pen.part(Kind::Pupil, (0.0, -0.16), (0.24, 0.32), INK);
            pen.on(LIDS);
            // The lid is a piece of the face again.
            pen.kind = Kind::Skin;
            pen.lens((-1.0, 0.06), (0.0, 1.9), (1.0, 0.06), (0.0, 0.06), skin);
            pen.kind = Kind::Paint;
            pen.line((-0.94, 0.05), (0.0, 0.12), (0.98, 0.02), (0.22, 0.26), INK);
        }
        6 => pen.line((-0.72, 0.0), (0.0, 0.05), (0.72, 0.0), (0.26, 0.26), INK),
        8 => {
            pen.part(Kind::White, (0.0, -0.05), (0.86, 0.82), LIGHT);
            pen.on(GAZE);
            pen.part(Kind::Iris, (-0.08, -0.12), (0.44, 0.54), iris);
            pen.part(Kind::Pupil, (-0.08, -0.12), (0.23, 0.3), INK);
            pen.on(LIDS);
            pen.kind = Kind::Skin;
            pen.lens((-1.1, 0.04), (-0.2, 1.7), (1.0, 0.72), (0.0, 0.36), skin);
            pen.kind = Kind::Paint;
            pen.line((-1.0, 0.02), (0.0, 0.34), (0.98, 0.68), (0.28, 0.2), INK);
        }
        9 => {
            pen.part(Kind::White, (0.0, -0.04), (0.8, 0.84), LIGHT);
            pen.on(GAZE);
            pen.part(Kind::Iris, (0.0, 0.0), (0.46, 0.6), iris);
            pen.part(Kind::Pupil, (0.0, 0.0), (0.25, 0.34), INK);
            shine(pen, -0.14, 0.2, 0.15);
            pen.on(LIDS);
            pen.kind = Kind::Skin;
            pen.lens((-0.95, 0.72), (0.2, 1.7), (1.1, 0.0), (0.0, 0.42), skin);
            pen.kind = Kind::Paint;
            pen.line((-0.9, 0.7), (0.0, 0.42), (1.0, 0.02), (0.18, 0.26), INK);
        }
        10 => {
            pen.part(Kind::Pupil, (0.0, 0.0), (0.94, 0.94), INK);
            pen.part(Kind::White, (0.0, 0.0), (0.78, 0.78), LIGHT);
            pen.on(GAZE);
            pen.part(Kind::Pupil, (0.0, 0.0), (0.27, 0.27), INK);
        }
        12 => {
            // A round one with a bright ring.
            pen.part(Kind::White, (0.0, 0.0), (0.92, 0.96), LIGHT);
            pen.on(GAZE);
            pen.part(Kind::Iris, (0.0, 0.0), (0.66, 0.7), iris);
            pen.part(Kind::Pupil, (0.0, 0.0), (0.34, 0.38), INK);
            shine(pen, -0.2, 0.26, 0.19);
            pen.on(LIDS);
            pen.line((-0.86, 0.42), (0.0, 1.5), (0.88, 0.42), (0.14, 0.18), INK);
        }
        13 => {
            // Far up at its outer end, like a cat's.
            pen.kind = Kind::White;
            pen.lens((-0.95, -0.3), (-0.2, 1.0), (1.1, 0.62), (0.45, -0.85), LIGHT);
            pen.kind = Kind::Paint;
            pen.on(GAZE);
            pen.part(Kind::Iris, (0.04, 0.06), (0.4, 0.46), iris);
            pen.part(Kind::Pupil, (0.04, 0.06), (0.16, 0.38), INK);
            shine(pen, -0.08, 0.22, 0.11);
            pen.on(LIDS);
            pen.line((-1.0, -0.32), (-0.2, 1.0), (1.32, 0.78), (0.14, 0.24), INK);
        }
        14 => {
            // Small and calm, with a fold above it.
            pen.on(GAZE);
            pen.part(Kind::Pupil, (0.0, -0.1), (0.34, 0.44), INK);
            shine(pen, -0.08, 0.06, 0.1);
            pen.on(LIDS);
            pen.line((-0.72, 0.34), (0.0, 0.86), (0.76, 0.3), (0.1, 0.14), INK);
        }
        15 => {
            // Down at its outer end.
            pen.part(Kind::White, (0.0, 0.0), (0.84, 0.86), LIGHT);
            pen.on(GAZE);
            pen.part(Kind::Iris, (-0.04, -0.06), (0.52, 0.62), iris);
            pen.part(Kind::Pupil, (-0.04, -0.06), (0.28, 0.36), INK);
            shine(pen, -0.2, 0.2, 0.16);
            pen.on(LIDS);
            pen.line((-0.8, 0.56), (0.2, 1.36), (1.06, -0.06), (0.16, 0.24), INK);
        }
        16 => {
            // Shut and content.
            pen.line((-0.8, 0.28), (0.0, -0.98), (0.8, 0.28), (0.24, 0.24), INK);
        }
        17 => {
            pen.line((-0.8, 0.28), (0.0, -0.98), (0.8, 0.28), (0.22, 0.22), INK);
            for (x, y, dx, dy) in
                [(0.74, 0.12, 0.34, -0.12), (0.46, -0.18, 0.26, -0.28), (0.1, -0.33, 0.08, -0.34)]
            {
                let (end, over) = ((x + dx, y + dy), (x + 0.5 * dx, y + 0.56 * dy));
                pen.line((x, y), over, end, (0.16, 0.08), INK);
            }
        }
        18 => {
            // Two lines that meet, as in a hearty laugh.
            pen.line((-0.7, 0.55), (0.0, 0.3), (0.6, 0.02), (0.24, 0.24), INK);
            pen.line((0.6, 0.02), (0.0, -0.26), (-0.7, -0.5), (0.24, 0.24), INK);
        }
        19 => {
            // Tall, with a lash at each end.
            pen.on(GAZE);
            pen.part(Kind::Pupil, (0.0, -0.04), (0.5, 0.86), INK);
            pen.part(Kind::Iris, (0.0, -0.34), (0.36, 0.46), iris);
            shine(pen, -0.13, 0.32, 0.18);
            shine(pen, 0.16, -0.42, 0.08);
            pen.on(LIDS);
            pen.line((-0.62, 0.52), (0.0, 1.42), (0.96, 0.62), (0.12, 0.2), INK);
            pen.line((0.6, 0.72), (0.84, 0.86), (1.08, 1.02), (0.13, 0.06), INK);
        }
        20 => {
            // Wide open, with a small iris.
            pen.part(Kind::Pupil, (0.0, 0.0), (0.9, 1.12), INK);
            pen.part(Kind::White, (0.0, 0.0), (0.76, 0.98), LIGHT);
            pen.on(GAZE);
            pen.part(Kind::Iris, (0.0, 0.0), (0.36, 0.42), iris);
            pen.part(Kind::Pupil, (0.0, 0.0), (0.2, 0.24), INK);
            shine(pen, -0.1, 0.14, 0.1);
        }
        21 => {
            // Heavy lids and long lashes.
            pen.part(Kind::White, (0.0, -0.06), (0.88, 0.78), LIGHT);
            pen.on(GAZE);
            pen.part(Kind::Iris, (0.0, -0.1), (0.5, 0.6), iris);
            pen.part(Kind::Pupil, (0.0, -0.1), (0.26, 0.34), INK);
            shine(pen, -0.16, 0.04, 0.13);
            pen.on(LIDS);
            pen.kind = Kind::Skin;
            let shadow = skin.mix(iris, 0.32).mix(INK, 0.1);
            pen.lens((-1.02, 0.08), (0.0, 1.9), (1.04, 0.16), (0.1, 0.44), shadow);
            pen.kind = Kind::Paint;
            pen.line((-1.0, 0.08), (0.1, 0.48), (1.24, 0.3), (0.16, 0.26), INK);
            pen.line((0.98, 0.26), (1.16, 0.44), (1.3, 0.66), (0.14, 0.06), INK);
        }
        22 => {
            // A sparkle in place of a pupil.
            pen.part(Kind::Pupil, (0.0, 0.0), (0.78, 0.98), INK);
            pen.part(Kind::Iris, (0.0, -0.08), (0.64, 0.8), iris);
            pen.on(GAZE);
            pen.lens((-0.46, 0.04), (0.0, 0.14), (0.46, 0.04), (0.0, -0.06), LIGHT);
            pen.lens((-0.09, 0.04), (0.0, 1.18), (0.09, 0.04), (0.0, -1.1), LIGHT);
            shine(pen, 0.3, -0.44, 0.1);
            pen.on(LIDS);
            pen.line((-0.8, 0.46), (0.0, 1.6), (0.9, 0.42), (0.14, 0.24), INK);
        }
        23 => {
            // Sharp: a straight lid over half of it.
            pen.kind = Kind::White;
            pen.lens((-0.96, 0.24), (0.0, 0.3), (1.04, 0.44), (0.2, -1.32), LIGHT);
            pen.kind = Kind::Paint;
            pen.on(GAZE);
            pen.part(Kind::Iris, (0.02, -0.02), (0.36, 0.34), iris);
            pen.part(Kind::Pupil, (0.02, -0.02), (0.18, 0.19), INK);
            pen.on(LIDS);
            pen.line((-1.02, 0.22), (0.0, 0.34), (1.12, 0.52), (0.3, 0.2), INK);
        }
        _ => {
            pen.part(Kind::Pupil, (0.0, 0.0), (0.8, 1.1), INK);
            pen.part(Kind::Iris, (0.0, -0.2), (0.66, 0.82), iris);
            pen.on(GAZE);
            pen.part(Kind::Pupil, (0.0, -0.02), (0.32, 0.46), INK);
            shine(pen, -0.26, 0.48, 0.27);
            shine(pen, 0.26, -0.44, 0.15);
            pen.on(LIDS);
            pen.line((-0.86, 0.5), (0.0, 1.8), (1.02, 0.46), (0.16, 0.3), INK);
        }
    }
}

/// One eyebrow. Its outer end is on the right.
fn brow(pen: &mut Pen, design: u8, color: Color) {
    let mut line = |from, over, to, wide| pen.line(from, over, to, wide, color);
    match design {
        0 => line((-0.75, -0.05), (0.0, 0.5), (0.8, -0.1), (0.3, 0.2)),
        1 => line((-0.75, 0.0), (0.0, 0.04), (0.75, 0.0), (0.28, 0.24)),
        2 => line((-0.8, -0.05), (0.0, 0.55), (0.85, -0.15), (0.56, 0.36)),
        3 => line((-0.8, -0.32), (0.0, 0.02), (0.8, 0.34), (0.34, 0.24)),
        4 => line((-0.75, 0.34), (0.0, 0.24), (0.8, -0.28), (0.3, 0.22)),
        5 => line((-0.8, -0.12), (0.05, 0.95), (0.85, -0.2), (0.14, 0.1)),
        6 => line((-0.32, 0.0), (0.0, 0.14), (0.32, 0.0), (0.36, 0.36)),
        7 => line((-0.95, 0.0), (0.0, 0.12), (0.95, -0.06), (0.62, 0.54)),
        8 => {
            line((-0.8, -0.2), (-0.1, 0.1), (0.3, 0.36), (0.32, 0.28));
            line((0.3, 0.36), (0.6, 0.3), (0.86, -0.05), (0.28, 0.14));
        }
        9 => {
            line((-0.8, 0.0), (-0.5, 0.2), (-0.05, 0.18), (0.32, 0.28));
            line((0.3, 0.14), (0.6, 0.06), (0.85, -0.16), (0.27, 0.18));
        }
        10 => line((-0.7, 0.18), (0.0, -0.28), (0.8, 0.16), (0.26, 0.2)),
        12 => line((-0.85, -0.1), (-0.1, 0.62), (0.95, 0.06), (0.16, 0.3)),
        13 => line((-0.9, 0.06), (0.1, 0.36), (0.95, -0.3), (0.5, 0.1)),
        14 => {
            line((-0.85, -0.14), (-0.2, 0.12), (0.12, 0.42), (0.42, 0.34));
            line((0.12, 0.42), (0.5, 0.3), (0.95, -0.12), (0.34, 0.08));
        }
        15 => line((-0.6, 0.0), (0.0, 0.7), (0.6, 0.0), (0.2, 0.2)),
        16 => {
            for (x, y) in [(-0.62, -0.04), (-0.2, 0.14), (0.24, 0.14), (0.66, -0.06)] {
                line((x - 0.1, y - 0.14), (x, y), (x + 0.16, y + 0.16), (0.3, 0.16));
            }
        }
        17 => line((-1.0, -0.42), (0.1, 0.1), (1.0, 0.5), (0.56, 0.2)),
        _ => {}
    }
}

fn mouth(pen: &mut Pen, design: u8, lips: Color) {
    let line = Color::hex(0x5a2a26).mix(lips, 0.35);
    let dark = Color::hex(0x5b1d22);
    let tongue = Color::hex(0xe9707a);
    match design {
        0 => pen.line((-0.85, 0.12), (0.0, -0.62), (0.85, 0.12), (0.17, 0.17), line),
        1 => {
            pen.lens((-0.95, 0.26), (0.0, 0.12), (0.95, 0.26), (0.0, -1.5), dark);
            pen.lens((-0.86, 0.2), (0.0, 0.08), (0.86, 0.2), (0.0, -0.32), LIGHT);
            pen.oval((0.0, -0.42), (0.36, 0.15), tongue, 0.0);
        }
        2 => pen.line((-0.65, 0.0), (0.0, 0.0), (0.65, 0.0), (0.17, 0.17), line),
        3 => pen.line((-0.7, -0.08), (0.15, -0.3), (0.8, 0.26), (0.15, 0.2), line),
        4 => {
            pen.oval((0.0, 0.0), (0.3, 0.38), dark, 0.0);
            pen.oval((0.0, -0.18), (0.18, 0.13), tongue, 0.0);
        }
        5 => {
            pen.lens((-1.0, 0.24), (0.0, 0.0), (1.0, 0.24), (0.0, -1.05), line);
            pen.lens((-0.86, 0.17), (0.0, -0.02), (0.86, 0.17), (0.0, -0.84), LIGHT);
            pen.line(
                (-0.62, -0.14),
                (0.0, -0.28),
                (0.62, -0.14),
                (0.05, 0.05),
                Color::hex(0xb9c2c9),
            );
        }
        6 => pen.line((-0.72, -0.2), (0.0, 0.42), (0.72, -0.2), (0.17, 0.17), line),
        7 => {
            pen.line((-0.7, 0.12), (-0.42, -0.42), (0.0, 0.08), (0.15, 0.15), line);
            pen.line((0.0, 0.08), (0.42, -0.42), (0.7, 0.12), (0.15, 0.15), line);
        }
        8 => {
            pen.lens((-0.72, 0.02), (-0.26, 0.56), (0.0, 0.17), (-0.3, -0.02), lips);
            pen.lens((0.0, 0.17), (0.26, 0.56), (0.72, 0.02), (0.3, -0.02), lips);
            pen.lens((-0.72, 0.02), (0.0, 0.1), (0.72, 0.02), (0.0, -0.78), lips);
            pen.line((-0.66, 0.02), (0.0, -0.08), (0.66, 0.02), (0.06, 0.06), line);
        }
        9 => {
            pen.lens((0.02, -0.1), (0.3, 0.0), (0.6, -0.02), (0.36, -1.15), tongue);
            pen.line((-0.85, 0.12), (0.0, -0.5), (0.85, 0.12), (0.17, 0.17), line);
        }
        10 => pen.line((-0.3, 0.04), (0.0, -0.18), (0.3, 0.04), (0.17, 0.17), line),
        12 => {
            // A smile with dimples.
            pen.line((-0.72, 0.1), (0.0, -0.46), (0.72, 0.1), (0.16, 0.16), line);
            for side in [-1.0, 1.0] {
                let ends = ((side * 0.8, 0.26), (side * 0.9, 0.1), (side * 0.8, -0.06));
                pen.line(ends.0, ends.1, ends.2, (0.1, 0.1), line);
            }
        }
        13 => {
            // A small smile with two teeth.
            pen.lens((-0.24, -0.14), (0.0, -0.16), (0.24, -0.14), (0.0, -0.98), LIGHT);
            let gap = Color::hex(0xb9c2c9);
            pen.line((0.0, -0.2), (0.0, -0.34), (0.0, -0.46), (0.04, 0.04), gap);
            pen.line((-0.8, 0.1), (0.0, -0.44), (0.8, 0.1), (0.17, 0.17), line);
        }
        14 => {
            // Open on one side.
            pen.lens((-0.5, 0.0), (0.2, 0.06), (0.92, 0.34), (0.5, -1.08), dark);
            pen.lens((-0.36, -0.02), (0.2, 0.04), (0.84, 0.27), (0.42, -0.34), LIGHT);
        }
        15 => pen.line((-0.5, -0.02), (0.0, 0.34), (0.5, -0.02), (0.17, 0.17), line),
        16 => {
            // Lips that whistle or kiss.
            pen.oval((0.0, 0.1), (0.24, 0.17), lips, 0.2);
            pen.oval((0.0, -0.14), (0.2, 0.15), lips, 0.2);
            pen.line((-0.14, -0.01), (0.0, -0.05), (0.14, -0.01), (0.05, 0.05), line);
        }
        17 => {
            // A wave.
            pen.line((-0.86, -0.06), (-0.66, 0.24), (-0.43, 0.0), (0.15, 0.15), line);
            pen.line((-0.43, 0.0), (-0.2, -0.24), (0.0, 0.0), (0.15, 0.15), line);
            pen.line((0.0, 0.0), (0.22, 0.24), (0.43, 0.0), (0.15, 0.15), line);
            pen.line((0.43, 0.0), (0.64, -0.24), (0.86, 0.06), (0.15, 0.15), line);
        }
        18 => {
            // Fangs at the ends of a smile.
            for side in [-1.0, 1.0] {
                let (from, to) = ((side * 0.6, -0.04), (side * 0.36, -0.14));
                pen.lens(from, (side * 0.5, 0.0), to, (side * 0.52, -0.84), LIGHT);
            }
            pen.line((-0.9, 0.18), (0.0, -0.48), (0.9, 0.18), (0.16, 0.16), line);
        }
        19 => {
            // A wide open D.
            pen.lens((-1.02, 0.36), (0.0, 0.3), (1.02, 0.36), (0.0, -2.3), dark);
            pen.lens((-0.94, 0.3), (0.0, 0.26), (0.94, 0.3), (0.0, -0.4), LIGHT);
            pen.oval((0.0, -0.6), (0.46, 0.22), tongue, 0.0);
        }
        20 => {
            // Thin lips with a bit of color.
            pen.lens((-0.64, 0.04), (-0.2, 0.34), (0.0, 0.12), (-0.3, 0.0), lips);
            pen.lens((0.0, 0.12), (0.2, 0.34), (0.64, 0.04), (0.3, 0.0), lips);
            pen.lens((-0.64, 0.04), (0.0, -0.02), (0.64, 0.04), (0.0, -0.44), lips);
            pen.line((-0.74, 0.1), (0.0, -0.14), (0.74, 0.1), (0.055, 0.055), line);
        }
        21 => {
            // Teeth together.
            pen.lens((-0.8, 0.0), (0.0, 0.82), (0.8, 0.0), (0.0, -0.82), line);
            pen.lens((-0.68, 0.0), (0.0, 0.62), (0.68, 0.0), (0.0, -0.62), LIGHT);
            let gap = Color::hex(0xaeb8c0);
            pen.line((-0.62, 0.0), (0.0, 0.0), (0.62, 0.0), (0.05, 0.05), gap);
            for x in [-0.3, 0.0, 0.3] {
                pen.line((x, 0.2), (x, 0.0), (x, -0.2), (0.045, 0.045), gap);
            }
        }
        22 => {
            // The tongue out of an open smile.
            pen.lens((-0.8, 0.22), (0.0, 0.1), (0.8, 0.22), (0.0, -1.2), dark);
            pen.lens((-0.26, -0.24), (0.0, -0.12), (0.26, -0.24), (0.0, -1.9), tongue);
            pen.line((0.0, -0.4), (0.0, -0.6), (0.0, -0.78), (0.05, 0.05), tongue.mix(dark, 0.35));
        }
        23 => {
            // Sad enough to tremble.
            pen.lens((-0.7, -0.4), (0.0, 0.96), (0.7, -0.4), (0.0, -0.36), dark);
            pen.lens((-0.36, -0.36), (0.0, 0.1), (0.36, -0.36), (0.0, -0.4), tongue);
        }
        _ => {
            // An open laugh with the lips around it.
            pen.lens((-0.92, 0.36), (0.0, 0.62), (0.92, 0.36), (0.0, -1.7), lips);
            pen.lens((-0.76, 0.27), (0.0, 0.46), (0.76, 0.27), (0.0, -1.4), dark);
            pen.lens((-0.72, 0.27), (0.0, 0.46), (0.72, 0.27), (0.0, -0.06), LIGHT);
            pen.oval((0.0, -0.38), (0.32, 0.14), tongue, 0.0);
        }
    }
}

fn nose(mesh: &mut Mesh, skull: Skull, design: u8, size: f32, y: f32, skin: Color, detail: usize) {
    let shade = skin.mix(Color::hex(0x7a2c1c), 0.16);
    let mut lump = |x: f32, dy: f32, wide: f32, high: f32, deep: f32| {
        let (x, y) = (x * size, y + dy * size);
        let middle = [x, y, skull.front(x, y) + 0.2 * deep * size];
        let color = skin.mix(shade, 0.35);
        mesh.ball(
            detail,
            middle,
            [wide * size, high * size, deep * size],
            Stuff { color, bone: HEAD, shine: 0.25, kind: Kind::Skin },
        );
    };
    match design {
        0 => lump(0.0, 0.0, 0.1, 0.085, 0.11),
        1 => lump(0.0, 0.0, 0.16, 0.14, 0.18),
        2 => {
            lump(0.0, 0.1, 0.075, 0.2, 0.11);
            lump(0.0, -0.05, 0.11, 0.09, 0.15);
        }
        3 => {
            lump(0.0, 0.0, 0.12, 0.1, 0.13);
            lump(-0.12, -0.02, 0.07, 0.06, 0.07);
            lump(0.12, -0.02, 0.07, 0.06, 0.07);
        }
        6 => lump(0.0, 0.03, 0.07, 0.07, 0.26),
        8 => lump(0.0, 0.0, 0.2, 0.18, 0.24),
        9 => {
            lump(0.0, 0.16, 0.06, 0.2, 0.1);
            lump(0.0, 0.0, 0.075, 0.13, 0.17);
        }
        10 => lump(0.0, 0.0, 0.17, 0.075, 0.12),
        11 => {
            lump(0.0, 0.06, 0.07, 0.1, 0.12);
            lump(0.0, 0.0, 0.09, 0.07, 0.17);
            lump(-0.075, -0.03, 0.05, 0.045, 0.07);
            lump(0.075, -0.03, 0.05, 0.045, 0.07);
        }
        _ => {}
    }
    let mut pen = Pen {
        mesh,
        skull,
        bone: HEAD,
        layer: LAYER,
        middle: (0.0, y),
        size,
        side: 1.0,
        tilt: 0.0,
        detail,
        kind: Kind::Paint,
    };
    match design {
        4 => pen.line(
            (-0.03, 0.14),
            (0.14, -0.1),
            (-0.05, -0.08),
            (0.04, 0.04),
            shade.mix(INK, 0.35),
        ),
        5 => {
            pen.oval((-0.05, 0.0), (0.026, 0.02), shade.mix(INK, 0.5), 0.0);
            pen.oval((0.05, 0.0), (0.026, 0.02), shade.mix(INK, 0.5), 0.0);
        }
        12 => {
            // A cat's.
            let pink = Color::hex(0xe8808a);
            pen.lens((-0.1, 0.05), (0.0, 0.12), (0.1, 0.05), (0.0, -0.16), pink);
            let line = shade.mix(INK, 0.45);
            pen.line((0.0, -0.05), (0.0, -0.09), (0.0, -0.13), (0.028, 0.028), line);
        }
        13 => {
            let line = shade.mix(INK, 0.35);
            pen.line((-0.1, 0.0), (0.0, -0.13), (0.1, 0.0), (0.04, 0.04), line);
        }
        _ => {}
    }
}

// Beards and glasses ------------------------------------------------------------------------------

fn beard(
    mesh: &mut Mesh,
    skull: Skull,
    design: u8,
    mouth: f32,
    color: Color,
    skin: Color,
    detail: usize,
) {
    let shift = mouth + 0.51;
    let grown = parts::part(parts::BEARDS[usize::from(design)], detail > 8);
    let stuff = Stuff { color, bone: HEAD, shine: 0.3, kind: Kind::Hair };
    mesh.put(&grown, &[stuff], |dot| {
        // It follows the mouth, and less so further away from it.
        let [x, y, z] = dot.at;
        let near = smooth(0.75, 0.2, x.abs()) * smooth(-1.1, -0.7, y) * smooth(0.1, -0.2, y);
        let up = shift * near;
        let front = |y: f32| (1.0 - (y * y).min(0.9)).sqrt();
        let ([x, _, z], normal) = skull.fit([x, y, z * front(y + up) / front(y)], dot.normal);
        let high = skull.high;
        ([x, y * high + up, z], normal, dot.way)
    });
    if design != 7 {
        return;
    }
    // A shadow of a beard: no thicker than the skin.
    let stuff = Stuff { color: color.mix(skin, 0.6), bone: HEAD, shine: 0.1, kind: Kind::Hair };
    mesh.sheet((3 * detail, detail), false, stuff, |u, v| {
        let around = (2.0 * u - 1.0) * 1.36;
        let side = smooth(0.42, 1.25, around.abs());
        let top = mix(mouth - 0.2, 0.05, side).max(-0.93 * skull.high) / skull.high;
        let [x, y, z] = skull.at(around, mix(top.clamp(-1.0, 1.0).acos(), PI - 0.02, v));
        [x * 1.012, y * 1.012, z * 1.012]
    });
}

fn glasses(mesh: &mut Mesh, skull: Skull, design: u8, (gap, y): P, color: Color, detail: usize) {
    let stuff = Stuff { color, bone: HEAD, shine: 0.9, kind: Kind::Smooth };
    match design {
        0 => return,
        13 => return goggles(mesh, skull, y, stuff, detail),
        14 => return patch(mesh, skull, (gap, y), stuff, detail),
        _ => {}
    }
    let ahead = skull.front(gap * 0.6, y) + 0.09;
    // Half the size of a lens, how square it is, whether it is dark, and whether it has a frame below.
    let ((wide, high), square, dark, whole) = match design {
        1 => ((0.29, 0.29), 2.0, false, true),
        2 => ((0.3, 0.23), 5.0, false, true),
        3 => ((0.34, 0.25), 3.2, true, true),
        4 => ((0.23, 0.23), 2.0, true, true),
        5 => ((0.3, 0.2), 3.0, false, false),
        6 => ((0.36, 0.34), 2.6, false, true),
        8 => ((0.33, 0.31), 2.0, true, true),
        9 => ((0.32, 0.24), 2.4, false, true),
        10 => ((0.33, 0.31), 2.3, true, true),
        11 => ((0.32, 0.26), 4.0, false, true),
        12 => ((0.33, 0.17), 4.5, true, true),
        15 => ((0.34, 0.34), 2.0, true, true),
        _ => ((0.32, 0.27), 2.0, false, true),
    };
    let gap = gap.max(wide + 0.045);
    // The place on the edge of a lens. Its outer side is on the right.
    let edge = |angle: f32| {
        let (sin, cos) = angle.sin_cos();
        match design {
            7 => {
                // Six sides.
                let side = (angle / TAU * 6.0).rem_euclid(1.0) - 0.5;
                let reach = 0.866 / (side * TAU / 6.0).cos();
                return (cos * reach * wide, sin * reach * wide * 0.94);
            }
            8 => {
                // A heart.
                let (x, turn) = (cos.powi(3), PI / 2.0 - angle);
                let up = 13.0 * turn.cos() - 5.0 * (2.0 * turn).cos() - 2.0 * (3.0 * turn).cos();
                return (x * wide, (up - (4.0 * turn).cos()) / 16.0 * high + 0.03);
            }
            15 => {
                // A star with round points.
                let side = ((angle / TAU + 0.25) * 5.0).rem_euclid(1.0) - 0.5;
                let reach = 0.62 + 0.38 * (2.0 * side.abs()).powf(1.5);
                return (cos * reach * wide, sin * reach * high);
            }
            _ => {}
        }
        let reach = (cos.abs().powf(square) + sin.abs().powf(square)).powf(-1.0 / square);
        let (x, up) = (cos * reach * wide, sin * reach * high);
        match design {
            // Its upper outer corner is pulled out and up.
            9 => {
                let pull = smooth(0.1, 1.0, cos) * smooth(-0.2, 0.8, sin);
                (x + 0.09 * pull, up + 0.11 * pull)
            }
            // A drop that hangs a bit outward.
            10 => (x * (1.0 - 0.13 * smooth(0.0, -1.0, sin)) + 0.05 * smooth(0.0, -1.0, sin), up),
            _ => (x, up),
        }
    };
    let tube = match design {
        6 => 0.045,
        10 => 0.018,
        11 => 0.05,
        _ => 0.028,
    };
    // The lenses follow the face a little.
    let depth = |x: f32| ahead - 0.24 * x * x;
    let around = if matches!(design, 7 | 8 | 15) { 60 } else { 6 * detail };
    for side in [-1.0, 1.0] {
        let place = |angle: f32, reach: f32| {
            let (x, up) = edge(angle);
            let x = side * (gap + x * reach);
            [x, y + up * reach, depth(x)]
        };
        // One that is mirrored turns the other way, and still looks to the front.
        let turn = |u: f32| side * u * TAU;
        if dark {
            let tint = match design {
                8 | 15 => color.mix(Color::BLACK, 0.45),
                _ => Color::hex(0x20242c),
            };
            let lens = Stuff { color: tint, ..stuff };
            mesh.sheet((around, 3), true, lens, |u, v| place(turn(u), v));
        }
        let (from, span) = if whole { (0.0, TAU) } else { (-0.12, PI + 0.24) };
        mesh.sheet((around, 6), whole, stuff, |u, v| {
            let u = if side < 0.0 { 1.0 - u } else { u };
            let angle = from + u * span;
            let (sin, cos) = (v * TAU).sin_cos();
            let [x, up, z] = place(angle, 1.0 + cos * tube / wide);
            [x, up, z + sin * tube]
        });
        let hinge = side * (gap + wide);
        // The arms lie along the head to the ears.
        let from = [hinge, y + 0.05, depth(hinge)];
        let (temple, _) = skull.ring((y + 0.05) / skull.high);
        let ear = [side * (temple + 0.035), y + 0.07, 0.02];
        let bow = [side * (temple * 0.9 + 0.09), y + 0.06, 0.50];
        let thick = tube.min(0.045);
        mesh.limb(4, from, bow, (thick, thick), stuff);
        mesh.limb(4, bow, ear, (thick, thick), stuff);
    }
    let inner = gap - if design == 15 { 0.72 * wide } else { wide };
    let bridge = |up: f32, mesh: &mut Mesh| {
        let ends = [-inner, inner].map(|x| [x, y + up, depth(inner)]);
        mesh.limb(4, ends[0], ends[1], (tube, tube), stuff);
    };
    bridge(0.03, mesh);
    if design == 10 {
        bridge(0.13, mesh);
    }
}

/// A flat band around the head at a height that changes with the angle from the nose.
fn strap(mesh: &mut Mesh, skull: Skull, half: f32, stuff: Stuff, high: impl Fn(f32) -> f32) {
    mesh.sheet((40, 8), true, stuff, |u, v| {
        let around = u * TAU;
        let (sin, cos) = (v * TAU).sin_cos();
        let up = high(around) + cos * half;
        let (wide, deep) = skull.ring((up / skull.high).clamp(-0.98, 0.98));
        let out = 0.035 + 0.022 * sin;
        [around.sin() * (wide + out), up, around.cos() * (deep + out)]
    });
}

/// One wide lens with a soft frame, and a band around the head.
fn goggles(mesh: &mut Mesh, skull: Skull, y: f32, stuff: Stuff, detail: usize) {
    let shape = |angle: f32, reach: f32| {
        let (sin, cos) = angle.sin_cos();
        let long = (cos.abs().powf(3.0) + sin.abs().powf(3.0)).powf(-1.0 / 3.0) * reach;
        // There is room for the nose.
        let nose = 0.10 * (-(cos * long / 0.22).powi(2)).exp() * smooth(0.0, -0.9, sin);
        let (x, up) = (0.70 * cos * long, y + 0.02 + 0.30 * sin * long + nose * reach);
        [x, up, skull.front(0.94 * x, y) + 0.12]
    };
    let lens = Stuff { color: stuff.color.mix(Color::hex(0x1c2230), 0.62), shine: 1.0, ..stuff };
    mesh.sheet((6 * detail, 6), true, lens, |u, v| shape(u * TAU, v));
    let soft = Stuff { shine: 0.35, ..stuff };
    mesh.sheet((6 * detail, 8), true, soft, |u, v| {
        let (sin, cos) = (v * TAU).sin_cos();
        let [x, up, z] = shape(u * TAU, 1.0 + 0.09 * cos);
        [x, up, z - 0.03 + 0.07 * sin]
    });
    let band = Stuff { color: Color::hex(0x2c313c), shine: 0.1, kind: Kind::Jersey, ..stuff };
    strap(mesh, skull, 0.085, band, |around| y + 0.05 + 0.05 * (1.0 - around.cos()));
}

/// A patch over one eye, with its band across the forehead.
fn patch(mesh: &mut Mesh, skull: Skull, (gap, y): P, stuff: Stuff, detail: usize) {
    let stuff = Stuff { shine: 0.3, kind: Kind::Leather, ..stuff };
    mesh.sheet((3 * detail, 6), true, stuff, |u, v| {
        let (sin, cos) = (u * TAU).sin_cos();
        let low = 1.0 + 0.16 * smooth(0.2, -1.0, sin);
        let (x, up) = (gap + 0.25 * cos * v, y + 0.02 + 0.25 * sin * v * low);
        // It bulges a little, so that the eye has room below it.
        let out = 0.022 + 0.075 * (1.0 - v * v).max(0.0).sqrt();
        [x, up, skull.front(x, up) + out]
    });
    // Up over the other brow, and down behind the ear on this side.
    strap(mesh, skull, 0.028, stuff, |around| y + 0.20 - 0.30 * (around + 0.1).sin());
}

// Everything together -----------------------------------------------------------------------------

/// From -1 to 1.
fn step(look: &Look, part: usize) -> f32 {
    (f32::from(look[part]) - 3.0) / 3.0
}

impl Model {
    /// Builds a character. A small one in a list needs less `detail` than a large one.
    pub fn new(look: &Look, large: bool) -> Self {
        let look = &sane(look);
        let detail = if large { 22 } else { 8 };
        let color = |part: usize, colors: &[u32]| Color::hex(colors[usize::from(look[part])]);
        let (points, corners) = if large { (52_000, 290_000) } else { (13_000, 68_000) };
        let mut mesh =
            Mesh { points: Vec::with_capacity(points), triangles: Vec::with_capacity(corners) };
        let skull = SKULLS[usize::from(look[FACE])];
        let skin = color(SKIN, &SKINS);
        let hairy = color(HAIR_COLOR, &HAIRS);
        let head = Stuff { color: skin, bone: HEAD, shine: 0.22, kind: Kind::Skin };
        mesh.sheet((4 * detail, 3 * detail), true, head, |u, v| skull.at(u * TAU, v * PI));
        let (crop, tail) = parts::HAIR[usize::from(look[HAIR])];
        let crop = parts::part(crop, large);
        mesh.paint(0, |point| {
            let [x, y, z] = point.at;
            let down = (y / skull.high).clamp(-1.0, 1.0).acos();
            point.open = crop.shade.at(x.atan2(z), down);
            wear::complexion(point, skull);
        });
        let ear = parts::part(parts::EAR, large);
        // Long hair lies over the ears.
        let sides: &[f32] = if parts::OVER_EARS.contains(&look[HAIR]) { &[] } else { &[-1.0, 1.0] };
        for &side in sides {
            let (wide, _) = skull.ring(-0.06);
            mesh.put(&ear, &[head], |dot| {
                let ([x, y, z], [nx, ny, nz]) = (dot.at, dot.normal);
                let at = [side * (x + wide - 0.045), y - 0.07, z - 0.07];
                (at, [side * nx, ny, nz], at)
            });
        }

        let eyes = -0.03 + 0.14 * step(look, EYE_HEIGHT);
        let gap = 0.335 + 0.10 * step(look, EYE_GAP);
        let lips = -0.51 + 0.13 * step(look, MOUTH_HEIGHT);
        let mut pen = Pen {
            mesh: &mut mesh,
            skull,
            bone: HEAD,
            layer: LAYER,
            middle: (0.0, 0.0),
            size: 1.0,
            side: 1.0,
            tilt: 0.0,
            detail,
            kind: Kind::Paint,
        };
        marks(&mut pen, look[MARKS]);
        let size = 1.0 + 0.4 * step(look, MOUTH_SIZE);
        (pen.middle, pen.size) = ((0.0, lips), 0.25 * size);
        pen.bone = MOUTHS;
        mouth(&mut pen, look[MOUTH], color(MOUTH_COLOR, &LIPS));
        (pen.bone, pen.layer) = (SMILE, LAYER);
        mouth(&mut pen, 1, color(MOUTH_COLOR, &LIPS));
        for side in [-1.0, 1.0] {
            (pen.side, pen.layer, pen.bone) = (side, LAYER, LIDS);
            (pen.middle, pen.size) =
                ((side * gap, eyes), 0.188 * (1.0 + 0.42 * step(look, EYE_SIZE)));
            eye(&mut pen, look[EYES], color(EYE_COLOR, &IRISES), skin);
            (pen.bone, pen.layer) = (GLAD, LAYER);
            eye(&mut pen, 4, INK, skin);
            (pen.bone, pen.layer) = (SHUT, LAYER);
            eye(&mut pen, 16, INK, skin);
            pen.bone = FOREHEAD;
            pen.layer = 6.0 * LAYER;
            let place = 0.32 + 0.13 * step(look, BROW_HEIGHT);
            pen.middle = (side * (0.345 + 0.11 * step(look, BROW_GAP)), place);
            pen.size = 0.21 * (1.0 + 0.4 * step(look, BROW_SIZE));
            pen.kind = Kind::Hair;
            brow(&mut pen, look[BROWS], hairy.mix(Color::hex(0x3a2016), 0.34));
            pen.kind = Kind::Paint;
        }
        let place = -0.22 + 0.12 * step(look, NOSE_HEIGHT);
        let from = mesh.points.len();
        nose(
            &mut mesh,
            skull,
            look[NOSE],
            1.0 + 0.45 * step(look, NOSE_SIZE),
            place,
            skin,
            detail / 2 + 2,
        );
        mesh.paint(from, |point| point.quiet = true);
        beard(&mut mesh, skull, look[BEARD], lips, hairy, skin, detail);
        let locks = Stuff { color: hairy, bone: ANY, shine: 0.4, kind: Kind::Hair };
        mesh.put(&crop, &[locks], |dot| {
            let (at, normal) = skull.fit(wear::press(look[HAT], dot.at), dot.normal);
            (at, normal, dot.way)
        });
        let worn = wear::hat(&mut mesh, skull, look, &crop, large);
        mesh.paint(0, |point| {
            // Under a hat it is darker, also on the hair.
            if point.bone == HEAD && matches!(point.kind, Kind::Skin) {
                let [x, y, z] = point.at;
                let down = (y / skull.high).clamp(-1.0, 1.0).acos();
                point.open = point.open.min(worn.shade.at(x.atan2(z), down));
            }
        });
        glasses(
            &mut mesh,
            skull,
            look[GLASSES],
            (gap, eyes),
            color(GLASSES_COLOR, &FRAMES),
            detail,
        );

        // The body, from the feet at 0 up to the neck.
        let frame = wear::body(&mut mesh, look, large);
        let slope = |y: f32| (skull.front(0.0, y + 0.03) - skull.front(0.0, y - 0.03)) / 0.06;
        Self {
            // Boxed first, or it could keep all the room of the longer points it's made from.
            points: mesh.points.into_iter().map(Corner::from).collect::<Box<[_]>>().into(),
            triangles: mesh.triangles.into_boxed_slice().into(),
            neck: frame.top + 0.93 * skull.high,
            eyes,
            mouth: lips,
            slopes: [slope(eyes), slope(lips)],
            brows: skull.front(gap, 0.33),
            frame,
            tail: tail.unwrap_or_default(),
        }
    }
}

fn marks(pen: &mut Pen, design: u8) {
    let brown = Color::hex(0x4b2a1e);
    match design {
        1 => pen.oval((0.42, -0.42), (0.034, 0.034), brown, 0.0),
        2 => pen.oval((-0.42, -0.42), (0.034, 0.034), brown, 0.0),
        3 => {
            for side in [-1.0, 1.0] {
                for (x, y) in
                    [(0.36, -0.28), (0.46, -0.33), (0.56, -0.27), (0.42, -0.4), (0.53, -0.4)]
                {
                    pen.oval((side * x, y), (0.022, 0.02), Color::hex(0xb06a44), 0.0);
                }
            }
        }
        4 => {
            for side in [-1.0, 1.0] {
                pen.oval((side * 0.54, -0.34), (0.17, 0.11), Color::hex(0xf28f8a), 0.0);
            }
        }
        5 => {
            for side in [-1.0, 1.0] {
                for x in [0.45, 0.55, 0.65] {
                    let line = Color::hex(0xe0605c);
                    pen.line(
                        (side * x, -0.27),
                        (side * (x - 0.02), -0.33),
                        (side * (x - 0.05), -0.4),
                        (0.028, 0.028),
                        line,
                    );
                }
            }
        }
        6 => {
            let plaster = Color::hex(0xf2c79a);
            pen.line((0.36, -0.44), (0.47, -0.38), (0.58, -0.32), (0.13, 0.13), plaster);
            pen.line((0.44, -0.4), (0.47, -0.38), (0.5, -0.365), (0.1, 0.1), Color::hex(0xdca873));
        }
        7 => {
            for side in [-1.0, 1.0] {
                for y in [-0.24, -0.34] {
                    pen.line(
                        (side * 0.4, y),
                        (side * 0.52, y + 0.01),
                        (side * 0.66, y + 0.03),
                        (0.05, 0.035),
                        Color::hex(0x2f66c9),
                    );
                }
            }
        }
        8 => {
            // A star on one cheek.
            let star = Color::hex(0xf7c93c);
            for turn in 0..5 {
                let (sin, cos) = (turn as f32 * TAU / 5.0).sin_cos();
                let (tip, at) = ((0.5 + 0.1 * sin, -0.34 + 0.1 * cos), (0.5, -0.34));
                pen.line(at, ((at.0 + tip.0) / 2.0, (at.1 + tip.1) / 2.0), tip, (0.075, 0.0), star);
            }
        }
        9 => {
            // A heart on one cheek.
            let red = Color::hex(0xe8455e);
            pen.line((0.5, -0.41), (0.46, -0.37), (0.462, -0.325), (0.02, 0.075), red);
            pen.line((0.5, -0.41), (0.54, -0.37), (0.538, -0.325), (0.02, 0.075), red);
        }
        10 => {
            // Freckles, also over the nose.
            let brown = Color::hex(0xb06a44);
            let all = [
                (0.12, -0.12),
                (0.2, -0.2),
                (0.28, -0.13),
                (0.34, -0.23),
                (0.44, -0.18),
                (0.5, -0.28),
                (0.25, -0.3),
                (0.4, -0.33),
            ];
            for side in [-1.0, 1.0] {
                for (index, (x, y)) in all.into_iter().enumerate() {
                    let y = y + 0.012 * side;
                    let size = if index % 3 == 0 { 0.016 } else { 0.021 };
                    pen.oval((side * x, y), (size, 0.9 * size), brown, 0.0);
                }
            }
        }
        11 => {
            // Rosy circles, like a doll's.
            for side in [-1.0, 1.0] {
                pen.oval((side * 0.52, -0.32), (0.12, 0.12), Color::hex(0xee6a72), 0.0);
            }
        }
        12 => {
            // Whiskers.
            let ink = INK.mix(LIGHT, 0.1);
            for side in [-1.0, 1.0] {
                for (y, end) in [(-0.24, -0.18), (-0.33, -0.33), (-0.42, -0.48)] {
                    let over = (side * 0.58, (y + end) / 2.0 + 0.01);
                    pen.line((side * 0.42, y), over, (side * 0.74, end), (0.032, 0.014), ink);
                }
            }
        }
        13 => {
            // A scar over one brow and cheek.
            let pale = Color::hex(0xc97a68);
            pen.line((0.5, 0.36), (0.45, 0.24), (0.46, 0.17), (0.034, 0.034), pale);
            pen.line((0.44, -0.18), (0.45, -0.3), (0.51, -0.4), (0.034, 0.022), pale);
        }
        14 => {
            // Painted in two colors, as at a match.
            for side in [-1.0, 1.0] {
                for (y, paint) in [(-0.25, 0xe0393e), (-0.33, 0xf6f7f9), (-0.41, 0xe0393e)] {
                    let line = [(0.42, y), (0.53, y + 0.005), (0.64, y + 0.02)];
                    let [from, over, to] = line.map(|(x, y)| (side * x, y));
                    pen.line(from, over, to, (0.076, 0.076), Color::hex(paint));
                }
            }
        }
        15 => {
            // A bolt on one cheek.
            let yellow = Color::hex(0xffc928);
            pen.line((0.56, -0.2), (0.51, -0.26), (0.47, -0.33), (0.03, 0.055), yellow);
            pen.line((0.47, -0.32), (0.51, -0.325), (0.55, -0.32), (0.05, 0.05), yellow);
            pen.line((0.54, -0.32), (0.5, -0.38), (0.45, -0.46), (0.055, 0.0), yellow);
        }
        _ => {}
    }
}

/// How the character holds itself. Angles are in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stance {
    /// Each arm away from the body, and to the front.
    pub arms: [[f32; 2]; 2],
    /// Each elbow, up along the side and to the front.
    pub elbows: [[f32; 2]; 2],
    /// Each leg away from the other, and to the front.
    pub legs: [[f32; 2]; 2],
    /// Each knee, bent to the back.
    pub knees: [f32; 2],
    /// How far both legs turn outward at the hips.
    pub open: f32,
    /// The whole character around its hips: to the front, and to its side.
    pub tilt: [f32; 2],
    /// How much it rests on whatever of it is lowest, at 1, and not on its feet.
    pub rest: f32,
    /// Off the ground.
    pub lift: f32,
    /// The head to its side, down, and around.
    pub head: [f32; 3],
    pub yaw: f32,
    /// How far the eyes are closed.
    pub lids: f32,
    /// Moves of a hand, the head and the whole character while it holds the pose.
    pub lively: [f32; 3],
    pub face: Mien,
}

/// What a face shows. Everything is 0 on a calm one.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mien {
    /// Where the eyes look, from -1 to 1 to its left and up.
    pub gaze: [f32; 2],
    /// From -1 for a frown to 1 for surprise.
    pub brows: f32,
    /// An open smile takes the place of the mouth at 1.
    pub smile: f32,
    /// Eyes that laugh take the place of the eyes at 1.
    pub glad: f32,
}

impl Mien {
    const CALM: Self = Self { gaze: [0.0; 2], brows: 0.0, smile: 0.0, glad: 0.0 };

    pub fn toward(&self, to: &Self, t: f32) -> Self {
        Self {
            gaze: std::array::from_fn(|i| mix(self.gaze[i], to.gaze[i], t)),
            brows: mix(self.brows, to.brows, t),
            smile: mix(self.smile, to.smile, t),
            glad: mix(self.glad, to.glad, t),
        }
    }
}

const LAX: [f32; 2] = [0.26, 0.02];
const BENT: [f32; 2] = [0.0, 0.22];

const RELAXED: Stance = Stance {
    arms: [LAX, LAX],
    elbows: [BENT, BENT],
    legs: [[0.0; 2]; 2],
    knees: [0.0; 2],
    open: 0.0,
    tilt: [0.0; 2],
    rest: 0.0,
    lift: 0.0,
    head: [0.0; 3],
    yaw: 0.0,
    lids: 0.0,
    lively: [0.0, 0.02, 0.0],
    face: Mien::CALM,
};

impl Default for Stance {
    fn default() -> Self {
        RELAXED
    }
}

/// The places of some poses in [`STANCES`].
pub const HELLO: usize = 1;
pub const HOORAY: usize = 2;
pub const TADA: usize = 6;
pub const HERO: usize = 7;
pub const ASLEEP: usize = 8;
pub const LAUGHING: usize = 10;
pub const SURPRISED: usize = 11;
pub const DANCING: usize = 20;
pub const JUMPING: usize = 19;
pub const PEACE: usize = 22;
pub const STRONG: usize = 26;

pub const STANCES: [(&str, Stance); 32] = [
    ("Relaxed", RELAXED),
    (
        "Hello",
        Stance {
            arms: [LAX, [1.85, 0.5]],
            elbows: [BENT, [0.75, 0.0]],
            head: [0.12, 0.0, 0.0],
            yaw: 0.1,
            lively: [0.42, 0.03, 0.0],
            face: Mien { brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Hooray",
        Stance {
            arms: [[2.2, 0.1], [2.2, 0.1]],
            elbows: [[0.42, 0.0], [0.42, 0.0]],
            head: [0.0, -0.16, 0.0],
            lively: [0.16, 0.02, 0.12],
            face: Mien { brows: 0.6, smile: 1.0, glad: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Cool",
        Stance {
            arms: [[0.75, -0.15], [0.75, -0.15]],
            elbows: [[-1.45, 0.25], [-1.45, 0.25]],
            head: [-0.14, 0.05, -0.35],
            yaw: 0.62,
            lids: 0.42,
            ..RELAXED
        },
    ),
    (
        "Thinking",
        Stance {
            arms: [[0.12, 0.45], [0.0, 1.0]],
            elbows: [[-1.1, 0.5], [-0.42, 1.2]],
            head: [-0.18, -0.08, 0.3],
            yaw: -0.24,
            lively: [0.03, 0.05, 0.0],
            face: Mien { gaze: [0.8, 0.9], brows: 0.4, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Shy",
        Stance {
            arms: [[0.1, 0.55], [0.1, 0.55]],
            elbows: [[-0.75, 0.75], [-0.75, 0.75]],
            head: [0.2, 0.2, -0.25],
            yaw: 0.3,
            lids: 0.1,
            lively: [0.02, 0.05, 0.0],
            face: Mien { gaze: [-0.9, -0.7], brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Ta-da",
        Stance {
            arms: [[1.3, 0.25], [1.3, 0.25]],
            elbows: [[0.5, 0.2], [0.5, 0.2]],
            head: [0.1, -0.08, 0.0],
            lively: [0.05, 0.03, 0.03],
            face: Mien { smile: 1.0, brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Hero",
        Stance {
            arms: [[0.75, -0.15], [2.2, 0.35]],
            elbows: [[-1.45, 0.25], [0.45, 0.0]],
            head: [0.0, -0.22, 0.15],
            yaw: -0.4,
            lively: [0.0, 0.01, 0.0],
            face: Mien { gaze: [0.3, 0.8], brows: -0.6, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Asleep",
        Stance {
            arms: [[0.2, 0.0], [0.2, 0.0]],
            head: [0.3, 0.2, 0.0],
            yaw: 0.12,
            lids: 1.0,
            lively: [0.0, 0.05, 0.0],
            ..RELAXED
        },
    ),
    (
        "Playing",
        Stance {
            arms: [[0.22, 0.62], [0.22, 0.62]],
            elbows: [[-0.5, 1.05], [-0.5, 1.05]],
            head: [-0.06, 0.16, 0.12],
            yaw: 0.2,
            lively: [0.0, 0.03, 0.02],
            face: Mien { gaze: [0.0, -0.8], brows: -0.4, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Laughing",
        Stance {
            arms: [[0.3, 0.5], [0.3, 0.5]],
            elbows: [[-1.0, 0.8], [-1.0, 0.8]],
            head: [0.14, -0.14, 0.0],
            yaw: -0.12,
            lively: [0.0, 0.06, 0.05],
            face: Mien { smile: 1.0, glad: 1.0, brows: 0.3, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Surprised",
        Stance {
            arms: [[0.95, 0.5], [0.95, 0.5]],
            elbows: [[1.6, 0.4], [1.6, 0.4]],
            head: [0.0, -0.08, 0.1],
            lively: [0.03, 0.02, 0.0],
            face: Mien { smile: 0.85, brows: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Sitting",
        Stance {
            arms: [[0.42, -0.62], [0.42, -0.62]],
            elbows: [[0.0, 0.05], [0.0, 0.05]],
            legs: [[0.0, 1.42], [0.0, 1.32]],
            knees: [0.16, 0.42],
            open: 0.2,
            tilt: [-0.12, 0.0],
            rest: 1.0,
            head: [0.08, 0.02, 0.1],
            yaw: 0.42,
            lively: [0.0, 0.04, 0.0],
            ..RELAXED
        },
    ),
    (
        "Cozy",
        Stance {
            arms: [[0.32, 0.52], [0.32, 0.52]],
            elbows: [[-0.1, 0.42], [-0.1, 0.42]],
            legs: [[1.15, 1.42], [1.15, 1.42]],
            knees: [2.05, 2.05],
            open: 0.95,
            rest: 1.0,
            yaw: 0.12,
            lively: [0.0, 0.03, 0.0],
            face: Mien { glad: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "One knee",
        Stance {
            arms: [[0.3, 1.12], [0.3, 0.05]],
            elbows: [[-0.3, 0.55], [-0.2, 0.25]],
            legs: [[0.05, 1.5], [0.05, 0.0]],
            knees: [1.5, 1.62],
            open: 0.12,
            rest: 1.0,
            head: [0.08, -0.12, 0.0],
            yaw: -0.52,
            lively: [0.0, 0.03, 0.0],
            face: Mien { smile: 1.0, brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Lounging",
        Stance {
            arms: [[1.2, 0.5], [0.28, 0.18]],
            elbows: [[1.1, 0.9], [-0.35, 0.35]],
            legs: [[0.0, 0.12], [0.0, 0.42]],
            knees: [0.2, 0.75],
            tilt: [0.0, 1.32],
            rest: 1.0,
            head: [-0.62, 0.0, 0.0],
            lively: [0.0, 0.04, 0.0],
            face: Mien { brows: 0.3, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Daydream",
        Stance {
            arms: [[0.25, 2.25], [0.25, 2.25]],
            elbows: [[-0.35, 1.5], [-0.35, 1.5]],
            legs: [[0.08, 0.0], [0.08, 0.0]],
            knees: [1.5, 1.05],
            tilt: [1.36, 0.0],
            rest: 1.0,
            head: [0.12, -1.3, 0.0],
            yaw: 0.62,
            lively: [0.0, 0.06, 0.0],
            face: Mien { gaze: [0.6, 0.7], brows: 0.4, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Stargazing",
        Stance {
            arms: [[2.25, -0.1], [2.25, -0.1]],
            elbows: [[1.75, 0.2], [1.75, 0.2]],
            legs: [[0.02, 0.62], [0.02, 0.12]],
            knees: [1.25, 0.1],
            tilt: [-1.32, 0.0],
            rest: 1.0,
            // Up to the stars, but its face still shows in the profile picture.
            head: [-0.5, 0.6, 0.3],
            yaw: 1.05,
            lively: [0.0, 0.03, 0.0],
            face: Mien { gaze: [0.1, 0.8], brows: 0.6, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Napping",
        Stance {
            arms: [[0.15, 0.85], [0.15, 1.1]],
            elbows: [[-0.5, 1.5], [-0.5, 1.3]],
            legs: [[0.0, 0.85], [0.0, 1.15]],
            knees: [1.2, 1.5],
            tilt: [0.0, -1.3],
            rest: 1.0,
            head: [0.12, 0.12, 0.0],
            lids: 1.0,
            lively: [0.0, 0.03, 0.0],
            ..RELAXED
        },
    ),
    (
        "Jumping",
        Stance {
            arms: [[2.35, 0.15], [2.35, 0.15]],
            elbows: [[0.25, 0.0], [0.25, 0.0]],
            legs: [[0.34, 0.25], [0.34, 0.25]],
            knees: [1.35, 1.35],
            lift: 0.42,
            head: [0.05, -0.2, 0.0],
            lively: [0.10, 0.02, 0.10],
            face: Mien { brows: 0.6, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Dancing",
        Stance {
            arms: [[1.35, 0.35], [2.05, 0.1]],
            elbows: [[-1.2, 0.5], [0.75, 0.0]],
            legs: [[0.22, 0.1], [0.26, 0.55]],
            knees: [0.1, 0.95],
            tilt: [0.0, 0.10],
            head: [-0.2, -0.02, 0.0],
            yaw: 0.22,
            lively: [0.30, 0.08, 0.05],
            face: Mien { smile: 1.0, glad: 1.0, brows: 0.4, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Running",
        Stance {
            arms: [[0.22, 0.95], [0.22, -0.85]],
            elbows: [[-0.1, 1.45], [-0.1, 1.45]],
            legs: [[0.0, -0.62], [0.0, 1.05]],
            knees: [0.95, 0.95],
            tilt: [0.2, 0.0],
            lift: 0.10,
            head: [0.0, -0.12, -0.2],
            yaw: 0.85,
            lively: [0.0, 0.02, 0.07],
            face: Mien { brows: -0.3, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Look at me",
        Stance {
            arms: [[0.75, -0.15], [1.05, 0.9]],
            elbows: [[-1.45, 0.25], [1.35, 1.0]],
            legs: [[0.0, 0.0], [0.16, 0.12]],
            head: [0.24, 0.0, 0.1],
            yaw: 0.16,
            lively: [0.05, 0.04, 0.0],
            face: Mien { smile: 1.0, brows: 0.6, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Thank you",
        Stance {
            arms: [[0.06, 0.12], [0.06, 0.12]],
            elbows: [[-0.35, 0.4], [-0.35, 0.4]],
            tilt: [0.46, 0.0],
            legs: [[0.0, 0.46], [0.0, 0.46]],
            head: [0.0, 0.1, 0.0],
            yaw: 0.3,
            lids: 1.0,
            lively: [0.0, 0.02, 0.0],
            ..RELAXED
        },
    ),
    (
        "Waiting",
        Stance {
            arms: [[0.16, 0.78], [0.16, 0.92]],
            elbows: [[-1.42, 0.62], [-1.42, 0.55]],
            legs: [[0.0, 0.0], [0.14, 0.18]],
            head: [0.1, 0.06, 0.22],
            yaw: -0.2,
            lids: 0.3,
            lively: [0.0, 0.04, 0.0],
            face: Mien { gaze: [0.8, 0.3], brows: -0.3, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "This way",
        Stance {
            arms: [[0.75, -0.15], [1.52, 0.25]],
            elbows: [[-1.45, 0.25], [0.05, 0.05]],
            legs: [[0.1, 0.0], [0.1, 0.0]],
            head: [0.06, -0.04, 0.42],
            yaw: 0.0,
            lively: [0.03, 0.02, 0.0],
            face: Mien { gaze: [0.8, 0.1], brows: 0.5, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Strong",
        Stance {
            arms: [[1.12, 0.30], [1.12, 0.30]],
            elbows: [[-1.72, 0.42], [-1.72, 0.42]],
            legs: [[0.2, 0.05], [0.2, 0.05]],
            head: [0.0, 0.08, 0.12],
            lively: [0.10, 0.02, 0.0],
            face: Mien { brows: -0.5, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Balance",
        Stance {
            arms: [[2.72, 0.05], [2.72, 0.05]],
            elbows: [[0.42, 0.0], [0.42, 0.0]],
            legs: [[0.0, 0.0], [1.0, 1.15]],
            knees: [0.0, 1.95],
            open: 0.35,
            lids: 1.0,
            lively: [0.0, 0.03, 0.0],
            ..RELAXED
        },
    ),
    (
        "Kick",
        Stance {
            arms: [[0.55, 0.55], [0.95, -0.1]],
            elbows: [[-0.35, 1.45], [0.1, 0.9]],
            legs: [[0.05, -0.05], [0.2, 1.42]],
            knees: [0.12, 0.05],
            tilt: [-0.26, 0.0],
            head: [0.0, 0.1, -0.25],
            yaw: 0.72,
            lively: [0.0, 0.02, 0.0],
            face: Mien { brows: -0.9, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "In love",
        Stance {
            arms: [[0.18, 0.72], [0.18, 0.72]],
            elbows: [[-0.95, 1.35], [-0.95, 1.35]],
            legs: [[0.0, 0.0], [0.0, -0.22]],
            knees: [0.0, 0.85],
            head: [0.22, -0.02, 0.0],
            yaw: -0.16,
            lively: [0.03, 0.06, 0.0],
            face: Mien { glad: 1.0, brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Oh no",
        Stance {
            arms: [[1.35, 0.35], [1.35, 0.35]],
            elbows: [[2.05, 0.3], [2.05, 0.3]],
            legs: [[0.06, 0.0], [0.06, 0.0]],
            head: [0.0, 0.05, 0.0],
            lively: [0.03, 0.06, 0.0],
            face: Mien { brows: 1.0, gaze: [0.0, -0.4], ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Tiptoes",
        Stance {
            arms: [[0.5, -0.42], [0.5, -0.42]],
            elbows: [[-0.9, -0.2], [-0.9, -0.2]],
            legs: [[0.0, 0.0], [0.0, 0.55]],
            knees: [0.0, 0.0],
            tilt: [0.12, 0.0],
            head: [0.14, -0.04, 0.1],
            yaw: 0.5,
            lively: [0.0, 0.05, 0.0],
            face: Mien { gaze: [-0.6, 0.5], brows: 0.6, ..Mien::CALM },
            ..RELAXED
        },
    ),
];

/// What is behind the character in the profile picture.
pub const BACKDROPS: [u32; 8] =
    [0x35c6d6, 0x4f9df5, 0x9a80f5, 0xf2699a, 0xffb040, 0x74c55c, 0xe9f3f6, 0x26364d];

impl Stance {
    /// It sits or lies, so whatever else goes on only shows on its face and its head.
    pub fn is_settled(&self) -> bool {
        self.rest > 0.5
    }

    /// On the way from one to another.
    pub fn toward(&self, to: &Self, t: f32) -> Self {
        let both = |from: [[f32; 2]; 2], to: [[f32; 2]; 2]| -> [[f32; 2]; 2] {
            std::array::from_fn(|i| std::array::from_fn(|j| mix(from[i][j], to[i][j], t)))
        };
        Self {
            arms: both(self.arms, to.arms),
            elbows: both(self.elbows, to.elbows),
            legs: both(self.legs, to.legs),
            knees: std::array::from_fn(|i| mix(self.knees[i], to.knees[i], t)),
            open: mix(self.open, to.open, t),
            tilt: std::array::from_fn(|i| mix(self.tilt[i], to.tilt[i], t)),
            rest: mix(self.rest, to.rest, t),
            lift: mix(self.lift, to.lift, t),
            head: std::array::from_fn(|i| mix(self.head[i], to.head[i], t)),
            yaw: mix(self.yaw, to.yaw, t),
            lids: mix(self.lids, to.lids, t),
            lively: std::array::from_fn(|i| mix(self.lively[i], to.lively[i], t)),
            face: self.face.toward(&to.face, t),
        }
    }
}

/// How the character stands, and how it is seen.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pose {
    /// Turned to its left, in radians, on top of its stance.
    pub yaw: f32,
    /// From 0 with open eyes to 1 with closed ones.
    pub blink: f32,
    /// Whatever is lively about its stance, from -1 to 1.
    pub sway: f32,
    /// Breathing, from -1 to 1.
    pub breath: f32,
    /// From one leg to the other, from -1 to 1.
    pub lean: f32,
    /// Off the ground, and pressed together.
    pub hop: f32,
    pub squash: f32,
    /// How far hair that hangs free lags behind, in radians: forward, and to the side.
    pub swing: [f32; 2],
    /// From the whole character at 0 to its head at 1, and more for only its face.
    pub close: f32,
    /// How much of its space, from below, fades into what is behind it.
    pub fade: f32,
    pub stance: Stance,
    pub round: bool,
    /// What it shows instead of `close`: how much of the height, and what is in the middle.
    pub view: Option<(f32, f32)>,
    /// The corners of its space, in pixels.
    pub corner: f32,
}

/// Moves whatever is around a point as if the point was the middle.
fn around([x, y, z]: V3, turn: Mat4) -> Mat4 {
    Mat4::translate(x, y, z) * turn * Mat4::translate(-x, -y, -z)
}

/// Makes a piece of the face lower along the face, which leans by `slope` there.
fn flatten(y: f32, slope: f32, much: f32) -> Mat4 {
    if much <= 0.0 {
        // Out of sight in the middle of the head.
        return Mat4::scale(0.0);
    }
    let mut m = Mat4::IDENTITY;
    // The depth follows the height, so nothing sinks into the face or floats in front of it.
    (m.0[5], m.0[6]) = (much, slope * (much - 1.0));
    around([0.0, y, 0.0], m)
}

/// The hips with everything that a stance does to the whole character, before it is put on the ground.
fn posed(frame: &wear::Frame, stance: &Stance, yaw: f32) -> Mat4 {
    let [ahead, side] = stance.tilt;
    let hips = [0.0, frame.hip.1, 0.0];
    Mat4::rotate_y(yaw + stance.yaw) * around(hips, Mat4::rotate_z(side) * Mat4::rotate_x(ahead))
}

/// A leg from its hip, and from its knee.
fn leg(frame: &wear::Frame, stance: &Stance, index: usize) -> [Mat4; 2] {
    let side = index as f32 * 2.0 - 1.0;
    let [out, ahead] = stance.legs[index];
    let (x, y) = (side * frame.hip.0, frame.hip.1);
    let turn =
        Mat4::rotate_y(side * stance.open) * Mat4::rotate_z(side * out) * Mat4::rotate_x(-ahead);
    let thigh = around([x, y, 0.0], turn);
    [thigh, thigh * around([x, frame.knee, 0.0], Mat4::rotate_x(stance.knees[index]))]
}

/// How a character touches the ground.
#[derive(Debug, Clone, Copy)]
struct Ground {
    /// How far it moves to the side and up to rest there.
    to: (f32, f32),
    /// Where the middle of its head is then, and the highest of its other parts.
    head: (f32, f32),
    top: f32,
    /// How far it goes to the sides, all of it.
    wide: f32,
    /// Half as wide as what is close to the ground, and where the middle of that is.
    half: f32,
    middle: f32,
    /// From the back to the front, the same.
    deep: f32,
    ahead: f32,
}

impl Ground {
    fn new(frame: &wear::Frame, neck: f32, stance: &Stance, yaw: f32) -> Self {
        let all = posed(frame, stance, yaw);
        let head = all.point([0.0, neck, 0.0]);
        let (hip, knee) = (frame.hip.1, frame.knee);
        // Balls around what can touch the ground, as thick as that is.
        let mut balls = vec![(head, 0.99), (all.point([0.0, hip + 0.06, 0.0]), 0.30)];
        let chest = frame.shoulder.1 - 0.35;
        balls.extend([-0.2, 0.2].map(|x| (all.point([x, chest, 0.0]), 0.30)));
        for index in 0..2 {
            let side = index as f32 * 2.0 - 1.0;
            let [thigh, shin] = leg(frame, stance, index).map(|leg| all * leg);
            let x = side * frame.hip.0;
            balls.push((thigh.point([x, knee, 0.0]), 0.15));
            balls.push((shin.point([x, 0.13, -0.05]), 0.13));
            balls.push((shin.point([x, 0.10, 0.28]), 0.10));
        }
        let low = balls.iter().map(|([_, y, _], r)| y - r).fold(f32::INFINITY, f32::min);
        let ends = |way: f32| {
            balls.iter().map(|([x, _, _], r)| way * x + r).fold(f32::NEG_INFINITY, f32::max)
        };
        let lying = smooth(0.2, 1.1, stance.tilt[0].abs() + stance.tilt[1].abs());
        // One that lies is in the middle of its space with all of it.
        let to = ((ends(-1.0) - ends(1.0)) / 2.0 * lying, -low * stance.rest);
        // The higher something is, the less of a shadow is under it.
        let reach = |way: [f32; 2]| {
            let far = balls.iter().map(|([x, y, z], r)| {
                let out = way[0] * (x + to.0) + way[1] * z + 0.6 * r;
                out * smooth(1.5, 0.5, y + to.1 - r)
            });
            far.fold(0.0, f32::max)
        };
        let (left, right) = (reach([-1.0, 0.0]), reach([1.0, 0.0]));
        let (back, front) = (reach([0.0, -1.0]), reach([0.0, 1.0]));
        let top = balls[1..].iter().map(|([_, y, _], r)| y + r + to.1).fold(0.0, f32::max);
        Self {
            to,
            head: (head[0] + to.0, head[1] + to.1),
            top,
            wide: (ends(1.0) + to.0).max(ends(-1.0) - to.0),
            half: (left + right) / 2.0,
            middle: (right - left) / 2.0,
            deep: (back + front) / 2.0,
            ahead: (front - back) / 2.0,
        }
    }

    fn of(look: &Look, pose: &Pose) -> Self {
        Self::new(&wear::Frame::new(look), neck(look), &pose.stance, pose.yaw)
    }
}

/// Where the shadow of a character is.
#[derive(Debug, Clone, Copy)]
pub struct Footprint {
    /// Its middle, from the middle of the character's space: to the right, and down.
    pub at: (f32, f32),
    /// How much wider and higher it is than that of one that stands.
    pub size: (f32, f32),
}

/// `view` is what shows of the character.
pub fn footprint(look: &Look, pose: &Pose, view: (f32, f32)) -> Footprint {
    let ground = Ground::of(&sane(look), pose);
    let settled = pose.stance.rest.clamp(0.0, 1.0);
    // What is closer lies lower on the screen, because it is seen a bit from above.
    let down = ground.ahead * (0.05 + view.1.max(0.0) / FAR);
    let wide = (ground.half / 0.42).clamp(1.0, 3.2);
    let high = (ground.deep / 0.42).clamp(1.0, 2.2);
    Footprint {
        at: (ground.middle * settled, down * settled),
        size: (mix(1.0, wide, settled), mix(1.0, high, settled)),
    }
}

/// How far away the eye is. The face stays round when that is far.
const FAR: f32 = 22.0;

/// What shows of a character in one of the poses, all of it: how much of the height, and what is in
/// the middle.
pub fn whole(look: &Look, stance: &Stance, aspect: f32, large: bool) -> (f32, f32) {
    let look = sane(look);
    let ground = Ground::new(&wear::Frame::new(&look), neck(&look), stance, 0.0);
    let (high, middle) = Focus::Whole.view(&look, aspect, large);
    let settled = smooth(0.0, 1.0, stance.rest);
    let (room, below) = if large { (1.35, 0.42) } else { (0.62, 0.14) };
    let top = (ground.head.1 + 1.0).max(ground.top);
    let across = 2.0 * ground.wide.max(1.2) + if large { 1.6 } else { 0.8 };
    let least = top + room + below;
    let own = least.max(across / aspect.max(0.1)).min(high);
    // What is left over in a narrow space is above and below it.
    (
        mix(high, own, settled),
        mix(middle, own / 2.0 - below - (own - least).max(0.0) / 2.0, settled),
    )
}

/// How much of the height shows, and what is in its middle.
fn framed(aspect: f32, close: f32, neck: f32) -> (f32, f32) {
    // Room for the highest hat on the tallest head.
    let whole = 5.3;
    let least = mix(whole, 3.3, close);
    // A narrow space shows as much from side to side.
    let high = least * (0.84 / aspect).max(1.0);
    let middle = mix(whole / 2.0 - 0.12, neck + 0.14, close.min(1.0))
        // The feet stay on the ground when there is room to spare above.
        + (high - least) / 2.0 * (1.0 - close.min(1.0));
    (high, middle)
}

/// Where the middle of a character's head is.
fn neck(look: &Look) -> f32 {
    wear::Frame::new(look).top + 0.93 * SKULLS[usize::from(look[FACE])].high
}

/// Above the hair and any hat of a standing character.
pub fn over(look: &Look) -> f32 {
    neck(&sane(look)) + 2.0
}

/// What a pose shows of a character in a space: how much of the height, and what is in the middle.
pub fn seen(look: &Look, area: Rect, pose: &Pose) -> (f32, f32) {
    let look = sane(look);
    pose.view.unwrap_or_else(|| {
        let head = neck(&look);
        let (high, middle) = framed(area.w / area.h.max(1.0), pose.close, head);
        (high, middle + pose.close.min(1.0) * (Ground::of(&look, pose).head.1 - head))
    })
}

impl Focus {
    /// The same for a page of the maker: in a small picture, or on the large screen, where there is
    /// room for more around it.
    pub fn view(self, look: &Look, aspect: f32, large: bool) -> (f32, f32) {
        let look = sane(look);
        let head = neck(&look);
        let tall = wear::Frame::new(&look).tall;
        // How high it is, how wide, and where its middle is.
        let (high, wide, middle): (f32, f32, f32) = if large {
            match self {
                Self::Whole => (5.5, 3.6, 2.42),
                Self::Clothes => (4.7, 3.0, 2.06),
                Self::Legs => (3.4, 2.6, 1.42),
                Self::Feet => (2.7, 2.3, 1.08),
                Self::Hair | Self::Hat => (3.9, 3.1, head + 0.1),
                Self::Head | Self::Beard => (3.5, 2.8, head - 0.05),
                _ => (2.7, 2.3, head - 0.06),
            }
        } else {
            match self {
                Self::Whole => (5.3, 2.9, 2.53),
                Self::Clothes => (2.55, 2.3, 1.02 * tall),
                Self::Legs => (1.62, 1.5, 0.70),
                Self::Feet => (0.98, 0.98, 0.38),
                Self::Hair => (3.4, 3.0, head + 0.06),
                Self::Hat => (3.5, 3.0, head + 0.38),
                Self::Head => (2.75, 2.5, head),
                Self::Beard => (2.2, 2.2, head - 0.42),
                Self::Face => (1.95, 1.95, head - 0.14),
                Self::Eyes => (1.45, 1.45, head + 0.08),
                Self::Nose => (1.35, 1.35, head - 0.16),
                Self::Mouth => (1.35, 1.35, head - 0.46),
            }
        };
        (high.max(wide / aspect.max(0.1)), middle)
    }
}

/// What a finger is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Head,
    Belly,
    Hand,
    Feet,
}

/// The part of a standing character that is under a finger, when it shows in `area`.
pub fn part_at(look: &Look, area: Rect, view: (f32, f32), (x, y): (f32, f32)) -> Option<Part> {
    let look = sane(look);
    let wear::Frame { tall, wide, top, .. } = wear::Frame::new(&look);
    let skull = SKULLS[usize::from(look[FACE])];
    let neck = top + 0.93 * skull.high;
    let (high, middle) = view;
    let unit = high / area.h.max(1.0);
    let (cx, cy) = area.center();
    let (away, up) = (((x - cx) * unit).abs(), middle - (y - cy) * unit);
    // Fingers are thick, so there is some room around everything.
    if up > neck + skull.high + 0.7 || up < -0.35 {
        None
    } else if up > top {
        (away < skull.wide + 0.4).then_some(Part::Head)
    } else if up < 0.75 * tall {
        (away < 0.75 * wide).then_some(Part::Feet)
    } else if away < 0.42 * wide {
        Some(Part::Belly)
    } else {
        (away < 1.4).then_some(Part::Hand)
    }
}

/// How the lamp above on the left sees a character. It looks at what is in the middle.
fn lamp(middle: f32, reach: f32) -> Mat4 {
    let toward = unit(LAMP);
    let side = unit([toward[2], 0.0, -toward[0]]);
    let up = [
        toward[1] * side[2] - toward[2] * side[1],
        toward[2] * side[0] - toward[0] * side[2],
        toward[0] * side[1] - toward[1] * side[0],
    ];
    let mut m = Mat4::IDENTITY;
    for (row, (way, size)) in [(side, reach), (up, reach), (toward, -5.0)].into_iter().enumerate() {
        (0..3).for_each(|i| m.0[4 * i + row] = way[i] / size);
        m.0[12 + row] = -way[1] * middle / size;
    }
    m
}

/// Where the light comes from: to the right, up, and toward the player.
pub const LAMP: V3 = [-0.40, 0.66, 0.636];

/// Puts a character into a part of the screen.
pub fn figure(model: &Arc<Model>, area: Rect, pose: Pose) -> Figure {
    let Pose { yaw, blink, sway, breath, lean, hop, squash, swing, fade, stance, round, .. } = pose;
    let stretch = |x: f32, y: f32| {
        let mut m = Mat4::IDENTITY;
        (m.0[0], m.0[5], m.0[10]) = (x, y, x);
        m
    };
    let face = stance.face;
    let frame = &model.frame;
    let ground = Ground::new(frame, model.neck, &stance, yaw);
    let up = hop + stance.lift + stance.lively[2] * (0.5 + 0.5 * sway);
    let legs = Mat4::translate(ground.to.0, ground.to.1 + up, 0.0)
        * posed(frame, &stance, yaw)
        * stretch(1.0 + 0.4 * squash, 1.0 - squash);
    let hips = [0.0, frame.hip.1, 0.0];
    // The hips move to one side and the chest stays above the feet.
    let body = legs
        * around(hips, Mat4::rotate_z(-0.045 * lean))
        * around(hips, stretch(1.0 + 0.006 * breath, 1.0 + 0.008 * breath));
    let [side, down, turn] = stance.head;
    let head = body
        * Mat4::translate(0.0, model.neck, 0.0)
        * Mat4::rotate_z(side + (0.02 + stance.lively[1]) * sway.mul_add(0.7, 0.3 * breath))
        * Mat4::rotate_z(0.05 * lean)
        * Mat4::rotate_y(turn)
        * Mat4::rotate_x(down);
    let glad = (2.0 * face.glad - 1.0).max(0.0);
    // Lids that stay closed become a soft line. That is the last bit of their way.
    let shut = smooth(0.8, 1.0, stance.lids) * (1.0 - 2.0 * face.glad).max(0.0);
    let open = (1.0 - 0.9 * blink.max(stance.lids)) * (1.0 - 2.0 * face.glad).max(0.0);
    let open = if shut > 0.0 { open * (1.0 - 2.0 * shut).max(0.0) } else { open };
    let shut = (2.0 * shut - 1.0).max(0.0);
    let lids = head * flatten(model.eyes, model.slopes[0], open);
    let [left, up] = face.gaze;
    // The eyes turn around the middle of the head, so they stay on it.
    let gaze = lids * Mat4::rotate_y(0.034 * left) * Mat4::rotate_x(-0.024 * up);
    let brows = head
        * Mat4::rotate_x(-0.055 * face.brows - 0.03 * face.glad + 0.03 * blink)
        * Mat4::translate(0.0, 0.0, 0.004 * model.brows);
    let wide = (2.0 * face.smile - 1.0).max(0.0);
    let arm = |index: usize| {
        let side = index as f32 * 2.0 - 1.0;
        let [out, ahead] = stance.arms[index];
        // The hand that is up moves the most.
        let moved = stance.lively[0] * sway * (out - 0.3).clamp(0.0, 1.0);
        let [bent, reach] = stance.elbows[index];
        let (x, y) = (side * frame.shoulder.0, frame.shoulder.1);
        // It was sculpted out to the side, and first comes down from there.
        let down = Mat4::rotate_z(-side * frame.rest) * Mat4::translate(-x, -y, 0.0);
        let arm = body
            * Mat4::translate(x, y, 0.0)
            * Mat4::rotate_z(side * (out + 0.03 * breath + 0.35 * moved))
            * Mat4::rotate_x(-ahead);
        let bend = Mat4::rotate_z(side * (bent + moved)) * Mat4::rotate_x(-reach);
        let fore = arm * around([0.0, -frame.elbow, 0.0], bend);
        [arm * down, fore * down]
    };
    let leg = |index: usize| {
        let [thigh, shin] = leg(frame, &stance, index).map(|leg| legs * leg);
        [thigh, shin, shin]
    };
    let [[left_arm, left_fore], [right_arm, right_fore]] = [arm(0), arm(1)];
    let [[left_thigh, left_shin, left_foot], [right_thigh, right_shin, right_foot]] =
        [leg(0), leg(1)];
    // Halfway between both legs, and not further apart than they are.
    let ahead = (stance.legs[0][1] + stance.legs[1][1]) / 2.0;
    // On one that sits upright it lies around the hips, as high as they are.
    let lies = smooth(0.2, 1.1, stance.tilt[0].abs() + stance.tilt[1].abs());
    let sits = stance.rest * (1.0 - lies);
    let high = ((frame.hip.1 + ground.to.1 - 0.02) / frame.hip.1).clamp(0.1, 1.0);
    let mut flat = Mat4::IDENTITY;
    flat.0[5] = mix(1.0, high, sits);
    (flat.0[0], flat.0[10]) = (mix(1.34, 1.0, flat.0[5]), mix(1.6, 1.0, flat.0[5]));
    let turn = Mat4::rotate_x(-ahead * (1.0 - sits));
    let lap = legs * around([0.0, frame.hip.1, 0.0], turn * flat);
    let tail = head * around(model.tail, Mat4::rotate_x(swing[0]) * Mat4::rotate_z(swing[1]));
    let far = FAR;
    let aspect = area.w / area.h.max(1.0);
    // Close to it, its head is in the middle wherever the pose has it.
    let near = if pose.view.is_none() { pose.close.min(1.0) } else { 0.0 };
    let aside = near * ground.head.0;
    let (high, middle) = pose.view.unwrap_or_else(|| framed(aspect, pose.close, model.neck));
    let middle = middle + near * (ground.head.1 - model.neck);
    let fov = 2.0 * (high / 2.0 / far).atan();
    let view = Mat4::perspective(fov, aspect, far - 6.0, far + 6.0)
        * Mat4::translate(0.0, 0.0, -far)
        * Mat4::rotate_x(0.05)
        * Mat4::translate(-aside, -middle, 0.0);
    let mut bones = [Mat4::IDENTITY; BONES];
    for (bone, at) in [
        (BODY, body),
        (HEAD, head),
        (LIDS, lids),
        (ARMS[0], left_arm),
        (ARMS[1], right_arm),
        (FORES[0], left_fore),
        (FORES[1], right_fore),
        (LEGS, legs),
        (GAZE, gaze),
        (FOREHEAD, brows),
        (MOUTHS, head * flatten(model.mouth, model.slopes[1], (1.0 - 2.0 * face.smile).max(0.0))),
        (SMILE, head * flatten(model.mouth, model.slopes[1], wide)),
        (GLAD, head * flatten(model.eyes, model.slopes[0], glad)),
        (TAIL, tail),
        (THIGHS[0], left_thigh),
        (THIGHS[1], right_thigh),
        (SHINS[0], left_shin),
        (SHINS[1], right_shin),
        (FEET[0], left_foot),
        (FEET[1], right_foot),
        (LAP, lap),
        (SHUT, head * flatten(model.eyes, model.slopes[0], shut)),
    ] {
        bones[bone] = at;
    }
    // Close to the face the shadows can be as fine as the face is large.
    let near = match pose.view {
        Some((high, middle)) => smooth(4.6, 3.4, high) * smooth(2.0, 2.6, middle),
        None => pose.close.min(1.0),
    };
    let lamp = lamp(mix(2.35, ground.head.1.max(1.2), near), mix(3.0, 2.0, near));
    let corner = if round { area.w.min(area.h) / 2.0 } else { pose.corner };
    Figure {
        model: model.clone(),
        area,
        bones,
        view,
        lamp,
        fade: fade * area.h,
        corner,
        clip: area,
    }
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

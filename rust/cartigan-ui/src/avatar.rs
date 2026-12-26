//! The player's character: a big round head with a simple face on a small body, in the spirit of
//! the ones people made on the Wii. Every shape here is our own and is built from formulas, so any
//! mix of choices gives a whole character. The renderer keeps the meshes and only moves them.

pub(crate) mod builder;
pub mod grain;
mod wear;

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use grain::Kind;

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
pub const PARTS: usize = 31;

/// One choice for every part. Sizes and places go from 0 to 6, with 3 in the middle.
pub type Look = [u8; PARTS];

const STEPS: u8 = 7;
/// How many choices every part has.
pub const COUNTS: Look = [
    16, STEPS, STEPS, 8, 16, 24, 16, 12, STEPS, STEPS, STEPS, 12, 8, STEPS, STEPS, STEPS, 8, STEPS,
    STEPS, 12, 8, STEPS, STEPS, 8, 8, 8, 8, 8, 8, 12, 16,
];
/// The character before anything is chosen.
pub const START: Look =
    [5, 3, 3, 0, 1, 2, 1, 0, 3, 3, 3, 1, 0, 3, 3, 3, 0, 3, 3, 0, 0, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0];

// New colors go to the end, because a saved character knows them by their place.
pub const SHIRTS: [u32; 16] = [
    0xe0393e, 0xf0822e, 0xf7cf3c, 0x94cf3f, 0x219a58, 0x2f62cf, 0x47b7ea, 0xf27ba6, 0x8450c4,
    0x7d5237, 0xf3f5f6, 0x31363f, 0x7fd9c4, 0xb9a4ee, 0x8d1f3c, 0x8b95a3,
];
pub const SKINS: [u32; 16] = [
    0xffe1c9, 0xfbcfa6, 0xf0b684, 0xdc9a66, 0xb97747, 0x8f5834, 0x653a24, 0xf6c3b5, 0xfff0e2,
    0xe6ab84, 0xa5673c, 0x4a2b1e, 0x9bd48a, 0x8cc4f0, 0xc3a8ee, 0xb9c3cc,
];
pub const HAIRS: [u32; 16] = [
    0x2a2530, 0x5b3826, 0x8d5732, 0xc4884a, 0xf0cd74, 0xb0b5bd, 0xc24a34, 0x3b72c4, 0xf4f1ea,
    0xe5813a, 0xf08ab4, 0x8a5bc8, 0x35b3a6, 0x5fb04a, 0x7a2436, 0x39414f,
];
pub const IRISES: [u32; 8] =
    [0x37231c, 0x7a4a26, 0x3c8a4c, 0x3a7fd0, 0x7d8894, 0x8a57c4, 0xc78a22, 0x1fa3a0];
pub const LIPS: [u32; 8] =
    [0xc4574a, 0xe0768a, 0xa5333f, 0x8e5641, 0xf0a08c, 0xd6336c, 0x6d2f4f, 0x5a3a34];
pub const FRAMES: [u32; 8] =
    [0x26282e, 0x8a5430, 0xd33b41, 0x2f66c9, 0xe2b13f, 0xe9edf0, 0x2f9a6a, 0xf08ab4];
pub const TROUSERS_COLORS: [u32; 8] =
    [0x4a5160, 0x3f66a8, 0x25282f, 0xc9ab7c, 0x5f6b3c, 0x7c3b46, 0xe4e7ea, 0x6d5546];
/// Of a hat, or whatever else is on the head.
pub const HATS: [u32; 16] = [
    0xe0393e, 0xf2c23e, 0xf0822e, 0x94cf3f, 0x219a58, 0x2f62cf, 0x47b7ea, 0xf27ba6, 0x8450c4,
    0x7d5237, 0xf3f5f6, 0x31363f, 0x7fd9c4, 0xb9a4ee, 0x8d1f3c, 0x8b95a3,
];

/// A page of the maker.
pub struct Tab {
    pub name: &'static str,
    /// The part whose choices are shown as faces.
    pub part: Option<usize>,
    /// The parts that are a color, with their colors.
    pub tints: &'static [(usize, &'static [u32])],
    /// Parts that go up and down a step.
    pub steps: &'static [(usize, &'static str)],
    /// The upper screen moves close to the face.
    pub close: bool,
}

/// The last page of the maker, for the picture and not for the character.
pub const PORTRAIT: usize = 12;

pub const TABS: [Tab; 13] = [
    Tab { name: "Your character", part: None, tints: &[], steps: &[], close: false },
    Tab {
        name: "Clothes",
        part: Some(OUTFIT),
        tints: &[(SHIRT, &SHIRTS), (TROUSERS, &TROUSERS_COLORS)],
        steps: &[(HEIGHT, "Height"), (BUILD, "Build")],
        close: false,
    },
    Tab { name: "Face", part: Some(FACE), tints: &[(SKIN, &SKINS)], steps: &[], close: true },
    Tab { name: "Hair", part: Some(HAIR), tints: &[(HAIR_COLOR, &HAIRS)], steps: &[], close: true },
    Tab {
        name: "Headwear",
        part: Some(HAT),
        tints: &[(HAT_COLOR, &HATS)],
        steps: &[],
        close: true,
    },
    Tab {
        name: "Eyebrows",
        part: Some(BROWS),
        tints: &[],
        steps: &[(BROW_SIZE, "Size"), (BROW_HEIGHT, "Height"), (BROW_GAP, "Space")],
        close: true,
    },
    Tab {
        name: "Eyes",
        part: Some(EYES),
        tints: &[(EYE_COLOR, &IRISES)],
        steps: &[(EYE_SIZE, "Size"), (EYE_HEIGHT, "Height"), (EYE_GAP, "Space")],
        close: true,
    },
    Tab {
        name: "Nose",
        part: Some(NOSE),
        tints: &[],
        steps: &[(NOSE_SIZE, "Size"), (NOSE_HEIGHT, "Height")],
        close: true,
    },
    Tab {
        name: "Mouth",
        part: Some(MOUTH),
        tints: &[(MOUTH_COLOR, &LIPS)],
        steps: &[(MOUTH_SIZE, "Size"), (MOUTH_HEIGHT, "Height")],
        close: true,
    },
    Tab {
        name: "Glasses",
        part: Some(GLASSES),
        tints: &[(GLASSES_COLOR, &FRAMES)],
        steps: &[],
        close: true,
    },
    Tab { name: "Beard", part: Some(BEARD), tints: &[], steps: &[], close: true },
    Tab { name: "Marks", part: Some(MARKS), tints: &[], steps: &[], close: true },
    Tab { name: "Profile picture", part: None, tints: &[], steps: &[], close: false },
];

/// Makes a saved look safe, whatever is in it.
pub fn sane(saved: &[u8]) -> Look {
    std::array::from_fn(|part| {
        saved.get(part).copied().filter(|v| *v < COUNTS[part]).unwrap_or(START[part])
    })
}

// Meshes ------------------------------------------------------------------------------------------

/// The parts that move by themselves.
pub const BONES: usize = 14;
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
/// Hair that hangs free.
const TAIL: usize = 13;

/// A point of a mesh while it is made.
#[derive(Clone, Copy)]
struct Point {
    at: V3,
    normal: V3,
    color: V3,
    bone: usize,
    shine: f32,
    kind: Kind,
    /// Its place on the picture of its surface, across and along. For an eye it is the place in it.
    grain: [f32; 2],
}

/// A point of a finished mesh, as small as the graphics chip takes it.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Corner {
    pub at: [f32; 3],
    pub grain: [f32; 2],
    /// From -1 to 1. The last one only fills up the space.
    pub normal: [i16; 4],
    pub color: [u8; 4],
    /// Bone, how much it shines, and its [`Kind`].
    pub info: [u8; 4],
}

impl From<Point> for Corner {
    fn from(point: Point) -> Self {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let [x, y, z] = point.normal.map(|v| (v * f32::from(i16::MAX)).round() as i16);
        let [r, g, b] = point.color.map(byte);
        Self {
            at: point.at,
            grain: point.grain,
            normal: [x, y, z, 0],
            color: [r, g, b, 255],
            info: [point.bone as u8, byte(point.shine), point.kind as u8, 0],
        }
    }
}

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
    hip: f32,
    shoulder: (f32, f32),
    elbow: f32,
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
    /// Cut to a circle.
    pub round: bool,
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
    fn point(&mut self, at: V3, normal: V3, grain: [f32; 2], stuff: Stuff) -> u32 {
        let [r, g, b, _] = stuff.color.0;
        let Stuff { bone, shine, kind, .. } = stuff;
        self.points.push(Point { at, normal, color: [r, g, b], bone, shine, kind, grain });
        (self.points.len() - 1) as u32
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
                self.points[index(column, row)].grain = [across, place];
            }
        }
    }

    fn ball(&mut self, detail: usize, middle: V3, size: V3, stuff: Stuff) {
        self.sheet((2 * detail, detail), true, stuff, |u, v| {
            let ((su, cu), (sv, cv)) = ((u * TAU).sin_cos(), (v * PI).sin_cos());
            [middle[0] + size[0] * su * sv, middle[1] + size[1] * cv, middle[2] + size[2] * cu * sv]
        });
    }

    /// A round shape around the vertical axis at `x`, `z`. Rings hold the height and both widths.
    fn turned(
        &mut self,
        detail: usize,
        (x, z): (f32, f32),
        rings: &[(f32, f32, f32)],
        stuff: Stuff,
    ) {
        let rows = (rings.len() - 1) * 3;
        self.sheet((2 * detail, rows), true, stuff, |u, v| {
            let place = v * (rings.len() - 1) as f32;
            let index = (place as usize).min(rings.len() - 2);
            let t = place - index as f32;
            let ((y0, w0, d0), (y1, w1, d1)) = (rings[index], rings[index + 1]);
            let (sin, cos) = (u * TAU).sin_cos();
            [x + mix(w0, w1, t) * sin, mix(y0, y1, t), z + mix(d0, d1, t) * cos]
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

const SKULLS: [Skull; 8] = [
    Skull { wide: 1.03, high: 1.0, jaw: 0.96, square: 2.2, cheeks: 0.0 },
    Skull { wide: 0.96, high: 1.06, jaw: 0.86, square: 2.1, cheeks: 0.0 },
    Skull { wide: 1.02, high: 1.02, jaw: 0.62, square: 2.1, cheeks: 0.02 },
    Skull { wide: 1.0, high: 1.0, jaw: 1.0, square: 3.4, cheeks: 0.0 },
    Skull { wide: 1.12, high: 0.94, jaw: 1.02, square: 2.5, cheeks: 0.05 },
    Skull { wide: 0.9, high: 1.14, jaw: 0.94, square: 2.6, cheeks: 0.0 },
    Skull { wide: 1.06, high: 1.0, jaw: 0.44, square: 2.0, cheeks: 0.0 },
    Skull { wide: 0.98, high: 1.03, jaw: 1.12, square: 2.9, cheeks: 0.06 },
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
        _ => {}
    }
}

// Hair --------------------------------------------------------------------------------------------

/// Where hair ends, as an angle down from the top of the head, and how thick it is.
#[derive(Clone, Copy)]
struct Cut {
    front: f32,
    side: f32,
    /// More than 100 hangs down instead of following the head.
    back: f32,
    thick: f32,
    /// Where the hair parts, and how much further it reaches away from there.
    part: f32,
    sweep: f32,
    /// How deep and how many points the fringe has.
    teeth: f32,
    count: f32,
    curls: f32,
}

const CUT: Cut = Cut {
    front: 56.0,
    side: 92.0,
    back: 122.0,
    thick: 0.09,
    part: 0.0,
    sweep: 0.0,
    teeth: 0.0,
    count: 0.0,
    curls: 0.0,
};

const CUTS: [Cut; 23] = [
    // Short, straight fringe, side part, spikes, bowl.
    CUT,
    Cut { front: 69.0, side: 98.0, teeth: 5.0, count: 9.0, thick: 0.11, ..CUT },
    Cut { front: 48.0, part: 0.55, sweep: 19.0, side: 98.0, thick: 0.13, ..CUT },
    Cut { front: 54.0, teeth: 11.0, count: 11.0, thick: 0.1, ..CUT },
    Cut { front: 71.0, side: 97.0, back: 108.0, thick: 0.17, ..CUT },
    // Wavy, bob, long, long with a fringe.
    Cut {
        front: 48.0,
        part: -0.4,
        sweep: 28.0,
        side: 112.0,
        back: 132.0,
        thick: 0.16,
        curls: 0.022,
        ..CUT
    },
    Cut { front: 68.0, side: 146.0, back: 146.0, thick: 0.15, ..CUT },
    Cut { front: 44.0, sweep: 34.0, side: 196.0, back: 200.0, thick: 0.13, ..CUT },
    Cut { front: 69.0, teeth: 3.0, count: 7.0, side: 196.0, back: 200.0, thick: 0.14, ..CUT },
    // Tied up: ponytail, pigtails, two buns, one bun.
    Cut { front: 50.0, part: 0.5, sweep: 16.0, side: 90.0, back: 112.0, thick: 0.08, ..CUT },
    Cut { front: 62.0, teeth: 4.0, count: 7.0, side: 92.0, back: 116.0, thick: 0.09, ..CUT },
    Cut { front: 52.0, sweep: 18.0, side: 91.0, back: 114.0, thick: 0.08, ..CUT },
    Cut { front: 50.0, side: 88.0, back: 112.0, thick: 0.07, ..CUT },
    // Afro, short curls, long curls.
    Cut { front: 55.0, side: 98.0, back: 126.0, thick: 0.46, curls: 0.03, ..CUT },
    Cut { front: 58.0, side: 96.0, back: 124.0, thick: 0.2, curls: 0.05, ..CUT },
    Cut {
        front: 52.0,
        part: 0.3,
        sweep: 22.0,
        side: 170.0,
        back: 178.0,
        thick: 0.24,
        curls: 0.05,
        ..CUT
    },
    // Mohawk, combed back, very short.
    Cut { front: 50.0, side: 84.0, back: 116.0, thick: 0.02, ..CUT },
    Cut { front: 43.0, side: 90.0, back: 126.0, thick: 0.1, ..CUT },
    Cut { front: 53.0, side: 90.0, back: 120.0, thick: 0.02, ..CUT },
    // Braids, a quiff, long waves, swept over one side. The bald head is a number before these.
    Cut { front: 47.0, sweep: 24.0, side: 93.0, back: 120.0, thick: 0.09, ..CUT },
    Cut { front: 45.0, side: 90.0, back: 120.0, thick: 0.05, ..CUT },
    Cut {
        front: 46.0,
        part: -0.45,
        sweep: 34.0,
        side: 184.0,
        back: 192.0,
        thick: 0.18,
        curls: 0.03,
        ..CUT
    },
    Cut { front: 47.0, part: 0.95, sweep: 31.0, side: 108.0, back: 130.0, thick: 0.15, ..CUT },
];
/// The place of the bald head among the choices.
const BALD: u8 = 19;

fn cut_of(design: u8) -> Option<Cut> {
    let place = if design > BALD { design - 1 } else { design };
    CUTS.get(usize::from(place)).copied().filter(|_| design != BALD)
}

/// Steps around the head for its grooves.
const GROOVES: usize = 4096;

/// The locks that hair falls into, from -1 to 1, by where they grow.
fn lock(root: f32) -> f32 {
    (root * 21.0 + 1.2 * (root * 5.0).sin()).sin()
}

impl Cut {
    /// Where a strand grows that passes a place. In front they are combed away from the part.
    fn root(&self, around: f32, down: f32) -> f32 {
        let combed = self.sweep / 17.0
            * smooth(4.0, 60.0, down)
            * smooth(2.4, 1.0, (around - self.part).abs());
        self.part + (around - self.part) / (1.0 + combed)
    }

    /// Where it ends in a direction, in degrees down from the top.
    fn end(&self, around: f32) -> f32 {
        let away = around.abs();
        let off = (around - self.part).abs();
        let teeth = if self.count > 0.0 {
            let t = (around * self.count / 2.0 + 0.25).rem_euclid(1.0);
            self.teeth * (1.0 - (2.0 * t - 1.0).abs())
        } else {
            0.0
        };
        let front = self.front + self.sweep * smooth(0.0, 1.15, off) + teeth;
        let sides = mix(self.side, self.back, smooth(1.7, 2.3, away));
        // Long hair falls in one line, and short hair makes room for the ears.
        let turn =
            if self.side > 130.0 { smooth(0.72, 1.5, away) } else { smooth(0.92, 1.32, away) };
        mix(front, sides, turn)
    }
}

/// Returns what hangs from where, if some of it does.
fn hair(
    mesh: &mut Mesh,
    skull: Skull,
    (design, hat): (u8, u8),
    color: Color,
    skin: Color,
    detail: usize,
) -> Option<V3> {
    let cut = cut_of(design)?;
    let own = color;
    let color = if matches!(design, 16 | 18) { color.mix(skin, 0.35) } else { color };
    let shine = if cut.curls > 0.0 { 0.2 } else { 0.4 };
    let stuff = Stuff { color, bone: HEAD, shine, kind: Kind::Hair };
    let strands = cut.curls == 0.0 && detail > 8 && !matches!(design, 16 | 18);
    let from = mesh.points.len();
    let (press_from, press_to) = wear::press_end(hat);
    // Fine enough for the strands.
    let (columns, rows) = (if strands { 10 } else { 8 } * detail, 2 * detail);
    // What is the same all the way down, because there are many points.
    let ends: Vec<f32> = (0..=columns)
        .map(|column| {
            let around = column as f32 / columns as f32 * TAU - PI;
            let last = cut.end(around);
            if !strands {
                return last;
            }
            // Its lower edge is made of locks that don't all end at one height.
            let root = cut.root(around, last);
            let uneven = if last > 130.0 { 0.4 } else { 1.0 };
            last + uneven * (0.7 * lock(root) + 0.8 * (root * 47.0).sin())
        })
        .collect();
    let grooves: Vec<f32> = (0..if strands { GROOVES } else { 0 })
        .map(|index| {
            let root = index as f32 / GROOVES as f32 * TAU - PI;
            0.010 * lock(root) + 0.005 * (root * 47.0 + 2.0 * (root * 7.0).sin()).sin()
        })
        .collect();
    mesh.sheet((columns, rows), true, stuff, |u, v| {
        let around = u * TAU - PI;
        let last = ends[((u * columns as f32).round() as usize).min(columns)];
        let down = last * v;
        // It gets thin at its edge, but only just before.
        let edge = 1.0 - (1.0 - (1.0 - v) / 0.16).max(0.0).powi(2);
        let curls = cut.curls
            * ((around * 9.0).sin() * (down * 0.16).sin() + (around * 5.0 + down * 0.21).cos());
        let round = if cut.thick > 0.3 {
            1.0 - 0.35 * smooth(0.6, 1.5, 1.6 - around.abs()) * smooth(40.0, 55.0, down)
        } else {
            1.0
        };
        // Fine grooves that follow the hair, and none at the very top where they would meet.
        let groove = if strands {
            let root = cut.root(around, down);
            let place = ((root + PI) / TAU * GROOVES as f32).round() as usize % GROOVES;
            let ends = 1.0 - 0.6 * smooth(last - 16.0, last, down);
            grooves[place] * smooth(8.0, 45.0, down) * ends
        } else {
            0.0
        };
        let full = cut.thick * round + curls;
        // What is on the head presses it flat, down to about the ears.
        let full = mix(full.min(wear::pressed(hat)), full, smooth(press_from, press_to, down));
        let thick = 0.014 + (full + groove) * edge.max(0.0).sqrt();
        let bent = down.min(100.0).to_radians();
        let [x, y, z] = skull.at(around, bent);
        let long = ((x * x + z * z).sqrt()).max(1e-4);
        let (out, up) = (thick * bent.sin(), thick * bent.cos());
        let hang = (down - 100.0).max(0.0) / 100.0;
        // What hangs down comes a little closer to the neck.
        let narrow = 1.0 - 0.12 * hang;
        [
            (x + x / long * out) * narrow,
            y + up - 1.25 * hang,
            (z + z / long * out) * narrow - 0.05 * hang,
        ]
    });
    if strands {
        // The strands run the way that the hair is combed.
        let many = mesh.points[from..].iter().map(|point| point.grain[0]).fold(0.0, f32::max);
        for (index, point) in mesh.points[from..].iter_mut().enumerate() {
            let column = index % (columns + 1);
            let around = column as f32 / columns as f32 * TAU - PI;
            let row = index / (columns + 1);
            let down = ends[column] * row as f32 / rows as f32;
            point.grain[0] = (cut.root(around, down) + PI) / TAU * many;
        }
    }
    // A soft ring of light around the crown, and darker toward the ends.
    mesh.paint(from, |point| {
        let [x, y, z] = point.at;
        let down = (y / (x * x + y * y + z * z).sqrt().max(1e-4)).acos().to_degrees();
        let ring = if strands { (-((down - 47.0) / 10.0).powi(2)).exp() } else { 0.0 };
        let low = smooth(70.0, 150.0, down) + smooth(-0.6, -1.7, y);
        point.color = point.color.map(|v| {
            let v = v * (1.0 - 0.1 * low.min(1.6));
            v + 0.1 * ring * (0.35 + v) * (1.0 - v)
        });
    });
    let mut tail = None;
    let free = Stuff { bone: TAIL, ..stuff };
    let ball = |mesh: &mut Mesh, at: V3, size: V3| mesh.ball(detail, at, size, stuff);
    let high = skull.high;
    match design {
        // Nothing stands up under a hat.
        3 | 11 | 12 | 16 | 21 if wear::flat(hat) => {}
        3 => {
            for (index, (around, down, long)) in [
                (0.0, 24.0, 0.44),
                (-0.9, 34.0, 0.42),
                (0.9, 34.0, 0.42),
                (-1.7, 48.0, 0.4),
                (1.7, 48.0, 0.4),
                (PI, 30.0, 0.42),
                (2.4, 60.0, 0.38),
                (-2.4, 60.0, 0.38),
                (0.45, 6.0, 0.46),
                (PI, 76.0, 0.36),
            ]
            .into_iter()
            .enumerate()
            {
                let down = f32::to_radians(down);
                let [x, y, z] = skull.at(around, down);
                let lean = if index % 2 == 0 { 0.1 } else { -0.08 };
                let to = [
                    x * (1.0 + long) + lean,
                    y + long * (0.55 + 0.5 * down.cos()),
                    z * (1.0 + long) + 0.05,
                ];
                mesh.limb(detail / 2, [x * 0.82, y * 0.82, z * 0.82], to, (0.3, 0.025), stuff);
            }
        }
        9 => {
            ball(mesh, [0.0, 0.62 * high, -1.02], [0.24, 0.22, 0.2]);
            tail = Some([0.0, 0.6 * high, -1.1]);
            mesh.limb(detail, [0.0, 0.6 * high, -1.2], [0.18, -0.72, -1.32], (0.27, 0.1), free);
        }
        10 => {
            tail = Some([0.0, 0.2, -0.18]);
            for side in [-1.0, 1.0] {
                let x = side * (skull.wide + 0.12);
                ball(mesh, [x, 0.22, -0.18], [0.17, 0.17, 0.17]);
                mesh.limb(
                    detail,
                    [x + side * 0.12, 0.1, -0.2],
                    [x + side * 0.24, -0.82, -0.14],
                    (0.24, 0.09),
                    free,
                );
            }
        }
        11 => {
            for side in [-1.0, 1.0] {
                ball(mesh, [side * 0.7, 0.86 * high, -0.1], [0.38, 0.36, 0.36]);
            }
        }
        12 => {
            ball(mesh, [0.0, high + 0.2, -0.18], [0.4, 0.34, 0.4]);
        }
        16 => {
            let crest = Stuff { color: own, ..stuff };
            for step in 0..9 {
                let down = f32::to_radians(-34.0 + 17.0 * step as f32);
                let (sin, cos) = down.sin_cos();
                let from = [0.0, cos * 0.88 * high, -sin * 0.84];
                let to = [0.0, cos * (high + 0.46), -sin * 1.38];
                mesh.limb(detail / 2, from, to, (0.17, 0.05), crest);
            }
        }
        20 => {
            tail = Some([0.0, -0.25, 0.0]);
            for side in [-1.0, 1.0] {
                let x = side * (skull.wide - 0.02);
                let line = [[x, -0.3, 0.0], [x + side * 0.12, -0.8, 0.12], [0.92 * x, -1.35, 0.3]];
                wear::braid(mesh, line, detail, free);
            }
        }
        21 => {
            // One soft wave that rises from the forehead and leans back.
            mesh.sheet((6 * detail, 2 * detail), true, stuff, |u, v| {
                let ((su, cu), (sv, cv)) = ((u * TAU).sin_cos(), (v * PI).sin_cos());
                let (x, y, z) = (su * sv, cv, cu * sv);
                let groove = 1.0 + 0.045 * (x * 15.0 + 2.5 * y).sin() * sv;
                let lean = 0.34 * (y + 1.0);
                [
                    (0.66 - 0.1 * y) * x * groove + 0.12 * (y + 0.4),
                    0.88 * high + 0.4 * y * groove + 0.1 * x,
                    0.52 + 0.4 * z * groove - lean,
                ]
            });
        }
        _ => {}
    }
    tail
}

fn beard(
    mesh: &mut Mesh,
    skull: Skull,
    design: u8,
    mouth: f32,
    color: Color,
    skin: Color,
    detail: usize,
) {
    let color = if design == 7 { color.mix(skin, 0.62) } else { color };
    // A shell over the jaw: where it starts beside the mouth and at the ears, and how thick it is.
    let shell = match design {
        4 => Some((-0.24, 0.13, 1.42)),
        5 => Some((-0.24, 0.05, 1.42)),
        6 => Some((-0.24, 0.3, 1.42)),
        7 => Some((-0.24, 0.012, 1.42)),
        3 => Some((-0.24, 0.1, 0.34)),
        _ => None,
    };
    if let Some((under, thick, wide)) = shell {
        let stuff = Stuff { color, bone: HEAD, shine: 0.1, kind: Kind::Hair };
        mesh.sheet((3 * detail, detail), false, stuff, |u, v| {
            let around = (2.0 * u - 1.0) * wide;
            let side = smooth(0.42, 1.25, around.abs());
            let top = mix(mouth + under, 0.05, side).max(-0.93 * skull.high) / skull.high;
            let from = top.clamp(-1.0, 1.0).acos();
            let down = mix(from, PI - 0.02, v);
            let [x, y, z] = skull.at(around, down);
            let edge = (v / 0.2).min(1.0) * ((1.0 - (2.0 * u - 1.0).abs()) / 0.12).min(1.0);
            let puff = 0.01 + thick * edge.max(0.0).sqrt();
            let (sin, cos) = down.sin_cos();
            let long = (x * x + z * z).sqrt().max(1e-4);
            [x + x / long * puff * sin, y + puff * cos * 1.5, z + z / long * puff * sin]
        });
    }
    if matches!(design, 1 | 2 | 4 | 5 | 6 | 7) {
        // Two halves under the nose.
        let y = mouth + 0.17;
        for side in [-1.0, 1.0] {
            let mut put = |from: P, to: P, wide: P| {
                let place = |(x, y): P| [side * x, y, skull.front(x, y) + 0.015];
                mesh.limb(
                    detail / 2 + 2,
                    place(from),
                    place(to),
                    wide,
                    Stuff { color, bone: HEAD, shine: 0.1, kind: Kind::Hair },
                );
            };
            match design {
                1 | 4 | 6 => put((0.05, y), (0.27, y - 0.06), (0.075, 0.035)),
                2 => {
                    put((0.05, y), (0.27, y - 0.05), (0.06, 0.045));
                    put((0.27, y - 0.05), (0.42, y + 0.1), (0.045, 0.012));
                }
                5 => put((0.04, y), (0.27, y - 0.05), (0.04, 0.02)),
                _ => {}
            }
        }
    }
}

fn glasses(mesh: &mut Mesh, skull: Skull, design: u8, (gap, y): P, color: Color, detail: usize) {
    if design == 0 {
        return;
    }
    let stuff = Stuff { color, bone: HEAD, shine: 0.9, kind: Kind::Smooth };
    let ahead = skull.front(gap * 0.6, y) + 0.12;
    // Half the size of a lens, how square it is, whether it is dark, and whether it has a frame below.
    let ((wide, high), square, dark, whole) = match design {
        1 => ((0.29, 0.29), 2.0, false, true),
        2 => ((0.3, 0.23), 5.0, false, true),
        3 => ((0.34, 0.25), 3.2, true, true),
        4 => ((0.23, 0.23), 2.0, true, true),
        5 => ((0.3, 0.2), 3.0, false, false),
        6 => ((0.36, 0.34), 2.6, false, true),
        _ => ((0.32, 0.27), 2.0, false, true),
    };
    let gap = gap.max(wide + 0.045);
    let edge = |angle: f32| {
        let (sin, cos) = angle.sin_cos();
        if design == 7 {
            // Six sides.
            let side = (angle / TAU * 6.0).rem_euclid(1.0) - 0.5;
            let reach = 0.866 / (side * TAU / 6.0).cos();
            return (cos * reach * wide, sin * reach * wide * 0.94);
        }
        let reach = (cos.abs().powf(square) + sin.abs().powf(square)).powf(-1.0 / square);
        (cos * reach * wide, sin * reach * high)
    };
    let tube = if design == 6 { 0.045 } else { 0.028 };
    // The lenses follow the face a little.
    let depth = |x: f32| ahead - 0.16 * x * x;
    let around = if design == 7 { 48 } else { 6 * detail };
    for side in [-1.0, 1.0] {
        let place = |angle: f32, reach: f32| {
            let (x, up) = edge(angle);
            let x = side * gap + x * reach;
            [x, y + up * reach, depth(x)]
        };
        if dark {
            let lens = Stuff { color: Color::hex(0x20242c), ..stuff };
            mesh.sheet((around, 3), true, lens, |u, v| place(u * TAU, v));
        }
        let (from, span) = if whole { (0.0, TAU) } else { (-0.12, PI + 0.24) };
        mesh.sheet((around, 6), whole, stuff, |u, v| {
            let angle = from + u * span;
            let (sin, cos) = (v * TAU).sin_cos();
            let [x, up, z] = place(angle, 1.0 + cos * tube / wide);
            [x, up, z + sin * tube]
        });
        let hinge = side * (gap + wide);
        let ear = [side * (skull.wide + 0.02), y + 0.04, -0.05];
        mesh.limb(4, [hinge, y + 0.05, depth(hinge)], ear, (tube, tube), stuff);
    }
    let inner = gap - wide;
    mesh.limb(
        4,
        [-inner, y + 0.03, depth(inner)],
        [inner, y + 0.03, depth(inner)],
        (tube, tube),
        stuff,
    );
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
        let cut = cut_of(look[HAIR]);
        mesh.paint(0, |point| {
            let around = point.at[0].atan2(point.at[2]);
            let edge = cut.map_or(0.0, |cut| cut.end(around).min(100.0));
            wear::complexion(point, skull, edge);
        });
        for side in [-1.0, 1.0] {
            // Under long hair there is less room.
            let out = if cut.is_some_and(|cut| cut.side > 130.0) { 0.07 } else { 0.12 };
            let x = side * skull.wide;
            mesh.ball(detail / 2 + 2, [x, -0.06, -0.06], [out, 0.21, 0.14], head);
            let inside = Stuff { color: skin.mix(Color::hex(0x8a2f24), 0.22), shine: 0.0, ..head };
            mesh.ball(
                detail / 2 + 2,
                [x + side * 0.29 * out, -0.05, -0.01],
                [0.71 * out, 0.13, 0.11],
                inside,
            );
        }

        let eyes = -0.02 + 0.14 * step(look, EYE_HEIGHT);
        let gap = 0.36 + 0.11 * step(look, EYE_GAP);
        let lips = -0.55 + 0.13 * step(look, MOUTH_HEIGHT);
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
        (pen.middle, pen.size) = ((0.0, lips), 0.27 * size);
        pen.bone = MOUTHS;
        mouth(&mut pen, look[MOUTH], color(MOUTH_COLOR, &LIPS));
        (pen.bone, pen.layer) = (SMILE, LAYER);
        mouth(&mut pen, 1, color(MOUTH_COLOR, &LIPS));
        for side in [-1.0, 1.0] {
            (pen.side, pen.layer, pen.bone) = (side, LAYER, LIDS);
            (pen.middle, pen.size) =
                ((side * gap, eyes), 0.165 * (1.0 + 0.42 * step(look, EYE_SIZE)));
            eye(&mut pen, look[EYES], color(EYE_COLOR, &IRISES), skin);
            (pen.bone, pen.layer) = (GLAD, LAYER);
            eye(&mut pen, 4, INK, skin);
            pen.bone = FOREHEAD;
            pen.layer = 6.0 * LAYER;
            let place = 0.33 + 0.13 * step(look, BROW_HEIGHT);
            pen.middle = (side * (0.36 + 0.11 * step(look, BROW_GAP)), place);
            pen.size = 0.21 * (1.0 + 0.4 * step(look, BROW_SIZE));
            pen.kind = Kind::Hair;
            brow(&mut pen, look[BROWS], hairy.mix(Color::BLACK, 0.18));
            pen.kind = Kind::Paint;
        }
        let place = -0.24 + 0.12 * step(look, NOSE_HEIGHT);
        nose(
            &mut mesh,
            skull,
            look[NOSE],
            1.0 + 0.45 * step(look, NOSE_SIZE),
            place,
            skin,
            detail / 2 + 2,
        );
        beard(&mut mesh, skull, look[BEARD], lips, hairy, skin, detail);
        let tail = hair(&mut mesh, skull, (look[HAIR], look[HAT]), hairy, skin, detail);
        wear::hat(&mut mesh, skull, look, cut.map_or(0.0, |cut| cut.thick), detail);
        glasses(
            &mut mesh,
            skull,
            look[GLASSES],
            (gap, eyes),
            color(GLASSES_COLOR, &FRAMES),
            detail,
        );

        // The body, from the feet at 0 up to the neck.
        let frame = wear::body(&mut mesh, look, detail);
        let slope = |y: f32| (skull.front(0.0, y + 0.03) - skull.front(0.0, y - 0.03)) / 0.06;
        Self {
            points: mesh.points.into_iter().map(Corner::from).collect(),
            triangles: mesh.triangles.into_boxed_slice().into(),
            neck: frame.top + 0.92 * skull.high,
            eyes,
            mouth: lips,
            slopes: [slope(eyes), slope(lips)],
            brows: skull.front(gap, 0.33),
            hip: frame.hip,
            shoulder: frame.shoulder,
            elbow: frame.elbow,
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

pub const STANCES: [(&str, Stance); 12] = [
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
];

/// What is behind the character in the profile picture.
pub const BACKDROPS: [u32; 8] =
    [0x35c6d6, 0x4f9df5, 0x9a80f5, 0xf2699a, 0xffb040, 0x74c55c, 0xe9f3f6, 0x26364d];

impl Stance {
    /// On the way from one to another.
    pub fn toward(&self, to: &Self, t: f32) -> Self {
        let both = |from: [[f32; 2]; 2], to: [[f32; 2]; 2]| -> [[f32; 2]; 2] {
            std::array::from_fn(|i| std::array::from_fn(|j| mix(from[i][j], to[i][j], t)))
        };
        Self {
            arms: both(self.arms, to.arms),
            elbows: both(self.elbows, to.elbows),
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

/// What a finger is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Head,
    Belly,
    Hand,
    Feet,
}

/// The part of a standing character that is under a finger, when it shows in `area`.
pub fn part_at(look: &Look, area: Rect, close: f32, (x, y): (f32, f32)) -> Option<Part> {
    let look = sane(look);
    let (tall, wide) = (1.0 + 0.2 * step(&look, HEIGHT), 1.0 + 0.3 * step(&look, BUILD));
    let skull = SKULLS[usize::from(look[FACE])];
    let neck = 1.98 * tall + 0.92 * skull.high;
    let (high, middle) = framed(area.w / area.h.max(1.0), close, neck);
    let unit = high / area.h.max(1.0);
    let (cx, cy) = area.center();
    let (away, up) = (((x - cx) * unit).abs(), middle - (y - cy) * unit);
    // Fingers are thick, so there is some room around everything.
    if up > neck + skull.high + 0.7 || up < -0.35 {
        None
    } else if up > 1.98 * tall {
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
    let Pose { yaw, blink, sway, breath, lean, hop, squash, swing, close, fade, stance, round } =
        pose;
    let stretch = |x: f32, y: f32| {
        let mut m = Mat4::IDENTITY;
        (m.0[0], m.0[5], m.0[10]) = (x, y, x);
        m
    };
    let face = stance.face;
    let legs = Mat4::translate(0.0, hop + stance.lively[2] * (0.5 + 0.5 * sway), 0.0)
        * Mat4::rotate_y(yaw + stance.yaw)
        * stretch(1.0 + 0.4 * squash, 1.0 - squash);
    // The hips move to one side and the chest stays above the feet.
    let body = legs
        * around([0.0, model.hip, 0.0], Mat4::rotate_z(-0.045 * lean))
        * around([0.0, model.hip, 0.0], stretch(1.0 + 0.006 * breath, 1.0 + 0.008 * breath));
    let [side, down, turn] = stance.head;
    let head = body
        * Mat4::translate(0.0, model.neck, 0.0)
        * Mat4::rotate_z(side + (0.02 + stance.lively[1]) * sway.mul_add(0.7, 0.3 * breath))
        * Mat4::rotate_z(0.05 * lean)
        * Mat4::rotate_y(turn)
        * Mat4::rotate_x(down);
    let glad = (2.0 * face.glad - 1.0).max(0.0);
    let open = (1.0 - 0.9 * blink.max(stance.lids)) * (1.0 - 2.0 * face.glad).max(0.0);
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
        let arm = body
            * Mat4::translate(side * model.shoulder.0, model.shoulder.1, 0.0)
            * Mat4::rotate_z(side * (out + 0.03 * breath + 0.35 * moved))
            * Mat4::rotate_x(-ahead);
        let fore = arm
            * Mat4::translate(0.0, -model.elbow, 0.0)
            * Mat4::rotate_z(side * (bent + moved))
            * Mat4::rotate_x(-reach);
        [arm, fore]
    };
    let [[left_arm, left_fore], [right_arm, right_fore]] = [arm(0), arm(1)];
    let tail = head * around(model.tail, Mat4::rotate_x(swing[0]) * Mat4::rotate_z(swing[1]));
    // The eye is far away, so the face stays round.
    let far = 22.0;
    let aspect = area.w / area.h.max(1.0);
    let (high, middle) = framed(aspect, close, model.neck);
    let fov = 2.0 * (high / 2.0 / far).atan();
    let view = Mat4::perspective(fov, aspect, far - 6.0, far + 6.0)
        * Mat4::translate(0.0, 0.0, -far)
        * Mat4::rotate_x(0.05)
        * Mat4::translate(0.0, -middle, 0.0);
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
    ] {
        bones[bone] = at;
    }
    // Close to the face the shadows can be as fine as the face is large.
    let near = close.min(1.0);
    let lamp = lamp(mix(2.35, model.neck, near), mix(3.0, 2.0, near));
    Figure { model: model.clone(), area, bones, view, lamp, fade: fade * area.h, round }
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
                        let long: f32 =
                            point.normal.iter().map(|v| (f32::from(*v) / 32767.0).powi(2)).sum();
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
                    (look[HAIR], look[OUTFIT], look[HAT]) = (hair, hair % 8, hair % 12);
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

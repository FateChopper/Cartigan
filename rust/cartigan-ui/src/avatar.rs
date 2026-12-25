//! The player's character: a big round head with a simple face on a small body, in the spirit of
//! the ones people made on the Wii. Every shape here is our own and is built from formulas, so any
//! mix of choices gives a whole character. The renderer keeps the meshes and only moves them.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use crate::geometry::{Mat4, Rect};
use crate::theme::Color;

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
pub const PARTS: usize = 27;

/// One choice for every part. Sizes and places go from 0 to 6, with 3 in the middle.
pub type Look = [u8; PARTS];

const STEPS: u8 = 7;
/// How many choices every part has.
pub const COUNTS: Look = [
    12, STEPS, STEPS, 8, 8, 20, 8, 12, STEPS, STEPS, STEPS, 12, 6, STEPS, STEPS, STEPS, 8, STEPS,
    STEPS, 12, 4, STEPS, STEPS, 8, 6, 8, 8,
];
/// The character before anything is chosen.
pub const START: Look =
    [5, 3, 3, 0, 1, 2, 1, 0, 3, 3, 3, 1, 0, 3, 3, 3, 0, 3, 3, 0, 0, 3, 3, 0, 0, 0, 0];

pub const SHIRTS: [u32; 12] = [
    0xe0393e, 0xf0822e, 0xf7cf3c, 0x94cf3f, 0x219a58, 0x2f62cf, 0x47b7ea, 0xf27ba6, 0x8450c4,
    0x7d5237, 0xf3f5f6, 0x31363f,
];
pub const SKINS: [u32; 8] =
    [0xffe1c9, 0xfbcfa6, 0xf0b684, 0xdc9a66, 0xb97747, 0x8f5834, 0x653a24, 0xf6c3b5];
pub const HAIRS: [u32; 8] =
    [0x2a2530, 0x5b3826, 0x8d5732, 0xc4884a, 0xf0cd74, 0xb0b5bd, 0xc24a34, 0x3b72c4];
pub const IRISES: [u32; 6] = [0x37231c, 0x7a4a26, 0x3c8a4c, 0x3a7fd0, 0x7d8894, 0x8a57c4];
pub const LIPS: [u32; 4] = [0xc4574a, 0xe0768a, 0xa5333f, 0x8e5641];
pub const FRAMES: [u32; 6] = [0x26282e, 0x8a5430, 0xd33b41, 0x2f66c9, 0xe2b13f, 0xe9edf0];

/// A page of the maker.
pub struct Tab {
    pub name: &'static str,
    /// The part whose choices are shown as faces.
    pub part: Option<usize>,
    /// The part that is a color, with the colors.
    pub tint: Option<(usize, &'static [u32])>,
    /// Parts that go up and down a step.
    pub steps: &'static [(usize, &'static str)],
    /// The upper screen moves close to the face.
    pub close: bool,
}

/// The last page of the maker, for the picture and not for the character.
pub const PORTRAIT: usize = 11;

pub const TABS: [Tab; 12] = [
    Tab { name: "Your character", part: None, tint: None, steps: &[], close: false },
    Tab {
        name: "Body",
        part: None,
        tint: Some((SHIRT, &SHIRTS)),
        steps: &[(HEIGHT, "Height"), (BUILD, "Build")],
        close: false,
    },
    Tab { name: "Face", part: Some(FACE), tint: Some((SKIN, &SKINS)), steps: &[], close: true },
    Tab {
        name: "Hair",
        part: Some(HAIR),
        tint: Some((HAIR_COLOR, &HAIRS)),
        steps: &[],
        close: true,
    },
    Tab {
        name: "Eyebrows",
        part: Some(BROWS),
        tint: None,
        steps: &[(BROW_SIZE, "Size"), (BROW_HEIGHT, "Height"), (BROW_GAP, "Space")],
        close: true,
    },
    Tab {
        name: "Eyes",
        part: Some(EYES),
        tint: Some((EYE_COLOR, &IRISES)),
        steps: &[(EYE_SIZE, "Size"), (EYE_HEIGHT, "Height"), (EYE_GAP, "Space")],
        close: true,
    },
    Tab {
        name: "Nose",
        part: Some(NOSE),
        tint: None,
        steps: &[(NOSE_SIZE, "Size"), (NOSE_HEIGHT, "Height")],
        close: true,
    },
    Tab {
        name: "Mouth",
        part: Some(MOUTH),
        tint: Some((MOUTH_COLOR, &LIPS)),
        steps: &[(MOUTH_SIZE, "Size"), (MOUTH_HEIGHT, "Height")],
        close: true,
    },
    Tab {
        name: "Glasses",
        part: Some(GLASSES),
        tint: Some((GLASSES_COLOR, &FRAMES)),
        steps: &[],
        close: true,
    },
    Tab { name: "Beard", part: Some(BEARD), tint: None, steps: &[], close: true },
    Tab { name: "Marks", part: Some(MARKS), tint: None, steps: &[], close: true },
    Tab { name: "Profile picture", part: None, tint: None, steps: &[], close: false },
];

/// Makes a saved look safe, whatever is in it.
pub fn sane(saved: &[u8]) -> Look {
    std::array::from_fn(|part| {
        saved.get(part).copied().filter(|v| *v < COUNTS[part]).unwrap_or(START[part])
    })
}

// Meshes ------------------------------------------------------------------------------------------

/// The parts that move by themselves.
pub const BONES: usize = 5;
const BODY: usize = 0;
const HEAD: usize = 1;
const LIDS: usize = 2;
const ARMS: [usize; 2] = [3, 4];

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Point {
    pub at: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
    /// Bone, and how much it shines.
    pub info: [f32; 2],
}

/// A finished character, ready to be moved around.
#[derive(Debug)]
pub struct Model {
    pub points: Vec<Point>,
    pub triangles: Vec<u16>,
    /// Where the head sits on the body, and the height of the eyes in the head.
    neck: f32,
    eyes: f32,
    shoulder: (f32, f32),
}

/// A character in a part of the screen.
#[derive(Debug, Clone)]
pub struct Figure {
    pub model: Arc<Model>,
    /// Where it shows, in pixels.
    pub area: Rect,
    pub bones: [Mat4; BONES],
    pub view: Mat4,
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

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// What a piece is made of.
#[derive(Clone, Copy)]
struct Stuff {
    color: Color,
    bone: usize,
    shine: f32,
}

#[derive(Default)]
struct Mesh {
    points: Vec<Point>,
    triangles: Vec<u16>,
}

impl Mesh {
    fn point(&mut self, at: V3, normal: V3, stuff: Stuff) -> u16 {
        let [r, g, b, _] = stuff.color.0;
        let info = [stuff.bone as f32, stuff.shine];
        self.points.push(Point { at, normal, color: [r, g, b], info });
        (self.points.len() - 1) as u16
    }

    /// A surface from a formula. `across` goes from 0 to 1 and meets itself again if it is `round`.
    /// The renderer turns every normal toward the eye, so their side doesn't matter.
    fn sheet(
        &mut self,
        (columns, rows): (usize, usize),
        round: bool,
        stuff: Stuff,
        at: impl Fn(f32, f32) -> V3,
    ) {
        let start = self.points.len();
        let wide = if round { columns } else { columns + 1 };
        for row in 0..=rows {
            for column in 0..wide {
                let place = at(column as f32 / columns as f32, row as f32 / rows as f32);
                self.point(place, [0.0; 3], stuff);
            }
        }
        let index = |column: usize, row: usize| start + row * wide + column % wide;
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
                        self.triangles.push(corner as u16);
                    }
                }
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
        self.points[start..].iter_mut().for_each(|p| p.normal = unit(p.normal));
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
        self.sheet((2 * detail, 10), true, stuff, |u, v| {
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
}

const LAYER: f32 = 0.0045;

impl Pen<'_> {
    fn dot(&mut self, (x, y): P, color: Color, shine: f32) -> u16 {
        let (sin, cos) = self.tilt.sin_cos();
        let (x, y) = (x * cos - y * sin, x * sin + y * cos);
        let x = self.middle.0 + x * self.size * self.side;
        let y = self.middle.1 + y * self.size;
        let normal = self.skull.normal(x, y);
        let mut at = [x, y, self.skull.front(x, y)];
        (0..3).for_each(|i| at[i] += normal[i] * self.layer);
        self.mesh.point(at, normal, Stuff { color, bone: self.bone, shine })
    }

    fn next(&mut self) {
        self.layer += LAYER;
    }

    fn oval(&mut self, (x, y): P, (rx, ry): P, color: Color, shine: f32) {
        let around = 2 * self.detail;
        let middle = self.dot((x, y), color, shine);
        for ring in 1..=2 {
            for step in 0..around {
                let (sin, cos) = (step as f32 / around as f32 * TAU).sin_cos();
                let share = ring as f32 / 2.0;
                self.dot((x + rx * cos * share, y + ry * sin * share), color, shine);
            }
        }
        let count = around as u16;
        for step in 0..count {
            let (a, b) = (middle + 1 + step, middle + 1 + (step + 1) % count);
            self.mesh.triangles.extend([middle, a, b, a, a + count, b, b, a + count, b + count]);
        }
        self.next();
    }

    /// The area between two bends that share their ends.
    fn lens(&mut self, from: P, upper: P, to: P, lower: P, color: Color) {
        let columns = 2 * self.detail as u16;
        let rows = 3u16;
        let start = self.mesh.points.len() as u16;
        for column in 0..=columns {
            let t = f32::from(column) / f32::from(columns);
            let (a, b) = (bend(from, upper, to, t), bend(from, lower, to, t));
            for row in 0..=rows {
                let s = f32::from(row) / f32::from(rows);
                self.dot((mix(a.0, b.0, s), mix(a.1, b.1, s)), color, 0.0);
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
        let steps = 2 * self.detail as u16;
        let caps = 5u16;
        let rows = steps + 2 * caps;
        let start = self.mesh.points.len() as u16;
        for row in 0..=rows {
            // Rows before and after the line itself round off its ends.
            let along = (f32::from(row) - f32::from(caps)) / f32::from(steps);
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
                    f32::from(caps - row) / f32::from(caps)
                } else if row > steps + caps {
                    f32::from(row - steps - caps) / f32::from(caps)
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
                self.dot(place, color, 0.0);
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
    let shine = |pen: &mut Pen, x: f32, y: f32, r: f32| pen.oval((x, y), (r, r), LIGHT, 0.0);
    match design {
        0 => {
            pen.oval((0.0, 0.0), (0.4, 0.62), INK, 0.4);
            shine(pen, -0.1, 0.24, 0.13);
        }
        1 => {
            pen.oval((0.0, 0.0), (0.46, 0.94), INK, 0.4);
            pen.oval((0.0, -0.28), (0.33, 0.52), iris, 0.0);
            shine(pen, -0.12, 0.42, 0.17);
        }
        2 | 7 => {
            pen.oval((0.0, 0.0), (0.86, 1.0), LIGHT, 0.0);
            pen.oval((-0.05, -0.04), (0.56, 0.74), iris, 0.0);
            pen.oval((-0.05, -0.04), (0.3, 0.42), INK, 0.0);
            shine(pen, -0.22, 0.3, 0.17);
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
            pen.lens((-1.0, -0.12), (-0.1, 1.15), (1.05, 0.22), (0.1, -1.1), LIGHT);
            pen.oval((0.02, 0.03), (0.42, 0.48), iris, 0.0);
            pen.oval((0.02, 0.03), (0.22, 0.27), INK, 0.0);
            shine(pen, -0.12, 0.18, 0.12);
            pen.line((-1.0, -0.12), (-0.1, 1.15), (1.1, 0.24), (0.14, 0.24), INK);
        }
        4 => pen.line((-0.8, -0.3), (0.0, 1.15), (0.8, -0.3), (0.26, 0.26), INK),
        5 => {
            pen.oval((0.0, -0.08), (0.84, 0.72), LIGHT, 0.0);
            pen.oval((0.0, -0.14), (0.46, 0.6), iris, 0.0);
            pen.oval((0.0, -0.16), (0.24, 0.32), INK, 0.0);
            // The lid is a piece of the face again.
            pen.lens((-1.0, 0.06), (0.0, 1.9), (1.0, 0.06), (0.0, 0.06), skin);
            pen.line((-0.94, 0.05), (0.0, 0.12), (0.98, 0.02), (0.22, 0.26), INK);
        }
        6 => pen.line((-0.72, 0.0), (0.0, 0.05), (0.72, 0.0), (0.26, 0.26), INK),
        8 => {
            pen.oval((0.0, -0.05), (0.86, 0.82), LIGHT, 0.0);
            pen.oval((-0.08, -0.12), (0.44, 0.54), iris, 0.0);
            pen.oval((-0.08, -0.12), (0.23, 0.3), INK, 0.0);
            pen.lens((-1.1, 0.04), (-0.2, 1.7), (1.0, 0.72), (0.0, 0.36), skin);
            pen.line((-1.0, 0.02), (0.0, 0.34), (0.98, 0.68), (0.28, 0.2), INK);
        }
        9 => {
            pen.oval((0.0, -0.04), (0.8, 0.84), LIGHT, 0.0);
            pen.oval((0.0, 0.0), (0.46, 0.6), iris, 0.0);
            pen.oval((0.0, 0.0), (0.25, 0.34), INK, 0.0);
            shine(pen, -0.14, 0.2, 0.15);
            pen.lens((-0.95, 0.72), (0.2, 1.7), (1.1, 0.0), (0.0, 0.42), skin);
            pen.line((-0.9, 0.7), (0.0, 0.42), (1.0, 0.02), (0.18, 0.26), INK);
        }
        10 => {
            pen.oval((0.0, 0.0), (0.94, 0.94), INK, 0.0);
            pen.oval((0.0, 0.0), (0.78, 0.78), LIGHT, 0.0);
            pen.oval((0.0, 0.0), (0.27, 0.27), INK, 0.0);
        }
        _ => {
            pen.oval((0.0, 0.0), (0.8, 1.1), INK, 0.0);
            pen.oval((0.0, -0.2), (0.66, 0.82), iris, 0.0);
            pen.oval((0.0, -0.02), (0.32, 0.46), INK, 0.0);
            shine(pen, -0.26, 0.48, 0.27);
            shine(pen, 0.26, -0.44, 0.15);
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
            Stuff { color, bone: HEAD, shine: 0.25 },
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

const CUTS: [Cut; 19] = [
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
];

fn hair(mesh: &mut Mesh, skull: Skull, design: u8, color: Color, skin: Color, detail: usize) {
    let Some(cut) = CUTS.get(usize::from(design)).copied() else { return };
    let own = color;
    let color = if matches!(design, 16 | 18) { color.mix(skin, 0.35) } else { color };
    let stuff = Stuff { color, bone: HEAD, shine: if cut.curls > 0.0 { 0.12 } else { 0.4 } };
    let end = |around: f32| {
        let away = around.abs();
        let off = (around - cut.part).abs();
        let teeth = if cut.count > 0.0 {
            let t = (around * cut.count / 2.0 + 0.25).rem_euclid(1.0);
            cut.teeth * (1.0 - (2.0 * t - 1.0).abs())
        } else {
            0.0
        };
        let front = cut.front + cut.sweep * smooth(0.0, 1.15, off) + teeth;
        let sides = mix(cut.side, cut.back, smooth(1.7, 2.3, away));
        mix(front, sides, smooth(0.92, 1.32, away))
    };
    mesh.sheet((6 * detail, 2 * detail), true, stuff, |u, v| {
        let around = u * TAU - PI;
        let last = end(around);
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
        let thick = 0.014 + (cut.thick * round + curls) * edge.max(0.0).sqrt();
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
    let ball = |mesh: &mut Mesh, at: V3, size: V3| mesh.ball(detail, at, size, stuff);
    let high = skull.high;
    match design {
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
            mesh.limb(detail, [0.0, 0.6 * high, -1.2], [0.18, -0.72, -1.32], (0.27, 0.1), stuff);
        }
        10 => {
            for side in [-1.0, 1.0] {
                let x = side * (skull.wide + 0.12);
                ball(mesh, [x, 0.22, -0.18], [0.17, 0.17, 0.17]);
                mesh.limb(
                    detail,
                    [x + side * 0.12, 0.1, -0.2],
                    [x + side * 0.24, -0.82, -0.14],
                    (0.24, 0.09),
                    stuff,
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
        _ => {}
    }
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
        let stuff = Stuff { color, bone: HEAD, shine: 0.1 };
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
                    Stuff { color, bone: HEAD, shine: 0.1 },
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
    let stuff = Stuff { color, bone: HEAD, shine: 0.9 };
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
            let lens = Stuff { color: Color::hex(0x20242c), bone: HEAD, shine: 1.0 };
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
        let detail = if large { 16 } else { 8 };
        let color = |part: usize, colors: &[u32]| Color::hex(colors[usize::from(look[part])]);
        let mut mesh = Mesh::default();
        let skull = SKULLS[usize::from(look[FACE])];
        let skin = color(SKIN, &SKINS);
        let hairy = color(HAIR_COLOR, &HAIRS);
        let head = Stuff { color: skin, bone: HEAD, shine: 0.22 };
        mesh.sheet((3 * detail, 2 * detail), true, head, |u, v| skull.at(u * TAU, v * PI));
        for side in [-1.0, 1.0] {
            let x = side * (skull.wide + 0.0);
            mesh.ball(detail / 2 + 2, [x, -0.06, -0.06], [0.12, 0.21, 0.14], head);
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
        };
        marks(&mut pen, look[MARKS]);
        let size = 1.0 + 0.4 * step(look, MOUTH_SIZE);
        (pen.middle, pen.size) = ((0.0, lips), 0.27 * size);
        mouth(&mut pen, look[MOUTH], color(MOUTH_COLOR, &LIPS));
        for side in [-1.0, 1.0] {
            (pen.side, pen.layer, pen.bone) = (side, LAYER, LIDS);
            (pen.middle, pen.size) =
                ((side * gap, eyes), 0.165 * (1.0 + 0.42 * step(look, EYE_SIZE)));
            eye(&mut pen, look[EYES], color(EYE_COLOR, &IRISES), skin);
            pen.bone = HEAD;
            pen.layer = 6.0 * LAYER;
            let place = 0.33 + 0.13 * step(look, BROW_HEIGHT);
            pen.middle = (side * (0.36 + 0.11 * step(look, BROW_GAP)), place);
            pen.size = 0.21 * (1.0 + 0.4 * step(look, BROW_SIZE));
            brow(&mut pen, look[BROWS], hairy.mix(Color::BLACK, 0.18));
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
        hair(&mut mesh, skull, look[HAIR], hairy, skin, detail);
        glasses(
            &mut mesh,
            skull,
            look[GLASSES],
            (gap, eyes),
            color(GLASSES_COLOR, &FRAMES),
            detail,
        );

        // The body, from the feet at 0 up to the neck.
        let tall = 1.0 + 0.2 * step(look, HEIGHT);
        let wide = 1.0 + 0.3 * step(look, BUILD);
        let shirt = Stuff { color: color(SHIRT, &SHIRTS), bone: BODY, shine: 0.2 };
        let trousers = Stuff { color: Color::hex(0x4a5160), bone: BODY, shine: 0.05 };
        let hip = 0.82 * tall;
        let top = 1.98 * tall;
        let limb = 0.17 * (0.5 + 0.5 * wide);
        for side in [-1.0, 1.0] {
            let x = side * 0.23 * wide;
            mesh.turned(
                detail,
                (x, 0.0),
                &[
                    (hip + 0.12, 0.24 * wide, 0.24 * wide),
                    (0.4 * tall, 0.2 * wide, 0.2 * wide),
                    (0.1, 0.19 * wide, 0.19 * wide),
                ],
                trousers,
            );
            let shoe = Stuff { color: Color::hex(0x2c3038), bone: BODY, shine: 0.4 };
            mesh.ball(detail / 2 + 3, [x, 0.1, 0.1], [0.2 * wide, 0.13, 0.3], shoe);
        }
        mesh.turned(
            detail,
            (0.0, 0.0),
            &[
                (hip - 0.08, 0.0, 0.0),
                (hip - 0.08, 0.44 * wide, 0.33 * wide),
                (hip + 0.02, 0.52 * wide, 0.39 * wide),
                (mix(hip, top, 0.4), 0.5 * wide, 0.38 * wide),
                (mix(hip, top, 0.75), 0.41 * wide, 0.33 * wide),
                (mix(hip, top, 0.95), 0.29 * wide, 0.26 * wide),
                (top + 0.08, 0.16, 0.16),
                (top + 0.12, 0.0, 0.0),
            ],
            shirt,
        );
        let shoulder = (0.33 * wide, mix(hip, top, 0.82));
        for (bone, side) in ARMS.into_iter().zip([-1.0, 1.0]) {
            // An arm hangs down from its shoulder, which is its 0.
            let reach = -0.74 * tall;
            let sleeve = Stuff { bone, ..shirt };
            mesh.limb(
                detail / 2 + 2,
                [0.0; 3],
                [side * 0.05, reach, 0.0],
                (limb, 0.8 * limb),
                sleeve,
            );
            let hand = Stuff { bone, ..head };
            mesh.ball(detail / 2 + 2, [side * 0.06, reach - 0.13, 0.0], [0.17, 0.18, 0.17], hand);
        }
        debug_assert!(mesh.points.len() < usize::from(u16::MAX));
        Self {
            points: mesh.points,
            triangles: mesh.triangles,
            neck: top + 0.92 * skull.high,
            eyes,
            shoulder,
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

/// How the character holds itself in the profile picture. Angles are in radians.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stance {
    /// Each arm away from the body, and to the front.
    pub arms: [[f32; 2]; 2],
    /// The head to its side, down, and around.
    pub head: [f32; 3],
    pub yaw: f32,
    /// How far the eyes are closed.
    pub lids: f32,
    /// Moves of a hand, the head and the whole character while it holds the pose.
    pub lively: [f32; 3],
}

const LAX: [f32; 2] = [0.3, 0.0];

pub const STANCES: [(&str, Stance); 9] = [
    (
        "Relaxed",
        Stance { arms: [LAX, LAX], head: [0.0; 3], yaw: 0.0, lids: 0.0, lively: [0.0, 0.02, 0.0] },
    ),
    (
        "Hello",
        Stance {
            arms: [LAX, [2.45, 0.1]],
            head: [0.12, 0.0, 0.0],
            yaw: 0.1,
            lids: 0.0,
            lively: [0.3, 0.03, 0.0],
        },
    ),
    (
        "Hooray",
        Stance {
            arms: [[2.55, 0.1], [2.55, 0.1]],
            head: [0.0, -0.16, 0.0],
            yaw: 0.0,
            lids: 0.0,
            lively: [0.12, 0.02, 0.12],
        },
    ),
    (
        "Cool",
        Stance {
            arms: [[0.55, 0.0], [0.55, 0.0]],
            head: [-0.14, 0.05, -0.35],
            yaw: 0.62,
            lids: 0.42,
            lively: [0.0, 0.02, 0.0],
        },
    ),
    (
        "Thinking",
        Stance {
            arms: [LAX, [-0.36, 2.35]],
            head: [-0.18, -0.12, 0.3],
            yaw: -0.24,
            lids: 0.0,
            lively: [0.03, 0.05, 0.0],
        },
    ),
    (
        "Shy",
        Stance {
            arms: [[-0.3, 0.6], [-0.3, 0.6]],
            head: [0.2, 0.24, -0.25],
            yaw: 0.3,
            lids: 0.25,
            lively: [0.02, 0.05, 0.0],
        },
    ),
    (
        "Ta-da",
        Stance {
            arms: [[1.55, 0.25], [1.55, 0.25]],
            head: [0.1, -0.08, 0.0],
            yaw: 0.0,
            lids: 0.0,
            lively: [0.05, 0.03, 0.03],
        },
    ),
    (
        "Hero",
        Stance {
            arms: [[0.75, -0.1], [2.95, 0.0]],
            head: [0.0, -0.22, 0.15],
            yaw: -0.4,
            lids: 0.0,
            lively: [0.0, 0.01, 0.0],
        },
    ),
    (
        "Asleep",
        Stance {
            arms: [[0.24, 0.0], [0.24, 0.0]],
            head: [0.3, 0.2, 0.0],
            yaw: 0.12,
            lids: 1.0,
            lively: [0.0, 0.05, 0.0],
        },
    ),
];

/// What is behind the character in the profile picture.
pub const BACKDROPS: [u32; 8] =
    [0x35c6d6, 0x4f9df5, 0x9a80f5, 0xf2699a, 0xffb040, 0x74c55c, 0xe9f3f6, 0x26364d];

impl Stance {
    /// On the way from one to another.
    pub fn toward(&self, to: &Self, t: f32) -> Self {
        let arm = |i: usize| std::array::from_fn(|j| mix(self.arms[i][j], to.arms[i][j], t));
        Self {
            arms: [arm(0), arm(1)],
            head: std::array::from_fn(|i| mix(self.head[i], to.head[i], t)),
            yaw: mix(self.yaw, to.yaw, t),
            lids: mix(self.lids, to.lids, t),
            lively: std::array::from_fn(|i| mix(self.lively[i], to.lively[i], t)),
        }
    }
}

/// How the character stands.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pose {
    /// Turned to its left, in radians.
    pub yaw: f32,
    /// From 0 with open eyes to 1 with closed ones.
    pub blink: f32,
    /// From 0 with hanging arms to 1 with a hand up, and where it is in its wave.
    pub wave: f32,
    pub sway: f32,
    /// Breathing, from -1 to 1.
    pub breath: f32,
    /// Off the ground, and pressed together.
    pub hop: f32,
    pub squash: f32,
    /// From the whole character at 0 to its head at 1, and more for only its face.
    pub close: f32,
    /// How much of its space, from below, fades into what is behind it.
    pub fade: f32,
    /// It poses for its picture instead of waving.
    pub stance: Option<Stance>,
    pub round: bool,
}

/// Puts a character into a part of the screen.
pub fn figure(model: &Arc<Model>, area: Rect, pose: Pose) -> Figure {
    let Pose { yaw, blink, wave, sway, breath, hop, squash, close, fade, stance, round } = pose;
    let stretch = |x: f32, y: f32| {
        let mut m = Mat4::IDENTITY;
        (m.0[0], m.0[5], m.0[10]) = (x, y, x);
        m
    };
    let body = Mat4::translate(0.0, hop, 0.0)
        * Mat4::rotate_y(yaw)
        * stretch(1.0 + 0.4 * squash, 1.0 - squash);
    let head = body
        * Mat4::translate(0.0, model.neck + 0.012 * breath, 0.0)
        * match stance {
            Some(Stance { head: [side, down, around], lively, .. }) => {
                Mat4::rotate_z(side + lively[1] * sway)
                    * Mat4::rotate_y(around)
                    * Mat4::rotate_x(down)
            }
            None => Mat4::rotate_z(0.03 * breath + 0.1 * wave) * Mat4::rotate_y(0.25 * yaw),
        };
    let lids = head
        * Mat4::translate(0.0, model.eyes, 0.0)
        * {
            let mut m = Mat4::IDENTITY;
            m.0[5] = 1.0 - 0.9 * blink;
            m
        }
        * Mat4::translate(0.0, -model.eyes, 0.0);
    let arm = |side: f32| {
        let shoulder = Mat4::translate(side * model.shoulder.0, model.shoulder.1, 0.0);
        if let Some(stance) = stance {
            let [out, ahead] = stance.arms[usize::from(side > 0.0)];
            // The hand that is up moves the most.
            let moved = 0.03 * breath + stance.lively[0] * sway * (out - 0.3).clamp(0.0, 1.0);
            return shoulder * Mat4::rotate_z(side * (out + moved)) * Mat4::rotate_x(-ahead);
        }
        // Only one hand waves.
        let up = if side > 0.0 { wave } else { 0.0 };
        let angle = 0.3 + 0.03 * breath + up * (1.8 + 0.28 * sway);
        shoulder * Mat4::rotate_z(side * angle)
    };
    // The eye is far away, so the face stays round.
    let far = 22.0;
    let whole = 5.05;
    // A narrow space shows as much from side to side.
    let aspect = area.w / area.h.max(1.0);
    let least = mix(whole, 3.3, close);
    let high = least * (0.84 / aspect).max(1.0);
    let middle = mix(whole / 2.0 - 0.12, model.neck + 0.14, close.min(1.0))
        // The feet stay on the ground when there is room to spare above.
        + (high - least) / 2.0 * (1.0 - close.min(1.0));
    let fov = 2.0 * (high / 2.0 / far).atan();
    let view = Mat4::perspective(fov, aspect, far - 6.0, far + 6.0)
        * Mat4::translate(0.0, 0.0, -far)
        * Mat4::rotate_x(0.05)
        * Mat4::translate(0.0, -middle, 0.0);
    Figure {
        model: model.clone(),
        area,
        bones: [body, head, lids, body * arm(-1.0), body * arm(1.0)],
        view,
        fade: fade * area.h,
        round,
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
                    assert!(model.points.len() < usize::from(u16::MAX), "{}", model.points.len());
                    assert!(model.triangles.iter().all(|t| usize::from(*t) < model.points.len()));
                    for point in &model.points {
                        assert!(
                            point.at.iter().all(|v| v.abs() < 4.0),
                            "part {part}, choice {choice}"
                        );
                        let long: f32 = point.normal.iter().map(|v| v * v).sum();
                        assert!((long - 1.0).abs() < 0.01, "part {part}, choice {choice}: {long}");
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
        let look = sane(&odd);
        assert_eq!((look[HAIR], look[SKIN]), (7, START[SKIN]));
    }
}

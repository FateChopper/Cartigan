//! Split from `avatar.rs` so this part can be read on its own.

use super::*;
use crate::geometry::{Mat4, Rect};
use crate::theme::Color;
use crate::tween::mix;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

// Meshes ------------------------------------------------------------------------------------------

/// The parts that move by themselves.
pub const BONES: usize = 22;
pub(super) const BODY: usize = 0;
pub(super) const HEAD: usize = 1;
pub(super) const LIDS: usize = 2;
pub(super) const ARMS: [usize; 2] = [3, 4];
pub(super) const FORES: [usize; 2] = [5, 6];
pub(super) const LEGS: usize = 7;
/// What looks around in the eyes.
pub(super) const GAZE: usize = 8;
pub(super) const FOREHEAD: usize = 9;
pub(super) const MOUTHS: usize = 10;
/// An open smile and eyes that laugh. They have no size until they take the place of the others.
pub(super) const SMILE: usize = 11;
pub(super) const GLAD: usize = 12;
/// For a sculpted part that brings its own bones.
pub(super) const ANY: usize = usize::MAX;
/// Hair that hangs free.
pub(super) const TAIL: usize = 13;
pub(super) const THIGHS: [usize; 2] = [14, 15];
pub(super) const SHINS: [usize; 2] = [16, 17];
pub(super) const FEET: [usize; 2] = [18, 19];
/// What lies over both legs, like a skirt.
pub(super) const LAP: usize = 20;
/// Eyes that sleep. They take the place of the others, too.
pub(super) const SHUT: usize = 21;
/// The bones as the sculpted parts number them.
pub(super) const ORDER: [usize; 14] = [
    BODY, HEAD, ARMS[0], ARMS[1], FORES[0], FORES[1], THIGHS[0], THIGHS[1], SHINS[0], SHINS[1],
    FEET[0], FEET[1], TAIL, LAP,
];

/// A point of a mesh while it is made.
#[derive(Clone, Copy)]
pub(super) struct Point {
    pub(super) at: V3,
    pub(super) normal: V3,
    pub(super) color: V3,
    pub(super) bone: usize,
    pub(super) shine: f32,
    pub(super) kind: Kind,
    /// Its place on the picture of its surface, across and along. For an eye it is the place in it,
    /// and for sculpted hair the way that the strands run there. Sculpted clothes have their place
    /// in space, with the arms down.
    pub(super) grain: V3,
    /// How open it lies: less light gets to a fold.
    pub(super) open: f32,
    /// Another bone, and how much it follows that one.
    pub(super) other: (usize, f32),
    pub(super) sculpted: bool,
    /// It throws no shadow.
    pub(super) quiet: bool,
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
    pub(super) neck: f32,
    pub(super) eyes: f32,
    pub(super) mouth: f32,
    /// How much the face leans there, so that what closes stays on it.
    pub(super) slopes: [f32; 2],
    pub(super) brows: f32,
    pub(super) frame: wear::Frame,
    pub(super) tail: V3,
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

pub(super) type V3 = [f32; 3];

pub(super) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn unit([x, y, z]: V3) -> V3 {
    let long = (x * x + y * y + z * z).sqrt();
    if long < 1e-9 { [0.0, 0.0, 1.0] } else { [x / long, y / long, z / long] }
}

pub(super) fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What a piece is made of.
#[derive(Clone, Copy)]
pub(super) struct Stuff {
    pub(super) color: Color,
    pub(super) bone: usize,
    pub(super) shine: f32,
    pub(super) kind: Kind,
}

#[derive(Default)]
pub(super) struct Mesh {
    pub(super) points: Vec<Point>,
    pub(super) triangles: Vec<u32>,
}

impl Mesh {
    pub(super) fn point(&mut self, at: V3, normal: V3, [u, v]: [f32; 2], stuff: Stuff) -> u32 {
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
    pub(super) fn put(
        &mut self,
        part: &Sculpt,
        stuffs: &[Stuff],
        put: impl Fn(&Dot) -> (V3, V3, V3),
    ) {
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
    pub(super) fn paint(&mut self, from: usize, change: impl FnMut(&mut Point)) {
        self.points[from..].iter_mut().for_each(change);
    }

    /// A surface from a formula. `across` goes from 0 to 1 and meets itself again if it is `round`.
    pub(super) fn sheet(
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
    pub(super) fn lay(
        &mut self,
        start: usize,
        (columns, rows): (usize, usize),
        round: bool,
        kind: Kind,
    ) {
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

    pub(super) fn ball(&mut self, detail: usize, middle: V3, size: V3, stuff: Stuff) {
        self.sheet((2 * detail, detail), true, stuff, |u, v| {
            let ((su, cu), (sv, cv)) = ((u * TAU).sin_cos(), (v * PI).sin_cos());
            [middle[0] + size[0] * su * sv, middle[1] + size[1] * cv, middle[2] + size[2] * cu * sv]
        });
    }

    /// A round tube along a line that gets thinner or thicker. Its ends are balls.
    pub(super) fn limb(
        &mut self,
        detail: usize,
        from: V3,
        to: V3,
        (thick, thin): (f32, f32),
        stuff: Stuff,
    ) {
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

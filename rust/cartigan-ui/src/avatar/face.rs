//! Split from `avatar.rs` so this part can be read on its own.

use super::*;
use crate::theme::Color;
use crate::tween::mix;
use std::f32::consts::{PI, TAU};

// The head ----------------------------------------------------------------------------------------

/// The shape of a head. Its middle is 0, its top 1 and its chin -1, before `high`.
#[derive(Clone, Copy)]
pub(super) struct Skull {
    pub(super) wide: f32,
    pub(super) high: f32,
    /// Width at the chin compared to the cheeks.
    pub(super) jaw: f32,
    /// How square the lower half is. 2 is round.
    pub(super) square: f32,
    /// How far the cheeks stand out.
    pub(super) cheeks: f32,
}

pub(super) const SKULLS: [Skull; 12] = [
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
pub(super) const DEEP: f32 = 0.96;

impl Skull {
    /// Half the width of the head and half its depth at a height from -1 to 1.
    pub(super) fn ring(&self, y: f32) -> (f32, f32) {
        let power = if y < 0.0 { self.square } else { 2.1 };
        let round = (1.0 - y.abs().min(1.0).powf(power)).max(0.0).powf(1.0 / power);
        let low = smooth(0.05, 1.0, -y);
        let cheeks = self.cheeks * (-((y + 0.42) / 0.28).powi(2)).exp();
        let wide = self.wide * mix(1.0, self.jaw, low) + cheeks;
        (round * wide, round * DEEP * mix(1.0, mix(1.0, self.jaw, 0.35), low))
    }

    /// The surface in a direction: around from the nose, and down from the top.
    pub(super) fn at(&self, around: f32, down: f32) -> V3 {
        let y = down.cos();
        // Even steps in the angle keep the chin smooth.
        let (wide, deep) = self.ring(y);
        let (sin, cos) = around.sin_cos();
        [sin * wide, y * self.high, cos * deep]
    }

    /// The front of the head at a place in the face.
    pub(super) fn front(&self, x: f32, y: f32) -> f32 {
        let (wide, deep) = self.ring((y / self.high).clamp(-0.995, 0.995));
        let side = (x / wide.max(0.05)).clamp(-0.985, 0.985);
        deep * (1.0 - side * side).sqrt()
    }

    /// Where something on a plain round head lies on this one, and which way it looks there.
    pub(super) fn fit(&self, [x, y, z]: V3, [nx, ny, nz]: V3) -> (V3, V3) {
        let height = y.clamp(-0.7, 0.92);
        let (wide, deep) = self.ring(height);
        let plain = (1.0 - height * height).sqrt();
        let (wide, deep) = (wide / plain, deep / (0.96 * plain));
        let up = self.high;
        ([x * wide, y * up, z * deep], unit([nx / wide, ny / up, nz / deep]))
    }

    pub(super) fn normal(&self, x: f32, y: f32) -> V3 {
        let step = 0.02;
        let slope = |dx: f32, dy: f32| {
            (self.front(x + dx, y + dy) - self.front(x - dx, y - dy)) / (2.0 * step)
        };
        unit([-slope(step, 0.0), -slope(0.0, step), 1.0])
    }
}

// The face ----------------------------------------------------------------------------------------

pub(super) type P = (f32, f32);

/// Draws flat shapes onto the front of the head.
pub(super) struct Pen<'a> {
    pub(super) mesh: &'a mut Mesh,
    pub(super) skull: Skull,
    pub(super) bone: usize,
    /// Every shape lies a hair in front of the one before it.
    pub(super) layer: f32,
    pub(super) middle: P,
    pub(super) size: f32,
    /// -1 mirrors it for the other side.
    pub(super) side: f32,
    pub(super) tilt: f32,
    pub(super) detail: usize,
    pub(super) kind: Kind,
}

pub(super) const LAYER: f32 = 0.0045;

impl Pen<'_> {
    pub(super) fn dot(&mut self, (x, y): P, grain: [f32; 2], color: Color, shine: f32) -> u32 {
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

    pub(super) fn next(&mut self) {
        self.layer += LAYER;
    }

    /// What follows belongs to a part that moves over the ones before it, so it needs some room.
    pub(super) fn on(&mut self, bone: usize) {
        self.bone = bone;
        self.next();
    }

    pub(super) fn oval(&mut self, (x, y): P, (rx, ry): P, color: Color, shine: f32) {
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
    pub(super) fn part(&mut self, kind: Kind, middle: P, size: P, color: Color) {
        self.kind = kind;
        self.oval(middle, size, color, 0.4);
        self.kind = Kind::Paint;
    }

    /// The area between two bends that share their ends.
    pub(super) fn lens(&mut self, from: P, upper: P, to: P, lower: P, color: Color) {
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
    pub(super) fn line(&mut self, from: P, over: P, to: P, (thick, thin): P, color: Color) {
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
pub(super) fn bend(from: P, over: P, to: P, t: f32) -> P {
    let mix =
        |a: f32, b: f32, c: f32| (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * b + t * t * c;
    (mix(from.0, over.0, to.0), mix(from.1, over.1, to.1))
}

pub(super) const INK: Color = Color::hex(0x231c22);
pub(super) const LIGHT: Color = Color::hex(0xffffff);

/// One eye. Its outer side is on the right.
pub(super) fn eye(pen: &mut Pen, design: u8, iris: Color, skin: Color) {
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
pub(super) fn brow(pen: &mut Pen, design: u8, color: Color) {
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

pub(super) fn mouth(pen: &mut Pen, design: u8, lips: Color) {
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

pub(super) fn nose(
    mesh: &mut Mesh,
    skull: Skull,
    design: u8,
    size: f32,
    y: f32,
    skin: Color,
    detail: usize,
) {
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

pub(super) fn beard(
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

pub(super) fn glasses(
    mesh: &mut Mesh,
    skull: Skull,
    design: u8,
    (gap, y): P,
    color: Color,
    detail: usize,
) {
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
pub(super) fn strap(
    mesh: &mut Mesh,
    skull: Skull,
    half: f32,
    stuff: Stuff,
    high: impl Fn(f32) -> f32,
) {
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
pub(super) fn goggles(mesh: &mut Mesh, skull: Skull, y: f32, stuff: Stuff, detail: usize) {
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
pub(super) fn patch(mesh: &mut Mesh, skull: Skull, (gap, y): P, stuff: Stuff, detail: usize) {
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

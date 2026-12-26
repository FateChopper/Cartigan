//! What a character is made of. Every material has a small picture of its surface that repeats,
//! made from formulas like the shapes: which way it leans, how deep it is, and how its color varies.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use super::smooth;
use crate::tween::mix;

/// The materials. The shader of the characters knows them by their number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A thin layer of paint on the face.
    Paint,
    Skin,
    Hair,
    /// Thick wool, and the thin kind of a shirt.
    Knit,
    Jersey,
    /// Stretchy edges of clothes.
    Rib,
    /// Trousers, caps and jackets.
    Twill,
    Leather,
    Silk,
    /// Rubber and plastic.
    Smooth,
    Metal,
    // Parts of an eye: the white, the iris, the pupil, and the light in it.
    White,
    Iris,
    Pupil,
    Spark,
}

impl Kind {
    /// The size of one picture on the character, across and along.
    pub(super) fn tile(self) -> (f32, f32) {
        match self {
            Self::Knit => (0.40, 0.34),
            Self::Jersey => (0.30, 0.26),
            Self::Rib => (0.34, 0.34),
            Self::Twill => (0.40, 0.40),
            Self::Silk => (0.30, 0.30),
            Self::Hair => (0.62, 1.5),
            Self::Leather => (0.34, 0.34),
            _ => (0.55, 0.55),
        }
    }
}

/// Pixels along each side of a picture, and how many there are.
pub const SIDE: usize = 256;
pub const LAYERS: usize = 6;

/// A number from 0 to 1 for a place on a grid that repeats.
fn dice(x: i32, y: i32, (wide, high): (i32, i32), salt: u32) -> f32 {
    let (x, y) = (x.rem_euclid(wide) as u32, y.rem_euclid(high) as u32);
    let mut n = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ salt;
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

/// Soft noise with this many bumps across and along a picture.
fn noise(u: f32, v: f32, bumps: (i32, i32), salt: u32) -> f32 {
    let (x, y) = (u * bumps.0 as f32, v * bumps.1 as f32);
    let (i, j) = (x.floor(), y.floor());
    let (s, t) = (smooth(0.0, 1.0, x - i), smooth(0.0, 1.0, y - j));
    let at = |dx: i32, dy: i32| dice(i as i32 + dx, j as i32 + dy, bumps, salt);
    mix(mix(at(0, 0), at(1, 0), s), mix(at(0, 1), at(1, 1), s), t)
}

/// How far it is to the closest of scattered points, and to the next one.
fn cells(u: f32, v: f32, many: i32, salt: u32) -> (f32, f32) {
    let (x, y) = (u * many as f32, v * many as f32);
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (mut first, mut second) = (9.0f32, 9.0f32);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (a, b) = (i + dx, j + dy);
            let px = a as f32 + 0.15 + 0.7 * dice(a, b, (many, many), salt);
            let py = b as f32 + 0.15 + 0.7 * dice(a, b, (many, many), salt ^ 0x5bd1);
            let far = (px - x).hypot(py - y);
            if far < first {
                (first, second) = (far, first);
            } else {
                second = second.min(far);
            }
        }
    }
    (first, second)
}

/// One row of stitches beside the other. Each is a V of two strands.
fn stitches(u: f32, v: f32, many: f32) -> f32 {
    let x = (u * many).fract() - 0.5;
    let across = 1.0 - (4.0 * x.abs() - 1.0).powi(2);
    let along = (v * many + 1.1 * x.abs()).fract() * 2.0 - 1.0;
    across.max(0.0).sqrt() * (1.0 - along * along).max(0.0).sqrt()
}

/// Height and color of a surface, both from 0 to 1.
fn surface(layer: usize, u: f32, v: f32) -> (f32, f32) {
    match layer {
        // Skin: fine pores, and a color that is never quite even.
        0 => {
            let (near, _) = cells(u, v, 34, 3);
            let tone = 0.6 * noise(u, v, (5, 5), 7) + 0.4 * noise(u, v, (13, 13), 8);
            (smooth(0.05, 0.5, near) * 0.7 + 0.3 * noise(u, v, (40, 40), 9), tone)
        }
        // Hair: strands of different width that run along it.
        1 => {
            let bend = 0.012 * (v * TAU).sin();
            let at = (u + bend).rem_euclid(1.0);
            let wide = noise(at, v, (14, 2), 11);
            let thin = noise(at, v, (46, 3), 12);
            let fine = noise(at, v, (120, 4), 13);
            (0.45 * wide + 0.33 * thin + 0.22 * fine, 0.35 * wide + 0.35 * thin + 0.3 * fine)
        }
        // Knit, with fuzz on every strand.
        2 => {
            let own = stitches(u, v, 8.0);
            let fuzz = noise(u, v, (90, 90), 21);
            let row = dice((u * 8.0) as i32, (v * 8.0) as i32, (8, 8), 22);
            (0.86 * own + 0.14 * fuzz * own, 0.6 * fuzz + 0.4 * row)
        }
        // Jersey is knit, too, but so fine that it is only just there.
        3 => {
            let own = stitches(u, v, 20.0);
            (0.8 * own + 0.2 * noise(u, v, (60, 60), 31), noise(u, v, (48, 48), 32))
        }
        // Twill: threads that run up to the side over others that show in between.
        4 => {
            let line = (u + v) * 20.0;
            let thread = 1.0 - ((line.fract() - 0.5) * 2.0).powi(2);
            let cross = 1.0 - (((v * 40.0 - u * 20.0).rem_euclid(1.0) - 0.5) * 2.0).powi(2);
            let own = dice(line as i32, (v * 24.0) as i32, (20, 24), 41);
            let worn = noise(u, v, (30, 30), 42);
            (thread.max(0.0).sqrt() * (0.72 + 0.28 * cross), 0.7 * own + 0.3 * worn)
        }
        // Leather: small plates with creases between them.
        _ => {
            let (near, next) = cells(u, v, 15, 51);
            let plate = smooth(0.0, 0.32, next - near);
            (0.85 * plate + 0.15 * noise(u, v, (60, 60), 52), noise(u, v, (9, 9), 53))
        }
    }
}

/// How steep each surface is.
const STEEP: [f32; LAYERS] = [0.9, 2.6, 5.0, 2.2, 2.6, 2.4];

/// All pictures, one after the other: how it leans to the side and up, how deep, and its color.
/// Whoever asks first makes them for everyone.
pub fn pictures() -> &'static [u8] {
    static PICTURES: OnceLock<Vec<u8>> = OnceLock::new();
    PICTURES.get_or_init(weave)
}

fn weave() -> Vec<u8> {
    let mut all = Vec::with_capacity(LAYERS * SIDE * SIDE * 4);
    let mut heights = vec![(0.0, 0.0); SIDE * SIDE];
    for (layer, steep) in STEEP.into_iter().enumerate() {
        for (index, place) in heights.iter_mut().enumerate() {
            let [u, v] = [index % SIDE, index / SIDE].map(|i| (i as f32 + 0.5) / SIDE as f32);
            *place = surface(layer, u, v);
        }
        let high = |x: usize, y: usize| heights[(y % SIDE) * SIDE + x % SIDE].0;
        for y in 0..SIDE {
            for x in 0..SIDE {
                let (own, tone) = heights[y * SIDE + x];
                let lean = [
                    high(x + SIDE - 1, y) - high(x + 1, y),
                    high(x, y + SIDE - 1) - high(x, y + 1),
                ];
                let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
                all.extend(lean.map(|v| byte(0.5 + 0.5 * v * steep)));
                all.extend([byte(own), byte(tone)]);
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surfaces_repeat_without_a_seam() {
        let all = pictures();
        assert_eq!(all.len(), LAYERS * SIDE * SIDE * 4);
        for layer in 0..LAYERS {
            let at = |x: usize, y: usize| i32::from(all[((layer * SIDE + y) * SIDE + x) * 4 + 3]);
            let step = |over: bool| -> i32 {
                let (a, b) = if over { (SIDE - 1, 0) } else { (SIDE / 2 - 1, SIDE / 2) };
                (0..SIDE).map(|i| (at(a, i) - at(b, i)).abs() + (at(i, a) - at(i, b)).abs()).sum()
            };
            // A cut through the middle is as smooth as the edge.
            assert!(step(true) < 3 * step(false) + 4 * SIDE as i32, "layer {layer}");
        }
    }
}

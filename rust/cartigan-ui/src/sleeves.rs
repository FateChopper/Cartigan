//! Covers of records, painted by Cartigan: one for each of its own tracks, and a pattern in colors
//! of their own for the player's songs that come without a cover.

use std::f32::consts::{PI, TAU};

use crate::art::{Image, hash};
use crate::theme::Color;

/// The colors of covers for songs without one: the ground, the shapes and the light.
const INKS: [[u32; 3]; 8] = [
    [0x0f5f6b, 0x35b8a6, 0xfbe3a8],
    [0x7b2d5e, 0xf0708a, 0xffd9b0],
    [0x23397f, 0x5fa8e8, 0xf6e7c4],
    [0x2f6146, 0x9ccc5c, 0xfdf3c0],
    [0x4b2f86, 0xa878ec, 0xffc9dc],
    [0xa8432f, 0xf79b52, 0xffedc4],
    [0x1d3d56, 0xef6a4c, 0xf5e9d2],
    [0x31324f, 0x74c7b8, 0xf3f0dc],
];

/// One point of a picture whose sides are 1 long, and the color that it has so far.
struct Point {
    x: f32,
    y: f32,
    /// Pixels in one side, for soft edges.
    side: f32,
    color: Color,
}

impl Point {
    /// How much of the point is inside, from how far inside it is.
    fn inside(&self, depth: f32) -> f32 {
        (depth * self.side + 0.5).clamp(0.0, 1.0)
    }
    fn put(&mut self, depth: f32, color: u32) {
        self.glaze(depth, color, 1.0);
    }
    fn glaze(&mut self, depth: f32, color: u32, much: f32) {
        self.color = self.color.mix(Color::hex(color), self.inside(depth) * much);
    }
    /// Light around a place that fades toward `reach`.
    fn glow(&mut self, at: (f32, f32), reach: f32, color: u32, much: f32) {
        let near = (1.0 - self.far(at) / reach).clamp(0.0, 1.0);
        self.color = self.color.mix(Color::hex(color), near * near * much);
    }
    fn sky(&mut self, top: u32, low: u32, to: f32) {
        self.color = Color::hex(top).mix(Color::hex(low), (self.y / to).clamp(0.0, 1.0));
    }
    fn far(&self, (x, y): (f32, f32)) -> f32 {
        (self.x - x).hypot(self.y - y)
    }
    fn ball(&self, at: (f32, f32), radius: f32) -> f32 {
        radius - self.far(at)
    }
    /// A box with round corners, by its middle and half of its sides.
    fn slab(&self, (x, y): (f32, f32), (w, h): (f32, f32), round: f32) -> f32 {
        let (dx, dy) = ((self.x - x).abs() - w + round, (self.y - y).abs() - h + round);
        round - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
    }
    /// A line with round ends.
    fn line(&self, a: (f32, f32), b: (f32, f32), wide: f32) -> f32 {
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let along = (self.x - a.0) * vx + (self.y - a.1) * vy;
        let t = (along / (vx * vx + vy * vy).max(1e-6)).clamp(0.0, 1.0);
        wide / 2.0 - self.far((a.0 + t * vx, a.1 + t * vy))
    }
    /// Inside of a shape with straight sides and no dents, with its corners clockwise.
    fn cut(&self, corners: &[(f32, f32)]) -> f32 {
        let next = corners.iter().cycle().skip(1);
        let depth = |(a, b): (&(f32, f32), &(f32, f32))| {
            let (vx, vy) = (b.0 - a.0, b.1 - a.1);
            (vx * (self.y - a.1) - vy * (self.x - a.0)) / vx.hypot(vy)
        };
        corners.iter().zip(next).map(depth).fold(f32::INFINITY, f32::min)
    }
    fn cloud(&self, (x, y): (f32, f32), size: f32) -> f32 {
        let puffs =
            [(-0.9, 0.12, 0.42), (-0.3, -0.18, 0.6), (0.42, -0.02, 0.5), (0.98, 0.16, 0.36)];
        let puffs = puffs
            .into_iter()
            .map(|(dx, dy, r)| self.ball((x + dx * size, y + dy * size), r * size))
            .fold(f32::NEG_INFINITY, f32::max);
        puffs.max(self.slab((x, y + 0.3 * size), (1.3 * size, 0.23 * size), 0.23 * size))
    }
}

/// The same number for the same place every time, from 0 to 1.
fn chance(seed: u32) -> f32 {
    let mixed = (seed ^ (seed >> 15)).wrapping_mul(0x2c1b_3c6d);
    let mixed = (mixed ^ (mixed >> 12)).wrapping_mul(0x297a_2d39);
    ((mixed ^ (mixed >> 15)) % 10_000) as f32 / 10_000.0
}

/// The sea goes out, and leaves lines in the sand.
fn low_tide(p: &mut Point) {
    p.sky(0x2f8fa8, 0xffd9a0, 0.5);
    p.glow((0.64, 0.37), 0.5, 0xfff0c4, 0.7);
    p.put(p.ball((0.64, 0.37), 0.125), 0xfff3cf);
    p.put(p.cloud((0.22, 0.2), 0.085), 0xfde7cc);
    p.put(p.y - 0.47, 0x2a8c9d);
    for (row, wide) in [0.2, 0.15, 0.19, 0.11].into_iter().enumerate() {
        let y = 0.495 + 0.03 * row as f32;
        p.glaze(p.slab((0.64, y), (wide / 2.0, 0.005), 0.005), 0xfff3cf, 0.85);
    }
    // Each wave has foam at its edge, and the last one leaves wet sand.
    let waves: [(f32, f32, f32, u32, u32); 3] = [
        (0.6, 0.012, 0.3, 0xf4fbf6, 0x4fb3b4),
        (0.675, 0.016, 2.1, 0xf4fbf6, 0x86d0c5),
        (0.755, 0.021, 4.0, 0xd9b483, 0xf2d3a0),
    ];
    for (y, high, turn, edge, color) in waves {
        let shore = y + high * (p.x * 1.6 * TAU + turn).sin();
        p.put(p.y - shore, edge);
        p.put(p.y - shore - 0.013, color);
    }
    for row in 0..3 {
        let y = 0.835 + 0.05 * row as f32 + 0.008 * (p.x * 2.0 * TAU + row as f32 * 1.9).sin();
        p.glaze(0.0028 - (p.y - y).abs(), 0xcf9f68, 0.75);
    }
    // A starfish.
    let (dx, dy) = (p.x - 0.27, p.y - 0.865);
    let spoke = ((dy.atan2(dx) + 0.4) * 5.0).cos();
    let star = 0.043 + 0.026 * spoke - dx.hypot(dy);
    p.put(star + 0.006, 0xb8573f);
    p.put(star, 0xf08158);
}

fn paper_kite(p: &mut Point) {
    p.sky(0x3f9fe6, 0xd3f2fb, 1.0);
    for (at, size) in [((0.2, 0.77), 0.13), ((0.84, 0.62), 0.1), ((0.13, 0.2), 0.065)] {
        p.put(p.cloud(at, size), 0xffffff);
    }
    let hill = 0.9 - 0.06 * (p.x * 3.4 + 0.5).sin();
    p.put(p.y - hill, 0x6cc27a);
    p.put(p.y - hill - 0.05 - 0.03 * (p.x * 5.0).cos(), 0x4da968);
    // The string bends down to the hill, and the tail swings behind the kite.
    let bend = |t: f32| (0.5 - 0.36 * t + 0.1 * (t * PI).sin(), 0.53 + 0.38 * t);
    let tail = |t: f32| (0.5 + 0.3 * t, 0.53 + 0.17 * t + 0.045 * (t * TAU * 1.2).sin());
    let (mut string, mut ribbon) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
    for step in 0..20 {
        let (a, b) = (step as f32 / 20.0, (step + 1) as f32 / 20.0);
        string = string.max(p.line(bend(a), bend(b), 0.005));
        ribbon = ribbon.max(p.line(tail(a), tail(b), 0.009));
    }
    p.put(string, 0xffffff);
    p.put(ribbon, 0xd94a52);
    for (at, color) in [(0.33, 0xffc84a), (0.64, 0xffffff), (0.97, 0xffc84a)] {
        let (x, y) = tail(at);
        let bow = [-1.0, 1.0].map(|s| {
            let wing = (x + s * 0.032, y);
            p.slab(wing, (0.026, 0.017), 0.013)
        });
        p.put(bow[0].max(bow[1]), color);
    }
    let (top, right, low, left) = ((0.56, 0.1), (0.74, 0.31), (0.5, 0.54), (0.33, 0.24));
    let middle = (0.538, 0.273);
    p.put(p.cut(&[top, right, low, left]) + 0.012, 0xffffff);
    p.put(p.cut(&[top, right, middle]), 0xffc84a);
    p.put(p.cut(&[right, low, middle]), 0xe9575c);
    p.put(p.cut(&[low, left, middle]), 0xff8a5c);
    p.put(p.cut(&[left, top, middle]), 0xf4694f);
}

fn night_ferry(p: &mut Point) {
    p.sky(0x0b1538, 0x3c3f86, 0.62);
    for star in 0..46 {
        let at = (chance(star * 3 + 1), 0.52 * chance(star * 3 + 2));
        p.glaze(p.ball(at, 0.0026 + 0.003 * chance(star * 3 + 3)), 0xfdf6d8, 0.9);
    }
    p.glow((0.76, 0.2), 0.34, 0xaab4ff, 0.5);
    p.put(p.ball((0.76, 0.2), 0.085).min(-p.ball((0.725, 0.185), 0.074)), 0xfdf3cf);
    let far = 0.6 - 0.035 * (p.x * 7.0).sin().abs() - 0.02 * (p.x * 17.0).sin().abs();
    p.put(p.y - far, 0x1b2354);
    // The ferry, with two decks and every window lit.
    p.put(p.slab((0.455, 0.405), (0.04, 0.062), 0.008), 0xe0604f);
    p.put(p.slab((0.455, 0.372), (0.04, 0.012), 0.0), 0xfdf3e2);
    p.put(p.slab((0.45, 0.477), (0.17, 0.036), 0.01), 0xe9ecf7);
    p.put(p.slab((0.45, 0.548), (0.265, 0.042), 0.01), 0xfbfaf4);
    for window in 0..11 {
        let x = 0.225 + 0.045 * window as f32;
        p.put(p.slab((x, 0.548), (0.0135, 0.015), 0.004), 0xffc65c);
        if (2..8).contains(&window) {
            p.put(p.slab((x + 0.0225, 0.477), (0.0135, 0.013), 0.004), 0xffc65c);
        }
    }
    p.put(p.cut(&[(0.11, 0.587), (0.845, 0.587), (0.765, 0.7), (0.19, 0.7)]), 0x2f62b8);
    p.put(p.slab((0.475, 0.603), (0.36, 0.006), 0.0), 0xfdf3e2);
    let sea = 0.678 + 0.006 * (p.x * 5.0 * TAU).sin();
    p.put(p.y - sea, 0x141c4a);
    // Its lights lie on the water in short strokes.
    for row in 0..8 {
        let y = 0.715 + 0.034 * row as f32;
        for stroke in 0..4 {
            let seed = 900 + row * 7 + stroke;
            let x = 0.24 + 0.15 * stroke as f32 + 0.07 * (chance(seed) - 0.5);
            let wide = 0.02 + 0.035 * chance(seed + 77);
            let much = 0.85 - 0.09 * row as f32;
            p.glaze(p.slab((x, y), (wide, 0.0052), 0.0052), 0xffc65c, much);
        }
        let x = 0.77 + 0.03 * (chance(700 + row) - 0.5);
        p.glaze(p.slab((x, y), (0.045, 0.0045), 0.0045), 0xc9cff8, 0.6);
    }
}

fn plaza_morning(p: &mut Point) {
    p.sky(0xffb27a, 0xffecc2, 0.55);
    p.glow((0.5, 0.4), 0.55, 0xfff6d8, 0.8);
    p.put(p.ball((0.5, 0.36), 0.13), 0xfffbe6);
    // Three houses, each with a color, a roof and shutters.
    let houses = [
        (0.15, 0.17, 0.27, 0xe77f5f, 0xb9543f),
        (0.85, 0.17, 0.21, 0x57a99b, 0x357c74),
        (0.5, 0.18, 0.47, 0xf7d9a4, 0xd69558),
    ];
    for (x, wide, top, wall, roof) in houses {
        let half = (0.8 - top) / 2.0;
        p.put(p.slab((x, top + half), (wide, half), 0.0), wall);
        p.put(p.slab((x, top), (wide + 0.012, 0.016), 0.004), roof);
        let rows = if top > 0.4 { 1 } else { 2 };
        for row in 0..rows {
            for column in 0..3 {
                let at = (x + 0.105 * (column as f32 - 1.0), top + 0.095 + 0.155 * row as f32);
                p.put(p.slab(at, (0.034, 0.05), 0.004), roof);
                p.put(p.slab(at, (0.019, 0.041), 0.004), 0xfff4d6);
            }
        }
    }
    // The awnings of the shops, with a scalloped edge.
    p.put(p.slab((0.5, 0.735), (0.52, 0.075), 0.0), 0x6a4336);
    for door in 0..6 {
        let x = 0.09 + 0.164 * door as f32;
        p.put(p.slab((x, 0.755), (0.058, 0.056), 0.01), 0xffd98c);
    }
    let stripe = p.x / 0.0625;
    let wave = 0.695 + 0.014 * (stripe.fract() * PI).sin();
    let awning = (p.y - 0.62).min(wave - p.y);
    p.put(awning, if stripe as u32 % 2 == 0 { 0xe4574f } else { 0xfffaf0 });
    p.put(p.y - 0.8, 0xf3cf9b);
    let row = ((p.y - 0.8) / 0.05).floor();
    let brick = (p.x / 0.125 + 0.5 * (row.rem_euclid(2.0))).fract() * 0.125;
    let gap = (brick.min(0.125 - brick)).min(((p.y - 0.8) / 0.05).fract() * 0.05);
    if p.y > 0.8 {
        p.glaze(0.0028 - gap, 0xd9a971, 0.8);
    }
}

fn bubble_shop(p: &mut Point) {
    p.sky(0x7b5be0, 0xff9fc6, 1.0);
    p.glow((0.3, 0.2), 0.7, 0xffd3f0, 0.45);
    let bubbles = [
        ((0.36, 0.4), 0.215, 0x7fe3f0),
        ((0.72, 0.62), 0.17, 0xffd76e),
        ((0.74, 0.23), 0.12, 0xff86a8),
        ((0.27, 0.78), 0.125, 0xa8f0b4),
        ((0.5, 0.86), 0.06, 0xffffff),
        ((0.12, 0.56), 0.055, 0xffc2e4),
        ((0.9, 0.42), 0.05, 0xbfe9ff),
        ((0.55, 0.12), 0.045, 0xfff1a8),
        ((0.12, 0.14), 0.07, 0xc9b4ff),
        ((0.91, 0.86), 0.07, 0x8ed8ff),
        ((0.55, 0.68), 0.032, 0xffffff),
        ((0.09, 0.92), 0.035, 0xffe08a),
    ];
    for (at, radius, color) in bubbles {
        let depth = p.ball(at, radius);
        if depth < -0.01 {
            continue;
        }
        // Clear in the middle, with more color toward the rim and light from above.
        let rim = (1.0 - depth / radius).clamp(0.0, 1.0).powi(3);
        p.glaze(depth, color, 0.3 + 0.55 * rim);
        p.glaze(depth.min(0.006 - depth), 0xffffff, 0.7);
        let shine = (at.0 - 0.38 * radius, at.1 - 0.44 * radius);
        let (dx, dy) = (
            (p.x - shine.0) * 0.8 + (p.y - shine.1) * 0.6,
            (p.y - shine.1) * 0.8 - (p.x - shine.0) * 0.6,
        );
        p.glaze(0.17 * radius - (dx * 1.9).hypot(dy), 0xffffff, 0.92);
        let low = (at.0 + 0.45 * radius, at.1 + 0.5 * radius);
        p.glaze(p.ball(low, 0.07 * radius), 0xffffff, 0.75);
    }
}

fn star_map(p: &mut Point) {
    p.sky(0x140f3a, 0x3a1f66, 1.0);
    p.glow((0.68, 0.28), 0.6, 0x7a4fd0, 0.55);
    p.glow((0.2, 0.85), 0.5, 0x2b6cb0, 0.45);
    for star in 0..70 {
        let at = (chance(star * 3 + 301), chance(star * 3 + 302));
        p.glaze(p.ball(at, 0.0018 + 0.0026 * chance(star * 3 + 303)), 0xe8e2ff, 0.7);
    }
    // The rings and the lines of an old map of the sky.
    let middle = (0.5, 0.5);
    let far = p.far(middle);
    for radius in [0.16, 0.29, 0.42] {
        p.glaze(0.0016 - (far - radius).abs(), 0xc9bcff, 0.55);
    }
    let angle = (p.y - middle.1).atan2(p.x - middle.0) / TAU;
    let tick = ((angle * 72.0).fract() - 0.5).abs() / 72.0 * TAU * far;
    p.glaze((0.0022 - tick).min(0.012 - (far - 0.432).abs()), 0xc9bcff, 0.7);
    let stars = [
        (0.24, 0.3),
        (0.37, 0.22),
        (0.5, 0.33),
        (0.66, 0.27),
        (0.78, 0.42),
        (0.62, 0.55),
        (0.46, 0.62),
        (0.34, 0.76),
        (0.69, 0.74),
    ];
    let lines = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 2), (5, 6), (6, 7), (5, 8)];
    for (from, to) in lines {
        p.glaze(p.line(stars[from], stars[to], 0.004), 0xffe6a3, 0.75);
    }
    for (index, at) in stars.into_iter().enumerate() {
        let size = if index % 3 == 2 { 0.04 } else { 0.027 };
        p.glow(at, 2.4 * size, 0xffe6a3, 0.8);
        // Four points, drawn out like in an engraving.
        let (dx, dy) = ((p.x - at.0).abs() / size, (p.y - at.1).abs() / size);
        p.put((1.0 - dx.sqrt() - dy.sqrt()) * size * 0.5, 0xfffbe8);
    }
}

/// Rings, hills, rays or blocks, picked by the name.
fn pattern(p: &mut Point, seed: u32) {
    let [ground, shape, light] = INKS[(seed % INKS.len() as u32) as usize];
    let turn = chance(seed) * TAU;
    let (x, y) = (0.3 + 0.4 * chance(seed ^ 11), 0.3 + 0.25 * chance(seed ^ 23));
    p.color = Color::hex(ground).mix(Color::BLACK, 0.22 * p.y);
    match (seed >> 8) % 4 {
        0 => {
            for ring in (0..6).rev() {
                let radius = 0.1 + 0.115 * ring as f32;
                p.put(p.ball((x, y), radius), if ring % 2 == 0 { shape } else { ground });
            }
            p.put(p.ball((x, y), 0.055), light);
        }
        1 => {
            p.put(p.ball((x, y), 0.15), light);
            for hill in 0..3 {
                let top = 0.55 + 0.14 * hill as f32;
                let wave = 0.06 * (p.x * (5.0 + hill as f32) + turn + 2.0 * hill as f32).sin();
                let color = Color::hex(shape).mix(Color::hex(ground), 0.32 * hill as f32);
                let inside = p.inside(p.y - top - wave);
                p.color = p.color.mix(color, inside);
            }
        }
        2 => {
            let from = (x, 1.05);
            let ray = (((p.y - from.1).atan2(p.x - from.0) + turn) / PI * 11.0).rem_euclid(2.0);
            let edge = ray.min((ray - 1.0).abs()).min(2.0 - ray) * PI / 11.0 * p.far(from);
            p.put(if ray < 1.0 { edge } else { -edge }, shape);
            p.put(p.ball((x, 1.05), 0.36), light);
            p.put(p.ball((x, 1.05), 0.24), ground);
        }
        _ => {
            for cell in 0..16u32 {
                let own = seed ^ cell.wrapping_mul(0x9e37_79b1);
                let (left, top) = ((cell % 4) as f32 * 0.25, (cell / 4) as f32 * 0.25);
                if p.x < left || p.x >= left + 0.25 || p.y < top || p.y >= top + 0.25 {
                    continue;
                }
                let color = [shape, ground, light, shape][(own >> 7) as usize % 4];
                let middle = (left + 0.125, top + 0.125);
                match (own >> 3) % 3 {
                    0 => p.put(p.ball(middle, 0.105), color),
                    1 => p.put(p.ball((left, top + 0.25), 0.25), color),
                    _ => p.put(p.ball((left + 0.25, top), 0.25), color),
                }
            }
        }
    }
}

/// Paints a cover. `track` is one of Cartigan's own, and otherwise the name decides.
pub fn paint(track: Option<usize>, name: &str, side: u32) -> Option<Image> {
    let own = [low_tide, paper_kite, night_ferry, plaza_morning, bubble_shop, star_map];
    let own = track.and_then(|track| own.get(track));
    let seed = hash(name);
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    for row in 0..side {
        for column in 0..side {
            let [x, y] = [column, row].map(|at| (at as f32 + 0.5) / side as f32);
            let mut point = Point { x, y, side: side as f32, color: Color::WHITE };
            match own {
                Some(scene) => scene(&mut point),
                None => pattern(&mut point, seed),
            }
            let [r, g, b, _] = point.color.0.map(|value| (value * 255.0 + 0.5) as u8);
            pixels.extend([r, g, b, 255]);
        }
    }
    Image::new(side, side, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::TRACKS;

    #[test]
    fn every_track_has_a_cover_of_its_own() {
        let mut covers: Vec<_> =
            (0..TRACKS.len()).filter_map(|track| paint(Some(track), "", 48)).collect();
        covers.extend(["One", "Two", "Three"].iter().filter_map(|name| paint(None, name, 48)));
        assert_eq!(covers.len(), TRACKS.len() + 3);
        for (index, cover) in covers.iter().enumerate() {
            assert!(!cover.is_blank());
            assert!(covers[index + 1..].iter().all(|other| other.pixels != cover.pixels));
        }
    }
}

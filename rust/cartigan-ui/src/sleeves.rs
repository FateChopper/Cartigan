//! Covers of records: the ones of Cartigan's own tracks, and printed ones with the name of the
//! album and of who made it, for the player's songs that come without a cover.

use std::f32::consts::{PI, TAU};

use crate::art::{Image, hash, print_line};
use crate::music::TRACKS;
use crate::text::Fonts;
use crate::theme::Color;

/// The covers of the tracks, in their order.
const COVERS: [&[u8]; TRACKS.len()] = [
    include_bytes!("../covers/low-tide.jpg"),
    include_bytes!("../covers/paper-kite.jpg"),
    include_bytes!("../covers/night-ferry.jpg"),
    include_bytes!("../covers/plaza-morning.jpg"),
    include_bytes!("../covers/bubble-shop.jpg"),
    include_bytes!("../covers/star-map.jpg"),
];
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
        self.color = self.color.mix(Color::hex(color), self.inside(depth));
    }
    fn far(&self, (x, y): (f32, f32)) -> f32 {
        (self.x - x).hypot(self.y - y)
    }
    fn ball(&self, at: (f32, f32), radius: f32) -> f32 {
        radius - self.far(at)
    }
}

/// The same number for the same place every time, from 0 to 1.
fn chance(seed: u32) -> f32 {
    let mixed = (seed ^ (seed >> 15)).wrapping_mul(0x2c1b_3c6d);
    let mixed = (mixed ^ (mixed >> 12)).wrapping_mul(0x297a_2d39);
    ((mixed ^ (mixed >> 15)) % 10_000) as f32 / 10_000.0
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

/// Which pixels make up each pixel of a line that gets another length, and how much of each.
fn parts(from: usize, to: usize) -> Vec<Vec<(usize, f32)>> {
    let step = from as f32 / to as f32;
    let reach = step.max(1.0);
    let part = |at: usize| {
        let middle = (at as f32 + 0.5) * step - 0.5;
        let first = (middle - reach).ceil().max(0.0) as usize;
        let last = ((middle + reach).floor() as usize).min(from - 1);
        let near = |pixel: usize| (pixel, 1.0 - (pixel as f32 - middle).abs() / reach);
        let all: Vec<_> = (first..=last).map(near).collect();
        let sum: f32 = all.iter().map(|(_, much)| much).sum();
        all.into_iter().map(|(pixel, much)| (pixel, much / sum)).collect()
    };
    (0..to).map(part).collect()
}

/// The cover of one of Cartigan's own tracks.
pub fn own(track: usize, side: u32) -> Option<Image> {
    let file = std::io::Cursor::new(*COVERS.get(track)?);
    let mut decoder = zune_jpeg::JpegDecoder::new(file);
    let pixels = decoder.decode().ok()?;
    let (wide, high) = decoder.dimensions()?;
    if side == 0 || pixels.len() != wide * high * 3 {
        return None;
    }
    // First every row gets its new length, and then every column.
    let (across, down) = (parts(wide, side as usize), parts(high, side as usize));
    let mut rows = Vec::with_capacity(high * side as usize);
    for row in pixels.chunks_exact(wide * 3) {
        rows.extend(across.iter().map(|part| {
            let sum = |color: usize| {
                part.iter().map(|(at, much)| f32::from(row[at * 3 + color]) * much).sum::<f32>()
            };
            [sum(0), sum(1), sum(2)]
        }));
    }
    let mut out = Vec::with_capacity((side * side * 4) as usize);
    for part in &down {
        for column in 0..side as usize {
            let sum = |color: usize| {
                let row = |at: usize| rows[at * side as usize + column][color];
                part.iter().map(|(at, much)| row(*at) * much).sum::<f32>()
            };
            out.extend([sum(0), sum(1), sum(2)].map(|value| (value + 0.5) as u8));
            out.push(255);
        }
    }
    Image::new(side, side, out)
}

/// Prints a cover for music without one: a picture picked by the names, and the names on it.
pub fn print(fonts: &Fonts, name: &str, maker: &str, side: u32) -> Option<Image> {
    let seed = hash(&format!("{maker}|{name}"));
    let w = side as f32;
    let (margin, room) = (0.075 * w, 0.85 * w);
    let mut px = 0.135 * w;
    let mut lines = fonts.wrap(px, name, room, 2);
    if lines.iter().any(|line| line.ends_with('…')) {
        px = 0.1 * w;
        lines = fonts.wrap(px, name, room, 3);
    }
    let small = 0.062 * w;
    let maker = fonts.fit(small, maker, room);
    // The names stand at the bottom, where the picture gets darker.
    let last = w - margin - 0.012 * w - if maker.is_empty() { 0.0 } else { 1.5 * small };
    let first = last - px * lines.len().saturating_sub(1) as f32;
    let shade = (first - 2.8 * px) / w;
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    for row in 0..side {
        for column in 0..side {
            let [x, y] = [column, row].map(|at| (at as f32 + 0.5) / w);
            let mut point = Point { x, y, side: w, color: Color::WHITE };
            pattern(&mut point, seed);
            let dark = ((y - shade) / (first / w - shade)).clamp(0.0, 1.0);
            let dark = dark * dark * (3.0 - 2.0 * dark) * 0.72;
            let [r, g, b, _] = point.color.mix(Color::BLACK, dark).0;
            pixels.extend([r, g, b, 1.0].map(|value| (value * 255.0 + 0.5) as u8));
        }
    }
    let light = Color::hex(INKS[(seed % INKS.len() as u32) as usize][2]);
    for (index, line) in lines.iter().enumerate() {
        let at = (margin, first + px * index as f32);
        print_line(fonts, &mut pixels, side, px, at, Color::WHITE, line);
    }
    print_line(fonts, &mut pixels, side, small, (margin, w - margin), light, &maker);
    Image::new(side, side, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_track_has_a_cover_of_its_own() {
        let covers: Vec<_> = (0..TRACKS.len()).filter_map(|track| own(track, 48)).collect();
        assert_eq!(covers.len(), TRACKS.len());
        for (index, cover) in covers.iter().enumerate() {
            assert!(!cover.is_blank());
            assert!(covers[index + 1..].iter().all(|other| other.pixels != cover.pixels));
        }
        assert!(own(TRACKS.len(), 48).is_none());
        assert_eq!(own(0, 768).map(|cover| cover.pixels.len()), Some(768 * 768 * 4));
    }

    #[test]
    fn music_without_a_cover_gets_one_with_its_names() {
        let fonts = Fonts::new(None);
        let cover = |name, maker| print(&fonts, name, maker, 96).expect("a cover").pixels;
        let waves = cover("Waves", "Zoe");
        assert_eq!(waves, cover("Waves", "Zoe"));
        assert_ne!(waves, cover("Waves", "Abe"));
        cover("", "");
        cover("A name that goes on and on and never seems to find any end at all", "夜の船");
    }

    #[test]
    fn a_line_keeps_its_light_at_every_length() {
        for (from, to) in [(600, 128), (600, 768), (447, 400), (5, 1), (1, 5)] {
            for part in parts(from, to) {
                let sum: f32 = part.iter().map(|(_, much)| much).sum();
                assert!((sum - 1.0).abs() < 1e-4 && part.iter().all(|(at, _)| *at < from));
            }
        }
    }
}

//! R370's wallpaper: three layers of waves, a light in the sky and drifting bubbles.
//!
//! The shapes never change, so the GPU keeps them. A frame only says how far each layer moved.

use crate::theme::{ThemeName, theme};
use crate::tween::ease_in_out;

/// Width of the drawing. Its height depends on the screen, and it always fills it.
pub const WIDTH: f32 = 3840.0;

/// How a triangle is painted.
pub mod paint {
    /// The sky, from its top corner down.
    pub const WATER: f32 = 0.0;
    /// The body of a wave.
    pub const SWELL: f32 = 1.0;
    /// The bright line along a crest. The edge runs from -2 to 2, and the line from -1 to 1.
    pub const THREAD: f32 = 2.0;
    /// Light that fades away from the middle.
    pub const GLEAM: f32 = 3.0;
    /// A bubble.
    pub const PEARL: f32 = 4.0;
    /// A plain round spark.
    pub const SPARK: f32 = 5.0;
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Vertex {
    pub at: [f32; 2],
    /// Position in the gradient, then across a line. For round shapes, the position in them from
    /// -1 to 1.
    pub place: [f32; 2],
    pub paint: f32,
    pub alpha: f32,
    /// Which of the moving groups it belongs to.
    pub group: f32,
}

/// Every layer moves by itself, and so does every bubble.
pub const GROUPS: usize = 21;
const SUN: usize = 1;
const FAR: usize = 2;
const FLOW: usize = 3;
const NEAR: usize = 4;
const DRIFT: usize = 5;

/// One frame. `groups` holds the shift of each group, and how visible it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waves {
    pub theme: ThemeName,
    pub lower: bool,
    pub groups: [[f32; 3]; GROUPS],
}

pub fn height(lower: bool) -> f32 {
    if lower { 2850.0 } else { 2160.0 }
}

/// There and back again: 0 at the start and end of a period and 1 in its middle.
fn swing(time: f64, period: f64) -> f32 {
    let t = (time / period).rem_euclid(1.0) as f32 * 2.0;
    ease_in_out(if t < 1.0 { t } else { 2.0 - t })
}

fn between(from: [f32; 3], to: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
}

impl Waves {
    pub fn at(theme: ThemeName, lower: bool, time: f64) -> Self {
        let mut groups = [[0.0, 0.0, 1.0]; GROUPS];
        groups[SUN] = between([-420.0, -140.0, 0.6], [2200.0, 160.0, 1.0], swing(time, 24.0));
        groups[FAR] = between([400.0, -230.0, 1.0], [-400.0, 60.0, 1.0], swing(time, 16.0));
        groups[FLOW] = between([-320.0, -62.0, 1.0], [350.0, 98.0, 1.0], swing(time, 12.0));
        // This layer is mirrored, so it moves the other way.
        groups[NEAR] = between([235.0, 80.0, 1.0], [-270.0, -90.0, 1.0], swing(time, 8.0));
        let drift = between([0.0, 100.0, 0.46], [75.0, -155.0, 1.0], swing(time, 12.0));
        for (index, group) in groups.iter_mut().skip(DRIFT).enumerate() {
            let (period, start) = (7.0 + (index * 5 % 7) as f64, index as f64 * 0.37);
            let turn = ((time / period + start) * std::f64::consts::TAU).sin_cos();
            let reach = if lower { 0.75 } else { 1.0 };
            *group = [
                drift[0] + turn.1 as f32 * 34.0 * reach,
                drift[1] + turn.0 as f32 * 60.0 * reach,
                drift[2],
            ];
        }
        Self { theme, lower, groups }
    }
}

type Point = [f32; 2];
const ARCH: [Point; 7] = [
    [-640.0, 55.0],
    [530.0, -600.0],
    [710.0, 1010.0],
    [2220.0, 340.0],
    [3730.0, -330.0],
    [3590.0, -190.0],
    [4490.0, 90.0],
];
const SWEEP: [Point; 7] = [
    [-640.0, 340.0],
    [610.0, 780.0],
    [1120.0, -490.0],
    [2180.0, 140.0],
    [3240.0, 770.0],
    [3440.0, 920.0],
    [4490.0, -60.0],
];
const STEPS: usize = 72;

/// Points along a curve made of two Bézier pieces, with the direction at each.
fn trace(curve: &[Point]) -> Vec<(Point, Point)> {
    (0..=2 * STEPS)
        .map(|step| {
            let piece = (step / STEPS).min(1);
            let t = (step - piece * STEPS) as f32 / STEPS as f32;
            let s = 1.0 - t;
            let p = &curve[piece * 3..piece * 3 + 4];
            let at = |i: usize| {
                s * s * s * p[0][i]
                    + 3.0 * s * s * t * p[1][i]
                    + 3.0 * s * t * t * p[2][i]
                    + t * t * t * p[3][i]
            };
            let slope = |i: usize| {
                s * s * (p[1][i] - p[0][i])
                    + 2.0 * s * t * (p[2][i] - p[1][i])
                    + t * t * (p[3][i] - p[2][i])
            };
            let (dx, dy) = (slope(0), slope(1));
            let length = dx.hypot(dy).max(0.001);
            ([at(0), at(1)], [dx / length, dy / length])
        })
        .collect()
}

struct Builder {
    vertices: Vec<Vertex>,
}

impl Builder {
    fn quad(&mut self, corners: [(Point, Point); 4], paint: f32, alpha: f32, group: usize) {
        for corner in [0, 1, 2, 2, 1, 3] {
            let (at, place) = corners[corner];
            self.vertices.push(Vertex { at, place, paint, alpha, group: group as f32 });
        }
    }

    fn round(&mut self, center: Point, radius: Point, paint: f32, alpha: f32, group: usize) {
        let corner =
            |x: f32, y: f32| ([center[0] + x * radius[0], center[1] + y * radius[1]], [x, y]);
        let corners = [corner(-1.0, -1.0), corner(1.0, -1.0), corner(-1.0, 1.0), corner(1.0, 1.0)];
        self.quad(corners, paint, alpha, group);
    }

    /// The body of a wave, down to `floor`.
    fn body(
        &mut self,
        line: &[(Point, Point)],
        place: impl Fn(Point) -> Point,
        alpha: f32,
        group: usize,
    ) {
        const FLOOR: f32 = 2300.0;
        let top = line.iter().map(|(p, _)| p[1]).fold(f32::MAX, f32::min);
        let (left, right) = (line[0].0[0], line[line.len() - 1].0[0]);
        let shade = |p: Point| {
            let (u, v) = ((p[0] - left) / (right - left), (p[1] - top) / (FLOOR - top));
            [(0.1 * u + v) / 1.01, 0.0]
        };
        for pair in line.windows(2) {
            let corner = |x: f32, y: f32| (place([x, y]), shade([x, y]));
            let (a, b) = (pair[0].0, pair[1].0);
            let corners =
                [corner(a[0], a[1]), corner(b[0], b[1]), corner(a[0], FLOOR), corner(b[0], FLOOR)];
            self.quad(corners, paint::SWELL, alpha, group);
        }
    }

    fn line(
        &mut self,
        line: &[(Point, Point)],
        place: impl Fn(Point) -> Point,
        width: f32,
        alpha: f32,
        group: usize,
    ) {
        let (left, right) = (line[0].0[0], line[line.len() - 1].0[0]);
        for pair in line.windows(2) {
            let corner = |(p, d): (Point, Point), side: f32| {
                let at = [p[0] - d[1] * width * side, p[1] + d[0] * width * side];
                (place(at), [(p[0] - left) / (right - left), 2.0 * side])
            };
            let corners = [
                corner(pair[0], -1.0),
                corner(pair[1], -1.0),
                corner(pair[0], 1.0),
                corner(pair[1], 1.0),
            ];
            self.quad(corners, paint::THREAD, alpha, group);
        }
    }
}

/// The whole wallpaper as triangles.
pub fn build(name: ThemeName, lower: bool) -> Vec<Vertex> {
    let h = height(lower);
    let (light, black) = (name == ThemeName::Light, name == ThemeName::Amoled);
    let mut b = Builder { vertices: Vec::new() };
    let corner = |x: f32, y: f32| ([x * WIDTH, y * h], [(0.24 * x + y) / 1.0576, 0.0]);
    let sky = [corner(0.0, 0.0), corner(1.0, 0.0), corner(0.0, 1.0), corner(1.0, 1.0)];
    b.quad(sky, paint::WATER, 1.0, 0);
    if !black {
        b.round([700.0, 410.0], [1670.0, 1150.0], paint::GLEAM, 1.0, SUN);
    }
    let sea = match (lower, black) {
        (true, true) => 2060.0,
        (true, false) => 1790.0,
        (false, true) => 1440.0,
        (false, false) => 1210.0,
    };
    let (arch, sweep) = (trace(&ARCH), trace(&SWEEP));
    let place = |p: Point| [p[0], p[1] + sea];
    b.body(&sweep, place, if black { 0.24 } else { 0.33 }, FAR);
    b.line(&sweep, place, 6.0, 0.7, FAR);
    b.body(&arch, place, if black { 0.38 } else { 0.56 }, FLOW);
    for ray in 0..if black { 6 } else { 4 } {
        let down = move |p: Point| [p[0], p[1] + sea + ray as f32 * 22.0];
        let width = if ray == 0 { 7.0 } else { 3.0 };
        b.line(&arch, down, width, 0.94 / (1.0 + ray as f32 * 0.8), FLOW);
    }
    let mirrored = |p: Point| [WIDTH - p[0], p[1] + sea + 390.0];
    b.body(&sweep, mirrored, if black { 0.27 } else { 0.57 }, NEAR);
    b.line(&sweep, mirrored, 9.0, 1.0, NEAR);
    let shine = if light {
        0.57
    } else if black {
        0.62
    } else {
        0.78
    };
    for index in 0..if lower { 9 } else { 15 } {
        let i = index as f32;
        let x = 100.0 + (i * 977.0) % 3650.0;
        let y = (i * 593.0 + 240.0) % (h - 270.0);
        let radius = if light { 15.0 + i % 5.0 * 7.0 } else { 3.0 + i % 4.0 * 2.0 };
        let group = DRIFT + index;
        if light {
            // Room for the outline.
            let r = radius + 1.5;
            b.round([x, y], [r; 2], paint::PEARL, shine, group);
        } else {
            b.round([x, y], [radius; 2], paint::SPARK, shine, group);
            b.round([x, y], [radius * 5.0; 2], paint::GLEAM, shine, group);
        }
    }
    b.vertices
}

/// Sky, base, deep, crest, glint and accent, as the renderer wants them.
pub fn colors(name: ThemeName) -> [f32; 18] {
    let w = theme(name).waves;
    let all = [w.sky, w.base, w.deep, w.crest, w.glint, w.accent];
    std::array::from_fn(|i| all[i / 3].0[i % 3])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_waves_cover_the_screen_wherever_they_are() {
        for lower in [false, true] {
            let vertices = build(ThemeName::Light, lower);
            for group in [FAR, FLOW, NEAR] {
                let xs = vertices.iter().filter(|v| v.group == group as f32).map(|v| v.at[0]);
                let (low, high) = xs.fold((f32::MAX, f32::MIN), |(l, h), x| (l.min(x), h.max(x)));
                for step in 0..240 {
                    let waves = Waves::at(ThemeName::Light, lower, f64::from(step) * 0.2);
                    let [dx, dy, alpha] = waves.groups[group];
                    assert!(low + dx <= 0.0 && high + dx >= WIDTH, "group {group}");
                    assert!(dy.abs() < 300.0 && alpha == 1.0);
                }
            }
        }
    }
}

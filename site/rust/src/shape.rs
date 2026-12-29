//! Turns flat outlines into solid shapes with flat faces: tiles, folders and the signs on them.
//! The bevels follow three.js, which drew these shapes before (MIT, Copyright three.js authors).

use crate::math::{V3, cross, sub, unit};
use std::f64::consts::{FRAC_PI_2, PI};

type P = [f64; 2];

/// Corners of triangles: three numbers for the place and three for the direction it faces.
#[derive(Default, Clone)]
pub struct Solid {
    pub data: Vec<f32>,
}

impl Solid {
    pub fn corners(&self) -> usize {
        self.data.len() / 6
    }

    fn push(&mut self, [a, b, c]: [V3; 3]) {
        let n = cross(sub(b, a), sub(c, a));
        if n.iter().all(|x| x.abs() < 1e-14) {
            return;
        }
        let n = unit(n);
        for p in [a, b, c] {
            self.data.extend_from_slice(&p);
            self.data.extend_from_slice(&n);
        }
    }

    pub fn triangles(&self) -> impl Iterator<Item = [V3; 3]> + '_ {
        self.data.chunks_exact(18).map(|t| [0, 6, 12].map(|i| [t[i], t[i + 1], t[i + 2]]))
    }

    /// Moves, then scales. A mirrored shape gets its faces turned back to the outside.
    pub fn moved(self, by: V3, size: V3) -> Self {
        let mut out = Self::default();
        let mirrored = size.iter().product::<f32>() < 0.;
        for t in self.triangles() {
            let [a, b, c] = t.map(|p| std::array::from_fn(|i| (p[i] + by[i]) * size[i]));
            out.push(if mirrored { [a, c, b] } else { [a, b, c] });
        }
        out
    }

    /// Leaves out the triangles that lie wholly below `z`.
    pub fn above(self, z: f32) -> Self {
        let mut out = Self::default();
        for t in self.triangles().filter(|t| t.iter().any(|p| p[2] > z)) {
            out.push(t);
        }
        out
    }
}

fn arc(out: &mut Vec<P>, center: P, r: P, tilt: f64, from: f64, sweep: f64, steps: usize) {
    for i in 0..=steps {
        let (sin, cos) = (from + sweep * i as f64 / steps as f64).sin_cos();
        let (x, y) = (r[0] * cos, r[1] * sin);
        let (s, c) = tilt.sin_cos();
        out.push([center[0] + x * c - y * s, center[1] + x * s + y * c]);
    }
}

/// A rectangle with round corners around the middle. `fine` is the number of steps in a corner.
pub fn rounded(w: f64, h: f64, r: f64, fine: usize) -> Vec<P> {
    let (x, y) = (w / 2. - r, h / 2. - r);
    let mut out = Vec::new();
    for (i, at) in [[x, -y], [x, y], [-x, y], [-x, -y]].into_iter().enumerate() {
        arc(&mut out, at, [r, r], 0., (i as f64 - 1.) * FRAC_PI_2, FRAC_PI_2, fine);
    }
    tidy(out)
}

/// Leaves out points that lie on the one before.
fn tidy(points: Vec<P>) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(points.len());
    let same = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9;
    for p in points {
        if out.last().is_none_or(|&last| !same(last, p)) {
            out.push(p);
        }
    }
    while out.len() > 1 && same(out[0], out[out.len() - 1]) {
        out.pop();
    }
    out
}

/// The outlines of an SVG path. `fine` is the number of steps in a curve.
pub fn outlines(path: &str, fine: usize) -> Vec<Vec<P>> {
    let bytes = path.as_bytes();
    let mut i = 0;
    let skip = |i: &mut usize| {
        while bytes.get(*i).is_some_and(|b| b.is_ascii_whitespace() || *b == b',') {
            *i += 1;
        }
    };
    let number = |i: &mut usize| -> f64 {
        skip(i);
        let start = *i;
        let mut dot = false;
        while let Some(&b) = bytes.get(*i) {
            match b {
                b'-' | b'+' if *i == start => {}
                b'.' if !dot => dot = true,
                b'0'..=b'9' => {}
                _ => break,
            }
            *i += 1;
        }
        path[start..*i].parse().unwrap_or(0.)
    };
    let flag = |i: &mut usize| -> bool {
        skip(i);
        *i += 1;
        bytes.get(*i - 1) == Some(&b'1')
    };
    let (mut all, mut line): (Vec<Vec<P>>, Vec<P>) = (Vec::new(), Vec::new());
    let (mut at, mut first, mut command) = ([0.; 2], [0.; 2], b' ');
    loop {
        skip(&mut i);
        let Some(&b) = bytes.get(i) else { break };
        if b.is_ascii_alphabetic() {
            command = b;
            i += 1;
        }
        let from = if command.is_ascii_lowercase() { at } else { [0.; 2] };
        let pair = |i: &mut usize| [from[0] + number(i), from[1] + number(i)];
        match command.to_ascii_uppercase() {
            b'M' => {
                all.push(std::mem::take(&mut line));
                at = pair(&mut i);
                first = at;
                line.push(at);
                // More numbers after a move are lines.
                command = if command == b'm' { b'l' } else { b'L' };
            }
            b'L' => {
                at = pair(&mut i);
                line.push(at);
            }
            b'H' => {
                at[0] = from[0] + number(&mut i);
                line.push(at);
            }
            b'V' => {
                at[1] = from[1] + number(&mut i);
                line.push(at);
            }
            b'Q' => {
                let (b, c) = (pair(&mut i), pair(&mut i));
                for step in 1..=fine {
                    let t = step as f64 / fine as f64;
                    let u = 1. - t;
                    line.push([0, 1].map(|k| u * u * at[k] + 2. * u * t * b[k] + t * t * c[k]));
                }
                at = c;
            }
            b'C' => {
                let (b, c, d) = (pair(&mut i), pair(&mut i), pair(&mut i));
                for step in 1..=fine {
                    let t = step as f64 / fine as f64;
                    let u = 1. - t;
                    line.push([0, 1].map(|k| {
                        u * u * u * at[k] + 3. * u * u * t * b[k] + 3. * u * t * t * c[k] + t * t * t * d[k]
                    }));
                }
                at = d;
            }
            b'A' => {
                let (mut rx, mut ry, tilt) = (number(&mut i), number(&mut i), number(&mut i).to_radians());
                let (large, sweep) = (flag(&mut i), flag(&mut i));
                let to = pair(&mut i);
                let (sin, cos) = tilt.sin_cos();
                let half = [(at[0] - to[0]) / 2., (at[1] - to[1]) / 2.];
                let p = [cos * half[0] + sin * half[1], cos * half[1] - sin * half[0]];
                let grow = (p[0] / rx).powi(2) + (p[1] / ry).powi(2);
                if grow > 1. {
                    (rx, ry) = (rx * grow.sqrt(), ry * grow.sqrt());
                }
                let d = (rx * p[1]).powi(2) + (ry * p[0]).powi(2);
                let k = (((rx * ry).powi(2) - d) / d).max(0.).sqrt() * if large == sweep { -1. } else { 1. };
                let c = [k * rx * p[1] / ry, -k * ry * p[0] / rx];
                let middle = [(at[0] + to[0]) / 2., (at[1] + to[1]) / 2.];
                let center = [cos * c[0] - sin * c[1] + middle[0], sin * c[0] + cos * c[1] + middle[1]];
                let start = ((p[1] - c[1]) / ry).atan2((p[0] - c[0]) / rx);
                let mut span = ((-p[1] - c[1]) / ry).atan2((-p[0] - c[0]) / rx) - start;
                if sweep && span < 0. {
                    span += 2. * PI;
                } else if !sweep && span > 0. {
                    span -= 2. * PI;
                }
                arc(&mut line, center, [rx, ry], tilt, start, span, 2 * fine);
                at = to;
            }
            _ => {
                at = first;
                all.push(std::mem::take(&mut line));
                line.push(first);
            }
        }
    }
    all.push(line);
    all.into_iter().map(tidy).filter(|line| line.len() > 2).collect()
}

fn area(line: &[P]) -> f64 {
    let next = line.iter().cycle().skip(1);
    line.iter().zip(next).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.
}

fn inside(p: P, line: &[P]) -> bool {
    let next = line.iter().cycle().skip(1);
    line.iter().zip(next).filter(|(a, b)| {
        (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
    }).count() % 2 == 1
}

/// Where a corner goes when the outline grows by one.
fn grown(line: &[P], i: usize) -> P {
    let n = line.len();
    let (p, before, after) = (line[i], line[(i + n - 1) % n], line[(i + 1) % n]);
    let (a, b) = ([p[0] - before[0], p[1] - before[1]], [after[0] - p[0], after[1] - p[1]]);
    let (la, lb) = (a[0].hypot(a[1]), b[0].hypot(b[1]));
    let bend = a[0] * b[1] - a[1] * b[0];
    if bend.abs() < f64::EPSILON {
        return [-a[1] / la, a[0] / la];
    }
    let s = [before[0] - a[1] / la, before[1] + a[0] / la];
    let e = [after[0] - b[1] / lb, after[1] + b[0] / lb];
    let along = ((e[0] - s[0]) * b[1] - (e[1] - s[1]) * b[0]) / bend;
    let to = [s[0] + a[0] * along - p[0], s[1] + a[1] * along - p[1]];
    let far = to[0] * to[0] + to[1] * to[1];
    let by = if far <= 2. { 1. } else { (far / 2.).sqrt() };
    [to[0] / by, to[1] / by]
}

/// Gives an outline a depth, from 0 to `depth`, with a round edge of `bevel` outside of it.
/// Outlines inside another one are holes in it.
pub fn solid(lines: Vec<Vec<P>>, depth: f64, bevel: f64, fine: usize) -> Solid {
    let mut out = Solid::default();
    let deep: Vec<usize> = (0..lines.len())
        .map(|i| (0..lines.len()).filter(|&j| i != j && inside(lines[i][0], &lines[j])).count())
        .collect();
    let fine = if bevel > 0. { fine } else { 0 };
    // How far each layer sticks out, and its height, from the back to the front.
    let mut layers: Vec<(f64, f64)> = Vec::new();
    let edge = |b: usize| (b as f64 / fine as f64 * FRAC_PI_2).sin_cos();
    layers.extend((0..fine).map(|b| (bevel * edge(b).0, -bevel * edge(b).1)));
    layers.extend([(bevel, 0.), (bevel, depth)]);
    layers.extend((0..fine).rev().map(|b| (bevel * edge(b).0, depth + bevel * edge(b).1)));
    for (i, line) in lines.iter().enumerate().filter(|(i, _)| deep[*i] % 2 == 0) {
        let holes = (0..lines.len()).filter(|&j| deep[j] == deep[i] + 1 && inside(lines[j][0], line));
        let mut rings = vec![line.clone()];
        rings.extend(holes.map(|j| lines[j].clone()));
        for (k, ring) in rings.iter_mut().enumerate() {
            // The outer line goes one way around, the holes the other way.
            if (area(ring) > 0.) == (k == 0) {
                ring.reverse();
            }
        }
        let moves: Vec<Vec<P>> = rings.iter().map(|r| (0..r.len()).map(|i| grown(r, i)).collect()).collect();
        let flat: Vec<f64> = rings.iter().flatten().flatten().copied().collect();
        let mut starts = Vec::new();
        let mut n = 0;
        for ring in &rings {
            starts.push(n);
            n += ring.len();
        }
        let lid = earcutr::earcut(&flat, &starts[1..], 2).unwrap_or_default();
        let corner = |i: usize, z: f64| [flat[2 * i] as f32, flat[2 * i + 1] as f32, z as f32];
        let (back, front) = (layers[0].1, layers[layers.len() - 1].1);
        for t in lid.chunks_exact(3) {
            let up = |z| [corner(t[0], z), corner(t[1], z), corner(t[2], z)];
            let [a, b, c] = up(front);
            let faces_front = cross(sub(b, a), sub(c, a))[2] > 0.;
            let [d, e, f] = up(back);
            out.push(if faces_front { [a, b, c] } else { [a, c, b] });
            out.push(if faces_front { [d, f, e] } else { [d, e, f] });
        }
        for (ring, moves) in rings.iter().zip(&moves) {
            let at = |i: usize, (wide, z): (f64, f64)| {
                let i = i % ring.len();
                [(ring[i][0] + moves[i][0] * wide) as f32, (ring[i][1] + moves[i][1] * wide) as f32, z as f32]
            };
            for i in 0..ring.len() {
                for pair in layers.windows(2) {
                    let (a, b) = (at(i + 1, pair[0]), at(i, pair[0]));
                    let (c, d) = (at(i, pair[1]), at(i + 1, pair[1]));
                    out.push([a, b, d]);
                    out.push([b, c, d]);
                }
            }
        }
    }
    out
}

/// One tile, from its top at 0 down. Nobody sees its underside.
pub fn tile(size: f64, depth: f64, r: f64, bevel: f64, fine: usize) -> Solid {
    let line = rounded(size - 2. * bevel, size - 2. * bevel, r - bevel, 2 * (fine + 1));
    solid(vec![line], depth, bevel, fine).moved([0., 0., (-depth - bevel) as f32], [1.; 3])
}

/// A sign for the top of a tile.
pub fn glyph(path: &str, size: f32) -> Solid {
    let by = size / 24.;
    solid(outlines(path, 4), 1.4, 0., 0).moved([-12., -12., 0.], [by, -by, by])
}

/// A ball with smooth sides. It keeps the direction in each corner, so it isn't made of flat faces.
pub fn ball(around: usize, down: usize) -> Solid {
    let at = |i: usize, j: usize| -> V3 {
        let (u, v) = (i as f32 / around as f32 * std::f32::consts::TAU, j as f32 / down as f32 * std::f32::consts::PI);
        [-u.cos() * v.sin(), v.cos(), u.sin() * v.sin()]
    };
    let mut out = Solid::default();
    for j in 0..down {
        for i in 0..around {
            let (a, b, c, d) = (at(i + 1, j), at(i, j), at(i, j + 1), at(i + 1, j + 1));
            for p in [a, b, d, b, c, d] {
                out.data.extend_from_slice(&p);
                out.data.extend_from_slice(&p);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::dot;

    /// The volume is only right when every face looks outward and nothing is missing.
    fn volume(s: &Solid) -> f32 {
        s.triangles().map(|[a, b, c]| dot(a, cross(b, c)) / 6.).sum()
    }

    #[test]
    fn a_box_is_closed() {
        let s = solid(vec![vec![[0., 0.], [2., 0.], [2., 1.], [0., 1.]]], 3., 0., 0);
        assert_eq!(s.corners(), 36);
        assert!((volume(&s) - 6.).abs() < 1e-5, "{}", volume(&s));
    }

    #[test]
    fn a_hole_is_empty() {
        let s = solid(outlines("M0 0H4V4H0ZM1 1H3V3H1Z", 4), 1., 0., 0);
        assert!((volume(&s) - 12.).abs() < 1e-5, "{}", volume(&s));
    }

    #[test]
    fn a_mirrored_shape_still_faces_out() {
        let s = solid(outlines("M0 0H4V4H0Z", 4), 1., 0.2, 3);
        let before = volume(&s);
        assert!(before > 16.);
        assert!((volume(&s.moved([0.; 3], [1., -1., 1.])) - before).abs() < 1e-3);
    }

    #[test]
    fn a_circle_is_round() {
        let line = &outlines("M10 0a10 10 0 1 0 .01 0Z", 8)[0];
        assert!((area(line).abs() - PI * 100.).abs() < 10., "{}", area(line));
    }

    #[test]
    fn a_tile_ends_at_its_top() {
        let s = tile(0.94, 2.8, 0.21, 0.07, 3);
        let high = s.triangles().flatten().map(|p| p[2]).fold(f32::MIN, f32::max);
        let wide = s.triangles().flatten().map(|p| p[0]).fold(f32::MIN, f32::max);
        assert!(high.abs() < 1e-5 && (wide - 0.47).abs() < 1e-5, "{high} {wide}");
    }
}

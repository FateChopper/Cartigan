//! Small vectors and matrices. A matrix is stored by columns, as WebGL wants it.

pub type V3 = [f32; 3];
pub type M4 = [f32; 16];

pub const ONE: M4 = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: V3, by: f32) -> V3 {
    a.map(|x| x * by)
}
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn unit(a: V3) -> V3 {
    scale(a, 1. / dot(a, a).sqrt().max(1e-12))
}

pub fn mul(a: &M4, b: &M4) -> M4 {
    std::array::from_fn(|i| (0..4).map(|k| a[k * 4 + i % 4] * b[i / 4 * 4 + k]).sum())
}
pub fn point(m: &M4, p: V3) -> V3 {
    add(turn(m, p), [m[12], m[13], m[14]])
}
/// Turns and scales a direction, but doesn't move it.
pub fn turn(m: &M4, p: V3) -> V3 {
    std::array::from_fn(|i| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2])
}

/// Places something: first its size, then its turn around x, y and z, then its position.
pub fn place(at: V3, turn: V3, size: f32) -> M4 {
    let ([a, c, e], [b, d, f]) = (turn.map(f32::cos), turn.map(f32::sin));
    let s = size;
    [
        c * e * s, (a * f + b * e * d) * s, (b * f - a * e * d) * s, 0.,
        -c * f * s, (a * e - b * f * d) * s, (b * e + a * f * d) * s, 0.,
        d * s, -b * c * s, a * c * s, 0.,
        at[0], at[1], at[2], 1.,
    ]
}

/// The inverse of a matrix that only turns, moves and scales evenly.
pub fn undo(m: &M4) -> M4 {
    let by = 1. / dot([m[0], m[1], m[2]], [m[0], m[1], m[2]]).max(1e-12);
    let mut out = ONE;
    for i in 0..3 {
        for j in 0..3 {
            out[j * 4 + i] = m[i * 4 + j] * by;
        }
    }
    let back = turn(&out, [m[12], m[13], m[14]]);
    [out[12], out[13], out[14]] = scale(back, -1.);
    out
}

/// A camera or a light at `eye` that looks at `to`, as a placement.
pub fn look(eye: V3, to: V3) -> M4 {
    let z = unit(sub(eye, to));
    let x = unit(cross([0., 1., 0.], z));
    let y = cross(z, x);
    [x[0], x[1], x[2], 0., y[0], y[1], y[2], 0., z[0], z[1], z[2], 0., eye[0], eye[1], eye[2], 1.]
}

/// `view` is the whole angle from bottom to top in degrees.
pub fn lens(view: f32, aspect: f32, near: f32, far: f32) -> M4 {
    let f = 1. / (view.to_radians() / 2.).tan();
    let d = near - far;
    [f / aspect, 0., 0., 0., 0., f, 0., 0., 0., 0., (far + near) / d, -1., 0., 0., 2. * far * near / d, 0.]
}

/// A view without perspective, `half` wide to each side.
pub fn flat(half: f32, near: f32, far: f32) -> M4 {
    let d = near - far;
    [1. / half, 0., 0., 0., 0., 1. / half, 0., 0., 0., 0., 2. / d, 0., 0., 0., (far + near) / d, 1.]
}

/// The 3 by 3 part, for normals.
pub fn part(m: &M4) -> [f32; 9] {
    [m[0], m[1], m[2], m[4], m[5], m[6], m[8], m[9], m[10]]
}

/// A color such as "#1f78e6" in linear light.
pub fn color(hex: &str) -> V3 {
    raw(hex).map(|c| if c < 0.04045 { c * 0.077_399_38 } else { (c * 0.947_867_3 + 0.052_132_7).powf(2.4) })
}
/// The same without the change to linear light.
pub fn raw(hex: &str) -> V3 {
    let all = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
    [16, 8, 0].map(|by| (all >> by & 255) as f32 / 255.)
}

/// Makes a color lighter or darker without a change of its hue.
pub fn lighter(c: V3, by: f32) -> V3 {
    let (high, low) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let (light, d) = ((high + low) / 2., high - low);
    let (mut hue, mut full) = (0., 0.);
    if d > 0. {
        full = if light <= 0.5 { d / (high + low) } else { d / (2. - high - low) };
        hue = if high == c[0] {
            (c[1] - c[2]) / d + if c[1] < c[2] { 6. } else { 0. }
        } else if high == c[1] {
            (c[2] - c[0]) / d + 2.
        } else {
            (c[0] - c[1]) / d + 4.
        } / 6.;
    }
    let light = (light + by).clamp(0., 1.);
    if full == 0. {
        return [light; 3];
    }
    let p = if light <= 0.5 { light * (1. + full) } else { light + full - light * full };
    let q = 2. * light - p;
    [hue + 1. / 3., hue, hue - 1. / 3.].map(|t: f32| {
        let t = t.rem_euclid(1.);
        if t < 1. / 6. {
            q + (p - q) * 6. * t
        } else if t < 0.5 {
            p
        } else if t < 2. / 3. {
            q + (p - q) * 6. * (2. / 3. - t)
        } else {
            q
        }
    })
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_goes_back() {
        let m = place([1., -2., 3.], [0.4, -0.7, 0.2], 1.7);
        let there = point(&m, [0.3, 0.5, -0.9]);
        let back = point(&undo(&m), there);
        assert!(back.iter().zip([0.3, 0.5, -0.9]).all(|(a, b)| (a - b).abs() < 1e-5), "{back:?}");
    }

    #[test]
    fn a_color_keeps_its_hue() {
        let c = color("#1f86ec");
        let same = lighter(c, 0.);
        assert!(c.iter().zip(same).all(|(a, b)| (a - b).abs() < 1e-5));
        assert!(lighter(c, 0.05).iter().sum::<f32>() > c.iter().sum());
    }
}

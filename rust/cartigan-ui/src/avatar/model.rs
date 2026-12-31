//! Split from `avatar.rs` so this part can be read on its own.

use super::*;
use crate::theme::Color;
use std::f32::consts::{PI, TAU};

// Everything together -----------------------------------------------------------------------------

/// From -1 to 1.
pub(super) fn step(look: &Look, part: usize) -> f32 {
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
        let (crop, tail) = parts::HAIR[usize::from(look[HAIR])];
        let crop = parts::part(crop, large);
        mesh.paint(0, |point| {
            let [x, y, z] = point.at;
            let down = (y / skull.high).clamp(-1.0, 1.0).acos();
            point.open = crop.shade.at(x.atan2(z), down);
            wear::complexion(point, skull);
        });
        let ear = parts::part(parts::EAR, large);
        // Long hair lies over the ears.
        let sides: &[f32] = if parts::OVER_EARS.contains(&look[HAIR]) { &[] } else { &[-1.0, 1.0] };
        for &side in sides {
            let (wide, _) = skull.ring(-0.06);
            mesh.put(&ear, &[head], |dot| {
                let ([x, y, z], [nx, ny, nz]) = (dot.at, dot.normal);
                let at = [side * (x + wide - 0.045), y - 0.07, z - 0.07];
                (at, [side * nx, ny, nz], at)
            });
        }

        let eyes = -0.03 + 0.14 * step(look, EYE_HEIGHT);
        let gap = 0.335 + 0.10 * step(look, EYE_GAP);
        let lips = -0.51 + 0.13 * step(look, MOUTH_HEIGHT);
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
        (pen.middle, pen.size) = ((0.0, lips), 0.25 * size);
        pen.bone = MOUTHS;
        mouth(&mut pen, look[MOUTH], color(MOUTH_COLOR, &LIPS));
        (pen.bone, pen.layer) = (SMILE, LAYER);
        mouth(&mut pen, 1, color(MOUTH_COLOR, &LIPS));
        for side in [-1.0, 1.0] {
            (pen.side, pen.layer, pen.bone) = (side, LAYER, LIDS);
            (pen.middle, pen.size) =
                ((side * gap, eyes), 0.188 * (1.0 + 0.42 * step(look, EYE_SIZE)));
            eye(&mut pen, look[EYES], color(EYE_COLOR, &IRISES), skin);
            (pen.bone, pen.layer) = (GLAD, LAYER);
            eye(&mut pen, 4, INK, skin);
            (pen.bone, pen.layer) = (SHUT, LAYER);
            eye(&mut pen, 16, INK, skin);
            pen.bone = FOREHEAD;
            pen.layer = 6.0 * LAYER;
            let place = 0.32 + 0.13 * step(look, BROW_HEIGHT);
            pen.middle = (side * (0.345 + 0.11 * step(look, BROW_GAP)), place);
            pen.size = 0.21 * (1.0 + 0.4 * step(look, BROW_SIZE));
            pen.kind = Kind::Hair;
            brow(&mut pen, look[BROWS], hairy.mix(Color::hex(0x3a2016), 0.34));
            pen.kind = Kind::Paint;
        }
        let place = -0.22 + 0.12 * step(look, NOSE_HEIGHT);
        let from = mesh.points.len();
        nose(
            &mut mesh,
            skull,
            look[NOSE],
            1.0 + 0.45 * step(look, NOSE_SIZE),
            place,
            skin,
            detail / 2 + 2,
        );
        mesh.paint(from, |point| point.quiet = true);
        beard(&mut mesh, skull, look[BEARD], lips, hairy, skin, detail);
        let locks = Stuff { color: hairy, bone: ANY, shine: 0.4, kind: Kind::Hair };
        mesh.put(&crop, &[locks], |dot| {
            let (at, normal) = skull.fit(wear::press(look[HAT], dot.at), dot.normal);
            (at, normal, dot.way)
        });
        let worn = wear::hat(&mut mesh, skull, look, &crop, large);
        mesh.paint(0, |point| {
            // Under a hat it is darker, also on the hair.
            if point.bone == HEAD && matches!(point.kind, Kind::Skin) {
                let [x, y, z] = point.at;
                let down = (y / skull.high).clamp(-1.0, 1.0).acos();
                point.open = point.open.min(worn.shade.at(x.atan2(z), down));
            }
        });
        glasses(
            &mut mesh,
            skull,
            look[GLASSES],
            (gap, eyes),
            color(GLASSES_COLOR, &FRAMES),
            detail,
        );

        // The body, from the feet at 0 up to the neck.
        let frame = wear::body(&mut mesh, look, large);
        let slope = |y: f32| (skull.front(0.0, y + 0.03) - skull.front(0.0, y - 0.03)) / 0.06;
        Self {
            // Boxed first, or it could keep all the room of the longer points it's made from.
            points: mesh.points.into_iter().map(Corner::from).collect::<Box<[_]>>().into(),
            triangles: mesh.triangles.into_boxed_slice().into(),
            neck: frame.top + 0.93 * skull.high,
            eyes,
            mouth: lips,
            slopes: [slope(eyes), slope(lips)],
            brows: skull.front(gap, 0.33),
            frame,
            tail: tail.unwrap_or_default(),
        }
    }
}

pub(super) fn marks(pen: &mut Pen, design: u8) {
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
        8 => {
            // A star on one cheek.
            let star = Color::hex(0xf7c93c);
            for turn in 0..5 {
                let (sin, cos) = (turn as f32 * TAU / 5.0).sin_cos();
                let (tip, at) = ((0.5 + 0.1 * sin, -0.34 + 0.1 * cos), (0.5, -0.34));
                pen.line(at, ((at.0 + tip.0) / 2.0, (at.1 + tip.1) / 2.0), tip, (0.075, 0.0), star);
            }
        }
        9 => {
            // A heart on one cheek.
            let red = Color::hex(0xe8455e);
            pen.line((0.5, -0.41), (0.46, -0.37), (0.462, -0.325), (0.02, 0.075), red);
            pen.line((0.5, -0.41), (0.54, -0.37), (0.538, -0.325), (0.02, 0.075), red);
        }
        10 => {
            // Freckles, also over the nose.
            let brown = Color::hex(0xb06a44);
            let all = [
                (0.12, -0.12),
                (0.2, -0.2),
                (0.28, -0.13),
                (0.34, -0.23),
                (0.44, -0.18),
                (0.5, -0.28),
                (0.25, -0.3),
                (0.4, -0.33),
            ];
            for side in [-1.0, 1.0] {
                for (index, (x, y)) in all.into_iter().enumerate() {
                    let y = y + 0.012 * side;
                    let size = if index % 3 == 0 { 0.016 } else { 0.021 };
                    pen.oval((side * x, y), (size, 0.9 * size), brown, 0.0);
                }
            }
        }
        11 => {
            // Rosy circles, like a doll's.
            for side in [-1.0, 1.0] {
                pen.oval((side * 0.52, -0.32), (0.12, 0.12), Color::hex(0xee6a72), 0.0);
            }
        }
        12 => {
            // Whiskers.
            let ink = INK.mix(LIGHT, 0.1);
            for side in [-1.0, 1.0] {
                for (y, end) in [(-0.24, -0.18), (-0.33, -0.33), (-0.42, -0.48)] {
                    let over = (side * 0.58, (y + end) / 2.0 + 0.01);
                    pen.line((side * 0.42, y), over, (side * 0.74, end), (0.032, 0.014), ink);
                }
            }
        }
        13 => {
            // A scar over one brow and cheek.
            let pale = Color::hex(0xc97a68);
            pen.line((0.5, 0.36), (0.45, 0.24), (0.46, 0.17), (0.034, 0.034), pale);
            pen.line((0.44, -0.18), (0.45, -0.3), (0.51, -0.4), (0.034, 0.022), pale);
        }
        14 => {
            // Painted in two colors, as at a match.
            for side in [-1.0, 1.0] {
                for (y, paint) in [(-0.25, 0xe0393e), (-0.33, 0xf6f7f9), (-0.41, 0xe0393e)] {
                    let line = [(0.42, y), (0.53, y + 0.005), (0.64, y + 0.02)];
                    let [from, over, to] = line.map(|(x, y)| (side * x, y));
                    pen.line(from, over, to, (0.076, 0.076), Color::hex(paint));
                }
            }
        }
        15 => {
            // A bolt on one cheek.
            let yellow = Color::hex(0xffc928);
            pen.line((0.56, -0.2), (0.51, -0.26), (0.47, -0.33), (0.03, 0.055), yellow);
            pen.line((0.47, -0.32), (0.51, -0.325), (0.55, -0.32), (0.05, 0.05), yellow);
            pen.line((0.54, -0.32), (0.5, -0.38), (0.45, -0.46), (0.055, 0.0), yellow);
        }
        _ => {}
    }
}

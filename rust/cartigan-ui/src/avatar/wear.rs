//! What a character wears: its body with the clothes on it, and what it has on its head.

use std::f32::consts::{PI, TAU};

use super::grain::Kind;
use super::{
    ARMS, BODY, FORES, HAT, HAT_COLOR, HATS, HEAD, HEIGHT, LEGS, Look, Mesh, OUTFIT, P, Point,
    SHIRT, SHIRTS, SKIN, SKINS, Skull, Stuff, TROUSERS, TROUSERS_COLORS, V3, smooth, step,
};
use super::{BUILD, bend};
use crate::theme::Color;
use crate::tween::mix;

const TEE: u8 = 1;
const STRIPES: u8 = 2;
const HOODIE: u8 = 3;
const JACKET: u8 = 4;
const SMART: u8 = 5;
const DUNGAREES: u8 = 6;
const DRESS: u8 = 7;

/// Height from the hip to the neck, and half the width and depth there.
const TORSO: [(f32, f32, f32); 8] = [
    (0.0, 0.49, 0.37),
    (0.14, 0.52, 0.395),
    (0.34, 0.505, 0.385),
    (0.54, 0.47, 0.365),
    (0.72, 0.425, 0.34),
    (0.86, 0.345, 0.29),
    (0.95, 0.24, 0.22),
    (1.0, 0.15, 0.15),
];

/// The upper body from its hem to the neck. Clothes lie on its surface.
#[derive(Clone, Copy)]
struct Torso {
    low: f32,
    high: f32,
    wide: f32,
}

impl Torso {
    /// Half the width and depth at a share of its height, without corners between the rings.
    fn ring(&self, share: f32) -> (f32, f32) {
        let last = TORSO.len() - 1;
        let next = TORSO.iter().position(|ring| ring.0 >= share).unwrap_or(last).clamp(1, last);
        let at = |i: usize| TORSO[i.min(last)];
        let (a, b, c, d) = (at(next.saturating_sub(2)), at(next - 1), at(next), at(next + 1));
        let long = c.0 - b.0;
        let t = ((share - b.0) / long).clamp(0.0, 1.0);
        let curve = |a: P, b: P, c: P, d: P| {
            let slope = |from: P, to: P| (to.1 - from.1) / (to.0 - from.0).max(1e-3) * long;
            let (m, n) = (slope(a, c), slope(b, d));
            let (t2, t3) = (t * t, t * t * t);
            b.1 * (2.0 * t3 - 3.0 * t2 + 1.0)
                + m * (t3 - 2.0 * t2 + t)
                + c.1 * (3.0 * t2 - 2.0 * t3)
                + n * (t3 - t2)
        };
        let wide = curve((a.0, a.1), (b.0, b.1), (c.0, c.1), (d.0, d.1));
        let deep = curve((a.0, a.2), (b.0, b.2), (c.0, c.2), (d.0, d.2));
        (wide * self.wide, deep * self.wide)
    }

    fn y(&self, share: f32) -> f32 {
        mix(self.low, self.high, share)
    }

    /// The surface around from the front, `lift` outside of it.
    fn at(&self, around: f32, share: f32, lift: f32) -> V3 {
        let (wide, deep) = self.ring(share);
        let (sin, cos) = around.sin_cos();
        [(wide + lift) * sin, self.y(share), (deep + lift) * cos]
    }

    /// Something soft that lies on it, between two angles and two heights.
    fn patch(&self, mesh: &mut Mesh, (left, right): P, (low, top): P, lift: f32, stuff: Stuff) {
        mesh.sheet((14, 14), false, stuff, |u, v| {
            let edge = (u.min(1.0 - u).min(v.min(1.0 - v)) * 9.0).min(1.0);
            let puff = lift * (1.0 - (1.0 - edge).powi(2)).sqrt() - 0.004 * (1.0 - edge);
            self.at(mix(left, right, u), mix(low, top, v), puff)
        });
    }

    /// A flat star on the chest.
    fn star(&self, mesh: &mut Mesh, share: f32, size: f32, stuff: Stuff) {
        let (_, deep) = self.ring(share);
        mesh.sheet((40, 4), true, stuff, |u, v| {
            let turn = u * TAU;
            // Straight sides between five points and the corners between them.
            let part = (u * 5.0 + 0.5).rem_euclid(1.0) - 0.5;
            let long = mix(1.0, 0.5, (part.abs() * 2.0).powf(0.8));
            let (x, up) = (turn.sin() * long * v * size, turn.cos() * long * v * size);
            self.at(x / deep.max(0.1), share + up / (self.high - self.low), 0.012)
        });
    }
}

/// A soft ring around the vertical axis. `thick` can change on the way around.
fn hoop(
    mesh: &mut Mesh,
    detail: usize,
    stuff: Stuff,
    middle: impl Fn(f32) -> V3,
    thick: impl Fn(f32) -> f32,
) {
    mesh.sheet((3 * detail, 8), true, stuff, |u, v| {
        let around = u * TAU - PI;
        let [x, y, z] = middle(around);
        let (sin, cos) = (v * TAU).sin_cos();
        let round = thick(around);
        [x + around.sin() * cos * round, y + sin * round, z + around.cos() * cos * round]
    });
}

/// Soft folds of a shirt: where it bunches up above its hem, and from under the arms to the middle.
fn creases(around: f32, share: f32) -> f32 {
    let low = (-((share - 0.13) / 0.1).powi(2)).exp();
    let bunch = (share * 62.0 + 1.7 * (around * 2.0).sin() + 0.9 * (around * 5.0).cos()).sin();
    let side = smooth(0.5, 1.3, around.abs()) * smooth(2.7, 1.9, around.abs());
    let high = (-((share - 0.62) / 0.13).powi(2)).exp();
    let pull = (share * 40.0 + 5.0 * around.abs()).sin();
    0.017 * low * bunch + 0.012 * high * side * pull
}

/// How a body is put together, for whatever moves it.
pub(super) struct Frame {
    pub top: f32,
    pub hip: f32,
    pub shoulder: P,
    pub elbow: f32,
}

pub(super) fn body(mesh: &mut Mesh, look: &Look, detail: usize) -> Frame {
    let tall = 1.0 + 0.2 * step(look, HEIGHT);
    let wide = 1.0 + 0.3 * step(look, BUILD);
    let color = |part: usize, colors: &[u32]| Color::hex(colors[usize::from(look[part])]);
    let (main, below) = (color(SHIRT, &SHIRTS), color(TROUSERS, &TROUSERS_COLORS));
    let skin = Stuff { color: color(SKIN, &SKINS), bone: BODY, shine: 0.2, kind: Kind::Skin };
    let outfit = look[OUTFIT];
    let kind = if outfit == 0 { Kind::Knit } else { Kind::Jersey };
    let cloth = |color: Color, bone: usize| Stuff { color, bone, shine: 0.12, kind };
    let light = main.luminance() > 0.75;
    let white = Color::hex(0xf6f7f9);
    // Light clothes get a dark second color, and all the others a white one.
    let second = if light { Color::hex(0x3a4356) } else { white };
    let deeper = main.mix(Color::BLACK, 0.16);

    let hip = 0.82 * tall;
    let top = 1.98 * tall;
    let torso = Torso { low: hip - 0.1, high: top + 0.1, wide };
    legs(mesh, look, detail, (hip, tall, wide), Stuff { kind: Kind::Twill, ..cloth(below, LEGS) });

    // The shirt, and its folded lower edge.
    let shirt = match outfit {
        JACKET => white,
        _ => main,
    };
    let from = mesh.points.len();
    mesh.sheet((3 * detail, 3 * detail), true, cloth(shirt, BODY), |u, v| {
        let share = ((v - 0.08) / 0.92).max(0.0);
        let [x, y, z] = torso.at(u * TAU - PI, share, 0.0);
        let shut = (v / 0.08).min(1.0);
        let fold = 1.0 + creases(u * TAU - PI, share) * shut;
        [x * shut * fold, y - 0.03 * (1.0 - (1.0 - shut).powi(2)) + 0.03, z * shut * fold]
    });
    if outfit == STRIPES {
        let (low, high) = (torso.low, torso.high);
        mesh.paint(from, |point| {
            let share = (point.at[1] - low) / (high - low);
            let wave = ((share * 5.6 + 0.1) * TAU).sin();
            blend(point, second, smooth(-0.12, 0.12, wave) * smooth(0.06, 0.09, share));
        });
    }
    // The head keeps the light away from the shoulders.
    mesh.paint(from, |point| {
        let share = (point.at[1] - torso.low) / (torso.high - torso.low);
        darken(point, 0.34 * smooth(0.62, 0.98, share) + 0.12 * smooth(0.12, 0.0, share));
    });

    let sleeve = if outfit == JACKET { main } else { shirt };
    let sleeves = if outfit == JACKET { Kind::Twill } else { kind };
    let limb = 0.165 * (0.5 + 0.5 * wide);
    let elbow = 0.37 * tall;
    let bare = matches!(outfit, TEE | DUNGAREES | DRESS);
    for (index, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        // An arm hangs down from its shoulder, and its lower half from the elbow.
        let (arm, fore) = (ARMS[index], FORES[index]);
        let on = |stuff: Stuff, bone: usize| Stuff { bone, ..stuff };
        let from = mesh.points.len();
        let small = detail / 2 + 3;
        let own = if bare { skin } else { Stuff { kind: sleeves, ..cloth(sleeve, arm) } };
        mesh.limb(
            small,
            [0.0; 3],
            [0.0, -elbow, 0.0],
            (0.98 * limb, 0.86 * limb),
            on(if bare { skin } else { own }, arm),
        );
        if bare {
            let short = cloth(sleeve, arm);
            mesh.limb(small, [0.0; 3], [0.0, -0.17, 0.0], (1.1 * limb, 1.12 * limb), short);
        }
        mesh.limb(
            small,
            [0.0; 3],
            [0.0, -elbow + 0.02, 0.0],
            (0.86 * limb, 0.78 * limb),
            on(own, fore),
        );
        if outfit == STRIPES {
            mesh.paint(from, |point| {
                let wave = ((point.at[1] * 4.3 + 0.35) * TAU).sin();
                blend(point, second, smooth(-0.15, 0.15, wave));
            });
        }
        let wrist = -elbow - 0.02;
        if !bare {
            let edge = if outfit == SMART { white } else { sleeve.mix(Color::BLACK, 0.1) };
            let cuff = Stuff { kind: Kind::Rib, ..cloth(edge, fore) };
            let round = 0.72 * limb;
            hoop(mesh, small, cuff, |a| [a.sin() * round, wrist, a.cos() * round], |_| 0.045);
        }
        // A mitten with a thumb that points to the front.
        let hand = on(skin, fore);
        mesh.ball(small, [side * 0.005, wrist - 0.13, 0.01], [0.135, 0.165, 0.15], hand);
        let thumb = [side * -0.045, wrist - 0.12, 0.17];
        mesh.limb(small, [side * -0.03, wrist - 0.06, 0.06], thumb, (0.07, 0.055), hand);
    }

    clothes(mesh, &torso, (outfit, kind), detail, [main, second, deeper, below]);
    if outfit == DRESS {
        let from = mesh.points.len();
        let (low, high) = (0.42 * tall, torso.y(0.46));
        mesh.sheet((4 * detail, 14), true, cloth(main, BODY), |u, v| {
            let around = u * TAU;
            let (w, d) = torso.ring(0.46);
            let open = (1.0 - v).powf(0.8);
            let fold = 1.0 + 0.045 * (around * 9.0).cos() * open;
            let (w, d) = (mix(w + 0.012, 0.74 * wide, open), mix(d + 0.012, 0.62 * wide, open));
            [w * fold * around.sin(), mix(low, high, v), d * fold * around.cos()]
        });
        mesh.paint(from, |point| darken(point, 0.12 * smooth(0.3, 1.0, fall(point, low, high))));
    }
    Frame { top, hip, shoulder: (0.335 * wide, mix(hip, top, 0.81)), elbow }
}

fn fall(point: &Point, low: f32, high: f32) -> f32 {
    (point.at[1] - low) / (high - low)
}

fn legs(
    mesh: &mut Mesh,
    look: &Look,
    detail: usize,
    (hip, tall, wide): (f32, f32, f32),
    trousers: Stuff,
) {
    // Below a dress there are tights in the same color.
    let slim = if look[OUTFIT] == DRESS { 0.8 } else { 1.0 };
    for side in [-1.0, 1.0] {
        let x = side * 0.235 * wide;
        let from = mesh.points.len();
        let w = slim * wide;
        mesh.turned(
            detail,
            (x, 0.0),
            &[
                (hip + 0.12, 0.245 * w, 0.25 * w),
                (0.55 * tall, 0.225 * w, 0.23 * w),
                (0.3 * tall, 0.2 * w, 0.205 * w),
                (0.17, 0.2 * w, 0.205 * w),
                (0.1, 0.205 * w, 0.21 * w),
                (0.09, 0.12 * w, 0.12 * w),
            ],
            trousers,
        );
        mesh.paint(from, |point| darken(point, 0.3 * smooth(hip - 0.28, hip, point.at[1])));
        shoe(mesh, detail, x + side * 0.015, wide);
    }
}

/// A round shoe with a toe cap and laces, on a light sole with a groove around it.
fn shoe(mesh: &mut Mesh, detail: usize, x: f32, wide: f32) {
    let small = detail / 2 + 3;
    let leather =
        Stuff { color: Color::hex(0x333845), bone: LEGS, shine: 0.45, kind: Kind::Leather };
    let rubber = Stuff { color: Color::hex(0xe8ebee), bone: LEGS, shine: 0.25, kind: Kind::Smooth };
    mesh.ball(small, [x, 0.085, 0.09], [0.205 * wide, 0.125, 0.295], leather);
    mesh.sheet((4 * small, 14), true, rubber, |u, v| {
        let (sin, cos) = (u * TAU).sin_cos();
        // Flat below, round above, and a thin line in the middle of its side.
        let line = 1.0 - 0.03 * (-((v - 0.55) / 0.05).powi(2)).exp();
        let out = (1.0 - (2.0 * v - 1.0).abs().powi(6)).max(0.0).sqrt() * line;
        [x + 0.217 * wide * sin * out, mix(-0.012, 0.075, v), 0.09 + 0.312 * cos * out]
    });
    let top = |across: f32, z: f32, lift: f32| {
        let t = (z - 0.09) / 0.295;
        let round = (1.0 - t * t - across * across).max(0.0).sqrt();
        [x + 0.205 * wide * across, 0.085 + 0.125 * round + lift, z]
    };
    let cap = |u: f32| (1.9 * u - 0.95) * 0.92;
    let seam = Stuff { color: Color::hex(0x20242e), ..leather };
    if detail > 8 {
        for part in 0..10 {
            let place = |i: i32| {
                let across = cap(i as f32 / 10.0);
                top(across, 0.27 - 0.09 * across * across, 0.0)
            };
            mesh.limb(4, place(part), place(part + 1), (0.008, 0.008), seam);
        }
        let lace = Stuff { color: Color::hex(0xf1f3f5), shine: 0.1, kind: Kind::Rib, ..leather };
        for z in [0.225, 0.175] {
            mesh.limb(5, top(-0.36, z, 0.0), top(0.0, z - 0.006, 0.008), (0.015, 0.016), lace);
            mesh.limb(5, top(0.0, z - 0.006, 0.008), top(0.36, z, 0.0), (0.016, 0.015), lace);
        }
    }
}

/// Whatever lies on top of the shirt.
fn clothes(
    mesh: &mut Mesh,
    torso: &Torso,
    (outfit, kind): (u8, Kind),
    detail: usize,
    [main, second, deeper, below]: [Color; 4],
) {
    let cloth = |color: Color| Stuff { color, bone: BODY, shine: 0.12, kind };
    let twill = |color: Color| Stuff { kind: Kind::Twill, ..cloth(color) };
    let rib = |color: Color| Stuff { kind: Kind::Rib, ..cloth(color) };
    let metal = Stuff { color: Color::hex(0xd8dde3), bone: BODY, shine: 0.9, kind: Kind::Metal };
    let collar = |mesh: &mut Mesh, color: Color, share: f32, thick: f32| {
        hoop(mesh, detail, rib(color), |a| torso.at(a, share, 0.01), |_| thick);
    };
    let hem = |mesh: &mut Mesh, color: Color| {
        hoop(mesh, detail, rib(color), |a| torso.at(a, 0.03, -0.012), |_| 0.04);
    };
    match outfit {
        TEE => {
            collar(mesh, deeper, 0.87, 0.032);
            torso.star(mesh, 0.5, 0.19, cloth(second));
        }
        STRIPES => collar(mesh, main, 0.87, 0.036),
        HOODIE => {
            hem(mesh, deeper);
            // The hood lies behind the neck.
            hoop(
                mesh,
                detail,
                cloth(main),
                |a| {
                    let back = smooth(0.6, PI, a.abs());
                    let [x, y, z] = torso.at(a, mix(0.8, 0.86, back), 0.03);
                    [x, y, z - 0.07 * back]
                },
                |a| mix(0.06, 0.17, smooth(0.5, PI, a.abs())),
            );
            torso.patch(mesh, (-0.62, 0.62), (0.12, 0.36), 0.045, cloth(deeper));
            for side in [-1.0, 1.0] {
                let from = torso.at(side * 0.24, 0.77, 0.06);
                let to = torso.at(side * 0.22, 0.57, 0.035);
                mesh.limb(6, from, to, (0.018, 0.024), cloth(Color::hex(0xf6f7f9)));
            }
        }
        JACKET => {
            // Open in front. Its edges roll outward a little.
            let gap = 0.34;
            let from = mesh.points.len();
            mesh.sheet((3 * detail, 2 * detail), false, twill(main), |u, v| {
                let share = mix(0.0, 0.9, v);
                let open = gap + 0.14 * smooth(0.6, 1.0, v);
                let around = mix(open, TAU - open, u);
                let edge = (u.min(1.0 - u) * 22.0).min(1.0);
                torso.at(around, share, 0.045 * (1.0 - (1.0 - edge).powi(2)).sqrt())
            });
            mesh.paint(from, |point| {
                darken(point, 0.26 * smooth(0.7, 1.0, fall(point, torso.low, torso.high)));
            });
            for side in [-1.0f32, 1.0] {
                let line = |share: f32| {
                    let open = gap + 0.14 * smooth(0.54, 0.9, share);
                    torso.at(side * open, share, 0.045)
                };
                for part in 0..5 {
                    let share = |part: i32| 0.04 + 0.155 * part as f32;
                    mesh.limb(5, line(share(part)), line(share(part + 1)), (0.017, 0.017), metal);
                }
            }
            hoop(
                mesh,
                detail,
                twill(deeper),
                |a| torso.at(a, 0.87, 0.045),
                |a| 0.055 * smooth(0.35, 0.8, a.abs()) + 0.002,
            );
        }
        SMART => {
            let white = Color::hex(0xf6f7f9);
            for side in [-1.0, 1.0] {
                // Two points of the collar, and buttons below them.
                mesh.limb(
                    8,
                    torso.at(side * 0.75, 0.87, 0.03),
                    torso.at(side * 0.24, 0.755, 0.045),
                    (0.05, 0.045),
                    cloth(white),
                );
                let from = torso.at(side * 0.04, 0.79, 0.06);
                let to = torso.at(side * 0.3, 0.79, 0.07);
                mesh.limb(8, from, to, (0.03, 0.082), Stuff { kind: Kind::Silk, ..cloth(below) });
            }
            mesh.ball(
                8,
                torso.at(0.0, 0.79, 0.07),
                [0.045, 0.05, 0.04],
                Stuff { kind: Kind::Silk, ..cloth(below) },
            );
            for share in [0.62, 0.45, 0.28] {
                let [x, y, z] = torso.at(0.0, share, 0.004);
                let button = Stuff { shine: 0.6, kind: Kind::Smooth, ..cloth(second) };
                mesh.ball(6, [x, y, z], [0.028, 0.028, 0.016], button);
            }
        }
        DUNGAREES => {
            let from = mesh.points.len();
            mesh.sheet((3 * detail, 10), true, twill(below), |u, v| {
                let around = u * TAU - PI;
                let top = 0.36 + 0.02 * smooth(1.0, 2.0, around.abs());
                torso.at(around, v * top, 0.03 * ((1.0 - v) * 12.0).min(1.0))
            });
            mesh.paint(from, |point| {
                darken(point, 0.18 * smooth(0.12, 0.0, fall(point, torso.low, torso.high)));
            });
            torso.patch(mesh, (-0.72, 0.72), (0.3, 0.68), 0.04, twill(below));
            let pocket = below.mix(Color::BLACK, 0.12);
            torso.patch(mesh, (-0.34, 0.34), (0.4, 0.57), 0.055, twill(pocket));
            for side in [-1.0, 1.0] {
                // Straps go over the shoulders.
                let points = [(0.56, 0.66), (0.72, 0.8), (1.2, 0.88), (2.1, 0.86), (2.6, 0.7)]
                    .map(|(a, share)| torso.at(side * a, share, 0.02));
                for pair in points.windows(2) {
                    mesh.limb(7, pair[0], pair[1], (0.052, 0.052), twill(below));
                }
                let button = Stuff { color: Color::hex(0xf2c74a), ..metal };
                mesh.ball(7, torso.at(side * 0.56, 0.645, 0.06), [0.045, 0.045, 0.025], button);
            }
        }
        DRESS => {
            collar(mesh, second, 0.865, 0.04);
            hoop(mesh, detail, cloth(second), |a| torso.at(a, 0.46, 0.012), |_| 0.034);
        }
        _ => {
            collar(mesh, deeper, 0.87, 0.045);
            hem(mesh, deeper);
        }
    }
}

fn darken(point: &mut Point, much: f32) {
    let [r, g, b] = point.color;
    // Shade on cloth and skin stays rich instead of gray.
    point.color =
        [r * (1.0 - much * (1.25 - 0.45 * r)), g * (1.0 - much * 1.05), b * (1.0 - 0.95 * much)]
            .map(|v| v.max(0.0));
}

fn blend(point: &mut Point, to: Color, much: f32) {
    for (own, to) in point.color.iter_mut().zip(to.0) {
        *own = mix(*own, to, much);
    }
}

/// Colors the skin: under the hair and the chin it is darker, and the cheeks are a bit rosy.
pub(super) fn complexion(point: &mut Point, skull: Skull, hairline: f32) {
    let [x, y, z] = point.at;
    let y = y / skull.high;
    let down = y.clamp(-1.0, 1.0).acos().to_degrees();
    let front = smooth(-0.1, 0.35, z);
    let shade = if hairline > 0.0 { smooth(hairline + 15.0, hairline + 1.0, down) } else { 0.0 };
    darken(point, 0.24 * shade * front + 0.2 * smooth(-0.72, -1.0, y));
    let cheek = (-((x.abs() - 0.56) / 0.2).powi(2) - ((y + 0.3) / 0.17).powi(2)).exp() * front;
    let [r, g, b] = point.color;
    let rosy = Color([(r * 1.04).min(1.0), g * 0.8, b * 0.78, 1.0]);
    blend(point, rosy, 0.42 * cheek);
}

// On the head -------------------------------------------------------------------------------------

/// How thick the hair may be under what is on the head.
pub(super) fn pressed(hat: u8) -> f32 {
    match hat {
        1 | 2 | 3 | 9 => 0.05,
        5 | 10 => 0.09,
        8 => 0.07,
        4 => 0.12,
        _ => f32::INFINITY,
    }
}

/// Where it stops to press the hair, in degrees down from the top.
pub(super) fn press_end(hat: u8) -> (f32, f32) {
    if hat == 4 { (110.0, 150.0) } else { (78.0, 116.0) }
}

/// Whether there is no room for what stands up from the hair.
pub(super) fn flat(hat: u8) -> bool {
    matches!(hat, 1 | 2 | 3 | 5 | 9 | 10)
}

/// A shell over the head, from the top down to `end`, in degrees.
fn dome(
    mesh: &mut Mesh,
    skull: Skull,
    detail: usize,
    stuff: Stuff,
    (start, end): (f32, impl Fn(f32) -> f32),
    thick: impl Fn(f32, f32) -> f32,
) {
    mesh.sheet((4 * detail, detail + 4), true, stuff, |u, v| {
        let around = u * TAU - PI;
        let down = mix(start, end(around), v).to_radians();
        let [x, y, z] = skull.at(around, down);
        let edge = ((1.0 - v) / 0.12).min(1.0);
        let thick = thick(around, v) * (1.0 - (1.0 - edge).powi(2)).max(0.0).sqrt();
        let long = (x * x + z * z).sqrt().max(1e-4);
        let (sin, cos) = down.sin_cos();
        [x + x / long * thick * sin, y + thick * cos, z + z / long * thick * sin]
    });
}

pub(super) fn hat(mesh: &mut Mesh, skull: Skull, look: &Look, hair: f32, detail: usize) {
    let color = Color::hex(HATS[usize::from(look[HAT_COLOR])]);
    let kind = match look[HAT] {
        3 => Kind::Knit,
        4 => Kind::Smooth,
        5 => Kind::Metal,
        7 | 10 => Kind::Silk,
        8 => Kind::Jersey,
        6 | 11 => Kind::Paint,
        _ => Kind::Twill,
    };
    let stuff = Stuff { color, bone: HEAD, shine: 0.12, kind };
    let light = if color.luminance() > 0.75 { Color::hex(0x3a4356) } else { Color::hex(0xf6f7f9) };
    let other = Stuff { color: light, ..stuff };
    let darker = Stuff { color: color.mix(Color::BLACK, 0.2), ..stuff };
    let high = skull.high;
    match look[HAT] {
        design @ (1 | 2) => {
            // A cap, with its brim to the front or to the back.
            let turn = if design == 1 { 0.0 } else { PI };
            // Lower at the back of the head, wherever the brim is.
            let end = |around: f32| 53.0 + 21.0 * (0.5 - 0.5 * around.cos());
            // The front stands up a little higher than the head.
            dome(mesh, skull, detail, stuff, (0.0, end), |around, v| {
                0.13 + 0.12 * (1.0 - v * v) * (0.6 + 0.4 * (around + turn).cos())
            });
            mesh.ball(8, [0.0, high + 0.25, 0.0], [0.075, 0.045, 0.075], darker);
            mesh.sheet((3 * detail, 16), false, darker, |u, v| {
                let side = 2.0 * u - 1.0;
                let around = side * 0.92 + turn;
                let [x, y, z] = skull.at(around, (end(around) - 4.0).to_radians());
                // Out to the edge and back under it, so that it is as thick as felt.
                let (out, below) = if v < 0.5 { (v * 2.0, 0.0) } else { (2.0 - 2.0 * v, 0.04) };
                let round = (1.0 - side * side).max(0.0).sqrt();
                let reach = 0.1 * round + 0.56 * out * round;
                let bow = 0.2 * out * round;
                [x * (1.0 + 0.1 * round), y - bow - below * round, z + turn.cos() * reach]
            });
        }
        3 => {
            let end = |around: f32| 62.0 + 25.0 * (0.5 - 0.5 * around.cos());
            let ribs = |around: f32, much: f32| much * (around * 22.0).cos();
            dome(mesh, skull, detail, stuff, (0.0, end), |a, v| {
                0.15 + 0.06 * (1.0 - v) + ribs(a, 0.008)
            });
            let start = |around: f32| end(around) - 17.0;
            mesh.sheet((6 * detail, 10), true, darker, |u, v| {
                let around = u * TAU - PI;
                let down = mix(start(around), end(around) + 1.0, v);
                let [x, y, z] = skull.at(around, down.to_radians());
                let puff = 0.12 + 0.11 * (v * PI).sin().max(0.0).sqrt() + ribs(around, 0.012);
                let long = (x * x + z * z).sqrt().max(1e-4);
                [x + x / long * puff, y + 0.02, z + z / long * puff]
            });
            mesh.ball(detail, [0.0, high + 0.33, 0.0], [0.2, 0.19, 0.2], other);
        }
        4 => {
            // Headphones, over whatever hair there is.
            let off = hair.min(pressed(4)) + 0.05;
            let (wide, tall) = (skull.wide + off + 0.05, high + off);
            mesh.sheet((8, 3 * detail), true, stuff, |u, v| {
                let along = mix(-0.5, 0.5, v) * PI;
                let (sin, cos) = (u * TAU).sin_cos();
                let (thin, broad) = (0.045, 0.1);
                [
                    along.sin() * (wide + thin * cos),
                    along.cos() * (tall + thin * cos),
                    -0.06 + broad * sin,
                ]
            });
            for side in [-1.0, 1.0] {
                let x = side * (skull.wide + off);
                let soft = Stuff { color: Color::hex(0x2b2f3a), kind: Kind::Leather, ..stuff };
                mesh.ball(detail, [x, -0.06, -0.06], [0.13, 0.3, 0.3], soft);
                mesh.ball(detail, [x + side * 0.1, -0.06, -0.06], [0.13, 0.25, 0.25], stuff);
                let cap = Stuff { shine: 0.5, ..other };
                mesh.ball(detail, [x + side * 0.19, -0.06, -0.06], [0.06, 0.12, 0.12], cap);
            }
        }
        5 => {
            // A crown with five points. Its inside shows, too.
            let gold = Stuff { shine: 1.0, ..stuff };
            let (low, round) = (0.8 * high, 0.56);
            let tip = |u: f32| (((u * 5.0 + 0.5).rem_euclid(1.0) - 0.5).abs() * 2.0).powf(0.85);
            let up = |u: f32| mix(0.46, 0.2, tip(u));
            mesh.sheet((160, 16), true, gold, |u, v| {
                let turn = u * TAU;
                let (share, inset) = if v < 0.5 { (v * 2.0, 0.0) } else { (2.0 - 2.0 * v, -0.05) };
                let wide = round + inset + 0.09 * share;
                [turn.sin() * wide, low + up(u) * share, turn.cos() * wide]
            });
            hoop(mesh, detail, gold, |a| [a.sin() * round, low + 0.03, a.cos() * round], |_| 0.045);
            for point in 0..5 {
                let (sin, cos) = (point as f32 / 5.0 * TAU).sin_cos();
                let wide = round + 0.08;
                let at = [sin * wide, low + 0.49, cos * wide];
                mesh.ball(8, at, [0.055, 0.055, 0.055], gold);
                let turn = (point as f32 + 0.5) / 5.0 * TAU;
                let gem = [turn.sin() * (round + 0.03), low + 0.1, turn.cos() * (round + 0.03)];
                let ruby = Stuff { color: Color::hex(0xe2435b), kind: Kind::Smooth, ..gold };
                mesh.ball(7, gem, [0.045, 0.05, 0.045], ruby);
            }
        }
        6 => {
            for side in [-1.0f32, 1.0] {
                // Ears of a cat: flat, with a pink inside.
                let ear = |mesh: &mut Mesh, size: f32, ahead: f32, stuff: Stuff| {
                    mesh.sheet((2 * detail, detail + 6), true, stuff, |u, v| {
                        let (sin, cos) = (u * TAU).sin_cos();
                        let wide = 0.36 * size * (1.0 - v.powf(1.5)).max(0.0).sqrt();
                        let up = 0.7 * size * v;
                        let lean = 0.24 * side;
                        [
                            side * 0.62 + wide * sin * lean.cos() + up * lean.sin(),
                            0.62 * high + up * lean.cos() - wide * sin * lean.sin()
                                + 0.4 * (1.0 - size),
                            0.02 + ahead + 0.32 * wide * cos,
                        ]
                    });
                };
                ear(mesh, 1.0 + 0.5 * hair.min(0.4), 0.0, stuff);
                let pink = Stuff { color: Color::hex(0xf4a3b4), shine: 0.0, ..stuff };
                ear(mesh, 0.7 + 0.4 * hair.min(0.4), 0.075, pink);
            }
        }
        7 => {
            let [x, y, z] = skull.at(0.75, f32::to_radians(38.0));
            let lift = 1.0 + 0.75 * hair;
            let at = [x * lift, y * lift, z * lift];
            for side in [-1.0f32, 1.0] {
                mesh.sheet((2 * detail, detail + 6), true, stuff, |u, v| {
                    let (sin, cos) = (u * TAU).sin_cos();
                    let wide = 0.05 + 0.2 * (v * PI * 0.86).sin();
                    let out = side * 0.4 * v;
                    let pinch = if v > 0.99 { 0.0 } else { 1.0 };
                    [
                        at[0] + out * 0.9 + wide * 0.35 * sin * side,
                        at[1] + wide * sin - out * 0.42,
                        at[2] + 0.5 * wide * cos * pinch - 0.12 * v,
                    ]
                });
            }
            mesh.ball(detail / 2 + 4, at, [0.085, 0.095, 0.1], darker);
        }
        8 => {
            let end = |around: f32| 60.0 + 16.0 * (0.5 - 0.5 * around.cos());
            let band = |mesh: &mut Mesh, from: f32, to: f32, thick: f32, stuff: Stuff| {
                mesh.sheet((4 * detail, 8), true, stuff, |u, v| {
                    let around = u * TAU - PI;
                    let down = end(around) + mix(from, to, v);
                    let [x, y, z] = skull.at(around, down.to_radians());
                    let puff = thick * (v * PI).sin().max(0.0).powf(0.4);
                    let long = (x * x + z * z).sqrt().max(1e-4);
                    [x + x / long * puff, y, z + z / long * puff]
                });
            };
            band(mesh, -16.0, 0.0, 0.17, stuff);
            band(mesh, -10.5, -5.5, 0.182, other);
        }
        9 => {
            let end = |around: f32| 58.0 + 10.0 * (0.5 - 0.5 * around.cos());
            dome(mesh, skull, detail, stuff, (24.0, end), |_, _| 0.1);
            let silk = Stuff { shine: 0.35, kind: Kind::Silk, ..stuff };
            mesh.turned(
                2 * detail,
                (0.0, 0.0),
                &[
                    (0.68 * high, 0.7, 0.7),
                    (0.86 * high, 0.68, 0.68),
                    (high + 0.5, 0.72, 0.72),
                    (high + 0.55, 0.68, 0.68),
                    (high + 0.56, 0.0, 0.0),
                ],
                silk,
            );
            mesh.turned(
                2 * detail,
                (0.0, 0.0),
                &[
                    (0.66 * high, 0.6, 0.6),
                    (0.655 * high, 1.06, 1.02),
                    (0.68 * high, 1.1, 1.06),
                    (0.705 * high, 1.06, 1.02),
                    (0.71 * high, 0.6, 0.6),
                ],
                silk,
            );
            let band = |a: f32| [a.sin() * 0.67, 0.79 * high, a.cos() * 0.67];
            hoop(mesh, detail, other, band, |_| 0.05);
        }
        10 => {
            let from = mesh.points.len();
            let (low, top) = (0.78 * high, high + 0.58);
            mesh.sheet((3 * detail, 28), true, stuff, |u, v| {
                let (sin, cos) = (u * TAU).sin_cos();
                let wide = 0.52 * (1.0 - v) + 0.02;
                [wide * sin, mix(low, top, v), wide * cos]
            });
            mesh.paint(from, |point| {
                let turn = point.at[0].atan2(point.at[2]) / TAU;
                let wave = ((fall(point, low, top) * 3.0 + turn) * TAU).sin();
                blend(point, light, smooth(-0.2, 0.2, wave));
            });
            mesh.ball(detail / 2 + 4, [0.0, top, 0.0], [0.13, 0.13, 0.13], other);
        }
        11 => {
            let [x, y, z] = skull.at(-0.85, f32::to_radians(46.0));
            let lift = 1.0 + 0.8 * hair;
            let at = [x * lift, y * lift, z * lift];
            for petal in 0..5 {
                let (sin, cos) = (petal as f32 / 5.0 * TAU).sin_cos();
                let (a, b) = (0.16 * sin, 0.16 * cos);
                let place = [at[0] + a * 0.8, at[1] + b, at[2] + a * 0.55 + 0.02];
                mesh.ball(detail / 2 + 3, place, [0.105, 0.115, 0.09], stuff);
            }
            let heart = Stuff { color: Color::hex(0xf8d24a), ..stuff };
            let place = [at[0] - 0.05, at[1] + 0.01, at[2] + 0.08];
            mesh.ball(detail / 2 + 3, place, [0.085, 0.085, 0.07], heart);
        }
        _ => {}
    }
}

/// A braid: beads that get smaller along a bend.
pub(super) fn braid(mesh: &mut Mesh, [from, over, to]: [V3; 3], detail: usize, stuff: Stuff) {
    let count = 9;
    for bead in 0..count {
        let t = bead as f32 / (count - 1) as f32;
        let (x, y) = bend((from[0], from[1]), (over[0], over[1]), (to[0], to[1]), t);
        let (z, _) = bend((from[2], 0.0), (over[2], 0.0), (to[2], 0.0), t);
        let size = mix(0.17, 0.105, t);
        let zig = if bead % 2 == 0 { 0.02 } else { -0.02 };
        let last = bead + 1 == count;
        let color = if last { Color::hex(0xf27ba6) } else { stuff.color };
        let size = if last { 0.075 } else { size };
        let own = Stuff { color, ..stuff };
        mesh.ball(detail / 2 + 3, [x + zig, y, z], [size, 0.9 * size + 0.02, size], own);
    }
}

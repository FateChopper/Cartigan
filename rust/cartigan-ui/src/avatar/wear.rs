//! What a character wears: its body with the clothes on it, and what it has on its head.

use std::f32::consts::PI;
use std::sync::Arc;

use super::grain::Kind;
use super::parts::{self, Dot, Sculpt};
use super::{
    ANY, BUILD, CUT, FEET, FORES, HAT, HAT_COLOR, HATS, HEAD, HEIGHT, Look, Mesh, OUTFIT, P, Point,
    SHIRT, SHIRTS, SHOE_COLOR, SHOE_COLORS, SHOES, SKIN, SKINS, Skull, Stuff, TROUSERS,
    TROUSERS_COLORS, V3, smooth, step, unit,
};
use crate::theme::Color;
use crate::tween::mix;

/// How a body was sculpted: its feet at 0 and its arms out to the sides. The scripts have the same
/// numbers.
const REST: f32 = 62.0 * PI / 180.0;
const SHOULDER: P = (0.275, 1.70);
const HIP: P = (0.185, 0.86);
const TOP: f32 = 2.02;
/// From the shoulder to the elbow and to the hand, and the height of the knee.
const ELBOW: f32 = 0.38;
const WRIST: f32 = 0.72;
const KNEE: f32 = 0.46;

/// How a body is put together, for whatever moves it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Frame {
    pub tall: f32,
    pub wide: f32,
    pub top: f32,
    pub hip: P,
    pub knee: f32,
    pub shoulder: P,
    /// How long an arm is down to its elbow, and to its hand.
    pub elbow: f32,
    pub wrist: f32,
    /// How far out it was sculpted.
    pub rest: f32,
}

impl Frame {
    pub fn new(look: &Look) -> Self {
        let tall = 1.0 + 0.17 * step(look, HEIGHT);
        let wide = 1.0 + 0.26 * step(look, BUILD);
        let (out, down) = (REST.sin() * wide, REST.cos() * tall);
        let long = out.hypot(down);
        Self {
            tall,
            wide,
            top: TOP * tall,
            hip: (HIP.0 * wide, HIP.1 * tall),
            knee: KNEE * tall,
            shoulder: (SHOULDER.0 * wide, SHOULDER.1 * tall),
            elbow: ELBOW * long,
            wrist: WRIST * long,
            rest: out.atan2(down),
        }
    }
}

pub(super) fn body(mesh: &mut Mesh, look: &Look, large: bool) -> Frame {
    let frame = Frame::new(look);
    let Frame { tall, wide, .. } = frame;
    let color = |part: usize, colors: &[u32]| Color::hex(colors[usize::from(look[part])]);
    let (main, below) = (color(SHIRT, &SHIRTS), color(TROUSERS, &TROUSERS_COLORS));
    let skin = Stuff { color: color(SKIN, &SKINS), bone: ANY, shine: 0.2, kind: Kind::Skin };
    let cloth = |color: Color, kind: Kind| Stuff { color, bone: ANY, shine: 0.12, kind };
    let deeper = main.mix(Color::BLACK, 0.13);
    // Light clothes get a dark second color, and all the others a white one.
    let second = Color::hex(if main.luminance() > 0.75 { 0x3a4356 } else { 0xf6f7f9 });

    // Clothes are as wide and as tall as the body.
    let worn = |dot: &Dot| {
        let ([x, y, z], [nx, ny, nz]) = (dot.at, dot.normal);
        let at = [x * wide, y * tall, z * wide];
        // With its arms down, so that the threads run along them.
        let arm = match dot.bones {
            [0, 2 | 3] => dot.share,
            [2 | 3, _] => 1.0,
            _ => 0.0,
        };
        let (sin, cos) = (-x.signum() * REST * arm).sin_cos();
        let (sx, sy) = (x.signum() * SHOULDER.0, SHOULDER.1);
        let (dx, dy) = (x - sx, y - sy);
        let flat = [sx + dx * cos - dy * sin, sy + dx * sin + dy * cos, z];
        (at, [nx / wide, ny / tall, nz / wide], flat)
    };
    let legs = parts::part(parts::LEGS[usize::from(look[CUT])], large);
    let pale = Color::hex(if below.luminance() > 0.6 { 0x3a4356 } else { 0xf0f2f4 });
    // The slots of trousers, as the scripts number them.
    let slots = [
        cloth(below, Kind::Twill),
        cloth(below.mix(Color::BLACK, 0.15), Kind::Rib),
        skin,
        cloth(below.mix(pale, 0.62), Kind::Twill),
    ];
    mesh.put(&legs, &slots, worn);
    let outfit = usize::from(look[OUTFIT]);
    let own = match outfit {
        4 | 11 | 13 | 16 => Kind::Twill,
        12 | 18 => Kind::Silk,
        10 | 14 => Kind::Smooth,
        _ => Kind::Jersey,
    };
    let metal = Stuff { shine: 0.9, ..cloth(Color::hex(0xd8dde3), Kind::Metal) };
    let gold = Stuff { shine: 0.9, ..cloth(Color::hex(0xf2c74a), Kind::Metal) };
    // The slots of a top, as the scripts number them.
    let slots = [
        cloth(main, own),
        cloth(deeper, Kind::Rib),
        cloth(second, if outfit == 5 { Kind::Smooth } else { Kind::Jersey }),
        cloth(below, Kind::Twill),
        skin,
        if matches!(outfit, 6 | 15) { gold } else { metal },
        cloth(Color::hex(0xf4f6f8), Kind::Jersey),
        cloth(Color::hex(0x39404e), Kind::Jersey),
    ];
    mesh.put(&parts::part(parts::TOPS[outfit], large), &slots, worn);

    // Hands and shoes keep their shape, whoever has them.
    let kind = usize::from(look[SHOES]);
    let (hand, shoe) = (parts::part(parts::HAND, large), parts::part(parts::SHOES[kind], large));
    let leather = Color::hex(SHOE_COLORS[usize::from(look[SHOE_COLOR])]);
    let made = match kind {
        1 | 2 | 3 | 7 | 8 => Stuff { shine: 0.45, ..cloth(leather, Kind::Leather) },
        5 => Stuff { shine: 0.8, ..cloth(leather, Kind::Smooth) },
        _ => cloth(leather, Kind::Jersey),
    };
    let light = if leather.luminance() > 0.75 { 0x9aa4b0 } else { 0xf2f4f6 };
    // The slots of shoes, as the scripts number them.
    let shod = [
        made,
        cloth(Color::hex(if kind == 0 { 0xf2f4f6 } else { light }), Kind::Smooth),
        skin,
        cloth(Color::hex(0x2c2a2e), Kind::Smooth),
        cloth(Color::hex(light), Kind::Smooth),
        cloth(Color::hex(0xf08a9a), Kind::Smooth),
    ];
    let size = mix(1.0, wide, 0.5);
    for (index, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (sin, cos) = (side * frame.rest).sin_cos();
        let (x, y) = (
            side * (frame.shoulder.0 + frame.rest.sin() * frame.wrist),
            frame.shoulder.1 - frame.rest.cos() * frame.wrist,
        );
        let turn = |[a, b, c]: V3| [side * a * cos - b * sin, side * a * sin + b * cos, c];
        mesh.put(&hand, &[Stuff { bone: FORES[index], ..skin }], |dot| {
            let [a, b, c] = turn(dot.at.map(|v| v * size));
            ([x + a, y + b, c], turn(dot.normal), dot.at)
        });
        let shod = shod.map(|stuff| Stuff { bone: FEET[index], ..stuff });
        mesh.put(&shoe, &shod, |dot| {
            let ([a, b, c], [nx, ny, nz]) = (dot.at, dot.normal);
            let at = [side * (frame.hip.0 + 0.012 + a * size), b, c * size];
            (at, [side * nx, ny, nz], dot.at)
        });
    }
    frame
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

/// Colors the skin: under the chin it is darker, and the cheeks are a bit rosy.
pub(super) fn complexion(point: &mut Point, skull: Skull) {
    let [x, y, z] = point.at;
    let y = y / skull.high;
    let front = smooth(-0.1, 0.35, z);
    darken(point, 0.16 * smooth(-0.72, -1.0, y));
    let cheek = (-((x.abs() - 0.55) / 0.19).powi(2) - ((y + 0.30) / 0.15).powi(2)).exp() * front;
    let [r, g, b] = point.color;
    let rosy = Color([(r * 1.03).min(1.0), g * 0.78, b * 0.76, 1.0]);
    blend(point, rosy, 0.36 * cheek);
}

// On the head -------------------------------------------------------------------------------------

/// How thick the hair may be under what is on the head.
pub(super) fn pressed(hat: u8) -> f32 {
    match hat {
        1 | 2 | 3 | 9 | 14 | 15 | 18 | 20 | 23 | 24 => 0.05,
        5 | 10 => 0.09,
        12 | 13 | 17 => 0.04,
        8 => 0.07,
        4 | 21 => 0.12,
        _ => f32::INFINITY,
    }
}

/// Where it stops to press the hair, in degrees down from the top.
pub(super) fn press_end(hat: u8) -> (f32, f32) {
    match hat {
        4 | 21 => (110.0, 150.0),
        12 | 13 | 17 => (72.0, 108.0),
        _ => (78.0, 116.0),
    }
}

/// How far hair reaches out of the head around a direction, as a share of the head.
fn reach(hair: &Sculpt, hat: u8, toward: V3, wide: f32) -> f32 {
    let toward = unit(toward);
    let far = hair.dots.iter().filter_map(|dot| {
        let [x, y, z] = press(hat, dot.at);
        let z = z / 0.96;
        let long = (x * x + y * y + z * z).sqrt();
        let ahead = (x * toward[0] + y * toward[1] + z * toward[2]) / long.max(1e-4);
        (ahead > wide.cos()).then_some(long - 1.0)
    });
    far.fold(0.0, f32::max)
}

/// A place of the hair with something on the head that presses it flat, down to about the ears.
pub(super) fn press(hat: u8, at: V3) -> V3 {
    let most = pressed(hat);
    if !most.is_finite() {
        return at;
    }
    let [x, y, z] = [at[0], at[1], at[2] / 0.96];
    let long = (x * x + y * y + z * z).sqrt().max(1e-4);
    let out = long - 1.0;
    if out <= most {
        return at;
    }
    let (from, to) = press_end(hat);
    let down = (y / long).acos().to_degrees();
    // What lies further out still does, a little.
    let flat = most + 0.02 * (1.0 - (-(out - most) * 6.0).exp());
    let share = mix(1.0 + flat, long, smooth(from, to, down)) / long;
    at.map(|v| v * share)
}

pub(super) fn hat(
    mesh: &mut Mesh,
    skull: Skull,
    look: &Look,
    hair: &Sculpt,
    large: bool,
) -> Arc<Sculpt> {
    let design = look[HAT];
    let color = Color::hex(HATS[usize::from(look[HAT_COLOR])]);
    let kind = match design {
        3 | 8 | 24 => Kind::Rib,
        4 | 18 | 22 => Kind::Smooth,
        5 => Kind::Metal,
        7 | 9 | 10 => Kind::Silk,
        15 | 16 | 19 | 21 => Kind::Jersey,
        17 => Kind::Leather,
        _ => Kind::Twill,
    };
    let stuff = Stuff { color, bone: HEAD, shine: 0.14, kind };
    let light = Color::hex(if color.luminance() > 0.75 { 0x3a4356 } else { 0xf6f7f9 });
    let paint = |color: u32, kind: Kind| Stuff { color: Color::hex(color), kind, ..stuff };
    // The slots of what is on the head, as the scripts number them.
    let slots = [
        Stuff { shine: if design == 5 { 1.0 } else { 0.14 }, ..stuff },
        Stuff { color: color.mix(Color::BLACK, 0.12), ..stuff },
        Stuff { color: light, kind: if design == 4 { Kind::Smooth } else { stuff.kind }, ..stuff },
        paint(0xf2c74a, Kind::Metal),
        paint(0xf4a3b4, Kind::Jersey),
        paint(0x2f3440, Kind::Leather),
        paint(0xf8d24a, Kind::Jersey),
        Stuff { shine: 0.6, ..paint(0xe2435b, Kind::Smooth) },
        paint(0x5fa64a, Kind::Jersey),
        paint(0xf6f8f9, Kind::Twill),
    ];
    let part = parts::part(parts::HATS[usize::from(design)], large);
    // Some lie on the hair, however thick it is there.
    let over = |toward: V3, wide: f32| (reach(hair, design, toward, wide) - 0.03).max(0.0);
    let (up, out) = match design {
        4 | 21 => (over([0.0, 1.0, -0.05], 0.3), over([1.0, 0.0, -0.05], 0.25).min(0.16)),
        16 => (over([0.4, 0.86, -0.04], 0.25) * 0.8, 0.0),
        22 => (over([0.48, 0.86, 0.16], 0.25) * 0.8, 0.0),
        19 => (over([0.0, 0.72, 0.7], 0.3) * 0.5, over([0.9, 0.4, 0.0], 0.3).min(0.12)),
        5 | 10 => (over([0.0, 1.0, 0.0], 0.55) * 0.8, 0.0),
        6 => (over([0.62, 0.8, 0.0], 0.2) * 0.7, over([0.62, 0.8, 0.0], 0.2) * 0.5),
        _ => (0.0, 0.0),
    };
    let away = match design {
        7 => Some([0.40, 0.77, 0.51]),
        11 => Some([-0.53, 0.69, 0.49]),
        _ => None,
    };
    let lift = away.map(|toward| toward.map(|v: f32| v * over(toward, 0.22)));
    mesh.put(&part, &slots, |dot| {
        let [x, y, z] = dot.at;
        let [a, b, c] = lift.unwrap_or_default();
        let side = x.signum() * out * smooth(0.3, 0.9, x.abs());
        let at = [x + a + side, y + b + up * smooth(-0.1, 0.8, y), z + c];
        let (at, normal) = skull.fit(at, dot.normal);
        (at, normal, dot.at)
    });
    part
}

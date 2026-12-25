//! The player's avatar: R370's portrait, the passport on the lower screen and the medal on the
//! upper one.

use crate::app::App;
use crate::geometry::{Mat4, Rect};
use crate::paint::{Align, Camera, Object, Paint, Painter};
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::Color;

pub const MAX_NICKNAME: usize = 18;

/// What can be chosen, with the names of the choices.
pub const TRAITS: [(&str, &[&str]); 6] = [
    ("Backdrop", &["Lagoon", "Berry", "Apricot", "Grape", "Mint", "Midnight"]),
    ("Complexion", &["Honey", "Peach", "Amber", "Chestnut", "Cocoa", "Rose"]),
    ("Hair", &["Waves", "Fringe", "Curls", "Crop", "Buns", "Shaved"]),
    ("Color", &["Ink", "Hazelnut", "Silver", "Ocean", "Cherry", "Sun"]),
    ("Expression", &["Smile", "Wink", "Joy", "Dreamy"]),
    ("Accessory", &["Headset", "Glasses", "Star", "Blush", "None"]),
];
const BACKDROPS: [u32; 6] = [0x05accc, 0xed5e93, 0xff9946, 0x805bea, 0x09b996, 0x394a89];
const COMPLEXIONS: [u32; 6] = [0xf6ba85, 0xffd8ba, 0xcc8856, 0x9f5f43, 0x704034, 0xf7c5be];
const COLORS: [u32; 6] = [0x28203c, 0x75402d, 0xdce6ef, 0x144c85, 0xc53756, 0xfed064];

/// Side of the square that the layers were drawn in.
const SIDE: f32 = 120.0;

fn backdrop(portrait: [u8; 6]) -> Color {
    Color::hex(BACKDROPS[usize::from(portrait[0]) % 6])
}

/// The layers on the backdrop, from back to front, with their colors.
fn layers(portrait: [u8; 6]) -> impl Iterator<Item = (&'static Skin, Color)> {
    let [_, skin, hair, color, mood, extra] = portrait.map(usize::from);
    let skin = Color::hex(COMPLEXIONS[skin % 6]);
    let color = Color::hex(COLORS[color % 6]);
    let hairs = [
        &data::FACE_HAIR0,
        &data::FACE_HAIR1,
        &data::FACE_HAIR2,
        &data::FACE_HAIR3,
        &data::FACE_HAIR4,
    ];
    let moods = [&data::FACE_MOOD0, &data::FACE_MOOD1, &data::FACE_MOOD2, &data::FACE_MOOD3];
    let extras = [&data::FACE_EXTRA0, &data::FACE_EXTRA1, &data::FACE_EXTRA2, &data::FACE_EXTRA3];
    [
        Some((&data::FACE_BASE, Color::WHITE)),
        (hair == 4).then_some((&data::FACE_BUNS, color)),
        Some((&data::FACE_SKIN, skin)),
        hairs.get(hair).map(|layer| (*layer, color)),
        Some((moods[mood % 4], Color::WHITE)),
        extras.get(extra).map(|layer| (*layer, Color::WHITE)),
    ]
    .into_iter()
    .flatten()
}

/// The portrait in a circle, flat on the lower screen.
pub fn face(p: &mut Painter, portrait: [u8; 6], circle: Rect) {
    p.fill(circle, circle.w / 2.0, backdrop(portrait));
    for (layer, color) in layers(portrait) {
        p.skin(layer, circle.x, circle.y, circle.w / SIDE, color);
    }
}

/// Corner and side of the medal on the upper screen, in R370's units.
const MEDAL: (f32, f32, f32) = (240.2, 59.7, 220.6);
/// Corner and side of each spark, and when it glints, as a share of its period.
const SPARKS: [(&Skin, f32, f32, f32, f64); 4] = [
    (&data::STAR_SUN, 230.8, 81.2, 25.8, 0.0),
    (&data::STAR_ICE, 214.9, 105.0, 19.3, 0.3),
    (&data::STAR_SNOW, 462.8, 194.1, 31.3, 0.55),
    (&data::STAR_LEMON, 454.5, 226.4, 18.3, 0.8),
];

/// The medal with the portrait under its glass. `rise` runs from 0 to 1 while it comes in.
pub fn medal(app: &App, p: &mut Painter, camera: Camera, corner: (f32, f32), rise: f32, now: f64) {
    let portrait = app.prefs.portrait;
    let still = app.prefs.reduced_motion;
    let wave = |period: f64, shift: f64| {
        if still { 0.0 } else { ((now / period + shift) * std::f64::consts::TAU).sin() as f32 }
    };
    let (x, y, side) = MEDAL;
    let middle = (x + side / 2.0 + corner.0, y + side / 2.0 + corner.1);
    let mut object = p.object(camera);
    object.opacity = rise;
    // All of it lies on one plane, so the layers stay in their order.
    object.over = Some(0.0);
    let at = Mat4::translate(middle.0, middle.1 + 3.0 * wave(5.4, 0.1) + 40.0 * (1.0 - rise), 0.0)
        * Mat4::rotate_x((4.0 * wave(5.4, 0.25)).to_radians())
        * Mat4::rotate_y((9.0 * wave(5.4, 0.0) + 70.0 * (1.0 - rise)).to_radians())
        * Mat4::translate(-side / 2.0, -side / 2.0, 0.0);
    put(p, &mut object, at, &data::MEDAL_BEZEL, 1.0, Color::WHITE);
    let inset = side * 0.074;
    let lens = side - 2.0 * inset;
    let glass = at * Mat4::translate(inset, inset, 0.0);
    let behind = backdrop(portrait);
    let circle = Paint::Fill(behind, behind, lens / 2.0);
    p.plane(&mut object, &glass, (lens, lens), false, circle, behind);
    for (layer, color) in layers(portrait) {
        put(p, &mut object, glass, layer, lens / SIDE, color);
    }
    put(p, &mut object, glass, &data::MEDAL_GLASS, 1.0, Color::WHITE);
    let pin = side * 0.21;
    let hang = at
        * Mat4::translate(side * 0.395 + pin / 2.0, side * 1.053 - pin / 2.0, 0.0)
        * Mat4::rotate_z((-5.0 + 1.5 * wave(3.6, 0.0)).to_radians())
        * Mat4::translate(-pin / 2.0, -pin / 2.0, 0.0);
    put(p, &mut object, hang, &data::MEDAL_PIN, 1.0, Color::WHITE);
    p.finish(object);
    let mut sparks = p.object(camera);
    for (spark, x, y, side, shift) in SPARKS {
        let glint = 0.5 + 0.5 * wave(3.6, shift);
        let [dx, dy, w, h] = spark.at;
        let at = Mat4::translate(x + side / 2.0 + corner.0, y + side / 2.0 + corner.1, 0.0)
            * Mat4::scale((0.72 + 0.28 * glint) * rise)
            * Mat4::rotate_z((10.0 * glint).to_radians())
            * Mat4::translate(dx - side / 2.0, dy - side / 2.0, 0.0);
        sparks.opacity = rise * (0.45 + 0.55 * glint);
        p.plane(&mut sparks, &at, (w, h), false, Paint::Skin(spark.picture), Color::WHITE);
    }
    p.finish(sparks);
}

/// Adds a flat layer in front of those before it.
fn put(p: &mut Painter, object: &mut Object, at: Mat4, skin: &Skin, scale: f32, color: Color) {
    let [dx, dy, w, h] = skin.at;
    object.shade = color;
    let at = at * Mat4::scale(scale) * Mat4::translate(dx, dy, 0.0);
    p.plane(object, &at, (w, h), false, Paint::Skin(skin.picture), Color::WHITE);
}

/// A line with a small star at both ends.
pub fn ribbon(p: &mut Painter, c: f32, middle: (f32, f32), text: &str) {
    let px = 7.26 * c;
    let long = p.fonts.width(px.round(), text);
    p.text(px, middle.0, middle.1 + 2.6 * c, Align::Center, Color::hex(0xcefdef), text);
    for side in [-1.0, 1.0] {
        let x = middle.0 + side * (long / 2.0 + 6.0 * c);
        p.diamond((x, middle.1), 2.9 * c, Color::hex(0xffd477));
    }
}

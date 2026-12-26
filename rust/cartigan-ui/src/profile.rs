//! The player's character on the upper screen, and the passport's heading.

use crate::app::App;
use crate::avatar::{BACKDROPS, PORTRAIT, Pose, Stance};
use crate::geometry::{Mat4, Rect};
use crate::paint::{Align, Camera, Paint, Painter};
use crate::prefs::Motion;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::Color;
use crate::tween::phase;

pub const MAX_NICKNAME: usize = 18;

/// Where the character stands, in R370's units: its middle, the ground and the height of its space.
const PLACE: (f32, f32, f32) = (350.55, 281.0, 262.0);
/// Corner and side of each spark, and when it glints, as a share of its period.
const SPARKS: [(&Skin, f32, f32, f32, f64); 4] = [
    (&data::STAR_SUN, 238.0, 81.2, 25.8, 0.0),
    (&data::STAR_ICE, 222.0, 105.0, 19.3, 0.3),
    (&data::STAR_SNOW, 462.8, 174.1, 31.3, 0.55),
    (&data::STAR_LEMON, 454.5, 206.4, 18.3, 0.8),
];
/// Seconds between two greetings, and how long one takes.
const GREET: (f64, f64) = (11.0, 2.2);

/// How the character moves by itself. `since` is how long it has been there.
fn alive(app: &App, since: f64, now: f64) -> Pose {
    let turn = |period: f64| ((now / period) * std::f64::consts::TAU).sin() as f32;
    let greeting = (since % GREET.0 - 0.35) as f32;
    let wave =
        phase(greeting, 0.0, 0.3) * (1.0 - phase(greeting, GREET.1 as f32 - 0.4, GREET.1 as f32));
    // A blink every few seconds, and now and then two.
    let beat = (since % 7.3) as f32;
    let shut = |at: f32| 1.0 - ((beat - at).abs() / 0.09).min(1.0);
    // Every change makes a small jump.
    let jump = ((now - app.look_changed) as f32 / 0.42).clamp(0.0, 1.0);
    let (hop, squash) = if jump < 1.0 {
        let up = ((jump - 0.2) / 0.6).clamp(0.0, 1.0);
        let land = phase(jump, 0.0, 0.2) * (1.0 - phase(jump, 0.2, 0.35))
            + phase(jump, 0.75, 0.85) * (1.0 - phase(jump, 0.85, 1.0));
        (0.6 * up * (1.0 - up), 0.06 * land)
    } else {
        (0.0, 0.0)
    };
    Pose {
        yaw: 0.24 * turn(6.4),
        blink: shut(2.9).max(shut(5.6)).max(shut(5.85)),
        wave: wave * (1.0 - app.closeup.at(now)),
        sway: (now * 11.0).sin() as f32,
        breath: turn(3.4),
        hop,
        squash,
        ..Pose::default()
    }
}

/// The round profile picture: the character from the chest up, holding a pose. `alive` is its breath
/// and its sway, from -1 to 1.
pub fn portrait(app: &App, p: &mut Painter, area: Rect, stance: Stance, alive: (f32, f32)) {
    let back = Color::hex(BACKDROPS.get(app.prefs.backdrop).copied().unwrap_or(BACKDROPS[0]));
    let top = back.mix(Color::WHITE, 0.42);
    p.gradient(area, area.h / 2.0, top, back);
    let (breath, sway) = alive;
    let pose = Pose {
        yaw: stance.yaw,
        blink: stance.lids,
        breath,
        sway,
        hop: stance.lively[2] * (0.5 + 0.5 * sway),
        close: 0.92,
        stance: Some(stance),
        round: true,
        ..Pose::default()
    };
    p.figure(&app.prefs.look, area.h > 90.0, area, pose);
}

/// The character with sparks around it. `rise` runs from 0 to 1 while it comes in.
pub fn character(
    app: &App,
    p: &mut Painter,
    camera: Camera,
    corner: (f32, f32),
    rise: f32,
    now: f64,
) {
    if rise <= 0.0 {
        return;
    }
    let still = app.prefs.reduced_motion || app.prefs.motion == Motion::Still;
    let since = (now - app.changed).max(0.0);
    let mut pose = if still { Pose::default() } else { alive(app, since, now) };
    pose.close = app.closeup.at(now);
    pose.fade = 0.16 * pose.close;
    if app.maker == PORTRAIT {
        let stance = app.held(now);
        (pose.stance, pose.wave) = (Some(stance), 0.0);
        pose.yaw = stance.yaw;
        pose.blink = pose.blink.max(stance.lids);
        pose.sway = (now * std::f64::consts::TAU / 1.25).sin() as f32;
        pose.hop += stance.lively[2] * (0.5 + 0.5 * pose.sway);
    }
    pose.yaw += 2.4 * (1.0 - rise);
    let (x, ground, high) = PLACE;
    // It grows up from the ground, because it can't be seen through.
    let high = high * (0.04 + 0.96 * rise);
    let u = camera.scale;
    let area = Rect::new(
        (x + corner.0 - high / 2.0) * u,
        (ground - high + corner.1 + 60.0 * (1.0 - rise)) * u,
        high * u,
        high * u,
    );
    let mut sparks = p.object(camera);
    for (spark, x, y, side, shift) in SPARKS {
        let wave = ((now / 3.6 + shift) * std::f64::consts::TAU).sin() as f32;
        let glint = if still { 0.5 } else { 0.5 + 0.5 * wave };
        let [dx, dy, w, h] = spark.at;
        let at = Mat4::translate(x + side / 2.0 + corner.0, y + side / 2.0 + corner.1, 0.0)
            * Mat4::scale((0.72 + 0.28 * glint) * rise)
            * Mat4::rotate_z((10.0 * glint).to_radians())
            * Mat4::translate(dx - side / 2.0, dy - side / 2.0, 0.0);
        sparks.opacity = rise * (0.45 + 0.55 * glint);
        p.plane(&mut sparks, &at, (w, h), false, Paint::Skin(spark.picture), Color::WHITE);
    }
    p.finish(sparks);
    p.figure(&app.prefs.look, true, area, pose);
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

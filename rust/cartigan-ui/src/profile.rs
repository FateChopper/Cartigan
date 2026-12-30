//! The player's character on the upper screen, and the passport's heading.

use crate::app::App;
use crate::avatar::{self, BACKDROPS, HELLO, PORTRAIT, Pose, STANCES, Stance};
use crate::geometry::{Mat4, Rect};
use crate::lively;
use crate::paint::{Camera, Paint, Painter};
use crate::prefs::Motion;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::{Color, SHADOW};
use crate::tween::{mix, phase};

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
const GREET: (f64, f32) = (11.0, 2.2);

/// The character on its own page.
pub fn at_home(app: &App, now: f64) -> Pose {
    let own = if app.maker == PORTRAIT { app.held(now) } else { Stance::default() };
    let mut pose = app.alive(own, now);
    let turned = app.life.spin.turned(now)[0];
    let still = app.prefs.reduced_motion || app.prefs.motion == Motion::Still;
    if still || app.maker == PORTRAIT {
        pose.yaw = turned;
        return pose;
    }
    let since = (now - app.changed).max(0.0);
    let turn = |period: f64| ((now / period) * std::f64::consts::TAU).sin() as f32;
    pose.yaw = 0.24 * turn(6.4);
    pose.stance.head[2] += 0.25 * pose.yaw;
    let greeting = (since % GREET.0 - 0.35) as f32;
    let wave = phase(greeting, 0.0, 0.3) * (1.0 - phase(greeting, GREET.1 - 0.4, GREET.1));
    let wave = wave * (1.0 - app.making.closeness(now));
    if wave > 0.0 && app.feeling(now).is_none() {
        pose.stance = pose.stance.toward(&STANCES[HELLO].1, wave);
        pose.sway = mix(pose.sway, (now * 11.0).sin() as f32, wave);
    }
    // Every change makes a small jump.
    let jump = ((now - app.look_changed) as f32 / 0.42).clamp(0.0, 1.0);
    if jump < 1.0 {
        let up = ((jump - 0.2) / 0.6).clamp(0.0, 1.0);
        let land = phase(jump, 0.0, 0.2) * (1.0 - phase(jump, 0.2, 0.35))
            + phase(jump, 0.75, 0.85) * (1.0 - phase(jump, 0.85, 1.0));
        pose.hop += 0.6 * up * (1.0 - up);
        pose.squash += 0.06 * land;
    }
    pose.yaw += turned;
    pose
}

/// The color behind the avatar.
pub(crate) fn backdrop(app: &App) -> Color {
    Color::hex(BACKDROPS.get(app.prefs.backdrop).copied().unwrap_or(BACKDROPS[0]))
}

/// The round profile picture: the character from the chest up.
pub fn portrait(app: &App, p: &mut Painter, area: Rect, pose: Pose) {
    let back = backdrop(app);
    let top = back.mix(Color::WHITE, 0.42);
    p.gradient(area, area.h / 2.0, top, back);
    let pose = Pose { close: 0.92, round: true, ..pose };
    p.figure(&app.prefs.look, area.h > 90.0, area, pose);
}

/// The profile picture without its frame, in the pose that the player chose.
pub(crate) fn face(app: &App, p: &mut Painter, area: Rect, stance: Stance) {
    portrait(app, p, area, Pose { stance, ..Pose::default() });
}

/// The shadow of a character on the ground, and nothing else is there. `view` is what of it shows in
/// `area`, and `print` how it lies there, as [`avatar::footprint`] says.
pub(crate) fn shadow(
    p: &mut Painter,
    area: Rect,
    (high, middle): (f32, f32),
    print: avatar::Footprint,
    much: f32,
) {
    let unit = area.h / high;
    let (x, y) = area.center();
    let (x, ground) = (x + print.at.0 * unit, y + (middle + print.at.1) * unit);
    for (wide, high, soft, dark) in [(1.5, 0.20, 0.34, 0.20), (0.95, 0.11, 0.12, 0.34)] {
        let (w, h) = (wide * print.size.0 * unit, high * print.size.1 * unit);
        let place = Rect::new(x - w / 2.0, ground - h / 2.0, w, h);
        p.soft(place, h / 2.0, soft * unit, SHADOW.alpha(dark * much));
    }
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
    let mut pose = at_home(app, now);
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
    let view = avatar::seen(&app.prefs.look, area, &pose);
    shadow(p, area, view, avatar::footprint(&app.prefs.look, &pose, view), rise);
    app.stands(lively::Spot::Stage, (rise > 0.9).then_some((area, view)));
    p.figure(&app.prefs.look, true, area, pose);
}

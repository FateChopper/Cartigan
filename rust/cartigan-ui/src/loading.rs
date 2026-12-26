//! A game goes into the machine of its system: the machine comes up from the hinge, takes the
//! game, wakes up, and goes down with it into the console.

use crate::app::App;
use crate::geometry::Mat4;
use crate::machines::{Face, Kind, LONG, Machine, Part, Way};
use crate::media::die;
use crate::paint::{Cut, Object, Paint, Painter, Soft};
use crate::stage::{self, Detail, Pose, turned};
use crate::theme::Color;
use crate::tween::{ease_back, mix, phase};

/// Degrees that a machine leans to the player, so its top shows.
const LEANS: f32 = -24.0;

/// More small things than this in one block are painted on.
const CROWD: u8 = 12;

/// How far along everything is, from 0 to 1.
#[derive(Debug, Clone, Copy)]
struct Beat {
    /// The machine comes in, and the game gets in place before it.
    rise: f32,
    near: f32,
    /// Its door opens, the game goes in, and the door closes.
    open: f32,
    go: f32,
    shut: f32,
    /// It turns around, or folds open.
    turn: f32,
    lit: f32,
    /// How far a tray is in again.
    tray: f32,
    leave: f32,
}

impl Beat {
    fn at(t: f32, way: Way) -> Self {
        // Down the hinge it gets faster, like something that falls.
        let leave = ((t - 1.74) / (LONG - 1.74)).clamp(0.0, 1.0);
        let mut beat = Self {
            rise: ease_back((t - 0.1) / 0.48),
            near: phase(t, 0.0, 0.56),
            open: phase(t, 0.42, 0.68),
            go: phase(t, 0.62, 1.08),
            shut: phase(t, 1.1, 1.36),
            turn: phase(t, 1.12, 1.56),
            lit: phase(t, 1.44, 1.6),
            tray: phase(t, 1.06, 1.42),
            leave: leave * leave,
        };
        if way == Way::Hatch {
            // Its door is closed before it turns around.
            beat.shut = phase(t, 1.06, 1.28);
            beat.turn = phase(t, 1.28, 1.66);
            beat.lit = phase(t, 1.58, 1.72);
        }
        beat
    }
}

/// Where a game is before a machine, in its units, from its middle.
#[derive(Clone, Copy)]
struct Spot {
    at: [f32; 3],
    /// Degrees around each axis.
    turn: [f32; 3],
}

fn between<const N: usize>(from: [f32; N], to: [f32; N], t: f32) -> [f32; N] {
    std::array::from_fn(|i| mix(from[i], to[i], t))
}

/// Where the machine stands, how far it leans, and how far it is turned.
fn stand(machine: &Machine) -> ((f32, f32), f32) {
    let [_, high, _] = machine.size;
    let middle = stage::GAME.0;
    match machine.way {
        Way::Fold => ((middle, 214.0), -46.0),
        Way::Back | Way::Hatch | Way::Edge { .. } | Way::Side => {
            let y = if high > 180.0 { 246.0 } else { 224.0 };
            ((middle, y), -9.0)
        }
        Way::Upright => ((middle, 206.0), -12.0),
        _ if high > 120.0 => ((middle, 306.0 - high / 2.0), -14.0),
        Way::Front { .. } | Way::Tray => ((middle, 234.0), LEANS),
        _ => ((middle, 252.0), LEANS),
    }
}

/// Places before the machine and in it. `foot` is how far the game goes down from its middle, and
/// `size` its width, height and depth, all as small as it is here.
fn spots(machine: &Machine, foot: f32, [_, tall, deep]: [f32; 3]) -> (Spot, Spot) {
    let [w, h, d] = machine.size;
    let [sx, sy] = machine.slot;
    let spot = |at, turn| Spot { at, turn };
    match machine.way {
        Way::Top { .. } => {
            // The highest part around the slot counts.
            let top = -h / 2.0 - raised(machine);
            let y = top - foot + tall * (1.0 - machine.out);
            (spot([sx, y - tall * 0.62 - 24.0, sy], [0.0; 3]), spot([sx, y, sy], [0.0; 3]))
        }
        Way::Front { spin, .. } => {
            let turn = [90.0, 0.0, if spin { 180.0 } else { 0.0 }];
            let half = tall / 2.0;
            // How far the middle of its shape is from the middle of the game.
            let off = if spin { half - foot } else { foot - half };
            let z = d / 2.0 - off;
            let inside = z - half - 6.0 + tall * machine.out;
            (spot([sx, sy, z + half + 26.0], turn), spot([sx, sy, inside], turn))
        }
        Way::Upright => {
            let turn = [0.0, 90.0, 0.0];
            let half = tall / 2.0;
            let z = d / 2.0;
            (spot([sx, sy, z + half + 22.0], turn), spot([sx, sy, z - half - 6.0], turn))
        }
        Way::Lid => {
            let y = -h / 2.0 - 3.0;
            (
                spot([sx, y - 84.0, sy + 20.0], [66.0, 0.0, -40.0]),
                spot([sx, y, sy], [90.0, 0.0, 0.0]),
            )
        }
        Way::Tray => {
            let z = d / 2.0 + tall / 2.0 + 6.0;
            (
                spot([sx, sy - 104.0, z], [66.0, 0.0, -40.0]),
                spot([sx, sy + 1.0, z], [90.0, 0.0, 0.0]),
            )
        }
        Way::Back => {
            // Its face lies a little out of the back, with its upper edge at the end.
            let y = -h / 2.0 + tall - foot - 3.0;
            let z = d / 2.0 - deep / 2.0 + 2.0;
            (spot([sx, y - tall * 0.66 - 16.0, z], [0.0; 3]), spot([sx, y, z], [0.0; 3]))
        }
        Way::Hatch => {
            let y = tall / 2.0 - foot;
            let z = d / 2.0 - deep / 2.0 + 1.0;
            (spot([sx, y - 16.0, z + 92.0], [-14.0, 0.0, 0.0]), spot([sx, y, z], [0.0; 3]))
        }
        Way::Edge { .. } => {
            let y = -h / 2.0 + tall - foot + 4.0;
            (spot([sx, y - tall - 26.0, 0.0], [0.0; 3]), spot([sx, y, 0.0], [0.0; 3]))
        }
        Way::Side => {
            // The contacts point to the machine.
            let turn = [0.0, 0.0, 90.0];
            let half = tall / 2.0;
            let x = w / 2.0 + foot - half - tall * (0.5 - machine.out);
            (spot([x + tall + 26.0, sy, 0.0], turn), spot([x, sy, 0.0], turn))
        }
        Way::Fold => {
            let turn = [90.0, 0.0, 0.0];
            let z = -d / 2.0 + tall - foot + 4.0;
            let y = -1.0;
            (spot([sx, y, z - tall - 24.0], turn), spot([sx, y, z], turn))
        }
    }
}

/// How far the parts around the slot on its top stand out.
fn raised(machine: &Machine) -> f32 {
    let [x, z] = machine.slot;
    let around = machine.parts.iter().filter(|part| {
        let [px, pz, w, d] = part.at;
        part.on == Face::Top
            && part.kind == Kind::One
            && (px - x).abs() < w / 2.0
            && (pz - z).abs() < d / 2.0
    });
    around.fold(0.0, |most, part| most.max(part.high))
}

/// From the middle of a machine to the middle of one of its faces. There, y goes down or to the
/// player, and z goes out.
fn face(machine: &Machine, on: Face) -> Mat4 {
    let [_, h, d] = machine.size;
    match on {
        Face::Front => Mat4::translate(0.0, 0.0, d / 2.0),
        Face::Top => Mat4::translate(0.0, -h / 2.0, 0.0) * turned([90.0, 0.0, 0.0]),
        Face::Back => Mat4::translate(0.0, 0.0, -d / 2.0) * turned([0.0, 180.0, 0.0]),
    }
}

/// Draws the game and its machine `t` seconds after the press. `rest` is how the game stood, with
/// its turn in degrees, and `way` where both go in the end, in units.
pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    u: f32,
    index: usize,
    machine: &'static Machine,
    ((x, y), turn): ((f32, f32), [f32; 3]),
    way: f32,
    t: f32,
) {
    let beat = Beat::at(t, machine.way);
    let (left, top) = stage::corner(p, u);
    let camera = stage::camera(p, u);
    let ((mx, my), leans) = stand(machine);
    let down = way * beat.leave;
    let (mx, my) = (mx + left, my + top);
    let from_hinge = way * (1.0 - beat.rise);
    // It folds open and leans back, so both screens face the player.
    let leans = if machine.way == Way::Fold { mix(leans, -30.0, beat.turn) } else { leans };
    let frame = Mat4::translate(mx, my + down, 0.0) * turned([leans, machine.yaw, 0.0]);
    let around = matches!(machine.way, Way::Back | Way::Hatch);
    let spun = if around { turned([0.0, 180.0 * beat.turn, 0.0]) } else { Mat4::IDENTITY };
    let mut object = p.object(camera);
    let body = Mat4::translate(0.0, from_hinge, 0.0) * frame * spun;
    let back = if around { turned([0.0, 180.0, 0.0]) } else { Mat4::IDENTITY };
    build(app, p, &mut object, index, &(body * back), machine, beat);
    if machine.way == Way::Hatch {
        hatch(p, &mut object, &body, machine, beat);
    }

    let scale = machine.scale;
    let (foot, (wide, deep)) = stage::game_foot(app, index);
    let tall = stage::game_height(app, index);
    let size = [wide, tall, deep].map(|side| side * scale);
    let (before, inside) = spots(machine, foot * scale, size);
    let mut go = beat.go;
    if matches!(machine.way, Way::Edge { flap: true } | Way::Fold) {
        // Past its place, and back up with a click.
        go += 0.07 * (phase(t, 0.9, 1.02) - phase(t, 1.02, 1.12));
    }
    let mut at = between(before.at, inside.at, go);
    if machine.way == Way::Tray {
        let half = size[1] / 2.0;
        at[2] = before.at[2] - (half * 2.0 + 14.0) * beat.tray;
        at[1] = mix(before.at[1], inside.at[1], phase(t, 0.6, 1.0));
    }
    let lies = between(before.turn, inside.turn, go);
    // The short way round from how it stood.
    let own = between(turn, lies, beat.near);
    let tilt = turned([leans * beat.near, machine.yaw * beat.near, 0.0]);
    let place = frame * spun * Mat4::translate(at[0], at[1], at[2]);
    let near = beat.near;
    let pose = Pose {
        x: mix(x, place.0[12], near),
        y: mix(y, place.0[13], near),
        // In front of the machine while that comes up behind it.
        z: mix(0.0, place.0[14], near) + 300.0 * near * (1.0 - near),
        turn: if around && beat.turn > 0.0 {
            tilt * spun * turned(own)
        } else {
            tilt * turned(own)
        },
        scale: mix(1.0, scale, near),
        opacity: 1.0,
    };
    // Whoever has gone in completely behind a closed door needs no drawing.
    let hidden = match machine.way {
        Way::Lid | Way::Hatch => beat.shut >= 1.0,
        Way::Front { .. } | Way::Upright | Way::Fold => machine.out == 0.0 && t > 1.14,
        Way::Tray => beat.tray >= 1.0,
        _ => false,
    };
    if !hidden {
        // One object, so the machine covers what is in it.
        // Once it turns around with the machine, nobody sees the back of the game.
        let detail = if around && beat.turn > 0.0 { Detail::Front } else { Detail::Full };
        stage::game_into(app, p, &mut object, index, pose, detail);
    }
    p.finish(object);

    let [w, h, d] = machine.size;
    // Some stand on legs.
    let legs = machine.parts.iter().filter(|part| part.on == Face::Front);
    let low = legs.fold(h / 2.0, |low, part| low.max(part.at[1] + part.at[3] / 2.0));
    let floor = my + low + 8.0;
    let strength = (beat.rise.clamp(0.0, 1.0)).powi(4) * (1.0 - phase(beat.leave, 0.0, 0.3));
    let lift = if machine.lies || !around { 0.0 } else { 0.5 };
    p.contact(camera, (mx, floor), (machine.yaw.to_radians(), lift), (w, d), 0.8 * strength);
}

fn soft(depth: f32, color: Color) -> Soft {
    Soft { depth, edge: 2.4, color, gloss: 0.62, ..Soft::PLAIN }
}

/// A plate of this size with its middle at `at`. `at` is its front, and it goes `high` back.
fn plate(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    (w, h): (f32, f32),
    high: f32,
    corners: [f32; 4],
    color: Color,
) {
    let spot = *at * Mat4::translate(-w / 2.0, -h / 2.0, 0.0);
    p.mold(object, &spot, (w, h), soft(high, color), Cut { corners, ..Cut::default() });
}

/// Paint on a face.
fn paint(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    (w, h): (f32, f32),
    round: f32,
    color: Color,
) {
    let spot = *at * Mat4::translate(-w / 2.0, -h / 2.0, 0.0);
    let fill = Paint::Fill(color, color, round.min(w / 2.0).min(h / 2.0));
    p.plane(object, &spot, (w, h), true, fill, color);
}

/// `over` is how far flat paint lies over what it is on, so later paint covers earlier paint.
fn part(p: &mut Painter, object: &mut Object, at: &Mat4, part: &Part, over: f32) {
    let [x, y, w, h] = part.at;
    let color = Color::hex(part.color);
    // Molding every key of a keyboard would cost more than the rest of the screen.
    let crowd = matches!(part.kind, Kind::Many(columns, rows) if columns * rows > CROWD);
    let mut one = |x: f32, y: f32, (w, h): (f32, f32)| {
        if part.high > 0.0 && crowd {
            let below = *at * Mat4::translate(x, y + 0.9, over);
            paint(p, object, &below, (w + 0.8, h + 1.0), part.round, color.mix(Color::BLACK, 0.45));
            let spot = *at * Mat4::translate(x, y, over + 0.5);
            paint(p, object, &spot, (w, h), part.round, color);
        } else if part.high == 0.0 {
            let spot = *at * Mat4::translate(x, y, over);
            paint(p, object, &spot, (w, h), part.round, color);
        } else {
            // What is behind the face has no root in it.
            let (out, thick) =
                if part.high > 0.0 { (part.high, part.high + 3.0) } else { (part.high, 8.0) };
            let spot = *at * Mat4::translate(x, y, out);
            plate(p, object, &spot, (w, h), thick, [part.round; 4], color);
        }
    };
    match part.kind {
        Kind::One => one(x, y, (w, h)),
        Kind::Cross => {
            one(x, y, (w, h * 0.34));
            one(x, y, (w * 0.34, h));
        }
        Kind::Many(columns, rows) => {
            let (columns, rows) = (f32::from(columns), f32::from(rows));
            let (step, down) = (w / columns, h / rows);
            // Things in one row alone are as far apart as they are wide.
            let gap = if columns.max(rows) > 6.0 { 0.78 } else { 0.7 };
            let size = (
                if columns > 1.0 { step * gap } else { w },
                if rows > 1.0 { down * gap } else { h },
            );
            for row in 0..rows as usize {
                for column in 0..columns as usize {
                    let x = x + (column as f32 + 0.5) * step - w / 2.0;
                    let y = y + (row as f32 + 0.5) * down - h / 2.0;
                    one(x, y, size);
                }
            }
        }
    }
}

/// The screen of a machine: dark glass that shows the game once it is on.
fn screen(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    size: (f32, f32),
    index: usize,
    lit: f32,
) {
    object.gloss = 1.0;
    paint(p, object, &(*at * Mat4::translate(0.0, 0.0, 1.2)), size, 3.0, Color::hex(0x0a0d12));
    if lit > 0.0 {
        let spot = *at * Mat4::translate(-size.0 / 2.0, -size.1 / 2.0, 1.5);
        stage::cover_on(app, p, object, &spot, size, index, lit);
    }
    object.gloss = 0.0;
}

fn lamp(p: &mut Painter, object: &mut Object, at: &Mat4, machine: &Machine, lit: f32) {
    let (_, [x, y, w, h], color) = machine.lamp;
    let bright = Color::hex(color);
    let color = bright.mix(Color::BLACK, 0.72 * (1.0 - lit));
    // Its light falls on what is around it.
    if lit > 0.0 {
        for (far, much) in [(9.0, 0.12), (5.0, 0.2), (2.0, 0.34)] {
            let spot = *at * Mat4::translate(x, y, 1.6);
            let size = (w + 2.0 * far, h + 2.0 * far);
            paint(p, object, &spot, size, far + h.min(w) / 2.0, bright.alpha(much * lit));
        }
    }
    let spot = *at * Mat4::translate(x, y, 1.8);
    paint(p, object, &spot, (w, h), h.min(w) / 2.0, color);
}

/// Everything about a machine but the game. `at` is its middle.
fn build(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    index: usize,
    at: &Mat4,
    machine: &Machine,
    beat: Beat,
) {
    let [w, h, d] = machine.size;
    let color = Color::hex(machine.color);
    let trim = Color::hex(machine.trim);
    let dark = Color::hex(0x08090b);
    let [front, top, rear] = [Face::Front, Face::Top, Face::Back].map(|on| *at * face(machine, on));
    if machine.lies {
        plate(p, object, &top, (w, d), h, machine.corners, color);
    } else {
        plate(p, object, &front, (w, h), d, machine.corners, color);
    }
    object.over = Some(0.0);
    for (number, each) in machine.parts.iter().enumerate() {
        let over = 0.3 + 0.12 * number as f32;
        // The front of what folds open is inside.
        let place = match (machine.way, each.on) {
            (Way::Fold, _) | (_, Face::Top) => &top,
            (_, Face::Front) => &front,
            (_, Face::Back) => &rear,
        };
        part(p, object, place, each, over);
    }
    let (on, ..) = machine.lamp;
    let place = match on {
        Face::Front => front,
        Face::Top => top,
        Face::Back => rear,
    };
    if let Some([x, y, wide, tall]) = machine.screen {
        // It lies on the highest part under it.
        let under = machine.parts.iter().filter(|part| {
            let [px, py, w, h] = part.at;
            part.on == Face::Front
                && part.kind == Kind::One
                && (px - x).abs() < w / 2.0
                && (py - y).abs() < h / 2.0
        });
        let out = under.fold(0.0f32, |most, part| most.max(part.high));
        let on = if machine.way == Way::Fold { top } else { front };
        let spot = on * Mat4::translate(x, y, out);
        screen(app, p, object, &spot, (wide, tall), index, beat.lit);
    }
    let out = machine.parts.iter().filter(|part| part.on == on && part.kind == Kind::One);
    let [lx, ly, ..] = machine.lamp.1;
    let out = out.fold(0.0f32, |most, part| {
        let [x, y, w, h] = part.at;
        let on_it = (x - lx).abs() < w / 2.0 && (y - ly).abs() < h / 2.0;
        if on_it { most.max(part.high) } else { most }
    });
    lamp(p, object, &(place * Mat4::translate(0.0, 0.0, out)), machine, beat.lit);

    let [sx, sy] = machine.slot;
    let (_, (wide, deep)) = stage::game_foot(app, index);
    let disc = die(&app.games[index].system).is_disc();
    let wide = if disc { 2.0 * stage::disc_radius() } else { wide };
    let [wide, deep] = [wide, deep].map(|side| side * machine.scale);
    let ajar = beat.open * (1.0 - beat.shut);
    match machine.way {
        Way::Top { flaps } => {
            let mouth = top * Mat4::translate(sx, sy, raised(machine));
            let (wide, deep) = (wide + 14.0, deep + 10.0);
            let rim = trim.mix(Color::WHITE, 0.1);
            paint(p, object, &(mouth * lift(1.3)), (wide + 8.0, deep + 8.0), 5.0, rim);
            paint(p, object, &(mouth * lift(1.6)), (wide, deep), 3.0, dark);
            if flaps && beat.open < 1.0 {
                // Both halves give way to the middle.
                for side in [-1.0, 1.0] {
                    let shown = deep / 2.0 * (1.0 - beat.open);
                    let middle = side * (deep / 2.0 - shown / 2.0);
                    let spot = mouth * Mat4::translate(0.0, middle, 1.9);
                    let shade = trim.mix(Color::BLACK, 0.5 * beat.open);
                    paint(p, object, &spot, (wide, shown - 0.4), 0.5, shade);
                }
            }
        }
        Way::Front { door, .. } => {
            let mouth = front * Mat4::translate(sx, sy, 0.0);
            let thick = if disc { 5.0 } else { deep + 5.0 };
            paint(p, object, &(mouth * lift(1.3)), (wide + 16.0, thick + 6.0), 3.0, trim);
            paint(p, object, &(mouth * lift(1.6)), (wide + 8.0, thick), 2.0, dark);
            if door {
                let (wide, tall) = (wide + 26.0, deep + 20.0);
                let hinge = mouth * Mat4::translate(0.0, -tall / 2.0, 3.0);
                let leaf = hinge
                    * turned([104.0 * ajar, 0.0, 0.0])
                    * Mat4::translate(0.0, tall / 2.0, 0.0);
                plate(p, object, &leaf, (wide, tall), 3.0, [2.0; 4], trim);
            }
        }
        Way::Upright => {
            let mouth = front * Mat4::translate(sx, sy, 1.3);
            paint(p, object, &mouth, (7.0, wide + 14.0), 3.0, dark);
        }
        Way::Lid => {
            let [wide, long, round] = machine.lid;
            let bay = top * Mat4::translate(sx, sy, 0.0);
            let across = 2.0 * stage::disc_radius() * machine.scale + 8.0;
            paint(p, object, &(bay * lift(0.4)), (wide - 4.0, long - 4.0), round, dark);
            let ground = Color::hex(0x24262c);
            paint(p, object, &(bay * lift(0.7)), (across, across), across / 2.0, ground);
            plate(p, object, &(bay * lift(3.0)), (13.0, 13.0), 4.0, [6.5; 4], Color::hex(0xb8bcc4));
            let hinge = bay * Mat4::translate(0.0, -long / 2.0, 6.0);
            let leaf =
                hinge * turned([72.0 * ajar, 0.0, 0.0]) * Mat4::translate(0.0, long / 2.0, 0.0);
            plate(p, object, &leaf, (wide, long), 5.0, [round; 4], trim);
            // A ring in the lid, so a round one doesn't look blank.
            let ring = trim.mix(Color::BLACK, 0.16);
            let inner = wide.min(long) * 0.62;
            paint(p, object, &(leaf * lift(0.4)), (inner, inner), inner / 2.0, ring);
            let inner = inner - 5.0;
            paint(p, object, &(leaf * lift(0.6)), (inner, inner), inner / 2.0, trim);
        }
        Way::Tray => {
            let across = 2.0 * stage::disc_radius() * machine.scale;
            let mouth = front * Mat4::translate(sx, sy, 0.0);
            let bezel = (across + 14.0, 15.0);
            // The disc says how far it is out.
            let out = beat.open * (1.0 - beat.tray);
            let reach = (across + 14.0) * out;
            // A closed tray covers its opening.
            if reach > 1.0 {
                paint(p, object, &(mouth * lift(1.3)), bezel, 2.0, dark);
            }
            let leaf = mouth * Mat4::translate(0.0, 0.0, reach + 2.0);
            plate(p, object, &leaf, bezel, 4.0, [2.0; 4], trim.mix(Color::WHITE, 0.06));
            if out > 0.0 {
                let bed = mouth
                    * Mat4::translate(0.0, 4.0, reach - across / 2.0 - 6.0)
                    * turned([90.0, 0.0, 0.0]);
                let bed_color = Color::hex(0x2a2c32);
                plate(p, object, &bed, (across + 8.0, across + 12.0), 3.0, [4.0; 4], bed_color);
                let ring = Color::hex(0x17181c);
                paint(p, object, &(bed * lift(0.4)), (across + 2.0, across + 2.0), across, ring);
            }
        }
        Way::Back => {
            // Rails on both sides of the game, and the ground between them.
            let bay = Mat4::translate(0.0, -h / 2.0, 0.0);
            let tall = stage::game_height(app, index) * machine.scale;
            let spot = rear * bay * Mat4::translate(0.0, tall / 2.0, 0.4);
            paint(p, object, &spot, (wide + 6.0, tall + 6.0), 3.0, dark);
            for side in [-1.0, 1.0] {
                let spot =
                    rear * bay * Mat4::translate(side * (wide / 2.0 + 5.5), tall / 2.0 + 2.0, 3.0);
                plate(p, object, &spot, (5.0, tall + 6.0), 5.0, [2.0; 4], trim);
            }
        }
        Way::Edge { flap } => {
            let mouth = top * Mat4::translate(sx, 0.0, 0.0);
            let (wide, deep) = (wide + 8.0, (deep + 5.0).min(d - 4.0));
            paint(p, object, &(mouth * lift(0.5)), (wide, deep), 2.0, dark);
            if flap {
                let hinge = mouth * Mat4::translate(0.0, -deep / 2.0 - 1.0, 1.5);
                let leaf = hinge
                    * turned([112.0 * ajar, 0.0, 0.0])
                    * Mat4::translate(0.0, deep / 2.0 + 1.0, 0.0);
                plate(p, object, &leaf, (wide + 4.0, deep + 2.0), 1.6, [1.5; 4], trim);
            }
        }
        Way::Side => {
            let side = *at
                * Mat4::translate(w / 2.0, 0.0, 0.0)
                * turned([0.0, 90.0, 0.0])
                * Mat4::translate(0.0, sy, 0.5);
            paint(p, object, &side, (deep + 6.0, wide + 6.0), 2.0, dark);
        }
        Way::Fold => {
            // Closed, the lid lies on the lower half. Its far edge is the hinge.
            let hinge = top * Mat4::translate(0.0, -d / 2.0 + 4.0, 13.0);
            let leaf = hinge
                * turned([112.0 * beat.turn, 0.0, 0.0])
                * Mat4::translate(0.0, d / 2.0 - 4.0, 0.0);
            let corners = machine.corners;
            plate(p, object, &leaf, (w, d), 11.0, corners, trim);
            if beat.turn > 0.0 {
                let inside = leaf * Mat4::translate(0.0, 0.0, -11.0) * turned([180.0, 0.0, 0.0]);
                screen(app, p, object, &inside, (146.0, 88.0), index, beat.lit);
                for side in [-1.0, 1.0] {
                    let spot = inside * Mat4::translate(side * 90.0, 0.0, 0.5);
                    let holes = Color::BLACK.alpha(0.4);
                    paint(p, object, &spot, (9.0, 26.0), 4.0, holes);
                }
            }
        }
        // It has a hatch, which stays with its back.
        Way::Hatch => {
            let bay = rear * lift(0.4);
            let across = wide + 10.0;
            let high = stage::game_height(app, index) * machine.scale + 8.0;
            paint(p, object, &bay, (across, high), 14.0, dark);
        }
    }
    object.over = None;
}

/// Out of a face.
fn lift(by: f32) -> Mat4 {
    Mat4::translate(0.0, 0.0, by)
}

/// The round door on the back of a handheld. `at` is its middle, with its back to the player.
fn hatch(p: &mut Painter, object: &mut Object, at: &Mat4, machine: &Machine, beat: Beat) {
    let [_, h, d] = machine.size;
    let (wide, tall) = (112.0, h - 8.0);
    let ajar = beat.open * (1.0 - beat.shut);
    let hinge = *at * Mat4::translate(0.0, -tall / 2.0, d / 2.0 + 5.0);
    let leaf = hinge * turned([140.0 * ajar, 0.0, 0.0]) * Mat4::translate(0.0, tall / 2.0, 0.0);
    let corners = [34.0, 34.0, 50.0, 50.0];
    let trim = Color::hex(machine.trim);
    plate(p, object, &leaf, (wide, tall), 3.0, corners, Color::hex(machine.color));
    object.over = Some(1.0);
    for (size, color) in [(92.0, trim), (82.0, Color::hex(machine.color)), (26.0, trim)] {
        let spot = leaf * lift(0.4 + (92.0 - size) * 0.01);
        paint(p, object, &spot, (size, size), size / 2.0, color);
    }
    object.over = None;
}

//! A game goes into the machine of its system: the machine comes up from the hinge, takes the
//! game, wakes up, and goes down with it into the console.

use crate::app::App;
use crate::audio::{HEAD, Sound};
use crate::geometry::Mat4;
use crate::machines::{Block, CLOSED, Face, Kind, LANDS, LONG, Machine, Part, Way};
use crate::media::{die, plastic};
use crate::paint::{Cut, HOLE, Matter, Object, Paint, Painter, Ribs, Soft, WELL, Well};
use crate::replica::{self, Make, Pane, Replica};
use crate::scene::Wallpaper;
use crate::stage::{self, Detail, Pose, turned};
use crate::theme::Color;
use crate::tween::{ease_back, mix, phase};

/// Degrees that a machine leans to the player, so its top shows.
const LEANS: f32 = -24.0;

/// How thick a lid is.
const LID: f32 = 5.4;
/// How far the feet lift a machine.
const FEET: f32 = 5.0;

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
    /// How far a closed lid still has to be pressed down.
    press: f32,
    leave: f32,
    /// How far everything gives way for a moment, because something landed in it or closed, and the
    /// degrees that it rocks.
    jolt: f32,
    rock: f32,
    /// How far its power button is down.
    push: f32,
    /// Its lamp, which may be on before its screen, and flicker.
    lamp: f32,
}

/// How bright a light still is so many seconds after it flashed.
fn fade(since: f32) -> f32 {
    1.0 - phase(since, 0.03, 0.09)
}

/// A knock that dies away.
fn knock(since: f32) -> f32 {
    if since <= 0.0 { 0.0 } else { (-15.0 * since).exp() * (30.0 * since).sin() }
}

/// Something on a spring: slow at first, then a little too far, and back. The more it turns for how
/// stiff it is, the further it goes.
fn swing(since: f32, stiff: f32, turns: f32) -> f32 {
    if since <= 0.0 {
        return 0.0;
    }
    let (sin, cos) = (turns * since).sin_cos();
    1.0 - (-stiff * since).exp() * (cos + stiff / turns * sin)
}

/// How a modeled handheld is held: its middle, how much closer it is, and degrees to lean and turn.
fn held(beat: &Beat, t: f32) -> ((f32, f32), f32, [f32; 2]) {
    let open = beat.turn;
    let middle = stage::GAME.0;
    let near = 34.0 * open;
    let settles = phase(t, 0.1, 0.95);
    let yaw = mix(mix(-27.0, -14.0, settles), -8.0, open.min(1.0));
    ((middle, mix(210.0, 243.0, open)), near, [mix(-39.0, -26.0, open), yaw])
}

/// How much higher than others a modeled console stands, and how much closer to the player.
fn room(machine: &Machine) -> (f32, f32) {
    match machine.way {
        // What waits before it needs room there.
        Way::Front { .. } => (20.0, 34.0),
        // Its tray comes even closer.
        Way::Tray => (20.0, 46.0),
        // Its open lid nearly reaches the edge of the screen.
        Way::Lid if machine.size[1] > 150.0 => (0.0, 54.0),
        // The highest one, with a game above it.
        Way::Edge { .. } if machine.size[1] > 180.0 => (4.0, 8.0),
        _ => (10.0, 66.0),
    }
}

/// The same for a modeled console, which is set down before the player.
fn set(machine: &Machine, beat: &Beat, t: f32) -> ((f32, f32), f32, [f32; 2]) {
    let ((x, y), leans) = stand(machine);
    // It turns to the player while it comes, and once it is on, it comes a little closer.
    let settles = swing(t - 0.13, 7.5, 5.5);
    let (up, close) = room(machine);
    let near = close + 24.0 * phase(t, 1.36, 1.86);
    let yaw = machine.yaw + 15.0 * (settles - 1.0) + 3.0 * phase(t, 1.0, 1.9);
    ((x, y - up), near, [leans - 7.0 * (1.0 - settles) - 1.5 * beat.lit, yaw])
}

impl Beat {
    fn at(t: f32, machine: &Machine, disc: bool) -> Self {
        let way = machine.way;
        // Down the hinge it gets faster, like something that falls.
        let leave = ((t - 1.74) / (LONG - 1.74)).clamp(0.0, 1.0);
        let mut beat = Self {
            rise: ease_back((t - 0.16) / 0.46),
            near: phase(t, 0.0, 0.5),
            open: phase(t, 0.44, 0.7),
            go: phase(t, 0.64, 1.06),
            shut: phase(t, 1.12, 1.36),
            turn: phase(t, 1.12, 1.56),
            lit: phase(t, 1.44, 1.6),
            tray: phase(t, 1.14, 1.46),
            press: 1.0 - phase(t, 1.36, 1.43),
            leave: leave * leave,
            jolt: 3.4 * knock(t - LANDS),
            rock: 1.3 * knock(t - LANDS),
            push: 0.0,
            lamp: 0.0,
        };
        // What closes, or comes to its end.
        let shuts = match way {
            Way::Front { door: true, .. } | Way::Lid | Way::Edge { flap: true } => Some(CLOSED),
            Way::Tray => Some(1.46),
            Way::Hatch => Some(1.28),
            // It is open all the way.
            Way::Fold => Some(1.55),
            _ => None,
        };
        if let Some(at) = shuts {
            beat.jolt += 1.8 * knock(t - at);
            beat.rock -= 0.7 * knock(t - at);
        }
        if let Some(at) = machine.power(disc) {
            beat.lit = phase(t, at, at + 0.13);
            // Down with a click, and halfway back.
            beat.push = phase(t, at - 0.09, at) * (1.0 - 0.55 * phase(t, at + 0.05, at + 0.17));
            beat.jolt += 0.7 * knock(t - at);
        }
        if matches!(way, Way::Fold | Way::Edge { .. }) {
            // The game waits behind it or above it, so that has to be there first.
            beat.rise = ease_back((t - 0.26) / 0.4);
        }
        if matches!(way, Way::Edge { flap: true }) {
            // It stands still before its cover swings up to the game.
            beat.open = phase(t, 0.54, 0.72);
            beat.go = phase(t, 0.68, 1.06);
        }
        if way == Way::Lid {
            // The lid is out of the way before the disc comes near.
            beat.open = phase(t, 0.28, 0.5);
            beat.near = phase(t, 0.0, 0.6);
            beat.go = phase(t, 0.68, 1.06);
        }
        if way == Way::Hatch {
            // Its door is closed before it turns around.
            beat.shut = phase(t, 1.08, 1.28);
            beat.turn = phase(t, 1.28, 1.66);
            beat.lit = phase(t, 1.58, 1.72);
        }
        if machine.real.is_some()
            && matches!(
                way,
                Way::Top { .. }
                    | Way::Front { .. }
                    | Way::Lid
                    | Way::Tray
                    | Way::Back
                    | Way::Hatch
                    | Way::Edge { .. }
                    | Way::Side
                    | Way::Upright
            )
        {
            beat.rise = swing(t - 0.13, 11.0, 7.0);
            // It is heavy: it gives way further, and rocks longer.
            beat.jolt += 1.4 * knock(t - LANDS);
            beat.rock += 0.9 * knock(t - LANDS - 0.02);
            let leave = ((t - 1.78) / (LONG - 1.78)).clamp(0.0, 1.0);
            beat.leave = leave * leave;
        }
        if machine.real.is_some() && matches!(way, Way::Front { door: true, .. }) {
            // Its door swings up a little too far, falls shut, and springs off once.
            beat.open = swing(t - 0.44, 16.0, 11.0);
            let falls = ((t - 1.12) / (CLOSED - 1.12)).clamp(0.0, 1.0);
            beat.shut = falls * falls - 0.05 * knock(t - CLOSED).max(0.0);
        }
        if machine.real.is_some() && matches!(way, Way::Edge { flap: true }) {
            beat.open = swing(t - 0.44, 16.0, 11.0);
            let falls = ((t - 1.14) / (CLOSED - 1.14)).clamp(0.0, 1.0);
            beat.shut = falls * falls - 0.05 * knock(t - CLOSED).max(0.0);
        }
        if machine.real.is_some() && way == Way::Hatch {
            beat.open = swing(t - 0.24, 13.0, 9.0);
            let falls = ((t - 1.07) / (1.28 - 1.07)).clamp(0.0, 1.0);
            beat.shut = falls * falls;
        }
        if machine.real.is_some() && way == Way::Tray {
            // It runs out fast, and slower to its end.
            beat.open = swing(t - 0.36, 9.0, 9.0).min(1.0);
        }
        if machine.real.is_some() && way == Way::Lid {
            // A spring throws it open. It falls shut and gives a little when the catch takes it.
            beat.open = swing(t - 0.26, 12.0, 9.0);
            let falls = ((t - 1.06) / (CLOSED - 1.06)).clamp(0.0, 1.0);
            beat.shut = falls * falls - 0.03 * knock(t - CLOSED).max(0.0);
        }
        if machine.real.is_some() && way == Way::Fold {
            // The lid is thrown open, goes a little too far, and comes back.
            beat.turn = swing(t - 1.07, 10.5, 11.5);
            // What the knock of the lid does to the rest.
            beat.jolt += 1.6 * knock(t - 1.34);
            beat.rise = swing(t - 0.13, 11.5, 8.0);
            beat.lit = machine.power(disc).map_or(0.0, |at| phase(t, at, at + 0.26));
            let leave = ((t - 1.8) / (LONG - 1.8)).clamp(0.0, 1.0);
            beat.leave = leave * leave;
        }
        beat.lamp = beat.lit;
        if let Some((at, _)) =
            machine.sounds(disc).iter().find(|(_, sound)| *sound == Sound::Floppy)
        {
            // It lights up whenever the head moves.
            let step = |head: &f32| ((t - at - head) / 0.012).clamp(0.0, 1.0) * fade(t - at - head);
            beat.lamp =
                HEAD.iter().map(step).fold(0.0, f32::max).max(phase(t, at + 0.6, at + 0.68));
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
        // Its open lid needs the room above it.
        Way::Lid if high > 120.0 => ((middle, 332.0 - high / 2.0), -14.0),
        _ if high > 120.0 => ((middle, 312.0 - high / 2.0), -14.0),
        // What comes out of it far down needs room below it.
        Way::Front { .. } | Way::Tray => ((middle, 234.0 - machine.slot[1].max(0.0)), LEANS),
        _ => ((middle, 252.0), LEANS),
    }
}

/// How far the bed of a tray lies under its middle.
const BED: f32 = 4.0;
/// How far the edge of an opening stands out.
const RIM: f32 = 2.0;

/// Places before the machine and in it. `foot` is how far the game goes down from its middle, and
/// `size` its width, height and depth, all as small as it is here.
fn spots(machine: &Machine, foot: f32, [_, tall, deep]: [f32; 3]) -> (Spot, Spot) {
    let [w, h, d] = machine.size;
    let [sx, sy] = machine.slot;
    let spot = |at, turn| Spot { at, turn };
    match machine.way {
        Way::Top { .. } => {
            // The highest part around the slot counts.
            let top = -h / 2.0 - machine.raised();
            let y = top - foot + tall * (1.0 - machine.out);
            (spot([sx, y - tall * 0.62 - 22.0, sy], [0.0; 3]), spot([sx, y, sy], [0.0; 3]))
        }
        Way::Front { spin, door } => {
            let turn = [90.0, 0.0, if spin { 180.0 } else { 0.0 }];
            let half = tall / 2.0;
            // How far the middle of its shape is from the middle of the game.
            let off = if spin { half - foot } else { foot - half };
            let z = d / 2.0 - off;
            let inside = z - half - 6.0 + tall * machine.out;
            // Clear of what a door swings through.
            let before = if door { 34.0 } else { 26.0 };
            (spot([sx, sy, z + half + before], turn), spot([sx, sy, inside], turn))
        }
        Way::Upright => {
            let turn = [0.0, 90.0, 0.0];
            let half = tall / 2.0;
            let z = d / 2.0;
            (spot([sx, sy, z + half + 22.0], turn), spot([sx, sy, z - half - 6.0], turn))
        }
        Way::Lid => {
            // In the bowl of a modeled one, and on top of others.
            let sinks = if machine.real.is_some() { 6.8 } else { 0.0 };
            let y = -h / 2.0 - deep / 2.0 - 0.6 + sinks;
            (
                spot([sx, y - 88.0 - sinks, sy + 58.0], [66.0, 0.0, -40.0]),
                spot([sx, y, sy], [90.0, 0.0, 0.0]),
            )
        }
        Way::Tray => {
            let z = d / 2.0 + tall / 2.0 + 6.0;
            (
                spot([sx, sy - 90.0, z], [66.0, 0.0, -40.0]),
                spot([sx, sy + BED - deep / 2.0 - 0.8, z], [90.0, 0.0, 0.0]),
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
            // In the bowl of a modeled one.
            let out = if machine.real.is_some() { -1.2 } else { 1.0 };
            let z = d / 2.0 - deep / 2.0 + out;
            (spot([sx, y - 14.0, z + 122.0], [-14.0, 0.0, 0.0]), spot([sx, y, z], [0.0; 3]))
        }
        Way::Edge { .. } => {
            let y = -h / 2.0 + tall - foot + 4.0;
            // Above what its cover swings through.
            let above = if machine.size[1] > 180.0 { 15.0 } else { 25.0 };
            (spot([sx, y - tall - above, 0.0], [0.0; 3]), spot([sx, y, 0.0], [0.0; 3]))
        }
        Way::Side => {
            // The contacts point to the machine.
            let turn = [0.0, 0.0, 90.0];
            let half = tall / 2.0;
            let x = w / 2.0 + foot - half - tall * (0.5 - machine.out);
            (spot([x + tall + 34.0, sy, 0.0], turn), spot([x, sy, 0.0], turn))
        }
        Way::Fold => {
            let turn = [90.0, 0.0, 0.0];
            let z = -d / 2.0 + tall - foot + 4.0;
            let y = -1.0;
            (spot([sx, y, z - tall - 24.0], turn), spot([sx, y, z], turn))
        }
    }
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

/// Where everything is at one moment, in units of the screen.
struct Moment {
    beat: Beat,
    /// The middle of the machine, with its back turned if it turns around.
    body: Mat4,
    /// The game, on its way or in its place.
    game: Pose,
    hidden: bool,
}

/// Whether it shows its back at first.
fn turns(machine: &Machine) -> bool {
    matches!(machine.way, Way::Back | Way::Hatch)
}

/// `rest` is how the game stood, with its turn in degrees, and `way` where both go in the end.
fn moment(
    app: &App,
    index: usize,
    machine: &Machine,
    (left, top): (f32, f32),
    ((x, y), turn): ((f32, f32), [f32; 3]),
    way: f32,
    t: f32,
) -> Moment {
    let disc = die(&app.games[index].system).is_disc();
    let beat = Beat::at(t, machine, disc);
    let real = machine.real.is_some();
    let ((mx, my), leans) = stand(machine);
    let (((mx, my), close), [leans, yaw]) = if real {
        let (middle, close, turn) =
            if machine.way == Way::Fold { held(&beat, t) } else { set(machine, &beat, t) };
        ((middle, close), turn)
    } else {
        (((mx, my), 0.0), [leans, machine.yaw])
    };
    // A tall one goes further, so that nothing of it is left.
    let down = way * beat.leave * if real { 1.16 } else { 1.0 };
    let (mx, my) = (mx + left, my + top);
    let from_hinge = way * (1.0 - beat.rise);
    // It folds open and leans back, so both screens face the player.
    let folds = machine.way == Way::Fold && !real;
    let leans = if folds { mix(leans, -30.0, beat.turn) } else { leans };
    let leans = leans + beat.rock;
    let frame = Mat4::translate(mx, my + down + beat.jolt, close) * turned([leans, yaw, 0.0]);
    let around = turns(machine);
    let spun = if around { turned([0.0, 180.0 * beat.turn, 0.0]) } else { Mat4::IDENTITY };
    let body = Mat4::translate(0.0, from_hinge, 0.0) * frame * spun;

    let scale = machine.scale;
    let (foot, (wide, deep)) = stage::game_foot(app, index);
    let tall = stage::game_height(app, index);
    let size = [wide, tall, deep].map(|side| side * scale);
    let (before, inside) = spots(machine, foot * scale, size);
    let mut go = beat.go;
    // It is level before it touches what it lies on.
    let level = if matches!(machine.way, Way::Lid | Way::Tray) { phase(t, 0.58, 0.92) } else { go };
    if matches!(machine.way, Way::Edge { flap: true } | Way::Fold) {
        // Past its place, and back up with a click.
        go += 0.07 * (phase(t, 0.9, 1.02) - phase(t, 1.02, 1.12));
    }
    if !matches!(machine.way, Way::Lid | Way::Tray | Way::Hatch | Way::Upright) {
        // It takes a small run-up.
        go -= 0.06 * phase(t, 0.5, 0.66) * (1.0 - phase(t, 0.68, 0.86));
    }
    let mut at = between(before.at, inside.at, go);
    if machine.way == Way::Tray {
        let half = size[1] / 2.0;
        at[2] = before.at[2] - (half * 2.0 + 14.0) * beat.tray;
        at[1] = mix(before.at[1], inside.at[1], phase(t, 0.62, 1.02));
    }
    let mut lies = between(before.turn, inside.turn, level);
    if machine.way == Way::Lid {
        // The motor starts while the lid closes.
        lies[2] += 420.0 * ((t - 1.06) / 0.3).clamp(0.0, 1.0).powi(2);
    }
    // The short way round from how it stood.
    let own = between(turn, lies, beat.near);
    let tilt = turned([leans * beat.near, yaw * beat.near, 0.0]);
    let place = frame * spun * Mat4::translate(at[0], at[1], at[2]);
    let near = beat.near;
    let game = Pose {
        x: mix(x, place.0[12], near),
        y: mix(y, place.0[13], near),
        // In front of the machine while that comes up behind it.
        z: mix(0.0, place.0[14], near) + 520.0 * near * (1.0 - near).powf(1.3),
        turn: if around && beat.turn > 0.0 {
            tilt * spun * turned(own)
        } else {
            tilt * turned(own)
        },
        // Small first, so it stays on the screen while it comes closer.
        scale: mix(1.0, scale, phase(t, 0.0, 0.34)),
        opacity: 1.0,
        squash: 0.0,
    };
    // Whoever has gone in completely behind a closed door needs no drawing.
    let hidden = match machine.way {
        Way::Lid | Way::Hatch => beat.shut >= 1.0,
        Way::Front { .. } | Way::Upright | Way::Fold => machine.out == 0.0 && t > 1.14,
        Way::Tray => beat.tray >= 1.0,
        _ => false,
    };
    Moment { beat, body, game, hidden }
}

/// Draws the game and its machine `t` seconds after the press.
pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    u: f32,
    index: usize,
    machine: &'static Machine,
    rest: ((f32, f32), [f32; 3]),
    way: f32,
    t: f32,
) {
    let camera = stage::camera(p, u);
    let corner = stage::corner(p, u);
    let now = moment(app, index, machine, corner, rest, way, t);
    let mut object = p.object(camera);
    let ground = corner.1 + ground(machine);
    let strength =
        (now.beat.rise.clamp(0.0, 1.0)).powi(4) * (1.0 - phase(now.beat.leave, 0.0, 0.3));
    if let Some(make) = machine.real {
        let ground = (corner.0 + stage::GAME.0, ground, strength);
        replicate(app, p, &mut object, index, &now, (machine, make), ground);
    } else {
        build(app, p, &mut object, index, &now.body, machine, now.beat);
    }
    let Moment { beat, game, hidden, .. } = now;
    let around = turns(machine);
    if !hidden {
        // One object, so the machine covers what is in it.
        // Once it turns around with the machine, nobody sees the back of the game.
        let detail = if around && beat.turn > 0.0 { Detail::Front } else { Detail::Full };
        stage::game_into(app, p, &mut object, index, game, detail);
    }
    p.finish(object);

    let [w, h, d] = machine.size;
    if machine.real.is_some() {
        // Its shade comes with it.
        return;
    }
    let ((mx, my), leans) = stand(machine);
    let (mx, my) = (mx + corner.0, my + corner.1);
    // Some stand on legs or feet.
    let legs = machine.parts.iter().filter(|part| part.on == Face::Front);
    let low = legs.fold(h / 2.0, |low, part| low.max(part.at[1] + part.at[3] / 2.0));
    // Handhelds lean back only a little, so their shadow touches their lower edge.
    let (sin, cos) = leans.to_radians().sin_cos();
    let edge = low * cos - d / 2.0 * sin + 1.0;
    let floor = my + edge.min(low + 8.0 + if machine.feet() { FEET } else { 0.0 });
    let strength = (beat.rise.clamp(0.0, 1.0)).powi(4) * (1.0 - phase(beat.leave, 0.0, 0.3));
    let lift = if machine.lies || !around { 0.0 } else { 0.5 };
    p.contact(
        camera,
        [mx, floor, 0.0],
        (machine.yaw.to_radians(), lift),
        (w, d.max(34.0), 6.0),
        0.8 * strength,
    );
}

/// Where the ground is under a machine that floats above it.
const GROUND: f32 = 304.0;

/// The same for this machine: a little below its lowest edge.
fn ground(machine: &Machine) -> f32 {
    if machine.way == Way::Fold {
        return GROUND;
    }
    let ([_, h, d], ((_, y), leans)) = (machine.size, stand(machine));
    let (sin, cos) = leans.to_radians().sin_cos();
    // A stand reaches further down.
    let stands = machine.parts.iter().filter(|part| part.high < 0.0);
    let low = stands.map(|part| part.at[1] + part.at[3] / 2.0).fold(h / 2.0, f32::max);
    y - room(machine).0 + low * cos - d / 2.0 * sin + 9.0
}

/// Adds a machine that has a mesh of its own. `ground` is where that is, and how much of the machine
/// it shows.
fn replicate(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    index: usize,
    Moment { beat, body, game, hidden }: &Moment,
    (machine, make): (&Machine, Make),
    (middle, floor, strength): (f32, f32, f32),
) {
    // Its back is to the player first, as in build().
    let body = &if turns(machine) { *body * turned([0.0, 180.0, 0.0]) } else { *body };
    let mirrors = app.wallpaper_now() == Wallpaper::Waves && !app.eases.lite;
    let still = replica::rows(body);
    let blank = Replica {
        make,
        parts: [still; replica::PARTS],
        folds: false,
        fills: turns(machine)
            || matches!(machine.way, Way::Edge { .. })
                && machine.parts.iter().all(|part| part.matter != Matter::Glass),
        lite: app.eases.lite,
        eye: [0.0; 4],
        order: [0.0; 4],
        lid: replica::NOWHERE,
        hides: Color::BLACK,
        panes: [Pane::NONE; 2],
        picture: None,
        plain: [Color::BLACK; 2],
        lamp: [0.0; 4],
        glow: Color::hex(machine.lamp.2),
        floor,
        mirror: if mirrors { 0.72 * strength } else { 0.0 },
        shade: [strength, middle, 0.56 * machine.size[0]],
    };
    let replica = if machine.way == Way::Fold {
        folded(app, p, index, body, machine, *beat, blank)
    } else {
        let (foot, (wide, deep)) = stage::game_foot(app, index);
        let tall = stage::game_height(app, index);
        let wide = stage::game_width(app, index).max(wide);
        let own = [wide, tall, deep].map(|side| side * machine.scale);
        // Where the game is, as a plate.
        let at = Mat4::translate(game.x, game.y, game.z)
            * game.turn
            * Mat4::scale(game.scale)
            * Mat4::translate(0.0, foot - tall / 2.0, 0.0);
        let mut replica = blank;
        // On a tray that goes in, it lies too close to shade anything, and standing it is too thin.
        if !hidden && beat.tray <= 0.0 && machine.way != Way::Upright {
            // A square within a disc, because its corners would show.
            let round = if die(&app.games[index].system).is_disc() { 0.8 } else { 1.0 };
            replica.lid = replica::plate(&at, ((wide - 8.0) * round, (tall - 4.0) * round));
            replica.hides = plastic(&app.games[index].system).mix(Color::BLACK, 0.3);
        }
        let dips = (at.point([0.0, tall / 2.0, 0.0]), own);
        parted(machine, body, *beat, dips, &mut replica);
        if let Some([x, y, wide, tall]) = machine.screen {
            let (picture, uv, plain) = stage::screens(app, p, index, [wide / tall; 2]);
            let on = Face::Front;
            let (out, _) = machine.ground(on, [x, y, 0.0, 0.0], machine.parts.len());
            let spot = *body * face(machine, on) * Mat4::translate(x, y, out + 0.5);
            replica.panes[1] = Pane::new(&spot, (wide, tall), uv[1], beat.lit);
            (replica.picture, replica.plain) = (picture, plain);
        }
        replica
    };
    p.replica(object, body.0[14], replica);
}

/// Where the parts of a modeled console are that move, in the order of its mesh: its power button,
/// and the flaps in its slot. `low` is the lower end of the game, and its size there.
fn parted(
    machine: &Machine,
    body: &Mat4,
    beat: Beat,
    (low, [wide, _, deep]): ([f32; 3], [f32; 3]),
    replica: &mut Replica,
) {
    let [_, h, _] = machine.size;
    let mut next = 1;
    if let Some(number) = machine.button() {
        let button = &machine.parts[number];
        let down = -0.62 * button.high * beat.push;
        let way = face(machine, button.on);
        let by = [way.0[8], way.0[9], way.0[10]].map(|v| v * down);
        replica.parts[next] = replica::rows(&(*body * Mat4::translate(by[0], by[1], by[2])));
        next += 1;
    }
    let (on, [x, y, ..], _) = machine.lamp;
    let (out, _) = machine.ground(on, [x, y, 0.0, 0.0], machine.parts.len());
    let at = (*body * face(machine, on)).point([x, y, out + 1.6]);
    replica.lamp = [at[0], at[1], at[2], beat.lamp];
    if matches!(machine.way, Way::Front { door: true, .. }) {
        // It hangs from its upper edge.
        let [sx, sy] = machine.slot;
        let tall = deep + 20.0;
        let hinge =
            *body * face(machine, Face::Front) * Mat4::translate(sx, sy - tall / 2.0, RIM + 3.6);
        let ajar = turned([DOOR_OPENS * beat.open * (1.0 - beat.shut), 0.0, 0.0]);
        let d = machine.size[2];
        let back = Mat4::translate(-sx, tall / 2.0 - sy, -d / 2.0 - RIM - 3.6);
        replica.parts[next] = replica::rows(&(hinge * ajar * back));
    }
    if machine.way == (Way::Edge { flap: true }) {
        // It hangs from its far edge.
        let hinge = [machine.slot[0], -h / 2.0 - machine.raised() - 1.6, -deep / 2.0 - 3.5];
        let ajar = FLAP_OPENS * beat.open * (1.0 - beat.shut);
        let at = *body
            * Mat4::translate(hinge[0], hinge[1], hinge[2])
            * turned([ajar, 0.0, 0.0])
            * Mat4::translate(-hinge[0], -hinge[1], -hinge[2]);
        replica.parts[next] = replica::rows(&at);
    }
    if machine.way == Way::Hatch {
        // It hangs from its upper edge, over the disc.
        let d = machine.size[2];
        let hinge = Mat4::translate(0.0, -52.5, 1.4);
        let ajar = turned([HATCH_OPENS * beat.open * (1.0 - beat.shut), 0.0, 0.0]);
        let to = turned([0.0, 180.0, 0.0]) * Mat4::translate(0.0, 0.0, d / 2.0);
        let back = Mat4::translate(0.0, 52.5, -1.4) * to;
        replica.parts[next] =
            replica::rows(&(*body * face(machine, Face::Back) * hinge * ajar * back));
    }
    if machine.way == Way::Tray {
        // It runs out as far as the disc is wide.
        let reach = 2.0 * stage::disc_radius() * machine.scale + 14.0;
        let out = reach * beat.open * (1.0 - beat.tray);
        replica.parts[next] = replica::rows(&(*body * Mat4::translate(0.0, 0.0, out)));
    }
    if machine.way == Way::Lid {
        // It hangs from its back edge.
        let [sx, sy] = machine.slot;
        let [wide, long, round] = machine.lid;
        let hinge = [sx, -h / 2.0 - 1.6, sy - long / 2.0];
        let ajar = beat.open * (1.0 - beat.shut);
        let at = *body
            * Mat4::translate(hinge[0], hinge[1], hinge[2])
            * turned([LID_LIFTS * ajar, 0.0, 0.0])
            * Mat4::translate(-hinge[0], -hinge[1], -hinge[2]);
        replica.parts[next] = replica::rows(&at);
        if beat.shut > 0.3 {
            // Now it is what keeps light off the bowl.
            let middle = at * Mat4::translate(sx, -h / 2.0 - 1.0, sy) * turned([90.0, 0.0, 0.0]);
            // Within its round corners.
            let [wide, long] = [wide, long].map(|side| side - 0.6 * round - 8.0);
            replica.lid = replica::plate(&middle, (wide, long));
            replica.hides = Color::hex(machine.trim).mix(Color::BLACK, 0.3);
        }
    }
    if machine.way == (Way::Top { flaps: true }) {
        // Each hangs from a long edge of the slot, and the game pushes it down.
        let [sx, sy] = machine.slot;
        let top = -h / 2.0 - machine.raised() - 0.3;
        let half = (deep + 9.0) / 2.0;
        let own = body.before(low);
        let over = (own[0] - sx).abs() < wide && (own[2] - sy).abs() < half;
        let push = if over { (own[1] - top).max(0.0) } else { 0.0 };
        let gap = 4.5;
        let long = half - 0.35;
        // It lies against the edge of the game, and later against its side.
        let angle = (push / gap).atan().min((gap / long).acos()).to_degrees();
        for side in [-1.0, 1.0] {
            let hinge = [sx, top, sy + side * half];
            let turn = turned([side * angle, 0.0, 0.0]);
            let at = *body
                * Mat4::translate(hinge[0], hinge[1], hinge[2])
                * turn
                * Mat4::translate(-hinge[0], -hinge[1], -hinge[2]);
            replica.parts[next] = replica::rows(&at);
            next += 1;
        }
    }
}

/// A handheld that folds open.
fn folded(
    app: &mut App,
    p: &mut Painter,
    index: usize,
    body: &Mat4,
    machine: &Machine,
    beat: Beat,
    blank: Replica,
) -> Replica {
    let [_, h, _] = machine.size;
    // Its mesh stands on the middle of its lower side.
    let low = *body * Mat4::translate(0.0, h / 2.0, 0.0);
    let hinge = Mat4::translate(0.0, -32.0, -74.6);
    let lid =
        low * hinge * turned([LID_OPENS * beat.turn, 0.0, 0.0]) * Mat4::translate(0.0, 32.0, 74.6);
    // The places of both screens, as the mesh has them.
    let above = lid * Mat4::translate(0.0, -33.3, 7.0) * turned([-90.0, 0.0, 0.0]);
    let below = low * Mat4::translate(0.0, -28.2, -3.0) * turned([90.0, 0.0, 0.0]);
    let plate = lid * Mat4::translate(0.0, -32.6, 5.0) * turned([90.0, 0.0, 0.0]);
    let (wide, tall) = match machine.real {
        Some(Make::ThreeDs) => ((176.0, 105.6), (112.0, 84.0)),
        _ => ((124.0, 93.0), (124.0, 93.0)),
    };
    let (picture, uv, plain) = stage::screens(app, p, index, [wide.0 / wide.1, tall.0 / tall.1]);
    // The upper one is there first.
    let lit = [beat.lit, phase(beat.lit, 0.35, 1.0)];
    let lamp = low.point([machine.lamp.1[0], -21.4, 71.5]);
    let [low, lid] = [&low, &lid].map(replica::rows);
    Replica {
        parts: [low, lid, low, low],
        folds: true,
        lid: replica::plate(&plate, (machine.size[0] - 2.0, 138.0)),
        hides: Color::hex(0x8e8a85),
        panes: [Pane::new(&above, wide, uv[0], lit[0]), Pane::new(&below, tall, uv[1], lit[1])],
        picture,
        plain,
        lamp: [lamp[0], lamp[1], lamp[2], beat.lamp],
        ..blank
    }
}

/// How far the flap over the slot of a handheld opens, in degrees.
const FLAP_OPENS: f32 = 112.0;
/// How far the door on the back of a handheld goes up, in degrees.
const HATCH_OPENS: f32 = 132.0;
/// How far a lid goes up, in degrees.
const LID_LIFTS: f32 = 80.0;
/// Degrees that a door over a slot opens.
const DOOR_OPENS: f32 = 104.0;
/// Degrees that the lid of a modeled handheld opens.
const LID_OPENS: f32 = 121.0;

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
    shaded(p, object, &spot, (w, h), round, (color, color));
}

/// Paint that changes from one color to another on its way down. `at` is its corner.
fn shaded(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    (w, h): (f32, f32),
    round: f32,
    (from, to): (Color, Color),
) {
    // Paint at the same depth comes closer with every sheet, so many of them would show through
    // what is in front of them.
    object.over = object.over.map(|over| over + 0.001);
    let fill = Paint::Fill(from, to, round.min(w / 2.0).min(h / 2.0));
    p.plane(object, at, (w, h), true, fill, from);
}

/// A plate with an opening in it, dark inside. `at` is its middle on the face, and it stands out
/// by `high`. What goes in there ends at its edge.
fn opening(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    (w, h): (f32, f32),
    (edge, high, round): (f32, f32, f32),
    color: Color,
) {
    let top = *at * lift(high);
    let (wide, tall) = (w + 2.0 * edge, h + 2.0 * edge);
    let spot = top * Mat4::translate(-wide / 2.0, -tall / 2.0, 0.0);
    let round_out = (round + edge).min(tall / 2.0).min(wide / 2.0);
    let cut =
        Cut { corners: [round_out; 4], well: Some([edge, edge, w, h]), round, ..Cut::default() };
    p.mold(object, &spot, (wide, tall), Soft { edge: 1.2, ..soft(high + 3.0, color) }, cut);
    object.well = Some(Well { at: top, size: (w, h), round });
    let ground = top * Mat4::translate(-w / 2.0, -h / 2.0, -WELL);
    // The far wall catches a little light, and further in there is none.
    let far = color.mix(Color::BLACK, 0.72);
    shaded(p, object, &ground, (w, h), 0.0, (far, Color::hex(0x060709)));
    object.well = None;
}

/// A socket with rows of contacts.
fn port(p: &mut Painter, object: &mut Object, at: &Mat4, (w, h): (f32, f32), part: &Part) {
    let color = Color::hex(part.color);
    let edge = (0.14 * h).clamp(1.6, 3.4);
    let inside = (w - 2.0 * edge, h - 2.0 * edge);
    opening(p, object, at, inside, (edge, part.high, (part.round - edge).max(1.4)), color);
    let across = (inside.0 / 5.0) as usize;
    let gold = Color::hex(0xc9a65a);
    let step = inside.0 * 0.76 / across.max(1) as f32;
    let top = *at * lift(part.high);
    object.well = Some(Well { at: top, size: inside, round: 1.4 });
    for pin in 0..across.min(9) {
        let x = (pin as f32 - (across.min(9) - 1) as f32 / 2.0) * step;
        let spot = *at * Mat4::translate(x, 0.0, part.high - WELL + 0.2);
        paint(p, object, &spot, (1.7, 1.7f32.max(inside.1 * 0.28)), 0.8, gold);
    }
    object.well = None;
}

/// Something that stands out, with its front at `at`.
fn shape(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    size: (f32, f32),
    high: f32,
    part: &Part,
) {
    let look = Soft { matter: part.matter, ..soft(high, Color::hex(part.color)) };
    // The edge of something this flat is thinner than a pixel, and would only glitter.
    let look = if part.high < 1.3 { Soft { gloss: 0.2, ..look } } else { look };
    let look = if part.edge > 0.0 { Soft { edge: part.edge, ..look } } else { look };
    let corners = part.corners.unwrap_or([part.round; 4]);
    let (slope, taper) = (part.slope, part.taper);
    let cut = Cut { corners, slope, taper, ..Cut::default() };
    let (w, h) = size;
    let area = |w: f32, h: f32| Ribs::Front([3.0, 3.0, w - 6.0, h - 6.0]);
    // Ribs run from left to right on their body, so for others the body lies on its side.
    if part.kind == Kind::Finned {
        let spot = *at * turned([0.0, 0.0, 90.0]) * Mat4::translate(-h / 2.0, -w / 2.0, 0.0);
        p.mold(object, &spot, (h, w), look, Cut { ribs: area(h, w), ..cut });
        return;
    }
    let ribs = if part.kind == Kind::Ribbed { area(w, h) } else { Ribs::None };
    p.mold(
        object,
        &(*at * Mat4::translate(-w / 2.0, -h / 2.0, 0.0)),
        size,
        look,
        Cut { ribs, ..cut },
    );
}

/// The keys of a keyboard around `at`.
fn keyboard(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    part: &Part,
    (rows, other): (&[&str], u32),
) {
    let [_, _, w, h] = part.at;
    // How many quarters of a key something takes, whether that is a key, and what is on it.
    let read = |word: &str| {
        let wide = || word[1..].parse::<f32>().unwrap_or(4.0);
        match word.as_bytes() {
            [b'.', _, ..] => (wide(), None),
            [b'=', _, ..] => (wide(), Some((part.color, None))),
            [b'*', _, ..] => (wide(), Some((other, None))),
            _ => (4.0, Some((part.color, word.chars().next()))),
        }
    };
    let long = |row: &&str| row.split(' ').map(|word| read(word).0).sum::<f32>();
    let quarter = w / rows.iter().map(long).fold(1.0, f32::max);
    let down = h / rows.len() as f32;
    for (number, row) in rows.iter().enumerate() {
        let y = (number as f32 + 0.5) * down - h / 2.0;
        let mut x = -w / 2.0;
        for word in row.split(' ') {
            let (wide, key) = read(word);
            let middle = x + wide * quarter / 2.0;
            x += wide * quarter;
            let Some((color, letter)) = key else { continue };
            let size = (wide * quarter - 1.4, down - 1.4);
            let key = Part { color, taper: 1.5, edge: 1.1, kind: Kind::One, ..*part };
            let spot = *at * Mat4::translate(middle, y, part.high);
            shape(p, object, &spot, size, part.high + 2.0, &key);
            let Some(letter) = letter else { continue };
            let color = Color::hex(color);
            let ink = if color.0[0] + color.0[1] + color.0[2] > 1.4 {
                Color::hex(0x24262b)
            } else {
                Color::hex(0xe9eaec)
            };
            let mut word = [0; 4];
            let spot = spot * Mat4::translate(-0.2 * size.0, -0.4, 0.3);
            print(p, object, &spot, 4.6, ink.alpha(0.85), letter.encode_utf8(&mut word));
        }
    }
}

/// Words around `at`, with capital letters of this height.
fn print(p: &mut Painter, object: &mut Object, at: &Mat4, high: f32, color: Color, words: &str) {
    // Capital letters are this much of the size of a font.
    let px = high / 0.7;
    let wide = p.fonts.width(px, words);
    p.plane_text(object, at, px, -wide / 2.0, high / 2.0, color, words);
}

/// `at` is the middle of what it is on, where that is, and `over` is how far flat paint lies over
/// that, so later paint covers earlier paint.
fn part(p: &mut Painter, object: &mut Object, at: &Mat4, part: &Part, over: f32) {
    let [_, _, w, h] = part.at;
    let color = Color::hex(part.color);
    let slits = matches!(part.kind, Kind::Many(columns, rows) if columns.max(rows) > 3);
    let mut one = |x: f32, y: f32, (w, h): (f32, f32)| {
        let sheet = |x: f32, y: f32, by: f32| *at * Mat4::translate(x, y, over + by);
        if part.high == 0.0 {
            paint(p, object, &sheet(x, y, 0.0), (w, h), part.round, color);
            if slits {
                // The lower edge of each one catches the light.
                let light = Color::WHITE.alpha(0.13);
                let spot = if w > h { (x, y + h / 2.0, w, 0.9) } else { (x + w / 2.0, y, 0.9, h) };
                paint(p, object, &sheet(spot.0, spot.1, 0.02), (spot.2, spot.3), 0.4, light);
            }
            return;
        }
        // What is behind the face has no root in it.
        let thick = if part.high > 0.0 { part.high + 3.0 } else { 8.0 };
        let small = w.max(h) < 60.0;
        // It would cover what is lower than paint, which lies a little closer to the eye.
        if part.high > over + 1.2 && small && part.corners.is_none() {
            // The gap around it.
            let spot = sheet(x, y + 0.5, 0.0);
            paint(p, object, &spot, (w + 2.4, h + 2.4), part.round + 1.2, Color::BLACK.alpha(0.34));
        }
        let spot = *at * Mat4::translate(x, y, part.high);
        if part.high > 25.0 && w == h {
            // A stick with a ball on it.
            let shaft = spot * lift(-w * 0.6);
            let steel = Part { color: 0xb4b8bf, matter: Matter::Metal, round: w * 0.2, ..*part };
            shape(p, object, &shaft, (w * 0.4, h * 0.4), part.high - w * 0.6, &steel);
            let ball = Part { edge: w / 2.0, round: w / 2.0, matter: Matter::Gloss, ..*part };
            shape(p, object, &spot, (w, h), w, &ball);
            return;
        }
        shape(p, object, &spot, (w, h), thick, part);
        if part.high > 2.0 && small && w.min(h) > 9.0 && w == h && part.round > 0.4 * w {
            // Round ones are a little hollow, so a finger stays on them.
            let spot = *at * Mat4::translate(x - 0.36 * w, y - 0.36 * h, part.high + 0.1);
            let (from, to) = (Color::BLACK.alpha(0.2), Color::WHITE.alpha(0.13));
            shaded(p, object, &spot, (0.72 * w, 0.72 * h), 0.36 * w, (from, to));
        }
    };
    match part.kind {
        Kind::One | Kind::Ribbed | Kind::Finned => one(0.0, 0.0, (w, h)),
        Kind::Keys(rows, other) => keyboard(p, object, at, part, (rows, other)),
        Kind::Text(words) => print(p, object, &(*at * lift(over)), h, color, words),
        Kind::Dent => {
            // Dark below its upper edge, and light on its lower one.
            let corner = |by: f32, up: f32, out: f32| {
                *at * Mat4::translate(-w / 2.0 + by, -h / 2.0 + up, over + out)
            };
            let (dark, light) = (Color::BLACK.alpha(0.42), Color::WHITE.alpha(0.2));
            shaded(
                p,
                object,
                &corner(-0.7, -0.3, 0.0),
                (w + 1.4, h + 1.2),
                part.round,
                (dark, light),
            );
            let ground = (color.mix(Color::BLACK, 0.26), color.mix(Color::BLACK, 0.08));
            shaded(p, object, &corner(0.0, 0.0, 0.03), (w, h), part.round, ground);
        }
        Kind::Ports(columns) => {
            let step = w / f32::from(columns);
            for column in 0..columns {
                let x = (f32::from(column) + 0.5) * step - w / 2.0;
                port(p, object, &(*at * Mat4::translate(x, 0.0, 0.0)), (step * 0.74, h), part);
            }
        }
        Kind::Cross => {
            one(0.0, 0.0, (w, h * 0.34));
            one(0.0, 0.0, (w * 0.34, h));
            // A thumb finds its middle.
            let spot = *at * lift(part.high + 0.3);
            paint(p, object, &spot, (w * 0.2, w * 0.2), w, Color::BLACK.alpha(0.28));
        }
        Kind::Many(columns, rows) => {
            let (columns, rows) = (f32::from(columns), f32::from(rows));
            let (step, down) = (w / columns, h / rows);
            // Things in one row alone are as far apart as they are wide.
            let gap = if part.high == 0.0 && columns.max(rows) > 6.0 {
                0.56
            } else if columns.max(rows) > 6.0 {
                0.78
            } else {
                0.7
            };
            let size = (
                if columns > 1.0 { step * gap } else { w },
                if rows > 1.0 { down * gap } else { h },
            );
            for row in 0..rows as usize {
                for column in 0..columns as usize {
                    let x = (column as f32 + 0.5) * step - w / 2.0;
                    let y = (row as f32 + 0.5) * down - h / 2.0;
                    one(x, y, size);
                }
            }
        }
    }
}

/// Everything in a list, on something that is flat.
fn on_cover(p: &mut Painter, object: &mut Object, at: &Mat4, parts: &[Part]) {
    for (number, each) in parts.iter().enumerate() {
        let [x, y, ..] = each.at;
        part(p, object, &(*at * Mat4::translate(x, y, 0.0)), each, 0.3 + 0.05 * number as f32);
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
    let corner = |by: f32| *at * Mat4::translate(-size.0 / 2.0, -size.1 / 2.0, by);
    if lit > 0.0 {
        object.over = object.over.map(|over| over + 0.001);
        stage::cover_on(app, p, object, &corner(1.5), size, index, lit);
        // It flares up before the picture is there.
        let flash = Color::hex(0xdff2ff).alpha(0.75 * (1.0 - lit) * (lit * 6.0).min(1.0));
        shaded(p, object, &corner(1.7), size, 3.0, (flash, flash));
    }
    // The sky in the glass.
    let sky = (Color::WHITE.alpha(0.15 - 0.07 * lit), Color::WHITE.alpha(0.0));
    shaded(p, object, &corner(1.8), (size.0, 0.46 * size.1), 3.0, sky);
    object.gloss = 0.0;
}

fn lamp(p: &mut Painter, object: &mut Object, at: &Mat4, machine: &Machine, lit: f32) {
    let (_, [_, _, w, h], color) = machine.lamp;
    let bright = Color::hex(color);
    let color = bright.mix(Color::BLACK, 0.72 * (1.0 - lit));
    // Its light falls on what is around it.
    if lit > 0.0 {
        for (far, much) in [(9.0, 0.12), (5.0, 0.2), (2.0, 0.34)] {
            let spot = *at * lift(1.0);
            let size = (w + 2.0 * far, h + 2.0 * far);
            paint(p, object, &spot, size, far + h.min(w) / 2.0, bright.alpha(much * lit));
        }
    }
    let spot = *at * lift(1.1);
    let frame = Color::BLACK.alpha(0.5);
    paint(p, object, &spot, (w + 2.0, h + 2.0), h.min(w) / 2.0 + 1.0, frame);
    let spot = *at * lift(1.2);
    paint(p, object, &spot, (w, h), h.min(w) / 2.0, color);
}

/// Everything about a machine but the game. `body` is its middle, as in [`Moment`].
fn build(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    index: usize,
    body: &Mat4,
    machine: &Machine,
    beat: Beat,
) {
    if machine.way == Way::Hatch {
        hatch(p, object, body, machine, beat);
    }
    let at = &if turns(machine) { *body * turned([0.0, 180.0, 0.0]) } else { *body };
    let [w, h, d] = machine.size;
    let color = Color::hex(machine.color);
    let trim = Color::hex(machine.trim);
    let dark = Color::hex(0x08090b);
    let [front, top, rear] = [Face::Front, Face::Top, Face::Back].map(|on| *at * face(machine, on));
    for block in machine.body() {
        let ([x, y, z], [w, h, d]) = (block.at, block.size);
        let middle = *at * Mat4::translate(x, y, z);
        let (face, wide, tall, deep) = if block.on == Face::Top {
            (middle * Mat4::translate(0.0, -h / 2.0, 0.0) * turned([90.0, 0.0, 0.0]), w, d, h)
        } else {
            (middle * lift(d / 2.0), w, h, d)
        };
        let Block { corners, slope, taper, seam, .. } = block;
        let look = Soft { matter: block.matter, ..soft(deep, Color::hex(block.color)) };
        let look = if block.edge > 0.0 { Soft { edge: block.edge, ..look } } else { look };
        let cut = Cut { corners, slope, taper, seam, ..Cut::default() };
        p.mold(
            object,
            &(face * Mat4::translate(-wide / 2.0, -tall / 2.0, 0.0)),
            (wide, tall),
            look,
            cut,
        );
    }
    if machine.feet() {
        // It stands on rubber.
        let rubber = Color::hex(0x101114);
        for side in [-1.0, 1.0] {
            let spot = front * Mat4::translate(side * (w / 2.0 - 34.0), h / 2.0 + FEET / 2.0, -9.0);
            plate(p, object, &spot, (28.0, FEET + 3.0), 22.0, [2.0; 4], rubber);
        }
    }
    object.over = Some(0.0);
    let power = machine.button();
    // The front of what folds open is inside.
    let plane = |on: Face| match (machine.way, on) {
        (Way::Fold, _) | (_, Face::Top) => &top,
        (_, Face::Front) => &front,
        (_, Face::Back) => &rear,
    };
    for (number, each) in machine.parts.iter().enumerate() {
        // Where it is on the body, or on what stands out from that.
        let [x, y, ..] = each.at;
        let legs = each.high < 0.0;
        let (out, tilt) = if legs { (0.0, 0.0) } else { machine.ground(each.on, each.at, number) };
        let place = *plane(each.on)
            * Mat4::translate(x, y, out)
            * turned([tilt, 0.0, 0.0])
            * turned([0.0, 0.0, each.turn]);
        let over = 0.3 + 0.05 * number as f32;
        if power == Some(number) {
            let down = Part { high: each.high * (1.0 - 0.62 * beat.push), ..*each };
            part(p, object, &place, &down, over);
        } else if let (Some(button), Kind::Text(_)) = (power.map(|on| machine.parts[on]), each.kind)
            && button.on == each.on
            && (button.at[0] - x).abs() < button.at[2] / 2.0
            && (button.at[1] - y).abs() < button.at[3] / 2.0
        {
            // The word on it goes down with it.
            part(p, object, &(place * lift(-0.62 * button.high * beat.push)), each, over);
        } else {
            part(p, object, &place, each, over);
        }
    }
    let all = machine.parts.len();
    if let Some([x, y, wide, tall]) = machine.screen {
        // It lies on what is under its middle.
        let on = if machine.way == Way::Fold { Face::Top } else { Face::Front };
        let (out, tilt) = machine.ground(on, [x, y, 0.0, 0.0], all);
        let spot = *plane(on) * Mat4::translate(x, y, out) * turned([tilt, 0.0, 0.0]);
        screen(app, p, object, &spot, (wide, tall), index, beat.lit);
    }
    let (on, [x, y, ..], _) = machine.lamp;
    let (out, tilt) = machine.ground(on, [x, y, 0.0, 0.0], all);
    // The light of an upright slot is in it.
    let out = if machine.way == Way::Upright { RIM - 1.0 } else { out };
    let spot = *plane(on) * Mat4::translate(x, y, out) * turned([tilt, 0.0, 0.0]);
    lamp(p, object, &spot, machine, beat.lamp);

    let [sx, sy] = machine.slot;
    let (_, (wide, deep)) = stage::game_foot(app, index);
    let disc = die(&app.games[index].system).is_disc();
    let wide =
        if disc { 2.0 * stage::disc_radius() } else { stage::game_width(app, index).max(wide) };
    let [wide, deep] = [wide, deep].map(|side| side * machine.scale);
    let ajar = beat.open * (1.0 - beat.shut);
    match machine.way {
        Way::Top { flaps } => {
            let mouth = top * Mat4::translate(sx, sy, machine.raised());
            let (wide, deep) = (wide + 12.0, deep + 9.0);
            let rim = trim.mix(Color::WHITE, 0.08);
            opening(p, object, &mouth, (wide, deep), (5.0, RIM, 2.5), rim);
            contacts(p, object, &mouth, wide * 0.62, deep, RIM);
            if flaps && beat.open < 1.0 {
                // Both halves give way to the middle.
                for side in [-1.0, 1.0] {
                    let shown = deep / 2.0 * (1.0 - beat.open);
                    let middle = side * (deep / 2.0 - shown / 2.0);
                    let spot = mouth * Mat4::translate(0.0, middle, RIM + 0.3);
                    let shade = trim.mix(Color::BLACK, 0.5 * beat.open);
                    paint(p, object, &spot, (wide, shown - 0.4), 0.5, shade);
                    // A ridge along the edge where they meet.
                    let edge = side * (deep / 2.0 - shown + 1.2);
                    let spot = mouth * Mat4::translate(0.0, edge, RIM + 0.4);
                    let light = Color::WHITE.alpha(0.14 * (1.0 - beat.open));
                    paint(p, object, &spot, (wide - 6.0, 0.9), 0.4, light);
                }
            }
        }
        Way::Front { door, .. } => {
            let mouth = front * Mat4::translate(sx, sy, 0.0);
            let thick = if disc { 5.0 } else { deep + 5.0 };
            opening(p, object, &mouth, (wide + 8.0, thick), (4.0, RIM, 2.0), trim);
            // A drive has none.
            if !disc && (door || machine.out > 0.0) {
                contacts(p, object, &mouth, wide * 0.6, thick, RIM);
            }
            if door {
                let (wide, tall) = (wide + 26.0, deep + 20.0);
                let hinge = mouth * Mat4::translate(0.0, -tall / 2.0, RIM + 3.6);
                let leaf = hinge
                    * turned([DOOR_OPENS * ajar, 0.0, 0.0])
                    * Mat4::translate(0.0, tall / 2.0, 0.0);
                plate(p, object, &leaf, (wide, tall), 3.0, [2.0; 4], trim);
                on_cover(p, object, &leaf, machine.cover);
                // A lip to lift it by, and a line that sets it off.
                let lip = leaf * Mat4::translate(0.0, tall / 2.0 - 4.0, 0.3);
                paint(p, object, &lip, (wide - 12.0, 3.0), 1.5, trim.mix(Color::BLACK, 0.3));
                let line = leaf * Mat4::translate(0.0, -tall / 2.0 + 4.0, 0.3);
                paint(p, object, &line, (wide - 12.0, 1.0), 0.5, Color::WHITE.alpha(0.25));
            }
        }
        Way::Upright => {
            let mouth = front * Mat4::translate(sx, sy, 0.0);
            opening(p, object, &mouth, (7.0, wide + 14.0), (2.6, RIM, 3.0), trim);
        }
        Way::Lid => {
            let [wide, long, round] = machine.lid;
            let bay = top * Mat4::translate(sx, sy, 0.0);
            let across = 2.0 * stage::disc_radius() * machine.scale + 7.0;
            paint(p, object, &(bay * lift(0.1)), (wide - 3.0, long - 3.0), round, dark);
            // The bowl, lighter where the light falls in.
            let bowl = bay * Mat4::translate(-across / 2.0, -across / 2.0, 0.2);
            let ground = (Color::hex(0x17191d), Color::hex(0x30333a));
            shaded(p, object, &bowl, (across, across), across / 2.0, ground);
            let ring = across * 0.46;
            paint(p, object, &(bay * lift(0.3)), (ring, ring), ring / 2.0, Color::hex(0x3d4149));
            let ring = ring - 5.0;
            paint(p, object, &(bay * lift(0.4)), (ring, ring), ring / 2.0, Color::hex(0x1c1e23));
            // The lens on its rail.
            let rail = bay * Mat4::translate(0.0, across * 0.35, 0.5);
            paint(p, object, &rail, (10.0, across * 0.24), 4.0, Color::hex(0x0b0c0e));
            let lens = bay * Mat4::translate(0.0, across * 0.33, 0.6);
            paint(p, object, &lens, (7.0, 7.0), 3.5, Color::hex(0x7f9cff));
            let hub = 1.7 * HOLE * stage::disc_radius() * machine.scale;
            let metal = Color::hex(0xb8bcc4);
            plate(
                p,
                object,
                &(bay * lift(if machine.real.is_some() { -6.4 } else { 3.4 })),
                (hub, hub),
                4.0,
                [hub / 2.0; 4],
                metal,
            );
            // It closes above the disc, and then it is pressed down.
            let above = if ajar > 0.0 || beat.shut <= 0.0 { LID + deep + 1.6 } else { LID };
            let above = if beat.shut >= 1.0 { LID + (deep + 1.6) * beat.press } else { above };
            let above =
                if beat.open <= 0.0 { LID } else { mix(LID, above, (beat.open * 5.0).min(1.0)) };
            let hinge = bay * Mat4::translate(0.0, -long / 2.0, above);
            let leaf =
                hinge * turned([80.0 * ajar, 0.0, 0.0]) * Mat4::translate(0.0, long / 2.0, 0.0);
            plate(p, object, &leaf, (wide, long), LID - 0.4, [round; 4], trim);
            let inner = wide.min(long) * 0.62;
            if machine.cover.is_empty() {
                // A ring in the lid, so a round one doesn't look blank.
                let ring = trim.mix(Color::BLACK, 0.18);
                paint(p, object, &(leaf * lift(0.4)), (inner, inner), inner / 2.0, ring);
                let inner = inner - 4.0;
                let sheen = leaf * Mat4::translate(-inner / 2.0, -inner / 2.0, 0.5);
                let shine = (trim.mix(Color::WHITE, 0.1), trim.mix(Color::BLACK, 0.05));
                shaded(p, object, &sheen, (inner, inner), inner / 2.0, shine);
            }
            on_cover(p, object, &leaf, machine.cover);
            // Its front edge has a place for a finger.
            let grip = leaf * Mat4::translate(0.0, long / 2.0 - 6.0, 0.4);
            paint(p, object, &grip, (26.0, 3.4), 1.7, trim.mix(Color::BLACK, 0.26));
            if ajar > 0.0 {
                // Under it are ribs and the clamp that holds the disc.
                let under = leaf * lift(0.4 - LID) * turned([180.0, 0.0, 0.0]);
                let shade = trim.mix(Color::BLACK, 0.24);
                let size = (wide - 10.0, long - 10.0);
                paint(p, object, &(under * lift(0.2)), size, (round - 5.0).max(2.0), shade);
                for (size, color) in [
                    (inner, trim.mix(Color::BLACK, 0.36)),
                    (inner - 5.0, shade),
                    (30.0, trim.mix(Color::BLACK, 0.5)),
                    (22.0, Color::hex(0x9ba0a8)),
                    (9.0, Color::hex(0x4a4e55)),
                ] {
                    let by = 0.3 + (inner - size) * 0.002;
                    paint(p, object, &(under * lift(by)), (size, size), size / 2.0, color);
                }
            }
        }
        Way::Tray => {
            let across = 2.0 * stage::disc_radius() * machine.scale;
            let mouth = front * Mat4::translate(sx, sy, 0.0);
            let bezel = (across + 14.0, 15.0);
            let edge = trim.mix(Color::BLACK, 0.3);
            opening(p, object, &mouth, (bezel.0 + 1.6, bezel.1 + 1.6), (2.4, 1.0, 2.0), edge);
            // The disc says how far it is out.
            let out = beat.open * (1.0 - beat.tray);
            let reach = (across + 14.0) * out;
            let leaf = mouth * Mat4::translate(0.0, 0.0, reach + 2.6);
            let light = trim.mix(Color::WHITE, 0.06);
            plate(p, object, &leaf, bezel, 4.0, [2.0; 4], light);
            let line = leaf * Mat4::translate(0.0, 4.4, 0.3);
            paint(p, object, &line, (bezel.0 - 16.0, 1.2), 0.6, trim.mix(Color::BLACK, 0.4));
            let line = leaf * Mat4::translate(0.0, -5.2, 0.3);
            paint(p, object, &line, (bezel.0 - 10.0, 0.9), 0.4, Color::WHITE.alpha(0.16));
            if out > 0.0 {
                let bed = mouth
                    * Mat4::translate(0.0, BED, reach - across / 2.0 - 6.0)
                    * turned([90.0, 0.0, 0.0]);
                let bed_color = Color::hex(0x2f3239);
                plate(p, object, &bed, (across + 8.0, across + 12.0), 3.0, [4.0; 4], bed_color);
                // Room for a large disc and for a small one.
                let bowl = bed * Mat4::translate(-across / 2.0 - 1.0, -across / 2.0 - 1.0, 0.1);
                let shade = (Color::hex(0x121317), Color::hex(0x22252b));
                shaded(p, object, &bowl, (across + 2.0, across + 2.0), across, shade);
                for (size, color) in [(0.68, 0x363a42), (0.66, 0x1a1c21), (0.3, 0x3c4048)] {
                    let size = size * across;
                    let by = 0.5 - 0.0005 * size;
                    paint(p, object, &(bed * lift(by)), (size, size), size, Color::hex(color));
                }
                let hub = 1.7 * HOLE * stage::disc_radius() * machine.scale;
                let spot = bed * lift(3.0);
                plate(p, object, &spot, (hub, hub), 3.4, [hub / 2.0; 4], Color::hex(0x8d929b));
            }
        }
        Way::Back => {
            // Rails on both sides of the game, and the ground between them.
            let bay = Mat4::translate(0.0, -h / 2.0, 0.0);
            let tall = stage::game_height(app, index) * machine.scale;
            let spot = rear * bay * Mat4::translate(-wide / 2.0 - 3.0, -2.0, 0.2);
            let ground = (Color::hex(0x1c1e22), Color::hex(0x060709));
            shaded(p, object, &spot, (wide + 6.0, tall + 6.0), 3.0, ground);
            contacts(
                p,
                object,
                &(rear * bay * Mat4::translate(0.0, tall - 6.0, 0.4)),
                wide * 0.6,
                14.0,
                0.0,
            );
            for side in [-1.0, 1.0] {
                let spot =
                    rear * bay * Mat4::translate(side * (wide / 2.0 + 5.8), tall / 2.0 + 3.0, 4.0);
                plate(p, object, &spot, (5.0, tall + 5.0), 6.0, [2.0; 4], trim);
            }
            // The edge that the game comes to rest on.
            let spot = rear * bay * Mat4::translate(0.0, tall + 5.0, 4.0);
            plate(p, object, &spot, (wide + 16.6, 6.0), 6.0, [2.0; 4], trim);
            screws(p, object, &rear, machine, wide / 2.0 + 9.0);
            let free = h - tall - 24.0;
            if free > 44.0 {
                // Between the lower screws.
                let corner = machine.corners[2].max(machine.corners[3]);
                let across = (w * 0.62).min(w - 2.0 * (screw(corner) + 7.0));
                battery(
                    p,
                    object,
                    &(rear * Mat4::translate(0.0, h / 2.0 - free / 2.0 - 6.0, 0.0)),
                    (across, free - 10.0),
                    color,
                );
            }
        }
        Way::Edge { flap } => {
            let mouth = top * Mat4::translate(sx, 0.0, 0.0);
            let (wide, deep) = (wide + 8.0, (deep + 5.0).min(d - 8.0));
            opening(p, object, &mouth, (wide, deep), (2.0, 1.4, 1.6), trim);
            if flap {
                let hinge = mouth * Mat4::translate(0.0, -deep / 2.0 - 1.0, 3.4);
                let leaf = hinge
                    * turned([112.0 * ajar, 0.0, 0.0])
                    * Mat4::translate(0.0, deep / 2.0 + 1.0, 0.0);
                plate(p, object, &leaf, (wide + 4.0, deep + 2.0), 1.8, [1.5; 4], trim);
            }
        }
        Way::Side => {
            let side = *at * Mat4::translate(w / 2.0, sy, 0.0) * turned([0.0, 90.0, 0.0]);
            opening(p, object, &side, (deep + 5.0, wide + 6.0), (3.0, RIM, 2.0), trim);
        }
        Way::Fold => {
            // Closed, the lid lies on the lower half. Its far edge is the hinge.
            let hinge = top * Mat4::translate(0.0, -d / 2.0 + 4.0, 13.0);
            let leaf = hinge
                * turned([112.0 * beat.turn, 0.0, 0.0])
                * Mat4::translate(0.0, d / 2.0 - 4.0, 0.0);
            let corners = machine.corners;
            plate(p, object, &leaf, (w, d), 11.0, corners, trim);
            // The way in, on the far side, and the joints of the hinge.
            let mouth = *at * Mat4::translate(sx, -1.0, -d / 2.0) * turned([0.0, 180.0, 0.0]);
            opening(p, object, &mouth, (wide + 5.0, deep + 4.0), (2.0, 1.2, 1.4), trim);
            for side in [-1.0, 1.0] {
                let joint = top * Mat4::translate(side * (w / 2.0 - 34.0), -d / 2.0 + 5.0, 8.0);
                plate(p, object, &joint, (40.0, 9.0), 9.0, [3.0; 4], color);
            }
            // A sheen on the lid, so it isn't blank while it is closed.
            let sheen = leaf * Mat4::translate(-w / 2.0 + 9.0, -d / 2.0 + 9.0, 0.3);
            let light = (Color::WHITE.alpha(0.1), Color::WHITE.alpha(0.0));
            shaded(p, object, &sheen, (w - 18.0, d - 18.0), 8.0, light);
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
            screws(p, object, &rear, machine, wide / 2.0 + 9.0);
        }
    }
    object.over = None;
}

/// Out of a face.
fn lift(by: f32) -> Mat4 {
    Mat4::translate(0.0, 0.0, by)
}

/// Contacts deep in an opening, which only show where the light falls in.
fn contacts(p: &mut Painter, object: &mut Object, at: &Mat4, wide: f32, deep: f32, high: f32) {
    let many = (wide / 5.0) as usize;
    let gold = Color::hex(0xb08a3c).alpha(0.75);
    // As deep as the ground they are on.
    let ground = if high > 0.0 { high - WELL } else { 0.0 };
    if high > 0.0 {
        object.well = Some(Well { at: *at * lift(high), size: (wide / 0.6, deep), round: 1.0 });
    }
    for pin in 0..many {
        let x = (pin as f32 - (many - 1) as f32 / 2.0) * 5.0;
        let spot = *at * Mat4::translate(x, 0.0, ground + 0.2);
        paint(p, object, &spot, (2.6, deep * 0.3), 0.6, gold);
    }
    object.well = None;
}

/// How far a screw is from both edges of a corner this round.
fn screw(corner: f32) -> f32 {
    11.0 + 0.32 * corner.abs()
}

/// Screws in the corners of a back, beside what takes up `bay` on both sides of its middle.
fn screws(p: &mut Painter, object: &mut Object, rear: &Mat4, machine: &Machine, bay: f32) {
    let [w, h, _] = machine.size;
    for (corner, (sx, sy)) in
        machine.corners.iter().zip([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)])
    {
        let by = screw(*corner);
        // Not under the rails.
        if sy < 0.0 && w / 2.0 - by < bay + 6.0 {
            continue;
        }
        // Seen from behind, left and right are the other way round.
        let spot = *rear * Mat4::translate(-sx * (w / 2.0 - by), sy * (h / 2.0 - by), 0.2);
        paint(p, object, &spot, (8.0, 8.0), 4.0, Color::BLACK.alpha(0.55));
        paint(p, object, &(spot * lift(0.1)), (5.6, 5.6), 2.8, Color::hex(0x8e939b));
        paint(p, object, &(spot * lift(0.2)), (4.4, 1.1), 0.5, Color::hex(0x34373d));
        paint(p, object, &(spot * lift(0.2)), (1.1, 4.4), 0.5, Color::hex(0x34373d));
    }
}

/// The door of the batteries, with its catch.
fn battery(p: &mut Painter, object: &mut Object, at: &Mat4, (w, h): (f32, f32), color: Color) {
    paint(p, object, &(*at * lift(0.2)), (w, h), 5.0, color.mix(Color::BLACK, 0.4));
    paint(p, object, &(*at * lift(0.3)), (w - 2.0, h - 2.0), 4.2, color.mix(Color::WHITE, 0.04));
    let catch = *at * Mat4::translate(0.0, -h / 2.0 + 7.0, 0.4);
    paint(p, object, &catch, (22.0, 6.0), 3.0, color.mix(Color::BLACK, 0.3));
    for line in 0..3 {
        let spot = *at * Mat4::translate(0.0, h / 2.0 - 7.0 - 5.0 * line as f32, 0.4);
        paint(p, object, &spot, (w * 0.4, 1.4), 0.7, color.mix(Color::BLACK, 0.24));
    }
}

/// The round door on the back of a handheld. `at` is its middle, with its back to the player.
fn hatch(p: &mut Painter, object: &mut Object, at: &Mat4, machine: &Machine, beat: Beat) {
    let [_, h, d] = machine.size;
    let (wide, tall) = if machine.real.is_some() { (105.0, 105.0) } else { (112.0, h - 8.0) };
    let ajar = beat.open * (1.0 - beat.shut);
    let hinge = *at * Mat4::translate(0.0, -tall / 2.0, d / 2.0 + 7.0);
    let leaf = hinge * turned([140.0 * ajar, 0.0, 0.0]) * Mat4::translate(0.0, tall / 2.0, 0.0);
    let corners = [34.0, 34.0, 50.0, 50.0];
    let trim = Color::hex(machine.trim);
    plate(p, object, &leaf, (wide, tall), 3.0, corners, Color::hex(machine.color));
    object.over = Some(1.0);
    if ajar > 0.0 {
        let under = leaf * lift(-3.0) * turned([180.0, 0.0, 0.0]);
        let shade = Color::hex(machine.color).mix(Color::WHITE, 0.1);
        for (size, color) in [(88.0, trim.mix(Color::BLACK, 0.4)), (82.0, shade), (24.0, trim)] {
            let by = 0.3 + (92.0 - size) * 0.004;
            paint(p, object, &(under * lift(by)), (size, size), size / 2.0, color);
        }
    }
    for (size, color) in [(92.0, trim), (82.0, Color::hex(machine.color)), (26.0, trim)] {
        let spot = leaf * lift(0.4 + (92.0 - size) * 0.01);
        paint(p, object, &spot, (size, size), size / 2.0, color);
    }
    object.over = None;
}

#[cfg(test)]
mod tests {
    use cartigan_core::game::Game;

    use super::*;
    use crate::machines::machine;
    use crate::paint::Solid;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    /// How much two things may touch before it counts, in units.
    const SLACK: f32 = 1.2;

    /// The way in: the middle of the opening, and half of its size along each axis.
    fn tunnel(machine: &Machine, [wide, tall, deep]: [f32; 3]) -> ([f32; 3], [f32; 3]) {
        let [w, h, d] = machine.size;
        let [x, y] = machine.slot;
        let far = 400.0;
        let out = machine.raised() + 3.0;
        match machine.way {
            Way::Top { .. } => {
                ([x, far - h / 2.0 - out, y], [wide / 2.0 + 8.0, far, deep / 2.0 + 6.0])
            }
            Way::Edge { .. } => {
                ([x, far - h / 2.0 - out, 0.0], [wide / 2.0 + 5.0, far, deep / 2.0 + 3.0])
            }
            Way::Front { .. } => {
                ([x, y, d / 2.0 + 3.0 - far], [wide / 2.0 + 6.0, deep / 2.0 + 4.0, far])
            }
            Way::Upright => {
                ([x, y, d / 2.0 + 3.0 - far], [deep / 2.0 + 3.0, wide / 2.0 + 8.0, far])
            }
            Way::Tray => ([x, y, d / 2.0 + 2.0 - far], [wide / 2.0 + 8.0, 9.0, far]),
            Way::Lid => ([x, far - h / 2.0 - 0.5, y], [wide / 2.0 + 5.0, far, wide / 2.0 + 5.0]),
            Way::Side => ([w / 2.0 + 2.0 - far, y, 0.0], [far, wide / 2.0 + 4.0, deep / 2.0 + 4.0]),
            Way::Back => ([x, 0.0, d / 2.0], [wide / 2.0 + 4.0, far, deep + 3.0]),
            Way::Hatch => ([x, 0.0, d / 2.0], [wide / 2.0 + 6.0, tall / 2.0 + 6.0, deep + 3.0]),
            Way::Fold => {
                ([x, -1.0, -d / 2.0 + far - 3.0], [wide / 2.0 + 4.0, deep / 2.0 + 4.0, far])
            }
        }
    }

    #[test]
    fn no_game_cuts_through_its_machine_or_leaves_the_screen() {
        let mut found = Vec::new();
        for system in cartigan_core::systems::names().chain(["Fairchild Channel F"]) {
            let mut app = App::new(Prefs::default(), Fonts::new(None));
            app.set_games(
                vec![Game {
                    id: "a".into(),
                    title: "A".into(),
                    system: system.into(),
                    ..Game::default()
                }],
                0.0,
            );
            let mut p = Painter::new(Fonts::new(None));
            p.begin(1920.0, 1080.0);
            let u = 1080.0 / 394.0;
            let (camera, corner) = (stage::camera(&p, u), stage::corner(&p, u));
            let own = machine(system);
            let (foot, (wide, deep)) = stage::game_foot(&app, 0);
            let wide = stage::game_width(&app, 0).max(wide);
            let size = [wide, stage::game_height(&app, 0), deep].map(|side| side * own.scale);
            let (middle, half) = tunnel(own, size);
            // What is wrong, and from when to when, with the worst of it.
            let mut wrong: Vec<(String, f32, f32, f32)> = Vec::new();
            let mut note =
                |what: String, t: f32, much: f32| match wrong.iter_mut().find(|w| w.0 == what) {
                    Some(seen) => (seen.2, seen.3) = (t, seen.3.max(much)),
                    None => wrong.push((what, t, t, much)),
                };
            for yaw in [-24.0, 24.0, 160.0] {
                for step in 0..=84 {
                    let t = step as f32 / 40.0;
                    let rest =
                        ((corner.0 + stage::GAME.0, corner.1 + 246.0 - foot), [0.0, yaw, 0.0]);
                    let now = moment(&app, 0, own, corner, rest, 330.0, t);
                    let mut object = p.object(camera);
                    build(&mut app, &mut p, &mut object, 0, &now.body, own, now.beat);
                    let machine = object.solids();
                    let mut object = p.object(camera);
                    stage::game_into(&mut app, &mut p, &mut object, 0, now.game, Detail::Front);
                    let game = object.solids();
                    // The way in belongs to where the machine will be, and so does the game.
                    let home = Solid::frame(&now.body);
                    // Its door may not be in the way, not even in the way in.
                    let door = match own.way {
                        Way::Hatch => Some(0),
                        Way::Edge { flap: true } => Some(machine.len() - 1),
                        _ => None,
                    };
                    if !now.hidden {
                        for point in game.iter().flat_map(Solid::points) {
                            let own = home.own(point);
                            let inside = (0..3).all(|i| (own[i] - middle[i]).abs() < half[i]);
                            for (number, solid) in machine.iter().enumerate() {
                                let depth = solid.depth(point);
                                let (slack, free) = if door == Some(number) {
                                    (0.3, false)
                                } else {
                                    (SLACK, inside)
                                };
                                if depth > slack && !free {
                                    note(
                                        format!(
                                            "game in {number} {:?}",
                                            solid.size.map(f32::round)
                                        ),
                                        t,
                                        depth,
                                    );
                                }
                            }
                        }
                    }
                    let settled = now.beat.rise >= 1.0 && now.beat.leave <= 0.0;
                    let shown =
                        if now.hidden || now.beat.leave > 0.0 { &[][..] } else { &game[..] };
                    for (who, solids) in
                        [("game", shown), ("machine", if settled { &machine[..] } else { &[] })]
                    {
                        for point in solids.iter().flat_map(Solid::points) {
                            let w = (camera.distance - point[2]) / camera.distance;
                            let x = (point[0] - camera.x) / w + camera.x - corner.0;
                            let y = (point[1] - camera.y) / w + camera.y - corner.1;
                            let over = (4.0 - x).max(x - 697.0).max(4.0 - y).max(y - 390.0);
                            if over > 0.0 {
                                note(format!("{who} off the screen"), t, over);
                            }
                            if point[2].abs() > 370.0 {
                                note(format!("{who} too deep"), t, point[2].abs());
                            }
                        }
                    }
                }
            }
            for (what, from, to, much) in wrong {
                found.push(format!("{system:<22} {what:<44} {from:.2}..{to:.2} by {much:.1}"));
            }
        }
        assert!(found.is_empty(), "\n{}", found.join("\n"));
    }

    /// Left, top, right and bottom of everything on a face that stands out.
    fn raised_on(machine: &Machine, on: Face) -> Vec<[f32; 4]> {
        let parts = machine.parts.iter().filter(|part| part.on == on && part.high > 0.0);
        parts.filter(|part| part.turn == 0.0).map(|part| edges(part.at)).collect()
    }

    fn edges([x, y, w, h]: [f32; 4]) -> [f32; 4] {
        [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0]
    }

    fn within(a: [f32; 4], b: [f32; 4]) -> bool {
        a[0] >= b[0] - 0.5 && a[1] >= b[1] - 0.5 && a[2] <= b[2] + 0.5 && a[3] <= b[3] + 0.5
    }

    /// Whether two areas share some place without one being on the other.
    fn crossed(a: [f32; 4], b: [f32; 4]) -> bool {
        let apart =
            a[0] >= b[2] - 0.5 || b[0] >= a[2] - 0.5 || a[1] >= b[3] - 0.5 || b[1] >= a[3] - 0.5;
        !apart && !within(a, b) && !within(b, a)
    }

    #[test]
    fn every_part_has_a_place_of_its_own() {
        let mut found = Vec::new();
        for system in cartigan_core::systems::names().chain(["Fairchild Channel F"]) {
            let mut app = App::new(Prefs::default(), Fonts::new(None));
            let game = Game { id: "a".into(), system: system.into(), ..Game::default() };
            app.set_games(vec![game], 0.0);
            let own = machine(system);
            let [w, h, d] = own.size;
            for part in own.parts {
                let (wide, tall, round) = match (own.way, part.on) {
                    (Way::Fold, _) => (w, d, own.corners),
                    (_, Face::Top) => (w, d, if own.lies { own.corners } else { [0.0; 4] }),
                    _ => (w, h, if own.lies { [0.0; 4] } else { own.corners }),
                };
                let [left, top, right, bottom] = edges(part.at);
                // What is behind the face are legs.
                let corners = [(left, top), (right, top), (right, bottom), (left, bottom)];
                let over = corners.iter().zip(round).any(|((x, y), round)| {
                    let own = part.round.min(part.at[2] / 2.0).min(part.at[3] / 2.0);
                    let (x, y) = (x.abs() - own, y.abs() - own);
                    let (cx, cy) = (wide / 2.0 - round, tall / 2.0 - round);
                    let far = if x > cx && y > cy {
                        (x - cx).hypot(y - cy) - round
                    } else {
                        (x - cx).max(y - cy) - round
                    };
                    far + own > 0.6
                });
                if over && part.high >= 0.0 {
                    found.push(format!("{system}: {:?} {:?} is over the edge", part.on, part.at));
                }
            }
            let (_, (wide, deep)) = stage::game_foot(&app, 0);
            let wide = stage::game_width(&app, 0).max(wide) * own.scale;
            let deep = deep * own.scale;
            let [x, y] = own.slot;
            let disc = die(system).is_disc();
            let mouth = match own.way {
                Way::Top { .. } => (Face::Top, [x, y, wide + 22.0, deep + 19.0]),
                Way::Front { door: true, .. } => (Face::Front, [x, y, wide + 26.0, deep + 20.0]),
                Way::Front { .. } => {
                    (Face::Front, [x, y, wide + 16.0, if disc { 13.0 } else { deep + 13.0 }])
                }
                Way::Tray => (Face::Front, [x, y, wide + 20.4, 21.4]),
                Way::Lid => (Face::Top, [x, y, own.lid[0], own.lid[1]]),
                Way::Upright => (Face::Front, [x, y, 12.2, wide + 19.2]),
                Way::Edge { .. } => (Face::Top, [x, 0.0, wide + 12.0, (deep + 9.0).min(d - 4.0)]),
                _ => (Face::Back, [0.0; 4]),
            };
            let (lamp, light, _) = own.lamp;
            for part in own.parts {
                let (at, hole) = (edges(part.at), edges(mouth.1));
                if part.on == mouth.0 && (crossed(at, hole) || within(at, hole)) {
                    found.push(format!("{system}: {:?} {at:?} is in its opening", part.on));
                }
                if part.on == lamp && part.high >= 0.0 && crossed(at, edges(light)) {
                    found.push(format!("{system}: {:?} {at:?} crosses its lamp", part.on));
                }
            }
            for on in [Face::Front, Face::Top] {
                let mut parts = raised_on(own, on);
                if mouth.0 == on {
                    parts.push(edges(mouth.1));
                }
                for (number, a) in parts.iter().enumerate() {
                    for b in &parts[..number] {
                        if crossed(*a, *b) {
                            found.push(format!("{system}: {on:?} {a:?} crosses {b:?}"));
                        }
                    }
                }
            }
        }
        assert!(found.is_empty(), "\n{}", found.join("\n"));
    }
}

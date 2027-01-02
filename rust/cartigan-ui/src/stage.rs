//! The objects on the upper screen: R370's box of games, and its cartridges and discs.

use std::sync::Arc;

use crate::app::{App, EJECT, Filter, Panel, RITUAL_FULL, Tab, View};
use crate::art::Image;
use crate::geometry::{Mat4, Rect};
use crate::home;
use crate::loading;
use crate::machines::{self, LONG};
use crate::maker;
use crate::media::{Die, die, finish, foil, plastic, short_name, sign, strip};
use crate::paint::{
    Camera, Finish, Fold, GAME_SLOT, GAP, Ground, Inside, LAYER_PICTURE, Matter, OTHER_SLOT,
    Object, PRINT, Paint, Painter, Print, REVERSE_SLOT, Ribs, Soft, WELL, Well,
};
use crate::papercraft;
use crate::prefs::{Motion, Progress};
use crate::profile;
use crate::quick;
use crate::scene::Wallpaper;
use crate::sheets;
use crate::skin::{CART, FOLIO, Shape};
use crate::skin_data::{BRAND, POCKET_ALL};
use crate::theme::Color;
use crate::tween::{ease_in_out, ease_out, mix, phase, swing};

/// What stands on the upper screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Nothing,
    /// The box with some games of a folder in it.
    Folder(usize),
    /// A game, by its place in the library.
    Game(usize),
    /// The player's medal.
    Avatar,
    /// The record of a track.
    Record(usize),
}

/// The upper screen in R370's units.
pub const WIDTH: f32 = 701.0;
pub const HEIGHT: f32 = 394.0;
/// The middle of the box and of a game that hangs free.
const BOX: (f32, f32) = (350.45, 170.0);
pub const GAME: (f32, f32) = (350.45, 160.7);
/// The ground that everything stands on.
pub const SHELF: f32 = 272.0;
/// How far a game travels to disappear behind the edge at the hinge.
const TRAVEL: f32 = 362.0;
/// How far a paused game is still in the slot.
const SEATED: f32 = 168.0;
/// Seconds for the pieces to change places.
pub(crate) const TO_GAME: f64 = 0.39;
pub(crate) const TO_BOX: f64 = 0.335;

/// How a value travels from one stop to the next.
#[derive(Clone, Copy)]
enum Ease {
    In,
    Out,
    Both,
}

/// Reads a timeline of stops. Each one has a time, values, and how it leaves for the next.
fn track<const N: usize>(t: f32, stops: &[(f32, [f32; N], Ease)]) -> [f32; N] {
    let next = stops.iter().position(|stop| t < stop.0).unwrap_or(stops.len());
    if next == 0 {
        return stops[0].1;
    }
    let (start, from, ease) = stops[next - 1];
    let Some((end, to, _)) = stops.get(next) else { return from };
    let t = (t - start) / (end - start);
    let t = match ease {
        Ease::In => t * t,
        Ease::Out => ease_out(t),
        Ease::Both => ease_in_out(t),
    };
    std::array::from_fn(|i| mix(from[i], to[i], t))
}

/// An angle in degrees around each axis, applied like CSS does.
pub(crate) fn turned([x, y, z]: [f32; 3]) -> Mat4 {
    Mat4::rotate_x(x.to_radians()) * Mat4::rotate_y(y.to_radians()) * Mat4::rotate_z(z.to_radians())
}

/// How the large pieces turn on their spot, in degrees around each axis. They start at the front.
fn idle(app: &App, folder: bool, now: f64) -> [f32; 3] {
    let still = app.prefs.reduced_motion || app.prefs.motion == Motion::Still;
    let age = app.spin.age(now);
    let sway = |period: f64, far: f32| (age / period * std::f64::consts::TAU).sin() as f32 * far;
    let own = match app.prefs.motion {
        _ if still => -16.0,
        _ if folder => sway(15.0, 26.0),
        Motion::Turn => {
            // It takes its time while the cover is in front.
            let part = (age / 13.0).fract() * std::f64::consts::TAU;
            (part - 0.5 * part.sin()).to_degrees() as f32
        }
        _ => sway(14.4, 24.0),
    };
    let [yaw, pitch] = app.spin.turned(now);
    [-pitch.to_degrees(), own + yaw.to_degrees(), 0.0]
}

/// How the piece on the upper screen stands right now, for when another one takes its place.
pub(crate) fn stance(app: &App, now: f64) -> [f32; 3] {
    let [x, y, z] = idle(app, matches!(app.piece, Piece::Folder(_)), now);
    // The short way back to its front.
    [x, (y + 180.0).rem_euclid(360.0) - 180.0, z]
}

/// Where the middle of a piece is that stands on the shelf. `foot` is how far down it goes, and
/// `wide` and `deep` are its size. One that is tipped stands on its edge.
fn standing(foot: f32, (wide, deep): (f32, f32), [x, y, _]: [f32; 3]) -> f32 {
    let (tip, turn) = (x.to_radians(), y.to_radians());
    let out = (wide * turn.sin().abs() + deep * turn.cos().abs()) / 2.0;
    SHELF - foot * tip.cos().abs() - out * tip.sin().abs()
}

/// The middle of the large folder.
fn folder_at(turn: [f32; 3]) -> (f32, f32) {
    (BOX.0, standing(FOLIO.size.1 / 2.0 - 0.5, (290.0, 46.0), turn))
}

/// The middle of a large game.
fn game_at(app: &App, index: usize, turn: [f32; 3]) -> (f32, f32) {
    let (foot, size) = game_foot(app, index);
    (GAME.0, standing(foot, size, turn))
}

/// How far a game goes down from its middle, its width and its depth.
pub(crate) fn game_foot(app: &App, index: usize) -> (f32, (f32, f32)) {
    let kind = die(&app.games[index].system);
    if kind.is_disc() {
        return (CART.size.0 / 2.0, (0.0, 0.03 * CART.size.0));
    }
    let shell = Shell::of(kind);
    let [_, y, w, h] = shell.body;
    (y + h - CART.origin[1], (w, shell.depth))
}

/// How wide a game is with everything that sticks out.
pub(crate) fn game_width(app: &App, index: usize) -> f32 {
    let kind = die(&app.games[index].system);
    if kind.is_disc() {
        return CART.size.0;
    }
    let shell = Shell::of(kind);
    let [left, _, w, _] = shell.body;
    // Its part is measured from the corner of its body.
    let out = shell.part.map_or((0.0, w), |([x, _, wide, _], _)| (x.min(0.0), w.max(x + wide)));
    let middle = CART.origin[0] - left;
    2.0 * (middle - out.0).max(out.1 - middle)
}

/// How tall a game is.
pub(crate) fn game_height(app: &App, index: usize) -> f32 {
    let kind = die(&app.games[index].system);
    if kind.is_disc() { CART.size.0 } else { Shell::of(kind).body[3] }
}

pub(crate) fn disc_radius() -> f32 {
    CART.size.0 / 2.0
}

pub fn camera(p: &Painter, u: f32) -> Camera {
    let (left, top) = corner(p, u);
    Camera { x: left + 350.5, y: top + 151.7, distance: 945.6, scale: u }
}

/// Where R370's page starts on a screen of another shape, in its units.
pub fn corner(p: &Painter, u: f32) -> (f32, f32) {
    corner_of(p.stage, u)
}

/// The same for any part of a screen.
pub fn corner_of(stage: Rect, u: f32) -> (f32, f32) {
    ((stage.x + stage.w / 2.0) / u - WIDTH / 2.0, (stage.y + stage.h / 2.0) / u - HEIGHT / 2.0)
}

/// Pose of a piece: where its middle is, how it is turned, and how large it is.
#[derive(Clone, Copy)]
pub(crate) struct Pose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub turn: Mat4,
    pub scale: f32,
    pub opacity: f32,
    /// How much lower and wider it is, with its foot where it was. Below zero it is higher.
    pub squash: f32,
}

impl Pose {
    fn at((x, y): (f32, f32), turn: Mat4) -> Self {
        Self { x, y, z: 0.0, turn, scale: 1.0, opacity: 1.0, squash: 0.0 }
    }
    /// Takes a piece from its own units to the screen.
    fn matrix(&self, shape: &Shape) -> Mat4 {
        let [ox, oy] = shape.origin;
        let foot = shape.size.1 - oy;
        Mat4::translate(self.x, self.y, self.z)
            * self.turn
            * Mat4::scale(self.scale)
            * Mat4::translate(0.0, foot * self.squash, 0.0)
            * Mat4::stretch(1.0 + 0.6 * self.squash, 1.0 - self.squash)
            * Mat4::translate(-ox, -oy, 0.0)
    }
}

/// How visible a name is, and how far it still has to go to the side and up, in units.
pub type Shown = (f32, f32, f32);

/// The way that a piece goes along the shelf when the next one follows.
#[derive(Clone, Copy)]
struct Road {
    /// Units from one piece to the next, on the left and on the right.
    long: (f32, f32),
    /// On the left it melts away, before it gets to the name there.
    melts: bool,
}

/// How far a piece goes on a screen of its own, which is always beyond the edge.
const ROAD: f32 = 545.0;
/// Half of the widest piece while it turns, with its shadow.
const HALF: f32 = 200.0;

impl Road {
    fn new(app: &App, p: &Painter, u: f32) -> Self {
        // A window can be wider than the Thor's screen for its large piece.
        let edge = (p.size.0 - p.stage.center().0) / u + HALF;
        if app.is_wide() || p.caption.0 {
            return Self { long: (170.0, edge), melts: true };
        }
        let long = if app.is_alone() { ROAD.max(edge) } else { ROAD };
        Self { long: (long, long), melts: false }
    }

    /// Slides a piece. `at` is how far it is from the middle, in pieces. Where it doesn't melt, it
    /// stays solid all the way to the edge of the screen.
    fn along(self, mut pose: Pose, at: f32) -> Pose {
        pose.x += if at < 0.0 { self.long.0 } else { self.long.1 } * at;
        // It leans into the way it goes.
        pose.turn = turned([0.0, 30.0 * at, 0.0]) * pose.turn;
        if self.melts && at < 0.0 {
            pose.scale *= 1.0 - 0.12 * at.abs().min(1.0);
            pose.opacity *= 1.0 - phase(at.abs(), 0.04, 0.6);
        } else if at.abs() >= 0.995 {
            pose.opacity = 0.0;
        }
        pose
    }

    /// The name comes in from the same side, but not as far.
    fn title(self, at: f32) -> Shown {
        let away = at.abs().min(1.0);
        let shown = if self.melts { 1.0 - phase(away, 0.05, 0.5) } else { 1.0 - 0.8 * away };
        (shown, 34.0 * at, 0.0)
    }
}

/// Size and corner of a picture that fits whole into a space.
fn contain(image: &Image, (w, h): (f32, f32)) -> (f32, f32, f32, f32) {
    let aspect = image.width as f32 / image.height as f32;
    let (pw, ph) = if aspect > w / h { (w, w / aspect) } else { (h * aspect, h) };
    ((w - pw) / 2.0, (h - ph) / 2.0, pw, ph)
}

/// The part of a picture that fills a space.
fn fill(image: &Image, aspect: f32) -> [f32; 4] {
    let own = image.width as f32 / image.height as f32;
    if own > aspect {
        let trim = (1.0 - aspect / own) / 2.0;
        [trim, 0.0, 1.0 - trim, 1.0]
    } else {
        let trim = (1.0 - own / aspect) / 2.0;
        [0.0, trim, 1.0, 1.0 - trim]
    }
}

/// The line every shell stands on.
const SHELL_FOOT: f32 = 235.0;
/// How far the two side shells of an app folder move outward, so their names stay readable.
const APP_FAN_SPREAD: f32 = 26.0;

fn game_piece(app: &mut App, p: &mut Painter, u: f32, index: usize, pose: Pose) {
    let camera = camera(p, u);
    any_game(app, p, camera, index, pose, Detail::Full);
}

/// How much a game shows. There is one place for the large print of a game, so only one of many
/// that stand side by side can have it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    Full,
    /// The same without its back, for one whose back is covered.
    Front,
    /// Everything but the large print, for one of a few that stand side by side.
    Near,
    /// With a small picture, so there can be many.
    Small,
}

impl Detail {
    /// Whether it uses the picture of its place in the grid.
    fn is_cell(self) -> bool {
        matches!(self, Self::Near | Self::Small)
    }
}

/// Scale and place for a game on the lower screen that fits into a square of `size` pixels.
fn fitted((x, y): (f32, f32), size: f32) -> (Camera, (f32, f32)) {
    let (w, h) = CART.size;
    let scale = size / w.max(h);
    let at = (x / scale, y / scale);
    (Camera { x: at.0, y: at.1, distance: 945.6, scale }, at)
}

/// How tall a game is that fits into a square of `size` pixels, if it went as far up as down.
pub fn height(app: &App, index: usize, size: f32) -> f32 {
    let (w, h) = CART.size;
    size * 2.0 * game_foot(app, index).0 / w.max(h)
}

/// What is on a cartridge or disc, by index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cart {
    Game(usize),
    App(usize),
}

impl Cart {
    pub(crate) fn die(self, app: &App) -> Die {
        match self {
            Self::Game(index) => die(&app.games[index].system),
            Self::App(_) => Die::App,
        }
    }
    /// Its solid outline from the front, from the middle of its shape: a rectangle and how round
    /// its corners are.
    fn outline(self, app: &App) -> (Rect, f32) {
        let kind = self.die(app);
        let radius = disc_radius();
        if kind.is_disc() {
            return (Rect::new(-radius, -radius, 2.0 * radius, 2.0 * radius), radius);
        }
        let shell = Shell::of(kind);
        let [x, y, w, h] = shell.body;
        let above = shell.part.map_or(0.0, |([_, top, ..], _)| (-top).max(0.0));
        let [ox, oy] = CART.origin;
        (Rect::new(x - ox, y - oy - above, w, h + above), shell.corners[0].abs())
    }
}

/// How a cartridge or disc is made for its place.
#[derive(Clone, Copy)]
struct Make {
    /// Its depth as a share of the real one.
    thin: f32,
    /// Whether what is written in the plastic is large enough to be read.
    words: bool,
}

const REAL: Make = Make { thin: 1.0, words: true };

/// A game on the lower screen that fits into a square of `size` pixels.
#[expect(clippy::too_many_arguments, reason = "each one is part of where and how it stands")]
pub fn game(
    app: &mut App,
    p: &mut Painter,
    index: usize,
    place: (f32, f32),
    size: f32,
    turn: [f32; 3],
    opacity: f32,
    detail: Detail,
) {
    cart(app, p, Cart::Game(index), place, size, turn, opacity, detail);
}

/// The same for a game or an app.
#[expect(clippy::too_many_arguments, reason = "each one is part of where and how it stands")]
pub fn cart(
    app: &mut App,
    p: &mut Painter,
    cart: Cart,
    place: (f32, f32),
    size: f32,
    turn: [f32; 3],
    opacity: f32,
    detail: Detail,
) {
    let (camera, at) = fitted(place, size);
    let solid = if let Cart::Game(index) = cart { app.solid(index) } else { 1.0 };
    let pose = Pose { opacity: opacity * solid, ..Pose::at(at, turned(turn)) };
    if pose.opacity <= 0.003 {
        return;
    }
    let mut object = p.object(camera);
    object.opacity = pose.opacity;
    // Letters of less than 7 pixels are only noise, and there can be many.
    let make = Make { words: 12.5 * camera.scale >= 7.0, ..REAL };
    put_cart(app, p, &mut object, cart, (pose.matrix(&CART), 0.0), detail, make);
    p.finish(object);
}

/// Where a cartridge or disc of that size is seen from the front, and how round its corners are.
pub fn outline(app: &App, cart: Cart, (x, y): (f32, f32), size: f32) -> (Rect, f32) {
    let scale = size / CART.size.1;
    let (Rect { x: left, y: top, w, h }, round) = cart.outline(app);
    (Rect::new(x + left * scale, y + top * scale, w * scale, h * scale), round * scale)
}

/// A cartridge or disc of that size without any depth, for the smallest places and for pages where
/// objects can't be on top. `tilt` is in radians around its middle.
pub fn flat(
    app: &mut App,
    p: &mut Painter,
    cart: Cart,
    (x, y): (f32, f32),
    size: f32,
    tilt: f32,
    alpha: f32,
) {
    let scale = size / CART.size.1;
    let (key, image, system) = match cart {
        Cart::Game(index) => {
            let system = app.games[index].system.clone();
            (app.small_key(index), app.small_art(index), system)
        }
        Cart::App(index) => {
            let key = format!("app:{}", app.apps[index].package);
            (key, app.app_icon(index), String::new())
        }
    };
    let print = image.as_deref().map(Print::of).or_else(|| p.kept(&key));
    let (sin, cos) = tilt.sin_cos();
    // `place` is measured from the middle of its shape.
    let turned = |place: Rect| {
        let (left, down) = (place.center().0 * scale, place.center().1 * scale);
        let (w, h) = (place.w * scale, place.h * scale);
        let middle = (x + left * cos - down * sin, y + left * sin + down * cos);
        Rect::new(middle.0 - w / 2.0, middle.1 - h / 2.0, w, h)
    };
    let (whole, round) = cart.outline(app);
    let depth = size / 90.0;
    if cart.die(app).is_disc() {
        let round_one = |share: f32| turned(whole.scaled(share));
        let silver = Color::hex(0xd3dae0);
        p.card(round_one(1.0), round * scale, tilt, silver.alpha(alpha), depth);
        p.tilted_art(
            &key,
            image.as_ref(),
            round_one(PRINT.1),
            PRINT.1 * round * scale,
            tilt,
            alpha,
        );
        p.fill(round_one(0.3), 0.3 * round * scale, silver.alpha(alpha));
        p.fill(round_one(0.13), 0.13 * round * scale, Color::hex(0x5b636c).alpha(alpha));
        return;
    }
    let shell = Shell::of(cart.die(app));
    let inks = print.map(|print| print.inks);
    let dye = if let Cart::Game(index) = cart { app.finish_of(index) } else { 0 };
    let (plastic, _) = finish(dye, plastic(&system), inks);
    p.card(turned(whole), round * scale, tilt, plastic.alpha(alpha), depth);
    let ([x, y, ..], [left, top, w, h]) = (shell.body, shell.label);
    let label = Rect::new(x + left - CART.origin[0], y + top - CART.origin[1], w, h);
    let mut round = shell.round;
    let label = if let Cart::App(_) = cart {
        round = 24.0;
        let side = 0.94 * w.min(h);
        let (x, y) = label.center();
        Rect::new(x - side / 2.0, y - side / 2.0, side, side)
    } else {
        label
    };
    p.tilted_art(&key, image.as_ref(), turned(label), round * scale, tilt, alpha);
}

/// The light around what is chosen, in the shape of the thing itself. `at` is where that is seen.
/// It lies behind it, so it may never be where nothing covers its middle. `share` is how far it has
/// come out.
pub fn halo(
    p: &mut Painter,
    c: f32,
    (at, round): (Rect, f32),
    color: Color,
    alpha: f32,
    share: f32,
) {
    let (c, alpha) = (c * share, alpha * share.sqrt());
    if alpha <= 0.0 {
        return;
    }
    let ring = |out: f32| (at.inset(-out * c), round + out * c);
    if p.is_paper() {
        for (out, wide, color) in [(7.0, 5.0, color), (2.6, 2.6, papercraft::CREAM)] {
            let (rect, round) = ring(out);
            p.stroke(rect, round, wide * c, color.alpha(alpha));
        }
        return;
    }
    let (rect, round) = ring(7.0);
    p.soft(rect, round, 14.0 * c, color.alpha(0.55 * alpha));
    // Lines, because a disc has a hole.
    for (out, wide, shown) in [(5.4, 6.0, 0.35), (4.4, 5.0, 1.0)] {
        let (rect, round) = ring(out);
        p.stroke(rect, round, wide * c, color.alpha(shown * alpha));
    }
}

/// The shell of a game that isn't a disc. All measures are in the units of its shape, and from the
/// corner of the body for everything on it.
struct Shell {
    /// Left, top, width and height of the body.
    body: [f32; 4],
    depth: f32,
    /// From the upper left one clockwise. Those below zero are cut off.
    corners: [f32; 4],
    /// The recess for the label, and how round it is.
    label: [f32; 4],
    round: f32,
    ribs: Ribs,
    /// Middle, baseline and size of the system's name in the plastic. Without one it is printed
    /// at the top of the label.
    name: Option<(f32, f32, f32)>,
    /// Another part, a little further back, with its own corners.
    part: Option<([f32; 4], [f32; 4])>,
    /// The recess for the name.
    inlay: Option<[f32; 4]>,
    /// Middles of the screws in the lower end of its back, as shares of its width.
    behind: &'static [f32],
}

impl Shell {
    fn of(kind: Die) -> Self {
        // Everything stands on the same line.
        let body = |w: f32, h: f32| [CART.origin[0] - w / 2.0, SHELL_FOOT - h, w, h];
        let plain = Self {
            body: body(196.0, 230.0),
            depth: 34.0,
            corners: [12.0, 12.0, 7.0, 7.0],
            label: [13.0, 13.0, 170.0, 152.0],
            round: 7.0,
            ribs: Ribs::Pair([14.0, 178.0, 44.0, 38.0]),
            name: Some((98.0, 203.0, 14.0)),
            part: None,
            inlay: None,
            behind: &[0.08, 0.92],
        };
        match kind {
            Die::Standard | Die::Disc => plain,
            Die::App => Self {
                body: body(208.0, 222.0),
                depth: 26.0,
                corners: [12.0, -24.0, 12.0, 12.0],
                label: [15.0, 15.0, 178.0, 166.0],
                round: 9.0,
                ribs: Ribs::Pair([15.0, 192.0, 58.0, 18.0]),
                name: None,
                behind: &[],
                ..plain
            },
            Die::Pocket => Self {
                body: body(204.0, 216.0),
                depth: 27.0,
                corners: [6.0, 6.0, 8.0, 8.0],
                label: [23.0, 42.0, 158.0, 142.0],
                round: 8.0,
                ribs: Ribs::Pair([10.0, 10.0, 52.0, 23.0]),
                name: Some((102.0, 26.0, 12.5)),
                part: Some(([0.0, -14.0, 190.0, 40.0], [8.0; 4])),
                inlay: Some([66.0, 10.0, 72.0, 23.0]),
                behind: &[0.5],
            },
            Die::Advance => Self {
                body: body(218.0, 144.0),
                depth: 32.0,
                corners: [12.0, 12.0, 7.0, 7.0],
                label: [15.0, 27.0, 188.0, 102.0],
                round: 7.0,
                ribs: Ribs::Pair([14.0, 9.0, 56.0, 10.0]),
                name: Some((109.0, 18.2, 11.5)),
                part: Some(([-10.0, 5.0, 238.0, 84.0], [15.0, 15.0, 10.0, 10.0])),
                inlay: Some([74.0, 6.0, 70.0, 16.0]),
                behind: &[0.5],
            },
            Die::Ds | Die::Tab => Self {
                body: body(206.0, 218.0),
                depth: 23.0,
                corners: [9.0, 9.0, -20.0, 9.0],
                label: [11.0, 11.0, 184.0, 176.0],
                round: 7.0,
                ribs: Ribs::Contacts([22.0, 172.0, 162.0, 34.0]),
                name: None,
                part: (kind == Die::Tab).then_some(([190.0, 16.0, 25.0, 34.0], [5.0; 4])),
                behind: &[],
                ..plain
            },
            Die::Switch => Self {
                body: body(160.0, 235.0),
                depth: 24.0,
                corners: [12.0; 4],
                label: [11.0, 11.0, 138.0, 192.0],
                round: 7.0,
                ribs: Ribs::Contacts([20.0, 186.0, 120.0, 36.0]),
                name: None,
                behind: &[],
                ..plain
            },
            Die::Tower => Self {
                body: body(206.0, 228.0),
                depth: 30.0,
                corners: [5.0; 4],
                label: [54.0, 11.0, 140.0, 164.0],
                round: 4.0,
                ribs: Ribs::Front([11.0, 11.0, 32.0, 164.0]),
                name: Some((103.0, 212.0, 13.0)),
                ..plain
            },
            Die::Super => Self {
                body: body(240.0, 156.0),
                depth: 34.0,
                corners: [16.0, 16.0, 7.0, 7.0],
                label: [44.0, 11.0, 152.0, 110.0],
                round: 6.0,
                ribs: Ribs::Pair([10.0, 22.0, 24.0, 99.0]),
                name: Some((120.0, 143.0, 13.0)),
                behind: &[],
                ..plain
            },
            Die::Arch => Self {
                body: body(232.0, 158.0),
                depth: 38.0,
                corners: [54.0, 54.0, 9.0, 9.0],
                label: [31.0, 14.0, 170.0, 110.0],
                round: 20.0,
                ribs: Ribs::None,
                name: Some((116.0, 145.5, 12.0)),
                inlay: Some([78.0, 131.0, 76.0, 20.0]),
                ..plain
            },
            Die::Mega => Self {
                body: body(236.0, 152.0),
                depth: 32.0,
                corners: [32.0, 32.0, 8.0, 8.0],
                label: [22.0, 13.0, 192.0, 104.0],
                round: 13.0,
                ribs: Ribs::Pair([22.0, 126.0, 44.0, 15.0]),
                name: Some((118.0, 138.0, 12.5)),
                ..plain
            },
            Die::Card => Self {
                body: body(148.0, 234.0),
                depth: 6.0,
                corners: [9.0; 4],
                label: [9.0, 9.0, 130.0, 168.0],
                round: 5.0,
                ribs: Ribs::Contacts([11.0, 192.0, 126.0, 32.0]),
                name: Some((74.0, 212.0, 13.0)),
                behind: &[],
                ..plain
            },
            Die::Lip => Self {
                body: body(206.0, 216.0),
                depth: 10.0,
                corners: [16.0, 16.0, 8.0, 8.0],
                label: [13.0, 32.0, 180.0, 144.0],
                ribs: Ribs::Contacts([16.0, 176.0, 174.0, 32.0]),
                name: Some((103.0, 201.0, 13.0)),
                behind: &[],
                ..plain
            },
            Die::Block => Self {
                body: body(196.0, 232.0),
                corners: [7.0, 7.0, 5.0, 5.0],
                label: [12.0, 12.0, 172.0, 158.0],
                round: 5.0,
                ribs: Ribs::Front([12.0, 180.0, 172.0, 17.0]),
                name: Some((98.0, 218.0, 14.0)),
                ..plain
            },
            Die::Gear => Self {
                body: body(204.0, 210.0),
                depth: 31.0,
                corners: [10.0, 10.0, 7.0, 7.0],
                label: [20.0, 16.0, 164.0, 126.0],
                ribs: Ribs::Pair([20.0, 158.0, 38.0, 36.0]),
                name: Some((102.0, 180.0, 12.0)),
                inlay: Some([66.0, 163.0, 72.0, 26.0]),
                behind: &[0.5],
                ..plain
            },
            Die::Bar => Self {
                body: body(226.0, 184.0),
                label: [18.0, 28.0, 190.0, 114.0],
                ribs: Ribs::Pair([18.0, 151.0, 50.0, 21.0]),
                name: Some((113.0, 167.0, 13.0)),
                part: Some(([4.0, -12.0, 218.0, 30.0], [14.0; 4])),
                ..plain
            },
        }
    }
}

fn any_game(
    app: &mut App,
    p: &mut Painter,
    camera: Camera,
    index: usize,
    pose: Pose,
    detail: Detail,
) {
    let pose = Pose { opacity: pose.opacity * app.solid(index), ..pose };
    if pose.opacity <= 0.003 {
        return;
    }
    let mut object = p.object(camera);
    object.opacity = pose.opacity;
    put_game(app, p, &mut object, index, pose, detail);
    p.finish(object);
}

/// Adds a large game to an object, so that the rest of it can cover some of the game.
pub(crate) fn game_into(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    index: usize,
    pose: Pose,
    detail: Detail,
) {
    put_game(app, p, object, index, pose, detail);
}

/// The game's picture for screens of these shapes: where it is, the parts of it that fill them, and
/// two colors for a game without one.
pub(crate) fn screens(
    app: &mut App,
    p: &mut Painter,
    index: usize,
    aspects: [f32; 2],
) -> (Option<usize>, [[f32; 4]; 2], [Color; 2]) {
    let [from, _, _, to] = strip(&app.games[index].system);
    let Some(image) = app.game_art(index, false) else { return (None, [[0.0; 4]; 2], [from, to]) };
    p.picture(p.game_slot, Some(&image));
    (Some(p.game_slot), aspects.map(|aspect| crop(&image, aspect)), [from, to])
}

/// The cover of the game on a screen, as bright as `lit`. `at` is its corner.
pub(crate) fn cover_on(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    size: (f32, f32),
    index: usize,
    lit: f32,
) {
    if let Some(image) = app.game_art(index, false) {
        p.picture(p.game_slot, Some(&image));
        let layer = LAYER_PICTURE + p.game_slot;
        let paint = Paint::Raw { layer, uv: crop(&image, size.0 / size.1), radius: 3.0 };
        p.plane(object, at, size, true, paint, Color::WHITE.alpha(lit));
    } else {
        let [from, _, _, to] = strip(&app.games[index].system);
        p.plane(object, at, size, true, Paint::Fill(from, to, 3.0), Color::WHITE.alpha(lit));
    }
}

fn put_game(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    index: usize,
    pose: Pose,
    detail: Detail,
) {
    put_cart(app, p, object, Cart::Game(index), (pose.matrix(&CART), pose.z), detail, REAL);
}

/// Adds a cartridge or disc to an object. `at` takes it from the units of its shape to the screen,
/// and `z` is how far its middle is in front.
fn put_cart(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    cart: Cart,
    (at, z): (Mat4, f32),
    detail: Detail,
    make: Make,
) {
    let kind = cart.die(app);
    if let (Cart::Game(index), true) = (cart, kind.is_disc()) {
        return disc(app, p, object, index, (at, z), detail, make);
    }
    let (small, cell) = (detail == Detail::Small, detail.is_cell());
    let mut shell = Shell::of(kind);
    let deep = shell.depth;
    shell.depth *= make.thin;
    let (system, title, cover, wear, dye);
    match cart {
        Cart::Game(index) => {
            system = app.games[index].system.clone();
            title = app.names[index].clone();
            cover = app.cover_of(p, index, cell);
            wear = if small { 0.0 } else { app.wear_of(index) };
            dye = app.finish_of(index);
        }
        Cart::App(index) => {
            (system, wear, dye) = (String::new(), 0.0, 0);
            title = app.apps[index].label.clone();
            let key = format!("app:{}", app.apps[index].package);
            cover = Cover::of(p, app.app_art(index, cell), key, cell);
        }
    }
    let inks = cover.as_ref().map(|cover| cover.print.inks);
    let (color, matter) = finish(dye, plastic(&system), inks);
    let half = shell.depth / 2.0;
    let [x, y, w, h] = shell.body;
    if matter == Matter::Clear && !small && shell.depth > 16.0 {
        // The board inside, with its chips.
        let board = Soft {
            depth: 4.0,
            radius: 6.0,
            edge: 1.0,
            color: Color::hex(0x1f7a52),
            gloss: 0.5,
            ..Soft::PLAIN
        };
        let middle = at * Mat4::translate(x + 24.0, y + 26.0, 0.0);
        p.puff(object, &middle, (w - 48.0, h - 34.0), board);
        let chip = Soft { depth: 5.0, radius: 2.5, color: Color::hex(0x23272e), ..board };
        for (left, top, wide, tall) in
            [(0.3, 0.24, 0.4, 0.24), (0.14, 0.62, 0.26, 0.16), (0.56, 0.6, 0.3, 0.2)]
        {
            for back in [false, true] {
                let z = if back { -4.0 } else { 5.0 };
                let spot = middle * Mat4::translate(left * (w - 48.0), top * (h - 34.0), z);
                p.puff(object, &spot, (wide * (w - 48.0), tall * (h - 34.0)), chip);
            }
        }
    }
    let soft = Soft { depth: shell.depth, radius: 0.0, edge: 3.6, color, gloss: 0.8, matter, wear };
    let corner = at * Mat4::translate(x, y, half);
    p.shell(object, &corner, kind, [w, h, deep], soft);
    // Only the piece in the middle has a back, because there is one place for its picture.
    let seen = match (cart, app.piece) {
        (Cart::Game(index), Piece::Game(piece)) => Some(index).filter(|index| *index == piece),
        _ => None,
    };
    let seen = seen.filter(|_| detail == Detail::Full && at.0[10] < 0.0);
    // The arch curves far into its upper corners; keep the same margin from that curve.
    let inset = if matches!(kind, Die::Arch) { 24.0 } else { 14.0 };
    let back = seen.map(|index| {
        let whole = (w - 2.0 * inset, h - inset - 14.0 - back_edge(&shell));
        let room = (whole.0 - 2.0 * GAP, whole.1 - 2.0 * GAP);
        let image = app.back_cover(index, room);
        let blank = ((room.0 - 96.0) / 2.0, (room.1 - 96.0) / 2.0, 96.0, 96.0);
        let (left, top, wide, tall) = image.as_ref().map_or(blank, |image| {
            let aspect = image.width as f32 / image.height as f32;
            if (aspect / (room.0 / room.1) - 1.0).abs() < 0.005 {
                (0.0, 0.0, room.0, room.1)
            } else {
                // A scanned back keeps its own shape.
                contain(image, room)
            }
        });
        let sheet = at * Mat4::translate(x + w - inset, y + inset, -half) * BEHIND;
        (image, [left + inset + GAP, top + inset + GAP, wide, tall], whole, sheet)
    });
    let round = if back.is_some() { BACK_ROUND } else { shell.round };
    let [left, top, wide, tall] = shell.label;
    object.over = Some(half + z);
    if let Some((middle, base, px)) = shell.name.filter(|_| make.words) {
        let text = short_name(&system).to_uppercase();
        // Between the ribs, however long it is.
        let room = match shell.ribs {
            Ribs::Pair([x, y, wide, tall]) if y < base && base < y + tall => w - 2.0 * (x + wide),
            _ => w,
        };
        let room = shell.inlay.map_or(room, |[_, _, wide, _]| room.min(wide));
        let px = px * ((room - 14.0) / p.fonts.width(px, &text).max(1.0)).min(1.0);
        engrave(p, object, corner, (middle, base, px), color, &text);
    }
    let mouth = corner * Mat4::translate(left + wide / 2.0, top + tall / 2.0, 0.0);
    object.well = Some(Well { at: mouth, size: (wide, tall), round });
    let front = corner * Mat4::translate(left + GAP, top + GAP, -WELL);
    let size = (wide - 2.0 * GAP, tall - 2.0 * GAP);
    if kind == Die::App {
        sticker(p, object, front, size, cover.as_ref());
    } else {
        let words = (shell.name.is_none(), make.words);
        label(p, object, front, size, (&system, &title), cover.as_ref(), words, kind);
    }
    object.well = None;
    if let Some((image, [left, top, wide, tall], whole, sheet)) = back {
        let rear = at * Mat4::translate(x + left + wide, y + top, -half) * BEHIND;
        object.over = Some(z - half);
        let middle = sheet * Mat4::translate(whole.0 / 2.0, whole.1 / 2.0, 0.0);
        object.well = Some(Well { at: middle, size: whole, round });
        let size = (whole.0 - 2.0 * GAP, whole.1 - 2.0 * GAP);
        if image.is_none() || (wide, tall) != size {
            // Paper shows while the print loads, and around a scanned back of another shape.
            let paper = Color::hex(0xe9e7e1);
            let ground = sheet * Mat4::translate(GAP, GAP, 0.1 - WELL);
            p.plane(object, &ground, size, true, Paint::Fill(paper, paper, 0.0), paper);
        }
        reverse(p, object, rear, (wide, tall), &system, image.as_ref());
        object.well = None;
    }
    object.over = None;
}

/// How much of the back of a shell is under the place for its print.
fn back_edge(shell: &Shell) -> f32 {
    match shell.ribs {
        Ribs::Contacts([_, top, ..]) => shell.body[3] - top,
        _ if shell.behind.is_empty() => 0.0,
        _ => 14.0,
    }
}

/// Turns what looks out of the front around, so that it looks out of the back.
const BEHIND: Mat4 = {
    let mut turn = Mat4::IDENTITY;
    (turn.0[0], turn.0[10]) = (-1.0, -1.0);
    turn
};

/// Letters that the mold left in the plastic: their lower edges catch the light.
fn engrave(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    (middle, base, px): (f32, f32, f32),
    plastic: Color,
    text: &str,
) {
    let left = middle - p.fonts.width(px, text) / 2.0;
    let light = plastic.mix(Color::WHITE, 0.42);
    let dark = plastic.mix(Color::BLACK, 0.46);
    for (down, color) in [(0.7, light), (0.0, dark)] {
        let at = at * Mat4::translate(0.0, down, 0.1);
        p.plane_text(object, &at, px, left, base, color, text);
    }
}

/// The part of a picture that fills a space, from what has its name on it.
fn crop(image: &Image, aspect: f32) -> [f32; 4] {
    let [left, top, right, bottom] = fill(image, aspect);
    // As for the small ones: at the end of a printed label, and near the top of a box.
    let shift = top * if image.printed { 1.0 } else { -0.4 };
    [left, top + shift, right, bottom + shift]
}

/// The picture on a cartridge or disc.
struct Cover {
    print: Print,
    /// Its pixels, unless only the graphics chip still has them.
    image: Option<Arc<Image>>,
    /// Its name among the small pictures, for a small one.
    key: Option<String>,
}

impl Cover {
    /// `key` is the name of the small picture. After a game it can be on the graphics chip alone,
    /// and then that is what shows until the pixels are back.
    fn of(p: &mut Painter, image: Option<Arc<Image>>, key: String, cell: bool) -> Option<Self> {
        let key = (cell || image.is_none()).then_some(key);
        let print = match (&image, &key) {
            (Some(image), _) => Print::of(image),
            (None, Some(key)) => p.kept(key)?,
            (None, None) => return None,
        };
        Some(Self { print, image, key })
    }
}

/// A cover that fills a space.
fn print(p: &mut Painter, object: &mut Object, at: Mat4, (w, h): (f32, f32), cover: &Cover) {
    let paint = match (&cover.key, &cover.image) {
        // A small one from the atlas.
        (Some(key), image) => p.art_paint(key, image.as_ref(), w / h, 0.0),
        (None, Some(image)) => {
            p.picture(p.game_slot, Some(image));
            let layer = LAYER_PICTURE + p.game_slot;
            Some(Paint::Raw { layer, uv: crop(image, w / h), radius: 0.0 })
        }
        (None, None) => None,
    };
    if let Some(paint) = paint {
        p.plane(object, &at, (w, h), true, paint, Color::WHITE);
    }
}

/// How round the recess for the print on the back is.
const BACK_ROUND: f32 = 6.0;

/// How much of a cover may be cut off so that it fills a label, and how much when that isn't enough
/// and the title goes beside it.
const FILLS: f32 = 0.56;
const TRIMS: f32 = 0.84;

/// The label of a cartridge, printed to its edges. `at` is its corner. With `head`, the system's
/// name is at its top. Without `words`, nothing is written that is too small to be read.
fn label(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    (w, h): (f32, f32),
    (system, title): (&str, &str),
    cover: Option<&Cover>,
    (head, words): (bool, bool),
    kind: Die,
) {
    let head = head && words;
    let [wash, _, icon, ink] = strip(system);
    // The paper takes the strongest color of the cover, so the two belong together.
    let (mut paper, mut icon, mut ink) = ([wash, wash], icon, ink);
    let red = short_name(system) == "Switch";
    if let Some(Cover { print, .. }) = cover
        && !red
    {
        paper = [0.66, 0.4].map(|white| print.inks[0].mix(Color::WHITE, white));
        let dark = print.inks[0].mix(Color::hex(0x10151c), 0.82);
        ink = if dark.contrast(paper[0]) >= 4.5 { dark } else { ink };
        icon = ink;
    }
    let raise = |x: f32, y: f32, by: f32| at * Mat4::translate(x, y, by);
    object.gloss = 0.7;
    let sheet = Paint::Fill(paper[0], paper[1], 0.0);
    p.plane(object, &raise(0.0, 0.0, 0.1), (w, h), true, sheet, paper[0]);
    let line = if head { 22.0 } else { 0.0 };
    let foot = head && kind == Die::Switch;
    let words_at = raise(0.0, 0.0, 0.3);
    if head {
        let px = 12.5;
        let side = px * 1.25;
        let name = p.fonts.fit(px, &short_name(system).to_uppercase(), w - px * 2.4 - side);
        let left = 9.0;
        let mark = Paint::Ink(sign(system).0.picture);
        let top = (line - side) / 2.0 + 0.6 + if foot { h - line } else { 0.0 };
        p.plane(object, &raise(left, top, 0.3), (side, side), true, mark, icon);
        let base = top + side / 2.0 + px * 0.35;
        p.plane_text(object, &words_at, px, left + side + px * 0.36, base, ink, &name);
    }
    // Where the words go when the cover doesn't fill the label.
    let top_line = if foot { 0.0 } else { line };
    let mut free = Rect::new(0.0, top_line, w, h - line);
    let (mut px, mut most) = (21.0, 5);
    if let Some(cover) = cover {
        let (own, room) = (cover.print.aspect, w / (h - line));
        let mut size = (w, h - line);
        if cover.print.printed {
            // It has the title on it already.
            free.w = 0.0;
        } else if own < FILLS * room {
            size.0 = size.1 * own / TRIMS;
            free = Rect::new(size.0, top_line, w - size.0, size.1);
        } else if room < FILLS * own {
            size.1 = w / own / TRIMS;
            free = Rect::new(0.0, top_line + size.1, w, h - line - size.1);
        } else {
            free.w = 0.0;
        }
        print(p, object, raise(0.0, top_line, 0.2), size, cover);
        (px, most) = (15.0, 4);
    }
    // A cartridge is never blank: its title is on it until the picture is there.
    if words && free.w > 40.0 && free.h > 16.0 {
        let rows = if matches!(kind, Die::Card | Die::Ds) {
            let (fitted, shown) = one_line_title(&p.fonts, px, title, free.w - 14.0);
            px = fitted;
            vec![shown]
        } else {
            // The longest word stays whole.
            let parts = title.split_whitespace();
            let long = parts.map(|word| p.fonts.width(px, word)).fold(1.0, f32::max);
            px *= ((free.w - 16.0) / long).clamp(0.6, 1.0);
            p.fonts.wrap(px, title, free.w - 14.0, most.min((free.h / (1.16 * px)) as usize))
        };
        let first = free.y + free.h / 2.0 - (rows.len() as f32 / 2.0 - 0.8) * 1.16 * px;
        for (row, text) in rows.iter().enumerate() {
            let left = free.x + (free.w - p.fonts.width(px, text)) / 2.0;
            let base = first + row as f32 * 1.16 * px;
            p.plane_text(object, &words_at, px, left, base, ink, text);
        }
    }
    object.gloss = 0.0;
}

fn one_line_title(
    fonts: &crate::text::Fonts,
    mut px: f32,
    title: &str,
    room: f32,
) -> (f32, String) {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if fonts.width_in(crate::text::Weight::of(px), px, &title) > room {
        px *= 0.8;
    }
    (px, fonts.fit_in(crate::text::Weight::of(px), px, &title, room))
}

/// The label of an app: its icon on paper in the icon's own color.
fn sticker(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    (w, h): (f32, f32),
    cover: Option<&Cover>,
) {
    let ink = cover.map_or(Color::hex(0xb9c6d0), |cover| cover.print.inks[0]);
    let paper = [0.62, 0.34].map(|white| ink.mix(Color::WHITE, white));
    let raise = |x: f32, y: f32, by: f32| at * Mat4::translate(x, y, by);
    object.gloss = 0.7;
    let sheet = Paint::Fill(paper[0], paper[1], 0.0);
    p.plane(object, &raise(0.0, 0.0, 0.1), (w, h), true, sheet, paper[0]);
    if let Some(cover) = cover {
        let side = 0.84 * w.min(h);
        let spot = raise((w - side) / 2.0, (h - side) / 2.0, 0.2);
        print(p, object, spot, (side, side), cover);
    }
    object.gloss = 0.0;
}

/// The back of the box, printed on the back of the game. `at` is the corner of its recess.
fn reverse(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    size: (f32, f32),
    system: &str,
    image: Option<&Arc<Image>>,
) {
    if let Some(image) = image {
        p.picture(REVERSE_SLOT, Some(image));
        let spot = at * Mat4::translate(0.0, 0.0, 0.2 - WELL);
        object.gloss = 0.5;
        p.plane(object, &spot, size, true, Paint::Slot(REVERSE_SLOT, 0.0), Color::WHITE);
        object.gloss = 0.0;
    } else {
        let mark = 74.0;
        let (left, top) = ((size.0 - mark) / 2.0, (size.1 - mark) / 2.0);
        let spot = at * Mat4::translate(left, top, 0.2 - WELL);
        let ink = Paint::Ink(sign(system).0.picture);
        p.plane(object, &spot, (mark, mark), true, ink, Color::BLACK.alpha(0.2));
    }
}

/// A game on a disc: clear plastic with a silver layer, a printed face and a hole.
fn disc(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    index: usize,
    (at, z): (Mat4, f32),
    detail: Detail,
    make: Make,
) {
    let cell = detail.is_cell();
    // Seen this small, in a folder, silver paint is as good as metal and is drawn in one go.
    let plain = make.thin < 1.0 && !make.words;
    let cover = app.cover_of(p, index, cell);
    let radius = CART.size.0 / 2.0;
    let foil = foil(&app.games[index].system);
    let at = at * Mat4::translate(CART.origin[0], CART.origin[1], 0.0);
    let mut dot = |p: &mut Painter, share: f32, color: Color, z: f32| {
        let far = share * radius;
        let paint = Paint::Fill(color.mix(Color::WHITE, 0.4), color, far);
        let spot = at * Mat4::translate(-far, -far, z);
        p.plane(object, &spot, (2.0 * far, 2.0 * far), true, paint, Color::WHITE);
    };
    if plain {
        dot(p, 1.0, Color::hex(0xc9d0d6), 0.0);
        dot(p, 0.13, Color::hex(0x5b636c), 0.4);
    } else {
        p.disc(object, &(at * Mat4::translate(0.0, 0.0, 0.03 * radius)), radius, false, foil);
    }
    // The light on it is drawn after its print.
    let front = |by: f32| at * Mat4::translate(0.0, 0.0, 0.03 * radius + by);
    object.over = Some(z + 3.0);
    let (inner, outer) = (PRINT.0 * radius, PRINT.1 * radius);
    let size = (2.0 * outer, 2.0 * outer);
    let paint = match &cover {
        Some(Cover { key: Some(key), image, .. }) => p.art_paint(key, image.as_ref(), 1.0, outer),
        Some(Cover { image: Some(image), .. }) => {
            p.picture(p.game_slot, Some(image));
            let layer = LAYER_PICTURE + p.game_slot;
            Some(Paint::Raw { layer, uv: fill(image, 1.0), radius: outer })
        }
        _ => None,
    };
    if let Some(Paint::Raw { layer, uv, radius }) = paint {
        let paint = Paint::Ring { layer, uv, radius, hole: inner };
        let spot = front(0.15) * Mat4::translate(-outer, -outer, 0.0);
        p.plane(object, &spot, size, true, paint, Color::WHITE);
    }
    if !plain {
        p.disc(object, &front(0.3), radius, true, Color::WHITE);
    }
    object.over = None;
}

/// How the folder deviates from its resting state.
#[derive(Clone, Copy, Default)]
struct Open {
    /// Degrees that the front leans out.
    pocket: f32,
    /// Shift in units and turn in degrees of the left, right and middle game.
    inserts: [[f32; 3]; 3],
    /// The middle game left the folder.
    taken: f32,
    /// As for a [`Pose`].
    squash: f32,
}

/// Size of the front of the folder, and how far it leans at rest, in degrees.
pub(crate) const POCKET: (f32, f32) = (300.0, 116.0);
const LEANS: f32 = 13.0;
/// How far it leans out beyond that when the folder is open.
const WIDE_OPEN: f32 = 48.0;
/// No part of it is further from its middle, however it is turned and whatever leaves it.
const BESIDE: f32 = 250.0;
/// Room for a game in the folder, and how large it is there.
const CARD: (f32, f32) = (116.0, 154.0);
const INSIDE: f32 = 0.66;

/// Where the middle game stands in the folder.
const FIRST: [f32; 3] = [146.3, 66.0, 7.0];

/// How far a game is moved in the folder, from where the middle of its place is `down`. A low one
/// stands higher, so that the front of the folder never leaves a gap below it.
fn rises(shape: &Rect, down: f32, size: f32, out: f32) -> f32 {
    let edge = -CARD.1 / 2.0 + size * shape.h - out;
    edge.max(FOLIO.size.1 - POCKET.1 + 18.0 - down) - size * (shape.y + shape.h)
}

#[allow(clippy::too_many_arguments)]
fn folder_piece(
    app: &mut App,
    p: &mut Painter,
    camera: Camera,
    index: usize,
    pose: Pose,
    tint: Color,
    open: Open,
    small: bool,
) {
    let last = index == quick::LAST;
    // A folder that leaves can be gone from the list already.
    if pose.opacity <= 0.003 || index >= app.filters.len() && !last {
        return;
    }
    // One that leaves and those on the lower screen make do with small pictures, because there are few large ones.
    let covers = app.folder_carts(index);
    // The middle game is the first one, and a pair uses the middle and the right.
    let order =
        if covers.len() > 2 { [Some(1), Some(2), Some(0)] } else { [None, Some(1), Some(0)] };
    let at = Pose { squash: pose.squash + open.squash, ..pose }.matrix(&FOLIO);
    let (w, h) = FOLIO.size;
    let mut object = p.object(camera);
    object.opacity = pose.opacity;
    let coat = p.coat;
    let tint = coat.tint(tint);
    let mut inside = Inside {
        open: (open.pocket / WIDE_OPEN).clamp(0.0, 1.0),
        turns: [0.0, 0.0, 0.0, 1.0 - open.taken],
        // The one with the last game goes on, like Playing.
        finish: app.filters.get(index).map_or(Finish::Arrows, front_of),
        ..Inside::default()
    };
    // The games, as the cartridges and discs that they are.
    let slot = p.game_slot;
    for (insert, place) in order.into_iter().enumerate() {
        let Some(cart) = place.and_then(|place| covers.get(place)).copied() else { continue };
        let [x, y, turn] = open.inserts[insert];
        let x = if matches!(cart, Cart::App(_)) && insert < 2 {
            x + [-APP_FAN_SPREAD, APP_FAN_SPREAD][insert]
        } else {
            x
        };
        let (middle, down, deep, tilt) = [
            (76.0, 80.0, -15.0, -10.0),
            (216.5, 80.0, -4.0, 10.0),
            (FIRST[0], FIRST[1], FIRST[2], 0.0),
        ][insert];
        let (shape, _) = cart.outline(app);
        // The last game is alone in its folder, so it is larger and looks out further. A high one
        // still ends behind the front.
        let (size, out) = match last {
            true if shape.h > 1.2 * shape.w => (1.32 * INSIDE, 26.0),
            true => (1.5 * INSIDE, 26.0),
            false => (INSIDE, 0.0),
        };
        let rise = rises(&shape, down, size, out);
        let own = at
            * Mat4::translate(middle + x, down + y, deep)
            * Mat4::rotate_z((tilt + turn).to_radians())
            * Mat4::translate(0.0, rise, 0.0)
            * Mat4::scale(size)
            * Mat4::translate(-CART.origin[0], -CART.origin[1], 0.0);
        // Its shade on what is behind it.
        let lean = (tilt + turn).to_radians();
        let (sin, cos) = lean.sin_cos();
        let (x0, y0) = (size * shape.center().0, rise + size * shape.center().1);
        let disc = if cart.die(app).is_disc() { -1.0 } else { 1.0 };
        inside.turns[insert] = lean;
        inside.games[insert] = [
            middle + x + cos * x0 - sin * y0 - w / 2.0,
            down + y + sin * x0 + cos * y0 - h / 2.0,
            disc * size * shape.w / 2.0,
            size * shape.h / 2.0,
        ];
        if insert == 2 {
            object.opacity = pose.opacity * (1.0 - open.taken);
            object.late = open.taken > 0.0;
        }
        // Each one has a place of its own for a large picture.
        p.game_slot = insert;
        let detail = if small { Detail::Small } else { Detail::Front };
        let make = Make { thin: 0.5, words: !small };
        put_cart(app, p, &mut object, cart, (own, deep + pose.z), detail, make);
    }
    p.game_slot = slot;
    object.opacity = pose.opacity;
    object.late = false;
    if coat.is_classic() {
        let whole = at * Mat4::translate(w / 2.0, h / 2.0, 0.0);
        p.fold(&mut object, &whole, Fold::Tray, tint.mix(Color::BLACK, 0.07), inside);
    } else {
        crate::outfit::folder_back(p, &mut object, &at, (w, h), tint);
    }
    // The front leans out from its lower edge.
    let leans = (LEANS + open.pocket).to_radians();
    let front = at
        * Mat4::translate((w - POCKET.0) / 2.0, h, 14.0)
        * Mat4::rotate_x(-leans)
        * Mat4::translate(0.0, -POCKET.1, 0.0);
    let sign = if last { quick::sign() } else { home::emblem(&app.filters[index]).0 };
    // Like in R370, all games wear Cartigan's own mark.
    let sign = if *sign == POCKET_ALL { &BRAND } else { sign };
    let mark = 62.0;
    let spot = |down: f32, up: f32| {
        // Its lower edge would look out below the front when that lies almost flat.
        let up_front = 1.5 + 9.0 * inside.open;
        front
            * Mat4::translate(
                (POCKET.0 - mark) / 2.0,
                (POCKET.1 - mark) / 2.0 - up_front + down,
                up,
            )
    };
    let picture = sign.picture;
    if !coat.is_classic() {
        let ink = crate::outfit::folder_front(p, &mut object, &front, POCKET, tint);
        p.plane(&mut object, &spot(0.0, 5.0), (mark, mark), true, Paint::Ink(picture), ink);
        return p.finish(object);
    }
    // Less light gets between it and the games.
    let deep = Color::BLACK.alpha(0.28 * (1.0 - inside.open));
    let lip = h - POCKET.1 * leans.cos();
    let gap = at * Mat4::translate(26.0, lip + 14.0, 13.5) * Mat4::rotate_z(-90.0_f32.to_radians());
    let fades = Paint::Fill(deep, deep.alpha(0.0), 0.0);
    p.plane(&mut object, &gap, (26.0, w - 52.0), true, fades, Color::WHITE);
    let middle = front * Mat4::translate(POCKET.0 / 2.0, POCKET.1 / 2.0, 0.0);
    p.fold(&mut object, &middle, Fold::Front, tint, inside);
    let dark = tint.mix(Color::BLACK, 0.62).alpha(0.42);
    p.plane(&mut object, &spot(3.6, 7.2), (mark, mark), true, Paint::Shade(picture), dark);
    // It stands out of the front, so its sides show when the folder turns.
    let side = tint.mix(Color::WHITE, 0.62);
    let layers: &[f32] = if small { &[7.8] } else { &[7.6, 8.2, 8.8, 9.4] };
    for up in layers {
        p.plane(&mut object, &spot(0.0, *up), (mark, mark), true, Paint::Ink(picture), side);
    }
    object.gloss = 0.9;
    let top = Paint::Raised(picture, mark);
    p.plane(
        &mut object,
        &spot(0.0, if small { 9.0 } else { 10.0 }),
        (mark, mark),
        true,
        top,
        Color::WHITE,
    );
    object.gloss = 0.0;
    p.finish(object);
}

/// What is on the front of a folder, beside its sign.
fn front_of(filter: &Filter) -> Finish {
    match filter {
        Filter::All => Finish::Toys,
        Filter::Favorites => Finish::Hearts,
        Filter::Media => Finish::Tunes,
        Filter::Android => Finish::Apps,
        Filter::Shelf(_) | Filter::Source(_) => Finish::Cloth,
        Filter::Recent => Finish::Waves,
        Filter::Progress(Progress::Playing) => Finish::Arrows,
        Filter::Progress(Progress::Finished) => Finish::Party,
        Filter::Progress(Progress::Someday) => Finish::Night,
        Filter::System(_) | Filter::Search => Finish::Dots,
    }
}

/// A folder on the lower screen, `width` pixels wide. `lift` is how much it is the chosen one: its
/// games look out and its front leans open.
pub fn small_folder(
    app: &mut App,
    p: &mut Painter,
    index: usize,
    (x, y): (f32, f32),
    width: f32,
    lift: f32,
    opacity: f32,
    now: f64,
) {
    let (camera, pose, pocket) = small_pose(app, (x, y), width, lift, now);
    let open = Open {
        pocket,
        inserts: [
            [-5.0 * lift, 14.0 - 30.0 * lift, -3.0 * lift],
            [5.0 * lift, 14.0 - 30.0 * lift, 3.0 * lift],
            [0.0, 14.0 - 34.0 * lift, 0.0],
        ],
        ..Open::default()
    };
    let tint = app.folder_color(index);
    let pose = Pose { opacity, ..pose };
    folder_piece(app, p, camera, index, pose, tint, open, true);
}

/// How a folder on the lower screen stands, and how far its front leans open.
fn small_pose(
    app: &App,
    (x, y): (f32, f32),
    width: f32,
    lift: f32,
    now: f64,
) -> (Camera, Pose, f32) {
    let scale = width / FOLIO.size.0;
    let at = (x / scale, y / scale);
    let camera = Camera { x: at.0, y: at.1, distance: 945.6, scale };
    let calm = app.prefs.reduced_motion || app.prefs.motion == Motion::Still;
    let sway = if calm { 0.0 } else { lift * (swing(now, 4.8) - 0.5) };
    // All look the same way at rest, a little from above.
    let turn = turned([-7.0 - 3.0 * lift, -13.0 + 7.0 * lift + 9.0 * sway, 0.0]);
    // It takes a little breath on the way to being chosen, and back.
    let squash = if calm { 0.0 } else { -0.05 * (std::f32::consts::PI * lift).sin() };
    (camera, Pose { squash, ..Pose::at(at, turn) }, 9.0 * lift)
}

/// A line around a folder on the lower screen, in its own shape and turned like it. It lies behind
/// everything of the folder. `lines` are how far each one goes out, in pixels, and its color. The
/// widest comes first.
pub fn folder_line(
    app: &App,
    p: &mut Painter,
    middle: (f32, f32),
    width: f32,
    lift: f32,
    lines: &[(f32, Color)],
    now: f64,
) {
    let (camera, pose, pocket) = small_pose(app, middle, width, lift, now);
    let at = pose.matrix(&FOLIO) * Mat4::translate(0.0, 0.0, -48.0);
    let (w, h) = FOLIO.size;
    let front = at
        * Mat4::translate((w - POCKET.0) / 2.0, h, 14.0)
        * Mat4::rotate_x(-(LEANS + pocket).to_radians())
        * Mat4::translate(0.0, -POCKET.1, 0.0);
    let paper = p.is_paper();
    let classic = p.coat.is_classic();
    let bend = if paper { 0.34 } else { p.coat.bend() };
    // Its tab, its back and its front. Folders of the other themes are made of sheets.
    let case = [
        (at * Mat4::translate(-2.0, -7.5, 0.0), (128.0, 100.0), 33.0),
        (at * Mat4::translate(-2.0, 13.5, 0.0), (w + 4.0, h - 13.0), 36.0),
        (front * Mat4::translate(-3.0, -2.0, 0.0), (POCKET.0 + 6.0, POCKET.1 + 2.0), 40.0),
    ];
    let sheets = [
        (at * Mat4::translate(14.0, -5.0, 0.0), (118.0, 60.0), 17.0),
        (at * Mat4::translate(0.0, 14.0, 0.0), (w, h - 14.0), 30.0),
        (front, POCKET, 34.0),
    ];
    let parts = if classic { case } else { sheets };
    // Only these folders have a tab.
    let parts = if paper || classic { &parts[..] } else { &parts[1..] };
    for (out, color) in lines {
        let out = out / camera.scale;
        let mut object = p.object(camera);
        for (at, (w, h), round) in parts.iter().copied() {
            let round = round * bend;
            let paint = Paint::Fill(*color, *color, round + out * bend.min(1.0));
            let size = (w + 2.0 * out, h + 2.0 * out);
            let corner = at * Mat4::translate(-out, -out, 0.0);
            p.plane(&mut object, &corner, size, false, paint, Color::WHITE);
        }
        p.finish(object);
    }
}

/// How far the piece that comes and the one that leaves are from the middle.
fn belt(app: &App, now: f64) -> (f32, f32) {
    let at = app.belt.target() - app.belt.at(now);
    (at, at - if app.forward { 1.0 } else { -1.0 })
}

/// The name of what comes when a folder and a game trade places, and of what goes.
fn traded(road: Road, since: f32) -> (Shown, Option<Shown>) {
    let comes = |t: f32| (t, 0.0, 9.6 * (1.0 - t));
    if !road.melts {
        return (comes(phase(since, 0.0, 0.25)), None);
    }
    (comes(phase(since, 0.1, 0.32)), Some((1.0 - phase(since, 0.0, 0.14), 0.0, 0.0)))
}

/// When the large folder comes to rest after whatever stood there before.
pub(crate) fn rests(app: &App) -> f64 {
    match app.before {
        Some(Piece::Folder(_)) => app.belt.end(),
        Some(Piece::Game(_)) => app.changed + TO_BOX,
        _ => app.changed + 0.42,
    }
}

/// The front of a folder that just closed or came to rest swings on its hinge, and its games hop,
/// `since` seconds later. All of it begins and ends at rest.
fn rocks(app: &App, since: f64) -> Open {
    let mut open = Open::default();
    let since = since as f32;
    if since <= 0.0 || since > 0.9 || app.prefs.reduced_motion || app.prefs.motion == Motion::Still
    {
        return open;
    }
    let rest = 1.0 - phase(since, 0.6, 0.9);
    let hop = |late: f32, turns: f32| {
        let t = (since - late).max(0.0);
        rest * (-6.5 * t).exp() * (turns * t).sin().abs()
    };
    open.pocket = 11.0 * hop(0.0, 12.0);
    // It is soft, so it gives way and comes back.
    open.squash = 0.05 * rest * (-5.5 * since).exp() * (13.0 * since).sin();
    for (insert, late) in open.inserts.iter_mut().zip([0.02, 0.05, 0.0]) {
        insert[1] = -7.0 * hop(late, 14.0);
    }
    open
}

/// The games in a folder lag behind while it moves, and its front swings out a little.
fn swept(at: f32) -> Open {
    let much = at.abs().min(1.0);
    let mut open =
        Open { pocket: 14.0 * (much * std::f32::consts::PI).sin().max(0.0), ..Open::default() };
    for (insert, much) in open.inserts.iter_mut().zip([9.0, 5.0, 12.0]) {
        *insert = [much * at, -0.4 * much * at.abs(), 0.6 * much * at];
    }
    open
}

/// The same folder, but it stands open so far, from 0 to 1, and what is in it looks out.
fn ajar(mut open: Open, much: f32) -> Open {
    open.pocket += 27.0 * much;
    for (insert, [x, y, turn]) in
        open.inserts.iter_mut().zip([[-8.0, -12.0, -5.0], [8.0, -12.0, 5.0], [0.0, -19.0, 0.0]])
    {
        *insert = [insert[0] + x * much, insert[1] + y * much, insert[2] + turn * much];
    }
    open
}

/// A little further than it should, and back.
fn flung(t: f32) -> f32 {
    t + 0.5 * t * t * (1.0 - t)
}

/// Everything about the pieces that the page around them follows.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    /// How visible the caption is, and how far it still has to go, in units.
    pub caption: Shown,
    /// The same for the name of what goes away, where that doesn't just make room.
    pub leaving: Option<Shown>,
    /// How much of the shadow on the ground shows.
    pub ground: f32,
    /// Progress of the insertion.
    pub insert: Option<f32>,
}

/// Adds the pieces to the upper screen.
pub fn build(app: &mut App, p: &mut Painter, u: f32, now: f64) -> Scene {
    let (left, top) = corner(p, u);
    let place = |(x, y): (f32, f32)| (x + left, y + top);
    // The slot is at the edge, and a tall half has more room before it.
    let beyond = if app.is_alone() { top.max(0.0) } else { 0.0 };
    let mut scene = Scene { caption: (1.0, 0.0, 0.0), leaving: None, ground: 1.0, insert: None };
    let road = Road::new(app, p, u);
    let since = (now - app.changed).max(0.0);
    let own = if app.other_slot { OTHER_SLOT } else { GAME_SLOT };
    p.game_slot = own;
    if since > 0.3 && !app.in_guestbook() {
        app.fetch_ahead();
    }
    if let Some(rewind) = app.rewinding(now) {
        let from = stance(app, rewind.end);
        let waits = app.piece != Piece::Game(rewind.game);
        if waits && matches!(app.piece, Piece::Game(_)) {
            p.game_slot = if app.other_slot { GAME_SLOT } else { OTHER_SLOT };
        }
        let mut scene =
            goes_in(app, p, u, (rewind.game, rewind.quick), rewind.at(now), from, scene);
        if waits {
            // The words below still are about this game.
            scene.leaving = Some(std::mem::replace(&mut scene.caption, (0.0, 0.0, 0.0)));
        }
        p.game_slot = own;
        return scene;
    }
    match (app.view, app.piece) {
        (View::Ritual { start }, Piece::Game(index)) => {
            let from = stance(app, start);
            let t = (now - start) as f32;
            return goes_in(app, p, u, (index, app.ritual_quick), t, from, scene);
        }
        (View::Paused, Piece::Game(index)) if app.seated() => {
            let out =
                app.eject.map_or(0.0, |since| phase((now - since) as f32, 0.05, EJECT as f32));
            let pressed = app.hold.map_or(0.0, |since| phase((now - since) as f32, 0.15, 0.65));
            let up = ease_out(since as f32 / 0.42);
            let fresh = if app.fresh() { 34.0 } else { 0.0 };
            let seated = beyond + mix(TRAVEL, SEATED - fresh + 9.0 * pressed, up);
            let sway = idle(app, false, now).map(|angle| angle * mix(0.22, 1.0, out));
            let at = place((GAME.0, mix(GAME.1 + seated, game_at(app, index, sway).1, out)));
            game_piece(app, p, u, index, Pose::at(at, turned(sway)));
            scene.caption.0 = up * (1.0 - out);
            scene.ground = phase(out, 0.6, 1.0);
            game_shade(app, p, u, index, at.0, sway, scene.ground);
        }
        (_, Piece::Game(index)) => {
            let turn = idle(app, false, now);
            let mut pose = Pose::at(place(game_at(app, index, turn)), turned(turn));
            match app.before {
                Some(Piece::Folder(folder)) if since < TO_GAME => {
                    trade(app, p, u, (folder, index), pose, (since / TO_GAME) as f32, now);
                    (scene.caption, scene.leaving) = traded(road, since as f32);
                    return scene;
                }
                Some(Piece::Game(old)) if now < app.belt.end() => {
                    let (at, was) = belt(app, now);
                    if old < app.games.len() {
                        p.game_slot = if app.other_slot { GAME_SLOT } else { OTHER_SLOT };
                        let left = app.spin.left;
                        let old_pose = Pose::at(place(game_at(app, old, left)), turned(left));
                        let old_pose = road.along(old_pose, was);
                        game_piece(app, p, u, old, old_pose);
                        game_shade(app, p, u, old, old_pose.x, left, old_pose.opacity);
                        p.game_slot = own;
                    }
                    pose = road.along(pose, at);
                    scene.caption = road.title(at);
                    scene.leaving = road.melts.then(|| road.title(was));
                }
                None | Some(Piece::Avatar | Piece::Record(_)) if since < 0.42 => {
                    // It is put down on the shelf.
                    let t = ease_out(since as f32 / 0.42);
                    pose.y -= 46.0 * (1.0 - t);
                    pose.opacity = t;
                    scene.caption.0 = t;
                }
                _ => {}
            }
            game_piece(app, p, u, index, pose);
            game_shade(app, p, u, index, pose.x, turn, pose.opacity);
        }
        (_, Piece::Folder(index)) => {
            let turn = idle(app, true, now);
            let mut pose = Pose::at(place(folder_at(turn)), turned(turn));
            let tint = app.folder_color(index);
            let mut open = Open::default();
            match app.before {
                Some(Piece::Game(game)) if since < TO_BOX => {
                    let mut game_pose = pose;
                    (game_pose.x, game_pose.y) = place(game_at(app, game, app.spin.left));
                    trade(app, p, u, (index, game), game_pose, 1.0 - (since / TO_BOX) as f32, now);
                    (scene.caption, scene.leaving) = traded(road, since as f32);
                    return scene;
                }
                Some(Piece::Folder(old)) if now < app.belt.end() => {
                    let (at, was) = belt(app, now);
                    if old < app.filters.len() {
                        let color = app.folder_color(old);
                        let left = app.spin.left;
                        let old_pose = Pose::at(place(folder_at(left)), turned(left));
                        let old_pose = road.along(old_pose, was);
                        let camera = camera(p, u);
                        let open = ajar(swept(was), app.lids[1].at(now));
                        folder_piece(app, p, camera, old, old_pose, color, open, true);
                        folder_shade(p, u, old_pose.x, left, old_pose.opacity);
                    }
                    pose = road.along(pose, at);
                    open = swept(at);
                    scene.caption = road.title(at);
                    scene.leaving = road.melts.then(|| road.title(was));
                }
                None | Some(Piece::Avatar | Piece::Record(_)) if since < 0.42 => {
                    let t = ease_out(since as f32 / 0.42);
                    pose.y -= 40.0 * (1.0 - t);
                    pose.opacity = t;
                    scene.caption.0 = t;
                }
                _ => open = rocks(app, now - rests(app)),
            }
            let open = ajar(open, app.lids[0].at(now));
            folder_piece(app, p, camera(p, u), index, pose, tint, open, false);
            folder_shade(p, u, pose.x, turn, pose.opacity);
            // While two of them pass by, any part of the ground can show one.
            let passing = matches!(app.before, Some(Piece::Folder(_))) && now < app.belt.end();
            mirrored(app, p, u, (!passing).then_some(pose.x), pose.opacity);
        }
        (_, Piece::Avatar | Piece::Record(_)) => {
            let still = app.prefs.reduced_motion;
            // What was there before leaves first, but it doesn't have to be gone.
            let out = since as f32 / 0.3;
            let leaves = !still && out < 1.0 && !matches!(app.before, None | Some(Piece::Nothing));
            let came = if still { 1.0 } else { ease_out((since as f32 - 0.12).max(0.0) / 0.5) };
            if leaves {
                goes(app, p, u, out, scene.ground, now);
                scene.leaving = Some((1.0 - phase(out, 0.0, 0.55), 0.0, 0.0));
            }
            if let Piece::Record(track) = app.piece {
                sheets::record(app, p, u, (left, top), track, (came, 0.0), now);
                shade(p, u, (left + GAME.0, 0.0), (0.0, 0.0), (230.0, 20.0, 6.0), came);
            } else if let Some(pick) = app.visible_guest() {
                crate::guestbook::pair(app, p, pick, (left, top), u, came, now);
            } else {
                if app.panel == Panel::Passport {
                    maker::stage(app, p, came, now);
                    scene.caption.0 = came;
                    return scene;
                }
                let camera = camera(p, u);
                profile::character(app, p, camera, (left, top), came, now);
            }
            scene.caption.0 = came;
        }
        _ => {
            scene.caption.0 = 0.0;
            scene.ground = 0.0;
        }
    }
    scene
}

/// A game that is `t` seconds on its way into the device, with its machine or without one. `from` is
/// how it stood before.
fn goes_in(
    app: &mut App,
    p: &mut Painter,
    u: f32,
    (index, quick): (usize, bool),
    t: f32,
    from: [f32; 3],
    mut scene: Scene,
) -> Scene {
    let (left, top) = corner(p, u);
    let place = |(x, y): (f32, f32)| (x + left, y + top);
    // The slot is at the edge, and a tall half has more room before it.
    let beyond = if app.is_alone() { top.max(0.0) } else { 0.0 };
    // Beyond the edge at the hinge.
    let far = if app.upside_down() { -(TRAVEL + beyond) } else { TRAVEL + beyond };
    if !quick {
        let t = t.clamp(0.0, LONG);
        let machine = machines::machine(&app.games[index].system);
        let rest = place(game_at(app, index, from));
        loading::draw(app, p, u, index, machine, (rest, from), far, t);
        scene.ground = 1.0 - phase(t, 0.0, 0.2);
        game_shade(app, p, u, index, rest.0, from, scene.ground);
        scene.caption.0 = 1.0 - phase(t, 0.0, 0.26);
        // The hinge takes the machine with the game in it.
        scene.insert = Some(slot_time(t));
        return scene;
    }
    let t = (t / RITUAL_FULL).clamp(0.0, 1.0);
    let from_y = game_at(app, index, from).1;
    let facing = ease_out(t / 0.41);
    let [y] = track(
        t,
        &[
            (0.31, [0.0], Ease::Both),
            (0.83, [0.92], Ease::Out),
            (0.89, [0.93], Ease::In),
            (0.97, [1.0], Ease::Out),
        ],
    );
    let way = if app.upside_down() { -(GAME.1 + 130.0) - beyond } else { TRAVEL + beyond };
    let at = place((GAME.0, mix(from_y, GAME.1 + way, y)));
    let turn = from.map(|angle| angle * (1.0 - facing));
    game_piece(app, p, u, index, Pose::at(at, turned(turn)));
    // The shelf makes room for it.
    scene.ground = 1.0 - phase(t, 0.04, 0.3);
    game_shade(app, p, u, index, at.0, turn, scene.ground);
    scene.caption.0 = 1.0 - phase(t, 0.0, 0.26);
    scene.insert = Some(t);
    scene
}

/// What stood here makes room for something else.
fn goes(app: &mut App, p: &mut Painter, u: f32, t: f32, ground: f32, now: f64) {
    let (left, top) = corner(p, u);
    let (turn, seen) = (app.spin.left, ground * (1.0 - t));
    let leave = |(x, y): (f32, f32)| {
        let mut pose = Pose::at((x + left, y + top - 34.0 * t * t), turned(turn));
        (pose.opacity, pose.scale) = (seen, 1.0 - 0.1 * t);
        pose
    };
    match app.before {
        Some(Piece::Folder(index)) if index < app.filters.len() => {
            let (pose, tint) = (leave(folder_at(turn)), app.folder_color(index));
            folder_piece(app, p, camera(p, u), index, pose, tint, Open::default(), true);
            folder_shade(p, u, pose.x, turn, seen);
        }
        Some(Piece::Game(index)) if index < app.games.len() => {
            let pose = leave(game_at(app, index, turn));
            game_piece(app, p, u, index, pose);
            game_shade(app, p, u, index, pose.x, turn, seen);
        }
        Some(Piece::Record(song)) => {
            sheets::record(app, p, u, (left, top), song, (1.0, t), now);
            shade(p, u, (left + GAME.0, 0.0), (0.0, 0.0), (230.0, 20.0, 6.0), 1.0 - t);
        }
        _ => {}
    }
}

/// When a game leaves its folder, as a share of the way.
const OUT: f32 = 0.3;

/// The box hands over a game: 0 is the closed box and 1 the game alone.
fn trade(
    app: &mut App,
    p: &mut Painter,
    u: f32,
    (folder, game): (usize, usize),
    rest: Pose,
    t: f32,
    now: f64,
) {
    let em = 21.4;
    let [y, z, scale, opacity] = track(
        t,
        &[
            (0.0, [0.0, 0.0, 1.0, 1.0], Ease::In),
            (0.46, [11.9, -1.6 * em, 0.94, 1.0], Ease::Both),
            (0.84, [49.6, -5.0 * em, 0.68, 0.0], Ease::Out),
        ],
    );
    let (left_edge, top) = corner(p, u);
    // One of the two is only now on its way in, and the other one turns from how it stood.
    let left = app.spin.left;
    let own = if app.piece == Piece::Game(game) { left } else { idle(app, true, now) };
    let middle = folder_at(own).1;
    let level = ease_out(t / 0.4);
    let away = [-8.0, -9.0, -3.0];
    let turn = std::array::from_fn(|i| mix(own[i], away[i], level));
    let mut pose = Pose::at((BOX.0 + left_edge, middle + top + y), turned(turn));
    (pose.z, pose.scale, pose.opacity) = (z, scale, opacity);
    let apart = phase(t, 0.0, 0.5);
    let wing = |side: f32| [side * 20.0 * apart, -21.0 * apart, side * 9.0 * apart];
    let lift = -21.0 * phase(t, 0.0, OUT);
    let same = app.folder_carts(folder).first() == Some(&Cart::Game(game));
    let open = Open {
        pocket: WIDE_OPEN * flung(phase(t, 0.0, 0.4)),
        inserts: [wing(-1.0), wing(1.0), [0.0, lift, 0.0]],
        // The same game goes on from where it stood. Another one takes its place there.
        taken: if same { f32::from(u8::from(t >= OUT)) } else { phase(t, 0.22, OUT + 0.06) },
        // It gives way a little under the lid.
        squash: 0.05 * ((t / OUT).min(1.0) * std::f32::consts::PI).sin(),
    };
    // It can still be swinging from before.
    let rocks = rocks(app, now - app.rested);
    let mut swings =
        Open { pocket: open.pocket + rocks.pocket, squash: open.squash + rocks.squash, ..open };
    for (insert, own) in swings.inserts.iter_mut().zip(rocks.inserts) {
        insert[1] += own[1];
    }
    let tint = app.folder_color(folder);
    folder_piece(app, p, camera(p, u), folder, pose, tint, swings, false);
    let [y, z, scale] = track(
        t,
        &[
            (OUT, [-33.2, 2.0 * em, 0.64], Ease::Both),
            (0.47, [-26.0, 3.0 * em, 0.72], Ease::Both),
            (0.81, [-4.7, 0.5 * em, 1.015], Ease::Out),
            (1.0, [0.0, 0.0, 1.0], Ease::Out),
        ],
    );
    folder_shade(p, u, pose.x, turn, 1.0 - phase(t, 0.0, 0.4));
    mirrored(app, p, u, Some(pose.x), 1.0 - phase(t, 0.0, 0.4));
    let own = if app.piece == Piece::Game(game) { idle(app, false, now) } else { app.spin.left };
    let level = phase(t, OUT, 0.95);
    let turn = std::array::from_fn(|i| mix(turn[i], own[i], level));
    // It leaves the folder from exactly where it is in it.
    let (shape, _) = Cart::Game(game).outline(app);
    let [x, down, deep] = FIRST;
    let stood = Pose { squash: swings.squash, ..pose }.matrix(&FOLIO).point([
        x,
        down + swings.inserts[2][1] + rises(&shape, down, INSIDE, 0.0),
        deep,
    ]);
    let free = phase(t, OUT, 0.58);
    let goal = [rest.x, rest.y + y, z];
    let [x, y, z] = std::array::from_fn(|i| mix(stood[i], goal[i], free));
    let scale = mix(INSIDE * pose.scale, scale, free);
    let pose = Pose { z, scale, opacity: open.taken, ..Pose::at((x, y), turned(turn)) };
    game_piece(app, p, u, game, pose);
    game_shade(app, p, u, game, pose.x, turn, phase(t, 0.7, 1.0));
}

/// Darkens the shelf right under a piece at `x`, and so far behind the middle or before it, that is turned by `yaw` degrees. `lift` is how far it
/// is off the shelf, from 0 to 1.
pub fn shade(
    p: &mut Painter,
    u: f32,
    (x, z): (f32, f32),
    (yaw, lift): (f32, f32),
    size: (f32, f32, f32),
    strength: f32,
) {
    let top = corner(p, u).1;
    p.contact(camera(p, u), [x, SHELF + top, z], (yaw.to_radians(), lift), size, strength);
}

/// The shadow of a tipped piece is softer, because less of it touches the shelf.
fn game_shade(
    app: &App,
    p: &mut Painter,
    u: f32,
    index: usize,
    x: f32,
    turn: [f32; 3],
    strength: f32,
) {
    let kind = die(&app.games[index].system);
    let [.., right, left] = Shell::of(kind).corners;
    let round = if kind.is_disc() { 6.0 } else { right.abs().min(left.abs()) };
    let size = game_foot(app, index).1;
    let lift = turn[0].to_radians().sin().abs();
    shade(p, u, (x, 0.0), (turn[1], lift), (size.0.max(30.0), size.1, round), strength);
}

/// The ground under the large folder shows it upside down where that is water, and the folder mirrors
/// the wallpaper. `x` is where it stands, if only one does.
fn mirrored(app: &App, p: &mut Painter, u: f32, x: Option<f32>, much: f32) {
    if app.eases.lite {
        return;
    }
    let water = app.prefs.wallpaper == Wallpaper::Waves;
    let mirror = if water { 0.45 * much } else { 0.0 };
    let floor = SHELF + corner(p, u).1;
    let span = x.map_or([0.0, p.size.0 / u], |x| [x - BESIDE, x + BESIDE]);
    p.ground = Some(Ground { floor, scale: u, mirror, shade: [0.0, 0.0, 1.0], span });
}

fn folder_shade(p: &mut Painter, u: f32, x: f32, turn: [f32; 3], strength: f32) {
    let lift = turn[0].to_radians().sin().abs();
    shade(p, u, (x, 0.0), (turn[1], lift.max(0.35)), (262.0, 48.0, 40.0), 0.62 * strength);
}

/// Where the light of the slot is while a machine takes the game, `t` seconds after the press.
pub(crate) fn slot_time(t: f32) -> f32 {
    1.0 - 0.8 * ((LONG - t) / 0.72).min(1.25)
}

/// The slot at the hinge lights up while a game goes in. Drawn along one edge of each screen.
pub fn slot(p: &mut Painter, u: f32, t: f32, bottom: bool) {
    let (w, h) = p.size;
    let edge = if bottom { h } else { 0.0 };
    let width = 239.0 * u;
    let [strength, wide, tall] = track(
        t,
        &[
            (0.46, [0.0, 0.4, 0.12], Ease::Out),
            (0.69, [0.57, 1.0, 0.52], Ease::Both),
            (0.88, [0.35, 1.0, 0.48], Ease::In),
            (0.955, [1.0, 1.14, 1.0], Ease::Out),
            (1.0, [0.56, 1.18, 0.64], Ease::Out),
        ],
    );
    let (rw, rh) = (width * wide, 44.0 * u * tall);
    let glow = crate::geometry::Rect::new((w - rw) / 2.0, edge - rh / 2.0, rw, rh);
    p.soft(glow, rh / 2.0, 26.0 * u * tall.max(0.2), Color::hex(0x7ff5e2).alpha(0.75 * strength));
    let [grow, shown] = track(
        t,
        &[
            (0.18, [0.25, 0.0], Ease::Out),
            (0.42, [1.0, 1.0], Ease::Out),
            (1.0, [1.0, 1.0], Ease::Out),
        ],
    );
    let lip = crate::geometry::Rect::new(
        (w - width * grow) / 2.0,
        edge - 5.0 * u,
        width * grow,
        10.0 * u,
    );
    p.fill(lip, 4.0 * u, Color::hex(0x12232c).alpha(0.92 * shown));
    let line = if bottom { lip.y } else { lip.y + lip.h - 1.4 * u };
    let beam = crate::geometry::Rect::new(lip.x + 5.0 * u, line, lip.w - 10.0 * u, 1.4 * u);
    p.fill(beam, 0.7 * u, Color::hex(0xbdfff4).alpha(shown * mix(0.35, 1.0, strength)));
}

impl App {
    /// How worn a game is, from 0 to 1.
    fn wear_of(&self, index: usize) -> f32 {
        if !self.prefs.wear {
            return 0.0;
        }
        let id = &self.games[index].id;
        let own = self.prefs.play_seconds.get(id).copied().unwrap_or(0);
        let hours = own as f32 / 3600.0;
        (hours / 60.0).min(1.0).sqrt()
    }

    /// The color of what the upper screen shows. It changes slowly, like the light in a room.
    pub(crate) fn mood(&mut self, now: f64) -> Color {
        let goal = match self.piece {
            Piece::Game(index) if index < self.games.len() => {
                self.front_art(index).map(|image| image.inks[0])
            }
            _ => None,
        };
        let goal = goal.unwrap_or_else(|| self.shade(now));
        let (since, color) = self.mood;
        let step = 1.0 - (-(now - since).max(0.0) * 5.0).exp() as f32;
        let own = if since == 0.0 { goal } else { color.mix(goal, step) };
        self.mood = (now, own);
        own
    }

    fn front_art(&mut self, index: usize) -> Option<Arc<Image>> {
        let game = &self.games[index];
        if self.prints_round(index) || game.media_image.is_some() {
            self.label_art(index, true)
        } else {
            self.cover(index, true)
        }
    }

    /// The picture on a game. The small one stands in until the large one is there.
    fn game_art(&mut self, index: usize, small: bool) -> Option<Arc<Image>> {
        let large = if small { None } else { self.front_art(index) };
        large.or_else(|| self.small_art(index))
    }

    /// The picture on a game in the current slot. If the large one has to wait for a frame with time
    /// to send it, the small one from the atlas stands in, not nothing.
    fn cover_of(&mut self, p: &mut Painter, index: usize, cell: bool) -> Option<Cover> {
        let art = self.game_art(index, cell);
        let waits = !cell && art.as_ref().is_some_and(|image| !p.takes(p.game_slot, image));
        let art = if waits { self.small_art(index) } else { art };
        Cover::of(p, art, self.small_key(index), cell || waits)
    }

    pub(crate) fn small_key(&self, index: usize) -> String {
        let game = &self.games[index];
        let own = self.prints_round(index)
            || (game.media_image.is_some() && self.cover_uri(index).is_none());
        format!("small:{}{}", if own { "label:" } else { "" }, game.id)
    }

    pub(crate) fn small_art(&mut self, index: usize) -> Option<Arc<Image>> {
        let game = &self.games[index];
        if self.prints_round(index) || game.media_image.is_some() {
            self.label_art(index, false)
        } else {
            self.cover(index, false)
        }
    }

    /// Gets the pictures that the next press may need, so no game shows up blank.
    fn fetch_ahead(&mut self) {
        let near = match self.view {
            View::Tab(Tab::Home) => [Some(self.selected), None],
            View::Tab(Tab::Collection) => [self.selected.checked_sub(1), Some(self.selected + 1)],
            _ => return,
        };
        for place in near.into_iter().flatten() {
            if let Some(index) = self.shown.get(place) {
                self.front_art(*index);
            }
        }
    }

    /// The games or apps in a folder, without a list.
    pub(crate) fn folder_cart_iter(&self, index: usize) -> impl Iterator<Item = Cart> + '_ {
        let quick = index == quick::LAST;
        let apps = matches!(self.filters.get(index), Some(Filter::Media | Filter::Android));
        let cart = if apps { Cart::App } else { Cart::Game };
        let one = quick.then(|| self.quick_game()).flatten().map(Cart::Game);
        let rest = self
            .closed
            .get(index)
            .filter(|_| !quick)
            .into_iter()
            .flat_map(move |folder| folder.inside.iter().copied().map(cart));
        one.into_iter().chain(rest)
    }

    /// Up to three games or apps in a folder.
    pub(crate) fn folder_carts(&self, index: usize) -> Vec<Cart> {
        self.folder_cart_iter(index).collect()
    }
}

#[cfg(test)]
mod tests {
    use cartigan_core::game::Game;

    use super::*;
    use crate::app::{AppEntry, Button};
    use crate::prefs::{Prefs, Ritual};
    use crate::text::Fonts;

    #[test]
    fn one_line_titles_keep_their_size_and_text() {
        use crate::text::Weight;
        let mut fonts = Fonts::new(None);
        let titles = [
            "Tetris",
            "  Pokémon   Mystery Dungeon: Explorers of Sky ",
            "The Legend of Zelda: Phantom Hourglass",
            "Professor Layton and the Unwound Future",
            "Yoshi Touch & Go AVATAR Toaster WAVE",
            "ポケットモンスター ハートゴールド",
            "Supercalifragilisticexpialidocious",
            "",
        ];
        for lead in [10.0, 42.0, f32::INFINITY] {
            fonts.lead = lead;
            for initial in [15.0_f32, 21.0, 50.0] {
                for room in [0.0, 8.0, 37.0, 80.0, 126.0, 180.0, 260.0, 2000.0] {
                    for title in titles {
                        let mut px = initial;
                        let mut expected = title.split_whitespace().collect::<Vec<_>>().join(" ");
                        if fonts.width_in(Weight::of(px), px, &expected) > room {
                            px *= 0.8;
                        }
                        let weight = Weight::of(px);
                        if fonts.width_in(weight, px, &expected) > room {
                            while !expected.is_empty()
                                && fonts.width_in(weight, px, &format!("{}…", expected.trim_end()))
                                    > room
                            {
                                expected.pop();
                            }
                            expected = format!("{}…", expected.trim_end());
                        }
                        assert_eq!(
                            one_line_title(&fonts, initial, title, room),
                            (px, expected),
                            "{title}, {initial}, {room}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn apps_open_their_folder() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.prefs.reduced_motion = false;
        let video = AppEntry {
            package: "org.example.video".into(),
            label: "Video".into(),
            media: true,
            category: -1,
            built_in: false,
        };
        app.set_games(vec![Game::default()], 0.0);
        app.set_apps(vec![video], 0.0);
        app.filter = app.place_of(&Filter::Media);
        app.show(1.0);
        assert_eq!(app.lids[0].at(2.0), 0.0);
        // Open and shut, and shut again before it is open.
        app.open_folder(2.0);
        let half = app.lids[0].at(2.1);
        assert!(half > 0.1 && half < 0.95, "{half}");
        app.view = View::Tab(Tab::Home);
        app.show(2.1);
        assert!((app.lids[0].at(2.1) - half).abs() < 1e-4);
        assert_eq!(app.lids[0].at(3.0), 0.0);
        app.prefs.reduced_motion = true;
        app.open_folder(3.0);
        assert_eq!(app.lids[0].at(3.0), 1.0);
        // The front leans no further than when the first game leaves.
        let open = ajar(Open::default(), 1.0);
        assert!(open.pocket < WIDE_OPEN && open.taken == 0.0);
        assert_eq!(ajar(open, 0.0).inserts, open.inserts);
    }

    #[test]
    fn whoever_turns_back_halfway_sees_no_jump() {
        let mut p = Painter::new(Fonts::new(None));
        for (way, back) in [(0.02, 0.1), (0.1, 0.05), (0.2, 0.2), (0.36, 0.3)] {
            let mut app = App::new(Prefs::default(), Fonts::new(None));
            app.prefs.reduced_motion = false;
            app.prefs.quick_resume = false;
            let game = |id: &str| Game { id: id.into(), title: id.into(), ..Game::default() };
            app.set_games(["a", "b", "c"].map(game).into(), 0.0);
            // Where every part of the folder is, how it is turned, and how much of it is there.
            let mut parts = |app: &mut App, now: f64| {
                p.begin(1920.0, 1080.0);
                app.draw(crate::app::Screen::Upper, &mut p, now);
                let all = p.bodies.iter().filter(|body| body.form[2] == crate::paint::FOLD);
                all.map(|body| (body.rows.concat(), body.color[3])).collect::<Vec<_>>()
            };
            let mut same = |app: &mut App, now: f64, turn: fn(&mut App, f64)| {
                let old = parts(app, now);
                turn(app, now);
                let new = parts(app, now);
                assert_eq!(old.len(), new.len(), "{way} {back}");
                for ((old, a), (new, b)) in old.iter().zip(&new) {
                    let far = old.iter().zip(new).map(|(old, new)| (old - new).abs());
                    let far = far.fold(0.0, f32::max);
                    assert!(far < 0.05 && (a - b).abs() < 0.01, "{way} {back}: {far} {a} {b}");
                }
                !new.is_empty()
            };
            assert_eq!(app.piece, Piece::Folder(0));
            app.open_folder(5.0);
            assert!(matches!(app.piece, Piece::Game(_)));
            assert!(same(&mut app, 5.0 + way, |app, now| app.close_folder(now)) || way > 0.3);
            assert_eq!(app.piece, Piece::Folder(0));
            same(&mut app, 5.0 + way + back, |app, now| app.open_folder(now));
            // Later it opens from the start again.
            app.close_folder(9.0);
            assert_eq!(app.changed, 9.0);
        }
    }

    #[test]
    fn a_game_that_is_taken_back_turns_around_where_it_is() {
        let mut p = Painter::new(Fonts::new(None));
        for system in ["SNES", "PS2", "GBA"] {
            for ritual in [Ritual::Full, Ritual::Quick] {
                for way in [0.05, 0.5, 1.0, 1.6] {
                    let mut app = App::new(Prefs::default(), Fonts::new(None));
                    (app.prefs.reduced_motion, app.prefs.quick_resume) = (false, false);
                    (app.prefs.ritual, app.apps_ready) = (ritual, true);
                    let game = |id: &str| Game {
                        id: id.into(),
                        title: id.into(),
                        system: system.into(),
                        ..Game::default()
                    };
                    app.set_games(["a", "b", "c"].map(game).into(), 0.0);
                    app.open_folder(1.0);
                    let mut far = |app: &mut App, from: f64, turn: fn(&mut App, f64), to: f64| {
                        let mut parts = |app: &mut App, now: f64| {
                            p.begin(1920.0, 1080.0);
                            app.draw(crate::app::Screen::Upper, &mut p, now);
                            let all = p.bodies.iter().map(|body| body.rows.concat());
                            all.collect::<Vec<_>>()
                        };
                        let old = parts(app, from);
                        turn(app, from);
                        let new = parts(app, to);
                        assert_eq!(old.len(), new.len(), "{system} {way}");
                        let pairs = old.iter().flatten().zip(new.iter().flatten());
                        pairs.map(|(old, new)| (old - new).abs()).fold(0.0, f32::max)
                    };
                    let back = |app: &mut App, now: f64| app.button(Button::B, now);
                    let start = |app: &mut App, now: f64| app.button(Button::A, now);
                    let nothing = |_: &mut App, _: f64| {};
                    app.button(Button::A, 5.0);
                    assert!(matches!(app.view, View::Ritual { .. }));
                    let now = 5.0 + way;
                    if !matches!(app.view, View::Ritual { .. })
                        || ritual == Ritual::Quick && way > 0.6
                    {
                        continue;
                    }
                    let much = far(&mut app, now, back, now);
                    assert!(much < 0.05, "{system} {ritual:?} {way}: {much}");
                    assert_eq!(app.view, View::Tab(Tab::Collection));
                    // Once more in, and out again.
                    let much = far(&mut app, now + 0.1, start, now + 0.1);
                    assert!(much < 0.05, "{system} {ritual:?} {way}, again: {much}");
                    assert!(matches!(app.view, View::Ritual { .. }));
                    let much = far(&mut app, now + 0.2, back, now + 0.2);
                    assert!(much < 0.05, "{system} {ritual:?} {way}, back: {much}");
                    // It comes to rest where it stands on its page.
                    let end = app.rewind.unwrap().end;
                    let much = far(&mut app, end - 0.0005, nothing, end + 0.0005);
                    assert!(much < 0.1, "{system} {ritual:?} {way}, end: {much}");
                }
            }
        }
    }

    #[test]
    fn a_folder_comes_to_rest_without_a_jump() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.prefs.motion = Motion::Sway;
        app.prefs.reduced_motion = false;
        let at = |app: &App, since: f64| {
            let open = rocks(app, since);
            [open.pocket, open.inserts[0][1], open.inserts[1][1], open.inserts[2][1]]
        };
        assert_eq!([-1.0, 0.0, 0.9, 5.0].map(|since| at(&app, since)), [[0.0; 4]; 4]);
        let mut most = 0.0_f32;
        for step in 0..240 {
            let [old, new] = [step, step + 1].map(|step| at(&app, f64::from(step) / 240.0));
            assert!(new[0] >= 0.0, "its front never goes into the games");
            assert!(old.iter().zip(new).all(|(old, new)| (old - new).abs() < 0.9), "{step}");
            most = most.max(new[0]);
        }
        assert!((3.0..12.0).contains(&most), "{most}");
        app.prefs.reduced_motion = true;
        assert_eq!(at(&app, 0.1), [0.0; 4]);
    }

    #[test]
    fn a_track_starts_and_ends_at_its_stops() {
        let stops = [(0.2, [1.0], Ease::In), (0.6, [3.0], Ease::Out), (1.0, [2.0], Ease::Out)];
        assert_eq!([0.0, 0.6, 1.0, 2.0].map(|t| track(t, &stops)[0]), [1.0, 3.0, 2.0, 2.0]);
    }

    #[test]
    fn everything_on_a_shell_lies_within_it() {
        let inside = |[x, y, w, h]: [f32; 4], [_, _, wide, tall]: [f32; 4]| {
            x >= 0.0 && y >= 0.0 && x + w <= wide && y + h <= tall
        };
        let apart = |a: [f32; 4], b: [f32; 4]| {
            a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1]
        };
        for system in cartigan_core::systems::names() {
            let kind = die(system);
            let shell = Shell::of(kind);
            assert_eq!(shell.body[1] + shell.body[3], 235.0, "{kind:?} stands on the same line");
            assert!(inside(shell.label, shell.body), "{kind:?}");
            if let Some(inlay) = shell.inlay {
                assert!(inside(inlay, shell.body), "{kind:?}");
                assert!(apart(inlay, shell.label), "{kind:?}");
            }
            let [_, _, wide, tall] = shell.label;
            assert!(2.0 * shell.round <= wide.min(tall), "{kind:?} has a label of that shape");
            match shell.ribs {
                Ribs::None => {}
                Ribs::Contacts(place) => assert!(inside(place, shell.body), "{kind:?}"),
                Ribs::Front(place) | Ribs::Pair(place) => {
                    assert!(inside(place, shell.body), "{kind:?}");
                    assert!(apart(place, shell.label), "{kind:?}");
                }
            }
        }
    }

    #[test]
    fn nothing_on_the_shelf_vanishes_while_it_can_be_seen() {
        // Half of a folder on its way out, which leans.
        const FOLDER: f32 = 165.0;
        let fonts = crate::text::Fonts::new(None);
        for size in
            [(2400.0, 1080.0), (1280.0, 960.0), (1240.0, 1080.0), (720.0, 720.0), (1812.0, 2176.0)]
        {
            let mut app = App::new(crate::prefs::Prefs::default(), fonts.clone());
            app.stand_alone(Some(size));
            let mut p = Painter::new(fonts.clone());
            p.begin(size.0, size.1);
            p.stage = app.stand().expect("a stage").0;
            let u = crate::layout::upper(&app);
            let road = Road::new(&app, &p, u);
            let middle = p.stage.center().0 / u;
            for side in [-1.0, 1.0] {
                let last = road.along(Pose::at((middle, 0.0), Mat4::IDENTITY), side * 0.99);
                let out = last.x + FOLDER < 0.0 || last.x - FOLDER > size.0 / u;
                assert!(out || last.opacity < 0.01, "{size:?}, {side}: {}", last.x);
                // It starts from its place without a jump.
                let first = road.along(Pose::at((middle, 0.0), Mat4::IDENTITY), side * 0.001);
                assert!((first.x - middle).abs() < 2.0 && first.opacity > 0.99, "{size:?}");
            }
        }
    }
}

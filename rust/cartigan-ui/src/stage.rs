//! The objects on the upper screen: R370's box of games, and its cartridges and discs.

use std::sync::Arc;

use crate::app::{App, EJECT, Filter, RITUAL_FULL, Tab, View};
use crate::art::Image;
use crate::geometry::Mat4;
use crate::home;
use crate::media::{Die, die, finish, short_name, sign, strip};
use crate::paint::{Camera, GAME_SLOT, LAYER_PICTURE, Object, Paint, Painter, REVERSE_SLOT};
use crate::prefs::Motion;
use crate::profile;
use crate::sheets;
use crate::skin::{Plane, Shape};
use crate::skin_data::{BRAND, FOLIO, POCKET_ALL, POCKET_THREE};
use crate::theme::Color;
use crate::tween::{ease_in_out, ease_out, mix, phase};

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
/// Where the middle of the box and of a game stand.
const BOX: (f32, f32) = (350.45, 160.8);
const GAME: (f32, f32) = (350.45, 160.7);
/// How far a game travels to disappear behind the edge at the hinge.
const TRAVEL: f32 = 362.0;
/// How far a paused game is still in the slot.
const SEATED: f32 = 168.0;
/// Seconds for the pieces to change places.
const TO_GAME: f64 = 0.39;
const TO_BOX: f64 = 0.335;
const NEXT_GAME: f64 = 0.36;
const NEXT_BOX: f64 = 0.24;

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
fn turned([x, y, z]: [f32; 3]) -> Mat4 {
    Mat4::rotate_x(x.to_radians()) * Mat4::rotate_y(y.to_radians()) * Mat4::rotate_z(z.to_radians())
}

/// There and back in `period` seconds.
pub fn swing(now: f64, period: f64) -> f32 {
    let t = (now / period).rem_euclid(1.0) as f32 * 2.0;
    ease_in_out(if t < 1.0 { t } else { 2.0 - t })
}

/// How the pieces stand and sway while nothing happens.
fn idle(app: &App, folder: bool, now: f64) -> [f32; 3] {
    let still = app.prefs.reduced_motion || app.prefs.motion == Motion::Still;
    let t = if still { 0.18 } else { swing(now, if folder { 15.0 } else { 14.4 }) };
    let [mut x, mut y, z] = if folder {
        [mix(-12.0, -7.0, t), mix(-31.0, 31.0, t), mix(-2.0, 2.0, t)]
    } else {
        [mix(-7.0, 5.0, t), mix(-24.0, 24.0, t), mix(-1.8, 1.8, t)]
    };
    if app.prefs.motion == Motion::Turn && !still {
        y = (now / 12.0).rem_euclid(1.0) as f32 * 360.0;
    }
    x -= app.pitch.at(now).to_degrees();
    y += app.yaw.at(now).to_degrees();
    [x, y, z]
}

/// How high a piece floats, from 0 at the top to 1 near the ground.
pub fn float(app: &App, now: f64) -> f32 {
    if app.prefs.reduced_motion || app.prefs.motion == Motion::Still {
        return 0.5;
    }
    swing(now, 4.8)
}

pub fn camera(p: &Painter, u: f32) -> Camera {
    let (left, top) = corner(p, u);
    Camera { x: left + 350.5, y: top + 151.7, distance: 945.6, scale: u }
}

/// Where R370's page starts on a screen of another shape, in its units.
pub fn corner(p: &Painter, u: f32) -> (f32, f32) {
    ((p.size.0 / u - WIDTH) / 2.0, (p.size.1 / u - HEIGHT) / 2.0)
}

/// Pose of a piece: where its middle is, how it is turned, and how large it is.
#[derive(Clone, Copy)]
struct Pose {
    x: f32,
    y: f32,
    z: f32,
    turn: Mat4,
    scale: f32,
    opacity: f32,
}

impl Pose {
    fn at((x, y): (f32, f32), turn: Mat4) -> Self {
        Self { x, y, z: 0.0, turn, scale: 1.0, opacity: 1.0 }
    }
    /// Takes a piece from its own units to the screen.
    fn matrix(&self, shape: &Shape) -> Mat4 {
        let [ox, oy] = shape.origin;
        Mat4::translate(self.x, self.y, self.z)
            * self.turn
            * Mat4::scale(self.scale)
            * Mat4::translate(-ox, -oy, 0.0)
    }
}

/// A part of a surface that has a size of its own, so prints keep their shape on parts that R370
/// stretched. Returns the matrix and the size.
fn patch(plane: &Plane, [x, y, w, h]: [f32; 4]) -> (Mat4, (f32, f32)) {
    let (sx, sy) = (plane.at[0].abs(), plane.at[5].abs());
    let mut shrink = Mat4::IDENTITY;
    (shrink.0[0], shrink.0[5]) = (1.0 / sx, 1.0 / sy);
    (plane.matrix() * Mat4::translate(x, y, 0.0) * shrink, (w * sx, h * sy))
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

fn game_piece(app: &mut App, p: &mut Painter, u: f32, index: usize, pose: Pose, shine: f32) {
    let camera = camera(p, u);
    any_game(app, p, camera, index, pose, shine, false);
}

/// Scale and place for a game on the lower screen that fits into a square of `size` pixels.
fn fitted(app: &App, index: usize, (x, y): (f32, f32), size: f32) -> (Camera, (f32, f32)) {
    let (w, h) = die(&app.games[index].system).shape().size;
    let scale = size / w.max(h);
    let at = (x / scale, y / scale);
    (Camera { x: at.0, y: at.1, distance: 945.6, scale }, at)
}

/// A game on the lower screen, as large as `size` pixels.
pub fn large_game(
    app: &mut App,
    p: &mut Painter,
    index: usize,
    place: (f32, f32),
    size: f32,
    turn: [f32; 3],
    opacity: f32,
) {
    let (camera, at) = fitted(app, index, place, size);
    let pose = Pose { opacity, ..Pose::at(at, turned(turn)) };
    any_game(app, p, camera, index, pose, -1.0, false);
}

/// The same with a small picture, so there can be many.
pub fn small_game(
    app: &mut App,
    p: &mut Painter,
    index: usize,
    place: (f32, f32),
    size: f32,
    turn: [f32; 3],
    opacity: f32,
) {
    let (camera, at) = fitted(app, index, place, size);
    let pose = Pose { opacity, ..Pose::at(at, turned(turn)) };
    any_game(app, p, camera, index, pose, -1.0, true);
}

fn any_game(
    app: &mut App,
    p: &mut Painter,
    camera: Camera,
    index: usize,
    pose: Pose,
    shine: f32,
    small: bool,
) {
    if pose.opacity <= 0.003 {
        return;
    }
    let system = app.games[index].system.clone();
    let kind = die(&system);
    let shape = kind.shape();
    let key = small.then(|| app.small_key(index));
    let cover = if small { app.small_art(index) } else { app.front_art(index) };
    let panel = app.theme().panel;
    let at = pose.matrix(shape);
    let mut object = p.object(camera);
    object.opacity = pose.opacity;
    // A dark shell needs more light to show a color.
    let light = if matches!(kind, Die::Switch | Die::Advance | Die::Ds) { 2.4 } else { 1.0 };
    let shell = finish(app.finish_of(index))
        .map(|Color([r, g, b, a])| Color([r * light, g * light, b * light, a]));
    let mut rim = false;
    for plane in shape.planes {
        let Some(picture) = plane.picture else { continue };
        object.shade = shell.unwrap_or(Color::WHITE);
        // A slice through the middle. It closes the shell where its front meets the walls.
        if plane.name == "ld-rim" {
            let at = at * plane.matrix();
            p.plane(&mut object, &at, plane.size, false, Paint::Core(picture), Color::WHITE);
            continue;
        }
        if kind.is_disc() && plane.name == "pack-edge" {
            // One of its flat pieces has the colors for the whole rim.
            if !std::mem::replace(&mut rim, true) {
                let front = at * shape.planes[0].matrix();
                let depth = 2.0 * shape.planes[0].at[14];
                p.disc(&mut object, &front, shape.planes[0].size, depth, picture);
            }
            continue;
        }
        let paint = Paint::Skin(picture);
        let depth = p.plane(
            &mut object,
            &(at * plane.matrix()),
            plane.size,
            plane.cull,
            paint,
            Color::WHITE,
        );
        object.shade = Color::WHITE;
        object.over = Some(depth);
        match plane.name {
            "ld-cart" => {
                let cover = cover.as_ref().map(|image| (image, key.as_deref()));
                label(p, &mut object, at, plane, shape, &system, cover, panel, shine)
            }
            "ld-reverse" if app.view == View::Inspect && !kind.is_disc() => {
                reverse(app, p, &mut object, at, plane, index)
            }
            _ => {}
        }
        object.over = None;
    }
    p.finish(object);
}

/// The print on the front.
#[allow(clippy::too_many_arguments)]
fn label(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    plane: &Plane,
    shape: &Shape,
    system: &str,
    cover: Option<(&Arc<Image>, Option<&str>)>,
    panel: Color,
    shine: f32,
) {
    let Some(print) = shape.label else { return };
    let raise = |by: f32| Mat4::translate(0.0, 0.0, by);
    let round = if die(system) == Die::Disc { print.cover[2] / 2.0 } else { 0.0 };
    let (place, size) = patch(plane, print.cover);
    p.plane(
        object,
        &(at * place * raise(0.1)),
        size,
        true,
        Paint::Fill(panel, panel, round),
        panel,
    );
    if let Some((image, Some(key))) = cover {
        // A small one from the atlas.
        let (x, y, w, h) =
            if round > 0.0 { (0.0, 0.0, size.0, size.1) } else { contain(image, size) };
        if let Some(paint) = p.art_paint(key, Some(image), w / h, round) {
            let spot = at * place * Mat4::translate(x, y, 0.2);
            p.plane(object, &spot, (w, h), true, paint, Color::WHITE);
        }
    } else if let Some((image, None)) = cover {
        p.picture(GAME_SLOT, Some(image));
        let layer = LAYER_PICTURE + GAME_SLOT;
        if round > 0.0 {
            let paint = Paint::Raw { layer, uv: fill(image, size.0 / size.1), radius: round };
            p.plane(object, &(at * place * raise(0.2)), size, true, paint, Color::WHITE);
            // The hole, with the clear ring around it.
            for (half, color) in [(27.0, Color::hex(0xe6edf4)), (13.0, Color::hex(0x5c7183))] {
                let (x, y) = (size.0 / 2.0 - half, size.1 / 2.0 - half);
                let spot = at * place * Mat4::translate(x, y, 0.25);
                let paint = Paint::Fill(color, color.mix(Color::WHITE, 0.4), half);
                p.plane(object, &spot, (2.0 * half, 2.0 * half), true, paint, color);
            }
        } else {
            let (x, y, w, h) = contain(image, size);
            let paint = Paint::Slot(GAME_SLOT, 0.0);
            let spot = at * place * Mat4::translate(x, y, 0.2);
            p.plane(object, &spot, (w, h), true, paint, Color::WHITE);
        }
    }
    if print.strip > 0.0 {
        let [x, y, w, _] = print.area;
        let (place, (w, h)) = patch(plane, [x, y, w, print.strip]);
        let [left, right, icon, ink] = strip(system);
        let paint = Paint::Fill(left, right, 0.0);
        p.plane(object, &(at * place * raise(0.2)), (w, h), true, paint, left);
        let px = (h * 0.54).min(w * 0.095);
        let name = short_name(system).to_uppercase();
        let side = px * 1.25;
        let name = p.fonts.fit(px, &name, w - side - px * 1.2);
        let long = p.fonts.width(px, &name);
        let left = (w - long - side - px * 0.36) / 2.0;
        let spot = at * place * Mat4::translate(left, (h - side) / 2.0, 0.3);
        p.plane(object, &spot, (side, side), true, Paint::Ink(sign(system).0.picture), icon);
        let text = left + side + px * 0.36;
        p.plane_text(object, &(at * place * raise(0.3)), px, text, h / 2.0 + px * 0.35, ink, &name);
    }
    let (place, size) = patch(plane, print.area);
    p.plane(object, &(at * place * raise(0.4)), size, true, Paint::Skin(print.gloss), Color::WHITE);
    // A reflection runs over the print once in a while.
    if (-0.2..1.0).contains(&shine) && round == 0.0 {
        let (w, h) = size;
        for (from, to, start, end) in [(0.0, 0.24, 0.0, 0.14), (0.24, 0.0, 0.14, 0.22)] {
            let (a, b) = (((shine + start) * w).clamp(0.0, w), ((shine + end) * w).clamp(0.0, w));
            if b > a {
                let paint = Paint::Fill(Color::WHITE.alpha(from), Color::WHITE.alpha(to), 0.0);
                let spot = at * place * Mat4::translate(a, 0.0, 0.5);
                p.plane(object, &spot, (b - a, h), true, paint, Color::WHITE);
            }
        }
    }
}

/// The back of the box, printed on the back of the game.
fn reverse(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    plane: &Plane,
    index: usize,
) {
    let Some(print) = die(&app.games[index].system).shape().label else { return };
    let back = app.back_cover(index);
    let Some(image) = back else { return };
    p.picture(REVERSE_SLOT, Some(&image));
    let (place, size) = patch(plane, print.area);
    let layer = LAYER_PICTURE + REVERSE_SLOT;
    let round = if print.strip > 0.0 { 4.0 } else { size.0 / 2.0 };
    let (x, y, w, h) =
        if print.strip > 0.0 { contain(&image, size) } else { (0.0, 0.0, size.0, size.1) };
    let uv = if print.strip > 0.0 { [0.0, 0.0, 1.0, 1.0] } else { fill(&image, w / h) };
    let paint = Paint::Raw { layer, uv, radius: round };
    let spot = at * place * Mat4::translate(x, y, 0.3);
    p.plane(object, &spot, (w, h), true, paint, Color::WHITE);
}

/// Every game in the box is made of this many planes, and its cover comes last.
const INSERT: usize = 5;

/// How the box deviates from its resting state.
#[derive(Clone, Copy, Default)]
struct Open {
    /// Degrees that the front leans out.
    pocket: f32,
    /// Shift in units and turn in degrees of the left, right and middle game.
    inserts: [[f32; 3]; 3],
    /// The middle game left the box.
    taken: f32,
}

fn folder_piece(
    app: &mut App,
    p: &mut Painter,
    u: f32,
    index: usize,
    pose: Pose,
    tint: Color,
    open: Open,
) {
    // A folder that leaves can be gone from the list already.
    if pose.opacity <= 0.003 || index >= app.filters.len() {
        return;
    }
    let covers = app.folder_art(index);
    // The middle game is the first one, and a pair uses the middle and the right.
    let order =
        if covers.len() > 2 { [Some(1), Some(2), Some(0)] } else { [None, Some(1), Some(0)] };
    let at = pose.matrix(&FOLIO);
    let mut object = p.object(camera(p, u));
    object.opacity = pose.opacity;
    let ends: Vec<usize> = (0..FOLIO.planes.len())
        .filter(|i| FOLIO.planes[*i].picture.is_none() && FOLIO.planes[*i].cull)
        .collect();
    let front = FOLIO.planes.iter().position(|plane| plane.name == "pocket").unwrap_or(usize::MAX);
    let hinge = {
        let (y, z) = (FOLIO.size.1, 51.0);
        Mat4::translate(0.0, y, z)
            * Mat4::rotate_x(-open.pocket.to_radians())
            * Mat4::translate(0.0, -y, -z)
    };
    let sign = home::emblem(&app.filters[index]).0;
    // Like in R370, all games and the 3DS wear Cartigan's own mark.
    let sign = if *sign == POCKET_ALL || *sign == POCKET_THREE { &BRAND } else { sign };
    let mut print = None;
    for (number, plane) in FOLIO.planes.iter().enumerate() {
        let insert = ends.iter().position(|end| (0..INSERT).contains(&(end.wrapping_sub(number))));
        let mut own = plane.matrix();
        let mut cover = None;
        object.opacity = pose.opacity;
        object.late = false;
        if let Some(insert) = insert {
            let Some(image) = order[insert].and_then(|place| covers.get(place)) else { continue };
            let [x, y, turn] = open.inserts[insert];
            // They turn around their middle in the box.
            let middle = [82.0, 210.0, 146.0][insert];
            own = Mat4::translate(middle + x, 70.0 + y, 0.0)
                * Mat4::rotate_z(turn.to_radians())
                * Mat4::translate(-middle, -70.0, 0.0)
                * own;
            cover = image.as_ref();
            if insert == 2 {
                object.opacity *= 1.0 - open.taken;
                object.late = open.taken > 0.0;
            }
        } else if number >= front {
            own = hinge * own;
        }
        // The front stands for the whole part.
        // The lid's own light and slot lie behind its front.
        if matches!(plane.name, "mould-back" | "cover-back" | "i") {
            continue;
        }
        if let (Some(front), Some(mould)) = (plane.picture, &plane.mould) {
            let back = FOLIO.planes[number..]
                .iter()
                .find(|other| other.name == "mould-back" && other.size == plane.size);
            let back = back.and_then(|plane| plane.picture).unwrap_or(front);
            p.solid(&mut object, &(at * own), plane.size, (front, back), mould, tint);
        } else if let Some(picture) = plane.picture {
            let skin = Paint::Skin(picture);
            let depth = p.plane(&mut object, &(at * own), plane.size, plane.cull, skin, tint);
            // The front of a game, which its cover is printed on.
            if insert.is_some() && plane.name == "span" && plane.at[0] > 0.0 {
                print = Some(depth);
            }
        } else if let (Some(insert), Some(image)) = (insert, cover) {
            p.picture(insert, Some(image));
            let (x, _, w, h) = contain(image, plane.size);
            let spot = at * own * Mat4::translate(x, 0.0, 0.8);
            object.over = print;
            p.plane(&mut object, &spot, (w, h), true, Paint::Slot(insert, 0.0), Color::WHITE);
            object.over = None;
        } else if insert.is_none() {
            let ink = Paint::Ink(sign.picture);
            p.plane(&mut object, &(at * own), plane.size, false, ink, Color::WHITE);
        }
    }
    p.finish(object);
}

/// Everything about the pieces that the page around them follows.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    /// How visible the caption is, and how far it still has to go, in units.
    pub caption: (f32, f32, f32),
    /// Size and strength of the rings on the ground.
    pub ground: (f32, f32),
    /// Progress of the insertion.
    pub insert: Option<f32>,
}

/// Adds the pieces to the upper screen.
pub fn build(app: &mut App, p: &mut Painter, u: f32, now: f64) -> Scene {
    let rise = float(app, now);
    let (left, top) = corner(p, u);
    let place = |(x, y): (f32, f32)| (x + left, y + top);
    let ground = (mix(0.8, 1.0, rise), mix(0.62, 1.0, rise));
    let mut scene = Scene { caption: (1.0, 0.0, 0.0), ground, insert: None };
    let game_at = (GAME.0, GAME.1 + 237.0 * 0.031 * rise);
    // The reflection crosses the print twice per turn.
    let lap = (now / 14.4).rem_euclid(1.0) as f32;
    let lap = if lap > 0.5 { 1.0 - lap } else { lap };
    let shine = if app.prefs.reduced_motion { -1.0 } else { mix(-0.3, 1.1, (lap - 0.15) / 0.2) };

    if let Some((index, age)) = app.saver_game(now) {
        let turn = if app.prefs.reduced_motion { -20.0 } else { -28.0 + age * 5.0 };
        let mut pose = Pose::at(place(GAME), turned([-5.0, turn, 0.0]));
        pose.opacity = 1.0;
        game_piece(app, p, u, index, pose, -1.0);
        return scene;
    }
    let since = (now - app.changed).max(0.0);
    if since > 0.3 {
        app.fetch_ahead();
    }
    match (app.view, app.piece) {
        (View::Ritual { start }, Piece::Game(index)) => {
            let t = ((now - start) as f32 / RITUAL_FULL).clamp(0.0, 1.0);
            let from = idle(app, false, start);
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
            let way = if app.prefs.swap_screens { -(GAME.1 + 130.0) } else { TRAVEL };
            let float = mix(237.0 * 0.031 * float(app, start), 0.0, facing);
            let at = place((GAME.0, GAME.1 + float + way * y));
            game_piece(
                app,
                p,
                u,
                index,
                Pose::at(at, turned(from.map(|a| a * (1.0 - facing)))),
                -1.0,
            );
            scene.caption.0 = 1.0 - phase(t, 0.0, 0.26);
            let shrink = 1.0 - phase(t, 0.34, 0.61);
            scene.ground = (scene.ground.0 * shrink, scene.ground.1 * shrink);
            scene.insert = Some(t);
        }
        (View::Paused, Piece::Game(index)) => {
            let out =
                app.eject.map_or(0.0, |since| phase((now - since) as f32, 0.05, EJECT as f32));
            let pressed = app.hold.map_or(0.0, |since| phase((now - since) as f32, 0.15, 0.65));
            let up = ease_out(since as f32 / 0.42);
            let fresh = if app.fresh() { 34.0 } else { 0.0 };
            let seated = mix(TRAVEL, SEATED - fresh + 9.0 * pressed, up);
            let sway = idle(app, false, now).map(|angle| angle * mix(0.22, 1.0, out));
            let at = place((GAME.0, mix(GAME.1 + seated, game_at.1, out)));
            game_piece(app, p, u, index, Pose::at(at, turned(sway)), shine);
            scene.caption.0 = up * (1.0 - out);
            scene.ground = (scene.ground.0, scene.ground.1 * out);
        }
        (_, Piece::Game(index)) => {
            let mut pose = Pose::at(place(game_at), turned(idle(app, false, now)));
            match app.before {
                Some(Piece::Folder(folder)) if since < TO_GAME => {
                    trade(app, p, u, (folder, index), pose, (since / TO_GAME) as f32, now);
                    let t = phase(since as f32, 0.0, 0.25);
                    scene.caption = (t, 0.0, 9.6 * (1.0 - t));
                    return scene;
                }
                Some(Piece::Game(_)) if since < NEXT_GAME => {
                    let side = if app.forward { 1.0 } else { -1.0 };
                    let [x, y, yaw, roll, scale] = track(
                        (since / NEXT_GAME) as f32,
                        &[
                            (0.0, [0.0, 0.0, 0.0, 0.0, 1.0], Ease::Out),
                            (0.31, [3.4, -1.8, 5.0, 0.85, 1.012], Ease::Both),
                            (0.74, [-0.4, 0.6, -0.8, -0.13, 0.998], Ease::Out),
                            (1.0, [0.0, 0.0, 0.0, 0.0, 1.0], Ease::Out),
                        ],
                    );
                    pose.x += side * x;
                    pose.y += y;
                    pose.scale = scale;
                    pose.turn = turned([0.0, side * yaw, side * roll]) * pose.turn;
                    let t = 1.0 - ease_out(since as f32 / 0.185);
                    scene.caption = (1.0, side * 7.5 * t, 5.2 * t);
                }
                None | Some(Piece::Avatar | Piece::Record(_)) if since < 0.42 => {
                    let t = ease_out(since as f32 / 0.42);
                    pose.y += 60.0 * (1.0 - t);
                    pose.opacity = t;
                    scene.caption.0 = t;
                }
                _ => {}
            }
            if app.view == View::Inspect {
                pose.scale *= 1.08;
            }
            game_piece(app, p, u, index, pose, shine);
        }
        (_, Piece::Folder(index)) => {
            let mut pose = Pose::at(place(BOX), turned(idle(app, true, now)));
            let mut tint = app.folder_color(index);
            let mut open = Open::default();
            match app.before {
                Some(Piece::Game(game)) if since < TO_BOX => {
                    let mut game_pose = pose;
                    (game_pose.x, game_pose.y) = place(game_at);
                    trade(app, p, u, (index, game), game_pose, 1.0 - (since / TO_BOX) as f32, now);
                    let t = phase(since as f32, 0.0, 0.25);
                    scene.caption = (t, 0.0, 9.6 * (1.0 - t));
                    return scene;
                }
                Some(Piece::Folder(old)) if since < NEXT_BOX => {
                    let t = (since / NEXT_BOX) as f32;
                    let side = if app.forward { 1.0 } else { -1.0 };
                    tint = app.folder_color(old).mix(tint, ease_out(t * 1.4));
                    let [x, y, lean] = track(
                        t,
                        &[
                            (0.0, [0.0, 0.0, 0.0], Ease::Out),
                            (0.3, [4.2, -3.2, 5.0], Ease::Both),
                            (0.78, [0.0, 0.5, -0.7], Ease::Out),
                            (1.0, [0.0; 3], Ease::Out),
                        ],
                    );
                    pose.x += side * x;
                    pose.y += y;
                    pose.turn = turned([0.0, side * lean, side * lean * 0.18]) * pose.turn;
                    for (insert, wing) in [-1.0, 1.0, 0.0].into_iter().enumerate() {
                        let peak = 0.34 + side * wing * 0.075;
                        let high = if wing == 0.0 { -13.0 } else { -5.8 };
                        open.inserts[insert] = track(
                            t,
                            &[
                                (0.0, [0.0; 3], Ease::Out),
                                (peak, [wing * 7.6, high, wing * 5.0], Ease::Both),
                                (0.79, [0.0, 1.2, wing * -0.55], Ease::Out),
                                (1.0, [0.0; 3], Ease::Out),
                            ],
                        );
                    }
                    let t = 1.0 - ease_out(since as f32 / 0.2);
                    scene.caption = (1.0, side * 7.6 * t, 0.0);
                }
                None | Some(Piece::Avatar | Piece::Record(_)) if since < 0.42 => {
                    let t = ease_out(since as f32 / 0.42);
                    pose.y += 40.0 * (1.0 - t);
                    pose.opacity = t;
                    scene.caption.0 = t;
                }
                _ => {}
            }
            folder_piece(app, p, u, index, pose, tint, open);
        }
        (_, Piece::Avatar | Piece::Record(_)) => {
            let still = app.prefs.reduced_motion;
            let came = if still { 1.0 } else { ease_out(since as f32 / 0.5) };
            if let Piece::Record(track) = app.piece {
                sheets::record(app, p, u, (left, top), track, came, now);
            } else {
                let camera = camera(p, u);
                profile::character(app, p, camera, (left, top), came, now);
            }
            scene.caption.0 = came;
            scene.ground.1 *= came;
        }
        _ => {
            scene.caption.0 = 0.0;
            scene.ground = (0.0, 0.0);
        }
    }
    scene
}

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
    let (left, top) = corner(p, u);
    let own = idle(app, true, now);
    let level = ease_out(t / 0.4);
    let away = [-8.0, -9.0, -3.0];
    let turn = std::array::from_fn(|i| mix(own[i], away[i], level));
    let mut pose = Pose::at((BOX.0 + left, BOX.1 + top + y), turned(turn));
    (pose.z, pose.scale, pose.opacity) = (z, scale, opacity);
    let apart = phase(t, 0.0, 0.5);
    let wing = |side: f32| [side * 20.0 * apart, -21.0 * apart, side * 9.0 * apart];
    let lift = -21.0 * phase(t, 0.0, 0.33);
    let open = Open {
        pocket: 48.0 * phase(t, 0.0, 0.48),
        inserts: [wing(-1.0), wing(1.0), [0.0, lift, 0.0]],
        taken: phase(t, 0.25, 0.33),
    };
    let tint = app.folder_color(folder);
    folder_piece(app, p, u, folder, pose, tint, open);
    let [y, z, scale, opacity] = track(
        t,
        &[
            (0.24, [-30.8, em, 0.6, 0.0], Ease::Out),
            (0.32, [-33.2, 2.0 * em, 0.64, 1.0], Ease::Both),
            (0.47, [-26.0, 3.0 * em, 0.72, 1.0], Ease::Both),
            (0.81, [-4.7, 0.5 * em, 1.015, 1.0], Ease::Out),
            (1.0, [0.0, 0.0, 1.0, 1.0], Ease::Out),
        ],
    );
    let own = idle(app, false, now);
    let level = phase(t, 0.3, 0.95);
    let turn = std::array::from_fn(|i| mix(away[i] * 0.6, own[i], level));
    let mut pose = Pose::at((rest.x, rest.y + y), turned(turn));
    (pose.z, pose.scale, pose.opacity) = (z, scale, opacity);
    game_piece(app, p, u, game, pose, -1.0);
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
    /// Covers of up to three games in a folder, or icons of the apps in it. `None` until loaded.
    fn front_art(&mut self, index: usize) -> Option<Arc<Image>> {
        let game = &self.games[index];
        if die(&game.system).is_disc() || game.media_image.is_some() {
            self.label_art(index, true)
        } else {
            self.cover(index, true)
        }
    }

    fn small_key(&self, index: usize) -> String {
        let game = &self.games[index];
        let own = die(&game.system).is_disc() || game.media_image.is_some();
        format!("small:{}{}", if own { "label:" } else { "" }, game.id)
    }

    fn small_art(&mut self, index: usize) -> Option<Arc<Image>> {
        let game = &self.games[index];
        if die(&game.system).is_disc() || game.media_image.is_some() {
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

    pub(crate) fn folder_art(&mut self, index: usize) -> Vec<Option<Arc<Image>>> {
        let apps = matches!(self.filters.get(index), Some(Filter::Media | Filter::Android));
        let inside = self.closed.get(index).map(|folder| folder.inside.clone()).unwrap_or_default();
        inside
            .into_iter()
            .map(|item| if apps { self.app_icon(item) } else { self.cover(item, true) })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_has_three_whole_games() {
        let covers: Vec<usize> = (0..FOLIO.planes.len())
            .filter(|i| FOLIO.planes[*i].picture.is_none() && FOLIO.planes[*i].cull)
            .collect();
        assert_eq!(covers.len(), 3);
        for pair in covers.windows(2) {
            assert_eq!(pair[1] - pair[0], INSERT);
        }
        let emblems = FOLIO.planes.iter().filter(|p| p.picture.is_none() && !p.cull);
        assert_eq!(emblems.count(), 1);
    }

    #[test]
    fn a_track_starts_and_ends_at_its_stops() {
        let stops = [(0.2, [1.0], Ease::In), (0.6, [3.0], Ease::Out), (1.0, [2.0], Ease::Out)];
        assert_eq!([0.0, 0.6, 1.0, 2.0].map(|t| track(t, &stops)[0]), [1.0, 3.0, 2.0, 2.0]);
    }
}

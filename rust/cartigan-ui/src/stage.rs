//! The objects on the upper screen: R370's box of games, and its cartridges and discs.
mod folder;
mod game;
mod scene;
use folder::*;
pub(crate) use folder::{POCKET, rests};
pub use folder::{folder_line, small_folder};
use game::*;
pub use game::{cart, flat, game, halo, outline};
pub(crate) use game::{cover_on, game_into, screens};
#[allow(unused_imports)]
pub use scene::Scene;
pub(crate) use scene::slot_time;
pub use scene::{build, shade, slot};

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
        if app.is_wide() {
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

#[cfg(test)]
mod tests {
    use cartigan_core::game::Game;

    use super::*;
    use crate::app::{AppEntry, Button};
    use crate::prefs::{Prefs, Ritual};
    use crate::text::Fonts;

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

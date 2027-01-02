//! Collects what one screen shows: the wallpaper, flat sprites, and objects made of planes.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Weak};

use ab_glyph::{Font, FontArc, GlyphId, PxScale, point};

use crate::art::Image;
use crate::avatar::builder::Builder;
use crate::avatar::{self, Figure, Look, Model, Pose};
use crate::dress::Leaving;
use crate::geometry::{Mat4, Rect};
use crate::media::Die;
use crate::outfit::{self, Coat, Outfit};
use crate::paper::Paper;
use crate::papercraft;
use crate::passage::Passage;
use crate::replica::Replica;
use crate::scene::Scene;
use crate::skin::{Picture, Skin};
use crate::skin_data::PAGES;
use crate::text::{Fonts, Weight, font_scale};
use crate::theme::Color;
use crate::theme::Theme;
use crate::tween::mix;

/// Width and height. Even a page of Japanese fills less than a third of it.
pub const GLYPH_ATLAS: (u32, u32) = (4096, 1024);
pub const ART_ATLAS: u32 = 4096;
/// Largest picture in the art atlas.
pub const ART_CELL: (u32, u32) = (408, 512);
/// Smaller copies of each cell. Its sides are whole pixels in all of them.
pub const CELL_STEPS: u32 = 3;
const ART_COLUMNS: u32 = ART_ATLAS / ART_CELL.0;
/// Rows of small pictures that each screen has room for. Every row takes 11 MB, with its smaller
/// copies. The upper screen shows three at once, and the lower one a grid of them.
pub const ART_ROWS: [u32; 2] = [2, 6];
/// Slots for large pictures: three covers in a folder, a manual page, a game and its back.
pub const PICTURES: usize = 7;
/// The slot that sprites can show too.
pub const PAGE_SLOT: usize = 3;
pub const GAME_SLOT: usize = 4;
/// For the game next to it while one takes the place of the other.
pub const OTHER_SLOT: usize = 6;
/// What is printed on its back.
pub const REVERSE_SLOT: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Sprite {
    /// Center and half size in pixels.
    pub rect: [f32; 4],
    /// Atlas position of the top left and bottom right, 0 to 1.
    pub uv: [f32; 4],
    pub top: [f32; 4],
    pub bottom: [f32; 4],
    /// Corner radius, softness or stroke width, rotation, kind.
    pub shape: [f32; 4],
    /// Left, top, right and bottom limits in pixels.
    pub clip: [f32; 4],
}

pub const KIND_FILL: f32 = 0.0;
pub const KIND_GLYPH: f32 = 1.0;
pub const KIND_ART: f32 = 2.0;
pub const KIND_STROKE: f32 = 3.0;
/// Samples the page texture instead of an atlas.
pub const KIND_PAGE: f32 = 4.0;
/// A piece of the first skin page as it is.
pub const KIND_SKIN: f32 = 5.0;
/// A piece that takes a color. The radius holds how far below it the outline is.
pub const KIND_TINTED: f32 = 6.0;
/// The outline of a piece, filled with a color.
pub const KIND_INK: f32 = 7.0;
/// A glossy ball of colored glass. The second number of its shape is how bright its lights are.
pub const KIND_BUBBLE: f32 = 8.0;
/// A long piece of that glass. See [`Painter::plate`].
pub const KIND_PLATE: f32 = 9.0;
/// A sheet of cut paper. The second number of its shape is how thick it looks at its edge, in pixels.
pub const KIND_SHEET: f32 = 10.0;
/// A sticker of colored paper with a pale edge.
pub const KIND_SEAL: f32 = 11.0;

/// Smaller than this, in units, a fill is a dot or a line and not a sheet.
const SCRAP: f32 = 11.0;

/// Textures that a plane can show. The skin pages come first.
pub const LAYER_GLYPHS: usize = PAGES.len();
pub const LAYER_ART: usize = LAYER_GLYPHS + 1;
pub const LAYER_PICTURE: usize = LAYER_ART + 1;
/// A plain color that turns into another one from left to right.
pub const LAYER_FILL: usize = LAYER_PICTURE + PICTURES;

/// What a picture gives to the thing it is printed on. It stays known when its pixels are gone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Print {
    /// As in [`Image::inks`].
    pub inks: [Color; 3],
    /// Whether Cartigan printed it, with the title on it.
    pub printed: bool,
    /// Its width to its height.
    pub aspect: f32,
}

impl Print {
    pub fn of(image: &Image) -> Self {
        let aspect = image.width as f32 / image.height as f32;
        Self { inks: image.inks, printed: image.printed, aspect }
    }
}

/// A plane in space, ready to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Quad {
    /// Top left, top right, bottom left and bottom right in clip space.
    pub corners: [[f32; 4]; 4],
    /// In pixels for the skin pages, and from 0 to 1 for everything else.
    pub uv: [f32; 4],
    pub tint: [f32; 4],
    /// The second color, or the part of the page that a solid part may show.
    pub to: [f32; 4],
    /// Layer, distance to the outline or -1 to fill the shape with the color, corner radius and
    /// opacity.
    pub info: [f32; 4],
    /// Width and height, the radius of a hole in the middle, and nothing.
    pub size: [f32; 4],
    /// The direction that it faces, and how much it shines. Without any it keeps its own colors.
    pub face: [f32; 4],
    /// The camera of its object.
    pub eye: [f32; 4],
    /// The recess that it lies in: from its own middle to the middle of the opening, and half of the
    /// opening.
    pub well: [f32; 4],
    /// The direction of its upper edge, and how round the opening is. Zero without a recess.
    pub across: [f32; 4],
}

/// A solid part, ready to draw. The renderer has its mesh and only needs its measures.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct Body {
    /// The first three rows of the matrix from its corner to the screen.
    pub rows: [[f32; 4]; 3],
    pub eye: [f32; 4],
    /// Width, height, depth, and the corner radius. For a slab, [`Cut::slope`] instead of that.
    pub size: [f32; 4],
    /// How far its edges roll, how much it shines, [`SLAB`], [`DISC`] or [`COAT`], and its hole. For
    /// a slab, [`Cut::taper`] instead of that.
    pub form: [f32; 4],
    pub color: [f32; 4],
    /// Middle and half of its range of depth, and how far parts can be from the middle.
    pub order: [f32; 4],
    /// The number of its [`Matter`], how much it was used, how round its recesses are, and
    /// what else the mold did: 1 for a shell of two halves, 2 for contacts at its lower end, and 4
    /// for each unit from its middle down to the arrow.
    pub look: [f32; 4],
    /// Radius of the top left, top right, bottom right and bottom left corner. Below zero it is cut
    /// off straight.
    pub corners: [f32; 4],
    /// The recess in its front: its middle, from the middle of the body, and half of its size.
    pub well: [f32; 4],
    /// Where its front is ribbed, in the same way. Below zero, the half width stands for a pair, one
    /// on each side. With a half height below zero, there are contacts on its back instead.
    pub ribs: [f32; 4],
    /// The recess in its back. With a half height below zero, a shallow one in its front instead.
    pub rear: [f32; 4],
}

impl Body {
    /// The mesh for a disc, by the same measure: a rim of 64 parts leaves the circle by less than a
    /// fifth of a pixel up to this radius. One of 128 does so up to 660 pixels.
    fn disc_mesh(&self) -> Kind {
        let grow = self.rows.iter().map(|row| row[0] * row[0]).sum::<f32>().sqrt() * self.eye[3];
        if self.size[3] * grow <= 160.0 { Kind::SmallDiscs } else { Kind::Discs }
    }

    /// The mesh for a slab. Nobody could tell a smoother edge from a coarse one on small parts, or
    /// where the coarse corners and rolls leave the true curve by less than a fifth of a pixel.
    fn mesh(&self) -> Kind {
        let grows = [0, 1, 2].map(|axis: usize| {
            self.rows.iter().map(|row| row[axis] * row[axis]).sum::<f32>().sqrt() * self.eye[3]
        });
        let long = (0..3).fold(0.0, |long: f32, axis| long.max(grows[axis] * self.size[axis]));
        let grow = grows.into_iter().fold(0.0, f32::max);
        let corner = self.corners.iter().fold(0.0, |all: f32, corner| all.max(corner.abs()));
        if self.form[2] == FOLD {
            let fold = if self.look[0] == 0.0 { Fold::Tray } else { Fold::Front };
            return Kind::Folds(fold, self.look[2] > 0.0);
        }
        if self.form[2] == SHELL {
            return Kind::Shells(Die::ALL[self.size[3] as usize], long < SHELL_SMALL);
        }
        let sharp = corner * grow < 12.0 && self.form[0] * grow < 5.0;
        match long {
            pixels if sharp || pixels < 40.0 => Kind::Small,
            pixels if pixels < 280.0 => Kind::Middle,
            _ => Kind::Slabs,
        }
    }
}

/// Shells that are smaller than this many pixels show less of their relief.
const SHELL_SMALL: f32 = 320.0;

/// Soft plastic with round corners.
pub const SLAB: f32 = 0.0;
/// Clear plastic with a silver layer, and a hole.
pub const DISC: f32 = 1.0;
/// Only the light that plays on a disc.
pub const COAT: f32 = 2.0;
/// The shadow under what stands on something.
pub const FLOOR: f32 = 3.0;
/// The shell of a cartridge or card, which has a mesh of its own. The number of its [`Die`] is in
/// the last place of its size.
pub const SHELL: f32 = 4.0;
/// A part of a folder, which has a mesh of its own too. Which one is in the first place of its look.
/// Then come how far the folder is open and whether it is small, and in place of what a mold cuts
/// into a body, the games that throw their shade into it.
pub const FOLD: f32 = 5.0;
/// Folders that are narrower than this many pixels show less of their relief.
const FOLD_SMALL: f32 = 380.0;
/// How far the units of a folder's mesh go.
pub const FOLD_WIDE: f32 = 300.0;

/// The parts of a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fold {
    /// Its back and its floor.
    Tray,
    /// What opens.
    Front,
}

/// The games in a folder, as what throws shade into it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Inside {
    /// The middle of each one and half of its size, below zero for a disc. All zero for none.
    pub games: [[f32; 4]; 3],
    /// How they are turned, and how much of the last one is there.
    pub turns: [f32; 4],
    /// How far the front is open, from 0 to 1.
    pub open: f32,
    pub finish: Finish,
}

/// What is molded into the front of a folder. The shader knows them by these numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Finish {
    #[default]
    Plain,
    Toys,
    Hearts,
    Tunes,
    Apps,
    Cloth,
    Waves,
    Arrows,
    Party,
    Night,
    Dots,
}

/// Neighbors in the order of drawing: bodies of one mesh, or planes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    pub kind: Kind,
    pub from: usize,
    pub to: usize,
    /// Only their depth counts, so that what fades doesn't show its own inside.
    pub blind: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Planes,
    Slabs,
    /// The same with fewer triangles, for parts that take up less of the screen.
    Middle,
    Small,
    Discs,
    SmallDiscs,
    Floor,
    /// Shells of this kind, and whether they are far away or small.
    Shells(Die, bool),
    /// Parts of folders, and whether they are small.
    Folds(Fold, bool),
    /// Machines with a mesh of their own.
    Replicas,
}

#[derive(Clone, Copy)]
enum Item {
    Plane(Quad),
    Body(Body),
    /// Its number among the replicas.
    Replica(usize),
}

/// The ground under what stands on it, where that mirrors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    /// How far down it is, in units, and how many pixels a unit has.
    pub floor: f32,
    pub scale: f32,
    /// How much of what stands there it shows.
    pub mirror: f32,
    /// How dark the shade on it is, and its middle and half of its width.
    pub shade: [f32; 3],
    /// What is mirrored stands between these two, in units from the left.
    pub span: [f32; 2],
}

/// The surroundings that shine on the objects and are reflected in them, as linear light.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Studio {
    /// From above, from below, the window, and the narrow lamp beside it.
    pub light: [[f32; 3]; 4],
}

impl Studio {
    /// The light of a page with these colors at its top and bottom. `mood` is the color of what the
    /// page shows, and some of it is in everything.
    pub fn new(top: Color, low: Color, lamp: Color, mood: Color) -> Self {
        // Things must stay visible in the dark, so only the color of the page counts in full.
        let even = |color: Color, least: f32| {
            let [r, g, b] = [0, 1, 2].map(|i| color.0[i] * color.0[i]);
            let most = r.max(g).max(b).max(0.0001);
            let bright = most.max(least);
            // Half way to white, or everything would take the tint of the page.
            [r, g, b].map(|v| bright * (0.5 + 0.5 * v / most))
        };
        let [top, low] = [top.mix(mood, 0.14), low.mix(mood, 0.3)];
        let [r, g, b, _] = mood.mix(lamp, 0.25).0;
        let most = r.max(g).max(b).max(0.05);
        let side = [r, g, b].map(|v| (v / most).powi(2));
        Self { light: [even(top, 0.62), even(low, 0.36), even(lamp, 0.9), side] }
    }
}

/// Whether a plane in clip space shows its back.
fn away(corners: &[[f32; 4]; 4]) -> bool {
    let [(ax, ay), (bx, by), (cx, cy), _] = corners.map(|c| (c[0] / c[3], c[1] / c[3]));
    // Up is positive here, so a plane that faces the eye runs clockwise.
    (bx - ax) * (cy - ay) - (by - ay) * (cx - ax) > 0.0
}

/// How much closer the opening of a recess is than the corners of a plane on its ground, where the
/// eye sees the one through the other.
fn sunk(camera: Camera, at: &Mat4, (w, h): (f32, f32)) -> [f32; 4] {
    let m = &at.0;
    let long = m[8].hypot(m[9]).hypot(m[10]).max(1e-6);
    [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)].map(|(x, y)| {
        let to = |row: usize| m[row] * x + m[row + 4] * y + m[row + 12];
        let eye = if camera.distance > 0.0 {
            [camera.x - to(0), camera.y - to(1), camera.distance - to(2)]
        } else {
            [0.0, 0.0, 1.0]
        };
        let far = eye[0].hypot(eye[1]).hypot(eye[2]);
        let facing = (0..3).map(|i| m[8 + i] * eye[i]).sum::<f32>() / (long * far);
        WELL * long * eye[2] / far / facing.max(0.04)
    })
}

/// What a plane shows.
#[derive(Debug, Clone, Copy)]
pub enum Paint {
    Skin(Picture),
    /// The shape of a piece of the skin, in one color.
    Ink(Picture),
    /// The same, standing out of what it is on, with round edges that catch the light. It needs
    /// [`Object::gloss`]. The number is how many units its width is.
    Raised(Picture, f32),
    /// The soft shade of that.
    Shade(Picture),
    /// A large picture, with its corner radius.
    Slot(usize, f32),
    Fill(Color, Color, f32),
    Raw {
        layer: usize,
        uv: [f32; 4],
        radius: f32,
    },
    /// A picture on a disc, with its hole.
    Ring {
        layer: usize,
        uv: [f32; 4],
        radius: f32,
        hole: f32,
    },
}

/// A body for [`Painter::puff`].
#[derive(Debug, Clone, Copy)]
pub struct Soft {
    pub depth: f32,
    pub radius: f32,
    /// How far the edges roll.
    pub edge: f32,
    pub color: Color,
    /// How much it shines, from 0 to 1.
    pub gloss: f32,
    pub matter: Matter,
    /// How much it was used, from 0 to 1.
    pub wear: f32,
}

impl Soft {
    pub const PLAIN: Self = Self {
        depth: 0.0,
        radius: 0.0,
        edge: 0.0,
        color: Color::WHITE,
        gloss: 0.5,
        matter: Matter::Plastic,
        wear: 0.0,
    };
}

/// How deep a recess is, and how much narrower than its opening the label in it, in units.
pub const WELL: f32 = 2.6;
pub const GAP: f32 = 1.1;

/// What a mold cuts into a body. Places are left, top, width and height, from its corner.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cut {
    /// As in [`Body::corners`].
    pub corners: [f32; 4],
    /// Recesses in the front and in the back, and how round they are.
    pub well: Option<[f32; 4]>,
    pub rear: Option<[f32; 4]>,
    pub round: f32,
    pub ribs: Ribs,
    /// Two halves meet around its side.
    pub seam: bool,
    /// A shallow recess in the front for a name. It gives way to the one in the back.
    pub inlay: Option<[f32; 4]>,
    /// How far below its upper edge an arrow in the front shows which end goes in first.
    pub arrow: Option<f32>,
    /// Contacts in an opening at its lower end.
    pub foot: bool,
    /// How much further back the upper edge of the front lies than its lower edge. Below zero, the
    /// lower edge lies further back.
    pub slope: f32,
    /// How much smaller the front is than the back, on each side.
    pub taper: f32,
}

/// Fine relief on a body.
#[derive(Debug, Clone, Copy, Default)]
pub enum Ribs {
    #[default]
    None,
    Front([f32; 4]),
    /// The same on the other side too.
    Pair([f32; 4]),
    /// Gold contacts on the back.
    Contacts([f32; 4]),
}

/// The recess that the next planes of an object lie in.
#[derive(Debug, Clone, Copy)]
pub struct Well {
    /// Takes the middle of the opening to the screen.
    pub at: Mat4,
    pub size: (f32, f32),
    pub round: f32,
}

/// What a body is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Matter {
    #[default]
    Plastic,
    /// Shows what is inside.
    Clear,
    Glitter,
    /// A dark screen. Its color is what lies behind the glass.
    Glass,
    /// Polished plastic, like the lid of a piano.
    Gloss,
    /// In its own color, finely brushed along its longer side.
    Metal,
    Rubber,
    /// With its grain along the longer side. The color is the light part of it.
    Wood,
    /// Thick colored paper without any gloss, paler where it was cut.
    Paper,
}

/// Where the eye is, in the units of the planes.
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    /// How far in front of the screen. Zero for no perspective.
    pub distance: f32,
    /// Pixels per unit.
    pub scale: f32,
}

impl Camera {
    fn eye(&self) -> [f32; 4] {
        [self.x, self.y, self.distance, self.scale]
    }
}

/// The hole of a disc, as a share of its radius, and where its print begins and ends.
pub const HOLE: f32 = 0.125;
pub const PRINT: (f32, f32) = (0.385, 0.983);

/// An object that is being put together.
pub struct Object {
    camera: Camera,
    pub opacity: f32,
    /// Everything on it that has no color of its own is multiplied with this.
    pub shade: Color,
    /// The depth of a surface that the next planes are printed on.
    pub over: Option<f32>,
    /// How much the next planes shine.
    pub gloss: f32,
    /// They lie on the ground of this recess, and its edge covers them.
    pub well: Option<Well>,
    /// What follows fades by itself, so everything behind it has to be there already.
    pub late: bool,
    /// Whose turn it is to be drawn, how close they are, and the planes themselves.
    planes: Vec<(u8, f32, Item)>,
}

/// How far prints stand out for the depth test, in units.
const PROUD: f32 = 1.0;

/// Objects per screen. Each one gets its own range of depth, so later ones cover earlier ones.
const OBJECTS: f32 = 96.0;
/// Planes of one object are at most this far from its middle.
const REACH: f32 = 420.0;
/// The depth of what is behind all objects.
const BEHIND: [f32; 4] = [1.0, 0.0, REACH, 0.0];

#[derive(Debug, Clone)]
pub enum Upload {
    /// One byte of coverage per pixel.
    Glyph {
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        pixels: Vec<u8>,
    },
    Art {
        x: u32,
        y: u32,
        image: Arc<Image>,
    },
    Picture {
        slot: usize,
        image: Arc<Image>,
    },
    /// A page of the skin, unpacked by whoever uploads it. That takes a while, and nobody has to
    /// wait for it with the shared state in hand.
    Skin(usize),
}

#[derive(Clone, Copy)]
struct Glyph {
    uv: [f32; 4],
    /// Offset from the pen position, and size.
    bounds: Rect,
    advance: f32,
}

struct Shelf {
    x: u32,
    y: u32,
    height: u32,
}

/// Everything a screen shows, apart from the wallpaper.
#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub size: (f32, f32),
    pub sprites: &'a [Sprite],
    pub split: usize,
    pub over: usize,
    pub quads: &'a [Quad],
    pub bodies: &'a [Body],
    pub replicas: &'a [Replica],
    pub runs: &'a [Run],
    pub studio: Studio,
    pub quad_clip: Rect,
    pub figures: &'a [Figure],
    /// The tint of the hour on the backgrounds.
    pub tint: [f32; 3],
}

/// The frame before this one, for the passage to another page.
#[derive(Default)]
struct Last {
    size: (f32, f32),
    sprites: Vec<Sprite>,
    split: usize,
    over: usize,
    quads: Vec<Quad>,
    bodies: Vec<Body>,
    replicas: Vec<Replica>,
    runs: Vec<Run>,
    studio: Studio,
    quad_clip: Rect,
    figures: Vec<Figure>,
}

pub struct Painter {
    pub fonts: Fonts,
    /// Screen size in pixels.
    pub size: (f32, f32),
    /// The part of the screen where the large piece stands. Usually all of it.
    pub stage: Rect,
    /// Whether the name of that piece goes beside it, and how much of the name shows.
    pub caption: (bool, f32),
    /// Whether the console layout is on this screen, so a console outfit on a wide screen stays as it was.
    pub console: bool,
    /// It goes over what is on the screen already, so that is not cleared.
    pub over_all: bool,
    pub sprites: Vec<Sprite>,
    /// The wallpaper, behind everything else.
    pub scene: Option<Scene>,
    /// The wallpapers before that one, while they fade away on top of it.
    pub leaving: Leaving<Scene>,
    /// The avatar's place while it comes or goes, over all of those.
    pub room: Option<Scene>,
    /// In front of those.
    pub paper: Option<Paper>,
    /// Another page is coming in.
    pub passage: Option<Passage>,
    last: Last,
    /// Sprites before this index are behind the objects.
    pub split: usize,
    /// The first sprite in front of the figures.
    pub over: usize,
    /// Every object's planes, from far to near.
    pub quads: Vec<Quad>,
    pub bodies: Vec<Body>,
    pub replicas: Vec<Replica>,
    /// The ground under a folder that mirrors its surroundings.
    pub ground: Option<Ground>,
    /// The order in which planes and bodies are drawn.
    pub runs: Vec<Run>,
    pub studio: Studio,
    /// The tint of the hour on the backgrounds, from the day-night cycle.
    pub tint: [f32; 3],
    /// The part of the screen that objects can cover.
    pub quad_clip: Rect,
    /// Until a renderer takes them, whatever happens to the frame that needed them.
    pub uploads: Vec<Upload>,
    /// Characters in front of everything else.
    pub figures: Vec<Figure>,
    /// Finished characters, with the frame that last used each.
    models: HashMap<(Look, bool), (u64, Arc<Model>)>,
    /// Makes them between frames. Without it, a frame waits for each new one.
    builder: Option<Builder>,
    /// How shapes are made.
    pub coat: Coat,
    /// Pixels per unit, for the thickness of paper.
    pub(crate) unit: f32,
    clip: Rect,
    glyphs: HashMap<(Outfit, Weight, u32, char), Glyph>,
    shelf: Shelf,
    art_rows: u32,
    /// Atlas cell by picture. A cell remembers the frame that last used it.
    cells: HashMap<String, usize>,
    cell_use: Vec<(u64, String)>,
    cell_uv: Vec<[f32; 4]>,
    /// What the picture in each cell gives to the thing it is printed on.
    cell_print: Vec<Option<Print>>,
    /// What each cell shows, to notice when a better picture replaces it.
    /// None reserves a location without giving it any pixels to sample.
    cell_art: Vec<Option<Weak<Image>>>,
    reserve_frame: Option<u64>,
    /// What this frame had no picture for, in the order it draws.
    vacant: Vec<String>,
    /// Whether a cell got its pixels from [`Painter::place_ahead`] and nothing took them over yet.
    cell_ahead: Vec<bool>,
    /// The glyph atlas started over during this frame, so some text may show wrong.
    spoiled: bool,
    /// Whether a line lies between two pixels, because it moves.
    drifts: bool,
    pictures: [Option<Arc<Image>>; PICTURES],
    /// How often each line was written in this frame.
    counts: HashMap<u64, u32>,
    /// Where the lines of this frame and of the last one are, before rounding.
    lines: [HashMap<(u64, u32), (f32, f32)>; 2],
    /// Pixels of the pictures that this frame sends.
    sent: u32,
    /// The slot that the next large game uses for its print.
    pub game_slot: usize,
    skins: [bool; PAGES.len()],
    objects: usize,
    frame: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Pixels of new pictures that a frame has time to send: a large one with a few small ones, or six
/// small ones. At 120 Hz both screens share 8 ms, and four large ones alone can take longer.
const SENDS: u32 = 1_400_000;
/// The same for small covers: four of them.
const COVERS: u32 = 4 * ART_CELL.0 * ART_CELL.1;

/// One clear pixel, in place of a picture that isn't needed any more.
fn nothing() -> Option<Arc<Image>> {
    Image::new(1, 1, vec![0; 4]).map(Arc::new)
}

impl Painter {
    /// For the lower screen, which shows the most.
    pub fn new(fonts: Fonts) -> Self {
        Self::with_rows(fonts, ART_ROWS[1])
    }

    /// With room for this many rows of small pictures.
    pub fn with_rows(fonts: Fonts, art_rows: u32) -> Self {
        Self {
            art_rows,
            fonts,
            size: (1.0, 1.0),
            stage: Rect::new(0.0, 0.0, 1.0, 1.0),
            over_all: false,
            caption: (false, 1.0),
            console: false,
            sprites: Vec::new(),
            scene: None,
            leaving: [None; 2],
            room: None,
            paper: None,
            passage: None,
            last: Last::default(),
            split: 0,
            over: 0,
            quads: Vec::new(),
            bodies: Vec::new(),
            replicas: Vec::new(),
            ground: None,
            runs: Vec::new(),
            studio: Studio::default(),
            tint: [1.0; 3],
            quad_clip: Rect::default(),
            uploads: Vec::new(),
            figures: Vec::new(),
            models: HashMap::new(),
            builder: None,
            coat: Coat::default(),
            unit: 1.0,
            clip: Rect::default(),
            glyphs: HashMap::new(),
            shelf: Shelf { x: 0, y: 0, height: 0 },
            cells: HashMap::new(),
            cell_use: Vec::new(),
            cell_uv: Vec::new(),
            cell_print: Vec::new(),
            cell_art: Vec::new(),
            reserve_frame: None,
            vacant: Vec::new(),
            cell_ahead: Vec::new(),
            spoiled: false,
            drifts: false,
            sent: 0,
            counts: HashMap::new(),
            lines: Default::default(),
            pictures: Default::default(),
            game_slot: GAME_SLOT,
            skins: [false; PAGES.len()],
            objects: 0,
            frame: 0,
        }
    }

    /// Never lets a frame wait for a new character.
    pub fn build_ahead(mut self) -> Self {
        self.builder = Builder::new();
        self
    }

    /// Makes everything from here on like this theme does.
    pub(crate) fn wear(&mut self, t: &Theme) {
        self.coat = Coat::of(t);
        self.fonts.outfit = t.outfit;
    }

    /// Starts a frame. Keeps every buffer, so steady browsing doesn't allocate.
    pub fn begin(&mut self, width: f32, height: f32) {
        let frame = self.frame;
        if self.figures.is_empty() {
            self.models.clear();
        }
        let last = &mut self.last;
        (last.size, last.split, last.over) = (self.size, self.split, self.over);
        (last.quad_clip, last.studio) = (self.quad_clip, self.studio);
        std::mem::swap(&mut last.bodies, &mut self.bodies);
        std::mem::swap(&mut last.replicas, &mut self.replicas);
        std::mem::swap(&mut last.runs, &mut self.runs);
        self.bodies.clear();
        self.replicas.clear();
        self.ground = None;
        self.runs.clear();
        std::mem::swap(&mut last.sprites, &mut self.sprites);
        std::mem::swap(&mut last.quads, &mut self.quads);
        std::mem::swap(&mut last.figures, &mut self.figures);
        self.size = (width, height);
        self.stage = Rect::new(0.0, 0.0, width, height);
        self.over_all = false;
        self.caption = (false, 1.0);
        self.sprites.clear();
        self.quads.clear();
        self.figures.clear();
        self.objects = 0;
        self.scene = None;
        self.leaving = [None; 2];
        self.room = None;
        self.paper = None;
        self.passage = None;
        // A large one is only worth its memory while it shows.
        self.models.retain(|(_, large), (used, _)| !large || *used == frame);
        // A page of the maker shows up to 20 at once. The one before it is quick to go back to.
        if self.models.len() > 64 {
            self.models.retain(|_, (used, _)| *used == frame);
        }
        self.split = usize::MAX;
        self.over = usize::MAX;
        self.clip = Rect::new(0.0, 0.0, width, height);
        self.quad_clip = self.clip;
        self.vacant.clear();
        self.frame += 1;
        self.sent = 0;
        self.drifts = false;
        self.counts.clear();
        self.lines.swap(0, 1);
        self.lines[0].clear();
        while let Some(builder) = &mut self.builder {
            match builder.take() {
                Ok(Some((key, model))) => _ = self.models.insert(key, (self.frame, model)),
                Ok(None) => break,
                Err(()) => self.builder = None,
            }
        }
    }

    pub fn shown(&self) -> Frame<'_> {
        Frame {
            size: self.size,
            sprites: &self.sprites,
            split: self.split,
            over: self.over,
            quads: &self.quads,
            bodies: &self.bodies,
            replicas: &self.replicas,
            runs: &self.runs,
            studio: self.studio,
            tint: self.tint,
            quad_clip: self.quad_clip,
            figures: &self.figures,
        }
    }

    /// The frame before this one, if the screen had the same size.
    pub fn before(&self) -> Option<Frame<'_>> {
        let last = &self.last;
        (last.size == self.size && !last.sprites.is_empty()).then_some(Frame {
            size: last.size,
            sprites: &last.sprites,
            split: last.split,
            over: last.over,
            quads: &last.quads,
            bodies: &last.bodies,
            replicas: &last.replicas,
            runs: &last.runs,
            studio: last.studio,
            tint: self.tint,
            quad_clip: last.quad_clip,
            figures: &last.figures,
        })
    }

    /// Forgets every texture, for a renderer that lost its graphics context.
    pub fn reset_textures(&mut self) {
        let builder = self.builder.take();
        *self = Self { builder, ..Self::with_rows(self.fonts.clone(), self.art_rows) };
    }

    pub fn art_rows(&self) -> u32 {
        self.art_rows
    }

    /// Whether something is behind the page.
    pub fn has_wallpaper(&self) -> bool {
        self.scene.is_some() || self.paper.is_some()
    }

    /// How much there is so far, for [`Painter::lift`].
    pub(crate) fn mark(&self) -> (usize, usize) {
        (self.sprites.len(), self.figures.len())
    }

    /// Moves everything flat, and every figure, that came after `from` up by so many pixels.
    pub(crate) fn lift(&mut self, from: (usize, usize), by: f32) {
        self.sprites[from.0..].iter_mut().for_each(|sprite| sprite.rect[1] -= by);
        self.figures[from.1..].iter_mut().for_each(|figure| figure.area.y -= by);
    }

    /// Everything after this call is drawn in front of the objects.
    pub fn foreground(&mut self) {
        self.split = self.sprites.len();
    }

    /// Takes away the objects so far, because a sheet covers them.
    pub fn drop_objects(&mut self) {
        self.quads.clear();
        self.bodies.clear();
        self.replicas.clear();
        self.ground = None;
        self.runs.clear();
        self.objects = 0;
        self.quad_clip = Rect::new(0.0, 0.0, self.size.0, self.size.1);
    }

    /// Everything after this call is drawn in front of the figures.
    pub fn above_figures(&mut self) {
        self.over = self.sprites.len();
    }

    pub fn clip(&mut self, rect: Rect) -> Rect {
        let previous = self.clip;
        self.clip = rect.intersect(&previous);
        previous
    }

    pub fn unclip(&mut self, previous: Rect) {
        self.clip = previous;
    }

    /// Whether everything is cut from paper.
    pub(crate) fn is_paper(&self) -> bool {
        self.coat.outfit == Outfit::Papercraft
    }

    /// The color of a shadow on paper.
    pub(crate) fn shade(&self, alpha: f32) -> Color {
        const DUSK: Color = Color::hex(0x2a1c33);
        DUSK.alpha(alpha)
    }

    /// What the theme makes of a shape: other corners, and paper in place of glass.
    fn fitted(&self, rect: Rect, colors: &[Color; 2], shape: [f32; 4]) -> [f32; 4] {
        let [radius, soft, tilt, kind] = shape;
        if !self.is_paper() || kind == KIND_TINTED {
            return shape;
        }
        let half = rect.w.min(rect.h) / 2.0;
        if half < 4.0 * self.unit || tilt != 0.0 {
            return shape;
        }
        // The rounder something is, the more it is cut down, so a pill becomes a strip.
        let round = ((radius / half - 0.5) / 0.4).clamp(0.0, 1.0);
        let radius = radius * mix(0.5, 0.3, round);
        let thick = 1.1 * self.unit;
        let solid = colors.iter().all(|color| color.0[3] >= 0.97);
        match kind {
            KIND_BUBBLE => [radius, thick, tilt, KIND_SEAL],
            KIND_PLATE => [radius, thick, tilt, KIND_SHEET],
            KIND_FILL if soft == 0.0 && solid && half >= SCRAP / 2.0 * self.unit => {
                [radius, 0.6 * thick, tilt, KIND_SHEET]
            }
            // Paper casts a short, crisp shadow. The one on the ground under a thing is no sheet's.
            KIND_FILL if soft >= 0.35 * half => shape,
            KIND_FILL if soft > 0.0 && colors[0].luminance() < 0.1 => {
                [radius, (0.55 * soft).max(0.7), tilt, kind]
            }
            _ => [radius, soft, tilt, kind],
        }
    }

    fn push(&mut self, rect: Rect, uv: [f32; 4], colors: [Color; 2], shape: [f32; 4]) {
        let shape = self.fitted(rect, &colors, shape);
        // A sheet has one color all over.
        let flat = shape[3] == KIND_SHEET;
        let colors = if flat { [colors[0].mix(colors[1], 0.5); 2] } else { colors };
        self.place(rect, uv, colors, shape);
    }

    fn place(&mut self, rect: Rect, uv: [f32; 4], colors: [Color; 2], shape: [f32; 4]) {
        let grow = if shape[3] == KIND_FILL { shape[1] } else { 0.0 };
        let bounds = rect.scaled(if shape[2] == 0.0 { 1.0 } else { 1.5 }).inset(-grow);
        let visible = bounds.intersect(&self.clip);
        if visible.w <= 0.0 || visible.h <= 0.0 || colors.iter().all(|c| c.0[3] <= 0.002) {
            return;
        }
        let (cx, cy) = rect.center();
        self.sprites.push(Sprite {
            rect: [cx, cy, rect.w / 2.0, rect.h / 2.0],
            uv,
            top: colors[0].0,
            bottom: colors[1].0,
            shape,
            clip: [self.clip.x, self.clip.y, self.clip.x + self.clip.w, self.clip.y + self.clip.h],
        });
    }

    pub fn fill(&mut self, rect: Rect, radius: f32, color: Color) {
        self.gradient(rect, radius, color, color);
    }

    pub fn gradient(&mut self, rect: Rect, radius: f32, top: Color, bottom: Color) {
        let radius = radius * self.coat.bend();
        let flat = !self.coat.is_smooth();
        // What has corners is a thing, and those are flat in most outfits. A veil is not.
        let bottom = if flat && radius > 0.0 { top.mix(bottom, 0.5) } else { bottom };
        self.push(rect, [0.0; 4], [top, bottom], [radius, 0.0, 0.0, KIND_FILL]);
    }

    /// A round spot, whatever the coat does to corners.
    pub(crate) fn ellipse(&mut self, rect: Rect, color: Color) {
        let round = rect.w.min(rect.h) / 2.0;
        self.place(rect, [0.0; 4], [color; 2], [round, 0.0, 0.0, KIND_FILL]);
    }

    /// A blurred shape for shadows and pools of light.
    pub fn soft(&mut self, rect: Rect, radius: f32, blur: f32, color: Color) {
        let (radius, color) = (radius * self.coat.bend(), color.alpha(self.coat.haze()));
        self.push(rect, [0.0; 4], [color; 2], [radius, blur, 0.0, KIND_FILL]);
    }

    /// A blurred shape with one color above and another below.
    pub(crate) fn mist(&mut self, rect: Rect, blur: f32, colors: [Color; 2]) {
        self.push(rect, [0.0; 4], colors, [rect.h / 2.0, blur, 0.0, KIND_FILL]);
    }

    pub fn stroke(&mut self, rect: Rect, radius: f32, width: f32, color: Color) {
        let radius = radius * self.coat.bend();
        self.push(rect, [0.0; 4], [color; 2], [radius, width, 0.0, KIND_STROKE]);
    }

    /// A glossy ball of colored glass as wide as `rect`. `lights` is how bright it shines, up to 1.
    pub(crate) fn ball(&mut self, rect: Rect, lights: f32, color: Color) {
        if !self.coat.is_classic() && !self.is_paper() && self.coat.outfit != Outfit::Drops {
            let (fill, _) = self.coat.button(color);
            let round = rect.h / 2.0 * self.coat.disc();
            return outfit::plate(self, rect, round, fill, Some(color));
        }
        self.push(rect, [0.0; 4], [color; 2], [rect.h / 2.0, lights, 0.0, KIND_BUBBLE]);
    }

    /// The same glass as a long piece, for words. `lights` is as for [`Self::ball`].
    pub(crate) fn plate(&mut self, rect: Rect, radius: f32, lights: f32, color: Color) {
        if !self.coat.is_classic() && !self.is_paper() {
            return outfit::plate(self, rect, radius, color, None);
        }
        self.push(rect, [0.0; 4], [color; 2], [radius, lights, 0.0, KIND_PLATE]);
    }

    /// A stroke with round ends.
    pub(crate) fn dash(
        &mut self,
        from: (f32, f32),
        to: (f32, f32),
        thick: f32,
        colors: [Color; 2],
    ) {
        let (x, y) = (to.0 - from.0, to.1 - from.1);
        let (w, h) = (x.hypot(y) + thick, thick);
        let middle = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
        let rect = Rect::new(middle.0 - w / 2.0, middle.1 - h / 2.0, w, h);
        self.push(rect, [0.0; 4], colors, [h / 2.0, 0.0, y.atan2(x), KIND_FILL]);
    }

    /// The first skin page, or all of them for objects.
    fn need_skin(&mut self, page: usize) {
        if !std::mem::replace(&mut self.skins[page], true) {
            self.uploads.push(Upload::Skin(page));
        }
    }

    fn piece(&mut self, picture: Picture, rect: Rect, tilt: f32, color: Color, kind: f32) {
        debug_assert_eq!(picture.page, 0, "sprites only show the first page");
        self.need_skin(0);
        self.push(rect, picture.uv, [color; 2], [picture.mask, 0.0, tilt, kind]);
    }

    /// Draws a part of R370's interface whose corner is at `x`, `y`. `scale` is pixels per unit.
    pub fn skin(&mut self, skin: &Skin, x: f32, y: f32, scale: f32, color: Color) {
        let [dx, dy, w, h] = skin.at;
        let rect = Rect::new(x + dx * scale, y + dy * scale, w * scale, h * scale);
        self.skin_in(skin, rect, color);
    }

    /// The same, stretched to a rectangle.
    pub fn skin_in(&mut self, skin: &Skin, rect: Rect, color: Color) {
        let kind = if skin.picture.mask > 0.0 { KIND_TINTED } else { KIND_SKIN };
        self.piece(skin.picture, rect, 0.0, color, kind);
    }

    /// The white edge of a picture that is turned by an angle in radians, with its shadow.
    pub fn card(&mut self, rect: Rect, radius: f32, tilt: f32, color: Color, unit: f32) {
        let shadow = Color([0.063, 0.133, 0.231, 0.3 * color.0[3]]);
        let around = rect.offset(0.0, 0.8 * unit).inset(-0.5 * unit);
        self.push(around, [0.0; 4], [shadow; 2], [radius, 0.0, tilt, KIND_FILL]);
        self.push(rect, [0.0; 4], [color; 2], [radius, 0.0, tilt, KIND_FILL]);
    }

    /// A square on its corner. `half` is the distance from its middle to a corner.
    pub fn diamond(&mut self, (x, y): (f32, f32), half: f32, color: Color) {
        let side = half * std::f32::consts::SQRT_2;
        let rect = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
        let shape = [side * 0.12, 0.0, std::f32::consts::FRAC_PI_4, KIND_FILL];
        self.push(rect, [0.0; 4], [color; 2], shape);
    }

    /// Fills the outline of a part with a color.
    pub fn icon(&mut self, skin: &Skin, rect: Rect, color: Color) {
        let side = rect.w.min(rect.h);
        if let Some((glyph, scale)) = self.icon_glyph(&skin.picture, side) {
            // It stands on the lower edge of its square.
            let (left, low) = (rect.center().0 - side / 2.0, rect.center().1 + side / 2.0);
            let Rect { x, y, w, h } = glyph.bounds;
            let place = Rect::new(left + x * scale, low + y * scale, w * scale, h * scale);
            return self.push(place, glyph.uv, [color; 2], [0.0, 0.0, 0.0, KIND_GLYPH]);
        }
        self.piece(skin.picture, rect, 0.0, color, KIND_INK);
    }

    /// Draws a picture cropped to fill `rect`. Returns false until the picture is available.
    pub fn art(
        &mut self,
        key: &str,
        image: Option<&Arc<Image>>,
        rect: Rect,
        radius: f32,
        fade: f32,
    ) -> bool {
        self.tilted_art(key, image, rect, radius, 0.0, fade)
    }

    /// The same, turned clockwise around its middle by an angle in radians.
    pub fn tilted_art(
        &mut self,
        key: &str,
        image: Option<&Arc<Image>>,
        rect: Rect,
        radius: f32,
        tilt: f32,
        fade: f32,
    ) -> bool {
        let Some(uv) = self.fill_uv(key, image, rect.w / rect.h) else { return false };
        let color = Color::WHITE.alpha(fade);
        self.push(rect, uv, [color; 2], [radius, 0.0, tilt, KIND_ART]);
        true
    }

    /// Draws a part of a small picture, given in shares of it and cropped to fill `rect`. Returns
    /// false until the picture is available.
    pub fn art_cut(
        &mut self,
        key: &str,
        image: Option<&Arc<Image>>,
        part: [f32; 4],
        rect: Rect,
        radius: f32,
        fade: f32,
    ) -> bool {
        let Some([u0, v0, u1, v1]) = self.part_uv(key, image, part) else { return false };
        let texture = ART_ATLAS as f32 / (self.art_rows * ART_CELL.1) as f32;
        let (w, h) = (u1 - u0, v1 - v0);
        let aspect = (w / h) * texture / (rect.w / rect.h);
        // What is above the middle says more, like in every other small picture.
        let uv = if aspect > 1.0 {
            let trim = w * (1.0 - 1.0 / aspect) / 2.0;
            [u0 + trim, v0, u1 - trim, v1]
        } else {
            let trim = h * (1.0 - aspect);
            [u0, v0 + 0.3 * trim, u1, v1 - 0.7 * trim]
        };
        let color = Color::WHITE.alpha(fade);
        self.push(rect, uv, [color; 2], [radius, 0.0, 0.0, KIND_ART]);
        true
    }

    /// The same part for a plane that has its shape.
    pub fn art_part(
        &mut self,
        key: &str,
        image: Option<&Arc<Image>>,
        part: [f32; 4],
        radius: f32,
    ) -> Option<Paint> {
        let uv = self.part_uv(key, image, part)?;
        Some(Paint::Raw { layer: LAYER_ART, uv, radius })
    }

    fn part_uv(
        &mut self,
        key: &str,
        image: Option<&Arc<Image>>,
        [left, top, right, low]: [f32; 4],
    ) -> Option<[f32; 4]> {
        let cell = self.cell(key, image)?;
        let [u0, v0, u1, v1] = self.cell_uv[cell];
        let across = |share: f32| u0 + (u1 - u0) * share;
        let down = |share: f32| v0 + (v1 - v0) * share;
        Some([across(left), down(top), across(right), down(low)])
    }

    /// The part of a small picture that fills a shape of this width to height.
    fn fill_uv(&mut self, key: &str, image: Option<&Arc<Image>>, aspect: f32) -> Option<[f32; 4]> {
        let cell = self.cell(key, image)?;
        let [u0, v0, u1, v1] = self.cell_uv[cell];
        let (w, h) = (u1 - u0, v1 - v0);
        let texture = ART_ATLAS as f32 / (self.art_rows * ART_CELL.1) as f32;
        let aspect = (w / h) * texture / aspect;
        if aspect > 1.0 {
            let trim = w * (1.0 - 1.0 / aspect) / 2.0;
            return Some([u0 + trim, v0, u1 - trim, v1]);
        }
        // The name is what counts: at the end of a printed label, and near the top of a box.
        let trim = h * (1.0 - aspect);
        let printed = self.cell_print[cell].is_some_and(|print| print.printed);
        let above = trim * if printed { 1.0 } else { 0.3 };
        Some([u0, v0 + above, u1, v1 - trim + above])
    }

    /// A small picture for a plane.
    pub fn art_paint(
        &mut self,
        key: &str,
        image: Option<&Arc<Image>>,
        aspect: f32,
        radius: f32,
    ) -> Option<Paint> {
        let uv = self.fill_uv(key, image, aspect)?;
        Some(Paint::Raw { layer: LAYER_ART, uv, radius })
    }

    /// On return from a hidden shelf, keep its layout order even when
    /// the worker delivers covers in reverse. Only spend unused cells.
    pub fn reserve_next_layout(&mut self) {
        self.reserve_frame = Some(self.frame + 1);
    }

    /// The small pictures that the last frame had no place for yet, in the order it draws them.
    pub fn vacant(&self) -> &[String] {
        &self.vacant
    }

    /// Keeps the next unused cells for these pictures, in this order.
    pub fn reserve(&mut self, keys: &[String]) {
        let frame = self.reserve_frame.replace(self.frame);
        for key in keys {
            if self.cell_use.len() < (ART_COLUMNS * self.art_rows) as usize {
                self.cell(key, None);
            }
        }
        self.reserve_frame = frame;
    }

    /// Gives a small picture its place before the page that shows it. Only spends unused cells.
    /// The caller sends the returned upload and may then drop the picture.
    pub fn place_ahead(&mut self, key: &str, image: &Arc<Image>) -> Option<Upload> {
        let free = match self.cells.get(key) {
            Some(&cell) => self.cell_art[cell].is_none(),
            None => self.cell_use.len() < (ART_COLUMNS * self.art_rows) as usize,
        };
        if !free {
            return None;
        }
        // It doesn't go with a frame.
        let sent = std::mem::take(&mut self.sent);
        let cell = self.cell(key, Some(image));
        self.sent = sent;
        let cell = cell?;
        self.cell_ahead[cell] = true;
        self.uploads.pop()
    }

    /// Gives a small picture that shows soon a cell, and keeps it. Returns whether that took an
    /// upload. Called after everything that shows, so it never takes the place of that.
    pub fn place_soon(&mut self, key: &str, image: &Arc<Image>) -> bool {
        if !self.has_time(image) {
            return true;
        }
        let before = self.uploads.len();
        self.cell(key, Some(image));
        self.uploads.len() > before
    }

    /// How many small pictures there is room for.
    pub fn cells(&self) -> usize {
        (ART_COLUMNS * self.art_rows) as usize
    }

    /// Whether the cell of this picture still shows what [`Painter::place_ahead`] put there. The
    /// same picture was made once more, so it doesn't have to be sent again.
    pub fn adopt(&mut self, key: &str, image: &Arc<Image>) -> bool {
        let Some(&cell) = self.cells.get(key) else { return false };
        let ahead = std::mem::take(&mut self.cell_ahead[cell]);
        if ahead {
            self.cell_art[cell] = Some(Arc::downgrade(image));
        }
        ahead
    }

    /// What a small picture looks like that the graphics chip still has, whether or not its pixels
    /// are in memory. Otherwise it is on [`Painter::vacant`] after this.
    pub fn kept(&mut self, key: &str) -> Option<Print> {
        let cell = self.cell(key, None)?;
        self.cell_print[cell]
    }

    fn cell(&mut self, key: &str, image: Option<&Arc<Image>>) -> Option<usize> {
        let image = image.filter(|i| i.width <= ART_CELL.0 && i.height <= ART_CELL.1);
        let cell = if let Some(&cell) = self.cells.get(key) {
            if let Some(current) = &self.cell_art[cell] {
                self.cell_use[cell].0 = self.frame;
                // Uploaded pixels outlive the CPU cache. A reservation doesn't
                // have that fallback until its first successful upload.
                if image.is_none_or(|new| current.as_ptr() == Arc::as_ptr(new)) {
                    return Some(cell);
                }
            }
            cell
        } else {
            if image.is_none() && self.reserve_frame != Some(self.frame) {
                self.vacant.push(key.to_owned());
                return None;
            }
            let cell = if self.cell_use.len() < (ART_COLUMNS * self.art_rows) as usize {
                self.cell_use.push((self.frame, key.to_owned()));
                self.cell_uv.push([0.0; 4]);
                self.cell_print.push(None);
                self.cell_art.push(None);
                self.cell_ahead.push(false);
                self.cell_use.len() - 1
            } else {
                // Pending art must never evict a usable picture, nor one that has to wait.
                if !self.has_time(image?) {
                    return None;
                }
                // A vacant reservation has no geometry, so even one made
                // this frame can yield to a picture that's ready now.
                let (cell, (used, old)) = self
                    .cell_use
                    .iter()
                    .enumerate()
                    .min_by_key(|(i, (used, _))| (self.cell_art[*i].is_some(), *used))?;
                if *used == self.frame && self.cell_art[cell].is_some() {
                    return None;
                }
                self.cells.remove(old);
                self.cell_use[cell] = (self.frame, key.to_owned());
                cell
            };
            self.cells.insert(key.to_owned(), cell);
            cell
        };
        let image = image?;
        self.cell_use[cell].0 = self.frame;
        if !self.has_time(image) {
            // An older picture of the same thing still shows.
            return self.cell_art[cell].is_some().then_some(cell);
        }
        self.sent += image.width * image.height;
        self.cell_art[cell] = Some(Arc::downgrade(image));
        self.cell_ahead[cell] = false;
        self.cell_print[cell] = Some(Print::of(image));
        let x = cell as u32 % ART_COLUMNS * ART_CELL.0;
        let y = cell as u32 / ART_COLUMNS * ART_CELL.1;
        // Half a pixel in, so filtering never picks up the neighboring picture.
        let across = |v: u32, by: f32| (v as f32 + by) / ART_ATLAS as f32;
        let down = |v: u32, by: f32| (v as f32 + by) / (self.art_rows * ART_CELL.1) as f32;
        self.cell_uv[cell] = [
            across(x, 0.5),
            down(y, 0.5),
            across(x + image.width, -0.5),
            down(y + image.height, -0.5),
        ];
        self.uploads.push(Upload::Art { x, y, image: image.clone() });
        Some(cell)
    }

    /// Whether this frame has time for another new picture. The first one always goes. What has to
    /// wait comes with one of the next frames: they follow at once, because the renderer isn't
    /// settled right after sending something.
    fn has_time(&self, image: &Image) -> bool {
        let size = image.width * image.height;
        // Small covers come many at once, and one that is a few frames late isn't seen.
        let most = if size <= ART_CELL.0 * ART_CELL.1 { COVERS } else { SENDS };
        self.sent == 0 || self.sent + size <= most
    }

    /// Whether a large picture can show in a slot now, because it is there or there is time for it.
    pub(crate) fn takes(&self, slot: usize, image: &Arc<Image>) -> bool {
        self.holds(slot, image) || self.has_time(image)
    }

    /// Whether this picture is in the slot already.
    pub(crate) fn holds(&self, slot: usize, image: &Arc<Image>) -> bool {
        self.pictures[slot].as_ref().is_some_and(|old| Arc::ptr_eq(old, image))
    }

    /// Tells whether the last frame must be drawn again, and forgets it.
    pub fn take_spoiled(&mut self) -> bool {
        std::mem::take(&mut self.spoiled)
    }

    /// Whether another frame must follow this one, so that words that just stopped get sharp.
    pub fn drifts(&self) -> bool {
        self.drifts
    }

    /// Puts a large picture in a slot.
    pub fn picture(&mut self, slot: usize, image: Option<&Arc<Image>>) -> Option<usize> {
        let image = image?;
        let current = &mut self.pictures[slot];
        if !current.as_ref().is_some_and(|old| Arc::ptr_eq(old, image)) {
            *current = Some(image.clone());
            self.sent += image.width * image.height;
            self.uploads.push(Upload::Picture { slot, image: image.clone() });
        }
        Some(slot)
    }

    /// Lets go of the large pictures, so their memory is free, on the graphics chip too.
    pub fn drop_pictures(&mut self) {
        for (slot, art) in self.pictures.iter_mut().enumerate() {
            if slot != PAGE_SLOT && art.take().is_some() {
                self.uploads.extend(nothing().map(|image| Upload::Picture { slot, image }));
            }
        }
    }

    pub fn drop_page_art(&mut self) {
        if self.pictures[PAGE_SLOT].take().is_some() {
            let slot = PAGE_SLOT;
            self.uploads.extend(nothing().map(|image| Upload::Picture { slot, image }));
        }
    }

    /// Draws a manual page.
    pub fn page(&mut self, image: &Arc<Image>, rect: Rect) {
        self.page_cut(image, rect, [0.0, 0.0, 1.0, 1.0], (0.0, 1.0));
    }

    /// Draws a part of a large picture where a page would be, with round corners.
    pub fn page_cut(
        &mut self,
        image: &Arc<Image>,
        rect: Rect,
        uv: [f32; 4],
        (radius, fade): (f32, f32),
    ) {
        self.picture(PAGE_SLOT, Some(image));
        let color = Color::WHITE.alpha(fade);
        self.push(rect, uv, [color; 2], [radius, 0.0, 0.0, KIND_PAGE]);
    }

    /// Shows a character. `large` is for one that fills much of the screen.
    pub fn figure(&mut self, look: &Look, large: bool, area: Rect, pose: Pose) {
        let key = (*look, large);
        let building = !self.models.contains_key(&key)
            && self.builder.as_mut().is_some_and(|builder| builder.ask(key));
        if building {
            // What was there a frame ago stays until the new one is ready.
            self.spoiled = true;
            let near = |old: &&Figure| {
                let (x, y) = (old.area.x - area.x, old.area.y - area.y);
                x.abs() < area.w / 2.0 && y.abs() < area.h / 2.0
            };
            if let Some(old) = self.last.figures.iter().find(near) {
                let figure = avatar::figure(&old.model, area, pose);
                self.figures.push(Figure { clip: self.clip, ..figure });
            }
            return;
        }
        let frame = self.frame;
        let (used, model) =
            self.models.entry(key).or_insert_with(|| (frame, Arc::new(Model::new(look, large))));
        *used = frame;
        let figure = avatar::figure(model, area, pose);
        self.figures.push(Figure { clip: self.clip, ..figure });
    }

    // Objects -----------------------------------------------------------------------------------

    pub fn object(&self, camera: Camera) -> Object {
        Object {
            camera,
            opacity: 1.0,
            shade: Color::WHITE,
            over: None,
            gloss: 0.0,
            well: None,
            late: false,
            planes: Vec::new(),
        }
    }

    /// Adds a plane of `size` to an object. `at` takes it from its own corner to the screen.
    /// Returns how close it is, for planes that are printed on it.
    pub fn plane(
        &mut self,
        object: &mut Object,
        at: &Mat4,
        size: (f32, f32),
        cull: bool,
        paint: Paint,
        color: Color,
    ) -> f32 {
        let (w, h) = size;
        let corners = [[0.0, 0.0, 0.0], [w, 0.0, 0.0], [0.0, h, 0.0], [w, h, 0.0]];
        let (mut corners, depth) = self.project(object.camera, at, corners);
        if cull && away(&corners) {
            return depth;
        }
        if object.over.is_some() {
            // Well in front of what it is printed on, because graphics chips round depth.
            corners.iter_mut().for_each(|corner| corner[2] += PROUD);
            if object.well.is_some() {
                // As close as the opening above it, along the line to the eye. The shader cuts off
                // what the edge of the recess covers.
                let sunk = sunk(object.camera, at, size);
                corners.iter_mut().zip(sunk).for_each(|(corner, by)| corner[2] += by);
            }
        }
        // Prints follow the surface under them, whichever part of it they are on.
        let depth = object.over.unwrap_or(depth);
        let [r, g, b, _] = object.shade.0;
        let shade = Color([r, g, b, 1.0]);
        let alpha = object.opacity * color.0[3];
        let mut hole = 0.0;
        let paint = match paint {
            Paint::Ink(picture) => {
                let side = w.min(h);
                if let Some((glyph, scale)) = self.icon_glyph(&picture, side * object.camera.scale)
                {
                    let unit = scale / object.camera.scale;
                    let b = glyph.bounds;
                    let (left, low) =
                        ((w - side) / 2.0 + b.x * unit, (h + side) / 2.0 + b.y * unit);
                    let place = *at * Mat4::translate(left, low, 0.0);
                    let paint = Paint::Raw { layer: LAYER_GLYPHS, uv: glyph.uv, radius: 0.0 };
                    return self.plane(
                        object,
                        &place,
                        (b.w * unit, b.h * unit),
                        cull,
                        paint,
                        color,
                    );
                }
                paint
            }
            _ => paint,
        };
        let raised = matches!(paint, Paint::Raised(..));
        let (layer, uv, tint, to, mask, radius) = match paint {
            Paint::Skin(picture) => {
                self.need_skin(picture.page);
                let tint = if picture.mask > 0.0 { color } else { shade };
                (picture.page, picture.uv, tint, tint, picture.mask, 0.0)
            }
            Paint::Ink(picture) => {
                self.need_skin(picture.page);
                (picture.page, picture.uv, color, color, -1.0, 0.0)
            }
            Paint::Raised(picture, wide) => {
                self.need_skin(picture.page);
                // How many pixels of the picture a unit has.
                let fine = (picture.uv[2] - picture.uv[0]) / wide.max(1.0);
                (picture.page, picture.uv, color, Color([fine; 4]), -2.0, 0.0)
            }
            Paint::Shade(picture) => {
                self.need_skin(picture.page);
                (picture.page, picture.uv, color, color, -3.0, 0.0)
            }
            Paint::Slot(slot, radius) => {
                (LAYER_PICTURE + slot, [0.0, 0.0, 1.0, 1.0], Color::WHITE, color, 0.0, radius)
            }
            Paint::Fill(from, to, radius) => (LAYER_FILL, [0.0; 4], from, to, 0.0, radius),
            Paint::Raw { layer, uv, radius } => (layer, uv, color, color, 0.0, radius),
            Paint::Ring { layer, uv, radius, hole: inner } => {
                hole = inner;
                (layer, uv, color, color, 0.0, radius)
            }
        };
        let m = &at.0;
        let long = (m[8] * m[8] + m[9] * m[9] + m[10] * m[10]).sqrt().max(1e-6);
        let (mut well, mut across) = ([0.0; 4], [0.0; 4]);
        if let Some(Well { at: mouth, size: (wide, tall), round }) = object.well {
            // From the middle of this plane to the middle of the opening, along its own edges.
            let to = |side: usize, half: f32| {
                let axis = &m[4 * side..4 * side + 3];
                let square: f32 = axis.iter().map(|v| v * v).sum::<f32>().max(1e-9);
                let far: f32 = (0..3).map(|i| axis[i] * (mouth.0[12 + i] - m[12 + i])).sum();
                far / square - half
            };
            well = [to(0, w / 2.0), to(1, h / 2.0), wide / 2.0, tall / 2.0];
            let edge = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-6);
            across = [m[0] / edge, m[1] / edge, m[2] / edge, round.max(GAP + 0.1)];
        }
        if raised {
            let edge = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-6);
            across = [m[0] / edge, m[1] / edge, m[2] / edge, 0.0];
        }
        let quad = Quad {
            corners,
            uv,
            tint: tint.0,
            to: to.0,
            info: [layer as f32, mask, radius, alpha],
            size: [size.0, size.1, hole, 0.0],
            face: [m[8] / long, m[9] / long, m[10] / long, object.gloss],
            eye: object.camera.eye(),
            well,
            across,
        };
        let turn = 2 * u8::from(object.late) + 1;
        object.planes.push((turn, depth, Item::Plane(quad)));
        depth
    }

    /// Takes corners to clip space, and returns their middle depth too.
    fn project(&self, camera: Camera, at: &Mat4, corners: [[f32; 3]; 4]) -> ([[f32; 4]; 4], f32) {
        let Camera { x: ex, y: ey, distance, scale } = camera;
        let (sx, sy) = (2.0 * scale / self.size.0, 2.0 * scale / self.size.1);
        let mut depth = 0.0;
        let corners = corners.map(|[x, y, z]| {
            let m = &at.0;
            let to = |row: usize| m[row] * x + m[row + 4] * y + m[row + 8] * z + m[row + 12];
            let (x, y, z) = (to(0), to(1), to(2));
            depth += z / 4.0;
            if distance > 0.0 {
                let w = ((distance - z) / distance).max(0.05);
                [(x - ex + ex * w) * sx - w, w - (y - ey + ey * w) * sy, z, w]
            } else {
                [x * sx - 1.0, 1.0 - y * sy, z, 1.0]
            }
        });
        (corners, depth)
    }

    /// Adds a soft slab, like a pillow: round corners, and edges that roll off to the back. It fills
    /// `size` from the corner of `at`, and its front lies on that plane.
    pub fn puff(&mut self, object: &mut Object, at: &Mat4, size: (f32, f32), soft: Soft) {
        self.mold(object, at, size, soft, Cut { corners: [soft.radius; 4], ..Cut::default() });
    }

    /// The same with corners of its own, and with what a mold cuts into it. The radius of `soft`
    /// doesn't count here.
    pub fn mold(&mut self, object: &mut Object, at: &Mat4, size: (f32, f32), soft: Soft, cut: Cut) {
        let Soft { depth, edge, color, gloss, matter, wear, .. } = soft;
        let most = size.0.min(size.1) / 2.0;
        let corners = cut.corners.map(|radius| radius.clamp(-most, most));
        let least = corners.iter().fold(most, |least, radius| least.min(radius.abs()));
        let edge = edge.min(least).min(depth / 2.0);
        // From its corner to its middle.
        let area = |[x, y, w, h]: [f32; 4]| {
            [x + (w - size.0) / 2.0, y + (h - size.1) / 2.0, w / 2.0, h / 2.0]
        };
        let ribs = match cut.ribs {
            Ribs::None => [0.0; 4],
            Ribs::Front(place) => area(place),
            Ribs::Pair(place) => {
                let [x, y, w, h] = area(place);
                [x.abs(), y, -w, h]
            }
            Ribs::Contacts(place) => {
                let [x, y, w, h] = area(place);
                [x, y, w, -h]
            }
        };
        let rear = match (cut.rear, cut.inlay) {
            (Some(place), _) => area(place),
            (None, Some(place)) => {
                let [x, y, w, h] = area(place);
                [x, y, w, -h]
            }
            (None, None) => [0.0; 4],
        };
        let arrow = cut.arrow.map_or(0.0, |down| (down - size.1 / 2.0).round().max(0.0));
        let extras = f32::from(u8::from(cut.seam) + 2 * u8::from(cut.foot)) + 4.0 * arrow;
        // The front keeps some of its size.
        let taper = cut.taper.clamp(0.0, 0.8 * most);
        let body = Body {
            look: [matter as u8 as f32, wear, cut.round.max(GAP + 0.1), extras],
            corners,
            well: cut.well.map_or([0.0; 4], area),
            ribs,
            rear,
            ..self.blank(
                object,
                at,
                [size.0, size.1, depth, cut.slope],
                [edge, gloss, SLAB, taper],
                color,
            )
        };
        self.body(object, body);
    }

    /// Adds the shell of a cartridge or card. `at` is its upper left corner, on its front.
    pub fn shell(
        &mut self,
        object: &mut Object,
        at: &Mat4,
        die: Die,
        [w, h, deep]: [f32; 3],
        soft: Soft,
    ) {
        let Soft { depth, color, gloss, matter, wear, .. } = soft;
        let body = Body {
            look: [matter as u8 as f32, wear, 0.0, 0.0],
            ..self.blank(
                object,
                at,
                [w, h, depth, die as u8 as f32],
                [deep, gloss, SHELL, 0.0],
                color,
            )
        };
        self.body(object, body);
    }

    /// Adds a part of a folder around the middle of `at`.
    pub fn fold(
        &mut self,
        object: &mut Object,
        at: &Mat4,
        fold: Fold,
        color: Color,
        inside: Inside,
    ) {
        let grow = at.0[..3].iter().map(|v| v * v).sum::<f32>().sqrt() * object.camera.scale;
        let small = f32::from(u8::from(FOLD_WIDE * grow < FOLD_SMALL));
        let part = f32::from(fold as u8);
        let [first, second, third] = inside.games;
        let blank = self.blank(object, at, [0.0; 4], [0.0, 0.0, FOLD, 0.0], color);
        let body = Body {
            look: [part, inside.open, small, f32::from(inside.finish as u8)],
            corners: first,
            well: second,
            ribs: third,
            rear: inside.turns,
            ..blank
        };
        // The games stand between the two.
        let depth = at.0[14] + if fold == Fold::Tray { -60.0 } else { 60.0 };
        object.planes.push((2 * u8::from(object.late), depth, Item::Body(body)));
    }

    /// Adds a disc of this radius around the middle of `at`, or only the light on one. `foil` is the
    /// color of the side that is read.
    pub fn disc(&mut self, object: &mut Object, at: &Mat4, radius: f32, coat: bool, foil: Color) {
        let at = *at * Mat4::translate(-radius, -radius, 0.0);
        let (side, kind) = (2.0 * radius, if coat { COAT } else { DISC });
        let form = [0.012 * side, 1.0, kind, HOLE * radius];
        let size = [side, side, 0.03 * side, radius];
        let body = self.blank(object, &at, size, form, foil);
        self.body(object, body);
    }

    /// A body with nothing special about it.
    fn blank(
        &self,
        object: &Object,
        at: &Mat4,
        size: [f32; 4],
        form: [f32; 4],
        color: Color,
    ) -> Body {
        let m = &at.0;
        let [r, g, b, a] = color.0;
        Body {
            rows: [0, 1, 2].map(|row| [m[row], m[row + 4], m[row + 8], m[row + 12]]),
            eye: object.camera.eye(),
            size,
            form,
            color: [r, g, b, a * object.opacity],
            corners: [size[3]; 4],
            ..Body::default()
        }
    }

    fn body(&mut self, object: &mut Object, body: Body) {
        let Body { rows, size: [w, h, depth, _], form, look, .. } = body;
        let [x, y, z, own] = rows[2];
        let middle = x * w / 2.0 + y * h / 2.0 - z * depth / 2.0 + own;
        let coat = form[2] == COAT;
        // What is clear comes after what is inside of it.
        let clear = look[0] == Matter::Clear as u8 as f32;
        let middle = if clear { middle + REACH } else { middle };
        let depth = if coat { object.over.unwrap_or(middle) + 1.0 } else { middle };
        let turn = 2 * u8::from(object.late) + u8::from(coat);
        object.planes.push((turn, depth, Item::Body(body)));
    }

    /// Adds a machine with a mesh of its own. `z` is how close its middle is.
    pub fn replica(&mut self, object: &mut Object, z: f32, replica: Replica) {
        let eye = Replica::seen(object.camera);
        self.replicas.push(Replica { eye, ..replica });
        object.planes.push((0, z, Item::Replica(self.replicas.len() - 1)));
    }

    /// Writes text on an object, starting at `x` on the baseline `y` of the plane `at`. `px` is
    /// the size in units.
    pub fn plane_text(
        &mut self,
        object: &mut Object,
        at: &Mat4,
        px: f32,
        x: f32,
        y: f32,
        color: Color,
        text: &str,
    ) {
        let size = (px * object.camera.scale).round().clamp(6.0, 400.0);
        let unit = px / size;
        let mut pen = x;
        for c in text.chars() {
            let Some(glyph) = self.glyph(Weight::of(px), size as u32, c) else { continue };
            if glyph.bounds.w > 0.0 {
                let b = glyph.bounds;
                let place = *at * Mat4::translate(pen + b.x * unit, y + b.y * unit, 0.0);
                let paint = Paint::Raw { layer: LAYER_GLYPHS, uv: glyph.uv, radius: 0.0 };
                self.plane(object, &place, (b.w * unit, b.h * unit), true, paint, color);
            }
            pen += glyph.advance * unit;
        }
    }

    /// Puts a finished object in front of the ones before it.
    pub fn finish(&mut self, mut object: Object) {
        if object.opacity <= 0.003 {
            return;
        }
        // What is solid comes first, so that everything that lies on it blends with it. Stable, so
        // planes at the same depth stay in the order they were added.
        object.planes.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let solid = |item: &Item| match item {
            Item::Body(body) => {
                let clear = body.look[0] == f32::from(Matter::Clear as u8);
                matches!(body.form[2], FOLD | DISC)
                    || matches!(body.form[2], SLAB | SHELL) && !clear
            }
            _ => false,
        };
        // A folder that fades is one thing, and not a pile of parts that shine through each other.
        let fold = |item: &Item| matches!(item, Item::Body(body) if body.form[2] == FOLD);
        let whole = object.opacity < 1.0 && object.planes.iter().any(|(_, _, item)| fold(item));
        let (first, mut blind) = (self.runs.len(), Vec::new());
        if object.opacity >= 1.0 {
            // Nothing shows through these, so the closest goes first. The graphics chip then skips
            // every part of the others that it hides.
            let opaque = |item: &Item| match item {
                Item::Body(body) => {
                    [SLAB, SHELL, FOLD].contains(&body.form[2])
                        && body.color[3] >= 1.0
                        && body.look[0] != f32::from(Matter::Clear as u8)
                }
                Item::Replica(_) => true,
                Item::Plane(_) => false,
            };
            let count = object
                .planes
                .iter()
                .take_while(|(turn, _, item)| *turn == 0 && opaque(item))
                .count();
            object.planes[..count].reverse();
            // The front of a folder hides the most of all.
            let front = |(_, _, item): &(u8, f32, Item)| {
                matches!(item, Item::Body(body)
                    if body.form[2] == FOLD && body.look[0] == Fold::Front as u8 as f32)
            };
            if let Some(at) = object.planes.iter().position(front) {
                object.planes[..=at].rotate_right(1);
            }
        }
        let slot = (self.objects as f32).min(OBJECTS - 1.0);
        self.objects += 1;
        let half = 1.0 / OBJECTS;
        let middle = 1.0 - (2.0 * slot + 1.0) * half;
        let (mut last, mut order) = (f32::NEG_INFINITY, 0.0);
        for (turn, depth, item) in object.planes {
            // Planes in the same place would flicker. The later one is a hair closer.
            order = if turn % 2 == 1 && depth == last { order + 0.0001 } else { 0.0 };
            last = depth;
            let veils = whole && turn == 0 && solid(&item);
            let (kind, from) = match item {
                Item::Plane(mut quad) => {
                    for corner in &mut quad.corners {
                        let near = (corner[2] / REACH).clamp(-0.9, 0.9);
                        corner[2] = middle * corner[3] - half * (near + order * corner[3]);
                    }
                    self.quads.push(quad);
                    (Kind::Planes, self.quads.len() - 1)
                }
                Item::Replica(number) => {
                    self.replicas[number].order = [middle, half, REACH, order];
                    (Kind::Replicas, number)
                }
                Item::Body(mut body) => {
                    body.order = [middle, half, REACH, order];
                    let kind = match body.form[2] {
                        SLAB | SHELL | FOLD => body.mesh(),
                        _ => body.disc_mesh(),
                    };
                    self.bodies.push(body);
                    (kind, self.bodies.len() - 1)
                }
            };
            match self.runs[first..].last_mut() {
                Some(run) if run.kind == kind && run.to == from => run.to += 1,
                _ => self.runs.push(Run { kind, from, to: from + 1, blind: false }),
            }
            if veils {
                blind.push(Run { kind, from, to: from + 1, blind: true });
            }
        }
        self.runs.splice(first..first, blind);
    }

    /// Darkens the ground under what stands on it, below all objects so far. `size` is how wide and
    /// deep it is, and how round its lower corners are. `yaw` is how it is turned. The further it is
    /// lifted off the ground, the softer it gets.
    pub fn contact(
        &mut self,
        camera: Camera,
        [x, y, z]: [f32; 3],
        (yaw, lift): (f32, f32),
        (wide, deep, round): (f32, f32, f32),
        strength: f32,
    ) {
        if strength <= 0.01 {
            return;
        }
        let far = wide.max(deep) / 2.0 + 90.0;
        self.below(Body {
            rows: [[1.0, 0.0, 0.0, x], [0.0, 1.0, 0.0, y], [0.0, 0.0, 1.0, z]],
            eye: camera.eye(),
            size: [far, wide / 2.0, deep / 2.0, 0.0],
            form: [yaw, lift, FLOOR, round],
            color: [0.0, 0.0, 0.0, strength],
            order: BEHIND,
            ..Body::default()
        });
    }

    fn below(&mut self, body: Body) {
        let kind = if body.form[2] == FLOOR { Kind::Floor } else { Kind::Slabs };
        self.bodies.push(body);
        let from = self.bodies.len() - 1;
        self.runs.insert(0, Run { kind, from, to: from + 1, blind: false });
    }

    fn glyph(&mut self, weight: Weight, px: u32, c: char) -> Option<Glyph> {
        let key = (self.fonts.outfit, weight, px, c);
        if let Some(glyph) = self.glyphs.get(&key) {
            return Some(*glyph);
        }
        let (font, id, own) = self.fonts.find(weight, c);
        let scale = PxScale::from(self.fonts.scale(&font, own, weight, px as f32));
        let advance = self.fonts.advance_in(weight, px as f32, c);
        self.cut(key, (font, id), scale, advance)
    }

    /// An icon of Papercraft for a square with this side, and how much larger or smaller than its
    /// pixels it is shown. A key that gives way has another size in every frame, so only some sizes
    /// are made.
    fn icon_glyph(&mut self, picture: &Picture, side: f32) -> Option<(Glyph, f32)> {
        if !self.is_paper() {
            return None;
        }
        let c = papercraft::letter(picture)?;
        let step = match side {
            side if side < 32.0 => 2.0,
            side if side < 96.0 => 4.0,
            _ => 16.0,
        };
        // Never larger than its pixels.
        let px = ((side / step - 0.02).ceil() * step).clamp(6.0, 512.0);
        // No text has these letters.
        let key = (Outfit::Papercraft, Weight::Plain, px as u32, c);
        let glyph = match self.glyphs.get(&key) {
            Some(glyph) => *glyph,
            None => {
                let (font, id) = self.fonts.icon(c)?;
                let scale = PxScale::from(font_scale(&font, px));
                self.cut(key, (font, id), scale, px)?
            }
        };
        Some((glyph, side / px))
    }

    /// Cuts a letter out of its font, and finds a place for it.
    fn cut(
        &mut self,
        key: (Outfit, Weight, u32, char),
        (font, id): (FontArc, GlyphId),
        scale: PxScale,
        advance: f32,
    ) -> Option<Glyph> {
        let mut glyph = Glyph { uv: [0.0; 4], bounds: Rect::default(), advance };
        if let Some(outline) =
            font.outline_glyph(id.with_scale_and_position(scale, point(0.0, 0.0)))
        {
            let bounds = outline.px_bounds();
            let (w, h) = (bounds.width() as u32, bounds.height() as u32);
            if w + 2 > GLYPH_ATLAS.0 || h + 2 > GLYPH_ATLAS.1 {
                return None;
            }
            if self.shelf.x + w + 2 > GLYPH_ATLAS.0 {
                self.shelf = Shelf { x: 0, y: self.shelf.y + self.shelf.height, height: 0 };
            }
            if self.shelf.y + h + 2 > GLYPH_ATLAS.1 {
                // Full. Start over; glyphs already in this frame may show wrong for one frame.
                self.glyphs.clear();
                self.spoiled = true;
                self.shelf = Shelf { x: 0, y: 0, height: 0 };
            }
            let (x, y) = (self.shelf.x, self.shelf.y);
            self.shelf.x += w + 2;
            self.shelf.height = self.shelf.height.max(h + 2);
            // A clear border keeps neighbors from bleeding in.
            let mut pixels = vec![0; ((w + 2) * (h + 2)) as usize];
            outline.draw(|gx, gy, coverage| {
                pixels[((gy + 1) * (w + 2) + gx + 1) as usize] = (coverage.min(1.0) * 255.0) as u8;
            });
            self.uploads.push(Upload::Glyph { x, y, w: w + 2, h: h + 2, pixels });
            let (wide, high) = (GLYPH_ATLAS.0 as f32, GLYPH_ATLAS.1 as f32);
            glyph.uv = [
                x as f32 / wide,
                y as f32 / high,
                (x + w + 2) as f32 / wide,
                (y + h + 2) as f32 / high,
            ];
            glyph.bounds =
                Rect::new(bounds.min.x - 1.0, bounds.min.y - 1.0, w as f32 + 2.0, h as f32 + 2.0);
        }
        self.glyphs.insert(key, glyph);
        Some(glyph)
    }

    /// Draws one line of text with its baseline at `y`, and returns its width.
    pub fn text(&mut self, px: f32, x: f32, y: f32, align: Align, color: Color, text: &str) -> f32 {
        self.write(self.fonts.weight(px), px, (x, y), align, color, text)
    }

    /// Like [`Painter::text`], for what stands back.
    pub fn quiet(
        &mut self,
        px: f32,
        x: f32,
        y: f32,
        align: Align,
        color: Color,
        text: &str,
    ) -> f32 {
        self.write(Weight::Quiet, px, (x, y), align, color, text)
    }

    /// How far a line is from whole pixels. At rest it lies on them, so it is sharp. While it moves
    /// it doesn't jump from one to the next, or it would tremble beside whatever it is printed on.
    fn drift(&mut self, (weight, px): (Weight, u32), at: (f32, f32), text: &str) -> (f32, f32) {
        let mut hasher = std::hash::DefaultHasher::new();
        (text, weight as u8, px).hash(&mut hasher);
        let line = hasher.finish();
        // The same words can be there more than once.
        let count = self.counts.entry(line).or_default();
        *count += 1;
        let key = (line, *count);
        let before = self.lines[1].get(&key).copied();
        self.lines[0].insert(key, at);
        let Some(before) = before else { return (0.0, 0.0) };
        // The slower it gets, the closer it comes to its pixels.
        let speed = (at.0 - before.0).hypot(at.1 - before.1);
        let much = (speed / 0.6).min(1.0);
        let off = (much * (at.0 - at.0.round()), much * (at.1 - at.1.round()));
        self.drifts |= off.0.abs().max(off.1.abs()) > 0.02;
        off
    }

    fn write(
        &mut self,
        weight: Weight,
        px: f32,
        (x, y): (f32, f32),
        align: Align,
        color: Color,
        text: &str,
    ) -> f32 {
        let size = px.round().clamp(6.0, 600.0) as u32;
        let width = self.fonts.width_in(weight, size as f32, text);
        #[cfg(test)]
        WRITTEN.with(|written| {
            if let Some(lines) = written.borrow_mut().as_mut() {
                lines.push(Written { x, y, width, text: text.to_owned() });
            }
        });
        let from = match align {
            Align::Left => x,
            Align::Center => x - width / 2.0,
            Align::Right => x - width,
        };
        let (dx, dy) = self.drift((weight, size), (from, y), text);
        let mut pen = from.round();
        let y = y.round() + dy;
        let mut before = None;
        for c in text.chars() {
            if let Some(before) = before.replace(c) {
                pen += self.fonts.kern(weight, size as f32, before, c);
            }
            let Some(glyph) = self.glyph(weight, size, c) else { continue };
            if glyph.bounds.w > 0.0 {
                let rect = glyph.bounds.offset(pen.round() + dx, y);
                self.push(rect, glyph.uv, [color; 2], [0.0, 0.0, 0.0, KIND_GLYPH]);
            }
            pen += glyph.advance;
        }
        width
    }

    /// One line on a baseline, as strong as `weight` at every size. Returns how wide it is.
    pub(crate) fn line(
        &mut self,
        weight: Weight,
        px: f32,
        at: (f32, f32),
        color: Color,
        text: &str,
    ) -> f32 {
        self.write(weight, px, at, Align::Left, color, text)
    }

    /// Like [`Painter::text`], but shortened to the width and in the middle of the height.
    pub fn text_fit(&mut self, px: f32, rect: Rect, align: Align, color: Color, text: &str) {
        self.write_fit(self.fonts.weight(px), px, rect, align, color, text);
    }

    /// Like [`Painter::text_fit`], for text that grows or shrinks to `goal`: its size and its room
    /// there. It is cut like it will be there, and doesn't jump from pixel to pixel.
    pub fn text_glide(&mut self, px: f32, goal: (f32, f32), rect: Rect, color: Color, text: &str) {
        let (weight, size) = (self.fonts.weight(goal.0), goal.0.round().clamp(6.0, 600.0));
        let (fitted, scale) = (self.fonts.fit(size, text, goal.1), px / size);
        let wide = self.fonts.width_in(weight, size, &fitted) * scale;
        let mut pen = rect.x + (rect.w - wide) / 2.0;
        let y = rect.y + rect.h / 2.0 + px * 0.34;
        let mut before = None;
        for c in fitted.chars() {
            if let Some(before) = before.replace(c) {
                pen += self.fonts.kern(weight, size, before, c) * scale;
            }
            let Some(glyph) = self.glyph(weight, size as u32, c) else { continue };
            let Rect { x: left, y: top, w, h } = glyph.bounds;
            if w > 0.0 {
                let rect = Rect::new(pen + left * scale, y + top * scale, w * scale, h * scale);
                self.push(rect, glyph.uv, [color; 2], [0.0, 0.0, 0.0, KIND_GLYPH]);
            }
            pen += glyph.advance * scale;
        }
    }

    /// Like [`Painter::text_fit`], for what stands back.
    pub fn quiet_fit(&mut self, px: f32, rect: Rect, align: Align, color: Color, text: &str) {
        self.write_fit(Weight::Quiet, px, rect, align, color, text);
    }

    fn write_fit(
        &mut self,
        weight: Weight,
        px: f32,
        rect: Rect,
        align: Align,
        color: Color,
        text: &str,
    ) {
        // Quiet letters are narrower, so what fits for the others fits for them.
        let fitted = self.fonts.fit(px.round(), text, rect.w);
        let x = match align {
            Align::Left => rect.x,
            Align::Center => rect.x + rect.w / 2.0,
            Align::Right => rect.x + rect.w,
        };
        self.write(weight, px, (x, rect.y + rect.h / 2.0 + px * 0.34), align, color, &fitted);
    }
}

/// A body of an object, for tests about what touches what.
#[cfg(test)]
pub(crate) struct Solid {
    /// Takes a point from the body to the screen.
    rows: [[f32; 4]; 3],
    pub size: [f32; 3],
    corners: [f32; 4],
    hole: f32,
}

#[cfg(test)]
impl Object {
    pub(crate) fn solids(&self) -> Vec<Solid> {
        let bodies = self.planes.iter().filter_map(|(_, _, item)| match item {
            Item::Body(body) if body.form[2] != COAT => Some(body),
            _ => None,
        });
        bodies
            .map(|Body { rows, size: [w, h, depth, _], corners, form, .. }| Solid {
                rows: *rows,
                size: [*w, *h, *depth],
                corners: *corners,
                hole: if form[2] == DISC { form[3] } else { 0.0 },
            })
            .collect()
    }
}

#[cfg(test)]
impl Solid {
    /// Only a place, to look at points from.
    pub fn frame(at: &Mat4) -> Self {
        let m = &at.0;
        let rows = [0, 1, 2].map(|row| [m[row], m[row + 4], m[row + 8], m[row + 12]]);
        Self { rows, size: [0.0; 3], corners: [0.0; 4], hole: 0.0 }
    }

    /// Takes a point from the screen to the body.
    pub fn own(&self, point: [f32; 3]) -> [f32; 3] {
        [0, 1, 2].map(|axis| {
            let long: f32 = self.rows.iter().map(|row| row[axis] * row[axis]).sum();
            (0..3).map(|i| self.rows[i][axis] * (point[i] - self.rows[i][3])).sum::<f32>() / long
        })
    }

    /// How deep a point is inside, or how far outside if below zero. In units of the screen.
    pub fn depth(&self, point: [f32; 3]) -> f32 {
        let [x, y, z] = self.own(point);
        let [w, h, d] = self.size;
        let corner = match (x < w / 2.0, y < h / 2.0) {
            (true, true) => self.corners[0],
            (false, true) => self.corners[1],
            (false, false) => self.corners[2],
            (true, false) => self.corners[3],
        };
        let round = corner.abs();
        let q = [(x - w / 2.0).abs() - w / 2.0 + round, (y - h / 2.0).abs() - h / 2.0 + round];
        let away = q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0) - round;
        let long = self.rows.iter().map(|row| row[2] * row[2]).sum::<f32>().sqrt();
        let hole = (x - w / 2.0).hypot(y - h / 2.0) - self.hole;
        (-away).min(-z).min(z + d).min(if self.hole > 0.0 { hole } else { f32::MAX }) * long
    }

    /// Points all over its surface.
    pub fn points(&self) -> Vec<[f32; 3]> {
        const FINE: usize = 14;
        let [w, h, d] = self.size;
        let mut points = Vec::new();
        for x in 0..=FINE {
            for y in 0..=FINE {
                for z in [0.0, 0.5, 1.0] {
                    let part = |i: usize| i as f32 / FINE as f32;
                    let own = [w * part(x), h * part(y), -d * z];
                    let to = |row: [f32; 4]| {
                        row[0] * own[0] + row[1] * own[1] + row[2] * own[2] + row[3]
                    };
                    let point = self.rows.map(to);
                    if self.depth(point) > -0.01 {
                        points.push(point);
                    }
                }
            }
        }
        points
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_that_fades_hides_its_own_inside() {
        let mut p = Painter::with_rows(Fonts::new(None), 1);
        let camera = Camera { x: 0.0, y: 0.0, distance: 900.0, scale: 1.0 };
        let mut draw = |opacity: f32| {
            p.begin(800.0, 600.0);
            let mut object = p.object(camera);
            object.opacity = opacity;
            let at = Mat4::translate(150.0, 100.0, 0.0);
            p.fold(&mut object, &at, Fold::Tray, Color::WHITE, Inside::default());
            p.disc(&mut object, &at, 50.0, false, Color::WHITE);
            p.fold(&mut object, &at, Fold::Front, Color::WHITE, Inside::default());
            p.finish(object);
            p.runs.iter().map(|run| (run.kind, run.blind)).collect::<Vec<_>>()
        };
        let [tray, front] = [Fold::Tray, Fold::Front].map(|fold| Kind::Folds(fold, true));
        let solid = [(front, false), (tray, false), (Kind::SmallDiscs, false)];
        assert_eq!(draw(1.0), solid, "what hides the most comes first");
        let parts = [tray, Kind::SmallDiscs, front];
        let twice = [true, false].map(|blind| parts.map(|kind| (kind, blind))).concat();
        assert_eq!(draw(0.5), twice, "all of its depth, and then what is left to see");
    }

    #[test]
    fn delayed_shelf_art_uses_layout_order_without_sampling_empty_cells() {
        let mut p = Painter::with_rows(Fonts::new(None), 1);
        let image = Arc::new(Image::new(4, 4, vec![200; 64]).unwrap());
        p.begin(200., 200.);
        assert_eq!(p.cell("cold", None), None);
        assert_eq!(p.cell("warm", Some(&image)), Some(0));
        p.reserve_next_layout();
        p.begin(200., 200.);
        let uploads = p.uploads.len();
        assert_eq!(p.fill_uv("first", None, 1.), None);
        assert_eq!(p.fill_uv("first", None, 1.), None);
        assert_eq!(p.uploads.len(), uploads);
        assert_eq!(p.cell("second", Some(&image)), Some(2));
        p.begin(200., 200.);
        assert_eq!(p.cell("late", None), None);
        assert_eq!(p.cells.len(), 3);
        assert_eq!(p.cell("first", None), None);
        assert_eq!(p.cell("first", Some(&image)), Some(1));
        let uploads = p.uploads.len();
        assert_eq!(p.cell("first", Some(&image)), Some(1));
        assert_eq!(p.uploads.len(), uploads);
        p.uploads.clear();
        drop(image);
        assert!(p.cell_art[0].as_ref().unwrap().upgrade().is_none());
        assert_eq!(p.cell("warm", None), Some(0));
        p.reserve_next_layout();
        p.begin(200., 200.);
        assert_eq!(p.cell("pending", None), None);
        p.reset_textures();
        assert!(p.cells.is_empty());
        assert_eq!(p.cell("warm", None), None);
        assert_eq!(p.cell("pending", None), None);
    }

    #[test]
    fn words_glide_with_what_they_are_printed_on_and_rest_on_whole_pixels() {
        let mut p = Painter::new(Fonts::new(None));
        // From a frame to the next, where the first letter of a word is.
        let mut write = |x: f32| {
            p.begin(400., 400.);
            p.text(20.0, x, 50.0, Align::Left, Color::WHITE, "Hi");
            p.sprites.last().expect("letters").rect[0]
        };
        let rest = write(100.4);
        assert_eq!(rest, write(100.4));
        assert_eq!(rest, write(100.4), "it stays");
        let steps: Vec<f32> = (1..=10).map(|step| write(100.4 + 1.3 * step as f32)).collect();
        for pair in steps.windows(2) {
            assert!((pair[1] - pair[0] - 1.3).abs() < 0.01, "it trembles: {steps:?}");
        }
        // Slower and slower, and then sharp again.
        let last = write(113.71);
        assert!((last - steps[9]).abs() < 0.6);
        assert_eq!(write(113.71) - rest, 14.0);
    }

    #[test]
    fn a_line_is_as_strong_on_every_screen() {
        use crate::app::{App, Screen};
        let app = |w: f32, h: f32| {
            let mut app = App::new(crate::prefs::Prefs::default(), Fonts::new(None));
            app.resize(Screen::Lower, w, h);
            app
        };
        let mut p = Painter::new(Fonts::new(None));
        let mut strong = |w: f32, h: f32| {
            let mut app = app(w, h);
            app.draw(Screen::Lower, &mut p, 1.0);
            let c = crate::layout::lower(&app);
            [10.0, 12.8, 14.0, 14.5, 19.0, 27.0].map(|size| p.fonts.weight(size * c))
        };
        use Weight::{Plain, Title};
        let thor = strong(1240.0, 1080.0);
        assert_eq!(thor, [Plain, Plain, Plain, Title, Title, Title]);
        for (w, h) in [(640.0, 480.0), (960.0, 720.0), (1280.0, 960.0), (2480.0, 2160.0)] {
            assert_eq!(strong(w, h), thor, "{w}x{h}");
        }
    }

    #[test]
    fn a_frame_sends_only_what_it_has_time_for() {
        let mut p = Painter::with_rows(Fonts::new(None), 1);
        let make =
            |w: u32, h: u32| Arc::new(Image::new(w, h, vec![9; (4 * w * h) as usize]).unwrap());
        let (large, other) = (make(704, 1024), make(704, 1024));
        let small: Vec<_> = (0..5).map(|_| make(408, 512)).collect();
        let keys = ["a", "b", "c", "d", "e"];
        p.begin(200., 200.);
        assert!(p.takes(1, &large));
        p.picture(1, Some(&large));
        assert!(p.takes(1, &large), "it is there already");
        assert!(!p.takes(2, &other), "a second large one waits");
        let shown = |p: &mut Painter| {
            let all = keys.iter().zip(&small);
            all.filter(|(key, image)| p.cell(key, Some(*image)).is_some()).count()
        };
        assert_eq!(shown(&mut p), 0, "beside a large one");
        p.begin(200., 200.);
        assert_eq!(shown(&mut p), 4);
        assert!(!p.takes(2, &other));
        p.begin(200., 200.);
        assert_eq!(shown(&mut p), 5, "the last one");
        assert!(p.takes(2, &other));
        // However large, the first one goes.
        p.begin(200., 200.);
        assert!(p.takes(2, &make(2000, 2000)));
    }

    #[test]
    fn a_picture_placed_ahead_shows_without_its_pixels_and_is_sent_once() {
        let mut p = Painter::with_rows(Fonts::new(None), 1);
        let make = || Arc::new(Image::new(4, 4, vec![200; 64]).unwrap());
        p.begin(200., 200.);
        let first = make();
        assert!(matches!(p.place_ahead("a", &first), Some(Upload::Art { .. })));
        assert!(p.place_ahead("a", &first).is_none(), "it has its place");
        assert!(!p.uploads.iter().any(|u| matches!(u, Upload::Art { .. })));
        drop(first);
        p.begin(200., 200.);
        assert_eq!((p.cell("a", None), p.cell("z", None)), (Some(0), None));
        assert_eq!(p.vacant(), ["z"]);
        let again = make();
        assert!(p.adopt("a", &again));
        assert!(!p.adopt("a", &again), "only once");
        let uploads = p.uploads.len();
        assert_eq!(p.cell("a", Some(&again)), Some(0));
        assert_eq!(p.uploads.len(), uploads);
        // Reserved places keep their order, whatever is ready first.
        p.reserve(&["x".to_owned(), "a".to_owned(), "y".to_owned()]);
        assert_eq!((p.cells["x"], p.cells["a"], p.cells["y"]), (1, 0, 2));
        assert!(p.place_ahead("y", &again).is_some());
        assert_eq!((p.cell("y", None), p.cell("x", None)), (Some(2), None));
        // A lost display has nothing to adopt, and a full page of pictures has no room.
        assert!(p.place_ahead("b", &again).is_some());
        p.reset_textures();
        assert!(!p.adopt("b", &again));
        p.begin(200., 200.);
        for i in 0..ART_COLUMNS {
            assert_eq!(p.cell(&i.to_string(), Some(&again)), Some(i as usize));
        }
        assert!(p.place_ahead("c", &again).is_none());
        assert_eq!(p.cell("0", None), Some(0));
    }

    #[test]
    fn a_place_filled_ahead_is_adopted_only_while_it_still_shows_those_pixels() {
        let mut p = Painter::with_rows(Fonts::new(None), 1);
        let make = |tone| Arc::new(Image::new(4, 4, vec![tone; 64]).unwrap());
        p.begin(200., 200.);
        assert!(p.place_ahead("a", &make(1)).is_some());
        // Another picture of the same game came to that place in the meantime.
        let found = make(2);
        assert_eq!(p.cell("a", Some(&found)), Some(0));
        let printed = make(1);
        assert!(!p.adopt("a", &printed), "the found picture is there, not the printed one");
        p.uploads.clear();
        assert_eq!(p.cell("a", Some(&printed)), Some(0));
        assert_eq!(p.uploads.len(), 1, "so the printed one is sent");
    }

    #[test]
    fn a_ready_picture_can_take_the_last_unfilled_reservation() {
        let mut p = Painter::with_rows(Fonts::new(None), 1);
        let image = Arc::new(Image::new(4, 4, vec![100; 64]).unwrap());
        p.reserve_next_layout();
        p.begin(200., 200.);
        let last = ART_COLUMNS as usize - 1;
        for i in 0..last {
            assert_eq!(p.cell(&i.to_string(), Some(&image)), Some(i));
        }
        assert_eq!(p.cell("pending", None), None);
        assert_eq!(p.cells.get("pending"), Some(&last));
        assert_eq!(p.cell("ready", Some(&image)), Some(last));
        assert!(!p.cells.contains_key("pending"));
        assert_eq!(p.cell("pending", None), None);
        assert_eq!(p.cell("pending", Some(&image)), None);
        assert_eq!(p.cell("ready", None), Some(last));
    }

    #[test]
    fn reservations_do_not_evict_art_or_overwrite_the_current_frame() {
        let mut p = Painter::with_rows(Fonts::new(None), 1);
        let image = Arc::new(Image::new(4, 4, vec![100; 64]).unwrap());
        p.begin(200., 200.);
        for i in 0..ART_COLUMNS {
            assert_eq!(p.cell(&i.to_string(), Some(&image)), Some(i as usize));
        }
        p.reserve_next_layout();
        p.begin(200., 200.);
        assert_eq!(p.cell("late", None), None);
        assert!(!p.cells.contains_key("late"));
        for i in 0..ART_COLUMNS {
            assert_eq!(p.cell(&i.to_string(), None), Some(i as usize));
        }
        assert_eq!(p.cell("late", Some(&image)), None);
        p.begin(200., 200.);
        assert_eq!(p.cell("late", Some(&image)), Some(0));
        assert_eq!(p.cell("0", None), None);
    }

    #[test]
    fn a_small_picture_keeps_its_shape_in_any_atlas() {
        for rows in ART_ROWS {
            let mut p = Painter::with_rows(Fonts::new(None), rows);
            p.begin(1000.0, 1000.0);
            let image = Image::new(400, 400, vec![200; 400 * 400 * 4]).map(Arc::new);
            assert!(p.art("small:a", image.as_ref(), Rect::new(0.0, 0.0, 50.0, 100.0), 0.0, 1.0));
            let [left, top, right, bottom] = p.sprites[0].uv;
            let wide = (right - left) * ART_ATLAS as f32;
            let high = (bottom - top) * (rows * ART_CELL.1) as f32;
            assert!((high - 399.0).abs() < 0.1 && (high / wide - 2.0).abs() < 0.01);
        }
    }

    #[test]
    fn a_character_only_takes_memory_while_it_shows() {
        let mut p = Painter::new(Fonts::new(None));
        let area = Rect::new(0.0, 0.0, 100.0, 100.0);
        let mut look = avatar::START;
        for color in 0..9 {
            p.begin(100.0, 100.0);
            look[avatar::SHIRT] = color;
            p.figure(&look, true, area, Pose::default());
            p.figure(&look, false, area, Pose::default());
        }
        // The one before stays until the next frame knows that it isn't needed.
        assert_eq!(p.models.keys().filter(|(_, large)| *large).count(), 2);
        p.begin(100.0, 100.0);
        p.begin(100.0, 100.0);
        assert!(p.models.is_empty());
    }

    #[test]
    fn no_frame_waits_for_a_new_character() {
        let mut p = Painter::new(Fonts::new(None)).build_ahead();
        let area = Rect::new(0.0, 0.0, 100.0, 100.0);
        // Draws until the character with this look shows. Returns what each frame before it had.
        let show = |p: &mut Painter, look: &Look| {
            let mut before = Vec::new();
            for _ in 0..2000 {
                p.begin(100.0, 100.0);
                p.figure(look, true, area, Pose::default());
                if !p.take_spoiled() {
                    assert_eq!(p.figures.len(), 1);
                    return before;
                }
                before.push(p.figures.first().map(|figure| figure.model.clone()));
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            panic!("it never came");
        };
        let mut look = avatar::START;
        let before = show(&mut p, &look);
        assert!(!before.is_empty() && before.iter().all(Option::is_none));
        let first = p.figures[0].model.clone();
        look[avatar::SHIRT] += 1;
        let before = show(&mut p, &look);
        assert!(!before.is_empty());
        let stays = |old: &Option<Arc<Model>>| old.as_ref().is_some_and(|o| Arc::ptr_eq(o, &first));
        assert!(before.iter().all(stays));
        assert!(!Arc::ptr_eq(&p.figures[0].model, &first));
        // A lost context doesn't take that away.
        p.reset_textures();
        assert!(p.builder.is_some());
    }

    #[test]
    fn what_lies_on_a_solid_part_is_drawn_after_it() {
        let mut p = Painter::new(Fonts::new(None));
        p.size = (1920.0, 1080.0);
        let at = Mat4::translate(200.0, 100.0, 0.0) * Mat4::rotate_y(0.5);
        let mut object = p.object(Camera { x: 350.0, y: 197.0, distance: 900.0, scale: 2.74 });
        // It is printed first, and further back than parts of the front.
        let print = at * Mat4::translate(2.0, 2.0, 0.3);
        let paint = Paint::Fill(Color::WHITE, Color::WHITE, 0.0);
        p.plane(&mut object, &print, (9.0, 9.0), true, paint, Color::WHITE);
        let soft = Soft { depth: 9.0, radius: 8.0, edge: 4.0, color: Color::WHITE, ..Soft::PLAIN };
        p.puff(&mut object, &at, (90.0, 90.0), soft);
        p.puff(&mut object, &(at * Mat4::translate(0.0, 0.0, 9.0)), (50.0, 50.0), soft);
        p.finish(object);
        let slabs = Run { kind: Kind::Middle, from: 0, to: 2, blind: false };
        let planes = Run { kind: Kind::Planes, from: 0, to: 1, blind: false };
        assert_eq!(p.runs, [slabs, planes]);
    }

    #[test]
    fn a_mold_tells_the_shader_what_it_cut() {
        let mut p = Painter::new(Fonts::new(None));
        p.size = (1920.0, 1080.0);
        let mut object = p.object(Camera { x: 350.0, y: 197.0, distance: 900.0, scale: 3.0 });
        let soft = Soft { depth: 9.0, edge: 2.0, ..Soft::PLAIN };
        let cut = Cut {
            corners: [6.0; 4],
            seam: true,
            foot: true,
            arrow: Some(80.0),
            inlay: Some([10.0, 10.0, 40.0, 20.0]),
            ..Cut::default()
        };
        p.mold(&mut object, &Mat4::IDENTITY, (100.0, 100.0), soft, cut);
        // The print on the back needs the place of the name.
        let cut = Cut { rear: Some([10.0, 10.0, 80.0, 80.0]), ..cut };
        p.mold(&mut object, &Mat4::IDENTITY, (50.0, 50.0), soft, cut);
        p.mold(&mut object, &Mat4::IDENTITY, (13.0, 13.0), soft, cut);
        p.finish(object);
        // What is in front is drawn first.
        assert_eq!(p.bodies[2].look[3], 1.0 + 2.0 + 4.0 * 30.0);
        assert_eq!(p.bodies[2].rear, [-20.0, -30.0, 20.0, -10.0]);
        assert!(p.bodies[1].rear[3] > 0.0);
        // Smaller ones make do with a coarser mesh.
        let kinds = p.runs.iter().map(|run| run.kind).collect::<Vec<_>>();
        assert_eq!(kinds, [Kind::Small, Kind::Middle, Kind::Slabs]);
    }

    #[test]
    fn only_a_large_disc_needs_the_fine_mesh() {
        let mut p = Painter::new(Fonts::new(None));
        for (radius, scale, kind) in [
            (100.0, 0.8, Kind::SmallDiscs),
            (100.0, 1.59, Kind::SmallDiscs),
            (100.0, 1.61, Kind::Discs),
        ] {
            let mut object = p.object(Camera { x: 0.0, y: 0.0, distance: 900.0, scale });
            p.disc(&mut object, &Mat4::rotate_z(0.4), radius, false, Color::WHITE);
            p.finish(object);
            assert_eq!(p.runs.last().map(|run| run.kind), Some(kind), "{scale}");
        }
    }

    #[test]
    fn a_large_part_with_sharp_corners_needs_no_fine_mesh() {
        let mut p = Painter::new(Fonts::new(None));
        let mut object = p.object(Camera { x: 350.0, y: 197.0, distance: 900.0, scale: 3.0 });
        let soft = Soft { depth: 9.0, edge: 1.0, ..Soft::PLAIN };
        for corner in [2.0, 9.0] {
            let cut = Cut { corners: [corner; 4], ..Cut::default() };
            p.mold(&mut object, &Mat4::IDENTITY, (200.0, 100.0), soft, cut);
        }
        p.finish(object);
        let mut kinds = p.bodies.iter().map(Body::mesh).collect::<Vec<_>>();
        kinds.sort_by_key(|kind| *kind != Kind::Small);
        assert_eq!(kinds, [Kind::Small, Kind::Slabs]);
    }
}

/// Text drawn by the painter, kept only while a test asks for it.
#[cfg(test)]
pub(crate) struct Written {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub text: String,
}

#[cfg(test)]
thread_local! {
    pub(crate) static WRITTEN: std::cell::RefCell<Option<Vec<Written>>> =
        const { std::cell::RefCell::new(None) };
}

//! Collects what one screen shows: the wallpaper, flat sprites, and objects made of planes.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::{Arc, Weak};

use ab_glyph::{Font, PxScale, point};

use crate::art::Image;
use crate::avatar::{self, Figure, Look, Model, Pose};
use crate::geometry::{Mat4, Rect};
use crate::passage::Passage;
use crate::scene::Scene;
use crate::skin::{Mould, Picture, Skin};
use crate::skin_data::PAGES;
use crate::text::{Fonts, font_scale};
use crate::theme::Color;
use crate::wave::Waves;

pub const GLYPH_ATLAS: u32 = 1024;
pub const ART_ATLAS: u32 = 2048;
/// Largest picture in the art atlas.
pub const ART_CELL: (u32, u32) = (200, 256);
const ART_COLUMNS: u32 = ART_ATLAS / ART_CELL.0;
const ART_CELLS: usize = (ART_COLUMNS * (ART_ATLAS / ART_CELL.1)) as usize;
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

/// Textures that a plane can show. The skin pages come first.
pub const LAYER_GLYPHS: usize = PAGES.len();
pub const LAYER_ART: usize = LAYER_GLYPHS + 1;
pub const LAYER_PICTURE: usize = LAYER_ART + 1;
/// A plain color that turns into another one from left to right.
pub const LAYER_FILL: usize = LAYER_PICTURE + PICTURES;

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
    /// Width and height, for the corners, and what [`FACE`] and [`WALL`] need.
    pub size: [f32; 4],
}

/// In place of the corner radius: a part of a round face. The last two of `size` then say how far
/// its upper and lower corners are from the sides, in pixels of the page.
pub const FACE: f32 = -1.0;
/// In place of the corner radius: a part of a rim. The last two of `size` then hold the light on
/// its left and right side, below zero for shade.
pub const WALL: f32 = -2.0;
/// In place of the corner radius: the inside of a shell, which ends where its picture gets thin.
pub const CORE: f32 = -3.0;
/// A smooth surface without a picture. Its corners carry the way they face instead.
pub const PUFF: f32 = -4.0;
/// Every round corner is this many flat pieces.
const BEND: usize = 6;
/// And a disc this many.
const DISC: usize = 96;

/// One side of a solid part.
#[derive(Clone, Copy)]
struct Facet {
    picture: Picture,
    uv: [f32; 4],
    kind: f32,
    extra: [f32; 2],
}

/// A point on the edge of a solid part.
#[derive(Clone, Copy)]
struct Post {
    at: (f32, f32),
    /// Sine and cosine of the direction that it faces.
    faces: (f32, f32),
}

/// Whether a plane in clip space shows its back.
fn away(corners: &[[f32; 4]; 4]) -> bool {
    let [(ax, ay), (bx, by), (cx, cy), _] = corners.map(|c| (c[0] / c[3], c[1] / c[3]));
    // Up is positive here, so a plane that faces the eye runs clockwise.
    (bx - ax) * (cy - ay) - (by - ay) * (cx - ax) > 0.0
}

/// What a plane shows.
#[derive(Debug, Clone, Copy)]
pub enum Paint {
    Skin(Picture),
    /// The inside of a shell: solid, and without its soft edge.
    Core(Picture),
    /// The shape of a piece of the skin, in one color.
    Ink(Picture),
    /// A large picture, with its corner radius.
    Slot(usize, f32),
    Fill(Color, Color, f32),
    Raw {
        layer: usize,
        uv: [f32; 4],
        radius: f32,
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
    /// Enough corners for a large one.
    pub fine: bool,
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

/// An object that is being put together.
pub struct Object {
    camera: Camera,
    pub opacity: f32,
    /// Everything on it that has no color of its own is multiplied with this.
    pub shade: Color,
    /// The depth of a surface that the next planes are printed on.
    pub over: Option<f32>,
    /// What follows fades by itself, so everything behind it has to be there already.
    pub late: bool,
    /// Whose turn it is to be drawn, how close they are, and the planes themselves.
    planes: Vec<(u8, f32, Quad)>,
}

/// Objects per screen. Each one gets its own range of depth, so later ones cover earlier ones.
const OBJECTS: f32 = 96.0;
/// Planes of one object are at most this far from its middle.
const REACH: f32 = 420.0;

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
    pub quad_clip: Rect,
    pub figures: &'a [Figure],
}

/// The frame before this one, for the passage to another page.
#[derive(Default)]
struct Last {
    size: (f32, f32),
    sprites: Vec<Sprite>,
    split: usize,
    over: usize,
    quads: Vec<Quad>,
    quad_clip: Rect,
    figures: Vec<Figure>,
}

pub struct Painter {
    pub fonts: Fonts,
    /// Screen size in pixels.
    pub size: (f32, f32),
    pub sprites: Vec<Sprite>,
    /// The wallpaper, behind everything else.
    pub waves: Option<Waves>,
    pub scene: Option<Scene>,
    /// Another page is coming in.
    pub passage: Option<Passage>,
    last: Last,
    /// Sprites before this index are behind the objects.
    pub split: usize,
    /// The first sprite in front of the figures.
    pub over: usize,
    /// Every object's planes, from far to near.
    pub quads: Vec<Quad>,
    /// The part of the screen that objects can cover.
    pub quad_clip: Rect,
    pub uploads: Vec<Upload>,
    /// Characters in front of everything else.
    pub figures: Vec<Figure>,
    /// Finished characters, with the frame that last used each.
    models: HashMap<(Look, bool), (u64, Arc<Model>)>,
    clip: Rect,
    glyphs: HashMap<(u32, char), Glyph>,
    shelf: Shelf,
    /// Atlas cell by picture. A cell remembers the frame that last used it.
    cells: HashMap<String, usize>,
    cell_use: Vec<(u64, String)>,
    cell_uv: Vec<[f32; 4]>,
    /// What each cell shows, to notice when a better picture replaces it.
    cell_art: Vec<Weak<Image>>,
    /// The glyph atlas started over during this frame, so some text may show wrong.
    spoiled: bool,
    pictures: [Option<Arc<Image>>; PICTURES],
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

impl Painter {
    pub fn new(fonts: Fonts) -> Self {
        Self {
            fonts,
            size: (1.0, 1.0),
            sprites: Vec::new(),
            waves: None,
            scene: None,
            passage: None,
            last: Last::default(),
            split: 0,
            over: 0,
            quads: Vec::new(),
            quad_clip: Rect::default(),
            uploads: Vec::new(),
            figures: Vec::new(),
            models: HashMap::new(),
            clip: Rect::default(),
            glyphs: HashMap::new(),
            shelf: Shelf { x: 0, y: 0, height: 0 },
            cells: HashMap::new(),
            cell_use: Vec::new(),
            cell_uv: Vec::new(),
            cell_art: Vec::new(),
            spoiled: false,
            pictures: Default::default(),
            game_slot: GAME_SLOT,
            skins: [false; PAGES.len()],
            objects: 0,
            frame: 0,
        }
    }

    /// Starts a frame. Keeps every buffer, so steady browsing doesn't allocate.
    pub fn begin(&mut self, width: f32, height: f32) {
        let frame = self.frame;
        if self.figures.is_empty() {
            self.models.clear();
        }
        let last = &mut self.last;
        (last.size, last.split, last.over) = (self.size, self.split, self.over);
        last.quad_clip = self.quad_clip;
        std::mem::swap(&mut last.sprites, &mut self.sprites);
        std::mem::swap(&mut last.quads, &mut self.quads);
        std::mem::swap(&mut last.figures, &mut self.figures);
        self.size = (width, height);
        self.sprites.clear();
        self.quads.clear();
        self.figures.clear();
        self.objects = 0;
        self.waves = None;
        self.scene = None;
        self.passage = None;
        self.uploads.clear();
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
        self.frame += 1;
    }

    pub fn shown(&self) -> Frame<'_> {
        Frame {
            size: self.size,
            sprites: &self.sprites,
            split: self.split,
            over: self.over,
            quads: &self.quads,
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
            quad_clip: last.quad_clip,
            figures: &last.figures,
        })
    }

    /// Forgets every texture, for a renderer that lost its graphics context.
    pub fn reset_textures(&mut self) {
        *self = Self::new(self.fonts.clone());
    }

    /// Everything after this call is drawn in front of the objects.
    pub fn foreground(&mut self) {
        self.split = self.sprites.len();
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

    fn push(&mut self, rect: Rect, uv: [f32; 4], colors: [Color; 2], shape: [f32; 4]) {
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
        self.push(rect, [0.0; 4], [top, bottom], [radius, 0.0, 0.0, KIND_FILL]);
    }

    /// A blurred shape for shadows and pools of light.
    pub fn soft(&mut self, rect: Rect, radius: f32, blur: f32, color: Color) {
        self.push(rect, [0.0; 4], [color; 2], [radius, blur, 0.0, KIND_FILL]);
    }

    pub fn stroke(&mut self, rect: Rect, radius: f32, width: f32, color: Color) {
        self.push(rect, [0.0; 4], [color; 2], [radius, width, 0.0, KIND_STROKE]);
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

    /// The part of a small picture that fills a shape of this width to height.
    fn fill_uv(&mut self, key: &str, image: Option<&Arc<Image>>, aspect: f32) -> Option<[f32; 4]> {
        let cell = self.cell(key, image)?;
        let [u0, v0, u1, v1] = self.cell_uv[cell];
        let (w, h) = (u1 - u0, v1 - v0);
        let aspect = (w / h) / aspect;
        let (trim_x, trim_y) = if aspect > 1.0 {
            (w * (1.0 - 1.0 / aspect) / 2.0, 0.0)
        } else {
            (0.0, h * (1.0 - aspect) / 2.0)
        };
        Some([u0 + trim_x, v0 + trim_y, u1 - trim_x, v1 - trim_y])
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

    fn cell(&mut self, key: &str, image: Option<&Arc<Image>>) -> Option<usize> {
        let image = image.filter(|i| i.width <= ART_CELL.0 && i.height <= ART_CELL.1);
        let known = self.cells.get(key).copied();
        if let Some(cell) = known {
            self.cell_use[cell].0 = self.frame;
            if image.is_none_or(|new| self.cell_art[cell].as_ptr() == Arc::as_ptr(new)) {
                return known;
            }
        }
        let image = image?;
        let cell = if let Some(cell) = known {
            cell
        } else if self.cell_use.len() < ART_CELLS {
            self.cell_use.push((0, String::new()));
            self.cell_uv.push([0.0; 4]);
            self.cell_art.push(Weak::new());
            self.cell_use.len() - 1
        } else {
            // Replace the picture that has been off screen the longest.
            let (cell, (used, _)) =
                self.cell_use.iter().enumerate().min_by_key(|(_, (used, _))| *used)?;
            if *used == self.frame {
                return None;
            }
            cell
        };
        self.cell_art[cell] = Arc::downgrade(image);
        let old = std::mem::replace(&mut self.cell_use[cell], (self.frame, key.to_owned()));
        self.cells.remove(&old.1);
        self.cells.insert(key.to_owned(), cell);
        let x = cell as u32 % ART_COLUMNS * ART_CELL.0;
        let y = cell as u32 / ART_COLUMNS * ART_CELL.1;
        // Half a pixel in, so filtering never picks up the neighboring picture.
        let edge = |v: u32, by: f32| (v as f32 + by) / ART_ATLAS as f32;
        self.cell_uv[cell] =
            [edge(x, 0.5), edge(y, 0.5), edge(x + image.width, -0.5), edge(y + image.height, -0.5)];
        self.uploads.push(Upload::Art { x, y, image: image.clone() });
        Some(cell)
    }

    /// Tells whether the last frame must be drawn again, and forgets it.
    pub fn take_spoiled(&mut self) -> bool {
        std::mem::take(&mut self.spoiled)
    }

    /// Puts a large picture in a slot.
    pub fn picture(&mut self, slot: usize, image: Option<&Arc<Image>>) -> Option<usize> {
        let image = image?;
        let current = &mut self.pictures[slot];
        if !current.as_ref().is_some_and(|old| Arc::ptr_eq(old, image)) {
            *current = Some(image.clone());
            self.uploads.push(Upload::Picture { slot, image: image.clone() });
        }
        Some(slot)
    }

    /// Lets go of the large pictures, so their memory is free.
    pub fn drop_pictures(&mut self) {
        for (slot, art) in self.pictures.iter_mut().enumerate() {
            if slot != PAGE_SLOT {
                *art = None;
            }
        }
    }

    pub fn drop_page_art(&mut self) {
        self.pictures[PAGE_SLOT] = None;
    }

    /// Draws a manual page.
    pub fn page(&mut self, image: &Arc<Image>, rect: Rect) {
        self.picture(PAGE_SLOT, Some(image));
        self.push(rect, [0.0, 0.0, 1.0, 1.0], [Color::WHITE; 2], [0.0, 0.0, 0.0, KIND_PAGE]);
    }

    /// Shows a character. `large` is for one that fills much of the screen.
    pub fn figure(&mut self, look: &Look, large: bool, area: Rect, pose: Pose) {
        let frame = self.frame;
        let (used, model) = self
            .models
            .entry((*look, large))
            .or_insert_with(|| (frame, Arc::new(Model::new(look, large))));
        *used = frame;
        self.figures.push(avatar::figure(model, area, pose));
    }

    // Objects -----------------------------------------------------------------------------------

    pub fn object(&self, camera: Camera) -> Object {
        Object {
            camera,
            opacity: 1.0,
            shade: Color::WHITE,
            over: None,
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
        let (corners, depth) = self.project(object.camera, at, corners);
        if cull && away(&corners) {
            return depth;
        }
        // Prints follow the surface under them, whichever part of it they are on.
        let depth = object.over.unwrap_or(depth);
        let [r, g, b, _] = object.shade.0;
        let shade = Color([r, g, b, 1.0]);
        let alpha = object.opacity * color.0[3];
        let (layer, uv, tint, to, mask, radius) = match paint {
            Paint::Skin(picture) => {
                self.need_skin(picture.page);
                let tint = if picture.mask > 0.0 { color } else { shade };
                (picture.page, picture.uv, tint, tint, picture.mask, 0.0)
            }
            Paint::Core(picture) => {
                self.need_skin(picture.page);
                (picture.page, picture.uv, shade, Color(picture.uv), 0.0, CORE)
            }
            Paint::Ink(picture) => {
                self.need_skin(picture.page);
                (picture.page, picture.uv, color, color, -1.0, 0.0)
            }
            Paint::Slot(slot, radius) => {
                (LAYER_PICTURE + slot, [0.0, 0.0, 1.0, 1.0], Color::WHITE, color, 0.0, radius)
            }
            Paint::Fill(from, to, radius) => (LAYER_FILL, [0.0; 4], from, to, 0.0, radius),
            Paint::Raw { layer, uv, radius } => (layer, uv, color, color, 0.0, radius),
        };
        let quad = Quad {
            corners,
            uv,
            tint: tint.0,
            to: to.0,
            info: [layer as f32, mask, radius, alpha],
            size: [size.0, size.1, 0.0, 0.0],
        };
        let turn = 2 * u8::from(object.late) + u8::from(radius != CORE);
        object.planes.push((turn, depth, quad));
        depth
    }

    /// Adds one opaque side of a solid part.
    fn facet(
        &mut self,
        object: &mut Object,
        at: &Mat4,
        corners: [[f32; 3]; 4],
        facet: Facet,
        color: Color,
    ) {
        let (corners, depth) = self.project(object.camera, at, corners);
        if away(&corners) {
            return;
        }
        let Facet { picture, uv, kind, extra } = facet;
        self.need_skin(picture.page);
        let [r, g, b, _] = object.shade.0;
        let tint = if picture.mask > 0.0 { color.0 } else { [r, g, b, 1.0] };
        let opacity = object.opacity * color.0[3];
        let [left, top, right, bottom] = picture.uv;
        let quad = Quad {
            corners,
            uv,
            tint,
            to: [left, top + 0.5, right, bottom - 0.5],
            info: [picture.page as f32, picture.mask, kind, opacity],
            size: [0.0, 0.0, extra[0], extra[1]],
        };
        let turn = 2 * u8::from(object.late);
        object.planes.push((turn, depth, quad));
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

    /// Adds a solid part with round corners: its front, its back and the rim between them. They
    /// share their corners, so nothing shows between them.
    pub fn solid(
        &mut self,
        object: &mut Object,
        at: &Mat4,
        size: (f32, f32),
        (front, back): (Picture, Picture),
        mould: &Mould,
        color: Color,
    ) {
        let Mould { radius, depth, rim } = *mould;
        let (w, h) = size;
        // From the top down to the side, as shares of the radius.
        let bend: [(f32, f32); BEND + 1] = std::array::from_fn(|step| {
            let (sin, cos) = (step as f32 / BEND as f32 * FRAC_PI_2).sin_cos();
            (1.0 - sin, 1.0 - cos)
        });
        for (picture, rear) in [(front, false), (back, true)] {
            let [left, top, right, bottom] = picture.uv;
            let (across, down) = ((right - left) / w, (bottom - top) / h);
            let upper = bend.windows(2).map(|b| (b[0], b[1], false));
            let lower = bend.windows(2).map(|b| (b[1], b[0], true));
            let middle = [((0.0, 1.0), (0.0, 1.0), false)];
            for (from, to, low) in upper.chain(middle).chain(lower) {
                let y =
                    |share: f32, low: bool| if low { h - share * radius } else { share * radius };
                let flat = from == to;
                let (y0, y1) = (y(from.1, low), y(to.1, low || flat));
                if y1 <= y0 {
                    continue;
                }
                let (a, b) = (from.0 * radius, to.0 * radius);
                let uv = [left, top + y0 * down, right, top + y1 * down];
                let mut corners = [[a, y0, 0.0], [w - a, y0, 0.0], [b, y1, 0.0], [w - b, y1, 0.0]];
                if rear {
                    corners = corners.map(|[x, y, _]| [w - x, y, -depth]);
                }
                let extra = [a * across, b * across];
                self.facet(object, at, corners, Facet { picture, uv, kind: FACE, extra }, color);
            }
        }
        // Clockwise around the front, with the direction that each point faces.
        let mut ring = Vec::with_capacity(4 * (BEND + 1));
        for corner in 0..4 {
            for step in 0..=BEND {
                let angle = (corner as f32 - 1.0 + step as f32 / BEND as f32) * FRAC_PI_2;
                // The very same points as the faces have, so not even a rounding error shows.
                let turn = if corner % 2 == 0 { step } else { BEND - step };
                let (x, y) = (bend[turn].0 * radius, bend[turn].1 * radius);
                let x = if corner < 2 { w - x } else { x };
                let y = if corner == 1 || corner == 2 { h - y } else { y };
                ring.push(Post { at: (x, y), faces: angle.sin_cos() });
            }
        }
        self.around(object, at, &ring, depth, rim, color);
    }

    /// Adds the rim of a solid part. `ring` runs clockwise around its front.
    fn around(
        &mut self,
        object: &mut Object,
        at: &Mat4,
        ring: &[Post],
        depth: f32,
        rim: Picture,
        color: Color,
    ) {
        // Light falls from above and left, like on R370's edges.
        let light = |(sin, cos): (f32, f32)| {
            let light = -0.76 * sin - 0.44 * cos;
            if light > 0.0 { light * 0.45 } else { light * 0.48 }
        };
        let u = (rim.uv[0] + rim.uv[2]) / 2.0;
        let uv = [u, rim.uv[1], u, rim.uv[3]];
        for index in 0..ring.len() {
            let (from, to) = (ring[index], ring[(index + 1) % ring.len()]);
            let (a, b) = (from.at, to.at);
            let corners =
                [[b.0, b.1, 0.0], [a.0, a.1, 0.0], [b.0, b.1, -depth], [a.0, a.1, -depth]];
            let extra = [light(to.faces), light(from.faces)];
            self.facet(object, at, corners, Facet { picture: rim, uv, kind: WALL, extra }, color);
        }
    }

    /// Adds a soft slab, like a pillow: round corners, and edges that roll off to the back. It fills
    /// `size` from the corner of `at`, and its front lies on that plane.
    pub fn puff(&mut self, object: &mut Object, at: &Mat4, size: (f32, f32), soft: Soft) {
        let Soft { depth, radius, edge, color, gloss, fine } = soft;
        let (w, h) = size;
        let radius = radius.min(w / 2.0).min(h / 2.0);
        let edge = edge.min(radius).min(depth / 2.0);
        let (turns, rolls) = if fine { (9, 6) } else { (5, 3) };
        // Clockwise around the front: the middle of each round corner, and the way out from it.
        let mut ring = Vec::with_capacity(4 * (turns + 1));
        for corner in 0..4 {
            for step in 0..=turns {
                let angle = (corner as f32 - 1.0 + step as f32 / turns as f32) * FRAC_PI_2;
                let x = if corner < 2 { w - radius } else { radius };
                let y = if corner == 1 || corner == 2 { h - radius } else { radius };
                let (sin, cos) = angle.sin_cos();
                // The first corner is at the upper right, where the way out goes from up to right.
                ring.push(([x, y], [cos, sin]));
            }
        }
        // From the edge of the flat front over the rim to the edge of the flat back.
        let mut rows = Vec::with_capacity(2 * (rolls + 1));
        for back in [false, true] {
            for step in 0..=rolls {
                let step = if back { rolls - step } else { step };
                let (sin, cos) = (step as f32 / rolls as f32 * FRAC_PI_2).sin_cos();
                let (inset, deep) = (edge * (1.0 - sin), edge * (1.0 - cos));
                let (z, facing) = if back { (deep - depth, -cos) } else { (-deep, cos) };
                rows.push((radius - inset, z, sin, facing));
            }
        }
        let place = |(middle, out): ([f32; 2], [f32; 2]),
                     (reach, z, side, facing): (f32, f32, f32, f32)| {
            let point = [middle[0] + out[0] * reach, middle[1] + out[1] * reach, z];
            (point, [out[0] * side, out[1] * side, facing])
        };
        let turn = 2 * u8::from(object.late);
        let mut add = |painter: &Self, points: [([f32; 3], [f32; 3]); 4]| {
            let (corners, middle) = painter.project(object.camera, at, points.map(|(at, _)| at));
            if away(&corners) {
                return;
            }
            let m = &at.0;
            let faces = points.map(|(_, [x, y, z])| {
                let [x, y, z] = [0, 1, 2].map(|row| m[row] * x + m[row + 4] * y + m[row + 8] * z);
                let long = (x * x + y * y + z * z).sqrt().max(1e-6);
                [x / long, y / long]
            });
            let down = points.map(|([_, y, _], _)| y / h);
            let quad = Quad {
                corners,
                uv: [faces[0][0], faces[0][1], faces[1][0], faces[1][1]],
                tint: color.0,
                to: down,
                info: [LAYER_FILL as f32, gloss, PUFF, object.opacity],
                size: [faces[2][0], faces[2][1], faces[3][0], faces[3][1]],
            };
            object.planes.push((turn, middle, quad));
        };
        for pair in rows.windows(2) {
            for index in 0..ring.len() {
                let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
                add(
                    self,
                    [place(b, pair[0]), place(a, pair[0]), place(b, pair[1]), place(a, pair[1])],
                );
            }
        }
        // The flat sides, in rows between the round corners.
        for (row, back) in [(rows[0], false), (rows[rows.len() - 1], true)] {
            for step in 0..ring.len() / 2 - 1 {
                // Down the right side, and at the same heights down the left one.
                let last = ring.len() - 1;
                let [l0, r0, l1, r1] =
                    [last - step, step, last - step - 1, step + 1].map(|at| place(ring[at], row));
                let quad = if back { [r0, l0, r1, l1] } else { [l0, r0, l1, r1] };
                add(self, quad);
            }
        }
    }

    /// Adds the rim of a disc that fills a plane of `size`.
    pub fn disc(
        &mut self,
        object: &mut Object,
        at: &Mat4,
        (w, h): (f32, f32),
        depth: f32,
        rim: Picture,
    ) {
        let ring: [_; DISC] = std::array::from_fn(|step| {
            let (sin, cos) = (step as f32 / DISC as f32 * TAU).sin_cos();
            // R370 lights a disc the same all around.
            Post { at: ((1.0 + cos) * w / 2.0, (1.0 + sin) * h / 2.0), faces: (0.0, 0.0) }
        });
        self.around(object, at, &ring, depth, rim, Color::WHITE);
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
        let size = (px * object.camera.scale).round().clamp(6.0, 200.0);
        let unit = px / size;
        let mut pen = x;
        for c in text.chars() {
            let Some(glyph) = self.glyph(size as u32, c) else { continue };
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
        let slot = (self.objects as f32).min(OBJECTS - 1.0);
        self.objects += 1;
        let half = 1.0 / OBJECTS;
        let middle = 1.0 - (2.0 * slot + 1.0) * half;
        let (mut last, mut order) = (f32::NEG_INFINITY, 0.0);
        for (turn, depth, mut quad) in object.planes {
            // Planes in the same place would flicker. The later one is a hair closer.
            order = if turn % 2 == 1 && depth == last { order + 0.0001 } else { 0.0 };
            last = depth;
            for corner in &mut quad.corners {
                let near = (corner[2] / REACH).clamp(-0.9, 0.9);
                corner[2] = middle * corner[3] - half * (near + order * corner[3]);
            }
            self.quads.push(quad);
        }
    }

    fn glyph(&mut self, px: u32, c: char) -> Option<Glyph> {
        if let Some(glyph) = self.glyphs.get(&(px, c)) {
            return Some(*glyph);
        }
        let (font, id) = self.fonts.find(c);
        let scale = PxScale::from(font_scale(&font, px as f32));
        let advance = self.fonts.advance(px as f32, c);
        let mut glyph = Glyph { uv: [0.0; 4], bounds: Rect::default(), advance };
        if let Some(outline) =
            font.outline_glyph(id.with_scale_and_position(scale, point(0.0, 0.0)))
        {
            let bounds = outline.px_bounds();
            let (w, h) = (bounds.width() as u32, bounds.height() as u32);
            if w + 2 > GLYPH_ATLAS || h + 2 > GLYPH_ATLAS {
                return None;
            }
            if self.shelf.x + w + 2 > GLYPH_ATLAS {
                self.shelf = Shelf { x: 0, y: self.shelf.y + self.shelf.height, height: 0 };
            }
            if self.shelf.y + h + 2 > GLYPH_ATLAS {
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
            let side = GLYPH_ATLAS as f32;
            glyph.uv = [
                x as f32 / side,
                y as f32 / side,
                (x + w + 2) as f32 / side,
                (y + h + 2) as f32 / side,
            ];
            glyph.bounds =
                Rect::new(bounds.min.x - 1.0, bounds.min.y - 1.0, w as f32 + 2.0, h as f32 + 2.0);
        }
        self.glyphs.insert((px, c), glyph);
        Some(glyph)
    }

    /// Draws one line of text with its baseline at `y`, and returns its width.
    pub fn text(&mut self, px: f32, x: f32, y: f32, align: Align, color: Color, text: &str) -> f32 {
        let size = px.round().clamp(6.0, 400.0) as u32;
        let width = self.fonts.width(size as f32, text);
        let mut pen = match align {
            Align::Left => x,
            Align::Center => x - width / 2.0,
            Align::Right => x - width,
        }
        .round();
        let y = y.round();
        for c in text.chars() {
            let Some(glyph) = self.glyph(size, c) else { continue };
            if glyph.bounds.w > 0.0 {
                let rect = glyph.bounds.offset(pen.round(), y);
                self.push(rect, glyph.uv, [color; 2], [0.0, 0.0, 0.0, KIND_GLYPH]);
            }
            pen += glyph.advance;
        }
        width
    }

    /// Like [`Painter::text`], but shortened to `width`.
    pub fn text_fit(&mut self, px: f32, rect: Rect, align: Align, color: Color, text: &str) {
        let fitted = self.fonts.fit(px.round(), text, rect.w);
        let x = match align {
            Align::Left => rect.x,
            Align::Center => rect.x + rect.w / 2.0,
            Align::Right => rect.x + rect.w,
        };
        self.text(px, x, rect.y + rect.h / 2.0 + px * 0.34, align, color, &fitted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skin_data::FOLIO;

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
    fn a_solid_part_has_no_gaps_and_comes_before_what_lies_on_it() {
        let front = FOLIO.planes.iter().find(|plane| plane.mould.is_some()).unwrap();
        let (picture, mould) = (front.picture.unwrap(), front.mould.unwrap());
        for turn in [-0.5, -0.02, 0.0, 0.02, 0.5] {
            let mut p = Painter::new(Fonts::new(None));
            p.size = (1920.0, 1080.0);
            let at =
                Mat4::translate(200.0, 100.0, 0.0) * Mat4::rotate_y(turn) * Mat4::rotate_x(0.1);
            let mut object = p.object(Camera { x: 350.0, y: 197.0, distance: 900.0, scale: 2.74 });
            // It is printed first, and further back than parts of the front.
            let print = at * Mat4::translate(2.0, 2.0, 0.3);
            p.plane(&mut object, &print, (9.0, 9.0), true, Paint::Skin(picture), Color::WHITE);
            p.solid(&mut object, &at, front.size, (picture, picture), &mould, Color::WHITE);
            p.finish(object);
            assert!(p.quads.pop().unwrap().info[2] >= 0.0, "the print comes last");
            let flat = |c: [f32; 4]| [c[0] / c[3] * 960.0, c[1] / c[3] * 540.0];
            let of = |kind: f32| p.quads.iter().filter(move |quad| quad.info[2] == kind);
            let face: Vec<_> = of(FACE).flat_map(|quad| quad.corners.map(flat)).collect();
            assert!(of(WALL).count() > 0);
            for wall in of(WALL) {
                for corner in [flat(wall.corners[0]), flat(wall.corners[1])] {
                    let near = |f: &[f32; 2]| *f == corner;
                    assert!(face.iter().any(near), "a wall ends beside the front");
                }
            }
        }
    }
}

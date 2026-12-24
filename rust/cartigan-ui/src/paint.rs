//! Collects what one screen shows into a single sprite batch and a few models.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use ab_glyph::{Font, PxScale, ScaleFont, point};

use crate::art::Image;
use crate::geometry::{Mat4, Rect};
use crate::mesh::Mesh;
use crate::text::{Face, Fonts, font_scale};
use crate::theme::Color;

pub const GLYPH_ATLAS: u32 = 1024;
pub const ART_ATLAS: u32 = 2048;
/// Largest picture in the art atlas.
pub const ART_CELL: (u32, u32) = (200, 256);
/// Distance and vertical field of view of the camera, in scene units and radians.
pub const CAMERA: f32 = 7.2;
pub const FOV: f32 = 0.49;
const ART_COLUMNS: u32 = ART_ATLAS / ART_CELL.0;
const ART_CELLS: usize = (ART_COLUMNS * (ART_ATLAS / ART_CELL.1)) as usize;
/// Large pictures for models: front, back, media and one spare.
pub const MODEL_TEXTURES: usize = 4;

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
/// Model texture slot that also serves as the page texture.
pub const PAGE_SLOT: usize = 3;

#[derive(Debug, Clone)]
pub struct Model {
    pub mesh: Mesh,
    pub transform: Mat4,
    pub color: Color,
    /// Texture slots for the front and back. `None` shows the plain color.
    pub front: Option<usize>,
    pub back: Option<usize>,
    /// Part of the front picture to show, around its center, so it fills without stretching.
    pub crop: (f32, f32),
    pub gloss: f32,
    /// How much the surface shines by itself.
    pub glow: f32,
}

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
    Model {
        slot: usize,
        image: Arc<Image>,
    },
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

pub struct Painter {
    pub fonts: Fonts,
    /// Screen size in pixels.
    pub size: (f32, f32),
    pub sprites: Vec<Sprite>,
    /// Sprites before this index are behind the models.
    pub split: usize,
    pub models: Vec<Model>,
    pub uploads: Vec<Upload>,
    clip: Rect,
    glyphs: HashMap<(Face, u32, char), Glyph>,
    shelf: Shelf,
    /// Atlas cell by picture. A cell remembers the frame that last used it.
    cells: HashMap<String, usize>,
    cell_use: Vec<(u64, String)>,
    cell_uv: Vec<[f32; 4]>,
    /// What each cell shows, to notice when a better picture replaces it.
    cell_art: Vec<Weak<Image>>,
    /// The glyph atlas started over during this frame, so some text may show wrong.
    spoiled: bool,
    model_art: [Option<Arc<Image>>; MODEL_TEXTURES],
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
            split: 0,
            models: Vec::new(),
            uploads: Vec::new(),
            clip: Rect::default(),
            glyphs: HashMap::new(),
            shelf: Shelf { x: 0, y: 0, height: 0 },
            cells: HashMap::new(),
            cell_use: Vec::new(),
            cell_uv: Vec::new(),
            cell_art: Vec::new(),
            spoiled: false,
            model_art: Default::default(),
            frame: 0,
        }
    }

    /// Starts a frame. Keeps every buffer, so steady browsing doesn't allocate.
    pub fn begin(&mut self, width: f32, height: f32) {
        self.size = (width, height);
        self.sprites.clear();
        self.models.clear();
        self.uploads.clear();
        self.split = usize::MAX;
        self.clip = Rect::new(0.0, 0.0, width, height);
        self.frame += 1;
    }

    /// Forgets every texture, for a renderer that lost its graphics context.
    pub fn reset_textures(&mut self) {
        *self = Self::new(self.fonts.clone());
    }

    /// Everything after this call is drawn in front of the models.
    pub fn foreground(&mut self) {
        self.split = self.sprites.len();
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

    /// A beam of light that fades out toward its far end, tilted around its center.
    pub fn beam(&mut self, rect: Rect, blur: f32, tilt: f32, color: Color) {
        self.push(rect, [0.0; 4], [color, color.alpha(0.0)], [0.0, blur, tilt, KIND_FILL]);
    }

    pub fn stroke(&mut self, rect: Rect, radius: f32, width: f32, color: Color) {
        self.push(rect, [0.0; 4], [color; 2], [radius, width, 0.0, KIND_STROKE]);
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
        let Some(cell) = self.cell(key, image) else { return false };
        let [u0, v0, u1, v1] = self.cell_uv[cell];
        let (w, h) = (u1 - u0, v1 - v0);
        let aspect = (w / h) / (rect.w / rect.h);
        let (trim_x, trim_y) = if aspect > 1.0 {
            (w * (1.0 - 1.0 / aspect) / 2.0, 0.0)
        } else {
            (0.0, h * (1.0 - aspect) / 2.0)
        };
        let uv = [u0 + trim_x, v0 + trim_y, u1 - trim_x, v1 - trim_y];
        let color = Color::WHITE.alpha(fade);
        self.push(rect, uv, [color; 2], [radius, 0.0, 0.0, KIND_ART]);
        true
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

    /// Puts a picture in a model texture slot.
    pub fn model_art(&mut self, slot: usize, image: Option<&Arc<Image>>) -> Option<usize> {
        let image = image?;
        let current = &mut self.model_art[slot];
        if !current.as_ref().is_some_and(|old| Arc::ptr_eq(old, image)) {
            *current = Some(image.clone());
            self.uploads.push(Upload::Model { slot, image: image.clone() });
        }
        Some(slot)
    }

    /// Draws a manual page.
    pub fn page(&mut self, image: &Arc<Image>, rect: Rect) {
        self.model_art(PAGE_SLOT, Some(image));
        self.push(rect, [0.0, 0.0, 1.0, 1.0], [Color::WHITE; 2], [0.0, 0.0, 0.0, KIND_PAGE]);
    }

    /// Draws one line of text running down from `y`, centered on `x`, like the print on a spine.
    pub fn text_down(&mut self, face: Face, px: f32, x: f32, y: f32, color: Color, text: &str) {
        let size = px.round().clamp(6.0, 400.0) as u32;
        let baseline = x - size as f32 * 0.34;
        let mut pen = y;
        for c in text.chars() {
            let Some(glyph) = self.glyph(face, size, c) else { continue };
            if glyph.bounds.w > 0.0 {
                // A quarter turn clockwise: along the text is down, above the baseline is right.
                let (gx, gy) = glyph.bounds.center();
                let (cx, cy) = (baseline - gy, pen + gx);
                let rect = Rect::new(
                    cx - glyph.bounds.w / 2.0,
                    cy - glyph.bounds.h / 2.0,
                    glyph.bounds.w,
                    glyph.bounds.h,
                );
                self.push(
                    rect,
                    glyph.uv,
                    [color; 2],
                    [0.0, 0.0, std::f32::consts::FRAC_PI_2, KIND_GLYPH],
                );
            }
            pen += glyph.advance;
        }
    }

    fn glyph(&mut self, face: Face, px: u32, c: char) -> Option<Glyph> {
        if let Some(glyph) = self.glyphs.get(&(face, px, c)) {
            return Some(*glyph);
        }
        let (font, id) = self.fonts.find(face, c);
        let scale = PxScale::from(font_scale(&font, px as f32));
        let advance = font.as_scaled(scale).h_advance(id);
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
        self.glyphs.insert((face, px, c), glyph);
        Some(glyph)
    }

    /// Draws one line of text with its baseline at `y`, and returns its width.
    pub fn text(
        &mut self,
        face: Face,
        px: f32,
        x: f32,
        y: f32,
        align: Align,
        color: Color,
        text: &str,
    ) -> f32 {
        let size = px.round().clamp(6.0, 400.0) as u32;
        let width = self.fonts.width(face, size as f32, text);
        let mut pen = match align {
            Align::Left => x,
            Align::Center => x - width / 2.0,
            Align::Right => x - width,
        }
        .round();
        let y = y.round();
        for c in text.chars() {
            let Some(glyph) = self.glyph(face, size, c) else { continue };
            if glyph.bounds.w > 0.0 {
                let rect = glyph.bounds.offset(pen.round(), y);
                self.push(rect, glyph.uv, [color; 2], [0.0, 0.0, 0.0, KIND_GLYPH]);
            }
            pen += glyph.advance;
        }
        width
    }

    /// Like [`Painter::text`], but shortened to `width`.
    pub fn text_fit(
        &mut self,
        face: Face,
        px: f32,
        rect: Rect,
        align: Align,
        color: Color,
        text: &str,
    ) {
        let fitted = self.fonts.fit(face, px.round(), text, rect.w);
        let x = match align {
            Align::Left => rect.x,
            Align::Center => rect.x + rect.w / 2.0,
            Align::Right => rect.x + rect.w,
        };
        self.text(face, px, x, rect.y + rect.h / 2.0 + px * 0.34, align, color, &fitted);
    }
}

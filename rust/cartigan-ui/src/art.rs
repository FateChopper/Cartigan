//! Pictures: requests, a bounded store, and printed labels for games without a cover.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ab_glyph::{Font, PxScale, point};

use crate::text::{Fonts, font_scale};
use crate::theme::Color;

/// RGBA pixels, not premultiplied.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    /// Average color.
    pub tint: Color,
}

impl Image {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        if width == 0 || height == 0 || pixels.len() != width as usize * height as usize * 4 {
            return None;
        }
        // Saturated pixels count more, so a bright logo on white still gives a usable color.
        let (mut sum, mut total) = ([0.0f32; 3], 0.0f32);
        for pixel in pixels.chunks_exact(4).step_by(7) {
            let rgb = [pixel[0], pixel[1], pixel[2]];
            let spread = rgb.iter().max()? - rgb.iter().min()?;
            let weight = (8.0 + f32::from(spread)) * f32::from(pixel[3]);
            for (sum, value) in sum.iter_mut().zip(rgb) {
                *sum += f32::from(value) * weight;
            }
            total += weight;
        }
        let [r, g, b] = sum.map(|v| if total > 0.0 { v / total / 255.0 } else { 0.5 });
        Some(Self { width, height, pixels, tint: Color([r, g, b, 1.0]) })
    }
}

/// Where a picture comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A document found in the library.
    Uri(String),
    /// The icon of an installed app.
    App(String),
    /// A page of a PDF manual, counted from 0.
    Page(String, usize),
    /// The back of a box, printed from the description.
    Back { title: String, text: String },
    /// A label printed from the title.
    Label { title: String, system: String, on_disc: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub key: String,
    pub source: Source,
    /// What to print if the source can't be read.
    pub fallback: Option<Source>,
    pub max: (u32, u32),
}

const MAX_IMAGES: usize = 140;
const MAX_LARGE: usize = 8;

/// Decoded pictures shared by both screens. Oldest unused pictures leave first.
#[derive(Default)]
pub struct ArtStore {
    images: HashMap<String, (u64, Option<Arc<Image>>)>,
    waiting: HashMap<String, u64>,
    /// Pictures that were being read when their game got a new one. What comes is the old one.
    stale: HashSet<String>,
    queue: Vec<Request>,
    clock: u64,
}

fn is_large(key: &str) -> bool {
    key.starts_with("large:")
}

impl ArtStore {
    /// The picture, or `None` while it loads. Asks the platform for it the first time.
    pub fn get(
        &mut self,
        key: &str,
        request: impl FnOnce() -> (Source, Option<Source>, (u32, u32)),
    ) -> Option<Arc<Image>> {
        self.clock += 1;
        if let Some((used, image)) = self.images.get_mut(key) {
            *used = self.clock;
            return image.clone();
        }
        if self.waiting.insert(key.to_owned(), self.clock).is_none() {
            let (source, fallback, max) = request();
            self.queue.push(Request { key: key.to_owned(), source, fallback, max });
        }
        None
    }

    /// The newest request first, because it is what the player is looking at.
    pub fn next_request(&mut self) -> Option<Request> {
        // Fast scrolling can leave a long tail of requests for games that are gone.
        while self.queue.len() > 64 {
            let old = self.queue.remove(0);
            self.waiting.remove(&old.key);
        }
        self.queue.pop()
    }

    /// Stores a result. `None` records a failure, so it isn't retried on every frame.
    pub fn put(&mut self, key: String, image: Option<Image>) {
        if self.stale.remove(&key) {
            return;
        }
        self.waiting.remove(&key);
        self.clock += 1;
        self.images.insert(key, (self.clock, image.map(Arc::new)));
        for (large, limit) in [(true, MAX_LARGE), (false, MAX_IMAGES)] {
            let count = self.images.keys().filter(|key| is_large(key) == large).count();
            if count > limit {
                let oldest = self
                    .images
                    .iter()
                    .filter(|(key, _)| is_large(key) == large)
                    .min_by_key(|(_, (used, _))| *used)
                    .map(|(key, _)| key.clone());
                if let Some(key) = oldest {
                    self.images.remove(&key);
                }
            }
        }
    }

    /// Forgets the full-size pictures of the upper screen. They load again when they are needed.
    pub fn drop_large(&mut self) {
        self.images.retain(|key, _| !is_large(key));
    }

    /// Forgets every manual page but this one. A page takes as much memory as 50 small covers.
    pub fn keep_page(&mut self, page: Option<&str>) {
        self.images.retain(|key, _| !key.starts_with("large:page:") || Some(key.as_str()) == page);
    }

    /// Forgets the pictures of one game, because it has a new cover.
    pub fn forget(&mut self, game: &str) {
        let of_game = |key: &str| key.strip_suffix(game).is_some_and(|rest| rest.ends_with(':'));
        self.images.retain(|key, _| !of_game(key));
        let queue = &self.queue;
        let read =
            |key: &&String| of_game(key) && !queue.iter().any(|request| request.key == **key);
        self.stale.extend(self.waiting.keys().filter(read).cloned());
        self.waiting.retain(|key, _| !of_game(key));
        self.queue.retain(|request| !of_game(&request.key));
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

fn hash(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

/// Ink pairs for printed labels: background, shapes, highlight.
const INKS: [[u32; 3]; 8] = [
    [0x1d5c63, 0xf2b441, 0xf7ead0],
    [0x7a1f4b, 0xf28a4b, 0xffe3c2],
    [0x243b80, 0x67c5d8, 0xf4f1de],
    [0x3b6b35, 0xe9d758, 0xfbf7e4],
    [0x4a2c77, 0xe86a92, 0xf9e0ea],
    [0xb23a2e, 0xf6c667, 0xfff1d6],
    [0x20405a, 0xe4572e, 0xf3efe0],
    [0x2b2d42, 0x8fd3b6, 0xedf6f0],
];

/// Prints a label for a game without a cover: a two-ink picture picked by its name, and the title.
///
/// On a disc the title sits below the hole, clear of the round edge.
pub fn label(
    fonts: &Fonts,
    title: &str,
    system: &str,
    on_disc: bool,
    width: u32,
    height: u32,
) -> Option<Image> {
    let seed = hash(title);
    let ink = INKS[(seed % INKS.len() as u32) as usize].map(Color::hex);
    let (w, h) = (width as f32, height as f32);
    let sun = (0.28 + (seed >> 4 & 15) as f32 / 34.0, 0.3 + (seed >> 8 & 7) as f32 / 50.0);
    let radius = 0.15 + (seed >> 12 & 7) as f32 / 60.0;
    let phase = (seed >> 16 & 31) as f32 / 5.0;
    let style = seed >> 24 & 3;
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let (u, v) = (x as f32 / w, y as f32 / w);
            let bottom = h / w;
            let mut color = ink[0].mix(Color::BLACK, 0.25 * v / bottom);
            let from_sun = ((u - sun.0).powi(2) + (v - sun.1).powi(2)).sqrt();
            let edge = |distance: f32| (distance * w + 0.5).clamp(0.0, 1.0);
            let shape = match style {
                // Rising sun with rings, hills, diagonal speed lines, or a skyline.
                0 => {
                    edge(0.022 - ((from_sun / 0.075).fract() - 0.5).abs() * 0.075)
                        * edge(from_sun - radius)
                        * 0.5
                }
                1 => edge(v - bottom * 0.56 - 0.07 * (u * 6.0 + phase).sin()),
                2 => {
                    edge(0.02 - (((u + v) / 0.13 + phase).fract() - 0.5).abs() * 0.13)
                        * edge(v - 0.2)
                        * 0.7
                }
                _ => {
                    let column = (u * 9.0).floor();
                    let tall = hash(&format!("{title}{column}")) % 100;
                    edge(v - bottom * (0.62 - tall as f32 / 330.0))
                }
            };
            color = color.mix(ink[2], edge(radius - from_sun));
            color = color.mix(ink[1], shape);
            // A solid band keeps the title readable over any picture.
            color = color.mix(ink[0].mix(Color::BLACK, 0.45), edge(v - bottom * 0.68));
            color = color.mix(ink[1], edge(v - bottom * 0.68) * edge(bottom * 0.695 - v));
            pixels.extend(color.0.map(|value| (value * 255.0) as u8));
        }
    }

    let mut print = |px: f32, left: f32, baseline: f32, color: Color, text: &str| {
        print_line(fonts, &mut pixels, width, px, (left, baseline), color, text);
    };
    let margin = w * if on_disc { 0.17 } else { 0.07 };
    let room = w - 2.0 * margin;
    let mut px = (w * 0.17).min(h * if on_disc { 0.11 } else { 0.13 });
    let mut lines = fonts.wrap(px, title, room, 2);
    if lines.iter().any(|line| line.ends_with('…')) {
        px *= 0.74;
        lines = fonts.wrap(px, title, room, 2);
    }
    let top = h * 0.71 + px * 0.95;
    for (index, line) in lines.iter().enumerate() {
        let left = if on_disc { (w - fonts.width(px, line)) / 2.0 } else { margin };
        print(px, left, top + index as f32 * px * 0.98, ink[2], line);
    }
    let mark = ink[2].mix(ink[0], 0.2);
    if !on_disc {
        let px = (w * 0.062).max(h * 0.05);
        print(px, margin, margin + px * 0.72, mark, system);
    }
    Image::new(width, height, pixels)
}

/// Prints the back of a box from the game's description, for a game without a scan of it.
pub fn back(fonts: &Fonts, title: &str, text: &str, width: u32, height: u32) -> Option<Image> {
    let ink = INKS[(hash(title) % INKS.len() as u32) as usize].map(Color::hex);
    let (w, h) = (width as f32, height as f32);
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        let v = y as f32 / h;
        let color = if v < 0.012 || (0.93..0.942).contains(&v) {
            ink[1]
        } else {
            ink[0].mix(Color::BLACK, 0.45 + 0.2 * v)
        };
        for _ in 0..width {
            pixels.extend(color.0.map(|value| (value * 255.0) as u8));
        }
    }
    let margin = w * 0.08;
    let room = w - 2.0 * margin;
    let mut baseline = h * 0.09;
    for (px, color, text, lines, step) in
        [(w * 0.1, ink[2], title, 2, 1.05), (w * 0.046, ink[2].mix(ink[0], 0.15), text, 18, 1.4)]
    {
        for line in fonts.wrap(px, text, room, lines) {
            print_line(fonts, &mut pixels, width, px, (margin, baseline), color, &line);
            baseline += px * step;
        }
        baseline += w * 0.02;
    }
    Image::new(width, height, pixels)
}

/// Prints a line of text onto RGBA pixels, starting at `at`.
fn print_line(
    fonts: &Fonts,
    pixels: &mut [u8],
    width: u32,
    px: f32,
    at: (f32, f32),
    color: Color,
    text: &str,
) {
    let height = pixels.len() / 4 / width as usize;
    let mut pen = at.0;
    for c in text.chars() {
        let (font, id) = fonts.find(c);
        let scale = PxScale::from(font_scale(&font, px));
        if let Some(glyph) = font.outline_glyph(id.with_scale_and_position(scale, point(pen, at.1)))
        {
            let bounds = glyph.px_bounds();
            glyph.draw(|gx, gy, coverage| {
                let (x, y) =
                    (bounds.min.x as i64 + i64::from(gx), bounds.min.y as i64 + i64::from(gy));
                if x < 0 || y < 0 || x >= i64::from(width) || y >= height as i64 {
                    return;
                }
                let at = (y as usize * width as usize + x as usize) * 4;
                for (pixel, value) in pixels[at..at + 3].iter_mut().zip(color.0) {
                    *pixel =
                        (f32::from(*pixel) * (1.0 - coverage) + value * 255.0 * coverage) as u8;
                }
            });
        }
        pen += fonts.advance(px, c);
    }
}

/// Makes a printed picture. `None` for sources that only the platform can read.
pub fn printed(fonts: &Fonts, source: &Source, (width, height): (u32, u32)) -> Option<Image> {
    match source {
        Source::Label { title, system, on_disc } => {
            label(fonts, title, system, *on_disc, width, height)
        }
        Source::Back { title, text } => back(fonts, title, text, width, height),
        _ => None,
    }
}

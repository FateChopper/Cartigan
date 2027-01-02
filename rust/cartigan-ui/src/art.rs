//! Pictures: requests, a bounded store, and printed labels for games without a cover.

use std::collections::HashMap;
use std::sync::Arc;

use ab_glyph::{Font, PxScale, point};

use crate::text::{Fonts, Weight, font_scale};
use crate::theme::Color;

/// RGBA pixels, not premultiplied.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    /// Average color.
    pub tint: Color,
    /// Up to three colors that stand out, the strongest first.
    pub inks: [Color; 3],
    /// Printed by Cartigan, with the name at its lower end.
    pub printed: bool,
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
        let tint = Color([r, g, b, 1.0]);
        let inks = inks(&pixels, tint);
        Some(Self { width, height, pixels, tint, inks, printed: false })
    }
}

impl Image {
    /// Whether there is nothing to see: it is clear, or one color all over.
    pub fn is_blank(&self) -> bool {
        let (mut low, mut high, mut seen, mut all) = ([255u8; 3], [0u8; 3], 0usize, 0usize);
        let step = (self.pixels.len() / 4 / 4_000).max(1);
        for pixel in self.pixels.chunks_exact(4).step_by(step) {
            all += 1;
            if pixel[3] < 40 {
                continue;
            }
            seen += 1;
            for i in 0..3 {
                (low[i], high[i]) = (low[i].min(pixel[i]), high[i].max(pixel[i]));
            }
        }
        seen * 20 < all || (0..3).all(|i| high[i] - low[i] < 12)
    }

    /// The picture at half its size. Each pixel is the average of four.
    pub fn half(&self) -> Self {
        let (w, h) = ((self.width / 2).max(1), (self.height / 2).max(1));
        let row = self.width as usize * 4;
        if self.width > 1 && self.height > 1 {
            // Whole rows at a time, because this happens while a list scrolls.
            let mut pixels = vec![0; (w * h * 4) as usize];
            let line = w as usize * 4;
            for (to, from) in pixels.chunks_exact_mut(line).zip(self.pixels.chunks_exact(2 * row)) {
                let (above, below) = from.split_at(row);
                let pairs = above.chunks_exact(8).zip(below.chunks_exact(8));
                for (to, (above, below)) in to.chunks_exact_mut(4).zip(pairs) {
                    for i in 0..4 {
                        let sum = u16::from(above[i])
                            + u16::from(above[i + 4])
                            + u16::from(below[i])
                            + u16::from(below[i + 4]);
                        to[i] = ((sum + 2) / 4) as u8;
                    }
                }
            }
            return Self { width: w, height: h, pixels, ..*self };
        }
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h as usize {
            for x in 0..w as usize {
                let at = 2 * y * row + 8 * x;
                for channel in at..at + 4 {
                    let own = self.pixels[channel];
                    let sum: u16 = [channel, channel + 4, channel + row, channel + row + 4]
                        .into_iter()
                        .map(|i| u16::from(*self.pixels.get(i).unwrap_or(&own)))
                        .sum();
                    pixels.push(((sum + 2) / 4) as u8);
                }
            }
        }
        Self { width: w, height: h, pixels, ..*self }
    }
}

/// The colors that a picture is remembered by: the average of its three strongest hues.
fn inks(pixels: &[u8], tint: Color) -> [Color; 3] {
    const HUES: usize = 12;
    let mut sums = [[0.0f32; 4]; HUES];
    let step = (pixels.len() / 4 / 20_000).max(1);
    for pixel in pixels.chunks_exact(4).step_by(step) {
        let [r, g, b] = [0, 1, 2].map(|i| f32::from(pixel[i]) / 255.0);
        let (most, least) = (r.max(g).max(b), r.min(g).min(b));
        let spread = most - least;
        if spread < 0.12 || pixel[3] < 128 {
            continue;
        }
        let hue = if most == r {
            ((g - b) / spread).rem_euclid(6.0)
        } else if most == g {
            (b - r) / spread + 2.0
        } else {
            (r - g) / spread + 4.0
        };
        let weight = spread * most;
        let bin = &mut sums[(hue * 2.0) as usize % HUES];
        for (sum, value) in bin.iter_mut().zip([r, g, b, 1.0]) {
            *sum += value * weight;
        }
    }
    sums.sort_by(|a, b| b[3].total_cmp(&a[3]));
    std::array::from_fn(|i| {
        let [r, g, b, weight] = sums[i];
        // A trace of a color is no color to remember.
        if weight > 0.0 && weight >= 0.04 * sums[0][3] {
            Color([r / weight, g / weight, b / weight, 1.0])
        } else {
            tint.mix(Color::WHITE, 0.3 * i as f32)
        }
    })
}

/// Where a picture comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A document found in the library.
    Uri(String),
    /// The cover of a song: a picture, or `inside` a music file.
    Song { uri: String, inside: bool },
    /// A cover that Cartigan paints, for one of its own tracks or picked by the name.
    Sleeve { track: Option<usize>, name: String, maker: String },
    /// The icon of an installed app.
    App(String),
    /// The cover of what another app plays, by its number.
    Guest(u32),
    /// A page of a PDF manual, counted from 0.
    Page(String, usize),
    /// The back of a box, printed from the description.
    Back { title: String, text: String, facts: String, one_line: bool },
    /// A label printed from the title.
    Label { title: String, system: String, on_disc: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Unlike the key, it never comes twice.
    pub id: u64,
    pub key: String,
    pub source: Source,
    /// What to print if the source can't be read.
    pub fallback: Option<Source>,
    pub max: (u32, u32),
}

const MAX_IMAGES: usize = 140;
const MAX_LARGE: usize = 12;
/// Bytes of all large pictures together, if there are more than two.
const LARGE_ROOM: usize = 96 << 20;
/// How many missing pictures are remembered by name.
const MAX_MISSED: usize = 200;
/// Small pictures that stay while a game runs. Each takes up to 0.8 MB.
const RESTING: usize = 12;
/// How the keys of wallpapers start.
pub(crate) const PAPER: &str = "large:paper:";

/// Decoded pictures shared by both screens. Oldest unused pictures leave first.
#[derive(Default)]
pub struct ArtStore {
    images: HashMap<String, (u64, Option<Arc<Image>>)>,
    /// The newest request for each picture. What an older one brings is out of date.
    waiting: HashMap<String, u64>,
    /// The number of the last request.
    asked: u64,
    queue: Vec<Request>,
    clock: u64,
    /// What was looked for and isn't there yet, since the last [`ArtStore::take_missed`]. Nobody
    /// counts before that, or after too many.
    missed: Option<Vec<String>>,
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
        if !self.waiting.contains_key(key) {
            self.asked += 1;
            let (id, (source, fallback, max)) = (self.asked, request());
            self.waiting.insert(key.to_owned(), id);
            self.queue.push(Request { id, key: key.to_owned(), source, fallback, max });
        }
        self.miss(key);
        None
    }

    /// The picture if it is there. Never asks for it.
    pub fn kept(&mut self, key: &str) -> Option<Arc<Image>> {
        let image = self.images.get(key).and_then(|(_, image)| image.clone());
        if image.is_none() {
            self.miss(key);
        }
        image
    }

    fn miss(&mut self, key: &str) {
        let Some(missed) = &mut self.missed else { return };
        if missed.len() == MAX_MISSED {
            self.missed = None;
        } else if !missed.iter().any(|old| old == key) {
            missed.push(key.to_owned());
        }
    }

    /// The pictures that whatever drew since the last call had to leave out. Only their arrival
    /// changes it. `None` if nobody counted.
    pub fn take_missed(&mut self) -> Option<Vec<String>> {
        self.missed.replace(Vec::new())
    }

    /// The newest request first, because it is what the player is looking at.
    pub fn next_request(&mut self) -> Option<Request> {
        self.next_matching(|_| true)
    }

    /// Guestbook hides the shelf on both displays. Leave shelf jobs in order
    /// for the return trip, including the IDs that prevent duplicate requests.
    pub(crate) fn next_for_guest(&mut self, banner: Option<&str>) -> Option<Request> {
        self.next_matching(|request| match &request.source {
            // App icons can still be visible on a notification banner.
            Source::App(package) => banner == Some(package.as_str()),
            Source::Label { .. } => false,
            // Covers read from disk have a printable fallback.
            _ => !matches!(request.fallback, Some(Source::Label { .. })),
        })
    }

    /// The next small printed cover behind the Guestbook, in the order the shelf shows them. Give
    /// it back with [`ArtStore::ask_again`], because its pixels don't stay in this store.
    pub fn next_cover_ahead(&mut self) -> Option<Request> {
        let small = |r: &Request| matches!(r.source, Source::Label { .. }) && !is_large(&r.key);
        let place = self.queue.iter().position(small)?;
        Some(self.queue.remove(place))
    }

    /// Puts requests back where they were, behind all others.
    pub fn ask_again(&mut self, requests: Vec<Request>) {
        let current = |request: &Request| self.waiting.get(&request.key) == Some(&request.id);
        let again: Vec<Request> = requests.into_iter().filter(current).collect();
        self.queue.splice(0..0, again);
    }

    fn next_matching(&mut self, eligible: impl Fn(&Request) -> bool) -> Option<Request> {
        // Fast scrolling can leave a long tail of requests for games that are gone.
        while self.queue.len() > 64 {
            let old = self.queue.remove(0);
            self.waiting.remove(&old.key);
        }
        // Only the wallpaper goes before that, because it is behind everything.
        let paper = self.queue.iter().position(|request| request.key.starts_with(PAPER));
        if let Some(place) = paper {
            return Some(self.queue.remove(place));
        }
        let place = self.queue.iter().rposition(eligible)?;
        Some(self.queue.remove(place))
    }

    /// A chosen pick can already be waiting behind a whole shelf of covers.
    /// Move just its pending jobs to the end, where the worker looks first.
    pub(crate) fn prioritize_pick(&mut self, id: &str) {
        for prefix in ["large:", "large:label:", "small:label:", "small:"] {
            if let Some(at) = self.queue.iter().position(|r| r.key.strip_prefix(prefix) == Some(id))
            {
                self.queue[at..].rotate_left(1);
            }
        }
    }

    /// Stores a result. `None` records a failure, so it isn't retried on every frame.
    pub fn put(&mut self, request: &Request, image: Option<Image>) {
        if self.waiting.get(&request.key) != Some(&request.id) {
            return;
        }
        let key = request.key.clone();
        self.waiting.remove(&key);
        self.clock += 1;
        self.images.insert(key, (self.clock, image.map(Arc::new)));
        for (large, limit) in [(true, MAX_LARGE), (false, MAX_IMAGES)] {
            loop {
                let own = || self.images.iter().filter(|(key, _)| is_large(key) == large);
                let count = own().count();
                let bytes: usize =
                    own().filter_map(|(_, (_, image))| Some(image.as_ref()?.pixels.len())).sum();
                if count <= limit && (!large || count <= 2 || bytes <= LARGE_ROOM) {
                    break;
                }
                let oldest = own().min_by_key(|(_, (used, _))| *used).map(|(key, _)| key.clone());
                let Some(key) = oldest else { break };
                self.images.remove(&key);
            }
        }
    }

    /// How many pictures there are, and how many bytes they take.
    pub(crate) fn weight(&self) -> (usize, usize) {
        let all = self.images.values().filter_map(|(_, image)| image.as_ref());
        all.fold((0, 0), |(count, bytes), image| (count + 1, bytes + image.pixels.len()))
    }

    /// Whether the picture was asked for and can't be read.
    pub fn failed(&self, key: &str) -> bool {
        matches!(self.images.get(key), Some((_, None)))
    }

    /// Makes room for a game. The full-size pictures go, and all but the newest small ones. They
    /// load again when they are needed, and the graphics chip still has what was on the screen.
    pub fn rest(&mut self) {
        let mut used: Vec<u64> = self
            .images
            .iter()
            .filter(|(key, (_, image))| !is_large(key) && image.is_some())
            .map(|(_, (used, _))| *used)
            .collect();
        used.sort_unstable_by(|a, b| b.cmp(a));
        let last = used.get(RESTING - 1).copied().unwrap_or(0);
        self.images
            .retain(|key, (used, image)| !is_large(key) && (image.is_none() || *used >= last));
    }

    /// Forgets every manual page but this one. A page takes as much memory as 50 small covers.
    pub fn keep_page(&mut self, page: Option<&str>) {
        self.images.retain(|key, _| !key.starts_with("large:page:") || Some(key.as_str()) == page);
    }

    /// Forgets the printed back of a game, because there is something new to print on it.
    pub fn forget_back(&mut self, game: &str) {
        self.images.remove(&format!("large:back:{game}"));
    }

    /// Forgets the pictures of one game, because it has a new cover.
    pub fn forget(&mut self, game: &str) {
        let of_game = |key: &str| key.strip_suffix(game).is_some_and(|rest| rest.ends_with(':'));
        self.images.retain(|key, _| !of_game(key));
        self.waiting.retain(|key, _| !of_game(key));
        self.queue.retain(|request| !of_game(&request.key));
    }

    pub fn clear(&mut self) {
        // The numbers go on, so nothing that is still being read is mistaken for something newer.
        *self = Self { asked: self.asked, ..Self::default() };
    }
}

pub(crate) fn hash(text: &str) -> u32 {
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

/// The name of a game's small picture.
pub fn small(id: &str) -> String {
    format!("small:{id}")
}

/// Prints a label for a game without a cover: a two-ink picture picked by its name, and the title.
///
/// On a disc the title sits below the hole, clear of the round edge.
pub fn label(
    fonts: &Fonts,
    title: &str,
    system: &str,
    on_disc: bool,
    app: bool,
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
    // How high each part of a skyline is.
    let towers: Vec<f32> = (0..=9)
        .map(|column| 0.62 - (hash(&format!("{title}{column}")) % 100) as f32 / 330.0)
        .collect();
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
                _ => edge(v - bottom * towers[(u * 9.0) as usize]),
            };
            color = color.mix(ink[2], edge(radius - from_sun));
            color = color.mix(ink[1], shape);
            if app && v < bottom * 0.34 {
                color = color.mix(ink[0].mix(Color::BLACK, 0.55), 0.82);
            }
            // A solid band keeps the title readable over any picture.
            color = color.mix(ink[0].mix(Color::BLACK, 0.45), edge(v - bottom * 0.68));
            color = color.mix(ink[1], edge(v - bottom * 0.68) * edge(bottom * 0.695 - v));
            pixels.extend(color.0.map(|value| (value * 255.0) as u8));
        }
    }

    let mut print = |px: f32, left: f32, baseline: f32, color: Color, text: &str| {
        print_line(fonts, &mut pixels, width, px, (left, baseline), color, text);
    };
    let margin = w * if on_disc { 0.17 } else { 0.08 };
    let room = w - 2.0 * margin;
    let mut px = (w * 0.17).min(h * if on_disc { 0.11 } else { 0.13 });
    let card = !app
        && !on_disc
        && matches!(crate::media::die(system), crate::media::Die::Card | crate::media::Die::Ds);
    let mut lines = if card {
        let (fitted, shown) = one_line_title(fonts, px, title, room);
        px = fitted;
        vec![shown]
    } else {
        fonts.wrap(px, title, room, 2)
    };
    if !card && lines.iter().any(|line| line.ends_with('…')) {
        px *= 0.74;
        lines = fonts.wrap(px, title, room, 2);
    }
    let top = if app { h * 0.16 + px * 0.95 } else { h * 0.704 + px * 0.95 };
    for (index, line) in lines.iter().enumerate() {
        let left = if on_disc || app { (w - fonts.width(px, line)) / 2.0 } else { margin };
        print(px, left, top + index as f32 * px * 0.98, ink[2], line);
    }
    let mark = ink[2].mix(ink[0], 0.2);
    if !on_disc {
        let px = (w * 0.062).max(h * 0.05);
        print(px, margin, margin + px * 0.72, mark, system);
    }
    Image::new(width, height, pixels).map(|image| Image { printed: true, ..image })
}

/// Prints the back of a box from the game's description, for a game without a scan of it.
pub fn back(fonts: &Fonts, title: &str, text: &str, width: u32, height: u32) -> Option<Image> {
    back_with(fonts, title, text, "", false, width, height)
}

fn back_with(
    fonts: &Fonts,
    title: &str,
    text: &str,
    facts: &str,
    one_line: bool,
    width: u32,
    height: u32,
) -> Option<Image> {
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
    // Portrait backs keep their size. Wide backs use their height, reached gradually
    // from a square page, or less when their width is close to it.
    let unit = if w > h { h.min(w * 0.75) } else { w.min(h * 0.75) };
    let margin = unit * 0.08;
    let room = w - 2.0 * margin;
    let mut baseline = h * 0.09;
    let footer = !facts.is_empty() && h > w * 1.15;
    let end = if footer { h * 0.82 } else { h * 0.91 };
    for (index, (mut px, color, text, mut lines, step)) in [
        (unit * 0.1, ink[2], title, 2, 1.05),
        (unit * 0.046, ink[2].mix(ink[0], 0.15), text, 18, 1.4),
    ]
    .into_iter()
    .enumerate()
    {
        let wide_synopsis = index == 1 && w > h;
        if wide_synopsis {
            // Use the largest size that fits, down to a readable minimum, then cut the text.
            for size in [0.068, 0.064, 0.060, 0.056] {
                px = h * size;
                let available = ((end - baseline) / (px * step)).floor();
                if available >= 0.0 {
                    let count = 18.min(available as usize + 1);
                    let (_, cut) = fonts.wrap_cut(px, text, room, count);
                    if !cut {
                        break;
                    }
                }
            }
        }
        let available = ((end - baseline) / (px * step)).floor();
        if available < 0.0 {
            break;
        }
        lines = lines.min(available as usize + 1);
        let shown = if index == 0 && one_line {
            let (fitted, shown) = one_line_title(fonts, px, text, room);
            px = fitted;
            vec![shown]
        } else {
            fonts.wrap(px, text, room, lines)
        };
        for line in shown {
            print_line(fonts, &mut pixels, width, px, (margin, baseline), color, &line);
            baseline += px * step;
        }
        baseline += w * 0.02;
    }
    if footer {
        let mut px = unit * 0.052;
        if printed_width(fonts, px, facts) > room {
            px = unit * 0.044;
        }
        let facts = facts.split_whitespace().collect::<Vec<_>>().join(" ");
        let shown = printed_fit(fonts, px, &facts, room);
        print_line(fonts, &mut pixels, width, px, (margin, h * 0.895), ink[2], &shown);
    }
    Image::new(width, height, pixels)
}

// The back is printed with the title font, so measure it with that font as well.
fn printed_width(fonts: &Fonts, px: f32, text: &str) -> f32 {
    text.chars().map(|c| fonts.advance_in(Weight::Title, px, c)).sum()
}

fn one_line_title(fonts: &Fonts, px: f32, text: &str, width: f32) -> (f32, String) {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let px = if printed_width(fonts, px, &text) > width { px * 0.8 } else { px };
    (px, printed_fit(fonts, px, &text, width))
}

/// Expects text whose whitespace has already been normalized.
fn printed_fit(fonts: &Fonts, px: f32, text: &str, width: f32) -> String {
    if printed_width(fonts, px, text) <= width {
        return text.to_owned();
    }
    let mut left = width - printed_width(fonts, px, "…");
    if left < 0.0 {
        return String::new();
    }
    let mut end = 0;
    for (i, c) in text.char_indices() {
        left -= fonts.advance_in(Weight::Title, px, c);
        if left < 0.0 {
            break;
        }
        end = i + c.len_utf8();
    }
    format!("{}…", text[..end].trim_end())
}

/// Prints a line of text onto RGBA pixels, starting at `at`.
pub(crate) fn print_line(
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
        let (font, id, _) = fonts.find(Weight::Title, c);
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
        pen += fonts.advance_in(Weight::Title, px, c);
    }
}

/// Makes a printed picture. `None` for sources that only the platform can read.
pub fn printed(fonts: &Fonts, source: &Source, (width, height): (u32, u32)) -> Option<Image> {
    match source {
        Source::Label { title, system, on_disc } => {
            // A cover can be wide, but what is printed for a cartridge is upright.
            let upright = !on_disc && width >= height;
            let width = if upright { height * 11 / 16 } else { width };
            label(fonts, title, system, *on_disc, false, width, height)
        }
        Source::Back { title, text, facts, one_line } => {
            back_with(fonts, title, text, facts, *one_line, width, height)
        }
        Source::Sleeve { track: Some(track), .. } => crate::sleeves::own(*track, width),
        Source::Sleeve { track: None, name, maker } => {
            crate::sleeves::print(fonts, name, maker, width)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(color: [u8; 4]) -> Image {
        Image::new(8, 8, color.repeat(64)).expect("a picture")
    }

    #[test]
    fn guestbook_keeps_shelf_order_and_allows_other_images_and_in_flight_results() {
        let mut store = ArtStore::default();
        let label = || Source::Label { title: "A".into(), system: "SNES".into(), on_disc: false };
        store.get("large:a", || (label(), None, (8, 8)));
        let active = store.next_request().unwrap();
        store.get("small:a", || (label(), None, (8, 8)));
        store.get("large:page:1", || (Source::Page("book".into(), 1), None, (8, 8)));
        store.get("large:b", || (Source::Uri("b".into()), Some(label()), (8, 8)));
        store.get("large:paper:one", || (Source::Uri("wall".into()), None, (8, 8)));
        store.get("app:one", || (Source::App("one".into()), None, (8, 8)));
        store.put(&active, Some(plain([1, 2, 3, 255])));
        assert!(store.kept("large:a").is_some());
        assert_eq!(store.next_for_guest(None).unwrap().key, "large:paper:one");
        assert_eq!(store.next_for_guest(None).unwrap().key, "large:page:1");
        assert!(store.next_for_guest(Some("other")).is_none());
        assert_eq!(store.next_for_guest(Some("one")).unwrap().key, "app:one");
        assert!(store.next_for_guest(None).is_none());
        store.get("small:a", || panic!("already waiting"));
        for key in ["large:b", "small:a"] {
            let request = store.next_request().unwrap();
            assert_eq!(request.key, key);
            store.put(&request, Some(plain([1, 2, 3, 255])));
            assert!(store.kept(key).is_some());
        }
        assert!(store.next_request().is_none());
    }

    #[test]
    fn covers_made_ahead_come_back_in_order_and_only_misses_are_counted() {
        let mut store = ArtStore::default();
        let label = || Source::Label { title: "A".into(), system: "SNES".into(), on_disc: false };
        assert!(store.take_missed().is_none(), "nobody counted yet");
        for key in ["small:a", "large:a", "small:b"] {
            store.get(key, || (label(), None, (8, 8)));
        }
        assert_eq!(store.take_missed().unwrap(), ["small:a", "large:a", "small:b"]);
        let ahead: Vec<Request> = std::iter::from_fn(|| store.next_cover_ahead()).collect();
        assert_eq!(
            ahead.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(),
            ["small:a", "small:b"]
        );
        store.get("small:b", || panic!("still waiting"));
        store.forget("a");
        store.ask_again(ahead);
        let next = store.next_request().unwrap();
        assert_eq!(next.key, "small:b", "what was forgotten stays away");
        assert!(store.next_request().is_none());
        store.put(&next, Some(plain([1, 2, 3, 255])));
        assert!(store.take_missed().unwrap().contains(&"small:b".to_owned()));
        assert!(store.kept("small:b").is_some());
        assert!(store.kept("small:c").is_none(), "a look without asking counts too");
        assert_eq!(store.take_missed().unwrap(), ["small:c"]);
        (0..300).for_each(|i| assert!(store.kept(&format!("small:{i}")).is_none()));
        assert!(store.take_missed().is_none(), "too many to name");
    }

    #[test]
    fn an_older_answer_never_takes_the_place_of_a_newer_one() {
        let mut store = ArtStore::default();
        let ask = |store: &mut ArtStore| {
            store.get("small:a", || (Source::Uri("a".into()), None, (8, 8)));
            store.next_request().expect("a request")
        };
        let old = ask(&mut store);
        store.clear();
        let new = ask(&mut store);
        assert_ne!(old.id, new.id);
        store.put(&old, None);
        store.put(&new, Some(plain([1, 2, 3, 255])));
        let shown = store.get("small:a", || panic!("it is there already"));
        assert!(shown.is_some(), "the picture that was asked for last");
    }

    #[test]
    fn full_size_pictures_share_a_room_and_the_newest_stay() {
        let mut store = ArtStore::default();
        for number in 0..12 {
            let key = format!("large:still:{number}");
            store.get(&key, || (Source::Uri(key.clone()), None, (1920, 1440)));
            let request = store.next_request().expect("a request");
            store.put(&request, Image::new(1920, 1440, vec![90; 1920 * 1440 * 4]));
        }
        let mut kept = |number: usize| store.kept(&format!("large:still:{number}")).is_some();
        assert_eq!((0..12).filter(|number| kept(*number)).count(), 9);
        assert!(kept(11) && kept(3) && !kept(2));
    }

    #[test]
    fn a_game_gets_the_memory_of_the_pictures() {
        let mut store = ArtStore::default();
        let mut add = |key: &str| {
            store.get(key, || (Source::Uri(key.into()), None, (8, 8)));
            let request = store.next_request().expect("a request");
            store.put(&request, (key != "small:lost").then(|| plain([1, 2, 3, 255])));
        };
        add("small:lost");
        add("large:a");
        (0..40).for_each(|i| add(&format!("small:{i}")));
        store.get("small:3", || panic!("it is there"));
        store.rest();
        assert!(!store.images.contains_key("large:a"));
        assert!(store.failed("small:lost"), "it isn't tried again");
        assert!(store.images.contains_key("small:3") && store.images.contains_key("small:39"));
        assert_eq!(store.images.len(), 1 + RESTING);
    }

    #[test]
    fn half_a_picture_is_the_average_of_four() {
        for (w, h) in [(8, 6), (7, 5), (2, 2), (1, 4), (4, 1), (1, 1)] {
            let value = |x: u32, y: u32| (x * 29 + y * 53) as u8;
            let pixels = (0..h).flat_map(|y| (0..w).flat_map(move |x| [value(x, y), 9, 0, 255]));
            let half = Image::new(w, h, pixels.collect()).expect("a picture").half();
            assert_eq!((half.width, half.height), ((w / 2).max(1), (h / 2).max(1)));
            if w > 1 && h > 1 {
                for (i, pixel) in half.pixels.chunks_exact(4).enumerate() {
                    let (x, y) = (2 * (i as u32 % half.width), 2 * (i as u32 / half.width));
                    let all = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)];
                    let sum: u32 = all.iter().map(|(x, y)| u32::from(value(*x, *y))).sum();
                    assert_eq!(pixel, [((sum + 2) / 4) as u8, 9, 0, 255]);
                }
            }
        }
    }

    #[test]
    fn one_plain_color_is_no_picture() {
        assert!(plain([90, 90, 90, 255]).is_blank());
        assert!(plain([0, 0, 0, 0]).is_blank());
        let mut picture = vec![255; 8 * 8 * 4];
        for pixel in picture[..128].chunks_exact_mut(4) {
            pixel[..3].fill(30);
        }
        assert!(!Image::new(8, 8, picture).expect("a picture").is_blank());
    }
}

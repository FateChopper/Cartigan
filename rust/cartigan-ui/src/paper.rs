//! The player's own pictures as wallpaper, one for each screen.

use std::sync::Arc;

use crate::app::{App, Effect, Row, Screen};
use crate::art::{Image, PAPER, Source};
use crate::scene::Wallpaper;
use crate::theme::{Color, Theme, ThemeName, theme};

/// The longest side that a picture may have. Every graphics chip that Cartigan runs on takes it.
pub const MOST: u32 = 4096;
/// Seconds that a picture takes to come in.
const COMES: f64 = 0.7;
/// How much larger than the screen a picture is, so it has room to move.
const ZOOM: f32 = 1.05;
/// WCAG's contrast for text.
const READABLE: f32 = 4.5;
/// And for large text. Only small spots of a picture come this close, like the moon at night.
const LEGIBLE: f32 = 3.0;

/// A picture that is in memory.
#[derive(Debug, Clone)]
struct Held {
    file: String,
    image: Arc<Image>,
    /// How bright its dark and its bright parts are.
    range: (f32, f32),
    since: f64,
}

/// The pictures of both screens, as they were last drawn.
#[derive(Debug, Default)]
pub(crate) struct Papers([Option<Held>; 2]);

/// One frame of a picture behind everything.
#[derive(Debug, Clone)]
pub struct Paper {
    pub image: Arc<Image>,
    /// How far it moved, from -1 to 1 in both directions.
    pub drift: [f32; 2],
    /// The colors at the top and the bottom that lie over it.
    pub sky: [Color; 2],
    /// How much of them.
    pub veil: f32,
    /// The darkest grey that it may have, and the brightest one.
    pub limits: [f32; 2],
    /// From 0 to 1 while it comes in.
    pub shown: f32,
}

impl Paper {
    /// The part of the picture that fills a screen: how much of each side, and the upper left
    /// corner.
    pub fn part(&self, (w, h): (f32, f32)) -> [f32; 4] {
        let screen = w / h.max(1.0);
        let own = self.image.width as f32 / self.image.height as f32;
        let part = [(screen / own).min(1.0) / ZOOM, (own / screen).min(1.0) / ZOOM];
        let corner = std::array::from_fn(|i| {
            let room = (1.0 - part[i]) / 2.0;
            // Never far from the middle, where most pictures have what they are about.
            room + self.drift[i].clamp(-1.0, 1.0) * room.min(0.04)
        });
        let [x, y]: [f32; 2] = corner;
        [part[0], part[1], x, y]
    }
}

/// Whether this is the name of a wallpaper that Cartigan saved.
pub fn is_paper(file: &str) -> bool {
    file.strip_prefix("paper-").and_then(|rest| rest.strip_suffix(".webp")).is_some_and(|name| {
        (1..=40).contains(&name.len())
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

/// How bright the darkest and the brightest tenth of a picture are, from 0 to 1.
fn range(image: &Image) -> (f32, f32) {
    let mut counts = [0u32; 256];
    let step = (image.pixels.len() / 4 / 40_000).max(1);
    let mut all = 0;
    for pixel in image.pixels.chunks_exact(4).step_by(step) {
        let sum = 54 * u32::from(pixel[0]) + 183 * u32::from(pixel[1]) + 19 * u32::from(pixel[2]);
        counts[(sum / 256) as usize] += 1;
        all += 1;
    }
    let edge = all / 10;
    let first = |mut order: Box<dyn Iterator<Item = usize>>| {
        let mut seen = 0;
        let found = order.find(|&value| {
            seen += counts[value];
            seen > edge
        });
        found.unwrap_or(0) as f32 / 255.0
    };
    (first(Box::new(0..256)), first(Box::new((0..256).rev())))
}

/// The colors over a picture.
fn sky(name: ThemeName) -> [Color; 2] {
    match name {
        ThemeName::Light => [Color::hex(0xf6fbfd), Color::hex(0xe9f4f7)],
        ThemeName::Dark => [Color::hex(0x0b1838), Color::hex(0x0f2442)],
        ThemeName::Amoled => [Color::BLACK; 2],
    }
}

/// The grey that a picture stops at, from 0 to 1: the darkest one that dark letters are readable on,
/// or the brightest one for light letters.
fn limit(t: &Theme, contrast: f32) -> f32 {
    let light = t.name == ThemeName::Light;
    let readable = |grey: f32| {
        let back = Color([grey, grey, grey, 1.0]);
        [t.title, t.ink].iter().all(|text| text.contrast(back) >= contrast)
    };
    let greys = (0..=100).map(|step| step as f32 / 100.0);
    if light {
        greys.into_iter().find(|&grey| readable(grey)).unwrap_or(1.0)
    } else {
        greys.rev().find(|&grey| readable(grey)).unwrap_or(0.0)
    }
}

/// How much of the theme's own color it takes until all but a tenth of a picture is within the
/// limit. That tenth may go a little further, so one lamp at night doesn't fade everything.
fn veil(name: ThemeName, limit: f32, (dark, bright): (f32, f32)) -> f32 {
    let [sky, _] = sky(name).map(|sky| (sky.0[0] + sky.0[1] + sky.0[2]) / 3.0);
    let worst = if name == ThemeName::Light { dark } else { bright };
    let away = (limit - worst) / (sky - worst);
    if away.is_finite() { away.clamp(0.12, 0.75) } else { 0.12 }
}

/// The color of small print over a picture. What is soft on a plain wall gets lost there.
pub(crate) fn over_picture(t: &Theme) -> Color {
    t.muted.mix(t.ink, 0.7)
}

impl App {
    /// The file behind a screen. A screen without one shares that of the other.
    pub(crate) fn paper_file(&self, screen: Screen) -> Option<&String> {
        let own = screen as usize;
        self.prefs.papers[own].as_ref().or(self.prefs.papers[1 - own].as_ref())
    }

    /// The player picked a picture, and it is saved in the art folder under this name.
    pub fn set_paper(&mut self, screen: Screen, file: &str, now: f64) {
        if !is_paper(file) {
            return self.say("That picture can't be used, so nothing changed.", now);
        }
        self.prefs.papers[screen as usize] = Some(file.to_owned());
        self.prefs.wallpaper = Wallpaper::Picture;
        self.save();
        self.animate(now, COMES);
    }

    /// The picture behind a screen, once it is loaded.
    pub(crate) fn paper(
        &mut self,
        screen: Screen,
        name: ThemeName,
        moves: bool,
        tint: [f32; 3],
        now: f64,
    ) -> Option<Paper> {
        let (own, file) = (screen as usize, self.paper_file(screen)?.clone());
        if self.papers.0[own].as_ref().is_none_or(|held| held.file != file) {
            let other = self.papers.0[1 - own].as_ref().filter(|held| held.file == file);
            let mut next = other.cloned();
            if next.is_none() {
                let uri = self.art_uri(&file);
                let key = format!("{PAPER}{file}");
                let image = self.art.get(&key, || (Source::Uri(uri), None, (MOST, MOST)));
                next = image.map(|image| Held { range: range(&image), file, image, since: now });
            }
            if next.is_none() && self.paper_lost(screen) {
                self.papers.0[own] = None;
            }
            if let Some(mut next) = next {
                // In place of another picture it is there at once.
                let first = self.papers.0[own].is_none();
                next.since = if first { now } else { f64::NEG_INFINITY };
                self.papers.0[own] = Some(next);
                self.animate_screen(screen, now, COMES);
            }
        }
        let held = self.papers.0[own].as_ref()?;
        let turn = |every: f64| {
            if moves { (now / every * std::f64::consts::TAU).sin() as f32 } else { 0.0 }
        };
        let [limit, last] = [READABLE, LEGIBLE].map(|contrast| limit(&theme(name), contrast));
        // The shader clamps after tinting. While the hour tints a light theme, use the limit for
        // body text there, with a little room for the grain and the colors of the picture.
        let amount = tint.iter().fold(0.0_f32, |most, value| most.max(1.0 - value));
        let body = (limit + 0.02).min(1.0);
        let floor = last + (body - last).max(0.0) * (amount / 0.1).clamp(0.0, 1.0);
        let come = ((now - held.since) / COMES).clamp(0.0, 1.0) as f32;
        Some(Paper {
            image: held.image.clone(),
            drift: [turn(97.0), turn(71.0)],
            sky: sky(name),
            veil: veil(name, limit, held.range),
            limits: if name == ThemeName::Light { [floor, 1.0] } else { [0.0, last] },
            shown: if self.prefs.reduced_motion { 1.0 } else { come * come * (3.0 - 2.0 * come) },
        })
    }

    /// Whether the file behind a screen is gone. A backup from another device has only its name.
    fn paper_lost(&self, screen: Screen) -> bool {
        self.paper_file(screen).is_some_and(|file| self.art.failed(&format!("{PAPER}{file}")))
    }

    /// Another wallpaper is up, so these needn't take any memory.
    pub(crate) fn put_papers_away(&mut self) {
        self.papers = Papers::default();
    }

    pub(crate) fn paper_rows(&self) -> Vec<Row> {
        let mut rows = vec![Row::Paper(Screen::Upper)];
        if self.prefs.wallpaper == Wallpaper::Picture && !self.is_alone() {
            rows.push(Row::Paper(Screen::Lower));
            if self.prefs.papers.iter().all(Option::is_some) {
                rows.push(Row::OnePaper);
            }
        }
        rows
    }

    pub(crate) fn paper_text(&self, row: &Row) -> (&'static str, String) {
        let Row::Paper(screen) = row else {
            return ("Same picture on both screens", "Use it".into());
        };
        let own = self.prefs.papers[*screen as usize].is_some();
        let value = match screen {
            _ if own && self.paper_lost(*screen) => "Missing",
            _ if own => "Change",
            Screen::Lower => "Same as above",
            Screen::Upper => "Choose",
        };
        let name = match screen {
            Screen::Upper if self.is_alone() || self.prefs.wallpaper != Wallpaper::Picture => {
                "Your own picture"
            }
            Screen::Upper => "Picture on the upper screen",
            Screen::Lower => "Picture on the lower screen",
        };
        (name, value.into())
    }

    pub(crate) fn use_paper(&mut self, row: &Row, now: f64) {
        match row {
            Row::Paper(screen) => self.effects.push(Effect::PickPaper(*screen)),
            _ => {
                self.prefs.papers[1] = None;
                self.stay_on(&Row::Paper(Screen::Lower));
                self.save();
                self.animate(now, 0.3);
            }
        }
    }

    /// The wallpapers to choose from. The player's picture is one of them once there is one.
    pub(crate) fn wallpapers(&self) -> Vec<Wallpaper> {
        let own = self.prefs.papers.iter().any(Option::is_some).then_some(Wallpaper::Picture);
        let worn = self.prefs.outfit.wallpaper();
        worn.into_iter().chain(Wallpaper::ALL).chain(own).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(value: u8, width: u32, height: u32) -> Image {
        let pixels = [value, value, value, 255].repeat((width * height) as usize);
        Image::new(width, height, pixels).unwrap()
    }

    #[test]
    fn names_are_readable_on_any_picture() {
        for name in ThemeName::ALL {
            let mut t = theme(name);
            t.muted = over_picture(&t);
            let limit = limit(&t, READABLE);
            let back = Color([limit, limit, limit, 1.0]);
            assert!(t.title.contrast(back) >= READABLE && t.ink.contrast(back) >= READABLE);
            // Numbers and hints are never without a haze of their own on top.
            assert!(t.muted.contrast(back) >= 3.0, "{name:?}: {:.1}", t.muted.contrast(back));
            for value in [0, 60, 128, 200, 255] {
                let veil = veil(name, limit, range(&plain(value, 40, 40)));
                assert!((0.12..=0.75).contains(&veil), "{name:?} on {value}: {veil}");
            }
        }
        let light = limit(&theme(ThemeName::Light), READABLE);
        assert_eq!(veil(ThemeName::Light, light, (0.9, 1.0)), 0.12);
        assert_eq!(veil(ThemeName::Amoled, 0.4, (0.0, 0.1)), 0.12);
    }

    #[test]
    fn a_picture_of_any_shape_fills_the_screen() {
        for (width, height) in [(400, 100), (100, 400), (192, 108), (4, 4)] {
            for drift in [[-1.0, 1.0], [0.0, 0.0], [1.0, -1.0]] {
                let image = Arc::new(plain(9, width, height));
                let paper = Paper {
                    image,
                    drift,
                    sky: [Color::BLACK; 2],
                    veil: 0.2,
                    limits: [0.0, 1.0],
                    shown: 1.0,
                };
                for (w, h) in [(1920.0, 1080.0), (1240.0, 1080.0), (600.0, 1200.0)] {
                    let [wide, high, x, y] = paper.part((w, h));
                    assert!(x >= 0.0 && y >= 0.0 && x + wide <= 1.0 && y + high <= 1.0);
                    let shape = wide * width as f32 / (high * height as f32);
                    assert!((shape - w / h).abs() < 0.01 * w / h, "stretched to {shape}");
                }
            }
        }
    }

    #[test]
    fn light_pictures_stay_readable_at_every_hour() {
        let t = theme(ThemeName::Light);
        let floor = (limit(&t, READABLE) + 0.02).min(1.0);
        for minute in (0..1440).step_by(15) {
            let tint = crate::daynight::tint(&t, minute, true);
            for grey in [0.0_f32, 0.2, 0.5, 0.8, 1.0] {
                let mut c = tint.map(|value| grey * value);
                let before =
                    (c[0] * c[0] * 0.2126 + c[1] * c[1] * 0.7152 + c[2] * c[2] * 0.0722).sqrt();
                let lift = ((floor - before) / (1.0 - before).max(0.001)).max(0.0);
                c = c.map(|value| value + (1.0 - value) * lift);
                let back = Color([c[0], c[1], c[2], 1.0]);
                for text in [t.title, t.ink] {
                    assert!(text.contrast(back) >= READABLE, "minute {minute}: {back:?}");
                }
            }
        }
        assert_eq!(limit(&t, READABLE), 0.65);
    }

    #[test]
    fn only_names_of_wallpapers_are_taken() {
        assert!(is_paper("paper-0-19b5c.webp"));
        for file in ["", "paper-.webp", "paper-../../x.webp", "paper-a/b.webp", "cover-1.webp"] {
            assert!(!is_paper(file), "{file}");
        }
    }
}

//! Fonts, measuring and line breaking.

use std::sync::{Arc, Mutex, OnceLock};

use ab_glyph::{Font, FontArc, FontRef, GlyphId, ScaleFont};

use crate::outfit;

/// Large titles stand this much closer than usual, in ems.
const TIGHT: f32 = 0.018;
/// From this size on, in pixels, text is a title.
pub(crate) const TITLE: f32 = 42.0;

/// How strong the strokes are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    /// Longer texts, and what stands next to something more important.
    Quiet,
    Plain,
    Title,
}

impl Weight {
    /// Sizes from `lead` on are titles.
    pub fn from(px: f32, lead: f32) -> Self {
        if px >= lead { Self::Title } else { Self::Plain }
    }

    /// What a size gets if nobody says otherwise.
    pub fn of(px: f32) -> Self {
        Self::from(px, TITLE)
    }
}

/// Loads a platform font for scripts that the bundled one doesn't cover. Called with 0, 1, 2 and so on
/// until it returns `None`, and only once a missing character turns up.
pub type FontLoader = Box<dyn Fn(usize) -> Option<&'static [u8]> + Send>;

#[derive(Default)]
struct Fallback {
    loaded: Vec<FontArc>,
    next: usize,
    loader: Option<FontLoader>,
}

#[derive(Clone)]
pub struct Fonts {
    /// In the order of [`Weight`].
    faces: [FontArc; 3],
    fallback: Arc<Mutex<Fallback>>,
    /// From here on, letters are titles. It follows the size of the screen, so the same line is
    /// as strong on a screen with 480 lines as on one with 2160.
    pub(crate) lead: f32,
    /// The number of the theme whose letters these are, or 0 for Cartigan's own.
    pub(crate) set: usize,
}

/// The fonts of one theme.
struct Set {
    number: usize,
    faces: [FontArc; 3],
    icons: FontArc,
}

/// Those of every theme. They stay in the file, so having them ready costs next to nothing.
fn sets() -> &'static [Set] {
    static SETS: OnceLock<Vec<Set>> = OnceLock::new();
    SETS.get_or_init(|| {
        let font = |bytes: &'static [u8]| {
            FontArc::try_from_slice(bytes).expect("a theme with other fonts isn't offered")
        };
        let set = |outfit: &outfit::Outfit| Set {
            number: outfit.number,
            faces: outfit.faces.map(font),
            icons: font(outfit.icons),
        };
        outfit::all().iter().map(set).collect()
    })
}

fn set_of(number: usize) -> Option<&'static Set> {
    sets().iter().find(|set| set.number == number)
}

impl Fonts {
    pub fn new(loader: Option<FontLoader>) -> Self {
        let faces: [&[u8]; 3] = [
            include_bytes!("../fonts/Quiet.ttf"),
            include_bytes!("../fonts/Plain.ttf"),
            include_bytes!("../fonts/Title.ttf"),
        ];
        Self {
            faces: faces
                .map(|face| FontArc::try_from_slice(face).expect("the bundled fonts are valid")),
            fallback: Arc::new(Mutex::new(Fallback { loader, ..Fallback::default() })),
            lead: TITLE,
            set: 0,
        }
    }

    /// What a size gets if nobody says otherwise.
    pub(crate) fn weight(&self, px: f32) -> Weight {
        Weight::from(px, self.lead)
    }

    /// The font that has a character, and its glyph.
    pub(crate) fn find(&self, weight: Weight, c: char) -> (FontArc, GlyphId) {
        // The letters of a theme come first, and Cartigan's own have those that it lacks.
        if let Some(face) = set_of(self.set).map(|set| &set.faces[weight as usize]) {
            let id = face.glyph_id(c);
            if id.0 != 0 {
                return (face.clone(), id);
            }
        }
        let main = &self.faces[weight as usize];
        let id = main.glyph_id(c);
        if id.0 != 0 {
            return (main.clone(), id);
        }
        let mut fallback = self.fallback.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            for font in &fallback.loaded {
                let id = font.glyph_id(c);
                if id.0 != 0 {
                    return (font.clone(), id);
                }
            }
            let next = fallback.next;
            let Some(bytes) = fallback.loader.as_ref().and_then(|load| load(next)) else {
                fallback.loader = None;
                return (main.clone(), id);
            };
            fallback.next += 1;
            if let Ok(font) = FontRef::try_from_slice_and_index(bytes, 0) {
                fallback.loaded.push(FontArc::new(font));
            }
        }
    }

    /// An icon of the theme, if it has icons of its own.
    pub(crate) fn icon(&self, c: char) -> Option<(FontArc, GlyphId)> {
        let icons = &set_of(self.set)?.icons;
        let id = icons.glyph_id(c);
        (id.0 != 0).then(|| (icons.clone(), id))
    }

    pub fn advance(&self, px: f32, c: char) -> f32 {
        self.advance_in(self.weight(px), px, c)
    }

    pub(crate) fn advance_in(&self, weight: Weight, px: f32, c: char) -> f32 {
        let (font, id) = self.find(weight, c);
        let tight = if weight == Weight::Title { px * TIGHT } else { 0.0 };
        font.as_scaled(font_scale(&font, px)).h_advance(id) - tight
    }

    /// How much closer two letters stand, such as T and o.
    pub(crate) fn kern(&self, weight: Weight, px: f32, before: char, c: char) -> f32 {
        let own = set_of(self.set).map(|set| &set.faces[weight as usize]);
        for font in own.into_iter().chain([&self.faces[weight as usize]]) {
            let (left, right) = (font.glyph_id(before), font.glyph_id(c));
            match (left.0, right.0) {
                (0, 0) => {}
                (0, _) | (_, 0) => return 0.0,
                _ => return font.as_scaled(font_scale(font, px)).kern(left, right),
            }
        }
        0.0
    }

    pub fn width(&self, px: f32, text: &str) -> f32 {
        self.width_in(self.weight(px), px, text)
    }

    pub(crate) fn width_in(&self, weight: Weight, px: f32, text: &str) -> f32 {
        let mut before = None;
        let place = |c| {
            let kern = before.replace(c).map_or(0.0, |old| self.kern(weight, px, old, c));
            kern + self.advance_in(weight, px, c)
        };
        text.chars().map(place).sum()
    }

    /// The text, shortened with an ellipsis if it doesn't fit.
    pub fn fit(&self, px: f32, text: &str, width: f32) -> String {
        if self.width(px, text) <= width {
            return text.to_owned();
        }
        let mut left = width - self.advance(px, '…');
        let mut end = 0;
        for (index, c) in text.char_indices() {
            left -= self.advance(px, c);
            if left < 0.0 {
                break;
            }
            end = index + c.len_utf8();
        }
        format!("{}…", text[..end].trim_end())
    }

    /// Breaks text into at most `max` lines. The last line gets an ellipsis if text is left over.
    pub fn wrap(&self, px: f32, text: &str, width: f32, max: usize) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let mut words = text.split_whitespace().peekable();
        while let Some(word) = words.next() {
            let joined = lines.last().map(|line| format!("{line} {word}"));
            match joined {
                Some(joined) if self.width(px, &joined) <= width => {
                    *lines.last_mut().expect("a line exists") = joined;
                }
                _ if lines.len() == max => {
                    let rest = std::iter::once(word).chain(words).collect::<Vec<_>>().join(" ");
                    let last = lines.last_mut().expect("max is at least 1");
                    *last = self.fit(px, &format!("{last} {rest}"), width);
                    break;
                }
                _ => {
                    // A word wider than the line, such as Japanese text, breaks between characters.
                    let mut line = String::new();
                    for c in word.chars() {
                        let full = self.width(px, &line) + self.advance(px, c) > width;
                        if full && !line.is_empty() && lines.len() + 1 < max {
                            lines.push(std::mem::take(&mut line));
                        }
                        line.push(c);
                    }
                    lines.push(self.fit(px, &line, width));
                }
            }
        }
        lines
    }
}

/// ab_glyph sizes fonts by line height. The interface sizes them by em.
pub(crate) fn font_scale(font: &FontArc, px: f32) -> f32 {
    font.units_per_em().map_or(px, |em| px * font.height_unscaled() / em)
}

//! Fonts, measuring and line breaking.

use std::sync::{Arc, Mutex};

use ab_glyph::{Font, FontArc, FontVec, GlyphId, ScaleFont};

/// Letters stand this much closer than usual, in ems. It suits the large titles.
const TIGHT: f32 = 0.018;

/// Loads a platform font for scripts that Nunito doesn't cover. Called with 0, 1, 2 and so on
/// until it returns `None`, and only once a missing character turns up.
pub type FontLoader = Box<dyn Fn(usize) -> Option<Vec<u8>> + Send>;

#[derive(Default)]
struct Fallback {
    loaded: Vec<FontArc>,
    next: usize,
    loader: Option<FontLoader>,
}

#[derive(Clone)]
pub struct Fonts {
    main: FontArc,
    fallback: Arc<Mutex<Fallback>>,
}

impl Fonts {
    pub fn new(loader: Option<FontLoader>) -> Self {
        let main = FontArc::try_from_slice(include_bytes!("../fonts/Nunito-Bold.ttf"));
        Self {
            main: main.expect("the bundled font is valid"),
            fallback: Arc::new(Mutex::new(Fallback { loader, ..Fallback::default() })),
        }
    }

    /// The font that has a character, and its glyph.
    pub(crate) fn find(&self, c: char) -> (FontArc, GlyphId) {
        let main = &self.main;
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
            if let Ok(font) = FontVec::try_from_vec_and_index(bytes, 0) {
                fallback.loaded.push(FontArc::new(font));
            }
        }
    }

    pub fn advance(&self, px: f32, c: char) -> f32 {
        let (font, id) = self.find(c);
        font.as_scaled(font_scale(&font, px)).h_advance(id) - px * TIGHT
    }

    pub fn width(&self, px: f32, text: &str) -> f32 {
        text.chars().map(|c| self.advance(px, c)).sum()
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

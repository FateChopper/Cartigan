//! Fonts, measuring and line breaking.

use std::sync::{Arc, Mutex, OnceLock};

use ab_glyph::{Font, FontArc, FontRef, GlyphId, ScaleFont};

use crate::outfit::Outfit;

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
    /// The letters of the other outfits, in the order of [`Outfit::ALL`], each read the first
    /// time that outfit is worn.
    others: Arc<[OnceLock<[FontArc; 3]>; 13]>,
    /// The icons of Papercraft, each as a letter, read the first time one is drawn.
    icons: Arc<OnceLock<FontArc>>,
    /// Whose letters are used. What they don't have comes from the usual ones.
    pub(crate) outfit: Outfit,
    fallback: Arc<Mutex<Fallback>>,
    /// From here on, letters are titles. It follows the size of the screen, so the same line is
    /// as strong on a screen with 480 lines as on one with 2160.
    pub(crate) lead: f32,
}

macro_rules! letters {
    ($name:literal) => {
        include_bytes!(concat!("../fonts/themes/", $name, ".ttf"))
    };
}
const CHAKRA: &[u8] = letters!("ChakraPetch-Medium");
const CHAKRA_BOLD: &[u8] = letters!("ChakraPetch-Bold");
const JERSEY: &[u8] = letters!("Jersey10-Regular");
const PATRICK: &[u8] = letters!("PatrickHand-Regular");
const VT: &[u8] = letters!("VT323-Regular");
const COMIC: &[u8] = letters!("ComicNeue-Bold");
const BANGERS: &[u8] = letters!("Bangers-Regular");
const POPPINS: &[u8] = letters!("Poppins-Regular");
const POPPINS_MEDIUM: &[u8] = letters!("Poppins-Medium");
const PAPER_QUIET: &[u8] = letters!("Papercraft-Quiet");
const PAPER_PLAIN: &[u8] = letters!("Papercraft-Plain");
const PAPER_TITLE: &[u8] = letters!("Papercraft-Title");
const PAPER_ICONS: &[u8] = letters!("Papercraft-Icons");
const VARELA: &[u8] = letters!("VarelaRound-Regular");
const HIND_LIGHT: &[u8] = letters!("Hind-Light");
const HIND: &[u8] = letters!("Hind-Regular");
const RAJDHANI: &[u8] = letters!("Rajdhani-Medium");
const RAJDHANI_BOLD: &[u8] = letters!("Rajdhani-SemiBold");
const MICHROMA: &[u8] = letters!("Michroma-Regular");
const FIRA: &[u8] = letters!("FiraSans-Regular");
const FIRA_MEDIUM: &[u8] = letters!("FiraSans-Medium");
const SERIF: &[u8] = letters!("DMSerifDisplay-Regular");

/// Reads a bundled font.
fn read(face: &'static [u8]) -> FontArc {
    FontArc::try_from_slice(face).expect("the bundled fonts are valid")
}

/// The letters of the outfit at `set` in [`Outfit::ALL`] after the usual one, by [`Weight`]. A
/// face used twice is read once.
fn other_faces(set: usize, usual: &[FontArc; 3]) -> [FontArc; 3] {
    let three = |face| {
        let font = read(face);
        [font.clone(), font.clone(), font]
    };
    match set {
        0 => {
            let bold = read(CHAKRA_BOLD);
            [read(CHAKRA), bold.clone(), bold]
        }
        1 => three(JERSEY),
        2 => three(PATRICK),
        3 => three(VT),
        4 => {
            let comic = read(COMIC);
            [comic.clone(), comic, read(BANGERS)]
        }
        5 => [read(POPPINS), read(POPPINS_MEDIUM), read(SERIF)],
        6 => [read(PAPER_QUIET), read(PAPER_PLAIN), read(PAPER_TITLE)],
        7 => three(VARELA),
        8 => {
            let light = read(HIND_LIGHT);
            [light.clone(), read(HIND), light]
        }
        9 => [read(RAJDHANI), read(RAJDHANI_BOLD), read(MICHROMA)],
        10 => {
            let medium = read(FIRA_MEDIUM);
            [read(FIRA), medium.clone(), medium]
        }
        // The usual ones are as round as they have to be.
        _ => usual.clone(),
    }
}

/// How much larger these letters have to be to look as large as the usual ones.
fn grows(outfit: Outfit, weight: Weight) -> f32 {
    match (outfit, weight) {
        (Outfit::Pixel, _) => 1.32,
        (Outfit::Notebook, _) => 1.14,
        (Outfit::Terminal, _) => 1.26,
        (Outfit::Pop, Weight::Title) => 1.12,
        (Outfit::Pop, _) => 1.04,
        (Outfit::Gallery, Weight::Title) => 1.08,
        (Outfit::Gallery, _) => 0.92,
        (Outfit::Crossbar, _) => 1.12,
        (Outfit::Blades, Weight::Title) => 0.74,
        (Outfit::Blades, _) => 1.12,
        _ => 1.0,
    }
}

impl Fonts {
    pub fn new(loader: Option<FontLoader>) -> Self {
        let faces: [&[u8]; 3] = [
            include_bytes!("../fonts/Quiet.ttf"),
            include_bytes!("../fonts/Plain.ttf"),
            include_bytes!("../fonts/Title.ttf"),
        ];
        let faces = faces.map(read);
        Self {
            others: Arc::new(std::array::from_fn(|_| OnceLock::new())),
            icons: Arc::default(),
            outfit: Outfit::Classic,
            faces,
            fallback: Arc::new(Mutex::new(Fallback { loader, ..Fallback::default() })),
            lead: TITLE,
        }
    }

    /// What a size gets if nobody says otherwise.
    pub(crate) fn weight(&self, px: f32) -> Weight {
        Weight::from(px, self.lead)
    }

    /// The letters that are worn, without those of the usual ones that stand in for missing ones.
    fn face(&self, weight: Weight) -> &FontArc {
        let set = Outfit::ALL.iter().position(|outfit| *outfit == self.outfit).unwrap_or(0);
        let set = match set {
            0 => &self.faces,
            set => self.others[set - 1].get_or_init(|| other_faces(set - 1, &self.faces)),
        };
        &set[weight as usize]
    }

    /// How large to set the letters of a font for this size.
    pub(crate) fn scale(&self, font: &FontArc, own: bool, weight: Weight, px: f32) -> f32 {
        font_scale(font, px * if own { grows(self.outfit, weight) } else { 1.0 })
    }

    /// The font that has a character, its glyph, and whether it is one of the outfit's own.
    pub(crate) fn find(&self, weight: Weight, c: char) -> (FontArc, GlyphId, bool) {
        if self.outfit != Outfit::Classic {
            let own = self.face(weight);
            let id = own.glyph_id(c);
            if id.0 != 0 {
                return (own.clone(), id, true);
            }
        }
        let (font, id) = self.find_usual(weight, c);
        (font, id, false)
    }

    fn find_usual(&self, weight: Weight, c: char) -> (FontArc, GlyphId) {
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

    /// An icon of Papercraft.
    pub(crate) fn icon(&self, c: char) -> Option<(FontArc, GlyphId)> {
        let icons = self.icons.get_or_init(|| read(PAPER_ICONS));
        let id = icons.glyph_id(c);
        (id.0 != 0).then(|| (icons.clone(), id))
    }

    pub fn advance(&self, px: f32, c: char) -> f32 {
        self.advance_in(self.weight(px), px, c)
    }

    pub(crate) fn advance_in(&self, weight: Weight, px: f32, c: char) -> f32 {
        let (font, id, own) = self.find(weight, c);
        let tight = if weight == Weight::Title && self.outfit == Outfit::Classic {
            px * TIGHT
        } else {
            0.0
        };
        font.as_scaled(self.scale(&font, own, weight, px)).h_advance(id) - tight
    }

    /// How much closer two letters stand, such as T and o.
    pub(crate) fn kern(&self, weight: Weight, px: f32, before: char, c: char) -> f32 {
        let font = self.face(weight);
        let (left, right) = (font.glyph_id(before), font.glyph_id(c));
        if left.0 == 0 || right.0 == 0 {
            return 0.0;
        }
        font.as_scaled(self.scale(font, true, weight, px)).kern(left, right)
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

    /// The text shortened in one pass, with kerning and the given weight.
    pub(crate) fn fit_in(&self, weight: Weight, px: f32, text: &str, width: f32) -> String {
        if self.width_in(weight, px, text) <= width {
            return text.to_owned();
        }
        let dots = self.advance_in(weight, px, '…');
        let (mut sum, mut before, mut end) = (0.0, None, 0);
        for (index, c) in text.char_indices() {
            let kern = before.replace(c).map_or(0.0, |old| self.kern(weight, px, old, c));
            sum += kern + self.advance_in(weight, px, c);
            if !c.is_whitespace() && sum + self.kern(weight, px, c, '…') + dots <= width {
                end = index + c.len_utf8();
            }
        }
        format!("{}…", &text[..end])
    }

    /// Breaks text into at most `max` lines. The last line gets an ellipsis if text is left over.
    pub fn wrap(&self, px: f32, text: &str, width: f32, max: usize) -> Vec<String> {
        self.wrap_cut(px, text, width, max).0
    }

    /// The same lines, and whether any of the text was left out.
    pub fn wrap_cut(&self, px: f32, text: &str, width: f32, max: usize) -> (Vec<String>, bool) {
        let mut lines: Vec<String> = Vec::new();
        let mut cut = false;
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
                    cut = true;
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
                    cut |= self.width(px, &line) > width;
                    lines.push(self.fit(px, &line, width));
                }
            }
        }
        (lines, cut)
    }
}

/// ab_glyph sizes fonts by line height. The interface sizes them by em.
pub(crate) fn font_scale(font: &FontArc, px: f32) -> f32 {
    font.units_per_em().map_or(px, |em| px * font.height_unscaled() / em)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loaded(fonts: &Fonts) -> Vec<bool> {
        fonts.others.iter().map(|set| set.get().is_some()).collect()
    }

    #[test]
    fn an_outfit_reads_its_letters_only_once_it_is_worn_and_shares_them() {
        let mut fonts = Fonts::new(None);
        assert!(loaded(&fonts).iter().all(|set| !set));
        assert!(fonts.icons.get().is_none());
        let copy = fonts.clone();
        fonts.outfit = Outfit::Pixel;
        let (_, id, own) = fonts.find(Weight::Plain, 'A');
        assert!(own && id.0 != 0);
        let pixel = Outfit::ALL.iter().position(|outfit| *outfit == Outfit::Pixel).unwrap_or(0);
        let expected: Vec<bool> = (0..13).map(|set| set + 1 == pixel).collect();
        assert_eq!(loaded(&fonts), expected);
        assert_eq!(loaded(&copy), expected);
    }

    #[test]
    fn wrapping_says_whether_it_cut_the_text() {
        let fonts = Fonts::new(None);
        let whole = "To be continued…";
        let width = fonts.width(17.0, whole) + 40.0;
        assert_eq!(fonts.wrap_cut(17.0, whole, width, 1), (vec![whole.to_owned()], false));
        let long = "To be continued in the next part of the story";
        let (shown, cut) = fonts.wrap_cut(17.0, long, width, 1);
        assert!(cut);
        assert_eq!(shown.len(), 1);
        assert!(shown[0].ends_with('…'));
        assert_eq!(fonts.wrap(17.0, long, width, 1), shown);
        let word = "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWW";
        assert!(fonts.wrap_cut(17.0, word, width, 1).1);
    }

    #[test]
    fn every_outfit_can_be_worn() {
        let mut fonts = Fonts::new(None);
        for outfit in Outfit::ALL {
            fonts.outfit = outfit;
            for weight in [Weight::Quiet, Weight::Plain, Weight::Title] {
                assert_ne!(fonts.find(weight, 'a').1.0, 0, "{outfit:?} {weight:?}");
            }
        }
        assert!(loaded(&fonts).iter().all(|set| *set));
    }
}

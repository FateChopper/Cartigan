use serde::{Deserialize, Serialize};

use crate::outfit::Outfit;

/// Linear mix-friendly RGBA, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color(pub [f32; 4]);

impl Color {
    pub const WHITE: Self = Self([1.0; 4]);
    pub const BLACK: Self = Self([0.0, 0.0, 0.0, 1.0]);

    pub const fn hex(rgb: u32) -> Self {
        Self([
            ((rgb >> 16) & 255) as f32 / 255.0,
            ((rgb >> 8) & 255) as f32 / 255.0,
            (rgb & 255) as f32 / 255.0,
            1.0,
        ])
    }
    pub fn alpha(self, alpha: f32) -> Self {
        Self([self.0[0], self.0[1], self.0[2], self.0[3] * alpha])
    }
    pub fn mix(self, other: Self, t: f32) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + (other.0[i] - self.0[i]) * t))
    }
    fn channel(value: f32) -> f32 {
        if value <= 0.040_45 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    }
    pub fn luminance(self) -> f32 {
        let [r, g, b, _] = self.0;
        0.2126 * Self::channel(r) + 0.7152 * Self::channel(g) + 0.0722 * Self::channel(b)
    }
    /// Hue in degrees, and how full the color is, from 0 to 1.
    pub(crate) fn hue(self) -> (f32, f32) {
        let [r, g, b, _] = self.0;
        let (high, low) = (r.max(g).max(b), r.min(g).min(b));
        let wide = high - low;
        if wide < 0.001 {
            return (0.0, 0.0);
        }
        let part = if high == r {
            ((g - b) / wide).rem_euclid(6.0)
        } else if high == g {
            (b - r) / wide + 2.0
        } else {
            (r - g) / wide + 4.0
        };
        (part * 60.0, wide / (1.0 - (high + low - 1.0).abs()).max(0.001))
    }
    pub(crate) fn of_hue(hue: f32, full: f32, light: f32) -> Self {
        let wide = full * light.min(1.0 - light);
        let at = |place: f32| {
            let k = (place + hue / 30.0).rem_euclid(12.0);
            light - wide * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
        };
        Self([at(0.0), at(8.0), at(4.0), 1.0])
    }
    /// The same color for a page in another color than mint. It stays exactly as light, so what
    /// could be read before can be read after.
    pub fn dyed(self, dye: Option<Self>) -> Self {
        /// Where the colors of Cartigan are around.
        const MINT: f32 = 178.0;
        /// No color may get much stronger than it was. Green would glow.
        const STRONGER: f32 = 1.3;
        let (own, full) = self.hue();
        let [r, g, b, _] = self.0;
        let most = STRONGER * (r.max(g).max(b) - r.min(g).min(b));
        let Some(dye) = dye.filter(|_| full > 0.0) else { return self };
        let aside = (own - MINT + 180.0).rem_euclid(360.0) - 180.0;
        // Neighbors stay neighbors, only closer together.
        let hue = dye.hue().0 + 0.4 * aside;
        let wanted = self.luminance();
        let color = |light: f32| {
            let wide = full * (1.0 - (2.0 * light - 1.0).abs());
            Self::of_hue(hue, full * (most / wide.max(0.001)).min(1.0), light)
        };
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..12 {
            let middle = (low + high) / 2.0;
            if color(middle).luminance() < wanted {
                low = middle;
            } else {
                high = middle;
            }
        }
        color((low + high) / 2.0).alpha(self.0[3])
    }
    /// WCAG contrast ratio, from 1 to 21.
    pub fn contrast(self, other: Self) -> f32 {
        let (a, b) = (self.luminance() + 0.05, other.luminance() + 0.05);
        a.max(b) / a.min(b)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum ThemeName {
    /// Mint waves under a bright sky.
    #[default]
    Light,
    /// The same waves at night.
    Dark,
    /// Waves on true black, so OLED pixels stay off.
    Amoled,
}

impl ThemeName {
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::Amoled];

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::Amoled => "AMOLED",
        }
    }
}

/// Colors of the moving wallpaper.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waves {
    pub sky: Color,
    pub base: Color,
    pub deep: Color,
    pub crest: Color,
    pub glint: Color,
    pub accent: Color,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub name: ThemeName,
    /// How things are made, besides their colors.
    pub outfit: Outfit,
    pub back: Color,
    /// The dock, pills and sheets.
    pub panel: Color,
    /// Rows on a sheet.
    pub row: Color,
    pub ink: Color,
    pub muted: Color,
    /// The chosen folder's name and the chosen row.
    pub accent: Color,
    pub on_accent: Color,
    /// The outline and lower lip of the dock.
    pub edge: Color,
    /// The outline around the chosen folder and the chosen game.
    pub cursor: Color,
    /// Time and battery.
    pub reading: Color,
    /// Titles on the wallpaper of the upper screen.
    pub title: Color,
    pub title_shadow: Color,
    pub waves: Waves,
}

impl Waves {
    fn blend(self, other: Self, pair: impl Fn(Color, Color) -> Color) -> Self {
        Self {
            sky: pair(self.sky, other.sky),
            base: pair(self.base, other.base),
            deep: pair(self.deep, other.deep),
            crest: pair(self.crest, other.crest),
            glint: pair(self.glint, other.glint),
            accent: pair(self.accent, other.accent),
        }
    }
}

impl Theme {
    /// Every color of two themes, put together by `pair`.
    fn blend(self, other: Self, pair: impl Fn(Color, Color) -> Color) -> Self {
        Self {
            name: self.name,
            outfit: self.outfit,
            back: pair(self.back, other.back),
            panel: pair(self.panel, other.panel),
            row: pair(self.row, other.row),
            ink: pair(self.ink, other.ink),
            muted: pair(self.muted, other.muted),
            accent: pair(self.accent, other.accent),
            on_accent: pair(self.on_accent, other.on_accent),
            edge: pair(self.edge, other.edge),
            cursor: pair(self.cursor, other.cursor),
            reading: pair(self.reading, other.reading),
            title: pair(self.title, other.title),
            title_shadow: pair(self.title_shadow, other.title_shadow),
            waves: self.waves.blend(other.waves, pair),
        }
    }
    /// A step on the way from this theme to another one.
    pub fn mix(self, other: Self, t: f32) -> Self {
        let Self { name, outfit, .. } = if t < 0.5 { self } else { other };
        Self { name, outfit, ..self.blend(other, |a, b| a.mix(b, t)) }
    }
    /// The same theme in another color. See [`Color::dyed`].
    pub fn dyed(self, dye: Option<Color>) -> Self {
        if dye.is_none() { self } else { self.blend(self, |own, _| own.dyed(dye)) }
    }
    /// The glass of whatever is chosen: a panel in the light around it.
    pub fn chosen(&self) -> Color {
        self.panel.mix(self.cursor, if self.name == ThemeName::Light { 0.2 } else { 0.3 })
    }

    /// The light around what is chosen, as dark or bright as it takes to stand out from a panel.
    pub fn rim(&self) -> Color {
        let end = if self.name == ThemeName::Light { Color::hex(0x000000) } else { Color::WHITE };
        let steps = (0..20).map(|step| self.cursor.mix(end, step as f32 * 0.05));
        steps.into_iter().find(|rim| rim.contrast(self.panel) >= 3.2).unwrap_or(self.ink)
    }

    /// Letters that stand back, on something that is chosen this much.
    pub fn quiet(&self, near: f32) -> Color {
        self.muted.mix(self.ink, 0.45 * near)
    }

    /// The same theme with another color for its keys and chosen rows. It gets lighter or darker
    /// until it stands out from the panels.
    pub fn colored(self, color: Color) -> Self {
        let (black, white) = (Color::hex(0x000000), Color::hex(0xffffff));
        let end = if self.name == ThemeName::Light { black } else { white };
        let readable = |accent: &Color| accent.contrast(self.panel) >= 4.5;
        let steps = (0..20).map(|step| color.mix(end, step as f32 * 0.05));
        let accent = steps.into_iter().find(readable).unwrap_or(self.accent);
        let dark = accent.contrast(black) >= accent.contrast(white);
        Self {
            accent,
            on_accent: if dark { black } else { white },
            edge: self.panel.mix(accent, 0.5),
            ..self
        }
    }
}

pub fn theme(name: ThemeName) -> Theme {
    const fn hex(rgb: u32) -> Color {
        Color::hex(rgb)
    }
    match name {
        ThemeName::Light => Theme {
            name,
            outfit: Outfit::Classic,
            back: hex(0xeff9f7),
            panel: hex(0xfcffff),
            row: hex(0xf4fbfb),
            ink: hex(0x1c413e),
            muted: hex(0x466561),
            accent: hex(0x006c62),
            on_accent: hex(0xffffff),
            edge: hex(0x8bc5bf),
            cursor: hex(0x00c6da),
            reading: hex(0x0a2228),
            title: hex(0x102437),
            title_shadow: Color([0.063, 0.141, 0.255, 0.14]),
            waves: Waves {
                sky: hex(0xe6f6ff),
                base: hex(0xc5f1eb),
                deep: hex(0x45b6c4),
                crest: hex(0x97e6d4),
                glint: hex(0xffffff),
                accent: hex(0xb1c8ff),
            },
        },
        ThemeName::Dark => Theme {
            name,
            outfit: Outfit::Classic,
            back: hex(0x101f38),
            panel: hex(0x172c47),
            row: hex(0x1f3753),
            ink: hex(0xf6ffff),
            muted: hex(0xbcd4ef),
            accent: hex(0x62f6dc),
            on_accent: hex(0x000000),
            edge: hex(0x39878a),
            cursor: hex(0x00c6da),
            reading: hex(0xffffff),
            title: hex(0xf2fbff),
            title_shadow: Color([0.0, 0.0, 0.0, 0.73]),
            waves: Waves {
                sky: hex(0x0c1631),
                base: hex(0x111d3e),
                deep: hex(0x293b87),
                crest: hex(0x24bbba),
                glint: hex(0x8df4eb),
                accent: hex(0x9675ec),
            },
        },
        ThemeName::Amoled => Theme {
            name,
            outfit: Outfit::Classic,
            back: hex(0x000000),
            panel: hex(0x292d32),
            row: hex(0x33383e),
            ink: hex(0xf6f9fb),
            muted: hex(0xbec7cb),
            accent: hex(0xa9e6de),
            on_accent: hex(0x000000),
            edge: hex(0x63807f),
            cursor: hex(0x00c6da),
            reading: hex(0xffffff),
            title: hex(0xf2fbff),
            title_shadow: Color([0.0, 0.0, 0.0, 0.73]),
            waves: Waves {
                sky: hex(0x000000),
                base: hex(0x000000),
                deep: hex(0x061629),
                crest: hex(0x097676),
                glint: hex(0x69ffdf),
                accent: hex(0x5088f3),
            },
        },
    }
}

/// Folder colors, in the order that folders get them.
pub const FOLDERS: [(&str, u32); 12] = [
    ("Blue", 0x2998f6),
    ("Pink", 0xff507f),
    ("Lilac", 0xa078ff),
    ("Mint", 0x12bda3),
    ("Orange", 0xe06c38),
    ("Royal", 0x5380e9),
    ("Red", 0xe74a64),
    ("Aqua", 0x21aec8),
    ("Violet", 0x8873ea),
    ("Green", 0x579b55),
    ("Orchid", 0xcd64aa),
    ("Lake", 0x158bb6),
];

/// What dims a page behind something.
pub const VEIL: Color = Color::hex(0x141f3a);
/// The shadow under a light card.
pub const SHADOW: Color = Color::hex(0x0b4a50);
/// The heart of a favorite.
pub const HEART: Color = Color::hex(0xf0355f);
/// Text on a page that is black in every theme.
pub const NIGHT_INK: Color = Color::hex(0xf6ffff);
pub const NIGHT_MUTED: Color = Color::hex(0xb4c4ca);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_readable_in_every_theme() {
        for name in ThemeName::ALL {
            let t = theme(name);
            let w = t.waves;
            for (text, surface) in [
                (t.ink, t.panel),
                (t.ink, t.row),
                (t.muted, t.panel),
                (t.muted, t.row),
                (t.on_accent, t.accent),
                (t.panel, t.ink),
                (t.reading, t.panel),
                (t.ink, w.sky),
                (t.ink, w.base),
                (t.title, w.sky),
                (t.title, w.base),
            ] {
                assert!(text.contrast(surface) >= 4.5, "{name:?}: {:.2}", text.contrast(surface));
            }
            assert!(t.accent.contrast(t.panel) >= 3.0, "{name:?} focus");
            for (_, color) in std::iter::once(("Original", 0)).chain(FOLDERS) {
                let t = t.dyed((color > 0).then(|| Color::hex(color)));
                assert!(t.rim().contrast(t.panel) >= 3.0, "{name:?} {color:x} light");
                assert!(t.ink.contrast(t.chosen()) >= 7.0, "{name:?} {color:x} words");
                assert!(t.quiet(1.0).contrast(t.chosen()) >= 4.5, "{name:?} {color:x} quiet");
            }
        }
        assert!(NIGHT_MUTED.contrast(Color::BLACK) >= 4.5);
    }

    #[test]
    fn another_color_is_as_light_as_the_one_before() {
        for name in ThemeName::ALL {
            let own = theme(name);
            for (color, rgb) in FOLDERS {
                let dyed = own.dyed(Some(Color::hex(rgb)));
                for (before, after) in [
                    (own.panel, dyed.panel),
                    (own.ink, dyed.ink),
                    (own.muted, dyed.muted),
                    (own.accent, dyed.accent),
                    (own.waves.sky, dyed.waves.sky),
                    (own.waves.base, dyed.waves.base),
                ] {
                    assert!(before.contrast(after) < 1.02, "{name:?} {color}");
                }
            }
            // Mint is what it is already, or close to it.
            let mint = own.dyed(Some(Color::hex(0x12bda3))).accent.0;
            assert!(mint.iter().zip(own.accent.0).all(|(a, b)| (a - b).abs() < 0.12));
        }
    }

    #[test]
    fn every_color_of_the_keys_can_be_read_in_every_theme() {
        for name in ThemeName::ALL {
            for (color, rgb) in FOLDERS {
                let t = theme(name).colored(Color::hex(rgb));
                assert!(t.accent.contrast(t.panel) >= 4.5, "{name:?} {color}");
                assert!(t.on_accent.contrast(t.accent) >= 4.5, "{name:?} {color}");
            }
        }
    }
}

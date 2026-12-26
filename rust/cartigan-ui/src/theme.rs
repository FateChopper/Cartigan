use serde::{Deserialize, Serialize};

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
#[derive(Debug, Clone, Copy)]
pub struct Waves {
    pub sky: Color,
    pub base: Color,
    pub deep: Color,
    pub crest: Color,
    pub glint: Color,
    pub accent: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub name: ThemeName,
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
    /// Time and battery.
    pub reading: Color,
    /// Titles on the wallpaper of the upper screen.
    pub title: Color,
    pub title_shadow: Color,
    pub waves: Waves,
}

impl Theme {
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
            back: hex(0xeff9f7),
            panel: hex(0xfcffff),
            row: hex(0xf4fbfb),
            ink: hex(0x1c413e),
            muted: hex(0x50736e),
            accent: hex(0x006c62),
            on_accent: hex(0xffffff),
            edge: hex(0x8bc5bf),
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
            back: hex(0x101f38),
            panel: hex(0x172c47),
            row: hex(0x1f3753),
            ink: hex(0xf6ffff),
            muted: hex(0xbcd4ef),
            accent: hex(0x62f6dc),
            on_accent: hex(0x000000),
            edge: hex(0x39878a),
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
            back: hex(0x000000),
            panel: hex(0x292d32),
            row: hex(0x33383e),
            ink: hex(0xf6f9fb),
            muted: hex(0xbec7cb),
            accent: hex(0xa9e6de),
            on_accent: hex(0x000000),
            edge: hex(0x63807f),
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
        }
        assert!(NIGHT_MUTED.contrast(Color::BLACK) >= 4.5);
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

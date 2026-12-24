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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeName {
    /// A display case lined with green felt, with brass fittings.
    #[default]
    Case,
    /// Cool console plastic with berry buttons.
    Shell,
    /// True black, so OLED pixels stay off.
    Midnight,
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    /// The molded tray that holds the collection.
    pub tray: Color,
    /// A slot pressed into the tray.
    pub recess: Color,
    /// Raised surfaces: the tab strip, buttons and rows.
    pub panel: Color,
    pub ink: Color,
    pub muted: Color,
    pub accent: Color,
    pub on_accent: Color,
    /// Light that catches the lower edge of a recess.
    pub edge: Color,
    /// Back wall of the case on the upper screen. It stays dark in every theme.
    pub wall: Color,
}

pub fn theme(name: ThemeName) -> Theme {
    match name {
        ThemeName::Case => Theme {
            tray: Color::hex(0x14332d),
            recess: Color::hex(0x0b211d),
            panel: Color::hex(0x1f463e),
            ink: Color::hex(0xf5f0e1),
            muted: Color::hex(0xb3c5b8),
            accent: Color::hex(0xe3b355),
            on_accent: Color::hex(0x231803),
            edge: Color::hex(0x2c5a50),
            wall: Color::hex(0x0c231f),
        },
        ThemeName::Shell => Theme {
            tray: Color::hex(0xc9ccd8),
            recess: Color::hex(0xb1b5c6),
            panel: Color::hex(0xe1e4ec),
            ink: Color::hex(0x20213a),
            muted: Color::hex(0x484b66),
            accent: Color::hex(0xa3205b),
            on_accent: Color::hex(0xffffff),
            edge: Color::hex(0xeff1f6),
            wall: Color::hex(0x191a2a),
        },
        ThemeName::Midnight => Theme {
            tray: Color::hex(0x000000),
            recess: Color::hex(0x12131c),
            panel: Color::hex(0x20222f),
            ink: Color::hex(0xf1f2f8),
            muted: Color::hex(0xa6a9bf),
            accent: Color::hex(0xf0568c),
            on_accent: Color::hex(0x1b0510),
            edge: Color::hex(0x2a2c3b),
            wall: Color::hex(0x050508),
        },
    }
}

/// Text on the upper screen, which is dark in every theme.
pub const CASE_INK: Color = Color::hex(0xf5f0e1);
pub const CASE_MUTED: Color = Color::hex(0xb9c4bd);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_readable_in_every_theme() {
        for name in [ThemeName::Case, ThemeName::Shell, ThemeName::Midnight] {
            let t = theme(name);
            for (text, surface) in [
                (t.ink, t.tray),
                (t.ink, t.panel),
                (t.ink, t.recess),
                (t.muted, t.tray),
                (t.muted, t.panel),
                (t.on_accent, t.accent),
                (CASE_INK, t.wall),
                (CASE_MUTED, t.wall),
            ] {
                assert!(text.contrast(surface) >= 4.5, "{name:?}: {:.2}", text.contrast(surface));
            }
            assert!(t.accent.contrast(t.tray) >= 3.0, "{name:?} focus ring");
        }
    }
}

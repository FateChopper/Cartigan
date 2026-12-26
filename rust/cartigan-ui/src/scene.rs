//! The live wallpapers. Every pixel is computed for the screen it is on, so they are as sharp on a
//! 4K screen as on the Thor, and they move at whatever rate the screen has.

use serde::{Deserialize, Serialize};

use crate::theme::{Color, ThemeName};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum Wallpaper {
    /// Clear bubbles that rise at different depths.
    Bubbles,
    /// Rounded tiles with light running over them.
    Tiles,
    /// Clouds over rolling hills.
    Hills,
    /// Silky bands.
    Ribbons,
    /// Twinkling stars and now and then a falling one.
    Stars,
    /// Wide soft stripes with a grid of dots.
    Candy,
    /// A fine grid of dots, like on the paper of a sketchbook.
    Dots,
    /// Small things from a game room, that float over the same grid.
    Symbols,
    /// One that the player picked. See [`crate::paper`].
    Picture,
    /// The waves of R370.
    #[default]
    Waves,
}

impl Wallpaper {
    /// All that Cartigan brings.
    pub const ALL: [Self; 9] = [
        Self::Waves,
        Self::Bubbles,
        Self::Tiles,
        Self::Hills,
        Self::Ribbons,
        Self::Stars,
        Self::Candy,
        Self::Symbols,
        Self::Dots,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Bubbles => "Bubbles",
            Self::Tiles => "Tiles",
            Self::Hills => "Hills",
            Self::Ribbons => "Ribbons",
            Self::Stars => "Stars",
            Self::Candy => "Candy",
            Self::Dots => "Dot grid",
            Self::Symbols => "Symbols",
            Self::Picture => "Your picture",
            Self::Waves => "Waves",
        }
    }
}

/// Seconds after which every wallpaper is back where it began.
pub const LOOP: f64 = 3000.0;

/// One frame of a wallpaper.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    pub wallpaper: Wallpaper,
    pub lower: bool,
    /// How visible it is, from 0 to 1.
    pub shown: f32,
    /// Part of [`LOOP`], from 0 to 1.
    pub phase: f32,
    /// Top, bottom, first and second shape, light and the color of the chosen folder.
    pub colors: [f32; 18],
}

impl Scene {
    pub fn at(wallpaper: Wallpaper, colors: [Color; 6], lower: bool, time: f64) -> Self {
        Self {
            wallpaper,
            lower,
            shown: 1.0,
            phase: (time / LOOP).rem_euclid(1.0) as f32,
            colors: crate::wave::flat(colors),
        }
    }
}

/// Top, bottom, first and second shape, light and the color of the chosen folder. `dye` is the
/// color of the theme if it isn't mint.
pub(crate) fn colors(
    wallpaper: Wallpaper,
    theme: ThemeName,
    dye: Option<Color>,
    shade: Color,
) -> [Color; 6] {
    use Wallpaper::{Bubbles, Candy, Dots, Hills, Picture, Ribbons, Stars, Symbols, Tiles, Waves};
    let [top, low, first, second, light] = match (theme, wallpaper) {
        (ThemeName::Light, Bubbles | Picture | Waves) => {
            [0xf3fbff, 0xbfe9f2, 0xffffff, 0x8fdde8, 0xffffff]
        }
        (ThemeName::Light, Tiles) => [0xf4f8fb, 0xd3e6f0, 0xffffff, 0xaed9ea, 0xffffff],
        (ThemeName::Light, Hills) => [0x9fdcff, 0xe9faff, 0xa6e3a0, 0x7fd0a4, 0xffffff],
        (ThemeName::Light, Ribbons) => [0xeef6ff, 0xc9ecf0, 0x8fe0dc, 0xa9ccff, 0xffffff],
        (ThemeName::Light, Stars) => [0xe4ecff, 0xd3f1f4, 0xffffff, 0xffe9a8, 0xffffff],
        (ThemeName::Light, Candy) => [0xf0fbfb, 0xcdeff0, 0xffffff, 0xb2e4ec, 0xffffff],
        (ThemeName::Light, Dots | Symbols) => [0xfbfcfd, 0xe3f0f4, 0xffffff, 0xaed3de, 0xffffff],
        (ThemeName::Dark, Bubbles | Picture | Waves) => {
            [0x0b1838, 0x12385e, 0x2f79a8, 0x33c3c4, 0x9df3ff]
        }
        (ThemeName::Dark, Tiles) => [0x0d1a33, 0x143252, 0x23486e, 0x2c8f9f, 0x8df4eb],
        (ThemeName::Dark, Hills) => [0x0a1433, 0x26407a, 0x1d5a5c, 0x123d4d, 0xcfe4ff],
        (ThemeName::Dark, Ribbons) => [0x0a1530, 0x102a4c, 0x1c8f9c, 0x4858b8, 0x9df3ff],
        (ThemeName::Dark, Stars) => [0x070d26, 0x1a2a5e, 0xffffff, 0xffdf94, 0xcfe4ff],
        (ThemeName::Dark, Candy) => [0x0f2140, 0x153556, 0x1b3f63, 0x226a80, 0x8df4eb],
        (ThemeName::Dark, Dots | Symbols) => [0x0c1a36, 0x133152, 0x4b86b4, 0x2a5a80, 0x9df3ff],
        (ThemeName::Amoled, Bubbles | Picture | Waves) => {
            [0x000000, 0x000000, 0x0c4a5c, 0x0b7a7a, 0x69ffdf]
        }
        (ThemeName::Amoled, Tiles) => [0x000000, 0x000000, 0x0c1c26, 0x0b5a62, 0x69ffdf],
        (ThemeName::Amoled, Hills) => [0x000000, 0x030a18, 0x062a28, 0x031618, 0xaad4ff],
        (ThemeName::Amoled, Ribbons) => [0x000000, 0x000000, 0x075a60, 0x1a2f78, 0x69ffdf],
        (ThemeName::Amoled, Stars) => [0x000000, 0x000000, 0xffffff, 0xffdf94, 0xaad4ff],
        (ThemeName::Amoled, Candy) => [0x000000, 0x000000, 0x08161c, 0x0a3a44, 0x69ffdf],
        (ThemeName::Amoled, Dots | Symbols) => [0x000000, 0x000000, 0x1b6d78, 0x123840, 0x69ffdf],
    }
    .map(|rgb| Color::hex(rgb).dyed(dye));
    // Some stars stay golden.
    let second = match (wallpaper, theme) {
        (Stars, ThemeName::Light) => Color::hex(0xffe9a8),
        (Stars, _) => Color::hex(0xffdf94),
        _ => second,
    };
    let shade = match theme {
        ThemeName::Light => shade.mix(Color::WHITE, 0.3),
        ThemeName::Dark => shade.mix(Color::hex(0x0b1838), 0.25),
        ThemeName::Amoled => shade.mix(Color::BLACK, 0.45),
    };
    [top, low, first, second, light, shade]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::theme;

    #[test]
    fn text_is_readable_on_every_wallpaper() {
        for name in ThemeName::ALL {
            for wallpaper in Wallpaper::ALL {
                let [top, low, ..] = colors(wallpaper, name, None, Color::hex(0x2998f6));
                for back in [top, low] {
                    let contrast = theme(name).title.contrast(back);
                    assert!(contrast >= 7.0, "{name:?} {wallpaper:?}: {contrast:.1}");
                }
            }
        }
    }

    #[test]
    fn a_wallpaper_starts_over_without_a_jump() {
        let at = |time| Scene::at(Wallpaper::Tiles, [Color::WHITE; 6], true, time);
        assert_eq!(at(3.0), at(3.0 + LOOP * 4.0));
    }
}

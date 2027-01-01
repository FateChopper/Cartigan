//! The live wallpapers. Each one is a place of its own: far things come from Blender, near things
//! are drawn for the screen they are on, so they are as sharp on a 4K screen as on the Thor. They
//! move at whatever rate the screen has.

use serde::{Deserialize, Serialize};

use crate::theme::{Color, ThemeName};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum Wallpaper {
    /// Bubbles of soap in a garden that is out of focus.
    Bubbles,
    /// A wall of thick glass tiles, and a light that walks over them.
    Tiles,
    /// A meadow with round hills and trees.
    Hills,
    /// Bands of silk.
    Ribbons,
    /// Over the clouds, among golden stars.
    Stars,
    /// A land of cream, jelly and sweets.
    Candy,
    /// Pearls on a floor, that rise and sink in long waves.
    Dots,
    /// Small things from a game room, before a sunny wall.
    Symbols,
    /// Hot-air balloons over the clouds.
    Balloons,
    /// Cherry trees that lose their petals.
    Blossom,
    /// The ground of a small moon, with planets in its sky.
    Planets,
    /// Where the avatar lives, in the color that the player chose for it. Nobody picks it.
    Room,
    /// A sun over a street of light. This one and the next five belong to an outfit.
    Sunset,
    /// Hills and clouds of large pixels.
    Pixels,
    /// A page of a notebook, with doodles.
    Page,
    /// Signs that rain down a tube screen.
    Tube,
    /// Rays and dots of a printed comic.
    Halftone,
    /// Large paper shapes on a white wall.
    Shapes,
    /// Layers of cut paper around a light.
    Paper,
    /// Colored waves with round lights. This one and the next five belong to a console theme.
    Swirl,
    /// Thin silk that waves in the dark.
    Silk,
    /// A green light with rings around it.
    Core,
    /// A plain ground between two rails.
    Slate,
    /// Fine lines behind a large white frame.
    Stripes,
    /// A bright place with a round floor.
    Ground,
    /// One that the player picked. See [`crate::paper`].
    Picture,
    /// Calm water under soft clouds, and northern lights at night.
    #[default]
    Waves,
}

impl Wallpaper {
    /// The air behind words at the left, because of what floats there: how thick it must be, and its
    /// color above and below. Only what floats fades into it, as it is the sky's own color. Light
    /// words need the most in the dark theme, where things are bright and the night isn't black.
    pub(crate) fn air(self, theme: ThemeName, dye: Option<Color>) -> (f32, [Color; 2]) {
        let ([light, dark, black], night) = match self {
            Self::Balloons => ([0.42, 0.88, 0.66], [0x26356e, 0x384682]),
            Self::Dots => ([0.42, 0.84, 0.66], [0x1a3460, 0x1c3560]),
            Self::Ribbons => ([0.42, 0.84, 0.66], [0x162e64, 0x1a406c]),
            Self::Stars => ([0.42, 0.93, 0.66], [0x2f357c, 0x3a428c]),
            Self::Symbols => ([0.42, 0.84, 0.66], [0x223c64, 0x142850]),
            Self::Blossom => ([0.42, 0.7, 0.45], [0x40356a, 0x40386c]),
            Self::Candy => ([0.42, 0.7, 0.45], [0x47336e, 0x4a3468]),
            Self::Planets => ([0.42, 0.7, 0.45], [0x28195a, 0x3a236e]),
            Self::Bubbles => ([0.0, 0.5, 0.0], [0x2a3069, 0x253f64]),
            Self::Tiles => ([0.0, 0.5, 0.0], [0x143264, 0x143264]),
            _ => return (0.0, [Color::WHITE; 2]),
        };
        match theme {
            ThemeName::Light => (light, [Color::WHITE; 2]),
            ThemeName::Dark => {
                let dye = dye.filter(|_| self.dyes());
                (dark, night.map(|rgb| Color::hex(rgb).dyed(dye)))
            }
            ThemeName::Amoled => (black, [Color::hex(0); 2]),
        }
    }

    /// All that Cartigan brings.
    pub const ALL: [Self; 12] = [
        Self::Waves,
        Self::Bubbles,
        Self::Tiles,
        Self::Hills,
        Self::Ribbons,
        Self::Stars,
        Self::Candy,
        Self::Symbols,
        Self::Dots,
        Self::Balloons,
        Self::Blossom,
        Self::Planets,
    ];

    /// Those that belong to an outfit. They have colors of their own in every theme.
    pub const WORN: [Self; 13] = [
        Self::Sunset,
        Self::Pixels,
        Self::Page,
        Self::Tube,
        Self::Halftone,
        Self::Shapes,
        Self::Paper,
        Self::Swirl,
        Self::Silk,
        Self::Core,
        Self::Slate,
        Self::Stripes,
        Self::Ground,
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
            Self::Balloons => "Balloons",
            Self::Blossom => "Blossom",
            Self::Planets => "Planets",
            Self::Sunset => "Sunset drive",
            Self::Pixels => "Pixel hills",
            Self::Page => "Notebook page",
            Self::Tube => "Tube screen",
            Self::Halftone => "Comic rays",
            Self::Shapes => "Wall shapes",
            Self::Paper => "Paper stage",
            Self::Swirl => "Colored waves",
            Self::Silk => "Dark silk",
            Self::Core => "Green core",
            Self::Slate => "Two rails",
            Self::Stripes => "White frame",
            Self::Ground => "Round floor",
            Self::Room => "Avatar",
            Self::Picture => "Your picture",
            Self::Waves => "Waves",
        }
    }

    /// Whether it goes on from the upper screen to the lower one and answers to fingers. Those of the
    /// big themes have ways of their own.
    pub(crate) fn is_sheet(self) -> bool {
        Self::ALL.contains(&self)
    }

    /// Whether it takes on the color of the theme. Grass stays green, and sweets stay pink.
    fn dyes(self) -> bool {
        matches!(self, Self::Waves | Self::Tiles | Self::Ribbons | Self::Dots | Self::Symbols)
    }
}

/// Seconds after which every wallpaper is back where it began.
pub const LOOP: f64 = 3000.0;

/// What gives a wallpaper its colors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
    /// How much it is light, dark and black. More than one of them on the way between two themes.
    pub mood: [f32; 3],
    /// The color of the chosen folder, or of the avatar's room.
    pub shade: [f32; 3],
    /// Turns the colors for a theme that isn't mint, column by column.
    pub dye: [f32; 9],
}

impl Air {
    pub fn new(wallpaper: Wallpaper, theme: ThemeName, dye: Option<Color>, shade: Color) -> Self {
        let mood = match theme {
            ThemeName::Light => [1.0, 0.0, 0.0],
            ThemeName::Dark => [0.0, 1.0, 0.0],
            ThemeName::Amoled => [0.0, 0.0, 1.0],
        };
        let [r, g, b, _] = shade.0;
        let dye = turned(dye.filter(|_| wallpaper.dyes()));
        Self { mood, shade: [r, g, b], dye }
    }

    pub(crate) fn mix(self, to: Self, t: f32) -> Self {
        fn all<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
            std::array::from_fn(|i| crate::tween::mix(a[i], b[i], t))
        }
        Self {
            mood: all(self.mood, to.mood, t),
            shade: all(self.shade, to.shade, t),
            dye: all(self.dye, to.dye, t),
        }
    }
}

/// Turns mint to the hue of `dye` and leaves every color as light as it was. Hues beside mint come
/// closer to it, as in [`Color::dyed`].
fn turned(dye: Option<Color>) -> [f32; 9] {
    /// How bright red, green and blue are.
    const LIGHT: [f32; 3] = [0.2126, 0.7152, 0.0722];
    let same = std::array::from_fn(|i| if i % 4 == 0 { 1.0 } else { 0.0 });
    let Some(dye) = dye.filter(|dye| dye.hue().1 > 0.0) else { return same };
    // A hue as a color without any light of its own.
    let bare = |hue: f32| {
        let [r, g, b, _] = Color::of_hue(hue, 1.0, 0.5).0;
        let light = r * LIGHT[0] + g * LIGHT[1] + b * LIGHT[2];
        [r - light, g - light, b - light]
    };
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (mint, wanted) = (bare(178.0), bare(dye.hue().0));
    // Two directions that hold every color without light: along mint, and across it.
    let across = |along: [f32; 3]| {
        [
            along[1] * LIGHT[2] - along[2] * LIGHT[1],
            along[2] * LIGHT[0] - along[0] * LIGHT[2],
            along[0] * LIGHT[1] - along[1] * LIGHT[0],
        ]
    };
    let (mint_side, wanted_side) = (across(mint), across(wanted));
    let near = 0.4
        * (dot(mint_side, mint_side) / dot(wanted_side, wanted_side)).sqrt()
        * (dot(wanted, wanted) / dot(mint, mint)).sqrt();
    std::array::from_fn(|i| {
        // What becomes of one of red, green and blue, and one part of it.
        let (from, to) = (i / 3, i % 3);
        let light = LIGHT[from];
        let own: [f32; 3] = std::array::from_fn(|k| f32::from(u8::from(k == from)) - light);
        let along = dot(own, mint) / dot(mint, mint);
        let rest: [f32; 3] = std::array::from_fn(|k| own[k] - along * mint[k]);
        let side = dot(rest, mint_side) / dot(mint_side, mint_side);
        light + 0.8 * along * wanted[to] + near * side * wanted_side[to]
    })
}

/// One frame of a wallpaper.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    pub wallpaper: Wallpaper,
    pub lower: bool,
    /// How visible it is, from 0 to 1.
    pub shown: f32,
    /// Part of [`LOOP`], from 0 to 1.
    pub phase: f32,
    pub air: Air,
    /// How far what is on both screens was carried to the side by going through the folders, and how
    /// fast that goes.
    pub walk: [f32; 2],
    /// The waves that fingers started: where on the sheet, how many seconds ago, and how strong.
    pub rings: [[f32; 4]; RINGS],
    /// Whether the name stands beside the folder, on a wide handheld with one screen. Things that
    /// float there make room for it.
    pub beside: bool,
}

/// So many waves can be there at once.
pub const RINGS: usize = 6;

impl Scene {
    pub fn at(wallpaper: Wallpaper, air: Air, lower: bool, time: f64) -> Self {
        let phase = (time / LOOP).rem_euclid(1.0) as f32;
        let (walk, rings) = ([0.0; 2], [[0.0; 4]; RINGS]);
        Self { wallpaper, lower, shown: 1.0, phase, air, walk, rings, beside: false }
    }
}

/// The sky, the ground where the name of a folder stands, and two things of a place, for the small
/// pictures of it. `dye` is the color of the theme if it isn't mint.
pub(crate) fn colors(wallpaper: Wallpaper, theme: ThemeName, dye: Option<Color>) -> [Color; 4] {
    use Wallpaper::{Balloons, Blossom, Bubbles, Candy, Dots, Hills, Picture, Planets, Ribbons};
    use Wallpaper::{Room, Stars, Symbols, Tiles, Waves};
    let all = match (theme, wallpaper) {
        // These have one light only.
        (_, Wallpaper::Sunset) => [0x2a0a52, 0x0d0420, 0xff4fc3, 0xffc45c],
        (_, Wallpaper::Pixels) => [0x9fe0ff, 0x93dd6c, 0xffffff, 0x3aa655],
        (_, Wallpaper::Page) => [0xfbf6e6, 0xfbf6e6, 0xe4574f, 0x8fb0dd],
        (_, Wallpaper::Tube) => [0x010803, 0x010803, 0x1c9c45, 0x0a3a1a],
        (_, Wallpaper::Halftone) => [0xffd91f, 0xffe768, 0xff8a1f, 0xff4f7b],
        (_, Wallpaper::Paper) => [0xf9dfae, 0xfbeed2, 0xf2a04a, 0x63b5a5],
        (_, Wallpaper::Shapes) => [0xf3f1ec, 0xf3f1ec, 0xe5391f, 0x1f49c9],
        (_, Wallpaper::Swirl) => [0x1779b8, 0x0b3f78, 0x5fdcec, 0x7f63dc],
        (_, Wallpaper::Silk) => [0x174f8c, 0x0b2340, 0x9fd8ff, 0x2f80c0],
        (_, Wallpaper::Core) => [0x0a0f0a, 0x0d140d, 0x9be22d, 0x2c4a12],
        (_, Wallpaper::Slate) => [0xebebeb, 0xebebeb, 0xee4035, 0x00b4cc],
        (_, Wallpaper::Stripes) => [0xeef1f3, 0xf6f8f9, 0x35c1ee, 0xc9d3d9],
        (_, Wallpaper::Ground) => [0xd6edf8, 0xf4fafc, 0xffffff, 0x8fd3ee],
        (ThemeName::Light, Waves | Picture) => [0x86d3ec, 0xa6e4ea, 0xffffff, 0xe4f6f8],
        (ThemeName::Light, Bubbles) => [0xbfdcff, 0xc8ead2, 0xffffff, 0xffd3e0],
        (ThemeName::Light, Tiles) => [0xc4e6ee, 0xe6f8fb, 0xbdebe8, 0xd9d3f5],
        (ThemeName::Light, Hills) => [0x6bbff7, 0xa6dc98, 0xffffff, 0x5fb96a],
        (ThemeName::Light, Ribbons) => [0xc2ddfc, 0xf7fbff, 0x6be0e6, 0xa9c6ff],
        (ThemeName::Light, Stars) => [0x9eadfa, 0xe6ebfa, 0xffdb75, 0xffe6e6],
        (ThemeName::Light, Candy) => [0xffc2db, 0xffe9ea, 0xff7fa3, 0x8fc9ff],
        (ThemeName::Light, Dots) => [0xd6f0f6, 0xf6fcfe, 0x5cd1e0, 0xffffff],
        (ThemeName::Light, Symbols) => [0xd4eef4, 0xe2f4f7, 0xff8ca6, 0xffd16b],
        (ThemeName::Light, Balloons) => [0x54adfa, 0xe6eefa, 0xff8578, 0xffcc5c],
        (ThemeName::Light, Blossom) => [0xb3dbff, 0xffd9e4, 0xff9fbe, 0xffd3e0],
        (ThemeName::Light, Planets) => [0xb3adff, 0xeae4f4, 0xffcc9e, 0x9ed9ff],
        (ThemeName::Light, Room) => [0xa8d8ff, 0xc8e6ff, 0xffffff, 0x8fd0ff],
        (ThemeName::Dark, Waves | Picture) => [0x0c1a3c, 0x144a6c, 0x1b8396, 0x2c6ea0],
        (ThemeName::Dark, Bubbles) => [0x0f1646, 0x1d3a4a, 0x6b7bb0, 0x4a3a6c],
        (ThemeName::Dark, Tiles) => [0x12305c, 0x12294c, 0x1c7a8a, 0x50389a],
        (ThemeName::Dark, Hills) => [0x141f52, 0x1c3c40, 0xffec8c, 0x2a5058],
        (ThemeName::Dark, Ribbons) => [0x0d1a44, 0x152c5c, 0x1f9ebc, 0x4a6cea],
        (ThemeName::Dark, Stars) => [0x161c52, 0x30386a, 0xffd978, 0x5a68b0],
        (ThemeName::Dark, Candy) => [0x24164c, 0x382a5c, 0xb04a78, 0x4a62b0],
        (ThemeName::Dark, Dots) => [0x122650, 0x142c54, 0x38ccea, 0x34587e],
        (ThemeName::Dark, Symbols) => [0x142c50, 0x122444, 0xf08aa0, 0xeec070],
        (ThemeName::Dark, Balloons) => [0x142052, 0x303c68, 0xc86a62, 0xc8a04a],
        (ThemeName::Dark, Blossom) => [0x1c1a4c, 0x3c2c58, 0xa86a8c, 0xf0b0d0],
        (ThemeName::Dark, Planets) => [0x180c40, 0x34325c, 0xe0a07c, 0x70b8ea],
        (ThemeName::Dark, Room) => [0x2a4a70, 0x24405f, 0x7fb8e6, 0x1c3350],
        (ThemeName::Amoled, Waves | Picture) => [0x000000, 0x03181e, 0x0c5058, 0x1a2858],
        (ThemeName::Amoled, Bubbles) => [0x000000, 0x020806, 0x3c4a5c, 0x141020],
        (ThemeName::Amoled, Tiles) => [0x04181c, 0x020405, 0x0c4a50, 0x1c1030],
        (ThemeName::Amoled, Hills) => [0x000003, 0x040c0c, 0xccc266, 0x0a1430],
        (ThemeName::Amoled, Ribbons) => [0x000000, 0x000306, 0x0a4e54, 0x1c2c70],
        (ThemeName::Amoled, Stars) => [0x000003, 0x0a0c1c, 0xe0b85c, 0x181c48],
        (ThemeName::Amoled, Candy) => [0x04000a, 0x12081c, 0x5c1838, 0x141c50],
        (ThemeName::Amoled, Dots) => [0x000304, 0x000608, 0x14949a, 0x0c2026],
        (ThemeName::Amoled, Symbols) => [0x000406, 0x000304, 0x9c5060, 0xa07c40],
        (ThemeName::Amoled, Balloons) => [0x000003, 0x0a0c1c, 0x94504a, 0x907030],
        (ThemeName::Amoled, Blossom) => [0x000003, 0x040a0a, 0x502c4c, 0xbc7c9e],
        (ThemeName::Amoled, Planets) => [0x000003, 0x141420, 0xa87050, 0x406c90],
        (ThemeName::Amoled, Room) => [0x05090e, 0x04070b, 0x8fd0ff, 0x060c12],
    };
    let dye = dye.filter(|_| wallpaper.dyes());
    all.map(|rgb| Color::hex(rgb).dyed(dye))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{FOLDERS, theme};

    #[test]
    fn text_is_readable_on_every_wallpaper() {
        for name in ThemeName::ALL {
            for wallpaper in Wallpaper::ALL {
                let [_, ground, ..] = colors(wallpaper, name, None);
                let contrast = theme(name).title.contrast(ground);
                assert!(contrast >= 7.0, "{name:?} {wallpaper:?}: {contrast:.1}");
            }
        }
    }

    #[test]
    fn words_are_readable_in_the_air_before_whatever_floats_there() {
        let dyes = FOLDERS.into_iter().map(|(_, rgb)| Some(Color::hex(rgb)));
        for dye in std::iter::once(None).chain(dyes) {
            for (name, wallpaper) in
                ThemeName::ALL.into_iter().flat_map(|name| Wallpaper::ALL.map(|own| (name, own)))
            {
                let (much, air) = wallpaper.air(name, dye);
                if much == 0.0 {
                    continue;
                }
                let title = theme(name).dyed(dye).title;
                let [_, _, first, second] = colors(wallpaper, name, dye);
                for (thing, air) in [first, second].into_iter().flat_map(|c| air.map(|a| (c, a))) {
                    let behind = thing.mix(air, much);
                    // The small line under the name lets a little of it through.
                    let contrast = behind.mix(title, 0.92).contrast(behind);
                    assert!(contrast >= 4.5, "{name:?} {wallpaper:?} {dye:?}: {contrast:.1}");
                }
            }
        }
    }

    #[test]
    fn a_wallpaper_starts_over_without_a_jump() {
        let air = Air::new(Wallpaper::Tiles, ThemeName::Light, None, Color::WHITE);
        let at = |time| Scene::at(Wallpaper::Tiles, air, true, time);
        assert_eq!(at(3.0), at(3.0 + LOOP * 4.0));
    }

    #[test]
    fn a_dye_leaves_the_light_alone() {
        let light = |[r, g, b]: [f32; 3]| 0.2126 * r + 0.7152 * g + 0.0722 * b;
        for (_, rgb) in FOLDERS {
            let m = turned(Some(Color::hex(rgb)));
            for color in [[1.0; 3], [0.2, 0.8, 0.7], [0.1, 0.3, 0.9], [0.4, 0.4, 0.4]] {
                let new = std::array::from_fn(|to| (0..3).map(|k| color[k] * m[3 * k + to]).sum());
                assert!((light(color) - light(new)).abs() < 0.001, "{color:?} {new:?}");
            }
            // White stays white, and grey stays grey.
            let grey: f32 = m[0] + m[3] + m[6];
            assert!((grey - 1.0).abs() < 0.001);
        }
    }
}

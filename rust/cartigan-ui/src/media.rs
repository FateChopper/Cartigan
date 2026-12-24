//! What each system's games and folder look like.

use crate::skin::{Shape, Skin};
use crate::skin_data as data;
use crate::theme::Color;

/// The mold that a game is made in. They are Cartigan's own shapes and carry no logos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Die {
    Standard,
    /// A narrow dark card.
    Switch,
    /// A wide low cartridge with shoulders.
    Advance,
    /// A small dark card.
    Ds,
    Disc,
}

impl Die {
    pub fn is_disc(self) -> bool {
        self == Self::Disc
    }
    pub fn shape(self) -> &'static Shape {
        match self {
            Self::Standard => &data::STANDARD,
            Self::Switch => &data::SWITCH,
            Self::Advance => &data::ADVANCE,
            Self::Ds => &data::DS,
            Self::Disc => &data::DISC,
        }
    }
}

/// The name that fits on the strip of a cartridge.
pub fn short_name(system: &str) -> &str {
    match system {
        "PlayStation Portable" | "Sony PlayStation Portable" => "PSP",
        "PlayStation 2" => "PS2",
        "PlayStation 3" => "PS3",
        "PlayStation" => "PS1",
        "Nintendo 3DS" => "3DS",
        "Nintendo DS" => "NDS",
        "Nintendo Switch" => "Switch",
        "Game Boy Advance" => "GBA",
        "Game Boy Color" => "GBC",
        "Nintendo 64" => "N64",
        "Master System" => "SMS",
        "Virtual Boy" => "VB",
        "Neo Geo Pocket" => "NGP",
        "PC Engine CD" => "PCE CD",
        "ZX Spectrum" => "ZX",
        "Atari Jaguar" => "Jaguar",
        "Amstrad CPC" => "CPC",
        "ColecoVision" => "Coleco",
        "Intellivision" => "Intv",
        "Pokémon Mini" => "Poké Mini",
        "Game & Watch" => "G&W",
        "Sharp X68000" => "X68000",
        "WonderSwan" => "WS",
        "SuperGrafx" => "SGX",
        "Atari 2600" => "2600",
        "Atari 5200" => "5200",
        "Atari 7800" => "7800",
        name => name,
    }
}

pub fn die(system: &str) -> Die {
    match short_name(system) {
        "Switch" => Die::Switch,
        "GBA" => Die::Advance,
        "NDS" => Die::Ds,
        "PS1" | "PS2" | "PS3" | "Dreamcast" | "NAOMI" | "Wii" | "Wii U" | "GameCube" | "GC"
        | "Saturn" | "Sega CD" | "PCE CD" | "PC-FX" | "3DO" | "CD-i" => Die::Disc,
        _ => Die::Standard,
    }
}

/// The sign on a system's folder, and how large it is compared to the others.
pub fn sign(system: &str) -> (&'static Skin, f32) {
    match short_name(system) {
        "3DS" => (&data::POCKET_THREE, 1.0),
        "NDS" => (&data::POCKET_DS, 0.94),
        "Switch" => (&data::POCKET_SWITCH, 1.09),
        "Dreamcast" => (&data::POCKET_CAST, 1.0),
        "PS2" => (&data::POCKET_PS2, 1.0),
        "PSP" => (&data::POCKET_PSP, 1.0),
        "GameCube" | "GC" => (&data::POCKET_CUBE, 1.0),
        "Wii" | "Wii U" => (&data::POCKET_WII, 1.0),
        "GBA" => (&data::POCKET_GBA, 1.09),
        "GB" | "GBC" => (&data::POCKET_GB, 1.0),
        _ => (&data::POCKET_GAMEPAD, 1.0),
    }
}

/// Every system prints its strip in an ink of its own, given as a hue.
fn hue(system: &str) -> f32 {
    match short_name(system) {
        "3DS" => 348.0,
        "Switch" => 6.0,
        "Dreamcast" => 24.0,
        "PS2" => 222.0,
        "NDS" => 194.0,
        "GB" | "GBC" => 275.0,
        "GBA" => 248.0,
        "PSP" => 216.0,
        "GameCube" | "GC" => 259.0,
        "Wii" | "Wii U" => 194.0,
        name => {
            let seed = name.chars().fold(17u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32));
            ((seed ^ (seed >> 16)).wrapping_mul(0x9e37_79b1) % 360) as f32
        }
    }
}

fn hsl(hue: f32, saturation: f32, light: f32) -> Color {
    let a = saturation * light.min(1.0 - light);
    let channel = |n: f32| {
        let k = (n + hue / 30.0) % 12.0;
        light - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    Color([channel(0.0), channel(8.0), channel(4.0), 1.0])
}

/// Colors of the strip above a cover: its left and right end, the sign and the name.
pub fn strip(system: &str) -> [Color; 4] {
    if die(system) == Die::Switch {
        let red = Color::hex(0xc01831);
        return [red, red, Color::WHITE, Color::WHITE];
    }
    let hue = hue(system);
    let wash = Color::WHITE.mix(hsl(hue, 0.78, 0.54), 0.14);
    [wash, Color::WHITE, hsl(hue, 0.68, 0.34), Color::hex(0x293644)]
}

/// Colors that the player can give a game's shell.
pub const FINISHES: [(&str, Option<u32>); 8] = [
    ("Original", None),
    ("Berry", Some(0xe58ab4)),
    ("Teal", Some(0x6fd0cf)),
    ("Grape", Some(0xb29be8)),
    ("Tangerine", Some(0xffb07f)),
    ("Kiwi", Some(0xb7dd80)),
    ("Sky", Some(0x8fc2f7)),
    ("Gold", Some(0xf0ce72)),
];

pub fn finish(index: usize) -> Option<Color> {
    FINISHES.get(index).and_then(|(_, color)| *color).map(Color::hex)
}

/// Systems whose games use both screens. Cartigan leaves the lower screen to them.
pub fn needs_both_screens(system: &str) -> bool {
    matches!(system, "NDS" | "3DS" | "Wii U")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_on_a_strip_is_readable() {
        for system in cartigan_core::systems::names() {
            let [left, right, _, ink] = strip(system);
            for paper in [left, right] {
                assert!(ink.contrast(paper) >= 4.5, "{system}: {:.2}", ink.contrast(paper));
            }
        }
    }
}

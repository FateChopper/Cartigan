//! What each system's games and folder look like.

use crate::paint::Matter;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::Color;

/// The mold that a game is made in. They are Cartigan's own shapes and carry no logos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Die {
    /// A plain upright cartridge with a grip at its lower end.
    Standard,
    /// An app, which has its icon on the label.
    App,
    /// Nearly square, with ribs to hold it by above the label and a step at one corner.
    Pocket,
    /// Wide and low, with shoulders.
    Advance,
    /// A thin card with a corner cut off, and one with a tab at its side.
    Ds,
    Tab,
    /// A narrow thin card.
    Switch,
    /// Tall, with ribs on the left of the label.
    Tower,
    /// Wide, with ribs on both sides of the label.
    Super,
    /// Wide, with a round top.
    Arch,
    /// Wide and dark, with soft shoulders.
    Mega,
    /// A card that is hardly thicker than its contacts.
    Card,
    /// Nearly square and thin, with a lip at its upper end to hold it by.
    Lip,
    /// Thick, with a large label and a ribbed band under it.
    Block,
    /// Nearly square, with a low label and a grip under it.
    Gear,
    /// Wide, with a round bar along its upper end.
    Bar,
    Disc,
}

impl Die {
    /// In the order of their numbers.
    pub const ALL: [Self; 17] = [
        Self::Standard,
        Self::App,
        Self::Pocket,
        Self::Advance,
        Self::Ds,
        Self::Tab,
        Self::Switch,
        Self::Tower,
        Self::Super,
        Self::Arch,
        Self::Mega,
        Self::Card,
        Self::Lip,
        Self::Block,
        Self::Gear,
        Self::Bar,
        Self::Disc,
    ];

    pub fn is_disc(self) -> bool {
        self == Self::Disc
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
        "PS Vita" => "Vita",
        "Xbox 360" => "X360",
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
        "GB" | "GBC" | "Poké Mini" => Die::Pocket,
        "Switch" | "Vita" => Die::Switch,
        "GBA" => Die::Advance,
        "NDS" => Die::Ds,
        "3DS" => Die::Tab,
        "NES" => Die::Tower,
        "SNES" => Die::Super,
        "N64" => Die::Arch,
        "Genesis" | "Sega 32X" | "SMS" | "SG-1000" => Die::Mega,
        "PC Engine" | "SGX" => Die::Card,
        "Lynx" => Die::Lip,
        "2600" | "5200" | "7800" | "Coleco" | "Intv" | "Atari 800" => Die::Block,
        "Game Gear" => Die::Gear,
        "Jaguar" => Die::Bar,
        "PS1" | "PS2" | "PS3" | "Xbox" | "X360" | "Dreamcast" | "NAOMI" | "Wii" | "Wii U"
        | "GameCube" | "GC" | "Saturn" | "Sega CD" | "PCE CD" | "PC-FX" | "3DO" | "CD-i"
        | "Steam" | "PC" | "PSP" => Die::Disc,
        _ => Die::Standard,
    }
}

/// The color of the plastic that a system's games come in.
pub fn plastic(system: &str) -> Color {
    Color::hex(match short_name(system) {
        "GB" => 0xb4b6bb,
        "GBC" => 0x45404f,
        "GBA" => 0x565a6b,
        "NDS" => 0x50555e,
        "Switch" => 0x3a3f49,
        "Vita" => 0x2b3c5c,
        "Lynx" => 0x3cb7c9,
        "NES" => 0xa5a6a9,
        "SNES" => 0xb9bac3,
        "N64" => 0x92949b,
        "Jaguar" => 0xe0a23a,
        "Genesis" | "Sega 32X" | "SMS" | "SG-1000" | "2600" | "5200" | "7800"
        | "Coleco" | "Intv" | "Arcade" | "Game Gear" => 0x33363d,
        _ => 0xe2e6ea,
    })
}

/// The color of the side of a disc that is read.
pub fn foil(system: &str) -> Color {
    Color::hex(match short_name(system) {
        // The first PlayStation reads through black plastic.
        "PS1" => 0x2a2a33,
        "Dreamcast" | "NAOMI" | "Saturn" | "Sega CD" | "PCE CD" | "PC-FX" | "3DO" | "CD-i" => {
            0xf3f6f0
        }
        // Two layers have a golden shine.
        "Xbox" | "X360" | "Wii" | "Wii U" => 0xf6ecd2,
        "PS3" => 0xcfd6f0,
        _ => 0xf0f2f6,
    })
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
        "Steam" => 207.0,
        "PC" => 168.0,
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
    if short_name(system) == "Switch" {
        let red = Color::hex(0xc01831);
        return [red, red, Color::WHITE, Color::WHITE];
    }
    let hue = hue(system);
    let wash = Color::WHITE.mix(hsl(hue, 0.78, 0.54), 0.14);
    [wash, Color::WHITE, hsl(hue, 0.68, 0.34), Color::hex(0x293644)]
}

/// Where the color of a shell comes from.
#[derive(Debug, Clone, Copy)]
pub enum Dye {
    /// The one that the system's games have.
    Own,
    Mixed(u32),
    /// One of the colors that stand out on its cover.
    Cover(usize),
}

/// Shells that the player can give a game. Saved by number, so new ones go to the end.
pub const FINISHES: [(&str, Dye, Matter); 15] = [
    ("Original", Dye::Own, Matter::Plastic),
    ("Berry", Dye::Mixed(0xe58ab4), Matter::Plastic),
    ("Teal", Dye::Mixed(0x6fd0cf), Matter::Plastic),
    ("Grape", Dye::Mixed(0xb29be8), Matter::Plastic),
    ("Tangerine", Dye::Mixed(0xffb07f), Matter::Plastic),
    ("Kiwi", Dye::Mixed(0xb7dd80), Matter::Plastic),
    ("Sky", Dye::Mixed(0x8fc2f7), Matter::Plastic),
    ("Gold", Dye::Mixed(0xf0ce72), Matter::Plastic),
    ("From the cover", Dye::Cover(0), Matter::Plastic),
    ("From the cover, second", Dye::Cover(1), Matter::Plastic),
    ("From the cover, third", Dye::Cover(2), Matter::Plastic),
    ("Clear", Dye::Mixed(0xe6f4fb), Matter::Clear),
    ("Clear, from the cover", Dye::Cover(0), Matter::Clear),
    ("Clear grape", Dye::Mixed(0x9a6ff0), Matter::Clear),
    ("Glitter, from the cover", Dye::Cover(0), Matter::Glitter),
];

/// The color and the matter of a shell, for a game with these colors on its cover.
pub fn finish(index: usize, own: Color, inks: Option<[Color; 3]>) -> (Color, Matter) {
    let (_, dye, matter) = FINISHES[index.min(FINISHES.len() - 1)];
    let color = match dye {
        Dye::Own => own,
        Dye::Mixed(color) => Color::hex(color),
        Dye::Cover(which) => inks.map_or(own, |inks| inks[which]),
    };
    (color, matter)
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

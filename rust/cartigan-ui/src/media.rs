//! What each platform's games physically look like.

use crate::theme::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Goes into a slot from above.
    Cartridge,
    /// A small game card.
    Card,
    Disc,
}

#[derive(Debug, Clone, Copy)]
pub struct Media {
    pub form: Form,
    /// Width and height in scene units. Discs use the width as diameter.
    pub size: (f32, f32),
    pub shell: Color,
}

impl Media {
    /// Width to height of the printed area.
    pub fn label_aspect(&self) -> f32 {
        let (w, h) = self.size;
        match self.form {
            Form::Disc => 1.0,
            Form::Cartridge => w * 0.84 / (h * 0.7),
            Form::Card => w * 0.84 / (h * 0.8),
        }
    }
}

pub fn media(system: &str) -> Media {
    use Form::{Card, Cartridge, Disc};
    let (form, size, shell) = match system {
        "NES" => (Cartridge, (1.0, 1.1), 0x8d8f98),
        "SNES" => (Cartridge, (1.25, 0.86), 0xb7b6c2),
        "N64" => (Cartridge, (1.15, 0.8), 0x75777f),
        "GB" => (Cartridge, (0.92, 1.05), 0x9a9ca6),
        "GBC" => (Cartridge, (0.92, 1.05), 0x5b4aa0),
        "GBA" => (Cartridge, (1.2, 0.74), 0x4b4d5c),
        "Virtual Boy" => (Cartridge, (1.1, 0.8), 0x9c2230),
        "Genesis" | "Sega 32X" => (Cartridge, (1.2, 0.86), 0x2c2d33),
        "Master System" | "SG-1000" => (Cartridge, (1.0, 1.0), 0x33343c),
        "Game Gear" => (Cartridge, (1.0, 0.95), 0x2f3036),
        "Atari 2600" | "Atari 5200" | "Atari 7800" => (Cartridge, (0.95, 1.0), 0x3a322d),
        "Lynx" | "PC Engine" | "SuperGrafx" => (Card, (0.8, 1.15), 0xd3d5dc),
        "NDS" => (Card, (0.95, 1.0), 0x3d3f49),
        "3DS" => (Card, (0.95, 1.0), 0xd9dbe2),
        "Switch" | "Peanuts Native" => (Card, (0.75, 1.08), 0x34353d),
        "PS1" | "PS2" | "PS3" | "PSP" | "GameCube" | "Wii" | "Wii U" | "Dreamcast" | "NAOMI"
        | "Saturn" | "Sega CD" | "PC Engine CD" | "PC-FX" | "3DO" | "CD-i" => {
            (Disc, (1.2, 1.2), 0xd8dae2)
        }
        _ => (Cartridge, (1.0, 1.0), 0x5d6078),
    };
    Media { form, size, shell: Color::hex(shell) }
}

/// Finishes the player can give a game's cartridge and case.
pub const FINISHES: [(&str, Option<u32>); 8] = [
    ("Original", None),
    ("Berry", Some(0xa3205b)),
    ("Teal", Some(0x138086)),
    ("Grape", Some(0x5f479c)),
    ("Tangerine", Some(0xd8652a)),
    ("Kiwi", Some(0x6c9a2f)),
    ("Sky", Some(0x3f7fc4)),
    ("Gold", Some(0xc39a35)),
];

pub fn finish(index: usize) -> Option<Color> {
    FINISHES.get(index).and_then(|(_, color)| *color).map(Color::hex)
}

/// Systems whose games use both screens. Cartigan leaves the lower screen to them.
pub fn needs_both_screens(system: &str) -> bool {
    matches!(system, "NDS" | "3DS" | "Wii U")
}

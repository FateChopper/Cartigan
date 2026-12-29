//! Machines that were modeled in every detail. The renderer has their meshes, and this says where
//! their parts are and what light falls on them.

use crate::geometry::Mat4;
use crate::paint::Camera;
use crate::theme::Color;

/// Which machine it is. Each one has a mesh of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Make {
    ThreeDs,
    Snes,
    N64,
    Genesis,
    ThirtyTwo,
    Master,
    Vcs,
    ProSystem,
    SuperSystem,
    Jaguar,
    Sg,
    Coleco,
    Intv,
    Odyssey,
    Atari800,
    C64,
    Msx,
    Spectrum,
    Other,
    Nes,
    PcEngine,
    SuperGrafx,
    WiiU,
    Ps3,
    Naomi,
    St,
    Amiga,
    Cpc,
    Dos,
    Scumm,
    Doom,
    X68000,
    Pc88,
    Ps1,
    Saturn,
    Dreamcast,
    GameCube,
    PcEngineCd,
    PcFx,
    Ps2,
    Xbox,
    X360,
    SegaCd,
    ThreeDo,
    Cdi,
    Pc,
    Steam,
    Gb,
    Gbc,
    Gba,
    GameGear,
    Lynx,
    WonderSwan,
    Ngp,
    PokeMini,
    Psp,
    Switch,
    Vita,
    Peanuts,
    Arcade,
    Virtual,
    Watch,
    Wii,
    Vectrex,
    Ds,
}

impl Make {
    pub const ALL: [Self; 65] = [
        Self::ThreeDs,
        Self::Snes,
        Self::N64,
        Self::Genesis,
        Self::ThirtyTwo,
        Self::Master,
        Self::Vcs,
        Self::ProSystem,
        Self::SuperSystem,
        Self::Jaguar,
        Self::Sg,
        Self::Coleco,
        Self::Intv,
        Self::Odyssey,
        Self::Atari800,
        Self::C64,
        Self::Msx,
        Self::Spectrum,
        Self::Other,
        Self::Nes,
        Self::PcEngine,
        Self::SuperGrafx,
        Self::WiiU,
        Self::Ps3,
        Self::Naomi,
        Self::St,
        Self::Amiga,
        Self::Cpc,
        Self::Dos,
        Self::Scumm,
        Self::Doom,
        Self::X68000,
        Self::Pc88,
        Self::Ps1,
        Self::Saturn,
        Self::Dreamcast,
        Self::GameCube,
        Self::PcEngineCd,
        Self::PcFx,
        Self::Ps2,
        Self::Xbox,
        Self::X360,
        Self::SegaCd,
        Self::ThreeDo,
        Self::Cdi,
        Self::Pc,
        Self::Steam,
        Self::Gb,
        Self::Gbc,
        Self::Gba,
        Self::GameGear,
        Self::Lynx,
        Self::WonderSwan,
        Self::Ngp,
        Self::PokeMini,
        Self::Psp,
        Self::Switch,
        Self::Vita,
        Self::Peanuts,
        Self::Arcade,
        Self::Virtual,
        Self::Watch,
        Self::Wii,
        Self::Vectrex,
        Self::Ds,
    ];
}

/// The most parts that a machine has: its body, and what moves on it.
pub const PARTS: usize = 4;

/// A screen on a machine: its middle, and from there to its right and to its lower edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pane {
    pub at: [f32; 3],
    pub right: [f32; 3],
    pub down: [f32; 3],
    /// The part of the game's picture that fills it.
    pub uv: [f32; 4],
    /// How far it is on, from 0 to 1.
    pub lit: f32,
}

/// A machine, ready to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Replica {
    pub make: Make,
    /// Where its body is and what moves on it: the first three rows of each matrix.
    pub parts: [[[f32; 4]; 3]; PARTS],
    /// Whether the second one is a lid with a screen of its own.
    pub folds: bool,
    /// Whether the picture fills the lower screen. Otherwise all of it is there, small.
    pub fills: bool,
    /// Drawn with less detail, because the handheld can't keep up.
    pub lite: bool,
    pub eye: [f32; 4],
    /// As in [`crate::paint::Body::order`].
    pub order: [f32; 4],
    /// A plate that keeps light off the body and shows in it: the lid, or the game before it goes in.
    /// The same measures as for a screen. Then its color.
    pub lid: [[f32; 3]; 3],
    pub hides: Color,
    /// The upper screen on the lid, and the lower one.
    pub panes: [Pane; 2],
    /// The texture with the game's picture, or two colors in its place.
    pub picture: Option<usize>,
    pub plain: [Color; 2],
    /// Where its lamp is and how bright, and its color.
    pub lamp: [f32; 4],
    pub glow: Color,
    /// The height of the ground under it, and how much of it that mirrors.
    pub floor: f32,
    pub mirror: f32,
    /// How dark its shade there is, and its middle and half of its width.
    pub shade: [f32; 3],
}

/// The first three rows.
pub fn rows(at: &Mat4) -> [[f32; 4]; 3] {
    let m = &at.0;
    [0, 1, 2].map(|row| [m[row], m[row + 4], m[row + 8], m[row + 12]])
}

/// A plate of this size around the middle of `at`: where that is, and half of its edges.
pub fn plate(at: &Mat4, (w, h): (f32, f32)) -> [[f32; 3]; 3] {
    let m = &at.0;
    [
        [m[12], m[13], m[14]],
        [m[0], m[1], m[2]].map(|v| v * w / 2.0),
        [m[4], m[5], m[6]].map(|v| v * h / 2.0),
    ]
}

/// A plate where nobody sees it.
pub const NOWHERE: [[f32; 3]; 3] = [[0.0, 0.0, -1e6], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];

impl Pane {
    /// For a machine without a screen.
    pub const NONE: Self =
        Self { at: NOWHERE[0], right: NOWHERE[1], down: NOWHERE[2], uv: [0.0; 4], lit: 0.0 };

    pub fn new(at: &Mat4, size: (f32, f32), uv: [f32; 4], lit: f32) -> Self {
        let [at, right, down] = plate(at, size);
        Self { at, right, down, uv, lit }
    }
}

impl Replica {
    /// Where the camera is.
    pub(crate) fn seen(camera: Camera) -> [f32; 4] {
        [camera.x, camera.y, camera.distance, camera.scale]
    }
}

//! What each system's games are played on, and how they get into it. The machines are Cartigan's
//! own simple shapes in the spirit of the real ones, and carry no logos.

use crate::audio::Sound;
use crate::media::{Die, die, short_name};

/// How a game gets into a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Down into a slot on the top. With flaps, they give way first.
    Top { flaps: bool },
    /// Into the front, lying down. `door` covers the slot, and with `spin` the contacts go first.
    Front { door: bool, spin: bool },
    /// A disc that stands on its edge goes into the front.
    Upright,
    /// Onto the spindle under a lid.
    Lid,
    /// Onto a tray that comes out of the front.
    Tray,
    /// Down into the back of a handheld, which then turns around.
    Back,
    /// Behind a door in the back of a handheld, which then turns around.
    Hatch,
    /// Into the upper edge of something with a screen. With a flap, that opens first.
    Edge { flap: bool },
    /// Into the right side.
    Side,
    /// Into the far edge of a handheld that then folds open.
    Fold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Front,
    Top,
    Back,
}
use Face::{Back, Front, Top};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    One,
    /// Columns and rows of the same small thing.
    Many(u8, u8),
    /// Four directions.
    Cross,
    /// Sockets side by side.
    Ports(u8),
}

/// Something on a machine.
#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub on: Face,
    /// Its middle, from the middle of the face, then width and height.
    pub at: [f32; 4],
    /// How far it stands out. Flat paint at zero.
    pub high: f32,
    pub round: f32,
    pub color: u32,
    pub kind: Kind,
}

/// Something that stands out, and something that is only painted on.
const fn knob(on: Face, at: [f32; 4], high: f32, round: f32, color: u32) -> Part {
    Part { on, at, high, round, color, kind: Kind::One }
}
const fn flat(on: Face, at: [f32; 4], round: f32, color: u32) -> Part {
    knob(on, at, 0.0, round, color)
}
const fn many(part: Part, columns: u8, rows: u8) -> Part {
    Part { kind: Kind::Many(columns, rows), ..part }
}
const fn ports(at: [f32; 4], round: f32, color: u32, many: u8) -> Part {
    Part { on: Front, at, high: 2.0, round, color, kind: Kind::Ports(many) }
}
const fn cross(at: [f32; 4], color: u32) -> Part {
    Part { on: Front, at, high: 4.0, round: 2.0, color, kind: Kind::Cross }
}

#[derive(Debug, Clone, Copy)]
pub struct Machine {
    pub way: Way,
    /// Width, height and depth.
    pub size: [f32; 3],
    /// Radius of the corners of its top if it lies, or of its front if it stands.
    pub corners: [f32; 4],
    pub lies: bool,
    pub color: u32,
    /// The color of doors, lids, trays and flaps.
    pub trim: u32,
    pub parts: &'static [Part],
    /// Where the game goes in, from the middle of that face.
    pub slot: [f32; 2],
    /// How much smaller the game is than on the shelf.
    pub scale: f32,
    /// The lamp that says it is on.
    pub lamp: (Face, [f32; 4], u32),
    /// The screen that shows the game when it is on, on the front.
    pub screen: Option<[f32; 4]>,
    /// Width, depth and corner radius of a lid.
    pub lid: [f32; 3],
    /// How much of the game stays out, from 0 to 1.
    pub out: f32,
    /// Degrees that it is turned to the side.
    pub yaw: f32,
}

const LYING: Machine = Machine {
    way: Way::Top { flaps: false },
    size: [236.0, 58.0, 168.0],
    corners: [14.0, 14.0, 10.0, 10.0],
    lies: true,
    color: 0x3a3d44,
    trim: 0x23252a,
    parts: &[
        many(flat(Top, [0.0, -62.0, 150.0, 20.0], 0.5, 0x1b1d21), 1, 4),
        knob(Top, [-84.0, 52.0, 34.0, 18.0], 5.0, 5.0, 0x5b5f69),
        knob(Top, [84.0, 52.0, 34.0, 18.0], 5.0, 5.0, 0x5b5f69),
        ports([0.0, 2.0, 100.0, 20.0], 3.0, 0x4b4f58, 2),
    ],
    slot: [0.0, -16.0],
    scale: 0.58,
    lamp: (Front, [-96.0, 0.0, 12.0, 5.0], 0xff4a3d),
    screen: None,
    lid: [150.0, 150.0, 75.0],
    out: 0.62,
    yaw: -10.0,
};
const STANDING: Machine = Machine {
    way: Way::Tray,
    parts: &[
        many(flat(Top, [0.0, -40.0, 170.0, 50.0], 0.5, 0x1b1d21), 1, 8),
        knob(Front, [-100.0, 20.0, 26.0, 9.0], 4.0, 2.0, 0x5b5f69),
        flat(Front, [0.0, 4.0, 240.0, 1.6], 0.5, 0x5b5f69),
    ],
    size: [250.0, 70.0, 168.0],
    corners: [7.0; 4],
    lies: false,
    slot: [0.0, -12.0],
    scale: 0.6,
    out: 0.0,
    ..LYING
};
/// A handheld. Its game goes in from behind.
const POCKET: Machine = Machine {
    way: Way::Back,
    parts: &[],
    size: [230.0, 136.0, 30.0],
    corners: [22.0; 4],
    lies: false,
    slot: [0.0, 0.0],
    scale: 0.42,
    out: 0.0,
    yaw: 0.0,
    lamp: (Front, [-92.0, -48.0, 6.0, 6.0], 0xff4a3d),
    ..LYING
};
/// Something to put floppies in.
const DRIVE: Machine = Machine {
    way: Way::Front { door: false, spin: false },
    size: [236.0, 74.0, 160.0],
    color: 0xd6cfbc,
    trim: 0xb9b19c,
    scale: 0.42,
    slot: [48.0, -8.0],
    lamp: (Front, [0.0, 12.0, 10.0, 5.0], 0x7dff6a),
    ..STANDING
};

const NES: Machine = Machine {
    way: Way::Front { door: true, spin: true },
    size: [246.0, 88.0, 168.0],
    corners: [5.0; 4],
    color: 0xcfcdc8,
    trim: 0xbdbbb6,
    slot: [-18.0, -18.0],
    scale: 0.56,
    lamp: (Front, [-104.0, 24.0, 7.0, 7.0], 0xff3b30),
    parts: &[
        flat(Front, [0.0, 23.0, 240.0, 36.0], 2.0, 0x55565a),
        knob(Front, [-83.0, 24.0, 18.0, 13.0], 3.0, 2.0, 0x2b2c30),
        knob(Front, [-57.0, 24.0, 18.0, 13.0], 3.0, 2.0, 0x2b2c30),
        ports([62.0, 24.0, 76.0, 22.0], 4.0, 0x2b2c30, 2),
        flat(Top, [82.0, -20.0, 40.0, 100.0], 2.0, 0x8f8e8b),
        flat(Front, [0.0, 4.6, 240.0, 1.4], 0.5, 0x2e2f33),
        many(flat(Top, [82.0, -20.0, 34.0, 92.0], 0.5, 0x6d6c69), 1, 12),
        flat(Top, [-104.0, 0.0, 2.0, 160.0], 0.5, 0xa9a7a2),
        flat(Top, [46.0, 0.0, 2.0, 160.0], 0.5, 0xa9a7a2),
    ],
    ..STANDING
};
const SNES: Machine = Machine {
    way: Way::Top { flaps: true },
    size: [226.0, 62.0, 176.0],
    corners: [18.0, 18.0, 22.0, 22.0],
    color: 0xcfced6,
    trim: 0xa9a8b3,
    parts: &[
        knob(Top, [0.0, 54.0, 122.0, 42.0], 4.0, 8.0, 0xb4b3bf),
        knob(Top, [-38.0, 54.0, 22.0, 32.0], 9.0, 4.0, 0x7d6bb0),
        knob(Top, [38.0, 54.0, 22.0, 32.0], 9.0, 4.0, 0x7d6bb0),
        knob(Top, [0.0, 54.0, 30.0, 18.0], 7.0, 4.0, 0x8c8b98),
        ports([0.0, 10.0, 140.0, 24.0], 10.0, 0x6d6d78, 2),
        flat(Top, [0.0, 27.0, 200.0, 1.6], 0.5, 0x9d9ca8),
        many(flat(Top, [-92.0, -55.0, 26.0, 28.0], 0.5, 0x9d9ca8), 1, 7),
        many(flat(Top, [92.0, -55.0, 26.0, 28.0], 0.5, 0x9d9ca8), 1, 7),
        flat(Front, [0.0, -10.0, 196.0, 1.6], 0.5, 0x9d9ca8),
    ],
    scale: 0.6,
    ..LYING
};
const N64: Machine = Machine {
    way: Way::Top { flaps: true },
    size: [244.0, 60.0, 172.0],
    corners: [30.0, 30.0, 62.0, 62.0],
    color: 0x3b3e45,
    trim: 0x24262b,
    parts: &[
        knob(Top, [0.0, 52.0, 74.0, 44.0], 5.0, 14.0, 0x2e3036),
        knob(Top, [-66.0, 34.0, 22.0, 30.0], 7.0, 6.0, 0x5b5e67),
        knob(Top, [66.0, 34.0, 22.0, 30.0], 7.0, 6.0, 0x5b5e67),
        ports([0.0, 8.0, 168.0, 24.0], 9.0, 0x2a2c32, 4),
        many(flat(Top, [-92.0, -40.0, 24.0, 48.0], 0.5, 0x1e2024), 1, 7),
        many(flat(Top, [92.0, -40.0, 24.0, 48.0], 0.5, 0x1e2024), 1, 7),
        flat(Top, [0.0, 52.0, 58.0, 30.0], 9.0, 0x34373e),
    ],
    lamp: (Front, [0.0, -16.0, 14.0, 5.0], 0xff4a3d),
    ..LYING
};
const GENESIS: Machine = Machine {
    way: Way::Top { flaps: true },
    size: [250.0, 52.0, 178.0],
    corners: [10.0, 10.0, 16.0, 16.0],
    color: 0x24262b,
    trim: 0x101114,
    parts: &[
        knob(Top, [0.0, -16.0, 170.0, 126.0], 3.0, 62.0, 0x2f3238),
        many(flat(Top, [-94.0, 60.0, 46.0, 30.0], 1.0, 0x0d0e10), 1, 5),
        knob(Top, [92.0, 58.0, 18.0, 18.0], 6.0, 9.0, 0xc9ccd2),
        knob(Top, [56.0, 66.0, 28.0, 10.0], 5.0, 3.0, 0x9a9da5),
        flat(Front, [0.0, 16.0, 236.0, 4.0], 2.0, 0xaeb2ba),
        knob(Top, [92.0, 58.0, 5.0, 5.0], 7.0, 2.5, 0x5a5d66),
        many(flat(Top, [0.0, 38.0, 90.0, 12.0], 0.5, 0x1a1c20), 1, 3),
        ports([-60.0, -4.0, 52.0, 18.0], 4.0, 0x34373e, 1),
        ports([-6.0, -4.0, 52.0, 18.0], 4.0, 0x34373e, 1),
    ],
    scale: 0.56,
    ..LYING
};
/// A second machine sits in the slot of the first one.
const THIRTY_TWO: Machine = Machine {
    way: Way::Top { flaps: false },
    size: [250.0, 74.0, 178.0],
    corners: [12.0, 12.0, 16.0, 16.0],
    trim: 0x101114,
    color: 0x24262b,
    parts: &[
        knob(Top, [0.0, -18.0, 176.0, 110.0], 14.0, 44.0, 0x34373f),
        knob(Top, [0.0, 30.0, 60.0, 8.0], 15.0, 3.0, 0xd8a531),
        flat(Front, [0.0, -2.0, 236.0, 3.0], 1.0, 0xd8a531),
        knob(Top, [92.0, 62.0, 18.0, 18.0], 6.0, 9.0, 0xc9ccd2),
        many(flat(Top, [-94.0, 62.0, 44.0, 24.0], 0.5, 0x0d0e10), 1, 5),
        ports([-40.0, 18.0, 52.0, 18.0], 4.0, 0x34373e, 1),
        ports([16.0, 18.0, 52.0, 18.0], 4.0, 0x34373e, 1),
        flat(Front, [90.0, 18.0, 40.0, 5.0], 2.0, 0xaeb2ba),
    ],
    lamp: (Front, [-96.0, 14.0, 12.0, 5.0], 0xff4a3d),
    ..LYING
};
const MASTER: Machine = Machine {
    size: [252.0, 50.0, 160.0],
    corners: [6.0; 4],
    color: 0x26282d,
    trim: 0x101114,
    parts: &[
        flat(Top, [0.0, 52.0, 244.0, 7.0], 1.0, 0xd23a34),
        many(flat(Top, [-101.0, -16.0, 30.0, 84.0], 1.0, 0x111215), 1, 9),
        many(flat(Top, [101.0, -16.0, 30.0, 84.0], 1.0, 0x111215), 1, 9),
        ports([-60.0, 6.0, 40.0, 18.0], 3.0, 0x33363d, 1),
        ports([60.0, 6.0, 40.0, 18.0], 3.0, 0x33363d, 1),
        knob(Top, [-40.0, 36.0, 24.0, 9.0], 4.0, 2.0, 0x4a4d55),
        knob(Top, [40.0, 36.0, 24.0, 9.0], 4.0, 2.0, 0x4a4d55),
        flat(Front, [0.0, -13.0, 240.0, 2.0], 0.5, 0xd23a34),
    ],
    scale: 0.52,
    ..LYING
};
const SG: Machine = Machine {
    size: [236.0, 54.0, 150.0],
    corners: [5.0; 4],
    color: 0xe7e5de,
    trim: 0x2b2d33,
    parts: &[
        flat(Top, [0.0, -16.0, 178.0, 62.0], 4.0, 0x2b2d33),
        flat(Top, [0.0, 44.0, 226.0, 14.0], 2.0, 0x3b74c4),
        knob(Top, [88.0, 58.0, 26.0, 12.0], 5.0, 3.0, 0xd23a34),
        many(flat(Top, [-76.0, 20.0, 60.0, 14.0], 0.5, 0xc9c7be), 1, 3),
        many(flat(Top, [76.0, 20.0, 60.0, 14.0], 0.5, 0xc9c7be), 1, 3),
        ports([-60.0, 6.0, 40.0, 18.0], 3.0, 0x4a4d55, 1),
        ports([60.0, 6.0, 40.0, 18.0], 3.0, 0x4a4d55, 1),
    ],
    scale: 0.52,
    ..LYING
};
const VCS: Machine = Machine {
    size: [256.0, 58.0, 170.0],
    corners: [4.0; 4],
    color: 0x232326,
    trim: 0x0e0e10,
    slot: [0.0, 30.0],
    parts: &[
        flat(Front, [0.0, 2.0, 250.0, 46.0], 2.0, 0x8a5a33),
        many(flat(Front, [0.0, 2.0, 250.0, 34.0], 0.5, 0x744826), 1, 4),
        many(flat(Top, [0.0, 64.0, 246.0, 28.0], 0.5, 0x3a3a3f), 1, 5),
        knob(Top, [-97.0, -40.0, 18.0, 22.0], 10.0, 3.0, 0xc7cbd1),
        knob(Top, [-71.0, -40.0, 18.0, 22.0], 10.0, 3.0, 0xc7cbd1),
        many(knob(Top, [84.0, -40.0, 52.0, 22.0], 10.0, 3.0, 0xc7cbd1), 2, 1),
        flat(Top, [0.0, 4.0, 246.0, 2.0], 0.5, 0x3a3a3f),
        many(flat(Top, [0.0, -72.0, 180.0, 12.0], 0.5, 0x101012), 24, 1),
        flat(Top, [-84.0, -22.0, 40.0, 1.6], 0.5, 0xff8a2b),
        flat(Top, [84.0, -22.0, 40.0, 1.6], 0.5, 0xff8a2b),
    ],
    lamp: (Top, [-115.0, -40.0, 8.0, 5.0], 0xff8a2b),
    scale: 0.5,
    ..LYING
};
const SUPER_SYSTEM: Machine = Machine {
    size: [272.0, 62.0, 186.0],
    corners: [5.0; 4],
    color: 0x1d1e22,
    trim: 0x08080a,
    slot: [0.0, 10.0],
    parts: &[
        flat(Top, [0.0, -40.0, 262.0, 5.0], 1.0, 0xc7cbd1),
        flat(Top, [0.0, 60.0, 262.0, 5.0], 1.0, 0xc7cbd1),
        knob(Top, [-100.0, 10.0, 48.0, 74.0], 4.0, 6.0, 0x2c2e34),
        ports([0.0, 8.0, 160.0, 18.0], 3.0, 0x24262b, 4),
        many(flat(Top, [-100.0, 10.0, 38.0, 62.0], 0.5, 0x15161a), 1, 9),
        many(knob(Top, [100.0, 4.0, 36.0, 16.0], 4.0, 3.0, 0xc7cbd1), 2, 1),
        flat(Top, [0.0, 76.0, 250.0, 1.6], 0.5, 0x3a3c42),
        flat(Front, [0.0, -16.0, 258.0, 2.0], 0.5, 0xc7cbd1),
    ],
    lamp: (Top, [100.0, 40.0, 20.0, 5.0], 0xff5a3d),
    scale: 0.52,
    ..LYING
};
const PRO_SYSTEM: Machine = Machine {
    size: [252.0, 46.0, 156.0],
    corners: [6.0; 4],
    color: 0x2b2c31,
    trim: 0x0e0e10,
    parts: &[
        flat(Top, [0.0, 48.0, 244.0, 26.0], 2.0, 0xb9bdc4),
        flat(Top, [-60.0, 36.0, 118.0, 3.0], 0.5, 0xd2463c),
        flat(Top, [-60.0, 41.0, 118.0, 3.0], 0.5, 0xe0a63a),
        flat(Top, [-60.0, 46.0, 118.0, 3.0], 0.5, 0x4d8fd0),
        many(knob(Top, [64.0, 48.0, 92.0, 11.0], 4.0, 3.0, 0x3b3d44), 4, 1),
        many(flat(Top, [-88.0, -26.0, 50.0, 40.0], 0.5, 0x17181b), 1, 7),
        many(flat(Top, [88.0, -26.0, 50.0, 40.0], 0.5, 0x17181b), 1, 7),
        ports([56.0, 4.0, 40.0, 17.0], 3.0, 0x3b3d44, 1),
        ports([98.0, 4.0, 40.0, 17.0], 3.0, 0x3b3d44, 1),
    ],
    scale: 0.5,
    ..LYING
};
const JAGUAR: Machine = Machine {
    size: [252.0, 50.0, 172.0],
    corners: [70.0, 70.0, 26.0, 26.0],
    color: 0x2a2b30,
    trim: 0x0d0d10,
    parts: &[
        knob(Top, [0.0, -16.0, 160.0, 58.0], 5.0, 26.0, 0x1b1c20),
        knob(Top, [0.0, 56.0, 34.0, 14.0], 5.0, 7.0, 0xc33a30),
        flat(Front, [0.0, 10.0, 170.0, 5.0], 2.0, 0xc33a30),
        flat(Top, [-94.0, 30.0, 34.0, 3.0], 1.0, 0xc33a30),
        flat(Top, [94.0, 30.0, 34.0, 3.0], 1.0, 0xc33a30),
        many(flat(Top, [0.0, -62.0, 110.0, 18.0], 0.5, 0x141519), 1, 4),
        ports([-70.0, -8.0, 44.0, 16.0], 3.0, 0x3c3e45, 1),
        ports([70.0, -8.0, 44.0, 16.0], 3.0, 0x3c3e45, 1),
    ],
    lamp: (Top, [0.0, 38.0, 16.0, 4.0], 0xff4a3d),
    scale: 0.54,
    ..LYING
};
const COLECO: Machine = Machine {
    size: [266.0, 52.0, 170.0],
    corners: [4.0; 4],
    color: 0x1f2023,
    trim: 0x0b0b0d,
    slot: [-22.0, -34.0],
    parts: &[
        flat(Top, [-22.0, 24.0, 196.0, 4.0], 1.0, 0xc7cbd1),
        knob(Top, [-76.0, 54.0, 78.0, 38.0], 7.0, 5.0, 0x34363c),
        many(knob(Top, [-64.0, 54.0, 44.0, 30.0], 9.0, 2.0, 0x8f949c), 4, 3),
        knob(Top, [30.0, 54.0, 78.0, 38.0], 7.0, 5.0, 0x34363c),
        many(knob(Top, [42.0, 54.0, 44.0, 30.0], 9.0, 2.0, 0x8f949c), 4, 3),
        knob(Top, [104.0, -10.0, 34.0, 118.0], 5.0, 3.0, 0x2b2d32),
        many(flat(Top, [104.0, -10.0, 24.0, 90.0], 0.5, 0x17181b), 1, 11),
        knob(Top, [-99.0, 54.0, 17.0, 17.0], 13.0, 8.5, 0x15161a),
        knob(Top, [7.0, 54.0, 17.0, 17.0], 13.0, 8.5, 0x15161a),
        flat(Front, [0.0, -12.0, 256.0, 2.0], 0.5, 0xc7cbd1),
    ],
    lamp: (Top, [104.0, 62.0, 16.0, 6.0], 0xff4a3d),
    scale: 0.48,
    ..LYING
};
const INTV: Machine = Machine {
    size: [266.0, 50.0, 164.0],
    corners: [4.0; 4],
    color: 0x3a2a20,
    trim: 0x17100b,
    slot: [0.0, -36.0],
    parts: &[
        flat(Top, [0.0, -10.0, 258.0, 5.0], 1.0, 0xc9a24e),
        knob(Top, [-76.0, 36.0, 96.0, 58.0], 4.0, 4.0, 0x1f1712),
        knob(Top, [76.0, 36.0, 96.0, 58.0], 4.0, 4.0, 0x1f1712),
        knob(Top, [-52.0, 36.0, 36.0, 36.0], 8.0, 18.0, 0xc9a24e),
        knob(Top, [100.0, 36.0, 36.0, 36.0], 8.0, 18.0, 0xc9a24e),
        many(knob(Top, [-98.0, 36.0, 36.0, 44.0], 6.0, 2.0, 0x6b5a4a), 3, 4),
        many(knob(Top, [54.0, 36.0, 36.0, 44.0], 6.0, 2.0, 0x6b5a4a), 3, 4),
        flat(Front, [0.0, 0.0, 258.0, 30.0], 1.0, 0x7a4d2a),
        many(flat(Top, [0.0, 36.0, 40.0, 54.0], 0.5, 0x2a1d15), 1, 7),
        flat(Top, [0.0, 72.0, 258.0, 2.0], 0.5, 0xc9a24e),
        many(flat(Front, [0.0, 0.0, 258.0, 22.0], 0.5, 0x65401f), 1, 3),
    ],
    scale: 0.48,
    ..LYING
};
const ODYSSEY: Machine = Machine {
    size: [260.0, 42.0, 172.0],
    corners: [8.0; 4],
    color: 0x2c2c31,
    trim: 0x0e0e10,
    slot: [0.0, -46.0],
    parts: &[
        flat(Top, [0.0, 34.0, 240.0, 82.0], 3.0, 0xb5b8be),
        many(flat(Top, [0.0, 34.0, 230.0, 72.0], 2.0, 0x37383d), 12, 4),
        flat(Top, [0.0, -14.0, 240.0, 5.0], 1.0, 0xe2892d),
        knob(Top, [-108.0, -46.0, 18.0, 12.0], 4.0, 2.0, 0xd8372f),
        many(flat(Top, [0.0, -76.0, 200.0, 10.0], 0.5, 0x17171a), 26, 1),
        ports([-60.0, 2.0, 38.0, 16.0], 3.0, 0x45454c, 1),
        ports([60.0, 2.0, 38.0, 16.0], 3.0, 0x45454c, 1),
    ],
    lamp: (Top, [108.0, -46.0, 12.0, 5.0], 0xff8a2b),
    scale: 0.48,
    ..LYING
};

const C64: Machine = Machine {
    size: [270.0, 40.0, 166.0],
    corners: [8.0, 8.0, 12.0, 12.0],
    color: 0xb9a98c,
    trim: 0x4d4033,
    slot: [-52.0, -56.0],
    parts: &[
        many(knob(Top, [-18.0, 18.0, 206.0, 74.0], 6.0, 2.0, 0x4d3d30), 14, 4),
        knob(Top, [-18.0, 64.0, 116.0, 13.0], 6.0, 2.0, 0x4d3d30),
        many(knob(Top, [112.0, 18.0, 24.0, 74.0], 6.0, 2.0, 0x8d8168), 1, 4),
        many(flat(Top, [60.0, -56.0, 90.0, 26.0], 0.5, 0x8d7f65), 1, 5),
        flat(Top, [60.0, -36.0, 90.0, 2.0], 0.5, 0x8d7f65),
        ports([92.0, 2.0, 34.0, 14.0], 2.0, 0x8d7f65, 1),
        ports([54.0, 2.0, 34.0, 14.0], 2.0, 0x8d7f65, 1),
    ],
    lamp: (Top, [112.0, -32.0, 11.0, 5.0], 0xff4a3d),
    scale: 0.46,
    ..LYING
};
const MSX: Machine = Machine {
    size: [272.0, 42.0, 168.0],
    corners: [5.0; 4],
    color: 0x33363d,
    trim: 0x111216,
    slot: [58.0, -54.0],
    parts: &[
        many(knob(Top, [-24.0, 22.0, 200.0, 68.0], 6.0, 2.0, 0xd9d8d2), 13, 4),
        knob(Top, [-24.0, 66.0, 110.0, 12.0], 6.0, 2.0, 0xd9d8d2),
        many(knob(Top, [104.0, 30.0, 42.0, 42.0], 6.0, 2.0, 0x5fa9c9), 2, 2),
        many(knob(Top, [-78.0, -26.0, 92.0, 9.0], 5.0, 2.0, 0xd1643c), 5, 1),
        many(flat(Top, [-70.0, -56.0, 70.0, 26.0], 0.5, 0x1d1f24), 1, 5),
        flat(Top, [0.0, 77.0, 262.0, 2.0], 0.5, 0x5fa9c9),
        ports([80.0, 2.0, 36.0, 15.0], 2.0, 0x4b4f58, 1),
        ports([40.0, 2.0, 36.0, 15.0], 2.0, 0x4b4f58, 1),
    ],
    lamp: (Top, [-116.0, -54.0, 11.0, 5.0], 0x7dff6a),
    scale: 0.46,
    ..LYING
};
const SPECTRUM: Machine = Machine {
    size: [252.0, 26.0, 150.0],
    corners: [12.0; 4],
    color: 0x1e1f23,
    trim: 0x09090b,
    slot: [0.0, -58.0],
    parts: &[
        many(knob(Top, [-4.0, 20.0, 224.0, 76.0], 4.0, 2.5, 0x8c96a4), 10, 4),
        flat(Top, [98.0, -39.0, 6.0, 26.0], 0.5, 0xd8372f),
        flat(Top, [104.0, -39.0, 6.0, 26.0], 0.5, 0xe8cf3d),
        flat(Top, [110.0, -39.0, 6.0, 26.0], 0.5, 0x3fa65a),
        flat(Top, [116.0, -39.0, 6.0, 26.0], 0.5, 0x3aa3d6),
        flat(Top, [0.0, -33.0, 180.0, 1.4], 0.5, 0x3a3c42),
        flat(Top, [0.0, 66.0, 230.0, 1.4], 0.5, 0x3a3c42),
    ],
    lamp: (Top, [-108.0, -58.0, 10.0, 4.0], 0xff4a3d),
    scale: 0.42,
    ..LYING
};
const ATARI_800: Machine = Machine {
    way: Way::Top { flaps: true },
    size: [264.0, 58.0, 184.0],
    corners: [8.0; 4],
    color: 0xc9b999,
    trim: 0x6d5f4a,
    slot: [0.0, -50.0],
    parts: &[
        many(knob(Top, [-16.0, 34.0, 200.0, 64.0], 6.0, 2.0, 0x4a3b2e), 13, 4),
        knob(Top, [-16.0, 76.0, 108.0, 12.0], 6.0, 2.0, 0x4a3b2e),
        many(knob(Top, [110.0, 34.0, 22.0, 64.0], 6.0, 2.0, 0xe0a63a), 1, 4),
        ports([0.0, 6.0, 176.0, 20.0], 3.0, 0x5a4a39, 4),
        flat(Top, [0.0, -4.0, 240.0, 1.8], 0.5, 0x9c8c6d),
        many(flat(Top, [-96.0, -48.0, 40.0, 60.0], 0.5, 0x9c8c6d), 1, 9),
        knob(Top, [96.0, -50.0, 30.0, 16.0], 4.0, 3.0, 0x8d7d60),
    ],
    lamp: (Top, [106.0, -14.0, 12.0, 6.0], 0xff4a3d),
    scale: 0.46,
    ..LYING
};

const AMIGA: Machine = Machine {
    size: [272.0, 48.0, 168.0],
    lies: true,
    corners: [6.0; 4],
    color: 0xe2dccb,
    trim: 0xc6bfac,
    slot: [70.0, -4.0],
    parts: &[
        many(knob(Top, [-22.0, 26.0, 200.0, 70.0], 5.0, 2.0, 0xf3efe3), 14, 5),
        many(knob(Top, [104.0, 26.0, 44.0, 70.0], 5.0, 2.0, 0xb7b1a2), 3, 5),
        many(flat(Top, [0.0, -48.0, 240.0, 38.0], 0.5, 0xb7b1a2), 1, 7),
        knob(Top, [-22.0, 69.0, 110.0, 10.0], 5.0, 2.0, 0xf3efe3),
        flat(Front, [-60.0, -4.0, 90.0, 14.0], 2.0, 0xd0c9b6),
        many(flat(Front, [-60.0, -4.0, 80.0, 9.0], 0.5, 0xb0a996), 16, 1),
        knob(Front, [124.0, 8.0, 9.0, 6.0], 4.0, 1.5, 0xb7b1a2),
    ],
    lamp: (Top, [112.0, -20.0, 18.0, 5.0], 0xff5a3d),
    scale: 0.38,
    ..DRIVE
};
const ATARI_ST: Machine = Machine {
    size: [266.0, 50.0, 172.0],
    lies: true,
    corners: [4.0; 4],
    color: 0xc9c9c4,
    trim: 0xa9a9a4,
    slot: [66.0, -4.0],
    parts: &[
        many(knob(Top, [-24.0, 32.0, 196.0, 60.0], 5.0, 2.0, 0xe9e8e2), 14, 4),
        many(knob(Top, [-24.0, -10.0, 196.0, 12.0], 4.0, 3.0, 0x9d9d98), 10, 1),
        many(knob(Top, [102.0, 32.0, 42.0, 60.0], 5.0, 2.0, 0xe9e8e2), 3, 4),
        many(flat(Top, [0.0, -52.0, 240.0, 36.0], 0.5, 0x8d8d88), 26, 1),
        knob(Top, [-24.0, 71.0, 110.0, 11.0], 5.0, 2.0, 0xe9e8e2),
        many(flat(Front, [-50.0, 0.0, 90.0, 12.0], 0.5, 0x8d8d88), 18, 1),
        knob(Front, [121.0, 8.0, 9.0, 6.0], 4.0, 1.5, 0x8d8d88),
    ],
    lamp: (Front, [-116.0, 8.0, 12.0, 4.0], 0x7dff6a),
    scale: 0.38,
    ..DRIVE
};
const CPC: Machine = Machine {
    size: [276.0, 48.0, 150.0],
    lies: true,
    corners: [4.0; 4],
    color: 0x33353b,
    trim: 0x1c1d21,
    slot: [84.0, -4.0],
    parts: &[
        many(knob(Top, [-46.0, 4.0, 168.0, 78.0], 5.0, 2.0, 0x6b6f78), 12, 4),
        many(knob(Top, [-118.0, 4.0, 18.0, 78.0], 6.0, 2.0, 0x3fa65a), 1, 4),
        many(knob(Top, [-46.0, 56.0, 120.0, 13.0], 6.0, 2.0, 0x3a7fd0), 3, 1),
        many(knob(Top, [54.0, 4.0, 18.0, 78.0], 6.0, 2.0, 0xd8372f), 1, 4),
        flat(Top, [100.0, -8.0, 64.0, 96.0], 2.0, 0x26282d),
        many(flat(Top, [100.0, -8.0, 52.0, 80.0], 0.5, 0x191a1e), 1, 10),
        flat(Top, [-20.0, -56.0, 220.0, 3.0], 1.0, 0x5b5f68),
        knob(Front, [116.0, 14.0, 9.0, 6.0], 4.0, 1.5, 0x6b6f78),
    ],
    lamp: (Front, [36.0, 6.0, 9.0, 5.0], 0xff4a3d),
    scale: 0.36,
    ..DRIVE
};
/// Two towers with a gap between them.
const X68000: Machine = Machine {
    size: [148.0, 196.0, 120.0],
    corners: [5.0; 4],
    color: 0x3b3d44,
    trim: 0x24262b,
    slot: [38.0, -52.0],
    parts: &[
        flat(Front, [0.0, 0.0, 8.0, 192.0], 1.0, 0x0b0b0d),
        flat(Front, [38.0, -24.0, 54.0, 5.0], 1.0, 0x0b0b0d),
        many(flat(Front, [-38.0, 40.0, 52.0, 90.0], 0.5, 0x202227), 1, 14),
        knob(Front, [38.0, 66.0, 26.0, 12.0], 4.0, 3.0, 0x5a5d66),
        flat(Front, [38.0, 8.0, 54.0, 5.0], 1.0, 0x0b0b0d),
        many(flat(Front, [-38.0, -56.0, 52.0, 60.0], 0.5, 0x2c2e34), 1, 6),
        knob(Front, [38.0, 84.0, 12.0, 8.0], 4.0, 2.0, 0xd8372f),
    ],
    lamp: (Front, [38.0, 32.0, 20.0, 5.0], 0x7dff6a),
    scale: 0.26,
    yaw: -20.0,
    ..DRIVE
};
const PC88: Machine = Machine {
    size: [256.0, 80.0, 164.0],
    color: 0xe0dccf,
    trim: 0x4b4e55,
    slot: [54.0, -20.0],
    parts: &[
        flat(Front, [54.0, 0.0, 130.0, 68.0], 3.0, 0x4b4e55),
        flat(Front, [54.0, 14.0, 104.0, 5.0], 1.0, 0x0e0f11),
        many(flat(Front, [-72.0, 12.0, 92.0, 38.0], 0.5, 0xb5b0a1), 1, 6),
        knob(Front, [-104.0, -24.0, 20.0, 12.0], 4.0, 3.0, 0x3a7fd0),
        knob(Front, [104.0, 24.0, 14.0, 7.0], 4.0, 1.5, 0x8b8f99),
        flat(Front, [0.0, -36.0, 240.0, 2.0], 0.5, 0xb5b0a1),
        many(flat(Top, [0.0, -40.0, 200.0, 50.0], 0.5, 0xc4bfb0), 1, 6),
    ],
    lamp: (Front, [-72.0, -24.0, 12.0, 5.0], 0xff4a3d),
    ..DRIVE
};
const DOS: Machine = Machine {
    size: [252.0, 76.0, 170.0],
    parts: &[
        flat(Front, [-60.0, 0.0, 112.0, 60.0], 2.0, 0xc4bca8),
        many(flat(Front, [-60.0, 8.0, 100.0, 34.0], 0.5, 0x8d8674), 16, 1),
        knob(Front, [100.0, 24.0, 22.0, 14.0], 4.0, 3.0, 0xc2453a),
        flat(Front, [48.0, 20.0, 46.0, 14.0], 1.0, 0x24261f),
        knob(Front, [104.0, 6.0, 14.0, 8.0], 4.0, 2.0, 0xa49c88),
        flat(Front, [0.0, -34.0, 240.0, 1.6], 0.5, 0xb0a894),
        many(flat(Top, [0.0, -40.0, 200.0, 50.0], 0.5, 0xbdb5a1), 1, 6),
    ],
    lamp: (Front, [48.0, 20.0, 36.0, 7.0], 0x7dff6a),
    ..DRIVE
};
/// The adventure machine: a small tower for many floppies.
const SCUMM: Machine = Machine {
    size: [140.0, 190.0, 130.0],
    color: 0xd9cfb5,
    trim: 0xa99f86,
    slot: [0.0, -62.0],
    parts: &[
        flat(Front, [0.0, -30.0, 112.0, 22.0], 2.0, 0xc2b89d),
        flat(Front, [0.0, -30.0, 100.0, 4.0], 1.0, 0x4a4436),
        many(flat(Front, [0.0, 60.0, 104.0, 46.0], 0.5, 0x9d937a), 1, 8),
        knob(Front, [40.0, 12.0, 20.0, 20.0], 4.0, 10.0, 0x7a4fb0),
        flat(Front, [0.0, -86.0, 128.0, 2.0], 0.5, 0xb3a98e),
        knob(Front, [46.0, -26.0, 9.0, 6.0], 4.0, 1.5, 0x8d8672),
        many(flat(Top, [0.0, 0.0, 100.0, 80.0], 0.5, 0xbdb297), 1, 9),
    ],
    lamp: (Front, [-38.0, 12.0, 14.0, 6.0], 0x7dff6a),
    scale: 0.38,
    yaw: -18.0,
    ..DRIVE
};
const DOOM: Machine = Machine {
    size: [146.0, 190.0, 134.0],
    color: 0x2a2523,
    trim: 0x120f0e,
    slot: [0.0, -58.0],
    parts: &[
        flat(Front, [0.0, -26.0, 122.0, 6.0], 0.5, 0x8e2017),
        many(flat(Front, [0.0, 36.0, 112.0, 92.0], 0.5, 0x5e1a12), 7, 1),
        knob(Front, [-52.0, -82.0, 10.0, 10.0], 3.0, 5.0, 0x8b8480),
        knob(Front, [52.0, -82.0, 10.0, 10.0], 3.0, 5.0, 0x8b8480),
        knob(Front, [-52.0, 88.0, 10.0, 7.0], 3.0, 3.0, 0x8b8480),
        knob(Front, [52.0, 88.0, 10.0, 7.0], 3.0, 3.0, 0x8b8480),
        many(flat(Top, [0.0, 0.0, 100.0, 90.0], 0.5, 0x5e1a12), 1, 8),
    ],
    lamp: (Front, [0.0, 36.0, 40.0, 12.0], 0xff5a1f),
    scale: 0.38,
    yaw: -18.0,
    ..DRIVE
};

const PC_ENGINE: Machine = Machine {
    way: Way::Front { door: false, spin: true },
    size: [170.0, 46.0, 168.0],
    corners: [6.0; 4],
    lies: true,
    color: 0xeeece6,
    trim: 0xc9c7c0,
    slot: [0.0, -6.0],
    parts: &[
        flat(Top, [0.0, 26.0, 116.0, 104.0], 3.0, 0xdbd8d0),
        knob(Top, [-66.0, 56.0, 18.0, 44.0], 5.0, 3.0, 0xd1463b),
        many(flat(Top, [0.0, -58.0, 130.0, 24.0], 0.5, 0xb5b2aa), 1, 4),
        ports([-62.0, 8.0, 28.0, 20.0], 10.0, 0x4a4d55, 1),
        flat(Top, [0.0, 26.0, 100.0, 88.0], 2.0, 0xe4e1da),
        flat(Front, [44.0, 8.0, 44.0, 2.0], 0.5, 0xc9c7c0),
        knob(Front, [60.0, 14.0, 12.0, 7.0], 2.0, 2.0, 0xd1463b),
    ],
    lamp: (Top, [66.0, 72.0, 10.0, 5.0], 0xff4a3d),
    scale: 0.5,
    out: 0.3,
    ..STANDING
};
const SUPERGRAFX: Machine = Machine {
    size: [252.0, 58.0, 178.0],
    corners: [28.0, 28.0, 10.0, 10.0],
    color: 0x5a5e68,
    trim: 0x33363d,
    parts: &[
        knob(Top, [0.0, -10.0, 146.0, 116.0], 9.0, 16.0, 0x474a53),
        many(knob(Top, [-98.0, -10.0, 34.0, 110.0], 7.0, 3.0, 0x33363d), 1, 6),
        many(knob(Top, [98.0, -10.0, 34.0, 110.0], 7.0, 3.0, 0x33363d), 1, 6),
        ports([-92.0, 8.0, 30.0, 21.0], 10.0, 0x33363d, 1),
        flat(Top, [0.0, 40.0, 120.0, 3.0], 1.0, 0x7dff6a),
        many(flat(Top, [0.0, -40.0, 110.0, 40.0], 0.5, 0x33363d), 1, 6),
        flat(Front, [0.0, 24.0, 180.0, 2.0], 0.5, 0x33363d),
    ],
    lamp: (Front, [92.0, 8.0, 14.0, 6.0], 0x7dff6a),
    ..PC_ENGINE
};

const PS1: Machine = Machine {
    way: Way::Lid,
    size: [236.0, 46.0, 176.0],
    corners: [7.0; 4],
    color: 0xb9babf,
    trim: 0xc6c7cc,
    slot: [0.0, -8.0],
    lid: [146.0, 146.0, 73.0],
    parts: &[
        knob(Top, [-94.0, 60.0, 28.0, 28.0], 5.0, 14.0, 0xa2a3a9),
        knob(Top, [94.0, 60.0, 28.0, 28.0], 5.0, 14.0, 0xa2a3a9),
        many(flat(Top, [-98.0, -40.0, 26.0, 70.0], 0.5, 0x8e8f95), 1, 8),
        ports([0.0, 5.0, 168.0, 22.0], 4.0, 0x8b8c93, 2),
        many(flat(Top, [98.0, -40.0, 26.0, 70.0], 0.5, 0x8e8f95), 1, 8),
        many(flat(Front, [0.0, -14.0, 168.0, 4.0], 1.0, 0x9d9ea4), 2, 1),
    ],
    lamp: (Top, [-94.0, 38.0, 10.0, 4.0], 0x7dff6a),
    scale: 0.56,
    out: 0.0,
    ..LYING
};
const SATURN: Machine = Machine {
    size: [252.0, 50.0, 182.0],
    corners: [26.0, 26.0, 34.0, 34.0],
    color: 0x2b2d33,
    trim: 0x373a42,
    slot: [0.0, -18.0],
    lid: [172.0, 138.0, 30.0],
    parts: &[
        knob(Top, [-84.0, 70.0, 40.0, 16.0], 5.0, 8.0, 0x6b7280),
        knob(Top, [0.0, 70.0, 40.0, 16.0], 5.0, 8.0, 0x6b7280),
        knob(Top, [84.0, 70.0, 40.0, 16.0], 5.0, 8.0, 0x4d72b8),
        ports([0.0, 4.0, 170.0, 20.0], 3.0, 0x3a3d45, 2),
        many(flat(Top, [-107.0, -10.0, 20.0, 70.0], 0.5, 0x1c1d22), 1, 9),
        many(flat(Top, [107.0, -10.0, 20.0, 70.0], 0.5, 0x1c1d22), 1, 9),
        flat(Front, [0.0, -14.0, 190.0, 2.0], 0.5, 0x6b7280),
    ],
    lamp: (Top, [-42.0, 70.0, 8.0, 8.0], 0x7dff6a),
    ..PS1
};
const DREAMCAST: Machine = Machine {
    size: [196.0, 56.0, 190.0],
    corners: [12.0, 12.0, 22.0, 22.0],
    color: 0xe9ebee,
    trim: 0xf3f4f6,
    slot: [0.0, -14.0],
    lid: [172.0, 146.0, 22.0],
    parts: &[
        knob(Top, [-52.0, 76.0, 26.0, 20.0], 5.0, 10.0, 0xcfd2d7),
        knob(Top, [52.0, 76.0, 26.0, 20.0], 5.0, 10.0, 0xcfd2d7),
        ports([0.0, 8.0, 164.0, 22.0], 5.0, 0xc3c7ce, 4),
        flat(Top, [0.0, 64.0, 150.0, 1.4], 0.5, 0xc3c7ce),
        many(flat(Front, [0.0, -14.0, 150.0, 5.0], 1.0, 0xc3c7ce), 9, 1),
    ],
    lamp: (Top, [0.0, 76.0, 22.0, 11.0], 0xff8a2b),
    ..PS1
};
const CUBE: Machine = Machine {
    size: [160.0, 112.0, 160.0],
    corners: [7.0; 4],
    color: 0x554f8d,
    trim: 0x625ca0,
    slot: [0.0, -4.0],
    lid: [124.0, 124.0, 62.0],
    parts: &[
        ports([0.0, 26.0, 140.0, 25.0], 12.0, 0x3c3868, 4),
        many(flat(Front, [0.0, -8.0, 116.0, 14.0], 2.0, 0x3c3868), 2, 1),
        knob(Top, [-68.0, 68.0, 14.0, 14.0], 5.0, 7.0, 0x3c3868),
        knob(Back, [0.0, -24.0, 100.0, 22.0], 22.0, 5.0, 0x3c3868),
        many(flat(Front, [0.0, 47.0, 90.0, 6.0], 1.0, 0x3c3868), 12, 1),
        flat(Front, [0.0, -40.0, 130.0, 2.0], 0.5, 0x3c3868),
    ],
    lamp: (Top, [64.0, 66.0, 12.0, 6.0], 0xffa03a),
    scale: 0.46,
    yaw: -22.0,
    ..PS1
};
/// The drive and the console sit side by side in a case with a handle.
const CD_ROM2: Machine = Machine {
    size: [270.0, 46.0, 166.0],
    corners: [9.0; 4],
    color: 0xe9e7e0,
    trim: 0xf4f2ec,
    slot: [54.0, -8.0],
    lid: [132.0, 132.0, 20.0],
    parts: &[
        flat(Top, [-82.0, 0.0, 96.0, 150.0], 4.0, 0xd6d3ca),
        flat(Top, [-82.0, 36.0, 66.0, 70.0], 3.0, 0x43464e),
        knob(Top, [-114.0, -46.0, 18.0, 36.0], 5.0, 3.0, 0xd1463b),
        knob(Front, [0.0, 6.0, 96.0, 14.0], 10.0, 6.0, 0xb5b2a9),
        many(flat(Top, [-82.0, -46.0, 34.0, 36.0], 0.5, 0xb5b2a9), 1, 6),
        flat(Top, [-82.0, 36.0, 50.0, 54.0], 2.0, 0x30333a),
        ports([-104.0, 8.0, 28.0, 18.0], 8.0, 0x8d8a82, 1),
    ],
    lamp: (Top, [112.0, 74.0, 12.0, 5.0], 0xff4a3d),
    scale: 0.52,
    ..PS1
};
/// It stands like a computer, with the lid on its top.
const PC_FX: Machine = Machine {
    size: [138.0, 172.0, 150.0],
    corners: [6.0; 4],
    color: 0xe4e2db,
    trim: 0xf1efe9,
    slot: [0.0, -4.0],
    lid: [122.0, 122.0, 61.0],
    parts: &[
        flat(Front, [0.0, -52.0, 120.0, 46.0], 3.0, 0xcac7be),
        many(flat(Front, [0.0, 30.0, 110.0, 70.0], 0.5, 0xb1aea5), 1, 9),
        ports([0.0, -52.0, 100.0, 22.0], 4.0, 0x7b7d84, 2),
        knob(Front, [-44.0, 76.0, 18.0, 10.0], 4.0, 3.0, 0x7a4fb0),
        flat(Front, [0.0, -14.0, 120.0, 2.0], 0.5, 0xb1aea5),
        many(flat(Front, [0.0, -36.0, 60.0, 5.0], 1.0, 0x9b988f), 6, 1),
    ],
    lamp: (Front, [44.0, 76.0, 12.0, 5.0], 0x7dff6a),
    scale: 0.46,
    yaw: -20.0,
    ..PS1
};

const PS2: Machine = Machine {
    size: [262.0, 72.0, 164.0],
    corners: [3.0; 4],
    color: 0x1c1d22,
    trim: 0x15161a,
    slot: [40.0, -18.0],
    parts: &[
        many(flat(Front, [0.0, 22.0, 254.0, 22.0], 0.5, 0x0a0a0d), 1, 4),
        many(flat(Top, [0.0, 0.0, 250.0, 150.0], 0.5, 0x111216), 22, 1),
        ports([-82.0, -18.0, 80.0, 20.0], 3.0, 0x25272c, 2),
        flat(Front, [0.0, 2.0, 254.0, 1.8], 0.5, 0x3a3d47),
        many(flat(Front, [-82.0, -31.0, 76.0, 4.0], 0.5, 0x33363e), 2, 1),
        flat(Front, [126.0, -18.0, 3.0, 26.0], 0.5, 0x2b4a8c),
    ],
    lamp: (Front, [116.0, 6.6, 7.0, 7.0], 0x4aa3ff),
    ..STANDING
};
const PS3: Machine = Machine {
    way: Way::Front { door: false, spin: false },
    size: [262.0, 80.0, 176.0],
    corners: [36.0, 36.0, 12.0, 12.0],
    color: 0x131418,
    trim: 0x0a0a0d,
    slot: [0.0, -8.0],
    parts: &[
        flat(Front, [0.0, 18.0, 246.0, 3.0], 1.0, 0xc0c4cb),
        many(flat(Front, [-88.0, 28.0, 46.0, 6.0], 1.0, 0x3a3d44), 2, 1),
        flat(Front, [0.0, -28.0, 200.0, 2.0], 0.5, 0x2c2e35),
        many(flat(Front, [56.0, 28.0, 40.0, 7.0], 2.0, 0x2a2c33), 2, 1),
        flat(Top, [0.0, 60.0, 180.0, 2.0], 0.5, 0x3a3d44),
    ],
    lamp: (Front, [100.0, 28.0, 14.0, 4.0], 0x4aa3ff),
    ..STANDING
};
const XBOX: Machine = Machine {
    size: [252.0, 88.0, 176.0],
    corners: [8.0; 4],
    color: 0x1f2124,
    trim: 0x2c2f33,
    slot: [0.0, -22.0],
    parts: &[
        many(flat(Top, [-70.0, 0.0, 90.0, 150.0], 0.5, 0x101113), 1, 11),
        many(flat(Top, [70.0, 0.0, 90.0, 150.0], 0.5, 0x101113), 1, 11),
        knob(Top, [0.0, 6.0, 64.0, 64.0], 6.0, 32.0, 0x74b73a),
        ports([0.0, 22.0, 224.0, 22.0], 10.0, 0x2a2d31, 4),
        knob(Front, [-104.0, -22.0, 14.0, 14.0], 3.0, 7.0, 0x44484e),
        flat(Front, [0.0, 38.0, 236.0, 2.0], 0.5, 0x44484e),
        flat(Top, [0.0, 6.0, 44.0, 44.0], 22.0, 0x8fd054),
    ],
    lamp: (Front, [104.0, -22.0, 14.0, 14.0], 0x9dff4a),
    ..STANDING
};
const X360: Machine = Machine {
    size: [256.0, 72.0, 172.0],
    corners: [16.0; 4],
    color: 0xe6e6e1,
    trim: 0xc7c8c6,
    slot: [-22.0, -4.0],
    parts: &[
        flat(Front, [-22.0, 22.0, 156.0, 14.0], 5.0, 0xd2d3cf),
        knob(Front, [94.0, 0.0, 42.0, 42.0], 3.0, 21.0, 0xc7c8c6),
        many(flat(Top, [84.0, 0.0, 60.0, 140.0], 0.5, 0xbfc0bc), 8, 1),
        flat(Front, [94.0, 0.0, 34.0, 34.0], 17.0, 0xa9abaa),
        many(flat(Front, [-22.0, 22.0, 130.0, 6.0], 2.0, 0x55585c), 3, 1),
        flat(Top, [-30.0, 0.0, 2.0, 150.0], 0.5, 0xc7c8c4),
    ],
    lamp: (Front, [94.0, 0.0, 26.0, 26.0], 0x8dff4a),
    ..STANDING
};
const SEGA_CD: Machine = Machine {
    size: [270.0, 68.0, 178.0],
    corners: [5.0; 4],
    color: 0x232529,
    trim: 0x18191c,
    slot: [0.0, -12.0],
    parts: &[
        knob(Top, [0.0, -10.0, 220.0, 130.0], 14.0, 14.0, 0x2c2e34),
        knob(Top, [0.0, -20.0, 130.0, 96.0], 17.0, 48.0, 0x1b1c20),
        flat(Front, [0.0, 20.0, 258.0, 3.0], 1.0, 0x8e929a),
        many(flat(Top, [0.0, 76.0, 160.0, 8.0], 0.5, 0x0d0e10), 20, 1),
        knob(Front, [104.0, 8.0, 18.0, 7.0], 3.0, 2.0, 0x4a4d55),
        flat(Top, [0.0, -20.0, 100.0, 66.0], 33.0, 0x24262b),
    ],
    lamp: (Front, [-104.0, 8.0, 16.0, 5.0], 0xff4a3d),
    ..STANDING
};
const THREE_DO: Machine = Machine {
    size: [256.0, 72.0, 178.0],
    corners: [4.0; 4],
    color: 0x2f3034,
    trim: 0x222327,
    slot: [0.0, -10.0],
    parts: &[
        many(flat(Top, [0.0, -30.0, 240.0, 80.0], 0.5, 0x1b1c1f), 1, 8),
        flat(Front, [0.0, 22.0, 240.0, 14.0], 2.0, 0x1b1c1f),
        flat(Front, [-90.0, 22.0, 14.0, 6.0], 1.0, 0xd8372f),
        flat(Front, [-74.0, 22.0, 14.0, 6.0], 1.0, 0xe8cf3d),
        flat(Front, [-58.0, 22.0, 14.0, 6.0], 1.0, 0x3a7fd0),
        knob(Front, [-104.0, -8.0, 18.0, 12.0], 3.0, 2.0, 0x55575e),
        flat(Front, [0.0, 8.0, 246.0, 1.6], 0.5, 0x55575e),
        ports([0.0, 22.0, 60.0, 11.0], 2.0, 0x3c3d42, 1),
    ],
    lamp: (Front, [104.0, 22.0, 14.0, 5.0], 0x7dff6a),
    ..STANDING
};
const CDI: Machine = Machine {
    size: [274.0, 72.0, 172.0],
    corners: [3.0; 4],
    color: 0x33343a,
    trim: 0x26272c,
    slot: [-36.0, -10.0],
    parts: &[
        flat(Front, [84.0, -6.0, 76.0, 30.0], 2.0, 0x0a100f),
        many(knob(Front, [84.0, 22.0, 76.0, 9.0], 3.0, 2.0, 0x6d7078), 5, 1),
        knob(Front, [-112.0, 22.0, 30.0, 9.0], 3.0, 2.0, 0x6d7078),
        flat(Front, [0.0, -30.0, 262.0, 2.0], 0.5, 0x6d7078),
        flat(Front, [-36.0, 22.0, 90.0, 1.6], 0.5, 0x6d7078),
        many(flat(Top, [0.0, -30.0, 220.0, 70.0], 0.5, 0x232429), 1, 8),
    ],
    lamp: (Front, [84.0, -6.0, 48.0, 12.0], 0x6affd8),
    ..STANDING
};
const PC: Machine = Machine {
    size: [146.0, 196.0, 150.0],
    corners: [5.0; 4],
    color: 0x24272d,
    trim: 0x1a1c21,
    slot: [0.0, -66.0],
    parts: &[
        knob(Front, [0.0, -6.0, 62.0, 62.0], 2.0, 31.0, 0x101216),
        knob(Front, [0.0, 60.0, 62.0, 62.0], 2.0, 31.0, 0x101216),
        knob(Front, [0.0, -6.0, 18.0, 18.0], 4.0, 9.0, 0x3fd0c0),
        knob(Front, [0.0, 60.0, 18.0, 18.0], 4.0, 9.0, 0xc04fd0),
        many(flat(Top, [0.0, 0.0, 100.0, 100.0], 0.5, 0x101216), 1, 11),
        flat(Front, [-60.0, 26.0, 3.0, 110.0], 1.0, 0x3a3e47),
        knob(Front, [-50.0, -86.0, 12.0, 12.0], 3.0, 6.0, 0x49505c),
        many(flat(Front, [30.0, -86.0, 40.0, 5.0], 1.0, 0x0a0b0d), 3, 1),
    ],
    lamp: (Front, [60.0, 26.0, 5.0, 110.0], 0x49e6d2),
    scale: 0.5,
    yaw: -20.0,
    ..STANDING
};
/// A small dark cube with a strip of light.
const STEAM: Machine = Machine {
    size: [150.0, 142.0, 146.0],
    corners: [9.0; 4],
    color: 0x1b2430,
    trim: 0x131a23,
    slot: [0.0, -34.0],
    parts: &[
        many(flat(Front, [0.0, 34.0, 126.0, 44.0], 0.5, 0x0f151d), 18, 1),
        many(flat(Top, [0.0, 0.0, 110.0, 110.0], 0.5, 0x0f151d), 1, 11),
        knob(Front, [54.0, 4.0, 14.0, 14.0], 3.0, 7.0, 0x51647c),
        many(flat(Front, [-30.0, -56.0, 40.0, 6.0], 1.0, 0x0a0e14), 2, 1),
        knob(Front, [54.0, -56.0, 10.0, 10.0], 3.0, 5.0, 0x51647c),
    ],
    lamp: (Front, [-12.0, 4.0, 100.0, 4.0], 0x5fb8ff),
    scale: 0.52,
    yaw: -22.0,
    ..STANDING
};
const WII: Machine = Machine {
    way: Way::Upright,
    size: [58.0, 196.0, 158.0],
    corners: [4.0; 4],
    color: 0xeef0f2,
    trim: 0xd2d6da,
    slot: [8.0, -24.0],
    parts: &[
        knob(Front, [-14.0, -80.0, 9.0, 9.0], 2.0, 4.5, 0xd2d6da),
        knob(Front, [-14.0, 78.0, 12.0, 14.0], 2.0, 3.0, 0xc3c8cd),
        flat(Front, [0.0, 92.0, 56.0, 5.0], 1.0, 0x9da3a9),
        flat(Front, [8.0, 66.0, 30.0, 1.4], 0.5, 0xb6bcc2),
        many(flat(Top, [0.0, -30.0, 30.0, 60.0], 0.5, 0xc3c8cd), 1, 7),
    ],
    lamp: (Front, [8.0, -24.0, 7.0, 132.0], 0x6fd2ff),
    scale: 0.54,
    yaw: -34.0,
    ..STANDING
};
const WII_U: Machine = Machine {
    way: Way::Front { door: false, spin: false },
    size: [206.0, 56.0, 184.0],
    corners: [18.0; 4],
    color: 0x1a1b1f,
    trim: 0x0c0c0f,
    slot: [18.0, -8.0],
    parts: &[
        flat(Front, [-78.0, 4.0, 18.0, 28.0], 3.0, 0x2c2e34),
        flat(Front, [18.0, 12.0, 120.0, 8.0], 3.0, 0x2c2e34),
        flat(Top, [0.0, 80.0, 150.0, 4.0], 1.0, 0x3a3d45),
        knob(Front, [-78.0, 12.0, 8.0, 8.0], 3.0, 4.0, 0x4a4d56),
        flat(Front, [0.0, -24.0, 170.0, 1.4], 0.5, 0x3a3d45),
        many(flat(Top, [0.0, -50.0, 130.0, 40.0], 0.5, 0x0f1013), 1, 6),
    ],
    lamp: (Front, [-78.0, -6.0, 9.0, 4.0], 0x5fb8ff),
    scale: 0.56,
    yaw: -16.0,
    ..STANDING
};

const ARCADE: Machine = Machine {
    way: Way::Edge { flap: false },
    size: [156.0, 232.0, 96.0],
    corners: [8.0, 8.0, 3.0, 3.0],
    color: 0x26306b,
    trim: 0x141a3f,
    parts: &[
        knob(Front, [0.0, -96.0, 148.0, 30.0], 8.0, 4.0, 0xf2b632),
        flat(Front, [0.0, -24.0, 142.0, 96.0], 4.0, 0x0d0f1c),
        knob(Front, [0.0, 46.0, 152.0, 28.0], 18.0, 4.0, 0x3b478f),
        knob(Front, [-44.0, 42.0, 13.0, 13.0], 34.0, 6.5, 0xe0463c),
        many(knob(Front, [30.0, 44.0, 56.0, 14.0], 22.0, 7.0, 0xf2f2ee), 3, 1),
        knob(Front, [0.0, 88.0, 52.0, 40.0], 3.0, 3.0, 0x151a38),
        many(flat(Front, [0.0, 82.0, 26.0, 11.0], 1.0, 0xf2b632), 2, 1),
        many(flat(Front, [0.0, -73.0, 90.0, 8.0], 1.0, 0x141a3f), 14, 1),
        flat(Front, [-73.0, 82.0, 4.0, 56.0], 1.0, 0xe0463c),
        flat(Front, [73.0, 82.0, 4.0, 56.0], 1.0, 0xe0463c),
        many(knob(Front, [52.0, 74.0, 30.0, 7.0], 3.0, 3.5, 0xf2b632), 2, 1),
    ],
    lamp: (Front, [0.0, -96.0, 124.0, 6.0], 0xfff0b0),
    screen: Some([0.0, -24.0, 124.0, 82.0]),
    scale: 0.42,
    yaw: -16.0,
    ..POCKET
};
const NAOMI: Machine = Machine {
    way: Way::Front { door: false, spin: false },
    size: [178.0, 224.0, 104.0],
    corners: [20.0, 20.0, 5.0, 5.0],
    color: 0xe6e8ec,
    trim: 0xb7bbc3,
    slot: [0.0, 76.0],
    parts: &[
        flat(Front, [0.0, -44.0, 162.0, 112.0], 8.0, 0x14161b),
        knob(Front, [0.0, 34.0, 172.0, 28.0], 16.0, 5.0, 0xc9ccd3),
        knob(Front, [-54.0, 30.0, 13.0, 13.0], 32.0, 6.5, 0x3a7fd0),
        many(knob(Front, [26.0, 32.0, 66.0, 14.0], 20.0, 7.0, 0xe8762d), 3, 1),
        many(flat(Front, [0.0, 54.0, 120.0, 7.0], 1.0, 0x9da1aa), 18, 1),
        flat(Front, [-84.0, -44.0, 3.0, 100.0], 1.0, 0xe8762d),
        flat(Front, [84.0, -44.0, 3.0, 100.0], 1.0, 0xe8762d),
    ],
    lamp: (Front, [0.0, 100.0, 90.0, 5.0], 0xff8a2b),
    screen: Some([0.0, -44.0, 146.0, 96.0]),
    scale: 0.42,
    yaw: -16.0,
    ..STANDING
};
const VECTREX: Machine = Machine {
    way: Way::Side,
    size: [150.0, 208.0, 110.0],
    corners: [12.0, 12.0, 6.0, 6.0],
    color: 0x26272b,
    trim: 0x101114,
    slot: [0.0, 40.0],
    parts: &[
        flat(Front, [0.0, -28.0, 130.0, 134.0], 8.0, 0x0b0c0e),
        knob(Front, [0.0, 74.0, 138.0, 44.0], 7.0, 5.0, 0x34363c),
        knob(Front, [-42.0, 74.0, 20.0, 20.0], 16.0, 10.0, 0x15161a),
        many(knob(Front, [26.0, 74.0, 70.0, 12.0], 11.0, 6.0, 0xd8372f), 4, 1),
        flat(Front, [0.0, 98.0, 120.0, 2.0], 0.5, 0x4a4d55),
        many(flat(Top, [0.0, -10.0, 90.0, 50.0], 0.5, 0x101114), 1, 7),
    ],
    lamp: (Front, [-60.0, 46.0, 7.0, 4.0], 0xbfe4ff),
    screen: Some([0.0, -28.0, 112.0, 118.0]),
    scale: 0.4,
    out: 0.25,
    yaw: -26.0,
    ..POCKET
};

const GAME_BOY: Machine = Machine {
    size: [138.0, 218.0, 36.0],
    corners: [8.0, 8.0, 34.0, 8.0],
    color: 0xc9c8c2,
    trim: 0xb1b0aa,
    parts: &[
        flat(Front, [0.0, -50.0, 118.0, 92.0], 9.0, 0x5f6170),
        cross([-38.0, 34.0, 38.0, 38.0], 0x26272b),
        knob(Front, [26.0, 42.0, 21.0, 21.0], 5.0, 10.5, 0x9c2f5e),
        knob(Front, [52.0, 28.0, 21.0, 21.0], 5.0, 10.5, 0x9c2f5e),
        many(knob(Front, [-4.0, 74.0, 46.0, 7.0], 3.0, 3.5, 0x8d8c94), 2, 1),
        many(flat(Front, [36.0, 86.0, 32.0, 20.0], 1.0, 0x9b9a94), 6, 1),
        flat(Front, [0.0, -99.0, 120.0, 1.6], 0.5, 0xa3a29c),
        flat(Front, [-20.0, -90.0, 60.0, 1.4], 0.5, 0x9c2f5e),
        flat(Front, [-20.0, -87.0, 60.0, 1.4], 0.5, 0x37468c),
    ],
    lamp: (Front, [-50.0, -56.0, 5.0, 5.0], 0xff4a3d),
    screen: Some([0.0, -50.0, 78.0, 70.0]),
    scale: 0.52,
    ..POCKET
};
const GAME_BOY_COLOR: Machine = Machine {
    size: [128.0, 220.0, 32.0],
    corners: [16.0, 16.0, 26.0, 26.0],
    color: 0x6b55b5,
    trim: 0x59459c,
    parts: &[
        flat(Front, [0.0, -48.0, 116.0, 100.0], 12.0, 0x1a1b20),
        cross([-34.0, 38.0, 36.0, 36.0], 0x2b2c32),
        knob(Front, [22.0, 46.0, 20.0, 20.0], 5.0, 10.0, 0x2b2c32),
        knob(Front, [46.0, 32.0, 20.0, 20.0], 5.0, 10.0, 0x2b2c32),
        many(knob(Front, [0.0, 76.0, 42.0, 7.0], 3.0, 3.5, 0x2b2c32), 2, 1),
        many(flat(Front, [40.0, 92.0, 26.0, 18.0], 2.0, 0x46357f), 4, 3),
        flat(Front, [0.0, -103.0, 100.0, 1.6], 0.5, 0x46357f),
        many(flat(Front, [0.0, -5.0, 40.0, 4.0], 2.0, 0xe8c23d), 5, 1),
    ],
    lamp: (Front, [-50.0, -48.0, 5.0, 5.0], 0xff4a3d),
    screen: Some([2.0, -50.0, 82.0, 74.0]),
    scale: 0.5,
    ..GAME_BOY
};
const ADVANCE: Machine = Machine {
    size: [252.0, 142.0, 30.0],
    corners: [44.0, 44.0, 56.0, 56.0],
    color: 0x574f9e,
    trim: 0x4a4389,
    parts: &[
        flat(Front, [0.0, -8.0, 142.0, 100.0], 10.0, 0x15161a),
        cross([-96.0, -14.0, 34.0, 34.0], 0xc8c8d0),
        knob(Front, [88.0, -6.0, 19.0, 19.0], 5.0, 9.5, 0xc8c8d0),
        knob(Front, [111.0, -18.0, 19.0, 19.0], 5.0, 9.5, 0xc8c8d0),
        many(knob(Front, [-90.0, 24.0, 9.0, 24.0], 3.0, 4.0, 0xc8c8d0), 1, 2),
        many(flat(Front, [96.0, 28.0, 30.0, 20.0], 1.0, 0x3a3470), 1, 4),
        knob(Top, [-92.0, 0.0, 48.0, 16.0], 2.6, 5.0, 0xb7b7c0),
        knob(Top, [92.0, 0.0, 48.0, 16.0], 2.6, 5.0, 0xb7b7c0),
        flat(Front, [0.0, 60.0, 120.0, 1.6], 0.5, 0x3a3470),
    ],
    lamp: (Front, [80.0, 46.0, 7.0, 4.0], 0x7dff6a),
    screen: Some([0.0, -8.0, 120.0, 80.0]),
    scale: 0.5,
    ..POCKET
};
const GAME_GEAR: Machine = Machine {
    size: [256.0, 142.0, 40.0],
    corners: [40.0; 4],
    color: 0x2a2c31,
    trim: 0x1c1d21,
    parts: &[
        flat(Front, [0.0, -8.0, 138.0, 102.0], 8.0, 0x0c0d0f),
        cross([-98.0, 0.0, 40.0, 40.0], 0x4a4d55),
        knob(Front, [88.0, 10.0, 21.0, 21.0], 5.0, 10.5, 0x5b5e67),
        knob(Front, [112.0, -6.0, 21.0, 21.0], 5.0, 10.5, 0x5b5e67),
        knob(Front, [98.0, -42.0, 20.0, 8.0], 4.0, 4.0, 0x3a7fd0),
        flat(Front, [0.0, 56.0, 70.0, 4.0], 2.0, 0xd8372f),
        many(flat(Front, [-92.0, 42.0, 30.0, 16.0], 1.0, 0x15161a), 1, 4),
        flat(Front, [0.0, -65.0, 150.0, 1.6], 0.5, 0x4a4d55),
        flat(Front, [0.0, 61.0, 70.0, 1.6], 0.5, 0x3a7fd0),
    ],
    lamp: (Front, [-60.0, 50.0, 7.0, 4.0], 0xff4a3d),
    screen: Some([0.0, -10.0, 106.0, 80.0]),
    scale: 0.46,
    ..POCKET
};
const LYNX: Machine = Machine {
    size: [282.0, 126.0, 40.0],
    corners: [18.0; 4],
    color: 0x3a3c42,
    trim: 0x2a2c31,
    parts: &[
        flat(Front, [0.0, -4.0, 144.0, 96.0], 5.0, 0x0c0d0f),
        cross([-108.0, -4.0, 44.0, 44.0], 0x1b1c20),
        many(knob(Front, [108.0, -36.0, 40.0, 17.0], 5.0, 8.5, 0xe8762d), 2, 1),
        many(knob(Front, [108.0, 34.0, 40.0, 17.0], 5.0, 8.5, 0xe8762d), 2, 1),
        many(knob(Front, [86.0, 0.0, 9.0, 40.0], 3.0, 3.0, 0x8b8e96), 1, 3),
        many(flat(Front, [108.0, 0.0, 26.0, 26.0], 1.0, 0x1b1c20), 1, 5),
        flat(Front, [0.0, 54.0, 140.0, 2.0], 0.5, 0xe8762d),
    ],
    lamp: (Front, [-108.0, -44.0, 9.0, 4.0], 0xff4a3d),
    screen: Some([0.0, -4.0, 124.0, 80.0]),
    scale: 0.42,
    ..POCKET
};
const SWAN: Machine = Machine {
    size: [220.0, 132.0, 26.0],
    corners: [30.0, 14.0, 30.0, 14.0],
    color: 0x9fc3d8,
    trim: 0x84a9bf,
    parts: &[
        flat(Front, [8.0, -10.0, 126.0, 90.0], 6.0, 0x20232a),
        many(knob(Front, [-82.0, -32.0, 30.0, 30.0], 4.0, 7.0, 0xf0f2f4), 2, 2),
        many(knob(Front, [-82.0, 22.0, 30.0, 30.0], 4.0, 7.0, 0xf0f2f4), 2, 2),
        many(knob(Front, [90.0, 20.0, 20.0, 44.0], 4.0, 9.0, 0xf0f2f4), 1, 2),
        knob(Front, [8.0, 50.0, 30.0, 8.0], 3.0, 4.0, 0x5c7f94),
        many(flat(Front, [90.0, -16.0, 20.0, 12.0], 1.0, 0x5c7f94), 1, 3),
        flat(Front, [8.0, 42.0, 120.0, 1.4], 0.5, 0x5c7f94),
    ],
    lamp: (Front, [90.0, -40.0, 6.0, 6.0], 0xff4a3d),
    screen: Some([8.0, -10.0, 106.0, 70.0]),
    ..POCKET
};
const NEO_POCKET: Machine = Machine {
    size: [206.0, 130.0, 30.0],
    corners: [26.0; 4],
    color: 0x3f6f9e,
    trim: 0x325b84,
    parts: &[
        flat(Front, [0.0, -6.0, 104.0, 98.0], 10.0, 0x14161a),
        knob(Front, [-76.0, -6.0, 38.0, 38.0], 3.0, 19.0, 0x2c4d6f),
        knob(Front, [-76.0, -6.0, 20.0, 20.0], 10.0, 10.0, 0x1a1c21),
        many(knob(Front, [76.0, -6.0, 42.0, 18.0], 5.0, 9.0, 0xe7e8ea), 2, 1),
        knob(Front, [76.0, 34.0, 24.0, 8.0], 3.0, 4.0, 0xe8c23d),
        many(flat(Front, [76.0, -36.0, 30.0, 16.0], 1.0, 0x244463), 1, 4),
        flat(Front, [-76.0, 34.0, 30.0, 2.0], 0.5, 0xe8c23d),
    ],
    lamp: (Front, [0.0, 52.0, 14.0, 4.0], 0x7dff6a),
    screen: Some([0.0, -8.0, 80.0, 76.0]),
    ..POCKET
};
const MINI: Machine = Machine {
    size: [124.0, 158.0, 36.0],
    corners: [30.0, 30.0, 42.0, 42.0],
    color: 0x79b8a4,
    trim: 0x64a08d,
    parts: &[
        flat(Front, [0.0, -32.0, 98.0, 72.0], 14.0, 0xe9ecea),
        cross([-30.0, 36.0, 32.0, 32.0], 0x3f5f56),
        knob(Front, [20.0, 48.0, 17.0, 17.0], 5.0, 8.5, 0x3f5f56),
        knob(Front, [40.0, 34.0, 17.0, 17.0], 5.0, 8.5, 0x3f5f56),
        knob(Front, [40.0, 8.0, 11.0, 8.0], 3.0, 4.0, 0xe8762d),
        many(flat(Front, [0.0, 66.0, 34.0, 10.0], 1.0, 0x4f7c70), 6, 1),
        flat(Front, [0.0, 10.0, 40.0, 1.6], 0.5, 0x5a9484),
    ],
    lamp: (Front, [-46.0, 6.0, 5.0, 5.0], 0xff4a3d),
    screen: Some([0.0, -32.0, 80.0, 54.0]),
    scale: 0.38,
    ..POCKET
};
/// A visor on two legs.
const VIRTUAL: Machine = Machine {
    way: Way::Edge { flap: false },
    size: [232.0, 104.0, 84.0],
    corners: [30.0, 30.0, 18.0, 18.0],
    color: 0xc22b2b,
    trim: 0x8f1c1c,
    parts: &[
        knob(Front, [0.0, 0.0, 204.0, 78.0], 12.0, 28.0, 0x1a1112),
        flat(Front, [0.0, 0.0, 170.0, 54.0], 22.0, 0x050304),
        knob(Front, [-52.0, 82.0, 10.0, 64.0], -30.0, 4.0, 0x26272b),
        knob(Front, [52.0, 82.0, 10.0, 64.0], -30.0, 4.0, 0x26272b),
        knob(Front, [0.0, 114.0, 150.0, 9.0], -10.0, 4.0, 0x26272b),
        knob(Top, [-84.0, 0.0, 26.0, 12.0], 3.0, 4.0, 0x6d1414),
        knob(Top, [84.0, 0.0, 26.0, 12.0], 3.0, 4.0, 0x6d1414),
    ],
    lamp: (Front, [0.0, 42.0, 26.0, 4.0], 0xff3b30),
    screen: Some([0.0, 0.0, 84.0, 50.0]),
    scale: 0.44,
    yaw: -12.0,
    ..POCKET
};
const WATCH: Machine = Machine {
    way: Way::Edge { flap: false },
    size: [232.0, 140.0, 22.0],
    corners: [14.0; 4],
    color: 0xb6923f,
    trim: 0x8f702b,
    parts: &[
        flat(Front, [0.0, 0.0, 222.0, 118.0], 8.0, 0xd9dbde),
        flat(Front, [0.0, -8.0, 132.0, 92.0], 4.0, 0x7a1f26),
        many(knob(Front, [-90.0, 34.0, 24.0, 24.0], 5.0, 12.0, 0xd8372f), 1, 1),
        many(knob(Front, [90.0, 34.0, 24.0, 24.0], 5.0, 12.0, 0xd8372f), 1, 1),
        many(knob(Front, [90.0, -28.0, 12.0, 40.0], 3.0, 3.0, 0x6d7078), 1, 3),
        flat(Front, [0.0, -53.0, 180.0, 1.6], 0.5, 0xb6923f),
        flat(Front, [0.0, 50.0, 180.0, 1.6], 0.5, 0xb6923f),
        flat(Front, [-90.0, -14.0, 24.0, 1.6], 0.5, 0x8b8e96),
    ],
    lamp: (Front, [-90.0, -36.0, 8.0, 4.0], 0x4b4e55),
    screen: Some([0.0, -8.0, 116.0, 76.0]),
    scale: 0.4,
    yaw: -10.0,
    ..POCKET
};
const SWITCH: Machine = Machine {
    way: Way::Edge { flap: true },
    size: [288.0, 126.0, 22.0],
    corners: [23.0; 4],
    color: 0x26282d,
    trim: 0x15161a,
    slot: [44.0, 0.0],
    parts: &[
        knob(Front, [-120.0, 0.0, 46.0, 122.0], 2.0, 22.0, 0x29b1d8),
        knob(Front, [120.0, 0.0, 46.0, 122.0], 2.0, 22.0, 0xf2544a),
        flat(Front, [0.0, 0.0, 190.0, 120.0], 5.0, 0x0b0c0e),
        knob(Front, [-120.0, -28.0, 22.0, 22.0], 11.0, 11.0, 0x1b1c20),
        knob(Front, [120.0, 24.0, 22.0, 22.0], 11.0, 11.0, 0x1b1c20),
        many(knob(Front, [-120.0, 22.0, 30.0, 30.0], 6.0, 5.0, 0x1b1c20), 2, 2),
        many(knob(Front, [120.0, -24.0, 30.0, 30.0], 6.0, 5.0, 0x1b1c20), 2, 2),
        knob(Top, [-120.0, 0.0, 34.0, 9.0], 2.0, 4.0, 0x15161a),
        knob(Top, [120.0, 0.0, 34.0, 9.0], 2.0, 4.0, 0x15161a),
        many(flat(Top, [-56.0, 0.0, 60.0, 6.0], 1.0, 0x0b0c0e), 9, 1),
    ],
    lamp: (Front, [-120.0, 50.0, 7.0, 7.0], 0xffffff),
    screen: Some([0.0, 0.0, 176.0, 104.0]),
    scale: 0.3,
    yaw: -10.0,
    ..POCKET
};
const PEANUTS: Machine = Machine {
    corners: [44.0; 4],
    color: 0xd9a441,
    trim: 0x8a6424,
    slot: [0.0, 0.0],
    parts: &[
        knob(Front, [0.0, 0.0, 204.0, 118.0], 2.0, 14.0, 0x6d4a22),
        flat(Front, [0.0, 0.0, 190.0, 108.0], 6.0, 0x0b0c0e),
        knob(Front, [-122.0, -22.0, 24.0, 24.0], 9.0, 12.0, 0x4d3417),
        knob(Front, [122.0, 22.0, 24.0, 24.0], 9.0, 12.0, 0x4d3417),
        many(knob(Front, [122.0, -24.0, 30.0, 30.0], 6.0, 6.0, 0xfff0cf), 2, 2),
        cross([-122.0, 24.0, 30.0, 30.0], 0xfff0cf),
        many(flat(Front, [-124.0, 0.0, 14.0, 10.0], 1.0, 0xb5842c), 1, 3),
        many(flat(Front, [124.0, 0.0, 14.0, 10.0], 1.0, 0xb5842c), 1, 3),
    ],
    lamp: (Front, [0.0, 58.0, 24.0, 3.0], 0xffe08a),
    screen: Some([0.0, 0.0, 176.0, 98.0]),
    ..SWITCH
};
const VITA: Machine = Machine {
    size: [282.0, 124.0, 20.0],
    corners: [58.0; 4],
    color: 0x1b2333,
    trim: 0x3f5c94,
    slot: [-58.0, 0.0],
    parts: &[
        flat(Front, [0.0, 0.0, 262.0, 106.0], 48.0, 0x0c0f16),
        cross([-108.0, -20.0, 28.0, 28.0], 0x39415a),
        knob(Front, [-100.0, 16.0, 18.0, 18.0], 7.0, 9.0, 0x39415a),
        knob(Front, [100.0, 16.0, 18.0, 18.0], 7.0, 9.0, 0x39415a),
        many(knob(Front, [108.0, -20.0, 28.0, 28.0], 4.0, 6.0, 0x39415a), 2, 2),
        knob(Top, [-110.0, 0.0, 34.0, 8.0], 2.0, 4.0, 0x8b9cc0),
        knob(Top, [110.0, 0.0, 34.0, 8.0], 2.0, 4.0, 0x8b9cc0),
        flat(Front, [0.0, 56.0, 120.0, 1.4], 0.5, 0x5a6c94),
    ],
    lamp: (Front, [-104.0, 40.0, 12.0, 5.0], 0x5fb8ff),
    screen: Some([0.0, 0.0, 164.0, 96.0]),
    scale: 0.28,
    ..SWITCH
};
const PSP: Machine = Machine {
    way: Way::Hatch,
    size: [278.0, 122.0, 26.0],
    corners: [56.0; 4],
    color: 0x1f2025,
    trim: 0xb9bdc6,
    parts: &[
        flat(Front, [0.0, -4.0, 172.0, 104.0], 5.0, 0x08090b),
        cross([-110.0, -14.0, 34.0, 34.0], 0x4a4d57),
        many(knob(Front, [110.0, -14.0, 34.0, 34.0], 4.0, 7.0, 0x4a4d57), 2, 2),
        knob(Front, [-98.0, 28.0, 15.0, 15.0], 5.0, 7.5, 0x8b8f99),
        many(knob(Front, [0.0, 54.0, 116.0, 5.0], 2.0, 2.0, 0x8b8f99), 6, 1),
        knob(Top, [-76.0, 0.0, 48.0, 12.0], 2.4, 5.0, 0x4a4d57),
        knob(Top, [76.0, 0.0, 48.0, 12.0], 2.4, 5.0, 0x4a4d57),
        many(flat(Front, [98.0, 28.0, 14.0, 9.0], 1.0, 0x0e0f12), 3, 1),
    ],
    lamp: (Front, [104.0, 40.0, 10.0, 4.0], 0x7dff6a),
    screen: Some([0.0, -4.0, 164.0, 94.0]),
    scale: 0.42,
    ..POCKET
};
/// Both screens of what folds open are as large as its halves let them be.
const DS: Machine = Machine {
    way: Way::Fold,
    size: [212.0, 26.0, 118.0],
    corners: [12.0; 4],
    lies: true,
    color: 0xd9dde2,
    trim: 0xc8cdd3,
    parts: &[
        cross([-86.0, 0.0, 26.0, 26.0], 0x8d939b),
        many(knob(Top, [86.0, 0.0, 26.0, 26.0], 3.0, 6.0, 0x8d939b), 2, 2),
        many(knob(Top, [86.0, 34.0, 24.0, 6.0], 2.0, 3.0, 0xaab0b8), 2, 1),
        many(flat(Top, [-86.0, 36.0, 24.0, 16.0], 1.0, 0x9aa1a9), 5, 1),
        knob(Top, [-86.0, -40.0, 18.0, 7.0], 2.0, 3.0, 0xaab0b8),
    ],
    lamp: (Top, [86.0, -44.0, 10.0, 4.0], 0x7dff6a),
    screen: Some([0.0, 0.0, 124.0, 92.0]),
    scale: 0.34,
    out: 0.0,
    yaw: 0.0,
    ..LYING
};
const THREE_DS: Machine = Machine {
    size: [216.0, 28.0, 122.0],
    corners: [16.0; 4],
    color: 0x2fa3b5,
    trim: 0x258a9b,
    parts: &[
        knob(Top, [-86.0, -26.0, 26.0, 26.0], 4.0, 13.0, 0x34383f),
        Part { on: Top, ..cross([-86.0, 18.0, 24.0, 24.0], 0x22252a) },
        many(knob(Top, [86.0, -20.0, 28.0, 28.0], 3.0, 6.0, 0x22252a), 2, 2),
        many(knob(Top, [0.0, 54.0, 88.0, 5.0], 2.0, 2.0, 0x22252a), 3, 1),
        many(flat(Top, [-88.0, 46.0, 22.0, 10.0], 1.0, 0x1f7584), 5, 1),
        many(flat(Top, [86.0, 14.0, 22.0, 12.0], 1.0, 0x1f7584), 5, 1),
    ],
    lamp: (Top, [96.0, 46.0, 9.0, 4.0], 0x5fb8ff),
    ..DS
};

/// The machine for a system. Systems that the player added get one that fits their games.
pub fn machine(system: &str) -> &'static Machine {
    match system {
        "Peanuts Native" => return &PEANUTS,
        "ScummVM" => return &SCUMM,
        _ => {}
    }
    match short_name(system) {
        "3DS" => &THREE_DS,
        "NDS" => &DS,
        "Switch" => &SWITCH,
        "GameCube" | "GC" => &CUBE,
        "Wii" => &WII,
        "Wii U" => &WII_U,
        "PS1" => &PS1,
        "PS2" => &PS2,
        "PS3" => &PS3,
        "PSP" => &PSP,
        "Vita" => &VITA,
        "Xbox" => &XBOX,
        "X360" => &X360,
        "Dreamcast" => &DREAMCAST,
        "NAOMI" => &NAOMI,
        "NES" => &NES,
        "SNES" => &SNES,
        "N64" => &N64,
        "GB" => &GAME_BOY,
        "GBC" => &GAME_BOY_COLOR,
        "GBA" => &ADVANCE,
        "Genesis" => &GENESIS,
        "SMS" => &MASTER,
        "Game Gear" => &GAME_GEAR,
        "Sega CD" => &SEGA_CD,
        "Saturn" => &SATURN,
        "Arcade" => &ARCADE,
        "PC Engine" => &PC_ENGINE,
        "2600" => &VCS,
        "7800" => &PRO_SYSTEM,
        "Lynx" => &LYNX,
        "WS" => &SWAN,
        "VB" => &VIRTUAL,
        "NGP" => &NEO_POCKET,
        "Sega 32X" => &THIRTY_TWO,
        "SG-1000" => &SG,
        "PCE CD" => &CD_ROM2,
        "SGX" => &SUPERGRAFX,
        "PC-FX" => &PC_FX,
        "3DO" => &THREE_DO,
        "CD-i" => &CDI,
        "5200" => &SUPER_SYSTEM,
        "Jaguar" => &JAGUAR,
        "Atari ST" => &ATARI_ST,
        "Atari 800" => &ATARI_800,
        "Amiga" => &AMIGA,
        "C64" => &C64,
        "MSX" => &MSX,
        "ZX" => &SPECTRUM,
        "CPC" => &CPC,
        "Coleco" => &COLECO,
        "Intv" => &INTV,
        "Vectrex" => &VECTREX,
        "Odyssey 2" => &ODYSSEY,
        "Poké Mini" => &MINI,
        "G&W" => &WATCH,
        "DOS" => &DOS,
        "Doom" => &DOOM,
        "X68000" => &X68000,
        "PC-88" => &PC88,
        "Steam" => &STEAM,
        "PC" => &PC,
        _ => match die(system) {
            Die::Disc => &STANDING,
            _ => &LYING,
        },
    }
}

/// Seconds from the press until the game is in and its machine is gone.
pub const LONG: f32 = 2.1;

impl Machine {
    /// Whether it stands on rubber feet. Handhelds don't, and neither do cabinets.
    pub fn feet(&self) -> bool {
        matches!(
            self.way,
            Way::Top { .. } | Way::Front { .. } | Way::Lid | Way::Tray | Way::Upright
        ) && self.size[1] < 200.0
            && self.size[0] > 100.0
    }
}

/// When the game arrives in its place.
pub const LANDS: f32 = 1.03;
/// When a door or a lid is closed again.
pub const CLOSED: f32 = 1.34;

impl Machine {
    /// What there is to hear and to feel, and when. Each sound starts as long before its knock as
    /// it takes to get there, so the knock falls together with what there is to see.
    pub fn sounds(&self, disc: bool) -> &'static [(f32, Sound)] {
        use Sound::{DiscSpin, Floppy, Insert, Latch, Motor, PowerOn, Seat, Settle, Shut};
        use Sound::{Slot, Snap};
        match self.way {
            Way::Top { flaps: true } => &[(0.46, Latch), (0.79, Slot), (1.45, PowerOn)],
            Way::Front { door: true, .. } => {
                &[(0.46, Latch), (0.79, Slot), (1.28, Shut), (1.5, PowerOn)]
            }
            // Discs that are pulled in.
            Way::Upright => &[(0.54, Settle), (0.72, Motor), (1.3, DiscSpin)],
            Way::Front { .. } if disc => &[(0.54, Settle), (0.72, Motor), (1.3, DiscSpin)],
            // Floppies go in all the way. Other cards look out.
            Way::Front { .. } if self.out == 0.0 => &[(0.54, Settle), (1.03, Floppy)],
            Way::Front { .. } => &[(0.54, Settle), (0.98, Snap), (1.42, PowerOn)],
            Way::Lid => &[(0.3, Latch), (1.02, Seat), (1.28, Shut), (1.45, DiscSpin)],
            Way::Tray => &[(0.42, Motor), (1.02, Seat), (1.14, Motor), (1.5, DiscSpin)],
            Way::Hatch => &[(0.46, Latch), (0.92, Insert), (1.22, Shut), (1.56, DiscSpin)],
            Way::Edge { flap: true } => {
                &[(0.54, Latch), (0.97, Snap), (1.28, Shut), (1.46, PowerOn)]
            }
            Way::Fold => &[(0.58, Settle), (0.97, Snap), (1.17, Latch), (1.5, PowerOn)],
            Way::Back => &[(0.54, Settle), (0.79, Slot), (1.54, PowerOn)],
            Way::Top { .. } | Way::Edge { .. } | Way::Side => {
                &[(0.54, Settle), (0.79, Slot), (1.42, PowerOn)]
            }
        }
    }

    /// When its switch clicks, if it has one.
    pub fn power(&self, disc: bool) -> Option<f32> {
        let on = self.sounds(disc).iter().find(|(_, sound)| *sound == Sound::PowerOn);
        on.map(|(at, _)| at + 0.045)
    }

    /// The number of the part that turns it on: the button closest to its lamp. Handhelds have none
    /// that anyone can see.
    pub fn button(&self) -> Option<usize> {
        if !matches!(self.way, Way::Top { .. } | Way::Front { .. } | Way::Side) {
            return None;
        }
        let (on, [x, y, ..], _) = self.lamp;
        let far = |part: &Part| (part.at[0] - x).hypot(part.at[1] - y);
        let buttons = self.parts.iter().enumerate().filter(|(_, part)| {
            let [_, _, w, h] = part.at;
            part.kind == Kind::One && (2.0..12.0).contains(&part.high) && w.max(h) < 36.0
        });
        // One on the same face is closer than any on another.
        let near = |part: &Part| far(part) + if part.on == on { 0.0 } else { 1000.0 };
        buttons.min_by(|a, b| near(a.1).total_cmp(&near(b.1))).map(|(number, _)| number)
    }

    /// How heavy it feels, up to 1 for a console. Handhelds are light.
    pub fn heft(&self) -> f32 {
        let [w, h, d] = self.size;
        (w * h * d / 2.4e6).powf(0.3).clamp(0.55, 1.0)
    }
}

/// What there is to hear when a game of this system goes in, and when.
pub fn sounds(system: &str) -> &'static [(f32, Sound)] {
    machine(system).sounds(die(system).is_disc())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::haptics::Feel;

    #[test]
    fn every_system_has_a_machine_of_its_own() {
        let look = |machine: &Machine| format!("{machine:?}");
        let mut seen = vec![("others", look(&LYING)), ("other discs", look(&STANDING))];
        for system in cartigan_core::systems::names() {
            let own = look(machine(system));
            for (other, theirs) in &seen {
                assert!(*theirs != own, "{system} and {other} share a machine");
            }
            seen.push((system, own));
        }
        assert_eq!(look(machine("Fairchild Channel F")), look(&LYING));
    }

    #[test]
    fn a_machine_takes_the_games_of_its_system() {
        for system in cartigan_core::systems::names() {
            let machine = machine(system);
            let disc = die(system).is_disc();
            let only_discs = matches!(machine.way, Way::Lid | Way::Tray | Way::Upright);
            let only_cards = matches!(
                machine.way,
                Way::Top { .. } | Way::Edge { .. } | Way::Back | Way::Fold | Way::Side
            );
            assert!(!(disc && only_cards) && !(!disc && only_discs), "{system}: {:?}", machine.way);
            let sounds = sounds(system);
            assert!(sounds.windows(2).all(|pair| pair[0].0 < pair[1].0), "{system}");
            assert!(sounds.iter().all(|(at, _)| (0.3..LONG - 0.4).contains(at)), "{system}");
        }
    }

    #[test]
    fn a_knock_falls_together_with_what_there_is_to_see() {
        for system in cartigan_core::systems::names() {
            let sounds = sounds(system);
            let hits = |wanted: &[(Sound, f32)]| {
                let hit = |(at, sound): &(f32, Sound)| {
                    wanted.iter().find(|(one, _)| one == sound).map(|(_, after)| at + after)
                };
                sounds.iter().filter_map(hit).collect::<Vec<_>>()
            };
            let lands = [
                (Sound::Slot, 0.24),
                (Sound::Snap, 0.05),
                (Sound::Seat, 0.0),
                (Sound::Insert, 0.11),
                (Sound::Floppy, 0.0),
            ];
            let landed = hits(&lands);
            let pulled = sounds.contains(&(0.72, Sound::Motor));
            assert!(pulled || landed.len() == 1, "{system}: {landed:?}");
            assert!(landed.iter().all(|at| (at - LANDS).abs() <= 0.031), "{system}: {landed:?}");
            if !matches!(machine(system).way, Way::Hatch) {
                let shut = hits(&[(Sound::Shut, 0.06)]);
                assert!(shut.iter().all(|at| (at - CLOSED).abs() < 0.01), "{system}: {shut:?}");
            }
        }
    }

    /// `Haptics.java` drops what is weaker than something that still goes on.
    #[test]
    fn no_vibration_swallows_the_next_one() {
        let feel = |sound| Feel::new(sound, false);
        for system in cartigan_core::systems::names() {
            for pair in sounds(system).windows(2) {
                let [(at, sound), (next, other)] = [pair[0], pair[1]];
                let last = feel(sound).0.last().map_or(0.0, |beat| beat.at as f32 / 1000.0);
                let quiet = next - (at + last + 0.02);
                // Frames come up to three hundredths of a second late.
                let felt = quiet > 0.03 || feel(other).peak() >= feel(sound).peak();
                assert!(felt, "{system}: {other:?} is lost after {sound:?}");
            }
        }
    }

    #[test]
    fn a_console_feels_heavier_than_a_handheld() {
        let heft = |system| machine(system).heft();
        assert!(heft("SNES") > heft("GBA") + 0.2 && heft("PS2") > heft("Switch") + 0.2);
    }
}

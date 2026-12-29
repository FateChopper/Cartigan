//! Home computers, and what else stands on a desk.

use super::*;

/// The letters on the keys of nearly every computer.
const LETTERS: [&str; 5] = [
    "*4 1 2 3 4 5 6 7 8 9 0 - + *6",
    "*6 Q W E R T Y U I O P @ * =4",
    "*4 *4 A S D F G H J K L : ; =6",
    "*7 =4 Z X C V B N M , . / *7",
    ".12 =36",
];

pub(super) const C64: Machine = Machine {
    size: [268.0, 48.0, 146.0],
    corners: [6.0; 4],
    color: 0xb8aa8e,
    trim: 0x4d4033,
    blocks: &[
        block(Top, [0.0, 14.0, 0.0], [268.0, 20.0, 146.0], [7.0; 4], 0xb0a286).edge(4.0),
        block(Top, [0.0, 0.0, 0.0], [266.0, 48.0, 144.0], [7.0; 4], 0xbbad91)
            .slope(-12.0)
            .taper(3.0)
            .edge(6.0),
    ],
    slot: [-67.0, -50.0],
    parts: &[
        dent(Top, [-22.0, 20.0, 206.0, 82.0], 3.0, 0x6d6250),
        dent(Top, [106.0, 13.0, 26.0, 68.0], 3.0, 0x6d6250),
        keys([-22.0, 20.0, 202.0, 78.0], 0x40352b, 0x40352b, &LETTERS),
        keys([106.0, 13.0, 23.0, 65.0], 0x7d7364, 0x7d7364, &["=6", "=6", "=6", "=6"]),
        many(flat(Top, [54.0, -54.0, 130.0, 22.0], 0.5, 0x8d7f65), 1, 5),
        knob(Top, [54.0, -34.0, 130.0, 7.0], 0.6, 1.0, 0xcbbd9f),
        text(Top, [104.0, -34.0], 3.6, 0x6d6250, "POWER"),
        flat(Top, [-10.0, -34.0, 3.0, 4.0], 0.0, 0xc8402f),
        flat(Top, [-6.0, -34.0, 3.0, 4.0], 0.0, 0xe0a63a),
        flat(Top, [-2.0, -34.0, 3.0, 4.0], 0.0, 0x49a45c),
        flat(Top, [2.0, -34.0, 3.0, 4.0], 0.0, 0x3f7fc6),
    ],
    lamp: (Top, [122.0, -34.0, 7.0, 5.0], 0xff4a3d),
    scale: 0.44,
    real: Some(Make::C64),
    ..LYING
};
pub(super) const MSX: Machine = Machine {
    size: [272.0, 48.0, 162.0],
    corners: [5.0; 4],
    color: 0x1f2023,
    trim: 0x0c0c0e,
    blocks: &[
        block(Top, [0.0, 14.0, 0.0], [272.0, 20.0, 162.0], [6.0; 4], 0x161719),
        block(Top, [0.0, 0.0, -1.0], [268.0, 48.0, 158.0], [6.0; 4], 0x232427)
            .slope(-10.0)
            .taper(4.0),
    ],
    slot: [44.0, -54.0],
    parts: &[
        dent(Top, [-24.0, 24.0, 206.0, 72.0], 3.0, 0x17181a),
        keys([-24.0, 24.0, 202.0, 69.0], 0xc9dde2, 0x9fc3cc, &LETTERS),
        // Function keys, with the red one that stops everything.
        many(knob(Top, [-76.0, -21.0, 98.0, 8.0], 3.0, 1.5, 0x7fa8dc), 5, 1),
        many(knob(Top, [6.0, -21.0, 56.0, 8.0], 3.0, 1.5, 0xc9dde2), 3, 1),
        knob(Top, [58.0, -21.0, 26.0, 8.0], 3.0, 1.5, 0xc92f33),
        // Four large keys for the directions.
        knob(Top, [106.0, 24.0, 46.0, 46.0], 3.0, 3.0, 0xa9c9cf),
        many(knob(Top, [106.0, 24.0, 42.0, 42.0], 1.6, 3.0, 0xc9dde2), 2, 2),
        text(Top, [-104.0, -56.0], 5.0, 0xc8402f, "HOME"),
        text(Top, [-98.0, -46.0], 5.0, 0xb9bbc0, "COMPUTER"),
        flat(Top, [0.0, -31.0, 250.0, 1.0], 0.0, 0xc8402f),
        dent(Top, [-58.0, -52.0, 40.0, 14.0], 1.0, 0x141517),
        text(Top, [92.0, -21.0], 3.6, 0xb9bbc0, "POWER"),
    ],
    lamp: (Top, [112.0, -21.0, 10.0, 4.0], 0x7dff6a),
    scale: 0.44,
    real: Some(Make::Msx),
    ..LYING
};
pub(super) const SPECTRUM: Machine = Machine {
    size: [256.0, 34.0, 156.0],
    corners: [9.0; 4],
    color: 0x1b1c1e,
    trim: 0x09090b,
    blocks: &[
        block(Top, [0.0, 9.0, 0.0], [256.0, 16.0, 156.0], [10.0; 4], 0x141517).edge(3.0),
        block(Top, [0.0, 0.0, 0.0], [254.0, 34.0, 154.0], [10.0; 4], 0x1e1f21)
            .slope(-9.0)
            .taper(3.0)
            .edge(4.0),
    ],
    slot: [0.0, -56.0],
    parts: &[
        // Rubber keys, straight out of the black plate.
        flat(Top, [0.0, 20.0, 240.0, 102.0], 4.0, 0x111213),
        knob(Top, [-10.0, 20.0, 212.0, 90.0], 4.0, 2.0, 0x6d7f86)
            .is(Kind::Keys(
                &[
                    "1 .1 2 .1 3 .1 4 .1 5 .1 6 .1 7 .1 8 .1 9 .1 0 .3",
                    ".2 Q .1 W .1 E .1 R .1 T .1 Y .1 U .1 I .1 O .1 P .1",
                    ".3 A .1 S .1 D .1 F .1 G .1 H .1 J .1 K .1 L .1 *4",
                    "*5 .1 Z .1 X .1 C .1 V .1 B .1 N .1 M .1 *4 .1 *6",
                ],
                0x6d7f86,
            ))
            .of(Matter::Rubber),
        text(Top, [-98.0, -55.0], 5.0, 0xd7d9dc, "48K"),
        // The rainbow at its lower right corner.
        flat(Top, [104.0, 48.0, 5.0, 50.0], 0.0, 0xd8372f).turn(24.0),
        flat(Top, [109.4, 48.0, 5.0, 50.0], 0.0, 0xe8cf3d).turn(24.0),
        flat(Top, [114.8, 48.0, 5.0, 50.0], 0.0, 0x3fa65a).turn(24.0),
        flat(Top, [120.2, 48.0, 5.0, 50.0], 0.0, 0x3aa3d6).turn(24.0),
        flat(Top, [0.0, -39.0, 246.0, 1.0], 0.0, 0x3a3c42),
    ],
    lamp: (Top, [104.0, -56.0, 10.0, 4.0], 0xff4a3d),
    scale: 0.4,
    real: Some(Make::Spectrum),
    ..LYING
};
pub(super) const ATARI_800: Machine = Machine {
    way: Way::Top { flaps: true },
    size: [264.0, 70.0, 184.0],
    corners: [6.0; 4],
    color: 0xc8bb9f,
    trim: 0x6d5f4a,
    blocks: &[
        block(Top, [0.0, 11.0, 0.0], [264.0, 48.0, 184.0], [7.0; 4], 0xbfb295)
            .slope(-14.0)
            .edge(4.0),
        // The hump with the door, ribbed like the back of the real one.
        block(Top, [0.0, -4.0, -46.0], [262.0, 62.0, 88.0], [6.0; 4], 0xcbbea2)
            .taper(9.0)
            .edge(3.0),
    ],
    slot: [0.0, -42.0],
    parts: &[
        knob(Top, [-92.0, -50.0, 46.0, 62.0], 0.8, 2.0, 0xcbbea2).is(Kind::Ribbed),
        knob(Top, [92.0, -50.0, 46.0, 62.0], 0.8, 2.0, 0xcbbea2).is(Kind::Ribbed),
        dent(Top, [-16.0, 48.0, 206.0, 76.0], 3.0, 0x7a6d55),
        keys([-16.0, 48.0, 202.0, 73.0], 0x3b3029, 0x2d2520, &LETTERS),
        dent(Top, [106.0, 44.0, 26.0, 66.0], 3.0, 0x7a6d55),
        many(knob(Top, [106.0, 36.0, 23.0, 48.0], 4.0, 2.0, 0xe5a52c), 1, 3),
        knob(Top, [106.0, 69.0, 23.0, 11.0], 4.0, 2.0, 0xded3bb),
        ports([0.0, 24.0, 176.0, 15.0], 2.0, 0x3b3029, 4),
    ],
    lamp: (Top, [112.0, 4.0, 10.0, 5.0], 0xff4a3d),
    scale: 0.46,
    real: Some(Make::Atari800),
    ..LYING
};

pub(super) const AMIGA: Machine = Machine {
    size: [276.0, 50.0, 172.0],
    lies: true,
    corners: [4.0; 4],
    color: 0xd9d2bf,
    trim: 0xc3bba6,
    blocks: &[
        block(Top, [0.0, 11.0, 0.0], [276.0, 28.0, 172.0], [4.0; 4], 0xd3ccb8)
            .slope(-6.0)
            .edge(2.4),
        block(Top, [0.0, 0.0, -51.6], [275.0, 50.0, 68.0], [4.0; 4], 0xdcd5c3)
            .slope(-6.0)
            .edge(2.4),
    ],
    slot: [84.0, 13.0],
    parts: &[
        dent(Top, [-30.0, 36.0, 204.0, 80.0], 2.0, 0x8f8874),
        keys(
            [-30.0, 36.0, 200.0, 77.0],
            0xeae4d5,
            0x8a8375,
            &[
                "*4 .2 *5 *5 *5 *5 *5 .1 *5 *5 *5 *5 *5",
                "*6 1 2 3 4 5 6 7 8 9 0 - *6",
                "*8 Q W E R T Y U I O P @ *4",
                "*9 A S D F G H J K L ; *7",
                "*7 =4 Z X C V B N M , . *9",
                ".5 *5 *5 =32 *5 *5",
            ],
        ),
        dent(Top, [104.0, 36.0, 54.0, 80.0], 2.0, 0x8f8874),
        keys(
            [104.0, 36.0, 51.0, 77.0],
            0x8a8375,
            0x8a8375,
            &["( ) / *", "7 8 9 -", "4 5 6 +", "1 2 3 =4", "=8 . =4"],
        ),
        many(flat(Top, [0.0, -63.0, 256.0, 34.0], 0.0, 0xaaa28d), 44, 1),
        text(Top, [92.0, -28.0], 3.6, 0x7a7362, "POWER"),
        text(Top, [116.0, -28.0], 3.6, 0x7a7362, "DRIVE"),
        flat(Top, [0.0, -37.0, 262.0, 0.8], 0.0, 0xb3ab96),
        knob(Front, [132.0, 13.0, 6.0, 6.0], 3.0, 1.5, 0xb7b09c),
    ],
    lamp: (Top, [116.0, -34.0, 14.0, 3.4], 0xff9a3d),
    scale: 0.36,
    real: Some(Make::Amiga),
    ..DRIVE
};
pub(super) const ATARI_ST: Machine = Machine {
    size: [274.0, 52.0, 172.0],
    lies: true,
    corners: [3.0; 4],
    color: 0xb9b9b2,
    trim: 0x9d9d96,
    blocks: &[
        block(Top, [0.0, 12.0, 0.0], [274.0, 28.0, 172.0], [3.0; 4], 0xb1b1aa)
            .slope(-6.0)
            .edge(2.0),
        block(Top, [0.0, 0.0, -47.6], [273.0, 52.0, 76.0], [3.0; 4], 0xbcbcb5)
            .slope(-8.0)
            .edge(2.0),
    ],
    slot: [84.0, 14.0],
    parts: &[
        dent(Top, [-32.0, 44.0, 200.0, 68.0], 2.0, 0x74746e),
        keys(
            [-32.0, 44.0, 196.0, 65.0],
            0xebeae2,
            0xc9c9c1,
            &[
                "*4 1 2 3 4 5 6 7 8 9 0 - + *4",
                "*6 Q W E R T Y U I O P @ *6",
                "*7 A S D F G H J K L ; *9",
                "*9 Z X C V B N M , . / *7",
                ".8 *6 =32 *6",
            ],
        ),
        dent(Top, [102.0, 44.0, 58.0, 68.0], 2.0, 0x74746e),
        keys(
            [102.0, 44.0, 55.0, 65.0],
            0xc9c9c1,
            0xc9c9c1,
            &["( ) / *", "7 8 9 -", "4 5 6 +", "1 2 3 =4", "=8 . =4"],
        ),
        // Slanted keys, cut into the edge of the case.
        many(knob(Top, [-32.0, 2.0, 200.0, 11.0], 2.0, 1.0, 0xd6d5cd), 10, 1),
        many(flat(Top, [0.0, -60.0, 262.0, 40.0], 0.0, 0x74746e), 46, 1),
        flat(Top, [0.0, -36.0, 262.0, 0.8], 0.0, 0x8b8b84),
        knob(Front, [131.0, 14.0, 6.0, 6.0], 3.0, 1.5, 0x8d8d88),
    ],
    lamp: (Top, [-126.0, 80.0, 9.0, 3.4], 0x7dff6a),
    scale: 0.36,
    real: Some(Make::St),
    ..DRIVE
};
pub(super) const CPC: Machine = Machine {
    size: [278.0, 46.0, 128.0],
    lies: true,
    corners: [3.0; 4],
    color: 0x2b2c2f,
    trim: 0x17181b,
    blocks: &[block(Top, [0.0, 0.0, 0.0], [278.0, 46.0, 128.0], [3.0; 4], 0x292a2d)
        .slope(-6.0)
        .edge(2.0)],
    slot: [88.0, 0.0],
    parts: &[
        dent(Top, [-62.0, 6.0, 144.0, 76.0], 2.0, 0x141517),
        keys(
            [-62.0, 6.0, 140.0, 73.0],
            0x3f4247,
            0x1f8f4e,
            &[
                "*4 1 2 3 4 5 6 7 8 9 0 - =6",
                "*6 Q W E R T Y U I O P @ .4",
                "*7 A S D F G H J K L ; =7",
                "*9 Z X C V B N M , . *9",
                "*8 =30 *8",
            ],
        ),
        dent(Top, [36.0, 6.0, 38.0, 76.0], 2.0, 0x141517),
        keys(
            [36.0, 6.0, 35.0, 73.0],
            0x2f5fae,
            0x2f5fae,
            &["7 8 9", "4 5 6", "1 2 3", "0 . =4", "=4 =4 =4"],
        ),
        // The label over the drive.
        knob(Top, [98.0, 6.0, 66.0, 76.0], 0.8, 1.0, 0x1c1d20),
        flat(Top, [98.0, -22.0, 58.0, 3.0], 0.0, 0xc92f33),
        flat(Top, [98.0, -16.0, 58.0, 3.0], 0.0, 0x1f8f4e),
        flat(Top, [98.0, -10.0, 58.0, 3.0], 0.0, 0x2f5fae),
        text(Top, [98.0, 4.0], 6.0, 0xd7d9dc, "128K"),
        text(Top, [98.0, 16.0], 4.4, 0x9a9da4, "DISC DRIVE"),
        flat(Top, [-13.0, -42.0, 238.0, 2.0], 0.0, 0x55585f),
        text(Top, [-104.0, -50.0], 5.0, 0xd7d9dc, "COLOUR"),
        text(Top, [-60.0, -50.0], 5.0, 0xd7d9dc, "COMPUTER"),
        knob(Front, [134.4, 13.0, 6.0, 6.0], 3.0, 1.5, 0x6b6f78),
    ],
    lamp: (Front, [54.0, 12.0, 9.0, 4.0], 0xff4a3d),
    scale: 0.35,
    real: Some(Make::Cpc),
    ..DRIVE
};
/// Two towers with a gap between them.
pub(super) const X68000: Machine = Machine {
    size: [140.0, 198.0, 132.0],
    corners: [3.0; 4],
    color: 0x55585f,
    trim: 0x2c2e33,
    blocks: &[
        block(Front, [-36.0, -8.0, 0.0], [62.0, 180.0, 132.0], [3.0; 4], 0x5a5d65).edge(3.0),
        block(Front, [36.0, -8.0, 0.0], [62.0, 180.0, 132.0], [3.0; 4], 0x5a5d65).edge(3.0),
        // What joins them, and the foot of both.
        block(Front, [0.0, 0.0, -8.0], [20.0, 170.0, 104.0], [2.0; 4], 0x17181b),
        block(Front, [0.0, 88.0, -2.0], [136.0, 20.0, 126.0], [2.0; 4], 0x3b3e45),
        // The handle over the gap.
        block(Front, [0.0, -94.0, -10.0], [30.0, 10.0, 80.0], [3.0; 4], 0x24262b),
    ],
    slot: [36.0, -40.0],
    parts: &[
        dent(Front, [36.0, -14.0, 52.0, 6.0], 1.0, 0x24262b),
        flat(Front, [36.0, -52.0, 54.0, 0.9], 0.0, 0x2c2e33),
        flat(Front, [36.0, 4.0, 54.0, 0.9], 0.0, 0x2c2e33),
        knob(Front, [50.0, -26.0, 8.0, 5.0], 2.4, 1.0, 0x8b8f99),
        flat(Front, [36.0, -78.0, 54.0, 0.9], 0.0, 0x2c2e33),
        flat(Front, [-36.0, -52.0, 54.0, 0.9], 0.0, 0x2c2e33),
        many(flat(Front, [-36.0, 34.0, 44.0, 70.0], 0.5, 0x3b3e45), 1, 12),
        knob(Front, [-54.0, -64.0, 13.0, 8.0], 2.4, 1.5, 0x8b8f99),
        text(Front, [-34.0, -64.0], 4.0, 0xc7cad0, "POWER"),
        text(Front, [36.0, 14.0], 4.0, 0xc7cad0, "EJECT"),
        dot(Front, [-54.0, 88.0], 8.0, 1.0, 0x17181b),
        knob(Front, [-30.0, 88.0, 18.0, 7.0], 1.0, 1.0, 0x17181b),
        knob(Front, [40.0, 88.0, 18.0, 8.0], 2.0, 1.0, 0xc92f33),
    ],
    lamp: (Front, [24.0, -26.0, 9.0, 3.4], 0x7dff6a),
    scale: 0.24,
    yaw: -20.0,
    real: Some(Make::X68000),
    ..DRIVE
};
pub(super) const PC88: Machine = Machine {
    size: [260.0, 82.0, 172.0],
    corners: [2.0; 4],
    color: 0xe2ddcc,
    trim: 0x3f3a36,
    blocks: &[
        block(Front, [0.0, 0.0, -4.0], [260.0, 82.0, 164.0], [2.0; 4], 0xe2ddcc).edge(1.8),
        block(Front, [0.0, 0.0, 78.0], [256.0, 78.0, 16.0], [2.0; 4], 0xe7e2d2).edge(2.4),
    ],
    slot: [58.0, -20.0],
    parts: &[
        // The brown field with both drives.
        knob(Front, [58.0, -20.0, 128.0, 29.0], 0.6, 1.5, 0x4a423c),
        knob(Front, [58.0, 12.0, 128.0, 30.0], 0.6, 1.5, 0x4a423c),
        dent(Front, [58.0, 10.0, 88.0, 5.0], 1.0, 0x1b1816),
        knob(Front, [112.0, 10.0, 7.0, 16.0], 3.0, 1.0, 0x8b8379),
        knob(Front, [112.0, -20.0, 7.0, 16.0], 3.0, 1.0, 0x8b8379),
        text(Front, [1.0, 21.0], 4.0, 0xd6cfbf, "2"),
        text(Front, [1.0, -10.0], 4.0, 0xd6cfbf, "1"),
        flat(Front, [-64.0, -26.0, 100.0, 10.0], 1.0, 0x3f3a36),
        text(Front, [-64.0, -26.0], 5.0, 0xe7e2d2, "PERSONAL COMPUTER"),
        many(flat(Front, [-64.0, 2.0, 100.0, 24.0], 0.5, 0x8f8978), 1, 5),
        knob(Front, [-104.0, 26.0, 20.0, 11.0], 3.0, 1.5, 0x3a6fb0),
        text(Front, [-78.0, 26.0], 4.0, 0x7a7466, "POWER"),
        dot(Front, [-40.0, 26.0], 8.0, 2.4, 0xb8b2a0),
        text(Front, [-22.0, 26.0], 4.0, 0x7a7466, "RESET"),
        many(flat(Top, [0.0, -50.0, 210.0, 36.0], 0.5, 0xc0baa8), 1, 6),
    ],
    lamp: (Front, [-58.0, 26.0, 8.0, 4.0], 0xff4a3d),
    real: Some(Make::Pc88),
    ..DRIVE
};
pub(super) const DOS: Machine = Machine {
    size: [260.0, 78.0, 176.0],
    corners: [2.0; 4],
    color: 0xd6cfba,
    trim: 0xb4ac96,
    blocks: &[
        block(Front, [0.0, 0.0, -5.0], [256.0, 76.0, 166.0], [2.0; 4], 0xcfc8b3).edge(1.4),
        block(Front, [0.0, 0.0, 78.0], [260.0, 78.0, 20.0], [3.0; 4], 0xdad3bf).edge(3.0),
    ],
    slot: [52.0, -18.0],
    parts: &[
        // Slits for the air on the left, and the second drive below the first one.
        many(flat(Front, [-72.0, 6.0, 92.0, 44.0], 0.5, 0x7d7663), 22, 1),
        knob(Front, [58.0, 14.0, 112.0, 22.0], 0.8, 1.5, 0xc9c1ab),
        dent(Front, [54.0, 12.0, 80.0, 4.0], 1.0, 0x3a352b),
        knob(Front, [104.0, 18.0, 10.0, 5.0], 2.4, 1.0, 0xa49c88),
        knob(Front, [106.0, -17.0, 10.0, 5.0], 2.4, 1.0, 0xa49c88),
        flat(Front, [-96.0, -25.0, 46.0, 11.0], 1.0, 0x24261f),
        text(Front, [-96.0, -25.0], 6.0, 0x7dff6a, "33 MHz"),
        knob(Front, [-54.0, -25.0, 15.0, 9.0], 2.6, 1.0, 0xe2dccb),
        text(Front, [-34.0, -25.0], 3.8, 0x7a7466, "TURBO"),
        knob(Front, [112.0, 31.0, 18.0, 8.0], 3.0, 1.0, 0xc2453a),
        text(Front, [90.0, 31.0], 3.8, 0x7a7466, "POWER"),
        dot(Front, [-120.0, 28.0], 8.0, 1.6, 0xb9bcc2).of(Matter::Metal),
    ],
    lamp: (Front, [66.0, 31.0, 8.0, 3.6], 0x7dff6a),
    real: Some(Make::Dos),
    ..DRIVE
};
/// The adventure machine: a small tower for many floppies.
pub(super) const SCUMM: Machine = Machine {
    size: [140.0, 190.0, 134.0],
    corners: [3.0; 4],
    color: 0xd9cfb5,
    trim: 0xb1a78d,
    blocks: &[
        block(Front, [0.0, 0.0, -5.0], [136.0, 188.0, 124.0], [2.0; 4], 0xd2c8ae).edge(1.4),
        block(Front, [0.0, 0.0, 57.0], [140.0, 190.0, 20.0], [4.0; 4], 0xddd3ba).edge(3.0),
    ],
    slot: [0.0, -62.0],
    parts: &[
        knob(Front, [0.0, -30.0, 116.0, 26.0], 0.8, 1.5, 0xcdc3a8),
        dent(Front, [0.0, -33.0, 94.0, 5.0], 1.0, 0x3a352b),
        knob(Front, [44.0, -23.0, 11.0, 6.0], 2.4, 1.0, 0x9d937a),
        flat(Front, [0.0, 2.0, 116.0, 0.9], 0.0, 0xa59b81),
        many(flat(Front, [0.0, 62.0, 104.0, 46.0], 0.5, 0x8d836a), 1, 9),
        knob(Front, [42.0, 18.0, 20.0, 20.0], 3.0, 2.0, 0x7a4fb0),
        knob(Front, [14.0, 18.0, 16.0, 9.0], 2.6, 1.0, 0xe7dec7),
        text(Front, [14.0, 30.0], 3.8, 0x7a7466, "TURBO"),
        dot(Front, [-46.0, 18.0], 9.0, 1.6, 0xb9bcc2).of(Matter::Metal),
        text(Front, [0.0, -84.0], 4.4, 0x7a7466, "POINT AND CLICK"),
        many(flat(Top, [0.0, 0.0, 100.0, 80.0], 0.5, 0xb3a98e), 1, 9),
    ],
    lamp: (Front, [-22.0, 18.0, 12.0, 5.0], 0x7dff6a),
    scale: 0.38,
    yaw: -18.0,
    real: Some(Make::Scumm),
    ..DRIVE
};
pub(super) const DOOM: Machine = Machine {
    size: [146.0, 190.0, 138.0],
    corners: [4.0; 4],
    color: 0x3b3431,
    trim: 0x120f0e,
    blocks: &[
        block(Front, [0.0, 0.0, -6.0], [138.0, 184.0, 126.0], [3.0; 4], 0x4a423d).of(Matter::Metal),
        block(Front, [0.0, 0.0, 58.0], [146.0, 190.0, 22.0], [-10.0; 4], 0x5b524c)
            .of(Matter::Metal)
            .edge(2.0),
    ],
    slot: [0.0, -58.0],
    parts: &[
        // Bars over a furnace.
        flat(Front, [0.0, 36.0, 112.0, 90.0], 2.0, 0x4a0d06),
        flat(Front, [0.0, 58.0, 112.0, 46.0], 2.0, 0xa32a0c),
        flat(Front, [0.0, 70.0, 112.0, 22.0], 2.0, 0xe8641a),
        many(knob(Front, [0.0, 36.0, 104.0, 94.0], 4.0, 2.0, 0x6d635c).of(Matter::Metal), 6, 1),
        flat(Front, [0.0, -20.0, 124.0, 9.0], 0.0, 0xc9a02a),
        many(flat(Front, [0.0, -20.0, 124.0, 9.0], 0.0, 0x17130f), 9, 1),
        dot(Front, [-54.0, -82.0], 9.0, 2.4, 0xa39a92).of(Matter::Metal),
        dot(Front, [54.0, -82.0], 9.0, 2.4, 0xa39a92).of(Matter::Metal),
        dot(Front, [-54.0, -34.0], 9.0, 2.4, 0xa39a92).of(Matter::Metal),
        dot(Front, [54.0, -34.0], 9.0, 2.4, 0xa39a92).of(Matter::Metal),
        many(flat(Top, [0.0, 0.0, 100.0, 90.0], 0.5, 0x5e1a12), 1, 8),
    ],
    lamp: (Front, [0.0, -84.0, 30.0, 6.0], 0xff5a1f),
    scale: 0.38,
    yaw: -18.0,
    real: Some(Make::Doom),
    ..DRIVE
};
pub(super) const PC: Machine = Machine {
    size: [146.0, 196.0, 156.0],
    corners: [4.0; 4],
    color: 0x1c1e23,
    trim: 0x15171b,
    blocks: &[
        block(Front, [0.0, 0.0, -4.0], [142.0, 194.0, 146.0], [3.0; 4], 0x16181c).edge(1.6),
        block(Front, [0.0, 0.0, 71.0], [146.0, 196.0, 14.0], [5.0; 4], 0x202329).edge(3.0),
    ],
    slot: [0.0, -66.0],
    parts: &[
        // Two fans behind a pane of glass.
        knob(Front, [-4.0, 28.0, 122.0, 130.0], 2.0, 4.0, 0x0a0c10).of(Matter::Glass),
        flat(Front, [-4.0, -4.0, 60.0, 60.0], 30.0, 0x2ab3a8),
        flat(Front, [-4.0, -4.0, 55.0, 55.0], 27.5, 0x0d1014),
        many(flat(Front, [-4.0, -4.0, 34.0, 44.0], 3.0, 0x1f242b), 3, 1),
        flat(Front, [-4.0, 60.0, 60.0, 60.0], 30.0, 0xa53fb8),
        flat(Front, [-4.0, 60.0, 55.0, 55.0], 27.5, 0x0d1014),
        many(flat(Front, [-4.0, 60.0, 34.0, 44.0], 3.0, 0x1f242b), 3, 1),
        dot(Front, [-4.0, -4.0], 17.0, 2.6, 0x2b3038).of(Matter::Metal),
        dot(Front, [-4.0, 60.0], 17.0, 2.6, 0x2b3038).of(Matter::Metal),
        dot(Front, [-54.0, -87.0], 9.0, 2.4, 0x9ba2ad).of(Matter::Metal),
        many(flat(Front, [28.0, -87.0, 40.0, 5.0], 1.0, 0x050608), 3, 1),
        many(flat(Top, [0.0, 0.0, 110.0, 120.0], 1.0, 0x08090b), 14, 16),
    ],
    lamp: (Front, [66.0, 28.0, 3.0, 128.0], 0x49e6d2),
    scale: 0.5,
    yaw: -20.0,
    real: Some(Make::Pc),
    ..STANDING
};
/// A small dark cube with a strip of light.
pub(super) const STEAM: Machine = Machine {
    size: [148.0, 142.0, 148.0],
    corners: [4.0; 4],
    color: 0x17191d,
    trim: 0x101216,
    blocks: &[
        block(Front, [0.0, 0.0, -3.0], [146.0, 140.0, 142.0], [4.0; 4], 0x141619).edge(2.0),
        block(Front, [0.0, 0.0, 67.0], [148.0, 142.0, 14.0], [5.0; 4], 0x1b1e23).edge(2.6),
    ],
    slot: [0.0, -34.0],
    parts: &[
        // A plate that comes off, and below it the light and the sockets.
        knob(Front, [0.0, 18.0, 134.0, 60.0], 1.0, 3.0, 0x1b1e23).of(Matter::Metal),
        dot(Front, [54.0, 60.0], 9.0, 2.0, 0x8f98a5).of(Matter::Metal),
        many(flat(Front, [-16.0, 60.0, 34.0, 5.0], 1.0, 0x050608), 2, 1),
        knob(Front, [26.0, 60.0, 14.0, 5.0], 0.8, 2.5, 0x050608),
        many(flat(Top, [0.0, 0.0, 120.0, 120.0], 1.0, 0x07080a), 16, 16),
    ],
    lamp: (Front, [0.0, 52.0, 122.0, 2.6], 0x5fb8ff),
    scale: 0.52,
    yaw: -22.0,
    real: Some(Make::Steam),
    ..STANDING
};

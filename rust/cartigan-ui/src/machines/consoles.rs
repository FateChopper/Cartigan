//! Consoles under a television, first those for cartridges and then those for discs.

use super::*;

pub(super) const NES: Machine = Machine {
    way: Way::Front { door: true, spin: true },
    size: [246.0, 88.0, 176.0],
    color: 0xd9d7d1,
    trim: 0xd3d1cb,
    blocks: &[
        block(Top, [0.0, 27.0, -4.0], [234.0, 34.0, 164.0], [3.0; 4], 0x7b7b7e).edge(1.4),
        block(Top, [0.0, -16.0, 0.0], [246.0, 56.0, 176.0], [3.0; 4], 0xd9d7d1).edge(1.6),
    ],
    slot: [-30.0, -16.0],
    scale: 0.56,
    lamp: (Front, [-107.0, 30.0, 5.0, 5.0], 0xff3b30),
    parts: &[
        // The dark band that runs over the top and down the front.
        flat(Top, [84.0, 0.0, 42.0, 173.0], 0.0, 0x242426),
        knob(Top, [84.0, -12.0, 42.0, 98.0], 0.8, 0.5, 0xb9b7b2).is(Kind::Ribbed),
        flat(Front, [84.0, -16.0, 42.0, 53.0], 0.0, 0x242426),
        flat(Front, [84.0, 28.0, 42.0, 31.0], 0.0, 0x242426),
        ports([84.0, 28.0, 46.0, 25.0], 2.0, 0x3a3a3d, 2),
        knob(Front, [-85.0, 30.0, 30.0, 13.0], 2.6, 1.0, 0x5e5e62),
        knob(Front, [-51.0, 30.0, 30.0, 13.0], 2.6, 1.0, 0x5e5e62),
        text(Front, [-85.0, 30.0], 4.0, 0xd4443c, "POWER"),
        text(Front, [-51.0, 30.0], 4.0, 0xd4443c, "RESET"),
        flat(Front, [-120.0, -16.0, 1.2, 50.0], 0.0, 0xa19f99),
        flat(Top, [60.0, 0.0, 1.2, 173.0], 0.0, 0xa19f99),
        flat(Front, [60.0, -16.0, 1.2, 53.0], 0.0, 0xa19f99),
    ],
    cover: &[
        flat(Front, [0.0, 9.0, 126.0, 0.9], 0.0, 0xb23a36),
        flat(Front, [0.0, 11.4, 126.0, 0.9], 0.0, 0xb23a36),
    ],
    real: Some(Make::Nes),
    ..STANDING
};
pub(super) const SNES: Machine = Machine {
    way: Way::Top { flaps: true },
    size: [212.0, 72.0, 182.0],
    corners: [6.0; 4],
    color: 0xc9c7cf,
    trim: 0x9a98a4,
    blocks: &[
        block(Top, [0.0, 14.0, 0.0], [212.0, 44.0, 182.0], [6.0, 6.0, 9.0, 9.0], 0xc3c1ca).seam(),
        block(Top, [0.0, -22.0, -4.0], [208.0, 28.0, 172.0], [5.0; 4], 0xcdcbd3).taper(4.0),
    ],
    slot: [0.0, -26.0],
    parts: &[
        // The panel with the switches, and the lever that lifts the game out.
        flat(Top, [0.0, 41.0, 190.0, 62.0], 3.0, 0xb8b6c1),
        knob(Top, [0.0, 42.0, 40.0, 52.0], 1.2, 2.0, 0x96949f),
        knob(Top, [0.0, 38.0, 32.0, 30.0], 3.4, 3.0, 0xaeacb7).slope(-2.0),
        dent(Top, [-58.0, 38.0, 58.0, 34.0], 3.0, 0x8d8b98),
        dent(Top, [58.0, 38.0, 58.0, 34.0], 3.0, 0x8d8b98),
        knob(Top, [-58.0, 35.0, 52.0, 22.0], 6.0, 3.0, 0x6450a8),
        knob(Top, [58.0, 38.0, 52.0, 22.0], 6.0, 3.0, 0x6450a8),
        text(Top, [-58.0, 35.0], 5.0, 0x2f2368, "POWER"),
        text(Top, [58.0, 38.0], 5.0, 0x2f2368, "RESET"),
        text(Top, [0.0, 40.0], 4.6, 0x6e6c78, "EJECT"),
        ports([0.0, 15.0, 144.0, 20.0], 8.0, 0x54535c, 2),
        many(flat(Top, [-93.0, -40.0, 14.0, 60.0], 0.5, 0x8f8d99), 1, 9),
        many(flat(Top, [93.0, -40.0, 14.0, 60.0], 0.5, 0x8f8d99), 1, 9),
        many(flat(Front, [0.0, 32.0, 180.0, 3.0], 0.5, 0x8f8d99), 24, 1),
    ],
    lamp: (Top, [-30.0, 62.0, 9.0, 4.0], 0xff4a3d),
    scale: 0.56,
    real: Some(Make::Snes),
    ..LYING
};
pub(super) const N64: Machine = Machine {
    way: Way::Top { flaps: true },
    size: [246.0, 68.0, 178.0],
    corners: [26.0, 26.0, 44.0, 44.0],
    color: 0x2f3135,
    trim: 0x1e1f22,
    blocks: &[
        // It stands on two round feet in front.
        block(Top, [-92.0, 16.0, 52.0], [58.0, 36.0, 68.0], [20.0, 20.0, 29.0, 29.0], 0x1b1c1f),
        block(Top, [92.0, 16.0, 52.0], [58.0, 36.0, 68.0], [20.0, 20.0, 29.0, 29.0], 0x1b1c1f),
        block(Top, [0.0, 4.0, -2.0], [246.0, 38.0, 174.0], [26.0, 26.0, 44.0, 44.0], 0x2f3135)
            .edge(5.0),
        block(Top, [0.0, 10.0, -8.0], [190.0, 46.0, 158.0], [14.0; 4], 0x26282b),
        block(Top, [0.0, -22.0, -14.0], [178.0, 24.0, 146.0], [16.0, 16.0, 24.0, 24.0], 0x33353a)
            .taper(11.0)
            .edge(5.0),
    ],
    slot: [0.0, -22.0],
    parts: &[
        // The slides on both shoulders.
        dent(Top, [-104.0, 26.0, 20.0, 34.0], 9.0, 0x25272a),
        dent(Top, [104.0, 26.0, 20.0, 34.0], 9.0, 0x25272a),
        knob(Top, [-104.0, 22.0, 15.0, 20.0], 6.0, 6.0, 0x4a4d53),
        dot(Top, [104.0, 26.0], 15.0, 5.0, 0x4a4d53),
        text(Top, [-104.0, 50.0], 4.0, 0x8b8e96, "POWER"),
        text(Top, [104.0, 50.0], 4.0, 0x8b8e96, "RESET"),
        // The door for more memory.
        knob(Top, [0.0, 26.0, 78.0, 32.0], 1.4, 5.0, 0x2a2c30),
        dent(Top, [0.0, 36.0, 22.0, 6.0], 3.0, 0x26282b),
        many(flat(Top, [0.0, -56.0, 130.0, 14.0], 0.5, 0x131416), 22, 1),
        // The badge, and what the controllers go into.
        knob(Front, [0.0, 4.0, 44.0, 26.0], 2.0, 4.0, 0x0d0e10).of(Matter::Gloss),
        ports([-62.0, 7.0, 68.0, 22.0], 11.0, 0xb9bcc2, 2),
        ports([62.0, 7.0, 68.0, 22.0], 11.0, 0xb9bcc2, 2),
    ],
    lamp: (Front, [0.0, 10.0, 12.0, 4.0], 0xff4a3d),
    scale: 0.52,
    real: Some(Make::N64),
    ..LYING
};
pub(super) const GENESIS: Machine = Machine {
    way: Way::Top { flaps: true },
    size: [252.0, 58.0, 186.0],
    corners: [5.0, 5.0, 8.0, 8.0],
    color: 0x17181a,
    trim: 0x08090a,
    blocks: &[
        block(Top, [0.0, 12.0, 0.0], [252.0, 34.0, 186.0], [5.0, 5.0, 8.0, 8.0], 0x141517).seam(),
        block(Top, [0.0, -17.0, -2.0], [246.0, 24.0, 176.0], [4.0; 4], 0x1a1b1e).taper(5.0),
    ],
    slot: [30.0, -34.0],
    parts: &[
        // The round deck, with a glossy ring.
        dot(Top, [30.0, -6.0], 154.0, 2.6, 0x212226),
        dot(Top, [30.0, -6.0], 140.0, 1.4, 0x0a0a0c).of(Matter::Gloss),
        flat(Top, [30.0, 14.0, 60.0, 20.0], 2.0, 0x16171a),
        text(Top, [30.0, 14.0], 11.0, 0xc7ab62, "16-BIT"),
        flat(Top, [30.0, 45.0, 60.0, 10.0], 5.0, 0x8c1b45),
        // Volume, power and reset.
        dent(Top, [-104.0, 42.0, 14.0, 50.0], 2.0, 0x121315),
        many(flat(Top, [-94.0, 42.0, 4.0, 46.0], 0.0, 0x8d9097), 1, 8),
        knob(Top, [-104.0, 32.0, 12.0, 12.0], 6.0, 2.0, 0x3b3d42),
        dent(Top, [-72.0, 32.0, 32.0, 20.0], 2.0, 0x121315),
        knob(Top, [-77.0, 32.0, 16.0, 14.0], 5.0, 1.5, 0x3b3d42),
        knob(Top, [-72.0, 60.0, 30.0, 13.0], 3.0, 1.5, 0x4d84c4),
        text(Top, [-72.0, 17.0], 4.0, 0xc7c9ce, "POWER"),
        text(Top, [-72.0, 72.0], 4.0, 0xc7c9ce, "RESET"),
        text(Top, [-102.0, 72.0], 4.0, 0xc7c9ce, "VOL"),
        many(flat(Top, [-88.0, -46.0, 52.0, 72.0], 0.5, 0x060607), 1, 10),
        ports([38.0, 13.0, 116.0, 16.0], 3.0, 0x2c2e33, 2),
        dot(Front, [-104.0, 13.0], 9.0, 1.0, 0x9a9da4).of(Matter::Metal),
        flat(Front, [-104.0, 13.0, 4.5, 4.5], 3.0, 0x060607),
    ],
    lamp: (Top, [30.0, 45.0, 9.0, 3.6], 0xff4a3d),
    scale: 0.48,
    real: Some(Make::Genesis),
    ..LYING
};
/// A second machine sits in the slot of the first one.
pub(super) const THIRTY_TWO: Machine = Machine {
    way: Way::Top { flaps: false },
    size: [244.0, 88.0, 182.0],
    corners: [10.0, 10.0, 30.0, 30.0],
    color: 0x17181a,
    trim: 0x08090a,
    blocks: &[
        block(Top, [0.0, 28.0, 0.0], [244.0, 32.0, 182.0], [10.0, 10.0, 26.0, 26.0], 0x131416)
            .seam(),
        block(Top, [0.0, 8.0, 0.0], [238.0, 12.0, 176.0], [10.0, 10.0, 26.0, 26.0], 0x191a1d)
            .taper(6.0),
        block(Top, [0.0, -4.0, -30.0], [150.0, 22.0, 96.0], [40.0; 4], 0x0c0d0e),
        block(Top, [0.0, -28.0, -26.0], [212.0, 32.0, 126.0], [36.0, 36.0, 56.0, 56.0], 0x1a1b1e)
            .taper(12.0)
            .edge(8.0),
    ],
    slot: [0.0, -40.0],
    parts: &[
        // The glossy field in front of the slot.
        knob(Top, [0.0, -2.0, 100.0, 40.0], 1.2, 0.0, 0x0a0a0c)
            .cut([8.0, 8.0, 20.0, 20.0])
            .of(Matter::Gloss),
        text(Top, [0.0, -2.0], 10.0, 0xd7d9dd, "32-BIT"),
        knob(Top, [0.0, 54.0, 78.0, 18.0], 1.2, 2.0, 0x0a0a0c).of(Matter::Gloss),
        knob(Top, [-68.0, 58.0, 42.0, 13.0], 3.0, 6.5, 0x2b2d31),
        knob(Top, [68.0, 58.0, 42.0, 13.0], 3.0, 6.5, 0x2b2d31),
        text(Top, [-68.0, 58.0], 4.4, 0xa8abb2, "POWER"),
        text(Top, [68.0, 58.0], 4.4, 0xa8abb2, "RESET"),
        ports([0.0, 28.0, 110.0, 16.0], 3.0, 0x2c2e33, 2),
    ],
    lamp: (Top, [0.0, 54.0, 14.0, 4.0], 0xff4a3d),
    scale: 0.48,
    real: Some(Make::ThirtyTwo),
    ..LYING
};
pub(super) const MASTER: Machine = Machine {
    size: [264.0, 52.0, 148.0],
    corners: [4.0; 4],
    color: 0x17181a,
    trim: 0x08090a,
    blocks: &[
        block(Top, [0.0, 13.0, 0.0], [264.0, 26.0, 148.0], [4.0; 4], 0x121315),
        block(Top, [0.0, -13.0, -4.0], [262.0, 26.0, 138.0], [3.0; 4], 0x1a1b1e)
            .taper(12.0)
            .edge(1.4),
    ],
    slot: [44.0, -30.0],
    parts: &[
        // The red field with its white signs.
        flat(Top, [44.0, 20.0, 104.0, 60.0], 2.0, 0xc4272b),
        knob(Top, [18.0, 0.0, 44.0, 9.0], 2.6, 1.0, 0x101113),
        knob(Top, [70.0, 0.0, 44.0, 9.0], 2.6, 1.0, 0x101113),
        text(Top, [18.0, 0.0], 3.8, 0xe8e9eb, "RESET"),
        text(Top, [70.0, 0.0], 3.8, 0xe8e9eb, "PAUSE"),
        flat(Top, [22.0, 26.0, 40.0, 26.0], 1.0, 0x101113),
        flat(Top, [24.0, 26.0, 28.0, 2.0], 0.0, 0xe8e9eb),
        flat(Top, [70.0, 18.0, 30.0, 8.0], 1.0, 0xe8e9eb),
        flat(Top, [70.0, 34.0, 30.0, 8.0], 1.0, 0x101113),
        flat(Top, [48.0, 26.0, 12.0, 1.4], 0.0, 0xe8e9eb),
        // The red line around its waist.
        flat(Front, [0.0, 2.0, 262.0, 1.6], 0.0, 0xc4272b),
        knob(Front, [-102.0, 13.0, 34.0, 10.0], 2.4, 1.0, 0xc4272b),
        text(Front, [-102.0, 13.0], 4.0, 0xf0e4e2, "POWER"),
        ports([-34.0, 14.0, 74.0, 15.0], 2.0, 0x2c2e33, 2),
        // The slot for the small cards.
        dent(Front, [66.0, 14.0, 84.0, 12.0], 1.5, 0x101113),
        text(Front, [66.0, 14.0], 3.8, 0x8f9299, "CARD"),
        many(flat(Top, [-94.0, -10.0, 34.0, 88.0], 0.5, 0x070708), 1, 12),
    ],
    lamp: (Front, [-78.0, 13.0, 7.0, 4.0], 0xff4a3d),
    scale: 0.44,
    real: Some(Make::Master),
    ..LYING
};
pub(super) const SG: Machine = Machine {
    size: [248.0, 50.0, 158.0],
    corners: [6.0; 4],
    color: 0xeceae3,
    trim: 0x3a3b3e,
    blocks: &[
        block(Top, [0.0, 12.0, 0.0], [248.0, 26.0, 158.0], [6.0; 4], 0xe9e7e0),
        block(Top, [0.0, -13.0, -2.0], [244.0, 24.0, 152.0], [6.0; 4], 0xf0eee8).taper(5.0),
    ],
    slot: [0.0, -40.0],
    parts: &[
        knob(Top, [0.0, -40.0, 142.0, 48.0], 1.2, 3.0, 0x77797c),
        many(flat(Top, [-92.0, -40.0, 36.0, 40.0], 0.5, 0xb9b7ae), 1, 9),
        many(flat(Top, [92.0, -40.0, 36.0, 40.0], 0.5, 0xb9b7ae), 1, 9),
        // The band in blue, with a line in red.
        flat(Top, [0.0, 12.0, 222.0, 42.0], 0.0, 0xfaf9f5),
        flat(Top, [0.0, 22.0, 222.0, 18.0], 0.0, 0x1f5fae),
        flat(Top, [0.0, 10.0, 222.0, 5.0], 0.0, 0xc8402f),
        flat(Top, [0.0, -9.0, 222.0, 1.4], 0.0, 0x1f5fae),
        text(Top, [-30.0, 22.0], 7.0, 0xfaf9f5, "COMPUTER VIDEO GAME"),
        knob(Top, [84.0, 50.0, 30.0, 14.0], 4.0, 2.0, 0xd23329),
        text(Top, [52.0, 50.0], 4.4, 0x77797c, "HOLD"),
        dent(Top, [0.0, 54.0, 14.0, 3.0], 1.5, 0xcfcdc5),
        ports([-70.0, 12.0, 34.0, 15.0], 3.0, 0x4a4d55, 1),
    ],
    lamp: (Top, [-104.0, 52.0, 9.0, 4.0], 0xff4a3d),
    scale: 0.44,
    real: Some(Make::Sg),
    ..LYING
};
pub(super) const VCS: Machine = Machine {
    size: [262.0, 66.0, 176.0],
    corners: [3.0; 4],
    color: 0x18181a,
    trim: 0x0a0a0b,
    blocks: &[
        // A low deck, which leans to the player, and the panel behind it.
        block(Top, [0.0, 7.0, 0.0], [262.0, 52.0, 176.0], [3.0; 4], 0x161618).slope(-15.0),
        block(Top, [0.0, -2.0, -50.0], [262.0, 62.0, 74.0], [3.0; 4], 0x19191b)
            .taper(3.0)
            .edge(1.6),
    ],
    slot: [0.0, -50.0],
    parts: &[
        knob(Top, [0.0, 36.0, 254.0, 86.0], 1.2, 1.0, 0x19191b).is(Kind::Ribbed),
        // Real wood on its front.
        knob(Front, [0.0, 17.0, 256.0, 25.0], 2.0, 1.0, 0xa8713f).of(Matter::Wood),
        // The panel with an orange line around it.
        flat(Top, [0.0, -50.0, 246.0, 58.0], 2.0, 0xc9672a),
        flat(Top, [0.0, -50.0, 244.4, 56.4], 1.6, 0x131315),
        dent(Top, [-104.0, -44.0, 9.0, 22.0], 4.0, 0x202022),
        dent(Top, [-80.0, -44.0, 9.0, 22.0], 4.0, 0x202022),
        dent(Top, [80.0, -44.0, 9.0, 22.0], 4.0, 0x202022),
        dent(Top, [104.0, -44.0, 9.0, 22.0], 4.0, 0x202022),
        knob(Top, [-104.0, -47.0, 7.0, 7.0], 13.0, 3.5, 0xd5d8dd).of(Matter::Metal),
        knob(Top, [-80.0, -41.0, 7.0, 7.0], 13.0, 3.5, 0xd5d8dd).of(Matter::Metal),
        knob(Top, [80.0, -41.0, 7.0, 7.0], 13.0, 3.5, 0xd5d8dd).of(Matter::Metal),
        knob(Top, [104.0, -41.0, 7.0, 7.0], 13.0, 3.5, 0xd5d8dd).of(Matter::Metal),
        text(Top, [-104.0, -27.0], 3.8, 0xe07a34, "POWER"),
        text(Top, [-80.0, -27.0], 3.8, 0xe07a34, "COLOR"),
        text(Top, [80.0, -27.0], 3.8, 0xe07a34, "SELECT"),
        text(Top, [104.0, -27.0], 3.8, 0xe07a34, "RESET"),
    ],
    lamp: (Top, [-117.0, -44.0, 4.0, 4.0], 0xff8a2b),
    scale: 0.42,
    real: Some(Make::Vcs),
    ..LYING
};
pub(super) const SUPER_SYSTEM: Machine = Machine {
    size: [270.0, 62.0, 186.0],
    corners: [4.0; 4],
    color: 0x18181a,
    trim: 0x070708,
    blocks: &[
        block(Top, [0.0, 6.0, 0.0], [270.0, 50.0, 186.0], [4.0; 4], 0x141416).slope(-15.0),
        block(Top, [0.0, 0.0, -41.0], [270.0, 62.0, 104.0], [3.0; 4], 0x19191b)
            .taper(2.0)
            .edge(1.6),
    ],
    slot: [0.0, -44.0],
    parts: &[
        knob(Top, [-98.0, -44.0, 60.0, 50.0], 0.8, 1.0, 0x19191b).is(Kind::Ribbed),
        knob(Top, [98.0, -44.0, 60.0, 50.0], 0.8, 1.0, 0x19191b).is(Kind::Ribbed),
        // The silver band across it.
        knob(Top, [0.0, 29.0, 262.0, 32.0], 1.4, 1.0, 0xc3c6cb).of(Matter::Metal),
        knob(Top, [0.0, 66.0, 220.0, 24.0], 0.8, 1.0, 0x161618).is(Kind::Ribbed),
        knob(Top, [121.0, 66.0, 18.0, 13.0], 3.0, 1.5, 0xaeb2b9).of(Matter::Metal),
        text(Top, [121.0, 51.0], 3.6, 0xc3c6cb, "POWER"),
        ports([0.0, 20.0, 190.0, 15.0], 2.0, 0x2c2e33, 4),
        text(Front, [-71.0, 8.0], 3.8, 0xaeb2b9, "1"),
        text(Front, [-24.0, 8.0], 3.8, 0xaeb2b9, "2"),
        text(Front, [24.0, 8.0], 3.8, 0xaeb2b9, "3"),
        text(Front, [71.0, 8.0], 3.8, 0xaeb2b9, "4"),
        many(flat(Top, [0.0, -80.0, 230.0, 10.0], 0.5, 0x050506), 34, 1),
    ],
    lamp: (Top, [121.0, 79.0, 12.0, 4.0], 0xff5a3d),
    scale: 0.46,
    real: Some(Make::SuperSystem),
    ..LYING
};
pub(super) const PRO_SYSTEM: Machine = Machine {
    size: [260.0, 48.0, 176.0],
    corners: [5.0; 4],
    color: 0x1b1c1e,
    trim: 0x070708,
    blocks: &[
        block(Top, [0.0, 15.0, 0.0], [260.0, 18.0, 176.0], [5.0; 4], 0x131416),
        block(Top, [0.0, -9.0, 0.0], [258.0, 30.0, 174.0], [5.0; 4], 0x1c1d20)
            .slope(-8.0)
            .taper(3.0),
    ],
    slot: [0.0, -42.0],
    parts: &[
        many(flat(Top, [0.0, -76.0, 236.0, 13.0], 1.0, 0x060607), 26, 1),
        // The silver band, with a line in all colors.
        knob(Top, [0.0, 12.0, 250.0, 40.0], 1.0, 1.0, 0xc3c6cb).of(Matter::Metal),
        flat(Top, [-84.0, 6.0, 78.0, 2.0], 0.0, 0xd2463c),
        flat(Top, [-28.0, 6.0, 36.0, 2.0], 0.0, 0xe0a63a),
        flat(Top, [20.0, 6.0, 62.0, 2.0], 0.0, 0x49a45c),
        flat(Top, [87.0, 6.0, 74.0, 2.0], 0.0, 0x3f7fc6),
        // Four long buttons along the front.
        knob(Top, [-96.0, 72.0, 34.0, 8.0], 2.6, 1.5, 0x2a2c30),
        knob(Top, [-54.0, 72.0, 34.0, 8.0], 2.6, 1.5, 0x2a2c30),
        knob(Top, [54.0, 72.0, 34.0, 8.0], 2.6, 1.5, 0x2a2c30),
        knob(Top, [96.0, 72.0, 34.0, 8.0], 2.6, 1.5, 0x2a2c30),
        text(Top, [-96.0, 61.0], 4.0, 0xc3c6cb, "POWER"),
        text(Top, [-54.0, 61.0], 4.0, 0xc3c6cb, "PAUSE"),
        text(Top, [54.0, 61.0], 4.0, 0xc3c6cb, "SELECT"),
        text(Top, [96.0, 61.0], 4.0, 0xc3c6cb, "RESET"),
        ports([-60.0, 14.0, 36.0, 13.0], 2.0, 0x2c2e33, 1),
        ports([60.0, 14.0, 36.0, 13.0], 2.0, 0x2c2e33, 1),
    ],
    lamp: (Top, [-118.0, 72.0, 6.0, 4.0], 0xff4a3d),
    scale: 0.42,
    real: Some(Make::ProSystem),
    ..LYING
};
pub(super) const JAGUAR: Machine = Machine {
    size: [256.0, 56.0, 188.0],
    corners: [20.0, 20.0, 74.0, 74.0],
    color: 0x232427,
    trim: 0x0a0a0c,
    blocks: &[
        block(Top, [0.0, 14.0, 0.0], [256.0, 28.0, 188.0], [18.0, 18.0, 70.0, 70.0], 0x1b1c1f)
            .seam(),
        block(Top, [0.0, -10.0, -2.0], [250.0, 28.0, 180.0], [18.0, 18.0, 70.0, 70.0], 0x26272b)
            .taper(9.0)
            .edge(5.0),
        // Ribbed shoulders beside the slot.
        block(Top, [-98.0, -4.0, -46.0], [34.0, 48.0, 78.0], [6.0; 4], 0x1f2023).taper(3.0),
        block(Top, [98.0, -4.0, -46.0], [34.0, 48.0, 78.0], [6.0; 4], 0x1f2023).taper(3.0),
    ],
    slot: [0.0, -46.0],
    parts: &[
        knob(Top, [-98.0, -46.0, 26.0, 70.0], 1.0, 2.0, 0x1f2023).is(Kind::Ribbed),
        knob(Top, [98.0, -46.0, 26.0, 70.0], 1.0, 2.0, 0x1f2023).is(Kind::Ribbed),
        // The round hollow in its middle.
        dent(Top, [0.0, 18.0, 92.0, 78.0], 39.0, 0x232428),
        flat(Top, [0.0, 18.0, 80.0, 66.0], 33.0, 0x222327),
        knob(Top, [0.0, 70.0, 26.0, 11.0], 3.4, 5.5, 0xd1261f).of(Matter::Gloss),
        text(Top, [-34.0, 70.0], 4.4, 0xb42a22, "POWER"),
        text(Top, [36.0, 70.0], 6.0, 0xb42a22, "64-BIT"),
        ports([-34.0, 14.0, 40.0, 13.0], 2.0, 0x2f3136, 1),
        ports([34.0, 14.0, 40.0, 13.0], 2.0, 0x2f3136, 1),
        flat(Front, [0.0, 1.0, 100.0, 1.2], 0.0, 0x0a0a0c),
    ],
    lamp: (Top, [0.0, 60.0, 8.0, 3.0], 0xff4a3d),
    scale: 0.5,
    real: Some(Make::Jaguar),
    ..LYING
};
/// One of the controllers that lie in the console.
const fn stick(x: f32) -> Part {
    knob(Top, [x, -6.0, 46.0, 118.0], 5.0, 4.0, 0x1d1e20)
}
const fn pad(x: f32) -> Part {
    many(knob(Top, [x, 14.0, 34.0, 50.0], 2.0, 1.5, 0xd8d9dc), 3, 4)
}
pub(super) const COLECO: Machine = Machine {
    size: [272.0, 52.0, 166.0],
    corners: [3.0; 4],
    color: 0x18191b,
    trim: 0x08080a,
    blocks: &[
        block(Top, [0.0, 5.0, 0.0], [272.0, 42.0, 166.0], [3.0; 4], 0x151618).edge(1.6),
        // The case around the slot, higher than the bay of the controllers.
        block(Top, [68.0, 0.0, -10.0], [130.0, 52.0, 142.0], [3.0; 4], 0x1a1b1d)
            .taper(1.5)
            .edge(1.6),
    ],
    slot: [68.0, 8.0],
    parts: &[
        dent(Top, [-66.0, -6.0, 120.0, 130.0], 3.0, 0x101113),
        stick(-94.0),
        stick(-38.0),
        dot(Top, [-94.0, -38.0], 30.0, 2.0, 0xb8bbc1).of(Matter::Metal),
        dot(Top, [-38.0, -38.0], 30.0, 2.0, 0xb8bbc1).of(Matter::Metal),
        dot(Top, [-94.0, -38.0], 21.0, 8.0, 0x111214).edge(6.0),
        dot(Top, [-38.0, -38.0], 21.0, 8.0, 0x111214).edge(6.0),
        pad(-94.0),
        pad(-38.0),
        knob(Top, [68.0, -46.0, 116.0, 56.0], 0.8, 1.0, 0x1a1b1d).is(Kind::Ribbed),
        // The silver label below the slot.
        knob(Top, [58.0, 46.0, 94.0, 13.0], 0.8, 1.0, 0xc9ccd1).of(Matter::Metal),
        text(Top, [58.0, 46.0], 4.4, 0x1a1b1d, "VIDEO GAME SYSTEM"),
        knob(Top, [120.0, 46.0, 15.0, 13.0], 3.0, 1.5, 0x34363b),
        knob(Front, [0.0, 3.0, 264.0, 11.0], 0.8, 0.5, 0xc3c6cb).of(Matter::Metal),
        flat(Front, [-76.0, 3.0, 108.0, 8.0], 0.0, 0x101113),
        many(flat(Front, [-94.0, 3.0, 60.0, 4.0], 0.0, 0xd23f36), 6, 1),
        many(flat(Front, [-89.0, 3.0, 60.0, 4.0], 0.0, 0xe5b33c), 6, 1),
        dent(Front, [58.0, 18.0, 92.0, 12.0], 1.5, 0x101113),
    ],
    lamp: (Top, [120.0, 35.0, 10.0, 4.0], 0xff4a3d),
    scale: 0.42,
    real: Some(Make::Coleco),
    ..LYING
};
pub(super) const INTV: Machine = Machine {
    size: [270.0, 54.0, 172.0],
    corners: [4.0; 4],
    color: 0x2b2320,
    trim: 0x120d0b,
    blocks: &[block(Top, [0.0, 0.0, 0.0], [270.0, 54.0, 172.0], [4.0; 4], 0x2b2320).edge(1.8)],
    slot: [0.0, -34.0],
    parts: &[
        // Panels in gold, at the back and along the front.
        knob(Top, [0.0, -70.0, 258.0, 26.0], 1.2, 1.5, 0xd2b68c).of(Matter::Metal),
        knob(Top, [0.0, 70.0, 258.0, 24.0], 1.2, 1.5, 0xd2b68c).of(Matter::Metal),
        // Both controllers in their bays.
        dent(Top, [-83.0, 22.0, 98.0, 62.0], 3.0, 0x1d1714),
        dent(Top, [83.0, 22.0, 98.0, 62.0], 3.0, 0x1d1714),
        knob(Top, [-83.0, 22.0, 92.0, 48.0], 4.0, 3.0, 0x332a26),
        knob(Top, [83.0, 22.0, 92.0, 48.0], 4.0, 3.0, 0x332a26),
        dot(Top, [-54.0, 22.0], 30.0, 2.4, 0xe0c79d).of(Matter::Metal),
        dot(Top, [112.0, 22.0], 30.0, 2.4, 0xe0c79d).of(Matter::Metal),
        flat(Top, [-101.0, 22.0, 48.0, 40.0], 1.0, 0xc9ad84),
        flat(Top, [65.0, 22.0, 48.0, 40.0], 1.0, 0xc9ad84),
        many(knob(Top, [-101.0, 22.0, 46.0, 38.0], 1.4, 1.0, 0x453a34), 4, 3),
        many(knob(Top, [65.0, 22.0, 46.0, 38.0], 1.4, 1.0, 0x453a34), 4, 3),
        knob(Top, [0.0, 22.0, 56.0, 58.0], 0.8, 1.0, 0x2b2320).is(Kind::Ribbed),
        flat(Top, [92.0, 70.0, 50.0, 12.0], 1.5, 0x1d1714),
        knob(Top, [80.0, 70.0, 16.0, 9.0], 3.0, 1.5, 0x3d332e),
        knob(Top, [105.0, 70.0, 16.0, 9.0], 3.0, 1.5, 0x3d332e),
        // Wood along its front.
        knob(Front, [0.0, 4.0, 262.0, 32.0], 1.6, 1.0, 0x7c4b2c).of(Matter::Wood),
    ],
    lamp: (Top, [60.0, 70.0, 7.0, 4.0], 0xff4a3d),
    scale: 0.42,
    real: Some(Make::Intv),
    ..LYING
};
pub(super) const ODYSSEY: Machine = Machine {
    size: [260.0, 46.0, 184.0],
    corners: [6.0; 4],
    color: 0xa9abad,
    trim: 0x0a0a0c,
    blocks: &[
        block(Top, [0.0, 14.0, 0.0], [260.0, 18.0, 184.0], [6.0; 4], 0x161618),
        block(Top, [0.0, -9.0, 0.0], [258.0, 28.0, 182.0], [6.0; 4], 0xb1b3b5)
            .slope(-9.0)
            .taper(3.0),
    ],
    slot: [0.0, -58.0],
    parts: &[
        // The black field around the slot, and the keyboard without a single key that moves.
        flat(Top, [0.0, -58.0, 236.0, 46.0], 8.0, 0xdfe0e1),
        flat(Top, [0.0, -58.0, 234.0, 44.0], 7.0, 0x151517),
        flat(Top, [0.0, 30.0, 236.0, 102.0], 6.0, 0xdfe0e1),
        flat(Top, [0.0, 30.0, 234.0, 100.0], 5.0, 0x151517),
        Part {
            high: 0.6,
            ..keys(
                [0.0, 30.0, 222.0, 88.0],
                0x26272a,
                0x7e2320,
                &[
                    "1 2 3 4 5 6 7 8 9 0",
                    "+ - x / = Y N *4 *4 *4",
                    ".1 Q W E R T Y U I O .1 P",
                    ".2 A S D F G H J K L .2",
                    ".3 Z X C V B N M =8",
                ],
            )
        },
        knob(Top, [101.0, -58.0, 14.0, 14.0], 3.6, 2.0, 0xc92b22),
        text(Top, [101.0, -44.0], 3.6, 0xc7c9cc, "POWER"),
        dent(Top, [-101.0, -58.0, 26.0, 26.0], 3.0, 0x232326),
        text(Top, [0.0, -31.0], 4.6, 0x4a4c50, "COMPUTER VIDEO GAME SYSTEM"),
    ],
    lamp: (Top, [101.0, -73.0, 9.0, 3.6], 0xff5a2b),
    scale: 0.42,
    real: Some(Make::Odyssey),
    ..LYING
};

pub(super) const PC_ENGINE: Machine = Machine {
    way: Way::Front { door: false, spin: true },
    size: [168.0, 48.0, 168.0],
    corners: [5.0; 4],
    lies: true,
    color: 0xf0eee8,
    trim: 0xd4d1c8,
    blocks: &[
        block(Top, [0.0, 10.0, 0.0], [168.0, 28.0, 168.0], [5.0; 4], 0xf0eee8).seam(),
        block(Top, [0.0, -14.0, -1.0], [166.0, 20.0, 165.0], [5.0; 4], 0xf3f1ec).taper(2.4),
    ],
    slot: [0.0, 0.0],
    parts: &[
        // Where the card slides in, between two shoulders.
        dent(Top, [0.0, 44.0, 78.0, 70.0], 3.0, 0xe2dfd6),
        flat(Top, [0.0, 66.0, 44.0, 26.0], 12.0, 0xd9d6cc),
        flat(Top, [0.0, 2.0, 82.0, 7.0], 1.0, 0x17181a),
        many(flat(Top, [0.0, 2.0, 70.0, 3.0], 0.0, 0xb08a3c), 20, 1),
        // The green switch that also holds the card.
        dent(Top, [-62.0, 64.0, 30.0, 18.0], 1.5, 0xcfccc2),
        knob(Top, [-56.0, 64.0, 15.0, 15.0], 4.0, 1.5, 0x1f9d55),
        many(flat(Top, [-56.0, 64.0, 9.0, 9.0], 0.0, 0x177a41), 1, 3),
        text(Top, [-62.0, 48.0], 4.0, 0x8c8a83, "POWER"),
        many(flat(Top, [-62.0, 14.0, 34.0, 34.0], 0.5, 0xc8c5bb), 1, 8),
        many(flat(Top, [62.0, 14.0, 34.0, 34.0], 0.5, 0xc8c5bb), 1, 8),
        many(flat(Top, [0.0, -60.0, 130.0, 14.0], 0.5, 0xc8c5bb), 1, 3),
        ports([60.0, 10.0, 26.0, 19.0], 9.5, 0x2c2e33, 1),
    ],
    lamp: (Top, [-42.0, 64.0, 5.0, 5.0], 0xff4a3d),
    scale: 0.5,
    out: 0.3,
    real: Some(Make::PcEngine),
    ..STANDING
};
pub(super) const SUPERGRAFX: Machine = Machine {
    size: [252.0, 66.0, 178.0],
    corners: [16.0; 4],
    color: 0x4c505a,
    trim: 0x24262b,
    blocks: &[
        block(Top, [0.0, 13.0, 0.0], [252.0, 40.0, 178.0], [18.0; 4], 0x3b3e46).seam(),
        // An engine: a block with cylinders on both sides.
        block(Top, [0.0, -12.0, -6.0], [150.0, 42.0, 160.0], [12.0; 4], 0x565a65)
            .taper(9.0)
            .edge(5.0),
        block(Top, [-98.0, -9.0, -6.0], [44.0, 28.0, 144.0], [9.0; 4], 0x4a4e58).taper(6.0),
        block(Top, [98.0, -9.0, -6.0], [44.0, 28.0, 144.0], [9.0; 4], 0x4a4e58).taper(6.0),
    ],
    slot: [0.0, 14.0],
    parts: &[
        knob(Top, [-98.0, -6.0, 30.0, 126.0], 3.0, 3.0, 0x3b3e46).is(Kind::Ribbed),
        knob(Top, [98.0, -6.0, 30.0, 126.0], 3.0, 3.0, 0x3b3e46).is(Kind::Ribbed),
        knob(Top, [0.0, -30.0, 118.0, 88.0], 2.6, 10.0, 0x40434c),
        many(flat(Top, [0.0, -36.0, 92.0, 56.0], 1.0, 0x17181b), 1, 7),
        dent(Top, [0.0, 42.0, 86.0, 44.0], 4.0, 0x3b3e46),
        many(flat(Top, [0.0, 42.0, 60.0, 4.0], 0.0, 0xb08a3c), 16, 1),
        ports([-98.0, 14.0, 28.0, 20.0], 10.0, 0x24262b, 1),
        knob(Front, [98.0, 14.0, 24.0, 11.0], 4.0, 2.0, 0x1f9d55),
        text(Front, [98.0, 26.0], 3.8, 0xb9bcc4, "POWER"),
        flat(Front, [0.0, 27.0, 130.0, 1.4], 0.0, 0x7dbf6a),
    ],
    lamp: (Front, [78.0, 14.0, 7.0, 5.0], 0x7dff6a),
    real: Some(Make::SuperGrafx),
    ..PC_ENGINE
};

pub(super) const PS1: Machine = Machine {
    way: Way::Lid,
    size: [246.0, 56.0, 176.0],
    corners: [4.0; 4],
    color: 0xa5a2a4,
    trim: 0xaca9ab,
    blocks: &[
        block(Top, [0.0, 8.0, 0.0], [246.0, 40.0, 176.0], [4.0; 4], 0x9f9c9e).edge(1.8),
        block(Top, [0.0, -19.0, -1.0], [170.0, 18.0, 172.0], [3.0; 4], 0xaaa7a9).edge(1.8),
        // Shoulders on both sides, with a groove along the middle.
        block(Top, [-105.0, -17.0, 0.0], [34.0, 18.0, 174.0], [3.0; 4], 0xa5a2a4).edge(1.8),
        block(Top, [105.0, -17.0, 0.0], [34.0, 18.0, 174.0], [3.0; 4], 0xa5a2a4).edge(1.8),
    ],
    slot: [0.0, -8.0],
    lid: [150.0, 150.0, 75.0],
    parts: &[
        many(flat(Top, [-116.0, -10.0, 8.0, 120.0], 0.5, 0x7d7a7c), 1, 20),
        many(flat(Top, [116.0, -10.0, 8.0, 120.0], 0.5, 0x7d7a7c), 1, 20),
        dot(Top, [-103.0, 58.0], 26.0, 3.0, 0xb3b0b2),
        dot(Top, [103.0, 58.0], 26.0, 3.0, 0xb3b0b2),
        dot(Top, [-103.0, 26.0], 15.0, 3.0, 0xb3b0b2),
        text(Top, [-103.0, 58.0], 4.4, 0x2f8f6b, "POWER"),
        text(Top, [103.0, 58.0], 4.4, 0x3a62b0, "OPEN"),
        text(Top, [-103.0, 14.0], 3.8, 0x5f5c5e, "RESET"),
        // Above each controller goes a memory card.
        dent(Front, [-40.0, 1.0, 58.0, 8.0], 1.5, 0x5a5759),
        dent(Front, [40.0, 1.0, 58.0, 8.0], 1.5, 0x5a5759),
        ports([0.0, 14.0, 160.0, 13.0], 4.0, 0x67646a, 2),
        text(Front, [-76.0, 14.0], 5.0, 0x4d4a4c, "1"),
        text(Front, [76.0, 14.0], 5.0, 0x4d4a4c, "2"),
        many(flat(Front, [-105.0, 12.0, 30.0, 16.0], 0.5, 0x5f5c5e), 1, 4),
        many(flat(Front, [105.0, 12.0, 30.0, 16.0], 0.5, 0x5f5c5e), 1, 4),
    ],
    cover: &[
        flat(Top, [0.0, 0.0, 138.0, 138.0], 69.0, 0x969395),
        flat(Top, [0.0, 0.0, 136.4, 136.4], 68.2, 0xb0adaf),
    ],
    lamp: (Top, [-103.0, 38.0, 6.0, 3.0], 0x7dff6a),
    scale: 0.56,
    out: 0.0,
    real: Some(Make::Ps1),
    ..LYING
};
pub(super) const SATURN: Machine = Machine {
    size: [248.0, 60.0, 184.0],
    corners: [12.0; 4],
    color: 0x1c1d20,
    trim: 0x232428,
    blocks: &[
        block(Top, [0.0, 16.0, 0.0], [248.0, 28.0, 184.0], [12.0; 4], 0x141517).seam(),
        block(Top, [0.0, -12.0, -1.0], [242.0, 36.0, 178.0], [12.0; 4], 0x1e1f23)
            .taper(6.0)
            .edge(4.0),
    ],
    slot: [0.0, -14.0],
    lid: [176.0, 140.0, 46.0],
    parts: &[
        knob(Top, [0.0, 70.0, 66.0, 12.0], 3.0, 4.0, 0x2a2b30),
        dot(Top, [-88.0, 66.5], 18.0, 3.0, 0x2a2b30),
        dot(Top, [88.0, 66.5], 18.0, 3.0, 0x2a2b30),
        text(Top, [0.0, 70.0], 4.4, 0xa8abb2, "OPEN"),
        text(Top, [-88.0, 80.0], 3.8, 0xa8abb2, "POWER"),
        text(Top, [88.0, 80.0], 3.8, 0xa8abb2, "RESET"),
        many(flat(Top, [-104.0, -14.0, 14.0, 76.0], 0.5, 0x08090a), 1, 11),
        many(flat(Top, [104.0, -14.0, 14.0, 76.0], 0.5, 0x08090a), 1, 11),
        ports([-52.0, 16.0, 44.0, 13.0], 2.0, 0x2c2e33, 1),
        ports([52.0, 16.0, 44.0, 13.0], 2.0, 0x2c2e33, 1),
    ],
    cover: &[
        // The oval ridge with a window along it.
        knob(Top, [0.0, -8.0, 142.0, 34.0], 2.4, 17.0, 0x2a2b30).edge(4.0),
        knob(Top, [0.0, -8.0, 96.0, 13.0], 1.4, 6.5, 0x0a0a0c).of(Matter::Glass),
        flat(Top, [0.0, 40.0, 120.0, 1.2], 0.0, 0x111214),
    ],
    lamp: (Top, [-66.0, 64.0, 7.0, 5.0], 0x7dff6a),
    real: Some(Make::Saturn),
    ..PS1
};
pub(super) const DREAMCAST: Machine = Machine {
    size: [196.0, 74.0, 188.0],
    corners: [8.0, 8.0, 12.0, 12.0],
    color: 0xe8e9ea,
    trim: 0xf1f2f3,
    blocks: &[
        block(Top, [0.0, 18.0, 0.0], [196.0, 36.0, 188.0], [8.0, 8.0, 12.0, 12.0], 0xe3e4e6).seam(),
        block(Top, [0.0, -14.0, -2.0], [192.0, 46.0, 182.0], [8.0, 8.0, 12.0, 12.0], 0xebeced)
            .taper(7.0)
            .edge(3.4),
    ],
    slot: [0.0, -14.0],
    lid: [152.0, 144.0, 70.0],
    parts: &[
        dot(Top, [-68.0, 68.5], 18.0, 3.0, 0xdcdee1),
        dot(Top, [68.0, 68.5], 18.0, 3.0, 0xdcdee1),
        text(Top, [-68.0, 81.0], 3.8, 0x9a9da3, "POWER"),
        text(Top, [68.0, 81.0], 3.8, 0x9a9da3, "OPEN"),
        // Grooves from the lid to its corners.
        flat(Top, [-84.0, -60.0, 1.2, 46.0], 0.0, 0xc4c7cc),
        flat(Top, [84.0, -60.0, 1.2, 46.0], 0.0, 0xc4c7cc),
        ports([0.0, 18.0, 160.0, 21.0], 7.0, 0xd3d6da, 4),
        many(flat(Front, [-88.0, 18.0, 8.0, 22.0], 0.5, 0x94989f), 1, 5),
        many(flat(Front, [88.0, 18.0, 8.0, 22.0], 0.5, 0x94989f), 1, 5),
    ],
    cover: &[
        flat(Top, [0.0, 0.0, 128.0, 128.0], 64.0, 0xd5d7db),
        flat(Top, [0.0, 0.0, 126.2, 126.2], 63.1, 0xf1f2f3),
        knob(Top, [0.0, 54.0, 30.0, 16.0], 1.8, 2.0, 0xc9ccd1).cut([-9.0, -9.0, 2.0, 2.0]),
    ],
    lamp: (Top, [0.0, 73.0, 20.0, 7.0], 0xff8a2b),
    real: Some(Make::Dreamcast),
    ..PS1
};
pub(super) const CUBE: Machine = Machine {
    size: [158.0, 114.0, 166.0],
    corners: [4.0; 4],
    color: 0x4b428f,
    trim: 0x544b9b,
    blocks: &[
        block(Top, [0.0, 6.0, 0.0], [158.0, 102.0, 166.0], [4.0; 4], 0x4b428f).edge(2.0),
        block(Top, [0.0, -50.0, -2.0], [152.0, 14.0, 158.0], [4.0; 4], 0x5148a0).taper(2.0),
        // The handle at its back.
        block(Front, [0.0, 0.0, -80.0], [104.0, 26.0, 12.0], [6.0; 4], 0x39326f),
    ],
    slot: [0.0, -8.0],
    lid: [122.0, 122.0, 14.0],
    parts: &[
        // The silver plate with its sockets.
        knob(Front, [0.0, 20.0, 142.0, 66.0], 1.6, 4.0, 0xb9bac6),
        ports([0.0, 6.0, 134.0, 24.0], 12.0, 0x26242f, 4),
        dent(Front, [-34.0, 38.0, 54.0, 15.0], 2.0, 0x8e8f9c),
        dent(Front, [34.0, 38.0, 54.0, 15.0], 2.0, 0x8e8f9c),
        text(Front, [-34.0, 38.0], 5.0, 0x55566a, "SLOT A"),
        text(Front, [34.0, 38.0], 5.0, 0x55566a, "SLOT B"),
        dot(Top, [-58.0, 66.0], 13.0, 4.0, 0xd7d8df),
        dot(Top, [58.0, 66.0], 13.0, 4.0, 0xd7d8df),
        dot(Top, [40.0, 66.0], 9.0, 4.0, 0xd7d8df),
        text(Top, [-34.0, 66.0], 4.0, 0xaaa5d4, "OPEN"),
        text(Top, [16.0, 66.0], 4.0, 0xaaa5d4, "RESET"),
        many(flat(Front, [0.0, -26.0, 110.0, 3.0], 0.5, 0x2f295e), 18, 1),
    ],
    cover: &[
        flat(Top, [0.0, 0.0, 100.0, 100.0], 50.0, 0x3d3578),
        flat(Top, [0.0, 0.0, 98.0, 98.0], 49.0, 0x5a50a4),
        dot(Top, [0.0, 0.0], 70.0, 1.8, 0x0c0c10).of(Matter::Gloss),
    ],
    lamp: (Top, [0.0, 72.0, 8.0, 4.0], 0xffa03a),
    scale: 0.46,
    yaw: -22.0,
    real: Some(Make::GameCube),
    ..PS1
};
/// The drive and the console sit side by side in a case with a handle.
pub(super) const CD_ROM2: Machine = Machine {
    size: [270.0, 54.0, 168.0],
    corners: [7.0; 4],
    color: 0xeceae3,
    trim: 0xf3f1ec,
    blocks: &[
        block(Top, [0.0, 14.0, 0.0], [270.0, 26.0, 168.0], [7.0; 4], 0xdedbd2).seam(),
        block(Top, [-68.0, -10.0, 0.0], [130.0, 32.0, 164.0], [5.0; 4], 0xf0eee8).taper(2.0),
        block(Top, [66.0, -13.0, 0.0], [134.0, 28.0, 164.0], [5.0; 4], 0xeceae3).taper(2.0),
    ],
    slot: [66.0, -10.0],
    lid: [124.0, 124.0, 16.0],
    parts: &[
        // The console, as it is by itself.
        dent(Top, [-68.0, 42.0, 66.0, 62.0], 3.0, 0xe2dfd6),
        flat(Top, [-68.0, 60.0, 38.0, 24.0], 11.0, 0xd9d6cc),
        flat(Top, [-68.0, 6.0, 72.0, 7.0], 1.0, 0x17181a),
        many(flat(Top, [-68.0, 6.0, 62.0, 3.0], 0.0, 0xb08a3c), 18, 1),
        knob(Top, [-116.0, 60.0, 13.0, 15.0], 4.0, 1.5, 0x1f9d55),
        many(flat(Top, [-68.0, -50.0, 100.0, 40.0], 0.5, 0xc8c5bb), 1, 6),
        flat(Top, [66.0, 66.0, 118.0, 22.0], 2.0, 0x3a3c41),
        many(knob(Top, [40.0, 66.0, 58.0, 9.0], 2.4, 1.5, 0xc9c6bc), 3, 1),
        text(Top, [90.0, 66.0], 4.4, 0xc9c6bc, "READY"),
        ports([-108.0, 14.0, 26.0, 17.0], 8.5, 0x2c2e33, 1),
        knob(Front, [0.0, 12.0, 92.0, 11.0], 8.0, 5.5, 0xc9c6bc),
    ],
    cover: &[
        flat(Top, [0.0, 0.0, 104.0, 104.0], 52.0, 0xd5d2c8),
        flat(Top, [0.0, 0.0, 102.4, 102.4], 51.2, 0xf3f1ec),
        knob(Top, [0.0, 0.0, 60.0, 12.0], 1.8, 6.0, 0x141517).of(Matter::Glass),
    ],
    lamp: (Top, [114.0, 66.0, 9.0, 4.0], 0xff4a3d),
    scale: 0.5,
    real: Some(Make::PcEngineCd),
    ..PS1
};
/// It stands like a computer, with the lid on its top.
pub(super) const PC_FX: Machine = Machine {
    size: [138.0, 172.0, 150.0],
    corners: [4.0; 4],
    color: 0xdcdad2,
    trim: 0xe6e4dd,
    blocks: &[
        block(Top, [0.0, 4.0, -3.0], [134.0, 164.0, 144.0], [4.0; 4], 0xd6d4cc),
        block(Top, [0.0, -72.0, -1.0], [138.0, 28.0, 148.0], [5.0; 4], 0xe0ded7),
        // Pillars on both sides of its front.
        block(Front, [-46.0, 8.0, 60.0], [44.0, 156.0, 30.0], [4.0; 4], 0xe0ded7),
        block(Front, [46.0, 8.0, 60.0], [44.0, 156.0, 30.0], [4.0; 4], 0xe0ded7),
    ],
    slot: [0.0, -4.0],
    lid: [122.0, 122.0, 20.0],
    parts: &[
        dent(Front, [0.0, -32.0, 34.0, 60.0], 2.0, 0xc4c2ba),
        knob(Front, [0.0, -44.0, 20.0, 20.0], 2.0, 3.0, 0x494b52),
        many(flat(Front, [0.0, 16.0, 28.0, 30.0], 1.0, 0x7d7b74), 7, 6),
        ports([0.0, 56.0, 38.0, 24.0], 3.0, 0x7b7d84, 1),
        many(flat(Front, [-46.0, 14.0, 30.0, 96.0], 0.5, 0xa09e96), 1, 12),
        many(flat(Front, [46.0, 14.0, 30.0, 96.0], 0.5, 0xa09e96), 1, 12),
        knob(Front, [-46.0, -48.0, 22.0, 10.0], 3.0, 2.0, 0xb7b5ad),
        text(Front, [-46.0, -62.0], 4.0, 0x7b7a74, "POWER"),
    ],
    cover: &[
        many(flat(Top, [0.0, -36.0, 90.0, 24.0], 0.5, 0xb9b7af), 1, 5),
        flat(Top, [0.0, 0.0, 1.2, 116.0], 0.0, 0xb9b7af),
        flat(Top, [0.0, 34.0, 60.0, 12.0], 6.0, 0xcfcdc5),
    ],
    lamp: (Front, [0.0, -22.0, 8.0, 4.0], 0x7dff6a),
    scale: 0.46,
    yaw: -20.0,
    real: Some(Make::PcFx),
    ..PS1
};

pub(super) const PS2: Machine = Machine {
    size: [264.0, 72.0, 168.0],
    corners: [2.0; 4],
    color: 0x131418,
    trim: 0x101114,
    blocks: &[
        // A narrow box in front of a wide one with fins.
        block(Front, [0.0, 18.0, -3.0], [264.0, 36.0, 160.0], [1.6; 4], 0x0e0f12),
        block(Front, [0.0, -18.0, 0.0], [258.0, 36.0, 168.0], [2.0; 4], 0x16171b),
    ],
    slot: [34.0, -20.0],
    parts: &[
        knob(Front, [0.0, 19.0, 256.0, 30.0], 0.6, 0.5, 0x0f1013).is(Kind::Ribbed),
        // Memory cards above, and controllers below.
        dent(Front, [-106.0, -27.0, 32.0, 6.0], 1.0, 0x222429),
        dent(Front, [-70.0, -27.0, 32.0, 6.0], 1.0, 0x222429),
        ports([-88.0, -13.0, 76.0, 12.0], 4.0, 0x2a2c32, 2),
        many(flat(Front, [96.0, -3.0, 26.0, 5.0], 1.0, 0x050506), 2, 1),
        many(flat(Top, [0.0, 0.0, 244.0, 156.0], 0.0, 0x0a0b0d), 30, 1),
        knob(Front, [121.0, -27.0, 9.0, 9.0], 2.4, 4.5, 0x2a2c32),
        text(Front, [104.0, -8.0], 3.4, 0x6f737c, "USB"),
    ],
    lamp: (Front, [121.0, -11.0, 6.0, 6.0], 0x4aa3ff),
    real: Some(Make::Ps2),
    ..STANDING
};
pub(super) const PS3: Machine = Machine {
    way: Way::Front { door: false, spin: false },
    size: [266.0, 80.0, 180.0],
    corners: [30.0, 30.0, 6.0, 6.0],
    color: 0x0b0b0e,
    trim: 0x060608,
    blocks: &[
        block(Front, [0.0, 16.0, -4.0], [262.0, 48.0, 170.0], [3.0, 3.0, 8.0, 8.0], 0x0e0f11),
        // The round lid, like the one of a piano.
        block(Front, [0.0, -14.0, 0.0], [266.0, 52.0, 180.0], [30.0, 30.0, 4.0, 4.0], 0x08080a)
            .of(Matter::Gloss)
            .edge(3.0),
    ],
    slot: [24.0, -8.0],
    parts: &[
        // The silver edge below it.
        knob(Front, [24.0, 8.0, 208.0, 5.0], 1.4, 1.0, 0xc7cad0).of(Matter::Metal),
        knob(Front, [-104.0, -8.0, 40.0, 26.0], 1.4, 2.0, 0x0f1013).of(Matter::Gloss),
        many(flat(Front, [-80.0, 26.0, 50.0, 6.0], 1.0, 0x030304), 4, 1),
        many(flat(Front, [40.0, 26.0, 60.0, 8.0], 1.0, 0x1c1d21), 3, 1),
        dot(Front, [98.0, 26.0], 9.0, 1.4, 0xc7cad0).of(Matter::Metal),
        dot(Front, [114.0, 26.0], 9.0, 1.4, 0xc7cad0).of(Matter::Metal),
        flat(Front, [0.0, 13.0, 256.0, 0.8], 0.0, 0x26272b),
    ],
    lamp: (Front, [80.0, 26.0, 7.0, 4.0], 0x4aa3ff),
    scale: 0.58,
    real: Some(Make::Ps3),
    ..STANDING
};
pub(super) const XBOX: Machine = Machine {
    size: [256.0, 84.0, 184.0],
    corners: [4.0; 4],
    color: 0x17181a,
    trim: 0x1c1d20,
    blocks: &[block(Top, [0.0; 3], [256.0, 84.0, 184.0], [4.0; 4], 0x151618).edge(2.4)],
    slot: [0.0, -18.0],
    parts: &[
        knob(Top, [0.0, 0.0, 248.0, 170.0], 1.4, 2.0, 0x131416).is(Kind::Ribbed),
        // The large cross on its top.
        knob(Top, [0.0, 0.0, 236.0, 42.0], 5.0, 3.0, 0x1e1f23).taper(3.0).turn(36.0),
        knob(Top, [0.0, 0.0, 236.0, 42.0], 5.0, 3.0, 0x1e1f23).taper(3.0).turn(-36.0),
        dot(Top, [0.0, 0.0], 72.0, 7.0, 0x24262a),
        dot(Top, [0.0, 0.0], 54.0, 3.0, 0x57a02c).of(Matter::Gloss).edge(8.0),
        knob(Front, [0.0, 10.0, 34.0, 32.0], 1.4, 2.0, 0x1e1f23),
        dot(Front, [0.0, 5.0], 10.0, 2.4, 0xaeb2b9).of(Matter::Metal),
        dot(Front, [0.0, 20.0], 7.0, 2.0, 0xaeb2b9).of(Matter::Metal),
        ports([-70.0, 14.0, 90.0, 18.0], 8.0, 0x24262a, 2),
        ports([70.0, 14.0, 90.0, 18.0], 8.0, 0x24262a, 2),
        flat(Front, [0.0, 34.0, 246.0, 1.4], 0.0, 0x08090a),
    ],
    lamp: (Front, [0.0, 12.0, 5.0, 2.4], 0x9dff4a),
    real: Some(Make::Xbox),
    ..STANDING
};
pub(super) const X360: Machine = Machine {
    size: [258.0, 74.0, 182.0],
    corners: [9.0; 4],
    color: 0xe9e9e5,
    trim: 0xd9dad8,
    blocks: &[
        block(Front, [0.0, 0.0, -5.0], [250.0, 68.0, 172.0], [9.0; 4], 0xe9e9e5).edge(3.0),
        // The front is a little wider than the rest.
        block(Front, [0.0, 0.0, 82.0], [258.0, 74.0, 18.0], [10.0; 4], 0xeeeeea).edge(4.0),
    ],
    slot: [-26.0, -12.0],
    parts: &[
        flat(Front, [-26.0, 14.0, 170.0, 1.2], 0.0, 0xc4c5c2),
        knob(Front, [-88.0, 22.0, 46.0, 11.0], 0.8, 3.0, 0xdedfdc),
        knob(Front, [-30.0, 22.0, 46.0, 11.0], 0.8, 3.0, 0xdedfdc),
        flat(Front, [22.0, 22.0, 16.0, 7.0], 3.0, 0x1c1d20),
        dot(Front, [94.0, 0.0], 40.0, 1.4, 0xc9cac8).of(Matter::Metal),
        dot(Front, [94.0, 0.0], 24.0, 1.6, 0xf1f1ee),
        many(flat(Top, [-92.0, 0.0, 40.0, 130.0], 1.0, 0xa9aaa7), 5, 16),
        many(flat(Top, [92.0, 0.0, 40.0, 130.0], 1.0, 0xa9aaa7), 5, 16),
        flat(Top, [66.0, 0.0, 1.2, 160.0], 0.0, 0xc4c5c2),
    ],
    lamp: (Front, [94.0, -16.0, 9.0, 3.0], 0x8dff4a),
    real: Some(Make::X360),
    ..STANDING
};
pub(super) const SEGA_CD: Machine = Machine {
    size: [258.0, 92.0, 180.0],
    corners: [5.0; 4],
    color: 0x17181a,
    trim: 0x101113,
    blocks: &[
        block(Top, [0.0, 22.0, 0.0], [258.0, 48.0, 180.0], [5.0, 5.0, 12.0, 12.0], 0x141517)
            .edge(3.0),
        // The console on top of the drive.
        block(Top, [0.0, -18.0, -4.0], [250.0, 32.0, 168.0], [5.0, 5.0, 8.0, 8.0], 0x191a1d).seam(),
        block(Top, [0.0, -38.0, -4.0], [244.0, 16.0, 160.0], [4.0; 4], 0x1c1d20).taper(4.0),
    ],
    slot: [-26.0, 18.0],
    scale: 0.56,
    parts: &[
        dot(Top, [30.0, -8.0], 138.0, 2.4, 0x222327),
        dot(Top, [30.0, -8.0], 126.0, 1.2, 0x0a0a0c).of(Matter::Gloss),
        flat(Top, [30.0, -28.0, 96.0, 14.0], 2.0, 0x030304),
        text(Top, [30.0, 14.0], 10.0, 0xc7ab62, "16-BIT"),
        flat(Top, [30.0, 38.0, 54.0, 9.0], 4.5, 0x8c1b45),
        dent(Top, [-98.0, 38.0, 13.0, 44.0], 2.0, 0x121315),
        knob(Top, [-98.0, 30.0, 11.0, 11.0], 5.0, 2.0, 0x3b3d42),
        knob(Top, [-68.0, 30.0, 16.0, 14.0], 4.0, 1.5, 0x3b3d42),
        knob(Top, [-68.0, 54.0, 28.0, 12.0], 3.0, 1.5, 0xc8cbd0),
        many(flat(Top, [-84.0, -44.0, 50.0, 60.0], 0.5, 0x060607), 1, 8),
        ports([48.0, -18.0, 100.0, 14.0], 3.0, 0x2c2e33, 2),
        knob(Front, [98.0, 20.0, 48.0, 22.0], 0.8, 3.0, 0x222327),
        text(Front, [98.0, 15.0], 4.0, 0x9a9da4, "READY"),
    ],
    lamp: (Front, [98.0, 25.0, 12.0, 4.0], 0xff4a3d),
    real: Some(Make::SegaCd),
    ..STANDING
};
pub(super) const THREE_DO: Machine = Machine {
    size: [240.0, 74.0, 182.0],
    corners: [16.0; 4],
    color: 0x222326,
    trim: 0x1a1b1e,
    blocks: &[
        block(Top, [0.0, 12.0, 1.5], [216.0, 40.0, 177.0], [6.0; 4], 0x1c1d20),
        // Four ribbed pillars, and a plate that lies on them.
        block(Top, [-98.0, 6.0, 66.0], [44.0, 62.0, 50.0], [12.0; 4], 0x1a1b1e),
        block(Top, [98.0, 6.0, 66.0], [44.0, 62.0, 50.0], [12.0; 4], 0x1a1b1e),
        block(Top, [-98.0, 6.0, -66.0], [44.0, 62.0, 50.0], [12.0; 4], 0x1a1b1e),
        block(Top, [98.0, 6.0, -66.0], [44.0, 62.0, 50.0], [12.0; 4], 0x1a1b1e),
        block(Top, [0.0, -24.0, 0.0], [232.0, 26.0, 174.0], [18.0; 4], 0x26272b)
            .taper(5.0)
            .edge(4.0),
    ],
    slot: [0.0, 4.0],
    scale: 0.56,
    parts: &[
        flat(Top, [0.0, 0.0, 200.0, 144.0], 10.0, 0x17181a),
        flat(Top, [0.0, 0.0, 198.6, 142.6], 9.4, 0x27282c),
        knob(Front, [-98.0, 10.0, 34.0, 44.0], 0.6, 1.0, 0x1a1b1e).is(Kind::Finned),
        knob(Front, [98.0, 10.0, 34.0, 44.0], 0.6, 1.0, 0x1a1b1e).is(Kind::Finned),
        knob(Front, [-98.0, -18.0, 22.0, 6.0], 2.4, 2.0, 0xa58b6d).of(Matter::Metal),
        knob(Front, [98.0, -18.0, 22.0, 6.0], 2.4, 2.0, 0xa58b6d).of(Matter::Metal),
        ports([0.0, 25.0, 60.0, 10.0], 2.0, 0x34353a, 1),
        text(Front, [-54.0, 25.0], 4.0, 0x8b8e95, "POWER"),
        text(Front, [54.0, 25.0], 4.0, 0x8b8e95, "OPEN"),
    ],
    lamp: (Front, [-34.0, 25.0, 6.0, 4.0], 0xff4a3d),
    real: Some(Make::ThreeDo),
    ..STANDING
};
pub(super) const CDI: Machine = Machine {
    size: [274.0, 72.0, 178.0],
    corners: [2.0; 4],
    color: 0x4a4b4e,
    trim: 0x3f4043,
    blocks: &[
        block(Front, [0.0, 0.0, -6.0], [274.0, 72.0, 166.0], [2.0; 4], 0x505154).edge(1.4),
        block(Front, [0.0, 0.0, 80.0], [272.0, 70.0, 18.0], [2.0; 4], 0x46474a).edge(1.6),
    ],
    slot: [-66.0, -14.0],
    scale: 0.54,
    parts: &[
        // The dark window with the time, and the keys beside it.
        knob(Front, [58.0, -14.0, 92.0, 26.0], 1.4, 1.0, 0x07090a).of(Matter::Glass),
        knob(Front, [114.0, -14.0, 14.0, 24.0], 2.0, 1.0, 0x55565a),
        knob(Front, [129.0, -14.0, 13.0, 24.0], 2.0, 1.0, 0x55565a),
        flat(Front, [0.0, 5.0, 268.0, 1.4], 0.0, 0x232426),
        dot(Front, [-116.0, 21.0], 10.0, 3.0, 0x2a2b2e),
        dot(Front, [-92.0, 21.0], 7.0, 0.8, 0x18191b),
        dot(Front, [-76.0, 21.0], 9.0, 3.0, 0x2a2b2e),
        text(Front, [-116.0, 11.0], 3.6, 0xb4b6ba, "POWER"),
        text(Front, [-76.0, 11.0], 3.6, 0xb4b6ba, "PHONES"),
        text(Front, [122.0, 3.0], 3.4, 0xb4b6ba, "OPEN"),
        ports([-30.0, 22.0, 26.0, 13.0], 6.0, 0x2a2b2e, 1),
        many(knob(Front, [106.0, 22.0, 30.0, 9.0], 2.4, 4.5, 0x2a2b2e), 2, 1),
        many(flat(Top, [0.0, -66.0, 240.0, 14.0], 1.0, 0x1c1d1f), 40, 3),
        many(flat(Top, [104.0, 10.0, 34.0, 90.0], 1.0, 0x1c1d1f), 7, 14),
    ],
    lamp: (Front, [58.0, -14.0, 44.0, 8.0], 0x6affd8),
    real: Some(Make::Cdi),
    ..STANDING
};
pub(super) const WII: Machine = Machine {
    way: Way::Upright,
    size: [54.0, 194.0, 170.0],
    corners: [2.0; 4],
    color: 0xf2f3f4,
    trim: 0x17181b,
    blocks: &[
        // The grey stand it leans in.
        block(Front, [0.0, 82.0, 0.0], [74.0, 30.0, 140.0], [2.0; 4], 0x8b8f95),
        block(Front, [0.0, -8.0, 0.0], [48.0, 178.0, 170.0], [2.4; 4], 0xf4f5f6)
            .of(Matter::Gloss)
            .edge(2.0),
    ],
    slot: [8.0, -22.0],
    parts: &[
        knob(Front, [-14.0, -84.0, 11.0, 7.0], 1.4, 2.0, 0xdde0e3),
        knob(Front, [-14.0, -64.0, 11.0, 5.0], 1.4, 2.0, 0xdde0e3),
        knob(Front, [-14.0, 56.0, 11.0, 7.0], 1.4, 2.0, 0xdde0e3),
        flat(Front, [-14.0, 0.0, 14.0, 64.0], 1.5, 0x9ea3a9),
        flat(Front, [-14.0, 0.0, 12.8, 62.8], 1.0, 0xccd1d6),
        flat(Front, [-14.0, -74.0, 5.0, 2.4], 1.2, 0x4bd06a),
        text(Front, [-14.0, -55.0], 3.0, 0xa9adb3, "RESET"),
        text(Front, [-14.0, 47.0], 3.0, 0xa9adb3, "EJECT"),
        flat(Top, [0.0, -30.0, 30.0, 1.2], 0.0, 0xc9cdd2),
    ],
    lamp: (Front, [8.0, -22.0, 6.0, 128.0], 0x6fd2ff),
    scale: 0.54,
    yaw: -34.0,
    real: Some(Make::Wii),
    ..STANDING
};
pub(super) const WII_U: Machine = Machine {
    way: Way::Front { door: false, spin: false },
    size: [190.0, 54.0, 186.0],
    corners: [9.0; 4],
    color: 0xf1f2f3,
    trim: 0x1a1b1e,
    blocks: &[block(Front, [0.0, 0.0, 0.0], [190.0, 54.0, 186.0], [9.0; 4], 0xf3f4f5)
        .of(Matter::Gloss)
        .edge(4.0)],
    slot: [14.0, -10.0],
    parts: &[
        knob(Front, [14.0, 11.0, 118.0, 15.0], 0.8, 2.0, 0xe2e4e7),
        flat(Front, [14.0, 17.0, 118.0, 0.8], 0.0, 0xb9bdc3),
        knob(Front, [-74.0, -14.0, 14.0, 8.0], 1.6, 3.0, 0xdde0e3),
        knob(Front, [-74.0, 8.0, 14.0, 8.0], 1.6, 3.0, 0xdde0e3),
        text(Front, [-74.0, -4.0], 3.2, 0x9a9ea5, "POWER"),
        text(Front, [-74.0, 18.0], 3.2, 0x9a9ea5, "EJECT"),
        flat(Top, [0.0, 66.0, 180.0, 1.0], 0.0, 0xc9cdd2),
        many(flat(Top, [0.0, -70.0, 130.0, 12.0], 0.5, 0xc2c6cb), 24, 1),
    ],
    lamp: (Front, [-60.0, -14.0, 4.0, 4.0], 0x5fb8ff),
    scale: 0.54,
    yaw: -16.0,
    real: Some(Make::WiiU),
    ..STANDING
};

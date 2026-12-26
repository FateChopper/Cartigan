//! Whatever has a screen of its own: cabinets, handhelds, and what folds open.

use super::*;

pub(super) const ARCADE: Machine = Machine {
    way: Way::Edge { flap: false },
    size: [156.0, 232.0, 100.0],
    corners: [6.0, 6.0, 2.0, 2.0],
    color: 0x1f2a63,
    trim: 0x141a3f,
    blocks: &[
        // Side panels, and what is between them.
        block(Front, [-73.0, 0.0, 0.0], [10.0, 232.0, 100.0], [4.0, 4.0, 1.0, 1.0], 0x2a3780),
        block(Front, [73.0, 0.0, 0.0], [10.0, 232.0, 100.0], [4.0, 4.0, 1.0, 1.0], 0x2a3780),
        block(Front, [0.0, 0.0, -8.0], [140.0, 230.0, 76.0], [2.0; 4], 0x10131f),
        block(Front, [0.0, 82.0, 0.0], [138.0, 66.0, 90.0], [2.0; 4], 0x1b2350),
        block(Front, [0.0, -100.0, 0.0], [138.0, 30.0, 92.0], [2.0; 4], 0x15182a),
    ],
    parts: &[
        // The lit sign at its top.
        knob(Front, [0.0, -100.0, 130.0, 24.0], 1.4, 2.0, 0xf3c04a).of(Matter::Gloss),
        text(Front, [0.0, -100.0], 11.0, 0xb52a24, "INSERT COIN"),
        many(flat(Front, [0.0, -80.0, 100.0, 5.0], 1.0, 0x04050a), 16, 1),
        knob(Front, [0.0, -26.0, 134.0, 94.0], 2.0, 4.0, 0x06070b).of(Matter::Glass),
        // Its controls, on a board of their own.
        knob(Front, [0.0, 38.0, 138.0, 24.0], 26.0, 3.0, 0x20232c),
        flat(Front, [0.0, 38.0, 130.0, 1.0], 0.0, 0xf3c04a),
        dot(Front, [-46.0, 37.0], 13.0, 34.0, 0xd8322a),
        dot(Front, [8.0, 36.0], 12.0, 4.0, 0xe8e9eb),
        dot(Front, [28.0, 36.0], 12.0, 4.0, 0xf3c04a),
        dot(Front, [48.0, 36.0], 12.0, 4.0, 0x3aa3d6),
        dot(Front, [-10.0, 41.0], 8.0, 3.0, 0xe8e9eb),
        // The door for the coins.
        knob(Front, [0.0, 84.0, 60.0, 48.0], 1.6, 2.0, 0x2b2d33).of(Matter::Metal),
        many(knob(Front, [0.0, 76.0, 40.0, 14.0], 2.0, 1.0, 0xc92f22), 2, 1),
        many(flat(Front, [0.0, 76.0, 40.0, 7.0], 0.5, 0x08090b), 6, 1),
        dent(Front, [0.0, 97.0, 34.0, 10.0], 1.5, 0x17181b),
        flat(Front, [-73.0, 40.0, 3.0, 150.0], 0.0, 0xd8322a),
        flat(Front, [73.0, 40.0, 3.0, 150.0], 0.0, 0xd8322a),
    ],
    lamp: (Front, [0.0, -86.0, 110.0, 2.4], 0xfff0b0),
    screen: Some([0.0, -26.0, 118.0, 80.0]),
    scale: 0.42,
    yaw: -16.0,
    ..POCKET
};
pub(super) const NAOMI: Machine = Machine {
    way: Way::Front { door: false, spin: false },
    size: [178.0, 224.0, 108.0],
    corners: [14.0, 14.0, 4.0, 4.0],
    color: 0xe6e8ec,
    trim: 0xaeb2ba,
    blocks: &[
        // The head with the screen on a narrower foot.
        block(Front, [0.0, 58.0, -4.0], [154.0, 108.0, 96.0], [3.0; 4], 0xd3d6dc),
        block(Front, [0.0, -44.0, 0.0], [178.0, 136.0, 108.0], [16.0, 16.0, 10.0, 10.0], 0xeceef1)
            .edge(6.0),
    ],
    slot: [0.0, 76.0],
    parts: &[
        knob(Front, [0.0, -48.0, 156.0, 108.0], 1.6, 9.0, 0x0b0d11).of(Matter::Glass),
        knob(Front, [0.0, 34.0, 172.0, 26.0], 24.0, 5.0, 0xc3c7cf),
        flat(Front, [0.0, 45.0, 166.0, 1.6], 0.0, 0xe8762d),
        dot(Front, [-56.0, 33.0], 13.0, 32.0, 0x2f6fc0),
        dot(Front, [2.0, 34.0], 12.0, 4.0, 0xe8e9eb),
        dot(Front, [22.0, 31.0], 12.0, 4.0, 0xd8322a),
        dot(Front, [42.0, 31.0], 12.0, 4.0, 0xe8a52c),
        dot(Front, [62.0, 34.0], 12.0, 4.0, 0x49a45c),
        many(flat(Front, [0.0, 98.0, 110.0, 8.0], 1.0, 0x8b8f97), 18, 1),
        dot(Front, [-62.0, 62.0], 7.0, 1.4, 0xb9bcc2).of(Matter::Metal),
        dot(Front, [62.0, 62.0], 7.0, 1.4, 0xb9bcc2).of(Matter::Metal),
    ],
    lamp: (Front, [0.0, 14.0, 90.0, 3.0], 0xff8a2b),
    screen: Some([0.0, -48.0, 142.0, 94.0]),
    scale: 0.42,
    yaw: -16.0,
    ..STANDING
};
pub(super) const VECTREX: Machine = Machine {
    way: Way::Side,
    size: [152.0, 210.0, 122.0],
    corners: [6.0; 4],
    color: 0x1c1d1f,
    trim: 0x0c0c0e,
    blocks: &[
        block(Front, [0.0, 0.0, -10.0], [148.0, 208.0, 102.0], [6.0; 4], 0x17181a),
        // A deep frame around the tube.
        block(Front, [0.0, -96.0, 0.0], [152.0, 18.0, 122.0], [5.0, 5.0, 1.0, 1.0], 0x1f2022),
        block(Front, [-68.0, -26.0, 0.0], [16.0, 126.0, 122.0], [1.0; 4], 0x1f2022),
        block(Front, [68.0, -26.0, 0.0], [16.0, 126.0, 122.0], [1.0; 4], 0x1f2022),
        block(Front, [0.0, 40.0, 0.0], [152.0, 12.0, 122.0], [1.0; 4], 0x1f2022),
        // The controller, folded into its foot.
        block(Front, [0.0, 76.0, 4.0], [142.0, 50.0, 110.0], [3.0; 4], 0x232427),
    ],
    slot: [0.0, 40.0],
    parts: &[
        knob(Front, [0.0, -26.0, 119.0, 119.0], 1.0, 14.0, 0x2b2e30).of(Matter::Glass),
        flat(Front, [0.0, 58.0, 134.0, 1.6], 0.0, 0xb9bcc2),
        text(Front, [30.0, 66.0], 4.4, 0xd7d9dc, "VECTOR GRAPHICS"),
        dot(Front, [-46.0, 78.0], 28.0, 1.6, 0x101113),
        knob(Front, [-46.0, 78.0, 9.0, 9.0], 14.0, 4.5, 0xc9ccd1),
        dot(Front, [-6.0, 82.0], 10.0, 3.0, 0x0c0c0e),
        dot(Front, [14.0, 82.0], 10.0, 3.0, 0x0c0c0e),
        dot(Front, [34.0, 82.0], 10.0, 3.0, 0x0c0c0e),
        dot(Front, [54.0, 82.0], 10.0, 3.0, 0x0c0c0e),
        text(Front, [-6.0, 93.0], 3.8, 0xd7d9dc, "1"),
        text(Front, [14.0, 93.0], 3.8, 0xd7d9dc, "2"),
        text(Front, [34.0, 93.0], 3.8, 0xd7d9dc, "3"),
        text(Front, [54.0, 93.0], 3.8, 0xd7d9dc, "4"),
    ],
    lamp: (Front, [-60.0, 40.0, 6.0, 3.0], 0xbfe4ff),
    screen: Some([0.0, -26.0, 96.0, 104.0]),
    scale: 0.4,
    out: 0.25,
    yaw: -26.0,
    ..POCKET
};

pub(super) const GAME_BOY: Machine = Machine {
    size: [134.0, 220.0, 44.0],
    corners: [6.0, 6.0, 30.0, 6.0],
    color: 0xc4c2bb,
    trim: 0xaeaca5,
    blocks: &[
        block(Front, [0.0, 0.0, -6.0], [134.0, 220.0, 32.0], [6.0, 6.0, 30.0, 6.0], 0xbbb9b2)
            .edge(4.0),
        block(Front, [0.0, 0.0, 7.0], [134.0, 220.0, 30.0], [6.0, 6.0, 30.0, 6.0], 0xc7c5be)
            .edge(3.0)
            .seam(),
    ],
    parts: &[
        // Grooves along its upper edge.
        flat(Front, [0.0, -100.0, 118.0, 1.0], 0.0, 0x8f8d87),
        flat(Front, [-52.0, -105.0, 1.0, 9.0], 0.0, 0x8f8d87),
        flat(Front, [52.0, -105.0, 1.0, 9.0], 0.0, 0x8f8d87),
        // The grey frame around the screen, with two lines.
        knob(Front, [0.0, -50.0, 118.0, 90.0], 0.8, 0.0, 0x6d6c78)
            .cut([6.0, 6.0, 24.0, 6.0])
            .of(Matter::Gloss),
        flat(Front, [0.0, -88.0, 104.0, 1.0], 0.0, 0x8c2f5c),
        flat(Front, [0.0, -85.4, 104.0, 1.0], 0.0, 0x34397c),
        flat(Front, [0.0, -87.0, 72.0, 6.0], 0.0, 0x6d6c78),
        text(Front, [0.0, -87.0], 3.4, 0xc9c8cf, "STEREO SOUND"),
        text(Front, [-47.5, -47.0], 2.6, 0xc9c8cf, "BATTERY"),
        dent(Front, [-38.0, 36.0, 44.0, 44.0], 22.0, 0xc0beb7),
        cross([-38.0, 36.0, 37.0, 37.0], 0x1c1d20),
        dot(Front, [26.0, 44.0], 21.0, 4.6, 0x8f2456).of(Matter::Gloss),
        dot(Front, [51.0, 32.0], 21.0, 4.6, 0x8f2456).of(Matter::Gloss),
        text(Front, [28.0, 60.0], 5.0, 0x34397c, "B"),
        text(Front, [53.0, 48.0], 5.0, 0x34397c, "A"),
        knob(Front, [-24.0, 74.0, 19.0, 6.5], 2.4, 3.2, 0x83828a).of(Matter::Rubber).turn(-24.0),
        knob(Front, [2.0, 74.0, 19.0, 6.5], 2.4, 3.2, 0x83828a).of(Matter::Rubber).turn(-24.0),
        text(Front, [-21.0, 83.0], 4.0, 0x34397c, "SELECT").turn(-24.0),
        text(Front, [5.0, 83.0], 4.0, 0x34397c, "START").turn(-24.0),
        many(flat(Front, [38.0, 80.0, 38.0, 24.0], 1.2, 0x55534e), 6, 1).turn(-24.0),
    ],
    lamp: (Front, [-50.0, -56.0, 4.6, 4.6], 0xff4a3d),
    screen: Some([2.0, -48.0, 74.0, 67.0]),
    scale: 0.5,
    ..POCKET
};
pub(super) const GAME_BOY_COLOR: Machine = Machine {
    size: [126.0, 216.0, 40.0],
    corners: [12.0, 12.0, 24.0, 24.0],
    color: 0x6a4fae,
    trim: 0x553f90,
    blocks: &[
        block(Front, [0.0, 0.0, -6.0], [126.0, 216.0, 28.0], [12.0, 12.0, 24.0, 24.0], 0x5e459d)
            .edge(6.0),
        block(Front, [0.0, 0.0, 6.0], [126.0, 216.0, 28.0], [12.0, 12.0, 24.0, 24.0], 0x6d52b2)
            .edge(5.0)
            .seam(),
    ],
    parts: &[
        knob(Front, [0.0, -47.0, 112.0, 100.0], 0.8, 0.0, 0x101114)
            .cut([8.0, 8.0, 22.0, 22.0])
            .of(Matter::Gloss),
        dent(Front, [-34.0, 38.0, 42.0, 42.0], 21.0, 0x654ba7),
        cross([-34.0, 38.0, 35.0, 35.0], 0x1c1d20),
        dot(Front, [20.0, 46.0], 20.0, 4.6, 0x1c1d20),
        dot(Front, [45.0, 35.0], 20.0, 4.6, 0x1c1d20),
        text(Front, [20.0, 61.0], 4.6, 0xb9a9e2, "B"),
        text(Front, [45.0, 50.0], 4.6, 0xb9a9e2, "A"),
        many(knob(Front, [-6.0, 74.0, 46.0, 6.5], 2.4, 3.2, 0x1c1d20).of(Matter::Rubber), 2, 1),
        text(Front, [-17.0, 83.0], 3.8, 0xb9a9e2, "SELECT"),
        text(Front, [6.0, 83.0], 3.8, 0xb9a9e2, "START"),
        many(flat(Front, [38.0, 80.0, 28.0, 28.0], 2.4, 0x2d1f55), 5, 5),
        // Letters in all colors.
        text(Front, [-16.0, -4.0], 6.0, 0xd8443c, "C"),
        text(Front, [-8.0, -4.0], 6.0, 0x8b6fd6, "O"),
        text(Front, [0.0, -4.0], 6.0, 0x8fc24a, "L"),
        text(Front, [8.0, -4.0], 6.0, 0xe8c23d, "O"),
        text(Front, [16.0, -4.0], 6.0, 0x3aa3d6, "R"),
    ],
    lamp: (Front, [-48.0, -58.0, 4.6, 4.6], 0xff4a3d),
    screen: Some([3.0, -53.0, 80.0, 74.0]),
    scale: 0.5,
    ..GAME_BOY
};
pub(super) const ADVANCE: Machine = Machine {
    size: [250.0, 142.0, 36.0],
    corners: [40.0, 40.0, 50.0, 50.0],
    color: 0x5348a6,
    trim: 0x463d8d,
    blocks: &[
        // Grey shoulders behind the violet front.
        block(Front, [0.0, -6.0, -6.0], [246.0, 126.0, 24.0], [30.0, 30.0, 46.0, 46.0], 0xc9cad2)
            .edge(6.0),
        block(Front, [0.0, 4.0, 4.0], [250.0, 134.0, 28.0], [44.0, 44.0, 50.0, 50.0], 0x584cae)
            .edge(7.0),
        block(Front, [0.0, -4.0, 2.0], [160.0, 134.0, 24.0], [12.0; 4], 0x584cae).edge(5.0),
    ],
    parts: &[
        knob(Front, [0.0, -4.0, 146.0, 100.0], 0.8, 0.0, 0x0e0f12)
            .cut([14.0, 14.0, 26.0, 26.0])
            .of(Matter::Gloss),
        dent(Front, [-98.0, -18.0, 38.0, 38.0], 19.0, 0x5046a0),
        cross([-98.0, -18.0, 32.0, 32.0], 0xd2d3da),
        dot(Front, [88.0, -8.0], 19.0, 4.6, 0xd2d3da),
        dot(Front, [110.0, -17.0], 19.0, 4.6, 0xd2d3da),
        text(Front, [88.0, 6.0], 4.4, 0xb5aee2, "B"),
        text(Front, [110.0, -3.0], 4.4, 0xb5aee2, "A"),
        dot(Front, [-88.0, 19.0], 9.0, 2.6, 0xd2d3da),
        dot(Front, [-88.0, 35.0], 9.0, 2.6, 0xd2d3da),
        text(Front, [-102.0, 19.0], 3.6, 0xb5aee2, "START"),
        text(Front, [-104.0, 35.0], 3.6, 0xb5aee2, "SELECT"),
        many(flat(Front, [96.0, 30.0, 30.0, 22.0], 1.2, 0x282154), 1, 5),
    ],
    lamp: (Front, [84.0, -38.0, 5.0, 5.0], 0x7dff6a),
    screen: Some([0.0, -9.0, 118.0, 79.0]),
    scale: 0.5,
    ..POCKET
};
pub(super) const GAME_GEAR: Machine = Machine {
    size: [264.0, 142.0, 46.0],
    corners: [26.0, 26.0, 48.0, 48.0],
    color: 0x1e1f22,
    trim: 0x141517,
    blocks: &[
        block(Front, [0.0, 0.0, -7.0], [264.0, 142.0, 32.0], [26.0, 26.0, 48.0, 48.0], 0x17181a)
            .edge(8.0),
        block(Front, [0.0, 0.0, 8.0], [262.0, 140.0, 30.0], [26.0, 26.0, 48.0, 48.0], 0x222326)
            .edge(8.0)
            .seam(),
    ],
    parts: &[
        // The black field, narrower at its lower end.
        knob(Front, [0.0, -10.0, 170.0, 108.0], 0.8, 0.0, 0x08090a)
            .cut([14.0, 14.0, 40.0, 40.0])
            .of(Matter::Gloss),
        knob(Front, [0.0, -10.0, 112.0, 92.0], 1.2, 4.0, 0x55585e).taper(4.0),
        flat(Front, [-75.0, -51.0, 3.4, 8.0], 1.7, 0xd8322a),
        flat(Front, [-69.0, -52.0, 3.4, 8.0], 1.7, 0x49a45c),
        flat(Front, [-63.0, -53.0, 3.4, 8.0], 1.7, 0x2f6fc0),
        dot(Front, [-106.0, -10.0], 42.0, 3.0, 0x26272b),
        cross([-106.0, -10.0, 34.0, 34.0], 0x34363b),
        dot(Front, [97.0, 12.0], 20.0, 4.6, 0x2b2d31),
        dot(Front, [116.0, -8.0], 20.0, 4.6, 0x2b2d31),
        text(Front, [97.0, 28.0], 4.6, 0xb9bcc2, "1"),
        text(Front, [116.0, 8.0], 4.6, 0xb9bcc2, "2"),
        knob(Front, [100.0, -40.0, 17.0, 9.0], 3.0, 4.5, 0x2f6fc0),
        text(Front, [100.0, -51.0], 4.0, 0xb9bcc2, "START"),
        many(flat(Front, [-98.0, 42.0, 30.0, 26.0], 2.0, 0x050506), 6, 5),
        flat(Front, [0.0, 58.0, 120.0, 1.0], 0.0, 0x0c0c0e),
        text(Front, [-68.0, -26.0], 3.4, 0xb9bcc2, "POWER"),
    ],
    lamp: (Front, [-68.0, -34.0, 5.0, 5.0], 0xff4a3d),
    screen: Some([0.0, -10.0, 100.0, 80.0]),
    scale: 0.46,
    ..POCKET
};
pub(super) const LYNX: Machine = Machine {
    size: [286.0, 124.0, 44.0],
    corners: [34.0; 4],
    color: 0x47494e,
    trim: 0x2e3034,
    blocks: &[
        block(Front, [0.0, 0.0, -6.0], [210.0, 110.0, 30.0], [6.0; 4], 0x2e3034),
        // Round grips on both sides of a flat middle.
        block(Front, [-102.0, 0.0, 0.0], [82.0, 124.0, 44.0], [38.0, 6.0, 6.0, 38.0], 0x4b4d52)
            .edge(8.0),
        block(Front, [102.0, 0.0, 0.0], [82.0, 124.0, 44.0], [6.0, 38.0, 38.0, 6.0], 0x4b4d52)
            .edge(8.0),
        block(Front, [0.0, 0.0, 0.0], [150.0, 112.0, 40.0], [4.0; 4], 0x515358).edge(3.0),
    ],
    parts: &[
        knob(Front, [0.0, 2.0, 118.0, 98.0], 0.8, 4.0, 0x0a0a0c).of(Matter::Gloss),
        text(Front, [0.0, -39.0], 5.0, 0xe8a02c, "COLOR"),
        dot(Front, [-108.0, -10.0], 46.0, 1.6, 0x1b1c1f),
        cross([-108.0, -10.0, 36.0, 36.0], 0x2b2d31),
        dot(Front, [98.0, -40.0], 18.0, 4.6, 0x18191b),
        dot(Front, [120.0, -34.0], 18.0, 4.6, 0x18191b),
        dot(Front, [98.0, 40.0], 18.0, 4.6, 0x18191b),
        dot(Front, [120.0, 34.0], 18.0, 4.6, 0x18191b),
        text(Front, [98.0, -53.0], 4.0, 0xe8a02c, "B"),
        text(Front, [120.0, -48.0], 4.0, 0xe8a02c, "A"),
        many(knob(Front, [66.5, 4.0, 11.0, 54.0], 2.6, 2.0, 0x18191b), 1, 3),
        many(knob(Front, [-67.0, -26.0, 11.0, 30.0], 2.6, 2.0, 0x18191b), 1, 2),
        many(flat(Front, [108.0, 0.0, 38.0, 40.0], 1.5, 0x1b1c1f), 8, 8),
        text(Front, [-104.0, 32.0], 3.8, 0xe8a02c, "JOYPAD"),
    ],
    lamp: (Front, [-84.0, -44.0, 7.0, 4.0], 0xff4a3d),
    screen: Some([0.0, 5.0, 108.0, 70.0]),
    scale: 0.42,
    ..POCKET
};
pub(super) const SWAN: Machine = Machine {
    size: [222.0, 130.0, 32.0],
    corners: [16.0, 16.0, 26.0, 26.0],
    color: 0x9fc3d8,
    trim: 0x84a9bf,
    blocks: &[
        block(Front, [0.0, 0.0, -4.0], [222.0, 130.0, 24.0], [16.0, 16.0, 26.0, 26.0], 0x7fa6bd)
            .of(Matter::Gloss)
            .edge(5.0),
        block(Front, [0.0, 0.0, 5.0], [220.0, 128.0, 22.0], [16.0, 16.0, 26.0, 26.0], 0x9cc4da)
            .of(Matter::Gloss)
            .edge(5.0),
    ],
    parts: &[
        knob(Front, [6.0, -8.0, 124.0, 94.0], 0.8, 7.0, 0x15181c).of(Matter::Gloss),
        // Two sets of four buttons, one for each way to hold it.
        dot(Front, [-84.0, -44.0], 13.0, 3.6, 0x3a4650),
        dot(Front, [-72.0, -31.0], 13.0, 3.6, 0x3a4650),
        dot(Front, [-84.0, -18.0], 13.0, 3.6, 0x3a4650),
        dot(Front, [-96.0, -31.0], 13.0, 3.6, 0x3a4650),
        dot(Front, [-84.0, 8.0], 13.0, 3.6, 0x3a4650),
        dot(Front, [-72.0, 21.0], 13.0, 3.6, 0x3a4650),
        dot(Front, [-84.0, 34.0], 13.0, 3.6, 0x3a4650),
        dot(Front, [-96.0, 21.0], 13.0, 3.6, 0x3a4650),
        dot(Front, [84.0, 30.0], 17.0, 4.0, 0x3a4650),
        dot(Front, [97.0, 11.0], 17.0, 4.0, 0x3a4650),
        text(Front, [84.0, 44.0], 4.4, 0x44657a, "B"),
        text(Front, [97.0, 25.0], 4.4, 0x44657a, "A"),
        knob(Front, [6.0, 50.0, 26.0, 7.0], 2.4, 3.5, 0x3a4650).of(Matter::Rubber),
        text(Front, [36.0, 50.0], 4.0, 0x44657a, "START"),
        many(flat(Front, [90.0, -24.0, 22.0, 20.0], 2.0, 0x44657a), 4, 4),
    ],
    lamp: (Front, [90.0, -46.0, 5.0, 5.0], 0xff4a3d),
    screen: Some([6.0, -8.0, 106.0, 70.0]),
    ..POCKET
};
pub(super) const NEO_POCKET: Machine = Machine {
    size: [212.0, 134.0, 36.0],
    corners: [14.0, 14.0, 26.0, 26.0],
    color: 0x7280b4,
    trim: 0x5d6a9b,
    blocks: &[
        block(Front, [0.0, 0.0, -5.0], [212.0, 134.0, 26.0], [14.0, 14.0, 26.0, 26.0], 0x64719f)
            .edge(6.0),
        block(Front, [0.0, 0.0, 5.0], [210.0, 132.0, 26.0], [14.0, 14.0, 26.0, 26.0], 0x7684b8)
            .edge(5.0)
            .seam(),
    ],
    parts: &[
        knob(Front, [0.0, -5.0, 98.0, 104.0], 0.8, 6.0, 0x0c0d10).of(Matter::Gloss),
        text(Front, [28.0, -51.0], 4.6, 0xd8632c, "COLOR"),
        // The small stick that clicks.
        dot(Front, [-77.0, -20.0], 38.0, 1.2, 0x8d99c6),
        dot(Front, [-77.0, -20.0], 30.0, 0.8, 0x17181b),
        dot(Front, [-77.0, -20.0], 21.0, 8.0, 0x1b1c20).edge(5.0),
        dot(Front, [68.0, 6.0], 18.0, 4.6, 0x17181b),
        dot(Front, [90.0, -4.0], 18.0, 4.6, 0x17181b),
        text(Front, [68.0, -9.0], 4.8, 0x47527f, "A"),
        text(Front, [90.0, -19.0], 4.8, 0x47527f, "B"),
        dot(Front, [92.0, -38.0], 9.0, 2.6, 0x17181b),
        text(Front, [74.0, -38.0], 4.0, 0x47527f, "OPTION"),
        knob(Front, [-80.0, -53.0, 17.0, 7.0], 2.6, 3.5, 0x17181b),
        many(flat(Front, [-78.0, 24.0, 28.0, 24.0], 2.0, 0x323a5c), 5, 4),
        many(knob(Front, [78.0, 40.0, 42.0, 26.0], 0.8, 1.6, 0x7e8cc0), 4, 3),
    ],
    lamp: (Front, [-62.0, -53.0, 5.0, 5.0], 0x7dff6a),
    screen: Some([0.0, -5.0, 80.0, 76.0]),
    ..POCKET
};
pub(super) const MINI: Machine = Machine {
    size: [128.0, 164.0, 42.0],
    corners: [22.0, 22.0, 44.0, 44.0],
    color: 0xcfd8dd,
    trim: 0x1f7fc4,
    blocks: &[
        // A blue back under a pale front.
        block(Front, [0.0, 0.0, -7.0], [128.0, 164.0, 28.0], [22.0, 22.0, 44.0, 44.0], 0x2a86c8)
            .edge(8.0),
        block(Front, [0.0, 0.0, 9.0], [126.0, 162.0, 24.0], [22.0, 22.0, 44.0, 44.0], 0xd3dce1)
            .of(Matter::Gloss)
            .edge(6.0),
    ],
    parts: &[
        knob(Front, [0.0, -28.0, 112.0, 88.0], 0.8, 44.0, 0x101114).of(Matter::Gloss),
        cross([-32.0, 42.0, 33.0, 33.0], 0x2a86c8),
        dot(Front, [16.0, 50.0], 17.0, 4.6, 0x2a86c8),
        dot(Front, [38.0, 34.0], 17.0, 4.6, 0x2a86c8),
        text(Front, [16.0, 64.0], 4.4, 0x6d7f8a, "B"),
        text(Front, [38.0, 48.0], 4.4, 0x6d7f8a, "A"),
        dot(Front, [2.0, 32.0], 8.0, 2.4, 0x8fa0ab),
        many(flat(Front, [-4.0, 69.0, 26.0, 8.0], 1.5, 0x8fa0ab), 5, 2),
        dot(Front, [-50.0, -66.0], 5.0, 0.8, 0xb9bcc2).of(Matter::Metal),
        dot(Front, [50.0, -66.0], 5.0, 0.8, 0xb9bcc2).of(Matter::Metal),
    ],
    lamp: (Front, [0.0, 7.0, 6.0, 3.0], 0xff4a3d),
    screen: Some([0.0, -30.0, 78.0, 54.0]),
    scale: 0.38,
    ..POCKET
};
/// A visor on two legs.
pub(super) const VIRTUAL: Machine = Machine {
    way: Way::Edge { flap: false },
    size: [238.0, 104.0, 92.0],
    corners: [26.0, 26.0, 16.0, 16.0],
    color: 0xc2202a,
    trim: 0x8f141c,
    blocks: &[
        block(Front, [0.0, 0.0, -10.0], [238.0, 100.0, 66.0], [26.0, 26.0, 16.0, 16.0], 0xc2202a)
            .edge(9.0),
        // The black eyepiece in front of the red case.
        block(Front, [0.0, 2.0, 26.0], [218.0, 88.0, 40.0], [28.0, 28.0, 34.0, 34.0], 0x17181a)
            .of(Matter::Rubber)
            .taper(8.0)
            .edge(8.0),
        block(Top, [0.0, -48.0, -14.0], [56.0, 8.0, 40.0], [8.0; 4], 0x6d7076),
    ],
    slot: [0.0, 0.0],
    parts: &[
        flat(Front, [0.0, 2.0, 182.0, 60.0], 26.0, 0x050506),
        knob(Front, [0.0, 66.0, 26.0, 44.0], -20.0, 4.0, 0x1b1c1f),
        knob(Front, [-34.0, 86.0, 8.0, 72.0], -24.0, 4.0, 0x2b2d31).of(Matter::Metal).turn(24.0),
        knob(Front, [34.0, 86.0, 8.0, 72.0], -24.0, 4.0, 0x2b2d31).of(Matter::Metal).turn(-24.0),
        knob(Front, [0.0, 116.0, 150.0, 7.0], -8.0, 3.5, 0x1b1c1f).of(Matter::Metal),
    ],
    lamp: (Front, [0.0, -36.0, 18.0, 3.0], 0xff3b30),
    screen: Some([0.0, 2.0, 88.0, 50.0]),
    scale: 0.42,
    yaw: -12.0,
    ..POCKET
};
pub(super) const WATCH: Machine = Machine {
    way: Way::Edge { flap: false },
    size: [236.0, 142.0, 24.0],
    corners: [8.0; 4],
    color: 0xc79c4a,
    trim: 0x8f702b,
    blocks: &[block(Front, [0.0, 0.0, 0.0], [236.0, 142.0, 24.0], [8.0; 4], 0x7a1f26).edge(3.0)],
    parts: &[
        // A plate of gold, and one of silver around the screen.
        knob(Front, [0.0, 0.0, 226.0, 130.0], 1.0, 5.0, 0xd6ae5c).of(Matter::Metal),
        flat(Front, [0.0, -58.0, 214.0, 1.2], 0.0, 0x7a1f26),
        flat(Front, [0.0, 58.0, 214.0, 1.2], 0.0, 0x7a1f26),
        knob(Front, [0.0, -4.0, 136.0, 98.0], 1.0, 3.0, 0xdfe1e4).of(Matter::Metal),
        flat(Front, [0.0, -4.0, 124.0, 84.0], 2.0, 0x2b2d31),
        dot(Front, [-90.0, 34.0], 27.0, 1.0, 0x7a1f26),
        dot(Front, [90.0, 34.0], 27.0, 1.0, 0x7a1f26),
        dot(Front, [-90.0, 34.0], 21.0, 4.6, 0xd8322a).of(Matter::Rubber),
        dot(Front, [90.0, 34.0], 21.0, 4.6, 0xd8322a).of(Matter::Rubber),
        text(Front, [-90.0, 53.0], 4.4, 0x7a1f26, "LEFT"),
        text(Front, [90.0, 53.0], 4.4, 0x7a1f26, "RIGHT"),
        knob(Front, [98.0, -42.0, 9.0, 5.0], 2.0, 2.5, 0x8b8e96),
        knob(Front, [98.0, -28.0, 9.0, 5.0], 2.0, 2.5, 0x8b8e96),
        knob(Front, [98.0, -14.0, 9.0, 5.0], 2.0, 2.5, 0x8b8e96),
        text(Front, [82.0, -42.0], 3.4, 0x7a1f26, "GAME A"),
        text(Front, [82.0, -28.0], 3.4, 0x7a1f26, "GAME B"),
        text(Front, [82.0, -14.0], 3.4, 0x7a1f26, "TIME"),
        text(Front, [0.0, 51.0], 4.6, 0x7a1f26, "WIDE SCREEN"),
    ],
    lamp: (Front, [-90.0, -30.0, 8.0, 4.0], 0x4b4e55),
    screen: Some([0.0, -4.0, 118.0, 78.0]),
    scale: 0.4,
    yaw: -10.0,
    ..POCKET
};
pub(super) const SWITCH: Machine = Machine {
    way: Way::Edge { flap: true },
    size: [290.0, 124.0, 24.0],
    corners: [30.0; 4],
    color: 0x1f2023,
    trim: 0x141517,
    slot: [44.0, 0.0],
    blocks: &[
        block(Front, [0.0, 0.0, 0.0], [210.0, 124.0, 22.0], [2.0; 4], 0x232427).edge(1.4),
        // Both controllers, each round on the outside.
        block(Front, [-122.0, 0.0, 0.0], [46.0, 124.0, 24.0], [30.0, 2.0, 2.0, 30.0], 0x1fb0dc)
            .edge(5.0),
        block(Front, [122.0, 0.0, 0.0], [46.0, 124.0, 24.0], [2.0, 30.0, 30.0, 2.0], 0xf2433f)
            .edge(5.0),
    ],
    parts: &[
        knob(Front, [0.0, 0.0, 192.0, 114.0], 0.8, 3.0, 0x0a0a0c).of(Matter::Gloss),
        dot(Front, [-122.0, -30.0], 24.0, 1.0, 0x141517),
        dot(Front, [122.0, 16.0], 24.0, 1.0, 0x141517),
        dot(Front, [-122.0, -30.0], 18.0, 9.0, 0x232427).of(Matter::Rubber).edge(3.0),
        dot(Front, [122.0, 16.0], 18.0, 9.0, 0x232427).of(Matter::Rubber).edge(3.0),
        dot(Front, [-122.0, 4.0], 9.0, 3.0, 0x232427),
        dot(Front, [-122.0, 26.0], 9.0, 3.0, 0x232427),
        dot(Front, [-133.0, 15.0], 9.0, 3.0, 0x232427),
        dot(Front, [-111.0, 15.0], 9.0, 3.0, 0x232427),
        dot(Front, [122.0, -41.0], 9.0, 3.0, 0x232427),
        dot(Front, [122.0, -19.0], 9.0, 3.0, 0x232427),
        dot(Front, [133.0, -30.0], 9.0, 3.0, 0x232427),
        dot(Front, [111.0, -30.0], 9.0, 3.0, 0x232427),
        text(Front, [122.0, -41.0], 3.8, 0xe8e9eb, "X"),
        text(Front, [122.0, -19.0], 3.8, 0xe8e9eb, "B"),
        text(Front, [133.0, -30.0], 3.8, 0xe8e9eb, "A"),
        text(Front, [111.0, -30.0], 3.8, 0xe8e9eb, "Y"),
        knob(Front, [-107.0, -49.0, 8.0, 2.4], 1.2, 1.0, 0x232427),
        knob(Front, [107.0, -49.0, 8.0, 2.4], 1.2, 0.6, 0x232427),
        knob(Front, [-114.0, 39.0, 7.0, 7.0], 1.2, 1.0, 0x232427),
        dot(Front, [114.0, 39.0], 8.0, 1.2, 0x232427),
        many(flat(Top, [-46.0, 0.0, 40.0, 5.0], 1.0, 0x08090a), 8, 1),
    ],
    lamp: (Front, [114.0, 39.0, 3.0, 3.0], 0xffffff),
    screen: Some([0.0, 0.0, 170.0, 96.0]),
    scale: 0.3,
    yaw: -10.0,
    ..POCKET
};
pub(super) const PEANUTS: Machine = Machine {
    corners: [40.0; 4],
    color: 0xd9a441,
    trim: 0x8a6424,
    slot: [0.0, 0.0],
    blocks: &[block(Front, [0.0, 0.0, 0.0], [286.0, 120.0, 22.0], [40.0; 4], 0xe0a83f)
        .of(Matter::Gloss)
        .edge(6.0)],
    parts: &[
        knob(Front, [0.0, 0.0, 196.0, 112.0], 1.0, 8.0, 0xb98046).of(Matter::Wood),
        knob(Front, [0.0, 0.0, 182.0, 102.0], 0.8, 4.0, 0x0a0a0c).of(Matter::Gloss),
        dot(Front, [-121.0, -22.0], 25.0, 1.0, 0x6d4a22),
        dot(Front, [121.0, 22.0], 25.0, 1.0, 0x6d4a22),
        dot(Front, [-121.0, -22.0], 18.0, 9.0, 0x3b2812).of(Matter::Rubber).edge(3.0),
        dot(Front, [121.0, 22.0], 18.0, 9.0, 0x3b2812).of(Matter::Rubber).edge(3.0),
        dot(Front, [121.0, -33.0], 10.0, 3.6, 0xfff0cf),
        dot(Front, [121.0, -11.0], 10.0, 3.6, 0xfff0cf),
        dot(Front, [110.0, -22.0], 10.0, 3.6, 0xfff0cf),
        dot(Front, [132.0, -22.0], 10.0, 3.6, 0xfff0cf),
        cross([-121.0, 22.0, 28.0, 28.0], 0xfff0cf),
    ],
    lamp: (Front, [0.0, 47.0, 24.0, 2.4], 0xffe08a),
    screen: Some([0.0, -2.0, 168.0, 90.0]),
    ..SWITCH
};
pub(super) const VITA: Machine = Machine {
    size: [284.0, 126.0, 24.0],
    corners: [60.0; 4],
    color: 0x15171c,
    trim: 0x0c0d10,
    slot: [-58.0, 0.0],
    blocks: &[
        block(Front, [0.0, 0.0, -3.0], [282.0, 124.0, 18.0], [60.0; 4], 0x121317).edge(5.0),
        // A silver frame around a black front.
        block(Front, [0.0, 0.0, 2.0], [284.0, 126.0, 14.0], [60.0; 4], 0xb9bdc5)
            .of(Matter::Metal)
            .edge(2.0),
        block(Front, [0.0, 0.0, 3.0], [277.0, 119.0, 18.0], [57.0; 4], 0x0c0d10)
            .of(Matter::Gloss)
            .edge(2.0),
    ],
    parts: &[
        dot(Front, [-107.0, -26.0], 34.0, 0.8, 0x060709),
        cross([-107.0, -26.0, 26.0, 26.0], 0x2b2e35),
        dot(Front, [-103.0, 14.0], 21.0, 0.8, 0x34373e).of(Matter::Metal),
        dot(Front, [103.0, 14.0], 21.0, 0.8, 0x34373e).of(Matter::Metal),
        dot(Front, [-103.0, 14.0], 14.0, 6.0, 0x1b1d22).of(Matter::Rubber).edge(3.0),
        dot(Front, [103.0, 14.0], 14.0, 6.0, 0x1b1d22).of(Matter::Rubber).edge(3.0),
        dot(Front, [107.0, -37.0], 9.0, 3.0, 0x2b2e35),
        dot(Front, [107.0, -15.0], 9.0, 3.0, 0x2b2e35),
        dot(Front, [96.0, -26.0], 9.0, 3.0, 0x2b2e35),
        dot(Front, [118.0, -26.0], 9.0, 3.0, 0x2b2e35),
        many(flat(Front, [-122.0, 6.0, 12.0, 8.0], 1.4, 0x34373e), 3, 2),
        many(flat(Front, [122.0, 6.0, 12.0, 8.0], 1.4, 0x34373e), 3, 2),
        text(Front, [94.0, 38.0], 3.2, 0xb9bdc5, "START"),
        text(Front, [94.0, 44.0], 3.2, 0xb9bdc5, "SELECT"),
    ],
    lamp: (Front, [-94.0, 40.0, 9.0, 5.0], 0x5fb8ff),
    screen: Some([0.0, 0.0, 164.0, 94.0]),
    scale: 0.28,
    ..SWITCH
};
pub(super) const PSP: Machine = Machine {
    way: Way::Hatch,
    size: [280.0, 122.0, 34.0],
    corners: [54.0; 4],
    color: 0x17181b,
    trim: 0xb9bdc6,
    blocks: &[
        block(Front, [0.0, 0.0, 0.0], [278.0, 120.0, 34.0], [53.0; 4], 0x131417).edge(4.0),
        // The silver ring between its halves.
        block(Front, [0.0, 0.0, 2.0], [280.0, 122.0, 14.0], [54.0; 4], 0xc3c7ce)
            .of(Matter::Metal)
            .edge(1.6),
    ],
    parts: &[
        knob(Front, [0.0, -3.0, 176.0, 100.0], 0.6, 3.0, 0x08090b).of(Matter::Gloss),
        dot(Front, [-111.0, -26.0], 11.0, 3.0, 0x2b2d32),
        dot(Front, [-111.0, 2.0], 11.0, 3.0, 0x2b2d32),
        dot(Front, [-125.0, -12.0], 11.0, 3.0, 0x2b2d32),
        dot(Front, [-97.0, -12.0], 11.0, 3.0, 0x2b2d32),
        dot(Front, [111.0, -26.0], 11.0, 3.0, 0x2b2d32),
        dot(Front, [111.0, 2.0], 11.0, 3.0, 0x2b2d32),
        dot(Front, [125.0, -12.0], 11.0, 3.0, 0x2b2d32),
        dot(Front, [97.0, -12.0], 11.0, 3.0, 0x2b2d32),
        // The flat nub that slides.
        dot(Front, [-101.0, 25.0], 16.0, 1.6, 0x34363c).of(Matter::Rubber),
        many(knob(Front, [0.0, 53.0, 128.0, 5.0], 1.6, 2.0, 0x2b2d32), 8, 1),
        text(Front, [107.0, 25.0], 3.4, 0x8bd07a, "POWER"),
        text(Front, [100.0, 34.0], 3.4, 0xb9bdc6, "HOLD"),
    ],
    lamp: (Front, [92.0, 25.0, 4.0, 4.0], 0x7dff6a),
    screen: Some([0.0, -3.0, 164.0, 93.0]),
    scale: 0.42,
    ..POCKET
};
/// Both screens of what folds open are as large as its halves let them be.
pub(super) const DS: Machine = Machine {
    way: Way::Fold,
    size: [212.0, 26.0, 118.0],
    corners: [9.0; 4],
    lies: true,
    color: 0xd4d7db,
    trim: 0xdadde1,
    parts: &[
        knob(Top, [0.0, 0.0, 134.0, 102.0], 0.6, 3.0, 0x17181b).of(Matter::Gloss),
        Part { on: Top, high: 3.0, ..cross([-86.0, -6.0, 26.0, 26.0], 0x6d7179) },
        dot(Top, [86.0, -17.0], 9.0, 2.6, 0x6d7179),
        dot(Top, [86.0, 5.0], 9.0, 2.6, 0x6d7179),
        dot(Top, [75.0, -6.0], 9.0, 2.6, 0x6d7179),
        dot(Top, [97.0, -6.0], 9.0, 2.6, 0x6d7179),
        text(Top, [86.0, -16.1], 3.2, 0xe8e9eb, "X"),
        text(Top, [86.0, 5.9], 3.2, 0xe8e9eb, "B"),
        text(Top, [75.0, -5.1], 3.2, 0xe8e9eb, "Y"),
        text(Top, [97.0, -5.1], 3.2, 0xe8e9eb, "A"),
        knob(Top, [80.0, -36.0, 10.0, 4.0], 1.6, 2.0, 0x6d7179),
        knob(Top, [94.0, -36.0, 10.0, 4.0], 1.6, 2.0, 0x6d7179),
        text(Top, [80.0, -43.0], 2.8, 0x8d929a, "SELECT"),
        text(Top, [95.0, -43.0], 2.8, 0x8d929a, "START"),
        knob(Top, [-86.0, -36.0, 14.0, 5.0], 1.6, 2.0, 0x6d7179),
        text(Top, [-86.0, -44.0], 3.0, 0x8d929a, "POWER"),
        dot(Top, [0.0, 54.5], 3.0, 0.4, 0x55585e),
    ],
    cover: &[flat(Top, [0.0, 0.0, 196.0, 1.0], 0.0, 0xb9bdc3)],
    lamp: (Top, [96.0, 44.0, 8.0, 4.0], 0x7dff6a),
    screen: Some([0.0, 0.0, 122.0, 90.0]),
    scale: 0.34,
    out: 0.0,
    yaw: 0.0,
    ..LYING
};
pub(super) const THREE_DS: Machine = Machine {
    size: [216.0, 28.0, 122.0],
    corners: [9.0; 4],
    color: 0x1798ad,
    trim: 0x1b9fb4,
    parts: &[
        knob(Top, [0.0, -4.0, 132.0, 102.0], 0.6, 3.0, 0x0e0f12).of(Matter::Gloss),
        // The slide pad in its ring.
        dot(Top, [-88.0, -24.0], 30.0, 0.8, 0x13798a),
        dot(Top, [-88.0, -24.0], 23.0, 2.6, 0xc4c8d6),
        Part { on: Top, high: 2.6, ..cross([-88.0, 16.0, 24.0, 24.0], 0x178ea1) },
        dot(Top, [88.0, -25.0], 10.0, 2.6, 0x178ea1),
        dot(Top, [88.0, -1.0], 10.0, 2.6, 0x178ea1),
        dot(Top, [76.0, -13.0], 10.0, 2.6, 0x178ea1),
        dot(Top, [100.0, -13.0], 10.0, 2.6, 0x178ea1),
        text(Top, [88.0, -24.1], 3.8, 0xd6f0f4, "X"),
        text(Top, [88.0, -0.1], 3.8, 0xd6f0f4, "B"),
        text(Top, [76.0, -12.1], 3.8, 0xd6f0f4, "Y"),
        text(Top, [100.0, -12.1], 3.8, 0xd6f0f4, "A"),
        many(knob(Top, [0.0, 53.0, 118.0, 6.0], 0.8, 1.0, 0x178ea1), 3, 1),
        text(Top, [-40.0, 53.0], 3.2, 0xd6f0f4, "SELECT"),
        text(Top, [0.0, 53.0], 3.2, 0xd6f0f4, "HOME"),
        text(Top, [40.0, 53.0], 3.2, 0xd6f0f4, "START"),
        dot(Top, [92.0, 38.0], 9.0, 1.6, 0x178ea1),
        text(Top, [92.0, 48.0], 3.2, 0xd6f0f4, "POWER"),
    ],
    cover: &[],
    lamp: (Top, [92.0, 38.0, 3.0, 3.0], 0x5fb8ff),
    screen: Some([0.0, -4.0, 120.0, 90.0]),
    ..DS
};

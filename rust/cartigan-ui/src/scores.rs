//! The songs, note by note: five of Cartigan's six, and one each for the theme store, the game store
//! and Pocket Plaza. "Plaza Morning" is in [`crate::plaza`]. Every melody is Cartigan's own.

use crate::band::{Hand, Hands, Line, Part, Piece, REST, Sung, Tap, Voice};
use crate::instruments::Drum;

use Hands::{Picks, Strums};

/// Beads and a shaker that keep the time, as quietly as they can.
const SAND: Tap = Tap(Drum::Shaker, "3.5.4.7.3.5.4.6.", 0.24, 0.4);
/// A wave that comes in and runs out again.
const SURF: Tap =
    Tap(Drum::Wash, "7...............................4...............................", 0.07, -0.3);

// ---- Low Tide: a felt piano on an empty beach.

const TIDE_ONE: Line = "6..5..3. ..2...3. 4.6...5. 3....... 2..5..7. 8...3... 6..5.3.. 2.......";
const TIDE_TWO: Line = "3...6..8 7.5..... 6..4..3. 2.3..... 4...6... 5..2.... 1....3.. ........";
const TIDE_AGAIN: Line = "6..5..35 ..2...35 4.68..6. 5..3.... 2..5..79 8...5.3. 6..5.35. ..2.....";
const TIDE_LAST: Line = "3...6..8 9.7..5.. 6..4..35 2.3...2. 4...6.8. 7..5..2. 1....3.. ........";
const TIDE_SONG: Line = "8...7.5. 5....... 6...5.3. 3....... 4...6.8. 7...5... 4...2... 5.......";
const TIDE_BELOW: Line = "6...5.3. 3....... 4...3.1. 1....... 2...4.6. 5...3... 2...x... 2.......";
const TIDE_A: &str = "F69|C/E Dm7 Dm7 Am7|Em7 G6|G13 C69 F69|Fm69 G9sus";
const TIDE_B: &str = "Am7 Em7 F69 C/E|A7b9 Dm7 G9sus|G9 C6 C69";
const TIDE_C: &str = "Am7 Em7 F69 C69 Dm7 Am7 G9sus G9sus|G9";
const RIPPLES: Hands = Picks(Hand::Harp, "0.1.3.510.2.5.63", 4.0, 0.07);
const LAMPS: Hands = Strums(Hand::Tines, "x.......o.....o.", 6.0, 0.03, 0.055);

pub(crate) const LOW_TIDE: Piece = Piece {
    key: 0.0,
    bpm: 78.0,
    swing: 0.027,
    bar: 8,
    level: 1.05,
    own: None,
    form: &[
        Part {
            chords: "F69|C/E Dm7 C69 G9sus",
            hands: &[Picks(Hand::Harp, "0.1.3.510.2.5.63", 4.0, 0.085)],
            taps: &[SURF],
            pad: 0.7,
            force: 0.92,
            ..REST
        },
        Part {
            chords: TIDE_A,
            lines: &[Sung(Voice::Felt, TIDE_ONE, 12.0, 0.19, 0.05)],
            hands: &[LAMPS],
            taps: &[SURF],
            pad: 0.6,
            ..REST
        },
        Part {
            chords: TIDE_B,
            lines: &[
                Sung(Voice::Felt, TIDE_TWO, 12.0, 0.19, 0.05),
                Sung(
                    Voice::Celesta,
                    "........ ...2.5.7 -....... .....5.3 -....... ....5.7. -....... ..5.3.2.",
                    12.0,
                    0.05,
                    0.4,
                ),
            ],
            hands: &[LAMPS, RIPPLES],
            bass: "R.....f.",
            taps: &[SURF, SAND],
            pad: 0.6,
            ..REST
        },
        Part {
            chords: TIDE_C,
            lines: &[
                Sung(Voice::Flute, TIDE_SONG, 0.0, 0.07, 0.15),
                Sung(Voice::Reed, TIDE_BELOW, 0.0, 0.045, -0.3),
            ],
            hands: &[RIPPLES],
            bass: "R....fR.",
            taps: &[
                SAND,
                Tap(Drum::Heart, "9.......5.......9.........4.....", 0.09, 0.0),
                Tap(Drum::Brush, "....5.......6...", 0.09, -0.15),
            ],
            pad: 0.9,
            ..REST
        },
        Part {
            chords: "F69 C/E Dm7 G9sus",
            lines: &[Sung(Voice::Glass, "....6.5. ....5.3. ....4.6. 5.......", 12.0, 0.05, 0.3)],
            hands: &[Picks(Hand::Harp, "0.1.3.510.2.5.63", 4.0, 0.085)],
            taps: &[SURF],
            pad: 1.0,
            force: 0.9,
            ..REST
        },
        Part {
            chords: TIDE_A,
            lines: &[
                Sung(Voice::Felt, TIDE_AGAIN, 12.0, 0.19, 0.05),
                Sung(
                    Voice::Vibes,
                    "4....... -....... 2....... 1...x... -....... 3....... 4....... -.......",
                    0.0,
                    0.06,
                    -0.35,
                ),
            ],
            hands: &[LAMPS, RIPPLES],
            bass: "R.....f.",
            taps: &[
                SAND,
                Tap(Drum::Heart, "9...............9.........4.....", 0.09, 0.0),
                Tap(Drum::Brush, "........6.......", 0.09, -0.15),
            ],
            pad: 0.8,
            ..REST
        },
        Part {
            chords: TIDE_B,
            lines: &[
                Sung(Voice::Felt, TIDE_LAST, 12.0, 0.19, 0.05),
                Sung(Voice::Flute, TIDE_LAST, 12.0, 0.028, 0.25),
                Sung(
                    Voice::Celesta,
                    "........ ........ ........ .....5.3 -....... ........ ..5.8... ..5.3.2.",
                    12.0,
                    0.05,
                    0.4,
                ),
            ],
            hands: &[LAMPS, RIPPLES],
            bass: "R....fR.",
            taps: &[
                SURF,
                SAND,
                Tap(Drum::Heart, "9.......5.......9.........4.....", 0.09, 0.0),
                Tap(Drum::Brush, "........7.....3.", 0.09, -0.15),
            ],
            pad: 1.0,
            force: 1.05,
            ..REST
        },
        Part {
            chords: "F69 Fm69 C69 G9sus",
            lines: &[Sung(Voice::Felt, "..6...5. ..5...2. 3....... -.......", 12.0, 0.12, 0.05)],
            hands: &[RIPPLES],
            taps: &[SURF],
            pad: 0.9,
            force: 0.88,
            ..REST
        },
    ],
};

// ---- Paper Kite: a small guitar, a marimba and a light wind.

const KITE_ONE: Line = "3.5..8.. 6...5..4 3.2..1.. 2....5.. 6.8..9.. 8..6..4. 5....... ...2..5.";
const KITE_TWO: Line = "8.7..5.. 3...2... 4.6..8.. 9..8.... 6.5..3.. 2..5..7. 8....... ..2...5.";
const KITE_AGAIN: Line = "3.5..8.5 6.65..45 3.2..1.3 2....5.. 6.8..9.8 8..6..46 5..5.... ...2..5.";
const KITE_SONG: Line = "6..8..9. 7....5.. 5..7..8. 6....... 4..6..8. 7..5..4. 3...5... 5..4.2..";
const KITE_BELOW: Line = "4..6..6. 5....2.. 3..5..5. 3....... 2..4..6. 5..2..2. 1...3... 2..2.x..";
const KITE_A: &str = "C69 F69 C/E G6 Am7 Dm7 G9sus G9sus|G13";
const KITE_B: &str = "C6 Em7 F69 Dm7 Am7 G/B C69 G9sus";
const KITE_C: &str = "F69 G6 Em7 Am7 Dm7 G9 C6 G9sus|G13";
const STRUMS: Hands = Strums(Hand::Ukulele, "x..o.xo.x.ox.o.x", 1.5, 0.011, 0.105);
const SNAPS: Tap = Tap(Drum::Snap, "....8.......9...", 0.08, 0.2);
const SKIP: Tap = Tap(Drum::Cabasa, "7.4.8.4.7.4.9.5.", 0.05, 0.4);
const STEP: Tap = Tap(Drum::Heart, "9.....5.8.......9.....5.8.....4.", 0.09, 0.0);
const HOPS: &str = "R..f..r.R..fR.l.";

pub(crate) const PAPER_KITE: Piece = Piece {
    key: 3.0,
    bpm: 107.0,
    swing: 0.12,
    bar: 8,
    level: 1.1,
    own: None,
    form: &[
        Part {
            chords: "C69 F69 C69 G9sus",
            hands: &[STRUMS],
            bass: "R...f...",
            taps: &[Tap(Drum::Cabasa, "3.2.4.2.3.2.4.2.", 0.035, 0.4)],
            force: 0.95,
            ..REST
        },
        Part {
            chords: KITE_A,
            lines: &[Sung(Voice::Marimba, KITE_ONE, 12.0, 0.185, 0.08)],
            hands: &[STRUMS],
            bass: HOPS,
            taps: &[SKIP],
            ..REST
        },
        Part {
            chords: KITE_B,
            lines: &[
                Sung(Voice::Marimba, KITE_TWO, 12.0, 0.185, 0.08),
                Sung(
                    Voice::Pizz,
                    "........ .....5.7 -....... .....6.4 -....... ........ ..5.3.5. -.......",
                    12.0,
                    0.13,
                    -0.35,
                ),
            ],
            hands: &[STRUMS],
            bass: HOPS,
            taps: &[SKIP, SNAPS, STEP],
            fill: true,
            ..REST
        },
        Part {
            chords: KITE_C,
            lines: &[
                Sung(Voice::Flute, KITE_SONG, 12.0, 0.052, 0.12),
                Sung(Voice::Reed, KITE_BELOW, 0.0, 0.055, -0.3),
            ],
            hands: &[STRUMS],
            bass: "R...f...R...f.l.",
            taps: &[SKIP, SNAPS, STEP, Tap(Drum::Triangle, "5.......2...3...", 0.028, 0.5)],
            pad: 0.8,
            ..REST
        },
        Part {
            chords: KITE_A,
            lines: &[
                Sung(Voice::Marimba, KITE_AGAIN, 12.0, 0.185, 0.08),
                Sung(
                    Voice::Pizz,
                    "........ ........ .....5.3 ...5.7.. -....... ........ ..5.4.2. -.......",
                    12.0,
                    0.13,
                    -0.35,
                ),
            ],
            hands: &[STRUMS],
            bass: HOPS,
            taps: &[SKIP, SNAPS, STEP],
            ..REST
        },
        Part {
            chords: KITE_C,
            lines: &[Sung(Voice::Celesta, KITE_SONG, 12.0, 0.085, 0.2)],
            hands: &[Picks(Hand::Guitar, "02132132", 4.0, 0.12)],
            taps: &[Tap(Drum::Triangle, "5...............", 0.028, 0.5)],
            pad: 1.0,
            force: 0.9,
            fill: true,
            ..REST
        },
        Part {
            chords: KITE_A,
            lines: &[
                Sung(Voice::Marimba, KITE_ONE, 12.0, 0.185, 0.08),
                Sung(Voice::Flute, KITE_ONE, 12.0, 0.034, 0.3),
            ],
            hands: &[STRUMS],
            bass: HOPS,
            taps: &[SKIP, SNAPS, STEP, Tap(Drum::CongaHigh, "............5.7.", 0.08, -0.35)],
            pad: 0.7,
            force: 1.03,
            ..REST
        },
        Part {
            chords: KITE_B,
            lines: &[
                Sung(Voice::Marimba, KITE_TWO, 12.0, 0.185, 0.08),
                Sung(Voice::Flute, KITE_TWO, 12.0, 0.034, 0.3),
                Sung(
                    Voice::Celesta,
                    "........ .....5.7 -....... .....6.4 -....... ........ ..5.3.5. -.......",
                    12.0,
                    0.05,
                    0.4,
                ),
            ],
            hands: &[STRUMS],
            bass: HOPS,
            taps: &[SKIP, SNAPS, STEP, Tap(Drum::CongaHigh, "............5.7.", 0.08, -0.35)],
            pad: 0.7,
            force: 1.05,
            ..REST
        },
        Part {
            chords: "F69 G9sus C69 C69|G9sus",
            lines: &[Sung(Voice::Celesta, "..6.5.4. ..4.2... 3.5..8.. -.......", 12.0, 0.06, 0.3)],
            hands: &[STRUMS],
            bass: "R...f...",
            taps: &[SKIP],
            force: 0.9,
            ..REST
        },
    ],
};

// ---- Night Ferry: a slow waltz over dark water.

const FERRY_ONE: Line = "6..3.. 5..... 4.3.1. ..2.3. 4....2 3.1... 2..5.. ....7.";
const FERRY_TWO: Line = "8..6.. 7..5.. 3..7.. 6..... 4..3.. 2.4.6. 5...3. ....3.";
const FERRY_AGAIN: Line = "6..356 5..... 4.3.13 ..2.3. 4..6.2 3.1... 2..5.7 ....7.";
const FERRY_LAST: Line = "8..6.8 7..5.. 3..7.5 6..... 4..3.4 2.4.6. 5...3. ......";
const FERRY_SONG: Line = "6..8.. 5..3.. 4..6.. 5..3.. 6..8.7 7..5.. 3..7.. 7.....";
const FERRY_BELOW: Line = "4..6.. 3..1.. 2..4.. 3..1.. 4..6.5 5..3.. x..3.. 3.....";
const FERRY_A: &str = "Am7 Em7 F69 C6 Dm7 Am7 G9sus G13";
const FERRY_B: &str = "Am7 G/B Cmaj7 C6 F69 Dm7 Em7 E7";
const FERRY_C: &str = "F69 C6 Dm7 Am7 F69 Em7 E7 E7";
const LANTERNS: Hands = Picks(Hand::Harp, "013565023676", 3.5, 0.08);
const OARS: Tap = Tap(Drum::Brush, "......5..............6.2", 0.15, -0.15);
const HULL: Tap = Tap(Drum::Heart, "9...........9.......3...", 0.1, 0.0);
const SPRAY: Tap = Tap(Drum::Shaker, "6...3.4.3.4.", 0.14, 0.4);

pub(crate) const NIGHT_FERRY: Piece = Piece {
    key: -3.0,
    bpm: 69.0,
    swing: 0.012,
    bar: 6,
    level: 0.95,
    own: None,
    form: &[
        Part {
            chords: "Am7 Em7 F69 E7",
            hands: &[LANTERNS],
            pad: 0.6,
            force: 0.92,
            taps: &[Tap(Drum::Triangle, "6.......................", 0.026, 0.5)],
            ..REST
        },
        Part {
            chords: FERRY_A,
            lines: &[Sung(Voice::Reed, FERRY_ONE, 12.0, 0.08, 0.05)],
            hands: &[LANTERNS],
            pad: 0.8,
            ..REST
        },
        Part {
            chords: FERRY_B,
            lines: &[
                Sung(Voice::Reed, FERRY_TWO, 12.0, 0.08, 0.05),
                Sung(
                    Voice::Celesta,
                    "...... ....57 -..... ..1.35 -..... ...... ...... ......",
                    12.0,
                    0.05,
                    0.4,
                ),
            ],
            hands: &[LANTERNS],
            bass: "R...f.",
            taps: &[SPRAY],
            pad: 0.8,
            ..REST
        },
        Part {
            chords: FERRY_C,
            lines: &[
                Sung(Voice::Felt, FERRY_SONG, 12.0, 0.17, 0.08),
                Sung(Voice::Felt, FERRY_BELOW, 0.0, 0.08, -0.2),
            ],
            hands: &[LANTERNS],
            bass: "R...f.",
            taps: &[SPRAY, OARS, HULL],
            pad: 0.9,
            ..REST
        },
        Part {
            chords: "Am7 F69 Dm7 E7",
            lines: &[Sung(Voice::Glass, "...8.6 ...5.. ...4.6 7.....", 12.0, 0.055, 0.3)],
            hands: &[LANTERNS],
            taps: &[Tap(Drum::Triangle, "6.......................", 0.026, 0.5)],
            pad: 1.0,
            force: 0.9,
            ..REST
        },
        Part {
            chords: FERRY_A,
            lines: &[
                Sung(Voice::Celesta, FERRY_AGAIN, 12.0, 0.09, 0.15),
                Sung(Voice::Reed, FERRY_ONE, 0.0, 0.05, -0.2),
            ],
            hands: &[LANTERNS],
            bass: "R...f.",
            taps: &[SPRAY, OARS, HULL],
            pad: 0.8,
            ..REST
        },
        Part {
            chords: FERRY_B,
            lines: &[
                Sung(Voice::Reed, FERRY_LAST, 12.0, 0.078, 0.05),
                Sung(Voice::Celesta, FERRY_LAST, 12.0, 0.05, 0.3),
            ],
            hands: &[LANTERNS],
            bass: "R..rf.",
            taps: &[SPRAY, OARS, HULL],
            pad: 1.0,
            force: 1.05,
            ..REST
        },
        Part {
            chords: "Am7 Em7 F69 E7",
            lines: &[Sung(Voice::Felt, "6..3.. 5..... 4..3.. -.....", 12.0, 0.12, 0.1)],
            hands: &[LANTERNS],
            pad: 0.9,
            force: 0.88,
            ..REST
        },
    ],
};

// ---- Bubble Shop: everything in it hops.

const SHOP_ONE: Line = "..6.6.8. 7..5.... ..4.4.6. 5..3.... 6.6.8.9. 7.5..... ..5.7.8. 6.......";
const SHOP_TWO: Line = "4.4.6.5. 4..2.... 3.5.8.5. 6..5.... 4.3.2.4. 7..5.... 8..5.3.. 2.5.....";
const SHOP_AGAIN: Line = "..6.6.89 7..5.3.. ..4.4.68 5..3.5.. 6.6.8.98 7.5..5.. ..5.7.89 6..5....";
const SHOP_SONG: Line = "5.5.6.5. 3..5.... 6.6.8.6. 5..4.... 5.5.8.5. 6..8.... 9.8.6.4. 5.......";
const SHOP_BELOW: Line = "3.3.4.3. 1..3.... 4.4.6.4. 2..2.... 3.3.5.3. 3..6.... 6.6.4.2. 2.......";
const SHOP_A: &str = "F69 Em7 Dm7 C69 F69 G9 Em7 Am7";
const SHOP_B: &str = "Dm7 G9sus C69 Am7 Dm7 G/B C6 G9";
const SHOP_C: &str = "C6 Am7 F69 G9 C6 Am7 Dm7 G9sus";
const BOUNCE: Hands = Strums(Hand::Pizz, "..x...x...x..ox.", 0.5, 0.004, 0.13);
const KEYS: Hands = Strums(Hand::Felt, "..x...x...x..ox.", 0.5, 0.006, 0.045);
const HEELS: &str = "R..of.r.R..of.nl";
const FINGERS: Tap = Tap(Drum::Snap, "....9.......9..4", 0.14, -0.15);
const BEADS: Tap = Tap(Drum::Cabasa, "6.4.8.5.6.4.9.5.", 0.085, 0.4);
const THUMP: Tap = Tap(Drum::Heart, "9.......9.......9.....6.9.......", 0.11, 0.0);
const DROPS: Tap = Tap(Drum::Drop, "......7...............5..4......", 0.09, 0.45);

pub(crate) const BUBBLE_SHOP: Piece = Piece {
    key: -2.0,
    bpm: 126.0,
    swing: 0.14,
    bar: 8,
    level: 1.12,
    own: None,
    form: &[
        Part {
            chords: "C69 Am7 Dm7 G9sus",
            hands: &[BOUNCE],
            bass: "R...f...",
            taps: &[DROPS, Tap(Drum::Cabasa, "3.2.4.2.3.2.4.2.", 0.035, 0.4)],
            ..REST
        },
        Part {
            chords: SHOP_A,
            lines: &[Sung(Voice::Kalimba, SHOP_ONE, 12.0, 0.17, 0.08)],
            hands: &[BOUNCE],
            bass: HEELS,
            taps: &[BEADS, DROPS],
            ..REST
        },
        Part {
            chords: SHOP_B,
            lines: &[
                Sung(Voice::Kalimba, SHOP_TWO, 12.0, 0.17, 0.08),
                Sung(
                    Voice::Celesta,
                    "........ .....5.7 -....... .....5.6 -....... .....5.7 -....... ........",
                    12.0,
                    0.055,
                    0.4,
                ),
            ],
            hands: &[BOUNCE],
            bass: HEELS,
            taps: &[BEADS, FINGERS, THUMP],
            fill: true,
            ..REST
        },
        Part {
            chords: SHOP_C,
            lines: &[
                Sung(Voice::Reed, SHOP_SONG, 12.0, 0.062, 0.1),
                Sung(Voice::Reed, SHOP_BELOW, 0.0, 0.05, -0.3),
            ],
            hands: &[BOUNCE, KEYS],
            bass: HEELS,
            taps: &[BEADS, FINGERS, THUMP, DROPS],
            ..REST
        },
        Part {
            chords: SHOP_A,
            lines: &[
                Sung(Voice::Kalimba, SHOP_AGAIN, 12.0, 0.165, 0.08),
                Sung(
                    Voice::Marimba,
                    "4...3... 3...x... 2...1... 1...3... 4...6... 2...4... 3...5... 1...3...",
                    0.0,
                    0.07,
                    -0.35,
                ),
            ],
            hands: &[BOUNCE],
            bass: HEELS,
            taps: &[BEADS, FINGERS, THUMP],
            ..REST
        },
        Part {
            chords: SHOP_C,
            lines: &[Sung(Voice::Celesta, SHOP_SONG, 12.0, 0.09, 0.15)],
            hands: &[Picks(Hand::Pizz, "0.2.1.3.", 0.5, 0.11)],
            taps: &[DROPS, Tap(Drum::Triangle, "5...............", 0.026, 0.5)],
            pad: 0.8,
            force: 0.92,
            fill: true,
            ..REST
        },
        Part {
            chords: SHOP_A,
            lines: &[
                Sung(Voice::Kalimba, SHOP_ONE, 12.0, 0.16, 0.08),
                Sung(Voice::Flute, SHOP_ONE, 12.0, 0.03, 0.3),
            ],
            hands: &[BOUNCE, KEYS],
            bass: HEELS,
            taps: &[BEADS, FINGERS, THUMP, DROPS],
            force: 1.03,
            ..REST
        },
        Part {
            chords: SHOP_B,
            lines: &[
                Sung(Voice::Kalimba, SHOP_TWO, 12.0, 0.16, 0.08),
                Sung(Voice::Flute, SHOP_TWO, 12.0, 0.03, 0.3),
                Sung(
                    Voice::Celesta,
                    "........ .....5.7 -....... .....5.6 -....... .....5.7 -....... ........",
                    12.0,
                    0.055,
                    0.4,
                ),
            ],
            hands: &[BOUNCE, KEYS],
            bass: HEELS,
            taps: &[BEADS, FINGERS, THUMP],
            force: 1.05,
            ..REST
        },
        Part {
            chords: "Dm7 G9sus C69 C69|G9sus",
            lines: &[Sung(Voice::Kalimba, "4.3.2.4. 5..2.... 3.5.8... -.......", 12.0, 0.12, 0.08)],
            hands: &[BOUNCE],
            bass: "R...f...",
            taps: &[BEADS, DROPS],
            force: 0.92,
            ..REST
        },
    ],
};

// ---- Star Map: glass, a slow heart, and a lot of room.

const STARS_ONE: Line = "3...6... 8...5... 7...3... 2....... 3...6... 9...8... 6...4... 5.......";
const STARS_TWO: Line = "5..3..8. 6....... 3..6..5. 7....... 4..2..6. 5...4... 2...7... 8.......";
const STARS_AGAIN: Line = "3...6.8. 8...5... 7..5.3.. 2....... 3...6.8. 9..8..6. 6...4... 5.......";
const STARS_SONG: Line = "6...8... 7...5... 5..7.... 8...7... 6..4.... 5...3... 6..8.... 9.......";
const STARS_BELOW: Line = "4...6... 5...2... 3..5.... 6...5... 4..2.... 3...1... 4..6.... 5.......";
const STARS_A: &str = "Am7 F69 C6 G6 Am7 Dm7 F69 G9sus";
const STARS_B: &str = "C/E F69 Am7 Em7 Dm7 F69 G9sus|G9 C69";
const STARS_C: &str = "F69 G6 Em7 Am7 Dm7 C/E F69 G9sus";
const ORBIT: Hands = Picks(Hand::Tines, "0.2.5.3.1.3.6.5.", 6.0, 0.075);
const DUST: Tap = Tap(Drum::Triangle, "5.......................3.......", 0.028, 0.55);
const HEART: Tap = Tap(Drum::Heart, "9..4............9..4............", 0.11, 0.0);
const BREATH: Tap = Tap(Drum::Shaker, "..3...5...3...6.", 0.17, 0.4);

pub(crate) const STAR_MAP: Piece = Piece {
    key: 2.0,
    bpm: 66.0,
    swing: 0.01,
    bar: 8,
    level: 1.18,
    own: None,
    form: &[
        Part {
            chords: "F69 G6 Am7 G9sus",
            hands: &[ORBIT],
            taps: &[DUST],
            pad: 0.9,
            force: 0.92,
            ..REST
        },
        Part {
            chords: STARS_A,
            lines: &[Sung(Voice::Glass, STARS_ONE, 12.0, 0.12, 0.08)],
            hands: &[ORBIT],
            taps: &[DUST],
            pad: 1.0,
            ..REST
        },
        Part {
            chords: STARS_B,
            lines: &[
                Sung(Voice::Glass, STARS_TWO, 12.0, 0.12, 0.08),
                Sung(
                    Voice::Harp,
                    "........ ....3.5. -....... ...3.5.7 -....... ........ ........ ..3.5.3.",
                    12.0,
                    0.055,
                    -0.4,
                ),
            ],
            hands: &[ORBIT],
            bass: "R.......",
            taps: &[DUST, HEART],
            pad: 1.0,
            ..REST
        },
        Part {
            chords: STARS_C,
            lines: &[
                Sung(Voice::Flute, STARS_SONG, 0.0, 0.068, 0.12),
                Sung(Voice::Reed, STARS_BELOW, 0.0, 0.04, -0.3),
            ],
            hands: &[ORBIT],
            bass: "R.....f.",
            taps: &[DUST, HEART, BREATH],
            pad: 1.1,
            ..REST
        },
        Part {
            chords: "F69 C/E Dm7 G9sus",
            lines: &[Sung(Voice::Harp, "3.5.8... 5.3.1... 4.6.8... 7.5.2...", 12.0, 0.08, 0.3)],
            taps: &[DUST],
            pad: 1.3,
            force: 0.9,
            ..REST
        },
        Part {
            chords: STARS_A,
            lines: &[
                Sung(Voice::Glass, STARS_AGAIN, 12.0, 0.115, 0.08),
                Sung(
                    Voice::Felt,
                    "........ ....5.3. -....... ....2.5. -....... ....6.4. -....... ....2.5.",
                    0.0,
                    0.08,
                    -0.3,
                ),
            ],
            hands: &[ORBIT],
            bass: "R.....f.",
            taps: &[DUST, HEART, BREATH],
            pad: 1.1,
            ..REST
        },
        Part {
            chords: STARS_B,
            lines: &[
                Sung(Voice::Glass, STARS_TWO, 12.0, 0.115, 0.08),
                Sung(Voice::Flute, STARS_TWO, 0.0, 0.045, 0.25),
                Sung(
                    Voice::Harp,
                    "........ ....3.5. -....... ...3.5.7 -....... ........ ........ ..3.5.3.",
                    12.0,
                    0.055,
                    -0.4,
                ),
            ],
            hands: &[ORBIT],
            bass: "R.....f.",
            taps: &[DUST, HEART, BREATH],
            pad: 1.2,
            force: 1.05,
            ..REST
        },
        Part {
            chords: "F69 Fm69 C69 C69|G9sus",
            lines: &[Sung(Voice::Glass, "....6... ....5... 3....... -.......", 12.0, 0.08, 0.08)],
            hands: &[ORBIT],
            taps: &[DUST],
            pad: 1.1,
            force: 0.88,
            ..REST
        },
    ],
};

// ---- Fresh Paint, for the theme store: quick colors, and a step to dance to.

const PAINT_ONE: Line = "..568..6 5...3..2 3..5.6.. ....4.2. ..568..9 8..7..5. 6.4...6. 5.......";
const PAINT_TWO: Line = "..568..6 5...3..2 3..5.6.8 ....6.5. ..568..9 8..7..5. 6.4.2.4. 3..2.1..";
const PAINT_SONG: Line = "8.....7. 6...3... 4..6..9. 8...6... 5...8... 9...8.5. 6.5.4.2. 5.......";
const PAINT_BELOW: Line = "6.....5. 3...1... 2..4..6. 6...4... 3...5... 5...5.2. 4.2.2.x. 2.......";
const PAINT_A: &str = "F69 Em7 Am7 Dm7|G13 F69 Em7|A7b9 Dm7 G9sus|G13";
const PAINT_B: &str = "F69 Em7 Am7 Dm7|G9sus F69 Em7|A7b9 Dm7|G9sus C69";
const PAINT_C: &str = "Am7 Am7 Dm7 Dm7 Fm69 Fm69 G9sus G9sus|G13";
const STABS: Hands = Strums(Hand::Tines, "x..x...o..x..x>.", 0.9, 0.004, 0.07);
const DABS: Hands = Picks(Hand::Marimba, "0.23.2.1..32.31.", 1.2, 0.075);
const DANCE: &str = "R..r.f..R..o.f.l";
const CLAPS: Tap = Tap(Drum::Snap, "....9.......9...", 0.26, 0.1);
const RUSH: Tap = Tap(Drum::Shaker, "7364836373648364", 0.26, 0.4);
const FLOOR: Tap = Tap(Drum::Heart, "9.....6...8.....9.....6...8...4.", 0.09, 0.0);
const WOOD: Tap = Tap(Drum::Stick, "......5....5......5.......5...5.", 0.13, -0.4);

pub(crate) const FRESH_PAINT: Piece = Piece {
    key: -5.0,
    bpm: 108.0,
    swing: 0.05,
    bar: 8,
    level: 0.95,
    own: None,
    form: &[
        Part {
            chords: "F69 Em7 Dm7 G9sus",
            hands: &[Picks(Hand::Marimba, "0.23.2.1..32.31.", 1.2, 0.13)],
            taps: &[Tap(Drum::Shaker, "3132413132324132", 0.13, 0.4)],
            ..REST
        },
        Part {
            chords: PAINT_A,
            lines: &[Sung(Voice::Vibes, PAINT_ONE, 12.0, 0.15, 0.08)],
            hands: &[STABS],
            bass: DANCE,
            taps: &[RUSH, FLOOR],
            ..REST
        },
        Part {
            chords: PAINT_B,
            lines: &[
                Sung(Voice::Vibes, PAINT_TWO, 12.0, 0.15, 0.08),
                Sung(
                    Voice::Celesta,
                    "........ .....5.7 -....... ........ ........ ........ ........ ....3.58",
                    12.0,
                    0.05,
                    0.4,
                ),
            ],
            hands: &[STABS, DABS],
            bass: DANCE,
            taps: &[RUSH, FLOOR, CLAPS],
            fill: true,
            ..REST
        },
        Part {
            chords: PAINT_C,
            lines: &[
                Sung(Voice::Flute, PAINT_SONG, 12.0, 0.07, 0.12),
                Sung(Voice::Reed, PAINT_BELOW, 12.0, 0.04, -0.3),
            ],
            hands: &[STABS],
            bass: "R..r..f.R..r..fl",
            taps: &[RUSH, FLOOR, CLAPS, WOOD],
            pad: 1.0,
            ..REST
        },
        Part {
            chords: PAINT_A,
            lines: &[
                Sung(Voice::Vibes, PAINT_TWO_START, 12.0, 0.15, 0.08),
                Sung(
                    Voice::Pizz,
                    "....5.5. ....7.7. ....5.5. ....6.6. ....5.5. ....7.7. ....6.6. ....7...",
                    0.0,
                    0.11,
                    -0.4,
                ),
            ],
            hands: &[STABS, DABS],
            bass: DANCE,
            taps: &[RUSH, FLOOR, CLAPS],
            ..REST
        },
        Part {
            chords: PAINT_C,
            lines: &[Sung(Voice::Celesta, PAINT_SONG, 12.0, 0.09, 0.15)],
            hands: &[Picks(Hand::Guitar, "02132132", 3.0, 0.12)],
            taps: &[Tap(Drum::Triangle, "5...............", 0.026, 0.5)],
            pad: 1.0,
            force: 0.92,
            fill: true,
            ..REST
        },
        Part {
            chords: PAINT_A,
            lines: &[
                Sung(Voice::Vibes, PAINT_ONE, 12.0, 0.145, 0.08),
                Sung(Voice::Flute, PAINT_ONE, 12.0, 0.03, 0.3),
            ],
            hands: &[STABS, DABS],
            bass: DANCE,
            taps: &[RUSH, FLOOR, CLAPS, WOOD],
            pad: 0.7,
            force: 1.03,
            ..REST
        },
        Part {
            chords: PAINT_B,
            lines: &[
                Sung(Voice::Vibes, PAINT_TWO, 12.0, 0.145, 0.08),
                Sung(Voice::Flute, PAINT_TWO, 12.0, 0.03, 0.3),
                Sung(
                    Voice::Celesta,
                    "........ .....5.7 -....... ........ ........ ........ ........ ....3.58",
                    12.0,
                    0.05,
                    0.4,
                ),
            ],
            hands: &[STABS, DABS],
            bass: DANCE,
            taps: &[RUSH, FLOOR, CLAPS, WOOD],
            pad: 0.7,
            force: 1.05,
            ..REST
        },
        Part {
            chords: "Dm7 G9sus C69 C69",
            hands: &[DABS],
            lines: &[Sung(Voice::Celesta, "..4.6... 5....... ..3.5... -.......", 12.0, 0.06, 0.3)],
            bass: "R..r..f.",
            taps: &[RUSH],
            force: 0.9,
            ..REST
        },
    ],
};
const PAINT_TWO_START: Line =
    "..568..6 5.5.3..2 3..5.6.8 ....4.2. ..568..9 8..7.75. 6.4...6. 5.......";

// ---- Window Light, for the game store: a slow look along the shelves.

const WINDOW_ONE: Line = "3.5.6..5 ....35.6 8..6..4. 5..4..2. 7..5..3. 6....5.. 4.6.9.7. 8.......";
const WINDOW_TWO: Line = "3.5.6.85 ....35.6 8..6..46 5..4..2. 7..5..35 6..8.5.. 4.6.9.75 8.......";
const WINDOW_SONG: Line = "6..8.... 5..8..9. 7....5.. 3.....5. 6..4..6. 9..7..5. 5.....3. 2.......";
const WINDOW_BELOW: Line =
    "4..6.... 3..5..5. 5....3.. 3.....3. 4..2..4. 6..5..2. 3.....1. x.......";
const WINDOW_A: &str = "C69 A7b9 Dm7 G9sus|G9 Em7 Am7 Dm7|G13 C69";
const WINDOW_C: &str = "F69 Fm69 Em7 A7b9 Dm7 Dm7|G13 C69 G9sus";
const LOUNGE: Hands = Strums(Hand::Tines, "x....o..x..o....", 2.6, 0.012, 0.072);
const SWEEP: Tap = Tap(Drum::Brush, "2...6...2...7..3", 0.18, -0.15);
const TICKS: Tap = Tap(Drum::Shaker, "5...7..45...7..4", 0.22, 0.4);
const SOFTLY: Tap = Tap(Drum::Heart, "9.........5.....9.....4.........", 0.1, 0.0);
const STROLL: &str = "R..f.r..R..f..l.";

pub(crate) const WINDOW_LIGHT: Piece = Piece {
    key: -4.0,
    bpm: 92.0,
    swing: 0.16,
    bar: 8,
    level: 1.0,
    own: None,
    form: &[
        Part {
            chords: "C69 A7b9 Dm7 G9sus",
            hands: &[LOUNGE],
            taps: &[Tap(Drum::Shaker, "2...4..22...4..2", 0.11, 0.4)],
            ..REST
        },
        Part {
            chords: WINDOW_A,
            lines: &[Sung(Voice::Felt, WINDOW_ONE, 12.0, 0.165, 0.05)],
            hands: &[LOUNGE],
            bass: STROLL,
            taps: &[TICKS],
            ..REST
        },
        Part {
            chords: WINDOW_A,
            lines: &[
                Sung(Voice::Felt, WINDOW_TWO, 12.0, 0.165, 0.05),
                Sung(
                    Voice::Vibes,
                    "........ ..5..... -....... ......5. -....... ........ ........ ...5.3.2",
                    12.0,
                    0.06,
                    0.4,
                ),
            ],
            hands: &[LOUNGE],
            bass: STROLL,
            taps: &[TICKS, SWEEP, SOFTLY],
            ..REST
        },
        Part {
            chords: WINDOW_C,
            lines: &[
                Sung(Voice::Vibes, WINDOW_SONG, 12.0, 0.14, 0.1),
                Sung(Voice::Reed, WINDOW_BELOW, 0.0, 0.055, -0.25),
            ],
            hands: &[LOUNGE],
            bass: "R....fR.",
            taps: &[TICKS, SWEEP, SOFTLY],
            pad: 0.9,
            ..REST
        },
        Part {
            chords: WINDOW_A,
            lines: &[
                Sung(Voice::Reed, WINDOW_ONE, 12.0, 0.07, 0.08),
                Sung(
                    Voice::Celesta,
                    "........ ..5..... -....... ......5. -....... ........ ........ ...5.3.2",
                    12.0,
                    0.05,
                    0.4,
                ),
            ],
            hands: &[Picks(Hand::Guitar, "0.21.3.20.13.2.1", 3.0, 0.12)],
            bass: STROLL,
            taps: &[TICKS, SOFTLY],
            force: 0.95,
            ..REST
        },
        Part {
            chords: WINDOW_C,
            lines: &[
                Sung(Voice::Vibes, WINDOW_SONG, 12.0, 0.14, 0.1),
                Sung(Voice::Flute, WINDOW_BELOW, 12.0, 0.045, -0.25),
            ],
            hands: &[LOUNGE],
            bass: "R....fR.",
            taps: &[TICKS, SWEEP, SOFTLY],
            pad: 1.0,
            ..REST
        },
        Part {
            chords: WINDOW_A,
            lines: &[
                Sung(Voice::Felt, WINDOW_TWO, 12.0, 0.16, 0.05),
                Sung(Voice::Vibes, WINDOW_ONE, 0.0, 0.06, 0.3),
            ],
            hands: &[LOUNGE],
            bass: STROLL,
            taps: &[TICKS, SWEEP, SOFTLY],
            pad: 0.7,
            force: 1.04,
            ..REST
        },
        Part {
            chords: "F69 Fm69 C69 C69|G9sus",
            lines: &[Sung(Voice::Vibes, "..6..8.. ..5..8.. 5....... -.......", 12.0, 0.09, 0.2)],
            hands: &[LOUNGE],
            bass: "R....f..",
            taps: &[TICKS],
            force: 0.9,
            ..REST
        },
    ],
};

// ---- Small Parade, for Pocket Plaza: everybody who came walks along.

const PARADE_ONE: Line = "1.3.5..5 6.5.2... 3.5.8..8 7.6.5... 6..8..6. 5..3..1. 2.3.4.6. 5...7...";
const PARADE_TWO: Line = "1.3.5..5 6.5.2... 3.5.8..9 8.7.5... 6..8..6. 5..3..1. 2.4.6.7. 8...-...";
const PARADE_SONG: Line = "8..8.7.6 5....3.. 6..6.5.4 3....... 8..8.9.8 6..6.t.. 5.6.7.8. 9...7...";
const PARADE_BELOW: Line =
    "6..6.5.3 3....x.. 4..4.3.1 1....... 6..6.6.6 t..t.2.. 2.4.5.6. 7...5...";
const PARADE_A: &str = "C69 G/B Am7 C/E F69 C/E Dm7 G9";
const PARADE_B: &str = "C69 G/B Am7 C/E F69 C/E Dm7|G9 C69";
const PARADE_C: &str = "Am7 Em7 F69 C69 Am7 D9 G9sus G9";
const MARCH: Hands = Strums(Hand::Ukulele, "..x...xo..x...x.", 0.8, 0.008, 0.115);
const FEET: &str = "R...f...R...f.l.";
const DRUMMER: Tap = Tap(Drum::Brush, "....6..3....7.44", 0.06, -0.1);
const BIG: Tap = Tap(Drum::Heart, "9.......8.......9.......8.....4.", 0.12, 0.0);
const HANDS: Tap = Tap(Drum::Snap, "....8.......8...", 0.09, 0.3);
const JINGLE: Tap = Tap(Drum::Shaker, "5.3.7.3.5.3.7.4.", 0.05, 0.4);

pub(crate) const SMALL_PARADE: Piece = Piece {
    key: -3.0,
    bpm: 120.0,
    swing: 0.1,
    bar: 8,
    level: 1.1,
    own: None,
    form: &[
        Part {
            chords: "C69 G/B Dm7 G9",
            hands: &[MARCH],
            bass: "R...f...",
            taps: &[Tap(Drum::Shaker, "2.1.3.1.2.1.3.2.", 0.09, 0.4)],
            ..REST
        },
        Part {
            chords: PARADE_A,
            lines: &[Sung(Voice::Flute, PARADE_ONE, 12.0, 0.075, 0.08)],
            hands: &[MARCH],
            bass: FEET,
            taps: &[JINGLE, BIG],
            ..REST
        },
        Part {
            chords: PARADE_B,
            lines: &[
                Sung(Voice::Flute, PARADE_TWO, 12.0, 0.075, 0.08),
                Sung(
                    Voice::Pizz,
                    "........ ....5.7. -....... ....3.5. -....... ....5.3. -....... ..5.3.5.",
                    12.0,
                    0.13,
                    -0.35,
                ),
            ],
            hands: &[MARCH],
            bass: FEET,
            taps: &[JINGLE, BIG, DRUMMER, HANDS],
            fill: true,
            ..REST
        },
        Part {
            chords: PARADE_C,
            lines: &[
                Sung(Voice::Marimba, PARADE_SONG, 0.0, 0.2, 0.1),
                Sung(Voice::Celesta, PARADE_SONG, 12.0, 0.035, 0.3),
                Sung(Voice::Reed, PARADE_BELOW, 0.0, 0.055, -0.3),
            ],
            hands: &[MARCH],
            bass: FEET,
            taps: &[JINGLE, BIG, DRUMMER, HANDS],
            pad: 0.8,
            ..REST
        },
        Part {
            chords: PARADE_B,
            lines: &[
                Sung(Voice::Kalimba, PARADE_TWO, 12.0, 0.165, 0.08),
                Sung(
                    Voice::Reed,
                    "3....... 2....... 1....... 3....... 4....... 3....... 4...4... 3.......",
                    0.0,
                    0.05,
                    -0.3,
                ),
            ],
            hands: &[MARCH],
            bass: FEET,
            taps: &[JINGLE, BIG, HANDS],
            ..REST
        },
        Part {
            chords: PARADE_C,
            lines: &[Sung(Voice::Celesta, PARADE_SONG, 12.0, 0.09, 0.15)],
            hands: &[Picks(Hand::Guitar, "02132132", 3.0, 0.12)],
            taps: &[Tap(Drum::Triangle, "5.......3.......", 0.026, 0.5)],
            pad: 1.0,
            force: 0.92,
            fill: true,
            ..REST
        },
        Part {
            chords: PARADE_A,
            lines: &[
                Sung(Voice::Flute, PARADE_ONE, 12.0, 0.07, 0.08),
                Sung(Voice::Marimba, PARADE_ONE, 12.0, 0.08, -0.2),
            ],
            hands: &[MARCH],
            bass: FEET,
            taps: &[JINGLE, BIG, DRUMMER, HANDS],
            pad: 0.7,
            force: 1.03,
            ..REST
        },
        Part {
            chords: PARADE_B,
            lines: &[
                Sung(Voice::Flute, PARADE_TWO, 12.0, 0.07, 0.08),
                Sung(Voice::Marimba, PARADE_TWO, 12.0, 0.08, -0.2),
                Sung(
                    Voice::Celesta,
                    "........ ....5.7. -....... ....3.5. -....... ....5.3. -....... ..5.3.5.",
                    12.0,
                    0.055,
                    0.4,
                ),
            ],
            hands: &[MARCH],
            bass: FEET,
            taps: &[JINGLE, BIG, DRUMMER, HANDS],
            pad: 0.7,
            force: 1.05,
            ..REST
        },
        Part {
            chords: "F69 C/E Dm7|G9 C69",
            lines: &[Sung(Voice::Pizz, "..6.8.6. ..5.3.1. 2.4.6.7. 8...5...", 0.0, 0.2, 0.1)],
            hands: &[MARCH],
            bass: "R...f...",
            taps: &[Tap(Drum::Shaker, "5.3.7.3.5.3.7.4.", 0.03, 0.4)],
            force: 0.92,
            ..REST
        },
    ],
};

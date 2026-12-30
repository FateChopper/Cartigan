//! Mario and the puzzles with him, on the Game Boy.

use super::super::super::sheet::Region::{America, Europe, Japan};
use super::super::super::{Bus, Gauge, Goal, Memory, Page, Part, Sheet};
use super::super::once;
use super::{BOTH, COLOR};

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Super Mario Land",
        systems: BOTH,
        titles: &[],
        bus: Bus::GameBoy,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, LAND),
        read: land,
        source: "github.com/kaspermeerts/supermarioland, wram.asm, hram.asm and bank0.asm",
    },
    Sheet {
        name: "Super Mario Land 2: 6 Golden Coins",
        systems: BOTH,
        titles: &["super mario land 2", "super mario land 2 six golden coins"],
        bus: Bus::GameBoy,
        regions: &[America, Europe],
        codes: &[],
        ask: |memory| once(memory, COINS),
        read: coins,
        source: "github.com/froggestspirit/marioland2, ram.asm and home.asm",
    },
    Sheet {
        name: "Super Mario Bros. Deluxe",
        systems: COLOR,
        titles: &["super mario bros dx", "super mario brothers deluxe"],
        bus: Bus::GameBoy,
        regions: &[America, Europe],
        codes: &[],
        ask: |memory| once(memory, DELUXE),
        read: deluxe,
        source: "github.com/KarisaAdvynia/smbdx-disasm, asm/RAMDefines.asm and asm/Bank00.asm",
    },
    Sheet {
        name: "Dr. Mario",
        systems: BOTH,
        titles: &["doctor mario"],
        bus: Bus::GameBoy,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, DOCTOR),
        read: doctor,
        source: "github.com/gbbolt/drmario-gbbolt, src/ram.inc",
    },
    Sheet {
        name: "Tetris",
        systems: BOTH,
        titles: &[],
        bus: Bus::GameBoy,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, TETRIS),
        read: tetris,
        source: "github.com/gbbolt/tetris-gbbolt, src/ram.inc",
    },
];

const LAND: &[Part] =
    &[(0xc0a0, 3), (0xda01, 2), (0xda15, 1), (0xff9f, 1), (0xffb2, 3), (0xfffa, 1)];

fn land(memory: &Memory) -> Option<Page> {
    // The menu and the demo set this. The later steps are the end of the game.
    if memory.byte(0xff9f)? != 0 || !matches!(memory.byte(0xffb3)?, 0x00..=0x0d | 0x11..=0x1b) {
        return None;
    }
    let level = memory.byte(0xffb4)?;
    let (world, part) = (level >> 4, level & 15);
    if !(1..=4).contains(&world) || !(1..=3).contains(&part) {
        return None;
    }
    let time = memory.decimal_back(0xda01, 2)?;
    if time > 400 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Lives", memory.decimal(0xda15, 1)?),
        Gauge::count("Coins", memory.decimal(0xfffa, 1)?),
        Gauge::count("Time", time),
        Gauge::count("Score", memory.decimal_back(0xc0a0, 3)?),
    ];
    let paused = memory.byte(0xffb2)? != 0;
    Some(Page { place: format!("World {world}-{part}"), gauges, paused, ..Page::default() })
}

const COINS: &[Part] = &[(0xa22c, 1), (0xa254, 2), (0xa262, 2), (0xa84d, 0x19), (0xff9b, 1)];

/// The zones by where the game keeps that their boss is beaten.
const ZONES: [(u32, &str); 6] = [
    (0xa84d, "Tree"),
    (0xa859, "Space"),
    (0xa856, "Macro"),
    (0xa851, "Pumpkin"),
    (0xa865, "Mario"),
    (0xa85f, "Turtle"),
];

fn coins(memory: &Memory) -> Option<Page> {
    // Only while a course is played, when the upper screen has the same numbers.
    if memory.byte(0xff9b)? != 4 {
        return None;
    }
    // Three digits, so the first of the four has to be empty.
    let (coins, time) = (memory.decimal_back(0xa262, 2)?, memory.decimal_back(0xa254, 2)?);
    if coins > 999 || time > 999 {
        return None;
    }
    let goals = ZONES
        .iter()
        .map(|(at, name)| Some(Goal { name, done: memory.byte(*at)? & 0x80 != 0 }))
        .collect::<Option<Vec<_>>>()?;
    let won = goals.iter().filter(|goal| goal.done).count();
    let gauges = vec![
        Gauge::count("Lives", memory.decimal(0xa22c, 1)?),
        Gauge::count("Coins", coins),
        Gauge::count("Time", time),
        Gauge::of("Golden coins", u32::try_from(won).ok()?, 6u8),
    ];
    Some(Page { place: "In a course".to_owned(), gauges, goals, ..Page::default() })
}

const DELUXE: &[Part] =
    &[(0xc160, 4), (0xc17a, 6), (0xc1a8, 1), (0xc1f2, 1), (0xc283, 1), (0xffb5, 1)];

fn deluxe(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // The map, a course coming up, playing, resting and losing a life.
    let step = at(0xffb5)?;
    if !matches!(step, 0x04..=0x0e) {
        return None;
    }
    // The races count other things, and courses that are played for a medal have no lives.
    if matches!(at(0xc1a8)?, 2 | 7) || at(0xc283)? != 0 {
        return None;
    }
    let (level, lives, coins) = (at(0xc163)?, at(0xc17f)?, at(0xc1f2)?);
    let (score, time) = (memory.number(0xc17a, 3)?, memory.word(0xc17d)?);
    if level > 51 || lives > 127 || coins > 99 || score > 999_999 || time > 999 {
        return None;
    }
    let world = usize::from(level / 4);
    // The Lost Levels have worlds with letters after the ninth.
    let world = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D"].get(world)?;
    let mut gauges = vec![
        Gauge::count("Lives", lives),
        Gauge::count("Coins", coins),
        Gauge::count("Score", score * 10),
    ];
    let plays = matches!(step, 0x0b | 0x0c);
    if plays {
        gauges.insert(2, Gauge::count("Time", time));
    }
    // An empty console looks like the start of the first course, but for the lives and the time.
    if lives == 0 && !plays {
        return None;
    }
    let place = format!("World {world}-{}", level % 4 + 1);
    Some(Page { place, gauges, paused: step == 0x0c, ..Page::default() })
}

const DOCTOR: &[Part] = &[(0xc0a0, 4), (0xc4f1, 1), (0xffab, 7), (0xffc2, 6), (0xffe4, 1)];

fn doctor(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    if at(0xc4f1)? != 1 || at(0xffe4)? != 0 {
        return None;
    }
    let speed = match at(0xffad)? {
        2 => "High speed",
        3 => "Medium speed",
        4 => "Low speed",
        _ => return None,
    };
    let (level, left) = (at(0xffc2)?, at(0xffc6)?);
    if level > 20 || left > 84 {
        return None;
    }
    let mut gauges = vec![Gauge::count("Viruses left", left), Gauge::count("Level", level)];
    if at(0xffb1)? == 0 {
        gauges.push(Gauge::count("Score", memory.decimal_back(0xc0a0, 4)?));
    } else {
        gauges.push(Gauge::count("Their viruses", at(0xffc7)?.min(84)));
    }
    let paused = at(0xffab)? != 0;
    Some(Page { place: speed.to_owned(), gauges, paused, ..Page::default() })
}

const TETRIS: &[Part] = &[(0xc0a0, 3), (0xff9e, 2), (0xffa9, 3), (0xffc0, 5), (0xffe1, 4)];

fn tetris(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // A piece falls, or the game was just lost. Demos look the same but for their mark.
    if !matches!(at(0xffe1)?, 0x00 | 0x01 | 0x0a) || at(0xffe4)? != 0 {
        return None;
    }
    let level = at(0xffa9)?;
    let lines = memory.decimal_back(0xff9e, 2)?;
    if level > 20 {
        return None;
    }
    let (place, gauges) = match at(0xffc0)? {
        0x37 => (
            "Type A",
            vec![
                Gauge::count("Score", memory.decimal_back(0xc0a0, 3)?),
                Gauge::count("Lines", lines),
                Gauge::count("Level", level),
            ],
        ),
        0x77 if lines <= 25 => (
            "Type B",
            vec![
                Gauge::count("Lines left", lines),
                Gauge::count("Level", level),
                Gauge::count("High", at(0xffc4)?.min(5)),
            ],
        ),
        _ => return None,
    };
    Some(Page { place: place.to_owned(), gauges, paused: at(0xffab)? != 0, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;

    fn numbers(page: &super::Page) -> Vec<(&'static str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    #[test]
    fn super_mario_land() {
        let name = "Super Mario Land (World) (Rev 1)";
        let mut puts = vec![
            (0xc0a0, vec![0x50, 0x34, 0x12]),
            (0xda01, vec![0x87, 0x03]),
            (0xda15, vec![0x12]),
            (0xffb2, vec![0, 0, 0x23]),
            (0xfffa, vec![0x45]),
        ];
        let land = page("GB", name, &puts).unwrap();
        assert_eq!(land.place, "World 2-3");
        let own = [("Lives", 12), ("Coins", 45), ("Time", 387), ("Score", 123_450)];
        assert_eq!(numbers(&land), own);
        puts.push((0xff9f, vec![0x28]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn super_mario_land_2() {
        let name = "Super Mario Land 2 - 6 Golden Coins (USA, Europe) (Rev 2)";
        let mut puts = vec![
            (0xa22c, vec![0x07]),
            (0xa254, vec![0x50, 0x02]),
            (0xa262, vec![0x34, 0x01]),
            (0xa851, vec![0x80]),
            (0xff9b, vec![4]),
        ];
        let land = page("GB", name, &puts).unwrap();
        let own = [("Lives", 7), ("Coins", 134), ("Time", 250), ("Golden coins", 1)];
        assert_eq!(numbers(&land), own);
        assert!(land.goals[3].done && land.goals[3].name == "Pumpkin");
        puts.push((0xff9b, vec![5]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn super_mario_bros_deluxe() {
        let name = "Super Mario Bros. Deluxe (USA, Europe) (Rev 1)";
        let mut puts = vec![
            (0xc163, vec![18]),
            (0xc17a, vec![0x10, 0x27, 0, 0x2c, 0x01, 5]),
            (0xc1f2, vec![33]),
            (0xffb5, vec![0x0b]),
        ];
        let deluxe = page("GBC", name, &puts).unwrap();
        assert_eq!(deluxe.place, "World 5-3");
        let own = [("Lives", 5), ("Coins", 33), ("Time", 300), ("Score", 100_000)];
        assert_eq!(numbers(&deluxe), own);
        puts.push((0xffb5, vec![0x19]));
        assert_eq!(page("GBC", name, &puts), None);
    }

    #[test]
    fn dr_mario() {
        let name = "Dr. Mario (World) (Rev 1)";
        let mut puts = vec![
            (0xc0a0, vec![0x00, 0x23, 0x01, 0]),
            (0xc4f1, vec![1]),
            (0xffad, vec![4]),
            (0xffc2, vec![11]),
            (0xffc6, vec![37]),
        ];
        let doctor = page("GB", name, &puts).unwrap();
        assert_eq!(doctor.place, "Low speed");
        assert_eq!(numbers(&doctor), [("Viruses left", 37), ("Level", 11), ("Score", 12_300)]);
        puts.push((0xffe4, vec![1]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn tetris() {
        let name = "Tetris (World) (Rev 1)";
        let mut puts = vec![
            (0xc0a0, vec![0x56, 0x34, 0x12]),
            (0xff9e, vec![0x28, 0x01]),
            (0xffa9, vec![9]),
            (0xffc0, vec![0x37]),
        ];
        let first = page("GB", name, &puts).unwrap();
        assert_eq!(numbers(&first), [("Score", 123_456), ("Lines", 128), ("Level", 9)]);
        puts.extend([(0xff9e, vec![0x17, 0]), (0xffc0, vec![0x77]), (0xffc4, vec![3])]);
        let second = page("GB", name, &puts).unwrap();
        assert_eq!(numbers(&second), [("Lines left", 17), ("Level", 9), ("High", 3)]);
        // The title, and the demo.
        puts.push((0xffe1, vec![7]));
        assert_eq!(page("GB", name, &puts), None);
        puts.extend([(0xffe1, vec![0]), (0xffe4, vec![2])]);
        assert_eq!(page("GB", name, &puts), None);
    }
}

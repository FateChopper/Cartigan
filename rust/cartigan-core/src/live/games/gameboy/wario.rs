//! Wario on the Game Boy.

use super::super::super::sheet::Region::{America, Europe, Japan};
use super::super::super::{Bus, Gauge, Goal, Memory, Page, Part, Sheet};
use super::super::once;
use super::{BOTH, COLOR};

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Wario Land: Super Mario Land 3",
        systems: BOTH,
        titles: &["wario land", "super mario land 3 wario land", "super mario land 3"],
        bus: Bus::GameBoy,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, FIRST),
        read: first,
        source: "github.com/Kak2X/wl, src/memory.asm, src/constants.asm and src/bank01.asm",
    },
    Sheet {
        name: "Wario Land 3",
        systems: COLOR,
        titles: &["wario land iii"],
        bus: Bus::GameBoy,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, THIRD),
        read: third,
        source: "github.com/ElectroDeoxys/warioland3, src/ram/wram.asm and src/constants",
    },
];

const FIRST: &[Part] = &[(0xa804, 12), (0xa8c3, 4), (0xa908, 1), (0xa964, 2), (0xa97a, 2)];

/// The course that each number stands for. The game counts them in another order.
const COURSES: [u8; 43] = [
    26, 33, 15, 20, 16, 10, 7, 1, 17, 12, 13, 29, 4, 9, 3, 2, 8, 11, 35, 34, 30, 21, 22, 1, 19, 5,
    36, 24, 25, 32, 27, 28, 18, 14, 38, 39, 3, 37, 31, 23, 40, 6, 31,
];

/// The treasures by their letters, in the order of the bits.
const TREASURES: [(u8, &str); 15] = [
    (5, "A"),
    (11, "B"),
    (1, "C"),
    (12, "D"),
    (15, "E"),
    (3, "F"),
    (13, "G"),
    (7, "H"),
    (2, "I"),
    (14, "J"),
    (10, "K"),
    (9, "L"),
    (8, "M"),
    (6, "N"),
    (4, "O"),
];

fn first(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // The map, coming in, playing, what comes after that, the doors and the treasure room.
    let step = at(0xa8c3)?;
    if !matches!(step, 1..=8 | 10..=12) || at(0xa8c6)? != 0 {
        return None;
    }
    let (level, hearts, lives) =
        (at(0xa804)?, memory.decimal(0xa808, 1)?, memory.decimal(0xa809, 1)?);
    let treasures = memory.number(0xa80e, 2)?;
    // The lowest bit belongs to no treasure.
    if at(0xa80a)? > 4 || treasures & 1 != 0 {
        return None;
    }
    let plays = matches!(step, 3 | 10 | 12);
    let mut gauges = vec![Gauge::count("Lives", lives), Gauge::count("Hearts", hearts)];
    if plays {
        gauges.push(Gauge::count("Coins", memory.decimal(0xa97a, 2)?));
        gauges.push(Gauge::count("Time", memory.decimal(0xa964, 2)?));
    }
    gauges.push(Gauge::count("Coins in all", memory.decimal(0xa805, 3)?));
    let done = |bit: u8| treasures >> bit & 1 != 0;
    let goals: Vec<_> =
        TREASURES.iter().map(|(bit, name)| Goal { name, done: done(*bit) }).collect();
    let won = goals.iter().filter(|goal| goal.done).count();
    gauges.push(Gauge::of("Treasures", u32::try_from(won).ok()?, 15u8));
    let place = match COURSES.get(usize::from(level)) {
        Some(course) if plays => format!("Course {course}"),
        _ => String::new(),
    };
    Some(Page { place, gauges, goals, paused: plays && at(0xa908)? != 0, ..Page::default() })
}

const THIRD: &[Part] = &[(0xc09b, 1), (0xca04, 3), (0xca39, 5), (0xca5b, 2)];

/// What lies in every course, in the order of the bits.
const COURSE: [&str; 8] = [
    "Gray key",
    "Red key",
    "Green key",
    "Blue key",
    "Gray treasure",
    "Red treasure",
    "Green treasure",
    "Blue treasure",
];

fn third(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // The map, a course, the end of one, the pause, golf, the help and a key that was found.
    let step = at(0xc09b)?;
    if !matches!(step, 1..=5 | 7 | 8) {
        return None;
    }
    let (coins, treasures) = (memory.decimal(0xca04, 2)?, memory.decimal(0xca39, 2)?);
    let (musical, power) = (at(0xca5c)?, at(0xca3c)?);
    if coins > 999 || treasures > 100 || musical > 8 || power > 9 || at(0xca06)? >= 200 {
        return None;
    }
    let night = at(0xca3b)? & 1 != 0;
    let inside = matches!(step, 2 | 4 | 7 | 8);
    let mut gauges = vec![Gauge::count("Coins", coins), Gauge::of("Treasures", treasures, 100u8)];
    let mut goals = Vec::new();
    if inside {
        gauges.insert(1, Gauge::of("Musical coins", musical, 8u8));
        let found = at(0xca5b)?;
        let goal = |(bit, name): (usize, &&'static str)| Goal { name, done: found >> bit & 1 != 0 };
        goals.extend(COURSE.iter().enumerate().map(goal));
    }
    let place = match (inside, night) {
        (true, false) => "In a course by day",
        (true, true) => "In a course by night",
        (false, false) => "The map by day",
        (false, true) => "The map by night",
    };
    let paused = matches!(step, 4 | 7);
    Some(Page { place: place.to_owned(), gauges, goals, paused, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;

    fn numbers(page: &super::Page) -> Vec<(&'static str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    #[test]
    fn wario_land() {
        let name = "Wario Land - Super Mario Land 3 (World)";
        let mut puts = vec![
            (0xa804, vec![6, 0x01, 0x23, 0x45, 0x27, 0x05, 2]),
            (0xa80e, vec![0b10, 0b1]),
            (0xa8c3, vec![3]),
            (0xa964, vec![0x02, 0x50]),
            (0xa97a, vec![0x01, 0x07]),
        ];
        let land = page("GB", name, &puts).unwrap();
        assert_eq!(land.place, "Course 7");
        let own = [
            ("Lives", 5),
            ("Hearts", 27),
            ("Coins", 107),
            ("Time", 250),
            ("Coins in all", 12_345),
            ("Treasures", 2),
        ];
        assert_eq!(numbers(&land), own);
        let won: Vec<_> =
            land.goals.iter().filter(|goal| goal.done).map(|goal| goal.name).collect();
        assert_eq!(won, ["C", "M"]);
        // The title, and the demo.
        puts.push((0xa8c3, vec![0]));
        assert_eq!(page("GB", name, &puts), None);
        puts.push((0xa8c3, vec![3, 0, 0, 4]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn wario_land_3() {
        let name = "Wario Land 3 (World) (En,Ja)";
        let mut puts = vec![
            (0xc09b, vec![2]),
            (0xca04, vec![0x01, 0x50, 30]),
            (0xca39, vec![0x00, 0x42, 1, 3]),
            (0xca5b, vec![0b1_0001, 6]),
        ];
        let land = page("GBC", name, &puts).unwrap();
        assert_eq!(land.place, "In a course by night");
        assert_eq!(numbers(&land), [("Coins", 150), ("Musical coins", 6), ("Treasures", 42)]);
        assert!(land.goals[0].done && land.goals[4].done && !land.goals[5].done);
        puts.push((0xc09b, vec![0]));
        assert_eq!(page("GBC", name, &puts), None);
    }
}

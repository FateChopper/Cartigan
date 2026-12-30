//! Shorter games of the Game Boy.

use super::super::super::sheet::Region::{America, Europe, Japan};
use super::super::super::{Bus, Gauge, Goal, Memory, Page, Part, Shape, Sheet};
use super::super::once;
use super::BOTH;

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Mega Man: Dr. Wily's Revenge",
        systems: BOTH,
        titles: &["megaman dr wilys revenge", "mega man", "mega man 1", "mega man i"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, WILY),
        read: wily,
        source: "github.com/turboboy215/mmwr, ram/wram.asm and engine/hud.asm",
    },
    Sheet {
        name: "DuckTales",
        systems: BOTH,
        titles: &["disneys ducktales", "duck tales"],
        bus: Bus::GameBoy,
        regions: &[America, Europe],
        codes: &[],
        ask: |memory| once(memory, DUCKS),
        read: ducks,
        source: "github.com/RussianManSMWC/DuckTales-of-Disassembly-GB, Defines/RAM.asm and Banks",
    },
    Sheet {
        name: "Motocross Maniacs",
        systems: BOTH,
        titles: &[],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, MOTOCROSS),
        read: motocross,
        source: "github.com/gbbolt/motocross-gbbolt, src/ram.inc",
    },
    Sheet {
        name: "Alleyway",
        systems: BOTH,
        titles: &[],
        bus: Bus::GameBoy,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, ALLEYWAY),
        read: alleyway,
        source: "github.com/gbbolt/alleyway-gbbolt, src/ram.inc",
    },
];

const WILY: &[Part] = &[(0xc108, 1), (0xd802, 1), (0xdf95, 1), (0xdfa0, 14)];

/// What Mega Man fires, in the order of its energy. The first has the energy of himself.
const WEAPONS: [&str; 11] = [
    "Mega Buster",
    "Rolling Cutter",
    "Thunder Beam",
    "Ice Slasher",
    "Fire Storm",
    "Carry",
    "Atomic Fire",
    "Time Stopper",
    "Quick Boomerang",
    "Bubble Lead",
    "Mirror Buster",
];

fn wily(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // Alive, and going down. The game counts the life that is being played too.
    let lives = at(0xc108)?;
    if !(1..=3).contains(&at(0xd802)?) || !(1..=10).contains(&lives) {
        return None;
    }
    // Each stroke on the upper screen is eight.
    let strokes = |own: u8| (own <= 0x98).then(|| own.div_ceil(8));
    let chosen = at(0xdfa0)?;
    let weapon = WEAPONS.get(usize::from(chosen))?;
    let mut gauges = vec![Gauge::bar("Energy", strokes(at(0xdfa3)?)?, 19u8)];
    if chosen > 0 {
        gauges.push(Gauge::bar(weapon, strokes(at(0xdfa3 + u32::from(chosen))?)?, 19u8));
    }
    gauges.push(Gauge::count("Lives", lives - 1));
    let beaten = at(0xdf95)?;
    let goals = ["Cut Man", "Ice Man", "Elec Man", "Fire Man"]
        .into_iter()
        .enumerate()
        .map(|(bit, name)| Goal { name, done: beaten >> bit & 1 != 0 })
        .collect();
    Some(Page { gauges, goals, ..Page::default() })
}

const DUCKS: &[Part] = &[(0xc625, 10), (0xca10, 13)];

const LANDS: [&str; 6] =
    ["The Amazon", "Transylvania", "African Mines", "The Himalayas", "The Moon", "Dracula Duck"];

fn ducks(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    if at(0xc625)? != 2 {
        return None;
    }
    let place = LANDS.get(usize::from(at(0xc628)?))?;
    let (most, health, lives) = (at(0xca1b)?, at(0xca1c)?, memory.decimal(0xca1a, 1)?);
    if !(2..=12).contains(&most) || health > most || lives > 9 {
        return None;
    }
    // Two for each heart. The upper screen shows half of one as a whole.
    let hearts =
        Gauge { shape: Shape::Hearts(1), ..Gauge::of("Health", health.div_ceil(2), most / 2) };
    let gauges = vec![
        hearts,
        Gauge::count("Lives", lives),
        Gauge::count("Money", memory.decimal(0xca16, 4)?),
        Gauge::count("Time", memory.decimal(0xca10, 2)?),
    ];
    let beaten = memory.bytes(0xc62a, 5)?;
    let goals =
        LANDS.iter().zip(beaten).map(|(name, beaten)| Goal { name, done: *beaten != 0 }).collect();
    Some(Page { place: (*place).to_owned(), gauges, goals, ..Page::default() })
}

const MOTOCROSS: &[Part] = &[(0xc006, 1), (0xc018, 2), (0xc792, 1), (0xc7a8, 1), (0xc881, 2)];

fn motocross(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let course = at(0xc018)?;
    if at(0xc006)? != 5 || !(1..=8).contains(&course) {
        return None;
    }
    let (seconds, minutes) = (memory.decimal(0xc881, 1)?, memory.decimal(0xc882, 1)?);
    let (nitro, laps) = (at(0xc792)?, at(0xc7a8)?);
    if seconds > 59 || minutes > 9 || laps > 1 {
        return None;
    }
    let mut gauges = vec![Gauge::clock("Time left", minutes * 60 + seconds)];
    // Against the computer there is no end of them.
    if nitro < 100 {
        gauges.push(Gauge::count("Nitro", nitro));
    }
    gauges.push(Gauge::of("Lap", 2 - laps, 2u8));
    Some(Page { place: format!("Course {course}"), gauges, ..Page::default() })
}

const ALLEYWAY: &[Part] = &[(0xca44, 5), (0xffa4, 7), (0xffca, 4)];

fn alleyway(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // From the start of a stage to the end of the game, and the pause. The demo has no number.
    let step = at(0xffa4)?;
    let (balls, stage) = (at(0xca44)?, at(0xca46)?);
    if !matches!(step, 4..=9 | 11 | 12) || balls > 9 || !(1..=99).contains(&stage) {
        return None;
    }
    let bonus = at(0xffaa)? == 1;
    let mut gauges = vec![
        Gauge::count("Balls left", balls),
        Gauge::count("Score", memory.word(0xffca)?),
        Gauge::count("Top score", memory.word(0xffcc)?),
    ];
    if bonus {
        gauges.insert(1, Gauge::count("Time", at(0xca48)?));
    }
    let place = if bonus { "Bonus stage".to_owned() } else { format!("Stage {stage}") };
    Some(Page { place, gauges, paused: step == 12, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;

    fn numbers(page: &super::Page) -> Vec<(&'static str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    #[test]
    fn dr_wilys_revenge() {
        let name = "Mega Man - Dr. Wily's Revenge (USA)";
        let mut puts = vec![
            (0xc108, vec![3]),
            (0xd802, vec![1]),
            (0xdf95, vec![0b100]),
            (0xdfa0, vec![2, 0, 0, 0x90, 0, 0x41]),
        ];
        let wily = page("GB", name, &puts).unwrap();
        assert_eq!(numbers(&wily), [("Energy", 18), ("Thunder Beam", 9), ("Lives", 2)]);
        assert!(wily.goals[2].done && !wily.goals[3].done);
        puts.push((0xc108, vec![0]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn ducktales() {
        let name = "DuckTales (World)";
        let mut puts = vec![
            (0xc625, vec![2, 1, 0, 4, 0, 0, 1]),
            (0xca10, vec![0x02, 0x45]),
            (0xca16, vec![0x01, 0x23, 0x40, 0x00, 0x02, 8, 5]),
        ];
        let ducks = page("GB", name, &puts).unwrap();
        assert_eq!(ducks.place, "The Moon");
        let own = [("Health", 3), ("Lives", 2), ("Money", 1_234_000), ("Time", 245)];
        assert_eq!((numbers(&ducks), ducks.gauges[0].most), (own.to_vec(), 4));
        assert!(ducks.goals[1].done && !ducks.goals[0].done);
        puts.push((0xc625, vec![1]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn motocross_maniacs() {
        let name = "Motocross Maniacs (USA)";
        let mut puts = vec![
            (0xc006, vec![5]),
            (0xc018, vec![3]),
            (0xc792, vec![4]),
            (0xc7a8, vec![1]),
            (0xc881, vec![0x35, 0x01]),
        ];
        let race = page("GB", name, &puts).unwrap();
        assert_eq!(race.place, "Course 3");
        assert_eq!(numbers(&race), [("Time left", 95), ("Nitro", 4), ("Lap", 1)]);
        puts.push((0xc006, vec![1]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn alleyway() {
        let mut puts = vec![
            (0xca44, vec![3, 7, 6]),
            (0xffa4, vec![6]),
            (0xffca, vec![0xe8, 0x03, 0xd0, 0x07]),
        ];
        let stage = page("GB", "Alleyway (World)", &puts).unwrap();
        assert_eq!(stage.place, "Stage 6");
        assert_eq!(numbers(&stage), [("Balls left", 3), ("Score", 1000), ("Top score", 2000)]);
        // The demo.
        puts.push((0xca46, vec![0xff]));
        assert_eq!(page("GB", "Alleyway (World)", &puts), None);
    }
}

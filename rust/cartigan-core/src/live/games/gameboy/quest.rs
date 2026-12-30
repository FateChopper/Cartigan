//! Long journeys on the Game Boy.

use super::super::super::sheet::Region::{America, Europe, Japan};
use super::super::super::{Bus, Chart, Gauge, Mate, Memory, Page, Part, Sheet, Stock};
use super::super::once;
use super::{BOTH, COLOR};

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Metroid II: Return of Samus",
        systems: BOTH,
        titles: &["metroid ii", "metroid 2", "metroid 2 return of samus"],
        bus: Bus::GameBoy,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, METROID),
        read: metroid,
        source: "github.com/metroidret/M2RoS, SRC/ram/wram.asm and SRC/ram/hram.asm",
    },
    Sheet {
        name: "Final Fantasy Adventure",
        systems: BOTH,
        titles: &[],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, ADVENTURE),
        read: adventure,
        source: "github.com/daid/FFA-Disassembly, src/memory.asm and src/bank00.asm",
    },
    Sheet {
        name: "Dragon Warrior Monsters",
        systems: COLOR,
        titles: &[],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: monsters_parts,
        read: monsters,
        source: "github.com/gbbolt/dwm-gbbolt, src/ram.inc and assets/_dwm.py",
    },
    Sheet {
        name: "Quest RPG: Brian's Journey",
        systems: COLOR,
        titles: &["quest rpg", "quest brians journey"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, BRIAN),
        read: brian,
        source: "github.com/CanadaX21/quest-brians-journey, docs/MEMORY.md and docs/ARCHITECTURE.md",
    },
];

const METROID: &[Part] = &[(0xd050, 9), (0xd081, 0x1a), (0xff9b, 1), (0xffc0, 4)];

fn metroid(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // Playing, dying, resting, and saving.
    let step = at(0xff9b)?;
    if !matches!(step, 4 | 6 | 8 | 9) {
        return None;
    }
    // The numbers as the upper screen has them. They run after those that count.
    let (tanks, full) = (u32::from(at(0xd050)?), u32::from(at(0xd085)?));
    let energy = full * 100 + memory.decimal(0xd084, 1)?;
    let (missiles, most) = (memory.decimal_back(0xd086, 2)?, memory.decimal_back(0xd081, 2)?);
    let left = memory.decimal(0xd09a, 1)?;
    if tanks > 5 || energy > tanks * 100 + 99 || missiles > most || most > 999 || left > 47 {
        return None;
    }
    // Seven maps of sixteen by sixteen screens. Which one it is, the bank of its data says.
    let bank = at(0xd058)?;
    let (down, across) = (at(0xffc1)?, at(0xffc3)?);
    if !(9..=15).contains(&bank) || down > 15 || across > 15 {
        return None;
    }
    let along = |screen: u8, own: u8| f32::from(screen) + f32::from(own) / 256.0;
    let chart = Chart {
        land: false,
        key: u16::from(bank),
        size: (16, 16),
        at: (along(across, at(0xffc2)?), along(down, at(0xffc0)?)),
        seen: None,
        room: None,
    };
    let gauges = vec![
        Gauge::bar("Energy", energy, tanks * 100 + 99),
        Gauge::of("Missiles", missiles, most),
        Gauge::count("Metroids left", left),
    ];
    let place = "SR388".to_owned();
    Some(Page { place, chart: Some(chart), gauges, paused: step == 8, ..Page::default() })
}

const ADVENTURE: &[Part] = &[(0xc3f5, 7), (0xd7b2, 0x13)];

fn adventure(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let word = |own: u32| memory.word(own);
    let (health, most) = (word(0xd7b2)?, word(0xd7b4)?);
    let (mana, full) = (word(0xd7b6)?, word(0xd7b8)?);
    let level = at(0xd7ba)?;
    if !(1..=999).contains(&most) || health > most || full > 99 || mana > full {
        return None;
    }
    if !(1..=99).contains(&level) {
        return None;
    }
    let map = u16::from(at(0xc3f5)?);
    let (across, down, high, wide) = (at(0xc3f6)?, at(0xc3f7)?, at(0xc3fa)?, at(0xc3fb)?);
    // Rooms that stand alone need no map.
    let real = (wide > 1 || high > 1) && across < wide && down < high;
    let chart = real.then(|| Chart {
        land: true,
        key: map,
        size: (wide, high),
        at: (f32::from(across) + 0.5, f32::from(down) + 0.5),
        seen: None,
        room: None,
    });
    let gauges = vec![
        Gauge::bar("HP", health, most),
        Gauge::of("MP", mana, full),
        Gauge::count("Level", level),
        Gauge::count("Gold", word(0xd7be)?),
    ];
    Some(Page { chart, gauges, ..Page::default() })
}

/// Of the twenty monsters that the player can have, so much of each.
const MONSTER: usize = 0x64;

/// The monsters that come along, up to three, by where they are.
fn followers(memory: &Memory) -> Option<Vec<u32>> {
    let count = usize::from(memory.byte(0xca8d)?);
    let slots = memory.bytes(0xca8e, 3)?.get(..count)?;
    slots.iter().map(|slot| (*slot < 20).then(|| 0xcac1 + 0x95 * u32::from(*slot))).collect()
}

fn monsters_parts(memory: &Memory) -> Vec<Part> {
    let parts = once(memory, &[(0xc88a, 1), (0xc939, 1), (0xc969, 1), (0xca42, 12), (0xca8d, 4)]);
    if !parts.is_empty() {
        return parts;
    }
    let own = followers(memory).unwrap_or_default();
    own.into_iter().filter(|at| !memory.has(*at)).map(|at| (at, MONSTER)).collect()
}

/// A letter of this game, or nothing for the end of a name.
fn letter(byte: u8) -> Option<char> {
    Some(match byte {
        0x1a..=0x23 => char::from(b'0' + (byte - 0x1a)),
        0x24..=0x3d => char::from(b'A' + (byte - 0x24)),
        0x3e..=0x57 => char::from(b'a' + (byte - 0x3e)),
        0x5c => '\'',
        0x5f => '.',
        0x62 => ' ',
        0x63 => '!',
        0x64 => '?',
        0x9c => '-',
        _ => return None,
    })
}

fn monsters(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // Not the title, and somebody has a name.
    if at(0xc88a)? == 0 || at(0xc88a)? > 12 {
        return None;
    }
    letter(at(0xca42)?)?;
    let gold = memory.number(0xca4b, 3)?;
    if gold > 999_999 {
        return None;
    }
    let mate = |own: u32| {
        let name: String =
            memory.bytes(own + 1, 4)?.iter().map_while(|byte| letter(*byte)).collect();
        if at(own + 0x63)? != 0 {
            return Some(Mate { name: "Egg".to_owned(), level: 0, health: Stock::default() });
        }
        let level = u16::from(at(own + 0x4b)?);
        let health = Stock { now: memory.word(own + 0x50)?, most: memory.word(own + 0x52)? };
        let sound = (1..=99).contains(&level) && health.most <= 999 && health.now <= health.most;
        sound.then_some(Mate { name, level, health })
    };
    let team = followers(memory)?.into_iter().map(mate).collect::<Option<Vec<_>>>()?;
    let place = if at(0xc969)? != 0 {
        format!("Behind a gate, floor {}", u16::from(at(0xc939)?) + 1)
    } else {
        String::new()
    };
    Some(Page { place, gauges: vec![Gauge::count("Gold", gold)], team, ..Page::default() })
}

const BRIAN: &[Part] = &[(0xc100, 8), (0xc10e, 4), (0xd586, 1)];

fn brian(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let word = |own: u32| memory.word(own);
    // Walking, coming into a battle, the battle, and the menu.
    let step = at(0xd586)?;
    if !(1..=4).contains(&step) {
        return None;
    }
    let (full, mana, most, health) = (word(0xc100)?, word(0xc102)?, word(0xc104)?, word(0xc106)?);
    if !(1..=499).contains(&most) || health > most || full > 499 || mana > full {
        return None;
    }
    let mut gauges = vec![Gauge::bar("HP", health, most), Gauge::of("MP", mana, full)];
    for (own, name) in (0xc10e..).zip(["Fire", "Wind", "Water", "Earth"]) {
        gauges.push(Gauge::count(name, at(own)?));
    }
    let place = if matches!(step, 2 | 3) { "Battle" } else { "" }.to_owned();
    Some(Page { place, gauges, paused: step == 4, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;

    fn numbers(page: &super::Page) -> Vec<(&'static str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    #[test]
    fn metroid_2() {
        let name = "Metroid II - Return of Samus (World)";
        let mut puts = vec![
            (0xd050, vec![2]),
            (0xd058, vec![0x0b]),
            (0xd081, vec![0x40, 0x01]),
            (0xd084, vec![0x35, 1, 0x28, 0x01]),
            (0xd09a, vec![0x39]),
            (0xff9b, vec![4]),
            (0xffc0, vec![128, 7, 64, 12]),
        ];
        let metroid = page("GB", name, &puts).unwrap();
        let chart = metroid.chart.as_ref().unwrap();
        assert_eq!((chart.key, chart.at), (11, (12.25, 7.5)));
        let own = [("Energy", 135), ("Missiles", 128), ("Metroids left", 39)];
        assert_eq!((numbers(&metroid), metroid.gauges[0].most), (own.to_vec(), 299));
        puts.push((0xff9b, vec![1]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn final_fantasy_adventure() {
        let name = "Final Fantasy Adventure (USA)";
        let own = [44, 1, 0x5e, 1, 12, 0, 20, 0, 23, 0, 0, 0, 0xd2, 0x04];
        let mut puts = vec![(0xc3f5, vec![0, 5, 9, 0, 0, 16, 16]), (0xd7b2, own.to_vec())];
        let adventure = page("GB", name, &puts).unwrap();
        let own = [("HP", 300), ("MP", 12), ("Level", 23), ("Gold", 1234)];
        assert_eq!(numbers(&adventure), own);
        assert_eq!(adventure.chart.map(|chart| chart.at), Some((5.5, 9.5)));
        // A room of its own has no map.
        puts.push((0xc3f5, vec![4, 0, 0, 0, 0, 1, 1]));
        assert_eq!(page("GB", name, &puts).unwrap().chart, None);
        puts.push((0xd7ba, vec![0]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn dragon_warrior_monsters() {
        let name = "Dragon Warrior Monsters (USA, Europe) (SGB Enhanced) (GB Compatible)";
        // The second of all monsters and the fourth come along.
        let (one, two) = (0xcac1 + 0x95, 0xcac1 + 3 * 0x95);
        let mut puts = vec![
            (0xc88a, vec![1]),
            (0xc939, vec![2]),
            (0xc969, vec![1]),
            (0xca42, vec![0x37]),
            (0xca4b, vec![0x10, 0x27, 0]),
            (0xca8d, vec![2, 1, 3, 0xff]),
            (one + 1, vec![0x36, 0x49, 0x3e, 0xf0]),
            (one + 0x4b, vec![14]),
            (one + 0x50, vec![50, 0, 60, 0]),
            (two + 1, vec![0x24, 0x25, 0x26, 0x27]),
            (two + 0x4b, vec![7]),
            (two + 0x50, vec![0, 0, 33, 0]),
        ];
        let monsters = page("GBC", name, &puts).unwrap();
        assert_eq!(monsters.place, "Behind a gate, floor 3");
        assert_eq!(numbers(&monsters), [("Gold", 10_000)]);
        let names: Vec<_> = monsters.team.iter().map(|mate| mate.name.as_str()).collect();
        assert_eq!(names, ["Sla", "ABCD"]);
        assert_eq!((monsters.team[0].level, monsters.team[1].health.most), (14, 33));
        // The title, and a monster that isn't there.
        puts.push((0xc88a, vec![0]));
        assert_eq!(page("GBC", name, &puts), None);
        puts.extend([(0xc88a, vec![1]), (0xca8e, vec![99])]);
        assert_eq!(super::monsters(&super::Memory::new(super::Bus::GameBoy)), None);
    }

    #[test]
    fn quest_brians_journey() {
        let name = "Quest RPG - Brian's Journey (USA)";
        let mut puts = vec![
            (0xc100, vec![20, 0, 15, 0, 60, 0, 44, 0]),
            (0xc10e, vec![3, 1, 2, 4]),
            (0xd586, vec![3]),
        ];
        let quest = page("GBC", name, &puts).unwrap();
        assert_eq!((quest.place.as_str(), quest.gauges[0].now), ("Battle", 44));
        assert_eq!((quest.gauges[5].name, quest.gauges[5].now), ("Earth", 4));
        puts.push((0xd586, vec![5]));
        assert_eq!(page("GBC", name, &puts), None);
    }
}

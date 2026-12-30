//! Donkey Kong on the Game Boy.

use super::super::super::sheet::Region::{America, Europe, Japan};
use super::super::super::{Bus, Gauge, Goal, Memory, Page, Part, Sheet};
use super::super::once;
use super::{BOTH, COLOR, some};

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Donkey Kong Land 2",
        systems: BOTH,
        titles: &["donkey kong land ii"],
        bus: Bus::GameBoy,
        regions: &[America, Europe],
        codes: &[],
        ask: |memory| once(memory, SECOND),
        read: second,
        source: "github.com/GamingFanboy365/dkl2-disasm, config/ram and docs/save.md",
    },
    Sheet {
        name: "Donkey Kong Land III",
        systems: BOTH,
        titles: &["donkey kong land 3"],
        bus: Bus::GameBoy,
        regions: &[America, Europe],
        codes: &[],
        ask: |memory| once(memory, &third_parts(0)),
        read: |memory| third(memory, 0),
        source: "github.com/GamingFanboy365/dkl3-disasm, src/ram.asm and its list of the memory",
    },
    Sheet {
        name: "Donkey Kong GB: Dinky Kong & Dixie Kong",
        systems: COLOR,
        titles: &["donkey kong gb"],
        bus: Bus::GameBoy,
        regions: &[Japan],
        codes: &[],
        ask: |memory| once(memory, &third_parts(1)),
        read: |memory| third(memory, 1),
        source: "github.com/GamingFanboy365/dkl3-disasm, src/ram.asm and its list of the memory",
    },
    Sheet {
        name: "Donkey Kong Country",
        systems: COLOR,
        titles: &[],
        bus: Bus::GameBoy,
        regions: &[America, Europe],
        codes: &[],
        ask: |memory| once(memory, COUNTRY),
        read: country,
        source: "github.com/GamingFanboy365/dkcgbc-disasm, include/ram.inc",
    },
];

/// The four letters that lie in every course.
fn letters(own: u8) -> Vec<Goal> {
    let goal = |(bit, name)| Goal { name, done: own >> bit & 1 != 0 };
    ["K", "O", "N", "G"].into_iter().enumerate().map(goal).collect()
}

const SECOND: &[Part] = &[(0xdf23, 1), (0xffaa, 12), (0xffe1, 1)];

const CROCODILE: [&str; 8] = [
    "Crocodile Isle",
    "Gangplank Galleon",
    "Krem Cauldron",
    "Krazy Kremland",
    "Gloomy Gulch",
    "K. Rool's Keep",
    "Lost World",
    "Flying Krock",
];

fn second(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let pair = |own: u32| memory.decimal(own, 1);
    // Lives are there from the choice of a file on. Then who leads, and who comes along.
    if at(0xffe1)? != 0 || at(0xffaa)? == 0 || at(0xffac)? > 1 || at(0xffad)? > 1 {
        return None;
    }
    let place = CROCODILE.get(usize::from(at(0xffae)?))?;
    if at(0xdf23)? > 0x1f || pair(0xffb1)? > 59 || pair(0xffb2)? > 59 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Bananas", pair(0xffab)?),
        Gauge::count("Banana Coins", pair(0xffb3)?),
        Gauge::count("Kremkoins", pair(0xffb4)?),
        Gauge::count("DK Coins", pair(0xffb5)?),
    ];
    let goals = letters(at(0xdf23)?);
    Some(Page { place: (*place).to_owned(), gauges, goals, ..Page::default() })
}

/// The Japanese one has nearly everything one byte earlier.
fn third_parts(back: u32) -> [Part; 4] {
    [(0xdf23, 1), (0xffaa - back, 13), (0xffe1 - back, 1), (0xfffb - back, 1)]
}

const KREMISPHERE: [&str; 7] = [
    "Cape Codswallop",
    "Primate Plains",
    "Blackforest Plateau",
    "Great Ape Lakes",
    "Tin Can Valley",
    "The Lost World",
    "Northern Kremisphere",
];

fn third(memory: &Memory, back: u32) -> Option<Page> {
    let at = |own: u32| memory.byte(own - back);
    let pair = |own: u32| memory.decimal(own - back, 1);
    let lives = at(0xffaa)?;
    // The demo, races against the clock, and before a file was chosen.
    if at(0xffe1)? != 0 || at(0xfffb)? != 0 || lives == 0 {
        return None;
    }
    if at(0xffac)? > 1 || at(0xffad)? > 1 || pair(0xffb1)? > 59 || pair(0xffb2)? > 59 {
        return None;
    }
    let place = KREMISPHERE.get(usize::from(at(0xffae)?))?;
    let found = memory.byte(0xdf23)?;
    if found > 0x1f {
        return None;
    }
    // The upper screen shows one icon for each life after this one.
    let mut gauges = vec![
        Gauge::count("Lives left", lives - 1),
        Gauge::count("Bananas", pair(0xffab)?),
        Gauge::count("Bear Coins", pair(0xffb3)?),
        Gauge::count("Bonus Coins", pair(0xffb4)?),
        Gauge::count("DK Coins", pair(0xffb5)?),
    ];
    some(&mut gauges, "Watches", pair(0xffb6)?);
    let goals = letters(found);
    Some(Page { place: (*place).to_owned(), gauges, goals, ..Page::default() })
}

const COUNTRY: &[Part] = &[(0xc309, 0x18), (0xc32d, 6), (0xc441, 3)];

fn country(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // The front end and the small games use this memory for other things. Only the game itself has
    // two jumps of its own here.
    if at(0xc32d)? != 0xc3 || at(0xc330)? != 0xc3 || at(0xc309)? > 2 || at(0xc30a)? > 7 {
        return None;
    }
    // Below nothing the game is over. All of it is nothing before a game began.
    let pair = |own: u32| memory.decimal(own, 1);
    let (lives, bananas, stickers) = (pair(0xc31d)?, pair(0xc31b)?, pair(0xc320)?);
    if lives + bananas + stickers == 0 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Lives", lives),
        Gauge::count("Bananas", bananas),
        Gauge::count("Stickers", stickers),
    ];
    Some(Page { gauges, paused: at(0xc443)? & 1 != 0, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;

    fn numbers(page: &super::Page) -> Vec<(&'static str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    #[test]
    fn donkey_kong_land_2() {
        let name = "Donkey Kong Land 2 (USA, Europe) (SGB Enhanced)";
        let mut puts = vec![
            (0xdf23, vec![0b11]),
            (0xffaa, vec![5, 0x42, 1, 1, 3, 0, 0x02, 0x15, 0x30, 0x17, 0x20, 0x09]),
        ];
        let land = page("GB", name, &puts).unwrap();
        assert_eq!(land.place, "Krazy Kremland");
        let own = [("Bananas", 42), ("Banana Coins", 17), ("Kremkoins", 20), ("DK Coins", 9)];
        assert_eq!(numbers(&land), own);
        assert!(land.goals[1].done && !land.goals[2].done);
        puts.push((0xffe1, vec![1]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn donkey_kong_land_3() {
        for (system, name, back) in [
            ("GB", "Donkey Kong Land III (USA, Europe) (Rev 1) (SGB Enhanced)", 0),
            ("GBC", "Donkey Kong GB - Dinky Kong & Dixie Kong (Japan)", 1),
        ] {
            let own = [5, 0x42, 1, 1, 4, 0, 0x02, 0x15, 0x30, 0x17, 0x20, 0x09, 0x06];
            let mut puts = vec![(0xdf23, vec![0b1000]), (0xffaa - back, own.to_vec())];
            let land = page(system, name, &puts).unwrap();
            assert_eq!((land.place.as_str(), land.goals[3].done), ("Tin Can Valley", true));
            let own = [
                ("Lives left", 4),
                ("Bananas", 42),
                ("Bear Coins", 17),
                ("Bonus Coins", 20),
                ("DK Coins", 9),
                ("Watches", 6),
            ];
            assert_eq!(numbers(&land), own);
            puts.push((0xffaa - back, vec![0]));
            assert_eq!(page(system, name, &puts), None);
        }
    }

    #[test]
    fn donkey_kong_country() {
        let name = "Donkey Kong Country (USA, Europe) (En,Fr,De,Es,It)";
        let mut puts = vec![
            (0xc31b, vec![0x57, 0, 0x08]),
            (0xc320, vec![0x21]),
            (0xc32d, vec![0xc3, 0, 0x40, 0xc3]),
            (0xc443, vec![1]),
        ];
        let country = page("GBC", name, &puts).unwrap();
        assert_eq!(numbers(&country), [("Lives", 8), ("Bananas", 57), ("Stickers", 21)]);
        assert!(country.paused);
        // The game is over, and another part of the cartridge runs.
        puts.push((0xc31d, vec![0xff]));
        assert_eq!(page("GBC", name, &puts), None);
        puts.extend([(0xc31d, vec![8]), (0xc32d, vec![0])]);
        assert_eq!(page("GBC", name, &puts), None);
    }
}

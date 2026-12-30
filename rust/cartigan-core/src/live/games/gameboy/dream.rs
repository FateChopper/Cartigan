//! Kirby on the Game Boy.

use super::super::super::sheet::Region::{America, Europe, Japan};
use super::super::super::{Bus, Gauge, Memory, Page, Part, Shape, Sheet};
use super::super::once;
use super::BOTH;

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Kirby's Dream Land",
        systems: BOTH,
        titles: &["hoshi no kirby"],
        bus: Bus::GameBoy,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, LAND),
        read: land,
        source: "github.com/ElectroDeoxys/kirbydreamland, src/ram/wram.asm and src/constants",
    },
    Sheet {
        name: "Kirby's Dream Land 2",
        systems: BOTH,
        titles: &["kirbys dream land ii"],
        bus: Bus::GameBoy,
        regions: &[America, Europe],
        codes: &[],
        ask: |memory| once(memory, SECOND),
        read: second,
        source: "github.com/ElectroDeoxys/kirbydreamland2, src/ram/wram.asm, src/engine/bank07.asm",
    },
];

const LAND: &[Part] = &[(0xd03b, 1), (0xd086, 4)];

const STAGES: [&str; 5] =
    ["Green Greens", "Castle Lololo", "Float Islands", "Bubbly Clouds", "Mt. Dedede"];

fn land(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let stage = STAGES.get(usize::from(at(0xd03b)?))?;
    let (health, most, lives) = (at(0xd086)?, at(0xd087)?, at(0xd089)?);
    // The game counts the life that is being played, and the upper screen doesn't. With none the
    // game is over, or never began.
    if !(1..=6).contains(&most) || health > most || !(1..=100).contains(&lives) {
        return None;
    }
    let gauges = vec![Gauge::bar("Vitality", health, most), Gauge::count("Lives", lives - 1)];
    Some(Page { place: (*stage).to_owned(), gauges, ..Page::default() })
}

const SECOND: &[Part] = &[
    (0xa04c, 1),
    (0xa071, 2),
    (0xa084, 1),
    (0xda3a, 1),
    (0xdb60, 1),
    (0xdd63, 1),
    (0xdedb, 7),
    (0xdf0a, 1),
];

const LEVELS: [&str; 7] = [
    "Grass Land",
    "Big Forest",
    "Ripple Field",
    "Iceberg",
    "Red Canyon",
    "Cloudy Park",
    "Dark Castle",
];

fn second(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // The three files. The others are the demo and what is played apart from the story.
    if at(0xda3a)? != 0 || at(0xdf0a)? > 2 {
        return None;
    }
    let place = LEVELS.get(usize::from(at(0xdb60)?))?;
    let (health, friend, energy) = (at(0xa04c)?, at(0xa071)?, at(0xa072)?);
    let lives = memory.decimal(0xa084, 1)?;
    let stars = at(0xdee1)?;
    // Without energy, lives and points nothing was begun yet.
    let begun = health > 0 || lives > 0 || memory.number(0xdedb, 3)? > 0;
    if !begun || health > 12 || friend > 3 || energy > 6 || stars > 7 {
        return None;
    }
    let half = |name, now: u8, most: u8, each| Gauge {
        shape: Shape::Hearts(each),
        ..Gauge::of(name, now, most)
    };
    let mut gauges = vec![half("Vitality", health, 12, 2)];
    let name = match friend {
        1 => Some("Rick"),
        2 => Some("Kine"),
        3 => Some("Coo"),
        _ => None,
    };
    if let Some(name) = name {
        gauges.push(half(name, energy, 6, 1));
    }
    gauges.push(Gauge::count("Lives", lives));
    gauges.push(Gauge::of("Stars", stars, 7u8));
    gauges.push(Gauge::of("Rainbow Drops", (at(0xdd63)? & 0x7f).count_ones(), 7u8));
    Some(Page { place: (*place).to_owned(), gauges, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;

    #[test]
    fn kirbys_dream_land() {
        let name = "Kirby's Dream Land (USA, Europe)";
        let mut puts = vec![(0xd03b, vec![2]), (0xd086, vec![4, 6, 6, 3])];
        let land = page("GB", name, &puts).unwrap();
        assert_eq!(land.place, "Float Islands");
        assert_eq!((land.gauges[0].now, land.gauges[1].now), (4, 2));
        puts.push((0xd089, vec![0]));
        assert_eq!(page("GB", name, &puts), None);
    }

    #[test]
    fn kirbys_dream_land_2() {
        let name = "Kirby's Dream Land 2 (USA, Europe) (SGB Enhanced)";
        let mut puts = vec![
            (0xa04c, vec![9]),
            (0xa071, vec![2, 5]),
            (0xa084, vec![0x13]),
            (0xdb60, vec![3]),
            (0xdd63, vec![0b101]),
            (0xdee1, vec![4]),
        ];
        let land = page("GB", name, &puts).unwrap();
        assert_eq!(land.place, "Iceberg");
        let numbers: Vec<_> = land.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect();
        let own = [("Vitality", 9), ("Kine", 5), ("Lives", 13), ("Stars", 4), ("Rainbow Drops", 2)];
        assert_eq!(numbers, own);
        puts.push((0xda3a, vec![1]));
        assert_eq!(page("GB", name, &puts), None);
    }
}

//! Super Nintendo. The working memory is at `7e0000`.

use super::super::sheet::Region::{America, Europe, Japan};
use super::super::{Bus, Chart, Gauge, Memory, Page, Part, Sheet};
use super::{flood, once};

const SNES: &[&str] = &["SNES"];

pub(super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "The Legend of Zelda: A Link to the Past",
        systems: SNES,
        titles: &["zelda link to past", "legend of zelda 3 link to past", "zelda 3"],
        bus: Bus::Snes,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, PAST),
        read: past,
        source: "github.com/snesrev/zelda3, src/variables.h and src/dungeon.c",
    },
    Sheet {
        name: "Super Mario World",
        systems: SNES,
        titles: &["super mario world super mario bros 4", "super mario bros 4 super mario world"],
        bus: Bus::Snes,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, WORLD),
        read: world,
        source: "github.com/snesrev/smw, src/variables.h",
    },
];

const PAST: &[Part] = &[
    (0x7e_0010, 0x14),
    (0x7e_008a, 0x18),
    (0x7e_040c, 1),
    (0x7e_c14a, 4),
    (0x7e_f000, 0x128),
    (0x7e_f128, 0x128),
    (0x7e_f340, 0x8c),
];

/// The palaces, by half of their number.
const PALACES: [&str; 14] = [
    "Sewers",
    "Hyrule Castle",
    "Eastern Palace",
    "Desert Palace",
    "Castle Tower",
    "Swamp Palace",
    "Palace of Darkness",
    "Misery Mire",
    "Skull Woods",
    "Ice Palace",
    "Tower of Hera",
    "Thieves' Town",
    "Turtle Rock",
    "Ganon's Tower",
];

fn past(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(0x7e_0000 + own);
    let word = |own: u32| memory.word(0x7e_0000 + own);
    let step = at(0x10)?;
    // Inside, outside, their pages and the ways between them.
    if !matches!(step, 0x07..=0x0b | 0x0e..=0x13 | 0x15 | 0x16) {
        return None;
    }
    let (most, health) = (at(0xf36c)?, at(0xf36d)?);
    if !(24..=160).contains(&most) || most % 8 != 0 || health > most {
        return None;
    }
    let dark = at(0xf3ca)? & 0x40 != 0;
    let palace = at(0x40c)?;
    let inside = at(0x1b)? != 0;
    let name = PALACES.get(usize::from(palace / 2)).filter(|_| inside && palace % 2 == 0);
    let (place, chart) = if let Some(name) = name {
        let room = word(0xa0)?;
        if room >= 0x128 {
            return None;
        }
        // Each room is four squares, and the game keeps which of them Link saw.
        let mut lines = vec![0; 38];
        for number in 0..0x128 {
            let seen = word(0xf000 + 2 * number)?;
            let (x, y) = (number % 16 * 2, number as usize / 16 * 2);
            for (bit, dx, dy) in [(8, 0, 0), (4, 1, 0), (2, 0, 1), (1, 1, 1)] {
                if seen & bit != 0 {
                    lines[y + dy] |= 1 << (x + dx);
                }
            }
        }
        let part = |own: u16| f32::from(own % 512) / 256.0;
        let x = f32::from(room % 16 * 2) + part(word(0x22)?);
        let y = f32::from(room / 16 * 2) + part(word(0x20)?);
        // Floors and other palaces lie next to each other in memory, so only this one is shown.
        let seen = flood(&lines, (x as usize, y as usize));
        let chart = Chart {
            land: false,
            key: 16 + u16::from(palace),
            size: (32, 38),
            at: (x, y),
            seen: Some(seen),
            room: None,
        };
        ((*name).to_owned(), chart)
    } else {
        // In a house or a cave the map stays, with Link in front of the door.
        let from = if inside { [0xc14a, 0xc148] } else { [0x22, 0x20] };
        let [x, y] = from.map(word);
        let along = |own: u16| (f32::from(own % 4096) / 512.0).min(7.99);
        let chart = Chart {
            land: true,
            key: u16::from(dark),
            size: (8, 8),
            at: (along(x?), along(y?)),
            seen: None,
            room: None,
        };
        (if dark { "Dark World" } else { "Light World" }.to_owned(), chart)
    };
    let keys = at(0xf36f)?;
    let mut gauges = vec![
        Gauge::hearts(health, most, 8),
        Gauge::count("Rupees", word(0xf362)?),
        Gauge::count("Bombs", at(0xf343)?),
        Gauge::count("Arrows", at(0xf377)?),
    ];
    if name.is_some() && keys < 100 {
        gauges.insert(1, Gauge::count("Keys", keys));
    }
    gauges.push(Gauge::bar("Magic", at(0xf36e)?, 128u8));
    let paused = step == 0x0e && at(0x11)? == 1;
    Some(Page { place, chart: Some(chart), gauges, paused, ..Page::default() })
}

pub(super) const WORLD: &[Part] = &[
    (0x7e_0019, 1),
    (0x7e_0100, 1),
    (0x7e_0db3, 1),
    (0x7e_0dbe, 2),
    (0x7e_0f31, 9),
    (0x7e_0f48, 2),
    (0x7e_13d4, 1),
    (0x7e_1420, 1),
    (0x7e_1f2e, 1),
];

pub(super) fn world(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(0x7e_0000 + own);
    let mode = at(0x100)?;
    // On the map of the island, and in a course.
    if !matches!(mode, 0x0b..=0x14) {
        return None;
    }
    let (lives, coins) = (at(0xdbe)?, at(0xdbf)?);
    let exits = at(0x1f2e)?;
    if lives > 98 || coins > 99 || exits > 96 {
        return None;
    }
    let inside = mode >= 0x11;
    // Mario, or Luigi when two play. Lives and coins are always those of the one who plays.
    let who = u32::from(at(0xdb3)?.min(1));
    let mut gauges = vec![
        Gauge::count("Lives", lives + 1),
        Gauge::count("Coins", coins),
        Gauge::count("Score", memory.number(0x7e_0f34 + 3 * who, 3)?.min(999_999) * 10),
        Gauge::of("Exits found", exits, 96u8),
        Gauge::count("Bonus stars", at(0xf48 + who)?),
    ];
    if inside {
        gauges.insert(2, Gauge::count("Time", memory.digits(0x7e_0f31, 3)?));
        gauges.insert(3, Gauge::of("Dragon Coins", at(0x1420)?.min(5), 5u8));
    }
    let place = if inside { "In a course" } else { "Dinosaur Land" }.to_owned();
    Some(Page { place, gauges, paused: inside && at(0x13d4)? != 0, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::tests::page;
    use super::Gauge;

    /// Fills the memory of a Zelda that never was.
    fn link(more: &[(u32, &[u8])]) -> Vec<(u32, Vec<u8>)> {
        let mut puts: Vec<(u32, Vec<u8>)> = vec![
            (0x7e_0010, vec![9]),
            (0x7e_0020, vec![0x00, 0x0b, 0x00, 0x07]),
            (0x7e_040c, vec![0xff]),
            (0x7e_f343, vec![7]),
            (0x7e_f362, vec![0x2c, 0x01]),
            (0x7e_f36c, vec![56, 52, 64, 2]),
            (0x7e_f377, vec![20]),
        ];
        puts.extend(more.iter().map(|(at, bytes)| (*at, bytes.to_vec())));
        puts
    }

    #[test]
    fn a_link_to_the_past() {
        let name = "Legend of Zelda, The - A Link to the Past (USA)";
        let outside = page("SNES", name, &link(&[])).unwrap();
        let chart = outside.chart.unwrap();
        assert_eq!((outside.place.as_str(), chart.at), ("Light World", (3.5, 5.5)));
        assert_eq!(outside.gauges[0].now, 52);
        assert_eq!(outside.gauges[1].now, 300);
        // In the fourth room of the first line, with the room to its right half seen, and one of
        // another palace farther away.
        let inside = link(&[
            (0x7e_0010, &[7]),
            (0x7e_001b, &[1]),
            (0x7e_00a0, &[3, 0]),
            (0x7e_040c, &[4]),
            (0x7e_f006, &[15, 0, 10, 0, 0, 0, 15, 0]),
        ]);
        let inside = page("SNES", name, &inside).unwrap();
        let chart = inside.chart.unwrap();
        assert_eq!(inside.place, "Eastern Palace");
        assert_eq!(chart.at, (6.0 + 1.0, 1.0));
        assert!(chart.seen(6, 0) && chart.seen(7, 1) && chart.seen(8, 1));
        assert!(!chart.seen(9, 1) && !chart.seen(12, 0));
        // More health than hearts, and the title.
        assert_eq!(page("SNES", name, &link(&[(0x7e_f36d, &[57])])), None);
        assert_eq!(page("SNES", name, &link(&[(0x7e_0010, &[0])])), None);
    }

    #[test]
    fn super_mario_world() {
        let puts = [
            (0x7e_0100, vec![0x14]),
            (0x7e_0dbe, vec![4, 37]),
            (0x7e_0f31, vec![2, 5, 9, 0x10, 0x27, 0]),
            (0x7e_1f2e, vec![12]),
        ];
        let world = page("SNES", "Super Mario World (USA)", &puts).unwrap();
        let numbers: Vec<_> = world.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect();
        assert_eq!(numbers[..3], [("Lives", 5), ("Coins", 37), ("Time", 259)]);
        assert!(numbers.contains(&("Score", 100_000)) && numbers.contains(&("Exits found", 12)));
        // The same with Luigi, who has no points yet, and the title.
        let mut luigi = puts.to_vec();
        luigi.push((0x7e_0db3, vec![1]));
        let luigi = page("SNES", "Super Mario World (USA)", &luigi).unwrap();
        assert!(luigi.gauges.contains(&Gauge::count("Score", 0u8)));
        assert_eq!(page("SNES", "Super Mario World (USA)", &[(0x7e_0100, vec![7])]), None);
    }
}

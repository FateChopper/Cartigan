//! The Legend of Zelda on the Game Boy.

use super::super::super::sheet::Region::{America, Europe, Japan};
use super::super::super::{Bus, Chart, Gauge, Memory, Page, Part, Sheet};
use super::super::once;
use super::{BOTH, COLOR, some};

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "The Legend of Zelda: Link's Awakening",
        systems: BOTH,
        titles: &["zelda links awakening", "links awakening"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, ISLAND),
        read: |memory| island(memory, false),
        source: "github.com/gbbolt/linksawakening-gbbolt, src/ram.inc",
    },
    Sheet {
        name: "The Legend of Zelda: Link's Awakening DX",
        systems: COLOR,
        titles: &["zelda links awakening dx", "links awakening dx"],
        bus: Bus::GameBoy,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, ISLAND),
        read: |memory| island(memory, true),
        source: "github.com/zladx/LADX-Disassembly, src/constants/memory and gameplay.asm",
    },
    Sheet {
        name: "The Legend of Zelda: Oracle of Ages",
        systems: COLOR,
        titles: &["zelda oracle of ages", "oracle of ages"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &AGES.parts()),
        read: |memory| oracle(memory, &AGES),
        source: "github.com/Stewmath/oracles-disasm, include/wram.s and code/bank1.s",
    },
    Sheet {
        name: "The Legend of Zelda: Oracle of Seasons",
        systems: COLOR,
        titles: &["zelda oracle of seasons", "oracle of seasons"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &SEASONS.parts()),
        read: |memory| oracle(memory, &SEASONS),
        source: "github.com/Stewmath/oracles-disasm, include/wram.s and code/bank1.s",
    },
];

const ISLAND: &[Part] = &[(0xd800, 256), (0xdb00, 0xd1), (0xff98, 2), (0xfff6, 4)];

/// The dungeons by the number of their map.
const DUNGEONS: [&str; 8] = [
    "Tail Cave",
    "Bottle Grotto",
    "Key Cavern",
    "Angler's Tunnel",
    "Catfish's Maw",
    "Face Shrine",
    "Eagle's Tower",
    "Turtle Rock",
];

fn island(memory: &Memory, color: bool) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let pair = |own: u32| memory.decimal(own, 1);
    let step = at(0xdb95)?;
    // Saving, the map, the island itself and the things that Link has.
    if !matches!(step, 0x06 | 0x07 | 0x0b | 0x0c) {
        return None;
    }
    let (health, hearts) = (at(0xdb5a)?, at(0xdb5b)?);
    if !(3..=14).contains(&hearts) || health > hearts * 8 {
        return None;
    }
    // Where Link is on the screen, in parts of it. It begins a little to the left and above.
    let x = (f32::from(at(0xff98)?) / 160.0).min(0.99);
    let y = (f32::from(at(0xff99)?.saturating_sub(16)) / 128.0).min(0.99);
    let (inside, map) = (at(0xdba5)? != 0, at(0xfff7)?);
    let dungeon = match map {
        _ if !inside => None,
        0xff if color => Some("Color Dungeon"),
        _ => DUNGEONS.get(usize::from(map)).copied(),
    };
    let (place, chart) = if let Some(name) = dungeon {
        // The place on the map of the dungeon, eight by eight.
        let own = at(0xdbae)? % 64;
        let chart = Chart {
            land: false,
            key: 16 + u16::from(map),
            size: (8, 8),
            at: (f32::from(own % 8) + x, f32::from(own / 8) + y),
            seen: None,
            room: None,
        };
        (name, chart)
    } else {
        let seen = (0..16u32)
            .map(|line| {
                let rooms = memory.bytes(0xd800 + 16 * line, 16)?;
                let bit = |(x, room): (usize, &u8)| u64::from(room >> 7) << x;
                Some(rooms.iter().enumerate().map(bit).sum())
            })
            .collect::<Option<Vec<u64>>>()?;
        // In a house or a cave this is still the square with its door.
        let own = at(0xdb54)?;
        let (x, y) = if inside { (0.5, 0.5) } else { (x, y) };
        let chart = Chart {
            land: true,
            key: 0,
            size: (16, 16),
            at: (f32::from(own % 16) + x, f32::from(own / 16) + y),
            seen: Some(seen),
            room: None,
        };
        ("Koholint Island", chart)
    };
    let mut gauges = vec![
        Gauge::hearts(health, hearts * 8, 8),
        Gauge::count("Rupees", memory.decimal(0xdb5d, 2)?),
        Gauge::count("Bombs", pair(0xdb4d)?),
        Gauge::count("Arrows", pair(0xdb45)?),
        Gauge::count("Magic powder", pair(0xdb4c)?),
    ];
    if dungeon.is_some() {
        gauges.insert(1, Gauge::count("Keys", at(0xdbd0)?.min(9)));
    }
    let played = memory.bytes(0xdb65, 8)?.iter().filter(|flags| **flags & 2 != 0).count();
    gauges.push(Gauge::of("Instruments", u32::try_from(played).ok()?, 8u8));
    some(&mut gauges, "Seashells", pair(0xdb0f)?);
    let page = Page { place: place.to_owned(), chart: Some(chart), gauges, ..Page::default() };
    Some(Page { paused: step != 0x0b, ..page })
}

/// Where the two Oracles have the same things.
struct Oracle {
    seasons: bool,
    keys: u32,
    dungeons: u8,
    health: u32,
    bombs: u32,
    seeds: u32,
    /// Which object Link is, then where he is.
    link: u32,
}

const AGES: Oracle = Oracle {
    seasons: false,
    keys: 0xc672,
    dungeons: 16,
    health: 0xc6aa,
    bombs: 0xc6b0,
    seeds: 0xc6b9,
    link: 0xcc2c,
};
const SEASONS: Oracle = Oracle {
    seasons: true,
    keys: 0xc66e,
    dungeons: 12,
    health: 0xc6a2,
    bombs: 0xc6aa,
    seeds: 0xc6b5,
    link: 0xcc48,
};

impl Oracle {
    fn parts(&self) -> [Part; 8] {
        [
            (0xc2ee, 1),
            (0xc602, 1),
            (0xc63a, 0x90),
            (0xc700, 512),
            (0xcbcb, 1),
            (self.link, 16),
            (0xd00b, 3),
            (0xd10b, 3),
        ]
    }

    /// The names of the eight dungeons that count.
    fn names(&self) -> [&'static str; 8] {
        if self.seasons {
            [
                "Gnarled Root Dungeon",
                "Snake's Remains",
                "Poison Moth's Lair",
                "Dancing Dragon Dungeon",
                "Unicorn's Cave",
                "Ancient Ruins",
                "Explorer's Crypt",
                "Sword and Shield Maze",
            ]
        } else {
            [
                "Spirit's Grave",
                "Wing Dungeon",
                "Moonlit Grotto",
                "Skull Dungeon",
                "Crown Dungeon",
                "Mermaid's Cave",
                "Jabu-Jabu's Belly",
                "Ancient Tomb",
            ]
        }
    }
}

fn oracle(memory: &Memory, own: &Oracle) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let pair = |own: u32| memory.decimal(own, 1);
    // The game itself, and coming into a room. Every file has a name.
    if !matches!(at(0xc2ee)?, 1 | 2) || at(0xc602)? == 0 {
        return None;
    }
    let (health, most) = (at(own.health)?, at(own.health + 1)?);
    if !(12..=64).contains(&most) || most % 4 != 0 || health > most {
        return None;
    }
    let (group, wide) = (at(own.link + 1)?, at(own.link + 2)? != 0);
    if group > 7 {
        return None;
    }
    // On the back of an animal Link is the second object.
    let link = if at(own.link)? == 0xd1 { 0xd10b } else { 0xd00b };
    let size = if wide { (240.0, 176.0) } else { (160.0, 128.0) };
    let x = (f32::from(at(link + 2)?) / size.0).min(0.99);
    let y = (f32::from(at(link)?) / size.1).min(0.99);
    let number = at(own.link + 13)?;
    let dungeon = (group >= 4 && number < own.dungeons).then_some(number);
    let (place, chart) = if let Some(number) = dungeon {
        // Rooms that show the dungeon from the side keep the last place on its map.
        let (room, floor) = (at(0xc63c)? % 64, at(0xc63d)?);
        if floor > 7 {
            return None;
        }
        let name =
            usize::from(number).checked_sub(1).and_then(|own_| own.names().get(own_).copied());
        let chart = Chart {
            land: false,
            key: 16 + 8 * u16::from(number) + u16::from(floor),
            size: (8, 8),
            at: (f32::from(room % 8) + x, f32::from(room / 8) + y),
            seen: None,
            room: None,
        };
        (name.unwrap_or("Dungeon"), chart)
    } else {
        // The last place outside, which stays while Link is in a house or a cave.
        let (land, room) = (at(0xc63a)?, at(0xc63b)?);
        // Where the Maku Tree of Ages stands is no square of its own, so the game names one.
        let maku = !own.seasons && at(own.link + 8)? & 2 != 0;
        // Below the water it is the same map. Group 2 of Seasons is the Maku Tree, in a town.
        let (other, room) = match (own.seasons, land) {
            (false, 0..=3) => (land & 1 != 0, if maku { 0x38 } else { room }),
            (true, 1) => (true, room),
            (true, 0 | 3) => (false, room),
            (true, 2) => (false, 0xc9),
            _ => return None,
        };
        let size: (u8, u8) = match (own.seasons, other) {
            (false, _) => (14, 14),
            (true, false) => (16, 16),
            (true, true) => (11, 8),
        };
        let seen = (0..u32::from(size.1))
            .map(|line| {
                let flags = 0xc700 + 256 * u32::from(other) + 16 * line;
                let rooms = memory.bytes(flags, usize::from(size.0))?;
                let bit = |(x, room): (usize, &u8)| u64::from(room >> 4 & 1) << x;
                Some(rooms.iter().enumerate().map(bit).sum())
            })
            .collect::<Option<Vec<u64>>>()?;
        let outside = group == land && at(own.link + 4)? == room;
        let (x, y) = if outside { (x, y) } else { (0.5, 0.5) };
        let (across, down) = (room % 16, room / 16);
        // Some rooms belong to no square, such as those of a scene.
        if across >= size.0 || down >= size.1 {
            return None;
        }
        let chart = Chart {
            land: true,
            key: u16::from(other),
            size,
            at: (f32::from(across) + x, f32::from(down) + y),
            seen: Some(seen),
            room: None,
        };
        let name = match (own.seasons, other) {
            (false, false) => "Labrynna, the present",
            (false, true) => "Labrynna, the past",
            (true, true) => "Subrosia",
            (true, false) if group == 0 => match at(own.link + 6)? {
                0 => "Holodrum in spring",
                1 => "Holodrum in summer",
                2 => "Holodrum in autumn",
                3 => "Holodrum in winter",
                _ => "Holodrum",
            },
            (true, false) => "Holodrum",
        };
        (name, chart)
    };
    let mut gauges = vec![Gauge::hearts(health, most, 4)];
    if let Some(number) = dungeon {
        gauges.push(Gauge::count("Keys", pair(own.keys + u32::from(number))?));
    }
    gauges.push(Gauge::count("Rupees", memory.decimal_back(own.health + 3, 2)?));
    if own.seasons {
        some(&mut gauges, "Ore chunks", memory.decimal_back(own.health + 5, 2)?);
    }
    gauges.push(Gauge::of("Bombs", pair(own.bombs)?, pair(own.bombs + 1)?));
    gauges.push(Gauge::of("Essences", at(own.seeds + 6)?.count_ones(), 8u8));
    let seeds = ["Ember seeds", "Scent seeds", "Pegasus seeds", "Gale seeds", "Mystery seeds"];
    for (number, name) in (0..).zip(seeds) {
        some(&mut gauges, name, pair(own.seeds + number)?);
    }
    let paused = at(0xcbcb)? != 0;
    Some(Page { place: place.to_owned(), chart: Some(chart), gauges, paused, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;

    #[test]
    fn links_awakening() {
        for name in [
            "Legend of Zelda, The - Link's Awakening (USA, Europe) (Rev 2)",
            "Legend of Zelda, The - Link's Awakening DX (USA, Europe) (Rev 2) (SGB Enhanced)",
        ] {
            let page = |more: &[(u32, Vec<u8>)]| {
                let mut puts = vec![
                    (0xd800 + 0xa2, vec![0x80, 0x90]),
                    (0xdb45, vec![0x30]),
                    (0xdb4d, vec![0x12]),
                    (0xdb54, vec![0xa2]),
                    (0xdb5a, vec![20, 3]),
                    (0xdb5d, vec![0x01, 0x23]),
                    (0xdb65, vec![2, 1]),
                    (0xdb95, vec![0x0b, 7]),
                    (0xff98, vec![80, 80]),
                    (0xfff6, vec![0xa2, 0, 0, 0]),
                ];
                puts.extend_from_slice(more);
                page("GBC", name, &puts)
            };
            let beach = page(&[]).unwrap();
            let chart = beach.chart.unwrap();
            assert_eq!((beach.place.as_str(), chart.at), ("Koholint Island", (2.5, 10.5)));
            assert!(chart.seen(2, 10) && chart.seen(3, 10) && !chart.seen(4, 10));
            let numbers: Vec<_> = beach.gauges.iter().map(|gauge| gauge.now).collect();
            assert_eq!(numbers, [20, 123, 12, 30, 0, 1]);
            let cave = page(&[
                (0xdba5, vec![1]),
                (0xdbae, vec![0x1a]),
                (0xdbd0, vec![2]),
                (0xfff7, vec![2]),
            ])
            .unwrap();
            let chart = cave.chart.unwrap();
            assert_eq!((cave.place.as_str(), chart.key), ("Key Cavern", 18));
            assert_eq!((chart.at, cave.gauges[1].now), ((2.5, 3.5), 2));
            // The title, and more health than hearts.
            assert_eq!(page(&[(0xdb95, vec![0])]), None);
            assert_eq!(page(&[(0xdb5a, vec![30])]), None);
        }
    }

    /// The game itself, with a name, and what the two Oracles have at other places.
    fn oracle(at: [u32; 3], more: &[(u32, Vec<u8>)]) -> Vec<(u32, Vec<u8>)> {
        let [health, bombs, link] = at;
        let mut puts = vec![
            (0xc2ee, vec![2]),
            (0xc602, vec![0x41]),
            (health, vec![10, 16, 0, 0x50, 0x02]),
            (bombs, vec![0x08, 0x10]),
            (link, vec![0xd0, 0, 0, 0, 0x23]),
            (link + 13, vec![0xff]),
            (0xc63a, vec![0, 0x23]),
            (0xc723, vec![0x10, 0x20]),
            (0xd00b, vec![64, 0, 80]),
        ];
        puts.extend_from_slice(more);
        puts
    }

    #[test]
    fn oracle_of_ages() {
        let name = "Legend of Zelda, The - Oracle of Ages (USA, Australia)";
        let at = [0xc6aa, 0xc6b0, 0xcc2c];
        let ages = page("GBC", name, &oracle(at, &[(0xc6bf, vec![0b11])])).unwrap();
        let chart = ages.chart.unwrap();
        assert_eq!((ages.place.as_str(), chart.at), ("Labrynna, the present", (3.5, 2.5)));
        assert!(chart.seen(3, 2) && !chart.seen(4, 2));
        let numbers: Vec<_> = ages.gauges.iter().map(|gauge| gauge.now).collect();
        assert_eq!(numbers, [10, 250, 8, 2]);
        // On the second floor of the third dungeon, with four keys.
        let dungeon = [
            (0xc63a, vec![4, 0x70, 0x1a, 1]),
            (0xc675, vec![4]),
            (0xcc2d, vec![4]),
            (0xcc39, vec![3]),
        ];
        let dungeon = page("GBC", name, &oracle(at, &dungeon)).unwrap();
        assert_eq!((dungeon.place.as_str(), dungeon.gauges[1].now), ("Moonlit Grotto", 4));
        assert_eq!(dungeon.chart.map(|chart| (chart.key, chart.at)), Some((41, (2.5, 3.5))));
        assert_eq!(page("GBC", name, &oracle(at, &[(0xc2ee, vec![0])])), None);
        assert_eq!(page("GBC", name, &oracle(at, &[(0xc6aa, vec![17])])), None);
    }

    #[test]
    fn oracle_of_seasons() {
        let name = "Legend of Zelda, The - Oracle of Seasons (USA, Australia)";
        let at = [0xc6a2, 0xc6aa, 0xcc48];
        let more = [(0xc6a7, vec![0x15, 0]), (0xcc4e, vec![3])];
        let north = page("GBC", name, &oracle(at, &more)).unwrap();
        assert_eq!((north.place.as_str(), north.gauges[2].now), ("Holodrum in winter", 15));
        let under = [(0xc63a, vec![1]), (0xcc49, vec![1]), (0xc823, vec![0x10])];
        let under = page("GBC", name, &oracle(at, &under)).unwrap();
        let chart = under.chart.unwrap();
        assert_eq!((under.place.as_str(), chart.size), ("Subrosia", (11, 8)));
        assert!(chart.seen(3, 2));
        assert_eq!(page("GBC", name, &oracle(at, &[(0xc602, vec![0])])), None);
    }
}

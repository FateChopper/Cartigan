//! Games with a map to explore.

use super::super::super::sheet::Region::{America, Europe, Japan};
use super::super::super::{Bus, Chart, Gauge, Goal, Memory, Page, Part, Sheet};
use super::super::once;
use super::{ADVANCE, above_zero, twice};

pub(super) const MINISH: Sheet = Sheet {
    name: "The Legend of Zelda: The Minish Cap",
    systems: ADVANCE,
    titles: &["zelda minish cap", "minish cap"],
    bus: Bus::Advance,
    regions: &[America, Europe, Japan],
    codes: &["BZM"],
    ask: |memory| once(memory, MINISH_PARTS),
    read: minish,
    source: "github.com/zeldaret/tmc, linker.ld, include/save.h, include/area.h and include/room.h",
};

pub(super) const ZERO: Sheet = Sheet {
    name: "Metroid: Zero Mission",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America, Europe, Japan],
    codes: &["BMX"],
    ask: |memory| visited(memory, ZERO_PARTS, 0x0300_0054, 0x0203_7400),
    read: zero,
    source: "github.com/metroidret/mzm, linker.ld, src/globals1.c and src/minimap.c",
};

pub(super) const FUSION: Sheet = Sheet {
    name: "Metroid Fusion",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["AMTE"],
    ask: |memory| visited(memory, FUSION_PARTS, 0x0300_002c, 0x0203_7c00),
    read: fusion,
    source: "github.com/metroidret/mf, linker.ld and src/minimap.c",
};

pub(super) const SORROW: Sheet = Sheet {
    name: "Castlevania: Aria of Sorrow",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["A2CE"],
    ask: |memory| once(memory, SORROW_PARTS),
    read: sorrow,
    source: "github.com/LoadsOfBytes/cvaos-decomp, include/structs/ewram.h and \
             src/engine/map_flags.c",
};

pub(super) const MOON: Sheet = Sheet {
    name: "Castlevania: Circle of the Moon",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["AAME"],
    ask: |memory| once(memory, MOON_PARTS),
    read: moon,
    source: "github.com/ArchipelagoMW/Archipelago, worlds/cvcotm/client.py, and \
             github.com/nikitaluger/CastlevaniaCotMDecomp",
};

const MINISH_PARTS: &[Part] = &[
    (0x0300_1000, 4),
    (0x0300_0bf4, 1),
    (0x0300_10bc, 8),
    (0x0203_3a90, 4),
    (0x0200_2ae8, 0x1c),
    (0x0200_2e9c, 16),
];

fn minish_area(area: u8) -> &'static str {
    match area {
        0 => "Minish Woods",
        1 => "Minish Village",
        2 => "Hyrule Town",
        3 => "Hyrule Field",
        4 => "Castor Wilds",
        5 => "Wind Ruins",
        6 => "Mt. Crenel",
        7 => "Castle Garden",
        8 => "Cloud Tops",
        9 => "Royal Valley",
        10 => "Veil Falls",
        11 => "Lake Hylia",
        0x48..=0x4a => "Deepwood Shrine",
        0x50 | 0x51 => "Cave of Flames",
        0x58..=0x5a => "Fortress of Winds",
        0x60 => "Temple of Droplets",
        0x68 => "Royal Crypt",
        0x70 | 0x71 => "Palace of Winds",
        0x78 => "Sanctuary",
        0x80 => "Hyrule Castle",
        0x88..=0x8d => "Dark Hyrule Castle",
        _ => "",
    }
}

fn minish(memory: &Memory) -> Option<Page> {
    if memory.byte(0x0300_1002)? != 2 {
        return None;
    }
    let own = |at: u32| memory.byte(0x0200_2ae8 + at);
    let (health, most) = (own(2)?, own(3)?);
    if !(24..=160).contains(&most) || most % 8 != 0 || health > most {
        return None;
    }
    let (kind, dungeon) = (memory.byte(0x0203_3a90)?, memory.byte(0x0203_3a93)?);
    // A square is as much as fits on the screen.
    let screens = |x: u16, y: u16| (f32::from(x) / 240.0, f32::from(y) / 160.0);
    let chart = if kind & 4 != 0 && dungeon < 16 {
        let [x, y] = [0x0300_10bc, 0x0300_10be].map(|at| memory.word(at));
        let y = y?;
        // The floors of a dungeon lie below each other.
        let floor = y >> 11;
        let key = 1 + u16::from(dungeon) * 32 + floor;
        Chart {
            land: false,
            key,
            size: (9, 13),
            at: screens(x?, y % 0x800),
            seen: None,
            room: None,
        }
    } else {
        // In a house or a cave this stays at its door.
        let [x, y] = [0x0300_10c0, 0x0300_10c2].map(|at| memory.word(at));
        Chart { land: true, key: 0, size: (17, 20), at: screens(x?, y?), seen: None, room: None }
    };
    let (x, y) = chart.at;
    let fits = x < f32::from(chart.size.0) && y < f32::from(chart.size.1);
    let mut gauges = vec![
        Gauge::hearts(health, most, 8),
        Gauge::count("Rupees", memory.word(0x0200_2b00)?),
        Gauge::count("Bombs", own(4)?),
        Gauge::count("Arrows", own(5)?),
        Gauge::count("Mysterious Shells", memory.word(0x0200_2b02)?),
    ];
    if kind & 2 != 0 && dungeon < 16 {
        let keys = memory.byte(0x0200_2e9c + u32::from(dungeon))?;
        gauges.insert(1, Gauge::count("Keys", keys));
    }
    let place = minish_area(memory.byte(0x0300_0bf4)?).to_owned();
    Some(Page { place, chart: fits.then_some(chart), gauges, ..Page::default() })
}

/// The maps of all areas lie one after the other, and only that of this one is needed.
fn visited(memory: &Memory, first: &[Part], area: u32, maps: u32) -> Vec<Part> {
    twice(memory, first, || match memory.byte(area) {
        Some(area) if area < 7 => vec![(maps + u32::from(area) * 128, 128)],
        _ => Vec::new(),
    })
}

/// The map of an area of a Metroid: 32 lines of 32 squares.
fn metroid_chart(memory: &Memory, area: u8, maps: u32, x: u32, y: u32) -> Option<Chart> {
    let [x, y] = [x, y].map(|at| memory.byte(at).filter(|at| *at < 32));
    let from = maps + u32::from(area) * 128;
    let seen: Option<Vec<u64>> =
        (0..32).map(|line| memory.long(from + line * 4).map(u64::from)).collect();
    // The middle of the square, since the game keeps no more than that.
    let at = (f32::from(x?) + 0.5, f32::from(y?) + 0.5);
    Some(Chart { land: false, key: area.into(), size: (32, 32), at, seen: Some(seen?), room: None })
}

const ZERO_PARTS: &[Part] =
    &[(0x0300_0054, 7), (0x0300_0c70, 2), (0x0300_0150, 3), (0x0300_1530, 12)];

const ZERO_AREAS: [&str; 7] =
    ["Brinstar", "Kraid", "Norfair", "Ridley", "Tourian", "Crateria", "Chozodia"];

fn zero(memory: &Memory) -> Option<Page> {
    let mode = memory.word(0x0300_0c70)?;
    let area = memory.byte(0x0300_0054)?;
    let place = ZERO_AREAS.get(usize::from(area))?;
    let byte = |own: u32| memory.byte(0x0300_1530 + own);
    let word = |own: u32| memory.word(0x0300_1530 + own);
    let (energy, most) = (word(6)?, word(0)?);
    // In the game, its map screen, and the two ways out against the clock.
    if !matches!(mode, 4 | 5 | 7 | 9) || !(1..2000).contains(&most) || energy > most {
        return None;
    }
    let chart = metroid_chart(memory, area, 0x0203_7400, 0x0300_0059, 0x0300_005a)?;
    let mut gauges = vec![Gauge::bar("Energy", energy, most)];
    let weapons = [
        ("Missiles", word(8)?, word(2)?),
        ("Super Missiles", byte(10)?.into(), byte(4)?.into()),
        ("Power Bombs", byte(11)?.into(), byte(5)?.into()),
    ];
    // What was not found yet is not told.
    gauges.extend(weapons.into_iter().filter(|own| own.2 > 0).map(|own| {
        let (name, now, most) = own;
        Gauge::of(name, now, most)
    }));
    gauges.extend(played(memory, 0x0300_0150));
    Some(Page {
        place: (*place).to_owned(),
        chart: Some(chart),
        gauges,
        paused: mode == 5,
        ..Page::default()
    })
}

/// Hours, minutes and seconds, each in a byte.
fn played(memory: &Memory, at: u32) -> Option<Gauge> {
    let [hours, minutes, seconds] = [0, 1, 2].map(|own| memory.byte(at + own).map(u32::from));
    let (hours, minutes, seconds) = (hours?, minutes?, seconds?);
    let sound = hours < 100 && minutes < 60 && seconds < 60;
    sound.then(|| Gauge::clock("Time", hours * 3600 + minutes * 60 + seconds))
}

const FUSION_PARTS: &[Part] =
    &[(0x0300_002c, 7), (0x0300_0bde, 2), (0x0300_0138, 3), (0x0300_1310, 10)];

const FUSION_AREAS: [&str; 7] = [
    "Main Deck",
    "Sector 1 (SRX)",
    "Sector 2 (TRO)",
    "Sector 3 (PYR)",
    "Sector 4 (AQA)",
    "Sector 5 (ARC)",
    "Sector 6 (NOC)",
];

fn fusion(memory: &Memory) -> Option<Page> {
    let mode = memory.word(0x0300_0bde)?;
    let area = memory.byte(0x0300_002c)?;
    let place = FUSION_AREAS.get(usize::from(area))?;
    let word = |own: u32| memory.word(0x0300_1310 + own);
    let (energy, most) = (word(0)?, word(2)?);
    if !matches!(mode, 1 | 3 | 5) || !(1..3000).contains(&most) || energy > most {
        return None;
    }
    let chart = metroid_chart(memory, area, 0x0203_7c00, 0x0300_0031, 0x0300_0032)?;
    let mut gauges = vec![Gauge::bar("Energy", energy, most)];
    if word(6)? > 0 {
        gauges.push(Gauge::of("Missiles", word(4)?, word(6)?));
    }
    let [bombs, bombs_most] = [8, 9].map(|own| memory.byte(0x0300_1310 + own));
    if bombs_most? > 0 {
        gauges.push(Gauge::of("Power Bombs", bombs?, bombs_most?));
    }
    gauges.extend(played(memory, 0x0300_0138));
    Some(Page {
        place: (*place).to_owned(),
        chart: Some(chart),
        gauges,
        paused: mode == 3,
        ..Page::default()
    })
}

const SORROW_PARTS: &[Part] = &[
    (0x0200_0010, 1),
    (0x0200_0064, 1),
    (0x0200_008c, 4),
    (0x0200_00b4, 320),
    (0x0200_01f4, 320),
    (0x0200_0526, 6),
    (0x0200_a09a, 6),
    (0x0201_3279, 0x1b),
];

fn sorrow(memory: &Memory) -> Option<Page> {
    let step = memory.byte(0x0200_0064)?;
    if memory.byte(0x0200_0010)? != 4 || !matches!(step, 1 | 3..=7 | 9) {
        return None;
    }
    let own = |at: u32| memory.word(0x0201_3200 + at);
    let level = memory.byte(0x0201_3279)?;
    let (health, most) = (above_zero(memory, 0x0201_327a)?, own(0x7e)?);
    if !(1..=99).contains(&level) || !(1..10_000).contains(&most) || health > most {
        return None;
    }
    // Two halves, each with a line of 32 squares after the other.
    let half = |own: u32, y: u32| memory.long(0x0200_00b8 + own * 320 + y * 8).map(u64::from);
    let seen: Option<Vec<u64>> = (0..40).map(|y| Some(half(0, y)? | half(1, y)? << 32)).collect();
    let seen = seen?;
    let explored: u32 = seen.iter().map(|line| line.count_ones()).sum();
    // The room's corner on the map, and Soma's way from there with 256 dots to a square.
    let room = memory.bytes(0x0200_008c, 2)?;
    let (left, top) = (room[0] & 0x7f, u16::from_le_bytes([room[0], room[1]]) >> 7 & 0x7f);
    let along = |camera: u32, own: u32| {
        let own = memory.bytes(own, 2)?;
        let own = i16::from_le_bytes([own[0], own[1]]);
        Some((f32::from(memory.word(camera)?) + f32::from(own)) / 256.0)
    };
    let x = f32::from(left) + along(0x0200_a09a, 0x0200_0526)?;
    let y = f32::from(top) + along(0x0200_a09e, 0x0200_052a)?;
    let fits = (0.0..64.0).contains(&x) && (0.0..40.0).contains(&y);
    let chart =
        Chart { land: false, key: 0, size: (64, 40), at: (x, y), seen: Some(seen), room: None };
    let gauges = vec![
        Gauge::bar("HP", health, most),
        Gauge::of("MP", above_zero(memory, 0x0201_327c)?, own(0x80)?),
        Gauge::count("Level", level),
        Gauge::count("Gold", memory.long(0x0201_3290)?),
        // The game counts to 848 for the whole of it.
        Gauge::count("Map %", explored * 100 / 848),
    ];
    Some(Page {
        chart: fits.then_some(chart),
        gauges,
        paused: matches!(step, 4 | 6 | 9),
        ..Page::default()
    })
}

const MOON_PARTS: &[Part] = &[
    (0x0200_45d8, 1),
    (0x0202_53fc, 1),
    (0x0202_5414, 2),
    (0x0202_562e, 0x12),
    (0x0202_5664, 1),
    (0x0202_572f, 8),
];

const MOON_AREAS: [&str; 15] = [
    "Sealed Room",
    "Catacomb",
    "Abyss Staircase",
    "Audience Room",
    "Triumph Hallway",
    "Machine Tower",
    "Eternal Corridor",
    "Chapel Tower",
    "Underground Warehouse",
    "Underground Gallery",
    "Underground Waterway",
    "Outer Wall",
    "Observation Tower",
    "Ceremonial Room",
    "Battle Arena",
];

const MOON_ITEMS: [&str; 8] = [
    "Dash Boots",
    "Double",
    "Tackle",
    "Kick Boots",
    "Heavy Ring",
    "Cleansing",
    "Roc Wing",
    "Last Key",
];

fn moon(memory: &Memory) -> Option<Page> {
    let area = MOON_AREAS.get(usize::from(memory.byte(0x0202_53fc)?))?;
    let (health, most) = (above_zero(memory, 0x0202_562e)?, memory.word(0x0202_5632)?);
    let level = memory.byte(0x0202_5664)?;
    let rooms = memory.word(0x0202_5414)?;
    let sound = (1..=100).contains(&level) && (1..10_000).contains(&most) && rooms <= 980;
    if memory.byte(0x0200_45d8)? != 6 || !sound || health > most {
        return None;
    }
    let gauges = vec![
        Gauge::bar("HP", health, most),
        Gauge::of("MP", above_zero(memory, 0x0202_5636)?, memory.word(0x0202_563a)?),
        Gauge::of("Hearts", memory.word(0x0202_563c)?, memory.word(0x0202_563e)?),
        Gauge::count("Level", level),
        Gauge::count("Map %", u32::from(rooms) * 100 / 980),
    ];
    // Only what was found, since the others would tell what is still to come.
    let found = memory.bytes(0x0202_572f, 8)?;
    let goals = MOON_ITEMS
        .iter()
        .zip(found)
        .filter(|(_, own)| **own != 0)
        .map(|(name, _)| Goal { name, done: true })
        .collect();
    Some(Page { place: (*area).to_owned(), gauges, goals, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{page, page_of};

    type Puts = Vec<(u32, Vec<u8>)>;

    /// These bytes, with some more over them.
    fn with(puts: &Puts, more: &[(u32, &[u8])]) -> Puts {
        let mut puts = puts.clone();
        puts.extend(more.iter().map(|(at, bytes)| (*at, bytes.to_vec())));
        puts
    }

    #[test]
    fn the_minish_cap() {
        let name = "Legend of Zelda, The - The Minish Cap (USA)";
        let field: Puts = vec![
            (0x0300_1002, vec![2]),
            (0x0300_0bf4, vec![3]),
            (0x0300_10c0, vec![0xd0, 0x02, 0x50, 0x00]),
            (0x0200_2aea, vec![20, 32, 7, 15]),
            (0x0200_2b00, vec![0x2c, 0x01, 9, 0]),
        ];
        let own = page("GBA", name, &field).unwrap();
        assert_eq!((own.place.as_str(), own.chart.unwrap().at), ("Hyrule Field", (3.0, 0.5)));
        assert_eq!(own.gauges.iter().map(|own| own.now).collect::<Vec<_>>(), [20, 300, 7, 15, 9]);
        // On the second floor of a dungeon.
        let deep = with(
            &field,
            &[
                (0x0300_0bf4, &[0x48]),
                (0x0203_3a90, &[14, 0, 0, 1]),
                (0x0300_10bc, &[0xf0, 0, 0xa0, 8]),
                (0x0200_2e9d, &[2]),
            ],
        );
        let own = page("GBA", name, &deep).unwrap();
        let chart = own.chart.unwrap();
        assert_eq!((own.place.as_str(), chart.at, chart.key), ("Deepwood Shrine", (1.0, 1.0), 34));
        assert_eq!((own.gauges[1].name, own.gauges[1].now), ("Keys", 2));
        assert_eq!(page("GBA", name, &with(&field, &[(0x0300_1002, &[1])])), None);
        assert_eq!(page("GBA", name, &with(&field, &[(0x0200_2aea, &[40])])), None);
    }

    #[test]
    fn metroid_zero_mission() {
        let name = "Metroid - Zero Mission (USA)";
        let own: Puts = vec![
            (0x0300_0054, vec![2, 0, 0, 0, 0, 10, 4]),
            (0x0300_0c70, vec![4, 0]),
            (0x0300_0150, vec![1, 2, 3]),
            (0x0300_1530, vec![199, 0, 50, 0, 5, 0, 120, 0, 33, 0, 4, 0]),
            (0x0203_7510, vec![0, 6, 0, 0]),
        ];
        let game = page_of("GBA", name, Some("BMXE"), &own).unwrap();
        let chart = game.chart.unwrap();
        assert_eq!((game.place.as_str(), chart.at, chart.key), ("Norfair", (10.5, 4.5), 2));
        assert!(chart.seen(9, 4) && chart.seen(10, 4) && !chart.seen(11, 4) && !chart.seen(9, 3));
        let numbers: Vec<_> = game.gauges.iter().map(|own| (own.name, own.now, own.most)).collect();
        let time = ("Time", 3723, 0);
        let all = [("Energy", 120, 199), ("Missiles", 33, 50), ("Super Missiles", 4, 5), time];
        assert_eq!(numbers, all);
        assert!(page("GBA", name, &with(&own, &[(0x0300_0c70, &[5])])).unwrap().paused);
        // The title, and between two rooms.
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_0c70, &[1])])), None);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_0059, &[255])])), None);
    }

    #[test]
    fn metroid_fusion() {
        let name = "Metroid Fusion (USA)";
        let own: Puts = vec![
            (0x0300_002c, vec![4, 0, 0, 0, 0, 7, 8]),
            (0x0300_0bde, vec![1, 0]),
            (0x0300_1310, vec![99, 0, 0x2b, 1, 12, 0, 30, 0, 0, 0]),
            (0x0203_7e20, vec![0x80, 0, 0, 0]),
        ];
        let game = page_of("GBA", name, Some("AMTE"), &own).unwrap();
        let chart = game.chart.unwrap();
        assert_eq!((game.place.as_str(), chart.at), ("Sector 4 (AQA)", (7.5, 8.5)));
        assert!(chart.seen(7, 8) && !chart.seen(8, 8));
        assert_eq!((game.gauges[0].now, game.gauges[0].most), (99, 299));
        assert_eq!((game.gauges[1].now, game.gauges[1].most), (12, 30));
        // A demo.
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_0bde, &[12])])), None);
    }

    #[test]
    fn castlevania_aria_of_sorrow() {
        let name = "Castlevania - Aria of Sorrow (USA)";
        let own: Puts = vec![
            (0x0200_0010, vec![4]),
            (0x0200_0064, vec![1]),
            // The room begins at 33, 6.
            (0x0200_008c, vec![33, 3, 0, 0]),
            (0x0200_00b8 + 320 + 6 * 8, vec![6, 0, 0, 0]),
            (0x0200_0526, vec![0x80, 0, 0, 0, 0x40, 0]),
            (0x0200_a09a, vec![0, 1, 0, 0, 0, 0]),
            (0x0201_3279, vec![12, 90, 0, 40, 0, 200, 0, 80, 0]),
            (0x0201_3290, vec![0x10, 0x27, 0, 0]),
        ];
        let game = page_of("GBA", name, Some("A2CE"), &own).unwrap();
        let chart = game.chart.unwrap();
        assert_eq!(chart.at, (34.5, 6.25));
        assert!(chart.seen(33, 6) && chart.seen(34, 6) && !chart.seen(35, 6) && !chart.seen(1, 6));
        let numbers: Vec<_> = game.gauges.iter().map(|own| (own.now, own.most)).collect();
        assert_eq!(numbers, [(90, 200), (40, 80), (12, 0), (10_000, 0), (0, 0)]);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0200_0010, &[2])])), None);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0201_327a, &[201])])), None);
    }

    #[test]
    fn castlevania_circle_of_the_moon() {
        let name = "Castlevania - Circle of the Moon (USA)";
        let own: Puts = vec![
            (0x0200_45d8, vec![6]),
            (0x0202_53fc, vec![5]),
            (0x0202_5414, vec![98, 0]),
            (0x0202_562e, vec![50, 0, 0, 0, 100, 0, 0, 0, 20, 0, 0, 0, 90, 0, 7, 0, 60, 0]),
            (0x0202_5664, vec![9]),
            (0x0202_572f, vec![1, 1]),
        ];
        let game = page("GBA", name, &own).unwrap();
        assert_eq!(game.place, "Machine Tower");
        let numbers: Vec<_> = game.gauges.iter().map(|own| (own.now, own.most)).collect();
        assert_eq!(numbers, [(50, 100), (20, 90), (7, 60), (9, 0), (10, 0)]);
        assert_eq!(
            game.goals.iter().map(|own| own.name).collect::<Vec<_>>(),
            ["Dash Boots", "Double"]
        );
        assert_eq!(page("GBA", name, &with(&own, &[(0x0200_45d8, &[2])])), None);
    }
}

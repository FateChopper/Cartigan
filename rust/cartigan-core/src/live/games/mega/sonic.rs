//! The Sonic games. They all keep the numbers at the top of the screen in the same way.

use super::*;

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Sonic the Hedgehog",
        systems: MEGA,
        titles: &["sonic hedgehog 1", "sonic 1"],
        bus: Bus::Mega,
        regions: EVERYWHERE,
        codes: &[],
        ask: |memory| once(memory, FIRST),
        read: first,
        source: "github.com/sonicretro/s1disasm, _Variables.asm and _Constants.asm",
    },
    Sheet {
        name: "Sonic the Hedgehog 2",
        systems: MEGA,
        titles: &["sonic 2"],
        bus: Bus::Mega,
        regions: EVERYWHERE,
        codes: &[],
        ask: |memory| once(memory, SECOND),
        read: second,
        source: "github.com/sonicretro/s2disasm, s2.constants.asm",
    },
    Sheet {
        name: "Sonic the Hedgehog 3",
        systems: MEGA,
        titles: &["sonic 3"],
        bus: Bus::Mega,
        regions: EVERYWHERE,
        codes: &[],
        ask: |memory| once(memory, THIRD),
        read: |memory| third(memory, 0xfff0, 0xffd8),
        source: "github.com/sonicretro/skdisasm, sonic3k.constants.asm and s3.constants.asm",
    },
    Sheet {
        name: "Sonic & Knuckles",
        systems: MEGA,
        titles: &[
            "sonic 3 knuckles",
            "sonic hedgehog 3 knuckles",
            "sonic knuckles sonic hedgehog 3",
            "sonic knuckles sonic 3",
        ],
        bus: Bus::Mega,
        regions: EVERYWHERE,
        codes: &[],
        ask: |memory| once(memory, THIRD),
        read: |memory| third(memory, 0xffd0, 0xffe8),
        source: "github.com/sonicretro/skdisasm, sonic3k.constants.asm",
    },
    Sheet {
        name: "Sonic CD",
        systems: &["Sega CD"],
        titles: &["sonic hedgehog cd"],
        bus: Bus::Mega,
        regions: EVERYWHERE,
        codes: &[],
        ask: |memory| once(memory, DISC),
        read: disc,
        source: "github.com/sonicretro/scddisasm, src/_Include/Main CPU Variables.inc",
    },
];

/// Rings, lives, score and time from the block that starts with the zone, and a digit of the score
/// that is always zero. None while they are something else.
fn counters(memory: &Memory, rings: u32, lives: u32) -> Option<Vec<Gauge>> {
    let count = memory.word(rings)?;
    let (minutes, seconds) = (memory.byte(rings + 3)?, memory.byte(rings + 4)?);
    let (score, lives) = (memory.long(rings + 6)?, memory.byte(lives)?);
    if count > 999 || minutes > 9 || seconds > 59 || score > 999_999 || lives > 99 {
        return None;
    }
    Some(vec![
        Gauge::count("Rings", count),
        Gauge::count("Lives", lives),
        Gauge::clock("Time", u32::from(minutes) * 60 + u32::from(seconds)),
        Gauge::count("Score", score * 10),
    ])
}

fn hedgehog(ram: Ram) -> Option<Vec<Gauge>> {
    counters(ram.0, 0xff_fe20, 0xff_fe12)
}

/// What stays of them in a special stage, which has rings and a clock of its own or none.
fn between(gauges: &mut Vec<Gauge>) {
    gauges.retain(|gauge| !matches!(gauge.name, "Rings" | "Time"));
}

const FIRST: &[Part] =
    &[part(0xf600, 1), part(0xf63a, 2), part(0xfe10, 0x20), part(0xfe57, 1), part(0xfff0, 2)];

fn first(memory: &Memory) -> Option<Page> {
    const ZONES: [&str; 6] =
        ["Green Hill", "Labyrinth", "Marble", "Star Light", "Spring Yard", "Scrap Brain"];
    let ram = Ram(memory);
    let mode = ram.byte(0xf600)? & 0x7f;
    if !matches!(mode, 0x0c | 0x10) || ram.word(0xfff0)? != 0 {
        return None;
    }
    let mut gauges = hedgehog(ram)?;
    let emeralds = ram.byte(0xfe57)?;
    if emeralds > 6 {
        return None;
    }
    let place = if mode == 0x10 {
        between(&mut gauges);
        "Special Stage".to_owned()
    } else {
        match (ram.byte(0xfe10)?, ram.byte(0xfe11)?) {
            (5, 2) => "Final Zone".to_owned(),
            // The last act of Scrap Brain is made of Labyrinth.
            (1, 3) => "Scrap Brain Zone, Act 3".to_owned(),
            (zone, act @ 0..=2) => {
                format!("{} Zone, Act {}", ZONES.get(usize::from(zone))?, act + 1)
            }
            _ => return None,
        }
    };
    gauges.push(Gauge::of("Emeralds", emeralds, 6u8));
    Some(Page { place, gauges, paused: ram.word(0xf63a)? != 0, ..Page::default() })
}

const SECOND: &[Part] = &[
    part(0xf600, 1),
    part(0xf63a, 2),
    part(0xfe10, 0x20),
    part(0xffb1, 1),
    part(0xffd8, 2),
    part(0xfff0, 2),
];

fn second(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    let mode = ram.byte(0xf600)? & 0x7f;
    // In a race of two both sides of the screen have their own numbers.
    if !matches!(mode, 0x0c | 0x10) || ram.word(0xfff0)? != 0 || ram.word(0xffd8)? != 0 {
        return None;
    }
    let mut gauges = hedgehog(ram)?;
    let emeralds = ram.byte(0xffb1)?;
    if emeralds > 7 {
        return None;
    }
    let place = if mode == 0x10 {
        between(&mut gauges);
        "Special Stage".to_owned()
    } else {
        let act = ram.byte(0xfe11)?;
        let (zone, single) = match ram.byte(0xfe10)? {
            0x00 => ("Emerald Hill", false),
            0x04 => ("Metropolis", false),
            0x05 => ("Metropolis Zone, Act 3", true),
            0x06 => ("Wing Fortress Zone", true),
            0x07 => ("Hill Top", false),
            0x08 => ("Hidden Palace Zone", true),
            0x0a => ("Oil Ocean", false),
            0x0b => ("Mystic Cave", false),
            0x0c => ("Casino Night", false),
            0x0d => ("Chemical Plant", false),
            0x0e => ("Death Egg Zone", true),
            0x0f => ("Aquatic Ruin", false),
            0x10 => ("Sky Chase Zone", true),
            _ => return None,
        };
        match act {
            _ if single => zone.to_owned(),
            0 | 1 => format!("{zone} Zone, Act {}", act + 1),
            _ => return None,
        }
    };
    gauges.push(Gauge::of("Emeralds", emeralds, 7u8));
    Some(Page { place, gauges, paused: ram.word(0xf63a)? != 0, ..Page::default() })
}

const THIRD: &[Part] = &[
    part(0xe438, 2),
    part(0xee4e, 2),
    part(0xf600, 1),
    part(0xf63a, 2),
    part(0xfe10, 0x20),
    part(0xffb0, 2),
    part(0xffd0, 0x22),
];

/// The third game, alone or together with the next one, and that one alone. Where they keep the
/// marks for a demo and for a race of two differs.
fn third(memory: &Memory, demo: u16, race: u16) -> Option<Page> {
    let ram = Ram(memory);
    let state = ram.byte(0xf600)?;
    let mode = state & 0x7f;
    if !matches!(mode, 0x0c | 0x34 | 0x48) || ram.word(demo)? != 0 || ram.word(race)? != 0 {
        return None;
    }
    let mut gauges = hedgehog(ram)?;
    let (chaos, great) = (ram.byte(0xffb0)?, ram.byte(0xffb1)?);
    if chaos > 7 || great > 7 {
        return None;
    }
    let place = if mode == 0x0c {
        let act = ram.byte(0xee4f)?;
        let (zone, single) = match ram.byte(0xee4e)? {
            0x00 => ("Angel Island", false),
            0x01 => ("Hydrocity", false),
            0x02 => ("Marble Garden", false),
            0x03 => ("Carnival Night", false),
            0x04 => ("Flying Battery", false),
            0x05 => ("Icecap", false),
            0x06 => ("Launch Base", false),
            0x07 => ("Mushroom Hill", false),
            0x08 => ("Sandopolis", false),
            0x09 => ("Lava Reef", false),
            0x0a => ("Sky Sanctuary Zone", true),
            0x0b => ("Death Egg", false),
            0x0c => ("The Doomsday Zone", true),
            0x13..=0x15 => ("Bonus Stage", true),
            0x16 if act == 0 => ("Lava Reef Zone", true),
            0x17 if act == 0 => ("Death Egg Zone", true),
            0x16 | 0x17 => ("Hidden Palace Zone", true),
            _ => return None,
        };
        match act {
            _ if single => zone.to_owned(),
            0 | 1 => format!("{zone} Zone, Act {}", act + 1),
            _ => return None,
        }
    } else {
        between(&mut gauges);
        // They are only counted once the stage is there.
        let spheres = ram.word(0xe438)?;
        if state == 0x34 && spheres < 1000 {
            gauges.insert(0, Gauge::count("Blue Spheres", spheres));
        }
        "Special Stage".to_owned()
    };
    gauges.push(if great > 0 {
        Gauge::of("Super Emeralds", great, 7u8)
    } else {
        Gauge::of("Emeralds", chaos, 7u8)
    });
    Some(Page { place, gauges, paused: ram.word(0xf63a)? != 0, ..Page::default() })
}

const DISC: &[Part] = &[
    part(0x0f01, 1),
    part(0x0f20, 1),
    part(0x1506, 0x28),
    part(0x152e, 1),
    part(0x1580, 2),
    part(0xd080, 1),
    part(0xd0c0, 1),
    part(0xd140, 1),
    part(0xf600, 1),
];

fn disc(memory: &Memory) -> Option<Page> {
    const ZONES: [&str; 7] = [
        "Palmtree Panic",
        "Collision Chaos",
        "Tidal Tempest",
        "Quartz Quadrant",
        "Wacky Workbench",
        "Stardust Speedway",
        "Metallic Madness",
    ];
    const TIMES: [&str; 3] = ["Past", "Present", "Future"];
    let ram = Ram(memory);
    // The numbers stay in the memory after a level. The three things that draw them don't.
    for shown in [0xd080, 0xd0c0, 0xd140] {
        if ram.byte(shown)? != 0x1c {
            return None;
        }
    }
    if ram.byte(0xf600)? & 0x7f != 0 || ram.word(0x1580)? != 0 {
        return None;
    }
    let mut gauges = counters(memory, 0xff_1512, 0xff_1508)?;
    let zone = ZONES.get(usize::from(ram.byte(0x1506)?))?;
    let (act, time) = (ram.byte(0x1507)?, ram.byte(0x152e)?);
    if act > 2 {
        return None;
    }
    // The highest bit is there on the way to another time.
    let time = TIMES.get(usize::from(time & 0x7f))?;
    let place = match act {
        2 => format!("{zone} Zone 3"),
        _ => format!("{zone} Zone {}, {time}", act + 1),
    };
    if ram.byte(0x0f01)? == 0 {
        let stones = ram.byte(0x0f20)? & 0x7f;
        gauges.push(Gauge::of("Time Stones", stones.count_ones(), 7u8));
    } else {
        // There a single life and the clock are all that count.
        gauges.retain(|gauge| gauge.name != "Lives");
    }
    Some(Page { place, gauges, ..Page::default() })
}

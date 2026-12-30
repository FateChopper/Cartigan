//! Games in which a whole team walks along, and the adventures.

use super::super::super::Stock;
use super::super::super::{Chart, Goal, Mate};
use super::*;

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Phantasy Star II",
        systems: MEGA,
        titles: &["phantasy star 2"],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, STAR_2),
        read: star_2,
        source: "github.com/jon13doe/SEGA_ps2_disasm, ps2.constants.asm",
    },
    Sheet {
        name: "Phantasy Star III: Generations of Doom",
        systems: MEGA,
        titles: &["phantasy star iii", "phantasy star 3", "phantasy star 3 generations of doom"],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, STAR_3),
        read: star_3,
        source: "github.com/brecert/ps3disasm, ps3.constants.asm",
    },
    Sheet {
        name: "Phantasy Star IV",
        systems: MEGA,
        titles: &[
            "phantasy star 4",
            "phantasy star iv end of millennium",
            "phantasy star end of millennium",
            "phantasy star 4 end of millennium",
        ],
        bus: Bus::Mega,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, STAR_4),
        read: star_4,
        source: "github.com/squidfeatures/ps4disasm, ps4.constants.asm",
    },
    Sheet {
        name: "Shining Force",
        systems: MEGA,
        titles: &["shining force legacy of great intention", "shining force 1"],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, FORCE_1),
        read: force_1,
        source: "github.com/ShiningForceCentral/SF1DISASM, sf1const.asm and sf1enums.asm",
    },
    Sheet {
        name: "Shining Force II",
        systems: MEGA,
        titles: &["shining force 2"],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, FORCE_2),
        read: force_2,
        source: "github.com/ShiningForceCentral/SF2DISASM, sf2const.asm and sf2enums.asm",
    },
    Sheet {
        name: "Shining in the Darkness",
        systems: MEGA,
        titles: &[],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, DARKNESS),
        read: darkness,
        source: "github.com/ShiningForceCentral/SITDDISASM, disasm/sitd-01.asm",
    },
    Sheet {
        name: "Landstalker",
        systems: MEGA,
        titles: &["landstalker treasures of king nole", "land stalker"],
        bus: Bus::Mega,
        regions: EVERYWHERE,
        codes: &[],
        ask: |memory| once(memory, STALKER),
        read: stalker,
        source: "github.com/lordmir/landstalker_disasm, code/include/ram.inc and \
                 code/graphics/hud.asm",
    },
    Sheet {
        name: "Beyond Oasis",
        systems: MEGA,
        titles: &["story of thor", "story of thor successor of light"],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, OASIS),
        read: oasis,
        source: "github.com/tylerphotos/beyondoasis-disasm, docs/ram-map.md",
    },
    Sheet {
        name: "Crusader of Centy",
        systems: MEGA,
        titles: &["soleil"],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, CENTY),
        read: centy,
        source: "github.com/OriginalSwayze/crusader-of-centy-recomp, runtime/src/cheats.c \
                 and runtime/src/ngplus.c",
    },
    Sheet {
        name: "ToeJam & Earl",
        systems: MEGA,
        titles: &["toe jam earl"],
        bus: Bus::Mega,
        regions: EVERYWHERE,
        codes: &[],
        ask: |memory| once(memory, FUNK),
        read: funk,
        source: "github.com/mooki000/toejam-earl-decomp, src/core/startup_and_main_loop.c",
    },
];

fn mate(name: String, level: u8, (now, most): (u16, u16)) -> Option<Mate> {
    let sound = (1..=99).contains(&level) && (1..=999).contains(&most) && now <= most;
    let health = Stock { now, most };
    sound.then_some(Mate { name, level: level.into(), health })
}

const STAR_2: &[Part] =
    &[part(0xc000, 0x200), part(0xc600, 0x80), part(0xf600, 1), part(0xf63a, 2), part(0xf750, 1)];

const MOTAVIA: &[(u16, &str)] = &[
    (0x00, "Motavia"),
    (0x02, "Skure"),
    (0x03, "Skure"),
    (0x04, "Paseo"),
    (0x05, "Arima"),
    (0x06, "Oputa"),
    (0x07, "Zema"),
    (0x08, "Kueri"),
    (0x09, "Piata"),
    (0x0a, "Aukba"),
    (0x0b, "Zosa"),
    (0x0c, "Ryuon"),
    (0x0f, ""),
    (0x11, "Esper Mansion"),
    (0x12, "Uzo"),
    (0x13, "Underwater Passage"),
    (0x16, "Crevice"),
    (0x1a, "Shure"),
    (0x1d, "Nido"),
    (0x23, "Roron"),
    (0x27, "Yellow Dam"),
    (0x2a, "Red Dam"),
    (0x2f, "Blue Dam"),
    (0x31, "Green Dam"),
    (0x35, "Biosystems Lab"),
    (0x3d, "Climatrol"),
    (0x3f, "Control Tower"),
    (0x40, ""),
    (0x42, "Gaira"),
    (0x47, "Naval"),
    (0x4b, "Menobe"),
    (0x52, "Ikuto"),
    (0x62, "Guaron"),
    (0x64, "Noah"),
];

fn star_2(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    // Outside, in houses and in fights.
    if !matches!(ram.byte(0xf600)? & 0x7f, 0x0c | 0x10 | 0x14) || ram.byte(0xf750)? != 0 {
        return None;
    }
    let letter = |byte: &u8| match byte {
        1..=10 => Some(char::from(b'0' + byte - 1)),
        11..=36 => Some(char::from(b'A' + byte - 11)),
        37..=62 => Some(char::from(b'a' + byte - 37)),
        _ => None,
    };
    let last = ram.word(0xc600)?;
    if last > 3 {
        return None;
    }
    let mut team = Vec::new();
    for slot in 0..=last {
        let who = ram.word(0xc608 + 2 * slot)?;
        if who > 7 {
            return None;
        }
        let name: String = ram.bytes(0xc660 + 4 * who, 4)?.iter().filter_map(letter).collect();
        let own = 0xc000 + 0x40 * who;
        let level = u8::try_from(ram.word(own + 0x0a)?).ok()?;
        let health = (ram.word(own + 2)?, ram.word(own + 4)?);
        team.push(mate(name, level, health).filter(|mate| !mate.name.is_empty())?);
    }
    let map = ram.word(0xc640)?;
    let place = match map {
        0 if ram.word(0xc658)? == 1 => "Dezolis",
        0..=0x64 => within(MOTAVIA, map),
        _ => return None,
    };
    let gauges = vec![Gauge::count("Meseta", ram.long(0xc620)?)];
    let paused = ram.word(0xf63a)? != 0;
    Some(Page { place: place.to_owned(), gauges, team, paused, ..Page::default() })
}

const STAR_3: &[Part] =
    &[part(0xc040, 4), part(0xc080, 0x180), part(0xc200, 0x100), part(0xd010, 0x60)];

/// By half of the number of a scene. Later ones only tell which generation is there.
const WORLDS: &[(u16, &str)] = &[
    (0x00, "Landen"),
    (0x01, "Aridia"),
    (0x02, "Aquatica"),
    (0x03, "Draconia"),
    (0x04, "Terminus"),
    (0x05, "Frigidia"),
    (0x06, "Elysium"),
    (0x07, "Aquatica"),
    (0x08, "Landen"),
    (0x09, "Dahlia"),
    (0x0a, "Azura"),
    (0x15, ""),
    (0x16, "Landen"),
    (0x17, "Aquatica"),
    (0x18, "Landen"),
    (0x1b, ""),
    (0x1d, "Aridia"),
    (0x1e, "Landen Castle"),
    (0x1f, "Satera"),
    (0x20, "Sunken Palace"),
    (0x21, "Agoe Castle"),
    (0x22, "Shusoran Castle"),
    (0x23, "Cille Castle"),
    (0x24, "Lensol Castle"),
    (0x26, "Cille Castle"),
    (0x28, "Lensol Castle"),
    (0x29, "Techna Castle"),
    (0x2b, "Landen Castle"),
    (0x2c, "Shusoran Castle"),
    (0x2d, "Landen"),
    (0x2e, "Yaata"),
    (0x2f, "Ilan"),
    (0x30, "Rysel"),
    (0x31, "Hazatak"),
    (0x32, "Agoe"),
    (0x33, "Shusoran"),
    (0x34, "Cille"),
    (0x36, "Landen"),
    (0x37, "Yaata"),
    (0x38, "Ilan"),
    (0x39, "Shusoran"),
    (0x3a, "Rysel"),
    (0x3b, "Landen"),
    (0x5f, ""),
    (0x71, "Landen"),
    (0x7f, "Yaata"),
    (0x8d, "Ilan"),
    (0x9b, "Rysel"),
    (0xa7, "Hazatak"),
    (0xb5, "Agoe"),
    (0xc1, "Shusoran"),
    (0xcd, "Cille"),
];

fn star_3(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    if ram.word(0xd012)? != 0x10 {
        return None;
    }
    let last = ram.word(0xd026)?;
    if last > 4 {
        return None;
    }
    let mut team = Vec::new();
    for slot in 0..=last {
        let own = ram.word(0xd050 + 2 * slot)?;
        if !(0x80..=0x280).contains(&own) || own % 0x80 != 0 {
            return None;
        }
        let own = 0xc000 + own;
        let name = ram.name(own + 0x27, 6)?;
        let health = (ram.word(own + 0x32)?, ram.word(own + 0x2e)?);
        team.push(mate(name, ram.byte(own + 0x2d)?, health)?);
    }
    let place = within(WORLDS, ram.word(0xd022)? / 2);
    let gauges = vec![Gauge::count("Meseta", ram.long(0xc040)?)];
    Some(Page { place: place.to_owned(), gauges, team, ..Page::default() })
}

const STAR_4: &[Part] = &[
    part(0xec28, 2),
    part(0xef00, 2),
    part(0xf400, 0x40),
    part(0xf500, 0x200),
    part(0xf700, 0x200),
    part(0xf900, 0x180),
];

const ALGOL: &[(u16, &str)] = &[
    (0x00, "Motavia"),
    (0x01, "Dezolis"),
    (0x02, "Rykros"),
    (0x0f, ""),
    (0x1c, "Piata"),
    (0x23, "Mile"),
    (0x2a, "Zema"),
    (0x2c, "Birth Valley"),
    (0x38, ""),
    (0x3f, "Krup"),
    (0x40, "Molcum"),
    (0x4a, "Tonoe"),
    (0x53, "Nalya"),
    (0x67, "Aiedo"),
    (0x72, "Kadary"),
    (0x7a, "Monsen"),
    (0x80, "Termi"),
    (0x81, "Passageway"),
    (0x8b, "Zio's Fort"),
    (0x91, "Ladea Tower"),
    (0x98, "Island Cave"),
    (0x9a, "Soldier's Temple"),
    (0xa1, "Valley Maze"),
    (0xad, "Bio-Plant"),
    (0xb6, "Wreckage"),
    (0xb9, "Machine Center"),
    (0xbe, "Plate System"),
    (0xbf, "Spaceport"),
    (0xc3, "Climate Center"),
    (0xc7, "Weapon Plant"),
    (0xcb, "Vahal Fort"),
    (0xd3, "Nurvus"),
    (0xd4, "Spaceport"),
    (0xd7, "Nurvus"),
    (0xd9, "Valley Maze"),
    (0xdb, "Passageway"),
    (0xdf, ""),
    (0xe5, "Uzo"),
    (0xeb, "Torinco"),
    (0xec, "Monsen Cave"),
    (0xed, "Rappy Cave"),
    (0xef, ""),
    (0xf0, "LeRoof"),
    (0xf1, "Silence Temple"),
    (0xf6, "Strength Tower"),
    (0xfb, "Courage Tower"),
    (0xfe, "Anger Tower"),
    (0xff, ""),
    (0x108, "The Edge"),
    (0x11f, ""),
    (0x125, "Tyler"),
    (0x12c, "Zosa"),
    (0x134, "Meese"),
    (0x135, ""),
    (0x143, "Jut"),
    (0x14b, "Ryuon"),
    (0x14c, "Raja's Temple"),
    (0x157, "Reshel"),
    (0x15c, "Myst Vale"),
    (0x15e, "Elsydeon Cave"),
    (0x15f, "Hangar"),
    (0x165, "Gumbious"),
    (0x16b, "Esper Mansion"),
];

fn star_4(memory: &Memory) -> Option<Page> {
    const NAMES: [&str; 11] =
        ["Chaz", "Alys", "Hahn", "Rune", "Gryz", "Rika", "Demi", "Wren", "Raja", "Kyra", "Seth"];
    let ram = Ram(memory);
    if !matches!(ram.word(0xef00)? & 0x7f, 0x08 | 0x0c | 0x10 | 0x14) {
        return None;
    }
    let mut team = Vec::new();
    for who in ram.bytes(0xf40a, 5)?.iter().filter(|who| **who != 0xff) {
        let name = NAMES.get(usize::from(*who))?;
        let own = 0xf500 + 0x80 * u16::from(*who);
        let level = u8::try_from(ram.word(own + 8)?).ok()?;
        let health = (ram.word(own + 0x0e)?, ram.word(own + 0x10)?);
        team.push(mate((*name).to_owned(), level, health)?);
    }
    if team.is_empty() {
        return None;
    }
    let place = within(ALGOL, ram.word(0xec28)?);
    let gauges = vec![Gauge::count("Meseta", ram.long(0xf438)?)];
    Some(Page { place: place.to_owned(), gauges, team, ..Page::default() })
}

const FORCE_1: &[Part] =
    &[part(0x9c00, 2), part(0x9c8a, 0x200), part(0x9e8a, 0x200), part(0xa08a, 0x10c)];

fn force_1(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    let gold = ram.long(0x9c8e)?;
    let chapter = ram.byte(0x9c00)?;
    if gold > 999_999 || chapter > 8 {
        return None;
    }
    let mut team = Vec::new();
    // Twelve of them fight, in the order of their numbers, so the first six are the oldest ones.
    for who in ram.bytes(0xa18a, 12)?.iter().take_while(|who| **who != 0xff).take(6) {
        if *who > 30 {
            return None;
        }
        let own = 0x9c92 + 40 * u16::from(*who);
        let health = (ram.word(own + 20)?, ram.word(own + 18)?);
        team.push(mate(ram.name(own, 10)?, ram.byte(own + 11)?, health)?);
    }
    if team.is_empty() {
        return None;
    }
    let force = ram.long(0x9c8a)?.count_ones();
    let gauges = vec![Gauge::count("Gold", gold), Gauge::count("Members", force)];
    Some(Page { gauges, team, ..Page::default() })
}

const FORCE_2: &[Part] =
    &[part(0xe800, 0x200), part(0xea00, 0x200), part(0xec00, 0x200), part(0xf600, 0x120)];

const PARMECIA: [&str; 79] = [
    "Mitula's Shrine",
    "Mitula's Shrine",
    "Pacalon",
    "Granseal",
    "Granseal",
    "Yeel",
    "New Granseal",
    "New Granseal Castle",
    "Ribble",
    "Hassan",
    "Bedoe",
    "Volcanon's Shrine",
    "Taros's Shrine",
    "Polca",
    "The ship",
    "Tristan",
    "Galam Castle",
    "Galam Castle",
    "Galam Castle",
    "Granseal Castle",
    "Granseal Castle",
    "Granseal Castle",
    "Desktop Kingdom",
    "Elven Village",
    "Elven Village",
    "Ketto",
    "Floor World",
    "Willard's Burrow",
    "Devil's Head",
    "Dwarven Village",
    "Dwarven Village",
    "Moun",
    "Fairy Cave",
    "Creed's Mansion",
    "Evil Spirit Shrine",
    "Tristan Caves",
    "Pacalon Castle",
    "Nazca Ship",
    "Roft",
    "Moun",
    "Ancient Tower",
    "Devil's Head",
    "Force Sword Shrine",
    "Hawel's House",
    "Granseal Docks",
    "Dojo",
    "Headquarters",
    "Pangoat Valley",
    "Dark Caves",
    "At sea",
    "Achilles' Shrine",
    "Harpies' Pond",
    "Mount Volcano",
    "Prism Flowers",
    "",
    "Nazca Ship",
    "Ancient Tower",
    "Ancient Tower",
    "Ancient Tower",
    "Ancient Tower",
    "Ancient Tower",
    "Ribble's Shrine",
    "East Shrine",
    "Magic Tunnel",
    "Magic Tunnel",
    "Granseal Castle",
    "Granseal Kingdom",
    "Devil's Tail",
    "Southwest Parmecia",
    "South Parmecia",
    "Southeast Parmecia",
    "Pacalon Kingdom",
    "Bedoe Kingdom",
    "New Granseal Kingdom",
    "North Parmecia",
    "Nazca",
    "Roft",
    "Galam Kingdom",
    "Pacalon Kingdom",
];

fn force_2(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    let gold = ram.long(0xf600)?;
    if gold > 9_999_999 {
        return None;
    }
    // Flags lie next to each other, the highest bit of a byte first.
    let flags = ram.bytes(0xf686, 8)?;
    let flag = |number: u16| {
        let byte = flags.get(usize::from(number / 8))?;
        Some(byte & (0x80 >> (number % 8)) != 0)
    };
    let mut team = Vec::new();
    let mut force = 0u8;
    for who in 0..30 {
        let (joined, fights) = (flag(who)?, flag(32 + who)?);
        force += u8::from(joined);
        if !joined || !fights || team.len() == 6 {
            continue;
        }
        let own = 0xe800 + 56 * who;
        let health = (ram.word(own + 14)?, ram.word(own + 12)?);
        team.push(mate(ram.name(own, 10)?, ram.byte(own + 11)?, health)?);
    }
    if team.is_empty() {
        return None;
    }
    let place = PARMECIA.get(usize::from(ram.byte(0xf711)?))?;
    let gauges = vec![Gauge::count("Gold", gold), Gauge::count("Members", force)];
    Some(Page { place: (*place).to_owned(), gauges, team, ..Page::default() })
}

const DARKNESS: &[Part] = &[part(0x16a4, 0x1c)];

fn darkness(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    let gold = ram.long(0x16a4)?;
    if gold > 9_999_999 {
        return None;
    }
    let mut team = Vec::new();
    for (slot, name) in (0..).zip(["Hero", "Milo", "Pyra"]) {
        // One of the two is the most there can be, and that one is never smaller.
        let (one, other) = (ram.word(0x16a8 + 2 * slot)?, ram.word(0x16b4 + 2 * slot)?);
        let (now, most) = (one.min(other), one.max(other));
        // The two friends come later.
        if most == 0 && slot > 0 {
            continue;
        }
        if !(5..=999).contains(&most) {
            return None;
        }
        let health = Stock { now, most };
        team.push(Mate { name: name.to_owned(), level: 0, health });
    }
    Some(Page { gauges: vec![Gauge::count("Gold", gold)], team, ..Page::default() })
}

const STALKER: &[Part] =
    &[part(0x1040, 0x20), part(0x1204, 2), part(0x120e, 2), part(0x543e, 2), part(0x547e, 2)];

fn stalker(memory: &Memory) -> Option<Page> {
    // In the order in which the game numbers them, from 1.
    const FINDS: [&str; 16] = [
        "Magic Sword",
        "Ice Sword",
        "Thunder Sword",
        "Gaia Sword",
        "Fireproof Boots",
        "Iron Boots",
        "Healing Boots",
        "Snow Spikes",
        "Steel Breast",
        "Chrome Breast",
        "Shell Breast",
        "Hyper Breast",
        "Mars Stone",
        "Moon Stone",
        "Saturn Stone",
        "Venus Stone",
    ];
    let ram = Ram(memory);
    let (health, most, gold) = (ram.word(0x543e)?, ram.word(0x547e)?, ram.word(0x120e)?);
    // The part behind the point counts as a whole one.
    let shown = |own: u16| if own == 0 { 0 } else { own / 256 + 1 };
    // The story starts with rooms in which nobody plays.
    let story = matches!(ram.word(0x1204)?, 0x8b..=0x8f);
    if story || !(4..=99).contains(&shown(most)) || health > most || gold > 9999 {
        return None;
    }
    // Two to a byte, each one more than there are, and none before the first was found.
    let have = |item: u16| {
        let byte = ram.byte(0x1040 + item / 2)?;
        Some(if item % 2 == 0 { byte & 15 } else { byte >> 4 })
    };
    let mut goals = Vec::new();
    for (item, name) in (1..).zip(FINDS) {
        goals.push(Goal { name, done: have(item)? > 1 });
    }
    let gauges = vec![
        Gauge::of("Health", shown(health), shown(most)),
        Gauge::count("Gold", gold),
        Gauge::of("EkeEke", have(0)?.saturating_sub(1).min(9), 9u8),
    ];
    Some(Page { gauges, goals, ..Page::default() })
}

const OASIS: &[Part] = &[part(0x0d7a, 1), part(0x10ae, 2), part(0x1997, 1), part(0x1a70, 8)];

fn oasis(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    if !matches!(ram.word(0x10ae)?, 2 | 3) || ram.byte(0x1997)? != 0 {
        return None;
    }
    let gauges = vec![
        share("Health", ram.word(0x1a72)?, ram.word(0x1a70)?)?,
        share("Spirit", ram.word(0x1a76)?, ram.word(0x1a74)?)?,
    ];
    let met = ram.byte(0x0d7a)?;
    let goals = [("Dytto", 1), ("Efreet", 2), ("Shade", 4), ("Bow", 8)];
    let goals = goals.map(|(name, bit)| Goal { name, done: met & bit != 0 }).into();
    Some(Page { gauges, goals, ..Page::default() })
}

const CENTY: &[Part] = &[part(0xfe60, 8)];

fn centy(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    let (most, health, money) = (ram.word(0xfe60)?, ram.word(0xfe62)?, ram.word(0xfe66)?);
    if !(4..=255).contains(&most) || money > 9999 {
        return None;
    }
    let gauges = vec![share("Health", health, most)?, Gauge::count("Money", money)];
    Some(Page { gauges, ..Page::default() })
}

const FUNK: &[Part] = &[
    part(0x802e, 2),
    part(0x912c, 4),
    part(0x91ec, 26 * 7),
    part(0xa248, 12),
    part(0xa25a, 0x120),
    part(0xe212, 10),
];

/// Every level is eight screens wide and seven high, and the game keeps which ones the two saw.
fn funk(memory: &Memory) -> Option<Page> {
    const RANKS: [&str; 9] = [
        "Wiener",
        "Dufus",
        "Poindexter",
        "Peanut",
        "Dude",
        "Bro",
        "Homey",
        "Rapmaster",
        "Funklord",
    ];
    let ram = Ram(memory);
    let team = ram.word(0x802e)?;
    if team > 2 {
        return None;
    }
    // Whoever plays the first pad: ToeJam, or Earl on his own.
    let (who, most) = if team == 1 { (1, 31) } else { (0, 23) };
    let lives = |own: u16| Some(ram.byte(0xa248 + own)?).filter(|lives| *lives < 0x80);
    let left = lives(who)?;
    let rank = ram.byte(0xa250 + who)?;
    let (health, title) = (ram.byte(0xa252 + who)?, RANKS.get(usize::from(rank))?);
    let most = most + 4 * rank;
    let own = 0xa25a + 0x80 * who;
    let level = ram.byte(own + 0x4c)?;
    if level > 26 || health > most || left > 99 {
        return None;
    }
    let (x, y) = (ram.word(own)?, ram.word(own + 2)?);
    let chart = if (1..=25).contains(&level) {
        let mut seen = Vec::new();
        for row in 0..7 {
            let line = ram.byte(0x91ec + 7 * u16::from(level) + row)?;
            seen.push(u64::from(line.reverse_bits()));
        }
        let across = (f32::from(x.saturating_sub(72)) / 320.0).min(7.99);
        let down = (f32::from(y.saturating_sub(8)) / 256.0).min(6.99);
        let (key, size) = (u16::from(level), (8, 7));
        Some(Chart { land: true, key, size, at: (across, down), seen: Some(seen), room: None })
    } else {
        None
    };
    // Before a game there is nothing at all: no health, and no piece that is still missing.
    let missing = ram.bytes(0xe212, 10)?.iter().filter(|piece| **piece != 0).count();
    if health == 0 && missing == 0 {
        return None;
    }
    let found = u8::try_from(10 - missing).ok()?;
    let mut gauges = vec![
        Gauge::bar("Health", health, most),
        Gauge::count("Lives", left),
        Gauge::of("Ship pieces", found, 10u8),
        Gauge::count("Bucks", ram.byte(0xa24a + who)?),
        Gauge::count("Points", ram.word(0xa24c + 2 * who)?),
    ];
    if team == 2
        && let Some(earl) = lives(1)
    {
        gauges.push(Gauge::count("Earl's lives", earl));
    }
    let place = match level {
        0 => format!("Level 0, {title}"),
        _ => format!("Level {level}, {title}"),
    };
    Some(Page { place, chart, gauges, ..Page::default() })
}

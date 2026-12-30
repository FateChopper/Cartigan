//! Fists, blades and guns.

use super::*;

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Streets of Rage",
        systems: MEGA,
        titles: &[
            "bare knuckle",
            "bare knuckle ikari no tekken",
            "streets of rage 1",
            "streets of rage ~ bare knuckle",
            "bare knuckle ikari no tekken ~ streets of rage",
        ],
        bus: Bus::Mega,
        regions: EVERYWHERE,
        codes: &[],
        ask: |memory| once(memory, RAGE_1),
        read: rage_1,
        source: "github.com/Dandaman955/Streets-of-Rage-1-Disassembly-Redux, SoR.asm",
    },
    Sheet {
        name: "Streets of Rage 2",
        systems: MEGA,
        titles: &["streets of rage ii"],
        bus: Bus::Mega,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, RAGE_2),
        read: rage_2,
        source: "github.com/Farama-Foundation/stable-retro, StreetsOfRage2-Genesis-v0; \
                 github.com/gsaurus/sor-disassemblies, Streets of Rage 2",
    },
    Sheet {
        name: "Gunstar Heroes",
        systems: MEGA,
        titles: &[],
        bus: Bus::Mega,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, GUNSTAR),
        read: gunstar,
        source: "github.com/1nputs/gunstars, src/hud.c and src/demo.c",
    },
    Sheet {
        name: "Alien Soldier",
        systems: MEGA,
        titles: &[],
        bus: Bus::Mega,
        regions: &[Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, SOLDIER),
        read: soldier,
        source: "github.com/RetrolariumLab/alien_soldier_src, docs/ram_map.md",
    },
];

const RAGE_1: &[Part] = &[part(0xb832, 2), part(0xff00, 0x2c)];

fn rage_1(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    let round = ram.word(0xff02)?;
    if ram.word(0xff00)? != 0x16 || ram.byte(0xff2a)? != 0 || round > 7 {
        return None;
    }
    // Both are a single digit on the screen.
    let digit = |own: u16| Some(ram.byte(own)?.min(9));
    let gauges = vec![
        share("Health", ram.word(0xb832)?, 0x50u8)?,
        Gauge::count("Lives", digit(0xff20)?),
        Gauge::count("Police calls", digit(0xff21)?),
        Gauge::count("Score", ram.decimal(0xff08, 4)?),
    ];
    Some(Page { place: format!("Round {}", round + 1), gauges, ..Page::default() })
}

const RAGE_2: &[Part] = &[part(0xef80, 0x20)];

fn rage_2(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    // Nobody is there with an empty bar and without points.
    let (health, score) = (ram.word(0xef80)?, ram.decimal(0xef95, 4)?);
    if health == 0 && score == 0 || score > 9_999_999 {
        return None;
    }
    let gauges = vec![share("Health", health, 0x68u8)?, Gauge::count("Score", score)];
    Some(Page { gauges, ..Page::default() })
}

const GUNSTAR: &[Part] = &[part(0xa424, 2), part(0xa464, 0x0e)];

fn gunstar(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    let life = ram.word(0xa424)?;
    if !(1..=999).contains(&life) || ram.byte(0xa464)? > 9 {
        return None;
    }
    // The two weapons in hand, or none.
    for hand in [0xa46e, 0xa470] {
        if !matches!(ram.word(hand)?, 0 | 4 | 8 | 0x0c | 0x10) {
            return None;
        }
    }
    // Nine digits in five bytes.
    let score = ram.decimal(0xa464, 1)? * 100_000_000 + ram.decimal(0xa465, 4)?;
    let gauges = vec![Gauge::count("Life", life), Gauge::count("Score", score)];
    Some(Page { gauges, ..Page::default() })
}

const SOLDIER: &[Part] = &[part(0xa212, 8), part(0xa228, 2), part(0xa284, 2), part(0xff5a, 2)];

fn soldier(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    if !matches!(ram.word(0xa284)?, 0x0c | 0x10) || ram.word(0xff5a)? != 0 {
        return None;
    }
    let gauges = vec![
        share("Health", ram.word(0xa216)?, ram.word(0xa218)?)?,
        Gauge::count("Credits", ram.decimal(0xa228, 2)?),
        Gauge::count("Score", ram.decimal(0xa212, 4)?),
    ];
    Some(Page { gauges, ..Page::default() })
}

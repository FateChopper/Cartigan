//! Games about running and jumping.

use super::super::super::sheet::Region::{America, Europe, Japan};
use super::super::super::{Bus, Gauge, Goal, Memory, Page, Part, Sheet};
use super::super::once;
use super::{ADVANCE, follow};

pub(super) const MIRROR: Sheet = Sheet {
    name: "Kirby & The Amazing Mirror",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["B8KE"],
    ask: |memory| once(memory, &[(KIRBY + 0x78, 0x90), (0x0203_8970, 4)]),
    read: mirror,
    source: "github.com/jiangzhengwenjz/katam, linker.ld, include/kirby.h and src/hud.c",
};

pub(super) const WARIO: Sheet = Sheet {
    name: "Wario Land 4",
    systems: ADVANCE,
    titles: &["wario land advance youki no otakara", "wario land advance"],
    bus: Bus::Advance,
    regions: &[America, Europe, Japan],
    codes: &["AWA"],
    ask: |memory| once(memory, WARIO_PARTS),
    read: wario,
    source: "github.com/lilDavid/warioland4, linker.ld, include/main.h and include/score.h",
};

pub(super) const WORLD: Sheet = Sheet {
    name: "Super Mario World: Super Mario Advance 2",
    systems: ADVANCE,
    titles: &["super mario advance 2", "super mario advance 2 super mario world"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["AA2E"],
    ask: |memory| once(memory, WORLD_PARTS),
    read: world,
    source: "github.com/KarisaAdvynia/sma2-disasm, asm/Code.asm and asm/Data.asm",
};

pub(super) const ISLAND: Sheet = Sheet {
    name: "Yoshi's Island: Super Mario Advance 3",
    systems: ADVANCE,
    titles: &["super mario advance 3", "super mario advance 3 yoshis island"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["A3AE"],
    ask: |memory| once(memory, ISLAND_PARTS),
    read: island,
    source: "github.com/KarisaAdvynia/sma3-disasm, asm",
};

pub(super) const BROS: Sheet = Sheet {
    name: "Super Mario Advance 4: Super Mario Bros. 3",
    systems: ADVANCE,
    titles: &["super mario advance 4", "super mario bros 3 super mario advance 4"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["AX4E"],
    ask: |memory| once(memory, BROS_PARTS),
    read: bros,
    source: "github.com/KarisaAdvynia/sma4-disasm, asm",
};

pub(super) const SONIC_1: Sheet = Sheet {
    name: "Sonic Advance",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America, Europe],
    codes: &["ASOE", "ASOP"],
    ask: |memory| once(memory, SONIC_1_PARTS),
    read: sonic_1,
    source: "github.com/SAT-R/sa2, src/game/globals.c",
};

pub(super) const SONIC_2: Sheet = Sheet {
    name: "Sonic Advance 2",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America, Europe, Japan],
    codes: &["A2N"],
    ask: |memory| once(memory, SONIC_2_PARTS),
    read: sonic_2,
    source: "github.com/SAT-R/sa2, src/game/globals.c and include/game/sa2/save.h",
};

pub(super) const SONIC_3: Sheet = Sheet {
    name: "Sonic Advance 3",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America, Europe],
    codes: &["B3SE", "B3SP"],
    ask: |memory| once(memory, &[(STAGE, 0xb5)]),
    read: sonic_3,
    source: "github.com/SAT-R/sa3, sym_iwram.txt and include/game/sa3/stage/stage.h",
};

pub(super) const KONG_1: Sheet = Sheet {
    name: "Donkey Kong Country",
    systems: ADVANCE,
    titles: &["super donkey kong"],
    bus: Bus::Advance,
    regions: &[America, Europe, Japan],
    codes: &[],
    ask: |memory| once(memory, KONG_1_PARTS),
    read: kong_1,
    source: "github.com/GamingFanboy365/dkcgba-disasm, docs/ram.md",
};

pub(super) const KONG_2: Sheet = Sheet {
    name: "Donkey Kong Country 2",
    systems: ADVANCE,
    titles: &["donkey kong country 2 diddys kong quest", "super donkey kong 2"],
    bus: Bus::Advance,
    regions: &[America, Europe, Japan],
    codes: &[],
    ask: |memory| once(memory, KONG_2_PARTS),
    read: kong_2,
    source: "github.com/GamingFanboy365/dkc2gba-disasm, symbols/us.sym and symbols/structs.txt",
};

pub(super) const KONG_3: Sheet = Sheet {
    name: "Donkey Kong Country 3",
    systems: ADVANCE,
    titles: &["donkey kong country 3 dixie kongs double trouble", "super donkey kong 3"],
    bus: Bus::Advance,
    regions: &[America, Europe, Japan],
    codes: &[],
    ask: |memory| once(memory, KONG_3_PARTS),
    read: kong_3,
    source: "github.com/GamingFanboy365/dkc3gba-disasm, symbols/us.sym and docs",
};

const KIRBY: u32 = 0x0202_0ee0;

fn mirror(memory: &Memory) -> Option<Page> {
    let own = |at: u32| memory.byte(KIRBY + at);
    // What Kirby does is a part of the cartridge, and there is nothing while there is no Kirby.
    let doing = memory.long(KIRBY + 0x78)?;
    let (health, most) = (own(0x100)?, own(0x101)?);
    // Below zero for a moment when he is hurt too much.
    let health = if health > 0x7f { 0 } else { health };
    let (lives, battery) = (own(0x102)?, own(0xdc)?);
    let sound = (0x0800_0000..0x0a00_0000).contains(&doing) && (6..=10).contains(&most);
    if !sound || health > most || lives > 99 || battery > 3 {
        return None;
    }
    let mut gauges = vec![
        Gauge::bar("Vitality", health, most),
        Gauge::count("Lives", lives),
        Gauge::of("Phone battery", battery, 3u8),
    ];
    let shards = memory.byte(0x0203_8970)?;
    gauges.push(Gauge::of("Mirror shards", shards.count_ones(), 8u8));
    Some(Page { gauges, ..Page::default() })
}

const WARIO_PARTS: &[Part] =
    &[(0x0300_0002, 2), (0x0300_0bf0, 0x1e), (0x0300_0c3a, 2), (0x0300_1910, 1)];

fn wario(memory: &Memory) -> Option<Page> {
    let mode = memory.word(0x0300_0c3a)?;
    let passage = match memory.byte(0x0300_0002)? {
        0 => "Entry Passage",
        1 => "Emerald Passage",
        2 => "Ruby Passage",
        3 => "Topaz Passage",
        4 => "Sapphire Passage",
        5 => "Golden Pyramid",
        _ => return None,
    };
    let stage = memory.byte(0x0300_0003).filter(|stage| *stage < 5)?;
    let hearts = memory.byte(0x0300_1910).filter(|hearts| *hearts <= 8)?;
    // The last zero is only drawn.
    let coins =
        |at: u32| memory.long(at).filter(|coins| *coins < 1_000_000).map(|coins| coins * 10);
    let (all, own) = (coins(0x0300_0bf4)?, coins(0x0300_0bf8)?);
    if !matches!(mode, 1 | 2 | 4) {
        return None;
    }
    if mode == 1 {
        let gauges = vec![Gauge::count("Coins", all)];
        return Some(Page { place: passage.to_owned(), gauges, ..Page::default() });
    }
    let mut gauges = vec![Gauge::hearts(hearts, 8u8, 1), Gauge::count("Coins", own)];
    // Only a level has pieces to find and a way back against the clock.
    let mut goals = Vec::new();
    if stage < 4 {
        let digits = memory.bytes(0x0300_0bf0, 3)?;
        let started = memory.byte(0x0300_0c0d)? != 0;
        if started && digits[0] < 10 && digits[1] < 6 && digits[2] < 10 {
            let left = [60u32, 10, 1].iter().zip(digits).map(|(one, own)| one * u32::from(*own));
            gauges.push(Gauge::clock("Time left", left.sum::<u32>()));
        }
        let names = [
            "Upper right piece",
            "Lower right piece",
            "Lower left piece",
            "Upper left piece",
            "CD",
            "Keyzer",
        ];
        let found = memory.bytes(0x0300_0c07, 6)?;
        goals = names
            .into_iter()
            .zip(found)
            .map(|(name, own)| Goal { name, done: *own != 0 })
            .collect();
    }
    Some(Page { place: passage.to_owned(), gauges, goals, paused: mode == 4, ..Page::default() })
}

const WORLD_PARTS: &[Part] =
    &[(0x0300_2bc6, 2), (0x0300_42bc, 0x44), (0x0300_54cb, 1), (0x0300_54e2, 3), (0x0300_79f8, 1)];

fn world(memory: &Memory) -> Option<Page> {
    // The old Mario Bros. is on the same cartridge.
    let step = memory.byte(0x0300_2bc6)?;
    if memory.byte(0x0300_79f8)? != 1 || !(0x1c..=0x24).contains(&step) {
        return None;
    }
    let lives = memory.word(0x0300_42bc).filter(|lives| *lives < 999)?;
    let coins = memory.byte(0x0300_42ff).filter(|coins| *coins < 100)?;
    let exits = memory.byte(0x0300_42f5).filter(|exits| *exits <= 96)?;
    let mut gauges = vec![Gauge::count("Lives", lives + 1), Gauge::count("Coins", coins)];
    if step == 0x24 {
        gauges.extend(memory.digits(0x0300_54e2, 3).map(|time| Gauge::count("Time", time)));
        let dragons = memory.byte(0x0300_54cb).filter(|dragons| *dragons <= 5)?;
        gauges.push(Gauge::of("Dragon Coins", dragons, 5u8));
    }
    gauges.push(Gauge::count("Bonus stars", memory.byte(0x0300_42fd)?));
    gauges.push(Gauge::of("Exits found", exits, 96u8));
    Some(Page { gauges, ..Page::default() })
}

const ISLAND_PARTS: &[Part] =
    &[(0x0300_627e, 4), (0x0300_6a9a, 2), (0x0300_6ac8, 0x10), (0x0300_6b05, 1), (0x0300_6d64, 1)];

fn island(memory: &Memory) -> Option<Page> {
    // Something else on this cartridge is the old Mario Bros.
    if memory.byte(0x0300_6d64)? != 0 || memory.word(0x0300_6ac8)? != 0 {
        return None;
    }
    let step = memory.byte(0x0300_6b05)?;
    let lives = memory.word(0x0300_627e).filter(|lives| *lives <= 999)?;
    let coins = memory.word(0x0300_6280).filter(|coins| *coins < 100)?;
    let mut gauges = vec![Gauge::count("Lives", lives), Gauge::count("Coins", coins)];
    match step {
        0x0d => {
            // Tenths of a star, and only whole ones are drawn.
            let stars = memory.word(0x0300_6ace).filter(|stars| *stars <= 309)? / 10;
            let red = memory.word(0x0300_6ad6).filter(|red| *red <= 20)?;
            let flowers = memory.word(0x0300_6a9a).filter(|flowers| *flowers <= 5)?;
            gauges.insert(0, Gauge::of("Stars", stars, 30u8));
            gauges.push(Gauge::of("Red Coins", red, 20u8));
            gauges.push(Gauge::of("Flowers", flowers, 5u8));
        }
        0x0b | 0x0c | 0x10 | 0x35 | 0x40 | 0x43 => {}
        _ => return None,
    }
    Some(Page { gauges, ..Page::default() })
}

const BROS_PARTS: &[Part] = &[
    (0x0300_2a69, 5),
    (0x0300_2c58, 0x2c),
    (0x0300_2d77, 1),
    (0x0300_3774, 1),
    (0x0300_3a2f, 1),
    (0x0300_3a48, 2),
];

fn bros(memory: &Memory) -> Option<Page> {
    const PLACES: [&str; 8] =
        ["World 1", "World 2", "World 3", "World 4", "World 5", "World 6", "World 7", "World 8"];
    if !(0x10..=0x1e).contains(&memory.byte(0x0300_3774)?) {
        return None;
    }
    let place = PLACES.get(usize::from(memory.byte(0x0300_2a69)?))?;
    let (lives, coins) = match memory.byte(0x0300_2d77)? {
        0 => (0x0300_2a6a, 0x0300_2c58),
        1 => (0x0300_2a6c, 0x0300_2c83),
        _ => return None,
    };
    // The levels that came on cards have lives of their own.
    let lives = if memory.byte(0x0300_3a2f)? != 0 { 0x0300_3a48 } else { lives };
    let lives = memory.word(lives)?.wrapping_add(1);
    let coins = memory.byte(coins).filter(|coins| *coins < 100)?;
    if lives > 999 {
        return None;
    }
    let gauges = vec![Gauge::count("Lives", lives), Gauge::count("Coins", coins)];
    Some(Page { place: (*place).to_owned(), gauges, ..Page::default() })
}

/// Score, time and rings as all three games show them. Their clock ends at ten minutes.
fn run(rings: u16, frames: u32) -> Option<Vec<Gauge>> {
    (rings <= 999 && frames <= 36_000)
        .then(|| vec![Gauge::count("Rings", rings), Gauge::clock("Time", frames / 60)])
}

const SONIC_1_PARTS: &[Part] =
    &[(0x0300_4fec, 2), (0x0300_5024, 0x14), (0x0300_505c, 0x10), (0x0300_514c, 1)];

fn sonic_1(memory: &Memory) -> Option<Page> {
    // This is only there in a level.
    follow(memory, 0x0300_5068, 4)?;
    let mode = memory.byte(0x0300_505c).filter(|mode| *mode < 2)?;
    let level = memory.byte(0x0300_514c)?;
    let zone = match level {
        0 | 1 => "Neo Green Hill",
        2 | 3 => "Secret Base",
        4 | 5 => "Casino Paradise",
        6 | 7 => "Ice Mountain",
        8 | 9 => "Angel Island",
        10 => "Egg Rocket",
        11 => "Cosmic Angel",
        12 => "X-Zone",
        13 => "Moon Zone",
        _ => return None,
    };
    let place = if level < 10 { format!("{zone}, act {}", level % 2 + 1) } else { zone.to_owned() };
    let mut gauges = run(memory.word(0x0300_4fec)?, memory.long(0x0300_5034)?)?;
    if mode == 0 {
        gauges.extend(lives_and_score(memory, 0x0300_5024, 0x0300_5030)?);
    }
    Some(Page { place, gauges, ..Page::default() })
}

/// The games count the life that is being played, and do not draw it.
fn lives_and_score(memory: &Memory, lives: u32, score: u32) -> Option<[Gauge; 2]> {
    let lives = memory.byte(lives)?.saturating_sub(1).min(9);
    let score = memory.long(score).filter(|score| *score < 100_000_000)?;
    Some([Gauge::count("Lives", lives), Gauge::count("Score", score)])
}

const SONIC_2_PARTS: &[Part] = &[
    (0x0200_2664, 5),
    (0x0300_53f0, 2),
    (0x0300_5448, 12),
    (0x0300_5490, 4),
    (0x0300_54cc, 0x2c),
    (0x0300_55b4, 1),
];

fn sonic_2(memory: &Memory) -> Option<Page> {
    follow(memory, 0x0300_54dc, 4)?;
    let mode = memory.byte(0x0300_54cc).filter(|mode| *mode < 3)?;
    let level = memory.byte(0x0300_55b4)?;
    let zone = match level / 4 {
        0 => "Leaf Forest",
        1 => "Hot Crater",
        2 => "Music Plant",
        3 => "Ice Paradise",
        4 => "Sky Canyon",
        5 => "Techno Base",
        6 => "Egg Utopia",
        7 if level == 28 => "XX",
        7 if level == 29 => "True Area 53",
        _ => return None,
    };
    let place = match level % 4 {
        _ if level >= 28 => zone.to_owned(),
        2 => format!("{zone}, boss"),
        act @ (0 | 1) => format!("{zone}, act {}", act + 1),
        _ => return None,
    };
    let mut gauges = run(memory.word(0x0300_53f0)?, memory.long(0x0300_5490)?)?;
    if mode == 0 {
        gauges.extend(lives_and_score(memory, 0x0300_5448, 0x0300_5450)?);
        let rings = memory.byte(0x0300_54f4).filter(|rings| *rings <= 7)?;
        gauges.push(Gauge::of("Special rings", rings, 7u8));
        // Everybody collects their own.
        let who = memory.byte(0x0300_54f0).filter(|who| *who < 5)?;
        let emeralds = memory.byte(0x0200_2664 + u32::from(who))? & 0x7f;
        gauges.push(Gauge::of("Chaos Emeralds", emeralds.count_ones(), 7u8));
    }
    Some(Page { place, gauges, ..Page::default() })
}

const STAGE: u32 = 0x0300_08a0;

fn sonic_3(memory: &Memory) -> Option<Page> {
    follow(memory, STAGE + 0x94, 4)?;
    let own = |at: u32| memory.byte(STAGE + at);
    // One is the demo.
    let mode = own(3).filter(|mode| matches!(mode, 0 | 3))?;
    let zone = match own(9)? {
        0 => "Route 99",
        1 => "Sunset Hill",
        2 => "Ocean Base",
        3 => "Toy Kingdom",
        4 => "Twinkle Snow",
        5 => "Cyber Track",
        6 => "Chaos Angel",
        7 => "Altar Emerald",
        _ => return None,
    };
    let place = match own(10)? {
        act @ 3..=5 => format!("{zone}, act {}", act - 2),
        7 => format!("{zone}, boss"),
        0..=9 => zone.to_owned(),
        _ => return None,
    };
    let rings = memory.word(STAGE + 0xac)?;
    let mut gauges = run(rings, memory.word(STAGE + 0xae)?.into())?;
    if mode == 0 {
        gauges.push(Gauge::count("Lives", own(0xb4)?.min(9)));
    }
    Some(Page { place, gauges, ..Page::default() })
}

const KONG_1_PARTS: &[Part] =
    &[(0x0300_0048, 1), (0x0300_00bc, 4), (0x0300_0f34, 16), (0x0300_0f9c, 4), (0x0300_0fc0, 0x1e)];

/// Where one of the three games keeps what the others keep elsewhere.
struct Kongs {
    /// The addresses of the level and of the map of the world, of which one is there.
    level: u32,
    map: u32,
    letters: u32,
    paused: u32,
    lives: u32,
}

impl Kongs {
    /// Lives, letters and nothing else yet.
    fn page(&self, memory: &Memory) -> Option<Page> {
        let level = follow(memory, self.level, 4).is_some();
        if !level && follow(memory, self.map, 4).is_none() {
            return None;
        }
        let lives = memory.word(self.lives).filter(|lives| *lives <= 99)?;
        let letters: Option<Vec<u32>> =
            (0..4).map(|own| memory.long(self.letters + own * 4)).collect();
        let goals = ["K", "O", "N", "G"].into_iter().zip(letters?);
        let goals = goals.filter(|_| level).map(|(name, own)| Goal { name, done: own != 0 });
        Some(Page {
            gauges: vec![Gauge::count("Lives", lives)],
            goals: goals.collect(),
            paused: memory.byte(self.paused)? != 0,
            ..Page::default()
        })
    }
}

/// How many bits are set there. The games keep one for each thing that was found.
fn found(memory: &Memory, at: u32, count: usize) -> Option<u32> {
    Some(memory.bytes(at, count)?.iter().map(|own| own.count_ones()).sum())
}

fn kong_1(memory: &Memory) -> Option<Page> {
    let own = Kongs {
        level: 0x0300_0f9c,
        map: 0x0300_00bc,
        letters: 0x0300_0f34,
        paused: 0x0300_0048,
        lives: 0x0300_0fc8,
    };
    let mut page = own.page(memory)?;
    let bananas = memory.word(0x0300_0fdc).filter(|own| *own < 1000)?;
    page.gauges.push(Gauge::count("Bananas", bananas));
    Some(page)
}

const KONG_2_PARTS: &[Part] = &[
    (0x0300_01c8, 1),
    (0x0300_01e4, 16),
    (0x0300_024c, 4),
    (0x0300_0488, 1),
    (0x0300_05e4, 0x8a),
    (0x0300_0bc8, 4),
];

fn kong_2(memory: &Memory) -> Option<Page> {
    // The title and the choice of a game.
    if memory.byte(0x0300_01c8)? == 0 {
        return None;
    }
    let own = Kongs {
        level: 0x0300_024c,
        map: 0x0300_0bc8,
        letters: 0x0300_01e4,
        paused: 0x0300_0488,
        lives: 0x0300_05e4,
    };
    let mut page = own.page(memory)?;
    let bananas = memory.word(0x0300_05f6).filter(|own| *own < 1000)?;
    page.gauges.extend([
        Gauge::count("Bananas", bananas),
        Gauge::count("Banana Coins", memory.byte(0x0300_065a).filter(|own| *own < 100)?),
        Gauge::count("Kremkoins", found(memory, 0x0300_065b, 10)?),
        Gauge::count("DK Coins", found(memory, 0x0300_0665, 9)?),
    ]);
    Some(page)
}

const KONG_3_PARTS: &[Part] = &[
    (0x0300_03a8, 1),
    (0x0300_03c4, 16),
    (0x0300_0434, 4),
    (0x0300_0458, 2),
    (0x0300_04e4, 0x14),
    (0x0300_08a0, 1),
    (0x0300_1214, 4),
];

fn kong_3(memory: &Memory) -> Option<Page> {
    if memory.byte(0x0300_03a8)? == 0 {
        return None;
    }
    let own = Kongs {
        level: 0x0300_0434,
        map: 0x0300_1214,
        letters: 0x0300_03c4,
        paused: 0x0300_08a0,
        lives: 0x0300_0458,
    };
    let mut page = own.page(memory)?;
    page.gauges.extend([
        Gauge::count("Bear Coins", memory.byte(0x0300_04e4).filter(|own| *own < 100)?),
        Gauge::of("Bonus Coins", found(memory, 0x0300_04e5, 13)?, 98u8),
        Gauge::count("DK Coins", found(memory, 0x0300_04f2, 6)?),
    ]);
    Some(page)
}

#[cfg(test)]
mod tests {
    use super::super::super::super::Page;
    use super::super::super::tests::{page, page_of};

    type Puts = Vec<(u32, Vec<u8>)>;

    fn with(puts: &Puts, more: &[(u32, &[u8])]) -> Puts {
        let mut puts = puts.clone();
        puts.extend(more.iter().map(|(at, bytes)| (*at, bytes.to_vec())));
        puts
    }

    fn numbers(page: &Page) -> Vec<(&str, u32)> {
        page.gauges.iter().map(|own| (own.name, own.now)).collect()
    }

    #[test]
    fn kirby_and_the_amazing_mirror() {
        let name = "Kirby & The Amazing Mirror (USA)";
        let own: Puts = vec![
            (0x0202_0f58, vec![1, 0, 3, 8]),
            (0x0202_0fbc, vec![2]),
            (0x0202_0fe0, vec![5, 7, 12]),
            (0x0203_8970, vec![0b1001]),
        ];
        let game = page_of("GBA", name, Some("B8KE"), &own).unwrap();
        let all = [("Vitality", 5), ("Lives", 12), ("Phone battery", 2), ("Mirror shards", 2)];
        assert_eq!(numbers(&game), all);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0202_0f58, &[0; 4])])), None);
    }

    #[test]
    fn wario_land_4() {
        let own: Puts = vec![
            (0x0300_0002, vec![2, 1]),
            (0x0300_0bf0, vec![1, 3, 5, 0, 0x10, 0x27, 0, 0, 0x2c, 1, 0, 0]),
            (0x0300_0c07, vec![1, 0, 0, 1, 0, 1, 1]),
            (0x0300_0c3a, vec![2, 0]),
            (0x0300_1910, vec![6]),
        ];
        for (name, code) in [
            ("Wario Land 4 (USA, Europe)", "AWAE"),
            ("Wario Land Advance - Youki no Otakara (Japan)", "AWAJ"),
        ] {
            let game = page_of("GBA", name, Some(code), &own).unwrap();
            assert_eq!(game.place, "Ruby Passage");
            assert_eq!(numbers(&game), [("Hearts", 6), ("Coins", 3000), ("Time left", 95)]);
            let done: Vec<_> = game.goals.iter().map(|own| own.done).collect();
            assert_eq!(done, [true, false, false, true, false, true]);
            let choice = page("GBA", name, &with(&own, &[(0x0300_0c3a, &[1])])).unwrap();
            assert_eq!(numbers(&choice), [("Coins", 100_000)]);
            // A demo.
            assert_eq!(page("GBA", name, &with(&own, &[(0x0300_0c3a, &[8])])), None);
        }
    }

    #[test]
    fn super_mario_advance_2() {
        let name = "Super Mario World - Super Mario Advance 2 (USA, Australia)";
        let own: Puts = vec![
            (0x0300_2bc6, vec![0x24]),
            (0x0300_42bc, vec![4, 0]),
            (0x0300_42f5, vec![20]),
            (0x0300_42fd, vec![33, 0, 71]),
            (0x0300_54cb, vec![3]),
            (0x0300_54e2, vec![2, 9, 7]),
            (0x0300_79f8, vec![1]),
        ];
        let game = page_of("GBA", name, Some("AA2E"), &own).unwrap();
        assert_eq!(
            numbers(&game),
            [
                ("Lives", 5),
                ("Coins", 71),
                ("Time", 297),
                ("Dragon Coins", 3),
                ("Bonus stars", 33),
                ("Exits found", 20)
            ]
        );
        // On its map there is no time.
        assert_eq!(
            page("GBA", name, &with(&own, &[(0x0300_2bc6, &[0x1e])])).unwrap().gauges.len(),
            4
        );
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_2bc6, &[0x1b])])), None);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_79f8, &[0])])), None);
    }

    #[test]
    fn super_mario_advance_3() {
        let name = "Yoshi's Island - Super Mario Advance 3 (USA)";
        let own: Puts = vec![
            (0x0300_627e, vec![9, 0, 42, 0]),
            (0x0300_6a9a, vec![2, 0]),
            (0x0300_6ace, vec![155, 0]),
            (0x0300_6ad6, vec![11, 0]),
            (0x0300_6b05, vec![0x0d]),
        ];
        let game = page_of("GBA", name, Some("A3AE"), &own).unwrap();
        assert_eq!(
            numbers(&game),
            [("Stars", 15), ("Lives", 9), ("Coins", 42), ("Red Coins", 11), ("Flowers", 2)]
        );
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_6b05, &[2])])), None);
    }

    #[test]
    fn super_mario_advance_4() {
        let name = "Super Mario Advance 4 - Super Mario Bros. 3 (USA)";
        let own: Puts = vec![
            (0x0300_2a69, vec![3, 4, 0, 6, 0]),
            (0x0300_2c58, vec![15]),
            (0x0300_2c83, vec![88]),
            (0x0300_3774, vec![0x1a]),
        ];
        let game = page_of("GBA", name, Some("AX4E"), &own).unwrap();
        assert_eq!(game.place, "World 4");
        assert_eq!(numbers(&game), [("Lives", 5), ("Coins", 15)]);
        let second = page("GBA", name, &with(&own, &[(0x0300_2d77, &[1])])).unwrap();
        assert_eq!(numbers(&second), [("Lives", 7), ("Coins", 88)]);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_3774, &[3])])), None);
    }

    #[test]
    fn sonic_advance() {
        let name = "Sonic Advance (USA) (En,Ja)";
        let own: Puts = vec![
            (0x0300_4fec, vec![57, 0]),
            (0x0300_5024, vec![4]),
            (0x0300_5030, vec![0x10, 0x27, 0, 0, 0x10, 0x0e, 0, 0]),
            (0x0300_5068, vec![0, 0x40, 0, 3]),
            (0x0300_514c, vec![7]),
        ];
        let game = page_of("GBA", name, Some("ASOE"), &own).unwrap();
        assert_eq!(game.place, "Ice Mountain, act 2");
        let all = [("Rings", 57), ("Time", 60), ("Lives", 3), ("Score", 10_000)];
        assert_eq!(numbers(&game), all);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_5068, &[0; 4])])), None);
    }

    #[test]
    fn sonic_advance_2() {
        let name = "Sonic Advance 2 (Europe) (En,Ja,Fr,De,Es,It)";
        let own: Puts = vec![
            (0x0200_2665, vec![0b111]),
            (0x0300_53f0, vec![0x2c, 1]),
            (0x0300_5448, vec![200, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0]),
            (0x0300_5490, vec![59, 0, 0, 0]),
            (0x0300_54dc, vec![0, 0x40, 0, 3]),
            (0x0300_54f0, vec![1, 0, 0, 0, 6]),
            (0x0300_55b4, vec![10]),
        ];
        let game = page_of("GBA", name, Some("A2NP"), &own).unwrap();
        assert_eq!(game.place, "Music Plant, boss");
        assert_eq!(
            numbers(&game),
            [
                ("Rings", 300),
                ("Time", 0),
                ("Lives", 9),
                ("Score", 100),
                ("Special rings", 6),
                ("Chaos Emeralds", 3)
            ]
        );
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_55b4, &[40])])), None);
    }

    #[test]
    fn sonic_advance_3() {
        let name = "Sonic Advance 3 (USA) (En,Ja,Fr,De,Es,It)";
        let own: Puts = vec![
            (0x0300_08a9, vec![1, 4]),
            (0x0300_0934, vec![0, 0x40, 0, 3]),
            (0x0300_094c, vec![12, 0, 0x2c, 1]),
            (0x0300_0954, vec![5]),
        ];
        let game = page_of("GBA", name, Some("B3SE"), &own).unwrap();
        assert_eq!(game.place, "Sunset Hill, act 2");
        assert_eq!(numbers(&game), [("Rings", 12), ("Time", 5), ("Lives", 5)]);
        // A demo.
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_08a3, &[1])])), None);
    }

    #[test]
    fn donkey_kong_country() {
        let name = "Donkey Kong Country (USA)";
        let own: Puts = vec![
            (0x0300_0f34, vec![1, 0, 0, 0, 0, 0, 0, 0, 1]),
            (0x0300_0f9c, vec![0, 0x10, 0, 2]),
            (0x0300_0fc8, vec![5, 0]),
            (0x0300_0fdc, vec![73, 0]),
        ];
        let game = page("GBA", name, &own).unwrap();
        assert_eq!(numbers(&game), [("Lives", 5), ("Bananas", 73)]);
        let done: Vec<_> = game.goals.iter().map(|own| own.done).collect();
        assert_eq!(done, [true, false, true, false]);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_0f9c, &[0; 4])])), None);
    }

    #[test]
    fn donkey_kong_country_2() {
        let name = "Donkey Kong Country 2 (USA)";
        let own: Puts = vec![
            (0x0300_01c8, vec![1]),
            (0x0300_05e4, vec![7, 0]),
            (0x0300_05f6, vec![20, 0]),
            (0x0300_065a, vec![13, 0b11, 0, 1]),
            (0x0300_0665, vec![0b10]),
            (0x0300_0bc8, vec![0, 0x10, 0, 2]),
        ];
        let game = page("GBA", name, &own).unwrap();
        assert_eq!(
            numbers(&game),
            [
                ("Lives", 7),
                ("Bananas", 20),
                ("Banana Coins", 13),
                ("Kremkoins", 3),
                ("DK Coins", 1)
            ]
        );
        // On the map of the island there are no letters.
        assert!(game.goals.is_empty());
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_01c8, &[0])])), None);
    }

    #[test]
    fn donkey_kong_country_3() {
        let name = "Donkey Kong Country 3 (USA)";
        let own: Puts = vec![
            (0x0300_03a8, vec![2]),
            (0x0300_0434, vec![0, 0x10, 0, 2]),
            (0x0300_0458, vec![6, 0]),
            (0x0300_04e4, vec![30, 0xff]),
            (0x0300_04f2, vec![0b110]),
            (0x0300_08a0, vec![1]),
        ];
        let game = page("GBA", name, &own).unwrap();
        let all = [("Lives", 6), ("Bear Coins", 30), ("Bonus Coins", 8), ("DK Coins", 2)];
        assert_eq!(numbers(&game), all);
        assert!(game.paused && game.goals.len() == 4);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0300_0458, &[100])])), None);
    }
}

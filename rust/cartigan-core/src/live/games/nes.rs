//! Nintendo Entertainment System and Famicom. The working memory is at `0000`, that of the
//! cartridge at `6000`.

use super::super::sheet::Region::{America, Europe, Japan};
use super::super::{Bus, Chart, Gauge, Goal, Memory, Page, Part, Region, Sheet};
use super::once;

mod action;
mod team;

pub(super) use action::SHEETS as ACTION;
pub(super) use team::SHEETS as TEAM;

const WEST: &[Region] = &[America, Europe];
const ALL: &[Region] = &[America, Europe, Japan];

/// A sheet for this console. No game here has a code of its edition.
const fn sheet(
    name: &'static str,
    titles: &'static [&'static str],
    regions: &'static [Region],
    ask: fn(&Memory) -> Vec<Part>,
    read: fn(&Memory) -> Option<Page>,
    source: &'static str,
) -> Sheet {
    Sheet { name, systems: &["NES"], titles, bus: Bus::Nes, regions, codes: &[], ask, read, source }
}

/// A page without a map.
fn shown(place: impl Into<String>, gauges: Vec<Gauge>) -> Option<Page> {
    Some(Page { place: place.into(), gauges, ..Page::default() })
}

/// Goals by the bits of a byte, the lowest first.
fn bits(byte: u8, names: &[&'static str]) -> Vec<Goal> {
    let goal = |(bit, name): (usize, &&'static str)| Goal { name, done: byte >> bit & 1 != 0 };
    names.iter().enumerate().map(goal).collect()
}

pub(super) static SHEETS: &[Sheet] = &[
    sheet(
        "The Legend of Zelda",
        &["zelda", "zelda 1", "legend of zelda 1"],
        WEST,
        |memory| {
            let first = once(memory, ZELDA);
            // The shape of a dungeon is on the cartridge, and only matters inside of one.
            let inside = memory.byte(0x10).is_some_and(|level| level != 0);
            if first.is_empty() && inside { once(memory, ZELDA_LEVEL) } else { first }
        },
        zelda,
        "github.com/aldonunez/zelda1-disassembly, src/Variables.inc, Z_01.asm and Z_05.asm",
    ),
    sheet(
        "Zelda II: The Adventure of Link",
        &["zelda 2 adventure of link", "zelda 2", "zelda ii", "adventure of link"],
        &[America],
        |memory| once(memory, LINK),
        link,
        "github.com/FiendsOfTheElements/z2disassembly, ram-map.txt, src/prg0.asm and src/prg7.asm",
    ),
    sheet(
        "Metroid",
        &["metroid 1"],
        &[America],
        |memory| once(memory, METROID),
        metroid,
        "github.com/nmikstas/metroid-disassembly, Source_Files/Metroid_Defines.asm and Bank07.asm",
    ),
    sheet(
        "Super Mario Bros.",
        &["super mario bros 1", "super mario brothers"],
        ALL,
        |memory| once(memory, MARIO),
        |memory| mario(memory, 0x7f8),
        "github.com/RetrolariumLab/smb1_src, src/memory/ram.inc and docs/revisions.md",
    ),
    sheet(
        "Super Mario Bros.: The Lost Levels",
        &["super mario bros 2", "super mario bros 2 lost levels"],
        &[Japan],
        |memory| once(memory, MARIO),
        |memory| mario(memory, 0x7ec),
        "github.com/RetrolariumLab/smb1_src, src/platforms/late_fds/smb2/system/definitions.inc",
    ),
    sheet(
        "Super Mario Bros. 2",
        &["super mario brothers 2"],
        &[America],
        |memory| once(memory, DREAM),
        dream,
        "github.com/Xkeeper0/smb2, src/ram.asm and src/prg-e-f.asm",
    ),
    sheet(
        "Super Mario Bros. 3",
        &["super mario brothers 3"],
        WEST,
        |memory| once(memory, MARIO_3),
        mario_3,
        "github.com/captainsouthbird/smb3, smb3.asm and PRG/prg026.asm",
    ),
    sheet(
        "Kirby's Adventure",
        &["kirby adventure"],
        &[America],
        |memory| once(memory, KIRBY),
        kirby,
        "github.com/Francesco149/kirbys-adventure, disasm/db/hud.toml and disasm/db/frame.toml",
    ),
    sheet(
        "Mega Man",
        &["mega man 1", "megaman"],
        WEST,
        |memory| once(memory, MEGA_1),
        mega_1,
        "github.com/plasticsmoke/megaman1-disassembly-ca65, include/zeropage.inc and DATA_REFERENCE.md",
    ),
    sheet(
        "Mega Man 2",
        &["megaman 2", "mega man ii", "rockman 2", "rockman 2 dr wily no nazo"],
        ALL,
        |memory| once(memory, MEGA_2),
        mega_2,
        "github.com/plasticsmoke/megaman2-disassembly-ca65, include/zeropage.inc and src/bank0D_menus.asm",
    ),
    sheet(
        "Mega Man 3",
        &["megaman 3", "mega man iii"],
        WEST,
        |memory| once(memory, MEGA_3),
        mega_3,
        "github.com/plasticsmoke/megaman3-disassembly-ca65, include/zeropage.inc and src/bank02_stage_gemini.asm",
    ),
    sheet(
        "Mega Man 4",
        &["megaman 4", "mega man iv"],
        &[America],
        |memory| once(memory, MEGA_4),
        mega_4,
        "github.com/plasticsmoke/megaman4-disassembly-ca65, include/zeropage.inc and src/bank3C.asm",
    ),
    sheet(
        "Mega Man 5",
        &["megaman 5", "mega man v"],
        &[America],
        |memory| once(memory, MEGA_5),
        mega_5,
        "github.com/plasticsmoke/megaman5-disassembly-ca65, DATA_REFERENCE.md",
    ),
    sheet(
        "Mega Man 6",
        &["megaman 6", "mega man vi"],
        &[America],
        |memory| once(memory, MEGA_6),
        mega_6,
        "github.com/refreshing-lemonade/megaman6-disassembly, bank38_3F.asm",
    ),
];

const ZELDA: &[Part] = &[
    (0x0010, 0x12),
    (0x0070, 0x15),
    (0x00e0, 0x0c),
    (0x0527, 1),
    (0x0657, 0x26),
    // Both blocks of dungeons, a byte for each room.
    (0x06ff, 0x100),
];

/// By how much the game moves a dungeon on its own map, and which rooms belong to it.
const ZELDA_LEVEL: &[Part] = &[(0x6bab, 1), (0x6bbd, 16)];

fn zelda(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (level, mode) = (at(0x10)?, at(0x12)?);
    // Outside, inside, below, the ways between them, and losing.
    if level > 9 || !matches!(mode, 3..=7 | 9..=12 | 16..=18) {
        return None;
    }
    let (hearts, part) = (at(0x66f)?, at(0x670)?);
    let (most, whole) = (u32::from(hearts >> 4) + 1, u32::from(hearts & 15));
    if !(3..=16).contains(&most) || whole >= most {
        return None;
    }
    // The last heart is full, half full or empty.
    let health = whole * 2 + if part >= 0x80 { 2 } else { u32::from(part > 0) };
    // A stair to a cellar keeps the room above it.
    let room = if matches!(mode, 9 | 10) { at(0x527)? } else { at(0xeb)? } & 0x7f;
    let (column, row) = (room & 15, room >> 4);
    let within = matches!(mode, 4..=7 | 16);
    let along = |own: u32, from: f32, size: f32| {
        let part = (f32::from(at(own)?) - from) / size;
        Some(if within { part.clamp(0.0, 0.99) } else { 0.5 })
    };
    let (x, y) = (along(0x70, 0.0, 256.0)?, along(0x84, 61.0, 168.0)?);
    let (place, chart) = if level == 0 {
        let at = (f32::from(column) + x, f32::from(row) + y);
        (
            "Hyrule".to_owned(),
            Chart { land: true, key: 0, size: (16, 8), at, seen: None, room: None },
        )
    } else {
        // The game shows each dungeon moved to the middle, and keeps which rooms Link was in.
        let turn = at(0x6bab)?;
        let block = if level < 7 { 0x6ff } else { 0x77f };
        let mut lines = vec![0u64; 8];
        for own in 0..128u32 {
            let to = (own + u32::from(turn)) % 16;
            let belongs = at(0x6bbd + to)? & (0x80 >> (own / 16)) != 0;
            if belongs && at(block + own)? & 0x20 != 0 {
                lines[own as usize / 16] |= 1 << to;
            }
        }
        let at = (f32::from((column + turn % 16) % 16) + x, f32::from(row) + y);
        let chart = Chart {
            land: false,
            key: level.into(),
            size: (16, 8),
            at,
            seen: Some(lines),
            room: None,
        };
        (format!("Level {level}"), chart)
    };
    let bombs = at(0x658)?;
    let pieces = at(0x671)?.count_ones();
    let mut gauges = vec![
        Gauge::hearts(health, most * 2, 2),
        Gauge::count("Rupees", at(0x66d)?),
        Gauge::count("Bombs", bombs),
        Gauge::of("Triforce", pieces, 8u8),
    ];
    // With the magical key they aren't counted any more.
    if at(0x664)? == 0 {
        gauges.insert(2, Gauge::count("Keys", at(0x66e)?));
    }
    let paused = at(0xe0)? != 0 || at(0xe1)? != 0;
    Some(Page { place, chart: Some(chart), gauges, paused, ..Page::default() })
}

const LINK: &[Part] =
    &[(0x0073, 2), (0x0700, 8), (0x0736, 1), (0x0770, 10), (0x0783, 2), (0x0793, 2)];

fn link(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (region, world, mode) = (at(0x706)?, at(0x707)?, at(0x736)?);
    let (magic, hearts) = (u16::from(at(0x783)?), u16::from(at(0x784)?));
    let levels = memory.bytes(0x777, 3)?;
    let (lives, keys) = (at(0x700)?, at(0x793)?);
    if region > 2
        || world > 5
        || mode > 0x18
        || !(4..=8).contains(&magic)
        || !(4..=8).contains(&hearts)
        || !levels.iter().all(|level| (1..=8).contains(level))
        || !(1..=99).contains(&lives)
        || keys > 9
    {
        return None;
    }
    // A container is 32 points, and a full meter one less than all of them.
    let filled = |own: u32, most: u16| {
        let now = u16::from(at(own)?);
        Some(if now == 0 { 0 } else { (now + 1).min(most * 32) })
    };
    let health = filled(0x774, hearts)?;
    // The game's list of spells counts magic in halves.
    let spells = filled(0x773, magic)? / 2;
    let (now, next) = (memory.large_first(0x775, 2)?, memory.large_first(0x770, 2)?);
    let experience = if (1..=9999).contains(&next) && now <= next {
        Gauge::of("Experience", now, next)
    } else {
        Gauge::count("Experience", now)
    };
    let place = match (world, region) {
        (1 | 2, _) => "In a town",
        (3 | 4, _) => "In a palace",
        (5, _) => "Great Palace",
        (_, 0) => "Western Hyrule",
        (_, 1) => "Death Mountain / Maze Island",
        _ => "Eastern Hyrule",
    };
    // The land is 64 by 75 steps, and its first line is number 30. In a place Link stays where the
    // way in is.
    let (x, y) = (at(0x74)?, at(0x73)?);
    let chart = (x < 64 && (30..106).contains(&y)).then(|| Chart {
        land: true,
        key: region.into(),
        size: (32, 38),
        at: (f32::from(x) / 2.0, f32::from(y - 30) / 2.0),
        seen: None,
        room: None,
    });
    let gauges = vec![
        Gauge::hearts(health, hearts * 32, 32),
        Gauge::bar("Magic", spells, magic * 16),
        experience,
        Gauge::count("Lives", lives),
        Gauge::count("Keys", keys),
        Gauge::of("Attack level", levels[0], 8u8),
        Gauge::of("Magic level", levels[1], 8u8),
        Gauge::of("Life level", levels[2], 8u8),
    ];
    Some(Page { place: place.to_owned(), chart, gauges, ..Page::default() })
}

const METROID: &[Part] =
    &[(0x001d, 2), (0x0049, 10), (0x0074, 1), (0x00fc, 2), (0x0106, 2), (0x010b, 1), (0x6877, 4)];

fn metroid(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let routine = at(0x1e)?;
    if at(0x1d)? != 0 || !matches!(routine, 3 | 5) {
        return None;
    }
    let place = match at(0x74)? {
        0 | 0x10 => "Brinstar",
        0x11 => "Norfair",
        0x12 => "Kraid's Hideout",
        0x13 => "Tourian",
        0x14 => "Ridley's Hideout",
        _ => return None,
    };
    // Two digits, and in front of them the tanks that are full.
    let energy = memory.decimal_back(0x106, 2)?;
    let (energy, tanks) = (energy / 10, u32::from(at(0x6877)?));
    let most = tanks * 100 + 99;
    let (missiles, room) = (at(0x6879)?, at(0x687a)?);
    let (column, row) = (at(0x50)?, at(0x4f)?);
    if tanks > 6 || energy > most || missiles > room || column > 32 || row > 32 {
        return None;
    }
    // Between two rooms the game already counts the one that comes, going by the way it scrolls.
    let (across, down, way) = (at(0xfd)?, at(0xfc)?, at(0x49)?);
    let first = |room: u8, moved: u8, ahead: u8| {
        f32::from(room) - if moved != 0 && way == ahead { 1.0 } else { 0.0 }
    };
    let x = first(column, across, 3) + (f32::from(across) + f32::from(at(0x51)?)) / 256.0;
    let y = first(row, down, 1) + (f32::from(down) + f32::from(at(0x52)?)) / 240.0;
    let chart = Chart {
        land: false,
        key: 0,
        size: (32, 32),
        at: (x.clamp(0.0, 31.99), y.clamp(0.0, 31.99)),
        seen: None,
        room: None,
    };
    let mut gauges = vec![Gauge::bar("Energy", energy, most)];
    if room > 0 {
        gauges.push(Gauge::of("Missiles", missiles, room));
    }
    let paused = routine == 5;
    Some(Page { place: place.to_owned(), chart: Some(chart), gauges, paused, ..Page::default() })
}

const MARIO: &[Part] = &[(0x0753, 0x0d), (0x0770, 7), (0x07dd, 0x1f)];

/// The first game, and the harder one that came after it in Japan and keeps the time elsewhere.
fn mario(memory: &Memory, clock: u32) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (player, lives, coins) = (at(0x753)?, at(0x75a)?, at(0x75e)?);
    let (world, level) = (at(0x75f)?, at(0x75c)?);
    if !matches!(at(0x770)?, 1 | 2)
        || player > 1
        || lives > 98
        || coins > 99
        || world > 8
        || level > 4
    {
        return None;
    }
    let japan = clock == 0x7ec;
    // There the brothers don't take turns.
    let score = if japan { 0x7dd } else { 0x7dd + 6 * u32::from(player) };
    let place = if japan && at(0x7fb)? != 0 {
        let letter = ["A", "B", "C", "D"].get(usize::from(world))?;
        format!("World {letter}-{}", level + 1)
    } else {
        format!("World {}-{}", world + 1, level + 1)
    };
    let gauges = vec![
        Gauge::count("Lives", lives + 1),
        Gauge::count("Coins", coins),
        Gauge::count("Time", memory.digits(clock, 3)?),
        // Its last digit is always zero and isn't kept.
        Gauge::count("Score", memory.digits(score, 6)? * 10),
    ];
    let paused = at(0x776)? & 1 != 0;
    Some(Page { place, gauges, paused, ..Page::default() })
}

const DREAM: &[Part] =
    &[(0x008f, 1), (0x04c2, 2), (0x04ec, 2), (0x0531, 1), (0x0629, 3), (0x0635, 1)];

fn dream(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, most) = (at(0x4c2)?, at(0x4c3)?);
    let (lives, world, level) = (at(0x4ed)?, at(0x635)?, at(0x629)?);
    let (cherries, coins) = (at(0x62a)?, at(0x62b)?);
    let who = ["Mario", "Princess", "Toad", "Luigi"].get(usize::from(at(0x8f)?))?;
    if at(0x4ec)? > 1
        || !(1..=100).contains(&lives)
        || world > 6
        || level > 2
        || most > 2
        || cherries > 5
        || coins > 99
    {
        return None;
    }
    // Every heart is 16, less one, and nothing is left below that.
    let hearts = match health {
        0x0f | 0x1f | 0x2f | 0x3f => (health >> 4) + 1,
        0 | 0xf0.. => 0,
        _ => return None,
    };
    if hearts > most + 2 {
        return None;
    }
    let gauges = vec![
        Gauge::hearts(hearts, most + 2, 1),
        Gauge::count("Lives", lives - 1),
        Gauge::count("Cherries", cherries),
        Gauge::count("Coins", coins),
    ];
    shown(format!("World {}-{} as {who}", world + 1, level + 1), gauges)
}

const MARIO_3: &[Part] = &[
    (0x0100, 1),
    (0x0376, 1),
    (0x05ee, 3),
    (0x070a, 1),
    (0x0715, 3),
    (0x0726, 6),
    (0x0736, 2),
    (0x7da2, 1),
    (0x7dc5, 1),
];

fn mario_3(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (player, world, tiles) = (at(0x726)?, at(0x727)?, at(0x70a)?);
    // Only these ways of drawing belong to the game, and not to its title.
    if !matches!(at(0x100)?, 0x40 | 0x80 | 0xa0 | 0xc0)
        || player > 1
        || at(0x72b)? > 1
        || world > 8
        || tiles > 18
    {
        return None;
    }
    let lives = at(0x736 + u32::from(player))?;
    let coins = at(if player == 0 { 0x7da2 } else { 0x7dc5 })?;
    // With the last life lost there is one less than none.
    if (100..255).contains(&lives) || coins > 99 {
        return None;
    }
    let mut gauges = vec![
        Gauge::count("Lives", if lives == 255 { 0 } else { lives }),
        Gauge::count("Coins", coins),
        Gauge::count("Score", memory.large_first(0x715, 3)? * 10),
    ];
    let inside = tiles != 0;
    if inside && let Some(time) = memory.digits(0x5ee, 3) {
        gauges.insert(2, Gauge::count("Time", time));
    }
    let place = match (world, inside) {
        (8, _) => "Warp Zone".to_owned(),
        (_, true) => format!("World {}", world + 1),
        _ => format!("Map of World {}", world + 1),
    };
    let paused = inside && at(0x376)? != 0;
    Some(Page { place, gauges, paused, ..Page::default() })
}

const KIRBY: &[Part] = &[(0x0520, 9), (0x0558, 1), (0x0593, 7)];

fn kirby(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, most, lives) = (at(0x597)?, at(0x596)?, at(0x599)?);
    let score = memory.number(0x593, 3)?;
    // Eight points to a bar. Less than none is what the last hit leaves.
    if most != 0x2f || (0x30..0x80).contains(&health) || lives > 99 || score > 999_999 {
        return None;
    }
    let bars = if health > most { 0 } else { health / 8 + 1 };
    let world = at(0x558)?;
    let place = [
        "Vegetable Valley",
        "Ice Cream Island",
        "Butter Building",
        "Grape Garden",
        "Yogurt Yard",
        "Orange Ocean",
        "Rainbow Resort",
    ]
    .get(usize::from(world));
    let gauges = vec![
        Gauge::bar("Health", bars, 6u8),
        Gauge::count("Lives", lives),
        Gauge::count("Score", score * 10),
    ];
    shown(place.copied().unwrap_or_default(), gauges)
}

/// The full energy bar of the first five games.
const ENERGY: u8 = 28;

/// Whose stage it is, or which one of the last ones.
fn stage(masters: &[&str], number: u8, last: &[(u8, &str)]) -> String {
    if let Some(master) = masters.get(usize::from(number)) {
        return format!("Stage of {master}");
    }
    let castle = last.iter().rev().find(|(from, _)| number >= *from);
    castle.map_or_else(String::new, |(from, name)| format!("{name} {}", number - from + 1))
}

const MEGA_1: &[Part] = &[(0x0031, 1), (0x005d, 1), (0x006a, 0x0f), (0x00a6, 1)];

fn mega_1(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, lives, number) = (at(0x6a)?, at(0xa6)?, at(0x31)?);
    // The two smallest digits stay zero.
    let digits = memory.bytes(0x72, 7)?;
    if health > ENERGY
        || (100..255).contains(&lives)
        || number > 9
        || (health == 0 && lives == 0)
        || digits[..2] != [0, 0]
        || digits.iter().any(|digit| *digit > 9)
        || memory.bytes(0x6b, 7)?.iter().any(|energy| *energy > ENERGY)
    {
        return None;
    }
    let score = digits.iter().rev().fold(0, |sum, digit| sum * 10 + u32::from(*digit));
    let masters = ["Cut Man", "Ice Man", "Bomb Man", "Fire Man", "Elec Man", "Guts Man"];
    let own = at(0x5d)?;
    let goal = |(name, bit): (&'static str, u8)| Goal { name, done: own & bit != 0 };
    let bits = [0x20, 0x10, 0x02, 0x40, 0x04, 0x08];
    let mut goals: Vec<_> = masters.into_iter().zip(bits).map(goal).collect();
    goals.push(goal(("Magnet Beam", 0x80)));
    let gauges = vec![
        Gauge::bar("Energy", health, ENERGY),
        Gauge::count("Lives", if lives == 255 { 0 } else { lives }),
        Gauge::count("Score", score),
    ];
    let place = stage(&masters, number, &[(6, "Dr. Wily")]);
    Some(Page { place, gauges, goals, ..Page::default() })
}

const MEGA_2: &[Part] = &[(0x002a, 1), (0x009a, 0x0f), (0x06c0, 1)];

fn mega_2(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, lives, tanks) = (at(0x6c0)?, at(0xa8)?, at(0xa7)?);
    let (number, weapons) = (at(0x2a)?, memory.bytes(0x9c, 11)?);
    if health > ENERGY
        || !(1..=99).contains(&lives)
        || tanks > 4
        || number > 13
        || weapons.iter().any(|energy| *energy > ENERGY)
        // They are full until they are used, also those that aren't found yet.
        || weapons.iter().all(|energy| *energy < 10)
    {
        return None;
    }
    let masters = [
        "Heat Man",
        "Air Man",
        "Wood Man",
        "Bubble Man",
        "Quick Man",
        "Flash Man",
        "Metal Man",
        "Crash Man",
    ];
    let gauges = vec![
        Gauge::bar("Energy", health, ENERGY),
        // The game's own menu leaves out the one that is being played.
        Gauge::count("Lives", lives - 1),
        Gauge::of("E-Tanks", tanks, 4u8),
    ];
    let place = stage(&masters, number, &[(8, "Dr. Wily")]);
    Some(Page { place, gauges, goals: bits(at(0x9a)?, &masters), ..Page::default() })
}

const MEGA_3: &[Part] = &[(0x0022, 1), (0x0030, 1), (0x0060, 2), (0x00a0, 0x10)];

fn mega_3(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, number, half) = (at(0xa2)?, at(0x22)?, at(0x60)?);
    // The highest bit says that a weapon was found, and is always there for the energy.
    if health & 0x80 == 0 || health & 0x7f > ENERGY || number > 17 || at(0x30)? > 21 {
        return None;
    }
    let (lives, tanks) = (memory.decimal(0xae, 1)?, memory.decimal(0xaf, 1)?);
    let masters = [
        "Needle Man",
        "Magnet Man",
        "Gemini Man",
        "Hard Man",
        "Top Man",
        "Snake Man",
        "Spark Man",
        "Shadow Man",
    ];
    // The same byte counts other stages once all eight are done.
    let beaten = if half == 0 { at(0x61)? } else { 0xff };
    let gauges = vec![
        Gauge::bar("Energy", health & 0x7f, ENERGY),
        Gauge::count("Lives", lives),
        Gauge::count("E-Tanks", tanks),
    ];
    let place = stage(&masters, number, &[(8, "Doc Robot"), (12, "Dr. Wily")]);
    Some(Page { place, gauges, goals: bits(beaten, &masters), ..Page::default() })
}

const MEGA_4: &[Part] = &[(0x0022, 1), (0x00a0, 0x0b), (0x00b0, 1)];

fn mega_4(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, lives, tanks) = (at(0xb0)?, at(0xa1)?, at(0xa2)?);
    let number = at(0x22)?;
    if health & 0x80 == 0 || health & 0x7f > ENERGY || lives > 9 || tanks > 9 || number > 0x1f {
        return None;
    }
    let masters = [
        "Bright Man",
        "Toad Man",
        "Drill Man",
        "Pharaoh Man",
        "Ring Man",
        "Dust Man",
        "Dive Man",
        "Skull Man",
    ];
    let gauges = vec![
        Gauge::bar("Energy", health & 0x7f, ENERGY),
        Gauge::count("Lives", lives),
        Gauge::count("E-Tanks", tanks),
    ];
    // The menu and other pages count as stages too, above all that can be played.
    let last: &[(u8, &str)] =
        if number < 16 { &[(8, "Dr. Cossack"), (12, "Dr. Wily")] } else { &[] };
    let place = stage(&masters, number, last);
    Some(Page { place, gauges, goals: bits(at(0xa9)?, &masters), ..Page::default() })
}

const MEGA_5: &[Part] = &[(0x0026, 1), (0x0030, 1), (0x006e, 1), (0x00b0, 0x10)];

fn mega_5(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, lives, number) = (at(0xb0)?, at(0xbf)?, at(0x26)?);
    if health & 0x80 == 0 || health & 0x7f > ENERGY || lives > 9 || number > 15 {
        return None;
    }
    let masters = [
        "Gravity Man",
        "Wave Man",
        "Stone Man",
        "Gyro Man",
        "Star Man",
        "Charge Man",
        "Napalm Man",
        "Crystal Man",
    ];
    let gauges = vec![Gauge::bar("Energy", health & 0x7f, ENERGY), Gauge::count("Lives", lives)];
    let place = stage(&masters, number, &[(8, "Proto Man"), (12, "Dr. Wily")]);
    Some(Page { place, gauges, goals: bits(at(0x6e)?, &masters), ..Page::default() })
}

const MEGA_6: &[Part] = &[(0x00a9, 1), (0x03e5, 1), (0x0688, 15), (0x06a1, 1)];

fn mega_6(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, lives, tanks) = (at(0x3e5)?, at(0xa9)?, at(0x6a1)?);
    // A weapon that isn't there yet has its highest bit set.
    let weapons = memory.bytes(0x688, 10)?;
    let sound = weapons.iter().all(|energy| *energy >= 0x80 || *energy <= 27);
    let some = weapons.iter().any(|energy| *energy > 9);
    if health > 27
        || lives > 9
        || tanks > 9
        || at(0x696)? > 1
        || (health == 0 && lives == 0)
        || !sound
        || !some
    {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Energy", health, 27u8),
        Gauge::count("Lives", lives),
        Gauge::count("E-Tanks", tanks),
    ];
    shown("", gauges)
}

#[cfg(test)]
mod tests {
    use super::super::tests::page;

    type Puts = Vec<(u32, Vec<u8>)>;

    /// What a page says in numbers.
    fn numbers(page: &super::Page) -> Vec<(&'static str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    /// A good page, which has to go away once these bytes are there too.
    fn shown_until(name: &str, puts: &Puts, bad: (u32, Vec<u8>)) -> super::Page {
        let shown = page("NES", name, puts).expect("a page");
        let mut puts = puts.clone();
        puts.push(bad);
        assert_eq!(page("NES", name, &puts), None, "{name}");
        shown
    }

    #[test]
    fn zelda_shows_the_land_and_the_rooms_of_a_dungeon() {
        let name = "Legend of Zelda, The (USA)";
        let mut puts = vec![
            (0x12, vec![5]),
            (0x70, vec![0x80]),
            (0x84, vec![0x91]),
            (0xeb, vec![0x77]),
            (0x658, vec![4]),
            (0x66d, vec![120, 2, 0x42, 0x50, 0b11]),
        ];
        let shown = shown_until(name, &puts, (0x12, vec![0]));
        assert_eq!(shown.place, "Hyrule");
        // Four hearts and a half of five.
        let hearts = &shown.gauges[0];
        assert_eq!((hearts.now, hearts.most), (5, 10));
        assert_eq!(
            numbers(&shown)[1..],
            [("Rupees", 120), ("Keys", 2), ("Bombs", 4), ("Triforce", 2)]
        );
        let chart = shown.chart.expect("a map");
        assert_eq!((chart.size, chart.at), ((16, 8), (7.5, 7.5)));
        puts.extend([
            (0x10, vec![1]),
            (0x6bab, vec![2]),
            // Only the rooms in the last line at 9 and 10 belong to this one.
            (0x6bbd + 9, vec![1, 1]),
            (0x6ff + 0x77, vec![0x20]),
            (0x6ff + 0x70, vec![0x20]),
        ]);
        let inside = page("NES", name, &puts).expect("a page");
        assert_eq!(inside.place, "Level 1");
        let chart = inside.chart.expect("a map");
        assert_eq!(chart.at, (9.5, 7.5));
        assert!(chart.seen(9, 7) && !chart.seen(10, 7) && !chart.seen(2, 7));
    }

    #[test]
    fn zelda_2_shows_link_on_the_land() {
        let puts = vec![
            (0x73, vec![40, 21]),
            (0x700, vec![3]),
            (0x736, vec![5]),
            (0x770, vec![0, 100]),
            (0x773, vec![0x7f, 0x5f, 0, 30, 2, 1, 3]),
            (0x783, vec![4, 4]),
            (0x793, vec![1]),
        ];
        let shown = shown_until("Zelda II - The Adventure of Link (USA)", &puts, (0x784, vec![0]));
        assert_eq!(shown.place, "Western Hyrule");
        assert_eq!(shown.chart.as_ref().map(|chart| chart.at), Some((10.5, 5.0)));
        assert_eq!((shown.gauges[0].now, shown.gauges[0].most), (96, 128));
        assert_eq!((shown.gauges[1].now, shown.gauges[1].most), (64, 64));
        assert_eq!((shown.gauges[2].now, shown.gauges[2].most), (30, 100));
        assert_eq!(
            numbers(&shown)[3..],
            [("Lives", 3), ("Keys", 1), ("Attack level", 2), ("Magic level", 1), ("Life level", 3)]
        );
    }

    #[test]
    fn metroid_counts_its_rooms() {
        let puts = vec![
            (0x1e, vec![3]),
            (0x49, vec![3, 0, 0, 0, 0, 0, 14, 4, 0x80, 0x78]),
            (0x74, vec![0x10]),
            (0xfd, vec![0x40]),
            (0x106, vec![0x50, 0x04]),
            (0x6877, vec![1, 0, 7, 10]),
        ];
        let shown = shown_until("Metroid (USA)", &puts, (0x1d, vec![1]));
        assert_eq!(shown.place, "Brinstar");
        assert_eq!((shown.gauges[0].now, shown.gauges[0].most), (45, 199));
        assert_eq!((shown.gauges[1].now, shown.gauges[1].most), (7, 10));
        // It scrolls to the right, so the next room counts already.
        assert_eq!(shown.chart.map(|chart| chart.at), Some((3.75, 14.5)));
    }

    #[test]
    fn super_mario_bros_counts_like_the_screen() {
        let puts = vec![
            (0x75a, vec![2]),
            (0x75c, vec![1, 0, 37, 3]),
            (0x770, vec![1]),
            (0x7dd, vec![0, 0, 1, 2, 5, 0]),
            (0x7f8, vec![3, 0, 7]),
        ];
        let shown = shown_until("Super Mario Bros. (World)", &puts, (0x770, vec![0]));
        assert_eq!(shown.place, "World 4-2");
        assert_eq!(
            numbers(&shown),
            [("Lives", 3), ("Coins", 37), ("Time", 307), ("Score", 12_500)]
        );
        let puts = vec![
            (0x75a, vec![4]),
            (0x75c, vec![0, 0, 9, 1]),
            (0x770, vec![1]),
            (0x7ec, vec![2, 9, 9]),
            (0x7fb, vec![1]),
        ];
        let shown = shown_until("Super Mario Bros. 2 (Japan)", &puts, (0x75e, vec![100]));
        assert_eq!((shown.place.as_str(), shown.gauges[2].now), ("World B-1", 299));
    }

    #[test]
    fn super_mario_bros_2_says_who_it_is() {
        let puts = vec![
            (0x8f, vec![3]),
            (0x4c2, vec![0x1f, 1]),
            (0x4ed, vec![4]),
            (0x629, vec![2, 3, 5]),
            (0x635, vec![1]),
        ];
        let shown = shown_until("Super Mario Bros. 2 (USA)", &puts, (0x4ed, vec![0]));
        assert_eq!(shown.place, "World 2-3 as Luigi");
        assert_eq!(shown.gauges[0].most, 3);
        assert_eq!(numbers(&shown), [("Hearts", 2), ("Lives", 3), ("Cherries", 3), ("Coins", 5)]);
    }

    #[test]
    fn super_mario_bros_3_knows_its_maps() {
        let mut puts = vec![
            (0x100, vec![0xa0]),
            (0x5ee, vec![2, 5, 0]),
            (0x715, vec![0, 1, 4]),
            (0x727, vec![2]),
            (0x736, vec![4]),
            (0x7da2, vec![61]),
        ];
        let shown = shown_until("Super Mario Bros. 3 (USA) (Rev 1)", &puts, (0x100, vec![0]));
        assert_eq!(shown.place, "Map of World 3");
        assert_eq!(numbers(&shown), [("Lives", 4), ("Coins", 61), ("Score", 2600)]);
        puts.extend([(0x70a, vec![1]), (0x376, vec![1])]);
        let inside = page("NES", "Super Mario Bros. 3 (USA)", &puts).expect("a page");
        assert!(inside.paused);
        assert_eq!((inside.place.as_str(), inside.gauges[2].now), ("World 3", 250));
    }

    #[test]
    fn kirby_counts_bars() {
        let puts = vec![(0x558, vec![1]), (0x593, vec![0x10, 0x27, 0, 0x2f, 0x1f, 0, 3])];
        let shown = shown_until("Kirby's Adventure (USA)", &puts, (0x596, vec![0]));
        assert_eq!(shown.place, "Ice Cream Island");
        assert_eq!(numbers(&shown), [("Health", 4), ("Lives", 3), ("Score", 100_000)]);
    }

    #[test]
    fn mega_man_shows_its_stage_and_who_is_beaten() {
        let puts = vec![
            (0x31, vec![4]),
            (0x5d, vec![0x24]),
            (0x6a, vec![20]),
            (0x72, vec![0, 0, 5, 0, 1, 0, 0]),
            (0xa6, vec![2]),
        ];
        let shown = shown_until("Mega Man (USA)", &puts, (0x6a, vec![29]));
        assert_eq!(shown.place, "Stage of Elec Man");
        assert_eq!(numbers(&shown), [("Energy", 20), ("Lives", 2), ("Score", 10_500)]);
        let done: Vec<_> =
            shown.goals.iter().filter(|goal| goal.done).map(|goal| goal.name).collect();
        assert_eq!(done, ["Cut Man", "Elec Man"]);
    }

    #[test]
    fn the_later_mega_man_games_have_tanks() {
        let puts = vec![
            (0x2a, vec![9]),
            (0x9a, vec![3]),
            (0x9c, vec![28; 8]),
            (0xa7, vec![2, 3]),
            (0x6c0, vec![28]),
        ];
        let shown = shown_until("Mega Man 2 (USA)", &puts, (0xa8, vec![0]));
        assert_eq!(shown.place, "Dr. Wily 2");
        assert_eq!(numbers(&shown), [("Energy", 28), ("Lives", 2), ("E-Tanks", 2)]);
        assert_eq!(shown.goals.iter().filter(|goal| goal.done).count(), 2);

        let puts =
            vec![(0x22, vec![5]), (0x61, vec![0x10]), (0xa2, vec![0x9c]), (0xae, vec![0x02, 0x11])];
        let shown = shown_until("Mega Man 3 (USA)", &puts, (0xa2, vec![0x1c]));
        assert_eq!(shown.place, "Stage of Snake Man");
        assert_eq!(numbers(&shown), [("Energy", 28), ("Lives", 2), ("E-Tanks", 11)]);
        assert!(shown.goals[4].done && !shown.goals[5].done);

        let puts =
            vec![(0x22, vec![8]), (0xa1, vec![2, 1]), (0xa9, vec![0xff]), (0xb0, vec![0x85])];
        let shown = shown_until("Mega Man 4 (USA)", &puts, (0xa1, vec![10]));
        assert_eq!(shown.place, "Dr. Cossack 1");
        assert_eq!(numbers(&shown), [("Energy", 5), ("Lives", 2), ("E-Tanks", 1)]);

        let puts = vec![(0x26, vec![2]), (0x6e, vec![1]), (0xb0, vec![0x90]), (0xbf, vec![3])];
        let shown = shown_until("Mega Man 5 (USA)", &puts, (0xb0, vec![0]));
        assert_eq!(shown.place, "Stage of Stone Man");
        assert_eq!(numbers(&shown), [("Energy", 16), ("Lives", 3)]);

        let puts = vec![
            (0xa9, vec![2]),
            (0x3e5, vec![27]),
            (0x688, vec![27, 0x9b, 0x9b]),
            (0x6a1, vec![1]),
        ];
        let shown = shown_until("Mega Man 6 (USA)", &puts, (0x688, vec![0; 10]));
        assert_eq!(numbers(&shown), [("Energy", 27), ("Lives", 2), ("E-Tanks", 1)]);
    }
}

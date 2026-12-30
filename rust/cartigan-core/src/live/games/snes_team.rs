//! Role playing games of the Super Nintendo, most of them with a team.
//!
//! Several of these games change where an interrupt goes with the part that runs. That jump stands
//! in the working memory, so its bank tells a battle from a menu, and both from the title.

use super::super::sheet::Region::{America, Europe, Japan};
use super::super::{Bus, Gauge, Goal, Mate, Memory, Page, Part, Sheet, Stock};
use super::once;

const SNES: &[&str] = &["SNES"];

pub(super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Final Fantasy VI",
        systems: SNES,
        titles: &["final fantasy iii", "final fantasy 6", "final fantasy 3"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, SIX),
        read: six,
        source: "github.com/everything8215/ff6, notes/field-ram.txt and notes/battle-ram.txt",
    },
    Sheet {
        name: "Final Fantasy IV",
        systems: SNES,
        titles: &["final fantasy ii", "final fantasy 4", "final fantasy 2"],
        bus: Bus::Snes,
        regions: &[America, Japan],
        codes: &[],
        ask: |memory| once(memory, FOUR),
        read: four,
        source: "github.com/everything8215/ff4, notes/ff4j-sfc-ram-map.txt and field/field.asm",
    },
    Sheet {
        name: "Final Fantasy V",
        systems: SNES,
        titles: &["final fantasy 5"],
        bus: Bus::Snes,
        // It was sold in Japan alone. Translated copies often name no country.
        regions: &[Japan, America, Europe],
        codes: &[],
        ask: |memory| once(memory, FIVE),
        read: five,
        source: "github.com/everything8215/ff5, notes/ff5-sfc-ram-map.txt",
    },
    Sheet {
        name: "Final Fantasy Mystic Quest",
        systems: SNES,
        titles: &["final fantasy usa mystic quest"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, MYSTIC),
        read: mystic,
        source: "github.com/TheAnsarya/ffmq-info, datacrystal/SRAM_map.wikitext",
    },
    Sheet {
        name: "EarthBound",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, BOUND),
        read: bound,
        source: "github.com/Herringway/ebsrc, include/structs.asm and common/ram.asm",
    },
    Sheet {
        name: "Chrono Trigger",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, CHRONO),
        read: chrono,
        source: "github.com/ThisIsAkill/ChronoRET, asm/include/ram_menu.inc and ram_battle.inc",
    },
    Sheet {
        name: "Lufia II: Rise of the Sinistrals",
        systems: SNES,
        titles: &["lufia 2 rise of sinistrals", "lufia ii", "lufia 2"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, LUFIA),
        read: lufia,
        source: "github.com/verdite-project/lufia-2-disasm, db/modules/battle/structs.txt",
    },
    Sheet {
        name: "Super Mario RPG: Legend of the Seven Stars",
        systems: SNES,
        titles: &["super mario rpg"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, STARS),
        read: stars,
        source: "github.com/verdite-project/super-mario-rpg-disasm, db/modules/rules/ram.txt",
    },
    Sheet {
        name: "Secret of Mana",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, MANA),
        read: mana,
        source: "github.com/verdite-project/secret-of-mana-disasm, db/global/structs.txt",
    },
    Sheet {
        name: "Secret of Evermore",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, EVERMORE),
        read: evermore,
        source: "github.com/verdite-project/secret-of-evermore-disasm, docs/emulator-runs.md",
    },
    Sheet {
        name: "Terranigma",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[Europe],
        codes: &[],
        ask: |memory| once(memory, TERRA),
        read: terra,
        source: "github.com/verdite-project/terranigma-disasm, db/modules/battle/ram.txt",
    },
    Sheet {
        name: "Illusion of Gaia",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, GAIA),
        read: gaia,
        source: "github.com/boolforge/gaiasnesrecomp, symbols.json",
    },
    Sheet {
        name: "Soul Blazer",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, BLAZER),
        read: blazer,
        source: "github.com/Azarem/gaia-blazer-baserom, docs/wram-memory-map.md",
    },
    Sheet {
        name: "Harvest Moon",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, HARVEST),
        read: harvest,
        source: "github.com/RodriLoy/HarvestMoonSnesDecomp, native/hm_ram.h and src/hm_vars.h",
    },
    Sheet {
        name: "SimCity",
        systems: SNES,
        titles: &["sim city"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, CITY),
        read: city,
        source: "github.com/Yoshifanatic1/SimCity-SNES-Disassembly, SIMC/RAM_Map_SIMC.asm",
    },
];

const RAM: u32 = 0x7e_0000;

/// Somebody with numbers that a team can have.
fn mate(name: String, level: u8, now: u16, most: u16, cap: u16) -> Option<Mate> {
    let fine = (1..=99).contains(&level) && (1..=cap).contains(&most) && now <= most;
    fine.then(|| Mate { name, level: level.into(), health: Stock { now, most } })
}

/// A name up to its end, or none if the game wrote it in letters that aren't known here.
fn letters(bytes: &[u8], end: &[u8], letter: fn(u8) -> Option<char>) -> Option<String> {
    let name: String = bytes
        .iter()
        .take_while(|byte| !end.contains(byte))
        .map(|byte| letter(*byte))
        .collect::<Option<_>>()?;
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// A name up to the first byte that is no letter, for games that fill the rest with something.
fn start(bytes: &[u8], letter: fn(u8) -> Option<char>) -> Option<String> {
    let count = bytes.iter().take_while(|byte| letter(**byte).is_some()).count();
    letters(bytes.get(..count)?, &[], letter)
}

/// The letter of this byte in an alphabet that begins at `from`.
fn along(byte: u8, from: u8, count: u8, first: u8) -> Option<char> {
    let own = byte.checked_sub(from)?;
    (own < count).then(|| char::from(first + own))
}

fn written(byte: u8) -> Option<char> {
    matches!(byte, b' '..=b'~').then(|| char::from(byte))
}

const SIX: &[Part] = &[
    (0x7e_1500, 4),
    (0x7e_1600, 0x200),
    (0x7e_1800, 0x6a),
    (0x7e_1a6d, 1),
    (0x7e_3b18, 8),
    (0x7e_3bf4, 8),
    (0x7e_3c1c, 8),
    (0x7e_3ed8, 8),
];

const SIXTH: [&str; 14] = [
    "Terra", "Locke", "Cyan", "Shadow", "Edgar", "Sabin", "Celes", "Strago", "Relm", "Setzer",
    "Mog", "Gau", "Gogo", "Umaro",
];

fn six_letter(byte: u8) -> Option<char> {
    along(byte, 0x80, 26, b'A')
        .or_else(|| along(byte, 0x9a, 26, b'a'))
        .or_else(|| along(byte, 0xb4, 10, b'0'))
        .or(match byte {
            0xbe => Some('!'),
            0xbf => Some('?'),
            0xc0 => Some('/'),
            0xc1 => Some(':'),
            0xc3 => Some('\''),
            0xc4 => Some('-'),
            0xc5 => Some('.'),
            0xc6 => Some(','),
            _ => None,
        })
}

fn six(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let word = |own: u32| memory.word(RAM + own);
    let bank = at(0x1503)?;
    // The field, the menus, the world and a battle.
    if at(0x1500)? != 0x5c || !matches!(bank, 0xc0 | 0xc1 | 0xc3 | 0xee) {
        return None;
    }
    let record = |place: u32| 0x1600 + 0x25 * place;
    let name = |place: u32| {
        let own = letters(memory.bytes(RAM + record(place) + 2, 6)?, &[0xff], six_letter);
        own.or_else(|| SIXTH.get(usize::from(at(record(place))?)).map(|name| (*name).to_owned()))
    };
    let mut team = Vec::new();
    if bank == 0xc1 {
        for slot in (0..8).step_by(2) {
            let (who, most) = (at(0x3ed8 + slot)?, word(0x3c1c + slot)?);
            if who == 0xff || most == 0 {
                continue;
            }
            // Somebody in a battle is one of those that the field knows.
            let place = (0..16).find(|place| at(record(*place)) == Some(who))?;
            team.push(mate(name(place)?, at(0x3b18 + slot)?, word(0x3bf4 + slot)?, most, 9999)?);
        }
    } else {
        let party = at(0x1a6d)?;
        let mut found = Vec::new();
        for place in 0..16 {
            let flags = at(0x1850 + place)?;
            if flags & 0x40 == 0 || party == 0 || flags & 7 != party {
                continue;
            }
            let own = record(place);
            let raw = word(own + 0xb)?;
            let base = u32::from(raw & 0x3fff);
            // What somebody wears can raise it.
            let more = [0, base / 4, base / 2, base / 8][usize::from(raw >> 14)];
            let most = u16::try_from((base + more).min(9999)).ok()?;
            found.push((
                flags >> 3 & 3,
                mate(name(place)?, at(own + 8)?, word(own + 9)?, most, 9999)?,
            ));
        }
        found.sort_by_key(|(order, _)| *order);
        team.extend(found.into_iter().map(|(_, mate)| mate));
    }
    if team.is_empty() || team.len() > 4 {
        return None;
    }
    let time = u32::from(at(0x1863)?) * 3600 + u32::from(at(0x1864)?) * 60 + u32::from(at(0x1865)?);
    let gauges = vec![
        Gauge::count("GP", memory.number(0x7e_1860, 3)?),
        Gauge::count("Steps", memory.number(0x7e_1866, 3)?),
        Gauge::clock("Play time", time),
    ];
    let place = if bank == 0xc1 { "In a battle" } else { "" }.to_owned();
    Some(Page { place, gauges, team, ..Page::default() })
}

const FOUR: &[Part] = &[
    (0x7e_0200, 4),
    (0x7e_1000, 0x140),
    (0x7e_1500, 84),
    (0x7e_16a0, 7),
    (0x7e_2000, 0x200),
    (0x7e_2200, 0x10),
];

/// The names a game starts with. Some belong to several people, who are one in the story.
const FOURTH: [&str; 14] = [
    "Cecil", "Kain", "Rydia", "Tellah", "Edward", "Rosa", "Yang", "Palom", "Porom", "Cid", "Edge",
    "FuSoYa", "Golbez", "Anna",
];

/// Which name everybody has, from the first one.
const CALLED: [u8; 22] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 3, 0, 3, 6, 9, 1, 5, 2, 10, 11, 1, 12, 13];

fn four_letter(byte: u8) -> Option<char> {
    along(byte, 0x42, 26, b'A')
        .or_else(|| along(byte, 0x5c, 26, b'a'))
        .or_else(|| along(byte, 0x80, 10, b'0'))
        .or(match byte {
            0xc0 => Some('\''),
            0xc1 => Some('.'),
            0xc2 => Some('-'),
            0xc4 => Some('!'),
            0xc5 => Some('?'),
            _ => None,
        })
}

fn four(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let word = |own: u32| memory.word(RAM + own);
    let bank = at(0x203)?;
    if at(0x200)? != 0x5c || !matches!(bank, 0 | 2) {
        return None;
    }
    let battle = bank == 2;
    let (start, size) = if battle { (0x2000, 0x80) } else { (0x1000, 0x40) };
    let mut team = Vec::new();
    for slot in 0..5 {
        let own = start + size * slot;
        let who = at(own)? & 0x3f;
        if who == 0 {
            continue;
        }
        let called = *CALLED.get(usize::from(who) - 1)?;
        let bytes = memory.bytes(0x7e_1500 + 6 * u32::from(called), 6)?;
        // The Japanese one has other letters, so it gets the names everybody knows.
        let name = letters(bytes, &[0xff], four_letter)
            .unwrap_or_else(|| FOURTH[usize::from(called)].to_owned());
        team.push(mate(name, at(own + 2)?, word(own + 7)?, word(own + 9)?, 9999)?);
    }
    if team.is_empty() {
        return None;
    }
    let gauges = vec![
        Gauge::count("Money", memory.number(0x7e_16a0, 3)?),
        Gauge::clock("Play time", memory.number(0x7e_16a4, 3)?),
    ];
    let place = if battle { "In a battle" } else { "" }.to_owned();
    Some(Page { place, gauges, team, ..Page::default() })
}

const FIVE: &[Part] = &[(0x7e_0500, 0x140), (0x7e_0947, 7), (0x7e_1f00, 4), (0x7e_2000, 0x200)];

const FIFTH: [&str; 5] = ["Bartz", "Lenna", "Galuf", "Faris", "Krile"];

fn five(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let word = |own: u32| memory.word(RAM + own);
    let bank = at(0x1f03)?;
    if at(0x1f00)? != 0x5c || !matches!(bank, 0xc0 | 0xc1) {
        return None;
    }
    let battle = bank == 0xc1;
    let (start, size) = if battle { (0x2000, 0x80) } else { (0x500, 0x50) };
    let mut team = Vec::new();
    for slot in 0..4 {
        let own = start + size * slot;
        let who = at(own)?;
        if who & 0x40 != 0 {
            continue;
        }
        let name = (*FIFTH.get(usize::from(who & 7))?).to_owned();
        team.push(mate(name, at(own + 2)?, word(own + 6)?, word(own + 8)?, 9999)?);
    }
    if team.is_empty() {
        return None;
    }
    let gauges = vec![
        Gauge::count("Gil", memory.number(0x7e_0947, 3)?),
        Gauge::clock("Play time", memory.long(0x7e_094a)? / 60),
    ];
    let place = if battle { "In a battle" } else { "" }.to_owned();
    Some(Page { place, gauges, team, ..Page::default() })
}

const MYSTIC: &[Part] = &[(0x7e_0e84, 3), (0x7e_1000, 0x18), (0x7e_1080, 0x18)];

fn mystic_letter(byte: u8) -> Option<char> {
    along(byte, 0x90, 10, b'0')
        .or_else(|| along(byte, 0x9a, 26, b'A'))
        .or_else(|| along(byte, 0xb4, 26, b'a'))
}

fn mystic(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let word = |own: u32| memory.word(RAM + own);
    let one = |own: u32| {
        let bytes = memory.bytes(RAM + own, 8)?;
        let name = start(bytes, mystic_letter)?;
        mate(name, at(own + 0x10)?, word(own + 0x14)?, word(own + 0x16)?, 9999)
    };
    let mut team = vec![one(0x1000)?];
    if at(0x1090)? < 0x80 {
        team.extend(one(0x1080));
    }
    let gauges = vec![Gauge::count("GP", memory.number(0x7e_0e84, 3)?)];
    Some(Page { gauges, team, ..Page::default() })
}

const BOUND: &[Part] =
    &[(0x7e_9831, 8), (0x7e_986f, 6), (0x7e_98a4, 1), (0x7e_99ce, 0x17c), (0x7e_9c1e, 2)];

/// The places with a melody, in the order in which most people find them, and their flags.
const MELODIES: [(&str, u16); 8] = [
    ("Giant Step", 1 << 5),
    ("Lilliput Steps", 1 << 6),
    ("Milky Well", 1 << 8),
    ("Rainy Circle", 1 << 7),
    ("Magnet Hill", 1 << 9),
    ("Pink Cloud", 1 << 10),
    ("Lumine Hall", 1 << 11),
    ("Fire Spring", 1 << 12),
];

fn bound_letter(byte: u8) -> Option<char> {
    byte.checked_sub(0x30).and_then(written)
}

fn bound(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let word = |own: u32| memory.word(RAM + own);
    let count = at(0x98a4)?;
    if !(1..=6).contains(&count) {
        return None;
    }
    let mut team = Vec::new();
    for place in 0..u32::from(count) {
        let who = at(0x986f + place)?;
        // Behind the four walk others, whose health nobody sees.
        if !(1..=4).contains(&who) {
            continue;
        }
        let own = 0x99ce + 95 * (u32::from(who) - 1);
        let name = letters(memory.bytes(RAM + own, 5)?, &[0], bound_letter)?;
        team.push(mate(name, at(own + 5)?, word(own + 69)?, word(own + 10)?, 999)?);
    }
    if team.is_empty() || team.len() > 4 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Money", memory.long(0x7e_9831)?),
        Gauge::count("In the bank", memory.long(0x7e_9835)?),
    ];
    let heard = word(0x9c1e)?;
    let goals = MELODIES.iter().map(|(name, bit)| Goal { name, done: heard & bit != 0 }).collect();
    Some(Page { gauges, team, goals, ..Page::default() })
}

const CHRONO: &[Part] = &[
    (0x7e_0400, 6),
    (0x7e_0500, 4),
    (0x7e_2600, 0x200),
    (0x7e_2800, 0x30),
    (0x7e_2980, 3),
    (0x7e_2c23, 0x33),
    (0x7e_5e2d, 0x180),
];

fn chrono_letter(byte: u8) -> Option<char> {
    along(byte, 0xa0, 26, b'A')
        .or_else(|| along(byte, 0xba, 26, b'a'))
        .or_else(|| along(byte, 0xd4, 10, b'0'))
        .or(match byte {
            0xde => Some('!'),
            0xdf => Some('?'),
            0xe7 => Some('\''),
            0xe8 => Some('.'),
            0xeb => Some('-'),
            0xef => Some(' '),
            _ => None,
        })
}

fn chrono(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let word = |own: u32| memory.word(RAM + own);
    let bank = at(0x503)?;
    // The field, the menus with the world, and a battle.
    if at(0x500)? != 0x5c || !matches!(bank, 0xc0 | 0xc2 | 0xd1) {
        return None;
    }
    let battle = bank == 0xd1;
    let mut team = Vec::new();
    for slot in 0..3 {
        let who = u32::from(at(0x2980 + slot)?);
        if who >= 0x80 {
            continue;
        }
        if who > 6 {
            return None;
        }
        let own = if battle { 0x5e2d + 0x80 * slot } else { 0x2600 + 0x50 * who };
        let mut most = u32::from(word(own + 5)?);
        if !battle {
            // In a battle the game has added this already.
            most += match at(own + 0x2a)? {
                0xa0 => most / 4,
                0xa1 => most / 2,
                _ => 0,
            };
        }
        let most = u16::try_from(most.min(999)).ok()?;
        let name = letters(memory.bytes(0x7e_2c23 + 6 * who, 6)?, &[0], chrono_letter)?;
        team.push(mate(name, at(own + 0x12)?, word(own + 3)?, most, 999)?);
    }
    if team.is_empty() {
        return None;
    }
    let digit = |own: u32| at(0x400 + own).map(u32::from);
    let hours = digit(5)? * 10 + digit(4)?;
    let time = hours * 3600 + (digit(3)? * 10 + digit(2)?) * 60 + digit(1)?;
    let gauges =
        vec![Gauge::count("Gold", memory.number(0x7e_2c53, 3)?), Gauge::clock("Play time", time)];
    let place = if battle { "In a battle" } else { "" }.to_owned();
    Some(Page { place, gauges, team, ..Page::default() })
}

const LUFIA: &[Part] = &[
    (0x7e_0926, 5),
    (0x7e_0a8a, 3),
    (0x7e_0b4d, 3),
    (0x7e_0bad, 0x17c),
    (0x7e_0d29, 0x17c),
    (0x7e_0ea5, 0xbe),
];

fn lufia(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let word = |own: u32| memory.word(RAM + own);
    let mut team = Vec::new();
    for slot in 0..5 {
        let who = at(0x926 + slot)?;
        if who == 0xff {
            continue;
        }
        if who > 6 {
            return None;
        }
        let own = 0xbad + 0xbe * u32::from(who);
        let name = letters(memory.bytes(RAM + own, 5)?, &[0], written)?;
        team.push(mate(name, at(own + 0xe)?, word(own + 0x11)?, word(own + 0x25)?, 999)?);
    }
    let [hours, minutes, seconds] = [at(0xb4d)?, at(0xb4e)?, at(0xb4f)?].map(u32::from);
    if team.is_empty() || minutes > 59 || seconds > 59 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Gold", memory.number(0x7e_0a8a, 3)?),
        Gauge::clock("Play time", hours * 3600 + minutes * 60 + seconds),
    ];
    Some(Page { gauges, team, ..Page::default() })
}

const STARS: &[Part] = &[
    (0x7e_0008, 4),
    (0x7e_fa0c, 2),
    (0x7e_fa80, 0x15),
    (0x7e_fb00, 0x15),
    (0x7e_fb80, 0x15),
    (0x7f_f800, 5),
    (0x7f_f8af, 6),
];

const STARRED: [&str; 5] = ["Mario", "Toadstool", "Bowser", "Geno", "Mallow"];

fn stars(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let word = |own: u32| memory.word(own);
    let mario = |level, now, most| mate(STARRED[0].to_owned(), level, now, most, 999);
    let saved = mario(at(0x7f_f800)?, word(0x7f_f801)?, word(0x7f_f803)?)?;
    let battle = at(0x7e_0008)? == 0x5c && matches!(at(0x7e_000b)?, 0xc1 | 0xc2);
    let (mut team, mut flowers) = (vec![saved], (at(0x7f_f8b1)?, at(0x7f_f8b2)?));
    if battle {
        team.clear();
        for own in [0x7e_fa80, 0x7e_fb00, 0x7e_fb80] {
            if at(own)? & 0x80 != 0 || word(own + 0x13)? == 0 {
                continue;
            }
            let name = (*STARRED.get(usize::from(at(own + 1)?))?).to_owned();
            team.push(mate(name, at(own + 0x10)?, word(own + 0x11)?, word(own + 0x13)?, 999)?);
        }
        flowers = (at(0x7e_fa0c)?, at(0x7e_fa0d)?);
    }
    if team.is_empty() || flowers.1 > 99 {
        return None;
    }
    let gauges = vec![
        Gauge::of("Flower points", flowers.0, flowers.1),
        Gauge::count("Coins", word(0x7f_f8af)?),
        Gauge::count("Frog coins", word(0x7f_f8b3)?),
    ];
    // Outside of a battle the working memory has nothing that tells who walks along with Mario.
    let place = if battle { "In a battle" } else { "" }.to_owned();
    Some(Page { place, gauges, team, ..Page::default() })
}

const MANA: &[Part] = &[
    (0x7e_cc00, 0x24),
    (0x7e_cc6a, 3),
    (0x7e_e000, 1),
    (0x7e_e181, 7),
    (0x7e_e200, 1),
    (0x7e_e381, 7),
    (0x7e_e400, 1),
    (0x7e_e581, 7),
];

fn mana_letter(byte: u8) -> Option<char> {
    along(byte, 0x81, 26, b'a')
        .or_else(|| along(byte, 0x9b, 26, b'A'))
        .or_else(|| along(byte, 0xb5, 10, b'0'))
        .or(match byte {
            0x80 => Some(' '),
            0xbf => Some('.'),
            0xc0 => Some(','),
            0xc1 => Some('/'),
            0xc2 => Some('\''),
            0xc6 => Some('-'),
            0xc8 => Some('!'),
            0xca => Some('?'),
            _ => None,
        })
}

fn mana(memory: &Memory) -> Option<Page> {
    let mut team = Vec::new();
    for who in 0..3 {
        let own = 0x7e_e000 + 0x200 * who;
        if memory.byte(own)? == 0 {
            continue;
        }
        let bytes = memory.bytes(0x7e_cc00 + 12 * who, 12)?;
        let name = start(bytes, mana_letter)?;
        // The game counts levels from 0 and shows them from 1.
        let level = memory.byte(own + 0x181)?.checked_add(1)?;
        team.push(mate(name, level, memory.word(own + 0x182)?, memory.word(own + 0x184)?, 999)?);
    }
    if team.is_empty() {
        return None;
    }
    let gauges = vec![Gauge::count("GP", memory.number(0x7e_cc6a, 3)?)];
    Some(Page { gauges, team, ..Page::default() })
}

const EVERMORE: &[Part] = &[
    (0x7e_0a35, 2),
    (0x7e_0a50, 2),
    (0x7e_0a7f, 2),
    (0x7e_0a9a, 2),
    (0x7e_0ac6, 12),
    (0x7e_2210, 0x48),
    (0x7e_2348, 1),
    (0x7e_4eb3, 2),
    (0x7e_4f61, 2),
];

fn evermore(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(RAM + own);
    let one = |name: u32, level: u32, now: u32, most: u32| {
        let name = letters(memory.bytes(RAM + name, 0x24)?, &[0], written)?;
        mate(name, u8::try_from(word(level)?).ok()?, word(now)?, word(most)?, 999)
    };
    let team = vec![one(0x2210, 0xa50, 0x4eb3, 0xa35)?, one(0x2234, 0xa9a, 0x4f61, 0xa7f)?];
    // Every part of Evermore pays with its own.
    let purse = memory.byte(0x7e_2348)?;
    let name = match purse {
        0 => "Talons",
        3 => "Jewels",
        6 => "Gold Coins",
        9 => "Credits",
        _ => return None,
    };
    let gauges = vec![Gauge::count(name, memory.number(0x7e_0ac6 + u32::from(purse), 3)?)];
    Some(Page { gauges, team, ..Page::default() })
}

const TERRA: &[Part] = &[(0x7e_062e, 4), (0x7e_0656, 14), (0x7e_0694, 3)];

fn terra(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let word = |own: u32| memory.word(RAM + own);
    let (level, most, now) = (at(0x656)?, word(0x657)?, word(0x65d)?);
    if !(1..=99).contains(&level) || !(1..=999).contains(&most) || now > most {
        return None;
    }
    let (strength, defence, luck) = (word(0x662)?, word(0x65f)?, at(0x661)?);
    if strength > 999 || defence > 999 {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", now, most),
        Gauge::count("Level", level),
        Gauge::count("Gems", memory.decimal_back(0x7e_0694, 3)?),
        Gauge::count("Strength", strength),
        Gauge::count("Defence", defence),
        Gauge::count("Luck", luck),
        Gauge::clock("Play time", memory.long(0x7e_062e)?),
    ];
    Some(Page { gauges, ..Page::default() })
}

const GAIA: &[Part] = &[(0x7e_0644, 2), (0x7e_0aca, 0x18)];

fn gaia(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(RAM + own);
    let (most, now) = (word(0xaca)?, word(0xace)?);
    let (gems, defence, strength) = (word(0xad6)?, word(0xadc)?, word(0xade)?);
    // The title is a scene of its own. A life starts with eight and never has more than forty.
    if word(0x644)? == 0xfb || !(8..=40).contains(&most) || now > most {
        return None;
    }
    if gems > 999 || defence > 99 || strength > 99 {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", now, most),
        Gauge::count("Dark gems", gems),
        Gauge::count("Strength", strength),
        Gauge::count("Defence", defence),
    ];
    Some(Page { gauges, ..Page::default() })
}

const BLAZER: &[Part] = &[(0x7e_1b66, 4), (0x7e_1b78, 4), (0x7e_1b86, 6)];

fn blazer(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(RAM + own);
    let (level, now, most) = (word(0x1b86)?, word(0x1b88)?, word(0x1b8a)?);
    if !(1..=99).contains(&level) || !(8..=250).contains(&most) || now > most {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", now, most),
        Gauge::count("Level", level),
        Gauge::count("Gems", memory.decimal_back(0x7e_1b66, 4)?),
        Gauge::count("Experience", memory.decimal_back(0x7e_1b78, 4)?),
    ];
    Some(Page { gauges, ..Page::default() })
}

const HARVEST: &[Part] = &[(0x7e_0917, 1), (0x7f_1f04, 0x1a)];

fn harvest(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(0x7f_0000 + own);
    let word = |own: u32| memory.word(0x7f_0000 + own);
    let (year, season, day) = (at(0x1f18)?, at(0x1f19)?, at(0x1f1b)?);
    let (hour, minute) = (at(0x1f1c)?, at(0x1f1d)?);
    // There is no day before a diary is opened.
    let fine = (1..=30).contains(&day) && year < 10 && hour < 24 && minute < 60;
    if !fine || memory.byte(0x7e_0917)? == 0 {
        return None;
    }
    let season = ["Spring", "Summer", "Fall", "Winter"].get(usize::from(season))?;
    let (cows, chickens) = (at(0x1f0a)?, at(0x1f0b)?);
    if cows > 12 || chickens > 12 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Money", memory.number(0x7f_1f04, 3)?.checked_mul(10)?),
        Gauge::count("Wood", word(0x1f0c)?),
        Gauge::count("Fodder", word(0x1f10)?),
        Gauge::count("Cows", cows),
        Gauge::count("Chickens", chickens),
    ];
    let place = format!("{season} {day}, year {}", year + 1);
    Some(Page { place, gauges, ..Page::default() })
}

const CITY: &[Part] = &[(0x7e_0b53, 4), (0x7e_0b9d, 11)];

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn city(memory: &Memory) -> Option<Page> {
    let (year, month) = (memory.word(0x7e_0b53)?, memory.word(0x7e_0b55)?);
    let month = MONTHS.get(usize::from(month)).filter(|_| (1900..=9999).contains(&year))?;
    let gauges = vec![
        Gauge::count("Funds", memory.number(0x7e_0b9d, 3)?),
        Gauge::count("Population", memory.number(0x7e_0ba5, 3)?),
    ];
    Some(Page { place: format!("{month} {year}"), gauges, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::tests::page;
    use super::*;

    type Puts = Vec<(u32, Vec<u8>)>;

    /// The page of a game with these bytes, and later ones over earlier ones.
    fn shown(name: &str, puts: &Puts, more: &[(u32, &[u8])]) -> Option<Page> {
        let mut puts = puts.clone();
        puts.extend(more.iter().map(|(at, bytes)| (*at, bytes.to_vec())));
        page("SNES", name, &puts)
    }

    fn team(page: &Page) -> Vec<(&str, u16, u16, u16)> {
        page.team
            .iter()
            .map(|mate| (mate.name.as_str(), mate.level, mate.health.now, mate.health.most))
            .collect()
    }

    fn numbers(page: &Page) -> Vec<(&str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    #[test]
    fn final_fantasy_vi() {
        let name = "Final Fantasy III (USA)";
        let mut one = vec![0, 0, 0x80, 0x9b, 0x9c, 0xff, 0xff, 0xff, 12, 200, 0];
        // 240 and an eighth more.
        one.extend([240, 0xc0]);
        let puts = vec![
            (0x7e_1500, vec![0x5c, 0, 0, 0xc0]),
            (0x7e_1600, one),
            // A name in letters that aren't known, so the one from the story counts.
            (0x7e_1625, vec![1, 1, 0x20, 0x20, 0, 0, 0, 0, 9, 90, 0, 100, 0]),
            (0x7e_1850, vec![0x49, 0x41, 0x42]),
            (0x7e_1860, vec![0x10, 0x27, 0, 1, 2, 3, 77]),
            (0x7e_1a6d, vec![1]),
        ];
        let field = shown(name, &puts, &[]).unwrap();
        assert_eq!(team(&field), [("Locke", 9, 90, 100), ("Abc", 12, 200, 270)]);
        assert_eq!(numbers(&field), [("GP", 10_000), ("Steps", 77), ("Play time", 3723)]);
        let battle: &[(u32, &[u8])] = &[
            (0x7e_1503, &[0xc1]),
            (0x7e_3b18, &[0, 0, 12]),
            (0x7e_3bf4, &[0, 0, 150]),
            (0x7e_3c1c, &[0, 0, 14, 1]),
            (0x7e_3ed8, &[0xff, 0, 0, 0, 0xff, 0, 0xff]),
        ];
        let battle = shown(name, &puts, battle).unwrap();
        assert_eq!(team(&battle), [("Abc", 12, 150, 270)]);
        assert_eq!(battle.place, "In a battle");
        // The title, and nobody in the party.
        assert_eq!(shown(name, &puts, &[(0x7e_1503, &[0xc2])]), None);
        assert_eq!(shown(name, &puts, &[(0x7e_1a6d, &[3])]), None);
    }

    #[test]
    fn final_fantasy_iv() {
        let puts = vec![
            (0x7e_0200, vec![0x5c, 0, 0, 0]),
            (0x7e_1000, vec![1, 0, 10, 0, 0, 0, 0, 200, 0, 0x2c, 1]),
            // Rydia, whose second self has the name of the first one.
            (0x7e_1080, vec![17, 0, 5, 0, 0, 0, 0, 40, 0, 60, 0]),
            (0x7e_1500, vec![0x44, 0x60, 0x5e, 0xff, 0xff, 0xff]),
            (0x7e_150c, vec![0x01; 6]),
            (0x7e_16a0, vec![100, 0, 0, 0, 60, 0, 0]),
            (0x7e_2000, vec![1, 0, 10, 0, 0, 0, 0, 7, 0, 0x2c, 1]),
        ];
        for name in ["Final Fantasy II (USA)", "Final Fantasy IV (Japan)"] {
            let field = shown(name, &puts, &[]).unwrap();
            assert_eq!(team(&field), [("Cec", 10, 200, 300), ("Rydia", 5, 40, 60)]);
            assert_eq!(numbers(&field), [("Money", 100), ("Play time", 60)]);
        }
        let name = "Final Fantasy II (USA)";
        let battle = shown(name, &puts, &[(0x7e_0203, &[2])]).unwrap();
        assert_eq!(team(&battle), [("Cec", 10, 7, 300)]);
        assert_eq!(shown(name, &puts, &[(0x7e_0203, &[1])]), None);
    }

    #[test]
    fn final_fantasy_v() {
        let name = "Final Fantasy V (Japan)";
        let puts = vec![
            (0x7e_0500, vec![0x80, 0, 3, 0, 0, 0, 30, 0, 45, 0]),
            (0x7e_0550, vec![0x40]),
            (0x7e_05a0, vec![0x40]),
            (0x7e_05f0, vec![4, 0, 8, 0, 0, 0, 0x2c, 1, 0x90, 1]),
            (0x7e_0947, vec![1, 1, 0, 120, 0, 0, 0]),
            (0x7e_1f00, vec![0x5c, 0, 0, 0xc0]),
        ];
        let field = shown(name, &puts, &[]).unwrap();
        assert_eq!(team(&field), [("Bartz", 3, 30, 45), ("Krile", 8, 300, 400)]);
        assert_eq!(numbers(&field), [("Gil", 257), ("Play time", 2)]);
        assert_eq!(shown(name, &puts, &[(0x7e_1f03, &[0x7f])]), None);
        // A battle whose numbers aren't there yet.
        assert_eq!(shown(name, &puts, &[(0x7e_1f03, &[0xc1])]), None);
    }

    #[test]
    fn final_fantasy_mystic_quest() {
        let name = "Final Fantasy - Mystic Quest (USA)";
        let mut hero = vec![0x9b, 0xb8, 0xc1, 3, 3, 3, 3, 3];
        hero.extend([0; 8]);
        hero.extend([7, 0, 0, 0, 120, 0, 160, 0]);
        let mut other = hero.clone();
        other[0] = 0xa4;
        let puts = vec![(0x7e_0e84, vec![0, 1, 0]), (0x7e_1000, hero), (0x7e_1080, other)];
        let both = shown(name, &puts, &[]).unwrap();
        assert_eq!(team(&both), [("Ben", 7, 120, 160), ("Ken", 7, 120, 160)]);
        assert_eq!(numbers(&both), [("GP", 256)]);
        assert_eq!(shown(name, &puts, &[(0x7e_1090, &[0xff])]).unwrap().team.len(), 1);
        assert_eq!(shown(name, &puts, &[(0x7e_1010, &[0])]), None);
    }

    #[test]
    fn earthbound() {
        let mut ness = vec![0x7e, 0x95, 0xa3, 0xa3, 0, 12, 0, 0, 0, 0, 80, 0];
        ness.resize(69, 0);
        ness.extend([33, 0]);
        let puts = vec![
            (0x7e_9831, vec![20, 0, 0, 0, 0xe8, 3, 0, 0]),
            (0x7e_986f, vec![1, 6, 0]),
            (0x7e_98a4, vec![2]),
            (0x7e_99ce, ness),
            (0x7e_9c1e, vec![0x20, 1]),
        ];
        let page = shown("EarthBound (USA)", &puts, &[]).unwrap();
        assert_eq!(team(&page), [("Ness", 12, 33, 80)]);
        assert_eq!(numbers(&page), [("Money", 20), ("In the bank", 1000)]);
        let done: Vec<_> = page.goals.iter().filter(|goal| goal.done).map(|g| g.name).collect();
        assert_eq!(done, ["Giant Step", "Milky Well"]);
        assert_eq!(shown("EarthBound (USA)", &puts, &[(0x7e_98a4, &[0])]), None);
    }

    #[test]
    fn chrono_trigger() {
        let name = "Chrono Trigger (USA)";
        let mut frog = vec![4, 0, 0, 100, 0, 200, 0];
        frog.resize(0x12, 0);
        frog.push(20);
        frog.resize(0x2a, 0);
        frog.push(0xa0);
        let mut fight = frog.clone();
        fight[3] = 90;
        fight[5] = 250;
        let puts = vec![
            (0x7e_0400, vec![9, 5, 4, 3, 2, 1]),
            (0x7e_0500, vec![0x5c, 0, 0, 0xc0]),
            (0x7e_2600 + 0x140, frog),
            (0x7e_2980, vec![4, 0x80, 0x80]),
            (0x7e_2c23 + 24, vec![0xa5, 0xcb, 0xc8, 0xc0, 0]),
            (0x7e_2c53, vec![50, 0, 0]),
            (0x7e_5e2d, fight),
        ];
        let field = shown(name, &puts, &[]).unwrap();
        assert_eq!(team(&field), [("Frog", 20, 100, 250)]);
        assert_eq!(numbers(&field), [("Gold", 50), ("Play time", 12 * 3600 + 34 * 60 + 5)]);
        let battle = shown(name, &puts, &[(0x7e_0503, &[0xd1])]).unwrap();
        assert_eq!(team(&battle), [("Frog", 20, 90, 250)]);
        assert_eq!(shown(name, &puts, &[(0x7e_0500, &[0])]), None);
    }

    #[test]
    fn lufia_ii() {
        let name = "Lufia II - Rise of the Sinistrals (USA)";
        let mut one = b"Maxim\0".to_vec();
        one.resize(0xe, 0);
        one.extend([4, 0, 0, 31, 0]);
        one.resize(0x25, 0);
        one.extend([40, 0]);
        let puts = vec![
            (0x7e_0926, vec![0, 0xff, 0xff, 0xff, 0xff]),
            (0x7e_0a8a, vec![200, 0, 0]),
            (0x7e_0b4d, vec![1, 0, 9]),
            (0x7e_0bad, one),
        ];
        let page = shown(name, &puts, &[]).unwrap();
        assert_eq!(team(&page), [("Maxim", 4, 31, 40)]);
        assert_eq!(numbers(&page), [("Gold", 200), ("Play time", 3609)]);
        assert_eq!(shown(name, &puts, &[(0x7e_0926, &[0xff])]), None);
        assert_eq!(shown(name, &puts, &[(0x7e_0b4e, &[60])]), None);
    }

    #[test]
    fn super_mario_rpg() {
        let name = "Super Mario RPG - Legend of the Seven Stars (USA)";
        let fighter = |status, number, now| {
            let mut one = vec![status, number];
            one.resize(0x10, 0);
            one.extend([3, now, 0, 30, 0]);
            one
        };
        let puts = vec![
            (0x7e_0008, vec![0x5c, 0, 0, 0xc0]),
            (0x7e_fa0c, vec![4, 10]),
            (0x7e_fa80, fighter(0, 0, 12)),
            (0x7e_fb00, fighter(0x40, 4, 0)),
            (0x7e_fb80, fighter(0x80, 3, 30)),
            (0x7f_f800, vec![3, 28, 0, 30, 0]),
            (0x7f_f8af, vec![0x2c, 1, 9, 10, 2, 0]),
        ];
        let field = shown(name, &puts, &[]).unwrap();
        assert_eq!(team(&field), [("Mario", 3, 28, 30)]);
        assert_eq!(numbers(&field), [("Flower points", 9), ("Coins", 300), ("Frog coins", 2)]);
        let battle = shown(name, &puts, &[(0x7e_000b, &[0xc2])]).unwrap();
        assert_eq!(team(&battle), [("Mario", 3, 12, 30), ("Mallow", 3, 0, 30)]);
        assert_eq!(battle.gauges[0].now, 4);
        assert_eq!(shown(name, &puts, &[(0x7f_f800, &[0])]), None);
    }

    #[test]
    fn secret_of_mana() {
        let name = "Secret of Mana (USA)";
        let puts = vec![
            (0x7e_cc00, vec![0xac, 0x81, 0x8e, 0x84, 0x89, 0, 0]),
            (0x7e_cc6a, vec![50, 0, 0]),
            (0x7e_e000, vec![1]),
            (0x7e_e181, vec![0, 45, 0, 50, 0]),
        ];
        let page = shown(name, &puts, &[]).unwrap();
        assert_eq!(team(&page), [("Randi", 1, 45, 50)]);
        assert_eq!(numbers(&page), [("GP", 50)]);
        assert_eq!(shown(name, &puts, &[(0x7e_e000, &[0])]), None);
    }

    #[test]
    fn secret_of_evermore() {
        let name = "Secret of Evermore (USA)";
        let puts = vec![
            (0x7e_0a35, vec![90, 0]),
            (0x7e_0a50, vec![6, 0]),
            (0x7e_0a7f, vec![99, 0]),
            (0x7e_0a9a, vec![5, 0]),
            (0x7e_0ac6, vec![1, 0, 0, 0x2c, 1, 0]),
            (0x7e_2210, b"Boy\0".to_vec()),
            (0x7e_2234, b"Dog\0".to_vec()),
            (0x7e_2348, vec![3]),
            (0x7e_4eb3, vec![80, 0]),
            (0x7e_4f61, vec![70, 0]),
        ];
        let page = shown(name, &puts, &[]).unwrap();
        assert_eq!(team(&page), [("Boy", 6, 80, 90), ("Dog", 5, 70, 99)]);
        assert_eq!(numbers(&page), [("Jewels", 300)]);
        assert_eq!(shown(name, &puts, &[(0x7e_2348, &[1])]), None);
    }

    #[test]
    fn terranigma() {
        let name = "Terranigma (Europe)";
        let puts = vec![
            (0x7e_062e, vec![61, 0, 0, 0]),
            (0x7e_0656, vec![7, 0x78, 0, 0, 0, 0, 0, 100, 0, 11, 0, 9, 13, 0]),
            (0x7e_0694, vec![0x50, 0x12, 0]),
        ];
        let page = shown(name, &puts, &[]).unwrap();
        assert_eq!(
            numbers(&page),
            [
                ("Health", 100),
                ("Level", 7),
                ("Gems", 1250),
                ("Strength", 13),
                ("Defence", 11),
                ("Luck", 9),
                ("Play time", 61)
            ]
        );
        assert_eq!(shown(name, &puts, &[(0x7e_0656, &[0])]), None);
    }

    #[test]
    fn illusion_of_gaia() {
        let name = "Illusion of Gaia (USA)";
        let puts = vec![
            (0x7e_0aca, vec![10, 0, 0, 0, 8, 0]),
            (0x7e_0ad6, vec![42, 0, 0, 0, 0, 0, 1, 0, 2, 0]),
        ];
        let page = shown(name, &puts, &[]).unwrap();
        let own = [("Health", 8), ("Dark gems", 42), ("Strength", 2), ("Defence", 1)];
        assert_eq!(numbers(&page), own);
        assert_eq!(shown(name, &puts, &[(0x7e_0644, &[0xfb])]), None);
        assert_eq!(shown(name, &puts, &[(0x7e_0ace, &[11])]), None);
    }

    #[test]
    fn soul_blazer() {
        let name = "Soul Blazer (USA)";
        let puts = vec![
            (0x7e_1b66, vec![0x34, 0x12, 0, 0]),
            (0x7e_1b78, vec![0x50, 0, 1, 0]),
            (0x7e_1b86, vec![5, 0, 14, 0, 16, 0]),
        ];
        let page = shown(name, &puts, &[]).unwrap();
        let own = [("Health", 14), ("Level", 5), ("Gems", 1234), ("Experience", 10_050)];
        assert_eq!(numbers(&page), own);
        assert_eq!(shown(name, &puts, &[(0x7e_1b86, &[0])]), None);
    }

    #[test]
    fn harvest_moon() {
        let name = "Harvest Moon (USA)";
        let puts = vec![
            (0x7e_0917, vec![100]),
            (0x7f_1f04, vec![30, 0, 0, 0, 0, 0, 1, 2, 40, 0, 0, 0, 12, 0]),
            (0x7f_1f18, vec![0, 2, 0, 14, 6, 0]),
        ];
        let page = shown(name, &puts, &[]).unwrap();
        assert_eq!(page.place, "Fall 14, year 1");
        let own = [("Money", 300), ("Wood", 40), ("Fodder", 12), ("Cows", 1), ("Chickens", 2)];
        assert_eq!(numbers(&page), own);
        assert_eq!(shown(name, &puts, &[(0x7f_1f1b, &[0])]), None);
    }

    #[test]
    fn sim_city() {
        let name = "SimCity (USA)";
        let puts = vec![
            (0x7e_0b53, vec![0x71, 0x07, 5, 0]),
            (0x7e_0b9d, vec![0x20, 0x4e, 0, 0, 0, 0, 0, 0, 0x10, 0x27, 0]),
        ];
        let page = shown(name, &puts, &[]).unwrap();
        assert_eq!(page.place, "June 1905");
        assert_eq!(numbers(&page), [("Funds", 20_000), ("Population", 10_000)]);
        assert_eq!(shown(name, &puts, &[(0x7e_0b53, &[0, 0])]), None);
    }
}

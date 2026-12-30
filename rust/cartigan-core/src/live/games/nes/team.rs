//! Games with a team, by the working copies that they keep of everybody.

use super::super::super::sheet::Region::{America, Japan};
use super::super::super::{Gauge, Goal, Mate, Memory, Page, Part, Sheet, Stock};
use super::super::once;
use super::sheet;

pub(in super::super) static SHEETS: &[Sheet] = &[
    sheet(
        "Final Fantasy",
        &["final fantasy 1"],
        &[America],
        |memory| once(memory, FINAL_1),
        final_1,
        "github.com/BenWenger/FinalFantasyDisassembly, Final Fantasy Disassembly/variables.inc",
    ),
    sheet(
        "Final Fantasy II",
        &["final fantasy 2"],
        // Only sold in Japan. A translated copy often names no region.
        &[America, Japan],
        |memory| once(memory, FINAL_2),
        final_2,
        "github.com/everything8215/ff2, ram-map.txt and ff2j.asm",
    ),
    sheet(
        "Final Fantasy III",
        &["final fantasy 3"],
        &[America, Japan],
        |memory| once(memory, FINAL_3),
        final_3,
        "github.com/everything8215/ff3, field-ram.txt and battle-ram.txt",
    ),
    sheet(
        "Dragon Warrior",
        &["dragon warrior 1"],
        &[America],
        |memory| once(memory, WARRIOR_1),
        warrior_1,
        "github.com/nmikstas/dragon-warrior-disassembly, source_files/Dragon_Warrior_Defines.asm",
    ),
    sheet(
        "Dragon Warrior II",
        &["dragon warrior 2"],
        &[America],
        |memory| once(memory, WARRIOR_2),
        warrior_2,
        "github.com/Nathan-R-Og/dq2, src/us/prg",
    ),
    sheet(
        "Dragon Warrior III",
        &["dragon warrior 3"],
        &[America],
        |memory| once(memory, WARRIOR_3),
        warrior_3,
        "github.com/zeromus/DragonWarrior3, disassembly/ram.inc and bank00.inc",
    ),
    sheet(
        "Dragon Warrior IV",
        &["dragon warrior 4"],
        &[America],
        |memory| once(memory, WARRIOR_4),
        warrior_4,
        "github.com/TheAnsarya/dragon-warrior-4-info, source_files/include/ram_map.inc",
    ),
    sheet(
        "EarthBound Beginnings",
        &["mother", "earthbound zero", "earth bound", "earthbound"],
        &[America, Japan],
        |memory| once(memory, MOTHER),
        mother,
        "github.com/Nathan-R-Og/mother, src/global/ram.asm",
    ),
];

/// The letters that this game has numbers for. Any others are left out.
fn written(bytes: &[u8], letter: fn(u8) -> Option<char>) -> String {
    bytes.iter().filter_map(|byte| letter(*byte)).collect::<String>().trim().to_owned()
}

/// A letter by its distance from the first one.
fn after(first: char, by: u8) -> Option<char> {
    char::from_u32(u32::from(first) + u32::from(by))
}

/// Somebody with this health, if the numbers can be right.
fn mate(name: impl Into<String>, level: u16, (now, most): (u16, u16)) -> Option<Mate> {
    let sound = (1..=9999).contains(&most) && now <= most && level <= 99;
    sound.then(|| Mate { name: name.into(), level, health: Stock { now, most } })
}

/// A page for a team, if there is one.
fn party(place: impl Into<String>, team: Vec<Mate>, gauges: Vec<Gauge>) -> Option<Page> {
    (!team.is_empty()).then(|| Page { place: place.into(), team, gauges, ..Page::default() })
}

const FINAL_1: &[Part] = &[(0x601c, 0x1a), (0x6100, 0x100)];

fn final_1(memory: &Memory) -> Option<Page> {
    let letter = |byte| match byte {
        0x80..=0x89 => after('0', byte - 0x80),
        0x8a..=0xa3 => after('A', byte - 0x8a),
        0xa4..=0xbd => after('a', byte - 0xa4),
        0xbf => Some(','),
        0xc0 => Some('.'),
        0xc2 => Some('-'),
        0xc4 => Some('!'),
        0xc5 => Some('?'),
        _ => None,
    };
    let member = |own: u32| {
        let from = 0x6100 + 0x40 * own;
        let level = memory.byte(from + 0x26)?;
        let name = written(memory.bytes(from + 2, 4)?, letter);
        if memory.byte(from)? > 11 || level > 49 || name.is_empty() {
            return None;
        }
        mate(name, u16::from(level) + 1, (memory.word(from + 10)?, memory.word(from + 12)?))
    };
    // There are always four of them.
    let team = (0..4).map(member).collect::<Option<Vec<_>>>()?;
    let gold = memory.number(0x601c, 3).filter(|gold| *gold <= 999_999)?;
    let orbs = ["Earth Orb", "Fire Orb", "Water Orb", "Air Orb"];
    let goals = orbs.into_iter().zip([0x6035, 0x6032, 0x6033, 0x6034]);
    let goals = goals
        .map(|(name, own)| Some(Goal { name, done: memory.byte(own)? != 0 }))
        .collect::<Option<Vec<_>>>()?;
    Some(Page { goals, ..party("", team, vec![Gauge::count("Gold", gold)])? })
}

const FINAL_2: &[Part] = &[(0x0100, 3), (0x601c, 3), (0x6100, 0x100), (0x7d7a, 0xc0)];

/// In a fight both later games turn to another part of themselves, and work with a copy of the
/// team. This tells the health out of it, if it is still that of the same one.
fn fighting(memory: &Memory, code: [u8; 2], most: u16, copy: (u32, u32)) -> Option<u16> {
    let fights = memory.bytes(0x101, 2)? == code;
    let same = memory.word(copy.1)? == most;
    memory.word(copy.0).filter(|now| fights && same && *now <= most)
}

fn final_2(memory: &Memory) -> Option<Page> {
    // The fourth place is for the guests, who come and go.
    let guest = memory.byte(0x61c0)? & 0x80 == 0;
    let names = ["Firion", "Maria", "Guy", "Guest"];
    let mut team = Vec::new();
    for (own, name) in (0u32..).zip(names) {
        if own == 3 && !guest {
            break;
        }
        let from = 0x6100 + 0x40 * own;
        let (now, most) = (memory.word(from + 8)?, memory.word(from + 10)?);
        if own == 3 && most == 0 {
            break;
        }
        let copy = 0x7d7a + 0x30 * own;
        let now = fighting(memory, [0x79, 0x9a], most, (copy + 10, copy + 14)).unwrap_or(now);
        team.push(mate(name, 0, (now, most))?);
    }
    let gil = memory.number(0x601c, 3).filter(|gil| *gil <= 9_999_999)?;
    party("", team, vec![Gauge::count("Gil", gil)])
}

const FINAL_3: &[Part] = &[(0x0100, 3), (0x601c, 3), (0x6100, 0x100), (0x7575, 0x100)];

fn final_3(memory: &Memory) -> Option<Page> {
    let jobs = [
        "Onion Knight",
        "Fighter",
        "Monk",
        "White Mage",
        "Black Mage",
        "Red Mage",
        "Hunter",
        "Knight",
        "Thief",
        "Scholar",
        "Geomancer",
        "Dragoon",
        "Viking",
        "Karateka",
        "Magic Knight",
        "Conjurer",
        "Bard",
        "Warlock",
        "Shaman",
        "Summoner",
        "Sage",
        "Ninja",
    ];
    let member = |own: u32| {
        let from = 0x6100 + 0x40 * own;
        // Their names are in Japanese letters, so the job has to do.
        let job = jobs.get(usize::from(memory.byte(from)?))?;
        let (now, most) = (memory.word(from + 12)?, memory.word(from + 14)?);
        let copy = 0x7575 + 0x40 * own;
        let now = fighting(memory, [0x57, 0xfb], most, (copy + 3, copy + 5)).unwrap_or(now);
        mate(*job, u16::from(memory.byte(from + 1)?) + 1, (now, most))
    };
    let team = (0..4).map(member).collect::<Option<Vec<_>>>()?;
    let gil = memory.number(0x601c, 3).filter(|gil| *gil <= 9_999_999)?;
    party("", team, vec![Gauge::count("Gil", gil)])
}

const WARRIOR_1: &[Part] = &[(0x0045, 1), (0x00b9, 0x13)];

fn warrior_1(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // The game writes this next to its hero once there is one.
    if at(0xb9)? != 0xfa {
        return None;
    }
    let (health, most, level) = (at(0xc5)?, at(0xca)?, at(0xc7)?);
    let (magic, spells) = (at(0xc6)?, at(0xcb)?);
    if most == 0 || !(1..=30).contains(&level) || health > most || magic > spells {
        return None;
    }
    let place = match at(0x45)? {
        1 => "Alefgard",
        2 | 6 | 0x0f..=0x14 => "Charlock Castle",
        3 => "Hauksness",
        4 | 5 | 0x0c => "Tantegel Castle",
        7 => "Kol",
        8 => "Brecconary",
        9 => "Garinham",
        0x0a => "Cantlin",
        0x0b => "Rimuldar",
        0x15 => "Swamp Cave",
        0x16 | 0x17 => "Rock Mountain",
        0x18..=0x1b => "Garin's Grave",
        0x1c | 0x1d => "Erdrick's Cave",
        _ => "",
    };
    let mut gauges = vec![Gauge::bar("Health", health, most)];
    if spells > 0 {
        gauges.push(Gauge::bar("Magic", magic, spells));
    }
    gauges.extend([
        Gauge::count("Level", level),
        Gauge::count("Gold", memory.word(0xbc)?),
        Gauge::count("Experience", memory.word(0xba)?),
        Gauge::count("Keys", at(0xbf)?),
        Gauge::count("Herbs", at(0xc0)?),
    ]);
    super::shown(place, gauges)
}

const WARRIOR_2: &[Part] = &[(0x0112, 0x10), (0x0186, 12), (0x0624, 0x3f)];

fn warrior_2(memory: &Memory) -> Option<Page> {
    let letter = |byte| match byte {
        0..=9 => after('0', byte),
        0x0a..=0x23 => after('a', byte - 0x0a),
        0x24..=0x3d => after('A', byte - 0x24),
        _ => None,
    };
    let mut team = Vec::new();
    for own in 0..3 {
        let from = 0x62d + 0x12 * own;
        // The cousins join later.
        if memory.byte(from)? & 4 == 0 {
            continue;
        }
        // A name is kept in two halves.
        let halves = [memory.bytes(0x113 + 5 * own, 4)?, memory.bytes(0x186 + 4 * own, 4)?];
        let name = written(&halves.concat(), letter);
        let level = memory.byte(from + 17).filter(|level| (1..=50).contains(level))?;
        let health = (memory.word(from + 14)?, memory.word(from + 3)?);
        team.push(mate(name, level.into(), health)?);
    }
    let crests = memory.byte(0x112)?;
    let goal = |(name, bit): (&'static str, u8)| Goal { name, done: crests & bit != 0 };
    let bits = [("Sun Crest", 1), ("Stars Crest", 2), ("Moon Crest", 4)];
    let goals = bits.into_iter().chain([("Water Crest", 0x80), ("Life Crest", 0x10)]).map(goal);
    let gauges = vec![Gauge::count("Gold", memory.word(0x624)?)];
    Some(Page { goals: goals.collect(), ..party("", team, gauges)? })
}

const WARRIOR_3: &[Part] = &[(0x0700, 4), (0x071c, 0xa3)];

fn warrior_3(memory: &Memory) -> Option<Page> {
    let letter = |byte| match byte {
        1..=0x0a => after('0', byte - 1),
        0x0b..=0x24 => after('a', byte - 0x0b),
        0x25..=0x3e => after('A', byte - 0x25),
        _ => None,
    };
    let mut team = Vec::new();
    for own in 0..4 {
        if memory.word(0x73c + 2 * own)? == 0 {
            continue;
        }
        let name = written(memory.bytes(0x75c + 8 * own, 8)?, letter);
        let level = memory.byte(0x700 + own).filter(|level| (1..=99).contains(level))?;
        // The most magic is only checked, since those numbers move together.
        if name.is_empty() || memory.word(0x72c + 2 * own)? > memory.word(0x734 + 2 * own)? {
            return None;
        }
        let health = (memory.word(0x71c + 2 * own)?, memory.word(0x724 + 2 * own)?);
        team.push(mate(name, level.into(), health).filter(|mate| mate.health.most <= 999)?);
    }
    let gold = memory.number(0x7bc, 3).filter(|gold| *gold <= 999_999)?;
    party("", team, vec![Gauge::count("Gold", gold)])
}

const WARRIOR_4: &[Part] = &[(0x6001, 0xf0), (0x6157, 4), (0x616a, 4)];

fn warrior_4(memory: &Memory) -> Option<Page> {
    let names = ["Hero", "Cristo", "Nara", "Mara", "Brey", "Taloon", "Ragnar", "Alena"];
    let chapter = memory.byte(0x615a).filter(|chapter| *chapter < 5)?;
    let mut team = Vec::new();
    let mut before = 0u8;
    // Those who walk in front, in their order. Any other number is an empty place.
    for own in memory.bytes(0x616a, 4)? {
        let Some(name) = names.get(usize::from(*own)) else { continue };
        // Nobody is there twice.
        if before & 1 << own != 0 {
            return None;
        }
        before |= 1 << own;
        let from = 0x6001 + 30 * u32::from(*own);
        let level = memory.byte(from + 5).filter(|level| (1..=99).contains(level))?;
        let health = (memory.word(from + 1)?, memory.word(from + 12)?);
        team.push(mate(*name, level.into(), health).filter(|mate| mate.health.most <= 999)?);
    }
    let gold = memory.number(0x6157, 3).filter(|gold| *gold <= 999_999)?;
    let gauges = vec![Gauge::count("Gold", gold)];
    party(format!("Chapter {}", chapter + 1), team, gauges)
}

const MOTHER: &[Part] = &[(0x7408, 10), (0x7440, 0x1c0), (0x761e, 1)];

fn mother(memory: &Memory) -> Option<Page> {
    let letter = |byte| match byte {
        0xb0..=0xb9 => after('0', byte - 0xb0),
        0xc1..=0xda => after('A', byte - 0xc1),
        0xe1..=0xfa => after('a', byte - 0xe1),
        0xa0 => Some(' '),
        _ => None,
    };
    let names = ["Ninten", "Ana", "Lloyd", "Teddy", "Pippi", "EVE", "Flying Man"];
    let mut team = Vec::new();
    for own in memory.bytes(0x7408, 4)?.iter().filter(|own| **own != 0) {
        let usual = names.get(usize::from(*own) - 1)?;
        let from = 0x7440 + 0x40 * (u32::from(*own) - 1);
        // Japanese letters have other numbers, and then the usual name has to do.
        let bytes = memory.bytes(from + 0x38, 8)?;
        let latin = bytes.iter().all(|byte| *byte < 2 || letter(*byte).is_some());
        let name = Some(written(bytes, letter)).filter(|name| latin && !name.is_empty());
        let level = memory.byte(from + 16).filter(|level| (1..=99).contains(level))?;
        let health = (memory.word(from + 20)?, memory.word(from + 3)?);
        let name = name.unwrap_or_else(|| (*usual).to_owned());
        team.push(mate(name, level.into(), health).filter(|mate| mate.health.most <= 999)?);
    }
    let gauges = vec![
        Gauge::count("Money", memory.word(0x7410)?),
        Gauge::of("Melodies", memory.byte(0x761e)?.count_ones(), 8u8),
    ];
    party("", team, gauges)
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;

    /// A number of two bytes, the small half first.
    fn two(number: u16) -> Vec<u8> {
        number.to_le_bytes().to_vec()
    }

    #[test]
    fn final_fantasy_shows_the_four_and_the_orbs() {
        let mut puts = vec![(0x601c, vec![0x90, 0x01, 0]), (0x6033, vec![1])];
        for own in 0..4u32 {
            let from = 0x6100 + 0x40 * own;
            puts.extend([
                (from, vec![own as u8]),
                (from + 2, vec![0x8a + own as u8, 0xa4, 0xff, 0xff]),
                (from + 10, two(20)),
                (from + 12, two(35)),
                (from + 0x26, vec![4]),
            ]);
        }
        let shown = page("NES", "Final Fantasy (USA)", &puts).expect("a page");
        let names: Vec<_> = shown.team.iter().map(|mate| mate.name.as_str()).collect();
        assert_eq!(names, ["Aa", "Ba", "Ca", "Da"]);
        assert_eq!((shown.team[0].level, shown.team[0].health.now), (5, 20));
        assert_eq!(shown.gauges[0].now, 400);
        let done: Vec<_> = shown.goals.iter().map(|goal| goal.done).collect();
        assert_eq!(done, [false, false, true, false]);
        // Before there are any names.
        puts.push((0x6102, vec![0; 4]));
        assert_eq!(page("NES", "Final Fantasy (USA)", &puts), None);
    }

    #[test]
    fn final_fantasy_2_takes_the_health_of_a_fight() {
        let mut puts = vec![(0x601c, vec![0, 1, 0]), (0x61c0, vec![0x80])];
        for own in 0..3u32 {
            puts.extend([
                (0x6108 + 0x40 * own, two(30)),
                (0x610a + 0x40 * own, two(40)),
                (0x7d84 + 0x30 * own, two(12)),
                (0x7d88 + 0x30 * own, two(40)),
            ]);
        }
        let shown = page("NES", "Final Fantasy II (Japan)", &puts).expect("a page");
        assert_eq!((shown.team.len(), shown.team[1].name.as_str()), (3, "Maria"));
        assert_eq!((shown.team[0].health.now, shown.gauges[0].now), (30, 256));
        puts.push((0x101, vec![0x79, 0x9a]));
        let fights = page("NES", "Final Fantasy II (Japan)", &puts).expect("a page");
        assert_eq!(fights.team[0].health.now, 12);
        puts.push((0x610a, two(0)));
        assert_eq!(page("NES", "Final Fantasy II (Japan)", &puts), None);
    }

    #[test]
    fn final_fantasy_3_names_the_jobs() {
        let mut puts = vec![(0x601c, vec![10, 0, 0])];
        for own in 0..4u32 {
            let from = 0x6100 + 0x40 * own;
            puts.extend([
                (from, vec![own as u8, 9]),
                (from + 12, two(300)),
                (from + 14, two(310)),
                (0x7578 + 0x40 * own, two(7)),
                (0x757a + 0x40 * own, two(310)),
            ]);
        }
        let shown = page("NES", "Final Fantasy III (Japan)", &puts).expect("a page");
        assert_eq!((shown.team[2].name.as_str(), shown.team[2].level), ("Monk", 10));
        assert_eq!(shown.team[2].health.now, 300);
        puts.push((0x101, vec![0x57, 0xfb]));
        let fights = page("NES", "Final Fantasy III (Japan)", &puts).expect("a page");
        assert_eq!(fights.team[3].health.now, 7);
        puts.push((0x6100, vec![0x20]));
        assert_eq!(page("NES", "Final Fantasy III (Japan)", &puts), None);
    }

    #[test]
    fn dragon_warrior_waits_for_its_hero() {
        let mut puts = vec![
            (0x45, vec![8]),
            (0xb9, vec![0xfa, 47, 0, 120, 0, 0, 2, 1]),
            (0xc5, vec![15, 3, 4, 0, 0, 31, 16]),
        ];
        let shown = page("NES", "Dragon Warrior (USA)", &puts).expect("a page");
        assert_eq!(shown.place, "Brecconary");
        let numbers: Vec<_> = shown.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect();
        let good = [
            ("Health", 15),
            ("Magic", 3),
            ("Level", 4),
            ("Gold", 120),
            ("Experience", 47),
            ("Keys", 2),
            ("Herbs", 1),
        ];
        assert_eq!(numbers, good);
        puts.push((0xb9, vec![0]));
        assert_eq!(page("NES", "Dragon Warrior (USA)", &puts), None);
    }

    #[test]
    fn dragon_warrior_2_shows_who_has_joined() {
        let mut puts = vec![
            (0x112, vec![0x81, 0x24, 0x0b, 0x5f, 0x5f]),
            (0x118, vec![0x0c, 0x0d, 0x0e, 0x0f]),
            (0x186, vec![0x5f, 0x5f, 0x5f, 0x5f, 0x10, 0x5f, 0x5f, 0x5f]),
            (0x624, two(250)),
            (0x62d, vec![0x84, 0, 0, 40, 0]),
            (0x63b, vec![28, 0, 0, 5]),
            (0x63f, vec![0x84, 0, 0, 31, 0]),
            (0x64d, vec![31, 0, 0, 2]),
        ];
        let shown = page("NES", "Dragon Warrior II (USA)", &puts).expect("a page");
        let names: Vec<_> = shown.team.iter().map(|mate| mate.name.as_str()).collect();
        assert_eq!(names, ["Ab", "cdefg"]);
        assert_eq!((shown.team[0].level, shown.team[0].health.now), (5, 28));
        assert_eq!(shown.gauges[0].now, 250);
        assert_eq!(shown.goals.iter().filter(|goal| goal.done).count(), 2);
        // Nobody yet.
        puts.extend([(0x62d, vec![0]), (0x63f, vec![0])]);
        assert_eq!(page("NES", "Dragon Warrior II (USA)", &puts), None);
    }

    #[test]
    fn dragon_warrior_3_shows_the_party() {
        let mut puts = vec![
            (0x700, vec![12, 9]),
            (0x71c, vec![80, 0, 0, 0]),
            (0x724, vec![90, 0, 33, 0]),
            (0x72c, vec![5, 0, 0, 0]),
            (0x734, vec![9, 0, 0, 0]),
            (0x73c, vec![0x80, 0, 1, 0]),
            (0x75c, vec![0x25, 0x0b, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x26]),
            (0x7bc, vec![0, 2, 0]),
        ];
        let shown = page("NES", "Dragon Warrior III (USA)", &puts).expect("a page");
        assert_eq!((shown.team.len(), shown.team[0].name.as_str()), (2, "Aa"));
        assert_eq!((shown.team[0].level, shown.team[0].health.most), (12, 90));
        assert_eq!((shown.team[1].health.now, shown.gauges[0].now), (0, 512));
        puts.push((0x73c, vec![0; 4]));
        assert_eq!(page("NES", "Dragon Warrior III (USA)", &puts), None);
    }

    #[test]
    fn dragon_warrior_4_shows_who_walks_in_front() {
        let mut puts = vec![
            (0x6157, vec![44, 1, 0, 1]),
            (0x616a, vec![7, 1, 0xff, 0xff]),
            (0x601f, vec![0x80, 21, 0, 9, 0, 6]),
            (0x602b, vec![25, 0]),
            (0x60d3, vec![0x80, 50, 0, 0, 0, 8]),
            (0x60df, vec![51, 0]),
        ];
        let shown = page("NES", "Dragon Warrior IV (USA)", &puts).expect("a page");
        assert_eq!((shown.place.as_str(), shown.gauges[0].now), ("Chapter 2", 300));
        let team: Vec<_> = shown.team.iter().map(|mate| (mate.name.as_str(), mate.level)).collect();
        assert_eq!(team, [("Alena", 8), ("Cristo", 6)]);
        assert_eq!(shown.team[1].health.now, 21);
        puts.push((0x616a, vec![7, 7]));
        assert_eq!(page("NES", "Dragon Warrior IV (USA)", &puts), None);
    }

    #[test]
    fn earthbound_beginnings_reads_names_where_it_can() {
        let mut puts = vec![
            (0x7408, vec![1, 3, 0, 0]),
            (0x7410, two(75)),
            (0x7443, two(60)),
            (0x7450, vec![7]),
            (0x7454, two(41)),
            (0x7478, vec![0xcb, 0xe5, 0xee, 0, 0, 0, 0, 0]),
            (0x74c3, two(30)),
            (0x74d0, vec![3]),
            (0x74d4, two(30)),
            (0x74f8, vec![0x55; 8]),
            (0x761e, vec![0b101]),
        ];
        let shown = page("NES", "EarthBound Beginnings (USA)", &puts).expect("a page");
        let names: Vec<_> = shown.team.iter().map(|mate| mate.name.as_str()).collect();
        assert_eq!(names, ["Ken", "Lloyd"]);
        assert_eq!((shown.team[0].level, shown.team[0].health.now), (7, 41));
        assert_eq!((shown.gauges[0].now, shown.gauges[1].now), (75, 2));
        assert!(page("NES", "Mother (Japan)", &puts).is_some());
        puts.push((0x7408, vec![0; 4]));
        assert_eq!(page("NES", "EarthBound Beginnings (USA)", &puts), None);
    }
}

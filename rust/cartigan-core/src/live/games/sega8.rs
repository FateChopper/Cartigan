//! Master System and Game Gear. The working memory is at `c000`.

use super::super::Stock;
use super::super::sheet::Region::{self, America, Europe, Japan};
use super::super::{Bus, Chart, Gauge, Goal, Mate, Memory, Page, Part, Sheet};
use super::once;

const MASTER: &[&str] = &["Master System"];
const WEST: &[Region] = &[America, Europe];

pub(super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Phantasy Star",
        systems: MASTER,
        titles: &["phantasy star 1"],
        bus: Bus::Master,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, STAR),
        read: star,
        source: "github.com/sung3r/ps1disasm, ps1.constants.asm and ps1.asm",
    },
    Sheet {
        name: "Sonic the Hedgehog",
        systems: MASTER,
        titles: &["sonic hedgehog 1", "sonic 1"],
        bus: Bus::Master,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, SONIC_1),
        read: |memory| {
            let mut page = sonic_1(memory, 0xd238, [0xd23e, 0xd246, 0xd27f, 0xd2aa, 0xd2ce])?;
            page.gauges.push(Gauge::count("Score", memory.decimal(0xd2ba, 4)?));
            Some(page)
        },
        source: "github.com/mdrubin/Sonic1-Z80-ASM, S1.sms.asm",
    },
    Sheet {
        name: "Sonic the Hedgehog",
        systems: &["Game Gear"],
        titles: &["sonic hedgehog 1", "sonic 1"],
        bus: Bus::Master,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, SONIC_1),
        read: |memory| sonic_1(memory, 0xd232, [0xd238, 0xd240, 0xd279, 0xd2a9, 0xd2cf]),
        source: "github.com/TheRavenfreak/Sonic-1-Game-Gear-Disassembly, notes.txt and Sonic1.asm",
    },
    Sheet {
        name: "Sonic the Hedgehog 2",
        systems: MASTER,
        titles: &["sonic 2"],
        bus: Bus::Master,
        regions: &[Europe],
        codes: &[],
        ask: |memory| once(memory, SONIC_2),
        read: sonic_2,
        source: "github.com/sonicretro/s2smsdisasm, src/includes/memory_layout.asm and src/s2.asm",
    },
    Sheet {
        name: "Alex Kidd in Miracle World",
        systems: MASTER,
        titles: &["alex kidd miracle world"],
        bus: Bus::Master,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, KIDD),
        read: kidd,
        source: "github.com/lhsazevedo/akmw, src/variables.asm and src/engine/states",
    },
];

const STAR: &[Part] = &[(0xc202, 1), (0xc212, 1), (0xc30c, 2), (0xc400, 0x40), (0xc4e0, 0x11)];

fn star(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let mode = at(0xc202)? & 0x1f;
    let place = match mode {
        0x04 | 0x05 => "On the way",
        0x0a | 0x0b => "Dungeon",
        0x08 | 0x09 | 0x0c..=0x0f => "",
        _ => return None,
    };
    let last = at(0xc4f0)?;
    if last > 3 {
        return None;
    }
    let mut team = Vec::new();
    for (own, name) in (0xc400..).step_by(0x10).zip(["Alis", "Myau", "Odin", "Noah"]) {
        let (alive, level) = (at(own)? != 0, at(own + 5)?);
        let (health, most) = (at(own + 1)?, at(own + 6)?);
        if team.len() > usize::from(last) {
            break;
        }
        if !(1..=30).contains(&level) || most == 0 || health > most {
            return None;
        }
        let now = if alive { health } else { 0 };
        let health = Stock { now: now.into(), most: most.into() };
        team.push(Mate { name: name.to_owned(), level: level.into(), health });
    }
    // Every floor of a dungeon has sixteen squares each way and a number of its own.
    let chart = if place == "Dungeon" {
        let (square, floor) = (at(0xc30c)?, at(0xc30d)?);
        let at = (f32::from(square & 15) + 0.5, f32::from(square >> 4) + 0.5);
        Some(Chart { land: false, key: floor.into(), size: (16, 16), at, seen: None, room: None })
    } else {
        None
    };
    let gauges = vec![Gauge::count("Meseta", memory.word(0xc4e0)?)];
    let paused = at(0xc212)? != 0;
    Some(Page { place: place.to_owned(), chart, gauges, team, paused, ..Page::default() })
}

const SONIC_1: &[Part] = &[(0xd205, 1), (0xd232, 0x18), (0xd279, 7), (0xd2a9, 0x28)];

/// Both consoles have the same game with its numbers at other places: how large the level is, and
/// then the level, lives, emeralds, rings and minutes.
fn sonic_1(memory: &Memory, size: u32, places: [u32; 5]) -> Option<Page> {
    const ZONES: [&str; 6] =
        ["Green Hill", "Bridge", "Jungle", "Labyrinth", "Scrap Brain", "Sky Base"];
    let at = |own: u32| memory.byte(own);
    let [level, lives, emeralds, rings, minutes] = places;
    let (level, lives, emeralds) = (at(level)?, at(lives)?, at(emeralds)?);
    // A level is as wide and as high as a power of two, which other things seldom are.
    let (wide, high) = (memory.word(size)?, memory.word(size + 2)?);
    let sound = [wide, high].iter().all(|side| (16..=256).contains(side) && side.is_power_of_two());
    let demo = at(0xd205)? & 2 != 0;
    if !sound || demo || lives == 0 || lives > 99 || emeralds > 6 {
        return None;
    }
    let (seconds, minutes) = (memory.decimal(minutes + 1, 1)?, at(minutes)?);
    if seconds > 59 || minutes > 9 {
        return None;
    }
    let place = match level {
        0..=17 => format!("{} Zone, Act {}", ZONES.get(usize::from(level / 3))?, level % 3 + 1),
        // Rooms that belong to Scrap Brain and Sky Base.
        18..=27 => String::new(),
        28..=35 => "Special Stage".to_owned(),
        _ => return None,
    };
    let gauges = vec![
        Gauge::count("Rings", memory.decimal(rings, 1)?),
        Gauge::count("Lives", lives.min(9)),
        Gauge::clock("Time", u32::from(minutes) * 60 + seconds),
        Gauge::of("Emeralds", emeralds, 6u8),
    ];
    Some(Page { place, gauges, ..Page::default() })
}

const SONIC_2: &[Part] = &[(0xd292, 0x34)];

fn sonic_2(memory: &Memory) -> Option<Page> {
    const ZONES: [&str; 7] = [
        "Underground",
        "Sky High",
        "Aqua Lake",
        "Green Hills",
        "Gimmick Mountain",
        "Scrambled Egg",
        "Crystal Egg",
    ];
    let at = |own: u32| memory.byte(own);
    // Any mark here means a title, a demo or a level that is being built.
    if at(0xd292)? != 0 {
        return None;
    }
    let (act, lives, minutes) = (at(0xd296)?, at(0xd298)?, at(0xd2ba)?);
    let seconds = memory.decimal(0xd2b9, 1)?;
    if act > 2 || !(1..=99).contains(&lives) || minutes > 9 || seconds > 59 {
        return None;
    }
    let zone = ZONES.get(usize::from(at(0xd295)?))?;
    let emeralds = (at(0xd2c5)? & 0x7f).count_ones();
    let gauges = vec![
        Gauge::count("Rings", memory.decimal(0xd299, 1)?),
        Gauge::count("Lives", lives.min(9)),
        Gauge::clock("Time", u32::from(minutes) * 60 + seconds),
        Gauge::of("Emeralds", emeralds.min(6), 6u8),
        Gauge::count("Score", memory.decimal_back(0xd29c, 3)?),
    ];
    Some(Page { place: format!("{zone} Zone, Act {}", act + 1), gauges, ..Page::default() })
}

const KIDD: &[Part] = &[(0xc01f, 0x31)];

fn kidd(memory: &Memory) -> Option<Page> {
    const FINDS: [&str; 10] = [
        "Capsule A",
        "Capsule B",
        "Telepathy Ball",
        "Cane of Flight",
        "Teleport Powder",
        "Moonstone Medallion",
        "Letter to Nibana",
        "Power Bracelet",
        "Hirotta Stone",
        "Sunstone Medallion",
    ];
    // Not on the title and in the demo.
    if !matches!(memory.byte(0xc01f)? & 0x7f, 3..=11) {
        return None;
    }
    let (level, lives) = (memory.number(0xc023, 2)?, memory.decimal(0xc025, 1)?);
    if level > 17 || lives == 0 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Lives", lives),
        // Both are drawn with a zero behind them.
        Gauge::count("Money", memory.decimal_back(0xc030, 3)? * 10),
        Gauge::count("Score", memory.decimal_back(0xc020, 3)? * 10),
    ];
    let mut goals = Vec::new();
    for (own, name) in (0xc046..).zip(FINDS) {
        goals.push(Goal { name, done: memory.byte(own)? != 0 });
    }
    Some(Page { gauges, goals, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::Page;
    use super::super::tests::page;

    type Puts<'a> = &'a [(u32, Vec<u8>)];

    fn but(name: &str, puts: Puts, more: (u32, Vec<u8>)) -> Option<Page> {
        page("Master System", name, &[puts, &[more]].concat())
    }

    fn numbers(page: &Page) -> Vec<(&str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    #[test]
    fn phantasy_star_has_its_dungeons() {
        let puts = [
            (0xc202, vec![0x0b]),
            (0xc30c, vec![0x3a, 5]),
            (0xc400, vec![1, 20, 4, 0, 0, 3, 28, 6]),
            (0xc410, vec![0, 7, 0, 0, 0, 2, 30, 9]),
            (0xc4f0, vec![1]),
            (0xc4e0, vec![0x10, 1]),
        ];
        let name = "Phantasy Star (USA, Europe)";
        let shown = page("Master System", name, &puts).unwrap();
        let team: Vec<_> = shown
            .team
            .iter()
            .map(|mate| (mate.name.as_str(), mate.level, mate.health.now, mate.health.most))
            .collect();
        // The second one lies on the ground.
        assert_eq!(team, [("Alis", 3, 20, 28), ("Myau", 2, 0, 30)]);
        assert_eq!(numbers(&shown), [("Meseta", 272)]);
        let chart = shown.chart.unwrap();
        assert_eq!((chart.key, chart.size, chart.at), (5, (16, 16), (10.5, 3.5)));
        let outside = but(name, &puts, (0xc202, vec![9])).unwrap();
        assert_eq!((outside.chart, outside.place.as_str()), (None, ""));
        assert_eq!(but(name, &puts, (0xc202, vec![2])), None);
    }

    #[test]
    fn sonic_is_on_both_consoles() {
        let master = [
            (0xd238, vec![0, 1, 16, 0]),
            (0xd23e, vec![4]),
            (0xd246, vec![12]),
            (0xd27f, vec![2]),
            (0xd2aa, vec![0x47]),
            (0xd2ba, vec![0, 1, 0x20, 0]),
            (0xd2ce, vec![1, 0x35]),
        ];
        let name = "Sonic The Hedgehog (USA, Europe)";
        let shown = page("Master System", name, &master).unwrap();
        assert_eq!(shown.place, "Bridge Zone, Act 2");
        let first = [("Rings", 47), ("Lives", 9), ("Time", 95), ("Emeralds", 2)];
        assert_eq!(numbers(&shown)[..4], first);
        assert_eq!(numbers(&shown)[4], ("Score", 12_000));
        assert_eq!(but(name, &master, (0xd205, vec![2])), None);
        assert_eq!(but(name, &master, (0xd238, vec![0, 0])), None);

        let small = [
            (0xd232, vec![128, 0, 32, 0]),
            (0xd238, vec![28]),
            (0xd240, vec![3]),
            (0xd279, vec![1]),
            (0xd2a9, vec![0x08]),
            (0xd2cf, vec![0, 0x59]),
        ];
        let shown = page("Game Gear", "Sonic The Hedgehog (Japan, USA)", &small).unwrap();
        assert_eq!(shown.place, "Special Stage");
        let first = [("Rings", 8), ("Lives", 3), ("Time", 59), ("Emeralds", 1)];
        assert_eq!(numbers(&shown), first);
    }

    #[test]
    fn sonic_2_waits_for_its_level() {
        let puts = [
            (0xd295, vec![4, 1]),
            (0xd298, vec![5, 0x99]),
            (0xd29c, vec![0x50, 0x12, 0]),
            (0xd2b9, vec![0x07, 2]),
            (0xd2c5, vec![0b1011]),
        ];
        let name = "Sonic The Hedgehog 2 (Europe)";
        let shown = page("Master System", name, &puts).unwrap();
        assert_eq!(shown.place, "Gimmick Mountain Zone, Act 2");
        let all = [("Rings", 99), ("Lives", 5), ("Time", 127), ("Emeralds", 3), ("Score", 1250)];
        assert_eq!(numbers(&shown), all);
        assert_eq!(but(name, &puts, (0xd292, vec![0x10])), None);
    }

    #[test]
    fn alex_kidd_counts_in_tens() {
        let puts = [
            (0xc01f, vec![0x8a, 0x20, 0x01, 0, 3, 0, 2]),
            (0xc030, vec![0x40, 0x01, 0]),
            (0xc047, vec![1]),
            (0xc04d, vec![1]),
        ];
        let name = "Alex Kidd in Miracle World (USA, Europe)";
        let shown = page("Master System", name, &puts).unwrap();
        assert_eq!(numbers(&shown), [("Lives", 2), ("Money", 1400), ("Score", 1200)]);
        let have: Vec<_> =
            shown.goals.iter().filter(|goal| goal.done).map(|goal| goal.name).collect();
        assert_eq!(have, ["Capsule B", "Power Bracelet"]);
        // The title and the demo.
        assert_eq!(but(name, &puts, (0xc01f, vec![1])), None);
        assert_eq!(but(name, &puts, (0xc01f, vec![2])), None);
    }
}

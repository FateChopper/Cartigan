//! Games about a team, a troop or a battle of numbers.

use super::super::super::sheet::Region::{America, Europe};
use super::super::super::{Bus, Gauge, Mate, Memory, Page, Part, Sheet, Stock};
use super::super::once;
use super::{ADVANCE, above_zero};

pub(super) const SUN: Sheet = Sheet {
    name: "Golden Sun",
    systems: ADVANCE,
    titles: &["golden sun broken seal"],
    bus: Bus::Advance,
    regions: &[America, Europe],
    codes: &["AGSE", "AGSD", "AGSF", "AGSI", "AGSS"],
    ask: |memory| adepts_ask(memory, 0x0200_0438, 0x0200_0500),
    read: |memory| adepts(memory, 0x0200_0438, 0x0200_0500),
    source: "github.com/PascalPixel/alchemy, games/tbs",
};

pub(super) const AGE: Sheet = Sheet {
    name: "Golden Sun: The Lost Age",
    systems: ADVANCE,
    titles: &["golden sun 2 lost age", "golden sun 2"],
    bus: Bus::Advance,
    regions: &[America, Europe],
    codes: &["AGFE", "AGFD", "AGFF", "AGFI", "AGFS"],
    ask: |memory| adepts_ask(memory, 0x0200_0458, 0x0200_0520),
    read: |memory| adepts(memory, 0x0200_0458, 0x0200_0520),
    source: "github.com/PascalPixel/alchemy, games/tla",
};

pub(super) const BLAZING: Sheet = Sheet {
    name: "Fire Emblem",
    systems: ADVANCE,
    titles: &["fire emblem blazing blade", "fire emblem blazing sword", "fire emblem 7"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["AE7E"],
    ask: |memory| troop_ask(memory, 0x0202_bbf8, 0x0202_bd50),
    read: |memory| troop(memory, 0x0202_bbf8, 0x0202_bd50, 0x08bd_ce4c, &BLAZING_NAMES),
    source: "github.com/7ucina/fireemblem7u, symbols.ld, include/gbafe/bm.h and \
             include/constants/characters.h",
};

pub(super) const SACRED: Sheet = Sheet {
    name: "Fire Emblem: The Sacred Stones",
    systems: ADVANCE,
    titles: &["fire emblem 8 sacred stones"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["BE8E"],
    ask: |memory| troop_ask(memory, 0x0202_bcf0, 0x0202_be4c),
    read: |memory| troop(memory, 0x0202_bcf0, 0x0202_be4c, 0x0880_3d64, &SACRED_NAMES),
    source: "github.com/FireEmblemUniverse/fireemblem8u, include/bmunit.h, include/types.h and \
             include/constants/characters.h",
};

pub(super) const WARS: Sheet = Sheet {
    name: "Advance Wars",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["AWRE"],
    ask: |memory| once(memory, &[(0x0201_ab34, 0x208), (0x0300_4420, 2)].map(halved).concat()),
    read: wars,
    source: "github.com/Pelikast/advance-wars-decomp, include/turn.h and config/symbols.csv",
};

pub(super) const NETWORK_3: Sheet = Sheet {
    name: "Mega Man Battle Network 3",
    systems: ADVANCE,
    titles: &[
        "mega man battle network 3 blue version",
        "mega man battle network 3 white version",
        "mega man battle network 3 blue",
        "mega man battle network 3 white",
    ],
    bus: Bus::Advance,
    regions: &[America, Europe],
    codes: &[],
    ask: |memory| once(memory, &[(0x0200_1897, 0x63)]),
    read: network_3,
    source: "github.com/ArchipelagoMW/Archipelago, data/lua/connector_mmbn3.lua",
};

pub(super) const NETWORK_6: Sheet = Sheet {
    name: "Mega Man Battle Network 6: Cybeast Falzar",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["BR6E"],
    ask: |memory| {
        let parts = [(0x0200_1b80, 0x64), (0x0200_480c, 4), (0x0203_a9d4, 4)];
        once(memory, &parts)
    },
    read: network_6,
    source: "github.com/dism-exe/bn6f, include/structs, ewram.s and \
             constants/enums/GameAreas.inc",
};

pub(super) const HEARTS: Sheet = Sheet {
    name: "Kingdom Hearts: Chain of Memories",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America],
    codes: &[],
    ask: |memory| once(memory, &[(HEARTS_AT + 8, 4), (HEARTS_AT + 0xf8, 0x80)]),
    read: hearts,
    source: "github.com/Pheenoh/khcom, include/game_state.h and \
             include/player_progression_types.h",
};

/// How much memory each of Isaac's friends takes, and how much of that is asked for.
const ADEPT: u32 = 0x14c;

fn adepts_ask(memory: &Memory, order: u32, units: u32) -> Vec<Part> {
    let mut parts = vec![(0x0200_0040, 1), (0x0200_0250, 4), (order, 8)];
    parts.extend((0..8).map(|own| (units + own * ADEPT, 0x3c)));
    once(memory, &parts)
}

fn adepts(memory: &Memory, order: u32, units: u32) -> Option<Page> {
    // Who is with them, once as bits and once in their order.
    let with = memory.byte(0x0200_0040)?;
    let coins = memory.long(0x0200_0250).filter(|coins| *coins < 1_000_000)?;
    let count = usize::try_from(with.count_ones()).ok().filter(|count| *count > 0)?;
    let order = memory.bytes(order, count)?;
    let mut left = with;
    let mut team = Vec::new();
    for own in order {
        let bit = 1u8.checked_shl((*own).into()).filter(|bit| left & bit != 0)?;
        left ^= bit;
        let at = units + u32::from(*own) * ADEPT;
        let name = memory.bytes(at, 15)?.iter().take_while(|own| **own != 0);
        let name: Option<String> =
            name.map(|own| (0x20..0x7f).contains(own).then_some(char::from(*own))).collect();
        let level = memory.byte(at + 0xf).filter(|level| (1..=99).contains(level))?;
        let health = Stock { now: above_zero(memory, at + 0x38)?, most: memory.word(at + 0x34)? };
        if !(1..2000).contains(&health.most) || health.now > health.most {
            return None;
        }
        let name = name.filter(|name| !name.trim().is_empty())?;
        team.push(Mate { name, level: level.into(), health });
    }
    // Those behind the sixth are at the end of the order and do not fight.
    team.truncate(6);
    Some(Page { gauges: vec![Gauge::count("Coins", coins)], team, ..Page::default() })
}

/// How much memory a unit takes, and how many of them are asked for together.
const UNIT: u32 = 0x48;
const TOGETHER: u32 = 7;

/// The first 35 of the army. The six that are shown are nearly always among them.
fn troop_ask(memory: &Memory, state: u32, units: u32) -> Vec<Part> {
    let mut parts = vec![(state + 8, 10)];
    parts.extend((0..5).map(|own| (units + own * TOGETHER * UNIT, 504)));
    once(memory, &parts)
}

fn troop(
    memory: &Memory,
    state: u32,
    units: u32,
    people: u32,
    names: &[&'static str],
) -> Option<Page> {
    let gold = memory.long(state + 8).filter(|gold| *gold < 1_000_000)?;
    let turn = memory.word(state + 0x10).filter(|turn| *turn < 1000)?;
    if !matches!(memory.byte(state + 0xf)?, 0 | 0x40 | 0x80) {
        return None;
    }
    let mut team = Vec::new();
    for at in (0..5 * TOGETHER).map(|own| units + own * UNIT) {
        let who = memory.long(at)?;
        if who == 0 {
            continue;
        }
        // Everybody has a line in one table on the cartridge, so any other address is no unit.
        let who = who.checked_sub(people).filter(|own| own % 0x34 == 0)? / 0x34;
        let Some(name) = names.get(usize::try_from(who).ok()?).filter(|name| !name.is_empty())
        else {
            continue;
        };
        // Dead, left out of this chapter, or gone for now. A unit on its way is only hidden.
        let away = memory.long(at + 0xc)? & 0x1_000c != 0;
        let level = memory.byte(at + 8)?;
        let health =
            Stock { now: memory.byte(at + 0x13)?.into(), most: memory.byte(at + 0x12)?.into() };
        if !(1..=20).contains(&level) || !(1..=99).contains(&health.most) {
            return None;
        }
        // In the middle of a blow it can be anything for a moment.
        if away || health.now == 0 || health.now > health.most {
            continue;
        }
        if team.len() < 6 {
            team.push(Mate { name: (*name).to_owned(), level: level.into(), health });
        }
    }
    if team.is_empty() {
        return None;
    }
    let mut gauges = vec![Gauge::count("Gold", gold)];
    if turn > 0 {
        gauges.insert(0, Gauge::count("Turn", turn));
    }
    Some(Page { gauges, team, ..Page::default() })
}

/// Everybody who can fight for the player, by their line in the game's own table.
#[rustfmt::skip]
const BLAZING_NAMES: [&str; 55] = [
    "Eliwood", "Hector", "Lyn", "Raven", "Geitz", "Guy", "Karel", "Dorcas", "Bartre", "",
    "Oswin", "Fargus", "Wil", "Rebecca", "Louise", "Lucius", "Serra", "Renault", "Erk", "Nino",
    "Pent", "Canas", "Kent", "Sain", "Lowen", "Marcus", "Priscilla", "Rath", "Florina", "Fiora",
    "Farina", "Heath", "Vaida", "Hawkeye", "Matthew", "Jaffar", "Ninian", "Nils", "Athos",
    "Merlinus", "", "", "", "Wallace", "Lyn", "Wil", "Kent", "Sain", "Florina", "Rath", "Dart",
    "Isadora", "Eleanora", "Legault", "Karla",
];

/// The same for the later game.
#[rustfmt::skip]
const SACRED_NAMES: [&str; 44] = [
    "Eirika", "Seth", "Gilliam", "Franz", "Moulder", "Vanessa", "Ross", "Neimi", "Colm",
    "Garcia", "Innes", "Lute", "Natasha", "Cormag", "Ephraim", "Forde", "Kyle", "Amelia", "Artur",
    "Gerik", "Tethys", "Marisa", "Saleh", "Ewan", "L'Arachel", "Dozla", "", "Rennac", "Duessel",
    "Myrrh", "Knoll", "Joshua", "Syrene", "Tana", "Lyon", "Orson", "Glen", "Selena", "Valter",
    "Riev", "Caellach", "Fado", "Ismaire", "Hayden",
];

/// Two questions for what is too large for one.
fn halved(part: Part) -> Vec<Part> {
    let (at, count) = part;
    if count <= 0x104 { vec![part] } else { vec![(at, 0x104), (at + 0x104, count - 0x104)] }
}

fn wars(memory: &Memory) -> Option<Page> {
    // Four players, from the second place on. The first is nobody's.
    let players = (1..=4).map(|own| 0x0201_ab34 + own * 0x68);
    let kind = |at: u32| memory.byte(at + 0x1b);
    let (mut own, mut others) = (None, 0);
    for at in players {
        match kind(at)? {
            0 => {}
            // With two people on one device nobody's money is shown.
            1 if own.is_some() => return None,
            1 => own = Some(at),
            2 => others += 1,
            _ => return None,
        }
    }
    let own = own.filter(|_| others > 0)?;
    let funds = memory.long(own).filter(|funds| *funds < 1_000_000)?;
    let day = memory.word(0x0300_4420).filter(|day| (1..1000).contains(day))?;
    let units: u32 = memory.bytes(own + 0x36, 25)?.iter().map(|count| u32::from(*count)).sum();
    if units > 50 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Funds", funds),
        Gauge::count("Day", day),
        Gauge::count("Units", units),
        Gauge::count("Properties", memory.byte(own + 0x10)?),
    ];
    Some(Page { gauges, ..Page::default() })
}

fn network_3(memory: &Memory) -> Option<Page> {
    let regular = memory.byte(0x0200_1897)?;
    let health = memory.word(0x0200_18a2)?;
    let (money, frags) = (memory.long(0x0200_18f4)?, memory.word(0x0200_18f8)?);
    let sound = (100..=2000).contains(&health) && health % 10 == 0 && (1..=99).contains(&regular);
    if !sound || money > 999_999 || frags > 9999 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Max HP", health),
        Gauge::count("Zenny", money),
        Gauge::count("BugFrags", frags),
        Gauge::count("Regular memory", regular),
    ];
    Some(Page { gauges, ..Page::default() })
}

fn network_6(memory: &Memory) -> Option<Page> {
    let state = 0x0200_1b80;
    let step = memory.byte(state)?;
    let (health, most) = (memory.word(0x0200_480c)?, memory.word(0x0200_480e)?);
    let (money, frags) = (memory.long(state + 0x5c)?, memory.long(state + 0x60)?);
    let sound = step % 4 == 0 && step < 0x40 && (50..=9999).contains(&most);
    if !sound || health > most || money > 999_999 || frags > 9999 {
        return None;
    }
    let place = match memory.byte(state + 4)? {
        0 => "ACDC Town",
        1 => "Central Town",
        2 => "Cyber Academy",
        3 => "Seaside Town",
        4 => "Green Town",
        5 => "Sky Town",
        6 => "Expo Site",
        0x80 => "Robot Control Comp",
        0x81 => "Aquarium Comp",
        0x82 => "JudgeTree Comp",
        0x83 => "Mr. Weather Comp",
        0x85 => "Pavilion Comp",
        0x88 => "Homepages",
        0x90 => "Central Area",
        0x91 => "Seaside Area",
        0x92 => "Green Area",
        0x93 => "Underground",
        0x94 => "Sky and ACDC Area",
        0x95 => "Undernet",
        _ => "",
    };
    let mut gauges = Vec::new();
    // A battle has its own number, and until it is set there is none to show.
    if step == 0xc {
        let (now, all) = (memory.word(0x0203_a9d4)?, memory.word(0x0203_a9d6)?);
        if all == most && now <= all {
            gauges.push(Gauge::bar("HP", now, all));
        }
    } else {
        gauges.push(Gauge::bar("HP", health, most));
    }
    gauges.push(Gauge::count("Zenny", money));
    gauges.push(Gauge::count("BugFrags", frags));
    Some(Page { place: place.to_owned(), gauges, ..Page::default() })
}

/// What the game knows about Sora and his way.
const HEARTS_AT: u32 = 0x0203_9bb0;

fn hearts(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(HEARTS_AT + own);
    let (health, cards) = (word(0xf8)?, word(0xfa)?);
    let level = memory.byte(HEARTS_AT + 0x108)?;
    let points = memory.long(HEARTS_AT + 0x174)?;
    let sound = (1..=99).contains(&level) && (50..=999).contains(&health);
    // Riku grows in another way, and what he has is not all known.
    let riku = memory.long(HEARTS_AT + 8)? & 0x100 != 0;
    if riku || !sound || !(1..=9999).contains(&cards) || points > 999_999 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Level", level),
        Gauge::count("Max HP", health),
        Gauge::count("Max CP", cards),
        Gauge::count("Moogle Points", points),
    ];
    Some(Page { gauges, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{page, page_of};

    type Puts = Vec<(u32, Vec<u8>)>;

    fn with(puts: &Puts, more: &[(u32, &[u8])]) -> Puts {
        let mut puts = puts.clone();
        puts.extend(more.iter().map(|(at, bytes)| (*at, bytes.to_vec())));
        puts
    }

    #[test]
    fn golden_sun() {
        for (name, code, order, units) in [
            ("Golden Sun (USA, Europe)", "AGSE", 0x0200_0438, 0x0200_0500),
            ("Golden Sun - The Lost Age (Germany)", "AGFD", 0x0200_0458, 0x0200_0520),
        ] {
            let own: Puts = vec![
                (0x0200_0040, vec![0b101]),
                (0x0200_0250, vec![0x39, 0x30, 0, 0]),
                (order, vec![2, 0]),
                (units, b"Ann\0".to_vec()),
                (units + 15, vec![7]),
                (units + 0x34, vec![60, 0, 0, 0, 0xff, 0xff]),
                (units + 2 * 0x14c, b"Bert\0".to_vec()),
                (units + 2 * 0x14c + 15, vec![8]),
                (units + 2 * 0x14c + 0x34, vec![70, 0, 20, 0, 65, 0]),
            ];
            let game = page_of("GBA", name, Some(code), &own).unwrap();
            assert_eq!(game.gauges[0].now, 12_345);
            let team: Vec<_> = game
                .team
                .iter()
                .map(|own| (own.name.as_str(), own.level, own.health.now, own.health.most))
                .collect();
            assert_eq!(team, [("Bert", 8, 65, 70), ("Ann", 7, 0, 60)]);
            // Somebody who is not with them.
            assert_eq!(page("GBA", name, &with(&own, &[(order, &[1])])), None);
        }
    }

    #[test]
    fn fire_emblem() {
        for (name, state, units, people, names) in [
            (
                "Fire Emblem (USA, Australia)",
                0x0202_bbf8,
                0x0202_bd50,
                0x08bd_ce4cu32,
                ["Lyn", "Kent"],
            ),
            (
                "Fire Emblem - The Sacred Stones (USA, Australia)",
                0x0202_bcf0,
                0x0202_be4c,
                0x0880_3d64,
                ["Gilliam", "Lyon"],
            ),
        ] {
            let unit = |who: u32, level: u8, state: u8, most: u8, now: u8| {
                let mut own = (people + (who - 1) * 0x34).to_le_bytes().to_vec();
                own.extend([0, 0, 0, 0, level, 0, 0, 0, state, 0, 0, 0, 0, 0, most, now]);
                own.resize(0x48, 0);
                own
            };
            let second = if names[1] == "Kent" { 0x17 } else { 0x23 };
            let own: Puts = vec![
                (state + 8, vec![0x88, 0x13, 0, 0, 0, 0, 0, 0x80, 4, 0]),
                (units, [unit(3, 5, 3, 22, 17), unit(1, 3, 4, 20, 0)].concat()),
                (units + 9 * 0x48, unit(second, 12, 0, 31, 31)),
            ];
            let game = page("GBA", name, &own).unwrap();
            let numbers: Vec<_> = game.gauges.iter().map(|own| (own.name, own.now)).collect();
            assert_eq!(numbers, [("Turn", 4), ("Gold", 5000)]);
            let team: Vec<_> = game.team.iter().map(|own| own.name.as_str()).collect();
            assert_eq!(team, names);
            assert_eq!((game.team[0].level, game.team[0].health.now), (5, 17));
            // An address that is nobody's, and an army of none.
            assert_eq!(page("GBA", name, &with(&own, &[(units, &[1])])), None);
            assert_eq!(page("GBA", name, &own[..1]), None);
        }
    }

    #[test]
    fn advance_wars() {
        let name = "Advance Wars (USA)";
        let mut player = vec![0; 0x68];
        player[..4].copy_from_slice(&[0x70, 0x17, 0, 0]);
        player[0x10] = 9;
        player[0x1b] = 1;
        player[0x36..0x39].copy_from_slice(&[3, 0, 4]);
        let own: Puts = vec![
            (0x0201_ab9c, player),
            (0x0201_ab34 + 2 * 0x68 + 0x1b, vec![2]),
            (0x0300_4420, vec![12, 0]),
        ];
        let game = page_of("GBA", name, Some("AWRE"), &own).unwrap();
        assert_eq!(game.gauges.iter().map(|own| own.now).collect::<Vec<_>>(), [6000, 12, 7, 9]);
        // Two people with one device.
        let two = with(&own, &[(0x0201_ab34 + 2 * 0x68 + 0x1b, &[1])]);
        assert_eq!(page("GBA", name, &two), None);
    }

    #[test]
    fn mega_man_battle_network() {
        let own: Puts = vec![
            (0x0200_1897, vec![8]),
            (0x0200_18a2, vec![0xf0, 0]),
            (0x0200_18f4, vec![0x10, 0x27, 0, 0, 33, 0]),
        ];
        for name in [
            "Mega Man Battle Network 3 - Blue Version (USA)",
            "Mega Man Battle Network 3 - White Version (Europe)",
        ] {
            let game = page("GBA", name, &own).unwrap();
            let numbers: Vec<_> = game.gauges.iter().map(|own| own.now).collect();
            assert_eq!(numbers, [240, 10_000, 33, 8]);
            assert_eq!(page("GBA", name, &with(&own, &[(0x0200_18a2, &[1])])), None);
        }
        let name = "Mega Man Battle Network 6 - Cybeast Falzar (USA)";
        let own: Puts = vec![
            (0x0200_1b80, vec![4, 0, 0, 0, 3]),
            (0x0200_1bdc, vec![0xe8, 3, 0, 0, 7, 0, 0, 0]),
            (0x0200_480c, vec![80, 0, 100, 0]),
            (0x0203_a9d4, vec![15, 0, 100, 0]),
        ];
        let game = page("GBA", name, &own).unwrap();
        assert_eq!(game.place, "Seaside Town");
        assert_eq!(game.gauges.iter().map(|own| own.now).collect::<Vec<_>>(), [80, 1000, 7]);
        let battle = page("GBA", name, &with(&own, &[(0x0200_1b80, &[12])])).unwrap();
        assert_eq!((battle.gauges[0].name, battle.gauges[0].now), ("HP", 15));
        assert_eq!(page("GBA", name, &with(&own, &[(0x0200_480c, &[101])])), None);
    }

    #[test]
    fn kingdom_hearts() {
        let name = "Kingdom Hearts - Chain of Memories (USA)";
        let at = super::HEARTS_AT;
        let own: Puts = vec![
            (at + 0xf8, vec![95, 0, 0x2c, 1]),
            (at + 0x108, vec![14]),
            (at + 0x174, vec![0xf4, 1, 0, 0]),
        ];
        let game = page("GBA", name, &own).unwrap();
        assert_eq!(game.gauges.iter().map(|own| own.now).collect::<Vec<_>>(), [14, 95, 300, 500]);
        assert_eq!(page("GBA", name, &with(&own, &[(at + 9, &[1])])), None);
        assert_eq!(page("GBA", name, &with(&own, &[(at + 0x108, &[0])])), None);
    }
}

//! The Pokémon games of the Game Boy.

use super::super::super::sheet::Region::{America, Europe};
use super::super::super::{Bus, Gauge, Goal, Mate, Memory, Page, Sheet, Stock};
use super::super::once;
use super::{BOTH, COLOR, some};

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Pokémon Red",
        systems: BOTH,
        titles: &["pokemon red version"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &first_parts(ENGLISH)),
        read: |memory| first(memory, ENGLISH),
        source: "github.com/pret/pokered, ram/wram.asm and pokered.sym",
    },
    Sheet {
        name: "Pokémon Blue",
        systems: BOTH,
        titles: &["pokemon blue version"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &first_parts(ENGLISH)),
        read: |memory| first(memory, ENGLISH),
        source: "github.com/pret/pokered, ram/wram.asm and pokeblue.sym",
    },
    Sheet {
        name: "Pokémon Yellow",
        systems: BOTH,
        titles: &[
            "pokemon yellow version",
            "pokemon yellow version special pikachu edition",
            "pokemon yellow special pikachu edition",
        ],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &first_parts(YELLOW)),
        read: |memory| first(memory, YELLOW),
        source: "github.com/pret/pokeyellow, ram/wram.asm and pokeyellow.sym",
    },
    foreign("Pokémon Version Rouge", "github.com/einstein95/pokered-fr, ram/wram.asm"),
    foreign("Pokémon Version Bleue", "github.com/einstein95/pokered-fr, ram/wram.asm"),
    foreign("Pokémon Rote Edition", "github.com/einstein95/pokered-de, ram/wram.asm"),
    foreign("Pokémon Blaue Edition", "github.com/einstein95/pokered-de, ram/wram.asm"),
    foreign("Pokémon Edición Roja", "github.com/einstein95/pokered-es, ram/wram.asm"),
    foreign("Pokémon Edición Azul", "github.com/einstein95/pokered-es, ram/wram.asm"),
    foreign("Pokémon Versione Rossa", "github.com/alechieffi/pokered-it, ram/wram.asm"),
    foreign("Pokémon Versione Blu", "github.com/alechieffi/pokered-it, ram/wram.asm"),
    Sheet {
        name: "Pokémon Gold",
        systems: COLOR,
        titles: &["pokemon gold version"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &GOLD.parts()),
        read: |memory| second(memory, &GOLD),
        source: "github.com/pret/pokegold, ram/wram.asm, pokegold.sym and data/maps/maps.asm",
    },
    Sheet {
        name: "Pokémon Silver",
        systems: COLOR,
        titles: &["pokemon silver version"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &GOLD.parts()),
        read: |memory| second(memory, &GOLD),
        source: "github.com/pret/pokegold, ram/wram.asm, pokesilver.sym and data/maps/maps.asm",
    },
    Sheet {
        name: "Pokémon Crystal",
        systems: COLOR,
        titles: &["pokemon crystal version"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &CRYSTAL.parts()),
        read: |memory| second(memory, &CRYSTAL),
        source: "github.com/pret/pokecrystal, ram/wram.asm, pokecrystal.sym and pokecrystal11.sym",
    },
    Sheet {
        name: "Pokémon Trading Card Game",
        systems: COLOR,
        titles: &["pokemon tcg", "pokemon card gb"],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, CARDS),
        read: cards,
        source: "github.com/pret/poketcg, src/wram.asm, src/sram.asm and poketcg.sym",
    },
    Sheet {
        name: "Pokémon Pinball",
        systems: COLOR,
        titles: &[],
        bus: Bus::GameBoy,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, PINBALL),
        read: pinball,
        source: "github.com/pret/pokepinball, wram.asm and pokepinball.sym",
    },
];

/// Red and Blue in the other languages of Europe, which all keep things at the same places.
const fn foreign(name: &'static str, source: &'static str) -> Sheet {
    Sheet {
        name,
        systems: BOTH,
        titles: &[],
        bus: Bus::GameBoy,
        regions: &[Europe],
        codes: &[],
        ask: |memory| once(memory, &first_parts(FOREIGN)),
        read: |memory| first(memory, FOREIGN),
        source,
    }
}

/// Which letters a game has. Most are the same in all of them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Letters {
    First,
    /// The first games in French, German, Italian and Spanish.
    Foreign,
    Second,
}

/// The end of a name.
const END: u8 = 0x50;

/// A name in the letters of these games.
fn name(bytes: &[u8], letters: Letters) -> Option<String> {
    let end = bytes.iter().position(|byte| *byte == END)?;
    let mut name = String::new();
    for byte in &bytes[..end] {
        match byte {
            0x7f => name.push(' '),
            0x80..=0x99 => name.push(char::from(b'A' + (byte - 0x80))),
            0x9a => name.push('('),
            0x9b => name.push(')'),
            0x9c => name.push(':'),
            0x9d => name.push(';'),
            0x9e => name.push('['),
            0x9f => name.push(']'),
            0xa0..=0xb9 => name.push(char::from(b'a' + (byte - 0xa0))),
            0xba if letters == Letters::First => name.push('é'),
            0xbb..=0xbf if letters == Letters::First => {
                name.push('\'');
                name.push(char::from(b"dlstv"[usize::from(byte - 0xbb)]));
            }
            0xba..=0xbd | 0xc0..=0xc5 if letters == Letters::Foreign => {
                let own = ['à', 'è', 'é', 'ù', '·', '·', 'Ä', 'Ö', 'Ü', 'ä', 'ö', 'ü'];
                name.push(own[usize::from(byte - 0xba)]);
            }
            0xea if letters == Letters::Second => name.push('é'),
            0xe0 => name.push('\''),
            0xe1 => name.push_str("PK"),
            0xe2 => name.push_str("MN"),
            0xe3 => name.push('-'),
            0xe6 => name.push('?'),
            0xe7 => name.push('!'),
            0xe8 | 0xf2 => name.push('.'),
            0xe9 if letters == Letters::Second => name.push('&'),
            0xef => name.push('♂'),
            0xf1 => name.push('×'),
            0xf3 => name.push('/'),
            0xf4 => name.push(','),
            0xf5 => name.push('♀'),
            0xf6..=0xff => name.push(char::from(b'0' + (byte - 0xf6))),
            _ => name.push('·'),
        }
    }
    Some(name)
}

/// How many of these are marked, one bit each.
fn marked(memory: &Memory, at: u32, count: usize) -> Option<u32> {
    Some(memory.bytes(at, count)?.iter().map(|byte| byte.count_ones()).sum())
}

/// Where the team is, and how one of it is laid out.
struct Team {
    count: u32,
    first: u32,
    size: u32,
    level: u32,
    health: u32,
    most: u32,
    names: u32,
    letters: Letters,
}

/// What an egg is called in the list of kinds.
const EGG: u8 = 0xfd;

fn team(memory: &Memory, team: &Team) -> Option<Vec<Mate>> {
    let count = u32::from(memory.byte(team.count)?);
    // The list of kinds always ends like this, also when it is empty.
    if count > 6 || memory.byte(team.count + 1 + count)? != 0xff {
        return None;
    }
    let mate = |own: u32| {
        if team.letters == Letters::Second && memory.byte(team.count + 1 + own)? == EGG {
            return Some(Mate { name: "Egg".to_owned(), level: 0, health: Stock::default() });
        }
        let at = team.first + own * team.size;
        let level = u16::from(memory.byte(at + team.level)?);
        let number = |at: u32| memory.large_first(at, 2).and_then(|own| u16::try_from(own).ok());
        let health = Stock { now: number(at + team.health)?, most: number(at + team.most)? };
        let name = name(memory.bytes(team.names + own * 11, 11)?, team.letters)?;
        let sound = (1..=100).contains(&level)
            && (1..=999).contains(&health.most)
            && health.now <= health.most;
        sound.then_some(Mate { name, level, health })
    };
    (0..count).map(mate).collect()
}

/// Where the name of the player is in the first games. Everything else follows from there.
const ENGLISH: u32 = 0xd158;
const YELLOW: u32 = 0xd157;
const FOREIGN: u32 = 0xd15d;

fn first_parts(own: u32) -> [(u32, usize); 5] {
    [(own, 0x11b), (own + 0x15d, 0x68), (own + 0x1ef, 3), (own + 0x1fe, 9), (own + 0x44c, 2)]
}

const BADGES: [&str; 16] = [
    "Zephyr", "Hive", "Plain", "Fog", "Mineral", "Storm", "Glacier", "Rising", "Boulder",
    "Cascade", "Thunder", "Rainbow", "Soul", "Marsh", "Volcano", "Earth",
];

fn badges(names: &[&'static str], own: u8) -> Vec<Goal> {
    let goal = |(bit, name): (usize, &&'static str)| Goal { name, done: own >> bit & 1 != 0 };
    names.iter().take(8).enumerate().map(goal).collect()
}

fn first(memory: &Memory, own: u32) -> Option<Page> {
    let letters = if own == FOREIGN { Letters::Foreign } else { Letters::First };
    name(memory.bytes(own, 11)?, letters).filter(|name| !name.is_empty())?;
    let team = team(
        memory,
        &Team {
            count: own + 0xb,
            first: own + 0x13,
            size: 0x2c,
            level: 0x21,
            health: 1,
            most: 0x22,
            names: own + 0x15d,
            letters,
        },
    )?;
    let (caught, seen) = (marked(memory, own + 0x19f, 19)?, marked(memory, own + 0x1b2, 19)?);
    if caught > 151 || seen > 151 {
        return None;
    }
    let mut gauges = vec![
        Gauge::count("Money", memory.decimal(own + 0x1ef, 3)?),
        Gauge::of("Caught", caught, 151u32),
        Gauge::of("Seen", seen, 151u32),
    ];
    some(&mut gauges, "Coins", memory.decimal(own + 0x44c, 2)?);
    // The other languages have names of their own for the places.
    let place = if own == FOREIGN { "" } else { kanto(memory.byte(own + 0x206)?) };
    Some(Page {
        place: place.to_owned(),
        gauges,
        team,
        goals: badges(&BADGES[8..], memory.byte(own + 0x1fe)?),
        ..Page::default()
    })
}

/// The places outside of the first games, by the number of the map.
const OUTSIDE: [&str; 37] = [
    "Pallet Town",
    "Viridian City",
    "Pewter City",
    "Cerulean City",
    "Lavender Town",
    "Vermilion City",
    "Celadon City",
    "Fuchsia City",
    "Cinnabar Island",
    "Indigo Plateau",
    "Saffron City",
    "",
    "Route 1",
    "Route 2",
    "Route 3",
    "Route 4",
    "Route 5",
    "Route 6",
    "Route 7",
    "Route 8",
    "Route 9",
    "Route 10",
    "Route 11",
    "Route 12",
    "Route 13",
    "Route 14",
    "Route 15",
    "Route 16",
    "Route 17",
    "Route 18",
    "Route 19",
    "Route 20",
    "Route 21",
    "Route 22",
    "Route 23",
    "Route 24",
    "Route 25",
];

/// Those inside, each with the first number that is no longer it.
const INSIDE: [(u8, &str); 60] = [
    (0x29, "Pallet Town"),
    (0x2e, "Viridian City"),
    (0x33, "Route 2"),
    (0x34, "Viridian Forest"),
    (0x3b, "Pewter City"),
    (0x3e, "Mt. Moon"),
    (0x44, "Cerulean City"),
    (0x45, "Route 4"),
    (0x46, "Cerulean City"),
    (0x49, "Route 5"),
    (0x4c, "Route 6"),
    (0x4f, "Route 7"),
    (0x51, "Route 8"),
    (0x53, "Rock Tunnel"),
    (0x54, "Power Plant"),
    (0x57, "Route 11"),
    (0x58, "Route 12"),
    (0x59, "Sea Cottage"),
    (0x5f, "Vermilion City"),
    (0x69, "S.S. Anne"),
    (0x6d, "Victory Road"),
    (0x77, "Pokémon League"),
    (0x78, "Underground Path"),
    (0x79, "Pokémon League"),
    (0x7a, "Underground Path"),
    (0x8d, "Celadon City"),
    (0x8e, "Lavender Town"),
    (0x95, "Pokémon Tower"),
    (0x98, "Lavender Town"),
    (0x9c, "Fuchsia City"),
    (0x9d, "Safari Zone"),
    (0x9f, "Fuchsia City"),
    (0xa3, "Seafoam Islands"),
    (0xa4, "Vermilion City"),
    (0xa5, "Fuchsia City"),
    (0xa6, "Pokémon Mansion"),
    (0xae, "Cinnabar Island"),
    (0xaf, "Indigo Plateau"),
    (0xb8, "Saffron City"),
    (0xba, "Route 15"),
    (0xbd, "Route 16"),
    (0xbe, "Route 12"),
    (0xc0, "Route 18"),
    (0xc1, "Seafoam Islands"),
    (0xc2, "Route 22"),
    (0xc3, "Victory Road"),
    (0xc4, "Route 12"),
    (0xc5, "Vermilion City"),
    (0xc6, "Diglett's Cave"),
    (0xc7, "Victory Road"),
    (0xcf, "Rocket Hideout"),
    (0xd6, "Silph Co."),
    (0xd9, "Pokémon Mansion"),
    (0xe2, "Safari Zone"),
    (0xe5, "Cerulean Cave"),
    (0xe6, "Lavender Town"),
    (0xe7, "Cerulean City"),
    (0xe9, "Rock Tunnel"),
    (0xed, "Silph Co."),
    (0xf8, "Pokémon League"),
];

fn kanto(map: u8) -> &'static str {
    let inside = || INSIDE.iter().find(|(end, _)| map < *end).map(|(_, name)| *name);
    OUTSIDE.get(usize::from(map)).copied().or_else(inside).unwrap_or_default()
}

/// The second games keep the same things in the same order, at other places.
struct Second {
    name: u32,
    money: u32,
    map: u32,
    names: u32,
    /// Where Crystal has the number of the place. The others only have that of the map.
    place: Option<u32>,
}

const GOLD: Second =
    Second { name: 0xd1a3, money: 0xd573, map: 0xda00, names: 0xdb8c, place: None };
const CRYSTAL: Second =
    Second { name: 0xd47d, money: 0xd84e, map: 0xdcb5, names: 0xde41, place: Some(0xc2d9) };

impl Second {
    fn parts(&self) -> [(u32, usize); 5] {
        [
            (self.name, 11),
            (self.money, 11),
            (self.map, 0x14a),
            (self.names, 0x98),
            // Something that is there already stands in for a place that isn't.
            (self.place.unwrap_or(self.name), 1),
        ]
    }
}

fn second(memory: &Memory, own: &Second) -> Option<Page> {
    name(memory.bytes(own.name, 11)?, Letters::Second).filter(|name| !name.is_empty())?;
    let team = team(
        memory,
        &Team {
            count: own.map + 0x22,
            first: own.map + 0x2a,
            size: 0x30,
            level: 0x1f,
            health: 0x22,
            most: 0x24,
            names: own.names,
            letters: Letters::Second,
        },
    )?;
    let money = memory.large_first(own.money, 3)?;
    let coins = memory.large_first(own.money + 7, 2)?;
    let (caught, seen) =
        (marked(memory, own.names + 0x58, 32)?, marked(memory, own.names + 0x78, 32)?);
    if money > 999_999 || coins > 9999 || caught > 251 || seen > 251 {
        return None;
    }
    let place = match own.place {
        Some(place) => usize::from(memory.byte(place)?),
        None => {
            let (group, map) = (memory.byte(own.map)?, memory.byte(own.map + 1)?);
            let line = GROUPS.get(usize::from(group.checked_sub(1)?))?;
            let place = usize::from(*line.get(usize::from(map.checked_sub(1)?))?);
            // The list below is that of Crystal, which has one place more.
            place + usize::from(place >= TOWER)
        }
    };
    let mut gauges = vec![
        Gauge::count("Money", money),
        Gauge::of("Caught", caught, 251u32),
        Gauge::of("Seen", seen, 251u32),
    ];
    some(&mut gauges, "Coins", coins);
    let (johto, kanto) = (memory.byte(own.money + 9)?, memory.byte(own.money + 10)?);
    let mut goals = badges(&BADGES, johto);
    if johto == 0xff || kanto != 0 {
        goals.extend(badges(&BADGES[8..], kanto));
    }
    let place = PLACES.get(place).copied().unwrap_or_default().to_owned();
    Some(Page { place, gauges, team, goals, ..Page::default() })
}

/// The Battle Tower, which only Crystal has.
const TOWER: usize = 29;

/// The places of Johto and Kanto, as the map in the Pokégear has them.
const PLACES: [&str; 96] = [
    "",
    "New Bark Town",
    "Route 29",
    "Cherrygrove City",
    "Route 30",
    "Route 31",
    "Violet City",
    "Sprout Tower",
    "Route 32",
    "Ruins of Alph",
    "Union Cave",
    "Route 33",
    "Azalea Town",
    "Slowpoke Well",
    "Ilex Forest",
    "Route 34",
    "Goldenrod City",
    "Radio Tower",
    "Route 35",
    "National Park",
    "Route 36",
    "Route 37",
    "Ecruteak City",
    "Tin Tower",
    "Burned Tower",
    "Route 38",
    "Route 39",
    "Olivine City",
    "Lighthouse",
    "Battle Tower",
    "Route 40",
    "Whirl Islands",
    "Route 41",
    "Cianwood City",
    "Route 42",
    "Mt. Mortar",
    "Mahogany Town",
    "Route 43",
    "Lake of Rage",
    "Route 44",
    "Ice Path",
    "Blackthorn City",
    "Dragon's Den",
    "Route 45",
    "Dark Cave",
    "Route 46",
    "Silver Cave",
    "Pallet Town",
    "Route 1",
    "Viridian City",
    "Route 2",
    "Pewter City",
    "Route 3",
    "Mt. Moon",
    "Route 4",
    "Cerulean City",
    "Route 24",
    "Route 25",
    "Route 5",
    "Underground Path",
    "Route 6",
    "Vermilion City",
    "Diglett's Cave",
    "Route 7",
    "Route 8",
    "Route 9",
    "Rock Tunnel",
    "Route 10",
    "Power Plant",
    "Lavender Town",
    "Lavender Radio Tower",
    "Celadon City",
    "Saffron City",
    "Route 11",
    "Route 12",
    "Route 13",
    "Route 14",
    "Route 15",
    "Route 16",
    "Route 17",
    "Route 18",
    "Fuchsia City",
    "Route 19",
    "Route 20",
    "Seafoam Islands",
    "Cinnabar Island",
    "Route 21",
    "Route 22",
    "Victory Road",
    "Route 23",
    "Indigo Plateau",
    "Route 26",
    "Route 27",
    "Tohjo Falls",
    "Route 28",
    "Fast Ship",
];

/// The place of each map of Gold and Silver, by its group.
#[rustfmt::skip]
const GROUPS: [&[u8]; 26] = [
    &[27, 27, 27, 27, 27, 27, 27, 27, 25, 26, 26, 25, 26, 27], // Olivine
    &[35, 35, 35, 33, 33, 38, 35], // Mahogany
    &[7, 7, 7, 23, 23, 23, 23, 23, 23, 23, 23, 23, 24, 24, 19, 19, 17, 17, 17, 17, 17, 9, 9, 9, 9, 9, 9, 9, 10, 10, 10, 13, 13, 28, 28, 28, 28, 28, 28, 35, 35, 35, 35, 14, 16, 16, 16, 16, 34, 34, 34, 34, 39, 39, 39, 39, 39, 30, 30, 30, 30, 30, 30, 30, 30, 45, 45, 45, 45, 43, 43, 41, 41, 92, 61, 52, 58, 65, 65, 80, 80, 87], // Dungeons
    &[22, 22, 22, 22, 22, 22, 22, 22, 22], // Ecruteak
    &[40, 40, 40, 40, 40, 40, 40, 42, 44, 40], // Blackthorn
    &[84, 84, 81, 83, 81, 82, 85, 84], // Cinnabar
    &[54, 54, 54, 54, 54, 54, 54, 66, 66, 67, 56, 53, 64, 66, 55, 56, 54], // Cerulean
    &[12, 12, 12, 12, 12, 11, 12], // Azalea
    &[37, 37, 36, 36, 36, 37], // LakeOfRage
    &[8, 18, 20, 21, 6, 6, 6, 6, 6, 6, 6, 8, 8, 18, 18, 20, 20], // Violet
    &[15, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 15, 15, 15], // Goldenrod
    &[59, 72, 60, 60, 60, 60, 60, 60, 60, 60, 60, 59, 59], // Vermilion
    &[47, 46, 46, 46, 46, 46], // Pallet
    &[51, 50, 50, 50, 50, 50, 50, 50], // Pewter
    &[27, 60, 94, 94, 94, 94, 94, 27, 60, 52, 52, 23], // FastShip
    &[88, 89, 89, 89, 89, 89, 89, 89], // Indigo
    &[74, 75, 76, 79, 80, 80, 80, 80, 80, 80, 80, 80, 76], // Fuchsia
    &[63, 73, 66, 68, 68, 68, 68, 68, 68, 68, 68, 69, 63, 73], // Lavender
    &[93, 45, 45, 93], // Silver
    &[0, 0, 0, 0], // CableClub
    &[62, 77, 78, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 77, 77, 62, 78], // Celadon
    &[29, 31, 32, 32, 32, 32, 32, 32, 32], // Cianwood
    &[49, 86, 48, 48, 48, 48, 48, 48, 48, 48, 49, 49, 90], // Viridian
    &[90, 91, 2, 1, 1, 1, 1, 1, 1, 90, 90, 91, 2], // NewBark
    &[57, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 57, 57, 57], // Saffron
    &[4, 5, 3, 3, 3, 3, 3, 3, 4, 4, 5], // Cherrygrove
];

const CARDS: &[(u32, usize)] =
    &[(0xa100, 256), (0xc2ec, 4), (0xc3ec, 4), (0xcac4, 1), (0xd0b5, 1), (0xd32f, 1), (0xd3d2, 1)];

/// The places of the island, each with the first number of a room that is no longer in it.
const CLUBS: [(u8, &str); 13] = [
    (0x01, "The island"),
    (0x03, "Mason Laboratory"),
    (0x04, "Ishihara's house"),
    (0x07, "Fighting Club"),
    (0x0a, "Rock Club"),
    (0x0d, "Water Club"),
    (0x10, "Lightning Club"),
    (0x13, "Grass Club"),
    (0x16, "Psychic Club"),
    (0x19, "Science Club"),
    (0x1c, "Fire Club"),
    (0x1f, "Challenge Hall"),
    (0x22, "Pokémon Dome"),
];

const MEDALS: [&str; 8] =
    ["Fighting", "Rock", "Psychic", "Lightning", "Water", "Fire", "Science", "Grass"];

fn cards(memory: &Memory) -> Option<Page> {
    // The clock runs while somebody plays, and rests on the title.
    if memory.byte(0xcac4)? != 1 {
        return None;
    }
    // Cards that were never owned have the highest bit. It is so for all of them in a new game.
    let list = memory.bytes(0xa100, 256)?;
    let owned = list.iter().filter(|card| **card < 0x80).count();
    // Some numbers belong to no card, and are never owned.
    if owned == 0 || list[0] < 0x80 || list[255] < 0x80 {
        return None;
    }
    let mut gauges = Vec::new();
    let place = match memory.byte(0xd0b5)? {
        0 => {
            let map = memory.byte(0xd32f)?;
            CLUBS.iter().find(|(end, _)| map < *end)?.1
        }
        1 | 5 => {
            // One bit for each prize that isn't taken yet.
            let left = |at: u32| memory.byte(at).map(|prizes| prizes.count_ones());
            let (own, other) = (left(0xc2ec)?, left(0xc3ec)?);
            let hand = memory.byte(0xc2ee)?;
            let play = memory.byte(0xc2ef)?;
            if own > 6 || other > 6 || hand > 60 || play > 6 {
                return None;
            }
            gauges.push(Gauge::count("Your prizes left", own));
            gauges.push(Gauge::count("Their prizes left", other));
            gauges.push(Gauge::count("Cards in hand", hand));
            "Duel"
        }
        _ => return None,
    };
    gauges.push(Gauge::count("Cards collected", u32::try_from(owned).ok()?));
    let goals = badges(&MEDALS, memory.byte(0xd3d2)?);
    Some(Page { place: place.to_owned(), gauges, goals, ..Page::default() })
}

const PINBALL: &[(u32, usize)] = &[
    (0xd460, 1),
    (0xd46a, 6),
    (0xd482, 1),
    (0xd49d, 2),
    (0xd4ac, 1),
    (0xd54a, 1),
    (0xd616, 1),
    (0xd8f1, 1),
];

/// Where a ball can be on the two tables.
const TABLE: [&str; 18] = [
    "Pallet Town",
    "Viridian City",
    "Viridian Forest",
    "Pewter City",
    "Mt. Moon",
    "Cerulean City",
    "Vermilion Seaside",
    "Vermilion Streets",
    "Rock Mountain",
    "Lavender Town",
    "Celadon City",
    "Cycling Road",
    "Fuchsia City",
    "Safari Zone",
    "Saffron City",
    "Seafoam Islands",
    "Cinnabar Island",
    "Indigo Plateau",
];

fn pinball(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    // On a table, and with a ball left.
    if at(0xd8f1)? != 4 || at(0xd616)? != 0 {
        return None;
    }
    let (ball, balls) = (at(0xd49d)?, at(0xd49e)?);
    if !(1..=9).contains(&balls) || !(1..=balls).contains(&ball) {
        return None;
    }
    let place = match at(0xd4ac)? {
        0 | 1 | 4 | 5 => TABLE.get(usize::from(at(0xd54a)?)).copied()?,
        6 | 7 => "Gengar",
        8 | 9 => "Mewtwo",
        10 | 11 => "Meowth",
        12 | 13 => "Diglett",
        14 | 15 => "Seel",
        _ => return None,
    };
    let mut gauges = vec![Gauge::of("Ball", ball, balls)];
    // Twelve digits, and a page holds nine of them.
    let (high, low) = (memory.decimal_back(0xd46e, 2)?, memory.decimal_back(0xd46a, 4)?);
    gauges.push(if high < 10 {
        Gauge::count("Score", high * 100_000_000 + low)
    } else {
        Gauge::count("Score in millions", high * 100 + low / 1_000_000)
    });
    gauges.push(Gauge::count("Caught in this game", at(0xd460)?));
    Some(Page { place: place.to_owned(), gauges, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;

    /// Letters of these games, with the end of the name.
    fn letters(name: &str) -> Vec<u8> {
        let letter = |c: char| if c == ' ' { 0x7f } else { c as u8 - b'A' + 0x80 };
        name.chars().map(letter).chain([0x50]).collect()
    }

    /// A game that never was, with two in the team.
    fn first(own: u32, more: &[(u32, &[u8])]) -> Vec<(u32, Vec<u8>)> {
        let mut puts: Vec<(u32, Vec<u8>)> = vec![
            (0xd158, letters("COSTIS")),
            (0xd163, vec![2, 1, 2, 0xff]),
            (0xd16b + 1, vec![0, 20]),
            (0xd16b + 0x21, vec![12, 0, 35]),
            (0xd197 + 1, vec![1, 4]),
            (0xd197 + 0x21, vec![70, 1, 4]),
            (0xd2b5, letters("PIP")),
            (0xd2b5 + 11, letters("BIG ONE")),
            (0xd2f7, vec![0b111]),
            (0xd30a, vec![0xff, 1]),
            (0xd347, vec![0x01, 0x23, 0x45]),
            (0xd356, vec![0b101]),
            (0xd35e, vec![0x36]),
            (0xd5a4, vec![0x01, 0x20]),
        ];
        puts.extend(more.iter().map(|(at, bytes)| (*at, bytes.to_vec())));
        puts.into_iter().map(|(at, bytes)| (at - 0xd158 + own, bytes)).collect()
    }

    #[test]
    fn red_blue_and_yellow() {
        for (name, own) in [
            ("Pokemon - Red Version (USA, Europe) (SGB Enhanced)", 0xd158),
            ("Pokemon - Blue Version (USA, Europe) (SGB Enhanced)", 0xd158),
            ("Pokemon - Yellow Version - Special Pikachu Edition (USA, Europe)", 0xd157),
            ("Pokemon - Version Rouge (France) (SGB Enhanced)", 0xd15d),
            ("Pokemon - Version Bleue (France) (SGB Enhanced)", 0xd15d),
            ("Pokemon - Rote Edition (Germany) (SGB Enhanced)", 0xd15d),
            ("Pokemon - Blaue Edition (Germany) (SGB Enhanced)", 0xd15d),
            ("Pokemon - Edicion Roja (Spain) (SGB Enhanced)", 0xd15d),
            ("Pokemon - Edicion Azul (Spain) (SGB Enhanced)", 0xd15d),
            ("Pokemon - Versione Rossa (Italy) (SGB Enhanced)", 0xd15d),
            ("Pokemon - Versione Blu (Italy) (SGB Enhanced)", 0xd15d),
        ] {
            let page = |more: &[(u32, &[u8])]| page("GB", name, &first(own, more));
            let red = page(&[]).unwrap();
            assert_eq!(red.place, if own == 0xd15d { "" } else { "Pewter City" });
            assert_eq!((red.team[0].name.as_str(), red.team[0].level), ("PIP", 12));
            assert_eq!((red.team[1].name.as_str(), red.team[1].health.now), ("BIG ONE", 260));
            let numbers: Vec<_> = red.gauges.iter().map(|gauge| gauge.now).collect();
            assert_eq!(numbers, [12_345, 3, 9, 120]);
            let badges: Vec<_> =
                red.goals.iter().filter(|goal| goal.done).map(|goal| goal.name).collect();
            assert_eq!(badges, ["Boulder", "Thunder"]);
            // More health than there can be, a team without its end, and nobody with a name.
            assert_eq!(page(&[(0xd16c, &[0, 99])]), None);
            assert_eq!(page(&[(0xd166, &[3])]), None);
            assert_eq!(page(&[(0xd158, &[0x50])]), None);
        }
    }

    fn second(at: [u32; 4], more: &[(u32, Vec<u8>)]) -> Vec<(u32, Vec<u8>)> {
        let [name, money, map, names] = at;
        let mut puts = vec![
            (name, letters("COSTIS")),
            (money, vec![1, 0, 0]),
            (money + 7, vec![0, 50]),
            (money + 9, vec![0b11, 0]),
            // The town of the beginning.
            (map, vec![24, 4]),
            (map + 0x22, vec![2, 1, 0xfd, 0xff]),
            (map + 0x2a + 0x1f, vec![9]),
            (map + 0x2a + 0x22, vec![0, 11, 0, 30]),
            (names, letters("LEAF")),
            (names + 0x58, vec![1]),
            (names + 0x78, vec![3]),
        ];
        puts.extend_from_slice(more);
        puts
    }

    #[test]
    fn gold_silver_and_crystal() {
        let gold = [0xd1a3, 0xd573, 0xda00, 0xdb8c];
        let crystal = [0xd47d, 0xd84e, 0xdcb5, 0xde41];
        for (name, at) in [
            ("Pokemon - Gold Version (USA, Europe) (SGB Enhanced) (GB Compatible)", gold),
            ("Pokemon - Silver Version (USA, Europe) (SGB Enhanced) (GB Compatible)", gold),
            ("Pokemon - Crystal Version (USA, Europe) (Rev 1)", crystal),
        ] {
            let more = if at == crystal { vec![(0xc2d9, vec![1])] } else { vec![] };
            let page = |more: &[(u32, Vec<u8>)]| page("GBC", name, &second(at, more));
            let own = page(&more).unwrap();
            assert_eq!(own.place, "New Bark Town");
            assert_eq!((own.team[0].name.as_str(), own.team[0].level), ("LEAF", 9));
            assert_eq!((own.team[0].health.now, own.team[0].health.most), (11, 30));
            assert_eq!(own.team[1].name, "Egg");
            let numbers: Vec<_> = own.gauges.iter().map(|gauge| gauge.now).collect();
            assert_eq!(numbers, [65_536, 1, 2, 50]);
            assert_eq!(own.goals.len(), 8);
            assert!(own.goals[1].done && !own.goals[2].done);
            let far = page(&[(at[1] + 9, vec![0xff, 1])]).unwrap();
            assert_eq!((far.goals.len(), far.goals[8].name), (16, "Boulder"));
            assert_eq!(page(&[(at[2] + 0x22, vec![7])]), None);
            assert_eq!(page(&[(at[1], vec![0xff])]), None);
        }
    }

    #[test]
    fn both_lists_of_places_fit_together() {
        let last = super::GROUPS.iter().flat_map(|group| group.iter()).max();
        assert_eq!(last.map(|last| usize::from(*last)), Some(super::PLACES.len() - 2));
        assert_eq!(super::PLACES[super::TOWER], "Battle Tower");
    }

    #[test]
    fn trading_card_game() {
        let mut cards = vec![0x80; 256];
        cards[8..11].copy_from_slice(&[4, 0, 1]);
        let name = "Pokemon Trading Card Game (USA, Australia) (SGB Enhanced) (GB Compatible)";
        let page = |more: &[(u32, Vec<u8>)]| {
            let mut puts = vec![
                (0xa100, cards.clone()),
                (0xc2ec, vec![0b1111, 0, 7, 2]),
                (0xc3ec, vec![0b11]),
                (0xcac4, vec![1]),
                (0xd32f, vec![8]),
                (0xd3d2, vec![0b10]),
            ];
            puts.extend_from_slice(more);
            page("GBC", name, &puts)
        };
        let club = page(&[]).unwrap();
        assert_eq!((club.place.as_str(), club.gauges[0].now), ("Rock Club", 3));
        assert!(club.goals[1].done && !club.goals[0].done);
        let duel = page(&[(0xd0b5, vec![1])]).unwrap();
        let numbers: Vec<_> = duel.gauges.iter().map(|gauge| gauge.now).collect();
        assert_eq!((duel.place.as_str(), numbers), ("Duel", vec![4, 2, 7, 3]));
        // The end of the game, and the title.
        assert_eq!(page(&[(0xd0b5, vec![4])]), None);
        assert_eq!(page(&[(0xcac4, vec![0])]), None);
    }

    #[test]
    fn pinball() {
        let name = "Pokemon Pinball (USA, Australia) (Rumble Version)";
        let page = |more: &[(u32, Vec<u8>)]| {
            let mut puts = vec![
                (0xd460, vec![2]),
                (0xd46a, vec![0x00, 0x50, 0x34, 0x12, 0, 0]),
                (0xd49d, vec![2, 3]),
                (0xd4ac, vec![5]),
                (0xd54a, vec![4]),
                (0xd8f1, vec![4]),
            ];
            puts.extend_from_slice(more);
            page("GBC", name, &puts)
        };
        let table = page(&[]).unwrap();
        assert_eq!((table.place.as_str(), table.gauges[1].now), ("Mt. Moon", 12_345_000));
        assert_eq!((table.gauges[0].now, table.gauges[0].most), (2, 3));
        let rich = page(&[(0xd46d, vec![0x12, 0x50, 0x01])]).unwrap();
        assert_eq!((rich.gauges[1].name, rich.gauges[1].now), ("Score in millions", 15_012));
        assert_eq!(page(&[(0xd8f1, vec![3])]), None);
        assert_eq!(page(&[(0xd616, vec![1])]), None);
    }
}

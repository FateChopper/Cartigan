//! PlayStation. The memory is at `80000000`, smaller half of a number first.
//!
//! The name of a file rarely has the number of the disc, so the region tells the editions apart.
//! Where one region had more than one state, a sheet looks at every place that it could be.

use std::ops::RangeInclusive;

use super::super::sheet::Region::{America, Europe, Japan};
use super::super::{Bus, Chart, Gauge, Goal, Mate, Memory, Page, Part, Sheet, Stock};
use super::n64::listed;
use super::once;

const PS1: &[&str] = &["PS1"];

/// What most sheets here have in common.
const PLAIN: Sheet = Sheet {
    name: "",
    systems: PS1,
    titles: &[],
    bus: Bus::Station,
    regions: &[America],
    codes: &[],
    ask: |_| Vec::new(),
    read: |_| None,
    source: "",
};

pub(super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: NIGHT_NAME,
        titles: NIGHT_TITLES,
        ask: |memory| night_ask(memory, &[NIGHT]),
        read: |memory| night(memory, &[NIGHT]),
        source: NIGHT_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: NIGHT_NAME,
        titles: NIGHT_TITLES,
        regions: &[Europe],
        ask: |memory| night_ask(memory, &[LATE_NIGHT]),
        read: |memory| night(memory, &[LATE_NIGHT]),
        source: NIGHT_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: NIGHT_NAME,
        titles: NIGHT_TITLES,
        regions: &[Japan],
        // The first two states are like the American one, the third is like the European one.
        ask: |memory| night_ask(memory, &[NIGHT, LATE_NIGHT]),
        read: |memory| night(memory, &[NIGHT, LATE_NIGHT]),
        source: NIGHT_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Final Fantasy VII",
        titles: SEVEN_TITLES,
        ask: |memory| once(memory, &[&seven_save(SEVEN)[..], &seven_fight()].concat()),
        read: |memory| seven(memory, SEVEN, true),
        source: SEVEN_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Final Fantasy VII",
        titles: SEVEN_TITLES,
        regions: &[Europe],
        ask: |memory| {
            let looks: Vec<Part> = (0..4).map(|part| (SEVEN + 0x200 * part, 0x200)).collect();
            let looks = once(memory, &looks);
            match seven_europe(memory) {
                Some(save) if looks.is_empty() => once(memory, &seven_save(save)),
                _ => looks,
            }
        },
        read: |memory| seven(memory, seven_europe(memory)?, false),
        source: SEVEN_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Final Fantasy VIII",
        titles: &["final fantasy 8"],
        ask: |memory| once(memory, EIGHT),
        read: eight,
        source: "github.com/roengstrom/ff8-decomp, include/gamestate.h and include/battle.h",
        ..PLAIN
    },
    Sheet {
        name: "Final Fantasy IX",
        titles: &["final fantasy 9"],
        regions: &[America, Europe],
        ask: nine_ask,
        read: nine,
        source: "github.com/maurizi/ff9-decomp, include/ff9.h and docs/runtime-findings.md",
        ..PLAIN
    },
    Sheet {
        name: "Final Fantasy Tactics",
        titles: &["ff tactics"],
        ask: |memory| {
            let mut parts = vec![(TACTICS_GIL, 4), (TACTICS_PARTY, 0x18)];
            for unit in 0..TACTICS_UNITS {
                let at = TACTICS + unit * 0x1c0;
                parts.extend([(at, 0x30), (at + 0x12c, 0x10), (at + 0x183, 1)]);
            }
            once(memory, &parts)
        },
        read: tactics,
        source: "github.com/adamrt/fft_decomp, target/main.yaml, target/battle.yaml, \
                 include/fft/game/battle_unit.h and include/fft/game/party_unit.h",
        ..PLAIN
    },
    Sheet {
        name: "Metal Gear Solid",
        titles: &["mgs"],
        ask: |memory| once(memory, &[(0x800b_7510, 0x98)]),
        read: |memory| snake(memory, &[0x800b_7510, 0x800b_7518]),
        source: SNAKE_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Metal Gear Solid",
        titles: &["mgs"],
        regions: &[Europe],
        ask: |memory| once(memory, &SNAKES.map(|at| (at, 0x90))),
        read: |memory| snake(memory, &SNAKES),
        source: SNAKE_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Metal Gear Solid: Integral",
        regions: &[Japan],
        ask: |memory| once(memory, &[(0x800b_4d98, 0x90)]),
        read: |memory| snake(memory, &[0x800b_4d98]),
        source: SNAKE_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Silent Hill",
        ask: |memory| hill_ask(memory, &[0]),
        read: |memory| hill(memory, &[0]),
        source: HILL_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Silent Hill",
        regions: &[Europe],
        ask: |memory| hill_ask(memory, &[-0xa10]),
        read: |memory| hill(memory, &[-0xa10]),
        source: HILL_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Silent Hill",
        regions: &[Japan],
        ask: |memory| hill_ask(memory, &[0x2530, 0x2658]),
        read: |memory| hill(memory, &[0x2530, 0x2658]),
        source: HILL_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Spyro the Dragon",
        titles: &["spyro"],
        ask: |memory| {
            let own = &[
                (0x8007_5714, 4),
                (0x8007_5750, 4),
                (0x8007_57d8, 4),
                (0x8007_5810, 0x54),
                (0x8007_5964, 4),
                (0x8007_8bbc, 4),
                (0x8006_f414, 0x6c),
                (0x8007_72d8, 0x90),
                (0x8007_7420, 0x90),
            ];
            once(memory, own)
        },
        read: spyro,
        source: "github.com/TheMobyCollective/spyro-1, include/common.h, include/variables.h and \
                 src/strings.c",
        ..PLAIN
    },
    Sheet {
        name: "Spyro 2: Ripto's Rage!",
        titles: &["spyro 2"],
        ask: |memory| {
            let own = &[
                (0x8006_6f54, 4),
                (0x8006_6fb0, 4),
                (0x8006_7024, 4),
                (0x8006_70cc, 4),
                (0x8006_712c, 4),
                (0x8006_81c8, 4),
                (0x8006_a248, 4),
                (0x8006_ac04, 0x6c),
            ];
            once(memory, own)
        },
        read: ripto,
        source: "github.com/TheMobyCollective/spyro-2, src/spyroupdate.c, src/savepoint.c, src/pad.c \
                 and asm, and github.com/Newantox/Spyro-2-Practice-Rom, symbols/DEFAULT.txt",
        ..PLAIN
    },
    Sheet {
        name: "Spyro: Year of the Dragon",
        titles: &["spyro 3", "spyro 3 year of dragon"],
        ask: |memory| {
            let own = &[
                (0x8006_c58c, 0x34),
                (0x8006_c658, 0xc),
                (0x8006_c71c, 4),
                (0x8006_c784, 4),
                (0x8006_e344, 4),
                (0x8007_0300, 40),
                (0x8007_05a8, 4),
                (0x8007_1a10, 0x94),
            ];
            once(memory, own)
        },
        read: sorceress,
        source: "github.com/TheMobyCollective/spyro-3, include/globals.h, include/memcard.h, \
                 include/spyro.h and src/hud.c",
        ..PLAIN
    },
    Sheet {
        name: "Mega Man X4",
        ask: |memory| maverick_ask(memory, FOUR_USA),
        read: |memory| four(memory, FOUR_USA),
        source: FOUR_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Mega Man X4",
        regions: &[Europe],
        ask: |memory| maverick_ask(memory, FOUR_EUROPE),
        read: |memory| four(memory, FOUR_EUROPE),
        source: FOUR_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Mega Man X4",
        titles: &["rockman x4"],
        regions: &[Japan],
        ask: |memory| maverick_ask(memory, FOUR_JAPAN),
        read: |memory| four(memory, FOUR_JAPAN),
        source: FOUR_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Mega Man X5",
        ask: |memory| maverick_ask(memory, [0x8009_a0a0, 0x800d_1c00, 0x8009_a420]),
        read: |memory| five(memory, [0x8009_a0a0, 0x800d_1c00, 0x8009_a420]),
        source: FIVE_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Mega Man X5",
        regions: &[Europe],
        ask: |memory| maverick_ask(memory, [0x8009_a0f8, 0x800d_1c58, 0x8009_a478]),
        read: |memory| five(memory, [0x8009_a0f8, 0x800d_1c58, 0x8009_a478]),
        source: FIVE_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Mega Man X5",
        titles: &["rockman x5"],
        regions: &[Japan],
        ask: |memory| maverick_ask(memory, [0x8009_b580, 0x800d_30d8, 0x8009_b900]),
        read: |memory| five(memory, [0x8009_b580, 0x800d_30d8, 0x8009_b900]),
        source: FIVE_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Mega Man X6",
        ask: |memory| maverick_ask(memory, [0x8009_70a0, 0x800c_ced0, 0x8009_7420]),
        read: |memory| six(memory, [0x8009_70a0, 0x800c_ced0, 0x8009_7420]),
        source: SIX_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Mega Man X6",
        regions: &[Europe],
        ask: |memory| maverick_ask(memory, [0x8009_70e8, 0x800c_cf18, 0x8009_7468]),
        read: |memory| six(memory, [0x8009_70e8, 0x800c_cf18, 0x8009_7468]),
        source: SIX_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Xenogears",
        ask: |memory| {
            let mates = (0..11).map(|one| (GEARS + 0x2b8 + one * 0xa4, 0x18));
            let own = [(0x8005_92c0, 4), (0x8006_2590, 12), (GEARS + 0x1924, 4)];
            once(memory, &own.into_iter().chain(mates).collect::<Vec<_>>())
        },
        read: gears,
        source: "github.com/ladysilverberg/xenogears-decomp, include/main/game.h and \
                 config/symbol_addrs.slus_006.64.txt",
        ..PLAIN
    },
    Sheet {
        name: "Vagrant Story",
        ask: |memory| once(memory, &[(0x8006_1074, 4), (0x8011_fa58, 0x0a)]),
        read: vagrant,
        source: "github.com/ser-pounce/rood-reverse, src/BATTLE/BATTLE.PRG/actor.h, and \
                 github.com/tomasz-rozanski/vagrant-story-autosplitter, VagrantStory.asl",
        ..PLAIN
    },
    Sheet {
        name: "Parasite Eve",
        ask: |memory| {
            let own = &[(0x800a_76bc, 4), (0x800b_8a2c, 0x12), (0x800c_0e06, 6)];
            once(memory, own)
        },
        read: aya,
        source: "github.com/khasinski/parasite-eve-decomp, configs/USA/sym.main.txt, \
                 include/pe1/battle.h and src/main/menu/status_panels.c",
        ..PLAIN
    },
    Sheet {
        name: "Digimon World",
        ask: |memory| partner_ask(memory, PARTNER_USA),
        read: |memory| partner(memory, PARTNER_USA),
        source: PARTNER_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Digimon World",
        regions: &[Europe],
        ask: |memory| partner_ask(memory, PARTNER_EUROPE),
        read: |memory| partner(memory, PARTNER_EUROPE),
        source: PARTNER_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Digimon World",
        regions: &[Japan],
        ask: |memory| partner_ask(memory, PARTNER_JAPAN),
        read: |memory| partner(memory, PARTNER_JAPAN),
        source: PARTNER_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Brave Fencer Musashi",
        ask: |memory| once(memory, &[(0x8007_8e8c, 0x30)]),
        read: |memory| fencer(memory, 0x8007_8e8c),
        source: FENCER_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Brave Fencer Musashi",
        titles: &["brave fencer musashiden"],
        regions: &[Japan],
        ask: |memory| once(memory, &[(0x8007_7fec, 0x30)]),
        read: |memory| fencer(memory, 0x8007_7fec),
        source: FENCER_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Legend of Mana",
        ask: |memory| mana_ask(memory, 0x8004_2fd8),
        read: |memory| mana(memory, 0x8004_2fd8),
        source: MANA_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Legend of Mana",
        titles: &["seiken densetsu legend of mana"],
        regions: &[Japan],
        ask: |memory| mana_ask(memory, 0x8004_3140),
        read: |memory| mana(memory, 0x8004_3140),
        source: MANA_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Tomba!",
        ask: |memory| once(memory, &[(0x8009_bcc8, 0x14), (0x800a_5430, 2)]),
        read: |memory| tomba(memory, 0x8009_bcc8, 0x800a_5430),
        source: TOMBA_SOURCE,
        ..PLAIN
    },
    Sheet {
        name: "Tomba!",
        titles: &["ore no tomba"],
        regions: &[Japan],
        ask: |memory| once(memory, &[(0x8009_e508, 0x14), (0x800a_7c10, 2)]),
        read: |memory| tomba(memory, 0x8009_e508, 0x800a_7c10),
        source: TOMBA_SOURCE,
        ..PLAIN
    },
];

/// A number that makes sense, or nothing.
fn within(number: Option<impl Into<u32>>, range: RangeInclusive<u32>) -> Option<u32> {
    number.map(Into::into).filter(|number| range.contains(number))
}

/// So much of so much, from two numbers of two bytes each. Without a limit nothing is there yet.
fn stock(memory: &Memory, now: u32, most: u32, limit: u32) -> Option<(u32, u32)> {
    let most = within(memory.word(most), 1..=limit)?;
    Some((within(memory.word(now), 0..=most)?, most))
}

/// For the team, whose numbers are smaller.
fn health((now, most): (u32, u32)) -> Option<Stock> {
    Some(Stock { now: u16::try_from(now).ok()?, most: u16::try_from(most).ok()? })
}

/// Letters as a game counts them, up to the one that ends a name.
fn text(bytes: &[u8], end: u8, letter: fn(u8) -> Option<char>) -> String {
    let letters = bytes.iter().take_while(|byte| **byte != end);
    letters.filter_map(|byte| letter(*byte)).collect::<String>().trim().to_owned()
}

/// The letter so far after the first one.
fn after(first: u8, by: u8) -> Option<char> {
    first.checked_add(by).map(char::from)
}

/// Hours and minutes, which is how these games show their time.
fn time(seconds: u32) -> Gauge {
    Gauge::clock("Time", seconds / 60)
}

/// Short names in a row, each done where a bit is set, the lowest one first.
fn goals(names: &'static str, has: u32) -> Vec<Goal> {
    let bits = (0..32).map(|bit| has >> bit & 1 != 0);
    names.split('|').zip(bits).map(|(name, done)| Goal { name, done }).collect()
}

/// The same two bytes, where a game writes numbers below zero.
fn below_nothing(number: u16) -> i16 {
    i16::from_ne_bytes(number.to_ne_bytes())
}

fn moved(at: u32, by: i32) -> u32 {
    at.wrapping_add_signed(by)
}

const NIGHT_NAME: &str = "Castlevania: Symphony of the Night";
const NIGHT_TITLES: &[&str] = &[
    "symphony of night",
    "akumajou dracula x gekka no yasoukyoku",
    "akumajou dracula x nocturne in moonlight",
];
const NIGHT_SOURCE: &str = "github.com/Xeeynamo/sotn-decomp, include/game.h, src/dra/5087C.c, \
                            src/dra/menu.c and config/symbols.us.txt, symbols.eu.txt, \
                            symbols.jp10.txt and symbols.jp12.txt";

/// How far everything is from the first American state, and how far the hero's numbers are.
type Night = (u32, u32);
const NIGHT: Night = (0, 0);
const LATE_NIGHT: Night = (8, 0x10);

const HERO: u32 = 0x8009_7ba0;
const CASTLE: u32 = 0x8006_bb74;

fn night_ask(memory: &Memory, nights: &[Night]) -> Vec<Part> {
    let own: Vec<Part> = nights
        .iter()
        .flat_map(|(by, hero)| {
            [
                (0x8003_c734 + by, 0x30),
                (0x8003_c9a0 + by, 8),
                (0x8007_3060 + by, 0x60),
                (0x8009_73f0 + by, 8),
                (0x8009_74a0 + by, 4),
                (0x8009_7914 + by, 4),
                (HERO + hero, 0x9c),
            ]
        })
        .collect();
    let own = once(memory, &own);
    let found = nights.iter().find_map(|night| Some((night.0, played(memory, *night)?)));
    match found {
        Some((by, stage)) if own.is_empty() => {
            // The game has a map for each castle and only one of them matters at a time.
            let map = CASTLE + by + if turned(stage) { 0x400 } else { 0 };
            once(memory, &[(map, 0x200), (map + 0x200, 0x200)])
        }
        _ => own,
    }
}

/// The second castle.
fn turned(stage: u32) -> bool {
    stage & 0x20 != 0 && stage != 0x41
}

/// The number of the stage, while the game is played.
fn played(memory: &Memory, (by, hero): Night) -> Option<u32> {
    within(memory.long(0x8003_c734 + by), 2..=2)?;
    // It loads the next part of the castle from 4 up, and the hero walks on meanwhile.
    within(memory.long(0x8007_3060 + by), 3..=15)?;
    within(memory.long(0x8009_7914 + by), 0..=0)?;
    within(memory.long(0x8003_c9a0 + by), 0..=2)?;
    within(memory.long(HERO + hero + 4), 1..=9999)?;
    within(memory.long(0x8009_74a0 + by), 0..=0x4f).filter(|stage| *stage != 0x45)
}

fn night(memory: &Memory, nights: &[Night]) -> Option<Page> {
    let (&(by, hero), stage) =
        nights.iter().find_map(|night| Some((night, played(memory, *night)?)))?;
    let hero = HERO + hero;
    let of = |name, at: u32| {
        let most = within(memory.long(hero + at + 4), 1..=9999)?;
        // Below nothing is a hero who falls.
        let now = memory.long(hero + at).map(|now| if now > i32::MAX as u32 { 0 } else { now })?;
        Some(Gauge::of(name, within(Some(now), 0..=most)?, most))
    };
    let mut gauges = vec![of("HP", 0)?];
    let alucard = memory.long(0x8003_c9a0 + by)? == 0;
    if alucard {
        gauges.push(of("MP", 0x10)?);
    }
    gauges.push(of("Hearts", 8)?);
    if alucard {
        gauges.push(Gauge::count("Level", within(memory.long(hero + 0x48), 1..=99)?));
        gauges.push(Gauge::count("Gold", within(memory.long(hero + 0x50), 0..=999_999)?));
        gauges.push(Gauge::count("Rooms", within(memory.long(0x8003_c760 + by), 0..=2100)?));
        let [hours, minutes] = [0x90, 0x94].map(|at| memory.long(hero + at));
        let minutes = within(hours, 0..=99)? * 60 + within(minutes, 0..=59)?;
        gauges.push(Gauge::clock("Time", minutes));
    }
    let name = usize::try_from(stage).ok().and_then(|stage| listed(STAGES, stage));
    Some(Page {
        place: name.unwrap_or_default().to_owned(),
        chart: castle(memory, by, stage),
        gauges,
        // Its own menu, and its own map.
        paused: matches!(memory.long(0x8003_c9a4 + by), Some(2 | 20)),
        ..Page::default()
    })
}

/// The map that the game keeps. There is none where it shows none either.
fn castle(memory: &Memory, by: u32, stage: u32) -> Option<Chart> {
    let edge =
        |at: u32| memory.long(0x8007_30b0 + by + at).and_then(|edge| u8::try_from(edge).ok());
    let [left, top, right, bottom] = [edge(0)?, edge(4)?, edge(8)?, edge(12)?];
    let room = [left, top, right.checked_sub(left)? + 1, bottom.checked_sub(top)? + 1];
    let at = |start: u8, own: u32| {
        // 256 steps to a square. A step out of the room is still on its last square.
        let inside = within(memory.long(own + by), 0..=0xffff)?;
        Some(f32::from(start) + f32::from(u16::try_from(inside).ok()?) / 256.0)
    };
    let at = (at(left, 0x8009_73f0)?, at(top, 0x8009_73f4)?);
    let turned = turned(stage);
    let map = CASTLE + by + if turned { 0x400 } else { 0 };
    let mut seen = vec![0u64; 64];
    for (y, line) in (0u32..).zip(&mut seen) {
        // Two bits for each square, the left one first: bought from the librarian, and visited.
        for (four, squares) in (0u32..).zip(memory.bytes(map + y * 16, 16)?) {
            for square in 0..4 {
                *line |= u64::from(squares >> (6 - square * 2) & 1) << (four * 4 + square);
            }
        }
    }
    let chart = Chart {
        land: false,
        key: 1 + u16::from(turned),
        size: (64, 64),
        at,
        seen: Some(seen),
        room: Some(room),
    };
    // The rooms outside of the map lie on squares that nobody can visit.
    (at.0 < 64.0 && at.1 < 64.0 && chart.seen(at.0 as usize, at.1 as usize)).then_some(chart)
}

/// By the numbers of the stages. The rooms of the bosses are parts of their own.
const STAGES: &str = "Marble Gallery|Outer Wall|Long Library|Catacombs|Olrox's Quarters\
    |Abandoned Mine|Royal Chapel|Castle Entrance|Castle Center|Underground Caverns|Colosseum\
    |Castle Keep|Alchemy Laboratory|Clock Tower|Warp Room||||Nightmare||||Abandoned Mine\
    |Marble Gallery|Castle Keep|Royal Chapel|Outer Wall|Underground Caverns|Colosseum|Catacombs\
    |Olrox's Quarters|Castle Keep|Black Marble Gallery|Reverse Outer Wall|Forbidden Library\
    |Floating Catacombs|Death Wing's Lair|Cave|Anti-Chapel|Reverse Entrance\
    |Reverse Castle Center|Reverse Caverns|Reverse Colosseum|Reverse Keep|Necromancy Laboratory\
    |Reverse Clock Tower|Reverse Warp Room||||||||Floating Catacombs|Death Wing's Lair\
    |Reverse Castle Center|Reverse Caverns|Reverse Outer Wall|Anti-Chapel|Cave\
    |Necromancy Laboratory|Reverse Colosseum|||Castle Entrance||||||||||Castle Keep";

const SEVEN_TITLES: &[&str] = &["final fantasy 7"];
const SEVEN_SOURCE: &str = "github.com/Xeeynamo/ff7-decomp, include/game.h and config";
const SEVEN: u32 = 0x8009_c6e4;
/// Who fights, the current health and the most of it, each 68 bytes from the next.
const SEVEN_FIGHT: u32 = 0x800f_840c;

/// The part of the memory that goes on the card, and what the game does.
fn seven_save(save: u32) -> [Part; 12] {
    std::array::from_fn(|part| match part {
        9 => (save - 0x184, 2),
        10 => (save + 0x4f8, 3),
        11 => (save + 0xb7c, 8),
        // They are never more than nine.
        mate => (save + 0x54 + 0x84 * mate as u32, 0x3c),
    })
}

fn seven_fight() -> [Part; 3] {
    [0, 1, 2].map(|slot| (SEVEN_FIGHT + 0x68 * slot, 8))
}

/// The European editions keep it a little further on, each language somewhere else. The nine
/// records begin with the numbers of who they belong to.
fn seven_europe(memory: &Memory) -> Option<u32> {
    (SEVEN..=SEVEN + 0x200).step_by(4).find(|save| {
        (0u8..9).all(|mate| memory.byte(save + 0x54 + 0x84 * u32::from(mate)) == Some(mate))
    })
}

/// `fight` is for an edition whose fights are known.
fn seven(memory: &Memory, save: u32, fight: bool) -> Option<Page> {
    let does = within(memory.word(save - 0x184), 1..=14)?;
    let gil = within(memory.long(save + 0xb7c), 0..=999_999_999)?;
    let seconds = within(memory.long(save + 0xb80), 1..=359_999)?;
    let mut team = Vec::new();
    for (slot, who) in (0u32..).zip(memory.bytes(save + 0x4f8, 3)?) {
        // Two guests borrow the places of others.
        let (place, guest) = match who {
            0..=8 => (*who, None),
            9 => (6, Some("Cloud")),
            10 => (7, Some("Sephiroth")),
            0xff => continue,
            _ => return None,
        };
        let own = save + 0x54 + 0x84 * u32::from(place);
        let mut own_health = stock(memory, own + 0x2c, own + 0x38, 9999)?;
        if does == 2 {
            // A fight counts on its own, and the save hears of it at the end.
            let own = SEVEN_FIGHT + 0x68 * slot;
            let most = memory.long(own + 4).filter(|most| fight && *most == own_health.1);
            match most.and_then(|most| within(memory.long(own), 0..=most)) {
                Some(now) => own_health.0 = now,
                None if fight => {}
                None => continue,
            }
        }
        let name = match guest {
            None => text(memory.bytes(own + 0x10, 12)?, 0xff, |byte| {
                (byte < 0x5f).then(|| after(b' ', byte)).flatten()
            }),
            Some(guest) => guest.to_owned(),
        };
        let level = u16::from(memory.byte(own + 1).filter(|level| (1..=99).contains(level))?);
        team.push(Mate { name, level, health: health(own_health)? });
    }
    Some(Page {
        gauges: vec![Gauge::count("Gil", gil), time(seconds)],
        team,
        paused: does == 5 || does == 13,
        ..Page::default()
    })
}

const EIGHT_SAVE: u32 = 0x8007_7378;
const EIGHT_FIGHT: u32 = 0x8007_8720;
const EIGHT: &[Part] = &[
    (0x8005_f158, 2),
    (EIGHT_SAVE + 0x18, 24),
    (EIGHT_SAVE + 0x490, 0x130),
    (EIGHT_SAVE + 0x490 + 0x130, 0x130),
    (EIGHT_SAVE + 0x490 + 0x260, 0x130),
    (EIGHT_SAVE + 0x490 + 0x390, 0x130),
    (EIGHT_SAVE + 0xaf4, 4),
    (EIGHT_SAVE + 0xb0c, 4),
    (EIGHT_SAVE + 0xcd0, 4),
    (EIGHT_FIGHT + 0x172, 0x54),
    (EIGHT_FIGHT + 0x342, 0x54),
    (EIGHT_FIGHT + 0x512, 0x54),
];
const EIGHTH: &str = "Squall|Zell|Irvine|Quistis|Rinoa|Selphie|Seifer|Edea|Laguna|Kiros|Ward";

fn eight(memory: &Memory) -> Option<Page> {
    let does = within(memory.word(0x8005_f158), 1..=10)?;
    let gil = within(memory.long(EIGHT_SAVE + 0xb0c), 0..=99_999_999)?;
    let seconds = within(memory.long(EIGHT_SAVE + 0xcd0), 1..=359_999)?;
    let party = memory.bytes(EIGHT_SAVE + 0xaf4, 3)?;
    if !party.iter().any(|who| *who < 11) {
        return None;
    }
    let (mut gauges, mut team) = (Vec::new(), Vec::new());
    for (slot, who) in (0u32..).zip(party) {
        if *who == 0xff {
            continue;
        }
        let known = listed(EIGHTH, usize::from(*who))?;
        // Only these two have the name that the player gave them.
        let named = match who {
            0 => Some(EIGHT_SAVE + 0x18),
            4 => Some(EIGHT_SAVE + 0x24),
            _ => None,
        };
        let named = named.and_then(|at| memory.bytes(at, 12)).map(|name| {
            text(name, 0, |byte| match byte {
                0x20 => Some(' '),
                0x21..=0x2a => after(b'0', byte - 0x21),
                0x45..=0x5e => after(b'A', byte - 0x45),
                0x5f..=0x78 => after(b'a', byte - 0x5f),
                _ => None,
            })
        });
        let name = named.filter(|name| !name.is_empty()).unwrap_or_else(|| known.to_owned());
        let fight = EIGHT_FIGHT + 0x1d0 * slot;
        if does == 3 && memory.byte(fight + 0x1c3) == Some(*who) {
            let own = stock(memory, fight + 0x172, fight + 0x174, 9999)?;
            let level = memory.byte(fight + 0x1b8).filter(|level| (1..=100).contains(level))?;
            team.push(Mate { name, level: level.into(), health: health(own)? });
        } else if does != 3 && *who < 8 {
            // The save has no limit for it, since that depends on what is worn.
            let own = EIGHT_SAVE + 0x490 + 0x98 * u32::from(*who);
            gauges.push(Gauge::count(known, within(memory.word(own), 0..=9999)?));
        }
    }
    gauges.extend([Gauge::count("Gil", gil), time(seconds)]);
    Some(Page { gauges, team, paused: does == 6 || does == 10, ..Page::default() })
}

const NINE_MATES: u32 = 0x8008_b28c;
const NINE_PARTY: u32 = 0x8008_b79c;

/// Where the fight counts the health of the first of four.
fn nine_fight(memory: &Memory) -> Option<u32> {
    within(memory.byte(0x8008_b008), 2..=2)?;
    let at = within(memory.long(0x8008_bb34), 0x8001_0000..=0x801f_f000)?;
    (at % 4 == 0).then_some(at + 0x6fc)
}

fn nine_ask(memory: &Memory) -> Vec<Part> {
    let own = [
        (0x8008_b008, 1),
        (0x8008_b02c, 4),
        (NINE_MATES, 0x1b0),
        (NINE_MATES + 0x1b0, 0x1b0),
        (NINE_MATES + 0x360, 0x1b0),
        (NINE_PARTY, 0x18),
        (0x8008_bb34, 4),
    ];
    let own = once(memory, &own);
    match nine_fight(memory) {
        Some(at) if own.is_empty() => {
            once(memory, &[0, 1, 2, 3].map(|unit| (at + 0xd0 * unit + 0x24, 6)))
        }
        _ => own,
    }
}

fn nine(memory: &Memory) -> Option<Page> {
    within(memory.byte(0x8008_b008), 1..=9).filter(|does| *does != 7)?;
    let gil = within(memory.long(NINE_PARTY + 0x14), 0..=9_999_999)?;
    let seconds = within(memory.long(0x8008_b02c), 60..=359_999 * 60)? / 60;
    let fight = nine_fight(memory);
    let mut team = Vec::new();
    for slot in 0..4 {
        let own = memory.long(NINE_PARTY + slot * 4)?;
        if own == 0 {
            continue;
        }
        let place = own.checked_sub(NINE_MATES)?;
        if place % 0x90 != 0 || place / 0x90 >= 9 {
            return None;
        }
        let mut own_health = stock(memory, own + 0x10, own + 0x18, 9999)?;
        // A fight counts on its own, and points at whom it counts for.
        let unit = fight.and_then(|fight| {
            let mut units = (0..4).map(|unit| fight + 0xd0 * unit + 0x24);
            units.find(|unit| memory.long(*unit) == Some(own + 0x18))
        });
        if let Some(now) = unit.and_then(|unit| within(memory.word(unit + 4), 0..=own_health.1)) {
            own_health.0 = now;
        }
        let name = text(memory.bytes(own, 10)?, 0xff, |byte| match byte {
            0..=9 => after(b'0', byte),
            0x0f => Some(' '),
            0x10..=0x29 => after(b'A', byte - 0x10),
            0x30..=0x49 => after(b'a', byte - 0x30),
            _ => None,
        });
        let level = memory.byte(own + 11).filter(|level| (1..=99).contains(level))?;
        team.push(Mate { name, level: level.into(), health: health(own_health)? });
    }
    if team.is_empty() {
        return None;
    }
    Some(Page { gauges: vec![Gauge::count("Gil", gil), time(seconds)], team, ..Page::default() })
}

const TACTICS: u32 = 0x8019_08cc;
const TACTICS_UNITS: u32 = 21;
const TACTICS_GIL: u32 = 0x8005_77cc;
const TACTICS_PARTY: u32 = 0x8005_7f74;

fn tactics(memory: &Memory) -> Option<Page> {
    let gil = within(memory.long(TACTICS_GIL), 1..=99_999_999)?;
    // Ramza is always the first, and always has a level.
    within(memory.byte(TACTICS_PARTY), 1..=4)?;
    within(memory.byte(TACTICS_PARTY + 0x16), 1..=99)?;
    // Between the fights something else lies here, which one odd unit gives away.
    let units: Option<Vec<_>> = (0..TACTICS_UNITS).map(|unit| ally(memory, unit)).collect();
    let mut team: Vec<_> = units.into_iter().flatten().flatten().collect();
    team.truncate(6);
    Some(Page { gauges: vec![Gauge::count("Gil", gil)], team, ..Page::default() })
}

/// Nothing if this can't be a unit, and nobody if it isn't one of the player's own.
fn ally(memory: &Memory, unit: u32) -> Option<Option<Mate>> {
    let own = TACTICS + unit * 0x1c0;
    match memory.byte(own + 0x183)? {
        1 => {}
        0 | 2 | 0x80 | 0xff => return Some(None),
        _ => return None,
    }
    let level = memory.byte(own + 0x22).filter(|level| (1..=99).contains(level))?;
    let own_health = health(stock(memory, own + 0x28, own + 0x2a, 9999)?)?;
    let [team, kind] = [memory.byte(own + 5)?, memory.byte(own + 6)?];
    // Two bits for the team, where the player's is the first, and a guest in it moves on its own.
    if team & 0x38 != 0 && team & 0x38 != 8 || kind & 4 != 0 {
        return Some(None);
    }
    let name = text(memory.bytes(own + 0x12c, 16)?, 0xfe, |byte| match byte {
        0..=9 => after(b'0', byte),
        0x0a..=0x23 => after(b'A', byte - 0x0a),
        0x24..=0x3d => after(b'a', byte - 0x24),
        0xfa => Some(' '),
        _ => None,
    });
    Some((!name.is_empty()).then_some(Mate { name, level: level.into(), health: own_health }))
}

const SNAKE_SOURCE: &str = "github.com/FoxdieTeam/mgs_reversing, source/include/linkvar.h, and \
                            github.com/bmn/livesplit_asl_mgs1, MetalGearSolid.asl";
/// English and Spanish.
const SNAKES: [u32; 2] = [0x800b_5df0, 0x800b_5f28];
/// What he can hold, with the number of the first of them.
const ARMS: &str =
    "SOCOM|FA-MAS|Grenade|Nikita|Stinger|Claymore|C4|Stun Grenade|Chaff Grenade|PSG1";
const TOOLS: &[(&str, u32)] = &[
    ("Night Vision Goggles", 42),
    ("Thermal Goggles", 43),
    ("Gas Mask", 44),
    ("Body Armor", 45),
    ("Mine Detector", 56),
    ("Rope", 58),
];

fn snake(memory: &Memory, places: &[u32]) -> Option<Page> {
    places.iter().find_map(|place| {
        // Everything that goes on the card is in one row of small numbers, and some are below zero.
        let own = |number: u32| Some(below_nothing(memory.word(place + number * 2)?));
        let range =
            |number, least: i16, most: i16| own(number).filter(|own| (least..=most).contains(own));
        range(1, -1, 3)?;
        range(4, 1, 2)?;
        let most = u32::try_from(range(12, 256, 2000)?).ok()?;
        let now = u32::try_from(own(11)?.max(0)).ok()?;
        // The game has a line for it and no number. A little of it is still not nothing.
        let life = (within(Some(now), 0..=most)? * 100).div_ceil(most);
        let mut gauges = vec![Gauge::bar("Life", life, 100u32)];
        let held = range(14, -1, 9)?;
        let some = |name, now: u32, most: u32| {
            let most = u32::try_from(range(most, 1, 9999)?).ok()?;
            Some(Gauge::of(name, within(u32::try_from(own(now)?.max(0)).ok(), 0..=most)?, most))
        };
        if let Ok(held) = u32::try_from(held) {
            gauges.extend(some("Ammo", 17 + held, 27 + held));
        }
        gauges.extend(some("Rations", 50, 61));
        if let Some(card) = range(54, 1, 10) {
            gauges.push(Gauge::count("Card level", u32::try_from(card).ok()?));
        }
        let arms = ARMS.split('|').zip(17..);
        let goals = arms.chain(TOOLS.iter().copied());
        let goals = goals.map(|(name, number)| Some(Goal { name, done: own(number)? >= 0 }));
        // At first all of them are missing, with a number that says so. Zeros are no game.
        let goals = goals.collect::<Option<Vec<_>>>()?;
        if goals.iter().all(|goal| goal.done) && now == 0 {
            return None;
        }
        Some(Page { gauges, goals, ..Page::default() })
    })
}

const HILL_SOURCE: &str = "github.com/Vatuu/silent-hill-decomp, include/bodyprog/game.h, \
                           include/bodyprog/items.h and configs";
const HARRY: u32 = 0x800b_9fc0;
const HILL_SAVE: u32 = 0x800b_ca34;

fn hill_ask(memory: &Memory, places: &[i32]) -> Vec<Part> {
    let own = |by: &i32| {
        let [harry, save] = [moved(HARRY, *by), moved(HILL_SAVE, *by)];
        [(harry + 0x48, 4), (harry + 0xfc, 4), (save, 0xac), (save + 0x288, 4)]
    };
    once(memory, &places.iter().flat_map(own).collect::<Vec<_>>())
}

fn hill(memory: &Memory, places: &[i32]) -> Option<Page> {
    places.iter().find_map(|by| {
        let [harry, save] = [moved(HARRY, *by), moved(HILL_SAVE, *by)];
        let does = within(memory.long(save + 0x288), 11..=16).filter(|does| *does != 13)?;
        // The game shows it as a color on the page of what he carries, and no number.
        let life = within(memory.long(harry + 0xfc), 1..=100 << 12)?.div_ceil(1 << 12);
        let mut gauges = vec![Gauge::bar("Health", life, 100u32)];
        let items = memory.bytes(save, 160)?;
        let count = |item: u8| {
            let own = items.chunks_exact(4).filter(|own| own[0] == item);
            own.map(|own| u32::from(own[1])).sum::<u32>()
        };
        let [loaded, spare, held] = [0x48, 0x49, 0x4a].map(|at| memory.byte(harry + at));
        // The first things in the hand that take bullets.
        let held = items.get(usize::from(held?) * 4);
        if held.is_some_and(|item| (160..=162).contains(item)) {
            gauges.push(Gauge::count("Loaded", loaded?));
            gauges.push(Gauge::count("Spare", spare?));
        }
        for (name, item) in [("Health drinks", 32), ("First aid kits", 33), ("Ampoules", 34)] {
            gauges.push(Gauge::count(name, count(item)));
        }
        let place = match memory.byte(save + 0xa9)? {
            1 => "Old Silent Hill",
            2 | 3 => "Central Silent Hill",
            4 => "Resort Area",
            5..=12 => "Midwich Elementary School",
            13..=15 => "Sewers",
            16..=23 => "Alchemilla Hospital",
            _ => "",
        };
        Some(Page { place: place.to_owned(), gauges, paused: does >= 14, ..Page::default() })
    })
}

/// By the worlds, the home of each first and the flight last.
const DRAGONS: &str = "Artisans|Stone Hill|Dark Hollow|Town Square|Toasty|Sunny Flight\
    |Peace Keepers|Dry Canyon|Cliff Town|Ice Cavern|Doctor Shemp|Night Flight\
    |Magic Crafters|Alpine Ridge|High Caves|Wizard Peak|Blowhard|Crystal Flight\
    |Beast Makers|Terrace Village|Misty Bog|Tree Tops|Metalhead|Wild Flight\
    |Dream Weavers|Dark Passage|Lofty Castle|Haunted Towers|Jacques|Icy Flight\
    |Gnorc Gnexus|Gnorc Cove|Twilight Harbor|Gnasty Gnorc|Gnasty's Loot";

/// Three hits, and one more that is the last. That one is below nothing here.
fn sparx(memory: &Memory, at: u32) -> Option<Gauge> {
    let now = i32::from_ne_bytes(memory.long(at)?.to_ne_bytes());
    let now = u32::try_from(now.max(0)).ok().filter(|_| now >= -1)?;
    Some(Gauge::of("Health", within(Some(now), 0..=3)?, 3u32))
}

fn spyro(memory: &Memory) -> Option<Page> {
    let does = within(memory.long(0x8007_57d8), 0..=12).filter(|does| *does != 5)?;
    within(memory.long(0x8007_5714), 0..=0)?;
    let level = within(memory.long(0x8007_5964), 0..=34)?;
    let place = listed(DRAGONS, usize::try_from(level).ok()?)?;
    let gems = within(memory.long(0x8007_7420 + level * 4), 0..=2000)?;
    let own = within(memory.long(0x8007_72d8 + level * 4), 0..=80)?;
    // How many there are is part of the game, and nothing there means that the game isn't.
    let all = within(memory.word(0x8006_f438 + level * 2), 1..=2000)?;
    let mut gauges = vec![
        sparx(memory, 0x8007_8bbc)?,
        Gauge::count("Lives", within(memory.long(0x8007_582c), 0..=99)?),
        Gauge::of("Gems here", gems, all),
    ];
    if let Some(all) = within(memory.byte(0x8006_f414 + level), 1..=80) {
        gauges.push(Gauge::of("Dragons here", own, all));
    }
    for (name, at, most) in [
        ("Gems", 0x8007_5860, 14_000),
        ("Dragons", 0x8007_5750, 80),
        ("Dragon eggs", 0x8007_5810, 12),
    ] {
        gauges.push(Gauge::of(name, within(memory.long(at), 0..=most)?, most));
    }
    let paused = does == 2 || does == 3;
    Some(Page { place: place.to_owned(), gauges, paused, ..Page::default() })
}

const AVALAR: &str = "Summer Forest|Glimmer|Idol Springs|Colossus|Hurricos|Aquaria Towers\
    |Sunny Beach|Ocean Speedway|Crush's Dungeon|Autumn Plains|Skelos Badlands|Crystal Glacier\
    |Breeze Harbor|Zephyr|Metro Speedway|Scorch|Shady Oasis|Magma Cone|Fracture Hills\
    |Icy Speedway|Gulp's Overlook|Winter Tundra|Mystic Marsh|Cloud Temples|Canyon Speedway\
    |Robotica Farms|Metropolis";

fn ripto(memory: &Memory) -> Option<Page> {
    let does = within(memory.long(0x8006_81c8), 0..=8)?;
    within(memory.long(0x8006_7024), 0..=0)?;
    let level = within(memory.long(0x8006_6f54), 0..=28)?;
    let place = usize::try_from(level).ok().and_then(|level| listed(AVALAR, level));
    let mut gauges = vec![
        sparx(memory, 0x8006_a248)?,
        // A new game starts with some, and the last one is gone when the game is over.
        Gauge::count("Lives", within(memory.long(0x8006_712c), 1..=99)?),
    ];
    // Nobody left any where the large ones wait.
    if place.is_some() && level != 8 && level != 20 {
        let gems = within(memory.long(0x8006_ac04 + level * 4), 0..=400)?;
        gauges.push(Gauge::of("Gems here", gems, 400u32));
    }
    gauges.push(Gauge::count("Gems", within(memory.long(0x8006_70cc), 0..=10_000)?));
    gauges.push(Gauge::of("Orbs", within(memory.long(0x8006_6fb0), 0..=64)?, 64u32));
    let place = place.unwrap_or_default().to_owned();
    Some(Page { place, gauges, paused: does == 4, ..Page::default() })
}

/// With how many hundred gems each has. The last one gives five thousand.
const FORGOTTEN: &str = "4Sunrise Spring|4Sunny Villa|4Cloud Spires|4Molten Crater\
    |4Seashell Shore|4Mushroom Speedway|4Sheila's Alp|0Buzz's Dungeon|2Crawdad Farm\
    |4Midday Gardens|5Icy Peak|5Enchanted Towers|5Spooky Swamp|5Bamboo Terrace\
    |4Country Speedway|5Sgt. Byrd's Base|0Spike's Arena|2Spider Town|4Evening Lake\
    |6Frozen Altars|6Lost Fleet|6Fireworks Factory|6Charmed Ridge|4Honey Speedway\
    |6Bentley's Outpost|0Scorch's Pit|2Starfish Reef|4Midnight Mountain|7Crystal Islands\
    |7Desert Ruins|7Haunted Tomb|7Dino Mines|4Harbor Speedway|7Agent 9's Lab\
    |0Sorceress's Lair|2Bugbot Factory|0Super Bonus Round";

fn sorceress(memory: &Memory) -> Option<Page> {
    let does = within(memory.long(0x8006_e344), 0..=18).filter(|does| !(9..=11).contains(does))?;
    within(memory.long(0x8006_c658), 0..=0)?;
    let level = within(memory.long(0x8006_c58c), 0..=36)?;
    let number = within(memory.long(0x8006_c5bc), 10..=99)?;
    // Two numbers for one place. Only a part of a level has one that doesn't follow from the other.
    if number < 60 && (number / 10 - 1) * 9 + number % 10 != level {
        return None;
    }
    let lives = within(memory.long(0x8006_c784), 1..=99)?;
    let eggs = memory.bytes(0x8007_0300, 40)?;
    // The game counts them itself too. A later edition keeps it elsewhere, and there they differ.
    let count: u32 = eggs.iter().map(|eggs| eggs.count_ones()).sum();
    if count > 150 || memory.long(0x8006_c660) != Some(count) {
        return None;
    }
    let index = usize::try_from(level).ok()?;
    let (all, place) = listed(FORGOTTEN, index)?.split_at_checked(1)?;
    let all = if level == 36 { 5000 } else { all.parse::<u32>().ok()? * 100 };
    let mut gauges = vec![sparx(memory, 0x8007_05a8)?, Gauge::count("Lives", lives)];
    if all > 0 {
        let gems = within(memory.long(0x8007_1a10 + level * 4), 0..=all)?;
        gauges.push(Gauge::of("Gems here", gems, all));
    }
    gauges.push(Gauge::count("Gems", within(memory.long(0x8006_c71c), 0..=20_000)?));
    gauges.push(Gauge::of("Dragon eggs", count, 150u32));
    Some(Page { place: place.to_owned(), gauges, paused: does == 4, ..Page::default() })
}

const FOUR_SOURCE: &str = "github.com/sozud/mmx4, include/obj.h, src/main/102FC.c and \
                           config/symbols.us.txt, symbols.eu.txt and symbols.jp.txt";
const FIVE_SOURCE: &str = "github.com/anzaldoivan/mmx5, include/types.h, src/main and \
                           config/us, eu and jp/symbols.main.txt";
const SIX_SOURCE: &str = "github.com/anzaldoivan/mmx6, src/main/menu/new_game.c, \
                          src/main/8001E6E4.c and config/us and eu/symbols.main.txt";

/// Where the player is, where the game is, and where it says whether nobody plays.
type Maverick = [u32; 3];
const FOUR_USA: Maverick = [0x8014_18c8, 0x8017_21c0, 0x8017_3c70];
const FOUR_EUROPE: Maverick = [0x8013_0190, 0x8016_0048, 0x8016_0168];
const FOUR_JAPAN: Maverick = [0x8014_19a8, 0x8017_2278, 0x8017_3d28];

fn maverick_ask(memory: &Memory, [player, game, demo]: Maverick) -> Vec<Part> {
    once(memory, &[(player, 0xd0), (game, 0xe0), (demo, 8)])
}

/// The highest bit of these is for the moment of a hit.
fn energy(memory: &Memory, player: u32, most: u32) -> Option<Gauge> {
    let most = within(memory.byte(most), 0x10..=0x7f)?;
    let now = memory.byte(player + 0x5c).map(|now| now & 0x7f);
    Some(Gauge::bar("Life", within(now, 0..=most)?, most))
}

/// Weapons of X, or what Zero learned, by the numbers of the stages.
const X_ARMS: &str = "Lightning Web|Frost Tower|Soul Body|Rising Fire|Ground Hunter\
    |Aiming Laser|Double Cyclone|Twin Slasher";
const ZERO_ARMS: &str = "Raijingeki|Hyouretsuzan|Kuuenbu|Ryuenjin|Hienkyaku|Rakuhouha\
    |Tenkuuha|Shippuuga";
const FOUR_STAGES: &str = "Sky Lagoon|Jungle|Snow Base|Bio Lab|Volcano|Marine Base|Cyber Space\
    |Air Force|Military Train";
/// By their bits from the twelfth on, in all three games.
const TANKS: &str = "Sub Tank 1|Sub Tank 2|Weapon Tank|EX Tank";

fn four(memory: &Memory, [player, game, demo]: Maverick) -> Option<Page> {
    // Number 6 is a stage. The title runs demos as number 9 of its own.
    within(memory.byte(game), 6..=6)?;
    let rests = within(memory.byte(game + 1), 0..=2)?;
    within(memory.byte(demo), 0..=8)?;
    let zero = within(memory.byte(game + 0x43), 0..=1)? == 1;
    let stage = within(memory.byte(game + 12), 0..=0x10)?;
    let gauges = vec![
        energy(memory, player, game + 0x46)?,
        Gauge::count("Lives", within(memory.byte(game + 0x44), 0..=9)?),
    ];
    let arms = memory.byte(player + 0xb9)?;
    let mut goals = goals(if zero { ZERO_ARMS } else { X_ARMS }, arms.into());
    goals.extend(tanks(memory, game + 0x5a)?);
    let place = listed(FOUR_STAGES, usize::try_from(stage).ok()?).unwrap_or_default().to_owned();
    Some(Page { place, gauges, goals, paused: rests == 2, ..Page::default() })
}

fn tanks(memory: &Memory, at: u32) -> Option<Vec<Goal>> {
    Some(goals(TANKS, u32::from(memory.word(at)? >> 12)))
}

fn five(memory: &Memory, [player, game, demo]: Maverick) -> Option<Page> {
    let rests = stage_runs(memory, game, demo)?;
    let who = within(memory.byte(game + 0x44), 0..=1)?;
    let gauges = vec![
        energy(memory, player, game + 0x47 + who)?,
        Gauge::count("Lives", within(memory.byte(game + 0x45), 0..=9)?),
    ];
    let goals = tanks(memory, game + 0x7e)?;
    Some(Page { gauges, goals, paused: rests, ..Page::default() })
}

fn six(memory: &Memory, [player, game, demo]: Maverick) -> Option<Page> {
    let rests = stage_runs(memory, game, demo)?;
    let who = within(memory.byte(game + 0x38), 0..=1)?;
    let gauges = vec![
        energy(memory, player, game + 0x5b + who)?,
        Gauge::count("Lives", within(memory.byte(game + 0x39), 0..=9)?),
        Gauge::count("Nightmare Souls", within(memory.word(game + 0xd2 + who * 2), 0..=9999)?),
    ];
    Some(Page { gauges, paused: rests, ..Page::default() })
}

/// The fifth and sixth game call a stage number 9. Whether it rests, if it is one.
fn stage_runs(memory: &Memory, game: u32, demo: u32) -> Option<bool> {
    within(memory.byte(game), 9..=9)?;
    within(memory.byte(demo + 6), 0..=0)?;
    Some(within(memory.byte(game + 1), 0..=2)? == 2)
}

const GEARS: u32 = 0x8006_d634;
const GEAR_MATES: &str = "Fei|Elly|Citan|Bart|Billy|Rico|Emeralda|Chu-Chu|Maria|Citan|Emeralda";

fn gears(memory: &Memory) -> Option<Page> {
    // Which part of the game is there: walking around, a fight on foot, the world, a fight of gears.
    let part = within(memory.long(0x8005_92c0), 1..=4)?;
    let gold = within(memory.long(GEARS + 0x1924), 0..=9_999_999)?;
    let mut team = Vec::new();
    for slot in 0..3 {
        let who = memory.long(0x8006_2590 + slot * 4)?;
        if who == 0xff || who == u32::MAX {
            continue;
        }
        let name = listed(GEAR_MATES, usize::try_from(who).ok()?)?;
        let own = GEARS + 0x26c + who * 0xa4;
        let own_health = stock(memory, own + 0x4c, own + 0x4e, 9999)?;
        let level = memory.byte(own + 0x62).filter(|level| (1..=99).contains(level))?;
        // A fight counts on its own, and nobody knows where.
        if part % 2 == 1 {
            let health = health(own_health)?;
            team.push(Mate { name: name.to_owned(), level: level.into(), health });
        }
    }
    if team.is_empty() && part % 2 == 1 || gold == 0 && team.is_empty() {
        return None;
    }
    Some(Page { gauges: vec![Gauge::count("Gold", gold)], team, ..Page::default() })
}

fn vagrant(memory: &Memory) -> Option<Page> {
    // The clock of the game runs once it has begun.
    within(memory.long(0x8006_1074), 1..=u32::MAX)?;
    let own = 0x8011_fa58;
    let [hp, mp] = [0, 4].map(|at| stock(memory, own + at, own + at + 2, 999));
    let ((hp, most_hp), (mp, most_mp)) = (hp?, mp?);
    let gauges = vec![
        Gauge::of("HP", hp, most_hp),
        Gauge::of("MP", mp, most_mp),
        Gauge::of("Risk", within(memory.word(own + 8), 0..=100)?, 100u32),
    ];
    Some(Page { gauges, ..Page::default() })
}

fn aya(memory: &Memory) -> Option<Page> {
    let save = 0x800c_0e06;
    // A fight counts on its own. Both know the most of it.
    let most = within(memory.word(0x800b_8a3c), 1..=9999)?;
    if u32::from(memory.word(save)?) != most {
        return None;
    }
    let gauges = vec![
        Gauge::of("HP", within(memory.word(0x800b_8a2c), 0..=most)?, most),
        Gauge::count("Level", within(memory.byte(save + 4), 0..=98)? + 1),
        // Sixty to a second.
        time(within(memory.long(0x800a_76bc), 1..=360_000 * 60)? / 60),
    ];
    Some(Page { gauges, ..Page::default() })
}

const PARTNER_SOURCE: &str = "github.com/jype0/dw_decomp, include/dw/entity.h, \
                              include/dw/params.h, src/main/game_menu.c and \
                              config/us, eu and jp/symbols.txt";

/// Who the partner is, how it was raised, bits, hour, minute, day, and what the game does.
type Partner = [u32; 7];
const PARTNER_USA: Partner =
    [0x8015_57a8, 0x8013_8460, 0x8013_4eb8, 0x8013_4ebc, 0x8013_4ebe, 0x8013_4f04, 0x8013_4f0a];
const PARTNER_EUROPE: Partner =
    [0x8016_c7f8, 0x8013_fa28, 0x8013_c08c, 0x8013_c08a, 0x8013_c088, 0x8013_c0d4, 0x8013_c0da];
const PARTNER_JAPAN: Partner =
    [0x8016_b084, 0x8014_1d18, 0x8013_e294, 0x8013_e298, 0x8013_e29a, 0x8013_e2e0, 0x8013_e2e6];

fn partner_ask(
    memory: &Memory,
    [who, raised, bits, hour, minute, day, does]: Partner,
) -> Vec<Part> {
    let clock = [(hour, 2), (minute, 2), (day, 2), (does, 1)];
    once(memory, &[&[(who, 0x58), (raised + 0x40, 0x10), (bits, 4)][..], &clock].concat())
}

fn partner(memory: &Memory, [who, raised, bits, hour, minute, day, does]: Partner) -> Option<Page> {
    within(memory.byte(does), 0..=5)?;
    // Which of the Digimon it is.
    within(memory.long(who), 1..=179)?;
    let own = who + 0x38;
    let ((hp, most_hp), (mp, most_mp)) = (
        stock(memory, own + 0x14, own + 0x10, 9999)?,
        stock(memory, own + 0x16, own + 0x12, 9999)?,
    );
    let [hour, minute] = [within(memory.word(hour), 0..=23)?, within(memory.word(minute), 0..=59)?];
    let mut gauges = vec![
        Gauge::of("HP", hp, most_hp),
        Gauge::of("MP", mp, most_mp),
        Gauge::count("Bits", within(memory.long(bits), 0..=9_999_999)?),
        Gauge::clock("Clock", hour * 60 + minute),
        Gauge::count("Day", within(memory.word(day), 0..=999)?),
        Gauge::count("Age", within(memory.word(raised + 0x4a), 0..=99)?),
        Gauge::count("Weight", within(memory.word(raised + 0x42), 1..=99)?),
    ];
    for (name, at) in [("Offense", 0), ("Defense", 2), ("Speed", 4), ("Brains", 6)] {
        gauges.push(Gauge::count(name, within(memory.word(own + at), 1..=999)?));
    }
    Some(Page { gauges, ..Page::default() })
}

const FENCER_SOURCE: &str = "github.com/Druthulu/BFM-decomp, docs/memory-map.md";

fn fencer(memory: &Memory, own: u32) -> Option<Page> {
    let (hp, most_hp) = stock(memory, own + 0x28, own + 0x26, 999)?;
    let (bp, most_bp) = stock(memory, own + 0x2c, own + 0x2a, 999)?;
    within(memory.byte(own + 0x25), 0..=23)?;
    let gauges = vec![
        Gauge::of("HP", hp, most_hp),
        Gauge::of("BP", bp, most_bp),
        // The game counts in tens.
        Gauge::count("Money", u32::from(memory.word(own)?) * 10),
        Gauge::count("Day", within(memory.word(own + 0x20), 1..=366)?),
    ];
    Some(Page { gauges, ..Page::default() })
}

const MANA_SOURCE: &str = "github.com/celophi/lom-decomp, include/common/saved_game.h and \
                           config/us and jp/symbols/shared_symbol_addrs.txt";

fn mana_ask(memory: &Memory, save: u32) -> Vec<Part> {
    once(memory, &[(save + 0x2c, 8), (save + 0x2e4, 4), (save + 0x5f0, 0x28)])
}

fn mana(memory: &Memory, save: u32) -> Option<Page> {
    let hero = save + 0x5f0;
    // The place of the hero is taken once there is a name.
    within(memory.byte(hero), 1..=0xff)?;
    let gauges = vec![
        Gauge::count("Level", within(memory.byte(hero + 0x20), 1..=99)?),
        Gauge::count("Max HP", within(memory.word(hero + 0x24), 1..=999)?),
        Gauge::count("Lucre", within(memory.long(save + 0x2c), 0..=99_999_999)?),
        Gauge::count("Lands", within(memory.byte(save + 0x2e5), 0..=64)?),
        time(within(memory.long(save + 0x30), 60..=360_000 * 60)? / 60),
    ];
    Some(Page { gauges, ..Page::default() })
}

const TOMBA_SOURCE: &str = "github.com/hansbonini/psx_tomba, include/game/state.h, \
                            src/main/game/inventory.c and symbols";

fn tomba(memory: &Memory, save: u32, own: u32) -> Option<Page> {
    within(memory.word(save), 0..=21)?;
    // Time goes on from the start of a game.
    within(memory.long(save + 8), 1..=u32::MAX)?;
    // It grows by one at a time, from four up to sixteen.
    let most = within(memory.byte(save + 0x11), 4..=16)?;
    let gauges = vec![
        Gauge::of("Vitality", within(memory.word(own), 0..=most)?, most),
        Gauge::count("AP", within(memory.long(save + 12), 0..=9_999_999)?),
    ];
    Some(Page { gauges, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::tests::page;
    use super::*;

    type Puts = Vec<(u32, Vec<u8>)>;

    fn long(number: u32) -> Vec<u8> {
        number.to_le_bytes().to_vec()
    }

    fn words(numbers: &[u16]) -> Vec<u8> {
        numbers.iter().flat_map(|number| number.to_le_bytes()).collect()
    }

    fn longs(numbers: &[u32]) -> Vec<u8> {
        numbers.iter().flat_map(|number| number.to_le_bytes()).collect()
    }

    fn numbers(page: &Page) -> Vec<(&'static str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    fn mates(page: &Page) -> Vec<(&str, u16, u16, u16)> {
        let mates = page.team.iter();
        mates.map(|m| (m.name.as_str(), m.level, m.health.now, m.health.most)).collect()
    }

    fn done(page: &Page) -> Vec<&'static str> {
        page.goals.iter().filter(|goal| goal.done).map(|goal| goal.name).collect()
    }

    fn with(puts: &[(u32, Vec<u8>)], more: (u32, Vec<u8>)) -> Puts {
        let mut puts = puts.to_vec();
        puts.push(more);
        puts
    }

    /// Alucard in a room of two by one squares, in one of the two states that the places have.
    fn alucard((by, hero): Night) -> Puts {
        vec![
            (0x8003_c734 + by, long(2)),
            (0x8003_c760 + by, long(207)),
            (0x8003_c9a0 + by, longs(&[0, 1])),
            (0x8007_3060 + by, long(3)),
            (0x8007_30b0 + by, longs(&[33, 20, 34, 20])),
            (0x8009_73f0 + by, longs(&[384, 128])),
            (0x8009_74a0 + by, long(2)),
            (HERO + hero, longs(&[77, 120, 31, 65, 12, 40])),
            (HERO + hero + 0x48, longs(&[14, 3000, 1234])),
            (HERO + hero + 0x90, longs(&[2, 7, 30])),
            // Squares 32 to 35 of line 20: 33 and 34 visited, 35 only bought.
            (CASTLE + by + 20 * 16 + 8, vec![0b0001_0110]),
        ]
    }

    #[test]
    fn symphony_of_the_night() {
        let name = "Castlevania - Symphony of the Night (USA)";
        let puts = alucard(NIGHT);
        let library = page("PS1", name, &puts).unwrap();
        assert_eq!(library.place, "Long Library");
        let first = [("HP", 77), ("MP", 12), ("Hearts", 31), ("Level", 14), ("Gold", 1234)];
        assert_eq!(numbers(&library)[..5], first);
        assert_eq!(numbers(&library)[5..], [("Rooms", 207), ("Time", 127)]);
        assert_eq!(library.gauges[0].most, 120);
        let chart = library.chart.unwrap();
        assert_eq!((chart.key, chart.at), (1, (34.5, 20.5)));
        assert_eq!(chart.room, Some([33, 20, 2, 1]));
        assert!(chart.seen(33, 20) && chart.seen(34, 20));
        assert!(!chart.seen(32, 20) && !chart.seen(35, 20) && !chart.seen(34, 19));
        // The second castle has a map of its own.
        let mut turned = with(&puts, (0x8009_74a0, long(0x22)));
        turned.push((CASTLE + 0x400 + 20 * 16 + 8, vec![0b0000_0100]));
        turned.retain(|(at, _)| *at != CASTLE + 20 * 16 + 8);
        let turned = page("PS1", name, &turned).unwrap();
        assert_eq!(turned.place, "Forbidden Library");
        assert_eq!(turned.chart.unwrap().key, 2);
        // The start of the game is on no map, and its own map rests.
        let puts_before = with(&puts, (0x8009_74a0, long(0x1f)));
        let before = with(&puts_before, (0x8007_30b0, longs(&[0, 1, 2, 1])));
        let before = page("PS1", name, &with(&before, (0x8003_c9a0, longs(&[1, 20])))).unwrap();
        assert_eq!((before.chart, before.paused, before.gauges.len()), (None, true, 2));
        // The title, a demo, and a hero without health.
        for none in [(0x8003_c734, long(1)), (0x8009_7914, long(1)), (HERO, longs(&[0, 0]))] {
            let mut puts = with(&puts, none);
            puts.retain(|(at, _)| *at != CASTLE + 20 * 16 + 8);
            assert_eq!(page("PS1", name, &puts), None);
        }

        let name = "Castlevania - Symphony of the Night (Europe)";
        assert!(page("PS1", name, &alucard(LATE_NIGHT)).unwrap().chart.is_some());
        let name = "Akumajou Dracula X - Gekka no Yasoukyoku (Japan) (Rev 2)";
        for edition in [NIGHT, LATE_NIGHT] {
            let japan = page("PS1", name, &alucard(edition)).unwrap();
            assert_eq!(numbers(&japan)[0], ("HP", 77));
            assert_eq!(japan.chart.unwrap().at, (34.5, 20.5));
        }
    }

    fn cloud(save: u32) -> Puts {
        let mut puts: Puts =
            (0..9).map(|mate| (save + 0x54 + 0x84 * u32::from(mate), vec![mate, 7])).collect();
        puts.extend([
            (save - 0x184, words(&[1])),
            (save + 0x54 + 0x10, vec![0x23, 0x4c, 0x4f, 0x55, 0x44, 0xff]),
            (save + 0x54 + 0x2c, words(&[250])),
            (save + 0x54 + 0x38, words(&[314])),
            (save + 0x54 + 0x84 * 2 + 0x10, vec![0x34, 0x49, 0x46, 0x41, 0xff]),
            (save + 0x54 + 0x84 * 2 + 0x2c, words(&[200])),
            (save + 0x54 + 0x84 * 2 + 0x38, words(&[219])),
            (save + 0x4f8, vec![0, 0xff, 2]),
            (save + 0xb7c, longs(&[1500, 7260])),
        ]);
        puts
    }

    #[test]
    fn final_fantasy_vii() {
        let name = "Final Fantasy VII (USA) (Disc 1)";
        let puts = cloud(SEVEN);
        let walk = page("PS1", name, &puts).unwrap();
        assert_eq!(mates(&walk), [("Cloud", 7, 250, 314), ("Tifa", 7, 200, 219)]);
        assert_eq!(numbers(&walk), [("Gil", 1500), ("Time", 121)]);
        let mut fight = with(&puts, (SEVEN - 0x184, words(&[2])));
        fight.push((SEVEN_FIGHT, longs(&[111, 314])));
        let fight = page("PS1", name, &fight).unwrap();
        assert_eq!(mates(&fight), [("Cloud", 7, 111, 314), ("Tifa", 7, 200, 219)]);
        assert_eq!(page("PS1", name, &with(&puts, (SEVEN + 0xb80, long(0)))), None);
        let spain = page("PS1", "Final Fantasy VII (Spain) (Disc 1)", &cloud(0x8009_c7ac));
        assert_eq!(mates(&spain.unwrap())[0].0, "Cloud");
        let fight = with(&cloud(0x8009_c7ac), (0x8009_c7ac - 0x184, words(&[2])));
        // Without the numbers of the fight nobody is there, but the rest stays.
        let spain = page("PS1", "Final Fantasy VII (Spain) (Disc 1)", &fight);
        assert_eq!(mates(&spain.unwrap()), []);
    }

    #[test]
    fn final_fantasy_viii() {
        let name = "Final Fantasy VIII (USA) (Disc 1)";
        let puts = vec![
            (0x8005_f158, words(&[1])),
            (EIGHT_SAVE + 0x18, vec![0x50, 0x63, 0x6d, 0x6c]),
            (EIGHT_SAVE + 0x490, words(&[480])),
            (EIGHT_SAVE + 0x490 + 0x98 * 3, words(&[455])),
            (EIGHT_SAVE + 0xaf4, vec![0, 3, 0xff, 0xff]),
            (EIGHT_SAVE + 0xb0c, long(5000)),
            (EIGHT_SAVE + 0xcd0, long(600)),
        ];
        let walk = page("PS1", name, &puts).unwrap();
        let own = [("Squall", 480), ("Quistis", 455), ("Gil", 5000), ("Time", 10)];
        assert_eq!(numbers(&walk), own);
        let mut fight = with(&puts, (0x8005_f158, words(&[3])));
        fight.extend([
            (EIGHT_FIGHT + 0x172, words(&[300, 501])),
            (EIGHT_FIGHT + 0x1b8, vec![8]),
            (EIGHT_FIGHT + 0x1c3, vec![0]),
        ]);
        assert_eq!(mates(&page("PS1", name, &fight).unwrap()), [("Leon", 8, 300, 501)]);
        assert_eq!(page("PS1", name, &with(&puts, (0x8005_f158, words(&[0])))), None);
    }

    #[test]
    fn final_fantasy_ix() {
        let name = "Final Fantasy IX (Europe) (Disc 1)";
        let vivi = NINE_MATES + 0x90;
        let puts = vec![
            (0x8008_b008, vec![1]),
            (0x8008_b02c, long(3600 * 60)),
            (vivi, vec![0x25, 0x38, 0x45, 0x38, 0xff]),
            (vivi + 11, vec![3]),
            (vivi + 0x10, words(&[90])),
            (vivi + 0x18, words(&[132])),
            (NINE_PARTY, longs(&[0, vivi])),
            (NINE_PARTY + 0x14, long(985)),
        ];
        let walk = page("PS1", name, &puts).unwrap();
        assert_eq!(mates(&walk), [("Vivi", 3, 90, 132)]);
        assert_eq!(numbers(&walk), [("Gil", 985), ("Time", 60)]);
        let mut fight = with(&puts, (0x8008_b008, vec![2]));
        fight.extend([
            (0x8008_bb34, long(0x8010_0000)),
            (0x8010_06fc + 0x24, long(vivi + 0x18)),
            (0x8010_06fc + 0x28, words(&[41])),
        ]);
        assert_eq!(mates(&page("PS1", name, &fight).unwrap()), [("Vivi", 3, 41, 132)]);
        assert_eq!(page("PS1", name, &with(&puts, (0x8008_b008, vec![0]))), None);
    }

    #[test]
    fn final_fantasy_tactics() {
        let name = "Final Fantasy Tactics (USA)";
        let mut puts = vec![
            (TACTICS_GIL, long(2600)),
            (TACTICS_PARTY, vec![1]),
            (TACTICS_PARTY + 0x16, vec![4]),
        ];
        for (unit, team) in [(0, 8u8), (1, 0x10), (2, 0)] {
            let own = TACTICS + unit * 0x1c0;
            puts.extend([
                (own + 5, vec![team]),
                (own + 0x22, vec![4]),
                (own + 0x28, words(&[30, 44])),
                (own + 0x12c, vec![0x1b, 0x24, 0x30, 0x3d, 0x24, 0xfe]),
                (own + 0x183, vec![1]),
            ]);
        }
        let fight = page("PS1", name, &puts).unwrap();
        assert_eq!(mates(&fight), [("Ramza", 4, 30, 44); 2]);
        assert_eq!(numbers(&fight), [("Gil", 2600)]);
        // On the way to the next one something else is there.
        let walk = page("PS1", name, &with(&puts, (TACTICS + 0x183, vec![0x55]))).unwrap();
        assert_eq!(walk.team, []);
        assert_eq!(page("PS1", name, &with(&puts, (TACTICS_PARTY, vec![0]))), None);
    }

    #[test]
    fn metal_gear_solid() {
        let own = |place: u32| -> Puts {
            let mut row = [0xffffu16; 73];
            for (number, value) in
                [(1, 1), (4, 1), (11, 128), (12, 256), (14, 0), (17, 9), (27, 25), (44, 1)]
            {
                row[number] = value;
            }
            [row[50], row[54], row[61]] = [2, 3, 4];
            vec![(place, words(&row[..72]))]
        };
        let name = "Metal Gear Solid (USA) (Disc 1)";
        let base = page("PS1", name, &own(0x800b_7510)).unwrap();
        let first = [("Life", 50), ("Ammo", 9), ("Rations", 2), ("Card level", 3)];
        assert_eq!(numbers(&base), first);
        assert_eq!(done(&base), ["SOCOM", "Gas Mask"]);
        assert!(page("PS1", name, &own(0x800b_7518)).is_some());
        assert!(page("PS1", "Metal Gear Solid (Europe) (Disc 1)", &own(0x800b_5df0)).is_some());
        let integral = "Metal Gear Solid - Integral (Japan) (Disc 1)";
        assert!(page("PS1", integral, &own(0x800b_4d98)).is_some());
        let none = with(&own(0x800b_7510), (0x800b_7510 + 24, words(&[0])));
        assert_eq!(page("PS1", name, &none), None);
    }

    #[test]
    fn silent_hill() {
        let own = |by: i32| {
            let [harry, save] = [moved(HARRY, by), moved(HILL_SAVE, by)];
            vec![
                (harry + 0x48, vec![9, 30, 2]),
                (harry + 0xfc, long(62 << 12 | 5)),
                (save, vec![32, 3, 0, 0, 192, 30, 0, 0, 160, 9]),
                (save + 0xa9, vec![7]),
                (save + 0x288, long(11)),
            ]
        };
        let school = page("PS1", "Silent Hill (USA)", &own(0)).unwrap();
        assert_eq!(school.place, "Midwich Elementary School");
        assert_eq!(numbers(&school)[..3], [("Health", 63), ("Loaded", 9), ("Spare", 30)]);
        assert_eq!(
            numbers(&school)[3..],
            [("Health drinks", 3), ("First aid kits", 0), ("Ampoules", 0)]
        );
        assert!(page("PS1", "Silent Hill (Europe)", &own(-0xa10)).is_some());
        assert!(page("PS1", "Silent Hill (Japan) (Rev 1)", &own(0x2658)).is_some());
        let title = with(&own(0), (HILL_SAVE + 0x288, long(7)));
        assert_eq!(page("PS1", "Silent Hill (USA)", &title), None);
    }

    #[test]
    fn spyro_the_dragon() {
        let name = "Spyro the Dragon (USA)";
        let puts = vec![
            (0x8007_5750, long(5)),
            (0x8007_582c, long(4)),
            (0x8007_5860, long(612)),
            (0x8007_5964, long(2)),
            (0x8007_8bbc, long(3)),
            (0x8006_f414 + 2, vec![3]),
            (0x8006_f438 + 4, words(&[100])),
            (0x8007_72d8 + 8, long(1)),
            (0x8007_7420 + 8, long(56)),
        ];
        let hollow = page("PS1", name, &puts).unwrap();
        assert_eq!(hollow.place, "Dark Hollow");
        let first = [("Health", 3), ("Lives", 4), ("Gems here", 56), ("Dragons here", 1)];
        assert_eq!(numbers(&hollow)[..4], first);
        assert_eq!(numbers(&hollow)[4..], [("Gems", 612), ("Dragons", 5), ("Dragon eggs", 0)]);
        assert_eq!(page("PS1", name, &with(&puts, (0x8007_57d8, long(13)))), None);
        assert_eq!(page("PS1", name, &with(&puts, (0x8007_5714, long(1)))), None);
    }

    #[test]
    fn spyro_2() {
        let name = "Spyro 2 - Ripto's Rage! (USA)";
        let puts = vec![
            (0x8006_6f54, long(3)),
            (0x8006_6fb0, long(6)),
            (0x8006_70cc, long(900)),
            (0x8006_712c, long(5)),
            (0x8006_81c8, long(4)),
            (0x8006_a248, long(2)),
            (0x8006_ac04 + 12, long(210)),
        ];
        let colossus = page("PS1", name, &puts).unwrap();
        assert_eq!((colossus.place.as_str(), colossus.paused), ("Colossus", true));
        let own = [("Health", 2), ("Lives", 5), ("Gems here", 210), ("Gems", 900), ("Orbs", 6)];
        assert_eq!(numbers(&colossus), own);
        assert_eq!(page("PS1", name, &with(&puts, (0x8006_81c8, long(11)))), None);
    }

    #[test]
    fn spyro_3() {
        let own = vec![
            (0x8006_c58c, long(10)),
            (0x8006_c5bc, long(21)),
            (0x8006_c660, long(7)),
            (0x8006_c71c, long(3100)),
            (0x8006_c784, long(8)),
            (0x8007_0300, vec![0x1f, 0, 3]),
            (0x8007_05a8, long(3)),
            (0x8007_1a10 + 40, long(77)),
        ];
        let name = "Spyro - Year of the Dragon (USA)";
        let peak = page("PS1", name, &own).unwrap();
        assert_eq!(peak.place, "Icy Peak");
        assert_eq!((peak.gauges[2].now, peak.gauges[2].most), (77, 500));
        assert_eq!(numbers(&peak)[3..], [("Gems", 3100), ("Dragon eggs", 7)]);
        assert_eq!(page("PS1", name, &with(&own, (0x8006_e344, long(11)))), None);
    }

    #[test]
    fn mega_man_x4() {
        let own = |[player, game, _]: Maverick| {
            vec![
                (player + 0x5c, vec![0x80 | 20]),
                (player + 0xb9, vec![0b101]),
                (game, vec![6, 2]),
                (game + 12, vec![3]),
                (game + 0x44, vec![2, 0, 34]),
                (game + 0x5a, words(&[0x1000])),
            ]
        };
        let name = "Mega Man X4 (USA)";
        let lab = page("PS1", name, &own(FOUR_USA)).unwrap();
        assert_eq!((lab.place.as_str(), lab.paused), ("Bio Lab", true));
        assert_eq!(numbers(&lab), [("Life", 20), ("Lives", 2)]);
        assert_eq!(done(&lab), ["Lightning Web", "Soul Body", "Sub Tank 1"]);
        assert!(page("PS1", "Mega Man X4 (Europe)", &own(FOUR_EUROPE)).is_some());
        let japan = with(&own(FOUR_JAPAN), (FOUR_JAPAN[1] + 0x43, vec![1]));
        assert_eq!(done(&page("PS1", "Rockman X4 (Japan)", &japan).unwrap())[0], "Raijingeki");
        assert_eq!(page("PS1", name, &with(&own(FOUR_USA), (FOUR_USA[1], vec![3]))), None);
        assert_eq!(page("PS1", name, &with(&own(FOUR_USA), (FOUR_USA[2], vec![9]))), None);
    }

    #[test]
    fn mega_man_x5_and_x6() {
        let game = 0x800d_1c00;
        let puts = vec![
            (0x8009_a0fc, vec![30]),
            (game, vec![9]),
            (game + 0x44, vec![1, 2, 0, 32, 34]),
            (game + 0x7e, words(&[0xc000])),
        ];
        let zero = page("PS1", "Mega Man X5 (USA)", &puts).unwrap();
        assert_eq!((zero.gauges[0].now, zero.gauges[0].most), (30, 34));
        assert_eq!(done(&zero), ["Weapon Tank", "EX Tank"]);
        assert_eq!(page("PS1", "Mega Man X5 (USA)", &with(&puts, (0x8009_a426, vec![1]))), None);
        let game = 0x800c_cf18;
        let puts = vec![
            (0x8009_70e8 + 0x5c, vec![12]),
            (game, vec![9]),
            (game + 0x39, vec![3]),
            (game + 0x5b, vec![32, 32]),
            (game + 0xd2, words(&[450])),
        ];
        let x = page("PS1", "Mega Man X6 (Europe)", &puts).unwrap();
        assert_eq!(numbers(&x), [("Life", 12), ("Lives", 3), ("Nightmare Souls", 450)]);
        assert_eq!(page("PS1", "Mega Man X6 (Europe)", &with(&puts, (game, vec![6]))), None);
    }

    #[test]
    fn xenogears() {
        let name = "Xenogears (USA) (Disc 1)";
        let citan = GEARS + 0x26c + 2 * 0xa4;
        let puts = vec![
            (0x8005_92c0, long(1)),
            (0x8006_2590, longs(&[2, 0xff, 0xff])),
            (GEARS + 0x1924, long(350)),
            (citan + 0x4c, words(&[70, 95])),
            (citan + 0x62, vec![5]),
        ];
        let walk = page("PS1", name, &puts).unwrap();
        assert_eq!(mates(&walk), [("Citan", 5, 70, 95)]);
        assert_eq!(numbers(&walk), [("Gold", 350)]);
        let fight = page("PS1", name, &with(&puts, (0x8005_92c0, long(2)))).unwrap();
        assert_eq!((fight.team.len(), fight.gauges.len()), (0, 1));
        assert_eq!(page("PS1", name, &with(&puts, (0x8005_92c0, long(6)))), None);
    }

    #[test]
    fn vagrant_story() {
        let name = "Vagrant Story (USA)";
        let puts = vec![(0x8006_1074, long(500)), (0x8011_fa58, words(&[180, 250, 40, 50, 13]))];
        let ashley = page("PS1", name, &puts).unwrap();
        assert_eq!(numbers(&ashley), [("HP", 180), ("MP", 40), ("Risk", 13)]);
        assert_eq!(page("PS1", name, &with(&puts, (0x8006_1074, long(0)))), None);
    }

    #[test]
    fn parasite_eve() {
        let name = "Parasite Eve (USA) (Disc 1)";
        let puts = vec![
            (0x800a_76bc, long(60 * 60 * 61)),
            (0x800b_8a2c, words(&[66])),
            (0x800b_8a3c, words(&[90])),
            (0x800c_0e06, words(&[90, 80, 3])),
        ];
        let aya = page("PS1", name, &puts).unwrap();
        assert_eq!(numbers(&aya), [("HP", 66), ("Level", 4), ("Time", 61)]);
        assert_eq!(page("PS1", name, &with(&puts, (0x800c_0e06, words(&[0])))), None);
    }

    #[test]
    fn digimon_world() {
        let own = |[who, raised, bits, hour, minute, day, _]: Partner| {
            vec![
                (who, long(3)),
                (who + 0x38, words(&[90, 80, 70, 60])),
                (who + 0x48, words(&[900, 800, 850, 640])),
                (raised + 0x42, words(&[15])),
                (raised + 0x4a, words(&[4])),
                (bits, long(1200)),
                (hour, words(&[13])),
                (minute, words(&[5])),
                (day, words(&[9])),
            ]
        };
        for (name, places) in [
            ("Digimon World (USA)", PARTNER_USA),
            ("Digimon World (Europe)", PARTNER_EUROPE),
            ("Digimon World (Japan)", PARTNER_JAPAN),
        ] {
            let partner = page("PS1", name, &own(places)).unwrap();
            assert_eq!(numbers(&partner)[..3], [("HP", 850), ("MP", 640), ("Bits", 1200)]);
            assert_eq!(numbers(&partner)[3..5], [("Clock", 785), ("Day", 9)]);
            assert_eq!(numbers(&partner)[5..8], [("Age", 4), ("Weight", 15), ("Offense", 90)]);
            assert_eq!(page("PS1", name, &with(&own(places), (places[0], long(0)))), None);
        }
    }

    #[test]
    fn brave_fencer_musashi() {
        for (name, own) in [
            ("Brave Fencer Musashi (USA)", 0x8007_8e8c),
            ("Brave Fencer Musashiden (Japan)", 0x8007_7fec),
        ] {
            let puts = vec![
                (own, words(&[155])),
                (own + 0x20, words(&[2])),
                (own + 0x25, vec![13]),
                (own + 0x26, words(&[150, 136, 150, 91])),
            ];
            let day = page("PS1", name, &puts).unwrap();
            assert_eq!(numbers(&day), [("HP", 136), ("BP", 91), ("Money", 1550), ("Day", 2)]);
            assert_eq!(page("PS1", name, &with(&puts, (own + 0x26, words(&[0])))), None);
        }
    }

    #[test]
    fn legend_of_mana() {
        for (name, save) in [
            ("Legend of Mana (USA)", 0x8004_2fd8),
            ("Seiken Densetsu - Legend of Mana (Japan)", 0x8004_3140),
        ] {
            let puts = vec![
                (save + 0x2c, longs(&[7000, 60 * 60 * 45])),
                (save + 0x2e5, vec![6]),
                (save + 0x5f0, vec![1]),
                (save + 0x610, vec![12]),
                (save + 0x614, words(&[188])),
            ];
            let own = [("Level", 12), ("Max HP", 188), ("Lucre", 7000), ("Lands", 6), ("Time", 45)];
            assert_eq!(numbers(&page("PS1", name, &puts).unwrap()), own);
            assert_eq!(page("PS1", name, &with(&puts, (save + 0x5f0, vec![0]))), None);
        }
    }

    #[test]
    fn tomba() {
        for (name, save, own) in [
            ("Tomba! (USA)", 0x8009_bcc8, 0x800a_5430),
            ("Ore no Tomba (Japan)", 0x8009_e508, 0x800a_7c10),
        ] {
            let puts = vec![
                (save, words(&[3])),
                (save + 8, longs(&[5000, 12_300])),
                (save + 0x10, vec![4, 5]),
                (own, words(&[2])),
            ];
            let village = page("PS1", name, &puts).unwrap();
            assert_eq!(numbers(&village), [("Vitality", 2), ("AP", 12_300)]);
            assert_eq!(page("PS1", name, &with(&puts, (save + 0x11, vec![0]))), None);
        }
    }
}

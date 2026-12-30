//! Nintendo 64. The memory is at `80000000`, larger half of a number first.
//!
//! Many of these games were sold in more than one state, and each keeps things somewhere else. Where
//! the name of the file can't tell them apart, a sheet looks at every place that it could be.

use super::super::sheet::Region::{America, Europe, Japan};
use super::super::{Bus, Gauge, Goal, Mate, Memory, Page, Part, Sheet, Stock};
use super::once;

const N64: &[&str] = &["N64"];

pub(super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Super Mario 64",
        systems: N64,
        titles: &["mario 64"],
        bus: Bus::N64,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, MARIO_USA),
        read: |memory| mario(memory, MARIO, 0xf0),
        source: "github.com/n64decomp/sm64, include/types.h, and \
                 github.com/n64hub/super-mario-64-recomp, syms/sm64.us.datasyms.toml",
    },
    Sheet {
        name: "Super Mario 64",
        systems: N64,
        titles: &["mario 64"],
        bus: Bus::N64,
        regions: &[Europe],
        codes: &[],
        ask: |memory| once(memory, &[(0x8030_9430, 0xd8)]),
        read: |memory| mario(memory, 0x8030_9430, 0xc8),
        source: "github.com/n64decomp/sm64, include/types.h, and \
                 github.com/SM64-TAS-ABC/STROOP, \
                 STROOP/Structs/Configurations/MarioConfig.cs",
    },
    Sheet {
        name: "Super Mario 64",
        systems: N64,
        titles: &["mario 64"],
        bus: Bus::N64,
        regions: &[Japan],
        codes: &[],
        ask: |memory| once(memory, &[(0x8033_9e00, 0x100), (0x8033_a756, 2)]),
        read: |memory| mario(memory, 0x8033_9e00, 0xf0),
        source: "github.com/n64decomp/sm64, include/types.h, and \
                 github.com/SM64-TAS-ABC/STROOP, STROOP/Config/MiscData.xml",
    },
    Sheet {
        name: "The Legend of Zelda: Ocarina of Time",
        systems: N64,
        titles: &[
            "zelda ocarina of time",
            "ocarina of time",
            "zelda no densetsu toki no ocarina",
            "legend of zelda ocarina of time master quest",
        ],
        bus: Bus::N64,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| link(memory, OCARINAS, b"ZELDAZ", 0x1c, OCARINA),
        read: ocarina,
        source: "github.com/zeldaret/oot, include/save.h and include/tables/entrance_table.h, and \
                 github.com/glankk/gz, lib/liboot-1.0.a, 1.1 and 1.2",
    },
    Sheet {
        name: "The Legend of Zelda: Majora's Mask",
        systems: N64,
        titles: &["zelda majoras mask", "majoras mask", "zelda no densetsu mujura no kamen"],
        bus: Bus::N64,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| link(memory, MAJORAS, b"ZELDA3", 0x24, MAJORA),
        read: majora,
        source: "github.com/zeldaret/mm, include/z64save.h and include/z64scene.h, and \
                 github.com/krimtonz/kz, lib/libNZSE.a, libNZSJ.a and libNZSJ10.a",
    },
    Sheet {
        name: "Paper Mario",
        systems: N64,
        titles: &[],
        bus: Bus::N64,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, PAPER_USA),
        read: |memory| {
            // In the world, in a fight, and on the pages between them.
            matches!(memory.word(0x8015_1700)?, 4 | 5 | 7..=11)
                .then(|| paper(memory, 0x8007_4024, 0x8010_f290))?
        },
        source: "github.com/pmret/papermario, include/common_structs.h and ver/us/symbol_addrs.txt",
    },
    Sheet {
        name: "Paper Mario",
        systems: N64,
        titles: &["mario story"],
        bus: Bus::N64,
        regions: &[Japan],
        codes: &[],
        ask: |memory| once(memory, &[(0x8007_4074, 0x18), (0x8010_f450, 0x74), (0x8010_f6de, 1)]),
        read: |memory| paper(memory, 0x8007_4004, 0x8010_f450),
        source: "github.com/pmret/papermario, include/common_structs.h and ver/jp/symbol_addrs.txt",
    },
    Sheet {
        name: "Banjo-Kazooie",
        systems: N64,
        titles: &["banjo kazooie rare"],
        bus: Bus::N64,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &[(0x8038_3301, 1), (0x8038_5f30, 0xb0)]),
        read: banjo,
        source: "github.com/n64decomp/banjo-kazooie, src/core2/code_BEF20.c and code_9A740.c, and \
                 github.com/BanjoRecomp/BanjoRecompSyms, bk.us.rev0.datasyms.toml",
    },
    Sheet {
        name: "Mario Kart 64",
        systems: N64,
        titles: &[],
        bus: Bus::N64,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, KART),
        read: kart,
        source: "github.com/n64decomp/mk64, include/common_structs.h and include/defines.h, and \
                 github.com/sonicdcer/MarioKart64RecompSyms, mk64.us.datasyms.toml",
    },
    Sheet {
        name: "Star Fox 64",
        systems: N64,
        titles: &["starfox 64", "lylat wars"],
        bus: Bus::N64,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: fox_ask,
        read: fox,
        source: "github.com/sonicdcer/sf64, include/context.h and sf64player.h and \
                 linker_scripts/eu and jp, and github.com/sonicdcer/Starfox64RecompSyms",
    },
    Sheet {
        name: "Diddy Kong Racing",
        systems: N64,
        titles: &[],
        bus: Bus::N64,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: diddy_ask,
        read: diddy,
        source: "github.com/DavidSM64/Diddy-Kong-Racing, include/structs.h and ver/symbols",
    },
    Sheet {
        name: "GoldenEye 007",
        systems: N64,
        titles: &["goldeneye", "golden eye 007", "007 goldeneye"],
        bus: Bus::N64,
        regions: &[America],
        codes: &[],
        ask: |memory| agent_ask(memory, 0x8007_9ce0, 0x8004_8164, 0x89c),
        read: |memory| agent(memory, 0x8007_9ce0, 0x8004_8164, 0x89c, 0xe0, MISSIONS),
        source: "github.com/n64decomp/007, src/game/bondview.h and src/bondconstants.h, and \
                 github.com/cblock85/GoldenEye64Recomp, data_dump.toml",
    },
    Sheet {
        name: "Perfect Dark",
        systems: N64,
        titles: &[],
        bus: Bus::N64,
        regions: &[America],
        codes: &[],
        ask: |memory| agent_ask(memory, 0x8009_a024, 0x8009_a474, 0x858),
        read: |memory| agent(memory, 0x8009_a024, 0x8009_a474, 0x858, 0xf0, STAGES),
        source: "github.com/n64decomp/perfect_dark, src/include/types.h and constants.h, and \
                 github.com/n64hub/perfect-dark-recomp, syms/data_dump.toml",
    },
    Sheet {
        name: "Kirby 64: The Crystal Shards",
        systems: N64,
        titles: &["kirby 64"],
        bus: Bus::N64,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &[(0x800b_e4f0, 0x18), (0x800d_6e4c, 0x18)]),
        read: kirby,
        source: "github.com/kirby64ret/kirby64, src/ovl1/game.c and tools/symbol_addrs.txt",
    },
    Sheet {
        name: "Harvest Moon 64",
        systems: N64,
        titles: &[],
        bus: Bus::N64,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, HARVEST),
        read: harvest,
        source: "github.com/harvestwhisperer/hm64-decomp, src/game/time.h and \
                 config/us/symbol_addrs.txt",
    },
    Sheet {
        name: "Super Smash Bros.",
        systems: N64,
        titles: &["super smash brothers", "super smash bros 64"],
        bus: Bus::N64,
        regions: &[America],
        codes: &[],
        ask: smash_ask,
        read: smash,
        source: "github.com/VetriTheRetri/ssb-decomp-re, src/sc/sctypes.h and \
                 symbols/symbols_us.txt",
    },
];

/// One of many short names in a row.
pub(super) fn listed(names: &'static str, number: usize) -> Option<&'static str> {
    names.split('|').nth(number)
}

/// The last of these that starts at this number or before. Three hexadecimal digits lead each.
fn starting_at(names: &'static str, number: u32) -> Option<&'static str> {
    names
        .split('|')
        .filter_map(|name| Some((u32::from_str_radix(name.get(..3)?, 16).ok()?, name.get(3..)?)))
        .take_while(|(from, _)| *from <= number)
        .last()
        .map(|(_, name)| name)
}

/// A place that the game wrote down, if so many bytes of memory are there.
fn pointer(memory: &Memory, at: u32, count: u32) -> Option<u32> {
    let to = memory.long(at)?;
    let most = 0x8080_0000 - count;
    ((0x8000_0400..=most).contains(&to) && to % 4 == 0).then_some(to)
}

fn moved(from: u32, by: i32) -> u32 {
    from.wrapping_add_signed(by)
}

/// How much of 1 this is, in hundredths. The console keeps such numbers as fractions.
fn percent(memory: &Memory, at: u32, most: f32) -> Option<u32> {
    let part = f32::from_bits(memory.long(at)?);
    (0.0..=most).contains(&part).then(|| (part * 100.0).round() as u32)
}

const MARIO: u32 = 0x8033_b170;
const MARIO_USA: &[Part] =
    &[(MARIO, 0x100), (0x8033_bac6, 2), (0x8032_d5f0, 4), (0x8032_ddf4, 2), (0x8020_7700, 0x1c0)];

const COURSES: &str = "Peach's Castle|Bob-omb Battlefield|Whomp's Fortress|Jolly Roger Bay|\
    Cool, Cool Mountain|Big Boo's Haunt|Hazy Maze Cave|Lethal Lava Land|Shifting Sand Land|\
    Dire, Dire Docks|Snowman's Land|Wet-Dry World|Tall, Tall Mountain|Tiny-Huge Island|\
    Tick Tock Clock|Rainbow Ride|Bowser in the Dark World|Bowser in the Fire Sea|\
    Bowser in the Sky|The Princess's Secret Slide|Cavern of the Metal Cap|\
    Tower of the Wing Cap|Vanish Cap under the Moat|Wing Mario over the Rainbow|\
    The Secret Aquarium";

/// Where Mario is, and how far behind that the line above the game is.
fn mario(memory: &Memory, own: u32, line: u32) -> Option<Page> {
    // Nothing is above the game on the title and at the end, and somebody else plays a demo.
    if memory.word(own + line + 10)? & 7 != 7
        || memory.long(own + 0x0c)? == 0
        || pointer(memory, own + 0x88, 0x260).is_none()
        || memory.long(0x8032_d5f0).is_some_and(|demo| demo != 0)
    {
        return None;
    }
    let (lives, coins) = (memory.byte(own + 0xad)?, memory.word(own + 0xa8)?);
    let (stars, power) = (memory.word(own + 0xaa)?, memory.word(own + 0xae)? >> 8);
    if lives > 100 || coins > 999 || stars > 120 || power > 8 {
        return None;
    }
    let mut gauges = vec![
        Gauge::bar("Power", power, 8u8),
        Gauge::of("Stars", stars, 120u8),
        Gauge::count("Coins", coins),
        Gauge::count("Lives", lives),
    ];
    let mut place = String::new();
    let mut goals = Vec::new();
    if let Some(course) = memory.word(0x8033_bac6).or_else(|| memory.word(0x8033_a756)) {
        listed(COURSES, usize::from(course))?.clone_into(&mut place);
        let file = memory.word(0x8032_ddf4).filter(|file| (1..=4).contains(file));
        if let Some(file) = file {
            let save = 0x8020_7700 + 0x70 * u32::from(file - 1);
            if (1..=15).contains(&course) {
                let here = memory.byte(save + 0x0b + u32::from(course))? & 0x7f;
                gauges.insert(2, Gauge::of("Stars here", here.count_ones(), 7u8));
            }
            let flags = memory.long(save + 8)?;
            let names = ["Wing Cap", "Metal Cap", "Vanish Cap", "Basement key", "Upstairs key"];
            // A key is gone from the list once its door is open.
            let bits = [0x02, 0x04, 0x08, 0x50, 0xa0];
            goals = goals_of(names.into_iter().zip(bits), flags);
        }
    }
    Some(Page { place, gauges, goals, ..Page::default() })
}

/// What was collected, by bits of which one has to be there.
fn goals_of(names: impl IntoIterator<Item = (&'static str, u32)>, has: u32) -> Vec<Goal> {
    names.into_iter().map(|(name, bit)| Goal { name, done: has & bit != 0 }).collect()
}

/// Where the save of the running game is, by its first letters, in every edition.
type Saves = &'static [(u32, u32)];

/// The three American and Japanese states, the two European ones, and those of the GameCube disc.
/// How the game runs stands so far behind the first.
const OCARINAS: Saves = &[
    (0x8011_a5d0, 0x135c),
    (0x8011_a790, 0x135c),
    (0x8011_ac80, 0x135c),
    (0x8011_83d0, 0x135c),
    (0x8011_8410, 0x135c),
    (0x8011_b148, 0x135c),
    (0x8011_8958, 0x135c),
];
/// America, Europe in two states, America on the GameCube disc, and Japan in two states.
const MAJORAS: Saves = &[
    (0x801e_f670, 0x3ca8),
    (0x801e_6b50, 0x3ca8),
    (0x801e_6ef0, 0x3ca8),
    (0x801e_d830, 0x3ca8),
    (0x801e_f460, 0x3bd8),
    (0x801e_f710, 0x3bd8),
];
const OCARINA: usize = 0xd4;
const MAJORA: usize = 0xe0;

fn saved(memory: &Memory, saves: Saves, letters: &[u8], at: u32) -> Option<(u32, u32)> {
    saves
        .iter()
        .copied()
        .find(|(save, _)| memory.bytes(save + at, letters.len()).is_some_and(|own| own == letters))
}

fn link(memory: &Memory, saves: Saves, letters: &[u8], at: u32, most: usize) -> Vec<Part> {
    if !memory.has(saves[0].0 + at) {
        return saves.iter().map(|(save, _)| (save + at, letters.len())).collect();
    }
    match saved(memory, saves, letters, at) {
        Some((save, mode)) => once(memory, &[(save, most), (save + mode, 4)]),
        None => Vec::new(),
    }
}

/// The hearts, magic and rupees that both games keep in the same order.
fn hero(memory: &Memory, health: u32) -> Option<Vec<Gauge>> {
    let (most, now) = (memory.word(health)?, memory.word(health + 2)?);
    let (level, magic) = (memory.byte(health + 4)?, memory.byte(health + 5)?);
    if !(16..=320).contains(&most) || most % 16 != 0 || now > most || level > 2 {
        return None;
    }
    let mut gauges = vec![Gauge::hearts(now, most, 16)];
    if level > 0 {
        gauges.push(Gauge::bar("Magic", magic.min(level * 0x30), level * 0x30));
    }
    Some(gauges)
}

/// A few places, each from this number on until the next one.
const HYRULE: &str = "000Deku Tree|004Dodongo's Cavern|008Gerudo Training Ground|00cForest Temple|010Water Temple|\
    014Hyrule|028Inside Jabu-Jabu|02dRoyal Family's Tomb|033Market|037Shadow Temple|\
    03bShooting Gallery|03fGrotto|043Lakeside Laboratory|047Hyrule|04bFairy's Fountain|\
    04fLon Lon Ranch|053Temple of Time|063Treasure Chest Shop|067Back Alley|\
    06bChamber of the Sages|072Potion Shop|076Hyrule Castle|07aCastle Courtyard|07eMarket|\
    082Spirit Temple|088Ice Cavern|08dSpirit Temple|094Hyrule|098Bottom of the Well|\
    09cKokiri Forest|0a0Hyrule|0adBack Alley|0b1Market|0b6Hyrule|0b7Bazaar|0bbLink's House|\
    0c1Kokiri Shop|0c5Dodongo's Cavern|0c9Kokiri Forest|0cdHyrule Field|0dbKakariko Village|\
    0e4Graveyard|0eaZora's River|0eeKokiri Forest|0fcSacred Forest Meadow|102Lake Hylia|\
    108Zora's Domain|10eZora's Fountain|117Gerudo Valley|11eLost Woods|123Desert Colossus|\
    129Gerudo's Fortress|130Haunted Wasteland|134Ganon's Tower|138Hyrule Castle|\
    13aGanon's Castle|13dDeath Mountain Trail|147Death Mountain Crater|14dGoron City|\
    153Zora's Domain|157Lon Lon Ranch|165Fire Temple|169Forest Temple|16dShooting Gallery|\
    171Temple of Time|175Fire Temple|179Ganon's Tower|17dHyrule Field|191Kakariko Village|\
    199Zora's River|1a1Zora's Domain|1a5Gerudo Valley|1a9Lost Woods|1b5Ganon's Tower|\
    1b9Death Mountain Trail|1c1Goron City|1c5Lakeside Laboratory|1c9Ganon's Castle|1cdMarket|\
    1d9Zora's River|1e1Desert Colossus|1f9Hyrule Field|201Kakariko Village|205Graveyard|\
    209Kokiri Forest|215Sacred Forest Meadow|219Lake Hylia|221Zora's Fountain|229Gerudo Valley|\
    231Gerudo's Fortress|23dHyrule Castle|23fGanon's Castle|241Hyrule Castle|\
    242Death Mountain Trail|246Death Mountain Crater|24eForest Temple|252Deku Tree|\
    256Ganon's Tower|25aMarket|266Kokiri Forest|26eMarket|272Link's House|276Market|\
    27aHyrule Field|286Kokiri Forest|28aHyrule Field|296Castle Courtyard|29aBack Alley|\
    29eMarket|2a6Kakariko Village|2aaGerudo's Fortress|2aeLon Lon Ranch|2b2Shadow Temple|\
    2baGerudo's Fortress|2caTemple of Time|2ceChamber of the Sages|2d2Gerudo's Fortress|\
    2e2Lon Lon Ranch|2eaShooting Gallery|2eeSacred Forest Meadow|2efHyrule|2f0Shooting Gallery|\
    2f5Spirit Temple|2f9Lon Lon Ranch|2fdKakariko Village|301Inside Jabu-Jabu|305Fire Temple|\
    309Lake Hylia|30dGraveyard|311Hyrule Field|315Great Fairy's Fountain|31cGrave|\
    320Temple of Time|328Zora's Domain|32cGanon's Castle|338Kokiri Forest|340Hyrule Castle|\
    342Ganon's Castle|344Hyrule Castle|345Kakariko Village|355Graveyard|365Haunted Wasteland|\
    36dFairy's Fountain|371Great Fairy's Fountain|378Lon Lon Ranch|37cGoron Shop|380Zora Shop|\
    384Potion Shop|38cBack Alley|390Bombchu Shop|394Zora's Fountain|398Back Alley|\
    39cImpa's House|3a0Gerudo Valley|3a4Gerudo's Fortress|3b8Market|3c0Back Alley|\
    3c4Zora's Domain|3c8Lake Hylia|3d0Gerudo Valley|3d4Zora's Fountain|3dcGanon's Tower|\
    3e8Potion Shop|3f0Spirit Temple|3fcGoron City|400Castle Courtyard|407Inside Jabu-Jabu|\
    40bDodongo's Cavern|40fDeku Tree|413Shadow Temple|417Water Temple|41bGanon's Tower|\
    423Water Temple|427Ganon's Tower|42fLon Lon Ranch|433Mido's House|437Saria's House|\
    43bBack Alley|43fGanon's Castle|443Kokiri Forest|44bKakariko Village|44fWindmill|\
    457Kokiri Forest|45bDeath Mountain Trail|45fFishing Pond|463Kakariko Village|\
    467Inside Ganon's Castle|472Temple of Time|476Hyrule Field|47aDeath Mountain Trail|\
    47eHyrule Castle|480Ganon's Castle|482Death Mountain Crater|486Thieves' Hideout|\
    4b6Ganon's Tower|4baGanon's Castle|4beGreat Fairy's Fountain|4c6Lost Woods|4caLon Lon Ranch|\
    4d2Lost Woods|4e2Goron City|4e6Lake Hylia|4eaShadow Temple|4eeKakariko Village|\
    4f2Great Fairy's Fountain|4f6Death Mountain Crater|4faHyrule Castle|4fcGanon's Castle|\
    4feHyrule Castle|4ffKakariko Village|503Windmill|507Bombchu Bowling Alley|50bGraveyard|\
    50fHyrule Field|513Kakariko Village|517Ganon's Castle|520Hyrule|524Ganon's Castle|\
    528Bombchu Shop|52cBazaar|530Happy Mask Shop|534Inside Ganon's Castle|550House of Skulltula|\
    554Kakariko Village|558Lon Lon Ranch|560Lake Hylia|564Death Mountain Crater|568Graveyard|\
    56cInside Ganon's Castle|570Thieves' Hideout|574Royal Family's Tomb|\
    578Great Fairy's Fountain|57cDesert Colossus|580Graveyard|584Forest Temple|\
    588Great Fairy's Fountain|58cTemple of Time|594Hyrule Field|598Grotto|5c8Impa's House|\
    5ccBottom of the Well|5d0Lon Lon Ranch|5d8Ice Cavern|5dcKakariko Village|5e0Lost Woods|\
    5e4Lon Lon Ranch|5e8Kokiri Forest|5ecSpirit Temple|5f0Castle Courtyard|5f4Temple of Time|\
    5f8Gerudo's Fortress|5fcGrotto|600Sacred Forest Meadow|604Lake Hylia|\
    608Sacred Forest Meadow|60cLake Hylia|610Desert Colossus";

/// The dungeons that have small keys, and where the game counts them.
const KEYS: [(&str, u32); 9] = [
    ("Forest Temple", 3),
    ("Fire Temple", 4),
    ("Water Temple", 5),
    ("Spirit Temple", 6),
    ("Shadow Temple", 7),
    ("Bottom of the Well", 8),
    ("Gerudo Training Ground", 11),
    ("Thieves' Hideout", 12),
    ("Inside Ganon's Castle", 13),
];

fn ocarina(memory: &Memory) -> Option<Page> {
    let (save, mode) = saved(memory, OCARINAS, b"ZELDAZ", 0x1c)?;
    let (at, word) = (|own: u32| memory.byte(save + own), |own: u32| memory.word(save + own));
    // The title and the list of saves have numbers of their own.
    if memory.long(save + mode)? != 0 {
        return None;
    }
    let mut gauges = hero(memory, save + 0x2e)?;
    gauges.push(Gauge::count("Rupees", word(0x34)?));
    let place = starting_at(HYRULE, memory.long(save)?).unwrap_or("Hyrule");
    if let Some((_, dungeon)) = KEYS.iter().find(|(name, _)| *name == place) {
        gauges.push(Gauge::count("Small keys", at(0xbc + dungeon).filter(|keys| *keys < 100)?));
    }
    // Each of these is only there once Link has the thing that it is for.
    for (name, slot) in
        [("Bombs", 2), ("Arrows", 3), ("Deku Sticks", 0), ("Deku Nuts", 1), ("Bombchu", 8)]
    {
        if at(0x74 + slot)? != 0xff {
            gauges.push(Gauge::count(name, at(0x8c + slot)?));
        }
    }
    let skulltulas = word(0xd0)?;
    if (1..=100).contains(&skulltulas) {
        gauges.push(Gauge::of("Gold Skulltulas", skulltulas, 100u8));
    }
    let names = [
        ("Kokiri's Emerald", 18),
        ("Goron's Ruby", 19),
        ("Zora's Sapphire", 20),
        ("Light", 5),
        ("Forest", 0),
        ("Fire", 1),
        ("Water", 2),
        ("Spirit", 3),
        ("Shadow", 4),
    ];
    let mut goals = goals_of(names.map(|(name, bit)| (name, 1 << bit)), memory.long(save + 0xa4)?);
    for (name, slot) in [
        ("Ocarina", 7),
        ("Slingshot", 6),
        ("Boomerang", 12),
        ("Bow", 3),
        ("Hookshot", 9),
        ("Hammer", 15),
        ("Lens of Truth", 13),
    ] {
        goals.push(Goal { name, done: at(0x74 + slot)? != 0xff });
    }
    Some(Page { place: place.to_owned(), gauges, goals, ..Page::default() })
}

const TERMINA: &str = "Mayor's Residence|Majora's Lair|Magic Hags' Potion Shop|Ranch House|\
    Honey and Darling's Shop|Beneath the Graveyard|Southern Swamp|Curiosity Shop|||Grottos||||||\
    Ikana Canyon|Pirates' Fortress|Milk Bar|Stone Tower Temple|Treasure Chest Shop|\
    Stone Tower Temple|Clock Tower Rooftop|Lost Woods|Woodfall Temple|Path to Mountain Village|\
    Ikana Castle|Deku Scrub Playground|Odolwa's Lair|Town Shooting Gallery|Snowhead Temple|\
    Milk Road|Pirates' Fortress|Swamp Shooting Gallery|Pinnacle Rock|Fairy Fountain|\
    Swamp Spider House|Oceanside Spider House|Astral Observatory|Moon Deku Trial|Deku Palace|\
    Mountain Smithy|Termina Field|Post Office|Marine Research Lab|Dampe's House||Goron Shrine|\
    Zora Hall|Trading Post|Romani Ranch|Twinmold's Lair|Great Bay Coast|Zora Cape|Lottery Shop||\
    Pirates' Fortress|Fisherman's Hut|Goron Shop|Deku King's Chamber|Moon Goron Trial|\
    Road to Southern Swamp|Doggy Racetrack|Cucco Shack|Ikana Graveyard|Goht's Lair|\
    Southern Swamp|Woodfall|Moon Zora Trial|Goron Village|Great Bay Temple|Waterfall Rapids|\
    Beneath the Well|Zora Hall Rooms|Goron Village|Goron Graveyard|Sakon's Hideout|\
    Mountain Village|Ghost Hut|Deku Shrine|Road to Ikana|Swordsman's School|Music Box House|\
    Igos du Ikana's Lair|Tourist Information|Stone Tower|Stone Tower|Mountain Village|\
    Path to Snowhead|Snowhead|Path to Goron Village|Path to Goron Village|Gyorg's Lair|\
    Secret Shrine|Stock Pot Inn|Great Bay Cutscene|Clock Tower|Woods of Mystery|Lost Woods|\
    Moon Link Trial|The Moon|Bomb Shop|Giants' Chamber|Gorman Track|Goron Racetrack|\
    East Clock Town|West Clock Town|North Clock Town|South Clock Town|Laundry Pool";

fn majora(memory: &Memory) -> Option<Page> {
    let (save, mode) = saved(memory, MAJORAS, b"ZELDA3", 0x24)?;
    let word = |own: u32| memory.word(save + own);
    if memory.long(save + mode)? != 0 {
        return None;
    }
    let mut gauges = hero(memory, save + 0x34)?;
    gauges.push(Gauge::count("Rupees", word(0x3a)?));
    let day = memory.long(save + 0x18)? % 5;
    if (1..=3).contains(&day) {
        gauges.push(Gauge::of("Day", day, 3u8));
        // The whole day is 0x10000, and a clock of hours and minutes looks like one of minutes.
        gauges.push(Gauge::clock("Time", u32::from(word(0x0c)?) * 1440 / 0x1_0000));
    }
    let masks = memory.bytes(save + 0x88, 24)?.iter().filter(|mask| **mask != 0xff).count();
    gauges.push(Gauge::of("Masks", masks as u32, 24u8));
    let names = [
        ("Odolwa", 0),
        ("Goht", 1),
        ("Gyorg", 2),
        ("Twinmold", 3),
        ("Song of Time", 12),
        ("Song of Healing", 13),
        ("Song of Soaring", 15),
        ("Epona's Song", 14),
        ("Song of Storms", 16),
        ("Sonata of Awakening", 6),
        ("Goron Lullaby", 7),
        ("New Wave Bossa Nova", 8),
        ("Elegy of Emptiness", 9),
        ("Oath to Order", 10),
        ("Bombers' Notebook", 18),
    ];
    let goals = goals_of(names.map(|(name, bit)| (name, 1 << bit)), memory.long(save + 0xbc)?);
    let scene = memory.long(save)? >> 9 & 0x7f;
    let place = listed(TERMINA, scene as usize).filter(|name| !name.is_empty());
    Some(Page { place: place.unwrap_or("Termina").to_owned(), gauges, goals, ..Page::default() })
}

const PAPER_USA: &[Part] =
    &[(0x8007_4094, 0x18), (0x8010_f290, 0x74), (0x8010_f51e, 1), (0x8015_1700, 2)];

const PAPER_PLACES: &str = "Goomba Village|Toad Town|Toad Town Tunnels|Inside the Whale|\
    Princess Peach's Castle|Shooting Star Summit|Koopa Village|Koopa Bros. Fortress|\
    Mt. Rugged|Dry Dry Outpost|Dry Dry Desert|Dry Dry Ruins|Forever Forest|Boo's Mansion|\
    Gusty Gulch|Tubba Blubba's Castle|Shy Guy's Toy Box|Jade Jungle|Mt. Lavalava|\
    Flower Fields|Shiver City|Crystal Palace|Bowser's Castle|Peach's Castle Grounds||\
    Playroom";

/// Where the state of the game and that of Mario are.
fn paper(memory: &Memory, game: u32, own: u32) -> Option<Page> {
    let at = |far: u32| memory.byte(own + far);
    // The game plays a few places on its own when nobody starts it.
    if memory.byte(game + 0x71)? != 0 {
        return None;
    }
    let area = usize::from(memory.word(game + 0x86)?);
    let place = listed(PAPER_PLACES, area).filter(|place| !place.is_empty())?;
    let (health, most) = (at(2)?, at(3)?);
    let (flowers, most_flowers) = (at(5)?, at(6)?);
    let (coins, pieces, points) = (memory.word(own + 0x0c)?, at(0x0f)?, at(0x10)?);
    let level = at(9)?;
    if !(5..=99).contains(&most)
        || health > most
        || flowers > most_flowers
        || most_flowers > 99
        || coins > 999
        || pieces > 160
        || points > 100
        || !(1..=27).contains(&level)
    {
        return None;
    }
    let gauges = vec![
        Gauge::bar("HP", health, most),
        Gauge::bar("FP", flowers, most_flowers),
        Gauge::count("Coins", coins),
        Gauge::of("Star Points", points, 100u8),
        Gauge::count("Star Pieces", pieces),
        Gauge::count("Level", level),
        Gauge::of("Star Spirits", at(0x28e)?.min(7), 7u8),
    ];
    let names = [
        ("Goombario", 1),
        ("Kooper", 2),
        ("Bombette", 3),
        ("Parakarry", 4),
        ("Bow", 9),
        ("Watt", 6),
        ("Sushie", 7),
        ("Lakilester", 8),
    ];
    let goals = names
        .into_iter()
        .map(|(name, mate)| Some(Goal { name, done: at(0x14 + 8 * mate)? != 0 }))
        .collect::<Option<_>>()?;
    let paused = memory.word(0x8015_1700).is_some_and(|mode| matches!(mode, 10 | 11));
    Some(Page { place: place.to_owned(), gauges, goals, paused, ..Page::default() })
}

const BANJO_PLACES: &str = "|Mumbo's Mountain|Treasure Trove Cove|Clanker's Cavern|\
    Bubblegloop Swamp|Freezeezy Peak|Gruntilda's Lair|Gobi's Valley|Click Clock Wood|\
    Rusty Bucket Bay|Mad Monster Mansion|Spiral Mountain|Top of the Tower";

fn banjo(memory: &Memory) -> Option<Page> {
    // The game counts all kinds of things in one list.
    let own = |thing: u32| memory.long(0x8038_5f30 + 4 * thing);
    let level = memory.byte(0x8038_3301)?;
    let place = listed(BANJO_PLACES, usize::from(level)).filter(|place| !place.is_empty())?;
    let (health, most) = (own(0x14)?, own(0x15)?);
    let (notes, here, jiggies) = (own(0x0c)?, own(0x0e)?, own(0x26)?);
    let numbers = [own(0x16)?, own(0x0d)?, own(0x0f)?, own(0x10)?, own(0x1c)?];
    let limits = [255, 200, 100, 20, 200];
    if !(3..=16).contains(&most)
        || health > most
        || notes > 100
        || here > 10
        || jiggies > 100
        || numbers.iter().zip(limits).any(|(number, limit)| *number > limit)
    {
        return None;
    }
    let [lives, eggs, red, gold, tokens] = numbers;
    let mut gauges = vec![Gauge::bar("Health", health, most)];
    // Notes and jiggies of their own are only in the worlds.
    if !matches!(level, 6 | 0x0b | 0x0c) {
        gauges.push(Gauge::of("Notes here", notes, 100u8));
        gauges.push(Gauge::of("Jiggies here", here, 10u8));
    }
    gauges.extend([
        Gauge::count("Jiggies", jiggies),
        Gauge::count("Eggs", eggs),
        Gauge::count("Red Feathers", red),
        Gauge::count("Gold Feathers", gold),
        Gauge::count("Mumbo Tokens", tokens),
        Gauge::count("Lives", lives),
    ]);
    Some(Page { place: place.to_owned(), gauges, ..Page::default() })
}

const KART: &[Part] = &[
    (0x800d_c50c, 4),
    (0x800d_c51c, 2),
    (0x800d_c538, 8),
    (0x800d_c5a0, 2),
    (0x800d_c5fc, 2),
    (0x800e_86a8, 1),
    (0x8016_43b8, 4),
    (0x8018_ca78, 4),
    (0x8018_cae0, 3),
    (0x8018_d9c8, 8),
];

const TRACKS: &str = "Mario Raceway|Choco Mountain|Bowser's Castle|Banshee Boardwalk|\
    Yoshi Valley|Frappe Snowland|Koopa Troopa Beach|Royal Raceway|Luigi Raceway|\
    Moo Moo Farm|Toad's Turnpike|Kalimari Desert|Sherbet Land|Rainbow Road|Wario Stadium||||\
    D.K.'s Jungle Parkway";

fn kart(memory: &Memory) -> Option<Page> {
    let long = |at: u32| memory.long(at);
    // A race, not one that the game drives itself.
    if long(0x800d_c50c)? != 4 || memory.word(0x800d_c51c)? != 0 {
        return None;
    }
    let (players, mode) = (long(0x800d_c538)?, long(0x800d_c53c)?);
    let track = usize::from(memory.word(0x800d_c5a0)?);
    let place = listed(TRACKS, track).filter(|place| !place.is_empty())?;
    let (rank, lap) = (long(0x8016_43b8)?, memory.byte(0x8018_cae2)?);
    let racer = memory.byte(0x800e_86a8)?;
    if !(1..=4).contains(&players) || mode > 2 || rank > 7 || lap > 2 || racer > 7 {
        return None;
    }
    let mut gauges =
        vec![Gauge::of("Lap", lap + 1, 3u8), Gauge::clock("Time", long(0x8018_ca78)? / 100)];
    if mode != 1 {
        let field = if mode == 0 { 8 } else { players };
        gauges.insert(0, Gauge::of("Position", (rank + 1).min(field), field));
    }
    if mode == 0 {
        let points = memory.byte(0x8018_d9c8 + u32::from(racer))?;
        gauges.push(Gauge::count("Points", points));
    }
    let paused = memory.word(0x800d_c5fc)? != 0;
    Some(Page { place: place.to_owned(), gauges, paused, ..Page::default() })
}

/// How far everything has moved from the second American state: that one, the first, Europe,
/// Australia and Japan.
const FOXES: [i32; 5] = [0, -0xa190, 0x2168, 0x2068, 0x57a0];

const SYSTEM: &str = "Corneria|Meteo|Sector X|Area 6||Sector Y|Venom|Solar|Zoness|Venom|\
    Training|Macbeth|Titania|Aquas|Fortuna||Katina|Bolse|Sector Z|Venom";

/// Which state of the game plays, and where its Arwing is.
fn fox_plays(memory: &Memory) -> Option<(i32, u32)> {
    FOXES.into_iter().find_map(|by| {
        let plays = memory.long(moved(0x8017_7834, by))? == 7
            && matches!(memory.long(moved(0x8017_7854, by))?, 2 | 100);
        Some(by).zip(pointer(memory, moved(0x8017_8280, by), 0x4e0).filter(|_| plays))
    })
}

fn fox_ask(memory: &Memory) -> Vec<Part> {
    if !memory.has(0x8017_7834) {
        let places = [(0x8017_7834, 0x24), (0x8017_8234, 4), (0x8017_8280, 4)];
        let all = |by| places.map(|(at, count)| (moved(at, by), count));
        return FOXES.into_iter().flat_map(all).collect();
    }
    let Some((by, ship)) = fox_plays(memory) else { return Vec::new() };
    let parts = [(0x8016_1a98, 0x0a), (0x8017_78b0, 0x10), (0x8017_7da0, 4)];
    let mut parts = parts.map(|(at, count)| (moved(at, by), count)).to_vec();
    parts.push((ship + 0x264, 4));
    once(memory, &parts)
}

fn fox(memory: &Memory) -> Option<Page> {
    let (by, ship) = fox_plays(memory)?;
    let long = |at: u32| memory.long(moved(at, by));
    let level = long(0x8017_8234)?;
    let place = if level == 77 { "Warp zone" } else { listed(SYSTEM, level as usize)? };
    let (hits, lives) = (long(0x8016_1a98)?, memory.word(moved(0x8016_1aa0, by))?);
    let (bombs, shield) = (long(0x8017_7da0)?, memory.long(ship + 0x264)?);
    if place.is_empty() || hits > 9999 || lives > 99 || bombs > 99 || shield > 383 {
        return None;
    }
    // Three gold rings make the shield half as large again.
    let full: u32 = if shield > 255 { 150 } else { 100 };
    let hundredths = |own: u32| (own * 100).div_ceil(255);
    let gauges = vec![
        Gauge::bar("Shield", hundredths(shield).min(full), full),
        Gauge::count("Hits", hits),
        Gauge::count("Bombs", bombs),
        Gauge::count("Lives", lives),
    ];
    let mut team = Vec::new();
    for (name, number) in [("Peppy", 3), ("Slippy", 2), ("Falco", 1)] {
        // Below zero for those who are not there.
        let own = long(0x8017_78b0 + 4 * number)?;
        let now = if own <= 255 { hundredths(own) } else { 0 };
        let health = Stock { now: u16::try_from(now).ok()?, most: 100 };
        team.push(Mate { name: name.to_owned(), level: 0, health });
    }
    let paused = long(0x8017_7854)? == 100;
    Some(Page { place: place.to_owned(), gauges, team, paused, ..Page::default() })
}

/// The same for the two American, the two European and the Japanese state of this one.
const DIDDIES: [i32; 5] = [0, 0x580, 0x90, 0x610, 0x1a70];

/// The state of the game, what it keeps of the course, and who drives.
fn diddy_plays(memory: &Memory) -> Option<[u32; 3]> {
    DIDDIES.into_iter().find_map(|by| {
        let to = |at, count| pointer(memory, moved(at, by), count);
        let plays = memory.long(moved(0x8012_34ec, by))? == 0;
        let all = [to(0x8012_3510, 0x118)?, to(0x8012_1168, 0xc8)?, to(0x8011_aeec, 0x10)?];
        plays.then_some(all)
    })
}

fn diddy_ask(memory: &Memory) -> Vec<Part> {
    if !memory.has(0x8012_34ec) {
        let places = [0x8012_34ec, 0x8012_3510, 0x8012_1168, 0x8011_aeec];
        return DIDDIES.into_iter().flat_map(|by| places.map(|at| (moved(at, by), 4))).collect();
    }
    let Some([state, course, drivers]) = diddy_plays(memory) else { return Vec::new() };
    if !memory.has(state) {
        return vec![(state, 0x4b), (course, 0x4d), (drivers, 4)];
    }
    let (balloons, driver) = (pointer(memory, state, 12), pointer(memory, drivers, 0x80));
    let mut parts = Vec::new();
    parts.extend(balloons.map(|at| (at, 12)));
    if let Some(driver) = driver {
        parts.push((driver + 0x64, 4));
        parts.extend(pointer(memory, driver + 0x64, 0x200).map(|at| (at + 0x173, 0x3e)));
    }
    parts.retain(|part| !memory.has(part.0));
    parts
}

const ISLAND: &str = "Timber's Island|Dino Domain|Sherbet Island|Snowflake Mountain|\
    Dragon Forest|Future Fun Land";

fn diddy(memory: &Memory) -> Option<Page> {
    let [state, course, drivers] = diddy_plays(memory)?;
    let place = listed(ISLAND, usize::from(memory.byte(course)?))?;
    let (laps, kind) = (memory.byte(course + 0x4b)?, memory.byte(course + 0x4c)?);
    let racers = memory.byte(state + 0x4a)?;
    let balloons = memory.word(pointer(memory, state, 12)?)?;
    let (clocks, wizpig) = (memory.byte(state + 0x16)?, memory.byte(state + 0x17)?);
    if balloons > 47 || clocks > 4 || wizpig > 4 || racers > 8 {
        return None;
    }
    let driver = pointer(memory, drivers, 0x80)?;
    let own = pointer(memory, driver + 0x64, 0x200)?;
    let mut gauges = Vec::new();
    // 0 is a race and 8 one against a boss. 5 is the way between them.
    if matches!(kind, 0 | 8) {
        let (lap, rank) = (memory.byte(own + 0x194)?, memory.word(own + 0x1ae)?);
        if !(1..=9).contains(&laps) || !(1..=8).contains(&rank) || lap > 9 {
            return None;
        }
        let field = if kind == 8 { 2 } else { racers.max(1) };
        if rank <= u16::from(field) {
            gauges.push(Gauge::of("Position", rank, field));
        }
        gauges.push(Gauge::of("Lap", (lap + 1).min(laps), laps));
        gauges.push(Gauge::count("Bananas", memory.byte(own + 0x185).filter(|all| *all < 100)?));
    } else if !matches!(kind, 1 | 5 | 0x40..=0x42) {
        return None;
    }
    let mut goals = Vec::new();
    if balloons > 0 || kind == 5 {
        gauges.push(Gauge::of("Golden Balloons", balloons, 47u8));
        gauges.push(Gauge::of("T.T. Amulet", clocks, 4u8));
        gauges.push(Gauge::of("Wizpig Amulet", wizpig, 4u8));
        let keys = u32::from(memory.word(state + 8)?) << 16 | u32::from(memory.word(state + 12)?);
        let names = [
            ("Dino Domain key", 0x02_0000),
            ("Sherbet Island key", 0x04_0000),
            ("Snowflake key", 0x08_0000),
            ("Dragon Forest key", 0x10_0000),
            ("Tricky", 0x02),
            ("Bubbler", 0x04),
            ("Bluey", 0x08),
            ("Smokey", 0x10),
            ("Wizpig", 0x01),
        ];
        goals = goals_of(names, keys);
    }
    (!gauges.is_empty()).then(|| Page { place: place.to_owned(), gauges, goals, ..Page::default() })
}

const MISSIONS: &str = "Silo||Statue Park|Control Center|Archives|Train|Frigate|Bunker 2|\
    Aztec Complex|Streets|Depot|Complex|Egyptian Temple|Dam|Facility|Runway|Surface 1|Jungle|\
    Temple|Caverns|Citadel|Cradle||Surface 2||Basement|Stack||Library||Caves||||Cuba";
const STAGES: &str = "||WAR!|Ravine||Escape|||Crash Site|Chicago|G5 Building|Complex|\
    G5 Building|Pelagic II|Extraction|||Temple|Carrington Institute|Air Base||Pipes|\
    Skedar Ruins||Villa|Defense||Infiltration|Defection|Air Force One|Skedar|Investigation|\
    Attack Ship|Rescue||Mr. Blonde's Revenge|Deep Sea|Base||Area 52|Warehouse|Car Park||||Ruins|Sewers|\
    Felicity|Fortress|Villa||Grid||||||||Duel";

/// Both games were made from the same one: a list of players, the mission, and what is in the gun.
fn agent_ask(memory: &Memory, players: u32, mission: u32, gun: u32) -> Vec<Part> {
    let mut parts = vec![(players, 4), (mission, 4)];
    if let Some(own) = pointer(memory, players, 0x1000) {
        parts.extend([(own + 0xdc, 0x18), (own + gun, 4)]);
    }
    parts.retain(|part| !memory.has(part.0));
    parts
}

fn agent(
    memory: &Memory,
    players: u32,
    mission: u32,
    gun: u32,
    shield: u32,
    names: &'static str,
) -> Option<Page> {
    let own = pointer(memory, players, 0x1000)?;
    let stage = memory.long(mission)?;
    let old = names == MISSIONS;
    let place = match stage {
        // One mission of each stands alone before all others.
        9 if old => "Bunker 1",
        9 => "Maian SOS",
        _ => listed(names, stage.checked_sub(20)? as usize)?,
    };
    let health = percent(memory, own + 0xdc, 1.0)?;
    let armor = percent(memory, own + shield, 1.0)?;
    if place.is_empty() {
        return None;
    }
    let mut gauges = vec![Gauge::bar("Health", health, 100u8)];
    if armor > 0 {
        gauges.push(Gauge::bar(if old { "Armor" } else { "Shield" }, armor, 100u8));
    }
    if let Some(loaded) = memory.long(own + gun).filter(|loaded| (1..=800).contains(loaded)) {
        gauges.push(Gauge::count("Loaded", loaded));
    }
    Some(Page { place: place.to_owned(), gauges, ..Page::default() })
}

const STARS: [&str; 7] =
    ["Pop Star", "Rock Star", "Aqua Star", "Neo Star", "Shiver Star", "Ripple Star", "Dark Star"];

fn kirby(memory: &Memory) -> Option<Page> {
    let long = |at: u32| memory.long(at);
    // On the way through a stage, and not between two of them.
    if long(0x800b_e4f0)? != 15 {
        return None;
    }
    let (world, stage) = (long(0x800b_e500)?, long(0x800b_e504)?);
    let (lives, stars) = (long(0x800d_6e4c)?, long(0x800d_6e60)?);
    let health = f32::from_bits(long(0x800d_6e50)?);
    if !(1..=100).contains(&lives) || stars > 99 || stage > 9 || !(0.0..=6.0).contains(&health) {
        return None;
    }
    let world = STARS.get(world as usize)?;
    let gauges = vec![
        Gauge::bar("Health", health.ceil() as u32, 6u8),
        // The one that plays isn't counted on the screen.
        Gauge::count("Lives", lives - 1),
        Gauge::count("Stars", stars),
    ];
    Some(Page { place: format!("{world}, stage {}", stage + 1), gauges, ..Page::default() })
}

const HARVEST: &[Part] = &[
    (0x8015_8260, 1),
    (0x8017_027f, 1),
    (0x8018_0714, 2),
    (0x8018_2db1, 1),
    (0x8018_9e50, 2),
    (0x801f_6f30, 1),
    (0x801f_ad90, 1),
    (0x801f_b5ca, 1),
    (0x801f_d60c, 4),
];
const SEASONS: [&str; 4] = ["Spring", "Summer", "Autumn", "Winter"];
const DAYS: [&str; 7] =
    ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

fn harvest(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let season = SEASONS.get(usize::from(at(0x8018_2db1)?.checked_sub(1)?))?;
    let day = DAYS.get(usize::from(at(0x801f_ad90)?))?;
    let (date, year) = (at(0x8015_8260)?, at(0x801f_6f30)?);
    let (hour, minute) = (at(0x801f_b5ca)?, at(0x8017_027f)?);
    let gold = memory.long(0x801f_d60c)?;
    let (lumber, fodder) = (memory.word(0x8018_9e50)?, memory.word(0x8018_0714)?);
    let sound = (1..=30).contains(&date) && (1..=99).contains(&year) && hour < 24 && minute < 60;
    if !sound || gold > 999_999 || lumber > 999 || fodder > 999 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Gold", gold),
        // A clock of hours and minutes looks like one of minutes and seconds.
        Gauge::clock("Time", u32::from(hour) * 60 + u32::from(minute)),
        Gauge::count("Lumber", lumber),
        Gauge::count("Fodder", fodder),
        Gauge::count("Year", year),
    ];
    Some(Page { place: format!("{day}, {season} {date}"), gauges, ..Page::default() })
}

const SMASH: u32 = 0x800a_50e8;
const ARENAS: &str = "Peach's Castle|Sector Z|Kongo Jungle|Planet Zebes|Hyrule Castle|\
    Yoshi's Island|Dream Land|Saffron City";

fn smash_ask(memory: &Memory) -> Vec<Part> {
    if !memory.has(SMASH) {
        return vec![(SMASH, 4), (0x800a_4ad0, 0x14)];
    }
    pointer(memory, SMASH, 0x1f0).map_or(Vec::new(), |fight| once(memory, &[(fight, 0x1f0)]))
}

fn smash(memory: &Memory) -> Option<Page> {
    // A fight of several, and one alone.
    let alone = match memory.byte(0x800a_4ad0)? {
        0x16 => false,
        0x34 => true,
        _ => return None,
    };
    let fight = pointer(memory, SMASH, 0x1f0)?;
    let (arena, rules) = (memory.byte(fight + 1)?, memory.byte(fight + 3)?);
    let me = memory.byte(0x800a_4ae3)?;
    let mut gauges = Vec::new();
    for (player, [damage, stock]) in (0u8..).zip([
        ["P1 damage %", "P1 stock"],
        ["P2 damage %", "P2 stock"],
        ["P3 damage %", "P3 stock"],
        ["P4 damage %", "P4 stock"],
    ]) {
        let own = fight + 0x20 + 0x74 * u32::from(player);
        // 0 is a person and 1 the console. Alone, only the player's own numbers matter.
        if memory.byte(own + 2)? > 1 || alone && player != me {
            continue;
        }
        let taken = memory.long(own + 0x4c)?;
        // One less than on the screen, and all bits when there is none left.
        let left = memory.byte(own + 0x0b)?.wrapping_add(1);
        if taken > 999 || left > 99 {
            return None;
        }
        gauges.push(Gauge::count(damage, taken));
        if alone || rules & 2 != 0 {
            gauges.push(Gauge::count(stock, left));
        }
    }
    let place = listed(ARENAS, usize::from(arena)).unwrap_or_default().to_owned();
    (!gauges.is_empty()).then(|| Page { place, gauges, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::tests::page;
    use super::*;

    type Puts = Vec<(u32, Vec<u8>)>;

    fn long(number: u32) -> Vec<u8> {
        number.to_be_bytes().to_vec()
    }

    fn numbers(page: &Page) -> Vec<(&'static str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    fn with(puts: &[(u32, Vec<u8>)], more: (u32, Vec<u8>)) -> Puts {
        let mut puts = puts.to_vec();
        puts.push(more);
        puts
    }

    #[test]
    fn super_mario_64() {
        let own = |mario: u32, line: u32| {
            vec![
                (mario + 0x0c, long(0x0c40_0201)),
                (mario + 0x88, long(0x8033_d488)),
                (mario + 0xa8, vec![0, 42, 0, 31, 0, 6, 5, 0x80]),
                (mario + line + 10, vec![0, 0x3f]),
            ]
        };
        let mut puts = own(MARIO, 0xf0);
        puts.extend([
            (0x8033_bac6, vec![0, 2]),
            (0x8032_ddf4, vec![0, 2]),
            (0x8020_7778, long(0x43)),
            (0x8020_777d, vec![0x85]),
        ]);
        let name = "Super Mario 64 (USA)";
        let fortress = page("N64", name, &puts).unwrap();
        assert_eq!(fortress.place, "Whomp's Fortress");
        assert_eq!(numbers(&fortress)[..3], [("Power", 5), ("Stars", 31), ("Stars here", 2)]);
        assert_eq!(numbers(&fortress)[3..], [("Coins", 42), ("Lives", 6)]);
        let done: Vec<_> = fortress.goals.iter().map(|goal| goal.done).collect();
        assert_eq!(done, [true, false, false, true, false]);
        // A demo, and the title.
        assert_eq!(page("N64", name, &with(&puts, (0x8032_d5f0, long(0x8033_0000)))), None);
        assert_eq!(page("N64", name, &with(&puts, (MARIO + 0xfa, vec![0, 0]))), None);
        let europe = "Super Mario 64 (Europe) (En,Fr,De)";
        let europe = page("N64", europe, &own(0x8030_9430, 0xc8)).unwrap();
        assert_eq!(numbers(&europe)[1], ("Stars", 31));
        let mut japan = own(0x8033_9e00, 0xf0);
        japan.push((0x8033_a756, vec![0, 9]));
        let japan = page("N64", "Super Mario 64 (Japan)", &japan).unwrap();
        assert_eq!(japan.place, "Dire, Dire Docks");
    }

    /// The save of a Link that never was, in the second American state.
    fn ocarina_at(save: u32) -> Puts {
        vec![
            (save + 0x1c, b"ZELDAZ".to_vec()),
            (save, long(0x169)),
            (save + 0x2e, vec![0, 0x50, 0, 0x38, 1, 0x20, 0, 87]),
            (save + 0x74, vec![0xff; 24]),
            (save + 0x76, vec![2]),
            (save + 0x7b, vec![8]),
            (save + 0x8e, vec![17]),
            (save + 0xa4, long(1 << 18 | 1 << 5)),
            (save + 0xbf, vec![3]),
        ]
    }

    #[test]
    fn ocarina_of_time() {
        let name = "Legend of Zelda, The - Ocarina of Time (USA) (Rev 1)";
        for save in [0x8011_a5d0, 0x8011_a790, 0x8011_ac80] {
            let puts = ocarina_at(save);
            let temple = page("N64", name, &puts).unwrap();
            assert_eq!(temple.place, "Forest Temple");
            assert_eq!(
                numbers(&temple),
                [("Hearts", 0x38), ("Magic", 32), ("Rupees", 87), ("Small keys", 3), ("Bombs", 17)]
            );
            let done: Vec<_> =
                temple.goals.iter().filter(|goal| goal.done).map(|goal| goal.name).collect();
            assert_eq!(done, ["Kokiri's Emerald", "Light", "Ocarina"]);
            // The list of saves, and more health than hearts.
            assert_eq!(page("N64", name, &with(&puts, (save + 0x135c, long(2)))), None);
            assert_eq!(page("N64", name, &with(&puts, (save + 0x30, vec![0, 0x51]))), None);
        }
        let europe = "Legend of Zelda, The - Ocarina of Time (Europe) (En,Fr,De)";
        assert!(page("N64", europe, &ocarina_at(0x8011_83d0)).is_some());
        // Nothing before the first save is there.
        assert!(!ocarina_at(0).is_empty() && page("N64", name, &[]).is_none());
    }

    #[test]
    fn the_places_of_hyrule() {
        assert_eq!(starting_at(HYRULE, 0), Some("Deku Tree"));
        assert_eq!(starting_at(HYRULE, 0xcd), Some("Hyrule Field"));
        assert_eq!(starting_at(HYRULE, 0xda), Some("Hyrule Field"));
        assert_eq!(starting_at(HYRULE, 0xdb), Some("Kakariko Village"));
        let mut last = None;
        for name in HYRULE.split('|') {
            let from = u32::from_str_radix(&name[..3], 16).ok();
            assert!(from > last, "{name}");
            last = from;
        }
        assert_eq!(listed(TERMINA, 0x2a), Some("Termina Field"));
        assert_eq!(listed(TERMINA, 0x6c), Some("South Clock Town"));
    }

    #[test]
    fn majoras_mask() {
        let save = 0x801e_f670;
        let puts = vec![
            (save + 0x24, b"ZELDA3".to_vec()),
            (save, long(0x6c << 9 | 0x10)),
            (save + 0x0c, vec![0x80, 0]),
            (save + 0x18, long(2)),
            (save + 0x34, vec![0, 0x40, 0, 0x40, 2, 0x60, 0, 99]),
            (save + 0x88, vec![0xff; 24]),
            (save + 0x8a, vec![0x3e, 0x47]),
            (save + 0xbc, long(1 << 12 | 1)),
        ];
        let name = "Legend of Zelda, The - Majora's Mask (USA)";
        let town = page("N64", name, &puts).unwrap();
        assert_eq!(town.place, "South Clock Town");
        assert_eq!(
            numbers(&town),
            [
                ("Hearts", 64),
                ("Magic", 96),
                ("Rupees", 99),
                ("Day", 2),
                ("Time", 720),
                ("Masks", 2)
            ]
        );
        assert!(town.goals[0].done && !town.goals[1].done && town.goals[4].done);
        assert_eq!(page("N64", name, &with(&puts, (save + 0x3ca8, long(1)))), None);
    }

    #[test]
    fn paper_mario() {
        let own = |game: u32, own: u32| {
            vec![
                (game + 0x86, vec![0, 1]),
                (own + 2, vec![7, 15, 15, 3, 10, 10, 6, 4]),
                (own + 0x0c, vec![0, 123, 0, 9, 55]),
                (own + 0x1c, vec![1]),
                (own + 0x28e, vec![1]),
            ]
        };
        let mut puts = own(0x8007_4024, 0x8010_f290);
        puts.push((0x8015_1700, vec![0, 4]));
        let name = "Paper Mario (USA)";
        let town = page("N64", name, &puts).unwrap();
        assert_eq!(town.place, "Toad Town");
        assert_eq!(
            numbers(&town),
            [
                ("HP", 7),
                ("FP", 3),
                ("Coins", 123),
                ("Star Points", 55),
                ("Star Pieces", 9),
                ("Level", 4),
                ("Star Spirits", 1)
            ]
        );
        assert!(town.goals[0].done && !town.goals[1].done);
        // The list of saves, and a demo.
        assert_eq!(page("N64", name, &with(&puts, (0x8015_1700, vec![0, 14]))), None);
        assert_eq!(page("N64", name, &with(&puts, (0x8007_4095, vec![1]))), None);
        let story = page("N64", "Mario Story (Japan)", &own(0x8007_4004, 0x8010_f450)).unwrap();
        assert_eq!(numbers(&story)[0], ("HP", 7));
    }

    #[test]
    fn banjo_kazooie() {
        let mut puts = vec![(0x8038_3301, vec![5])];
        let things = [(0x0c, 61), (0x0d, 40), (0x0e, 4), (0x0f, 12), (0x14, 5), (0x15, 6)];
        let more = [(0x16, 3), (0x1c, 21), (0x26, 9)];
        puts.extend(
            things.iter().chain(&more).map(|(thing, all)| (0x8038_5f30 + 4 * thing, long(*all))),
        );
        let name = "Banjo-Kazooie (USA)";
        let peak = page("N64", name, &puts).unwrap();
        assert_eq!(peak.place, "Freezeezy Peak");
        let all = numbers(&peak);
        assert_eq!(all[..3], [("Health", 5), ("Notes here", 61), ("Jiggies here", 4)]);
        assert_eq!(all[3..5], [("Jiggies", 9), ("Eggs", 40)]);
        // On the way between the worlds, and in a film.
        let lair = page("N64", name, &with(&puts, (0x8038_3301, vec![6]))).unwrap();
        assert_eq!(numbers(&lair)[1], ("Jiggies", 9));
        assert_eq!(page("N64", name, &with(&puts, (0x8038_3301, vec![13]))), None);
    }

    #[test]
    fn mario_kart_64() {
        let puts = vec![
            (0x800d_c50c, long(4)),
            (0x800d_c538, long(1)),
            (0x800d_c5a0, vec![0, 11]),
            (0x800e_86a8, vec![3]),
            (0x8016_43b8, long(2)),
            (0x8018_ca78, long(8_312)),
            (0x8018_cae1, vec![1, 1]),
            (0x8018_d9c8, vec![0, 0, 0, 15]),
        ];
        let name = "Mario Kart 64 (USA)";
        let race = page("N64", name, &puts).unwrap();
        assert_eq!(race.place, "Kalimari Desert");
        assert_eq!(numbers(&race), [("Position", 3), ("Lap", 2), ("Time", 83), ("Points", 15)]);
        // Alone against the clock there is no place, and in a demo nothing.
        let alone = page("N64", name, &with(&puts, (0x800d_c53c, long(1)))).unwrap();
        assert_eq!(numbers(&alone), [("Lap", 2), ("Time", 83)]);
        assert_eq!(page("N64", name, &with(&puts, (0x800d_c51c, vec![0, 1]))), None);
    }

    #[test]
    fn star_fox_64() {
        for by in FOXES {
            let ship = 0x8013_f2b0;
            let puts = vec![
                (moved(0x8017_7834, by), long(7)),
                (moved(0x8017_7854, by), long(2)),
                (moved(0x8017_8234, by), long(1)),
                (moved(0x8017_8280, by), long(ship)),
                (moved(0x8016_1a98, by), long(47)),
                (moved(0x8016_1aa0, by), vec![0, 3]),
                (moved(0x8017_78b4, by), long(255)),
                (moved(0x8017_78b8, by), long(0xffff_fffe)),
                (moved(0x8017_78bc, by), long(51)),
                (moved(0x8017_7da0, by), long(2)),
                (ship + 0x264, long(102)),
            ];
            let meteo = page("N64", "Star Fox 64 (USA)", &puts).unwrap();
            assert_eq!(meteo.place, "Meteo");
            assert_eq!(numbers(&meteo), [("Shield", 40), ("Hits", 47), ("Bombs", 2), ("Lives", 3)]);
            let team: Vec<_> = meteo.team.iter().map(|mate| mate.health.now).collect();
            assert_eq!(team, [20, 0, 100]);
            let map = with(&puts[1..], (moved(0x8017_7834, by), long(4)));
            let map: Puts = map.into_iter().filter(|(at, _)| memory_of_state(*at, by)).collect();
            assert_eq!(page("N64", "Lylat Wars (Europe) (En,Fr,De)", &map), None);
        }
    }

    /// What is asked for before it's clear that the game plays.
    fn memory_of_state(at: u32, by: i32) -> bool {
        [0x8017_7834, 0x8017_7854, 0x8017_8234, 0x8017_8280].iter().any(|own| moved(*own, by) == at)
    }

    #[test]
    fn diddy_kong_racing() {
        let [state, course, drivers] = [0x8020_0000, 0x8020_1000, 0x8020_2000];
        let [balloons, driver, own] = [0x8020_3000, 0x8020_4000, 0x8020_5000];
        for by in DIDDIES {
            let puts = vec![
                (moved(0x8012_3510, by), long(state)),
                (moved(0x8012_1168, by), long(course)),
                (moved(0x8011_aeec, by), long(drivers)),
                (state, long(balloons)),
                (state + 8, vec![0, 2, 0, 0, 0, 2]),
                (state + 0x16, vec![1, 0]),
                (state + 0x4a, vec![8]),
                (course, vec![1]),
                (course + 0x4b, vec![3, 0]),
                (drivers, long(driver)),
                (driver + 0x64, long(own)),
                (balloons, vec![0, 11]),
                (own + 0x185, vec![6]),
                (own + 0x194, vec![1]),
                (own + 0x1ae, vec![0, 4]),
            ];
            let name = "Diddy Kong Racing (USA) (En,Fr) (Rev 1)";
            let race = page("N64", name, &puts).unwrap();
            assert_eq!(race.place, "Dino Domain");
            assert_eq!(
                numbers(&race)[..4],
                [("Position", 4), ("Lap", 2), ("Bananas", 6), ("Golden Balloons", 11)]
            );
            assert!(race.goals[0].done && !race.goals[1].done && race.goals[4].done);
            // Outside of the races, and in a film.
            let outside = page("N64", name, &with(&puts, (course + 0x4c, vec![5]))).unwrap();
            assert_eq!(numbers(&outside)[0], ("Golden Balloons", 11));
            assert_eq!(page("N64", name, &with(&puts, (course + 0x4c, vec![7]))), None);
        }
    }

    #[test]
    fn two_agents() {
        let own = 0x800d_9360;
        let bond = vec![
            (0x8007_9ce0, long(own)),
            (0x8004_8164, long(33)),
            (own + 0xdc, 0.625f32.to_be_bytes().to_vec()),
            (own + 0xe0, 1.0f32.to_be_bytes().to_vec()),
            (own + 0x89c, long(7)),
        ];
        let dam = page("N64", "GoldenEye 007 (USA)", &bond).unwrap();
        assert_eq!(dam.place, "Dam");
        assert_eq!(numbers(&dam), [("Health", 63), ("Armor", 100), ("Loaded", 7)]);
        let title = with(&bond, (0x8004_8164, long(90)));
        assert_eq!(page("N64", "GoldenEye 007 (USA)", &title), None);
        let dark = vec![
            (0x8009_a024, long(own)),
            (0x8009_a474, long(0x30)),
            (own + 0xdc, 1.0f32.to_be_bytes().to_vec()),
            (own + 0x858, long(8)),
        ];
        let tower = page("N64", "Perfect Dark (USA) (Rev 1)", &dark).unwrap();
        assert_eq!(tower.place, "Defection");
        assert_eq!(numbers(&tower), [("Health", 100), ("Loaded", 8)]);
        let hurt = with(&dark, (own + 0xdc, (-1.0f32).to_be_bytes().to_vec()));
        assert_eq!(page("N64", "Perfect Dark (USA)", &hurt), None);
    }

    #[test]
    fn kirby_64() {
        let puts = vec![
            (0x800b_e4f0, long(15)),
            (0x800b_e500, long(2)),
            (0x800b_e504, long(1)),
            (0x800d_6e4c, long(4)),
            (0x800d_6e50, 5.0f32.to_be_bytes().to_vec()),
            (0x800d_6e60, long(12)),
        ];
        let name = "Kirby 64 - The Crystal Shards (USA)";
        let star = page("N64", name, &puts).unwrap();
        assert_eq!(star.place, "Aqua Star, stage 2");
        assert_eq!(numbers(&star), [("Health", 5), ("Lives", 3), ("Stars", 12)]);
        assert_eq!(page("N64", name, &with(&puts, (0x800b_e4f0, long(3)))), None);
    }

    #[test]
    fn harvest_moon_64() {
        let puts = vec![
            (0x8015_8260, vec![12]),
            (0x8017_027f, vec![30]),
            (0x8018_0714, vec![0, 20]),
            (0x8018_2db1, vec![2]),
            (0x8018_9e50, vec![1, 0]),
            (0x801f_6f30, vec![1]),
            (0x801f_ad90, vec![3]),
            (0x801f_b5ca, vec![14]),
            (0x801f_d60c, long(5_200)),
        ];
        let name = "Harvest Moon 64 (USA)";
        let farm = page("N64", name, &puts).unwrap();
        assert_eq!(farm.place, "Wednesday, Summer 12");
        assert_eq!(
            numbers(&farm),
            [("Gold", 5_200), ("Time", 870), ("Lumber", 256), ("Fodder", 20), ("Year", 1)]
        );
        assert_eq!(page("N64", name, &with(&puts, (0x8018_2db1, vec![0]))), None);
    }

    #[test]
    fn super_smash_bros() {
        let fight = 0x800a_4ef8;
        let mut puts =
            vec![(SMASH, long(fight)), (0x800a_4ad0, vec![0x16]), (fight + 1, vec![4, 0, 2])];
        for (player, (kind, left, damage)) in
            (0..).zip([(0, 2, 87), (1, 0xff, 0), (2, 0, 0), (2, 0, 0)])
        {
            let own = fight + 0x20 + 0x74 * player;
            puts.push((own + 2, vec![kind]));
            puts.push((own + 0x0b, vec![left]));
            puts.push((own + 0x4c, long(damage)));
        }
        let name = "Super Smash Bros. (USA)";
        let castle = page("N64", name, &puts).unwrap();
        assert_eq!(castle.place, "Hyrule Castle");
        assert_eq!(
            numbers(&castle),
            [("P1 damage %", 87), ("P1 stock", 3), ("P2 damage %", 0), ("P2 stock", 0)]
        );
        assert_eq!(page("N64", name, &with(&puts, (0x800a_4ad0, vec![0x18]))), None);
    }
}

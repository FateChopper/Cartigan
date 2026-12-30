//! Adventures, sports and games of skill that aren't in the first list.

use super::super::super::sheet::Region::{America, Japan};
use super::super::super::{Chart, Gauge, Mate, Memory, Page, Part, Sheet, Stock};
use super::super::once;
use super::{ALL, WEST, bits, sheet, shown};

pub(in super::super) static SHEETS: &[Sheet] = &[
    sheet(
        "Castlevania",
        &["castlevania 1"],
        WEST,
        |memory| once(memory, CASTLE_1),
        castle_1,
        "github.com/josephstevenspgh/Castlevania-Labelled-Disassembly, cvclean.asm.txt",
    ),
    sheet(
        "Castlevania II: Simon's Quest",
        &["castlevania 2 simons quest", "castlevania 2", "simons quest"],
        WEST,
        |memory| once(memory, CASTLE_2),
        castle_2,
        "github.com/FoxCunning/Castlevania2, globals.inc and bank_7.asm",
    ),
    sheet(
        "Castlevania III: Dracula's Curse",
        &["castlevania 3 draculas curse", "castlevania 3", "draculas curse"],
        &[America],
        |memory| once(memory, CASTLE_3),
        castle_3,
        "github.com/cyneprepou4uk/NES-Games-Disassembly, Castlevania 3/bank_ram.inc and bank_80.asm",
    ),
    sheet(
        "Contra",
        &["probotector", "gryzor"],
        ALL,
        |memory| once(memory, CONTRA),
        contra,
        "github.com/vermiceli/nes-contra-us, src/ram.asm and src/bank1.asm",
    ),
    sheet(
        "Super C",
        &["probotector ii return of evil forces", "probotector 2 return of evil forces"],
        WEST,
        |memory| once(memory, SUPER_C),
        super_c,
        "github.com/vermiceli/nes-super-c, src/ram.asm and docs/Banks.md",
    ),
    sheet(
        "Mike Tyson's Punch-Out!!",
        &["punch out", "punch out featuring mr dream"],
        &[America],
        |memory| once(memory, PUNCH),
        punch,
        "github.com/nmikstas/mike-tysons-punch-out-disassembly, source_files/Mike_Tysons_Punchout_Defines.asm",
    ),
    sheet(
        "Ninja Gaiden",
        &["ninja gaiden 1"],
        &[America],
        |memory| once(memory, GAIDEN),
        gaiden,
        "github.com/0xe1f/NinjaGaidenNES, docs/game-notes.md and prg/bank07.asm",
    ),
    sheet(
        "DuckTales",
        &["duck tales", "disneys ducktales"],
        &[America],
        |memory| once(memory, DUCKS),
        ducks,
        "github.com/formae-group/ducktales-recompiled, docs/MEMORY-MAP.md and docs/LEVELS.md",
    ),
    sheet(
        "Blaster Master",
        &["blaster master 1"],
        &[America],
        |memory| once(memory, BLASTER),
        blaster,
        "github.com/MetaFight/blaster-master-disasm-public, disasm, and github.com/abdoOmar01/meta-fight-decomp",
    ),
    sheet(
        "Faxanadu",
        &["faxanadu 1"],
        WEST,
        |memory| once(memory, FAXANADU),
        faxanadu,
        "github.com/chipx86/faxanadu, src/RAM.asm",
    ),
    sheet(
        "Crystalis",
        &["god slayer"],
        &[America],
        |memory| once(memory, CRYSTALIS),
        crystalis,
        "github.com/crystalisdisassembly/crystalisdisassembly, source/_crystalis_defines_memory.asm",
    ),
    sheet(
        "StarTropics",
        &["star tropics"],
        &[America],
        |memory| once(memory, TROPICS),
        tropics,
        "github.com/jogalleciez/StarTropics-decomp, include/symbols.inc and src/bank26.asm",
    ),
    sheet(
        "River City Ransom",
        &["street gangs"],
        WEST,
        |memory| once(memory, RIVER),
        river,
        "github.com/BillyWM/FCEUX-Lua-Script-Collection, River City Ransom RAM map.txt",
    ),
    sheet(
        "Legacy of the Wizard",
        &["dragon slayer iv legacy of wizard"],
        &[America],
        |memory| once(memory, LEGACY),
        legacy,
        "github.com/seufet/Legacy-of-the-Wizard-Disassembly, include/definitions.asm",
    ),
    sheet(
        "Teenage Mutant Ninja Turtles",
        &["teenage mutant hero turtles", "tmnt"],
        WEST,
        |memory| once(memory, TURTLES),
        turtles,
        "github.com/naparuba-retro/tmnt-recomp, src/ram_map.h and src/hud.c",
    ),
    sheet(
        "The Little Mermaid",
        &["disneys little mermaid"],
        &[America],
        |memory| once(memory, MERMAID),
        mermaid,
        "github.com/cyneprepou4uk/NES-Games-Disassembly, The Little Mermaid/bank_ram.inc and bank_FF.asm",
    ),
    sheet(
        "Kung Fu",
        &["kung fu master", "spartan x"],
        &[America, Japan],
        |memory| once(memory, KUNG_FU),
        kung_fu,
        "github.com/ghostdogtm/spartan_x_disassembly, src/ram.inc and src/prg/hits.asm",
    ),
    sheet(
        "Donkey Kong",
        &["donkey kong 1"],
        ALL,
        |memory| once(memory, KONG),
        kong,
        "github.com/RussianManSMWC/Donkey-Kong-NES-Disassembly, Defines.asm",
    ),
    sheet(
        "Tetris",
        &["nintendo tetris"],
        WEST,
        |memory| once(memory, TETRIS),
        tetris,
        "github.com/CelestialAmber/TetrisNESDisasm, main.asm",
    ),
    sheet(
        "Dr. Mario",
        &["doctor mario"],
        &[America, Japan],
        |memory| once(memory, DOCTOR),
        doctor,
        "github.com/Nostaljipi/dr-mario-disassembly, defines/drmario_ram.asm",
    ),
];

const CASTLE_1: &[Part] = &[(0x0018, 0x2d), (0x0071, 1), (0x07fc, 3)];

fn castle_1(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, lives) = (at(0x44)?, at(0x2a)?);
    // Playing, and what comes between two parts of the castle.
    if !matches!(at(0x18)?, 5..=0x0e) || health > 64 || lives > 99 || at(0x28)? > 0x12 {
        return None;
    }
    shown(
        "",
        vec![
            // The bar has a line for every four points.
            Gauge::bar("Health", health.div_ceil(4), 16u8),
            Gauge::count("Hearts", memory.decimal(0x71, 1)?),
            Gauge::count("Lives", lives.saturating_sub(1)),
            Gauge::count("Time", memory.decimal_back(0x42, 2)?),
            Gauge::count("Score", memory.decimal_back(0x7fc, 3)?),
        ],
    )
}

const CASTLE_2: &[Part] = &[(0x0018, 0x1a), (0x0046, 8), (0x0080, 4)];

fn castle_2(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, most, lives) = (at(0x80)?, at(0x81)?, at(0x31)?);
    if at(0x18)? != 5 || !(0x20..=0xc0).contains(&most) || health > most || lives > 99 {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", health.div_ceil(8), most.div_ceil(8)),
        Gauge::count("Hearts", memory.decimal_back(0x48, 2)?),
        Gauge::count("Experience", memory.decimal_back(0x46, 2)?),
        Gauge::count("Lives", lives),
        Gauge::count("Laurels", at(0x4c)?),
        Gauge::count("Garlic", at(0x4d)?),
        Gauge::count("Day", memory.decimal(0x83, 1)?),
    ];
    let place = if at(0x82)? != 0 { "Night" } else { "Day" };
    Some(Page { paused: at(0x26)? != 0, ..shown(place, gauges)? })
}

const CASTLE_3: &[Part] = &[(0x0018, 0x25), (0x007e, 2), (0x0084, 1)];

fn castle_3(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let health = at(0x3c)?;
    if !matches!(at(0x18)?, 4 | 5) || health > 64 {
        return None;
    }
    let places = [
        "Warakiya Village",
        "Clock Tower",
        "Mad Forest",
        "Ship of Fools",
        "Tower of Terror",
        "Causeway",
        "Murky Marsh",
        "Alucard's Cave",
        "Sunken City",
        "Catacombs",
        "Mountain Range",
        "Castle Courtyard",
        "Main Hall",
        "Castle Tower",
        "Final Clock Tower",
    ];
    let place = places.get(usize::from(at(0x32)?))?;
    shown(
        *place,
        vec![
            Gauge::bar("Health", health.div_ceil(4), 16u8),
            Gauge::count("Hearts", memory.decimal(0x84, 1)?),
            Gauge::count("Lives", memory.decimal(0x35, 1)?),
            Gauge::count("Time", memory.decimal_back(0x7e, 2)?),
            Gauge::count("Score", memory.decimal_back(0x36, 3)?),
        ],
    )
}

const CONTRA: &[Part] = &[(0x0018, 0x1c), (0x07e2, 2)];

fn contra(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let lives = at(0x32)?;
    if at(0x18)? != 5 || at(0x1c)? != 0 || lives > 99 {
        return None;
    }
    let places = [
        "Jungle",
        "Base 1",
        "Waterfall",
        "Base 2",
        "Snow Field",
        "Energy Zone",
        "Hangar",
        "Alien's Lair",
    ];
    let place = places.get(usize::from(at(0x30)?))?;
    // The last two digits are always zero and aren't kept.
    let score = u32::from(memory.word(0x7e2)?) * 100;
    let gauges = vec![Gauge::count("Lives", lives), Gauge::count("Score", score)];
    Some(Page { paused: at(0x25)? != 0, ..shown(*place, gauges)? })
}

const SUPER_C: &[Part] = &[(0x0018, 8), (0x0039, 1), (0x0050, 4), (0x07e3, 3)];

fn super_c(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let lives = at(0x53)?;
    if at(0x18)? != 4 || at(0x1f)? != 0 || lives > 99 {
        return None;
    }
    let places = [
        "Fort Firestorm",
        "First Base",
        "Jungle",
        "Inner Base",
        "The Cliff",
        "Entry to HQ",
        "Headquarters",
        "The Final Stage",
    ];
    let place = places.get(usize::from(at(0x50)?))?;
    let score = memory.decimal_back(0x7e3, 3)? * 10;
    let gauges = vec![Gauge::count("Lives", lives), Gauge::count("Score", score)];
    Some(Page { paused: at(0x39)? != 0, ..shown(*place, gauges)? })
}

const PUNCH: &[Part] =
    &[(0x0006, 0x18), (0x0300, 6), (0x0323, 2), (0x0342, 1), (0x0392, 6), (0x03e8, 6)];

fn punch(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (round, health, most) = (at(6)?, at(0x392)?, at(0x397)?);
    let (minute, stars) = (at(0x302)?, at(0x342)?);
    // Between the rounds and in the scenes there is no fight to show.
    if at(0x1d)? > 3
        || at(0x300)? == 0
        || !(1..=3).contains(&round)
        || !(1..=96).contains(&most)
        || health > most
        || minute > 3
        || stars > 3
    {
        return None;
    }
    let seconds = memory.digits(0x304, 2).filter(|seconds| *seconds < 60)?;
    shown(
        format!("Round {round}"),
        vec![
            Gauge::bar("Health", health, most),
            Gauge::count("Hearts", memory.digits(0x323, 2)?),
            Gauge::of("Stars", stars, 3u8),
            Gauge::clock("Clock", u32::from(minute) * 60 + seconds),
            Gauge::count("Points", memory.digits(0x3e8, 6)?),
        ],
    )
}

const GAIDEN: &[Part] = &[(0x001e, 1), (0x0063, 0x14)];

fn gaiden(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (time, power, health, lives) = (at(0x63)?, at(0x64)?, at(0x65)?, at(0x76)?);
    // One less than none is what the end of the time and the last life leave.
    let left = |number: u8| if number == 255 { 0 } else { number };
    if health > 16 || power > 99 || left(lives) > 99 || left(time) > 200 || (health, time) == (0, 0)
    {
        return None;
    }
    // Of the last act the fourth stage is there twice.
    let stages = [
        (1, 1),
        (1, 2),
        (2, 1),
        (2, 2),
        (2, 3),
        (3, 1),
        (3, 2),
        (3, 3),
        (4, 1),
        (4, 2),
        (4, 3),
        (4, 4),
        (5, 1),
        (5, 2),
        (5, 3),
        (5, 4),
        (6, 1),
        (6, 2),
        (6, 3),
        (6, 4),
        (6, 4),
        (6, 5),
    ];
    let (act, stage) = stages.get(usize::from(at(0x6d)?))?;
    let pause = at(0x1e)?;
    if !matches!(pause, 0 | 0x80) {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", health, 16u8),
        Gauge::count("Lives", left(lives)),
        Gauge::count("Spirit", power),
        Gauge::count("Time", left(time)),
    ];
    Some(Page { paused: pause != 0, ..shown(format!("Act {act}-{stage}"), gauges)? })
}

const DUCKS: &[Part] = &[
    (0x002a, 1),
    (0x00a0, 1),
    (0x00e6, 0x11),
    (0x0151, 9),
    (0x0324, 6),
    (0x0340, 0x24),
    (0x0640, 1),
    (0x0720, 0x11),
];

fn ducks(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let land = at(0xf6)?;
    let lives = at(0x361)?;
    let time = [0x151, 0x155, 0x159].map(at);
    let digit = |own: Option<u8>| own.filter(|digit| *digit < 10).map(u32::from);
    let [Some(hundreds), Some(tens), Some(ones)] = time.map(digit) else { return None };
    // Zeros in front of the money are empty.
    let mut money = 0;
    for own in memory.bytes(0x324, 6)? {
        money = money * 10 + if *own == 0x24 { 0 } else { digit(Some(*own))? };
    }
    // Health is a line of dots, and the first one that isn't drawn ends it.
    let (mut health, mut most) = (0u8, 0u8);
    for dot in memory.bytes(0x340, 0x20)?.chunks_exact(4).take_while(|dot| dot[0] != 0xff) {
        if dot[0] == 0 || dot[2] & 0x3f > 3 {
            return None;
        }
        most += 1;
        health += u8::from(dot[2] & 1 == 0);
    }
    if land > 5 || lives > 9 || !(1..=8).contains(&most) {
        return None;
    }
    let names = ["The Amazon", "Transylvania", "African Mines", "The Himalayas", "The Moon"];
    let gauges = vec![
        Gauge::hearts(health, most, 1),
        Gauge::count("Money", money * 10),
        Gauge::count("Time", hundreds * 100 + tens * 10 + ones),
        Gauge::count("Lives", lives),
        Gauge::of("Treasures", (at(0xa0)? & 0x1f).count_ones(), 5u8),
    ];
    let paused = at(0xe6)? != 0;
    // In the last room of a land the screens belong to another map.
    let Some(name) = names.get(usize::from(land)) else {
        return Some(Page { paused, ..shown("", gauges)? });
    };
    let (row, rows, page) = (at(0xf1)?, at(0x2a)?, at(0x730)?);
    let across = f32::from(page) + f32::from(at(0x720)?) / 256.0;
    let down = f32::from(row) + (f32::from(at(0x640)?) / 240.0).min(0.99);
    let chart = ((6..=8).contains(&rows) && row < rows && page < 8).then(|| Chart {
        land: false,
        key: land.into(),
        size: (8, rows),
        at: (across, down),
        seen: None,
        room: None,
    });
    Some(Page { chart, paused, ..shown(*name, gauges)? })
}

const BLASTER: &[Part] =
    &[(0x0014, 1), (0x0099, 1), (0x00c1, 5), (0x00dd, 1), (0x0400, 14), (0x06f0, 3)];

fn blaster(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (area, kind, lives) = (at(0x14)?, at(0x400)?, at(0xdd)?);
    let (health, gun) = (at(0x40d)?, at(0xc3)?);
    let (column, row) = (at(0x403)?, at(0x405)?);
    let stock = memory.bytes(0x6f0, 3)?;
    if area > 15
        || !(1..0x40).contains(&kind)
        || lives > 9
        || at(0xc5)? > 15
        || at(0xc5)? & 1 != 0
        || column > 127
        || row > 127
        || stock.iter().any(|own| *own > 99)
        // Only the last bit of a hit can leave less than one line of eight.
        || (health == 0 && gun == 0 && lives == 0)
    {
        return None;
    }
    // Both bars have eight lines of 32 points.
    let lines = |points: u8| (u16::from(points) + 1) / 32;
    // Areas are up to 128 blocks wide. A square is half as wide as the screen.
    let square = |block: u8, part: u8| (f32::from(block) + f32::from(part) / 256.0) / 8.0;
    let chart = Chart {
        land: false,
        key: area.into(),
        size: (16, 16),
        at: (square(column, at(0x402)?), square(row, at(0x404)?)),
        seen: None,
        room: None,
    };
    let mut gauges = vec![Gauge::bar("Health", lines(health), 8u8)];
    // From above, and never in the tank, there is a gun that can get better.
    if area < 8 {
        gauges.push(Gauge::bar("Gun", lines(gun), 8u8));
    }
    gauges.push(Gauge::count("Lives", lives));
    let names = ["Homing", "Thunder", "Multi"];
    gauges.extend(names.into_iter().zip(stock).map(|(name, own)| Gauge::count(name, *own)));
    let names = ["Hover", "Dive", "Wall 1", "Wall 2", "Crusher", "", "Hyper", "Key"];
    let mut goals = bits(at(0x99)?, &names);
    goals.retain(|goal| !goal.name.is_empty());
    Some(Page { chart: Some(chart), goals, ..shown("", gauges)? })
}

const FAXANADU: &[Part] = &[(0x0120, 1), (0x0390, 11), (0x0431, 7), (0x04ee, 1)];

fn faxanadu(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, magic) = (at(0x431)?, at(0x39a)?);
    let gold = memory.number(0x392, 3)?;
    // Whoever draws the two bars leaves this number there.
    let drawn = at(0x4ee)? == 10;
    if !drawn || health > 80 || magic > 80 || gold > 999_999 {
        return None;
    }
    let regions = ["Eolis", "Trunk", "Mist", "Branch", "Dartmoor", "Evil Fortress"];
    let region = regions.get(usize::from(at(0x435)?))?;
    let ranks = [
        "Novice",
        "Aspirant",
        "Battler",
        "Fighter",
        "Adept",
        "Chevalier",
        "Veteran",
        "Warrior",
        "Swordman",
        "Hero",
        "Soldier",
        "Myrmidon",
        "Champion",
        "Superhero",
        "Paladin",
        "Lord",
    ];
    let rank = ranks.get(usize::from(at(0x437)?))?;
    let gauges = vec![
        Gauge::bar("Health", health, 80u8),
        Gauge::bar("Magic", magic, 80u8),
        Gauge::count("Gold", gold),
        Gauge::count("Experience", memory.word(0x390)?),
    ];
    Some(Page { paused: at(0x120)? != 0, ..shown(format!("{region}, {rank}"), gauges)? })
}

const CRYSTALIS: &[Part] = &[(0x03c0, 2), (0x0421, 1), (0x0702, 16)];

fn crystalis(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, most, level) = (at(0x3c1)?, at(0x3c0)?, at(0x421)?);
    let (magic, spells) = (at(0x708)?, at(0x709)?);
    // The first level has 48 points of health.
    if most < 48 || health > most || !(1..=16).contains(&level) || magic > spells || spells == 0 {
        return None;
    }
    shown(
        "",
        vec![
            Gauge::bar("Health", health, most),
            Gauge::bar("Magic", magic, spells),
            Gauge::count("Level", level),
            Gauge::count("Money", memory.word(0x702)?),
        ],
    )
}

const TROPICS: &[Part] = &[(0x0000, 2), (0x0111, 7)];

fn tropics(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (chapter, tries) = (at(1)? & 0x7f, at(0x117)?);
    let (most, health) = (at(0x111)?, at(0x112)?);
    if at(0)? & 0x7f > 4
        || !(1..=8).contains(&chapter)
        || !(3..=22).contains(&most)
        || health > most * 2
        || tries > 9
    {
        return None;
    }
    let gauges = vec![Gauge::hearts(health, most * 2, 2), Gauge::count("Tries", tries)];
    shown(format!("Chapter {chapter}"), gauges)
}

const RIVER: &[Part] = &[(0x003f, 4), (0x049f, 0x25)];

fn river(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (stamina, most) = (at(0x4bf)?, at(0x4c3)?);
    if !(1..=127).contains(&most) || stamina > most {
        return None;
    }
    let place = match at(0x42)? {
        0 => "Cross Town High",
        1 | 3 | 5 => "Sticksville",
        2 => "Grotto Mall",
        4 => "Sherman Park",
        6 => "Waterfront Mall",
        7 | 8 => "Capitol Avenue Bridge",
        9 | 0x10 | 0x13 => "Downtown",
        0x0a..=0x0c => "Warehouse",
        0x0d..=0x0f => "Armstrong Thru-Way",
        0x11 | 0x12 => "Flatirons Mall",
        0x14..=0x17 => "Third Wheel Factory",
        0x18 | 0x19 => "Oak Hill Mall",
        0x1a | 0x1b => "Burb Village",
        0x1c..=0x21 => "River City High",
        0x22 => "Rooftop",
        _ => return None,
    };
    let names = ["Punch", "Kick", "Weapon", "Throwing", "Agility", "Defense", "Strength"];
    let mut gauges = vec![Gauge::bar("Stamina", stamina, most)];
    for (own, name) in (0u32..).zip(names) {
        // Everybody starts with some of each.
        let points = at(0x49f + 4 * own).filter(|points| (1..=127).contains(points))?;
        gauges.push(Gauge::count(name, points));
    }
    shown(place, gauges)
}

const LEGACY: &[Part] = &[(0x0040, 0x3a)];

fn legacy(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let player = ["Xemn", "Meyna", "Roas", "Lyll", "Pochi"].get(usize::from(at(0x40)?))?;
    let numbers = memory.bytes(0x58, 4)?;
    // Life, magic, gold and keys all end at the same number.
    if numbers.iter().any(|own| *own > 109) || numbers == [0; 4] {
        return None;
    }
    let (column, row, step, down) = (at(0x47)?, at(0x48)?, at(0x44)?, at(0x45)?);
    // The map is read from the cartridge, which only has the upper half of all addresses.
    let loaded = at(0x76)? >= 0x80 && at(0x78)? >= 0x80;
    if !loaded || column > 3 || row > 16 || step > 63 || down > 0xc0 {
        return None;
    }
    // Four screens next to each other are one part. The last row is the one above the ground.
    let x = f32::from(column * 4) + f32::from(step) / 16.0;
    let y = f32::from(row) + (f32::from(down) / 192.0).min(0.99);
    let chart = (row < 16).then_some(Chart {
        land: true,
        key: 0,
        size: (16, 16),
        at: (x, y),
        seen: None,
        room: None,
    });
    let gauges = vec![
        Gauge::bar("Life", numbers[0], 109u8),
        Gauge::bar("Magic", numbers[1], 109u8),
        Gauge::count("Gold", numbers[2]),
        Gauge::count("Keys", numbers[3]),
    ];
    Some(Page { chart, ..shown(*player, gauges)? })
}

const TURTLES: &[Part] = &[(0x001b, 1), (0x0035, 1), (0x0048, 1), (0x0067, 0x14), (0x00c2, 3)];

fn turtles(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (level, who) = (at(0x48)?, at(0x67)?);
    let health = memory.bytes(0x77, 4)?;
    if at(0x1b)? != 4 || level > 5 || who > 3 || health.iter().any(|own| *own > 0x80) {
        return None;
    }
    // Eight lines each, the last one also when only a part of it is left.
    let lines = |own: u8| u16::from(own.div_ceil(16));
    let names = ["Leonardo", "Raphael", "Michelangelo", "Donatello"];
    let mate = |(name, own): (&str, &u8)| Mate {
        name: name.to_owned(),
        level: 0,
        health: Stock { now: lines(*own), most: 8 },
    };
    let team = names.into_iter().zip(health).map(mate).collect();
    let own = *health.get(usize::from(who))?;
    let gauges = vec![
        Gauge::bar("Health", lines(own), 8u8),
        // The last digit is always zero.
        Gauge::count("Score", memory.decimal_back(0xc2, 3)? * 10),
    ];
    Some(Page { team, paused: at(0x35)? != 0, ..shown(format!("Area {}", level + 1), gauges)? })
}

const MERMAID: &[Part] = &[(0x00b0, 11), (0x00e9, 1), (0x0500, 7)];

fn mermaid(memory: &Memory) -> Option<Page> {
    let (lives, hearts) = (memory.byte(0xb0)?, memory.byte(0xb1)?);
    // The most hearts there can be stand next to them, and never change.
    if memory.byte(0xba)? != 5 || lives > 9 || hearts > 5 {
        return None;
    }
    let places = [
        "Sea of Coral",
        "Sunken Ship",
        "Sea of Ice",
        "Undersea Volcano",
        "Ursula's Castle",
        "Ursula's Castle",
    ];
    let place = places.get(usize::from(memory.byte(0xe9)?))?;
    // Three hearts are there from the start, and more can be found.
    let gauges = vec![
        Gauge::hearts(hearts, hearts.max(3), 1),
        Gauge::count("Lives", lives),
        Gauge::count("Score", memory.digits(0x500, 7)?),
    ];
    shown(*place, gauges)
}

const KUNG_FU: &[Part] = &[(0x0051, 0x0f), (0x0366, 1), (0x0390, 4), (0x04a6, 1), (0x0530, 8)];

fn kung_fu(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (health, floor, player) = (at(0x4a6)?, at(0x5f)?, at(0x55)?);
    // The one who lost has less than none.
    let health = if health == 255 { 0 } else { health };
    if !(1..=3).contains(&at(0x51)?) || at(0x537)? != 0 || health > 0x30 || floor > 4 || player > 1
    {
        return None;
    }
    let lives = at(0x5c + u32::from(player)).filter(|lives| (1..=10).contains(lives))?;
    let gauges = vec![
        Gauge::bar("Health", health, 0x30u8),
        Gauge::count("Lives", lives - 1),
        Gauge::count("Time", memory.digits(0x390, 4)?),
        // The first of the seven digits is never drawn.
        Gauge::count("Score", memory.digits(0x531, 6)?),
    ];
    Some(Page { paused: at(0x366)? != 0, ..shown(format!("Floor {}", floor + 1), gauges)? })
}

const KONG: &[Part] = &[(0x0025, 11), (0x004e, 11)];

fn kong(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let (phase, lives, round) = (at(0x53)?, at(0x55)?, at(0x54)?);
    // The girders, the lifts and the rivets. The one with the pies isn't in this version.
    let place = match phase {
        1 => "25 m",
        3 => "75 m",
        4 => "100 m",
        _ => return None,
    };
    if at(0x4e)? != 0
        || at(0x58)? != 0
        || lives > 9
        || round > 98
        || !matches!(at(0x51)?, 0x18 | 0x1c)
    {
        return None;
    }
    let score = if at(0x52)? == 0 { 0x25 } else { 0x29 };
    shown(
        place,
        vec![
            Gauge::count("Lives", lives),
            Gauge::count("Level", round + 1),
            Gauge::count("Bonus", memory.decimal(0x2e, 2)?),
            Gauge::count("Score", memory.decimal(score, 3)?),
        ],
    )
}

const TETRIS: &[Part] = &[(0x0064, 0x12), (0x00c0, 2)];

fn tetris(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let place = match (at(0xc0)?, at(0xc1)?) {
        (4, 0) => "A-Type",
        (4, 1) => "B-Type",
        _ => return None,
    };
    let level = at(0x64).filter(|level| *level < 100)?;
    shown(
        place,
        vec![
            Gauge::count("Score", memory.decimal_back(0x73, 3)?),
            Gauge::count("Lines", memory.decimal_back(0x70, 2)?),
            Gauge::count("Level", level),
        ],
    )
}

const DOCTOR: &[Part] = &[(0x0046, 1), (0x030b, 0x1a), (0x0729, 0x19)];

fn doctor(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(own);
    let level = at(0x316).filter(|level| *level <= 24)?;
    let speed = ["Low", "Medium", "High"].get(usize::from(at(0x30b)?))?;
    if at(0x46)? != 4 || at(0x741)? != 0 {
        return None;
    }
    // The smallest digit comes first, and the one after it is always zero.
    let mut score = 0;
    for digit in memory.bytes(0x729, 6)?.iter().rev() {
        score = score * 10 + u32::from(Some(*digit).filter(|digit| *digit < 10)?);
    }
    shown(
        format!("{speed} speed"),
        vec![
            Gauge::count("Viruses", memory.decimal(0x324, 1)?),
            Gauge::count("Level", level),
            Gauge::count("Score", score * 10),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::page;
    use super::Page;

    type Puts = Vec<(u32, Vec<u8>)>;

    fn numbers(page: &Page) -> Vec<(&'static str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    /// A good page, which has to go away once these bytes are there too.
    fn shown_until(name: &str, puts: &Puts, bad: (u32, Vec<u8>)) -> Page {
        let shown = page("NES", name, puts).expect("a page");
        let mut puts = puts.clone();
        puts.push(bad);
        assert_eq!(page("NES", name, &puts), None, "{name}");
        shown
    }

    #[test]
    fn the_three_castlevania_games_count_in_bars() {
        let puts = vec![
            (0x18, vec![5]),
            (0x2a, vec![4]),
            (0x42, vec![0x85, 0x02, 61]),
            (0x71, vec![0x15]),
            (0x7fc, vec![0x00, 0x23, 0x01]),
        ];
        let shown = shown_until("Castlevania (USA) (Rev 1)", &puts, (0x18, vec![2]));
        let good = [("Health", 16), ("Hearts", 15), ("Lives", 3), ("Time", 285), ("Score", 12_300)];
        assert_eq!(numbers(&shown), good);

        let puts = vec![
            (0x18, vec![5]),
            (0x31, vec![3]),
            (0x46, vec![0x40, 0x01, 0x99, 0x02, 0, 0, 2, 1]),
            (0x80, vec![24, 48, 1, 0x12]),
        ];
        let name = "Castlevania II - Simon's Quest (USA)";
        let shown = shown_until(name, &puts, (0x81, vec![0]));
        assert_eq!((shown.place.as_str(), shown.gauges[0].most), ("Night", 6));
        let good = [
            ("Health", 3),
            ("Hearts", 299),
            ("Experience", 140),
            ("Lives", 3),
            ("Laurels", 2),
            ("Garlic", 1),
            ("Day", 12),
        ];
        assert_eq!(numbers(&shown), good);

        let puts = vec![
            (0x18, vec![4]),
            (0x32, vec![2]),
            (0x35, vec![0x02, 0x50, 0x07, 0x00]),
            (0x3c, vec![33]),
            (0x7e, vec![0x30, 0x04]),
            (0x84, vec![0x08]),
        ];
        let name = "Castlevania III - Dracula's Curse (USA)";
        let shown = shown_until(name, &puts, (0x3c, vec![65]));
        assert_eq!(shown.place, "Mad Forest");
        let good = [("Health", 9), ("Hearts", 8), ("Lives", 2), ("Time", 430), ("Score", 750)];
        assert_eq!(numbers(&shown), good);
    }

    #[test]
    fn contra_and_super_c_know_their_stages() {
        let puts =
            vec![(0x18, vec![5]), (0x25, vec![1]), (0x30, vec![2, 0, 2]), (0x7e2, vec![0x2c, 1])];
        // While it shows itself nobody plays.
        let shown = shown_until("Contra (USA)", &puts, (0x1c, vec![1]));
        assert!(shown.paused);
        assert_eq!(shown.place, "Waterfall");
        assert_eq!(numbers(&shown), [("Lives", 2), ("Score", 30_000)]);

        let puts = vec![(0x18, vec![4]), (0x50, vec![4, 0, 0, 6]), (0x7e3, vec![0x50, 0x12, 0])];
        let shown = shown_until("Super C (USA)", &puts, (0x18, vec![1]));
        assert_eq!(shown.place, "The Cliff");
        assert_eq!(numbers(&shown), [("Lives", 6), ("Score", 12_500)]);
    }

    #[test]
    fn punch_out_shows_the_fight() {
        let puts = vec![
            (6, vec![2]),
            (0x300, vec![1, 0, 1, 0, 2, 9]),
            (0x323, vec![1, 5]),
            (0x342, vec![1]),
            (0x392, vec![60, 60, 0, 0, 0, 96]),
            (0x3e8, vec![0, 0, 4, 1, 0, 0]),
        ];
        let shown = shown_until("Mike Tyson's Punch-Out!! (USA)", &puts, (0x1d, vec![0xff]));
        assert_eq!(shown.place, "Round 2");
        let good = [("Health", 60), ("Hearts", 15), ("Stars", 1), ("Clock", 89), ("Points", 4100)];
        assert_eq!(numbers(&shown), good);
    }

    #[test]
    fn ninja_gaiden_names_the_act() {
        let puts = vec![(0x63, vec![140, 25, 13]), (0x6d, vec![5]), (0x76, vec![2])];
        let shown = shown_until("Ninja Gaiden (USA)", &puts, (0x65, vec![17]));
        assert_eq!(shown.place, "Act 3-1");
        let good = [("Health", 13), ("Lives", 2), ("Spirit", 25), ("Time", 140)];
        assert_eq!(numbers(&shown), good);
    }

    #[test]
    fn ducktales_has_a_map_for_each_land() {
        let mut puts = vec![
            (0x2a, vec![7]),
            (0xa0, vec![0b10]),
            (0xf1, vec![5]),
            (0xf6, vec![0]),
            (0x151, vec![4, 0, 0, 0, 9, 0, 0, 0, 8]),
            (0x324, vec![0x24, 0x24, 0x24, 2, 0, 0]),
            (0x340, vec![20, 7, 0, 9, 20, 7, 0, 18, 20, 7, 1, 27, 0xff]),
            (0x361, vec![2]),
            (0x640, vec![120]),
            (0x720, vec![0x80]),
            (0x730, vec![3]),
        ];
        let shown = shown_until("DuckTales (USA)", &puts, (0x340, vec![0xff]));
        assert_eq!(shown.place, "The Amazon");
        assert_eq!(shown.gauges[0].most, 3);
        let good = [("Hearts", 2), ("Money", 2000), ("Time", 498), ("Lives", 2), ("Treasures", 1)];
        assert_eq!(numbers(&shown), good);
        let chart = shown.chart.expect("a map");
        assert_eq!((chart.size, chart.at), ((8, 7), (3.5, 5.5)));
        puts.push((0xf6, vec![5]));
        assert_eq!(page("NES", "DuckTales (USA)", &puts).expect("a page").chart, None);
    }

    #[test]
    fn blaster_master_follows_the_tank() {
        let mut puts = vec![
            (0x14, vec![8]),
            (0x99, vec![0x41]),
            (0xc3, vec![0x7f]),
            (0xdd, vec![2]),
            (0x400, vec![3, 0, 0, 20, 0, 100]),
            (0x40d, vec![0xbf]),
            (0x6f0, vec![5, 6, 7]),
        ];
        let shown = shown_until("Blaster Master (USA)", &puts, (0x400, vec![0]));
        assert_eq!(shown.chart.as_ref().map(|chart| (chart.key, chart.at)), Some((8, (2.5, 12.5))));
        let good = [("Health", 6), ("Lives", 2), ("Homing", 5), ("Thunder", 6), ("Multi", 7)];
        assert_eq!(numbers(&shown), good);
        let done: Vec<_> =
            shown.goals.iter().filter(|goal| goal.done).map(|goal| goal.name).collect();
        assert_eq!(done, ["Hover", "Hyper"]);
        puts.push((0x14, vec![1]));
        let above = page("NES", "Blaster Master (USA)", &puts).expect("a page");
        assert_eq!(numbers(&above)[1], ("Gun", 4));
    }

    #[test]
    fn faxanadu_shows_the_rank() {
        let puts = vec![
            (0x390, vec![0xe8, 3, 0xdc, 5, 0]),
            (0x39a, vec![40]),
            (0x431, vec![72]),
            (0x435, vec![1, 0, 2]),
            (0x4ee, vec![10]),
        ];
        let shown = shown_until("Faxanadu (USA)", &puts, (0x4ee, vec![0]));
        assert_eq!(shown.place, "Trunk, Battler");
        let good = [("Health", 72), ("Magic", 40), ("Gold", 1500), ("Experience", 1000)];
        assert_eq!(numbers(&shown), good);
    }

    #[test]
    fn crystalis_shows_the_hero() {
        let puts = vec![
            (0x3c0, vec![64, 50]),
            (0x421, vec![2]),
            (0x702, vec![200, 0]),
            (0x708, vec![30, 40]),
        ];
        let shown = shown_until("Crystalis (USA)", &puts, (0x3c0, vec![0]));
        let good = [("Health", 50), ("Magic", 30), ("Level", 2), ("Money", 200)];
        assert_eq!(numbers(&shown), good);
    }

    #[test]
    fn startropics_counts_halves_of_hearts() {
        let puts = vec![(0, vec![3, 0x82]), (0x111, vec![5, 7]), (0x117, vec![3])];
        let shown = shown_until("StarTropics (USA)", &puts, (1, vec![0]));
        assert_eq!(shown.place, "Chapter 2");
        assert_eq!(
            (shown.gauges[0].most, numbers(&shown)),
            (10, vec![("Hearts", 7), ("Tries", 3)])
        );
    }

    #[test]
    fn river_city_ransom_shows_the_strengths() {
        let mut puts: Puts = (0..7).map(|own| (0x49f + 4 * own, vec![10 + own as u8])).collect();
        puts.extend([(0x42, vec![4]), (0x4bf, vec![30]), (0x4c3, vec![40])]);
        let shown = shown_until("River City Ransom (USA)", &puts, (0x4c3, vec![0]));
        assert_eq!(shown.place, "Sherman Park");
        assert_eq!((numbers(&shown)[0], numbers(&shown)[7]), (("Stamina", 30), ("Strength", 16)));
        assert!(page("NES", "Street Gangs (Europe)", &puts).is_some());
    }

    #[test]
    fn legacy_of_the_wizard_has_a_map() {
        let puts = vec![
            (0x40, vec![2]),
            (0x44, vec![24, 96]),
            (0x47, vec![1, 9]),
            (0x58, vec![80, 70, 12, 3]),
            (0x75, vec![0, 0x81, 0, 0x84]),
        ];
        let shown = shown_until("Legacy of the Wizard (USA)", &puts, (0x40, vec![6]));
        assert_eq!(shown.place, "Roas");
        assert_eq!(shown.chart.as_ref().map(|chart| chart.at), Some((5.5, 9.5)));
        let good = [("Life", 80), ("Magic", 70), ("Gold", 12), ("Keys", 3)];
        assert_eq!(numbers(&shown), good);
    }

    #[test]
    fn the_turtles_are_a_team() {
        let puts = vec![
            (0x1b, vec![4]),
            (0x48, vec![1]),
            (0x67, vec![3]),
            (0x77, vec![0x80, 0x31, 0, 0x40]),
            (0xc2, vec![0x20, 0x01, 0]),
        ];
        let name = "Teenage Mutant Ninja Turtles (USA)";
        let shown = shown_until(name, &puts, (0x1b, vec![0]));
        assert_eq!(shown.place, "Area 2");
        let team: Vec<_> = shown.team.iter().map(|mate| mate.health.now).collect();
        assert_eq!(team, [8, 4, 0, 4]);
        assert_eq!(numbers(&shown), [("Health", 4), ("Score", 1200)]);
    }

    #[test]
    fn the_little_mermaid_has_three_hearts() {
        let puts = vec![
            (0xb0, vec![2, 1]),
            (0xba, vec![5]),
            (0xe9, vec![1]),
            (0x500, vec![0, 0, 1, 2, 3, 0, 0]),
        ];
        let shown = shown_until("Little Mermaid, The (USA)", &puts, (0xb0, vec![10]));
        assert_eq!((shown.place.as_str(), shown.gauges[0].most), ("Sunken Ship", 3));
        assert_eq!(numbers(&shown), [("Hearts", 1), ("Lives", 2), ("Score", 12_300)]);
    }

    #[test]
    fn kung_fu_leaves_out_the_life_that_is_played() {
        let puts = vec![
            (0x51, vec![2]),
            (0x5c, vec![3]),
            (0x5f, vec![1]),
            (0x390, vec![1, 5, 0, 2]),
            (0x4a6, vec![0x20]),
            (0x530, vec![0, 0, 1, 0, 2, 0, 0]),
        ];
        let shown = shown_until("Kung Fu (Japan, USA)", &puts, (0x537, vec![15]));
        assert_eq!(shown.place, "Floor 2");
        let good = [("Health", 32), ("Lives", 2), ("Time", 1502), ("Score", 10_200)];
        assert_eq!(numbers(&shown), good);
    }

    #[test]
    fn donkey_kong_counts_levels_from_one() {
        let puts =
            vec![(0x25, vec![0, 0x47, 0]), (0x2e, vec![0x38, 0]), (0x51, vec![0x18, 0, 4, 1, 2])];
        let shown = shown_until("Donkey Kong (World) (Rev 1)", &puts, (0x58, vec![1]));
        assert_eq!(shown.place, "100 m");
        let good = [("Lives", 2), ("Level", 2), ("Bonus", 3800), ("Score", 4700)];
        assert_eq!(numbers(&shown), good);
    }

    #[test]
    fn tetris_and_dr_mario_show_only_a_real_game() {
        let puts = vec![
            (0x64, vec![9]),
            (0x70, vec![0x34, 0x01]),
            (0x73, vec![0x21, 0x43, 0x05]),
            (0xc0, vec![4]),
        ];
        let shown = shown_until("Tetris (USA)", &puts, (0xc0, vec![5]));
        assert_eq!(shown.place, "A-Type");
        assert_eq!(numbers(&shown), [("Score", 54_321), ("Lines", 134), ("Level", 9)]);

        let puts = vec![
            (0x46, vec![4]),
            (0x30b, vec![1]),
            (0x316, vec![10]),
            (0x324, vec![0x44]),
            (0x729, vec![0, 3, 2]),
        ];
        let shown = shown_until("Dr. Mario (Japan, USA)", &puts, (0x741, vec![1]));
        assert_eq!(shown.place, "Medium speed");
        assert_eq!(numbers(&shown), [("Viruses", 44), ("Level", 10), ("Score", 2300)]);
    }
}

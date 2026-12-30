//! Runs and jumps with somebody from a cartoon, or who could be.

use super::super::super::Goal;
use super::*;

pub(in super::super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Castle of Illusion Starring Mickey Mouse",
        systems: MEGA,
        titles: &["castle of illusion", "mickey mouse castle of illusion"],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, CASTLE),
        read: castle,
        source: "github.com/Darhkfox/MickeyAndDonaldCollection, docs/re_coi_game.md",
    },
    Sheet {
        name: "QuackShot Starring Donald Duck",
        systems: MEGA,
        titles: &[
            "quackshot",
            "quack shot",
            "quack shot starring donald duck",
            "quackshot i love donald duck guruzia ou no hihou",
            "quackshot starring donald duck ~ quackshot i love donald duck guruzia ou no hihou",
        ],
        bus: Bus::Mega,
        regions: EVERYWHERE,
        codes: &[],
        ask: |memory| once(memory, QUACK),
        read: quack,
        source: "github.com/Darhkfox/MickeyAndDonaldCollection, docs/re_qs_game.md",
    },
    Sheet {
        name: "World of Illusion Starring Mickey Mouse and Donald Duck",
        systems: MEGA,
        titles: &["world of illusion", "world of illusion starring mickey mouse"],
        bus: Bus::Mega,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, MAGIC),
        read: magic,
        source: "github.com/Darhkfox/MickeyAndDonaldCollection, docs/re_woi_game.md",
    },
    Sheet {
        name: "Kid Chameleon",
        systems: MEGA,
        titles: &[],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, KID),
        read: kid,
        source: "github.com/sonicretro/kid-chameleon-disasm, variables.asm and doc/level_list.txt",
    },
    Sheet {
        name: "Disney's Aladdin",
        systems: MEGA,
        titles: &["aladdin"],
        bus: Bus::Mega,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, LAMP),
        read: lamp,
        source: "github.com/Darhkfox/AladdinCollection, src/game/md_aladdin.cpp",
    },
    Sheet {
        name: "Earthworm Jim",
        systems: MEGA,
        titles: &[],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, &[part(0xa6c8, 1), part(0xfbf4, 4), part(0xfbfd, 3)]),
        read: |memory| worm(memory, 0xa6c8, 0xfbf4, 0xfbfd),
        source: "github.com/AshJamB/Earthworm-Jim-Collection, docs/re_ewj1.md",
    },
    Sheet {
        name: "Earthworm Jim 2",
        systems: MEGA,
        titles: &[],
        bus: Bus::Mega,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, &[part(0xa1ea, 1), part(0xfade, 4), part(0xfafd, 3)]),
        read: |memory| worm(memory, 0xa1ea, 0xfade, 0xfafd),
        source: "github.com/AshJamB/Earthworm-Jim-Collection, docs/re_ewj2.md",
    },
    Sheet {
        name: "Vectorman",
        systems: MEGA,
        titles: &[],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, ORBS_1),
        read: orbs_1,
        source: "github.com/thefixinhixon/VectorRecomp, docs/RAM_MAP.md",
    },
    Sheet {
        name: "Wonder Boy in Monster World",
        systems: MEGA,
        titles: &["wonder boy v monster world iii"],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, BOY),
        read: boy,
        source: "github.com/matthewkris/wbmw-decomp, docs/NOTES.md and port/hud.c",
    },
    Sheet {
        name: "Flicky",
        systems: MEGA,
        titles: &[],
        bus: Bus::Mega,
        regions: WEST,
        codes: &[],
        ask: |memory| once(memory, CHICKS),
        read: chicks,
        source: "github.com/RetrolariumLab/flicky_src, src/memory/ram.inc and docs/ram_fields.md",
    },
    Sheet {
        name: "Dr. Robotnik's Mean Bean Machine",
        systems: MEGA,
        titles: &["mean bean machine", "robotniks mean bean machine"],
        bus: Bus::Mega,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, BEANS),
        read: beans,
        source: "github.com/Scrambled-Beans/drmbm-md-disasm, include/constants/ram.asm and drmbm.asm",
    },
];

const CASTLE: &[Part] = &[part(0xf22c, 4), part(0xf300, 0x28), part(0xf40a, 0x14), part(0xff42, 2)];

fn castle(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    let mode = ram.word(0xf300)? & 0x7f;
    if !matches!(mode, 0x0c | 0x0e | 0x10 | 0x20 | 0x22 | 0x24 | 0x26) || ram.byte(0xf40a)? != 0 {
        return None;
    }
    let place = match ram.word(0xff42)? {
        0..=4 => "The Enchanted Forest",
        5..=8 => "Toyland",
        9..=0x0c => "The Storm",
        0x0d..=0x16 => "The Library",
        0x17..=0x1a => "The Clock Tower",
        0x1b => "The Castle of Illusion",
        _ => return None,
    };
    let (power, tries, items) = (ram.word(0xf322)?, ram.word(0xf324)?, ram.word(0xf320)?);
    let score = ram.long(0xf22c)?;
    if tries > 99 || items > 99 || score > 99_999_999 {
        return None;
    }
    let gauges = vec![
        Gauge::of("Power", power, 5u8),
        Gauge::count("Tries", tries),
        Gauge::count("Items", items),
        Gauge::count("Score", score),
    ];
    let paused = ram.byte(0xf41d)? & 1 != 0;
    Some(Page { place: place.to_owned(), gauges, paused, ..Page::default() })
}

const QUACK: &[Part] =
    &[part(0x8f34, 2), part(0x8f90, 0x0c), part(0xeee0, 0x10), part(0xef34, 4), part(0xff18, 2)];

fn quack(memory: &Memory) -> Option<Page> {
    const PLACES: [&str; 9] = [
        "Duckburg",
        "Mexico",
        "Transylvania",
        "Viking Ship",
        "South Pole",
        "Maharajah",
        "Egypt",
        "Hideout",
        "The Island",
    ];
    const FINDS: [(u16, &str); 8] = [
        (0xeee0, "Hero Key"),
        (0xeee1, "Viking Key"),
        (0xeee2, "Sphinx Tear"),
        (0xeee3, "Scepter of Ra"),
        (0xeee5, "Viking Diary"),
        (0xeee7, "Bubble Gum"),
        (0xeee4, "Red Plunger"),
        (0xeeed, "Green Plunger"),
    ];
    let ram = Ram(memory);
    let mode = ram.word(0xff18)? & 0xff;
    // The map, on the way, in the game and on its break.
    if !matches!(mode, 2..=5 | 8) {
        return None;
    }
    let place = PLACES.get(usize::from(ram.word(0x8f34)?).checked_sub(1)?)?;
    let word = |own: u16, most: u16| ram.word(own).filter(|now| *now <= most);
    let mut gauges = vec![
        Gauge::of("Power", word(0x8f96, 8)?, 8u8),
        Gauge::count("Lives", word(0x8f98, 99)?),
        Gauge::count("Popcorn", word(0x8f90, 95)?),
        Gauge::of("Temper", word(0x8f9a, 5)?, 5u8),
        Gauge::count("Score", ram.long(0xef34)?.checked_mul(10)?),
    ];
    if ram.byte(0xeee7)? != 0 {
        gauges.insert(3, Gauge::count("Bubble Gum", word(0x8f92, 50)?));
    }
    let mut goals = Vec::new();
    for (own, name) in FINDS {
        goals.push(Goal { name, done: ram.byte(own)? != 0 });
    }
    Some(Page { place: (*place).to_owned(), gauges, goals, paused: mode == 8, ..Page::default() })
}

const MAGIC: &[Part] = &[
    part(0xa038, 1),
    part(0xa0b8, 1),
    part(0xfcc2, 2),
    part(0xfd52, 2),
    part(0xfd5e, 1),
    part(0xffd0, 0x0c),
];

fn magic(memory: &Memory) -> Option<Page> {
    const LEVELS: [&str; 5] =
        ["Enchanted Forest", "Rocky Mountain", "Under the Sea", "Giant House", "Magician's Castle"];
    let ram = Ram(memory);
    let mode = ram.word(0xffd0)? & 0x7f;
    if !matches!(mode, 0x02 | 0x03 | 0x0c) || ram.byte(0xfd5e)? != 0 {
        return None;
    }
    let place = LEVELS.get(usize::from(ram.word(0xffda)?).checked_sub(1)?)?;
    let (tries, cards) = (ram.word(0xfd52)?, ram.word(0xfcc2)?);
    if tries > 99 {
        return None;
    }
    let mut gauges = vec![
        Gauge::hearts(ram.byte(0xa038)?, 8u8, 1),
        Gauge::count("Tries", tries),
        Gauge::of("Cards", cards, 52u8),
    ];
    if ram.word(0xffd8)? & 2 != 0 {
        gauges.insert(1, Gauge::of("Player 2", ram.byte(0xa0b8)?, 8u8));
    }
    Some(Page { place: (*place).to_owned(), gauges, paused: mode == 0x0c, ..Page::default() })
}

const KID: &[Part] = &[part(0xfad0, 1), part(0xfbc9, 3), part(0xfc1e, 0x32)];

/// The levels in the order of their numbers. Those behind a hidden way have no names of their own.
const LEVELS: [&str; 106] = [
    "Blue Lake Woods 1",
    "Blue Lake Woods 2",
    "Highwater Pass 1",
    "Highwater Pass 2",
    "Under Skull Mountain 1",
    "Under Skull Mountain 2",
    "Under Skull Mountain 3",
    "Isle of the Lion Lord",
    "Hills of the Warrior 1",
    "Hills of the Warrior 2",
    "Windy City",
    "Sinister Sewers",
    "The Crystal Crags 1",
    "The Crystal Crags 2",
    "Dragonspike",
    "Stormwalk Mountain",
    "Shishkaboss",
    "The Whispering Woods 1",
    "The Whispering Woods 2",
    "Devil's Marsh 1",
    "Devil's Marsh 2",
    "Knight's Isle",
    "Whale Grotto",
    "Hoverboard Beach",
    "Pyramids of Peril",
    "Madmaze Mountain",
    "The Deadly Skyscrapers",
    "Skydragon Castle 1",
    "Skydragon Castle 2",
    "Coral Blade Grotto",
    "Boomerang Bosses",
    "Woods of Despair 1",
    "Woods of Despair 2",
    "Forced Entry",
    "The Cliffs of Illusion",
    "Lion's Den",
    "Wind Castles 1",
    "Wind Castles 2",
    "Blizzard Mountain",
    "Caves of Ice",
    "The Nightmare Peaks 1",
    "The Nightmare Peaks 2",
    "Bagel Brothers",
    "Diamond Edge",
    "The Hills Have Eyes",
    "Secrets in the Rocks",
    "Ice God's Vengeance",
    "Beneath the Twisted Hills",
    "Alien Isle",
    "The Land Below",
    "The Final Marathon",
    "Plethora",
    "The Pinnacle",
    "Hidden Canyon",
    "The Caged Beasts",
    "Crab Cove",
    "The Crypt",
    "The Forbidden Tombs",
    "Stairway to Oblivion",
    "The Valley of Life",
    "The Black Pit",
    "Frosty Doom",
    "Bloody Swamp",
    "Scorpion Isle",
    "Towers of Blood",
    "The Crypt",
    "Alien Twilight",
    "Tunnels Beneath the Woods",
    "Hills of Forever",
    "Monster Island",
    "The Shimmering Caves",
    "The Crypt",
    "Sky Fortress",
    "Elsewhere 1",
    "Elsewhere 2",
    "Elsewhere 3",
    "Elsewhere 4",
    "Elsewhere 5",
    "Elsewhere 6",
    "Elsewhere 7",
    "Elsewhere 8",
    "Elsewhere 10",
    "Elsewhere 9",
    "Elsewhere 11",
    "Elsewhere 12",
    "Elsewhere 13",
    "Elsewhere 14",
    "Elsewhere 32",
    "Elsewhere 16",
    "Elsewhere 15",
    "Elsewhere 17",
    "Elsewhere 19",
    "Elsewhere 18",
    "Elsewhere 22",
    "Elsewhere 20",
    "Elsewhere 21",
    "Elsewhere 23",
    "Elsewhere 24",
    "Elsewhere 25",
    "Elsewhere 26",
    "Elsewhere 27",
    "Elsewhere 28",
    "Elsewhere 29",
    "Elsewhere 30",
    "Elsewhere 31",
    "The Crypt",
];

fn kid(memory: &Memory) -> Option<Page> {
    // Without a helmet, and with each of them in the order of their numbers.
    const HITS: [u16; 10] = [2, 3, 3, 3, 3, 3, 5, 3, 3, 3];
    let ram = Ram(memory);
    if ram.word(0xfbca)? != 0x0c || ram.byte(0xfbc9)? != 0 {
        return None;
    }
    let place = LEVELS.get(usize::from(ram.word(0xfc44)?))?;
    let most = HITS.get(usize::from(ram.word(0xfc46)?))?.checked_add(ram.word(0xfc4a)?)?;
    let (health, lives, gems) = (ram.word(0xfc40)?, ram.word(0xfc3e)?, ram.word(0xfc42)?);
    let (minutes, tens, ones) = (ram.word(0xfc22)?, ram.word(0xfc20)?, ram.word(0xfc1e)?);
    let score = ram.long(0xfc4c)?;
    if health > most || lives > 99 || gems > 99 || minutes > 9 || tens > 5 || ones > 9 {
        return None;
    }
    let gauges = vec![
        Gauge::of("Hits", health, most),
        Gauge::count("Lives", lives),
        Gauge::count("Diamonds", gems),
        Gauge::clock("Time left", minutes * 60 + tens * 10 + ones),
        Gauge::count("Score", score),
    ];
    let paused = ram.byte(0xfad0)? != 0;
    Some(Page { place: (*place).to_owned(), gauges, paused, ..Page::default() })
}

const LAMP: &[Part] = &[part(0x7e3c, 1), part(0xefe0, 4), part(0xeffa, 1)];

/// It keeps its numbers as the letters that it draws.
fn lamp(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    let health = ram.byte(0xeffa)?;
    if !(1..=8).contains(&health) {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", health, 8u8),
        Gauge::count("Lives", ram.written(0x7e3c, 1)?),
        Gauge::count("Apples", ram.written(0xefe0, 2)?),
        Gauge::count("Gems", ram.written(0xefe2, 2)?),
    ];
    Some(Page { gauges, ..Page::default() })
}

/// So do both games with the worm.
fn worm(memory: &Memory, lives: u16, shots: u16, health: u16) -> Option<Page> {
    let ram = Ram(memory);
    let gauges = vec![
        Gauge::count("Health", ram.written(health, 3)?),
        Gauge::count("Shots", ram.written(shots, 4)?),
        Gauge::count("Lives", ram.written(lives, 1)?),
    ];
    Some(Page { gauges, ..Page::default() })
}

const ORBS_1: &[Part] = &[part(0xc474, 0x0c), part(0xe864, 0x30), part(0xe994, 1)];

fn orbs_1(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    // No level, or nobody in it whose place is known: menus, the story and the end.
    if ram.byte(0xc47e)? > 0x0f || ram.byte(0xc475)? != 0xff {
        return None;
    }
    let (health, lives, day) = (ram.byte(0xe879)?, ram.byte(0xe87d)?, ram.byte(0xe994)?);
    let (minutes, seconds) = (ram.byte(0xe890)?, ram.byte(0xe891)?);
    if health > 20 || !(1..=99).contains(&lives) || day > 15 || minutes > 9 || seconds > 59 {
        return None;
    }
    let mut gauges = vec![
        Gauge::count("Health", health),
        // The life that is being played has no picture.
        Gauge::count("Lives left", lives - 1),
        Gauge::clock("Time left", u16::from(minutes) * 60 + u16::from(seconds)),
        Gauge::count("Score", ram.long(0xe864)?),
    ];
    let times = ram.byte(0xe881)?;
    if (2..=10).contains(&times) {
        gauges.push(Gauge::count("Score times", times));
    }
    Some(Page { place: format!("Day {}", day + 1), gauges, ..Page::default() })
}

const BOY: &[Part] = &[part(0x962c, 4), part(0x9668, 2), part(0x9f00, 2), part(0xda00, 2)];

fn boy(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    // Each heart is 256, and there are never parts of one more.
    let (health, most, gold) = (ram.word(0xda00)?, ram.word(0x9f00)?, ram.long(0x962c)?);
    let hearts = most / 256;
    if most % 256 != 0 || !(1..=14).contains(&hearts) || health > most || gold > 999_999 {
        return None;
    }
    if ram.byte(0x9668)? > 18 {
        return None;
    }
    let gauges = vec![Gauge::hearts(health, most, 256), Gauge::count("Gold", gold)];
    Some(Page { gauges, ..Page::default() })
}

const CHICKS: &[Part] = &[part(0xd2a0, 6), part(0xd82c, 1), part(0xd87e, 6), part(0xffc0, 2)];

fn chicks(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    if ram.word(0xffc0)? & 0x7fff != 0x24 || ram.byte(0xd2a5)? != 0 {
        return None;
    }
    let (round, lives, left) = (ram.decimal(0xd82c, 1)?, ram.byte(0xd882)?, ram.byte(0xd883)?);
    if round == 0 || lives > 99 || left > 8 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Chicks to find", left),
        // The life that is being played has no picture.
        Gauge::count("Lives left", lives.saturating_sub(1)),
        Gauge::count("Score", ram.decimal(0xd87e, 4)?),
    ];
    Some(Page { place: format!("Round {round}"), gauges, ..Page::default() })
}

const BEANS: &[Part] = &[part(0x0112, 0x18), part(0x0143, 1), part(0x1964, 1), part(0xe000, 0x2c)];

/// Whom one meets, with the number that the game has for them, in their order.
const RIVALS: [(u16, &str); 13] = [
    (3, "Arms"),
    (1, "Frankly"),
    (14, "Humpty"),
    (7, "Coconuts"),
    (6, "Davy Sprocket"),
    (15, "Skweel"),
    (2, "Dynamight"),
    (5, "Grounder"),
    (8, "Spike"),
    (9, "Sir Ffuzzy-Logik"),
    (10, "Dragon Breath"),
    (11, "Scratch"),
    (12, "Dr. Robotnik"),
];

fn beans(memory: &Memory) -> Option<Page> {
    let ram = Ram(memory);
    // Somebody is playing on the left, and against the machine.
    if ram.byte(0xe000)? != 0xf1 || ram.byte(0xe02a)? != 0 || ram.byte(0x1964)? != 0 {
        return None;
    }
    let (stage, score) = (ram.byte(0x0112)?, ram.long(0xe00a)?);
    if stage > 15 || score > 99_999_999 {
        return None;
    }
    let rival = u16::from(ram.byte(0x0113)?);
    let name = RIVALS.iter().find(|(number, _)| *number == rival).map(|(_, name)| *name);
    let place = match (stage, name) {
        (0..=2, _) => format!("Lesson {}", stage + 1),
        (_, Some(name)) => format!("Stage {}, {name}", stage - 2),
        (_, None) => format!("Stage {}", stage - 2),
    };
    let mut goals = Vec::new();
    for (number, name) in RIVALS {
        goals.push(Goal { name, done: ram.byte(0x0116 + number)? != 0 });
    }
    let gauges = vec![Gauge::count("Score", score)];
    let paused = ram.byte(0x0143)? != 0;
    Some(Page { place, gauges, goals, paused, ..Page::default() })
}

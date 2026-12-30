//! Action games of the Super Nintendo.

use super::super::sheet::Region::{America, Europe, Japan};
use super::super::{Bus, Gauge, Goal, Memory, Page, Part, Sheet};
use super::once;

const SNES: &[&str] = &["SNES"];

pub(super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Mega Man X",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, X),
        read: x,
        source: "github.com/KramerJeff/mega-man-x-decomp and tjsander/megaman-x-bossrush",
    },
    Sheet {
        name: "Mega Man X2",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, LATER),
        read: |memory| later(memory, 0, &SECOND),
        source: "github.com/Coltaho/Autosplitters, MMX2autosplit.asl; \
                 github.com/llethas/mmx2_fastrom_plus, Documentation/ASM; \
                 github.com/mstan/MegaManX2Recomp, tools/test_widescreen_encounters.py",
    },
    Sheet {
        name: "Mega Man X3",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, LATER),
        read: |memory| later(memory, 1, &THIRD),
        source: "github.com/justin3009/MMX3-ZeroProject, MMX3_VariousAddresses.asm; \
                 github.com/mstan/MegamanX3SNESRecomp, src/x3_coop.c and tests",
    },
    Sheet {
        name: "Mega Man 7",
        systems: SNES,
        titles: &["mega man vii"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, SEVEN),
        read: seven,
        source: "github.com/Yoshifanatic1/Mega-Man-7-Disassembly, MM7/Routine_Macros_MM7.asm",
    },
    Sheet {
        name: "Super Castlevania IV",
        systems: SNES,
        titles: &["akumajou dracula"],
        bus: Bus::Snes,
        regions: &[America, Japan],
        codes: &[],
        ask: |memory| once(memory, WHIP),
        read: whip,
        source: "github.com/bogaa/dizProjects and github.com/Farama-Foundation/stable-retro",
    },
    Sheet {
        name: "Contra III: The Alien Wars",
        systems: SNES,
        titles: &["contra iii", "contra 3 alien wars", "contra 3"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, CONTRA),
        read: contra,
        source: "github.com/lautarodragan/contra3-disassembly, src/ram.inc and engine/hdma.asm",
    },
    Sheet {
        name: "Super Ghouls 'n Ghosts",
        systems: SNES,
        titles: &["super ghoulsn ghosts"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, GHOSTS),
        read: ghosts,
        source: "github.com/FredYeye/Super-Ghouls-n-Ghosts-Disassembly, ram_map.asm and bank01.asm",
    },
    Sheet {
        name: "Teenage Mutant Ninja Turtles IV: Turtles in Time",
        systems: SNES,
        titles: &[
            "teenage mutant hero turtles iv turtles in time",
            "teenage mutant ninja turtles turtles in time",
        ],
        bus: Bus::Snes,
        regions: &[America, Europe],
        codes: &[],
        ask: |memory| once(memory, TURTLES),
        read: turtles,
        source: "github.com/Yoshifanatic1/TMNT-IV---Turtles-In-Time-SNES-Disassembly",
    },
    Sheet {
        name: "Aladdin",
        systems: SNES,
        titles: &["disneys aladdin"],
        bus: Bus::Snes,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| once(memory, LAMP),
        read: lamp,
        source: "github.com/jeff-strutb/aladdinsvhc, wram_state.h and hud.asm",
    },
    Sheet {
        name: "ActRaiser",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America, Europe],
        codes: &[],
        ask: |memory| once(memory, RAISER),
        read: raiser,
        source: "github.com/DerrickGold/ar-recomp, src/actraiser_game.h",
    },
];

const RAM: u32 = 0x7e_0000;

const X: &[Part] = &[(0x7e_0038, 1), (0x7e_00d1, 2), (0x7e_0bcf, 1), (0x7e_1f7a, 0x21)];

/// The stages of Mega Man X, by their numbers. Those of Sigma come behind them.
const STAGES: [&str; 9] = [
    "Highway",
    "Launch Octopus",
    "Sting Chameleon",
    "Armored Armadillo",
    "Flame Mammoth",
    "Storm Eagle",
    "Spark Mandrill",
    "Boomer Kuwanger",
    "Chill Penguin",
];

const FIRST: [&str; 8] = [
    "Homing Torpedo",
    "Chameleon Sting",
    "Rolling Shield",
    "Fire Wave",
    "Storm Tornado",
    "Electric Spark",
    "Boomerang Cutter",
    "Shotgun Ice",
];

const SECOND: [&str; 8] = [
    "Crystal Hunter",
    "Bubble Splash",
    "Silk Shot",
    "Spin Wheel",
    "Sonic Slicer",
    "Strike Chain",
    "Magnet Mine",
    "Speed Burner",
];

const THIRD: [&str; 8] = [
    "Acid Burst",
    "Parasitic Bomb",
    "Triad Thunder",
    "Spinning Blade",
    "Ray Splasher",
    "Gravity Well",
    "Frost Shield",
    "Tornado Fang",
];

/// Where the numbers of an X game are.
struct Hero {
    health: u32,
    most: u32,
    lives: u32,
    /// Where the four tanks are, if that is known.
    tanks: Option<u32>,
    /// The first of the eight weapons, each of which has two bytes.
    weapons: u32,
}

/// The page of an X game, with the weapons of the eight bosses to collect.
fn hero(memory: &Memory, own: &Hero, names: &[&'static str; 8]) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let (health, most, lives) = (at(own.health)? & 0x7f, at(own.most)?, at(own.lives)?);
    // Eight times in the game two more are added.
    if !(16..=32).contains(&most) || most % 2 != 0 || health > most || lives > 9 {
        return None;
    }
    let mut goals = Vec::new();
    for (name, place) in names.iter().zip((own.weapons..).step_by(2)) {
        goals.push(Goal { name, done: at(place)? & 0x40 != 0 });
    }
    let mut gauges = vec![Gauge::bar("Health", health, most), Gauge::count("Lives", lives)];
    if let Some(own) = own.tanks {
        let mut tanks = 0u8;
        for tank in 0..4 {
            tanks += at(own + tank)? >> 7;
        }
        gauges.push(Gauge::of("Sub tanks", tanks, 4u8));
    }
    Some(Page { gauges, goals, ..Page::default() })
}

fn x(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let step = at(0xd2)?;
    // Not the title or one of its demos, and not when the game is over.
    if at(0x38)? != 2 || at(0xd1)? != 2 || step == 0xa {
        return None;
    }
    let own =
        Hero { health: 0xbcf, most: 0x1f9a, lives: 0x1f80, tanks: Some(0x1f83), weapons: 0x1f88 };
    let page = hero(memory, &own, &FIRST)?;
    let place = match step {
        0 => "Stage select",
        4 => STAGES.get(usize::from(at(0x1f7a)?)).copied().unwrap_or("Sigma's fortress"),
        _ => "",
    };
    Some(Page { place: place.to_owned(), ..page })
}

const LATER: &[Part] = &[(0x7e_09ff, 1), (0x7e_1fb3, 0x20)];

/// The second and the third one, which has everything one byte later.
fn later(memory: &Memory, by: u32, names: &[&'static str; 8]) -> Option<Page> {
    let own = Hero {
        health: 0x9ff,
        most: 0x1fd1 + by,
        lives: 0x1fb3 + by,
        tanks: (by == 1).then_some(0x1fb7),
        weapons: 0x1fbb + by,
    };
    hero(memory, &own, names)
}

const SEVEN: &[Part] = &[(0x7e_0b81, 0x27), (0x7e_0c2e, 1)];

const SEVENTH: [&str; 8] = [
    "Freeze Cracker",
    "Thunder Bolt",
    "Junk Shield",
    "Scorch Wheel",
    "Slash Claw",
    "Noise Crush",
    "Danger Wrap",
    "Wild Coil",
];

fn seven(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let (health, lives, bolts) = (at(0xc2e)?, at(0xb81)?, memory.word(0x7e_0ba6)?);
    let mut goals = Vec::new();
    for (name, place) in SEVENTH.iter().zip((0xb85..).step_by(2)) {
        let weapon = at(place)?;
        // One that isn't there yet is empty or full.
        if weapon < 0x80 && !matches!(weapon, 0 | 28) {
            return None;
        }
        goals.push(Goal { name, done: weapon >= 0x80 });
    }
    let new = health == 0 && lives == 0;
    if health > 28 || lives > 9 || bolts > 999 || new {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", health, 28u8),
        Gauge::count("Lives", lives),
        Gauge::count("Bolts", bolts),
    ];
    Some(Page { gauges, goals, ..Page::default() })
}

const WHIP: &[Part] = &[(0x7e_007c, 1), (0x7e_13f0, 6)];

fn whip(memory: &Memory) -> Option<Page> {
    let health = memory.word(0x7e_13f4)?;
    let hearts = memory.decimal(0x7e_13f2, 1)?;
    let lives = memory.decimal(0x7e_007c, 1)?;
    let time = memory.decimal_back(0x7e_13f0, 2)?;
    if health > 16 || (health == 0 && time == 0) {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", health, 16u8),
        Gauge::count("Hearts", hearts),
        Gauge::count("Lives", lives),
        Gauge::count("Time", time),
    ];
    Some(Page { gauges, ..Page::default() })
}

const CONTRA: &[Part] = &[
    (0x7e_0032, 1),
    (0x7e_004a, 1),
    (0x7e_0066, 1),
    (0x7e_0086, 1),
    (0x7e_1f8a, 4),
    (0x7e_1fca, 4),
];

fn contra(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let (mode, stage) = (at(0x32)?, at(0x86)?);
    // The card of a stage, the stage itself, and the end of it. A demo has a mark.
    if !matches!(mode, 8..=10) || at(0x4a)? != 0 || !(1..=6).contains(&stage) {
        return None;
    }
    let (one, two) = (at(0x1f8a)?, at(0x1fca)?);
    if one.max(two) > 100 || one.max(two) == 0 {
        return None;
    }
    // The one that is played now counts in memory and not on the screen.
    let mut gauges =
        vec![Gauge::count("Lives", one.saturating_sub(1)), Gauge::count("Bombs", at(0x1f8c)?)];
    if two > 0 {
        gauges.push(Gauge::count("Lives, player 2", two - 1));
        gauges.push(Gauge::count("Bombs, player 2", at(0x1fcc)?));
    }
    let place = format!("Stage {stage}");
    Some(Page { place, gauges, paused: at(0x66)? != 0, ..Page::default() })
}

const GHOSTS: &[Part] = &[(0x7e_0278, 0x32)];

fn ghosts(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    // The title and the demos are 0.
    if !(2..=7).contains(&at(0x278)?) {
        return None;
    }
    // The fourth stage has three parts.
    let stage = ["1", "2", "3", "4", "4", "4", "5", "6", "7", "8"];
    let stage = stage.get(usize::from(at(0x28d)?))?;
    let (lives, bags) = (at(0x2a4)?, at(0x27a)?);
    let (minutes, tens, ones) = (at(0x2a7)?, at(0x2a8)?, at(0x2a9)?);
    // The minutes fall below nothing when the time is up.
    let minutes = if minutes == 0xff { 0 } else { minutes };
    if lives > 9 || minutes > 9 || tens > 5 || ones > 9 {
        return None;
    }
    let time = u32::from(minutes) * 60 + u32::from(tens) * 10 + u32::from(ones);
    let gauges = vec![
        Gauge::count("Lives", lives),
        Gauge::clock("Time", time),
        Gauge::count("Money bags", bags),
        Gauge::count("Continues", at(0x290)?),
    ];
    Some(Page { place: format!("Stage {stage}"), gauges, ..Page::default() })
}

const TURTLES: &[Part] = &[(0x7e_006a, 2), (0x7e_044a, 2), (0x7e_1a8e, 2), (0x7e_1a9c, 6)];

fn turtles(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(RAM + own);
    let (lives, health) = (memory.decimal_back(0x7e_1aa0, 2)?, word(0x44a)?);
    // The first player is out of the game while this is negative.
    if word(0x1a8e)? >= 0x8000 || !(1..=99).contains(&lives) || health > 80 {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", health, 80u8),
        Gauge::count("Lives", lives),
        Gauge::count("Points", memory.decimal_back(0x7e_1a9c, 2)?),
    ];
    Some(Page { gauges, paused: word(0x6a)? != 0, ..Page::default() })
}

const LAMP: &[Part] = &[(0x7e_0331, 1), (0x7e_035b, 0x12)];

fn lamp(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let (health, most, lives) = (at(0x367)?, at(0x365)?, at(0x364)?);
    // 2 is a demo.
    if at(0x331)? == 2 || !(1..=10).contains(&most) || health > most || !(1..=10).contains(&lives) {
        return None;
    }
    let gauges = vec![
        Gauge::hearts(health, most, 1),
        Gauge::count("Lives", lives - 1),
        Gauge::count("Apples", memory.decimal(0x7e_0369, 1)?),
        Gauge::count("Gems", memory.decimal(0x7e_036b, 1)?),
    ];
    Some(Page { gauges, ..Page::default() })
}

const RAISER: &[Part] = &[(0x7e_0018, 10), (0x7e_00e6, 2), (0x7e_0282, 6)];

const LANDS: [&str; 7] =
    ["Fillmore", "Bloodpool", "Kasandora", "Aitos", "Marahna", "Northwall", "Death Heim"];

fn raiser(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let land = at(0x18)?;
    if land == 0 {
        // Above the towns the angel has numbers of its own.
        let (health, most) = (at(0x286)?, at(0x287)?);
        let (now, all) = (memory.word(0x7e_0282)?, memory.word(0x7e_0284)?);
        if !(8..=24).contains(&most) || health > most || all == 0 || all > 999 || now > all {
            return None;
        }
        let gauges = vec![Gauge::bar("Angel", health, most), Gauge::bar("SP", now, all)];
        return Some(Page { gauges, ..Page::default() });
    }
    let land = LANDS.get(usize::from(land) - 1)?;
    let (lives, health, most) = (at(0x1c)?, at(0x1d)?, at(0x1e)?);
    if lives > 98 || !(8..=24).contains(&most) || health > most {
        return None;
    }
    let gauges = vec![
        Gauge::bar("Health", health, most),
        Gauge::count("Lives", lives + 1),
        Gauge::count("Magic", at(0x21)?),
        Gauge::count("Time", memory.decimal_back(0x7e_00e6, 2)?),
    ];
    Some(Page { place: (*land).to_owned(), gauges, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::tests::page;
    use super::*;

    type Puts = Vec<(u32, Vec<u8>)>;

    fn shown(name: &str, puts: &Puts, more: &[(u32, u8)]) -> Option<Page> {
        let mut puts = puts.clone();
        puts.extend(more.iter().map(|(at, byte)| (*at, vec![*byte])));
        page("SNES", name, &puts)
    }

    fn numbers(page: &Page) -> Vec<(&str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    fn done(page: &Page) -> Vec<&str> {
        page.goals.iter().filter(|goal| goal.done).map(|goal| goal.name).collect()
    }

    #[test]
    fn mega_man_x() {
        let name = "Mega Man X (USA)";
        let puts = vec![
            (0x7e_0038, vec![2]),
            (0x7e_00d1, vec![2, 4]),
            (0x7e_0bcf, vec![0x8f]),
            (0x7e_1f7a, vec![8]),
            (0x7e_1f80, vec![2, 0, 0, 0x8e, 0, 0, 0]),
            (0x7e_1f8e, vec![0x5c]),
            (0x7e_1f9a, vec![18]),
        ];
        let stage = shown(name, &puts, &[]).unwrap();
        assert_eq!(stage.place, "Chill Penguin");
        assert_eq!(numbers(&stage), [("Health", 15), ("Lives", 2), ("Sub tanks", 1)]);
        assert_eq!(done(&stage), ["Fire Wave"]);
        assert_eq!(shown(name, &puts, &[(0x7e_1f7a, 9)]).unwrap().place, "Sigma's fortress");
        assert_eq!(shown(name, &puts, &[(0x7e_0038, 0)]), None);
        assert_eq!(shown(name, &puts, &[(0x7e_00d2, 0xa)]), None);
    }

    #[test]
    fn mega_man_x2_and_x3() {
        for (name, by, weapon) in
            [("Mega Man X2 (USA)", 0, "Bubble Splash"), ("Mega Man X3 (USA)", 1, "Parasitic Bomb")]
        {
            let puts = vec![
                (0x7e_09ff, vec![20]),
                (0x7e_1fb3 + by, vec![3]),
                (0x7e_1fb6 + by, vec![0x80, 0x8e]),
                (0x7e_1fbd + by, vec![0x5c]),
                (0x7e_1fd1 + by, vec![22]),
            ];
            let stage = shown(name, &puts, &[]).unwrap();
            let known = [("Health", 20), ("Lives", 3), ("Sub tanks", 2)];
            assert_eq!(numbers(&stage), known[..2 + by as usize]);
            assert_eq!(done(&stage), [weapon]);
            assert_eq!(shown(name, &puts, &[(0x7e_1fd1 + by, 0)]), None);
        }
    }

    #[test]
    fn mega_man_7() {
        let name = "Mega Man 7 (USA)";
        let puts = vec![
            (0x7e_0b81, vec![2, 0, 0, 0, 28, 0, 0x9c]),
            (0x7e_0ba6, vec![0x2c, 1]),
            (0x7e_0c2e, vec![25]),
        ];
        let stage = shown(name, &puts, &[]).unwrap();
        assert_eq!(numbers(&stage), [("Health", 25), ("Lives", 2), ("Bolts", 300)]);
        assert_eq!(done(&stage), ["Thunder Bolt"]);
        assert_eq!(shown(name, &puts, &[(0x7e_0c2e, 29)]), None);
    }

    #[test]
    fn super_castlevania_iv() {
        let name = "Super Castlevania IV (USA)";
        let puts = vec![(0x7e_007c, vec![3]), (0x7e_13f0, vec![0x50, 0x03, 0x15, 0, 14, 0])];
        let stage = shown(name, &puts, &[]).unwrap();
        let own = [("Health", 14), ("Hearts", 15), ("Lives", 3), ("Time", 350)];
        assert_eq!(numbers(&stage), own);
        assert_eq!(shown(name, &puts, &[(0x7e_13f4, 17)]), None);
    }

    #[test]
    fn contra_iii() {
        let name = "Contra III - The Alien Wars (USA)";
        let puts = vec![(0x7e_0032, vec![9]), (0x7e_0086, vec![2]), (0x7e_1f8a, vec![3, 0, 1, 0])];
        let stage = shown(name, &puts, &[]).unwrap();
        assert_eq!(stage.place, "Stage 2");
        assert_eq!(numbers(&stage), [("Lives", 2), ("Bombs", 1)]);
        assert_eq!(shown(name, &puts, &[(0x7e_1fca, 5)]).unwrap().gauges[2].now, 4);
        assert_eq!(shown(name, &puts, &[(0x7e_004a, 1)]), None);
    }

    #[test]
    fn super_ghouls_n_ghosts() {
        let name = "Super Ghouls'n Ghosts (USA)";
        let puts = vec![
            (0x7e_0278, vec![4, 0, 3]),
            (0x7e_028d, vec![4, 0, 0, 2]),
            (0x7e_02a4, vec![2, 0, 0, 1, 5, 9]),
        ];
        let stage = shown(name, &puts, &[]).unwrap();
        assert_eq!(stage.place, "Stage 4");
        let own = [("Lives", 2), ("Time", 119), ("Money bags", 3), ("Continues", 2)];
        assert_eq!(numbers(&stage), own);
        assert_eq!(shown(name, &puts, &[(0x7e_0278, 0)]), None);
    }

    #[test]
    fn turtles_in_time() {
        let name = "Teenage Mutant Ninja Turtles IV - Turtles in Time (USA)";
        let puts = vec![(0x7e_044a, vec![64, 0]), (0x7e_1a9c, vec![0x34, 0x12, 0, 0, 0x10, 0])];
        let stage = shown(name, &puts, &[]).unwrap();
        assert_eq!(numbers(&stage), [("Health", 64), ("Lives", 10), ("Points", 1234)]);
        assert_eq!(shown(name, &puts, &[(0x7e_1a8f, 0x80)]), None);
        assert_eq!(shown(name, &puts, &[(0x7e_1aa0, 0)]), None);
    }

    #[test]
    fn aladdin() {
        let name = "Aladdin (USA)";
        let puts = vec![(0x7e_0364, vec![4, 3, 0, 2, 0, 0x25, 0, 0x40])];
        let stage = shown(name, &puts, &[]).unwrap();
        assert_eq!(numbers(&stage), [("Hearts", 2), ("Lives", 3), ("Apples", 25), ("Gems", 40)]);
        assert_eq!(shown(name, &puts, &[(0x7e_0331, 2)]), None);
        assert_eq!(shown(name, &puts, &[(0x7e_0367, 4)]), None);
    }

    #[test]
    fn act_raiser() {
        let name = "ActRaiser (USA)";
        let puts = vec![
            (0x7e_0018, vec![2, 0, 0, 0, 4, 9, 12, 0, 0, 3]),
            (0x7e_00e6, vec![0x45, 0x01]),
            (0x7e_0282, vec![30, 0, 50, 0, 7, 8]),
        ];
        let stage = shown(name, &puts, &[]).unwrap();
        assert_eq!(stage.place, "Bloodpool");
        assert_eq!(numbers(&stage), [("Health", 9), ("Lives", 5), ("Magic", 3), ("Time", 145)]);
        let town = shown(name, &puts, &[(0x7e_0018, 0)]).unwrap();
        assert_eq!(numbers(&town), [("Angel", 7), ("SP", 30)]);
        assert_eq!(shown(name, &puts, &[(0x7e_0018, 9)]), None);
        assert_eq!(shown(name, &puts, &[(0x7e_001d, 13)]), None);
    }
}

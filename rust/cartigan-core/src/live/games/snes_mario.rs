//! More Super Nintendo games with Mario, Yoshi and the Kongs.

use super::super::sheet::Region::{America, Europe, Japan};
use super::super::{Bus, Gauge, Memory, Page, Part, Sheet};
use super::{once, snes};

const SNES: &[&str] = &["SNES"];

pub(super) static SHEETS: &[Sheet] = &[
    Sheet {
        name: "Super Mario All-Stars",
        systems: SNES,
        titles: &["super mario collection", "super mario all stars super mario world"],
        bus: Bus::Snes,
        regions: &[America, Europe, Japan],
        codes: &[],
        ask: |memory| {
            let mut parts = once(memory, STARS);
            // One edition has Super Mario World too.
            parts.extend(once(memory, snes::WORLD));
            parts
        },
        read: stars,
        source: "github.com/Yoshifanatic1/SMW-SMAS-SMASW-Disassembly, its RAM_Map files",
    },
    Sheet {
        name: "Super Mario World 2: Yoshi's Island",
        systems: SNES,
        titles: &["yoshis island", "yoshis island super mario world 2"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, ISLAND),
        read: island,
        source: "github.com/Yoshifanatic1/Yoshi-s-Island-Disassembly, RAM_Map_YI.asm",
    },
    Sheet {
        name: "Super Mario Kart",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, KART),
        read: kart,
        source: "github.com/Yoshifanatic1/Super-Mario-Kart-Disassembly, SMK/Routine_Macros_SMK.asm",
    },
    Sheet {
        name: "Donkey Kong Country",
        systems: SNES,
        titles: &[],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, KONG),
        read: kong,
        source: "github.com/Yoshifanatic1/Donkey-Kong-Country-1-Disassembly, DKC1/RAM_Map_DKC1.asm",
    },
    Sheet {
        name: "Donkey Kong Country 2: Diddy's Kong Quest",
        systems: SNES,
        titles: &["donkey kong country 2"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, DIDDY),
        read: diddy,
        source: "github.com/Yoshifanatic1/Donkey-Kong-Country-2-Disassembly, DKC2/RAM_Map_DKC2.asm",
    },
    Sheet {
        name: "Donkey Kong Country 3: Dixie Kong's Double Trouble!",
        systems: SNES,
        titles: &["donkey kong country 3"],
        bus: Bus::Snes,
        regions: &[America],
        codes: &[],
        ask: |memory| once(memory, DIXIE),
        read: dixie,
        source: "github.com/H4v0c21/DKC3-Disassembly, ram.asm and bank_BB.asm",
    },
];

const RAM: u32 = 0x7e_0000;

const STARS: &[Part] = &[
    (0x7e_028c, 1),
    (0x7e_04c3, 2),
    (0x7e_04ee, 1),
    (0x7e_0533, 1),
    (0x7e_062a, 2),
    (0x7e_0635, 1),
    (0x7e_0715, 0x25),
    (0x7e_0753, 0x24),
    (0x7e_07ce, 0x1e),
    (0x7e_1da2, 1),
    (0x7e_1dc5, 1),
    (0x7f_ff00, 1),
];

fn stars(memory: &Memory) -> Option<Page> {
    match memory.byte(0x7f_ff00)? {
        2 => first(memory, false),
        4 => first(memory, true),
        6 => second(memory),
        8 => third(memory),
        10 => snes::world(memory),
        _ => None,
    }
}

/// Super Mario Bros., and the Lost Levels, which are built on it.
fn first(memory: &Memory, lost: bool) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let (lives, coins) = (at(0x75a)?, at(0x75e)?);
    // The title has a step of its own. A game that is over has less than no lives.
    if at(0x770)? != 1 || lives > 98 || coins > 99 {
        return None;
    }
    let mut gauges = vec![Gauge::count("Lives", lives + 1), Gauge::count("Coins", coins)];
    let mut place = "The Lost Levels".to_owned();
    if !lost {
        let (world, level) = (at(0x75f)?, at(0x75c)?);
        if world > 7 || level > 3 {
            return None;
        }
        place = format!("World {}-{}", world + 1, level + 1);
        let score = 0x7e_07ce + 6 * u32::from(at(0x753)?.min(1));
        gauges.push(Gauge::count("Time", memory.digits(0x7e_07e9, 3)?));
        gauges.push(Gauge::count("Score", memory.digits(score, 6)? * 10));
    }
    Some(Page { place, gauges, paused: at(0x776)? & 1 != 0, ..Page::default() })
}

fn second(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let (lives, health, more) = (at(0x4ee)?, at(0x4c3)?, at(0x4c4)?);
    let (world, level) = (at(0x635)?, at(0x533)?);
    if !(1..=99).contains(&lives) || more > 2 || world > 6 {
        return None;
    }
    let most = more + 2;
    // Fifteen is one heart, and nothing is none.
    let hearts = if health == 0 { 0 } else { (health >> 4) + 1 };
    let level = level.checked_sub(world * 3).filter(|level| *level < 3)?;
    if hearts > most {
        return None;
    }
    let gauges = vec![
        Gauge::hearts(hearts, most, 1),
        Gauge::count("Lives", lives),
        Gauge::count("Cherries", at(0x62a)?),
        Gauge::count("Coins", at(0x62b)?),
    ];
    let place = format!("World {}-{}", world + 1, level + 1);
    Some(Page { place, gauges, ..Page::default() })
}

fn third(memory: &Memory) -> Option<Page> {
    let at = |own: u32| memory.byte(RAM + own);
    let (world, who) = (at(0x727)?, at(0x726)?);
    if world > 8 || who > 1 {
        return None;
    }
    let lives = at(0x736 + u32::from(who))?;
    let coins = at(if who == 0 { 0x1da2 } else { 0x1dc5 })?;
    let score = memory.large_first(0x7e_0715, 3)?;
    if lives > 99 || coins > 99 || score > 999_999 || (lives == 0 && score == 0) {
        return None;
    }
    let gauges = vec![
        Gauge::count("Lives", lives),
        Gauge::count("Coins", coins),
        Gauge::count("Score", score * 10),
    ];
    let place = if world == 8 { "Warp zone".to_owned() } else { format!("World {}", world + 1) };
    Some(Page { place, gauges, paused: at(0x28c)? != 0, ..Page::default() })
}

const ISLAND: &[Part] = &[(0x7e_0118, 1), (0x7e_0218, 4), (0x7e_0379, 4), (0x7e_03b4, 6)];

fn island(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(RAM + own);
    if !matches!(memory.byte(0x7e_0118)?, 0x0f | 0x10) {
        return None;
    }
    let (world, level) = (word(0x218)?, word(0x21a)?);
    let (lives, coins) = (word(0x379)?, word(0x37b)?);
    let (red, stars, flowers) = (word(0x3b4)?, word(0x3b6)?, word(0x3b8)?);
    if world > 10 || world % 2 != 0 || lives > 999 || coins > 99 || red > 20 || flowers > 5 {
        return None;
    }
    let own = level.checked_sub(world / 2 * 12).filter(|own| *own < 12)?;
    // Behind the eight levels of a world come those that open later.
    let place = if own < 8 {
        format!("World {}-{}", world / 2 + 1, own + 1)
    } else {
        format!("World {}, extra", world / 2 + 1)
    };
    let gauges = vec![
        // The game counts in tenths.
        Gauge::of("Stars", (stars / 10).min(30), 30u8),
        Gauge::count("Lives", lives),
        Gauge::count("Coins", coins),
        Gauge::of("Red coins", red, 20u8),
        Gauge::of("Flowers", flowers, 5u8),
    ];
    Some(Page { place, gauges, ..Page::default() })
}

const KART: &[Part] = &[
    (0x7e_0036, 2),
    (0x7e_0124, 2),
    (0x7e_0e00, 2),
    (0x7e_0e32, 2),
    (0x7e_10c1, 1),
    (0x7e_10e6, 2),
];

/// The tracks, by the number that the game gives them. Those for battles come behind these.
const TRACKS: [&str; 20] = [
    "Mario Circuit 3",
    "Ghost Valley 2",
    "Donut Plains 2",
    "Bowser Castle 2",
    "Vanilla Lake 2",
    "Rainbow Road",
    "Koopa Beach 2",
    "Mario Circuit 1",
    "Ghost Valley 3",
    "Bowser Castle 3",
    "Choco Island 2",
    "Donut Plains 3",
    "Vanilla Lake 1",
    "Koopa Beach 1",
    "Mario Circuit 4",
    "Mario Circuit 2",
    "Ghost Valley 1",
    "Bowser Castle 1",
    "Choco Island 1",
    "Donut Plains 1",
];

fn kart(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(RAM + own);
    // The part of the game with the karts on a track, and nobody but the player drives.
    if word(0x36)? != 2 || word(0xe32)? != 0 {
        return None;
    }
    let track = TRACKS.get(usize::from(word(0x124)?))?;
    let (coins, lap, before) = (word(0xe00)?, memory.byte(0x7e_10c1)?, word(0x10e6)?);
    // One lower before the line is crossed for the first time, and one higher behind the goal.
    if coins > 99 || !(0x7f..=0x85).contains(&lap) || before > 14 || before % 2 != 0 {
        return None;
    }
    let gauges = vec![
        Gauge::of("Lap", lap.saturating_sub(0x7f).clamp(1, 5), 5u8),
        Gauge::count("Position", before / 2 + 1),
        Gauge::count("Coins", coins),
    ];
    Some(Page { place: (*track).to_owned(), gauges, ..Page::default() })
}

const KONG: &[Part] = &[(0x7e_0529, 2), (0x7e_0575, 8)];

fn kong(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(RAM + own);
    let (shown, lives) = (word(0x577)?, word(0x575)?);
    let (bananas, held) = (word(0x529)?, word(0x57b)?);
    if shown.max(lives) > 99 || bananas.max(held) > 99 || (shown == 0 && bananas == 0) {
        return None;
    }
    let gauges = vec![Gauge::count("Lives", shown), Gauge::count("Bananas", bananas)];
    Some(Page { gauges, ..Page::default() })
}

const DIDDY: &[Part] = &[(0x7e_08be, 0x12), (0x7e_096b, 4)];

fn diddy(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(RAM + own);
    let (lives, bananas) = (word(0x8c0)?, memory.decimal_back(0x7e_096b, 2)?);
    let (coins, krem, hero) = (word(0x8ca)?, word(0x8cc)?, word(0x8ce)?);
    if lives.max(word(0x8be)?) > 99 || bananas > 100 || coins.max(krem).max(hero) > 99 {
        return None;
    }
    if lives == 0 && bananas == 0 && coins == 0 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Lives", lives),
        Gauge::count("Bananas", bananas),
        Gauge::count("Banana coins", coins),
        Gauge::count("Kremkoins", krem),
        Gauge::count("DK coins", hero),
    ];
    Some(Page { gauges, ..Page::default() })
}

const DIXIE: &[Part] = &[(0x7e_05c9, 14)];

fn dixie(memory: &Memory) -> Option<Page> {
    let word = |own: u32| memory.word(RAM + own);
    let (lives, bananas) = (word(0x5d5)?, memory.decimal_back(0x7e_05d3, 2)?);
    let (bear, bonus, birds, hero) = (word(0x5c9)?, word(0x5cb)?, word(0x5cd)?, word(0x5cf)?);
    if lives > 99 || bananas > 100 || bear.max(bonus).max(hero) > 99 || birds > 15 {
        return None;
    }
    if lives == 0 && bananas == 0 && bear == 0 {
        return None;
    }
    let gauges = vec![
        Gauge::count("Lives", lives),
        Gauge::count("Bananas", bananas),
        Gauge::count("Bear coins", bear),
        Gauge::count("Bonus coins", bonus),
        Gauge::count("Banana birds", birds),
        Gauge::count("DK coins", hero),
    ];
    Some(Page { gauges, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::tests::page;
    use super::*;

    fn numbers(page: &Page) -> Vec<(&str, u32)> {
        page.gauges.iter().map(|gauge| (gauge.name, gauge.now)).collect()
    }

    #[test]
    fn super_mario_all_stars() {
        let name = "Super Mario All-Stars (USA)";
        let mut puts = vec![
            (0x7f_ff00, vec![2]),
            (0x7e_0753, vec![1]),
            (0x7e_075a, vec![2, 0, 1, 0, 45, 3]),
            (0x7e_0770, vec![1, 0, 0, 0, 0, 0, 1]),
            (0x7e_07d4, vec![0, 0, 1, 2, 0, 5]),
            (0x7e_07e9, vec![3, 0, 9]),
        ];
        let one = page("SNES", name, &puts).unwrap();
        assert_eq!((one.place.as_str(), one.paused), ("World 4-2", true));
        let own = [("Lives", 3), ("Coins", 45), ("Time", 309), ("Score", 12_050)];
        assert_eq!(numbers(&one), own);
        puts.push((0x7f_ff00, vec![4]));
        assert_eq!(page("SNES", name, &puts).unwrap().place, "The Lost Levels");
        puts.push((0x7e_0770, vec![0]));
        assert_eq!(page("SNES", name, &puts), None);

        let mut puts = vec![
            (0x7f_ff00, vec![6]),
            (0x7e_04c3, vec![0x1f, 1]),
            (0x7e_04ee, vec![4]),
            (0x7e_0533, vec![4]),
            (0x7e_062a, vec![3, 7]),
            (0x7e_0635, vec![1]),
        ];
        let two = page("SNES", name, &puts).unwrap();
        assert_eq!(two.place, "World 2-2");
        assert_eq!(numbers(&two), [("Hearts", 2), ("Lives", 4), ("Cherries", 3), ("Coins", 7)]);
        assert_eq!(two.gauges[0].most, 3);
        puts.push((0x7e_04ee, vec![0]));
        assert_eq!(page("SNES", name, &puts), None);

        let mut puts = vec![
            (0x7f_ff00, vec![8]),
            (0x7e_0715, vec![0, 1, 4]),
            (0x7e_0726, vec![1, 2]),
            (0x7e_0736, vec![9, 5]),
            (0x7e_1dc5, vec![12]),
        ];
        let three = page("SNES", name, &puts).unwrap();
        assert_eq!(three.place, "World 3");
        assert_eq!(numbers(&three), [("Lives", 5), ("Coins", 12), ("Score", 2600)]);
        puts.push((0x7e_0736, vec![9, 0xff]));
        assert_eq!(page("SNES", name, &puts), None);

        let four = [(0x7f_ff00, vec![10]), (0x7e_0100, vec![0x14]), (0x7e_0dbe, vec![4, 37])];
        let four = page("SNES", "Super Mario All-Stars + Super Mario World (USA)", &four);
        assert_eq!(numbers(&four.unwrap())[0], ("Lives", 5));
        assert_eq!(page("SNES", name, &[(0x7f_ff00, vec![0])]), None);
    }

    #[test]
    fn yoshis_island() {
        let name = "Super Mario World 2 - Yoshi's Island (USA)";
        let mut puts = vec![
            (0x7e_0118, vec![0x0f]),
            (0x7e_0218, vec![2, 0, 14, 0]),
            (0x7e_0379, vec![8, 0, 55, 0]),
            (0x7e_03b4, vec![13, 0, 0xe6, 0, 2, 0]),
        ];
        let level = page("SNES", name, &puts).unwrap();
        assert_eq!(level.place, "World 2-3");
        let own = [("Stars", 23), ("Lives", 8), ("Coins", 55), ("Red coins", 13), ("Flowers", 2)];
        assert_eq!(numbers(&level), own);
        puts.push((0x7e_0118, vec![0x07]));
        assert_eq!(page("SNES", name, &puts), None);
    }

    #[test]
    fn super_mario_kart() {
        let name = "Super Mario Kart (USA)";
        let mut puts = vec![
            (0x7e_0036, vec![2, 0]),
            (0x7e_0124, vec![7, 0]),
            (0x7e_0e00, vec![6, 0]),
            (0x7e_10c1, vec![0x7f]),
            (0x7e_10e6, vec![4, 0]),
        ];
        let race = page("SNES", name, &puts).unwrap();
        assert_eq!(race.place, "Mario Circuit 1");
        assert_eq!(numbers(&race), [("Lap", 1), ("Position", 3), ("Coins", 6)]);
        for (lap, shown) in [(0x80, 1), (0x84, 5), (0x85, 5)] {
            puts.push((0x7e_10c1, vec![lap]));
            assert_eq!(page("SNES", name, &puts).unwrap().gauges[0].now, shown);
        }
        // The game plays by itself.
        puts.push((0x7e_0e32, vec![0xff, 0xff]));
        assert_eq!(page("SNES", name, &puts), None);
    }

    #[test]
    fn donkey_kong_country() {
        let puts = [(0x7e_0529, vec![42, 0]), (0x7e_0575, vec![7, 0, 7, 0, 0, 0, 43, 0])];
        let one = page("SNES", "Donkey Kong Country (USA)", &puts).unwrap();
        assert_eq!(numbers(&one), [("Lives", 7), ("Bananas", 42)]);
        let lots = [(0x7e_0529, vec![0, 1])];
        assert_eq!(page("SNES", "Donkey Kong Country (USA)", &lots), None);
    }

    #[test]
    fn donkey_kong_country_2() {
        let name = "Donkey Kong Country 2 - Diddy's Kong Quest (USA) (En,Fr)";
        let mut puts = vec![
            (0x7e_08be, vec![5, 0, 5, 0]),
            (0x7e_08ca, vec![3, 0, 12, 0, 4, 0]),
            (0x7e_096b, vec![0x87, 0]),
        ];
        let own = [
            ("Lives", 5),
            ("Bananas", 87),
            ("Banana coins", 3),
            ("Kremkoins", 12),
            ("DK coins", 4),
        ];
        assert_eq!(numbers(&page("SNES", name, &puts).unwrap()), own);
        puts.push((0x7e_096b, vec![0x8a]));
        assert_eq!(page("SNES", name, &puts), None);
    }

    #[test]
    fn donkey_kong_country_3() {
        let name = "Donkey Kong Country 3 - Dixie Kong's Double Trouble! (USA)";
        let mut puts = vec![(0x7e_05c9, vec![9, 0, 8, 0, 2, 0, 1, 0, 0, 0, 0x65, 0, 6, 0])];
        let own = [
            ("Lives", 6),
            ("Bananas", 65),
            ("Bear coins", 9),
            ("Bonus coins", 8),
            ("Banana birds", 2),
            ("DK coins", 1),
        ];
        assert_eq!(numbers(&page("SNES", name, &puts).unwrap()), own);
        puts.push((0x7e_05cd, vec![16]));
        assert_eq!(page("SNES", name, &puts), None);
    }
}

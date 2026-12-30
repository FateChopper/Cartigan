//! The games that have a sheet, by their consoles.
//!
//! Every place in memory here was read about in an openly published source, which each sheet names.
//! None of them has a part of a game, and none has run with the real one yet.

use super::{Lines, Memory, Part, Sheet};

mod advance;
mod gameboy;
mod mega;
mod n64;
mod nes;
mod sega8;
mod snes;
mod snes_action;
mod snes_mario;
mod snes_team;
mod station;

pub(super) static ALL: &[&[Sheet]] = &[
    advance::SHEETS,
    gameboy::POKEMON,
    gameboy::ZELDA,
    gameboy::MARIO,
    gameboy::WARIO,
    gameboy::DREAM,
    gameboy::KONG,
    gameboy::QUEST,
    gameboy::MORE,
    mega::SONIC,
    mega::PARTY,
    mega::CARTOON,
    mega::ACTION,
    n64::SHEETS,
    nes::SHEETS,
    nes::ACTION,
    nes::TEAM,
    sega8::SHEETS,
    snes::SHEETS,
    snes_action::SHEETS,
    snes_mario::SHEETS,
    snes_team::SHEETS,
    station::SHEETS,
];

/// Asks for these parts once, for a sheet that needs nothing else.
fn once(memory: &Memory, parts: &[Part]) -> Vec<Part> {
    if parts.iter().all(|part| memory.has(part.0)) { Vec::new() } else { parts.to_vec() }
}

/// What hangs together with a square of a map, by its sides. That square always counts.
fn flood(lines: &[u64], (x, y): (usize, usize)) -> Lines {
    let mut own = vec![0u64; lines.len()];
    if let Some(line) = own.get_mut(y).filter(|_| x < 64) {
        *line = 1 << x;
    }
    loop {
        let before = own.clone();
        for y in 0..own.len() {
            let near = own[y] << 1
                | own[y] >> 1
                | if y > 0 { own[y - 1] } else { 0 }
                | own.get(y + 1).copied().unwrap_or(0);
            own[y] |= near & lines[y];
        }
        if own == before {
            return own;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::super::{Known, MOST, Memory, Page, Way, plain};
    use super::*;

    /// What a sheet asks for and gets, from a memory that is zero but for these bytes.
    fn filled(sheet: &Sheet, code: Option<[u8; 4]>, fill: impl Fn(u32) -> u8) -> Memory {
        let mut memory = Memory { code, ..Memory::new(sheet.bus) };
        for _ in 0..super::super::ROUNDS {
            for (at, count) in (sheet.ask)(&memory) {
                assert!(count <= MOST, "{} {at:x}", sheet.name);
                assert!(Way::Ram.reach(sheet.bus, (at, count)).is_some(), "{} {at:x}", sheet.name);
                memory.parts.push((at, (at..at + count as u32).map(&fill).collect()));
            }
        }
        assert!((sheet.ask)(&memory).is_empty(), "{} always wants more", sheet.name);
        memory
    }

    /// The page of a game whose memory has these bytes and zeros everywhere else.
    pub(super) fn page(system: &str, name: &str, puts: &[(u32, Vec<u8>)]) -> Option<Page> {
        page_of(system, name, None, puts)
    }

    /// The same for an edition with these letters.
    pub(super) fn page_of(
        system: &str,
        name: &str,
        code: Option<&str>,
        puts: &[(u32, Vec<u8>)],
    ) -> Option<Page> {
        let Some(Known::Listed(sheet)) = Known::of(system, [name]) else {
            panic!("{name} has no sheet")
        };
        let code = code.map(|code| <[u8; 4]>::try_from(code.as_bytes()).unwrap());
        let same = |other: &&Sheet| other.name == sheet.name && other.systems == sheet.systems;
        let sheet = Some(sheet)
            .filter(|sheet| sheet.takes(code))
            .or_else(|| Known::sheets().filter(same).find(|other| other.takes(code)))
            .expect("an edition that is known");
        // Later ones lie over earlier ones.
        let memory = filled(sheet, code, |at| {
            let put = puts
                .iter()
                .rev()
                .find_map(|(from, bytes)| bytes.get(at.checked_sub(*from)? as usize).copied());
            put.unwrap_or(0)
        });
        for (from, _) in puts {
            assert!(memory.has(*from), "{name} never asks for {from:x}");
        }
        (sheet.read)(&memory).filter(Page::is_sound)
    }

    #[test]
    fn every_sheet_is_in_order() {
        let mut names = HashSet::new();
        for sheet in Known::sheets() {
            let name = sheet.name;
            assert!(!sheet.source.is_empty() && !sheet.regions.is_empty(), "{name}");
            assert!(!sheet.systems.is_empty(), "{name}");
            for title in sheet.titles {
                assert_eq!(plain(title), *title, "{name}");
            }
            for system in sheet.systems {
                assert!(crate::systems::is_built_in_system(system), "{name} {system}");
                let mut own: Vec<_> =
                    sheet.titles.iter().map(|title| (*title).to_owned()).collect();
                own.push(plain(name));
                for title in own {
                    let more = format!("{:?}{:?}", sheet.codes, sheet.regions);
                    assert!(names.insert((*system, title.clone(), more)), "{title} is there twice");
                }
            }
        }
    }

    #[test]
    fn whatever_is_in_the_memory_nothing_breaks() {
        for sheet in Known::sheets() {
            let mut pages = 0;
            for seed in 0..400u32 {
                let small = seed % 4;
                let memory = filled(sheet, None, |at| {
                    let mut now = (at ^ seed.wrapping_mul(0x9e37_79b9)).wrapping_mul(2_654_435_761);
                    now ^= now >> 15;
                    now = now.wrapping_mul(2_246_822_519);
                    // All kinds of numbers, small ones, zeros and ones, and only the largest.
                    match small {
                        0 => (now >> 24) as u8,
                        1 => (now >> 24) as u8 % 10,
                        2 => (now >> 31) as u8,
                        _ => 0xff,
                    }
                });
                pages += u32::from((sheet.read)(&memory).is_some_and(|page| page.is_sound()));
            }
            // Memory of anything else hardly ever looks like the game.
            assert!(pages < 100, "{}: {pages} of 400 pages out of nothing", sheet.name);
        }
    }

    /// Whatever is too little for a page would only take the usual card away.
    #[test]
    fn a_page_with_nothing_on_it_is_none() {
        assert!(!Page { place: "Somewhere".into(), ..Page::default() }.is_sound());
        let gauges = vec![super::super::Gauge::count("Lives", 3u32)];
        assert!(Page { gauges, ..Page::default() }.is_sound());
    }

    #[test]
    fn an_empty_memory_is_no_game() {
        for sheet in Known::sheets() {
            let memory = filled(sheet, None, |_| 0);
            assert_eq!((sheet.read)(&memory), None, "{}", sheet.name);
        }
    }
}

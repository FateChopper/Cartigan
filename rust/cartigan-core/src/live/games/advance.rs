//! Game Boy Advance. The working memory is at `2000000` and `3000000`.
//!
//! Many of these games move their things around and keep only where they are. Such an address is
//! followed only when everything that is read there is in the working memory.

use super::super::{Memory, Part, Sheet};
use super::once;

mod jumps;
mod maps;
mod pokemon;
mod teams;

pub(super) static SHEETS: &[Sheet] = &[
    pokemon::EMERALD,
    pokemon::FIRE_RED,
    pokemon::LEAF_GREEN,
    pokemon::RUBY,
    pokemon::SAPPHIRE,
    pokemon::RESCUE,
    pokemon::PINBALL,
    maps::MINISH,
    maps::ZERO,
    maps::FUSION,
    maps::SORROW,
    maps::MOON,
    teams::SUN,
    teams::AGE,
    teams::BLAZING,
    teams::SACRED,
    teams::WARS,
    teams::NETWORK_3,
    teams::NETWORK_6,
    teams::HEARTS,
    jumps::MIRROR,
    jumps::WARIO,
    jumps::WORLD,
    jumps::ISLAND,
    jumps::BROS,
    jumps::SONIC_1,
    jumps::SONIC_2,
    jumps::SONIC_3,
    jumps::KONG_1,
    jumps::KONG_2,
    jumps::KONG_3,
];

const ADVANCE: &[&str] = &["GBA"];

/// Whether so many bytes from there are all in one of the two working memories.
fn inside(at: u32, count: u32) -> bool {
    let fits = |start: u32, size: u32| {
        at.checked_sub(start).is_some_and(|own| own < size && count <= size - own)
    };
    at % 4 == 0 && (fits(0x0200_0000, 0x4_0000) || fits(0x0300_0000, 0x8000))
}

/// The address that is kept there, if so many bytes from it can be read.
fn follow(memory: &Memory, at: u32, count: u32) -> Option<u32> {
    memory.long(at).filter(|to| inside(*to, count))
}

/// Asks for the first parts, and once they are there for those that follow from them.
fn twice(memory: &Memory, first: &[Part], then: impl Fn() -> Vec<Part>) -> Vec<Part> {
    let parts = once(memory, first);
    if parts.is_empty() { once(memory, &then()) } else { parts }
}

/// A number that can fall below zero, which counts as nothing left.
fn above_zero(memory: &Memory, at: u32) -> Option<u16> {
    memory.word(at).map(|number| if number > 0x7fff { 0 } else { number })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_working_memory_is_followed() {
        assert!(inside(0x0200_0000, 0x4_0000) && inside(0x0300_7ffc, 4));
        for (at, count) in [
            (0, 4),
            (0x01ff_fffc, 8),
            (0x0200_0002, 4),
            (0x0203_fffc, 8),
            (0x0204_0000, 0),
            (0x0300_7ffc, 8),
            (0x0800_0000, 4),
            (u32::MAX - 3, 4),
        ] {
            assert!(!inside(at, count), "{at:x}");
        }
    }
}

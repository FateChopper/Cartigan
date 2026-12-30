//! Mega Drive, or Genesis. The working memory is at `ff0000`, and its last half is where most games
//! keep what matters.

mod action;
mod cartoon;
mod party;
mod sonic;
#[cfg(test)]
mod tests;

use super::super::sheet::Region;
use super::super::sheet::Region::{America, Europe, Japan};
use super::super::{Bus, Gauge, Memory, Page, Part, Sheet};
use super::once;

pub(super) use action::SHEETS as ACTION;
pub(super) use cartoon::SHEETS as CARTOON;
pub(super) use party::SHEETS as PARTY;
pub(super) use sonic::SHEETS as SONIC;

const MEGA: &[&str] = &["Genesis"];
const EVERYWHERE: &[Region] = &[America, Europe, Japan];
const WEST: &[Region] = &[America, Europe];

/// So many bytes from there on, counted from the start of the working memory.
const fn part(own: u16, count: usize) -> Part {
    (0xff_0000 + own as u32, count)
}

/// The working memory by the last four digits of an address.
#[derive(Clone, Copy)]
struct Ram<'a>(&'a Memory);

impl<'a> Ram<'a> {
    fn at(own: u16) -> u32 {
        0xff_0000 + u32::from(own)
    }

    fn byte(self, own: u16) -> Option<u8> {
        self.0.byte(Self::at(own))
    }

    fn word(self, own: u16) -> Option<u16> {
        self.0.word(Self::at(own))
    }

    fn long(self, own: u16) -> Option<u32> {
        self.0.long(Self::at(own))
    }

    fn bytes(self, own: u16, count: usize) -> Option<&'a [u8]> {
        self.0.bytes(Self::at(own), count)
    }

    fn decimal(self, own: u16, count: usize) -> Option<u32> {
        self.0.decimal(Self::at(own), count)
    }

    /// A number that lies there as the letters that are drawn, with blanks in front.
    fn written(self, own: u16, count: usize) -> Option<u32> {
        let text = std::str::from_utf8(self.bytes(own, count)?).ok()?;
        text.trim_start_matches(' ').parse().ok().filter(|_| !text.contains('+'))
    }

    /// A name in plain letters, up to the first sign that is none.
    fn name(self, own: u16, count: usize) -> Option<String> {
        let bytes = self.bytes(own, count)?;
        let end = bytes.iter().position(|byte| !(32..127).contains(byte)).unwrap_or(count);
        let name = std::str::from_utf8(&bytes[..end]).ok()?.trim();
        name.starts_with(|first: char| first.is_ascii_alphanumeric()).then(|| name.to_owned())
    }
}

/// Health of which the game shows only a bar, in hundredths. Somebody alive never has none.
fn share(name: &'static str, now: impl Into<u32>, most: impl Into<u32>) -> Option<Gauge> {
    let (now, most) = (now.into(), most.into());
    let full = most > 0 && most <= 0xffff && now <= most;
    full.then(|| Gauge::bar(name, (now * 100).div_ceil(most), 100u8))
}

/// The name for a number, from a list of the last number of each name.
fn within(list: &[(u16, &'static str)], number: u16) -> &'static str {
    list.iter().find(|(last, _)| number <= *last).map_or("", |(_, name)| name)
}

//! Themes that are made like a console: not only their colors and shapes, but also where things are
//! on the lower screen. The drawings, names and sounds are Cartigan's own.
//!
//! A [`Plan`] says where everything is. The pages ask [`crate::layout`] as ever, which asks here
//! first, so drawing and touch agree without knowing.

use crate::app::App;
use crate::outfit::Outfit;
use crate::prefs::Face;

/// Where things are on the lower screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Plan {
    /// Round drops, every other line half a drop further.
    Drops,
    /// Signs in a row, and what is in the chosen one below it.
    Crossbar,
    /// Upright blades. The chosen one is open.
    Blades,
    /// One row of large squares, with the round buttons below it.
    Rails,
    /// Four by three channels over a bar with two large round keys.
    Channel,
    /// Many small squares.
    Square,
}

impl Plan {
    pub(crate) fn of(outfit: Outfit) -> Option<Self> {
        Some(match outfit {
            Outfit::Drops => Self::Drops,
            Outfit::Crossbar => Self::Crossbar,
            Outfit::Blades => Self::Blades,
            Outfit::Rails => Self::Rails,
            Outfit::Channel => Self::Channel,
            Outfit::Square => Self::Square,
            _ => return None,
        })
    }

    /// Whether one folder is always in the middle of it, and the others turn past.
    pub(crate) fn turns(self) -> bool {
        matches!(self, Self::Crossbar | Self::Blades)
    }
}

impl App {
    /// The plan of the lower screen, if the theme has one and the player wants it. A single wide
    /// screen has one row in every theme.
    pub(crate) fn scheme(&self) -> Option<Plan> {
        let own = self.prefs.face == Face::Own && !self.is_wide();
        Plan::of(self.prefs.outfit).filter(|_| own)
    }
}

mod draw;
mod palette;
mod positions;

pub(crate) use draw::*;
pub(crate) use palette::*;
pub(crate) use positions::*;

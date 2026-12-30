//! Game Boy and Game Boy Color. The working memory is at `c000`, and what the cartridge keeps at
//! `a000`. The first bank of the color one that changes places is at `d000`, the others follow from
//! `10000`.

use super::super::Gauge;

mod dream;
mod kong;
mod mario;
mod more;
mod pokemon;
mod quest;
mod wario;
mod zelda;

pub(super) use dream::SHEETS as DREAM;
pub(super) use kong::SHEETS as KONG;
pub(super) use mario::SHEETS as MARIO;
pub(super) use more::SHEETS as MORE;
pub(super) use pokemon::SHEETS as POKEMON;
pub(super) use quest::SHEETS as QUEST;
pub(super) use wario::SHEETS as WARIO;
pub(super) use zelda::SHEETS as ZELDA;

/// Files of either console are often kept with those of the other.
const BOTH: &[&str] = &["GB", "GBC"];
const COLOR: &[&str] = &["GBC", "GB"];

/// A number that is only worth a line once there is some of it.
fn some(gauges: &mut Vec<Gauge>, name: &'static str, now: u32) {
    if now > 0 {
        gauges.push(Gauge::count(name, now));
    }
}

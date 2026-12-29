//! What each system's games are played on, and how they get into it. The machines are
//! modeled after the real ones, and carry no logos.

mod computers;
mod consoles;
mod handhelds;

use computers::*;
use consoles::*;
use handhelds::*;

use crate::audio::Sound;
use crate::media::{Die, die, short_name};
use crate::paint::Matter;
use crate::replica::Make;

/// How a game gets into a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Down into a slot on the top. With flaps, they give way first.
    Top { flaps: bool },
    /// Into the front, lying down. `door` covers the slot, and with `spin` the contacts go first.
    Front { door: bool, spin: bool },
    /// A disc that stands on its edge goes into the front.
    Upright,
    /// Onto the spindle under a lid.
    Lid,
    /// Onto a tray that comes out of the front.
    Tray,
    /// Down into the back of a handheld, which then turns around.
    Back,
    /// Behind a door in the back of a handheld, which then turns around.
    Hatch,
    /// Into the upper edge of something with a screen. With a flap, that opens first.
    Edge { flap: bool },
    /// Into the right side.
    Side,
    /// Into the far edge of a handheld that then folds open.
    Fold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Front,
    Top,
    Back,
}
use Face::{Back, Front, Top};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    One,
    /// Columns and rows of the same small thing.
    Many(u8, u8),
    /// Four directions.
    Cross,
    /// Sockets side by side.
    Ports(u8),
    /// A keyboard, row by row. Between spaces stand a letter for a key with that letter, `=6` for a
    /// blank key that is six quarters wide, `*6` for one in the other color, and `.2` for a gap.
    Keys(&'static [&'static str], u32),
    /// Printed words. Their height is the height of the letters, and they begin at the middle.
    Text(&'static str),
    /// A place that goes in a little.
    Dent,
    /// Ribbed from left to right, or from top to bottom.
    Ribbed,
    Finned,
}

/// Something on a machine.
#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub on: Face,
    /// Its middle, from the middle of the face, then width and height.
    pub at: [f32; 4],
    /// How far it stands out from what it is on. Flat paint at zero.
    pub high: f32,
    pub round: f32,
    pub color: u32,
    pub kind: Kind,
    pub matter: Matter,
    /// Corners of its own instead of `round`.
    pub corners: Option<[f32; 4]>,
    /// As in [`crate::paint::Cut`].
    pub slope: f32,
    pub taper: f32,
    /// How far its edges roll. Zero for as far as usual.
    pub edge: f32,
    /// Degrees that it is turned around its middle, on its face.
    pub turn: f32,
}

impl Part {
    const fn turn(self, turn: f32) -> Self {
        Self { turn, ..self }
    }
    const fn of(self, matter: Matter) -> Self {
        Self { matter, ..self }
    }
    const fn cut(self, corners: [f32; 4]) -> Self {
        Self { corners: Some(corners), ..self }
    }
    const fn slope(self, slope: f32) -> Self {
        Self { slope, ..self }
    }
    const fn taper(self, taper: f32) -> Self {
        Self { taper, ..self }
    }
    const fn edge(self, edge: f32) -> Self {
        Self { edge, ..self }
    }
    const fn is(self, kind: Kind) -> Self {
        Self { kind, ..self }
    }
}

/// Something that stands out, and something that is only painted on.
const fn knob(on: Face, at: [f32; 4], high: f32, round: f32, color: u32) -> Part {
    let kind = Kind::One;
    let (matter, corners) = (Matter::Plastic, None);
    Part {
        on,
        at,
        high,
        round,
        color,
        kind,
        matter,
        corners,
        slope: 0.0,
        taper: 0.0,
        edge: 0.0,
        turn: 0.0,
    }
}
const fn flat(on: Face, at: [f32; 4], round: f32, color: u32) -> Part {
    knob(on, at, 0.0, round, color)
}
/// A round button.
const fn dot(on: Face, [x, y]: [f32; 2], wide: f32, high: f32, color: u32) -> Part {
    knob(on, [x, y, wide, wide], high, wide / 2.0, color)
}
const fn many(part: Part, columns: u8, rows: u8) -> Part {
    part.is(Kind::Many(columns, rows))
}
const fn ports(at: [f32; 4], round: f32, color: u32, many: u8) -> Part {
    knob(Front, at, 2.0, round, color).is(Kind::Ports(many))
}
const fn cross(at: [f32; 4], color: u32) -> Part {
    knob(Front, at, 4.0, 2.0, color).is(Kind::Cross)
}
/// Printed words around a place, with letters of this height.
const fn text(on: Face, [x, y]: [f32; 2], high: f32, color: u32, words: &'static str) -> Part {
    flat(on, [x, y, high, high], 0.0, color).is(Kind::Text(words))
}
const fn dent(on: Face, at: [f32; 4], round: f32, color: u32) -> Part {
    flat(on, at, round, color).is(Kind::Dent)
}
const fn keys(at: [f32; 4], color: u32, other: u32, rows: &'static [&'static str]) -> Part {
    knob(Top, at, 5.0, 2.0, color).is(Kind::Keys(rows, other))
}

/// A piece of the body of a machine.
#[derive(Debug, Clone, Copy)]
pub struct Block {
    /// Whether its corners are those of its top or of its front.
    pub on: Face,
    /// Its middle, from the middle of the machine: right, down, and to the player.
    pub at: [f32; 3],
    /// Width, height and depth.
    pub size: [f32; 3],
    /// From the upper left one, clockwise. On a top, the upper ones are the far ones.
    pub corners: [f32; 4],
    pub color: u32,
    pub matter: Matter,
    /// As in [`crate::paint::Cut`].
    pub slope: f32,
    pub taper: f32,
    pub edge: f32,
    /// Whether two halves meet around its side.
    pub seam: bool,
}

impl Block {
    const fn of(self, matter: Matter) -> Self {
        Self { matter, ..self }
    }
    const fn slope(self, slope: f32) -> Self {
        Self { slope, ..self }
    }
    const fn taper(self, taper: f32) -> Self {
        Self { taper, ..self }
    }
    const fn edge(self, edge: f32) -> Self {
        Self { edge, ..self }
    }
    const fn seam(self) -> Self {
        Self { seam: true, ..self }
    }

    /// How far it reaches over the face of a machine of this size at one place, and how many
    /// degrees it leans there.
    fn ground(&self, on: Face, size: [f32; 3], x: f32, y: f32) -> Option<(f32, f32)> {
        let ([bx, by, bz], [w, h, d]) = (self.at, self.size);
        if (x - bx).abs() > w / 2.0 {
            return None;
        }
        // How far along it is, and how far it reaches.
        let along_top = (y - bz) / d + 0.5;
        let along_front = (y - by) / h + 0.5;
        let (part, out) = match on {
            Top => (along_top, z_of(by, h, size[1])),
            Front => (along_front, bz + d / 2.0 - size[2] / 2.0),
            Back => (along_front, d / 2.0 - bz - size[2] / 2.0),
        };
        if !(0.0..=1.0).contains(&part) {
            return None;
        }
        if on == self.on {
            let high = if on == Top { d } else { h };
            let (by, tilt) = lean(self.slope, high, part);
            return Some((out + by, tilt));
        }
        // On a wall, which goes in to the front of the block.
        let (in_, sign, deep) = match (on, self.on) {
            (Top, _) => (part, -1.0, d),
            (_, Top) => (1.0 - part, 1.0, h),
            _ => (0.0, 0.0, 1.0),
        };
        Some((out - self.taper * in_, sign * (self.taper / deep).atan().to_degrees()))
    }
}

/// How far the top of something reaches over the top of a machine of this height.
fn z_of(y: f32, h: f32, high: f32) -> f32 {
    h / 2.0 - y - high / 2.0
}

/// How far a front with this slope lies back at a part of its height, and the degrees it leans.
fn lean(slope: f32, high: f32, part: f32) -> (f32, f32) {
    let by = if slope > 0.0 { -slope * (1.0 - part) } else { slope * part };
    (by, (slope / high).atan().to_degrees())
}

const fn block(on: Face, at: [f32; 3], size: [f32; 3], corners: [f32; 4], color: u32) -> Block {
    let matter = Matter::Plastic;
    Block { on, at, size, corners, color, matter, slope: 0.0, taper: 0.0, edge: 0.0, seam: false }
}

#[derive(Debug, Clone, Copy)]
pub struct Machine {
    pub way: Way,
    /// Width, height and depth.
    pub size: [f32; 3],
    /// Radius of the corners of its top if it lies, or of its front if it stands.
    pub corners: [f32; 4],
    pub lies: bool,
    pub color: u32,
    pub matter: Matter,
    /// The color of doors, lids, trays and flaps.
    pub trim: u32,
    /// What its body is put together from, if one piece isn't enough. All of it is within `size`.
    pub blocks: &'static [Block],
    pub parts: &'static [Part],
    /// What is on its lid or door. With nothing there, a lid has a plain ring.
    pub cover: &'static [Part],
    /// Where the game goes in, from the middle of that face.
    pub slot: [f32; 2],
    /// How much smaller the game is than on the shelf.
    pub scale: f32,
    /// The lamp that says it is on.
    pub lamp: (Face, [f32; 4], u32),
    /// The screen that shows the game when it is on, on the front.
    pub screen: Option<[f32; 4]>,
    /// Width, depth and corner radius of a lid.
    pub lid: [f32; 3],
    /// How much of the game stays out, from 0 to 1.
    pub out: f32,
    /// Degrees that it is turned to the side.
    pub yaw: f32,
    /// Its own mesh, for one that was modeled in every detail. Its body and parts don't count then.
    pub real: Option<Make>,
}

impl Machine {
    /// Everything that its body is put together from.
    pub fn body(&self) -> impl Iterator<Item = Block> + '_ {
        let on = if self.lies { Top } else { Front };
        let whole = block(on, [0.0; 3], self.size, self.corners, self.color).of(self.matter);
        let seam = self.size[1] < 200.0;
        let one = self.blocks.is_empty().then_some(Block { seam, ..whole });
        one.into_iter().chain(self.blocks.iter().copied())
    }

    /// How far something with this middle, width and height lies over a face, and how many degrees
    /// it leans there. It may lie on the body or on the parts before `number`.
    pub fn ground(&self, on: Face, at: [f32; 4], number: usize) -> (f32, f32) {
        let [x, y, w, h] = at;
        let on_body = self.body().filter_map(|block| block.ground(on, self.size, x, y));
        let body = on_body.reduce(|a, b| if b.0 > a.0 { b } else { a }).unwrap_or((0.0, 0.0));
        self.parts[..number].iter().enumerate().fold(body, |best, (number, part)| {
            let [px, py, wide, tall] = part.at;
            let inside = part.on == on
                && part.high > 0.0
                && part.turn == 0.0
                && matches!(part.kind, Kind::One | Kind::Ribbed | Kind::Finned)
                && (px - x).abs() + w / 2.0 <= wide / 2.0 + 0.5
                && (py - y).abs() + h / 2.0 <= tall / 2.0 + 0.5;
            if !inside {
                return best;
            }
            let (under, tilt) = self.ground(on, part.at, number);
            let (by, own) = lean(part.slope, tall, (y - py) / tall + 0.5);
            let out = under + (y - py) * tilt.to_radians().tan() + part.high + by;
            if out > best.0 { (out, tilt + own) } else { best }
        })
    }

    /// How far the edge of the slot on its top lies over it.
    pub fn raised(&self) -> f32 {
        let [x, y] = self.slot;
        self.ground(Top, [x, y, 0.0, 0.0], self.parts.len()).0
    }
}

const LYING: Machine = Machine {
    way: Way::Top { flaps: false },
    size: [236.0, 58.0, 168.0],
    corners: [14.0, 14.0, 10.0, 10.0],
    lies: true,
    color: 0x3a3d44,
    matter: Matter::Plastic,
    trim: 0x23252a,
    blocks: &[],
    cover: &[],
    parts: &[
        many(flat(Top, [0.0, -62.0, 150.0, 20.0], 0.5, 0x1b1d21), 1, 4),
        knob(Top, [-84.0, 52.0, 34.0, 18.0], 5.0, 5.0, 0x5b5f69),
        knob(Top, [84.0, 52.0, 34.0, 18.0], 5.0, 5.0, 0x5b5f69),
        ports([0.0, 2.0, 100.0, 20.0], 3.0, 0x4b4f58, 2),
    ],
    slot: [0.0, -16.0],
    scale: 0.58,
    lamp: (Front, [-96.0, 0.0, 12.0, 5.0], 0xff4a3d),
    screen: None,
    lid: [150.0, 150.0, 75.0],
    out: 0.62,
    yaw: -10.0,
    real: None,
};
/// For games of systems that have none of their own.
const OTHER: Machine = Machine { real: Some(Make::Other), ..LYING };
const STANDING: Machine = Machine {
    way: Way::Tray,
    parts: &[
        many(flat(Top, [0.0, -40.0, 170.0, 50.0], 0.5, 0x1b1d21), 1, 8),
        knob(Front, [-100.0, 20.0, 26.0, 9.0], 4.0, 2.0, 0x5b5f69),
        flat(Front, [0.0, 4.0, 240.0, 1.6], 0.5, 0x5b5f69),
    ],
    size: [250.0, 70.0, 168.0],
    corners: [7.0; 4],
    lies: false,
    slot: [0.0, -12.0],
    scale: 0.6,
    out: 0.0,
    ..LYING
};
/// A handheld. Its game goes in from behind.
const POCKET: Machine = Machine {
    way: Way::Back,
    parts: &[],
    size: [230.0, 136.0, 30.0],
    corners: [22.0; 4],
    lies: false,
    slot: [0.0, 0.0],
    scale: 0.42,
    out: 0.0,
    yaw: 0.0,
    lamp: (Front, [-92.0, -48.0, 6.0, 6.0], 0xff4a3d),
    ..LYING
};
/// Something to put floppies in.
const DRIVE: Machine = Machine {
    way: Way::Front { door: false, spin: false },
    size: [236.0, 74.0, 160.0],
    color: 0xd6cfbc,
    trim: 0xb9b19c,
    scale: 0.42,
    slot: [48.0, -8.0],
    lamp: (Front, [0.0, 12.0, 10.0, 5.0], 0x7dff6a),
    ..STANDING
};

/// The machine for a system. Systems that the player added get one that fits their games.
pub fn machine(system: &str) -> &'static Machine {
    match system {
        "Peanuts Native" => return &PEANUTS,
        "ScummVM" => return &SCUMM,
        _ => {}
    }
    match short_name(system) {
        "3DS" => &THREE_DS,
        "NDS" => &DS,
        "Switch" => &SWITCH,
        "GameCube" | "GC" => &CUBE,
        "Wii" => &WII,
        "Wii U" => &WII_U,
        "PS1" => &PS1,
        "PS2" => &PS2,
        "PS3" => &PS3,
        "PSP" => &PSP,
        "Vita" => &VITA,
        "Xbox" => &XBOX,
        "X360" => &X360,
        "Dreamcast" => &DREAMCAST,
        "NAOMI" => &NAOMI,
        "NES" => &NES,
        "SNES" => &SNES,
        "N64" => &N64,
        "GB" => &GAME_BOY,
        "GBC" => &GAME_BOY_COLOR,
        "GBA" => &ADVANCE,
        "Genesis" => &GENESIS,
        "SMS" => &MASTER,
        "Game Gear" => &GAME_GEAR,
        "Sega CD" => &SEGA_CD,
        "Saturn" => &SATURN,
        "Arcade" => &ARCADE,
        "PC Engine" => &PC_ENGINE,
        "2600" => &VCS,
        "7800" => &PRO_SYSTEM,
        "Lynx" => &LYNX,
        "WS" => &SWAN,
        "VB" => &VIRTUAL,
        "NGP" => &NEO_POCKET,
        "Sega 32X" => &THIRTY_TWO,
        "SG-1000" => &SG,
        "PCE CD" => &CD_ROM2,
        "SGX" => &SUPERGRAFX,
        "PC-FX" => &PC_FX,
        "3DO" => &THREE_DO,
        "CD-i" => &CDI,
        "5200" => &SUPER_SYSTEM,
        "Jaguar" => &JAGUAR,
        "Atari ST" => &ATARI_ST,
        "Atari 800" => &ATARI_800,
        "Amiga" => &AMIGA,
        "C64" => &C64,
        "MSX" => &MSX,
        "ZX" => &SPECTRUM,
        "CPC" => &CPC,
        "Coleco" => &COLECO,
        "Intv" => &INTV,
        "Vectrex" => &VECTREX,
        "Odyssey 2" => &ODYSSEY,
        "Poké Mini" => &MINI,
        "G&W" => &WATCH,
        "DOS" => &DOS,
        "Doom" => &DOOM,
        "X68000" => &X68000,
        "PC-88" => &PC88,
        "Steam" => &STEAM,
        "PC" => &PC,
        _ => match die(system) {
            Die::Disc => &STANDING,
            _ => &OTHER,
        },
    }
}

/// Seconds from the press until the game is in and its machine is gone.
pub const LONG: f32 = 2.1;

impl Machine {
    /// Whether it stands on rubber feet. Handhelds don't, and neither do cabinets.
    pub fn feet(&self) -> bool {
        matches!(
            self.way,
            Way::Top { .. } | Way::Front { .. } | Way::Lid | Way::Tray | Way::Upright
        ) && self.size[1] < 200.0
            && self.size[0] > 100.0
    }
}

/// When the game arrives in its place.
pub const LANDS: f32 = 1.03;
/// When a door or a lid is closed again.
pub const CLOSED: f32 = 1.34;

impl Machine {
    /// What there is to hear and to feel, and when. Each sound starts as long before its knock as
    /// it takes to get there, so the knock falls together with what there is to see.
    pub fn sounds(&self, disc: bool) -> &'static [(f32, Sound)] {
        use Sound::{Floppy, Insert, Latch, PowerOn, Seat, Settle, Shut, Slot, Snap, Tray};
        if self.real.is_some() && self.way == Way::Fold {
            return &[(0.58, Settle), (0.97, Snap), (1.17, Latch), (1.34, PowerOn)];
        }
        match self.way {
            Way::Top { flaps: true } => &[(0.46, Latch), (0.79, Slot), (1.45, PowerOn)],
            Way::Front { door: true, .. } => {
                &[(0.46, Latch), (0.79, Slot), (1.28, Shut), (1.5, PowerOn)]
            }
            // Discs that are pulled in.
            Way::Upright => &[(0.54, Settle), (0.72, Tray)],
            Way::Front { .. } if disc => &[(0.54, Settle), (0.72, Tray)],
            // Floppies go in all the way. Other cards look out.
            Way::Front { .. } if self.out == 0.0 => &[(0.54, Settle), (1.03, Floppy)],
            Way::Front { .. } => &[(0.54, Settle), (0.98, Snap), (1.42, PowerOn)],
            Way::Lid => &[(0.3, Latch), (1.02, Seat), (1.28, Shut)],
            Way::Tray => &[(0.42, Tray), (1.02, Seat), (1.14, Tray)],
            Way::Hatch => &[(0.46, Latch), (0.92, Insert), (1.22, Shut)],
            Way::Edge { flap: true } => {
                &[(0.54, Latch), (0.97, Snap), (1.28, Shut), (1.46, PowerOn)]
            }
            Way::Fold => &[(0.58, Settle), (0.97, Snap), (1.17, Latch), (1.5, PowerOn)],
            Way::Back => &[(0.54, Settle), (0.79, Slot), (1.54, PowerOn)],
            Way::Top { .. } | Way::Edge { .. } | Way::Side => {
                &[(0.54, Settle), (0.79, Slot), (1.42, PowerOn)]
            }
        }
    }

    /// When its switch clicks, if it has one.
    pub fn power(&self, disc: bool) -> Option<f32> {
        let on = self.sounds(disc).iter().find(|(_, sound)| *sound == Sound::PowerOn);
        on.map(|(at, _)| at + 0.045)
    }

    /// The number of the part that turns it on: the button at the word for it, or else one close to
    /// its lamp. Handhelds have none that anyone can see.
    pub fn button(&self) -> Option<usize> {
        if !matches!(self.way, Way::Top { .. } | Way::Front { .. } | Way::Side) {
            return None;
        }
        let word = self.parts.iter().find(|part| part.kind == Kind::Text("POWER"));
        let (on, [x, y, ..], reach) =
            word.map_or((self.lamp.0, self.lamp.1, 60.0), |word| (word.on, word.at, 30.0));
        let far = |part: &Part| (part.at[0] - x).hypot(part.at[1] - y);
        let buttons = self.parts.iter().enumerate().filter(|(_, part)| {
            let [_, _, w, h] = part.at;
            let fits = (2.0..14.0).contains(&part.high) && w.max(h) < 56.0;
            part.kind == Kind::One && part.on == on && fits && far(part) < reach
        });
        buttons.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(number, _)| number)
    }

    /// How heavy it feels, up to 1 for a console. Handhelds are light.
    pub fn heft(&self) -> f32 {
        let [w, h, d] = self.size;
        (w * h * d / 2.4e6).powf(0.45).clamp(0.55, 1.0)
    }
}

/// What there is to hear when a game of this system goes in, and when.
pub fn sounds(system: &str) -> &'static [(f32, Sound)] {
    machine(system).sounds(die(system).is_disc())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::haptics::Feel;

    #[test]
    fn every_system_has_a_machine_of_its_own() {
        let look = |machine: &Machine| format!("{machine:?}");
        let mut seen = vec![("others", look(&OTHER)), ("other discs", look(&STANDING))];
        for system in cartigan_core::systems::names() {
            let own = look(machine(system));
            for (other, theirs) in &seen {
                assert!(*theirs != own, "{system} and {other} share a machine");
            }
            seen.push((system, own));
        }
        assert_eq!(look(machine("Fairchild Channel F")), look(&OTHER));
    }

    #[test]
    fn a_machine_takes_the_games_of_its_system() {
        for system in cartigan_core::systems::names() {
            let machine = machine(system);
            let disc = die(system).is_disc();
            let only_discs = matches!(machine.way, Way::Lid | Way::Tray | Way::Upright);
            let only_cards = matches!(
                machine.way,
                Way::Top { .. } | Way::Edge { .. } | Way::Back | Way::Fold | Way::Side
            );
            assert!(!(disc && only_cards) && !(!disc && only_discs), "{system}: {:?}", machine.way);
            let sounds = sounds(system);
            assert!(sounds.windows(2).all(|pair| pair[0].0 < pair[1].0), "{system}");
            assert!(sounds.iter().all(|(at, _)| (0.3..LONG - 0.4).contains(at)), "{system}");
        }
    }

    #[test]
    fn a_knock_falls_together_with_what_there_is_to_see() {
        for system in cartigan_core::systems::names() {
            let sounds = sounds(system);
            let hits = |wanted: &[(Sound, f32)]| {
                let hit = |(at, sound): &(f32, Sound)| {
                    wanted.iter().find(|(one, _)| one == sound).map(|(_, after)| at + after)
                };
                sounds.iter().filter_map(hit).collect::<Vec<_>>()
            };
            let lands = [
                (Sound::Slot, 0.24),
                (Sound::Snap, 0.05),
                (Sound::Seat, 0.0),
                (Sound::Insert, 0.11),
                (Sound::Floppy, 0.0),
            ];
            // A slot that pulls the disc in ends with it in its place.
            let pulled = sounds.contains(&(0.72, Sound::Tray));
            let landed = if pulled { hits(&[(Sound::Tray, 0.32)]) } else { hits(&lands) };
            assert!(landed.len() == 1, "{system}: {landed:?}");
            assert!(landed.iter().all(|at| (at - LANDS).abs() <= 0.031), "{system}: {landed:?}");
            if !matches!(machine(system).way, Way::Hatch) {
                let shut = hits(&[(Sound::Shut, 0.06)]);
                assert!(shut.iter().all(|at| (at - CLOSED).abs() < 0.01), "{system}: {shut:?}");
            }
        }
    }

    /// `Haptics.java` drops what is weaker than something that still goes on.
    #[test]
    fn no_vibration_swallows_the_next_one() {
        let feel = |sound| Feel::new(sound, false);
        // Seconds until something weaker is felt again.
        let busy = |sound| {
            let peak = feel(sound).peak();
            let strongest = feel(sound).0.into_iter().find(|beat| beat.force >= peak);
            strongest.map_or(0.0, |beat| beat.at as f32 / 1000.0) + 0.02
        };
        for system in cartigan_core::systems::names() {
            for pair in sounds(system).windows(2) {
                let [(at, sound), (next, other)] = [pair[0], pair[1]];
                let quiet = next - (at + busy(sound));
                // Frames come up to three hundredths of a second late.
                let felt = quiet > 0.03 || feel(other).peak() >= feel(sound).peak();
                assert!(felt, "{system}: {other:?} is lost after {sound:?}");
            }
        }
    }

    #[test]
    fn the_right_button_turns_it_on() {
        let at = |system| {
            let machine = machine(system);
            machine.button().map(|number| machine.parts[number].at[0])
        };
        // Next to the lever, the reset button and among other switches.
        let right =
            [("SNES", -58.0), ("Genesis", -77.0), ("Sega 32X", -68.0), ("Atari 2600", -104.0)];
        for (system, x) in right {
            assert_eq!(at(system), Some(x), "{system}");
        }
        // None of the buttons that these show is for that.
        for system in ["SG-1000", "Vectrex", "MSX"] {
            assert_eq!(at(system), None, "{system}");
        }
    }

    #[test]
    fn a_slot_in_the_front_lies_on_the_body() {
        for system in cartigan_core::systems::names() {
            let machine = machine(system);
            if matches!(machine.way, Way::Front { .. } | Way::Tray | Way::Upright) {
                let [x, y] = machine.slot;
                let (out, _) = machine.ground(Front, [x, y, 0.0, 0.0], 0);
                assert!(out > -2.0, "{system}: {out}");
            }
        }
    }

    #[test]
    fn a_console_feels_heavier_than_a_handheld() {
        let heft = |system| machine(system).heft();
        assert!(heft("SNES") > heft("GBA") + 0.2 && heft("PS2") > heft("Switch") + 0.2);
    }
}

//! Short interface sounds, made the first time they are heard.

use crate::instruments::{Body, Chance, Frame, Note, Stroke, sine};
use crate::room::{Room, soften};

pub(crate) mod foley;

pub const SAMPLE_RATE: u32 = 48_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sound {
    Move,
    Select,
    Back,
    CaseOpen,
    CaseClose,
    Insert,
    PowerOn,
    Eject,
    /// The end of a list, or an action that isn't available.
    Edge,
    /// A page, a menu or a room comes in.
    Open,
    /// To the page beside this one.
    Slide,
    /// A choice changes in place.
    Toggle,
    /// A letter on the keyboard.
    Type,
    /// Something is dear from now on.
    Favorite,
    /// Cartigan starts.
    Welcome,
    /// One of the round buttons.
    Bubble,
    /// A game or an app.
    Game,
    /// A row of the settings or of a menu.
    Row,
    /// Any other key on the screen.
    Key,
    /// The charger goes in.
    Charge,
    /// A door or a lid of a machine springs open, and closes.
    Latch,
    Shut,
    /// A tray or a slot moves a disc, and stops.
    Tray,
    /// A machine comes to stand.
    Settle,
    /// A cartridge goes down its rails, all the way into its contacts.
    Slot,
    /// A small card is pressed in, and comes back a little with a click.
    Snap,
    /// A disc lies down on its spindle.
    Seat,
    /// A drive takes a floppy, and its head looks for the first track.
    Floppy,
    /// A switch goes to its other side.
    On,
    Off,
}

/// When the head of a floppy drive moves, in seconds after the start of [`Sound::Floppy`].
pub const HEAD: [f32; 8] = [0.12, 0.16, 0.2, 0.32, 0.36, 0.4, 0.44, 0.56];

impl Sound {
    pub const ALL: [Self; 30] = [
        Self::Move,
        Self::Select,
        Self::Back,
        Self::CaseOpen,
        Self::CaseClose,
        Self::Insert,
        Self::PowerOn,
        Self::Eject,
        Self::Edge,
        Self::Open,
        Self::Slide,
        Self::Toggle,
        Self::Type,
        Self::Favorite,
        Self::Welcome,
        Self::Bubble,
        Self::Game,
        Self::Row,
        Self::Key,
        Self::Charge,
        Self::Latch,
        Self::Shut,
        Self::Tray,
        Self::Settle,
        Self::Slot,
        Self::Snap,
        Self::Seat,
        Self::Floppy,
        Self::On,
        Self::Off,
    ];

    /// Its number among all sounds, played in this manner. [`numbered`] turns it back into samples.
    pub fn number(self, manner: Manner) -> usize {
        let own = Self::ALL.iter().position(|sound| *sound == self).unwrap_or(0);
        let set = if manner.clicks { Self::ALL.len() } else { 0 };
        // Plastic has no key.
        let tuned = !manner.clicks && self.is_chime();
        let tuning = if tuned { (manner.tuning + MIDDLE).clamp(0, 2 * MIDDLE) } else { MIDDLE };
        own + set + SOUNDS * (tuning as usize + TUNINGS * (manner.take % TAKES))
    }

    /// The games themselves always sound like plastic, springs and motors.
    fn is_chime(self) -> bool {
        !matches!(
            self,
            Self::Insert
                | Self::PowerOn
                | Self::Eject
                | Self::Latch
                | Self::Shut
                | Self::Tray
                | Self::Settle
                | Self::Slot
                | Self::Snap
                | Self::Seat
                | Self::Floppy
        )
    }

    /// How loud it should seem. What repeats all day is quiet, and a game that lands is not.
    fn weight(self) -> f32 {
        match self {
            Self::Type => 0.03,
            Self::Move => 0.045,
            Self::Settle => 0.04,
            Self::Tray => 0.06,
            Self::Slide => 0.055,
            Self::Seat => 0.065,
            Self::Toggle | Self::Row | Self::On | Self::Off => 0.07,
            Self::Edge => 0.075,
            Self::Key | Self::Back | Self::Open => 0.085,
            Self::Select | Self::Bubble | Self::Latch => 0.095,
            Self::CaseOpen | Self::CaseClose | Self::Favorite | Self::Game | Self::Shut => 0.11,
            Self::PowerOn | Self::Charge | Self::Floppy => 0.12,
            Self::Snap => 0.14,
            Self::Welcome => 0.13,
            Self::Eject => 0.15,
            Self::Insert | Self::Slot => 0.2,
        }
    }
}

/// Room for this many sounds in a number, both sets together.
const SOUNDS: usize = 64;
const _: () = assert!(2 * Sound::ALL.len() <= SOUNDS);
/// Chimes move by at most this many semitones, up or down.
const MIDDLE: i32 = 6;
const TUNINGS: usize = 2 * MIDDLE as usize + 1;
/// Every sound comes in a few versions, so nothing repeats exactly.
pub const TAKES: usize = 3;

/// How a sound is played.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Manner {
    /// Clicks like a cartridge's instead of chimes.
    pub clicks: bool,
    /// Semitones that the chimes move, so they fit the music.
    pub tuning: i32,
    /// Which of the [`TAKES`].
    pub take: usize,
}

/// Samples of the sound with a number from [`Sound::number`], or none.
pub fn numbered(number: usize) -> Vec<f32> {
    if let Some(samples) = foley::numbered(number) {
        return samples;
    }
    let (own, rest) = (number % SOUNDS, number / SOUNDS);
    let (tuning, take) = ((rest % TUNINGS) as i32 - MIDDLE, rest / TUNINGS);
    let clicks = own >= Sound::ALL.len();
    let own = if clicks { own - Sound::ALL.len() } else { own };
    match Sound::ALL.get(own) {
        Some(sound) if take < TAKES => render(*sound, Manner { clicks, tuning, take }),
        _ => Vec::new(),
    }
}

const RATE: f32 = SAMPLE_RATE as f32;

/// Pitch, milliseconds and loudness of what rings in a thing when it is knocked.
type Modes = &'static [(f32, f32, f32)];
/// A cartridge or a case.
const SHELL: Modes =
    &[(290.0, 26.0, 0.8), (640.0, 17.0, 0.6), (1190.0, 11.0, 0.45), (2150.0, 6.0, 0.25)];
/// A small key or a switch.
const CAP: Modes = &[(760.0, 9.0, 0.7), (1540.0, 6.0, 0.6), (2700.0, 4.0, 0.3)];
/// A key that comes back up.
const LIFT: Modes = &[(980.0, 7.0, 0.6), (2050.0, 5.0, 0.5), (3300.0, 3.0, 0.2)];
/// A latch made of spring steel.
const LATCH: Modes =
    &[(1130.0, 13.0, 0.5), (2260.0, 10.0, 0.45), (3420.0, 7.0, 0.25), (520.0, 14.0, 0.5)];

struct Synth {
    out: Vec<Frame>,
    chance: Chance,
    /// Semitones for the chimes, and a hair for everything.
    tuning: f32,
    bend: f32,
}

impl Synth {
    fn add(&mut self, start: f32, index: usize, value: Frame) {
        let at = (start * RATE) as usize + index;
        if at >= self.out.len() {
            self.out.resize(at + 1, [0.0; 2]);
        }
        self.out[at][0] += value[0];
        self.out[at][1] += value[1];
    }

    fn note(&mut self, start: f32, mut note: Note) {
        let (mut block, mut at) = ([[0.0; 2]; 256], 0);
        let mut on = true;
        while on {
            on = note.fill(&mut block);
            for frame in block {
                self.add(start, at, frame);
                at += 1;
            }
        }
    }

    /// Adds the chime that Cartigan is known by: a small bar of wood with a breath of glass.
    /// Notes are semitones from middle C.
    fn chime(&mut self, start: f32, long: f32, note: f32, level: f32) {
        let force = 0.5 + 0.12 * self.chance.next();
        let place = 0.12 * self.chance.next();
        let note = note + self.tuning + self.bend;
        let stroke = Stroke { note, wait: 0.0, hold: long, level, force, place };
        self.note(start, Note::ring(Body::Marimba, stroke));
        let glass = Stroke { hold: 1.4 * long, level: 0.34 * level, place: -place, ..stroke };
        self.note(start, Note::ring(Body::Glass, glass));
    }

    /// Adds something that is knocked: a burst of noise, and what it makes ring.
    fn knock(&mut self, start: f32, modes: Modes, level: f32) {
        let bend = 1.0 + 0.6 * self.bend;
        let count = (0.09 * RATE) as usize;
        let mut low = 0.0f32;
        for i in 0..count {
            let t = i as f32 / RATE;
            low += (self.chance.next() - low) * 0.35;
            let ring = modes.iter().map(|(hertz, long, loud)| {
                sine((hertz * bend * t).fract()) * loud * (-t * 1000.0 / long).exp()
            });
            let value = ring.sum::<f32>() + 0.9 * low * (-t * 420.0).exp();
            // Two thousandths of a second at the end keep it from cracking.
            let edge = (t * 2500.0).min(1.0) * ((count - i) as f32 / 96.0).min(1.0);
            self.add(start, i, [value * level * edge; 2]);
        }
    }

    /// Adds something heavy that lands.
    fn thump(&mut self, start: f32, long: f32, from: f32, to: f32, level: f32) {
        let mut phase = 0.0f32;
        let count = (long * RATE) as usize;
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase = (phase + (to + (from - to) * (-6.0 * t).exp()) / RATE).fract();
            // The overtone is what a small speaker can play of it.
            let wave = sine(phase) + 0.35 * sine((2.0 * phase).fract());
            let shape = (i as f32 / 60.0).min(1.0) * (1.0 - t).powi(3);
            self.add(start, i, [wave * level * shape; 2]);
        }
    }

    /// Adds air, or something that slides. It goes from one brightness to another and from one side
    /// to the other. With `grit` it is rough.
    fn slide(&mut self, start: f32, long: f32, (from, to): (f32, f32), level: f32, grit: f32) {
        let count = (long * RATE) as usize;
        let (mut low, mut slow, mut rough) = ([0.0f32; 2], 0.0f32, 0.0f32);
        for i in 0..count {
            let t = i as f32 / count as f32;
            let open = from + (to - from) * t;
            low[0] += (self.chance.next() - low[0]) * open;
            low[1] += (low[0] - low[1]) * open;
            // Without the rumble below it.
            slow += (low[1] - slow) * open * 0.25;
            if i % 150 == 0 {
                rough = 0.5 + 0.5 * self.chance.next();
            }
            let shape = (t * std::f32::consts::PI).sin().powi(2) * (1.0 - grit * rough);
            let value = (low[1] - slow) * level * shape;
            let place = 0.35 * (2.0 * t - 1.0);
            self.add(start, i, [value * (1.0 - place), value * (1.0 + place)]);
        }
    }
}

/// Pairs of left and right samples of a sound, from -1 to 1. The games themselves always sound like
/// plastic, springs and motors. For everything else there are warm chimes, or clicks.
pub fn render(sound: Sound, manner: Manner) -> Vec<f32> {
    let clicks = manner.clicks || !sound.is_chime();
    let mut chance = Chance::new((manner.take * Sound::ALL.len() + sound as usize) as u32);
    let bend = if manner.take == 0 { 0.0 } else { 0.05 * chance.next() };
    let mut s = Synth { out: Vec::new(), chance, tuning: manner.tuning as f32, bend };
    if clicks {
        click(&mut s, sound)
    } else {
        chime(&mut s, sound)
    }
    // Chimes ring in a small room. Quick ones less, so many in a row stay clear.
    let (mut room, air) = match sound {
        _ if clicks => (Room::new(0.24, 0.16, 0.5), 0.35),
        Sound::Move
        | Sound::Type
        | Sound::Toggle
        | Sound::Edge
        | Sound::Row
        | Sound::On
        | Sound::Off => (Room::new(0.4, 0.35, 0.5), 0.35),
        Sound::Welcome | Sound::Favorite | Sound::Charge => (Room::new(0.9, 1.5, 0.45), 0.9),
        _ => (Room::new(0.6, 0.7, 0.45), 0.55),
    };
    let (mut out, mut index) = (Vec::with_capacity(4 * s.out.len()), 0);
    while index < s.out.len() || !room.is_quiet() {
        let [left, right] = s.out.get(index).copied().unwrap_or_default();
        let (near, far) = room.next(left, right);
        out.push([left + near * air, right + far * air]);
        index += 1;
    }
    let scale = scale(&out, if clicks && sound.is_chime() { 0.55 } else { 1.0 } * sound.weight());
    // What nobody hears any more only costs memory.
    let faint = |frame: &Frame| frame[0].abs().max(frame[1].abs()) * scale < 0.0015;
    let end = out.iter().rposition(|frame| !faint(frame)).map_or(0, |last| last + 1);
    // The last bit fades, so nothing ever ends with a crack.
    let tail = SAMPLE_RATE as usize / 50;
    out.resize(end + tail, [0.0; 2]);
    let count = out.len();
    let fade = |index: usize| ((count - 1 - index) as f32 / tail as f32).min(1.0);
    let ears = out.iter().enumerate();
    ears.flat_map(|(index, frame)| frame.map(|v| soften(v * scale * fade(index)))).collect()
}

/// How much louder it has to be to seem as loud as `weight`. It counts the loudest twentieth of a
/// second, and low notes less, as ears and small speakers do.
fn scale(out: &[Frame], weight: f32) -> f32 {
    let window = SAMPLE_RATE as usize / 20;
    let (mut low, mut sum, mut most, mut peak) = (0.0f32, 0.0f64, 0.0f64, 0.0f32);
    let mut power = Vec::with_capacity(out.len());
    for (index, frame) in out.iter().enumerate() {
        let both = 0.5 * (frame[0] + frame[1]);
        low += (both - low) * 0.026;
        power.push(f64::from(both - low).powi(2));
        sum += power[index] - if index >= window { power[index - window] } else { 0.0 };
        most = most.max(sum);
        peak = peak.max(frame[0].abs()).max(frame[1].abs());
    }
    let loud = (most / window as f64).sqrt() as f32;
    (weight / loud.max(1e-6)).min(0.72 / peak.max(1e-6))
}

/// The notes are A, B, C sharp, E and F sharp, which go together in any order.
fn chime(s: &mut Synth, sound: Sound) {
    match sound {
        Sound::Move => s.chime(0.0, 0.05, 16.0, 0.3),
        Sound::Select => {
            s.chime(0.0, 0.08, 9.0, 0.26);
            s.chime(0.055, 0.2, 16.0, 0.3);
        }
        Sound::Back => {
            s.chime(0.0, 0.08, 11.0, 0.25);
            s.chime(0.055, 0.18, 4.0, 0.3);
        }
        Sound::CaseOpen => {
            s.knock(0.0, SHELL, 0.12);
            s.slide(0.0, 0.24, (0.08, 0.42), 0.5, 0.0);
            for (i, note) in [-3.0, 4.0, 9.0, 13.0].into_iter().enumerate() {
                s.chime(0.03 + 0.045 * i as f32, 0.3, note, 0.2);
            }
        }
        Sound::CaseClose => {
            s.slide(0.0, 0.18, (0.36, 0.08), 0.45, 0.0);
            for (i, note) in [9.0, 4.0, -3.0].into_iter().enumerate() {
                s.chime(0.045 * i as f32, 0.2, note, 0.2);
            }
            s.knock(0.12, SHELL, 0.26);
        }
        Sound::Edge => {
            // Felt on wood: it says no without a buzz.
            s.thump(0.0, 0.08, 230.0, 165.0, 0.34);
            s.thump(0.075, 0.1, 190.0, 140.0, 0.3);
        }
        Sound::Open => {
            s.slide(0.0, 0.18, (0.08, 0.4), 0.4, 0.0);
            s.chime(0.02, 0.14, 4.0, 0.22);
            s.chime(0.075, 0.26, 11.0, 0.26);
        }
        Sound::Slide => {
            s.slide(0.0, 0.14, (0.14, 0.44), 0.7, 0.0);
            s.chime(0.03, 0.12, 6.0, 0.2);
        }
        Sound::Toggle => {
            s.knock(0.0, CAP, 0.08);
            s.chime(0.004, 0.1, 13.0, 0.26);
        }
        Sound::On => {
            s.knock(0.0, CAP, 0.08);
            s.chime(0.004, 0.06, 9.0, 0.2);
            s.chime(0.06, 0.12, 13.0, 0.27);
        }
        Sound::Off => {
            s.knock(0.0, CAP, 0.08);
            s.chime(0.004, 0.06, 9.0, 0.24);
            s.chime(0.06, 0.12, 4.0, 0.23);
        }
        Sound::Type => {
            s.knock(0.0, CAP, 0.12);
            s.chime(0.0, 0.04, 9.0, 0.12);
        }
        Sound::Favorite => {
            for (i, note) in [9.0, 13.0, 16.0, 21.0].into_iter().enumerate() {
                s.chime(0.06 * i as f32, 0.4, note, 0.2 + 0.02 * i as f32);
            }
        }
        Sound::Welcome => {
            s.slide(0.0, 0.7, (0.04, 0.26), 0.3, 0.0);
            let warm = Stroke {
                note: -15.0 + s.tuning,
                wait: 0.0,
                hold: 1.0,
                level: 0.16,
                force: 0.3,
                place: 0.0,
            };
            s.note(0.05, Note::low(warm));
            for (note, place) in [(-3.0, -0.6), (4.0, 0.6), (13.0, 0.0)] {
                let hold = Stroke { note: note + s.tuning, level: 0.05, hold: 0.9, place, ..warm };
                let pad = Note::pad(hold, &mut s.chance);
                s.note(0.05, pad);
            }
            for (at, note, long) in [
                (0.05, -8.0, 0.9),
                (0.05, -3.0, 0.9),
                (0.2, 4.0, 0.8),
                (0.35, 9.0, 0.8),
                (0.5, 16.0, 1.2),
                (0.5, 1.0, 1.2),
            ] {
                s.chime(at, long, note, 0.19);
            }
        }
        Sound::Bubble => {
            // A drop that falls into water, and the ring it leaves.
            let mut phase = 0.0f32;
            for i in 0..(0.075 * RATE) as usize {
                let t = i as f32 / (0.075 * RATE);
                phase = (phase + (310.0 + 380.0 * t * t) / RATE).fract();
                let shape = (i as f32 / 110.0).min(1.0) * (1.0 - t).powi(2);
                s.add(0.0, i, [sine(phase) * 0.24 * shape; 2]);
            }
            s.chime(0.05, 0.2, 13.0, 0.26);
        }
        Sound::Game => {
            s.knock(0.0, SHELL, 0.14);
            s.chime(0.0, 0.12, -3.0, 0.3);
            s.chime(0.065, 0.3, 9.0, 0.28);
        }
        Sound::Row => {
            s.chime(0.0, 0.06, 4.0, 0.26);
            s.chime(0.04, 0.12, 6.0, 0.22);
        }
        Sound::Key => {
            s.knock(0.0, CAP, 0.1);
            s.chime(0.004, 0.16, 9.0, 0.28);
        }
        Sound::Charge => {
            // Up a warm chord, as the battery fills.
            s.slide(0.0, 0.9, (0.04, 0.22), 0.3, 0.0);
            for (at, note, long) in
                [(0.0, -8.0, 0.6), (0.13, -3.0, 0.6), (0.28, 1.0, 0.7), (0.46, 4.0, 1.0)]
            {
                s.chime(at, long, note, 0.18 + 0.1 * at);
            }
        }
        // These are never chimes.
        Sound::Insert
        | Sound::PowerOn
        | Sound::Eject
        | Sound::Latch
        | Sound::Shut
        | Sound::Tray
        | Sound::Settle
        | Sound::Slot
        | Sound::Snap
        | Sound::Seat
        | Sound::Floppy => {}
    }
}

fn click(s: &mut Synth, sound: Sound) {
    match sound {
        Sound::Move | Sound::Type => s.knock(0.0, CAP, 0.4),
        Sound::Select => {
            s.knock(0.0, CAP, 0.55);
            s.knock(0.034, LIFT, 0.3);
        }
        Sound::Back => {
            s.knock(0.0, SHELL, 0.4);
            s.knock(0.034, LIFT, 0.25);
        }
        Sound::CaseOpen => {
            s.knock(0.0, LATCH, 0.6);
            s.slide(0.03, 0.24, (0.1, 0.28), 0.9, 0.5);
            s.knock(0.24, SHELL, 0.45);
        }
        Sound::CaseClose => {
            s.slide(0.0, 0.12, (0.26, 0.12), 0.9, 0.4);
            s.knock(0.09, SHELL, 0.7);
            s.knock(0.098, LATCH, 0.4);
            s.thump(0.09, 0.08, 230.0, 150.0, 0.3);
        }
        Sound::Insert => {
            // Along the rails, against the springs of the contacts, and home.
            s.slide(0.0, 0.12, (0.12, 0.3), 1.3, 0.6);
            s.knock(0.074, LATCH, 0.16);
            s.knock(0.11, SHELL, 0.8);
            s.thump(0.11, 0.16, 210.0, 92.0, 0.75);
            s.knock(0.124, LATCH, 0.35);
        }
        Sound::PowerOn => {
            // A slide switch: up against the spring, then home.
            s.slide(0.0, 0.05, (0.2, 0.4), 0.7, 0.5);
            s.knock(0.0, CAP, 0.25);
            s.knock(0.045, LATCH, 0.6);
            s.thump(0.045, 0.06, 230.0, 150.0, 0.3);
        }
        Sound::Eject => {
            s.knock(0.0, LATCH, 0.8);
            s.thump(0.0, 0.07, 120.0, 210.0, 0.5);
            s.slide(0.02, 0.2, (0.3, 0.12), 1.2, 0.5);
            s.knock(0.135, SHELL, 0.16);
        }
        Sound::Latch => {
            // The catch lets go, and the spring does the rest.
            s.knock(0.0, LATCH, 0.45);
            s.slide(0.015, 0.13, (0.12, 0.26), 0.7, 0.3);
            s.knock(0.12, CAP, 0.2);
        }
        Sound::Shut => {
            s.slide(0.0, 0.07, (0.24, 0.12), 0.6, 0.3);
            s.knock(0.06, SHELL, 0.6);
            s.thump(0.06, 0.09, 220.0, 130.0, 0.45);
            s.knock(0.072, LATCH, 0.25);
        }
        Sound::Tray => {
            // Plastic on its rails, without the motor, and a clean stop.
            s.knock(0.0, CAP, 0.15);
            s.slide(0.01, 0.31, (0.16, 0.24), 0.35, 0.2);
            s.knock(0.32, SHELL, 0.55);
            s.knock(0.328, LATCH, 0.4);
        }
        Sound::Settle => {
            // Rubber feet on a table.
            s.thump(0.0, 0.11, 190.0, 105.0, 0.5);
            s.knock(0.0, SHELL, 0.12);
            s.thump(0.06, 0.08, 165.0, 110.0, 0.22);
        }
        Sound::Slot => {
            // It rubs along the rails, slower and rougher against the springs, and is home.
            s.slide(0.0, 0.26, (0.1, 0.3), 1.1, 0.75);
            s.knock(0.0, CAP, 0.07);
            s.knock(0.19, LATCH, 0.14);
            s.knock(0.24, SHELL, 0.8);
            s.thump(0.24, 0.16, 210.0, 92.0, 0.75);
            s.knock(0.275, LATCH, 0.35);
        }
        Sound::Snap => {
            s.slide(0.0, 0.06, (0.16, 0.36), 0.8, 0.4);
            s.knock(0.05, LATCH, 0.6);
            s.thump(0.05, 0.05, 260.0, 170.0, 0.3);
            s.knock(0.13, LIFT, 0.4);
        }
        Sound::Seat => {
            // Onto the bed, and over the balls of the spindle.
            s.thump(0.0, 0.07, 240.0, 170.0, 0.4);
            s.knock(0.0, LIFT, 0.15);
            s.knock(0.06, CAP, 0.4);
        }
        Sound::Floppy => {
            s.knock(0.0, LATCH, 0.45);
            s.knock(0.008, SHELL, 0.6);
            for at in HEAD {
                s.knock(at, CAP, 0.32);
                s.thump(at, 0.03, 210.0, 170.0, 0.3);
            }
        }
        Sound::Edge => {
            s.knock(0.0, SHELL, 0.25);
            s.thump(0.0, 0.07, 180.0, 130.0, 0.5);
        }
        Sound::Open | Sound::Welcome => {
            s.knock(0.0, CAP, 0.5);
            s.slide(0.02, 0.12, (0.14, 0.3), 0.8, 0.4);
        }
        Sound::Slide => {
            s.slide(0.0, 0.1, (0.16, 0.36), 1.0, 0.4);
            s.knock(0.07, CAP, 0.35);
        }
        Sound::Toggle => {
            s.knock(0.0, LIFT, 0.5);
            s.knock(0.024, CAP, 0.4);
        }
        Sound::On => {
            s.knock(0.0, CAP, 0.35);
            s.knock(0.045, LIFT, 0.55);
        }
        Sound::Off => {
            s.knock(0.0, LIFT, 0.5);
            s.knock(0.045, SHELL, 0.3);
        }
        Sound::Bubble => {
            s.knock(0.0, CAP, 0.3);
            s.thump(0.0, 0.07, 270.0, 430.0, 0.3);
        }
        Sound::Game => {
            s.knock(0.0, SHELL, 0.6);
            s.knock(0.045, LATCH, 0.5);
        }
        Sound::Row => s.knock(0.0, SHELL, 0.5),
        Sound::Charge => {
            s.knock(0.0, SHELL, 0.4);
            s.knock(0.008, LATCH, 0.3);
            s.thump(0.03, 0.42, 160.0, 330.0, 0.32);
        }
        Sound::Key => {
            s.knock(0.0, CAP, 0.6);
            s.knock(0.026, LIFT, 0.22);
        }
        Sound::Favorite => {
            s.knock(0.0, LIFT, 0.4);
            s.knock(0.06, LATCH, 0.5);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(all: &[f32]) -> f32 {
        all.iter().fold(0.0f32, |loud, v| v.abs().max(loud))
    }

    fn sounds_well(sound: Sound, clicks: bool) {
        for take in 0..TAKES {
            let samples = numbered(sound.number(Manner { clicks, tuning: 0, take }));
            let loud = peak(&samples);
            assert!((0.03..0.8).contains(&loud), "{sound:?} {clicks}: {loud}");
            // Nothing that repeats all day may be shrill. Plastic may snap a little.
            let harsh = crate::room::harshness(&samples);
            let most = if clicks || !sound.is_chime() { 0.5 } else { 0.25 };
            assert!(harsh < most, "{sound:?} {clicks} is shrill: {harsh}");
            let last = peak(&samples[samples.len() - 80..]);
            assert!(last < 0.002, "{sound:?} {clicks} ends with a crack: {last}");
            assert!(samples.len() < 6 * SAMPLE_RATE as usize, "{sound:?}");
        }
    }

    #[test]
    fn every_sound_is_short_and_loud_enough_and_ends_quietly() {
        std::thread::scope(|all| {
            for some in Sound::ALL.chunks(6) {
                all.spawn(move || {
                    for sound in some {
                        sounds_well(*sound, false);
                        sounds_well(*sound, true);
                    }
                });
            }
        });
    }

    #[test]
    fn a_number_says_how_a_sound_is_played() {
        let mut seen = std::collections::HashSet::new();
        for sound in Sound::ALL {
            for take in 0..TAKES {
                let manner = Manner { clicks: false, tuning: -2, take };
                assert!(seen.insert(sound.number(manner)));
                assert!(seen.insert(sound.number(Manner { clicks: true, ..manner })));
            }
        }
        let low = Manner { clicks: false, tuning: -2, take: 1 };
        assert_eq!(numbered(Sound::Key.number(low)), render(Sound::Key, low));
        assert_ne!(render(Sound::Key, low), render(Sound::Key, Manner { take: 2, ..low }));
        assert_ne!(render(Sound::Key, low), render(Sound::Key, Manner { tuning: 0, ..low }));
        // Plastic sounds the same in every key, so it is kept only once.
        assert_eq!(Sound::Eject.number(low), Sound::Eject.number(Manner { tuning: 1, ..low }));
        assert!(numbered(SOUNDS - 1).is_empty());
        assert!(numbered(usize::MAX).is_empty());
    }

    /// What goes in clicks. It never sounds like an engine that starts.
    #[test]
    fn no_motor_revs_up_while_a_game_goes_in() {
        const WINDOW: usize = 2400;
        // The strongest low tone of a part, and how loud it is.
        let tone = |part: &[f32]| {
            let loud = |hertz: f32| {
                let turn = std::f32::consts::TAU * hertz / RATE;
                let (mut x, mut y) = (0.0, 0.0);
                for (i, v) in part.iter().enumerate() {
                    let fade = (std::f32::consts::PI * i as f32 / WINDOW as f32).sin();
                    x += v * fade * (turn * i as f32).cos();
                    y += v * fade * (turn * i as f32).sin();
                }
                2.0 * x.hypot(y) / WINDOW as f32
            };
            let steps = (0..45).map(|step| 60.0 * 1.05f32.powi(step));
            steps
                .map(|hertz| (hertz, loud(hertz)))
                .fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a })
        };
        let climbs = |samples: &[f32]| {
            let one: Vec<f32> = samples.iter().step_by(2).copied().collect();
            let most = peak(&one);
            let tones: Vec<_> = one.chunks_exact(WINDOW).map(tone).collect();
            // Three parts in a row, each higher than the one before, that can be heard.
            tones.windows(3).any(|t| {
                t.iter().all(|(_, loud)| *loud > 0.04 * most)
                    && t.windows(2).all(|pair| pair[1].0 > 1.04 * pair[0].0)
            })
        };
        // It finds the old one.
        let mut phase = 0.0f32;
        let old = (0..RATE as usize).flat_map(|i| {
            let speed = 1.0 - (1.0 - i as f32 / RATE).powi(3);
            phase = (phase + (60.0 + 250.0 * speed) / RATE).fract();
            [0.1 * sine(phase); 2]
        });
        assert!(climbs(&old.collect::<Vec<_>>()));
        let machines = cartigan_core::systems::names().map(crate::machines::sounds);
        let heard: std::collections::HashSet<Sound> = machines.flatten().map(|(_, s)| *s).collect();
        assert!(heard.len() > 8);
        for sound in heard {
            for take in 0..TAKES {
                let samples = render(sound, Manner { take, ..Manner::default() });
                assert!(!climbs(&samples), "{sound:?} revs up");
            }
        }
    }
}

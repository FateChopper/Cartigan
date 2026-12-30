//! Things that touch: plastic, springs, a disc on its spindle, and the short bright tone of a step.
//!
//! A knock is a push of a certain length on something that rings in many small ways at once. The
//! harder what knocks, the shorter the push and the brighter the sound. Every strong knock falls on a
//! beat of [`crate::haptics`], so a press is heard and felt as one thing.

use std::f32::consts::{PI, TAU};

use crate::audio::{HEAD, SAMPLE_RATE, Sound, Synth};
use crate::instruments::{Note, Stroke, ears, hertz, sine};

const RATE: f32 = SAMPLE_RATE as f32;

/// Pitch in hertz, thousandths of a second until a third is left, and loudness.
type Body = &'static [(f32, f32, f32)];

/// A small key.
const CAP: Body = &[
    (640.0, 7.0, 0.5),
    (985.0, 6.0, 0.6),
    (1_560.0, 4.6, 0.8),
    (2_240.0, 3.6, 0.75),
    (2_910.0, 2.8, 0.5),
    (3_730.0, 2.1, 0.3),
    (5_120.0, 1.4, 0.16),
];
/// The hollow shell of a cartridge or a lid.
const SHELL: Body = &[
    (372.0, 11.0, 0.5),
    (548.0, 9.5, 0.75),
    (795.0, 8.0, 0.85),
    (1_130.0, 6.4, 0.85),
    (1_610.0, 5.0, 0.8),
    (2_280.0, 3.8, 0.65),
    (3_150.0, 2.8, 0.42),
    (4_400.0, 1.9, 0.2),
];
/// The heavy half of a console. Its overtones are what a small speaker plays of it.
const DECK: Body = &[
    (128.0, 18.0, 0.34),
    (214.0, 15.0, 0.5),
    (331.0, 12.5, 0.72),
    (468.0, 11.0, 0.8),
    (702.0, 8.5, 0.7),
    (1_040.0, 6.0, 0.5),
    (1_520.0, 4.2, 0.3),
];
/// A catch of spring steel. It rings a little longer than plastic.
const STEEL: Body = &[
    (890.0, 8.0, 0.35),
    (1_720.0, 9.0, 0.5),
    (2_590.0, 8.0, 0.6),
    (3_480.0, 6.5, 0.4),
    (4_730.0, 4.5, 0.2),
    (6_200.0, 3.0, 0.1),
];
/// A disc, thin and wide.
const DISC: Body = &[
    (690.0, 12.0, 0.5),
    (1_270.0, 14.0, 0.5),
    (2_050.0, 11.0, 0.35),
    (3_020.0, 8.0, 0.2),
    (4_300.0, 5.0, 0.08),
];

/// How long a push takes in thousandths of a second: nail on plastic, plastic on plastic, a soft
/// stop, and rubber.
const HARD: f32 = 0.22;
const FIRM: f32 = 0.38;
const SOFT: f32 = 0.8;
const RUBBER: f32 = 2.2;

/// The voice of a step, a choice and a way back: a bar of glass with a wooden heart. How high each
/// part is, how loud, and how long it lasts.
const TONE: [(f32, f32, f32); 5] =
    [(1.0, 1.0, 1.0), (2.0, 0.42, 0.62), (3.01, 0.2, 0.4), (4.05, 0.1, 0.26), (6.8, 0.05, 0.12)];

impl Synth {
    /// Something that gets a push of `width` thousandths of a second at `start`.
    fn strike(&mut self, start: f32, body: Body, width: f32, level: f32) {
        let width = width * (1.0 + 0.08 * self.chance.next());
        let push = ((width * 0.001 * RATE) as usize).max(4);
        for &(pitch, long, loud) in body {
            // No two strokes hit quite the same place.
            let pitch = pitch * (1.0 + 0.005 * self.chance.next());
            let loud = loud * (1.0 + 0.14 * self.chance.next());
            let place = 0.22 * self.chance.next();
            let ear = ears(place).map(|ear| ear * level * loud);
            let (turn, left) = (TAU * pitch / RATE, (-1000.0 / (long * RATE)).exp());
            let (one, two) = (2.0 * left * turn.cos(), -left * left);
            // A pointer that is pushed for a moment and then swings on alone.
            let gain = turn.sin() * 2.0 / push as f32;
            let (mut last, mut before) = (0.0f32, 0.0f32);
            let count = push + (7.0 * long * 0.001 * RATE) as usize;
            for i in 0..count {
                let force = if i < push {
                    (PI * (i as f32 + 0.5) / push as f32).sin().powi(2) * gain
                } else {
                    0.0
                };
                let now = one * last + two * before + force;
                (before, last) = (last, now);
                self.add(start, i, [now * ear[0], now * ear[1]]);
            }
        }
        // The skin of the two things, for a thousandth of a second.
        let (mut low, mut slow) = (0.0f32, 0.0f32);
        let open = (0.24 / width).clamp(0.08, 0.7);
        for i in 0..(0.004 * RATE) as usize {
            let t = i as f32 / RATE;
            low += (self.chance.next() - low) * open;
            slow += (low - slow) * 0.09;
            let shape = (t / 0.0002).min(1.0) * (-t * 1_500.0).exp();
            self.add(start, i, [(low - slow) * 0.55 * level * shape; 2]);
        }
    }

    /// Plastic that slides along plastic: a soft hiss with small grains in it. It never changes its
    /// pitch, so nothing revs up. It is fastest at `peak`, a share of its length.
    fn rub(&mut self, start: f32, long: f32, level: f32, open: f32, peak: f32) {
        let count = (long * RATE) as usize;
        let (mut low, mut slow, mut grain, mut place) = ([0.0f32; 2], [0.0f32; 2], 1.0f32, 0.0f32);
        for i in 0..count {
            let t = i as f32 / count as f32;
            let speed = if t < peak { t / peak } else { (1.0 - t) / (1.0 - peak) };
            if i % 220 == 0 {
                grain = 0.62 + 0.38 * self.chance.next();
            }
            place += (grain - place) * 0.012;
            let mut out = [0.0; 2];
            for ear in 0..2 {
                low[ear] += (self.chance.next() - low[ear]) * open;
                slow[ear] += (low[ear] - slow[ear]) * 0.06;
                out[ear] =
                    (low[ear] - slow[ear]) * level * place * (PI * 0.5 * speed).sin().powi(2);
            }
            self.add(start, i, out);
        }
    }

    /// A drop that falls into water: a tone that climbs and is gone.
    fn drop(&mut self, start: f32, (from, to): (f32, f32), long: f32, level: f32) {
        let count = (long * RATE) as usize;
        let mut phase = 0.0f32;
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase = (phase + (from + (to - from) * t * t) / RATE).fract();
            let shape = (i as f32 / 70.0).min(1.0) * (1.0 - t).powi(2);
            self.add(start, i, [sine(phase) * level * shape; 2]);
        }
    }

    /// The tone of a step. It is at its loudest within two thousandths of a second. `long` is how
    /// many seconds it takes until a third is left, and `glass` how much there is above its note.
    fn ping(&mut self, start: f32, note: f32, long: f32, level: f32, glass: f32) {
        let pitch = hertz(note + self.tuning + 0.4 * self.bend);
        let count = (7.0 * long * RATE) as usize;
        for (index, (ratio, loud, share)) in TONE.into_iter().enumerate() {
            let high = pitch * ratio;
            if high > 9_000.0 {
                continue;
            }
            let loud =
                loud * if index == 0 { 1.0 } else { glass * (1.0 + 0.2 * self.chance.next()) };
            // The parts lie a little apart, which makes one small thing sound wide.
            let ear = ears([0.0, -0.4, 0.4, -0.5, 0.5][index]).map(|ear| ear * level * loud);
            let (step, long) = (high / RATE, long * share);
            let mut phase = 0.0f32;
            for i in 0..(count as f32 * share) as usize {
                let t = i as f32 / RATE;
                phase = (phase + step).fract();
                let rise = 0.5 - 0.5 * (PI * (t / 0.0016).min(1.0)).cos();
                let value = sine(phase) * rise * (-t / long).exp();
                self.add(start, i, [value * ear[0], value * ear[1]]);
            }
        }
    }
}

/// Warm short tones, each with the small key that brings it. The notes are A, B, C sharp, E and
/// F sharp, which go together in any order.
pub(crate) fn tone(s: &mut Synth, sound: Sound) {
    match sound {
        Sound::Move => {
            // Short enough for twelve in a second.
            s.strike(0.0, CAP, FIRM, 0.2);
            s.ping(0.0, 21.0, 0.018, 0.15, 1.1);
        }
        Sound::Select => {
            // Down on the beat, and up a fifth while it rings.
            s.strike(0.0, CAP, FIRM, 0.46);
            s.strike(0.0, DECK, SOFT, 0.24);
            s.ping(0.0, 21.0, 0.045, 0.3, 0.9);
            s.ping(0.05, 28.0, 0.075, 0.15, 0.7);
        }
        Sound::Back => {
            // The same key, softer, and down a fourth.
            s.strike(0.0, SHELL, FIRM, 0.36);
            s.ping(0.0, 21.0, 0.032, 0.24, 0.6);
            s.ping(0.05, 16.0, 0.06, 0.16, 1.0);
        }
        Sound::Type => {
            s.strike(0.0, CAP, FIRM, 0.3);
            s.ping(0.0, 25.0, 0.01, 0.06, 0.8);
        }
        Sound::Key => {
            s.strike(0.0, CAP, FIRM, 0.42);
            s.strike(0.0, SHELL, SOFT, 0.16);
            s.ping(0.0, 18.0, 0.034, 0.24, 0.9);
        }
        Sound::Row => {
            s.strike(0.0, CAP, SOFT, 0.44);
            s.ping(0.0, 16.0, 0.03, 0.24, 0.9);
            s.ping(0.05, 18.0, 0.045, 0.11, 0.7);
        }
        Sound::Toggle => {
            s.strike(0.0, CAP, HARD, 0.4);
            s.ping(0.0, 25.0, 0.036, 0.2, 0.7);
        }
        Sound::On => {
            // Over its ridge, and it stands higher than before.
            s.strike(0.0, CAP, FIRM, 0.16);
            s.ping(0.0, 21.0, 0.018, 0.09, 0.7);
            s.strike(0.05, CAP, HARD, 0.5);
            s.ping(0.05, 25.0, 0.06, 0.25, 0.8);
        }
        Sound::Off => {
            s.strike(0.0, CAP, FIRM, 0.5);
            s.ping(0.0, 21.0, 0.022, 0.22, 0.8);
            s.strike(0.05, SHELL, SOFT, 0.14);
            s.ping(0.05, 16.0, 0.045, 0.12, 0.7);
        }
        Sound::Edge => {
            // Felt on wood: it says no without a buzz.
            s.strike(0.0, DECK, SOFT, 0.8);
            s.strike(0.0, SHELL, SOFT, 0.34);
            s.strike(0.07, DECK, RUBBER, 0.3);
        }
        Sound::Slide => {
            s.strike(0.0, CAP, FIRM, 0.3);
            s.ping(0.0, 18.0, 0.024, 0.18, 0.9);
            s.rub(0.004, 0.13, 0.11, 0.24, 0.25);
        }
        Sound::Open => {
            s.strike(0.0, CAP, FIRM, 0.44);
            s.rub(0.0, 0.16, 0.1, 0.26, 0.3);
            s.ping(0.0, 16.0, 0.05, 0.28, 0.8);
            s.ping(0.05, 23.0, 0.09, 0.15, 0.7);
        }
        Sound::Bubble => {
            // A drop, and the ring it leaves on the water.
            s.drop(0.0, (520.0, 900.0), 0.055, 0.4);
            s.strike(0.0, CAP, FIRM, 0.22);
            s.ping(0.055, 25.0, 0.06, 0.13, 0.5);
        }
        Sound::Game => {
            // Something with weight is picked up, and it opens above.
            s.strike(0.0, SHELL, FIRM, 0.62);
            s.strike(0.0, DECK, FIRM, 0.4);
            s.strike(0.0, CAP, HARD, 0.4);
            s.ping(0.0, 9.0, 0.07, 0.24, 1.0);
            s.ping(0.06, 21.0, 0.09, 0.14, 0.7);
            s.ping(0.06, 16.0, 0.09, 0.1, 0.5);
        }
        Sound::CaseOpen => {
            // The lid gives way, and light falls out.
            s.rub(0.0, 0.2, 0.14, 0.28, 0.2);
            s.strike(0.03, CAP, HARD, 0.55);
            s.strike(0.03, SHELL, FIRM, 0.4);
            for (i, note) in [9.0, 16.0, 21.0, 25.0].into_iter().enumerate() {
                let i = i as f32;
                s.ping(0.03 + 0.045 * i, note, 0.11 + 0.02 * i, 0.17 - 0.02 * i, 0.7);
            }
        }
        Sound::CaseClose => {
            for (i, note) in [21.0, 16.0, 9.0].into_iter().enumerate() {
                s.ping(0.04 * i as f32, note, 0.06, 0.11, 0.6);
            }
            s.strike(0.0, CAP, SOFT, 0.14);
            s.rub(0.0, 0.118, 0.12, 0.24, 0.7);
            s.strike(0.12, SHELL, FIRM, 0.9);
            s.strike(0.12, DECK, FIRM, 0.5);
            s.strike(0.12, CAP, FIRM, 0.4);
        }
        Sound::Favorite => {
            // It is touched, it is yours, and it sparkles.
            s.strike(0.0, CAP, FIRM, 0.12);
            s.ping(0.0, 21.0, 0.05, 0.1, 0.6);
            s.strike(0.06, CAP, HARD, 0.44);
            s.ping(0.06, 25.0, 0.16, 0.24, 0.8);
            s.ping(0.12, 28.0, 0.18, 0.13, 0.6);
            s.ping(0.18, 33.0, 0.2, 0.08, 0.4);
        }
        Sound::Charge => {
            // The plug goes in, and a warm chord fills up.
            s.strike(0.0, SHELL, FIRM, 0.5);
            s.strike(0.0, CAP, HARD, 0.42);
            s.strike(0.004, STEEL, FIRM, 0.2);
            for (i, note) in [4.0, 9.0, 13.0, 16.0, 21.0].into_iter().enumerate() {
                let i = i as f32;
                s.ping(0.07 + 0.095 * i, note, 0.16 + 0.03 * i, 0.3, 0.8);
            }
        }
        Sound::Welcome => {
            // Four steps up to an open door.
            let soft =
                Stroke { wait: 0.0, hold: 0.95, force: 0.35, level: 0.15, place: 0.0, note: 0.0 };
            let low = Stroke { note: -15.0 + s.tuning, ..soft };
            s.note(0.05, Note::low(low));
            for (note, place) in [(-3.0, -0.6), (4.0, 0.6), (13.0, 0.0)] {
                let pad = Stroke { note: note + s.tuning, level: 0.05, place, ..soft };
                let pad = Note::pad(pad, &mut s.chance);
                s.note(0.05, pad);
            }
            for (at, note, long, level) in [
                (0.05, 4.0, 0.2, 0.11),
                (0.2, 9.0, 0.24, 0.16),
                (0.35, 16.0, 0.3, 0.12),
                (0.5, 21.0, 0.42, 0.24),
                (0.5, 13.0, 0.42, 0.13),
                (0.56, 28.0, 0.34, 0.07),
            ] {
                s.ping(at, note, long, level, 0.8);
            }
            s.strike(0.05, CAP, SOFT, 0.1);
            s.strike(0.2, CAP, FIRM, 0.24);
            s.strike(0.5, CAP, FIRM, 0.4);
        }
        // Games themselves are always plastic.
        _ => plastic(s, sound),
    }
}

/// Everything about a game that goes in or comes out, and all the others for those who want clicks.
pub(crate) fn plastic(s: &mut Synth, sound: Sound) {
    match sound {
        Sound::Move | Sound::Type => s.strike(0.0, CAP, FIRM, 0.5),
        Sound::Select => {
            s.strike(0.0, CAP, HARD, 0.7);
            s.strike(0.0, SHELL, FIRM, 0.4);
            s.strike(0.058, CAP, FIRM, 0.2);
        }
        Sound::Back => {
            s.strike(0.0, SHELL, SOFT, 0.8);
            s.strike(0.058, CAP, SOFT, 0.22);
        }
        Sound::Slot => {
            // Into the rails, past two springs, and home.
            s.strike(0.0, SHELL, SOFT, 0.1);
            s.rub(0.004, 0.235, 0.42, 0.3, 0.6);
            s.strike(0.092, CAP, FIRM, 0.18);
            s.strike(0.168, CAP, FIRM, 0.24);
            s.strike(0.168, STEEL, FIRM, 0.05);
            s.home(0.24);
        }
        Sound::Insert => {
            s.rub(0.0, 0.108, 0.42, 0.3, 0.6);
            s.strike(0.04, CAP, FIRM, 0.22);
            s.home(0.11);
        }
        Sound::Snap => {
            // Pressed in against a spring until it holds, and it comes back a hair.
            s.rub(0.0, 0.05, 0.3, 0.4, 0.7);
            s.strike(0.05, CAP, HARD, 0.9);
            s.strike(0.05, SHELL, FIRM, 0.5);
            s.strike(0.052, STEEL, HARD, 0.3);
            s.strike(0.13, CAP, FIRM, 0.34);
        }
        Sound::Seat => {
            // It touches, and is pressed over the balls of the spindle.
            s.strike(0.0, DISC, SOFT, 0.2);
            s.strike(0.06, CAP, HARD, 0.9);
            s.strike(0.06, DECK, FIRM, 0.32);
            s.strike(0.061, DISC, FIRM, 0.28);
        }
        Sound::Tray => {
            s.strike(0.0, CAP, SOFT, 0.1);
            s.rub(0.01, 0.31, 0.13, 0.22, 0.35);
            s.strike(0.32, DECK, FIRM, 0.7);
            s.strike(0.32, SHELL, FIRM, 0.8);
            s.strike(0.327, CAP, FIRM, 0.35);
        }
        Sound::Settle => {
            s.strike(0.0, DECK, RUBBER, 0.8);
            s.strike(0.0, SHELL, SOFT, 0.35);
            s.strike(0.052, DECK, RUBBER, 0.2);
        }
        Sound::Latch => {
            // The catch lets go, and the lid stops softly.
            s.strike(0.0, CAP, HARD, 0.6);
            s.strike(0.0, STEEL, FIRM, 0.34);
            s.rub(0.012, 0.11, 0.12, 0.3, 0.3);
            s.strike(0.12, SHELL, SOFT, 0.2);
        }
        Sound::Shut => {
            s.rub(0.0, 0.058, 0.15, 0.26, 0.6);
            s.strike(0.06, SHELL, FIRM, 0.8);
            s.strike(0.06, DECK, SOFT, 0.7);
            s.strike(0.06, CAP, FIRM, 0.4);
            s.strike(0.067, STEEL, FIRM, 0.2);
        }
        Sound::PowerOn => {
            // A slide switch: over its ridge, and home.
            s.strike(0.0, CAP, SOFT, 0.12);
            s.rub(0.002, 0.04, 0.17, 0.4, 0.6);
            s.strike(0.045, CAP, HARD, 0.8);
            s.strike(0.045, SHELL, FIRM, 0.55);
        }
        Sound::Eject => {
            // The springs let go, and it rises out of the rails.
            s.strike(0.0, SHELL, HARD, 0.9);
            s.strike(0.0, DECK, FIRM, 0.45);
            s.strike(0.0, CAP, HARD, 0.6);
            s.strike(0.003, STEEL, FIRM, 0.36);
            s.rub(0.012, 0.13, 0.36, 0.3, 0.25);
            s.strike(0.13, SHELL, SOFT, 0.3);
            s.strike(0.13, CAP, FIRM, 0.12);
        }
        Sound::Floppy => {
            s.strike(0.0, SHELL, FIRM, 0.9);
            s.strike(0.0, DECK, FIRM, 0.4);
            s.strike(0.0, CAP, HARD, 0.5);
            s.strike(0.006, STEEL, FIRM, 0.24);
            for at in HEAD {
                s.strike(at, DECK, FIRM, 0.18);
                s.strike(at, CAP, FIRM, 0.3);
            }
        }
        Sound::Key => {
            s.strike(0.0, CAP, FIRM, 0.8);
            s.strike(0.0, SHELL, FIRM, 0.25);
        }
        Sound::Row => {
            s.strike(0.0, SHELL, FIRM, 0.6);
            s.strike(0.0, CAP, SOFT, 0.3);
        }
        Sound::Toggle => {
            s.strike(0.0, CAP, HARD, 0.8);
            s.strike(0.002, STEEL, FIRM, 0.12);
        }
        Sound::On => {
            s.strike(0.0, CAP, FIRM, 0.24);
            s.strike(0.05, CAP, HARD, 0.8);
            s.strike(0.05, SHELL, FIRM, 0.4);
        }
        Sound::Off => {
            s.strike(0.0, CAP, HARD, 0.8);
            s.strike(0.05, SHELL, SOFT, 0.3);
        }
        Sound::Edge => {
            s.strike(0.0, DECK, SOFT, 0.7);
            s.strike(0.0, SHELL, SOFT, 0.5);
        }
        Sound::Open | Sound::Welcome => {
            s.strike(0.0, CAP, HARD, 0.7);
            s.strike(0.0, SHELL, FIRM, 0.3);
            s.rub(0.004, 0.12, 0.2, 0.32, 0.3);
        }
        Sound::Slide => {
            s.strike(0.0, CAP, FIRM, 0.5);
            s.rub(0.004, 0.11, 0.26, 0.36, 0.3);
        }
        Sound::Bubble => {
            s.strike(0.0, CAP, SOFT, 0.7);
            s.strike(0.0, SHELL, FIRM, 0.3);
        }
        Sound::Game => {
            s.strike(0.0, SHELL, FIRM, 0.9);
            s.strike(0.0, DECK, FIRM, 0.5);
            s.strike(0.0, CAP, HARD, 0.5);
        }
        Sound::CaseOpen => {
            s.strike(0.0, CAP, HARD, 0.7);
            s.strike(0.0, STEEL, FIRM, 0.3);
            s.rub(0.02, 0.215, 0.2, 0.28, 0.4);
            s.strike(0.24, SHELL, FIRM, 0.4);
        }
        Sound::CaseClose => {
            s.rub(0.0, 0.088, 0.2, 0.28, 0.7);
            s.strike(0.09, SHELL, FIRM, 0.9);
            s.strike(0.09, DECK, FIRM, 0.5);
            s.strike(0.097, STEEL, FIRM, 0.22);
        }
        Sound::Favorite => {
            s.strike(0.0, CAP, FIRM, 0.24);
            s.strike(0.06, CAP, HARD, 0.8);
            s.strike(0.061, STEEL, FIRM, 0.3);
        }
        Sound::Charge => {
            s.strike(0.0, SHELL, FIRM, 0.9);
            s.strike(0.0, CAP, HARD, 0.6);
            s.strike(0.009, STEEL, FIRM, 0.3);
            // Two small lights come on.
            s.strike(0.06, CAP, FIRM, 0.1);
            s.strike(0.16, CAP, FIRM, 0.14);
        }
    }
}

impl Synth {
    /// A cartridge reaches the end of its rails: the shell, the weight of the console under it, and
    /// the contacts that close around it.
    fn home(&mut self, at: f32) {
        self.strike(at, SHELL, FIRM, 1.0);
        self.strike(at, DECK, FIRM, 0.7);
        self.strike(at, CAP, HARD, 0.75);
        self.strike(at + 0.011, STEEL, FIRM, 0.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{Manner, TAKES, render};
    use crate::haptics::Feel;

    /// How loud each thousandth of a second is, without the rumble that nobody hears as a click.
    fn loudness(samples: &[f32]) -> Vec<f32> {
        let mut low = 0.0f32;
        let sharp = samples.chunks_exact(2).map(|pair| {
            let both = 0.5 * (pair[0] + pair[1]);
            low += (both - low) * 0.026;
            (both - low).abs()
        });
        let sharp: Vec<f32> = sharp.collect();
        sharp.chunks(48).map(|part| part.iter().fold(0.0, |most, v| v.max(most))).collect()
    }

    #[test]
    fn what_is_heard_and_what_is_felt_fall_together() {
        let both = |sound| [(sound, false), (sound, true)];
        for (sound, clicks) in Sound::ALL.into_iter().flat_map(both) {
            let feel = Feel::new(sound, clicks);
            for take in 0..TAKES {
                let heard = loudness(&render(sound, Manner { clicks, take, tuning: 0 }));
                let most = |from: usize, to: usize| {
                    heard[from..to.min(heard.len())].iter().fold(0.0f32, |most, v| v.max(most))
                };
                for beat in &feel.0 {
                    let at = beat.at as usize;
                    let before = most(at.saturating_sub(8), at.saturating_sub(1));
                    let name = format!("{sound:?} {clicks} {take} at {at}");
                    assert!(most(at, at + 5) > 1.6 * before, "{name} has nothing to hear");
                }
                // The hardest beat is the loudest moment.
                let hard = |beat: &&crate::haptics::Beat| (beat.force * 100.0) as u32;
                let at = feel.0.iter().max_by_key(hard).unwrap().at as usize;
                let loud = heard.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
                assert!((at..at + 7).contains(&loud), "{sound:?} {clicks} {take}: {loud} not {at}");
            }
        }
    }

    #[test]
    fn the_three_that_repeat_most_are_quick() {
        let long = |sound| render(sound, Manner::default()).len() as f32 / 2.0 / RATE;
        assert!(long(Sound::Move) < 0.26);
        assert!(long(Sound::Select) < 0.55 && long(Sound::Back) < 0.55);
    }
}

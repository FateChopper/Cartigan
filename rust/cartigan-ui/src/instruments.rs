//! The instruments that play the music and the chimes. Everything is computed, nothing recorded.

use std::f32::consts::{FRAC_PI_4, TAU};

use crate::audio::SAMPLE_RATE;

const RATE: f32 = SAMPLE_RATE as f32;

/// Left and right.
pub type Frame = [f32; 2];

/// The same numbers every time, so a track sounds the same wherever it starts.
pub struct Chance(u32);

impl Chance {
    pub fn new(seed: u32) -> Self {
        // Seeds next to each other must not give numbers next to each other.
        Self((seed.wrapping_add(1).wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995) | 1)
    }

    /// From -1 to 1.
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// A note, in semitones from middle C, as a frequency.
pub fn hertz(note: f32) -> f32 {
    261.625_58 * 2f32.powf(note / 12.0)
}

/// How loud each ear hears something at a place from -1 to 1.
pub fn ears(place: f32) -> Frame {
    let (right, left) = ((place + 1.0) * FRAC_PI_4).sin_cos();
    [left, right]
}

/// Things that ring after a stroke: strings, bars of wood or metal, glass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Body {
    /// A piano with felt between the hammers and the strings.
    Piano,
    /// An electric piano.
    Tines,
    Marimba,
    Kalimba,
    Harp,
    Glass,
    /// A vibraphone with soft mallets.
    Bars,
    /// Small steel plates under felt hammers.
    Celesta,
}

struct Timbre {
    /// Pitch, loudness and length of each part of the sound, as shares of the first one.
    parts: &'static [(f32, f32, f32)],
    /// Seconds until a middle C has almost gone.
    ring: f32,
    /// Seconds until it is at its loudest.
    attack: f32,
    /// How deep and how fast the loudness sways.
    sway: (f32, f32),
}

impl Body {
    fn timbre(self) -> Timbre {
        let (parts, ring, attack, sway): (&[_], _, _, _) = match self {
            Self::Piano => (
                &[
                    (1.0, 1.0, 1.0),
                    (2.002, 0.42, 0.7),
                    (3.008, 0.2, 0.5),
                    (4.02, 0.12, 0.36),
                    (5.04, 0.06, 0.25),
                    (6.07, 0.035, 0.2),
                ],
                2.6,
                0.004,
                (0.0, 0.0),
            ),
            Self::Tines => (
                &[
                    (1.0, 1.0, 1.0),
                    (2.0, 0.28, 0.5),
                    (3.0, 0.1, 0.3),
                    (4.0, 0.05, 0.22),
                    (7.1, 0.075, 0.07),
                ],
                2.4,
                0.003,
                (0.16, 4.6),
            ),
            Self::Marimba => {
                (&[(1.0, 1.0, 1.0), (3.93, 0.26, 0.2), (9.2, 0.07, 0.08)], 0.95, 0.0015, (0.0, 0.0))
            }
            Self::Kalimba => (
                &[(1.0, 1.0, 1.0), (2.01, 0.16, 0.5), (5.42, 0.15, 0.16), (8.9, 0.04, 0.08)],
                1.5,
                0.0015,
                (0.0, 0.0),
            ),
            Self::Harp => (
                &[
                    (1.0, 1.0, 1.0),
                    (2.0, 0.46, 0.62),
                    (3.0, 0.27, 0.42),
                    (4.0, 0.12, 0.3),
                    (5.0, 0.08, 0.22),
                ],
                1.9,
                0.002,
                (0.0, 0.0),
            ),
            Self::Glass => (
                &[(1.0, 1.0, 1.0), (2.003, 0.22, 0.7), (2.76, 0.13, 0.4), (5.4, 0.07, 0.2)],
                3.0,
                0.003,
                (0.0, 0.0),
            ),
            Self::Bars => (
                &[
                    (1.0, 1.0, 1.0),
                    (2.0, 0.07, 0.6),
                    (4.0, 0.28, 0.34),
                    (9.96, 0.1, 0.07),
                    (5.4, 0.05, 0.05),
                ],
                3.4,
                0.0012,
                (0.24, 5.4),
            ),
            Self::Celesta => (
                &[(1.0, 1.0, 1.0), (2.0, 0.1, 0.5), (3.99, 0.3, 0.3), (6.7, 0.1, 0.1)],
                2.1,
                0.001,
                (0.0, 0.0),
            ),
        };
        Timbre { parts, ring, attack, sway }
    }
}

const MOST: usize = 6;
/// Nothing rings above this. It would only be shrill.
const HIGHEST: f32 = 7_000.0;

/// A stroke on a [`Body`]. Each part of it is a pointer that turns and shrinks, once for each ear.
struct Ring {
    turn: [[f32; 4]; MOST],
    /// How far each pointer turns, a hair more for one ear than for the other.
    step: [[f32; 4]; MOST],
    count: usize,
    sway: (f32, f32, f32),
}

impl Ring {
    fn new(timbre: &Timbre, note: f32, force: f32, phase: f32) -> Self {
        let pitch = hertz(note);
        // Short strings ring shorter than long ones.
        let ring = timbre.ring * (261.6 / pitch).powf(0.45);
        let mut own = Self {
            turn: [[0.0; 4]; MOST],
            step: [[0.0; 4]; MOST],
            count: 0,
            sway: (0.0, 0.0, 0.0),
        };
        for &(ratio, level, long) in timbre.parts {
            let high = pitch * ratio;
            if high > HIGHEST {
                continue;
            }
            // A harder stroke is brighter, and every stroke is duller further up.
            let bright = if ratio > 1.0 { 0.45 + 0.85 * force } else { 1.0 };
            let level = level * bright / (1.0 + (high / 3_600.0).powi(2));
            let left = 0.001f32.powf(1.0 / (ring * long * RATE));
            let ear = |bend: f32| {
                let (sin, cos) = (high * bend / RATE * TAU).sin_cos();
                (cos * left, sin * left)
            };
            let ((a, b), (c, d)) = (ear(0.9996), ear(1.0004));
            own.turn[own.count] = [level, 0.0, level, 0.0];
            own.step[own.count] = [a, b, c, d];
            own.count += 1;
        }
        own.sway = (timbre.sway.0, timbre.sway.1 / RATE, phase);
        own
    }

    /// Forgets the parts that nobody hears any more. The high ones are gone long before the note.
    fn rest(&mut self) {
        let quiet = |turn: &[f32; 4]| turn.iter().all(|v| v.abs() < 1e-4);
        while self.count > 0 && quiet(&self.turn[self.count - 1]) {
            self.count -= 1;
        }
    }

    fn next(&mut self) -> Frame {
        let mut out = [0.0; 2];
        for (turn, step) in self.turn[..self.count].iter_mut().zip(&self.step) {
            let [a, b, c, d] = *turn;
            *turn = [
                a * step[0] - b * step[1],
                a * step[1] + b * step[0],
                c * step[2] - d * step[3],
                c * step[3] + d * step[2],
            ];
            out[0] += turn[1];
            out[1] += turn[3];
        }
        let (deep, fast, at) = &mut self.sway;
        if *deep > 0.0 {
            *at = (*at + *fast).fract();
            let sway = sine(*at) * *deep;
            out = [out[0] * (1.0 + sway), out[1] * (1.0 - sway)];
        }
        out
    }
}

/// A sine wave for a phase from 0 to 1. Good to a hundred-thousandth, and much faster than exact.
pub fn sine(phase: f32) -> f32 {
    let x = phase - 0.5;
    let x = if x > 0.25 {
        0.5 - x
    } else if x < -0.25 {
        -0.5 - x
    } else {
        x
    };
    let y = x * x;
    -x * (std::f32::consts::TAU + y * (-41.341_68 + y * (81.602_2 + y * (-76.574_9 + y * 39.71))))
}

/// A saw wave without the corners that would alias.
fn saw(phase: f32, step: f32) -> f32 {
    let plain = 2.0 * phase - 1.0;
    if phase < step {
        let t = phase / step;
        plain - (t + t - t * t - 1.0)
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        plain - (t * t + t + t + 1.0)
    } else {
        plain
    }
}

/// Strings far away: soft saw waves, a little apart, behind a filter that opens and closes.
struct Pad {
    phase: [f32; 4],
    step: [f32; 4],
    low: [[f32; 2]; 2],
    open: f32,
    drift: f32,
}

impl Pad {
    fn next(&mut self) -> Frame {
        let mut wave = [0.0; 4];
        for ((wave, phase), step) in wave.iter_mut().zip(&mut self.phase).zip(&self.step) {
            *phase = (*phase + step).fract();
            *wave = saw(*phase, *step);
        }
        self.drift = (self.drift + 0.11 / RATE).fract();
        let open = self.open * (1.0 + 0.35 * sine(self.drift));
        let both = [wave[0] + 0.7 * wave[1], wave[2] + 0.7 * wave[3]];
        let mut out = [0.0; 2];
        for ((out, low), wave) in out.iter_mut().zip(&mut self.low).zip(both) {
            low[0] += (wave - low[0]) * open;
            low[1] += (low[0] - low[1]) * open;
            *out = low[1] * 0.6;
        }
        out
    }
}

/// A round bass. Its overtones carry the note on speakers that are too small for the note itself.
struct Low {
    phase: f32,
    step: f32,
    bite: f32,
    dull: f32,
}

impl Low {
    fn next(&mut self) -> Frame {
        self.phase = (self.phase + self.step).fract();
        let wave = sine(self.phase)
            + self.bite
                * (0.8 * sine((2.0 * self.phase).fract())
                    + 0.55 * sine((3.0 * self.phase).fract()));
        self.bite = 0.3 + (self.bite - 0.3) * 0.999_85;
        let wave = 1.5 * wave;
        // Bends the peaks, like a warm amplifier.
        let bent = wave / (1.0 + wave * wave * 0.35).sqrt();
        self.dull += (bent - self.dull) * 0.16;
        [self.dull * 0.62; 2]
    }
}

/// A wooden flute, with breath, and a vibrato that comes in late.
struct Flute {
    phase: f32,
    step: f32,
    sway: f32,
    age: f32,
    breath: Chance,
    /// The second, third and fifth part of its sound.
    parts: [f32; 3],
    /// How bright the breath is, and what is left of it so far.
    open: f32,
    air: [f32; 2],
}

impl Flute {
    fn next(&mut self) -> Frame {
        self.age += 1.0 / RATE;
        self.sway = (self.sway + 5.1 / RATE).fract();
        let late = ((self.age - 0.22) * 2.5).clamp(0.0, 1.0);
        let sway = sine(self.sway) * late;
        // It starts a little flat, as a real one does.
        let bend = 1.0 + 0.0036 * sway - 0.012 * (-self.age * 38.0).exp();
        self.phase = (self.phase + self.step * bend).fract();
        let [two, three, five] = self.parts;
        let mut wave = sine(self.phase)
            + two * sine((2.0 * self.phase).fract())
            + three * sine((3.0 * self.phase).fract());
        if five > 0.0 {
            wave += five * sine((5.0 * self.phase).fract());
        }
        self.air[0] += (self.breath.next() - self.air[0]) * self.open;
        self.air[1] += (self.air[0] - self.air[1]) * 0.09;
        let breath = (self.air[0] - self.air[1]) * (0.045 + 0.15 * (-self.age * 22.0).exp());
        [(wave * (1.0 + 0.12 * sway) + breath) * 0.8; 2]
    }
}

/// A string that is pulled and let go. What it does travels around a loop and loses a little of its
/// brightness each time, as on a real one.
struct Pluck {
    held: Vec<f32>,
    at: usize,
    /// What makes up for the part of a sample that the loop can't be long.
    bend: f32,
    past: Frame,
    /// How dull the string is, and what is left after each round.
    dull: f32,
    last: f32,
    keep: f32,
    /// The wood around it: turn, loss, share and the last two moments of each of its tones.
    wood: [[f32; 5]; 2],
}

impl Pluck {
    /// `thick` is 0 for nylon and 1 for the string of an upright bass.
    fn new(note: f32, force: f32, thick: f32, chance: &mut Chance) -> Self {
        let pitch = hertz(note);
        let dull = 0.16 + 0.2 * thick;
        // The filter takes `dull` of a sample.
        let round = RATE / pitch - dull;
        let long = (round - 0.4).floor().max(8.0);
        let rest = round - long;
        let seconds = (2.6 - 0.9 * thick) * (196.0 / pitch).powf(0.4).min(1.5);
        // The finger: a short push, brighter when it is harder, a seventh along the string.
        let count = long as usize;
        let open = (0.05 + 0.11 * force) * (1.0 - 0.55 * thick);
        let (mut low, mut held) = ([0.0f32; 2], Vec::with_capacity(count));
        for _ in 0..count {
            low[0] += (chance.next() - low[0]) * open;
            low[1] += (low[0] - low[1]) * (open + 0.4);
            held.push(low[1]);
        }
        let place = ((0.13 + 0.1 * thick) * long) as usize;
        let mut held: Vec<f32> =
            (0..count).map(|i| held[i] - 0.9 * held[(i + count - place) % count]).collect();
        // The bulge of a string that is drawn aside, so every note has a body.
        let round = (0..count).map(|i| {
            let part = |n: f32| sine((n * i as f32 / long).fract());
            0.5 * part(1.0) + 0.2 * part(2.0) + 0.09 * part(3.0)
        });
        let size = (held.iter().map(|v| v * v).sum::<f32>() / long).sqrt().max(1e-6);
        held.iter_mut().zip(round).for_each(|(v, bulge)| *v = 0.25 * *v / size + bulge);
        let mean = held.iter().sum::<f32>() / long;
        held.iter_mut().for_each(|v| *v -= mean);
        let wood = [(108.0, 0.9958), (217.0, 0.9945)].map(|(pitch, left): (f32, f32)| {
            let (sin, cos) = (pitch / RATE * TAU).sin_cos();
            // As loud as the string itself where it rings most, times a share.
            let share = 0.5 * (1.0 - 0.6 * thick);
            [2.0 * left * cos, -left * left, share * 2.0 * (1.0 - left) * sin, 0.0, 0.0]
        });
        Self {
            held,
            at: 0,
            bend: (1.0 - rest) / (1.0 + rest),
            past: [0.0; 2],
            dull,
            last: 0.0,
            keep: 0.001f32.powf(1.0 / (pitch * seconds)),
            wood,
        }
    }

    fn next(&mut self) -> Frame {
        let out = self.held[self.at];
        let soft = out + (self.last - out) * self.dull;
        self.last = out;
        let bent = self.bend * (soft - self.past[1]) + self.past[0];
        self.past = [soft, bent];
        self.held[self.at] = bent * self.keep;
        self.at += 1;
        if self.at == self.held.len() {
            self.at = 0;
        }
        let mut whole = out;
        for [one, two, share, last, before] in &mut self.wood {
            let now = *one * *last + *two * *before + *share * out;
            (*before, *last) = (*last, now);
            whole += now;
        }
        [0.5 * whole; 2]
    }
}

enum Source {
    Ring(Ring),
    Pad(Pad),
    Low(Low),
    Flute(Flute),
    Pluck(Pluck),
}

/// One note of one instrument.
pub struct Note {
    source: Source,
    /// Samples until it starts.
    wait: u32,
    age: u32,
    /// Samples until it is let go.
    hold: u32,
    /// How much louder each sample gets at the start, and what is left of each at the end.
    rise: f32,
    fall: f32,
    /// A plucked bass dies away while it is held.
    fade: f32,
    level: f32,
    gain: Frame,
    /// How much goes into the room, and into the echo.
    pub send: [f32; 2],
}

/// When, how long and how loud.
#[derive(Clone, Copy)]
pub struct Stroke {
    pub note: f32,
    /// Seconds until it starts.
    pub wait: f32,
    /// Seconds until it is let go.
    pub hold: f32,
    pub level: f32,
    /// How hard, from 0 to 1. A harder stroke is brighter.
    pub force: f32,
    /// From -1 on the left to 1 on the right.
    pub place: f32,
}

impl Note {
    fn new(source: Source, stroke: Stroke, rise: f32, fall: f32) -> Self {
        let [left, right] = ears(stroke.place);
        Self {
            source,
            wait: (stroke.wait.max(0.0) * RATE) as u32,
            age: 0,
            hold: (stroke.hold.max(rise) * RATE) as u32,
            rise: 1.0 / (rise * RATE).max(1.0),
            fall: 0.001f32.powf(1.0 / (fall * RATE)),
            fade: 1.0,
            level: 0.0,
            gain: [left * stroke.level, right * stroke.level],
            send: [0.0; 2],
        }
    }

    pub fn ring(body: Body, stroke: Stroke) -> Self {
        let timbre = body.timbre();
        let ring =
            Ring::new(&timbre, stroke.note, stroke.force, (stroke.note * 0.37).rem_euclid(1.0));
        let mut note = Self::new(Source::Ring(ring), stroke, timbre.attack, 0.45);
        // Once it has died away there is nothing left to let go.
        let long = 1.1 * timbre.ring * (261.6 / hertz(stroke.note)).powf(0.45);
        note.hold = note.hold.min((long * RATE) as u32);
        note
    }

    pub fn pad(stroke: Stroke, chance: &mut Chance) -> Self {
        let step = hertz(stroke.note) / RATE;
        let source = Pad {
            phase: std::array::from_fn(|_| chance.next() * 0.5 + 0.5).map(|p: f32| p.fract()),
            step: [0.9975, 1.0031, 1.0024, 0.9966].map(|bend| step * bend),
            low: [[0.0; 2]; 2],
            open: 0.05 + 0.09 * stroke.force,
            drift: (chance.next() * 0.5 + 0.5).fract(),
        };
        Self::new(Source::Pad(source), stroke, 0.55, 1.5)
    }

    pub fn low(stroke: Stroke) -> Self {
        let step = hertz(stroke.note) / RATE;
        let source = Low { phase: 0.0, step, bite: 0.5 + 0.7 * stroke.force, dull: 0.0 };
        let fade = 0.001f32.powf(1.0 / (3.4 * RATE));
        Self { fade, ..Self::new(Source::Low(source), stroke, 0.006, 0.13) }
    }

    pub fn flute(stroke: Stroke, chance: &mut Chance) -> Self {
        let source = Flute {
            phase: 0.0,
            step: hertz(stroke.note) / RATE,
            sway: 0.0,
            age: 0.0,
            breath: Chance::new((chance.next() * 1e6) as i32 as u32),
            parts: [0.2, 0.09, 0.0],
            open: 0.22,
            air: [0.0; 2],
        };
        Self::new(Source::Flute(source), stroke, 0.045, 0.22)
    }

    /// A flute of today: quicker, with more air around the note.
    pub fn airy(stroke: Stroke, chance: &mut Chance) -> Self {
        let mut note = Self::flute(stroke, chance);
        if let Source::Flute(flute) = &mut note.source {
            flute.open = 0.62;
        }
        note.rise = 1.0 / (0.028 * RATE);
        note.fall = 0.001f32.powf(1.0 / (0.15 * RATE));
        note
    }

    /// A soft clarinet, which has mostly every other part of a sound.
    pub fn reed(stroke: Stroke, chance: &mut Chance) -> Self {
        let mut note = Self::airy(stroke, chance);
        if let Source::Flute(flute) = &mut note.source {
            flute.parts = [0.04, 0.22, 0.07];
            flute.open = 0.3;
        }
        note.rise = 1.0 / (0.04 * RATE);
        note
    }

    /// A string that is pulled with a finger. `thick` is 0 for a guitar and 1 for a bass.
    pub fn string(stroke: Stroke, thick: f32, chance: &mut Chance) -> Self {
        let source = Pluck::new(stroke.note, stroke.force, thick, chance);
        Self::new(Source::Pluck(source), stroke, 0.0015, 0.16)
    }

    /// Writes the next samples over `out`. Returns whether anything still comes after them.
    pub fn fill(&mut self, out: &mut [Frame]) -> bool {
        let quiet = out.len().min(self.wait as usize);
        self.wait -= quiet as u32;
        out[..quiet].fill([0.0; 2]);
        let out = &mut out[quiet..];
        match &mut self.source {
            Source::Ring(ring) => {
                ring.rest();
                out.fill_with(|| ring.next());
            }
            Source::Pad(pad) => out.fill_with(|| pad.next()),
            Source::Low(low) => out.fill_with(|| low.next()),
            Source::Flute(flute) => out.fill_with(|| flute.next()),
            Source::Pluck(pluck) => out.fill_with(|| pluck.next()),
        }
        for frame in out {
            self.level = if self.age >= self.hold {
                self.level * self.fall
            } else if self.age as f32 * self.rise < 1.0 {
                self.age as f32 * self.rise
            } else {
                self.level * self.fade
            };
            self.age += 1;
            *frame = [frame[0] * self.gain[0] * self.level, frame[1] * self.gain[1] * self.level];
        }
        let rings = !matches!(&self.source, Source::Ring(ring) if ring.count == 0);
        rings && (self.age <= self.hold || self.level > 0.001)
    }
}

/// Pitch, seconds until a third is left, and loudness of each tone of a drum.
type Rings = &'static [(f32, f32, f32)];
/// The noise of a stroke: how bright, how long and how loud.
type Stir = (f32, f32, f32);

/// The drums, which are only a few short sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drum {
    Snap,
    Shaker,
    /// A cymbal that swells and fades, for the start of a part.
    Wash,
    /// Beads around a drum of wood, a little rougher than the shaker.
    Cabasa,
    /// A stick that lies on the drum and knocks on its rim.
    Stick,
    /// A bass drum that is touched rather than hit.
    Heart,
    /// Two hand drums, and a flat hand on the smaller one.
    CongaLow,
    CongaHigh,
    Slap,
    Triangle,
    /// A drop that falls into water.
    Drop,
    Brush,
}

impl Drum {
    pub const ALL: [Self; 12] = [
        Self::Snap,
        Self::Shaker,
        Self::Wash,
        Self::Cabasa,
        Self::Stick,
        Self::Heart,
        Self::CongaLow,
        Self::CongaHigh,
        Self::Slap,
        Self::Triangle,
        Self::Drop,
        Self::Brush,
    ];

    /// What rings in the newer ones, and the noise of the stroke.
    fn rings(self) -> Option<(Rings, Stir)> {
        Some(match self {
            Self::Stick => (
                &[
                    (468.0, 0.018, 0.4),
                    (1_120.0, 0.014, 0.6),
                    (1_730.0, 0.011, 0.6),
                    (2_640.0, 0.007, 0.35),
                    (3_900.0, 0.004, 0.08),
                ],
                (0.45, 0.0022, 0.5),
            ),
            Self::Heart => {
                (&[(62.0, 0.11, 1.0), (118.0, 0.05, 0.42), (236.0, 0.022, 0.2)], (0.16, 0.006, 0.5))
            }
            Self::CongaLow => (
                &[(196.0, 0.12, 1.0), (312.0, 0.05, 0.4), (421.0, 0.04, 0.3), (628.0, 0.022, 0.18)],
                (0.4, 0.004, 0.7),
            ),
            Self::CongaHigh => (
                &[
                    (262.0, 0.1, 1.0),
                    (417.0, 0.045, 0.45),
                    (563.0, 0.034, 0.32),
                    (840.0, 0.018, 0.2),
                ],
                (0.45, 0.004, 0.8),
            ),
            Self::Slap => (
                &[
                    (275.0, 0.018, 0.4),
                    (840.0, 0.014, 0.6),
                    (1_310.0, 0.011, 0.6),
                    (2_120.0, 0.007, 0.4),
                ],
                (0.75, 0.007, 1.1),
            ),
            Self::Triangle => (
                &[
                    (2_810.0, 0.5, 0.35),
                    (4_330.0, 0.62, 0.8),
                    (5_720.0, 0.45, 0.6),
                    (7_390.0, 0.3, 0.5),
                    (9_260.0, 0.18, 0.3),
                ],
                (0.95, 0.002, 0.3),
            ),
            _ => return None,
        })
    }

    /// The newer ones, which ring as real things do.
    fn rung(rings: Rings, (open, short, loud): Stir) -> Vec<f32> {
        let longest = rings.iter().fold(0.0f32, |most, ring| most.max(ring.1));
        let count = ((5.0 * longest).min(1.6) * RATE) as usize;
        let mut noise = Chance::new(count as u32);
        let mut low = [0.0f32; 2];
        let mut phases = vec![0.0f32; rings.len()];
        (0..count)
            .map(|index| {
                let t = index as f32 / RATE;
                // The skin is tighter while the hand is on it.
                let tight = 1.0 + 0.05 * (-t * 90.0).exp();
                let tones = rings.iter().zip(&mut phases).map(|((pitch, long, loud), phase)| {
                    *phase = (*phase + pitch * tight / RATE).fract();
                    sine(*phase) * loud * (-t / long).exp()
                });
                let tones: f32 = tones.sum();
                low[0] += (noise.next() - low[0]) * open;
                low[1] += (low[0] - low[1]) * open;
                let start = (t / 0.0007).min(1.0);
                let end = ((count - index) as f32 / (0.02 * RATE)).min(1.0);
                (tones + low[1] * loud * (-t / short).exp()) * start * end
            })
            .collect()
    }

    pub fn samples(self) -> Vec<f32> {
        if let Some((rings, noise)) = self.rings() {
            return Self::rung(rings, noise);
        }
        let long = match self {
            Self::Brush => 0.26,
            Self::Snap => 0.2,
            Self::Shaker => 0.09,
            Self::Cabasa => 0.12,
            Self::Drop => 0.07,
            // Those that ring are above.
            _ => 2.4,
        };
        let (mut noise, mut phase) = (Chance::new(self as u32 + 10), 0.0f32);
        let (mut low, mut high) = ([0.0f32; 2], [0.0f32; 2]);
        // Noise between two brightnesses.
        let mut band = |top: f32, bottom: f32| {
            low[0] += (noise.next() - low[0]) * top;
            low[1] += (low[0] - low[1]) * top;
            high[0] += (low[1] - high[0]) * bottom;
            high[1] += (low[1] - high[0] - high[1]) * bottom;
            low[1] - high[0] - high[1]
        };
        let count = (long * RATE) as usize;
        (0..count)
            .map(|index| {
                let t = index as f32 / RATE;
                let mut tone = |from: f32, to: f32, drop: f32| {
                    phase = (phase + (to + (from - to) * (-t * drop).exp()) / RATE).fract();
                    sine(phase)
                };
                let start = (t / 0.0012).min(1.0);
                let value = match self {
                    Self::Brush => {
                        let sweep = (t / 0.012).min(1.0) * (-t * 19.0).exp();
                        1.5 * band(0.42, 0.12) * sweep
                            + 0.25 * tone(230.0, 185.0, 40.0) * (-t * 32.0).exp()
                    }
                    Self::Snap => {
                        // Two or three fingers never land together.
                        let hits = [0.0, 0.009, 0.019]
                            .iter()
                            .map(|at| if t < *at { 0.0 } else { (-(t - at) * 130.0).exp() });
                        let hits: f32 = hits.sum();
                        1.2 * band(0.42, 0.16) * (0.75 * hits + 0.25 * (-t * 24.0).exp())
                    }
                    Self::Shaker => {
                        1.6 * band(0.75, 0.42) * (t / 0.016).min(1.0) * (-t * 48.0).exp()
                    }
                    Self::Drop => tone(560.0, 1_050.0, 26.0) * (-t * 48.0).exp(),
                    Self::Cabasa => {
                        // The beads roll, and then stop all at once.
                        let roll =
                            (t / 0.034).min(1.0).powi(2) * (-(t - 0.034).max(0.0) * 75.0).exp();
                        1.7 * band(0.7, 0.42) * roll
                    }
                    _ => {
                        let swell = (t / 0.5).min(1.0).powi(2) * (-(t - 0.5).max(0.0) * 2.3).exp();
                        0.9 * band(0.62, 0.36) * swell
                    }
                };
                let end = ((count - index) as f32 / (0.02 * RATE)).min(1.0);
                value * start * end
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fast_sine_is_close_enough() {
        for step in 0..1000 {
            let phase = step as f32 / 1000.0;
            let off = (sine(phase) - (phase * TAU).sin()).abs();
            assert!(off < 0.000_1, "{phase}: {off}");
        }
    }

    #[test]
    fn a_string_is_in_tune() {
        for (note, thick) in [(-24.0, 1.0), (-12.0, 1.0), (-15.0, 0.0), (0.0, 0.0), (12.0, 0.0)] {
            let stroke = Stroke { note, wait: 0.0, hold: 1.0, level: 0.5, force: 0.6, place: 0.0 };
            let mut out = vec![[0.0; 2]; 24_000];
            Note::string(stroke, thick, &mut Chance::new(5)).fill(&mut out);
            let pitch = hertz(note);
            // The loudest tone within half a semitone of where it should be.
            let loud = |cents: f32| {
                let turn = TAU * pitch * 2f32.powf(cents / 1200.0) / RATE;
                let (mut x, mut y) = (0.0, 0.0);
                for (i, frame) in out[2_400..].iter().enumerate() {
                    let fade = (std::f32::consts::PI * i as f32 / 21_600.0).sin();
                    x += frame[0] * fade * (turn * i as f32).cos();
                    y += frame[0] * fade * (turn * i as f32).sin();
                }
                x.hypot(y)
            };
            let best = (-50..=50i32).max_by(|a, b| loud(*a as f32).total_cmp(&loud(*b as f32)));
            assert!(best.is_some_and(|cents| cents.abs() <= 4), "{note}: {best:?} cents off");
        }
    }

    #[test]
    fn every_note_starts_softly_and_ends() {
        let stroke =
            Stroke { note: 7.0, wait: 0.01, hold: 0.5, level: 0.5, force: 0.6, place: 0.3 };
        let mut chance = Chance::new(3);
        let rings = [
            Body::Piano,
            Body::Tines,
            Body::Marimba,
            Body::Kalimba,
            Body::Harp,
            Body::Glass,
            Body::Bars,
            Body::Celesta,
        ];
        let mut notes: Vec<_> = rings.into_iter().map(|body| Note::ring(body, stroke)).collect();
        notes.push(Note::pad(stroke, &mut chance));
        notes.push(Note::low(stroke));
        notes.push(Note::flute(stroke, &mut chance));
        notes.push(Note::airy(stroke, &mut chance));
        notes.push(Note::reed(stroke, &mut chance));
        notes.push(Note::string(stroke, 0.0, &mut chance));
        notes.push(Note::string(stroke, 1.0, &mut chance));
        for (index, mut note) in notes.into_iter().enumerate() {
            let (mut block, mut all) = ([[0.0; 2]; 256], Vec::new());
            while note.fill(&mut block) {
                all.extend(block);
                assert!(all.len() < 6 * SAMPLE_RATE as usize, "{index} never ends");
            }
            assert!(all[..480].iter().all(|frame| *frame == [0.0; 2]), "{index} is early");
            let jump = all.windows(2).map(|two| (two[1][0] - two[0][0]).abs()).fold(0.0, f32::max);
            assert!(jump < 0.12, "{index} cracks: {jump}");
            let loud = all.iter().map(|frame| frame[1].abs()).fold(0.0, f32::max);
            assert!((0.1..1.0).contains(&loud), "{index}: {loud}");
        }
    }
}

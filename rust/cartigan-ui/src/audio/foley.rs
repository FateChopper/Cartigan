//! The sounds of a theme that is made of paper: tapping on card, turning a page, folding and cutting.
//! What rings after it is a plucked tine, in the key of the music. Made here, like all others, and
//! not recorded.

use super::{MIDDLE, Manner, RATE, SOUNDS, Sound, TAKES, TUNINGS, scale};
use crate::instruments::{Body, Chance, Frame, Note, Stroke, sine};
use crate::outfit::Outfit;
use crate::room::{Room, soften};

/// The numbers of these sounds begin here, far beyond those of Cartigan's own.
const FIRST: usize = 1 << 20;

/// As [`Sound::number`], in a theme. The games themselves sound like they always do.
pub(crate) fn number(sound: Sound, manner: Manner, outfit: Outfit) -> usize {
    match outfit {
        Outfit::Papercraft if sound.is_chime() => {
            let own = Sound::ALL.iter().position(|other| *other == sound).unwrap_or(0);
            let tuning = (manner.tuning + MIDDLE).clamp(0, 2 * MIDDLE) as usize;
            FIRST + own + SOUNDS * (tuning + TUNINGS * (manner.take % TAKES))
        }
        _ => sound.number(manner),
    }
}

/// The samples of a number from [`number`], if it is one of these.
pub(super) fn numbered(number: usize) -> Option<Vec<f32>> {
    let number = number.checked_sub(FIRST)?;
    let (own, rest) = (number % SOUNDS, number / SOUNDS);
    let (tuning, take) = ((rest % TUNINGS) as i32 - MIDDLE, rest / TUNINGS);
    let sound = Sound::ALL.get(own).filter(|sound| take < TAKES && sound.is_chime());
    Some(sound.map_or_else(Vec::new, |sound| render(*sound, tuning, take)))
}

/// Samples per millisecond.
const MILLI: f32 = RATE / 1000.0;

struct Bench {
    out: Vec<Frame>,
    chance: Chance,
    /// Semitones, so that it fits the music.
    tuning: f32,
    /// Every take is a little lighter or heavier.
    bend: f32,
}

impl Bench {
    fn add(&mut self, at: usize, value: Frame) {
        if at >= self.out.len() {
            self.out.resize(at + 1, [0.0; 2]);
        }
        self.out[at][0] += value[0];
        self.out[at][1] += value[1];
    }

    /// Noise between two brightnesses, shaped by `loud` over its time from 0 to 1. `grain` is how much
    /// of it comes in single crackles.
    fn noise(
        &mut self,
        (start, long): (f32, f32),
        (low, high): (f32, f32),
        level: f32,
        grain: f32,
        loud: impl Fn(f32) -> f32,
    ) {
        let (from, count) = ((start * MILLI) as usize, (long * MILLI) as usize);
        let share = |hertz: f32| 1.0 - (-std::f32::consts::TAU * hertz / RATE).exp();
        let (open, shut) = (share(high * (1.0 + 0.4 * self.bend)), share(low));
        let (mut a, mut b, mut under, mut burst) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for i in 0..count {
            let t = i as f32 / count as f32;
            // A crackle now and then, each of them only a fraction of a millisecond.
            if self.chance.next() > 0.986 {
                burst = 0.6 + 0.4 * self.chance.next();
            }
            burst *= 0.984;
            let rough = 1.0 - grain + 2.6 * grain * burst;
            a += (self.chance.next() - a) * open;
            b += (a - b) * open;
            under += (b - under) * shut;
            let edge = (i as f32 / 24.0).min(1.0) * ((count - i) as f32 / 90.0).min(1.0);
            let value = (b - under) * level * rough * loud(t) * edge;
            let side = 0.3 * (2.0 * t - 1.0);
            self.add(from + i, [value * (1.0 - side), value * (1.0 + side)]);
        }
    }

    /// A finger on a sheet of card: a dull knock, and the skin of the paper.
    fn tap(&mut self, start: f32, pitch: f32, level: f32) {
        let from = (start * MILLI) as usize;
        let pitch = pitch * (1.0 + self.bend);
        for (hertz, long, loud) in
            [(pitch, 17.0, 1.0), (2.36 * pitch, 9.0, 0.5), (4.1 * pitch, 5.0, 0.22)]
        {
            let count = (6.0 * long * MILLI) as usize;
            for i in 0..count {
                let t = i as f32 / MILLI;
                let edge = (t * 2.2).min(1.0) * ((count - i) as f32 / 90.0).min(1.0);
                // It gives way, so its pitch falls a little.
                let turn = hertz * (1.0 + 0.10 * (-t / 6.0).exp()) * t / 1000.0;
                let value = sine(turn.fract()) * (-t / long).exp() * loud * level * edge;
                self.add(from + i, [value; 2]);
            }
        }
        self.noise((start, 16.0), (900.0, 5200.0), 1.5 * level, 0.3, |t| (1.0 - t).powi(3));
    }

    /// A page that is turned: air, and the snap when it lies down.
    fn flick(&mut self, start: f32, long: f32, level: f32) {
        self.noise((start, long), (700.0, 4200.0), 1.5 * level, 0.5, |t| {
            (t * std::f32::consts::PI).sin().powi(2) * (0.4 + 0.6 * t)
        });
        self.noise((start + 0.86 * long, 22.0), (1200.0, 7000.0), 1.9 * level, 0.4, |t| {
            (1.0 - t).powi(3)
        });
    }

    /// A fold that is pressed flat.
    fn crease(&mut self, start: f32, long: f32, level: f32) {
        self.noise((start, long), (1500.0, 6800.0), 1.9 * level, 0.95, |t| {
            (1.0 - t) * (t * 9.0).min(1.0)
        });
    }

    /// Scissors that close once.
    fn snip(&mut self, start: f32, level: f32) {
        self.noise((start, 74.0), (2600.0, 9000.0), 1.1 * level, 0.35, |t| t * t * (1.0 - t) * 5.0);
        self.tap(start + 66.0, 760.0, 0.42 * level);
    }

    /// A tine that is plucked, softened by the paper under it.
    fn pluck(&mut self, start: f32, long: f32, note: f32, level: f32) {
        let force = 0.34 + 0.08 * self.chance.next();
        let place = 0.14 * self.chance.next();
        let note = note + self.tuning + 0.3 * self.bend;
        let stroke = Stroke { note, wait: 0.0, hold: long, level, force, place };
        let mut note = Note::ring(Body::Kalimba, stroke);
        let (mut block, mut at) = ([[0.0; 2]; 256], (start * MILLI) as usize);
        let mut on = true;
        while on {
            on = note.fill(&mut block);
            for frame in block {
                self.add(at, frame);
                at += 1;
            }
        }
    }
}

/// The notes are the same as in Cartigan's own chimes, so they go with the same songs.
fn play(b: &mut Bench, sound: Sound) {
    match sound {
        Sound::Move => b.tap(0.0, 330.0, 0.3),
        Sound::Row => b.tap(0.0, 280.0, 0.3),
        Sound::Type => b.tap(0.0, 420.0, 0.25),
        Sound::Toggle => {
            b.tap(0.0, 300.0, 0.25);
            b.pluck(6.0, 0.1, 13.0, 0.10);
        }
        Sound::On => {
            b.tap(0.0, 260.0, 0.24);
            b.tap(58.0, 360.0, 0.26);
            b.pluck(60.0, 0.12, 13.0, 0.10);
        }
        Sound::Off => {
            b.tap(0.0, 360.0, 0.26);
            b.tap(58.0, 250.0, 0.24);
            b.pluck(60.0, 0.12, 4.0, 0.10);
        }
        Sound::Edge => {
            b.tap(0.0, 150.0, 0.34);
            b.tap(78.0, 128.0, 0.3);
        }
        Sound::Key => {
            b.tap(0.0, 230.0, 0.3);
            b.crease(4.0, 46.0, 0.10);
            b.pluck(8.0, 0.14, 9.0, 0.12);
        }
        Sound::Select => {
            b.tap(0.0, 210.0, 0.28);
            b.pluck(6.0, 0.1, 9.0, 0.13);
            b.pluck(62.0, 0.2, 16.0, 0.15);
        }
        Sound::Back => {
            b.flick(0.0, 90.0, 0.16);
            b.tap(80.0, 190.0, 0.24);
            b.pluck(84.0, 0.16, 4.0, 0.12);
        }
        Sound::Open => {
            b.flick(0.0, 150.0, 0.26);
            b.pluck(120.0, 0.24, 11.0, 0.14);
        }
        Sound::Slide => b.flick(0.0, 130.0, 0.3),
        Sound::Bubble => {
            b.tap(0.0, 200.0, 0.3);
            b.tap(64.0, 340.0, 0.16);
            b.pluck(64.0, 0.2, 13.0, 0.13);
        }
        Sound::CaseOpen => {
            b.crease(0.0, 120.0, 0.24);
            b.flick(60.0, 150.0, 0.24);
            for (i, note) in [-3.0, 4.0, 9.0, 13.0].into_iter().enumerate() {
                b.pluck(120.0 + 48.0 * i as f32, 0.3, note, 0.12);
            }
        }
        Sound::CaseClose => {
            b.flick(0.0, 130.0, 0.22);
            for (i, note) in [9.0, 4.0, -3.0].into_iter().enumerate() {
                b.pluck(40.0 + 46.0 * i as f32, 0.2, note, 0.12);
            }
            b.tap(128.0, 150.0, 0.4);
        }
        Sound::Game => {
            b.tap(0.0, 170.0, 0.36);
            b.pluck(0.0, 0.12, -3.0, 0.14);
            b.pluck(66.0, 0.3, 9.0, 0.14);
        }
        Sound::Favorite => {
            b.snip(0.0, 0.3);
            for (i, note) in [9.0, 13.0, 16.0, 21.0].into_iter().enumerate() {
                b.pluck(96.0 + 60.0 * i as f32, 0.4, note, 0.12 + 0.012 * i as f32);
            }
        }
        // The charger, and Cartigan itself.
        _ => {
            b.flick(0.0, 220.0, 0.22);
            for (at, note) in
                [(120.0, -8.0), (160.0, -3.0), (260.0, 4.0), (380.0, 9.0), (520.0, 16.0)]
            {
                b.pluck(at, 0.9, note, 0.13);
            }
            b.crease(560.0, 90.0, 0.10);
        }
    }
}

fn render(sound: Sound, tuning: i32, take: usize) -> Vec<f32> {
    let mut chance = Chance::new((9_000 + take * Sound::ALL.len() + sound as usize) as u32);
    let bend = if take == 0 { 0.0 } else { 0.07 * chance.next() };
    let mut b = Bench { out: Vec::new(), chance, tuning: tuning as f32, bend };
    play(&mut b, sound);
    // A small, dry box.
    let mut room = Room::new(0.3, 0.22, 0.4);
    let (mut out, mut index) = (Vec::with_capacity(2 * b.out.len()), 0);
    while index < b.out.len() || !room.is_quiet() {
        let [left, right] = b.out.get(index).copied().unwrap_or_default();
        let (near, far) = room.next(left, right);
        out.push([left + 0.4 * near, right + 0.4 * far]);
        index += 1;
    }
    let scale = scale(&out, 0.9 * sound.weight());
    let faint = |frame: &Frame| frame[0].abs().max(frame[1].abs()) * scale < 0.0015;
    let end = out.iter().rposition(|frame| !faint(frame)).map_or(0, |last| last + 1);
    let tail = (20.0 * MILLI) as usize;
    out.resize(end + tail, [0.0; 2]);
    let count = out.len();
    let fade = |index: usize| ((count - 1 - index) as f32 / tail as f32).min(1.0);
    let ears = out.iter().enumerate();
    ears.flat_map(|(index, frame)| frame.map(|v| soften(v * scale * fade(index)))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio;

    const PAPER: Outfit = Outfit::Papercraft;

    #[test]
    fn a_paper_sound_has_a_number_of_its_own_and_games_keep_theirs() {
        let mut seen = std::collections::HashSet::new();
        for sound in Sound::ALL {
            let manner = Manner::default();
            let (own, paper) = (sound.number(manner), number(sound, manner, PAPER));
            assert_eq!(number(sound, manner, Outfit::Classic), own);
            assert_eq!(own == paper, !sound.is_chime(), "{sound:?}");
            for tuning in -MIDDLE..=MIDDLE {
                for take in 0..TAKES {
                    let manner = Manner { tuning, take, ..manner };
                    let paper = number(sound, manner, PAPER);
                    assert!(!sound.is_chime() || seen.insert(paper), "{sound:?}");
                }
            }
        }
    }

    #[test]
    fn paper_sounds_are_short_clean_and_as_loud_as_the_usual_ones() {
        let loud = |samples: &[f32]| {
            let window = audio::SAMPLE_RATE as usize / 10;
            let power = |part: &[f32]| part.iter().map(|v| v * v).sum::<f32>() / window as f32;
            samples.chunks(window).map(power).fold(0.0, f32::max).sqrt()
        };
        for sound in Sound::ALL.into_iter().filter(|sound| sound.is_chime()) {
            let own = audio::numbered(sound.number(Manner::default()));
            for take in 0..TAKES {
                let manner = Manner { take, ..Manner::default() };
                let samples = audio::numbered(number(sound, manner, PAPER));
                assert!(!samples.is_empty() && samples.len() % 2 == 0, "{sound:?}");
                let seconds = samples.len() as f32 / 2.0 / RATE;
                assert!(seconds < 3.2, "{sound:?} takes {seconds}");
                assert!(samples.iter().all(|v| v.is_finite() && v.abs() <= 1.0), "{sound:?}");
                assert!(samples[samples.len() - 1].abs() < 0.001, "{sound:?} ends with a crack");
                let part = loud(&samples) / loud(&own);
                assert!((0.4..2.2).contains(&part), "{sound:?} is {part} times as loud");
            }
        }
        assert_eq!(audio::numbered(FIRST + SOUNDS * TUNINGS * TAKES), Vec::<f32>::new());
    }
}

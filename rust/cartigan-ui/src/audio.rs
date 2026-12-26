//! Short interface sounds, synthesized once at startup.

use crate::room::{Room, Warmth, soften};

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
    /// A disc drive spinning up.
    DiscSpin,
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
}

impl Sound {
    pub const ALL: [Self; 21] = [
        Self::Move,
        Self::Select,
        Self::Back,
        Self::CaseOpen,
        Self::CaseClose,
        Self::Insert,
        Self::PowerOn,
        Self::DiscSpin,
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
    ];

    /// Its number among all sounds. The set of clicks comes after the set of chimes.
    pub fn index(self, clicks: bool) -> usize {
        let own = Self::ALL.iter().position(|sound| *sound == self).unwrap_or(0);
        own + if clicks { Self::ALL.len() } else { 0 }
    }
}

/// Samples of the sound with a number from [`Sound::index`], or none.
pub fn numbered(index: usize) -> Vec<f32> {
    let clicks = index >= Sound::ALL.len();
    let sound = Sound::ALL.get(index % Sound::ALL.len()).filter(|_| index < 2 * Sound::ALL.len());
    sound.map(|sound| render(*sound, clicks)).unwrap_or_default()
}

struct Synth {
    out: Vec<f32>,
    noise: u32,
    low: f32,
}

impl Synth {
    /// Adds a decaying tone that slides between two pitches.
    fn tone(&mut self, start: f32, length: f32, from: f32, to: f32, level: f32) {
        let mut phase = 0.0f32;
        let n = length * SAMPLE_RATE as f32;
        for i in 0..n as usize {
            let t = i as f32 / n;
            phase += (from + (to - from) * t) / SAMPLE_RATE as f32;
            let attack = (i as f32 / 90.0).min(1.0);
            let wave = (phase * std::f32::consts::TAU).sin()
                + 0.25 * (phase * 2.0 * std::f32::consts::TAU).sin();
            self.add(start, i, wave * level * attack * (1.0 - t).powi(3));
        }
    }

    /// Adds a small bell. A higher `shine` is glassier.
    fn bell(&mut self, start: f32, length: f32, hertz: f32, level: f32, shine: f32) {
        // Round like a marimba: one soft overtone that is gone at once.
        let shine = 0.55 * shine;
        let n = length * SAMPLE_RATE as f32;
        for i in 0..n as usize {
            let (t, turn) = (i as f32 / n, i as f32 * hertz / SAMPLE_RATE as f32);
            let ring = (turn * 2.0 * std::f32::consts::TAU).sin() * shine * (-9.0 * t).exp();
            let wave = (turn.fract() * std::f32::consts::TAU + ring).sin();
            let fade = (-4.2 * t).exp() * (1.0 - t);
            self.add(start, i, wave * level * (i as f32 / 130.0).min(1.0) * fade);
        }
    }

    /// Adds air that rushes by, from one brightness to another.
    fn air(&mut self, start: f32, length: f32, from: f32, to: f32, level: f32) {
        let n = length * SAMPLE_RATE as f32;
        for i in 0..n as usize {
            self.noise ^= self.noise << 13;
            self.noise ^= self.noise >> 17;
            self.noise ^= self.noise << 5;
            let white = self.noise as f32 / u32::MAX as f32 * 2.0 - 1.0;
            let t = i as f32 / n;
            self.low += (white - self.low) * (from + (to - from) * t);
            self.add(start, i, self.low * level * (t * std::f32::consts::PI).sin().powi(2) * 0.5);
        }
    }

    /// Adds a burst of filtered noise: plastic on plastic. A higher `tone` is brighter.
    fn click(&mut self, start: f32, length: f32, tone: f32, level: f32) {
        let n = length * SAMPLE_RATE as f32;
        for i in 0..n as usize {
            self.noise ^= self.noise << 13;
            self.noise ^= self.noise >> 17;
            self.noise ^= self.noise << 5;
            let white = self.noise as f32 / u32::MAX as f32 * 2.0 - 1.0;
            self.low += (white - self.low) * tone;
            let t = i as f32 / n;
            self.add(start, i, self.low * level * (i as f32 / 24.0).min(1.0) * (1.0 - t).powi(4));
        }
    }

    /// Adds a motor that speeds up and settles, with the air of a spinning disc.
    fn whir(&mut self, start: f32, length: f32) {
        let mut phase = 0.0f32;
        let n = length * SAMPLE_RATE as f32;
        for i in 0..n as usize {
            let t = i as f32 / n;
            let speed = 1.0 - (1.0 - t).powi(3);
            phase += (70.0 + 330.0 * speed) / SAMPLE_RATE as f32;
            self.noise ^= self.noise << 13;
            self.noise ^= self.noise >> 17;
            self.noise ^= self.noise << 5;
            let white = self.noise as f32 / u32::MAX as f32 * 2.0 - 1.0;
            self.low += (white - self.low) * (0.02 + 0.1 * speed);
            let hum = (phase * std::f32::consts::TAU).sin() * 0.07;
            let level = (t * 8.0).min(1.0) * (1.0 - t).min(0.35) / 0.35;
            self.add(start, i, (hum + self.low * 0.8) * level);
        }
    }

    fn add(&mut self, start: f32, index: usize, value: f32) {
        let at = (start * SAMPLE_RATE as f32) as usize + index;
        if at >= self.out.len() {
            self.out.resize(at + 1, 0.0);
        }
        self.out[at] += value;
    }
}

/// Semitones above the C below middle C as a frequency.
fn note(semitones: f32) -> f32 {
    130.812_79 * 2f32.powf(semitones / 12.0)
}

/// Pairs of left and right samples of a sound, from -1 to 1. The games themselves always sound like plastic, springs and
/// motors. For everything else there are bright chimes, or `clicks`.
pub fn render(sound: Sound, clicks: bool) -> Vec<f32> {
    let mut s = Synth { out: Vec::new(), noise: 0x9e37_79b9, low: 0.0 };
    let plain = clicks || !chime(&mut s, sound);
    if plain {
        click(&mut s, sound);
    }
    // Chimes ring in a small room. Quick ones less, so many in a row stay clear.
    let air = match sound {
        _ if plain => 0.08,
        Sound::Move | Sound::Type | Sound::Toggle | Sound::Edge | Sound::Row => 0.12,
        Sound::Welcome | Sound::Favorite | Sound::Charge => 0.42,
        _ => 0.28,
    };
    let mut room = Room::new(0.55);
    let mut warmth = Warmth::default();
    let tail = if air < 0.2 { SAMPLE_RATE / 8 } else { SAMPLE_RATE / 2 } as usize;
    let count = s.out.len() + tail;
    let mut out = Vec::with_capacity(2 * count);
    for index in 0..count {
        let own = s.out.get(index).copied().unwrap_or(0.0) * 0.7;
        let own = warmth.next(own) * if plain { 1.7 } else { 1.25 };
        let (left, right) = room.next(own, own);
        // The last bit fades, so nothing ever ends with a crack.
        let end = ((count - index) as f32 / tail as f32).min(1.0);
        let end = end * end;
        out.extend([left, right].map(|side| soften((own + side * air) * end)));
    }
    out
}

/// Returns whether there is a chime for it.
fn chime(s: &mut Synth, sound: Sound) -> bool {
    match sound {
        Sound::Move => {
            s.bell(0.0, 0.09, note(28.0), 0.2, 0.3);
        }
        Sound::Select => {
            s.bell(0.0, 0.1, note(21.0), 0.26, 0.4);
            s.bell(0.055, 0.24, note(28.0), 0.3, 0.45);
        }
        Sound::Back => {
            s.bell(0.0, 0.1, note(23.0), 0.24, 0.3);
            s.bell(0.055, 0.2, note(16.0), 0.26, 0.3);
        }
        Sound::CaseOpen => {
            s.air(0.0, 0.22, 0.05, 0.4, 0.5);
            for (i, step) in [9.0, 16.0, 21.0, 25.0].into_iter().enumerate() {
                s.bell(0.03 + 0.045 * i as f32, 0.34, note(step), 0.2, 0.5);
            }
        }
        Sound::CaseClose => {
            s.air(0.0, 0.18, 0.35, 0.05, 0.45);
            for (i, step) in [21.0, 16.0, 9.0].into_iter().enumerate() {
                s.bell(0.045 * i as f32, 0.24, note(step), 0.2, 0.35);
            }
            s.click(0.12, 0.03, 0.4, 0.4);
        }
        Sound::Edge => {
            s.tone(0.0, 0.07, 190.0, 150.0, 0.34);
            s.tone(0.075, 0.09, 165.0, 130.0, 0.3);
        }
        Sound::Open => {
            s.air(0.0, 0.16, 0.06, 0.4, 0.34);
            s.bell(0.02, 0.16, note(16.0), 0.2, 0.4);
            s.bell(0.075, 0.28, note(23.0), 0.24, 0.5);
        }
        Sound::Slide => {
            s.air(0.0, 0.13, 0.12, 0.5, 0.5);
            s.bell(0.03, 0.14, note(18.0), 0.18, 0.3);
        }
        Sound::Toggle => {
            s.click(0.0, 0.01, 0.6, 0.3);
            s.bell(0.004, 0.12, note(26.0), 0.24, 0.6);
        }
        Sound::Type => {
            s.bell(0.0, 0.05, note(33.0), 0.13, 0.2);
            s.click(0.0, 0.01, 0.5, 0.3);
        }
        Sound::Favorite => {
            for (i, step) in [21.0, 25.0, 28.0, 33.0].into_iter().enumerate() {
                s.bell(0.06 * i as f32, 0.4, note(step), 0.2, 0.6);
            }
        }
        Sound::Welcome => {
            s.air(0.0, 0.5, 0.02, 0.3, 0.3);
            for (at, step, long) in [
                (0.05, 4.0, 1.1),
                (0.05, 9.0, 1.1),
                (0.2, 16.0, 0.9),
                (0.35, 21.0, 0.9),
                (0.5, 28.0, 1.3),
                (0.5, 13.0, 1.3),
            ] {
                s.bell(at, long, note(step), 0.17, 0.5);
            }
        }
        Sound::Bubble => {
            s.tone(0.0, 0.075, 300.0, 640.0, 0.24);
            s.bell(0.05, 0.22, note(25.0), 0.24, 0.3);
        }
        Sound::Game => {
            s.click(0.0, 0.02, 0.3, 0.45);
            s.bell(0.0, 0.13, note(9.0), 0.26, 0.3);
            s.bell(0.065, 0.32, note(21.0), 0.26, 0.4);
        }
        Sound::Row => {
            s.bell(0.0, 0.07, note(16.0), 0.26, 0.15);
            s.bell(0.04, 0.15, note(18.0), 0.22, 0.2);
        }
        Sound::Key => {
            s.click(0.0, 0.012, 0.35, 0.35);
            s.bell(0.004, 0.2, note(19.0), 0.28, 0.35);
        }
        Sound::Charge => {
            // Up a warm chord, as the battery fills.
            s.air(0.0, 0.9, 0.02, 0.22, 0.26);
            for (at, step, long) in
                [(0.0, 4.0, 0.7), (0.13, 9.0, 0.7), (0.28, 13.0, 0.8), (0.46, 16.0, 1.1)]
            {
                s.bell(at, long, note(step), 0.2, 0.35);
            }
        }
        Sound::Insert | Sound::PowerOn | Sound::DiscSpin | Sound::Eject => return false,
    }
    true
}

fn click(s: &mut Synth, sound: Sound) {
    match sound {
        Sound::Move => s.click(0.0, 0.016, 0.45, 0.4),
        Sound::Select => {
            s.click(0.0, 0.018, 0.6, 0.55);
            s.click(0.028, 0.014, 0.35, 0.3);
        }
        Sound::Back => {
            s.click(0.0, 0.03, 0.2, 0.6);
            s.click(0.03, 0.012, 0.5, 0.2);
        }
        Sound::CaseOpen => {
            s.click(0.0, 0.025, 0.8, 0.7);
            s.click(0.05, 0.22, 0.12, 0.7);
            s.click(0.24, 0.04, 0.4, 0.5);
        }
        Sound::CaseClose => {
            s.click(0.0, 0.1, 0.12, 0.5);
            s.click(0.09, 0.03, 0.7, 0.8);
            s.tone(0.09, 0.06, 240.0, 170.0, 0.25);
        }
        Sound::Insert => {
            s.click(0.0, 0.12, 0.16, 0.7);
            s.click(0.11, 0.035, 0.5, 1.0);
            s.tone(0.11, 0.13, 150.0, 80.0, 0.6);
        }
        Sound::PowerOn => {
            // A slide switch: up against the spring, then home.
            s.click(0.0, 0.03, 0.3, 0.5);
            s.click(0.045, 0.02, 0.8, 0.9);
            s.tone(0.045, 0.05, 210.0, 150.0, 0.3);
        }
        Sound::DiscSpin => {
            s.click(0.0, 0.02, 0.8, 0.8);
            s.whir(0.05, 1.1);
        }
        Sound::Eject => {
            s.tone(0.0, 0.05, 110.0, 190.0, 0.5);
            s.click(0.0, 0.03, 0.6, 0.9);
            s.click(0.04, 0.16, 0.15, 0.5);
        }
        Sound::Edge => {
            s.click(0.0, 0.03, 0.1, 0.8);
            s.tone(0.0, 0.04, 140.0, 110.0, 0.3);
        }
        Sound::Open | Sound::Welcome => {
            s.click(0.0, 0.02, 0.5, 0.5);
            s.click(0.03, 0.09, 0.14, 0.5);
        }
        Sound::Slide => {
            s.click(0.0, 0.08, 0.2, 0.6);
            s.click(0.07, 0.014, 0.6, 0.35);
        }
        Sound::Toggle => {
            s.click(0.0, 0.014, 0.7, 0.6);
            s.click(0.02, 0.012, 0.4, 0.4);
        }
        Sound::Type => s.click(0.0, 0.014, 0.35, 0.45),
        Sound::Bubble => {
            s.click(0.0, 0.012, 0.3, 0.4);
            s.tone(0.0, 0.05, 250.0, 420.0, 0.26);
        }
        Sound::Game => {
            s.click(0.0, 0.03, 0.25, 0.7);
            s.click(0.045, 0.018, 0.6, 0.55);
        }
        Sound::Row => s.click(0.0, 0.022, 0.28, 0.6),
        Sound::Charge => {
            s.click(0.0, 0.024, 0.3, 0.6);
            s.tone(0.03, 0.4, 160.0, 420.0, 0.2);
        }
        Sound::Key => {
            s.click(0.0, 0.016, 0.5, 0.55);
            s.click(0.022, 0.02, 0.2, 0.35);
        }
        Sound::Favorite => {
            s.click(0.0, 0.016, 0.7, 0.5);
            s.click(0.06, 0.016, 0.8, 0.6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chime_for(sound: Sound) -> bool {
        !matches!(sound, Sound::Insert | Sound::PowerOn | Sound::DiscSpin | Sound::Eject)
    }

    #[test]
    fn every_sound_is_short_and_loud_enough_and_ends_quietly() {
        for sound in Sound::ALL {
            for clicks in [false, true] {
                let samples = numbered(sound.index(clicks));
                let peak = |all: &[f32]| all.iter().fold(0.0f32, |loud, v| v.abs().max(loud));
                let loud = peak(&samples);
                assert!((0.03..0.8).contains(&loud), "{sound:?} {clicks}: {loud}");
                // Nothing that repeats all day may be shrill.
                let harsh = crate::room::harshness(&samples);
                // Plastic may snap a little.
                assert!(
                    harsh < if clicks || !chime_for(sound) { 0.5 } else { 0.25 },
                    "{sound:?} is shrill: {harsh}"
                );
                let last = peak(&samples[samples.len() - 80..]);
                assert!(last < 0.002, "{sound:?} {clicks} ends with a crack: {last}");
                assert!(samples.len() < 5 * SAMPLE_RATE as usize, "{sound:?}");
            }
        }
        assert!(numbered(2 * Sound::ALL.len()).is_empty());
    }
}

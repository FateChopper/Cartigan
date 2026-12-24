//! Short interface sounds, synthesized once at startup.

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
}

impl Sound {
    pub const ALL: [Self; 10] = [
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
    ];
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

/// Mono 16-bit samples of a sound.
pub fn render(sound: Sound) -> Vec<i16> {
    let mut s = Synth { out: Vec::new(), noise: 0x9e37_79b9, low: 0.0 };
    match sound {
        // Only plastic, springs and motors. No chimes and no music.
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
    }
    s.out.iter().map(|v| (v.clamp(-0.95, 0.95) * 0.7 * f32::from(i16::MAX)) as i16).collect()
}

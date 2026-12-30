//! The speaker fix: small speakers sound fuller and clearer without cracking. Each part of the
//! sound is made louder while it is quiet, and held back where the speakers would give up. Android
//! does the work, together with the equalizer, see `Tones.java`.

use crate::app::App;
use crate::audio::Sound;

pub(crate) const LEVELS: [&str; 3] = ["Off", "Clearer", "Fuller"];

/// One part of the sound that is louder while it is quiet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Press {
    /// Its upper edge in hertz.
    pub edge: f32,
    /// From this loudness on it is held back, in decibels below the loudest there is.
    pub threshold: f32,
    /// How many decibels more go in for one more that comes out.
    pub ratio: f32,
    /// How much louder it is below that, in decibels.
    pub gain: f32,
}

const fn press(edge: f32, threshold: f32, ratio: f32, gain: f32) -> Press {
    Press { edge, threshold, ratio, gain }
}

/// Tried on three songs with a copy of what Android computes: quiet passages get 2 to 7 decibels
/// louder, and the loudest ones at most 3 quieter.
/// Bass, the body of a sound, voices, and what is above them.
const CLEARER: [Press; 4] = [
    press(300.0, -20.0, 2.0, 3.0),
    press(1_200.0, -17.0, 1.7, 2.5),
    press(5_000.0, -24.0, 1.7, 5.0),
    press(20_000.0, -34.0, 2.0, 4.0),
];
const FULLER: [Press; 4] = [
    press(300.0, -22.0, 2.6, 7.5),
    press(1_200.0, -20.0, 2.4, 6.0),
    press(5_000.0, -26.0, 2.2, 7.5),
    press(20_000.0, -36.0, 2.4, 5.5),
];

/// What each level does to the parts.
pub(crate) fn presses(level: u8) -> &'static [Press] {
    match level {
        0 => &[],
        1 => &CLEARER,
        _ => &FULLER,
    }
}

/// The lowest notes only shake a small speaker, and what it wastes on them is missing for the rest.
/// How much of them stays, in decibels.
pub(crate) fn cut(level: u8, hertz: f32) -> f32 {
    if level == 0 {
        return 0.0;
    }
    // Nothing above 160 Hz, and twelve decibels less for each octave below.
    (12.0 * (hertz / 160.0).log2()).clamp(-18.0, 0.0)
}

impl App {
    /// How much there is to do for what plays now. A television and headphones need none of it.
    pub(crate) fn speaker_level(&self) -> u8 {
        let small = matches!(self.mixer.levels.output.as_str(), "" | "Speakers");
        if small { self.prefs.speaker_fix.min(LEVELS.len() as u8 - 1) } else { 0 }
    }

    pub(crate) fn speaker_options() -> Vec<String> {
        LEVELS.map(Into::into).into()
    }

    pub(crate) fn speaker_text(&self) -> String {
        if self.dsp_on() {
            return "JamesDSP".into();
        }
        LEVELS[usize::from(self.prefs.speaker_fix).min(LEVELS.len() - 1)].into()
    }

    /// The next level, or the one before. A goes around at the end.
    pub(crate) fn turn_speaker(&mut self, forward: bool, pressed: bool, now: f64) {
        let own = usize::from(self.prefs.speaker_fix).min(LEVELS.len() - 1);
        let next = if forward { own + 1 } else { own.wrapping_sub(1) };
        let next = if pressed { next % LEVELS.len() } else { next };
        if self.dsp_on() || next >= LEVELS.len() {
            return self.sound(Sound::Edge);
        }
        self.prefs.speaker_fix = next as u8;
        self.save();
        self.sound(Sound::Toggle);
        self.revision += 1;
        self.animate(now, 0.05);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What comes out of a part, as Android computes it without its soft knee.
    fn after(press: &Press, level: f32) -> f32 {
        level + press.gain + (1.0 / press.ratio - 1.0) * (level - press.threshold).max(0.0)
    }

    #[test]
    fn quiet_sounds_get_louder_and_loud_ones_never_do() {
        for level in 1..LEVELS.len() as u8 {
            let parts = presses(level);
            assert!(parts.windows(2).all(|pair| pair[0].edge < pair[1].edge));
            for part in parts {
                assert!(after(part, -50.0) > -50.0);
                // A part that is this loud alone is about as much as there is.
                assert!(after(part, -9.0) < -9.0, "{part:?}");
                assert!(
                    (-60..0).all(|at| { after(part, at as f32) < after(part, at as f32 + 1.0) })
                );
            }
        }
        assert!(presses(0).is_empty());
    }

    #[test]
    fn only_the_lowest_notes_go() {
        assert_eq!(cut(0, 31.0), 0.0);
        assert_eq!((cut(1, 160.0), cut(2, 1_000.0)), (0.0, 0.0));
        assert!((cut(1, 80.0) + 12.0).abs() < 0.01);
        assert_eq!(cut(1, 20.0), -18.0);
    }
}

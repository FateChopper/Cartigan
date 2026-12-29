//! What every sound feels like: short beats that fall together with what you hear.
//!
//! The Thor has one motor that swings (an LRA). It can't change its pitch, but it starts and stops
//! within a few thousandths of a second. So the feel comes from rhythm, force and length.

use crate::audio::{HEAD, Sound};
use crate::prefs::Rumble;

/// How one beat feels. Java has a primitive of Android for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Thin and crisp.
    Tick,
    /// A key that goes down.
    Click,
    /// The hardest click there is, for a game that lands. Android's own thud takes 300 ms.
    Hit,
}

impl Kind {
    /// The number that `Haptics.java` knows it by.
    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beat {
    /// Milliseconds after the start.
    pub at: u32,
    pub kind: Kind,
    /// From 0 to 1.
    pub force: f32,
}

/// Several beats. None at all stops whatever still vibrates.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Feel(pub Vec<Beat>);

/// A step along a list, a press, and something that lands. Android asks for three levels at most,
/// and for steps between them that can be told apart.
const STEP: (Kind, f32) = (Kind::Tick, 0.6);
const PRESS: (Kind, f32) = (Kind::Click, 0.85);
const HIT: (Kind, f32) = (Kind::Hit, 1.0);

impl Feel {
    fn of(beats: &[(u32, Kind, f32)]) -> Self {
        Self(beats.iter().map(|&(at, kind, force)| Beat { at, kind, force }).collect())
    }

    /// The one that goes with a sound: a clean click for whatever is pressed or lands, and at most a
    /// light one before or after it. Android asks for 50 ms between two, because closer ones only
    /// buzz. The set of `clicks` has a rhythm of its own.
    pub fn new(sound: Sound, clicks: bool) -> Self {
        let all = |beats: &[(u32, (Kind, f32))]| {
            Self(beats.iter().map(|&(at, (kind, force))| Beat { at, kind, force }).collect())
        };
        let light = (Kind::Click, 0.6);
        match (sound, clicks) {
            (Sound::Move | Sound::Type | Sound::Slide, _) => all(&[(0, STEP)]),
            // Onto something firm, and back into something soft.
            (Sound::On, _) => all(&[(0, STEP), (50, HIT)]),
            (Sound::Off, _) => all(&[(0, PRESS), (50, (Kind::Tick, 0.5))]),
            (Sound::Edge | Sound::Latch, _) => all(&[(0, light)]),
            (Sound::Game | Sound::Charge, _) => all(&[(0, HIT)]),
            (Sound::Favorite, _) => all(&[(0, STEP), (60, HIT)]),
            (Sound::CaseOpen, false) => all(&[(30, PRESS)]),
            (Sound::CaseOpen, true) => all(&[(0, PRESS), (240, STEP)]),
            (Sound::CaseClose, false) => all(&[(0, STEP), (120, PRESS)]),
            (Sound::CaseClose, true) => all(&[(90, PRESS)]),
            (Sound::Welcome, false) => all(&[(50, STEP), (200, STEP), (500, PRESS)]),
            // Along the rails, and home.
            (Sound::Insert, _) => all(&[(40, STEP), (110, HIT)]),
            (Sound::Slot, _) => all(&[(92, STEP), (168, STEP), (240, HIT)]),
            (Sound::Snap, _) => all(&[(50, HIT), (130, STEP)]),
            (Sound::Seat, _) => all(&[(0, STEP), (60, HIT)]),
            (Sound::Floppy, _) => {
                // Every other step of the head, or it would buzz.
                let head = [HEAD[0], HEAD[2], HEAD[3], HEAD[5], HEAD[7]];
                let steps = head.map(|at| ((at * 1000.0).round() as u32, STEP));
                all(&[&[(0, HIT)], steps.as_slice()].concat())
            }
            (Sound::Settle, _) => all(&[(0, STEP)]),
            (Sound::PowerOn, _) => all(&[(45, PRESS)]),
            (Sound::Shut, _) => all(&[(60, PRESS)]),
            (Sound::Tray, _) => all(&[(320, HIT)]),
            (Sound::Eject, _) => all(&[(0, HIT), (130, STEP)]),
            (
                Sound::Toggle
                | Sound::Key
                | Sound::Row
                | Sound::Bubble
                | Sound::Select
                | Sound::Back
                | Sound::Open
                | Sound::Welcome,
                _,
            ) => all(&[(0, PRESS)]),
        }
    }

    /// One notch of a slider. The further up, the stronger.
    pub fn notch(share: f32) -> Self {
        Self::of(&[(0, Kind::Tick, 0.5 + 0.45 * share.clamp(0.0, 1.0))])
    }

    /// The same when a held direction brings it again, twelve times a second.
    pub fn again(mut self) -> Self {
        self.0.truncate(1);
        self.0.iter_mut().for_each(|beat| beat.force *= 0.6);
        self
    }

    /// A button that has to stay down until something gives way after `seconds`.
    pub fn hold(seconds: f64) -> Self {
        // Three clear steps, and then whatever gives way.
        let long = seconds * 1000.0;
        let steps = [(0.0, 0.5), (0.35, 0.7), (0.7, 0.95)];
        Self::of(&steps.map(|(at, force)| ((at * long) as u32, Kind::Tick, force)))
    }

    /// The same, as strong as the player wants it.
    pub fn scaled(mut self, rumble: Rumble) -> Self {
        self.0.iter_mut().for_each(|beat| beat.force *= rumble.share());
        self
    }

    /// The same from something lighter than a console, from 0 to 1. What is faint already stays.
    pub fn hefted(mut self, heft: f32) -> Self {
        for beat in &mut self.0 {
            beat.force = (beat.force * heft).max(beat.force.min(0.25));
        }
        self
    }

    /// The same, but gone after so many seconds. It fades in the last quarter of a second.
    pub fn within(mut self, seconds: f32) -> Self {
        let left = |beat: &Beat| seconds - beat.at as f32 / 1000.0;
        self.0.retain(|beat| left(beat) > 0.03);
        for beat in &mut self.0 {
            beat.force *= (left(beat) / 0.25).min(1.0);
        }
        self
    }

    /// Its strongest beat.
    pub fn peak(&self) -> f32 {
        self.0.iter().fold(0.0, |peak, beat| beat.force.max(peak))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{Manner, SAMPLE_RATE, render};

    fn all() -> Vec<(String, Feel)> {
        let mut all = vec![("hold".into(), Feel::hold(0.65)), ("notch".into(), Feel::notch(1.0))];
        for (sound, clicks) in Sound::ALL.into_iter().flat_map(|s| [(s, false), (s, true)]) {
            all.push((format!("{sound:?} {clicks}"), Feel::new(sound, clicks)));
        }
        all
    }

    #[test]
    fn beats_come_in_order_and_far_enough_apart_to_feel_each() {
        for (name, feel) in all() {
            assert!(!feel.0.is_empty(), "{name}");
            for beat in &feel.0 {
                assert!(beat.force > 0.0 && beat.force <= 1.0, "{name}: {beat:?}");
            }
            for pair in feel.0.windows(2) {
                assert!(pair[1].at >= pair[0].at + 30, "{name}: {pair:?}");
            }
        }
    }

    #[test]
    fn a_beat_never_comes_without_its_sound() {
        for sound in Sound::ALL {
            for clicks in [false, true] {
                let samples = render(sound, Manner { clicks, ..Manner::default() });
                let loud = |from: usize, to: usize| {
                    let part = &samples[from.min(samples.len())..to.min(samples.len())];
                    part.iter().fold(0.0f32, |loud, v| v.abs().max(loud))
                };
                for beat in Feel::new(sound, clicks).0 {
                    let from = 2 * (beat.at * SAMPLE_RATE / 1000) as usize;
                    let heard = loud(from, from + 2 * SAMPLE_RATE as usize * 30 / 1000);
                    assert!(heard > 0.005, "{sound:?} {clicks} is silent at {beat:?}: {heard}");
                }
            }
        }
    }

    #[test]
    fn beats_never_run_into_each_other() {
        for (name, feel) in all() {
            assert!(feel.0.iter().all(|beat| beat.force >= 0.5), "{name} is faint");
            assert!(feel.0.windows(2).all(|pair| pair[1].at >= pair[0].at + 50), "{name} buzzes");
            assert!(feel.0.len() <= 6, "{name} has {} beats", feel.0.len());
        }
        // Three levels that can be told apart.
        let levels =
            [Sound::Move, Sound::Key, Sound::Insert].map(|sound| Feel::new(sound, false).peak());
        assert!(levels[0] * 1.4 < levels[1] && levels[1] < levels[2], "{levels:?}");
    }

    #[test]
    fn the_choice_of_strength_makes_a_difference() {
        let peak = |rumble| Feel::new(Sound::Insert, false).scaled(rumble).peak();
        assert!(peak(Rumble::Light) < peak(Rumble::Medium));
        assert!(peak(Rumble::Medium) < peak(Rumble::Strong));
        assert_eq!(peak(Rumble::Strong), 1.0);
    }
}

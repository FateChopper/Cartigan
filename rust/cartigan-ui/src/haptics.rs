//! What every sound feels like: short beats that fall together with what you hear.
//!
//! The Thor has one motor that swings (an LRA). It can't change its pitch, but it starts and stops
//! within a few thousandths of a second. So the feel comes from rhythm, force and length.

use crate::audio::{HEAD, Sound};
use crate::prefs::{Rumble, Tact};

/// How one beat feels. Java has a primitive of Android for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Thin and crisp.
    Tick,
    /// Soft and dull.
    Low,
    /// A key that goes down.
    Click,
    /// Something heavy lands. Android's own takes 300 ms, so only [`Tact::Before`] has it.
    Thud,
    /// The hardest click there is, for a game that lands.
    Hit,
}

impl Kind {
    /// The number that `Haptics.java` knows it by.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Milliseconds and share of the force, for motors that only take a waveform.
    fn shape(self) -> &'static [(u32, f32)] {
        match self {
            Self::Tick => &[(10, 1.0)],
            Self::Low => &[(16, 0.6), (8, 0.25)],
            Self::Click => &[(14, 1.0), (8, 0.35)],
            Self::Thud => &[(26, 1.0), (14, 0.5), (14, 0.2)],
            Self::Hit => &[(18, 1.0)],
        }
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

/// Milliseconds and strength from 0 to 255, one after the other.
pub type Wave = Vec<(u32, u8)>;

/// Nothing weaker than this can be felt on a motor this small.
const FAINT: f32 = 0.18;
/// A step along a list, a press, and something that lands. Android asks for three levels at most,
/// and for steps between them that can be told apart.
const STEP: (Kind, f32) = (Kind::Tick, 0.6);
const PRESS: (Kind, f32) = (Kind::Click, 0.85);
const HIT: (Kind, f32) = (Kind::Hit, 1.0);

/// Milliseconds of rest before the next beat, or two of them feel like one.
const REST: u32 = 6;

impl Feel {
    fn of(beats: &[(u32, Kind, f32)]) -> Self {
        Self(beats.iter().map(|&(at, kind, force)| Beat { at, kind, force }).collect())
    }

    /// Beats that come faster and faster, or slower. `force` gets how far along it is, from 0 to 1.
    fn roll(
        &mut self,
        (from, to): (u32, u32),
        (first, last): (f32, f32),
        force: impl Fn(f32) -> f32,
    ) {
        let mut at = from as f32;
        while at < to as f32 {
            let t = (at - from as f32) / (to - from) as f32;
            self.0.push(Beat { at: at as u32, kind: Kind::Low, force: force(t) });
            at += first + (last - first) * t;
        }
    }

    /// The one that goes with a sound. The set of `clicks` has a rhythm of its own.
    pub fn new(sound: Sound, clicks: bool, touch: Tact) -> Self {
        if touch == Tact::Before { Self::before(sound, clicks) } else { Self::sharp(sound, clicks) }
    }

    /// One clean click for whatever is pressed or lands, and at most a light one before or after it.
    /// Android asks for 50 ms between two, because closer ones only buzz.
    fn sharp(sound: Sound, clicks: bool) -> Self {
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

    /// A step, a press, a switch and a game that goes in, to compare one set with another.
    pub fn sample(touch: Tact) -> Self {
        let parts = [(0, Sound::Move), (500, Sound::Key), (1000, Sound::On), (1600, Sound::Insert)];
        let beats = parts.into_iter().flat_map(|(from, sound)| {
            let feel = Self::new(sound, false, touch);
            feel.0.into_iter().map(move |beat| Beat { at: from + beat.at, ..beat })
        });
        Self(beats.collect())
    }

    /// As it was until 0.34.
    fn before(sound: Sound, clicks: bool) -> Self {
        use Kind::{Click, Low, Thud, Tick};
        match (sound, clicks) {
            (Sound::Move, _) => Self::of(&[(0, Tick, 0.4)]),
            (Sound::Type, _) => Self::of(&[(0, Tick, 0.55)]),
            (Sound::Toggle, _) => Self::of(&[(0, Tick, 0.8)]),
            // Onto something firm, and back into something soft.
            (Sound::On, _) => Self::of(&[(0, Tick, 0.45), (50, Click, 0.75)]),
            (Sound::Off, _) => Self::of(&[(0, Click, 0.55), (50, Low, 0.35)]),
            (Sound::Key, _) => Self::of(&[(0, Click, 0.6)]),
            (Sound::Row, false) => Self::of(&[(0, Low, 0.6), (40, Tick, 0.45)]),
            (Sound::Row, true) => Self::of(&[(0, Click, 0.5)]),
            (Sound::Bubble, false) => Self::of(&[(0, Low, 0.5), (50, Tick, 0.75)]),
            (Sound::Bubble, true) => Self::of(&[(0, Tick, 0.6), (32, Low, 0.5)]),
            (Sound::Game, false) => Self::of(&[(0, Click, 0.6), (65, Thud, 0.8)]),
            (Sound::Game, true) => Self::of(&[(0, Click, 0.7), (45, Click, 0.9)]),
            (Sound::Select, false) => Self::of(&[(0, Tick, 0.5), (55, Click, 0.65)]),
            (Sound::Select, true) => Self::of(&[(0, Click, 0.65), (32, Tick, 0.45)]),
            (Sound::Back, false) => Self::of(&[(0, Click, 0.5), (55, Low, 0.5)]),
            (Sound::Back, true) => Self::of(&[(0, Click, 0.6), (32, Low, 0.4)]),
            (Sound::Open, false) => Self::of(&[(20, Low, 0.4), (75, Click, 0.55)]),
            (Sound::Open, true) => Self::of(&[(0, Click, 0.55), (36, Low, 0.4)]),
            (Sound::Slide, false) => Self::of(&[(0, Low, 0.35), (32, Tick, 0.5)]),
            (Sound::Slide, true) => Self::of(&[(0, Low, 0.4), (70, Tick, 0.6)]),
            (Sound::Edge, false) => Self::of(&[(0, Low, 0.75), (75, Low, 0.55)]),
            (Sound::Edge, true) => Self::of(&[(0, Thud, 0.5)]),
            (Sound::Favorite, false) => {
                Self::of(&[(0, Tick, 0.4), (60, Tick, 0.5), (120, Tick, 0.65), (180, Click, 0.8)])
            }
            (Sound::Favorite, true) => Self::of(&[(0, Tick, 0.55), (60, Click, 0.75)]),
            (Sound::CaseOpen, false) => {
                Self::of(&[(30, Low, 0.35), (75, Tick, 0.45), (120, Tick, 0.55), (165, Click, 0.6)])
            }
            (Sound::CaseOpen, true) => Self::of(&[
                (0, Click, 0.75),
                (60, Low, 0.35),
                (110, Low, 0.4),
                (160, Low, 0.35),
                (240, Click, 0.6),
            ]),
            (Sound::CaseClose, false) => {
                Self::of(&[(0, Tick, 0.4), (45, Low, 0.4), (120, Click, 0.75)])
            }
            (Sound::CaseClose, true) => {
                Self::of(&[(0, Low, 0.35), (45, Low, 0.5), (90, Click, 0.85)])
            }
            // It slides along the rails and lands.
            (Sound::Insert, _) => {
                Self::of(&[(0, Low, 0.3), (38, Low, 0.45), (74, Low, 0.6), (110, Thud, 1.0)])
            }
            (Sound::PowerOn, _) => Self::of(&[(0, Tick, 0.5), (45, Click, 0.9)]),
            (Sound::Latch, _) => Self::of(&[(0, Click, 0.55), (120, Tick, 0.4)]),
            (Sound::Shut, _) => Self::of(&[(0, Low, 0.35), (60, Thud, 0.7)]),
            (Sound::Tray, _) => Self::of(&[(320, Click, 0.45)]),
            (Sound::Settle, _) => Self::of(&[(0, Low, 0.4), (60, Low, 0.2)]),
            // Every ridge of the rails, closer and stronger, then the weight of it, then a spring.
            (Sound::Slot, _) => Self::of(&[
                (0, Tick, 0.2),
                (48, Low, 0.25),
                (92, Low, 0.32),
                (132, Low, 0.4),
                (168, Low, 0.48),
                (202, Low, 0.56),
                (240, Thud, 1.0),
                (282, Tick, 0.4),
            ]),
            (Sound::Snap, _) => Self::of(&[(0, Low, 0.25), (50, Click, 0.9), (130, Tick, 0.6)]),
            (Sound::Seat, _) => Self::of(&[(0, Low, 0.4), (60, Tick, 0.55)]),
            (Sound::Floppy, _) => {
                let mut feel = Self::of(&[(0, Thud, 0.75)]);
                feel.0.extend(HEAD.map(|at| {
                    let at = (at * 1000.0).round() as u32;
                    Beat { at, kind: Tick, force: 0.45 }
                }));
                feel
            }
            (Sound::Eject, _) => {
                Self::of(&[(0, Click, 0.95), (45, Low, 0.5), (85, Low, 0.35), (130, Low, 0.2)])
            }
            (Sound::Welcome, false) => {
                Self::of(&[(50, Low, 0.3), (200, Low, 0.4), (350, Tick, 0.45), (500, Click, 0.55)])
            }
            // Stronger with every note, as the battery fills.
            (Sound::Charge, false) => {
                Self::of(&[(0, Low, 0.3), (130, Low, 0.4), (280, Tick, 0.5), (460, Click, 0.65)])
            }
            (Sound::Charge, true) => Self::of(&[(0, Click, 0.6), (60, Low, 0.35), (160, Low, 0.5)]),
            (Sound::Welcome, true) => Self::of(&[(0, Click, 0.5), (36, Low, 0.35)]),
        }
    }

    /// One notch of a slider. The further up, the stronger.
    pub fn notch(share: f32, touch: Tact) -> Self {
        let from = if touch == Tact::Before { 0.35 } else { 0.5 };
        Self::of(&[(0, Kind::Tick, from + 0.45 * share.clamp(0.0, 1.0))])
    }

    /// The same when a held direction brings it again, twelve times a second.
    pub fn again(mut self) -> Self {
        self.0.truncate(1);
        self.0.iter_mut().for_each(|beat| beat.force *= 0.6);
        self
    }

    /// A button that has to stay down until something gives way after `seconds`.
    pub fn hold(seconds: f64, touch: Tact) -> Self {
        if touch != Tact::Before {
            // Three clear steps, and then whatever gives way.
            let long = seconds * 1000.0;
            let steps = [(0.0, 0.5), (0.35, 0.7), (0.7, 0.95)];
            return Self::of(&steps.map(|(at, force)| ((at * long) as u32, Kind::Tick, force)));
        }
        let mut feel = Self::of(&[(0, Kind::Tick, 0.45)]);
        feel.roll((150, (seconds * 1000.0) as u32), (80.0, 34.0), |t| 0.15 + 0.6 * t);
        feel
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

    /// For a motor that can be told how strong to be.
    pub fn wave(&self) -> Wave {
        self.lay(|beat| {
            let level = |share: f32| {
                let force = FAINT + (1.0 - FAINT) * beat.force;
                (force * share * 255.0).round().clamp(1.0, 255.0) as u8
            };
            beat.kind.shape().iter().map(|&(long, share)| (long, level(share))).collect()
        })
    }

    /// For a motor that is only on or off. There a weak beat is a short one.
    pub fn bare(&self) -> Wave {
        self.lay(|beat| {
            let long: u32 = beat.kind.shape().iter().map(|(long, _)| long).sum();
            vec![((long as f32 * (0.4 + 0.6 * beat.force)).round() as u32, 255)]
        })
    }

    /// Puts the beats in a row, with rests between them.
    fn lay(&self, parts: impl Fn(&Beat) -> Wave) -> Wave {
        let (mut wave, mut now) = (Wave::new(), 0);
        for (index, beat) in self.0.iter().enumerate() {
            if beat.at > now {
                wave.push((beat.at - now, 0));
                now = beat.at;
            }
            let end = self.0.get(index + 1).map_or(u32::MAX, |next| next.at.saturating_sub(REST));
            for (long, level) in parts(beat) {
                let long = long.min(end.saturating_sub(now));
                if long > 0 {
                    wave.push((long, level));
                    now += long;
                }
            }
        }
        if !wave.is_empty() {
            // Ending at zero makes the driver brake the motor, so nothing rings on.
            wave.push((REST, 0));
        }
        wave
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{Manner, SAMPLE_RATE, render};

    fn all() -> Vec<(String, Feel)> {
        let mut all = Vec::new();
        for touch in Tact::ALL {
            all.push((format!("hold {touch:?}"), Feel::hold(0.65, touch)));
            all.push((format!("notch {touch:?}"), Feel::notch(1.0, touch)));
            all.push((format!("sample {touch:?}"), Feel::sample(touch)));
            for (sound, clicks) in Sound::ALL.into_iter().flat_map(|s| [(s, false), (s, true)]) {
                all.push((
                    format!("{sound:?} {clicks} {touch:?}"),
                    Feel::new(sound, clicks, touch),
                ));
            }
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
                let beats = Tact::ALL.map(|touch| Feel::new(sound, clicks, touch).0);
                for beat in beats.concat() {
                    let from = 2 * (beat.at * SAMPLE_RATE / 1000) as usize;
                    let heard = loud(from, from + 2 * SAMPLE_RATE as usize * 30 / 1000);
                    assert!(heard > 0.005, "{sound:?} {clicks} is silent at {beat:?}: {heard}");
                }
            }
        }
    }

    #[test]
    fn each_kind_of_button_feels_different() {
        let kinds =
            [Sound::Bubble, Sound::Game, Sound::Row, Sound::Key, Sound::Toggle, Sound::Back];
        for clicks in [false, true] {
            for (index, one) in kinds.iter().enumerate() {
                for other in &kinds[index + 1..] {
                    let felt = |sound| Feel::new(sound, clicks, Tact::Before);
                    assert_ne!(felt(*one), felt(*other), "{one:?}");
                }
            }
        }
    }

    #[test]
    fn sharp_beats_never_run_into_each_other() {
        for (name, feel) in all() {
            if name.contains("Before") {
                continue;
            }
            for beat in &feel.0 {
                assert!(!matches!(beat.kind, Kind::Low | Kind::Thud), "{name} is dull: {beat:?}");
                assert!(beat.force >= 0.5, "{name} is faint: {beat:?}");
            }
            assert!(feel.0.windows(2).all(|pair| pair[1].at >= pair[0].at + 50), "{name} buzzes");
            let long = if name.contains("sample") { 9 } else { 6 };
            assert!(feel.0.len() <= long, "{name} has {} beats", feel.0.len());
        }
        // Three levels that can be told apart, and more of each than before.
        let peak = |sound, touch| Feel::new(sound, false, touch).peak();
        for touch in [Tact::Crisp, Tact::Clicks] {
            let levels = [Sound::Move, Sound::Key, Sound::Insert].map(|sound| peak(sound, touch));
            assert!(levels[0] * 1.4 < levels[1] && levels[1] < levels[2], "{levels:?}");
            for sound in [Sound::Move, Sound::Key, Sound::Row, Sound::Select, Sound::Back] {
                assert!(peak(sound, touch) > peak(sound, Tact::Before), "{sound:?}");
            }
        }
    }

    #[test]
    fn waves_keep_the_rhythm_and_rest_between_beats() {
        for (name, feel) in all() {
            for wave in [feel.wave(), feel.bare()] {
                let (mut now, mut starts, mut rests) = (0, Vec::new(), true);
                for &(long, level) in &wave {
                    assert!(long > 0, "{name}");
                    if level > 0 && rests {
                        starts.push(now);
                    }
                    rests = level == 0;
                    now += long;
                }
                assert!(rests, "{name} doesn't brake");
                let beats: Vec<u32> = feel.0.iter().map(|beat| beat.at).collect();
                assert_eq!(starts, beats, "{name}");
            }
        }
        assert!(Feel::default().wave().is_empty());
    }

    #[test]
    fn the_choice_of_strength_makes_a_difference() {
        let peak = |rumble| Feel::new(Sound::Insert, false, Tact::Crisp).scaled(rumble).peak();
        assert!(peak(Rumble::Light) < peak(Rumble::Medium));
        assert!(peak(Rumble::Medium) < peak(Rumble::Strong));
        assert_eq!(peak(Rumble::Strong), 1.0);
    }
}

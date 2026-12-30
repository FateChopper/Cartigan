//! Short interface sounds, made the first time they are heard.

use crate::instruments::{Chance, Frame, Note};
use crate::room::{Room, soften};
use crate::strikes;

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

pub(crate) struct Synth {
    out: Vec<Frame>,
    pub(crate) chance: Chance,
    /// Semitones for the chimes, and a hair for everything.
    pub(crate) tuning: f32,
    pub(crate) bend: f32,
}

impl Synth {
    pub(crate) fn add(&mut self, start: f32, index: usize, value: Frame) {
        let at = (start * RATE) as usize + index;
        if at >= self.out.len() {
            self.out.resize(at + 1, [0.0; 2]);
        }
        self.out[at][0] += value[0];
        self.out[at][1] += value[1];
    }

    pub(crate) fn note(&mut self, start: f32, mut note: Note) {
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
}

/// Pairs of left and right samples of a sound, from -1 to 1. The games themselves always sound like
/// plastic, springs and motors. For everything else there are warm chimes, or clicks.
pub fn render(sound: Sound, manner: Manner) -> Vec<f32> {
    let clicks = manner.clicks || !sound.is_chime();
    let mut chance = Chance::new((manner.take * Sound::ALL.len() + sound as usize) as u32);
    let bend = if manner.take == 0 { 0.0 } else { 0.05 * chance.next() };
    let mut s = Synth { out: Vec::new(), chance, tuning: manner.tuning as f32, bend };
    if clicks {
        strikes::plastic(&mut s, sound)
    } else {
        strikes::tone(&mut s, sound)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruments::sine;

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

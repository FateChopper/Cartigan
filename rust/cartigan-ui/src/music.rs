//! Original scores, played note by note: R370's three, and three more. No recordings.

use std::f32::consts::{FRAC_PI_2, SQRT_2, TAU};

use crate::audio::SAMPLE_RATE;
use crate::room::{Room, Warmth, soften};

pub const TRACKS: [&str; 6] =
    ["Low Tide", "Paper Kite", "Night Ferry", "Plaza Morning", "Bubble Shop", "Star Map"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Cloud,
    Keys,
    Harp,
}

struct Score {
    /// Semitones from C.
    key: f32,
    bpm: f64,
    swing: f64,
    style: Style,
    harmony: &'static str,
    /// Bars of eighth notes. A digit is a step of the scale and a dot is a breath.
    lead: &'static str,
}

const SCORES: [Score; 6] = [
    Score {
        key: 0.0,
        bpm: 78.0,
        swing: 0.027,
        style: Style::Cloud,
        harmony: "Fmaj7 C/E Dm9 Am9 G6 Cmaj9 Fmaj7 G9sus Am9 Em Fmaj7 C/E Dm9 G9 C6 Cmaj9",
        lead: "6..5..3. ..2...3. 4.6...5. 3....... 2..5..7. 8...3... 6..5.3.. 2....... 3...6..8 7.5..... 6..4..3. 2.3..... 4...6... 5..2.... 1....3.. ........",
    },
    Score {
        key: 3.0,
        bpm: 107.0,
        swing: 0.084,
        style: Style::Keys,
        harmony: "C6 Fmaj7 C/E G6 Am9 Dm9 Gsus G9 Cmaj9 Em Fmaj7 Dm9 Am G/B C6 G9sus",
        lead: "3.5..8.. 6...5..4 3.2..1.. 2....5.. 6.8..9.. 8..6..4. 5....... ...2..5. 8.7..5.. 3...2... 4.6..8.. 9..8.... 6.5..3.. 2..5..7. 8....... ..2...5.",
    },
    Score {
        key: -3.0,
        bpm: 69.0,
        swing: 0.012,
        style: Style::Harp,
        harmony: "Am9 Em Fmaj7 Cmaj9 Dm9 Am G6 G9 Am9 G/B Cmaj7 C6 Fmaj7 Dm9 Em E7",
        lead: "6..3.. 5..... 4.3.1. ..2.3. 4....2 3.1... 2..5.. ....7. 8..6.. 7..5.. 3..7.. 6..... 4..3.. 2.4.6. 5...3. ....3.",
    },
    Score {
        key: 5.0,
        bpm: 116.0,
        swing: 0.06,
        style: Style::Keys,
        harmony: "C6 Am9 Dm9 G9 Cmaj7 C/E Fmaj7 Gsus Am9 Em Fmaj7 C/E Dm9 G9sus G9 C6",
        lead: "5.35.8.. 7.6.5... 4.46.8.. 7.5.2... 3.5.8.7. 5...3.5. 6.4.6.8. 5....... 8.7.6.5. 3...5... 6.5.4.3. 5...3... 2.4.6.5. 4...2... 5.4.2.7. 8.......",
    },
    Score {
        key: -2.0,
        bpm: 126.0,
        swing: 0.12,
        style: Style::Keys,
        harmony: "Fmaj7 Em Dm9 C6 Fmaj7 G9 Em Am9 Dm9 G9sus C6 Am Dm9 G/B C6 G9",
        lead: "..6.6.8. 7..5.... ..4.4.6. 5..3.... 6.6.8.9. 7.5..... ..5.7.8. 6....... 4.4.6.5. 4..2.... 3.5.8.5. 6..5.... 4.3.2.4. 7..5.... 8..5.3.. 2.5.....",
    },
    Score {
        key: 2.0,
        bpm: 66.0,
        swing: 0.01,
        style: Style::Cloud,
        harmony: "Am9 Fmaj7 Cmaj9 G6 Am9 Dm9 Fmaj7 G9sus C/E Fmaj7 Am Em Dm9 Fmaj7 G9 Cmaj9",
        lead: "3...6... 8...5... 7...3... 2....... 3...6... 9...8... 6...4... 5....... 5..3..8. 6....... 3..6..5. 7....... 4..2..6. 5...4... 2...7... 8.......",
    },
];

/// A root and three notes above it, in semitones.
fn chord(name: &str) -> [f32; 4] {
    match name {
        "C6" => [-24.0, -3.0, 2.0, 4.0],
        "C/E" => [-20.0, -5.0, 0.0, 4.0],
        "Dm9" => [-22.0, -7.0, 0.0, 4.0],
        "Em" => [-20.0, -5.0, -1.0, 2.0],
        "E7" => [-20.0, -4.0, -1.0, 2.0],
        "Am" => [-15.0, -5.0, 0.0, 4.0],
        "Am9" => [-15.0, -5.0, -1.0, 0.0],
        "Fmaj7" => [-19.0, -3.0, 0.0, 4.0],
        "Gsus" => [-17.0, -5.0, 0.0, 2.0],
        "G6" => [-17.0, -1.0, 2.0, 4.0],
        "G9" => [-17.0, -7.0, -3.0, -1.0],
        "G9sus" => [-17.0, -7.0, -3.0, 0.0],
        "G/B" => [-25.0, -5.0, -1.0, 2.0],
        "Cmaj7" => [-24.0, -5.0, -1.0, 4.0],
        "Cmaj9" => [-24.0, -1.0, 2.0, 4.0],
        _ => [-24.0, -5.0, 2.0, 4.0],
    }
}

const SCALE: [f32; 13] = [0.0, 0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0, 14.0, 16.0, 17.0, 19.0];

/// Eighth notes in a bar, and in the whole track, which is played twice with small changes.
pub(crate) fn bpm(track: usize) -> f64 {
    SCORES[track % SCORES.len()].bpm
}

fn size(score: &Score) -> (usize, usize) {
    let bar = score.lead.find(' ').unwrap_or(8);
    (bar, 2 * bar * score.lead.split(' ').count())
}

/// Seconds that a track lasts before it starts over.
pub fn duration(track: usize) -> f64 {
    let score = &SCORES[track % SCORES.len()];
    size(score).1 as f64 * 30.0 / score.bpm
}

/// What should be playing. The platform hands it to its [`Player`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tune {
    pub track: usize,
    /// Seconds into the track.
    pub at: f64,
    /// Loudness from 0 to 1.
    pub volume: f32,
}

/// What is left of the knock after one sample. It is gone after a sixth of a second.
const KNOCK: f32 = 0.999_54;

struct Tone {
    /// Samples until it starts.
    wait: u32,
    age: u32,
    length: u32,
    attack: u32,
    /// Where the first, faster half of the decay ends.
    bend: u32,
    peak: f32,
    /// How much is left after each sample, in both halves of the decay.
    fall: [f32; 2],
    level: f32,
    phase: f32,
    step: f32,
    /// The overtone and how fast it fades.
    shine: f32,
    fade: f32,
    high: f32,
    /// A second string, a hair off, that makes long notes wide.
    twin: Option<f32>,
    /// How far off it is.
    apart: f32,
    /// The soft knock of a mallet at the very start: how loud it is, and where in its wave.
    knock: (f32, f32),
    /// How much of it reaches the left and the right.
    side: (f32, f32),
}

impl Tone {
    fn new(note: f32, wait: f64, length: f64, peak: f32, attack: f64, shine: f32) -> Self {
        let rate = f64::from(SAMPLE_RATE);
        let samples = |seconds: f64| (seconds * rate).max(1.0) as u32;
        let hz = 261.625_58 * 2f32.powf(note / 12.0);
        let bend = attack + (length - attack) * 0.45;
        let fall =
            |from: f32, to: f32, seconds: f64| (to / from).powf(1.0 / samples(seconds) as f32);
        Self {
            wait: (wait * rate).max(0.0) as u32,
            age: 0,
            length: samples(length),
            attack: samples(attack),
            bend: samples(bend),
            peak,
            fall: [fall(1.0, 0.23, bend - attack), fall(peak * 0.23, 0.000_01, length - bend)],
            level: 0.0,
            phase: 0.0,
            step: hz / SAMPLE_RATE as f32,
            shine,
            fade: if shine > 0.0 { fall(shine, 0.0001, length * 0.47) } else { 0.0 },
            high: 0.0,
            twin: (note > -9.0).then_some(if attack > 0.03 { 0.25 } else { 0.0 }),
            apart: if attack > 0.03 { 1.0024 } else { 1.0014 },
            knock: (if note > -9.0 && attack < 0.02 { 0.11 } else { 0.0 }, 0.0),
            side: {
                // Low notes stay in the middle, and the others have places of their own.
                let place = if note < -9.0 { 0.0 } else { (note * 0.91).sin() * 0.5 };
                let angle = (place + 1.0) * FRAC_PI_2 / 2.0;
                (angle.cos() * SQRT_2, angle.sin() * SQRT_2)
            },
        }
    }

    fn next(&mut self) -> (f32, f32) {
        if self.wait > 0 {
            self.wait -= 1;
            return (0.0, 0.0);
        }
        self.age += 1;
        self.level = if self.age <= self.attack {
            self.peak * self.age as f32 / self.attack as f32
        } else {
            self.level * self.fall[usize::from(self.age > self.bend)]
        };
        self.phase = (self.phase + self.step).fract();
        let mut wave = (self.phase * TAU).sin();
        if self.shine > 0.0002 {
            self.high = (self.high + self.step * 2.002).fract();
            wave += (self.high * TAU).sin() * self.shine;
            self.shine *= self.fade;
        }
        let (knock, at) = &mut self.knock;
        if *knock > 0.0003 {
            *at = (*at + self.step * 3.99).fract();
            wave += (*at * TAU).sin() * *knock;
            *knock *= KNOCK;
        }
        let (left, right) = self.side;
        let Some(twin) = &mut self.twin else {
            return (wave * self.level * left, wave * self.level * right);
        };
        *twin = (*twin + self.step * self.apart).fract();
        let other = (*twin * TAU).sin();
        let part = self.level * 0.72;
        ((wave + 0.6 * other) * part * left, (wave - 0.6 * other) * part * right)
    }
}

/// One track that plays, with its own fade.
struct Bed {
    track: usize,
    step: usize,
    /// Samples until the next eighth note.
    until: f64,
    tones: Vec<Tone>,
    /// Brushes on a drum: samples until each starts or its place, and how loud it is.
    brushes: Vec<(i32, f32)>,
    /// From 0 to 1, and how much it changes with each sample.
    fade: f32,
    change: f32,
}

impl Bed {
    /// Adds what happens on one eighth note.
    fn beat(&mut self, chords: &[[f32; 4]], lead: &[&[u8]]) {
        let score = &SCORES[self.track];
        let (n, whole) = size(score);
        let unit = 30.0 / score.bpm;
        let j = self.step % n;
        let bar = (self.step / n) % lead.len();
        let answer = self.step >= whole / 2;
        let late = if j % 2 == 1 { unit * score.swing } else { 0.0 };
        let chord = chords[bar];
        let float = score.style != Style::Keys;
        let key = score.key;
        let mut hit = |pitch: f32, time: f64, length: f64, peak: f32, attack: f64, shine: f32| {
            self.tones.push(Tone::new(
                key + pitch,
                late + time,
                length * unit,
                peak,
                attack,
                shine,
            ));
        };
        if j == 0 || j == if n == 6 { 4 } else { 5 } {
            let base = chord[0];
            let pitch = match j {
                0 => 0.0,
                _ if base >= -16.0 => -5.0,
                _ => 7.0,
            };
            let (length, peak) = if j > 0 { (2.35, 0.064) } else { (3.55, 0.105) };
            hit(base + pitch, 0.0, length, peak, 0.014, 0.18);
        }
        let pattern: &[u8] = match (n, float, bar % 2) {
            (6, ..) => b"..x.x.",
            (_, true, _) => b"x....x..",
            (_, _, 1) => b"..x..x..",
            _ => b"x..x..x.",
        };
        if pattern[j] == b'x' {
            for (k, note) in chord.iter().enumerate().skip(1) {
                let up = if answer && k == 1 && bar % 2 == 1 { 12.0 } else { 0.0 };
                let length = if float {
                    4.8
                } else if j > 0 {
                    2.15
                } else {
                    3.2
                };
                let (peak, attack) = if float { (0.021, 0.055) } else { (0.026, 0.009) };
                hit(note + up, k as f64 * 0.009, length, peak, attack, 0.13);
            }
        }
        let degree = lead[bar][j];
        if degree != b'.' {
            let note = SCALE[usize::from(degree - b'0')] + if float { 12.0 } else { 0.0 };
            let length = if float { 4.3 } else { 3.25 };
            let attack = if float { 0.033 } else { 0.008 };
            hit(note, 0.005, length, if j > 0 { 0.049 } else { 0.057 }, attack, 0.19);
            if (answer || float) && j == 0 {
                hit(note - 12.0, 0.022, length * 0.92, 0.024, 0.019, 0.12);
            }
            if j == n - 3 && bar % 2 == 0 {
                hit(note, 0.9 * unit, 1.85, 0.015, 0.015, 0.2);
            }
        } else if (score.style == Style::Harp || answer) && j % 2 == 1 {
            hit(chord[1 + (j + bar) % 3] + 12.0, 0.012, 2.4, 0.014, 0.008, 0.13);
        }
        if !float {
            if j == 0 {
                hit(-26.0, 0.0, 0.47, 0.054, 0.003, 0.0);
            }
            if j == 2 || j == 6 {
                hit(7.0, 0.006, 0.16, 0.015, 0.002, 0.23);
            }
            if j % 2 == 1 || j == 2 {
                let wait = -(late * f64::from(SAMPLE_RATE)) as i32;
                self.brushes.push((wait, if j == 2 { 0.011 } else { 0.004 }));
            }
        }
        self.until += unit * f64::from(SAMPLE_RATE);
        self.step = (self.step + 1) % whole;
    }
}

/// Makes the sound, a block at a time, on the thread that plays it.
pub struct Player {
    beds: Vec<Bed>,
    chords: Vec<Vec<[f32; 4]>>,
    lead: Vec<Vec<&'static [u8]>>,
    brush: Vec<f32>,
    volume: f32,
    target: f32,
    room: Room,
    warmth: [Warmth; 2],
}

/// How much of the room is heard next to the notes themselves.
const AIR: f32 = 0.34;
/// The scores are written quietly.
const GAIN: f32 = 1.7;

impl Default for Player {
    fn default() -> Self {
        let mut seed = 714i32;
        let mut before = 0.0;
        let count = SAMPLE_RATE as usize * 18 / 100;
        let brush = (0..count)
            .map(|i| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let value = seed as f32 / 2_147_483_648.0;
                let out = (value - before) * (-5.0 * i as f32 / count as f32).exp();
                before = value;
                out
            })
            .collect();
        Self {
            beds: Vec::new(),
            chords: SCORES.iter().map(|s| s.harmony.split(' ').map(chord).collect()).collect(),
            lead: SCORES.iter().map(|s| s.lead.split(' ').map(str::as_bytes).collect()).collect(),
            brush,
            volume: 0.0,
            target: 0.0,
            room: Room::new(0.82),
            warmth: Default::default(),
        }
    }
}

impl Player {
    /// Plays something else, or fades out. The same track at another volume just goes on.
    pub fn set(&mut self, tune: Option<Tune>, seek: bool) {
        let rate = SAMPLE_RATE as f32;
        let current = self.beds.iter().rposition(|bed| bed.change >= 0.0);
        let same = |tune: Tune| current.is_some_and(|at| self.beds[at].track == tune.track);
        if let Some(tune) = tune {
            self.target = tune.volume.clamp(0.0, 1.0);
            if self.beds.is_empty() {
                self.volume = self.target;
            }
            if same(tune) && !seek {
                return;
            }
        }
        let leave = match tune {
            None => 0.055,
            Some(_) if seek => 0.04,
            Some(_) => 0.85,
        };
        let crossing = !self.beds.is_empty();
        for bed in &mut self.beds {
            bed.change = bed.change.min(0.0).min(-1.0 / (leave * rate));
        }
        // At most two tracks at a time. The older one stops short of silence only while hurrying.
        while self.beds.len() > 2 {
            self.beds.remove(0);
        }
        let Some(tune) = tune else { return };
        let track = tune.track % SCORES.len();
        let unit = 30.0 / SCORES[track].bpm;
        let step = (tune.at.max(0.0) / unit).round() as usize % size(&SCORES[track]).1;
        let enter = if seek {
            0.04
        } else if crossing {
            0.85
        } else {
            0.28
        };
        self.beds.push(Bed {
            track,
            step,
            until: 0.0,
            tones: Vec::new(),
            brushes: Vec::new(),
            fade: 0.0,
            change: 1.0 / (enter * rate),
        });
    }

    /// Fills `out` with pairs of left and right samples. Returns whether anything still plays.
    pub fn fill(&mut self, out: &mut [f32]) -> bool {
        let ease = 1.0 - (-1.0 / (0.026 * SAMPLE_RATE as f32)).exp();
        for pair in out.chunks_exact_mut(2) {
            let mut sum = (0.0, 0.0);
            for bed in &mut self.beds {
                if bed.until <= 0.0 {
                    bed.beat(&self.chords[bed.track], &self.lead[bed.track]);
                }
                bed.until -= 1.0;
                let mut own = (0.0, 0.0);
                for tone in &mut bed.tones {
                    let (left, right) = tone.next();
                    own = (own.0 + left, own.1 + right);
                }
                for (at, level) in &mut bed.brushes {
                    if let Some(sample) = usize::try_from(*at).ok().and_then(|i| self.brush.get(i))
                    {
                        own = (own.0 + sample * *level * 0.8, own.1 + sample * *level * 1.2);
                    }
                    *at += 1;
                }
                bed.fade = (bed.fade + bed.change).clamp(0.0, 1.0);
                let fade = (bed.fade * FRAC_PI_2).sin();
                sum = (sum.0 + own.0 * fade, sum.1 + own.1 * fade);
            }
            self.volume += (self.target - self.volume) * ease;
            let level = self.volume * GAIN;
            let (left, right) = (sum.0 * level, sum.1 * level);
            let (near, far) = self.room.next(left, right);
            let [one, other] = &mut self.warmth;
            pair[0] = soften(one.next(left + near * AIR));
            pair[1] = soften(other.next(right + far * AIR));
        }
        for bed in &mut self.beds {
            bed.tones.retain(|tone| tone.age < tone.length);
            let count = self.brush.len() as i32;
            bed.brushes.retain(|(at, _)| *at < count);
        }
        self.beds.retain(|bed| bed.fade > 0.0 || bed.change > 0.0);
        !self.beds.is_empty() || !self.room.is_quiet()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loudest(player: &mut Player, seconds: f32) -> f32 {
        let mut block = vec![0.0; (seconds * SAMPLE_RATE as f32) as usize * 2];
        for part in block.chunks_mut(2048) {
            player.fill(part);
        }
        block.iter().fold(0.0, |loud, v| v.abs().max(loud))
    }

    #[test]
    fn every_track_plays_whole_and_never_clips() {
        for (track, score) in SCORES.iter().enumerate() {
            let mut player = Player::default();
            player.set(Some(Tune { track, at: 0.0, volume: 1.0 }), false);
            let loud = loudest(&mut player, duration(track) as f32 + 1.0);
            assert_eq!(score.lead.split(' ').count(), score.harmony.split(' ').count());
            assert!(score.lead.split(' ').all(|bar| bar.len() == size(score).0), "{track}");
            let mut part = vec![0.0; 20 * SAMPLE_RATE as usize];
            player.set(Some(Tune { track, at: 20.0, volume: 1.0 }), true);
            player.fill(&mut part);
            let harsh = crate::room::harshness(&part);
            assert!(harsh < 0.06, "{track} is shrill: {harsh}");
            assert!((0.15..0.9).contains(&loud), "{track}: {loud}");
        }
    }

    #[test]
    fn a_track_lasts_as_long_as_in_r370() {
        assert_eq!(duration(0).round(), 98.0);
        assert_eq!(size(&SCORES[2]), (6, 192));
    }

    #[test]
    fn it_fades_out_and_stops() {
        let mut player = Player::default();
        player.set(Some(Tune { track: 1, at: 20.0, volume: 0.6 }), false);
        assert!(loudest(&mut player, 1.0) > 0.05);
        player.set(Some(Tune { track: 2, at: 0.0, volume: 0.6 }), false);
        assert_eq!(player.beds.len(), 2);
        loudest(&mut player, 1.0);
        assert_eq!(player.beds.len(), 1);
        player.set(None, false);
        loudest(&mut player, 4.0);
        assert!(!player.fill(&mut [0.0; 512]));
        assert!(loudest(&mut player, 0.1) < 0.001);
    }
}

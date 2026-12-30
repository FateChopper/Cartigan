//! Plays Cartigan's own songs note by note. No recordings. What they are made of is in
//! [`crate::scores`] and [`crate::plaza`], and who plays them in [`crate::band`].

use std::f32::consts::FRAC_PI_2;

use crate::audio::SAMPLE_RATE;
use crate::band::{self, Piece};
use crate::instruments::{Chance, Drum, Frame, Note, Stroke, ears};
use crate::room::{Room, soften};
use crate::{plaza, scores};

pub const TRACKS: [&str; 6] =
    ["Low Tide", "Paper Kite", "Night Ferry", "Plaza Morning", "Bubble Shop", "Star Map"];

/// The songs of places that are still to come: the theme store, the game store and Pocket Plaza.
/// The [`Player`] knows them by the numbers after [`TRACKS`].
pub const PLACES: [&str; 3] = ["Fresh Paint", "Window Light", "Small Parade"];

/// Every song, first [`TRACKS`] and then [`PLACES`].
const SONGS: [&Piece; TRACKS.len() + PLACES.len()] = [
    &scores::LOW_TIDE,
    &scores::PAPER_KITE,
    &scores::NIGHT_FERRY,
    &plaza::PLAZA_MORNING,
    &scores::BUBBLE_SHOP,
    &scores::STAR_MAP,
    &scores::FRESH_PAINT,
    &scores::WINDOW_LIGHT,
    &scores::SMALL_PARADE,
];

fn song(track: usize) -> &'static Piece {
    SONGS[track % SONGS.len()]
}

pub(crate) fn bpm(track: usize) -> f64 {
    song(track).bpm
}

/// Seconds that a track lasts before it starts over.
pub fn duration(track: usize) -> f64 {
    let song = song(track);
    song.size() as f64 * song.unit()
}

/// Semitones to move the chimes by, so they fit the track. They are written in A, and use only five
/// notes. Those five also fit the keys a fourth and a fifth away, so the way is never far.
pub fn tuning(track: usize) -> i32 {
    let key = song(track).key as i32;
    let way = |fits: i32| (key + fits + 3 + 6).rem_euclid(12) - 6;
    [0, 5, 7].into_iter().map(way).min_by_key(|way| way.abs()).unwrap_or(0)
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

/// A stroke on a drum: which, the samples until it starts or its place, and its loudness.
struct Hit {
    drum: Drum,
    at: i32,
    gain: Frame,
}

/// How many samples are made at once.
const BLOCK: usize = 128;

/// Repeats what goes in from one side to the other, softer and duller each time.
struct Echo {
    held: Vec<Frame>,
    at: usize,
    dull: Frame,
}

impl Echo {
    fn next(&mut self, value: Frame) -> Frame {
        let old = self.held[self.at];
        for (dull, old) in self.dull.iter_mut().zip(old) {
            *dull += (old - *dull) * 0.3;
        }
        let back = self.dull.map(|v| if v.abs() < 1e-9 { 0.0 } else { v * 0.42 });
        self.held[self.at] = [0.5 * (value[0] + value[1]) + back[1], back[0]];
        self.at = (self.at + 1) % self.held.len();
        old
    }
}

/// One track that plays, with its own fade.
struct Bed {
    track: usize,
    step: usize,
    /// Samples until the next eighth note.
    until: f64,
    notes: Vec<Note>,
    hits: Vec<Hit>,
    echo: Echo,
    /// From 0 to 1, and how much it changes with each sample.
    fade: f32,
    change: f32,
}

/// Takes down what is played on one eighth note.
pub(crate) struct Desk<'a> {
    notes: &'a mut Vec<Note>,
    hits: &'a mut Vec<Hit>,
    pub(crate) chance: Chance,
    key: f32,
    /// How loud the whole song is.
    level: f32,
    /// Seconds that this eighth note comes late.
    late: f64,
}

impl Desk<'_> {
    /// Nobody plays exactly on time or equally hard.
    pub(crate) fn stroke(
        &mut self,
        note: f32,
        wait: f64,
        hold: f64,
        level: f32,
        place: f32,
    ) -> Stroke {
        let loose = 0.004 + 0.004 * self.chance.next();
        let force = (0.55 + 0.25 * self.chance.next()).clamp(0.0, 1.0);
        Stroke {
            note: self.key + note,
            wait: (self.late + wait) as f32 + loose,
            hold: hold as f32,
            level: self.level * level * (0.85 + 0.3 * force),
            force,
            place,
        }
    }

    pub(crate) fn add(&mut self, mut note: Note, room: f32, echo: f32) {
        note.send = [room, echo];
        self.notes.push(note);
    }

    pub(crate) fn hit(&mut self, drum: Drum, wait: f64, level: f32, place: f32) {
        let level = self.level * level * (1.0 + 0.16 * self.chance.next());
        let at = -((self.late + wait) * f64::from(SAMPLE_RATE)) as i32;
        self.hits.push(Hit { drum, at, gain: ears(place).map(|ear| ear * level) });
    }
}

impl Bed {
    fn new(track: usize, step: usize, seconds: f32) -> Self {
        // Three sixteenths, so the echo falls between the notes.
        let echo = (1.5 * song(track).unit() * f64::from(SAMPLE_RATE)) as usize;
        Self {
            track,
            step,
            until: 0.0,
            notes: Vec::new(),
            hits: Vec::new(),
            echo: Echo { held: vec![[0.0; 2]; echo], at: 0, dull: [0.0; 2] },
            fade: 0.0,
            change: 1.0 / (seconds * SAMPLE_RATE as f32),
        }
    }

    /// Adds what happens on one eighth note.
    fn beat(&mut self) {
        let song = song(self.track);
        let unit = song.unit();
        let mut desk = Desk {
            notes: &mut self.notes,
            hits: &mut self.hits,
            chance: Chance::new((self.track * 4096 + self.step) as u32),
            key: song.key,
            level: song.level,
            late: if self.step % song.bar % 2 == 1 { unit * song.swing } else { 0.0 },
        };
        band::play(song, &mut desk, self.step);
        self.until += unit * f64::from(SAMPLE_RATE);
        self.step = (self.step + 1) % song.size();
    }

    /// Adds its next samples to what is heard directly and to what goes into the room.
    fn fill(&mut self, kit: &[Vec<f32>], dry: &mut [Frame], wet: &mut [Frame]) {
        let mut done = 0;
        while done < dry.len() {
            if self.until <= 0.0 {
                self.beat();
            }
            let count = (dry.len() - done).min(self.until.ceil() as usize);
            self.until -= count as f64;
            let range = done..done + count;
            self.block(kit, &mut dry[range.clone()], &mut wet[range]);
            done += count;
        }
    }

    fn block(&mut self, kit: &[Vec<f32>], dry: &mut [Frame], wet: &mut [Frame]) {
        let count = dry.len();
        let mut own = [[0.0f32; 2]; BLOCK];
        let mut room = [[0.0f32; 2]; BLOCK];
        let mut echo = [[0.0f32; 2]; BLOCK];
        let mut one = [[0.0f32; 2]; BLOCK];
        self.notes.retain_mut(|note| {
            let on = note.fill(&mut one[..count]);
            let [near, far] = note.send;
            for index in 0..count {
                for ear in 0..2 {
                    let value = one[index][ear];
                    own[index][ear] += value;
                    room[index][ear] += value * near;
                    echo[index][ear] += value * far;
                }
            }
            on
        });
        self.hits.retain_mut(|hit| {
            let samples = &kit[hit.drum as usize];
            // Quick noise would leave a hiss behind in the room.
            let deep = match hit.drum {
                Drum::Heart => 0.04,
                Drum::Shaker | Drum::Cabasa | Drum::Wash => 0.05,
                _ => 0.16,
            };
            for index in 0..count {
                let place = usize::try_from(hit.at + index as i32).ok();
                if let Some(sample) = place.and_then(|place| samples.get(place)) {
                    for ear in 0..2 {
                        own[index][ear] += sample * hit.gain[ear];
                        room[index][ear] += sample * hit.gain[ear] * deep;
                    }
                }
            }
            hit.at += count as i32;
            hit.at < samples.len() as i32
        });
        for index in 0..count {
            let back = self.echo.next(echo[index]);
            self.fade = (self.fade + self.change).clamp(0.0, 1.0);
            let fade = (self.fade * FRAC_PI_2).sin();
            for ear in 0..2 {
                dry[index][ear] += (own[index][ear] + back[ear]) * fade;
                wet[index][ear] += (room[index][ear] + back[ear] * 0.4) * fade;
            }
        }
    }
}

/// Makes the sound, a block at a time, on the thread that plays it.
pub struct Player {
    beds: Vec<Bed>,
    /// The samples of every [`Drum`].
    kit: Vec<Vec<f32>>,
    volume: f32,
    target: f32,
    room: Room,
}

/// How much of the room is heard next to the notes themselves.
const AIR: f32 = 0.9;
/// The scores are written quietly.
const GAIN: f32 = 1.17;

impl Default for Player {
    fn default() -> Self {
        Self {
            beds: Vec::new(),
            kit: Drum::ALL.map(Drum::samples).into(),
            volume: 0.0,
            target: 0.0,
            room: Room::new(1.0, 1.9, 0.5),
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
        let track = tune.track % SONGS.len();
        let (unit, whole) = (song(track).unit(), song(track).size());
        let step = (tune.at.max(0.0) / unit).round() as usize % whole;
        let enter = if seek {
            0.04
        } else if crossing {
            0.85
        } else {
            0.28
        };
        self.beds.push(Bed::new(track, step, enter));
    }

    /// Fills `out` with pairs of left and right samples. Returns whether anything still plays.
    pub fn fill(&mut self, out: &mut [f32]) -> bool {
        let ease = 1.0 - (-1.0 / (0.026 * SAMPLE_RATE as f32)).exp();
        for part in out.chunks_mut(2 * BLOCK) {
            let count = part.len() / 2;
            let (mut dry, mut wet) = ([[0.0f32; 2]; BLOCK], [[0.0f32; 2]; BLOCK]);
            for bed in &mut self.beds {
                bed.fill(&self.kit, &mut dry[..count], &mut wet[..count]);
            }
            self.beds.retain(|bed| bed.fade > 0.0 || bed.change > 0.0);
            for (pair, (dry, wet)) in part.chunks_exact_mut(2).zip(dry.iter().zip(&wet)) {
                self.volume += (self.target - self.volume) * ease;
                let level = self.volume * GAIN;
                let (left, right) = self.room.next(wet[0] * level, wet[1] * level);
                pair[0] = soften(dry[0] * level + left * AIR);
                pair[1] = soften(dry[1] * level + right * AIR);
            }
        }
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

    /// The start of every part, where the most happens at once, and the way into the next.
    fn plays_well(track: usize, song: &Piece) {
        let mut player = Player::default();
        let bar = song.bar as f64 * song.unit();
        let mut start = 0;
        // The one with a band of its own is as long as the others, and its parts begin here.
        let own = [4, 8, 8, 8, 8, 8, 16, 4];
        let parts: Vec<usize> = song.form.iter().map(band::Part::bars).collect();
        for bars in if parts.is_empty() { own.to_vec() } else { parts } {
            // The last bar of the part before has the fill.
            let at = (start as f64 - 1.0).max(0.0) * bar;
            player.set(Some(Tune { track, at, volume: 1.0 }), true);
            let mut block = vec![0.0; ((bar + 2.0) * f64::from(SAMPLE_RATE)) as usize * 2];
            player.fill(&mut block);
            let loud = block.iter().fold(0.0f32, |loud, v| v.abs().max(loud));
            assert!((0.08..0.9).contains(&loud), "{track}, bar {start}: {loud}");
            let harsh = crate::room::harshness(&block);
            assert!(harsh < 0.06, "{track}, bar {start} is shrill: {harsh}");
            start += bars;
        }
    }

    #[test]
    fn every_track_plays_and_never_clips() {
        std::thread::scope(|all| {
            for (track, song) in SONGS.iter().enumerate() {
                all.spawn(move || plays_well(track, song));
            }
        });
    }

    #[test]
    fn a_track_takes_its_time() {
        for track in 0..SONGS.len() {
            assert!((120.0..300.0).contains(&duration(track)), "{track}: {}", duration(track));
        }
        assert_eq!(SONGS[2].bar, 6);
    }

    #[test]
    fn it_starts_over_when_it_ends() {
        for track in 0..SONGS.len() {
            let mut player = Player::default();
            player.set(Some(Tune { track, at: duration(track) - 0.5, volume: 1.0 }), false);
            loudest(&mut player, 0.6);
            assert!(player.beds[0].step < 2, "{track}: {}", player.beds[0].step);
            assert!(loudest(&mut player, 2.0) > 0.05, "{track}");
        }
    }

    #[test]
    fn the_chimes_fit_every_track() {
        for (track, song) in SONGS.iter().enumerate() {
            let way = tuning(track);
            assert!(way.abs() <= 2, "{track}: {way}");
            // A, B, C sharp, E and F sharp, against the major scale of the track.
            for note in [9, 11, 1, 4, 6] {
                let step = (note + way - song.key as i32).rem_euclid(12);
                assert!([0, 2, 4, 5, 7, 9, 11].contains(&step), "{track}: {note}");
            }
        }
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

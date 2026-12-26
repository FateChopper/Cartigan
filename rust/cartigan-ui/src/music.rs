//! Original scores, played note by note: R370's three, and three more. No recordings.

use std::f32::consts::FRAC_PI_2;

use crate::audio::SAMPLE_RATE;
use crate::instruments::{Body, Chance, Drum, Frame, Note, Stroke, ears};
use crate::room::{Room, soften};

pub const TRACKS: [&str; 6] =
    ["Low Tide", "Paper Kite", "Night Ferry", "Plaza Morning", "Bubble Shop", "Star Map"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Voice {
    Ring(Body),
    Flute,
}

/// How the chords are played.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Comp {
    /// Rolled slowly, with a few notes after it.
    Rolled,
    /// Short and on the beat, for a groove.
    Struck,
    /// One note after the other, all the time.
    Picked,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Beat {
    Tide,
    Brushes,
    Waltz,
    Bossa,
    Bounce,
    Pulse,
}

/// Chords and a melody that belong together, a bar at a time.
struct Verse {
    harmony: &'static str,
    /// Bars of eighth notes. A digit is a step of the scale and a dot is a breath.
    lead: &'static str,
}

struct Score {
    /// Semitones from C.
    key: f32,
    bpm: f64,
    swing: f64,
    /// Who sings the first verse, and who the second.
    leads: [Voice; 2],
    /// Octaves that they sing higher than written.
    lift: [f32; 2],
    chords: Body,
    comp: Comp,
    beat: Beat,
    /// How loud the chords are, so all tracks seem equally loud.
    level: f32,
    form: &'static [Part],
    verses: [Verse; 2],
}

/// Who plays in a part.
mod who {
    pub const LEAD: u16 = 1;
    pub const BASS: u16 = 1 << 1;
    pub const CHORDS: u16 = 1 << 2;
    pub const PAD: u16 = 1 << 3;
    /// Quick notes high above the chords.
    pub const SPARKS: u16 = 1 << 4;
    /// Only what keeps the time.
    pub const SHAKER: u16 = 1 << 5;
    pub const DRUMS: u16 = 1 << 6;
    /// A second voice below the melody.
    pub const DUET: u16 = 1 << 7;
}

/// Some bars of a verse.
struct Part {
    verse: usize,
    first: usize,
    bars: usize,
    who: u16,
}

const fn part(verse: usize, first: usize, bars: usize, who: u16) -> Part {
    Part { verse, first, bars, who }
}

/// For the tracks with a groove. It grows, takes a breath, and comes back whole.
const SONG: &[Part] = &[
    part(0, 12, 4, who::CHORDS | who::SHAKER),
    part(0, 0, 8, who::LEAD | who::CHORDS | who::BASS | who::SHAKER),
    part(0, 8, 8, who::LEAD | who::CHORDS | who::BASS | who::DRUMS | who::SHAKER),
    part(1, 0, 8, who::LEAD | who::CHORDS | who::BASS | who::DRUMS | who::SHAKER | who::PAD),
    part(0, 0, 8, who::LEAD | who::CHORDS | who::BASS | who::DRUMS | who::SHAKER | who::SPARKS),
    part(1, 0, 8, who::LEAD | who::CHORDS | who::PAD | who::SPARKS),
    part(
        0,
        0,
        16,
        who::LEAD | who::DUET | who::CHORDS | who::BASS | who::DRUMS | who::SHAKER | who::PAD,
    ),
    part(0, 12, 4, who::CHORDS | who::BASS | who::SHAKER | who::SPARKS),
];

/// For the quiet tracks.
const DRIFT: &[Part] = &[
    part(0, 12, 4, who::PAD | who::CHORDS),
    part(0, 0, 8, who::LEAD | who::CHORDS | who::PAD),
    part(0, 8, 8, who::LEAD | who::CHORDS | who::PAD | who::BASS | who::SHAKER),
    part(1, 0, 8, who::LEAD | who::CHORDS | who::PAD | who::BASS | who::DRUMS | who::SHAKER),
    part(0, 0, 4, who::PAD | who::SPARKS),
    part(
        0,
        0,
        16,
        who::LEAD | who::DUET | who::CHORDS | who::PAD | who::BASS | who::DRUMS | who::SPARKS,
    ),
    part(0, 12, 4, who::PAD | who::CHORDS | who::SPARKS),
];

const SCORES: [Score; 6] = [
    Score {
        key: 0.0,
        bpm: 78.0,
        swing: 0.027,
        leads: [Voice::Ring(Body::Piano), Voice::Ring(Body::Vibes)],
        lift: [1.0, 1.0],
        chords: Body::Tines,
        comp: Comp::Rolled,
        beat: Beat::Tide,
        level: 1.25,
        form: DRIFT,
        verses: [
            Verse {
                harmony: "Fmaj7 C/E Dm9 Am9 G6 Cmaj9 Fmaj7 G9sus Am9 Em Fmaj7 C/E Dm9 G9 C6 Cmaj9",
                lead: "6..5..3. ..2...3. 4.6...5. 3....... 2..5..7. 8...3... 6..5.3.. 2....... 3...6..8 7.5..... 6..4..3. 2.3..... 4...6... 5..2.... 1....3.. ........",
            },
            Verse {
                harmony: "Am9 Em Fmaj7 Cmaj9 Dm9 Am9 G9sus G9",
                lead: "8...7.5. 5....... 6...5.3. 3....... 4...6.8. 7...5... 4...2... 5.......",
            },
        ],
    },
    Score {
        key: 3.0,
        bpm: 107.0,
        swing: 0.084,
        leads: [Voice::Ring(Body::Marimba), Voice::Flute],
        lift: [1.0, 0.0],
        chords: Body::Tines,
        comp: Comp::Struck,
        beat: Beat::Brushes,
        level: 1.00,
        form: SONG,
        verses: [
            Verse {
                harmony: "C6 Fmaj7 C/E G6 Am9 Dm9 Gsus G9 Cmaj9 Em Fmaj7 Dm9 Am G/B C6 G9sus",
                lead: "3.5..8.. 6...5..4 3.2..1.. 2....5.. 6.8..9.. 8..6..4. 5....... ...2..5. 8.7..5.. 3...2... 4.6..8.. 9..8.... 6.5..3.. 2..5..7. 8....... ..2...5.",
            },
            Verse {
                harmony: "Fmaj7 G6 Em Am9 Dm9 G9 Cmaj9 Gsus",
                lead: "6..8..9. 7....5.. 5..7..8. 6....... 4..6..8. 7..5..4. 3...5... 5..4.2..",
            },
        ],
    },
    Score {
        key: -3.0,
        bpm: 69.0,
        swing: 0.012,
        leads: [Voice::Flute, Voice::Ring(Body::Piano)],
        lift: [1.0, 1.0],
        chords: Body::Harp,
        comp: Comp::Picked,
        beat: Beat::Waltz,
        level: 1.00,
        form: DRIFT,
        verses: [
            Verse {
                harmony: "Am9 Em Fmaj7 Cmaj9 Dm9 Am G6 G9 Am9 G/B Cmaj7 C6 Fmaj7 Dm9 Em E7",
                lead: "6..3.. 5..... 4.3.1. ..2.3. 4....2 3.1... 2..5.. ....7. 8..6.. 7..5.. 3..7.. 6..... 4..3.. 2.4.6. 5...3. ....3.",
            },
            Verse {
                harmony: "Fmaj7 C6 Dm9 Am9 Fmaj7 Em E7 E7",
                lead: "6..8.. 5..3.. 4..6.. 5..3.. 6..8.7 7..5.. 3..7.. 7.....",
            },
        ],
    },
    Score {
        key: 5.0,
        bpm: 116.0,
        swing: 0.06,
        leads: [Voice::Ring(Body::Vibes), Voice::Ring(Body::Piano)],
        lift: [0.0, 0.0],
        chords: Body::Tines,
        comp: Comp::Struck,
        beat: Beat::Bossa,
        level: 0.85,
        form: SONG,
        verses: [
            Verse {
                harmony: "C6 Am9 Dm9 G9 Cmaj7 C/E Fmaj7 Gsus Am9 Em Fmaj7 C/E Dm9 G9sus G9 C6",
                lead: "5.35.8.. 7.6.5... 4.46.8.. 7.5.2... 3.5.8.7. 5...3.5. 6.4.6.8. 5....... 8.7.6.5. 3...5... 6.5.4.3. 5...3... 2.4.6.5. 4...2... 5.4.2.7. 8.......",
            },
            Verse {
                harmony: "Am9 Em Fmaj7 C/E Dm9 Em Fmaj7 G9sus",
                lead: "8...6.8. 7...5... 6.8.6.5. 3....... 4...6.4. 5...7.5. 6.5.6.8. 9.......",
            },
        ],
    },
    Score {
        key: -2.0,
        bpm: 126.0,
        swing: 0.12,
        leads: [Voice::Ring(Body::Kalimba), Voice::Ring(Body::Marimba)],
        lift: [1.0, 1.0],
        chords: Body::Piano,
        comp: Comp::Struck,
        beat: Beat::Bounce,
        level: 1.00,
        form: SONG,
        verses: [
            Verse {
                harmony: "Fmaj7 Em Dm9 C6 Fmaj7 G9 Em Am9 Dm9 G9sus C6 Am Dm9 G/B C6 G9",
                lead: "..6.6.8. 7..5.... ..4.4.6. 5..3.... 6.6.8.9. 7.5..... ..5.7.8. 6....... 4.4.6.5. 4..2.... 3.5.8.5. 6..5.... 4.3.2.4. 7..5.... 8..5.3.. 2.5.....",
            },
            Verse {
                harmony: "C6 Am9 Fmaj7 G9 C6 Am9 Dm9 G9sus",
                lead: "5.5.6.5. 3..5.... 6.6.8.6. 5..4.... 5.5.8.5. 6..8.... 9.8.6.4. 5.......",
            },
        ],
    },
    Score {
        key: 2.0,
        bpm: 66.0,
        swing: 0.01,
        leads: [Voice::Ring(Body::Glass), Voice::Flute],
        lift: [1.0, 0.0],
        chords: Body::Piano,
        comp: Comp::Rolled,
        beat: Beat::Pulse,
        level: 1.40,
        form: DRIFT,
        verses: [
            Verse {
                harmony: "Am9 Fmaj7 Cmaj9 G6 Am9 Dm9 Fmaj7 G9sus C/E Fmaj7 Am Em Dm9 Fmaj7 G9 Cmaj9",
                lead: "3...6... 8...5... 7...3... 2....... 3...6... 9...8... 6...4... 5....... 5..3..8. 6....... 3..6..5. 7....... 4..2..6. 5...4... 2...7... 8.......",
            },
            Verse {
                harmony: "Fmaj7 G6 Em Am9 Dm9 C/E Fmaj7 G9sus",
                lead: "6...8... 7...5... 5..7.... 8...7... 6..4.... 5...3... 6..8.... 9.......",
            },
        ],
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

const SCALE: [f32; 10] = [0.0, 0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0, 14.0];

/// The melody in semitones, if a note starts here.
fn melody(lead: &[u8], j: usize) -> Option<f32> {
    lead.get(j).filter(|step| **step != b'.').map(|step| SCALE[usize::from(step - b'0')])
}

/// Whether a note sits a semitone above another, in any octave. That bites when both are held.
fn bites(note: f32, own: f32) -> bool {
    (note - own).rem_euclid(12.0) == 1.0
}

/// The chord makes way for the notes that the melody holds.
fn yielding(mut chord: [f32; 4], lead: &[u8]) -> [f32; 4] {
    let held = |j: &usize| lead.get(j + 1).is_none_or(|next| *next == b'.');
    for note in (0..lead.len()).filter(held).filter_map(|j| melody(lead, j)) {
        let all = chord;
        for own in chord[1..].iter_mut().filter(|own| bites(note, **own)) {
            *own += if all.contains(&(*own + 1.0)) { -2.0 } else { 1.0 };
        }
    }
    chord
}

/// Everything that is known about a bar before it is played.
#[derive(Clone, Copy)]
struct Bar {
    chord: [f32; 4],
    lead: &'static [u8],
    verse: usize,
    who: u16,
    /// Whether a part starts or ends with it.
    opens: bool,
    closes: bool,
}

impl Score {
    /// The whole track, bar after bar.
    fn bars(&self) -> Vec<Bar> {
        let verses = self.verses.each_ref().map(|verse| {
            let lead = verse.lead.split(' ').map(str::as_bytes);
            verse.harmony.split(' ').map(chord).zip(lead).collect::<Vec<_>>()
        });
        let all = self.form.iter().flat_map(|part| {
            let bars = &verses[part.verse][part.first..part.first + part.bars];
            bars.iter().enumerate().map(|(index, &(chord, lead))| Bar {
                chord: yielding(chord, lead),
                lead,
                verse: part.verse,
                who: part.who,
                opens: index == 0,
                closes: index + 1 == part.bars,
            })
        });
        all.collect()
    }

    /// Eighth notes in a bar, and in the whole track.
    fn size(&self) -> (usize, usize) {
        let bar = self.verses[0].lead.find(' ').unwrap_or(8);
        (bar, bar * self.form.iter().map(|part| part.bars).sum::<usize>())
    }

    /// Seconds that an eighth note lasts.
    fn unit(&self) -> f64 {
        30.0 / self.bpm
    }
}

pub(crate) fn bpm(track: usize) -> f64 {
    SCORES[track % SCORES.len()].bpm
}

/// Seconds that a track lasts before it starts over.
pub fn duration(track: usize) -> f64 {
    let score = &SCORES[track % SCORES.len()];
    score.size().1 as f64 * score.unit()
}

/// Semitones to move the chimes by, so they fit the track. They are written in A, and use only five
/// notes. Those five also fit the keys a fourth and a fifth away, so the way is never far.
pub fn tuning(track: usize) -> i32 {
    let key = SCORES[track % SCORES.len()].key as i32;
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
    bars: Vec<Bar>,
    step: usize,
    /// Samples until the next eighth note.
    until: f64,
    notes: Vec<Note>,
    hits: Vec<Hit>,
    echo: Echo,
    /// How far the drum pushes the strings back, from 0 to 1.
    duck: f32,
    /// From 0 to 1, and how much it changes with each sample.
    fade: f32,
    change: f32,
}

/// Takes down what is played on one eighth note.
struct Desk<'a> {
    notes: &'a mut Vec<Note>,
    hits: &'a mut Vec<Hit>,
    chance: Chance,
    key: f32,
    /// Seconds that this eighth note comes late.
    late: f64,
}

impl Desk<'_> {
    /// Nobody plays exactly on time or equally hard.
    fn stroke(&mut self, note: f32, wait: f64, hold: f64, level: f32, place: f32) -> Stroke {
        let loose = 0.004 + 0.004 * self.chance.next();
        let force = (0.55 + 0.25 * self.chance.next()).clamp(0.0, 1.0);
        Stroke {
            note: self.key + note,
            wait: (self.late + wait) as f32 + loose,
            hold: hold as f32,
            level: level * (0.85 + 0.3 * force),
            force,
            place,
        }
    }

    fn add(&mut self, mut note: Note, room: f32, echo: f32) {
        note.send = [room, echo];
        self.notes.push(note);
    }

    fn hit(&mut self, drum: Drum, wait: f64, level: f32, place: f32) {
        let level = level * (1.0 + 0.16 * self.chance.next());
        let at = -((self.late + wait) * f64::from(SAMPLE_RATE)) as i32;
        self.hits.push(Hit { drum, at, gain: ears(place).map(|ear| ear * level) });
    }
}

impl Bed {
    fn new(track: usize, step: usize, seconds: f32) -> Self {
        let score = &SCORES[track];
        // Three sixteenths, so the echo falls between the notes.
        let echo = (1.5 * score.unit() * f64::from(SAMPLE_RATE)) as usize;
        Self {
            track,
            bars: score.bars(),
            step,
            until: 0.0,
            notes: Vec::new(),
            hits: Vec::new(),
            echo: Echo { held: vec![[0.0; 2]; echo], at: 0, dull: [0.0; 2] },
            duck: 0.0,
            fade: 0.0,
            change: 1.0 / (seconds * SAMPLE_RATE as f32),
        }
    }

    /// Adds what happens on one eighth note.
    fn beat(&mut self) {
        let score = &SCORES[self.track];
        let (n, whole) = score.size();
        let unit = score.unit();
        let (at, j) = (self.step / n, self.step % n);
        let bar = self.bars[at];
        let plays = |who: u16| bar.who & who != 0;
        let mut desk = Desk {
            notes: &mut self.notes,
            hits: &mut self.hits,
            chance: Chance::new((self.track * 4096 + self.step) as u32),
            key: score.key,
            late: if j % 2 == 1 { unit * score.swing } else { 0.0 },
        };
        if plays(who::PAD) && j == 0 {
            pad(&mut desk, &bar, unit * n as f64);
        }
        if plays(who::BASS) {
            bass(&mut desk, score, &bar, j);
        }
        if plays(who::CHORDS) {
            chords(&mut desk, score, &bar, at, j);
        }
        if plays(who::LEAD) {
            // A note lasts until the next one, over the bar line too.
            let next = (1..=n).find(|ahead| {
                let bar = &self.bars[(at + (j + ahead) / n) % self.bars.len()];
                bar.who & who::LEAD == 0 || bar.lead[(j + ahead) % n] != b'.'
            });
            lead(&mut desk, score, &bar, j, next.unwrap_or(n));
        }
        if plays(who::SPARKS) {
            sparks(&mut desk, &bar, at, j, unit);
        }
        drums(&mut desk, score, &bar, at, j);
        if desk.hits.iter().any(|hit| hit.drum == Drum::Kick && hit.at == 0) {
            self.duck = 1.0;
        }
        self.until += unit * f64::from(SAMPLE_RATE);
        self.step = (self.step + 1) % whole;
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
        // The strings make way for the drum, and come back within a fifth of a second.
        let before = 1.0 - 0.3 * self.duck;
        self.duck *= (-(count as f32) / (0.09 * SAMPLE_RATE as f32)).exp();
        let slope = (1.0 - 0.3 * self.duck - before) / count as f32;
        self.notes.retain_mut(|note| {
            let on = note.fill(&mut one[..count]);
            if note.ducks {
                for (index, frame) in one[..count].iter_mut().enumerate() {
                    *frame = frame.map(|v| v * (before + slope * index as f32));
                }
            }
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
                Drum::Kick => 0.04,
                Drum::Shaker | Drum::Wash => 0.05,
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

fn pad(desk: &mut Desk, bar: &Bar, long: f64) {
    for (index, note) in bar.chord[1..].iter().enumerate() {
        let place = [-0.85, 0.85, 0.0][index];
        let stroke = desk.stroke(*note, 0.0, long, 0.05, place);
        let note = Note::pad(stroke, &mut desk.chance);
        desk.add(note, 0.5, 0.0);
    }
}

fn bass(desk: &mut Desk, score: &Score, bar: &Bar, j: usize) {
    let (root, unit) = (bar.chord[0], score.unit());
    let fifth = if root >= -16.0 { root - 5.0 } else { root + 7.0 };
    // When it plays, for how many eighth notes, what, and how loud.
    let line: &[(usize, f64, f32, f32)] = match score.beat {
        Beat::Tide | Beat::Pulse => &[(0, 4.6, root, 1.0), (5, 2.6, fifth, 0.6)],
        Beat::Waltz => &[(0, 3.6, root, 1.0), (4, 1.8, fifth, 0.6)],
        Beat::Brushes => &[(0, 2.6, root, 1.0), (3, 1.6, fifth, 0.6), (5, 2.4, root, 0.75)],
        Beat::Bossa => {
            &[(0, 2.7, root, 1.0), (3, 0.9, fifth, 0.7), (4, 2.7, fifth, 0.85), (7, 0.9, root, 0.6)]
        }
        Beat::Bounce => &[
            (0, 1.3, root, 1.0),
            (3, 0.7, root + 12.0, 0.6),
            (4, 1.3, fifth, 0.85),
            (6, 0.8, root, 0.7),
            (7, 0.6, root + 12.0, 0.5),
        ],
    };
    if let Some(&(_, long, note, level)) = line.iter().find(|(at, ..)| *at == j) {
        let stroke = desk.stroke(note, 0.0, long * unit, 0.105 * level, 0.0);
        desk.add(Note::low(stroke), 0.03, 0.0);
    }
}

fn chords(desk: &mut Desk, score: &Score, bar: &Bar, at: usize, j: usize) {
    let (n, unit, [_, a, b, c]) = (score.size().0, score.unit(), bar.chord);
    // Spread out like the strings of a piano: low notes on the left, high ones on the right.
    let mut play = |note: f32, wait: f64, long: f64, level: f32| {
        let place = (note * 0.06).clamp(-0.6, 0.6);
        let stroke = desk.stroke(note, wait, long * unit, score.level * level, place);
        desk.add(Note::ring(score.chords, stroke), 0.3, 0.0);
    };
    match score.comp {
        Comp::Rolled => match j {
            0 => {
                for (index, note) in [a, b, c].into_iter().enumerate() {
                    play(note, 0.035 * index as f64, 5.0, 0.075);
                }
            }
            3 => play(b + 12.0, 0.0, 4.0, 0.04),
            5 => play(a + 12.0, 0.0, 3.0, 0.045),
            6 if at % 2 == 1 => play(c, 0.0, 2.0, 0.045),
            _ => {}
        },
        Comp::Struck => {
            let pattern: &[u8] = match (score.beat, at % 2) {
                (Beat::Bounce, _) => b"..x...x.",
                (Beat::Bossa, 0) => b"x..x..x.",
                (Beat::Bossa, _) => b".x..x..x",
                (_, 0) => b"x..x..x.",
                _ => b"..x..x..",
            };
            if pattern[j] == b'x' {
                let long = if score.beat == Beat::Bounce { 0.7 } else { 1.7 };
                let level = if j == 0 { 0.075 } else { 0.064 };
                for (index, note) in [a, b, c].into_iter().enumerate() {
                    play(note, 0.007 * index as f64, long, level);
                }
            }
        }
        Comp::Picked => {
            let order = [a, b, c, a + 12.0, c, b];
            let note = order[(j * 6 / n) % 6];
            play(note, 0.0, 3.0, if j % 3 == 0 { 0.095 } else { 0.072 });
        }
    }
}

fn lead(desk: &mut Desk, score: &Score, bar: &Bar, j: usize, next: usize) {
    let Some(written) = melody(bar.lead, j) else { return };
    let note = written + 12.0 * score.lift[bar.verse];
    let voice = score.leads[bar.verse];
    // The first note of a bar leans in, and so does a high one.
    let level = (if j == 0 { 1.0 } else { 0.86 }) * (0.92 + written * 0.012);
    let long = next as f64 * score.unit();
    let mut sing = |note: f32, share: f32, place: f32| {
        let own = match voice {
            Voice::Ring(Body::Marimba | Body::Kalimba) => 0.15,
            Voice::Ring(Body::Glass) => 0.1,
            Voice::Ring(_) => 0.125,
            Voice::Flute => 0.075,
        };
        let stroke = desk.stroke(note, 0.0, long * 1.02, own * level * share, place);
        let sound = match voice {
            Voice::Ring(body) => Note::ring(body, stroke),
            Voice::Flute => Note::flute(stroke, &mut desk.chance),
        };
        desk.add(sound, 0.34, 0.2);
    };
    sing(note, 1.0, 0.12);
    if bar.who & who::DUET != 0 && (j == 0 || j == 4) {
        // The nearest note of the chord that is at least a third below.
        let below = bar.chord[1..].iter().map(|own| {
            let gap = (note - own).rem_euclid(12.0);
            note - if gap < 3.0 { gap + 12.0 } else { gap }
        });
        sing(below.fold(f32::MIN, f32::max), 0.5, -0.25);
    }
}

fn sparks(desk: &mut Desk, bar: &Bar, at: usize, j: usize, unit: f64) {
    if j % 2 == 0 || (j + at) % 5 == 0 {
        return;
    }
    let note = bar.chord[1 + (j / 2 + at) % 3];
    // As high as it stays sweet.
    let note = if desk.key + note + 24.0 > 25.0 { note + 12.0 } else { note + 24.0 };
    let place = if j % 4 == 1 { -0.65 } else { 0.65 };
    let stroke = desk.stroke(note, 0.0, 3.0 * unit, 0.024, place);
    desk.add(Note::ring(Body::Kalimba, stroke), 0.5, 0.6);
}

fn drums(desk: &mut Desk, score: &Score, bar: &Bar, at: usize, j: usize) {
    use Drum::{Brush, Kick, Rim, Shaker, Snap, Wash};
    let (n, half) = (score.size().0, 0.5 * score.unit());
    let full = bar.who & who::DRUMS != 0;
    if bar.opens && j == 0 && full {
        desk.hit(Wash, 0.0, 0.03, 0.3);
    }
    if bar.who & who::SHAKER != 0 {
        let strong = if n == 6 { j % 3 == 0 } else { j % 2 == 1 };
        match score.beat {
            Beat::Tide | Beat::Pulse => {
                if strong {
                    desk.hit(Shaker, 0.0, 0.05, 0.4);
                }
            }
            Beat::Waltz => desk.hit(Shaker, 0.0, if strong { 0.055 } else { 0.03 }, 0.4),
            _ => {
                desk.hit(Shaker, 0.0, if strong { 0.085 } else { 0.05 }, 0.4);
                desk.hit(Shaker, half, 0.024, 0.4);
            }
        }
    }
    if !full {
        return;
    }
    // Which slots of the bar, on two bars that take turns.
    let (kick, tap, drum): ([&[u8]; 2], [&[u8]; 2], Drum) = match score.beat {
        Beat::Tide => ([b"x.......", b"x....o.."], [b"....x...", b"....x..."], Brush),
        Beat::Pulse => ([b"x.......", b"x......."], [b"....o...", b"....o..."], Brush),
        Beat::Waltz => ([b"x.....", b"x....."], [b"...x..", b"...x.o"], Brush),
        Beat::Brushes => ([b"x....o..", b"x..o.x.."], [b"..x...x.", b"..x...xo"], Brush),
        Beat::Bossa => ([b"x..ox..o", b"x..ox..o"], [b"x..x..x.", b"..x.x..."], Rim),
        Beat::Bounce => ([b"x...x...", b"x..ox..."], [b"..x...x.", b"..x...x."], Snap),
    };
    let share = |slot: u8| match slot {
        b'x' => 1.0,
        b'o' => 0.5,
        _ => 0.0,
    };
    let (kick, tap) = (share(kick[at % 2][j]), share(tap[at % 2][j]));
    if kick > 0.0 {
        desk.hit(Kick, 0.0, 0.22 * kick, 0.0);
    }
    // The last beats of a part lead into the next one.
    if bar.closes && j + 3 >= n {
        let climb = (j + 4 - n) as f32 / 3.0;
        desk.hit(Brush, 0.0, 0.07 + 0.07 * climb, -0.1);
        desk.hit(Brush, half, 0.04 + 0.06 * climb, 0.1);
    } else if tap > 0.0 {
        let level = match drum {
            Rim => 0.1,
            Snap => 0.2,
            _ => 0.17,
        };
        desk.hit(drum, 0.0, level * tap, -0.12);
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
        let track = tune.track % SCORES.len();
        let (unit, whole) = (SCORES[track].unit(), SCORES[track].size().1);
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
    fn plays_well(track: usize, score: &Score) {
        let mut player = Player::default();
        let bar = score.size().0 as f64 * score.unit();
        let mut start = 0;
        for part in score.form {
            // The last bar of the part before has the fill.
            let at = (start as f64 - 1.0).max(0.0) * bar;
            player.set(Some(Tune { track, at, volume: 1.0 }), true);
            let mut block = vec![0.0; ((bar + 2.0) * f64::from(SAMPLE_RATE)) as usize * 2];
            player.fill(&mut block);
            let loud = block.iter().fold(0.0f32, |loud, v| v.abs().max(loud));
            assert!((0.08..0.9).contains(&loud), "{track}, bar {start}: {loud}");
            let harsh = crate::room::harshness(&block);
            assert!(harsh < 0.06, "{track}, bar {start} is shrill: {harsh}");
            start += part.bars;
        }
    }

    #[test]
    fn every_track_plays_and_never_clips() {
        for (track, score) in SCORES.iter().enumerate() {
            for verse in &score.verses {
                assert_eq!(verse.lead.split(' ').count(), verse.harmony.split(' ').count());
                assert!(verse.lead.split(' ').all(|bar| bar.len() == score.size().0), "{track}");
            }
        }
        std::thread::scope(|all| {
            for (track, score) in SCORES.iter().enumerate() {
                all.spawn(move || plays_well(track, score));
            }
        });
    }

    #[test]
    fn a_track_takes_its_time() {
        for track in 0..TRACKS.len() {
            assert!((120.0..300.0).contains(&duration(track)), "{track}: {}", duration(track));
        }
        assert_eq!(SCORES[2].size().0, 6);
    }

    #[test]
    fn no_chord_bites_a_note_that_is_held() {
        for (track, score) in SCORES.iter().enumerate() {
            for (at, bar) in score.bars().iter().enumerate() {
                for j in 0..bar.lead.len() {
                    if bar.lead.get(j + 1).is_some_and(|next| *next != b'.') {
                        continue;
                    }
                    let Some(note) = melody(bar.lead, j) else { continue };
                    let clash = bar.chord[1..].iter().any(|own| bites(note, *own));
                    assert!(!clash, "{track}, bar {at}: {note} over {:?}", bar.chord);
                }
            }
        }
    }

    #[test]
    fn it_starts_over_when_it_ends() {
        let mut player = Player::default();
        player.set(Some(Tune { track: 4, at: duration(4) - 0.5, volume: 1.0 }), false);
        loudest(&mut player, 0.6);
        assert!(player.beds[0].step < 2, "{}", player.beds[0].step);
        assert!(loudest(&mut player, 2.0) > 0.05);
    }

    #[test]
    fn the_chimes_fit_every_track() {
        for (track, score) in SCORES.iter().enumerate() {
            let way = tuning(track);
            assert!(way.abs() <= 2, "{track}: {way}");
            // A, B, C sharp, E and F sharp, against the major scale of the track.
            for note in [9, 11, 1, 4, 6] {
                let step = (note + way - score.key as i32).rem_euclid(12);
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

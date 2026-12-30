//! What the songs are written in: chords, lines, and the players of a small band. A song is a few
//! parts, and each part says who plays what. See [`crate::scores`] and [`crate::plaza`].

use crate::instruments::{Body, Drum, Note};
use crate::music::Desk;

/// A bass note and four strings of a guitar, in semitones from middle C, written in C.
pub(crate) type Chord = (f32, [f32; 4]);

/// Each chord lies as close as it can to the one before, so the inner voices sing too.
pub(crate) fn chord(name: &str) -> Chord {
    match name {
        "C69" => (-24.0, [-8.0, -3.0, 2.0, 7.0]),
        "C6" => (-24.0, [-8.0, -5.0, -3.0, 2.0]),
        "Cmaj7" => (-24.0, [-8.0, -5.0, -1.0, 4.0]),
        "C/E" => (-20.0, [-12.0, -5.0, 0.0, 4.0]),
        "Dbmaj9" => (-23.0, [-12.0, -7.0, -4.0, 3.0]),
        "Dm7" => (-22.0, [-12.0, -7.0, -3.0, 2.0]),
        "Dm9" => (-22.0, [-12.0, -7.0, -3.0, 4.0]),
        "D9" => (-22.0, [-12.0, -6.0, -3.0, 4.0]),
        "Em7" => (-20.0, [-10.0, -5.0, -1.0, 2.0]),
        "E7" => (-20.0, [-10.0, -4.0, -1.0, 4.0]),
        "E7#5" => (-20.0, [-10.0, -4.0, 0.0, 4.0]),
        "F69" => (-19.0, [-15.0, -10.0, -5.0, 0.0]),
        "Fmaj9" => (-19.0, [-15.0, -8.0, -5.0, 0.0]),
        "Fm69" => (-19.0, [-16.0, -10.0, -5.0, 0.0]),
        "G9sus" => (-17.0, [-12.0, -7.0, -3.0, 2.0]),
        "G9" => (-17.0, [-13.0, -7.0, -3.0, 2.0]),
        "G13" => (-17.0, [-13.0, -7.0, -3.0, 4.0]),
        "G6" => (-17.0, [-13.0, -8.0, -5.0, 2.0]),
        "G/B" => (-13.0, [-10.0, -5.0, -1.0, 2.0]),
        "Am7" => (-15.0, [-12.0, -5.0, 0.0, 4.0]),
        "Am9" => (-15.0, [-12.0, -5.0, -1.0, 4.0]),
        // A7b9
        _ => (-15.0, [-11.0, -5.0, -2.0, 4.0]),
    }
}

/// Bars of eighth notes with a space between them. A digit is a step of the scale, from the first
/// to the ninth, and a letter one outside of them. A dot holds what is there, a dash ends it.
pub(crate) type Line = &'static str;

const SCALE: [f32; 10] = [0.0, 0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0, 14.0];

/// The note that starts here, if one does.
pub(crate) fn starts(line: Line, bar: usize, j: usize) -> Option<f32> {
    match *line.split(' ').nth(bar)?.as_bytes().get(j)? {
        step @ b'0'..=b'9' => Some(SCALE[usize::from(step - b'0')]),
        // The fifth, sixth and seventh below, the raised fourth, and the tenth and up.
        b'v' => Some(-5.0),
        b'w' => Some(-3.0),
        b'x' => Some(-1.0),
        b't' => Some(6.0),
        b'a' => Some(16.0),
        b'b' => Some(17.0),
        b'c' => Some(19.0),
        _ => None,
    }
}

/// How many eighth notes pass until the next one starts, or the line ends. A breath after a while.
pub(crate) fn lasts(line: Line, (bar, j): (usize, usize), size: usize) -> f64 {
    let at = bar * size + j;
    let next = (1..=10).find(|ahead| {
        let (bar, j) = ((at + ahead) / size, (at + ahead) % size);
        let bytes = line.split(' ').nth(bar).map(str::as_bytes);
        bytes.is_none_or(|bytes| bytes.get(j).is_none_or(|step| *step != b'.'))
    });
    next.unwrap_or(10) as f64
}

/// Who sings a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Voice {
    /// A vibraphone, with the mallet heard an octave up.
    Vibes,
    Flute,
    /// A soft clarinet.
    Reed,
    Celesta,
    Marimba,
    Kalimba,
    /// A piano with felt on its hammers.
    Felt,
    Glass,
    Harp,
    /// Violins that are plucked.
    Pizz,
}

/// A line, who sings it, how many semitones higher than written, how loud, and where.
pub(crate) struct Sung(pub Voice, pub Line, pub f32, pub f32, pub f32);

/// Who plays the chords.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hand {
    Guitar,
    /// A small guitar, whose strings lie close together.
    Ukulele,
    Tines,
    Harp,
    Felt,
    Marimba,
    Pizz,
}

/// How the chords are played, over as many bars as are written. For [`Hands::Strums`], `x` is a
/// chord, `o` a quieter one, and `>` already belongs to the next beat. For [`Hands::Picks`], a digit
/// from 0 to 3 is a string and from 4 to 7 the same an octave up.
pub(crate) enum Hands {
    /// With the eighth notes that each chord lasts, and the seconds between its strings.
    Strums(Hand, &'static str, f64, f64, f32),
    Picks(Hand, &'static str, f64, f32),
}

/// A drum with its loudness from 1 to 9 on every sixteenth note, how loud 9 is, and where.
pub(crate) struct Tap(pub Drum, pub &'static str, pub f32, pub f32);

/// A part of a song.
pub(crate) struct Part {
    /// One chord for each bar, or two for its halves with a `|` between them.
    pub chords: &'static str,
    pub lines: &'static [Sung],
    pub hands: &'static [Hands],
    /// The bass: `R` is the root, `r` the same softly, `f` the fifth, `o` the octave, `n` the next
    /// root and `l` a half step below it.
    pub bass: &'static str,
    pub taps: &'static [Tap],
    /// How much of the strings far away.
    pub pad: f32,
    pub force: f32,
    /// Whether two hands lead into the next part.
    pub fill: bool,
}

pub(crate) const REST: Part = Part {
    chords: "",
    lines: &[],
    hands: &[],
    bass: "",
    taps: &[],
    pad: 0.0,
    force: 1.0,
    fill: false,
};

impl Part {
    pub fn bars(&self) -> usize {
        self.chords.split(' ').count()
    }
}

pub(crate) struct Piece {
    /// Semitones from C.
    pub key: f32,
    pub bpm: f64,
    /// How much later every other eighth note comes, as a share of one.
    pub swing: f64,
    /// Eighth notes in a bar.
    pub bar: usize,
    /// How loud all of it is, so all songs seem equally loud.
    pub level: f32,
    pub form: &'static [Part],
    /// A song with a band of its own, instead of a form: its eighth notes, and what plays them.
    pub own: Option<(usize, Own)>,
}

/// Adds what is played on an eighth note of a song with so many of them, each so many seconds long.
pub(crate) type Own = fn(&mut Desk, usize, usize, f64);

impl Piece {
    /// Eighth notes in the whole song.
    pub fn size(&self) -> usize {
        let form = self.bar * self.form.iter().map(Part::bars).sum::<usize>();
        self.own.map_or(form, |(size, _)| size)
    }

    /// Seconds that an eighth note lasts.
    pub fn unit(&self) -> f64 {
        30.0 / self.bpm
    }

    /// The part on an eighth note of the song, and the bar in it.
    pub(crate) fn part(&self, step: usize) -> (&'static Part, usize) {
        let mut bar = step / self.bar;
        for part in self.form {
            if bar < part.bars() {
                return (part, bar);
            }
            bar -= part.bars();
        }
        (&self.form[0], 0)
    }

    /// The chord on an eighth note. It makes way for the notes that are held over it.
    pub(crate) fn sounding(&self, step: usize) -> Chord {
        let (part, at) = self.part(step);
        let half = self.bar.div_ceil(2);
        let first = step % self.bar < half;
        let name = part.chords.split(' ').nth(at).unwrap_or_default();
        let (one, two) = name.split_once('|').unwrap_or((name, name));
        let mut own = chord(if first { one } else { two });
        let from = if first || one == two { 0 } else { half };
        let to = if first && one != two { half } else { self.bar };
        for Sung(_, line, ..) in part.lines {
            for note in (from..to).filter_map(|j| held(line, (at, j), self.bar)) {
                let all = own.1;
                for string in own.1.iter_mut().filter(|string| bites(note, **string)) {
                    *string += if all.contains(&(*string + 1.0)) { -2.0 } else { 1.0 };
                }
            }
        }
        own
    }
}

/// Whether a note sits a semitone above another, in any octave. That bites when both are held.
pub(crate) fn bites(note: f32, own: f32) -> bool {
    (note - own).rem_euclid(12.0) == 1.0
}

/// The note of a line that is heard on an eighth note, if it is one that lasts.
fn held(line: Line, (bar, j): (usize, usize), size: usize) -> Option<f32> {
    let at = bar * size + j;
    (0..10.min(at + 1)).find_map(|back| {
        let from = ((at - back) / size, (at - back) % size);
        let note = starts(line, from.0, from.1)?;
        let long = lasts(line, from, size);
        Some((long > back as f64 && long >= 2.0).then_some(note))
    })?
}

/// Adds what the band plays on one eighth note.
pub(crate) fn play(piece: &Piece, desk: &mut Desk, step: usize) {
    let (n, whole, unit) = (piece.bar, piece.size(), piece.unit());
    if let Some((_, own)) = piece.own {
        return own(desk, step, whole, unit);
    }
    let (j, (part, at)) = (step % n, piece.part(step));
    let (now, next) = (piece.sounding(step), piece.sounding((step + 1) % whole));
    for own in part.hands {
        hands(desk, own, (now, next), at * n + j, part.force, unit);
    }
    if !part.bass.is_empty() {
        let ahead = (1..=n).find(|ahead| (j + ahead) % n == 0).unwrap_or(n);
        let ahead = piece.sounding((step + ahead) % whole);
        bass(desk, part, (now, ahead), at * n + j, unit);
    }
    if part.pad > 0.0 {
        let half = n.div_ceil(2);
        let same = piece.sounding(step / n * n) == piece.sounding(step / n * n + half);
        let long = if same { n } else { half };
        if j % long == 0 {
            strings(desk, part.pad, now, long as f64 * unit);
        }
    }
    for Sung(voice, line, high, level, place) in part.lines {
        if let Some(note) = starts(line, at, j) {
            let long = lasts(line, (at, j), n);
            // Notes on the beat lean in, and high ones shine.
            let lean = if j % 4 == 0 { 1.0 } else { 0.88 };
            let level = level * part.force * lean * (0.9 + 0.012 * note);
            sing(desk, *voice, (note + high, long * unit), level, *place);
        }
    }
    let ends = part.fill && at + 1 == part.bars() && j + 4 >= n;
    for Tap(drum, pattern, level, place) in part.taps {
        for sixteenth in 0..2 {
            let at = 2 * (at * n + j) + sixteenth;
            let hard = pattern.as_bytes()[at % pattern.len()];
            // The hands of the one who plays the fill are busy.
            let busy = ends && !matches!(drum, Drum::Shaker | Drum::Cabasa | Drum::Heart);
            if hard.is_ascii_digit() && !busy {
                let level = level * part.force * f32::from(hard - b'0') / 9.0;
                desk.hit(*drum, 0.5 * unit * sixteenth as f64, level, *place);
            }
        }
    }
    if ends {
        let climb = (j + 5 - n) as f32 * 0.25;
        desk.hit(Drum::Brush, 0.0, (0.05 + 0.05 * climb) * part.force, -0.2);
        desk.hit(Drum::CongaHigh, 0.5 * unit, (0.03 + 0.04 * climb) * part.force, 0.2);
    }
}

fn hands(
    desk: &mut Desk,
    own: &Hands,
    (now, next): (Chord, Chord),
    at: usize,
    force: f32,
    unit: f64,
) {
    match *own {
        Hands::Strums(hand, pattern, long, roll, level) => {
            let (level, strings) = match pattern.as_bytes()[at % pattern.len()] {
                b'x' => (level, now.1),
                b'o' => (0.72 * level, now.1),
                b'>' => (level, next.1),
                _ => return,
            };
            for (index, note) in strings.into_iter().enumerate() {
                let place = -0.45 + 0.12 * index as f32;
                let wait = roll * index as f64;
                pull(desk, hand, note, (wait, long * unit), level * force, place);
            }
        }
        Hands::Picks(hand, order, long, level) => {
            let string = order.as_bytes()[at % order.len()];
            if !string.is_ascii_digit() {
                return;
            }
            let string = usize::from(string - b'0') % 8;
            let note = now.1[string % 4] + if string > 3 { 12.0 } else { 0.0 };
            let level = if at % 4 == 0 { 1.2 * level } else { level };
            let place = -0.4 + 0.11 * string as f32;
            pull(desk, hand, note, (0.0, long * unit), level * force, place);
        }
    }
}

/// One string or bar of whoever plays the chords.
fn pull(desk: &mut Desk, hand: Hand, note: f32, (wait, long): (f64, f64), level: f32, place: f32) {
    // The low strings of a small guitar are tuned up between the others.
    let small = matches!(hand, Hand::Ukulele | Hand::Pizz);
    let high = if small && note < -2.0 { 12.0 } else { 0.0 };
    let long = if hand == Hand::Pizz { 0.1 } else { long };
    if hand == Hand::Tines {
        // Small speakers play the octave, and large ones the note.
        let stroke = desk.stroke(note + 12.0, wait, long, 0.42 * level, -place);
        desk.add(Note::ring(Body::Tines, stroke), 0.28, 0.0);
    }
    let level = if hand == Hand::Tines { 0.8 * level } else { level };
    let stroke = desk.stroke(note + high, wait, long, level, place);
    let (note, room) = match hand {
        Hand::Guitar => (Note::string(stroke, 0.0, &mut desk.chance), 0.22),
        Hand::Ukulele => (Note::string(stroke, 0.8, &mut desk.chance), 0.22),
        Hand::Pizz => (Note::string(stroke, 0.9, &mut desk.chance), 0.4),
        Hand::Tines => (Note::ring(Body::Tines, stroke), 0.28),
        Hand::Harp => (Note::ring(Body::Harp, stroke), 0.4),
        Hand::Felt => (Note::ring(Body::Piano, stroke), 0.34),
        Hand::Marimba => (Note::ring(Body::Marimba, stroke), 0.28),
    };
    desk.add(note, room, 0.0);
}

fn bass(desk: &mut Desk, part: &Part, (now, ahead): (Chord, Chord), at: usize, unit: f64) {
    let pattern = part.bass.as_bytes();
    let step = |at: usize| pattern[at % pattern.len()];
    let root = now.0;
    let (note, level) = match step(at) {
        b'R' => (root, 1.0),
        b'r' => (root, 0.62),
        b'f' => (if root >= -16.0 { root - 5.0 } else { root + 7.0 }, 0.75),
        b'o' => (root + 12.0, 0.6),
        b'n' => (ahead.0, 0.55),
        b'l' => (ahead.0 - 1.0, 0.6),
        _ => return,
    };
    let long = (1..8).find(|more| step(at + more) != b'.').unwrap_or(8);
    let stroke = desk.stroke(note, 0.0, 0.93 * long as f64 * unit, 0.3 * level * part.force, 0.0);
    let note = Note::string(stroke, 1.0, &mut desk.chance);
    desk.add(note, 0.04, 0.0);
}

/// The strings hold three notes of the chord.
pub(crate) fn strings(desk: &mut Desk, level: f32, now: Chord, long: f64) {
    for (index, note) in now.1[1..].iter().enumerate() {
        let place = [-0.8, 0.8, 0.1][index];
        let stroke = desk.stroke(*note, 0.0, long, 0.043 * level, place);
        let note = Note::pad(stroke, &mut desk.chance);
        desk.add(note, 0.5, 0.0);
    }
}

/// One note of a line, for so many seconds.
pub(crate) fn sing(
    desk: &mut Desk,
    voice: Voice,
    (note, long): (f32, f64),
    level: f32,
    place: f32,
) {
    let mut ring = |body: Body, high: f32, long: f64, level: f32, place: f32, send: (f32, f32)| {
        let stroke = desk.stroke(note + high, 0.0, long, level, place);
        desk.add(Note::ring(body, stroke), send.0, send.1);
    };
    match voice {
        Voice::Vibes => {
            ring(Body::Bars, 0.0, long, level, place, (0.3, 0.16));
            ring(Body::Celesta, 12.0, long, 0.16 * level, place + 0.12, (0.3, 0.1));
        }
        Voice::Celesta => {
            ring(Body::Celesta, 0.0, long.max(0.8), level, place, (0.45, 0.34));
            ring(Body::Marimba, -12.0, long.max(0.8), 0.6 * level, place, (0.3, 0.2));
        }
        Voice::Marimba => {
            ring(Body::Marimba, 0.0, long, 0.9 * level, place, (0.34, 0.16));
            // The wood under it, an octave down.
            ring(Body::Marimba, -12.0, long, 0.6 * level, -place, (0.3, 0.1));
        }
        Voice::Kalimba => {
            ring(Body::Kalimba, 0.0, long, level, place, (0.34, 0.24));
            ring(Body::Celesta, 12.0, long, 0.14 * level, -place, (0.34, 0.2));
        }
        Voice::Felt => {
            ring(Body::Piano, 0.0, 1.05 * long, level, place, (0.36, 0.14));
            // The strings an octave up that ring along.
            ring(Body::Piano, 12.0, 1.05 * long, 0.12 * level, -place, (0.5, 0.2));
        }
        Voice::Glass => {
            ring(Body::Glass, 0.0, 1.4 * long, level, place, (0.5, 0.4));
            ring(Body::Bars, 0.0, long, 0.3 * level, -place, (0.4, 0.2));
        }
        Voice::Harp => ring(Body::Harp, 0.0, 1.3 * long, level, place, (0.44, 0.24)),
        Voice::Pizz => {
            let stroke = desk.stroke(note, 0.0, 0.1, level, place);
            let note = Note::string(stroke, 0.6, &mut desk.chance);
            desk.add(note, 0.44, 0.1);
        }
        Voice::Flute | Voice::Reed => {
            // Tied to the next one, and a breath after a long one.
            let long = if long > 2.2 { long - 0.3 } else { 0.98 * long };
            let stroke = desk.stroke(note, 0.0, long, level, place);
            let note = if voice == Voice::Flute {
                Note::airy(stroke, &mut desk.chance)
            } else {
                Note::reed(stroke, &mut desk.chance)
            };
            desk.add(note, 0.42, 0.14);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scores;

    const ALL: [&Piece; 8] = [
        &scores::LOW_TIDE,
        &scores::PAPER_KITE,
        &scores::NIGHT_FERRY,
        &scores::BUBBLE_SHOP,
        &scores::STAR_MAP,
        &scores::FRESH_PAINT,
        &scores::WINDOW_LIGHT,
        &scores::SMALL_PARADE,
    ];

    #[test]
    fn every_line_and_pattern_fits_its_part() {
        for (song, piece) in ALL.iter().enumerate() {
            for (number, part) in piece.form.iter().enumerate() {
                let name = format!("song {song}, part {number}");
                for own in part.chords.split([' ', '|']) {
                    assert!(own == "A7b9" || chord(own) != chord("A7b9"), "{name}: {own}");
                }
                for Sung(_, line, ..) in part.lines {
                    assert!(line.split(' ').all(|bar| bar.len() == piece.bar), "{name}: {line}");
                    assert_eq!(line.split(' ').count(), part.bars(), "{name}: {line}");
                }
                for own in part.hands {
                    let (Hands::Strums(_, pattern, ..) | Hands::Picks(_, pattern, ..)) = own;
                    assert_eq!(pattern.len() % piece.bar, 0, "{name}: {pattern}");
                }
                assert_eq!(part.bass.len() % piece.bar, 0, "{name}: {}", part.bass);
                for Tap(_, pattern, ..) in part.taps {
                    assert_eq!(pattern.len() % (2 * piece.bar), 0, "{name}: {pattern}");
                }
            }
        }
    }

    /// Neither the chord nor another line bites a note that is held.
    #[test]
    fn nothing_bites_a_note_that_is_held() {
        let mut all = Vec::new();
        for (song, piece) in ALL.iter().enumerate() {
            for step in 0..piece.size() {
                let (part, at) = piece.part(step);
                let j = step % piece.bar;
                let chord = piece.sounding(step).1;
                let notes: Vec<_> = part
                    .lines
                    .iter()
                    .filter_map(|Sung(_, line, ..)| held(line, (at, j), piece.bar))
                    .collect();
                for note in &notes {
                    let under = chord.iter().chain(&notes).any(|own| bites(*note, *own));
                    if under {
                        let bar = step / piece.bar;
                        all.push(format!(
                            "song {song}, bar {bar} ({at}), {j}: {notes:?} {chord:?}"
                        ));
                    }
                }
            }
        }
        assert!(all.is_empty(), "{} {all:#?}", all.len());
    }
}

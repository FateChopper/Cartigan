//! "Plaza Morning", played by a small band: a nylon guitar, an upright bass, a vibraphone, a flute
//! with a second one below it, a celesta that answers, and light percussion.
//!
//! The melody is the one it always had. What is new is who plays it, the chords under it, and that
//! no verse comes back the same.

use crate::band::{Chord, Line, Piece, chord, lasts, starts, strings};
use crate::instruments::{Body, Drum, Note};
use crate::music::Desk;

/// Eighth notes in a bar.
const BAR: usize = 8;

pub(crate) const PLAZA_MORNING: Piece = Piece {
    key: 5.0,
    bpm: 116.0,
    swing: 0.06,
    bar: BAR,
    level: 1.0,
    form: &[],
    own: Some((64 * BAR, play)),
};

/// The chords of the two halves of a bar.
type Bars = &'static [(&'static str, &'static str)];

const INTRO: Bars = &[("F69", "F69"), ("Fm69", "Fm69"), ("Em7", "A7b9"), ("Dm7", "G13")];
const VERSE: Bars = &[
    ("C69", "C69"),
    ("Am7", "A7b9"),
    ("Dm7", "Dm7"),
    ("G13", "G13"),
    ("C6", "C6"),
    ("C/E", "C/E"),
    ("F69", "F69"),
    ("G9sus", "G13"),
    ("Am7", "Am7"),
    ("Em7", "Em7"),
    ("F69", "F69"),
    ("C/E", "A7b9"),
    ("Dm7", "Dm7"),
    ("G9sus", "G9sus"),
    ("G9", "G9"),
    ("C69", "Dbmaj9"),
];
const BRIDGE: Bars = &[
    ("Am7", "Am7"),
    ("Em7", "Em7"),
    ("F69", "F69"),
    ("C/E", "A7b9"),
    ("Dm7", "Dm7"),
    ("Em7", "Em7"),
    ("F69", "F69"),
    ("G9sus", "G13"),
];
const OUTRO: Bars = &[("Dm7", "Dm7"), ("G9sus", "G13"), ("C69", "C69"), ("C69", "Dbmaj9")];

const FIRST: Line = "5.35.8.. .7.6.5.. 4.46.8.. 7..5.2.. 3.5.8.7. .5..3.5. 6.4.6.8. .5...... \
                     8.7.6.5. .3..5... 6.5.4.3. .5..3... 2.4.6.5. .4..2... 5.4.2.7. .8......";
/// The same tune by someone who knows it by now.
const AGAIN: Line = "5.35.8.. .76.5.35 4.46.8.6 .75.2.5. 3.5.8.7. .5.35... 6.46.8.6 .5......";
const LAST: Line = "5.35.8.. .76.5.35 4.46.8.6 7..5.2.. 3.5.8.78 .5..3.5. 6.4.6.89 .8.75... \
                    8.7.6.5. .3.35... 6.5.4.3. .5..3... 2.4.6.8. .6.4.2.. 5.4.2.7. .8......";
const SONG: Line = "8...6.87 ....5... 6.8.6.53 ........ 4...6.45 ....7.5. 6.5.6.89 ........";
/// A third below it, or whatever else the chord has there.
const BELOW: Line = "6...3.65 ....3... 4.6.4.31 ........ 2...4.23 ....5.3. 4.3.4.65 ........";
const ALONE: Line = "8...6.8. 7...5... 6.8.6.5. 3....... 4...6.4. 5...7.5. 6.5.6.8. 9.......";
/// What answers while the melody takes a breath.
const ANSWERS: Line = "........ ........ ........ .....567 ........ ........ ........ ...2.57. \
                       ........ ......5. ........ ........ ........ .....642 ........ ..35....";
const CALLS: Line = "........ ........ ........ ......35";
const FAREWELL: Line = "........ .....567 ..35.8.. ........";

/// A part of the song: its bars, who plays, and how much they give.
struct Part {
    bars: usize,
    /// Where its chords start.
    chords: (Bars, usize),
    vibes: Option<Line>,
    flutes: Option<(Line, Option<Line>)>,
    celesta: Option<Line>,
    /// Bars of the lines that were played before this part.
    past: usize,
    guitar: Guitar,
    bass: bool,
    /// How many of the percussion play: shaker, stick and drum, congas and triangle.
    beat: usize,
    strings: f32,
    force: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Guitar {
    /// Short chords around the beat.
    Sways,
    /// One string after the other.
    Picks,
}

const REST: Part = Part {
    bars: 8,
    chords: (VERSE, 0),
    vibes: None,
    flutes: None,
    celesta: None,
    past: 0,
    guitar: Guitar::Sways,
    bass: true,
    beat: 1,
    strings: 0.0,
    force: 1.0,
};

/// It grows, takes a breath, comes back whole, and leads into its own start.
const FORM: [Part; 8] = [
    Part { bars: 4, chords: (INTRO, 0), celesta: Some(CALLS), bass: false, force: 0.9, ..REST },
    Part { vibes: Some(FIRST), force: 0.94, ..REST },
    Part {
        chords: (VERSE, 8),
        vibes: Some(FIRST),
        celesta: Some(ANSWERS),
        past: 8,
        beat: 2,
        ..REST
    },
    Part { chords: (BRIDGE, 0), flutes: Some((SONG, Some(BELOW))), beat: 3, strings: 0.8, ..REST },
    Part { vibes: Some(AGAIN), celesta: Some(ANSWERS), beat: 3, ..REST },
    Part {
        chords: (BRIDGE, 0),
        celesta: Some(ALONE),
        guitar: Guitar::Picks,
        beat: 0,
        strings: 1.0,
        force: 0.86,
        ..REST
    },
    Part {
        bars: 16,
        vibes: Some(LAST),
        flutes: Some((LAST, None)),
        celesta: Some(ANSWERS),
        beat: 3,
        strings: 0.7,
        force: 1.04,
        ..REST
    },
    Part { bars: 4, chords: (OUTRO, 0), celesta: Some(FAREWELL), force: 0.88, ..REST },
];

/// The part that a bar belongs to, and its place in it.
fn part(mut bar: usize) -> (&'static Part, usize) {
    for part in &FORM {
        if bar < part.bars {
            return (part, bar);
        }
        bar -= part.bars;
    }
    (&FORM[0], 0)
}

/// The chord on an eighth note of the song, which starts over after its end.
fn sounding(step: usize) -> Chord {
    let (part, at) = part(step / BAR);
    let (bars, first) = part.chords;
    let (one, two) = bars[(first + at) % bars.len()];
    // Before the bridge the song turns to its minor.
    let leaves = std::ptr::eq(part, &FORM[2]) && at + 1 == part.bars;
    let two = if leaves { "E7#5" } else { two };
    chord(if step % BAR < BAR / 2 { one } else { two })
}

/// Adds what the band plays on one eighth note.
fn play(desk: &mut Desk, step: usize, whole: usize, unit: f64) {
    let (j, bar) = (step % BAR, step / BAR);
    let (part, at) = part(bar);
    let now = sounding(step);
    let next = sounding((step + 1) % whole);
    let closes = at + 1 == part.bars;
    guitar(desk, part, (now, next), (bar, j), unit);
    if part.bass {
        let ahead = sounding((step / BAR * BAR + BAR) % whole);
        bass(desk, part, (now, ahead), (bar, j), unit);
    }
    if part.strings > 0.0 && j % 4 == 0 {
        let changes = j == 0 || sounding(step - 4).0 != now.0;
        let same = sounding(step / BAR * BAR + 4).0 == now.0;
        if changes {
            strings(desk, part.strings, now, if same { 8.0 } else { 4.0 } * unit);
        }
    }
    if let Some(line) = part.vibes {
        vibes(desk, part, line, (part.past + at, j), unit);
    }
    if let Some((line, below)) = part.flutes {
        // With the vibraphone it only doubles the melody, an octave up.
        let (high, level) = if part.vibes.is_some() { (12.0, 0.03) } else { (0.0, 0.074) };
        flute(desk, line, (at, j), (high, level * part.force, 0.2), unit);
        if let Some(below) = below {
            flute(desk, below, (at, j), (0.0, 0.048 * part.force, -0.32), unit);
        }
    }
    if let Some(line) = part.celesta {
        let own = part.vibes.is_none() && part.beat == 0;
        celesta(desk, line, (part.past + at, j), if own { 0.11 } else { 0.056 } * part.force, unit);
    }
    percussion(desk, part, (bar, at, j), closes, unit);
}

fn guitar(
    desk: &mut Desk,
    part: &Part,
    (now, next): (Chord, Chord),
    (bar, j): (usize, usize),
    unit: f64,
) {
    match part.guitar {
        Guitar::Sways => {
            // Two bars that belong together. The last chord comes before its bar does.
            let pattern: &[u8; BAR] = if bar % 2 == 0 { b"x..x..o." } else { b".x..o..x" };
            let level = match pattern[j] {
                b'x' => 0.125,
                b'o' => 0.094,
                _ => return,
            };
            let strings = if j + 1 == BAR { next.1 } else { now.1 };
            let long = if j + 1 == BAR { 2.6 } else { 2.1 };
            // Fingers pull all strings at once, almost.
            for (index, note) in strings.into_iter().enumerate() {
                let place = -0.42 + 0.1 * index as f32;
                let stroke =
                    desk.stroke(note, 0.005 * index as f64, long * unit, level * part.force, place);
                let note = Note::string(stroke, 0.0, &mut desk.chance);
                desk.add(note, 0.2, 0.0);
            }
        }
        Guitar::Picks => {
            let order = [0, 2, 1, 3, 2, 1, 3, 2];
            let note = now.1[order[j]] + if j == 3 { 12.0 } else { 0.0 };
            let place = if j % 2 == 0 { -0.45 } else { -0.2 };
            let level = if j % 4 == 0 { 0.17 } else { 0.13 };
            let stroke = desk.stroke(note, 0.0, 5.0 * unit, level * part.force, place);
            let note = Note::string(stroke, 0.0, &mut desk.chance);
            desk.add(note, 0.34, 0.1);
        }
    }
}

fn bass(
    desk: &mut Desk,
    part: &Part,
    (now, ahead): (Chord, Chord),
    (bar, j): (usize, usize),
    unit: f64,
) {
    let root = now.0;
    let fifth = if root >= -16.0 { root - 5.0 } else { root + 7.0 };
    // A fifth over an altered chord would be wrong as often as right, and a new chord wants its root.
    let half = if j == 4 && now.0 != root { root } else { fifth };
    let calm = part.beat == 0;
    let (note, long, level) = match j {
        0 => (root, if calm { 6.0 } else { 2.8 }, 1.0),
        3 if !calm => (root, 0.8, 0.55),
        4 if !calm => (half, 2.6, 0.86),
        // A half step below where it goes next, every other bar.
        7 if !calm && bar % 2 == 1 => (ahead.0 - 1.0, 0.85, 0.6),
        7 if !calm => (ahead.0, 0.85, 0.5),
        _ => return,
    };
    let stroke = desk.stroke(note, 0.0, long * unit, 0.3 * level * part.force, 0.0);
    let note = Note::string(stroke, 1.0, &mut desk.chance);
    desk.add(note, 0.04, 0.0);
}

fn vibes(desk: &mut Desk, part: &Part, line: Line, (bar, j): (usize, usize), unit: f64) {
    let Some(note) = starts(line, bar, j) else { return };
    let long = lasts(line, (bar, j), BAR) * unit;
    // Notes on the beat lean in, high ones shine, and a long one gets the room it needs.
    let level = 0.15 * part.force * (if j % 4 == 0 { 1.0 } else { 0.86 }) * (0.9 + 0.014 * note);
    let mut hit = |note: f32, wait: f64, long: f64, level: f32| {
        let stroke = desk.stroke(note, wait, long, level, 0.1);
        desk.add(Note::ring(Body::Bars, stroke), 0.3, 0.16);
        // The mallet itself, an octave up.
        let stroke = desk.stroke(note + 12.0, wait, long, 0.16 * level, 0.22);
        desk.add(Note::ring(Body::Celesta, stroke), 0.3, 0.1);
    };
    // Now and then it slides in from the step below.
    if j == 0 && bar % 4 == 2 {
        hit(note - if note == 5.0 { 1.0 } else { 2.0 }, 0.0, 0.07, 0.4 * level);
        return hit(note, 0.06, long, level);
    }
    hit(note, 0.0, long, level);
}

fn flute(
    desk: &mut Desk,
    line: Line,
    (bar, j): (usize, usize),
    (high, level, place): (f32, f32, f32),
    unit: f64,
) {
    let Some(note) = starts(line, bar, j) else { return };
    let long = lasts(line, (bar, j), BAR);
    // Tied to the next one, and a breath after a long one.
    let long = if long > 5.0 { long - 1.2 } else { long * 0.98 };
    let stroke = desk.stroke(note + high, 0.0, long * unit, level, place);
    let note = Note::airy(stroke, &mut desk.chance);
    desk.add(note, 0.42, 0.14);
}

fn celesta(desk: &mut Desk, line: Line, (bar, j): (usize, usize), level: f32, unit: f64) {
    let Some(note) = starts(line, bar, j) else { return };
    let long = (lasts(line, (bar, j), BAR) * unit).max(0.8);
    let stroke = desk.stroke(note + 12.0, 0.0, long, level, 0.38);
    desk.add(Note::ring(Body::Celesta, stroke), 0.45, 0.34);
    let stroke = desk.stroke(note, 0.0, long, 0.8 * level, 0.3);
    desk.add(Note::ring(Body::Marimba, stroke), 0.3, 0.2);
}

fn percussion(
    desk: &mut Desk,
    part: &Part,
    (bar, at, j): (usize, usize, usize),
    closes: bool,
    unit: f64,
) {
    let force = part.force;
    let half = 0.5 * unit;
    if part.beat == 0 {
        // Only a triangle that marks the way.
        if j == 0 && at % 2 == 0 {
            desk.hit(Drum::Triangle, 0.0, 0.028, 0.5);
        }
        // And what calls the others back.
        if closes && j >= 4 {
            let level = 0.05 + 0.03 * (j - 4) as f32;
            desk.hit(if j % 2 == 0 { Drum::CongaLow } else { Drum::CongaHigh }, 0.0, level, -0.3);
            desk.hit(Drum::Cabasa, half, 0.4 * level, 0.35);
        }
        return;
    }
    // At the very start the guitar has two bars for itself.
    if bar < 2 {
        return;
    }
    // Beads come in quietly, and with the bass they are part of the band.
    let force = if part.bass { force } else { 0.45 * force };
    // Forth on the beat, back between.
    let forth = [0.16, 0.1, 0.19, 0.095, 0.16, 0.1, 0.2, 0.11][j];
    desk.hit(Drum::Cabasa, 0.0, forth * force, 0.35);
    desk.hit(Drum::Shaker, half * 1.04, 0.075 * force, 0.42);
    if part.beat < 2 {
        return;
    }
    if at == 0 && j == 0 {
        desk.hit(Drum::Wash, 0.0, 0.034, 0.25);
    }
    // The stick plays the pattern that gives the bossa its name.
    let stick: &[u8; BAR] = if bar % 2 == 0 { b"x..x..x." } else { b"..x..x.." };
    if stick[j] == b'x' && !(closes && j >= 4) {
        desk.hit(Drum::Stick, 0.0, 0.15 * force, -0.28);
    }
    let kick = [1.0, 0.0, 0.0, 0.5, 0.9, 0.0, 0.0, 0.5][j];
    if kick > 0.0 {
        desk.hit(Drum::Heart, 0.0, 0.09 * kick * force, 0.0);
    }
    if closes && j >= 4 {
        // Two hands lead into the next part.
        let climb = (j - 3) as f32 * 0.25;
        desk.hit(Drum::CongaHigh, 0.0, (0.05 + 0.05 * climb) * force, -0.35);
        desk.hit(Drum::CongaLow, half, (0.04 + 0.05 * climb) * force, -0.2);
        return;
    }
    if part.beat < 3 {
        return;
    }
    match j {
        2 => desk.hit(Drum::Slap, 0.0, 0.1 * force, -0.38),
        6 => desk.hit(Drum::CongaHigh, 0.0, 0.075 * force, -0.38),
        7 => desk.hit(
            if bar % 2 == 0 { Drum::CongaHigh } else { Drum::CongaLow },
            0.0,
            0.085 * force,
            -0.3,
        ),
        _ => {}
    }
    if j == 3 || (j == 0 && at % 4 == 0) {
        desk.hit(Drum::Triangle, 0.0, 0.026 * force, 0.52);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::band::bites;

    /// All lines of a part that are heard over its chords, and the first bar of each.
    fn lines(part: &Part) -> Vec<(Line, usize)> {
        let (flute, below) = part.flutes.map_or((None, None), |(line, below)| (Some(line), below));
        let past = [(part.vibes, part.past), (part.celesta, part.past)];
        let own = [(flute, 0), (below, 0)];
        past.into_iter().chain(own).filter_map(|(line, first)| Some((line?, first))).collect()
    }

    #[test]
    fn every_line_is_as_long_as_its_part() {
        assert_eq!(FORM.iter().map(|part| part.bars).sum::<usize>(), 64);
        for part in &FORM {
            assert!(part.chords.1 + part.bars <= part.chords.0.len());
            for (line, first) in lines(part) {
                assert!(line.split(' ').all(|bar| bar.len() == BAR), "{line}");
                assert!(line.split(' ').count() >= first + part.bars, "{line}");
            }
        }
    }

    /// A note that is held a semitone above a string of the guitar, or below one, bites.
    #[test]
    fn no_line_bites_the_chord_under_it() {
        let (mut start, mut all) = (0, Vec::new());
        for part in &FORM {
            for (line, first) in lines(part) {
                for step in 0..part.bars * BAR {
                    let (at, j) = (step / BAR, step % BAR);
                    let Some(note) = starts(line, first + at, j) else { continue };
                    let long = lasts(line, (first + at, j), BAR) as usize;
                    // What comes just before a bar already belongs to its chord.
                    let from = if j + 1 == BAR { step + 1 } else { step };
                    if long < 2 {
                        continue;
                    }
                    let to = (step + long).min(part.bars * BAR);
                    let bitten = (from..to.max(from)).filter(|under| {
                        let own = sounding((start * BAR + under) % (64 * BAR)).1;
                        own.iter().any(|own| bites(note, *own))
                    });
                    let bitten = bitten.count();
                    if bitten > 0 {
                        all.push(format!("bar {}, {j}: {note} for {bitten}", start + at));
                    }
                }
            }
            start += part.bars;
        }
        assert!(all.is_empty(), "{all:#?}");
    }
}

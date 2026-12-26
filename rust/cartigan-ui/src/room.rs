//! What makes synthetic sound pleasant: a room around it, and peaks that round off instead of
//! breaking.

use crate::audio::SAMPLE_RATE;

const PATHS: usize = 8;
/// Milliseconds that each path through the room takes. They share no rhythm, so nothing rings.
const LONG: [f32; PATHS] = [31.7, 37.3, 41.9, 47.1, 53.3, 59.9, 67.3, 73.1];
/// The same for the small steps that blur a sound before it reaches the walls.
const BLUR: [f32; 3] = [4.7, 7.9, 12.3];

/// A line that hands back what went in a while ago.
struct Line {
    held: Vec<f32>,
    at: usize,
}

impl Line {
    fn new(milliseconds: f32) -> Self {
        let length = (milliseconds * SAMPLE_RATE as f32 / 1000.0) as usize;
        Self { held: vec![0.0; length.max(1)], at: 0 }
    }

    fn read(&self) -> f32 {
        self.held[self.at]
    }

    fn write(&mut self, value: f32) {
        // Tiny leftovers would make the processor slow.
        self.held[self.at] = if value.abs() < 1e-9 { 0.0 } else { value };
        self.at += 1;
        if self.at == self.held.len() {
            self.at = 0;
        }
    }
}

/// Eight echoes that feed each other, with walls that swallow the highs.
pub struct Room {
    blur: [Line; BLUR.len()],
    paths: [Line; PATHS],
    /// What each path keeps after one round.
    keep: [f32; PATHS],
    dull: [f32; PATHS],
    /// How much of the highs a wall leaves, from 0 to 1.
    open: f32,
    /// Takes the rumble out of what goes in, or low notes would turn to mud.
    rumble: f32,
    /// The loudest that is still in the room, roughly.
    level: f32,
}

impl Room {
    /// `size` stretches the room, and a sound takes `seconds` to die away in it.
    pub fn new(size: f32, seconds: f32, open: f32) -> Self {
        Self {
            blur: BLUR.map(|long| Line::new(long * size)),
            paths: LONG.map(|long| Line::new(long * size)),
            // A thousandth is left after `seconds`.
            keep: LONG.map(|long| 0.001f32.powf(long * size / 1000.0 / seconds)),
            dull: [0.0; PATHS],
            open,
            rumble: 0.0,
            level: 0.0,
        }
    }

    /// Only the room, without the sound that goes in.
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let both = 0.5 * (left + right);
        self.rumble += (both - self.rumble) * 0.026;
        let mut into = both - self.rumble;
        for line in &mut self.blur {
            let old = line.read();
            let fresh = into + 0.6 * old;
            line.write(fresh);
            into = old - 0.6 * fresh;
        }
        let side = 0.25 * (left - right);
        let mut sum = 0.0;
        for ((dull, path), keep) in self.dull.iter_mut().zip(&self.paths).zip(&self.keep) {
            *dull += (path.read() * keep - *dull) * self.open;
            sum += *dull;
        }
        let shared = sum * 2.0 / PATHS as f32;
        let (mut out, mut loud) = ([0.0f32; 2], 0.0f32);
        for (index, (path, dull)) in self.paths.iter_mut().zip(&self.dull).enumerate() {
            let ear = index % 2;
            let own = if ear == 0 { into + side } else { into - side };
            path.write(own + dull - shared);
            // Every other pair is turned around, so both ears hear a different room.
            out[ear] += if index % 4 < 2 { *dull } else { -*dull };
            loud = loud.max(dull.abs());
        }
        self.level = (self.level * 0.9998).max(loud);
        (out[0] * 0.5, out[1] * 0.5)
    }

    pub fn is_quiet(&self) -> bool {
        self.level < 0.000_1
    }
}

/// How much of a sound is above 4 kHz or so, where it starts to hurt. For the tests.
#[cfg(test)]
pub fn harshness(samples: &[f32]) -> f32 {
    let (mut low, mut high, mut all) = ([0.0f32; 2], 0.0f64, 1e-12f64);
    for pair in samples.chunks_exact(2) {
        let value = pair[0];
        low[0] += (value - low[0]) * 0.41;
        low[1] += (low[0] - low[1]) * 0.41;
        high += f64::from(value - low[1]).powi(2);
        all += f64::from(value).powi(2);
    }
    (high / all) as f32
}

/// Leaves what is quiet as it is and bends what is loud, so it never reaches the end.
pub fn soften(value: f32) -> f32 {
    const KNEE: f32 = 0.6;
    let over = value.abs() - KNEE;
    if over <= 0.0 {
        return value;
    }
    const ROOM: f32 = 0.97 - KNEE;
    (KNEE + ROOM * (over / ROOM).tanh()).copysign(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clap_fades_away_on_both_sides() {
        let mut room = Room::new(1.0, 1.6, 0.6);
        room.next(1.0, 1.0);
        let heard: Vec<_> = (0..48_000 * 4).map(|_| room.next(0.0, 0.0)).collect();
        let loudest = |from: usize, to: usize| {
            heard[from..to].iter().map(|(l, r)| l.abs().max(r.abs())).fold(0.0, f32::max)
        };
        assert!(loudest(0, 9_600) > 0.02);
        assert!(loudest(96_000, 192_000) < 0.001);
        assert!(heard.iter().any(|(l, r)| (l - r).abs() > 0.01), "both ears hear something else");
        assert!(room.is_quiet());
    }

    #[test]
    fn nothing_breaks_however_loud_it_is() {
        assert_eq!(soften(0.5), 0.5);
        for step in 0..100 {
            let value = step as f32 * 0.1;
            assert!(soften(value) < 0.98 && soften(-value) == -soften(value));
            assert!(soften(value + 0.1) >= soften(value));
        }
    }
}

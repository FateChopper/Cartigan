//! What makes synthetic sound pleasant: a small room around it, and peaks that round off instead of
//! breaking.

/// Samples that each path through the room takes. They share no factor, so nothing rings.
const PATHS: [usize; 4] = [2473, 3119, 3637, 4273];

/// Four echoes that feed each other, with walls that swallow the highs.
pub struct Room {
    paths: [Vec<f32>; 4],
    at: [usize; 4],
    dull: [f32; 4],
    /// How much comes back from the walls, from 0 to 1.
    live: f32,
    /// The loudest that is still in the room, roughly.
    level: f32,
}

impl Room {
    pub fn new(live: f32) -> Self {
        Self {
            paths: PATHS.map(|length| vec![0.0; length]),
            at: [0; 4],
            dull: [0.0; 4],
            live,
            level: 0.0,
        }
    }

    /// Only the room, without the sound that goes in.
    pub fn next(&mut self, left: f32, right: f32) -> (f32, f32) {
        let mut back = [0.0; 4];
        for (i, back) in back.iter_mut().enumerate() {
            let out = self.paths[i][self.at[i]];
            self.dull[i] += (out - self.dull[i]) * 0.42;
            *back = self.dull[i];
        }
        let [a, b, c, d] = back;
        let mixed = [a + b + c + d, a - b + c - d, a + b - c - d, a - b - c + d];
        let into = [left, right, right, left];
        for i in 0..4 {
            // Tiny leftovers would make the processor slow.
            let value = into[i] * 0.5 + mixed[i] * 0.5 * self.live;
            self.paths[i][self.at[i]] = if value.abs() < 1e-9 { 0.0 } else { value };
            self.at[i] = (self.at[i] + 1) % PATHS[i];
        }
        self.level = (self.level * 0.9998).max(a.abs()).max(b.abs()).max(c.abs()).max(d.abs());
        (a + c * 0.7, b + d * 0.7)
    }

    pub fn is_quiet(&self) -> bool {
        self.level < 0.000_1
    }
}

/// Takes the edge off: everything above a few kilohertz gets quieter, twice as steeply as with one
/// step.
#[derive(Default)]
pub struct Warmth([f32; 2]);

impl Warmth {
    pub fn next(&mut self, value: f32) -> f32 {
        // About 3 kHz at 48000 samples per second.
        const OPEN: f32 = 0.33;
        self.0[0] += (value - self.0[0]) * OPEN;
        self.0[1] += (self.0[0] - self.0[1]) * OPEN;
        self.0[1]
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
        let mut room = Room::new(0.8);
        room.next(1.0, 1.0);
        let heard: Vec<_> = (0..48_000 * 4).map(|_| room.next(0.0, 0.0)).collect();
        let loudest = |from: usize, to: usize| {
            heard[from..to].iter().map(|(l, r)| l.abs().max(r.abs())).fold(0.0, f32::max)
        };
        assert!(loudest(0, 9_600) > 0.05);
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

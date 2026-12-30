//! How the player turns the large folder or game by hand, and how it comes back to rest.

use std::f32::consts::TAU;

/// How fast a piece comes back after it was let go, and how fast it turns to its back.
const HEAVY: f32 = 2.3;
const QUICK: f32 = 9.0;
/// The fastest a finger can send it around, in radians per second.
const FASTEST: f32 = 26.0;
/// How far it can be tipped over.
const TIP: f32 = 1.1;

/// Angles are in radians: around its own axis, and tipped toward the player.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Spin {
    /// When it began to turn by itself, facing the front.
    since: f64,
    /// When a finger came down on it.
    held: Option<f64>,
    /// Where it was at a time, how fast it was, and where it comes to rest.
    from: f64,
    at: [f32; 2],
    speed: [f32; 2],
    goal: [f32; 2],
    rate: f32,
    /// How the piece before it stood when it left, in degrees.
    pub left: [f32; 3],
}

impl Spin {
    pub const fn new(since: f64, left: [f32; 3]) -> Self {
        Self {
            since,
            held: None,
            from: since,
            at: [0.0; 2],
            speed: [0.0; 2],
            goal: [0.0; 2],
            rate: HEAVY,
            left,
        }
    }

    /// Goes on from where it was when it left, at `then`. `left` is how the one before it stands.
    pub fn resumed(self, then: f64, now: f64, left: [f32; 3]) -> Self {
        let gone = now - then;
        let since = self.held.map_or(self.since, |held| self.since + then - held) + gone;
        Self { since, held: None, from: self.from + gone, left, ..self }
    }

    /// For how long it has been turning by itself. It waits while a finger is on it.
    pub fn age(&self, now: f64) -> f64 {
        (self.held.unwrap_or(now) - self.since).max(0.0)
    }

    /// How far the player turned and tipped it.
    pub fn turned(&self, now: f64) -> [f32; 2] {
        if self.held.is_some() {
            return self.at;
        }
        // A spring that never swings past its goal, so a heavy thing seems to settle.
        let t = (now - self.from).clamp(0.0, 60.0) as f32;
        let fade = (-self.rate * t).exp();
        std::array::from_fn(|i| {
            let away = self.at[i] - self.goal[i];
            self.goal[i] + (away + (self.speed[i] + self.rate * away) * t) * fade
        })
    }

    /// Whether it still rolls out after a finger let go, or a finger is on it.
    pub fn is_moving(&self, now: f64) -> bool {
        let far = self.turned(now);
        self.held.is_some() || (0..2).any(|i| (far[i] - self.goal[i]).abs() > 0.004)
    }

    /// How far it still has to go until it rests.
    pub fn rolls(&self, now: f64) -> f32 {
        self.turned(now)[0] - self.goal[0]
    }

    pub fn hold(&mut self, now: f64) {
        self.at = self.turned(now);
        self.speed = [0.0; 2];
        self.held.get_or_insert(now);
        self.from = now;
    }

    /// Follows a finger by this much.
    pub fn drag(&mut self, by: [f32; 2], now: f64) {
        if self.held.is_none() {
            self.hold(now);
        }
        let time = (now - self.from) as f32;
        for (i, by) in by.into_iter().enumerate() {
            self.at[i] += by;
            if time > 0.0 {
                self.speed[i] = self.speed[i] * 0.4 + 0.6 * by / time;
            }
        }
        self.at[1] = self.at[1].clamp(-TIP, TIP);
        self.from = now;
    }

    /// Lets go. It keeps going the way the finger went. `home` brings its front back.
    pub fn release(&mut self, home: bool, now: f64) {
        let Some(held) = self.held.take() else { return };
        self.since += now - held;
        // A finger that rested before it left doesn't throw anything.
        let speed = if now - self.from < 0.08 { self.speed } else { [0.0; 2] };
        self.from = now;
        self.throw(speed, home, HEAVY);
    }

    /// Turns with the stick. `speed` is in radians per second.
    pub fn push(&mut self, speed: [f32; 2], home: bool, now: f64) {
        self.at = self.turned(now);
        self.from = now;
        self.throw(speed, home, HEAVY);
    }

    /// Turns it by itself, for example to show its back.
    pub fn flip(&mut self, by: f32, now: f64) {
        let turned = self.goal[0] + by;
        self.at = self.turned(now);
        self.from = now;
        self.speed = [0.0; 2];
        (self.goal[0], self.rate) = (turned, QUICK);
    }

    /// Brings its front back.
    pub fn settle(&mut self, now: f64) {
        self.release(true, now);
        self.at = self.turned(now);
        self.from = now;
        self.throw([0.0; 2], true, HEAVY);
    }

    fn throw(&mut self, speed: [f32; 2], home: bool, rate: f32) {
        self.speed = speed.map(|speed| speed.clamp(-FASTEST, FASTEST));
        self.rate = rate;
        // Where it would roll out.
        let end: [f32; 2] = std::array::from_fn(|i| self.at[i] + self.speed[i] / rate);
        self.goal = if home {
            [(end[0] / TAU).round() * TAU, 0.0]
        } else {
            [end[0], end[1].clamp(-TIP, TIP)]
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_finger_and_comes_back_to_its_front() {
        let mut spin = Spin::new(0.0, [0.0; 3]);
        spin.hold(1.0);
        for step in 1..=10 {
            spin.drag([0.1, 0.02], 1.0 + f64::from(step) * 0.01);
        }
        assert!((spin.turned(9.0)[0] - 1.0).abs() < 1e-4);
        assert!((spin.age(9.0) - 1.0).abs() < 1e-9, "it waits under the finger");
        spin.release(true, 1.1);
        let [soon, _] = spin.turned(1.2);
        assert!(soon > 1.4, "it keeps going: {soon}");
        let [yaw, pitch] = spin.turned(12.0);
        assert!((yaw / TAU - (yaw / TAU).round()).abs() < 1e-3 && yaw > 6.0);
        assert!(pitch.abs() < 1e-3);
    }

    #[test]
    fn rolls_out_where_it_is_looked_at() {
        let mut spin = Spin::new(0.0, [0.0; 3]);
        spin.push([3.5, 0.0], false, 1.0);
        let end = 3.5 / HEAVY;
        assert!((spin.turned(20.0)[0] - end).abs() < 1e-3);
        spin.flip(1.0, 20.0);
        assert!((spin.turned(30.0)[0] - end - 1.0).abs() < 1e-3);
        spin.push([0.0, 99.0], false, 30.0);
        assert!(spin.turned(60.0)[1] <= TIP + 1e-3);
    }

    #[test]
    fn a_finger_that_rests_throws_nothing() {
        let mut spin = Spin::new(0.0, [0.0; 3]);
        spin.drag([0.2, 0.0], 0.1);
        spin.drag([0.2, 0.0], 0.11);
        spin.release(false, 1.0);
        assert!((spin.turned(9.0)[0] - 0.4).abs() < 1e-3);
    }
}

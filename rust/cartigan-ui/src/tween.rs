/// How sharply a value heads for its target. Higher starts faster and ends slower.
const PULL: f32 = 9.0;

/// A value that glides to its target like a spring that never swings past it. A new target keeps
/// the speed, so holding a direction moves evenly instead of starting over at every step. Reading
/// it never changes it, so both screens can sample the same animation at their own refresh rates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    from: f32,
    to: f32,
    /// Speed at the start, in distance per duration.
    speed: f32,
    start: f64,
    duration: f64,
}

impl Tween {
    pub fn still(value: f32) -> Self {
        Self { from: value, to: value, speed: 0.0, start: 0.0, duration: 0.0 }
    }
    pub fn target(&self) -> f32 {
        self.to
    }
    pub fn end(&self) -> f64 {
        self.start + self.duration
    }
    /// The value, and its speed per second.
    fn state(&self, now: f64) -> (f32, f32) {
        if now >= self.end() || self.duration <= 0.0 {
            return (self.to, 0.0);
        }
        let t = ((now - self.start) / self.duration).max(0.0) as f32;
        let gap = self.from - self.to;
        let push = self.speed + PULL * gap;
        let fade = (-PULL * t).exp();
        let value = self.to + (gap + push * t) * fade;
        let speed = (push - PULL * (gap + push * t)) * fade;
        (value, speed / self.duration as f32)
    }
    pub fn at(&self, now: f64) -> f32 {
        self.state(now).0
    }
    /// Heads for a new target from wherever the value is now.
    pub fn go(&mut self, now: f64, to: f32, duration: f64) {
        let (from, speed) = self.state(now);
        // Faster than this it would swing past the target.
        let limit = PULL * (to - from).abs();
        let speed = (speed * duration as f32).clamp(-limit, limit);
        *self = Self { from, to, speed, start: now, duration };
    }
}

pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Progress of the part of a timeline between two times, eased at both ends.
pub fn phase(t: f32, from: f32, to: f32) -> f32 {
    ease_in_out((t - from) / (to - from))
}

/// There and back again: 0 at the start and end of a period and 1 in its middle.
pub fn swing(now: f64, period: f64) -> f32 {
    let t = (now / period).rem_euclid(1.0) as f32 * 2.0;
    ease_in_out(if t < 1.0 { t } else { 2.0 - t })
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Goes a little past the end and settles there.
pub fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + t * t * (2.1 * t + 1.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_target_keeps_the_speed() {
        let mut tween = Tween::still(0.0);
        tween.go(0.0, 1.0, 0.2);
        let mut last = 0.0;
        let mut steps = Vec::new();
        for frame in 1..=120 {
            let now = f64::from(frame) / 120.0;
            if frame % 12 == 0 {
                tween.go(now, tween.target() + 1.0, 0.2);
            }
            let value = tween.at(now);
            assert!(value >= last, "it never turns back");
            assert!(value <= tween.target() + 0.001, "it never goes past the target");
            steps.push(value - last);
            last = value;
        }
        // Starting over would jump by more than twice as much from one frame to the next.
        assert!(steps.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 0.07), "{steps:?}");
        assert_eq!(tween.at(10.0), tween.target());
    }
}

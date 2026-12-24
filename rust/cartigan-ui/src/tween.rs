/// A value that eases to its target. Reading it never changes it, so both screens can sample the
/// same animation at their own refresh rates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    from: f32,
    to: f32,
    start: f64,
    duration: f64,
}

impl Tween {
    pub fn still(value: f32) -> Self {
        Self { from: value, to: value, start: 0.0, duration: 0.0 }
    }
    pub fn target(&self) -> f32 {
        self.to
    }
    pub fn end(&self) -> f64 {
        self.start + self.duration
    }
    pub fn at(&self, now: f64) -> f32 {
        if now >= self.end() || self.duration <= 0.0 {
            return self.to;
        }
        let t = ((now - self.start) / self.duration).max(0.0) as f32;
        self.from + (self.to - self.from) * ease_out(t)
    }
    /// Heads for a new target from wherever the value is now.
    pub fn go(&mut self, now: f64, to: f32, duration: f64) {
        *self = Self { from: self.at(now), to, start: now, duration };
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

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

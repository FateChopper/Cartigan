//! How a floating folder answers the pointer. No browser is needed here, so `cargo test` can check it.

use std::f32::consts::{PI, TAU};

/// How quick a turn is.
const SPIN: f32 = 6.;
/// A folder stays lifted for this many seconds, so that an edge under the pointer doesn't make it flicker.
const STAYS: f32 = 0.15;

#[derive(Clone, Copy, Debug, Default)]
pub struct Swing {
    pub lift: f32,
    pub spin: f32,
    spin_to: f32,
    speed: f32,
    kick: f32,
    lit: f32,
}

impl Swing {
    /// A click: one turn, and a little higher. More clicks in the first half of a turn don't add turns.
    pub fn press(&mut self) {
        if self.spin_to - self.spin < PI {
            self.spin_to += TAU;
        }
        self.kick = 1.;
    }

    /// One frame. `over` says whether the pointer is on the folder.
    pub fn step(&mut self, over: bool, passed: f32) {
        self.lit = if over { STAYS } else { (self.lit - passed).max(0.) };
        self.kick *= (-passed * 4.).exp();
        let to = if self.lit > 0. { 1. } else { 0. } + self.kick * 0.8;
        self.lift += (to - self.lift) * (1. - (-passed * 9.).exp());
        // Turns like on a soft spring, so it starts and stops gently.
        let off = self.spin - self.spin_to;
        let step = (self.speed + SPIN * off) * passed;
        let rest = (-SPIN * passed).exp();
        self.speed = (self.speed - SPIN * step) * rest;
        self.spin = self.spin_to + (off + step) * rest;
    }
}

/// How far folder `i` moves up as the folders scroll away, where `leave` goes from 0 to 1.
pub fn rise(leave: f32, i: usize) -> f32 {
    leave * (i % 3) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1. / 60.;

    /// The largest change of height and turn from one frame to the next.
    fn largest(swing: &mut Swing, frames: usize, mut each: impl FnMut(usize, &mut Swing) -> bool) -> [f32; 2] {
        let mut most = [0_f32; 2];
        for n in 0..frames {
            let was = *swing;
            let over = each(n, swing);
            swing.step(over, FRAME);
            most = [most[0].max((swing.lift - was.lift).abs()), most[1].max((swing.spin - was.spin).abs())];
        }
        most
    }

    #[test]
    fn scrolling_away_has_no_jumps() {
        for i in 0..8 {
            for n in 0..90 {
                let [a, b] = [n, n + 1].map(|n| rise(n as f32 / 90., i));
                assert!((b - a).abs() < 0.05, "folder {i} jumps from {a} to {b}");
            }
        }
    }

    #[test]
    fn a_click_starts_gently_and_ends_after_one_turn() {
        let mut swing = Swing::default();
        let [lift, spin] = largest(&mut swing, 240, |n, swing| {
            if n == 30 {
                swing.press();
            }
            true
        });
        assert!(lift < 0.2 && spin < 0.3, "{lift} {spin}");
        assert!((swing.spin - TAU).abs() < 0.01 && (swing.lift - 1.).abs() < 0.01, "{swing:?}");
    }

    #[test]
    fn many_clicks_dont_wind_it_up() {
        let mut swing = Swing::default();
        let [lift, spin] = largest(&mut swing, 240, |n, swing| {
            if n % 6 == 0 {
                swing.press();
            }
            true
        });
        assert!(lift < 0.25 && spin < 0.45, "{lift} {spin}");
    }

    #[test]
    fn an_edge_under_the_pointer_doesnt_flicker() {
        let mut swing = Swing::default();
        for _ in 0..120 {
            swing.step(true, FRAME);
        }
        for n in 0..60 {
            swing.step(n % 6 == 0, FRAME);
            assert!(swing.lift > 0.95, "{}", swing.lift);
        }
        for _ in 0..120 {
            swing.step(false, FRAME);
        }
        assert!(swing.lift < 0.01);
    }
}

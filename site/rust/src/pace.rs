//! Keeps the page as quick as the screen it is on. There is no fixed frame rate here: the goal is
//! whatever rate the browser offers. When frames take longer than that, something is drawn with
//! fewer pixels. If that doesn't help, the pixels come back and the goal is what the browser gives.

/// Frames that are looked at together.
const LOOK: usize = 24;
/// Longer than this isn't a slow frame but a pause, such as another tab.
const PAUSE: f64 = 250.;

/// What can be drawn with fewer pixels, the one that shows it least first.
pub const LAND: usize = 0;
pub const FOLDERS: usize = 1;
pub const APP: usize = 2;
const LEAST: [f64; 3] = [0.5, 0.4, 0.5];
/// Above 60 frames a second no more sharpness is given up than this.
const LEAST_QUICK: [f64; 3] = [0.7, 0.7, 0.7];

pub struct Pace {
    times: Vec<f64>,
    /// Milliseconds from one frame to the next that the screen seems to allow.
    pub goal: f64,
    /// The middle of the last frames, and the slowest of them.
    pub middle: f64,
    pub slowest: f64,
    pub detail: [f64; 3],
    active: [bool; 3],
    /// What was just made smaller, from which detail, and how long frames took before.
    trial: Option<(usize, f64, f64)>,
    useless: [bool; 3],
    /// How often it may still find out that the screen itself is slower.
    patience: u8,
    skip: usize,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            times: Vec::new(), goal: 1000. / 60., middle: 0., slowest: 0., detail: [1.; 3], active: [false; 3],
            trial: None, useless: [false; 3], patience: 3, skip: 0,
        }
    }
}

impl Pace {
    fn least(time: f64) -> [f64; 3] {
        if time < 17.6 { LEAST_QUICK } else { LEAST }
    }

    /// Takes the time since the last frame in milliseconds, and what was drawn. True when a detail changed.
    pub fn frame(&mut self, time: f64, active: [bool; 3]) -> bool {
        if active != self.active {
            // The first frames of something new also set it up.
            self.active = active;
            self.times.clear();
            self.skip = 4;
            if let Some((what, before, _)) = self.trial.take() {
                self.detail[what] = before;
                return true;
            }
        }
        if time <= 0. || time > PAUSE {
            return false;
        }
        if self.skip > 0 {
            self.skip -= 1;
            return false;
        }
        self.times.push(time);
        if self.times.len() < LOOK {
            return false;
        }
        self.times.sort_by(f64::total_cmp);
        let (quick, middle) = (self.times[LOOK / 4], self.times[LOOK / 2]);
        self.slowest = self.times[LOOK - 1];
        self.times.clear();
        self.middle = middle;
        // A quarter of the frames came this fast, so the screen can do it.
        if quick < self.goal * 0.93 && quick > 1. {
            self.goal = quick;
        }
        let slow = middle > self.goal * 1.2;
        if let Some((what, before, took)) = self.trial.take()
            && middle > took * 0.94
        {
            // Frames only come on the beat of the screen, so one step may not show yet.
            let least = Self::least(took)[what];
            if self.detail[what] > least + 0.01 {
                self.trial = Some((what, before, took));
                self.detail[what] = (self.detail[what] * 0.8).max(least);
                self.skip = 2;
                return true;
            }
            self.detail[what] = before;
            self.useless[what] = true;
            self.skip = 2;
            return true;
        }
        if !slow || self.patience == 0 && middle < 22. {
            return false;
        }
        let least = Self::least(middle);
        let next = (0..3).find(|&i| active[i] && !self.useless[i] && self.detail[i] > least[i] + 0.01);
        if let Some(what) = next {
            let before = self.detail[what];
            self.trial = Some((what, before, middle));
            self.detail[what] = (before * 0.8).max(least[what]);
            self.skip = 2;
            return true;
        }
        // Fewer pixels don't help, so this is the rate of this screen.
        if active.contains(&true) && self.patience > 0 {
            self.patience -= 1;
            self.goal = middle;
            self.useless = [false; 3];
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs frames on a screen that shows one every `screen` ms, while drawing takes `cost` at full detail.
    fn run(pace: &mut Pace, frames: usize, screen: f64, active: [bool; 3], cost: impl Fn([f64; 3]) -> f64) {
        for _ in 0..frames {
            let steps = (cost(pace.detail) / screen).ceil().max(1.);
            pace.frame(steps * screen, active);
        }
    }

    #[test]
    fn follows_a_quick_screen() {
        for hertz in [60., 90., 120., 144., 165., 240., 360., 480.] {
            let mut pace = Pace::default();
            run(&mut pace, 200, 1000. / hertz, [true, false, false], |_| 1.);
            assert!((pace.goal - 1000. / hertz).abs() < 1., "{hertz}: {}", pace.goal);
            assert_eq!(pace.detail, [1.; 3]);
        }
    }

    #[test]
    fn gives_up_pixels_for_every_frame_of_a_quick_screen() {
        let mut pace = Pace::default();
        let screen = 1000. / 144.;
        run(&mut pace, 60, screen, [false; 3], |_| 1.);
        run(&mut pace, 600, screen, [true, false, false], |d| 8.5 * d[LAND] * d[LAND]);
        assert!((pace.middle - screen).abs() < 0.1, "{}", pace.middle);
        assert!(pace.detail[LAND] >= 0.7 && pace.detail[LAND] < 1.);
    }

    #[test]
    fn a_slower_screen_keeps_its_pixels() {
        let mut pace = Pace::default();
        run(&mut pace, 100, 1000. / 144., [true, false, false], |_| 1.);
        run(&mut pace, 600, 1000. / 60., [true, false, false], |_| 1.);
        assert_eq!(pace.detail, [1.; 3]);
        assert!((pace.goal - 1000. / 60.).abs() < 0.1);
    }

    #[test]
    fn the_app_stays_sharp_longest() {
        let mut pace = Pace::default();
        run(&mut pace, 900, 1000. / 60., [true, false, true], |d| 30. * d[LAND] * d[LAND]);
        assert!(pace.detail[LAND] < 0.8);
        assert_eq!(pace.detail[APP], 1.);
    }
}

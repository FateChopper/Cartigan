//! The live wallpapers go on from the upper screen to the lower one, as one sheet. A finger starts a
//! wave on it, and going through the folders or games carries it along.

use crate::app::{App, Screen, Touch, View};
use crate::scene::RINGS;
use crate::tween::Tween;

/// The lower screen is a little smaller, so it shows a little less of the same sheet. `common.glsl`
/// has the same.
const LESS: f32 = 0.874;

/// Seconds until a wave is gone.
const LASTS: f64 = 2.4;
/// What a finger that moves on leaves behind: how strong, and after how many seconds and how much of
/// the screen's height the next one comes.
const TRAIL: (f32, f64, f32) = (0.42, 0.13, 0.05);
/// How far the sheet goes for the next folder, and the most for a jump, and in how many seconds.
const STEP: f32 = 0.34;
const JUMP: f32 = 1.7;
const GOES: f64 = 0.75;
/// How far a finger takes the sheet along for the height of the screen.
const PULLS: f32 = 1.0;

#[derive(Debug, Clone, Copy)]
struct Wave {
    /// Where on the sheet.
    at: [f32; 2],
    since: f64,
    strength: f32,
}

#[derive(Debug, Clone)]
pub(crate) struct Water {
    waves: [Option<Wave>; RINGS],
    next: usize,
    /// Where the finger started the last one.
    finger: Option<(Screen, f32, f32, f64)>,
    /// How far to the side the finger that is down was last.
    pulls: Option<f32>,
    /// How far it was carried to the side.
    walk: Tween,
    /// The folder and the game that were chosen in the last frame, and the app.
    chosen: Option<(usize, usize, usize)>,
}

impl Default for Water {
    fn default() -> Self {
        Self {
            waves: [None; RINGS],
            next: 0,
            finger: None,
            pulls: None,
            walk: Tween::still(0.0),
            chosen: None,
        }
    }
}

/// The place on the sheet that a screen shows there, in shares of its height from its left upper corner.
/// The upper one is from 1 down to 0, and the lower one goes on below.
fn on_sheet(lower: bool, wide: f32, x: f32, y: f32) -> [f32; 2] {
    if lower { [(x - wide / 2.0) * LESS, -y * LESS] } else { [x - wide / 2.0, 1.0 - y] }
}

impl App {
    fn sheet_moves(&self) -> bool {
        self.prefs.waves
            && !self.prefs.reduced_motion
            && self.view != View::Playing
            && self.wallpaper_now().is_sheet()
    }

    /// A finger on the glass is one on the sheet, whatever else it does there.
    pub(crate) fn stir(&mut self, screen: Screen, touch: Touch, x: f32, y: f32, now: f64) {
        let strength = match touch {
            Touch::Down => 1.0,
            Touch::Move => TRAIL.0,
            Touch::Up | Touch::Cancel => {
                (self.water.finger, self.water.pulls) = (None, None);
                return;
            }
        };
        if !self.sheet_moves() {
            return;
        }
        // Where there is only one screen, the scene of the upper half fills it.
        let halves = self.halves(now);
        let (x, y, screen) = match halves {
            Some(halves) => {
                let half = halves[screen as usize];
                (x + half.x, y + half.y, Screen::Upper)
            }
            None => (x, y, screen),
        };
        let (w, h) = halves.map_or_else(|| self.size(screen), |[whole, _]| (whole.w, whole.h));
        let (x, y) = (x / h, y / h);
        // A list that a finger pulls to the side takes the sheet along.
        let last = self.water.pulls.replace(x).filter(|_| touch == Touch::Move);
        if let Some(last) = last.filter(|last| *last != x) {
            let to = self.water.walk.target() + (last - x) * PULLS;
            self.water.walk.go(now, to, GOES);
            self.animate(now, GOES);
        }
        if touch == Touch::Move {
            let Some((before, from_x, from_y, since)) = self.water.finger else { return };
            let far = (x - from_x).hypot(y - from_y);
            if before != screen || now - since < TRAIL.1 || far < TRAIL.2 {
                return;
            }
        }
        self.water.finger = Some((screen, x, y, now));
        let at = on_sheet(screen == Screen::Lower, w / h, x, y);
        let next = self.water.next;
        self.water.waves[next] = Some(Wave { at, since: now, strength });
        self.water.next = (next + 1) % RINGS;
        self.animate(now, LASTS);
    }

    /// Notices another choice, and lets the sheet go along.
    pub(crate) fn follow_water(&mut self, now: f64) {
        let chosen = (self.filter, self.selected, self.app_selected);
        let before = self.water.chosen.replace(chosen);
        let Some(before) = before.filter(|before| *before != chosen) else { return };
        if !self.sheet_moves() {
            return;
        }
        // Another folder begins with its first game, which isn't a step of its own.
        let steps = |from: usize, to: usize| to as f32 - from as f32;
        let far = match steps(before.0, chosen.0) {
            0.0 => steps(before.1, chosen.1) + steps(before.2, chosen.2),
            far => far,
        };
        let to = self.water.walk.target() + (far * STEP).clamp(-JUMP, JUMP);
        self.water.walk.go(now, to, GOES);
        self.animate(now, GOES);
    }

    /// How far the sheet was carried and how fast that goes, and its waves: where each one began, how
    /// many seconds ago, and how strong it is.
    pub(crate) fn water(&self, now: f64) -> ([f32; 2], [[f32; 4]; RINGS]) {
        let waves = self.water.waves.map(|wave| {
            let Some(Wave { at: [x, y], since, strength }) = wave else { return [0.0; 4] };
            let age = now - since;
            if !(0.0..LASTS).contains(&age) || !self.sheet_moves() {
                return [0.0; 4];
            }
            let left = 1.0 - (age / LASTS) as f32;
            let comes = (age as f32 / 0.07).min(1.0);
            [x, y, age as f32, strength * comes * left * left.sqrt()]
        });
        let (far, fast) = self.water.walk.state(now);
        ([far, fast], waves)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_starts_a_wave_and_takes_the_sheet_along() {
        let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
        app.resize(Screen::Lower, 1240.0, 1080.0);
        assert_eq!(app.water(1.0), ([0.0; 2], [[0.0; 4]; RINGS]));
        app.stir(Screen::Lower, Touch::Down, 600.0, 900.0, 1.0);
        let (_, [first, ..]) = app.water(1.5);
        assert!(first[1] < 0.0 && first[2] == 0.5 && first[3] > 0.3);
        app.stir(Screen::Lower, Touch::Move, 300.0, 900.0, 1.5);
        app.stir(Screen::Lower, Touch::Up, 300.0, 900.0, 1.6);
        assert!(app.water(1.55).0[1] > 0.0);
        let ([walk, fast], waves) = app.water(3.0);
        assert!(walk > 0.0 && fast == 0.0 && waves[0][3] > 0.0 && waves[1][3] > 0.0);
        // Then it lies still, and it always does for someone who wants no motion.
        assert_eq!(app.water(9.0).1, [[0.0; 4]; RINGS]);
        app.prefs.reduced_motion = true;
        app.stir(Screen::Lower, Touch::Down, 600.0, 900.0, 10.0);
        assert_eq!(app.water(10.5), ([walk, 0.0], [[0.0; 4]; RINGS]));
    }

    #[test]
    fn the_sheet_goes_on_from_one_screen_to_the_other() {
        let above = on_sheet(false, 1.8, 1.2, 1.0);
        let below = on_sheet(true, 1.2, 0.6 + 0.3 / LESS, 0.0);
        assert!((above[0] - below[0]).abs() < 1e-4 && (above[1] - below[1]).abs() < 1e-4);
    }
}

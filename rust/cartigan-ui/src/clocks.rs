//! Underclock: the processor gets a lower top speed, so the device stays cooler and lasts longer.
//! AYN's and Retroid's handhelds have a service of their own for that, see `Clocks.java`.

use serde::Deserialize;

use crate::app::{App, Effect, Row};
use crate::audio::Sound;

/// Off, and from the smallest step to the largest. `Clocks.java` knows the speeds.
const LEVELS: [&str; 4] = ["Off", "Light", "Medium", "Strong"];

/// What the device says about it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Clocks {
    /// There is a way to change the speed.
    pub there: bool,
    /// The level that the device didn't take, or 0.
    pub refused: u8,
    /// The top speed of the fastest cores in MHz, now and at most. 0 is unknown.
    pub now: u32,
    pub full: u32,
}

impl App {
    fn clocks(&self) -> &Clocks {
        &self.power.device.clocks
    }

    pub(crate) fn underclock_row(&self) -> Option<Row> {
        self.clocks().there.then_some(Row::Underclock)
    }

    /// The top speed, as a fact for the page.
    pub(crate) fn clock_fact(&self) -> Option<Row> {
        let Clocks { there: true, now, full, .. } = *self.clocks() else { return None };
        let giga = |mega: u32| f64::from(mega) / 1000.0;
        (now > 0 && full > 0).then(|| {
            let text = format!("{:.1} of {:.1} GHz", giga(now), giga(full));
            Row::Fact("Fastest speed", text)
        })
    }

    pub(crate) fn underclock_options() -> Vec<String> {
        LEVELS.map(Into::into).into()
    }

    pub(crate) fn underclock_text(&self) -> String {
        LEVELS[usize::from(self.prefs.underclock).min(LEVELS.len() - 1)].into()
    }

    /// The next level, or the one before. A goes around at the end.
    pub(crate) fn turn_underclock(&mut self, forward: bool, pressed: bool, now: f64) {
        let own = usize::from(self.prefs.underclock).min(LEVELS.len() - 1);
        let next = if forward { own + 1 } else { own.wrapping_sub(1) };
        let next = if pressed { next % LEVELS.len() } else { next };
        if next >= LEVELS.len() {
            return self.sound(Sound::Edge);
        }
        self.prefs.underclock = next as u8;
        self.save();
        self.sound(Sound::Toggle);
        self.touch_state();
        self.animate(now, 0.05);
    }

    /// Tells the device, and again whenever it may have forgotten.
    pub(crate) fn sync_underclock(&mut self) {
        let level = self.prefs.underclock.min(LEVELS.len() as u8 - 1);
        if !self.clocks().there || self.power.clocked == Some(level) {
            return;
        }
        // Without a level from before there is nothing to undo.
        if self.power.clocked.replace(level).is_some() || level > 0 {
            self.effects.push(Effect::Underclock(level));
        }
    }

    /// The device may have gone back to its own speed, for example in sleep or with another
    /// performance mode.
    pub(crate) fn forget_underclock(&mut self) {
        if self.prefs.underclock > 0 {
            self.power.clocked = None;
        }
    }

    /// The device didn't take the level, so the page doesn't claim it either.
    pub(crate) fn check_underclock(&mut self, now: f64) {
        let refused = self.clocks().refused;
        if refused > 0 && refused == self.prefs.underclock {
            self.prefs.underclock = 0;
            self.save();
            self.say("This device didn't take a lower speed. Underclock is off.", now);
        }
    }
}

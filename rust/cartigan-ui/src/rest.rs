//! Deep rest: Wi-Fi and Bluetooth go off with the screens, so a closed device uses less of its
//! battery. And what it lost the last time it was closed, see `Rest.java`.

use serde::Deserialize;

use crate::app::{App, Effect, Row, duration};
use crate::audio::Sound;

/// What the device says about it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Rest {
    /// There is a way to turn both off.
    pub there: bool,
    /// The device didn't do it.
    pub refused: bool,
    /// Percent of the battery that the last long rest took.
    pub lost: u8,
    /// How long that was, or 0 before the first one.
    pub minutes: u32,
}

impl App {
    fn rest(&self) -> &Rest {
        &self.power.device.rest
    }

    pub(crate) fn rest_row(&self) -> Option<Row> {
        self.rest().there.then_some(Row::DeepRest)
    }

    /// What the last long rest took, as a fact for the page.
    pub(crate) fn rest_fact(&self) -> Option<Row> {
        let Rest { lost, minutes, .. } = *self.rest();
        let time = duration(u64::from(minutes) * 60).filter(|_| minutes > 0)?;
        Some(Row::Fact("Used while it was closed", format!("{lost}% in {time}")))
    }

    pub(crate) fn turn_rest(&mut self, now: f64) {
        self.prefs.deep_rest = !self.prefs.deep_rest;
        self.save();
        self.sound(Sound::Toggle);
        self.touch_state();
        self.animate(now, 0.05);
    }

    pub(crate) fn sync_rest(&mut self) {
        let on = Some(self.prefs.deep_rest);
        if self.rest().there && self.power.rests != on {
            self.power.rests = on;
            self.effects.push(Effect::DeepRest(self.prefs.deep_rest));
        }
    }

    /// The device didn't do it, so the page doesn't claim it either.
    pub(crate) fn check_rest(&mut self, now: f64) {
        if self.rest().refused && self.prefs.deep_rest {
            self.prefs.deep_rest = false;
            self.save();
            self.say("This device kept Wi-Fi or Bluetooth on. Deep rest is off.", now);
        }
    }
}

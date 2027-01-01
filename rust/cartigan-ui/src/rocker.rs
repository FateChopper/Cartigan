//! The volume buttons outside of Cartigan. Its own slider also stands on top of other apps, see
//! `Rocker.java`, so that there is one and the same everywhere. The service of the AYN button shows
//! it. Without that, Android's slider stays, because no other app may see the buttons.

use crate::app::{Access, App, Effect, Row};
use crate::audio::Sound;

impl App {
    /// The choices of [`Row::Rocker`].
    pub(crate) const REACH: [&'static str; 2] = ["Only in Cartigan", "In every app"];

    pub(crate) fn rocker_text(&self) -> String {
        if self.strip.allowed {
            Self::REACH[usize::from(self.prefs.volume_everywhere)].into()
        } else {
            "Turn on for every app".into()
        }
    }

    pub(crate) fn rocker_about(&self) -> &'static str {
        match (self.strip.allowed, self.prefs.volume_everywhere) {
            (true, true) => {
                "This slider shows in every app and game. Android's own stays for calls, alarms, \
                 cameras and a TV. A reading app that turns its pages with the volume buttons can \
                 keep them: press Y on it in Apps."
            }
            (true, false) => "In other apps and games you see Android's own slider.",
            (false, _) => self.by_maker(
                "In other apps you see Android's own slider until you turn on the AYN button for \
                 Cartigan. Press A, and Android's list opens.",
                "In other apps you see Android's own slider until you turn on Cartigan's helper. \
                 Press A, and Android's list opens.",
            ),
        }
    }

    pub(crate) fn turn_rocker(&mut self, now: f64) {
        if !self.strip.allowed {
            return self.effects.push(Effect::Allow(Access::Ayn));
        }
        self.prefs.volume_everywhere = !self.prefs.volume_everywhere;
        self.save();
        self.sound(Sound::Toggle);
        self.touch_state();
        self.animate(now, 0.05);
    }

    /// Whether the volume buttons stay with the chosen app.
    fn keeps_buttons(&self) -> bool {
        self.chosen_app().is_some_and(|app| self.prefs.own_buttons.contains(&app.package))
    }

    /// The row for it, where Cartigan's slider would take them.
    pub(crate) fn buttons_row(&self) -> Option<Row> {
        (self.strip.allowed && self.prefs.volume_everywhere).then_some(Row::Buttons)
    }

    pub(crate) fn buttons_text(&self) -> &'static str {
        if self.keeps_buttons() { "Left to the app" } else { "Change the volume" }
    }

    pub(crate) fn turn_buttons(&mut self, now: f64) {
        let Some(package) = self.chosen_app().map(|app| app.package.clone()) else { return };
        if !self.prefs.own_buttons.remove(&package) {
            self.prefs.own_buttons.insert(package);
        }
        self.save();
        self.sound(Sound::Toggle);
        self.touch_state();
        self.animate(now, 0.05);
    }
}

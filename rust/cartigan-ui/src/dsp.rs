//! JamesDSP, an app of its own that can do the sound instead of Cartigan's equalizer. It takes no
//! orders from other apps, so Cartigan steps aside for it and opens it.

use crate::app::{Any, App, Effect, Menu, Row};
use crate::audio::Sound;

/// The one for every device, and the one for devices with root.
const PACKAGES: [&str; 2] = ["me.timschneeberger.rootlessjamesdsp", "james.dsp"];

impl App {
    fn dsp_app(&self) -> Option<&'static str> {
        PACKAGES.into_iter().find(|package| self.installed.contains(*package))
    }

    /// JamesDSP does the sound. Both at once would get in each other's way.
    pub(crate) fn dsp_on(&self) -> bool {
        self.prefs.james_dsp && (!self.apps_ready || self.dsp_app().is_some())
    }

    pub(crate) fn open_dsp(&mut self, now: f64) {
        self.open_menu(Menu::Dsp, now);
    }

    pub(crate) fn dsp_rows(&self) -> Vec<Row> {
        if self.dsp_on() || self.dsp_app().is_some() {
            vec![Row::DspUse, Row::DspOpen]
        } else {
            vec![Row::DspSite]
        }
    }

    pub(crate) fn dsp_text(&self, row: &Row) -> (String, String) {
        let (label, value) = match row {
            Row::DspUse => ("Use JamesDSP for the sound", if self.dsp_on() { "On" } else { "Off" }),
            Row::DspOpen => ("Effects and settings", "Open JamesDSP"),
            _ => ("Get JamesDSP", "f-droid.org"),
        };
        (label.into(), value.into())
    }

    pub(crate) fn use_dsp(&mut self, row: &Row, now: f64) {
        if *row == Row::DspSite {
            self.sound(Sound::Select);
            return self.effects.push(Effect::OpenAny(Any::JamesDsp));
        }
        if *row == Row::DspUse {
            self.sound(Sound::Toggle);
            self.prefs.james_dsp = !self.prefs.james_dsp;
            self.save();
            if !self.prefs.james_dsp {
                let text = if self.tone().on {
                    "Cartigan's equalizer is back. Stop JamesDSP in its app too."
                } else {
                    "JamesDSP is off in Cartigan. Stop it in its app too."
                };
                return self.say(text, now);
            }
        } else {
            self.sound(Sound::Select);
        }
        // Only its own app can start it, and Android asks the player there.
        if let Some(package) = self.dsp_app() {
            self.effects.push(Effect::OpenApp(package.into()));
        }
    }
}

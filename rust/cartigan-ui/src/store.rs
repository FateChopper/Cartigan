//! The round button that opens one app of the player's choice, such as a store.

use crate::app::{App, Effect, Menu, Row};
use crate::audio::Sound;
use crate::kinds::Kind;

impl App {
    /// The chosen app, if it is on the device.
    pub(crate) fn store_app(&self) -> Option<usize> {
        let own = self.prefs.store.as_ref()?;
        self.apps.iter().position(|app| app.package == *own)
    }

    /// Every app to choose from, stores first.
    pub(crate) fn store_rows(&self) -> Vec<Row> {
        if self.apps.is_empty() {
            return vec![Row::Fact("No apps yet", String::new())];
        }
        let mut all: Vec<usize> = (0..self.apps.len()).collect();
        all.sort_by_key(|index| match self.kinds[*index] {
            Kind::Stores => 0,
            Kind::Games => 1,
            Kind::Emulators => 2,
            Kind::Media => 3,
            Kind::Social => 4,
            Kind::Internet => 5,
            Kind::Tools => 6,
        });
        all.into_iter().map(Row::StoreChoice).collect()
    }

    /// The list of apps, on the one that the button opens now.
    pub(crate) fn choose_store(&mut self, now: f64) {
        self.open_menu(Menu::Store, now);
        let own = self.store_app().map(Row::StoreChoice);
        let place = self.store_rows().iter().position(|row| Some(row) == own.as_ref());
        self.panel_row = place.unwrap_or(0);
        self.follow_menu(now);
    }

    /// Opens the chosen app. Without one, or when it is gone, it asks for one.
    pub(crate) fn open_store(&mut self, now: f64) {
        // Right after the start the list of apps isn't there yet.
        let here = !self.apps_ready || self.store_app().is_some();
        match self.prefs.store.clone().filter(|_| here) {
            Some(package) => {
                self.effects.push(Effect::OpenApp(package));
                self.sound(Sound::Game);
            }
            None => self.choose_store(now),
        }
    }

    pub(crate) fn use_store_choice(&mut self, index: usize, now: f64) {
        let Some(app) = self.apps.get(index) else { return };
        self.prefs.store = Some(app.package.clone());
        self.save();
        self.close_panel(now);
        self.sound(Sound::Select);
    }
}

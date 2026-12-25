//! Another app on the lower screen while a game runs above, such as a chat or a guide.

use std::cmp::Reverse;

use crate::app::{App, Effect, Menu, Row, View};
use crate::audio::Sound;
use crate::kinds::Kind;

/// Apps that stay at the top of the list once they were used here.
const KEPT: usize = 6;

impl App {
    /// The apps to choose from: the ones used here before, then those that go well with a game.
    pub(crate) fn beside_rows(&self) -> Vec<Row> {
        let own = self.prefs.session.as_ref().and_then(|session| session.player.as_deref());
        let own = own.map(|choice| cartigan_core::systems::split(choice).0);
        let mut all: Vec<usize> =
            (0..self.apps.len()).filter(|index| Some(&*self.apps[*index].package) != own).collect();
        all.sort_by_key(|index| {
            let used = self.prefs.beside.iter().rposition(|p| *p == self.apps[*index].package);
            let kind = match self.kinds[*index] {
                Kind::Social => 0,
                Kind::Media => 1,
                Kind::Internet => 2,
                Kind::Tools => 3,
                Kind::Stores => 4,
                Kind::Games | Kind::Emulators => 5,
            };
            (Reverse(used.map_or(0, |place| place + 1)), kind)
        });
        if all.is_empty() {
            return vec![Row::Fact("No apps yet", String::new())];
        }
        let more = (!self.strip.allowed).then_some(Row::Ayn);
        all.into_iter().map(Row::Beside).chain(more).collect()
    }

    pub(crate) fn open_beside(&mut self, now: f64) {
        self.open_menu(Menu::Beside, now);
    }

    pub(crate) fn use_beside(&mut self, index: usize, now: f64) {
        let Some(app) = self.apps.get(index) else { return };
        let package = app.package.clone();
        self.prefs.beside.retain(|own| *own != package);
        self.prefs.beside.push(package.clone());
        let extra = self.prefs.beside.len().saturating_sub(KEPT);
        self.prefs.beside.drain(..extra);
        self.save();
        self.close_panel(now);
        self.sound(Sound::Select);
        self.effects.push(Effect::OpenBeside(package));
    }

    /// Cartigan covers the other app on the lower screen again, and the buttons go back to the game.
    pub fn beside_over(&mut self, now: f64) {
        self.wake(now);
        if self.view == View::Playing {
            self.stop_clock(now);
            self.resume(now);
        }
    }
}

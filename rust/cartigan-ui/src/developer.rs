//! The settings for whoever wants to know how Cartigan runs.

use crate::app::{App, DEVELOPER, Filter, Row, Screen, Tab, View};
use crate::audio::Sound;
use crate::pace::{Pace, PictureStats};
use crate::tween::{Tween, ease_in_out};

/// Seconds at full speed without input. 0 is always.
pub(crate) const FULL_SPEEDS: [u16; 3] = [10, 60, 0];

/// Labels of what can only be read.
pub(crate) const UPPER: &str = "Upper screen";
pub(crate) const LOWER: &str = "Lower screen";
pub(crate) const SCREEN: &str = "Screen";
pub(crate) const LAST_INSERT: &str = "Last loading animation";
pub(crate) const IN_MEMORY: &str = "Pictures in memory";
pub(crate) const UPLOADS: &str = "Picture uploads";
pub(crate) const ABOVE: &str = "Uploads above";
pub(crate) const BELOW: &str = "Uploads below";
pub(crate) const CHIP: &str = "Graphics chip";

/// Seconds until a switch has moved to its other side.
const FLIP: f64 = 0.18;

pub(crate) fn full_speed(seconds: u16) -> String {
    match seconds {
        0 => "Always".into(),
        60 => "For 1 minute".into(),
        _ => format!("For {seconds} seconds"),
    }
}

/// Loading animations that play one after another, without a game that starts.
#[derive(Debug)]
pub(crate) struct Rehearsal {
    /// Games that are still to come, the next one last.
    left: Vec<String>,
    played: usize,
    /// Frames and missed refreshes of all of them, on each screen.
    counts: [(u32, u32); 2],
    /// The system whose machine missed the most, and how many.
    worst: Option<(String, u32)>,
    /// The system of the machine that plays now.
    system: String,
    /// The folder and the game that were chosen before.
    from: (Filter, Option<String>),
}

/// How many of all frames were on time.
fn on_time((drawn, late): (u32, u32)) -> String {
    format!("{drawn} of {}", drawn + late)
}

fn uploads(stats: PictureStats) -> String {
    if stats.peak.is_zero() {
        return "None yet".into();
    }
    let peak = stats.peak.as_secs_f64() * 1000.0;
    if stats.samples == 0 {
        format!("{peak:.1} ms peak")
    } else {
        format!("{peak:.1} ms peak, {}/{} late", stats.late, stats.samples)
    }
}

impl App {
    /// Android calls this once per physical display. Both halves share a single
    /// interval when they draw into the same window.
    pub fn read_picture_stats(&mut self, screen: Screen, pace: &mut Pace) {
        let run = self.prefs.show_rate.then_some(self.picture_run);
        self.picture_stats[screen as usize] = pace.picture_stats(run);
    }

    /// Which group of settings is open.
    pub fn settings_tab(&self) -> usize {
        self.settings_tab
    }

    /// Android swaps which view is on top. Facts labelled by position follow the glass.
    fn display_order(&self) -> [Screen; 2] {
        if self.upside_down() {
            [Screen::Lower, Screen::Upper]
        } else {
            [Screen::Upper, Screen::Lower]
        }
    }

    fn has_frames(&self, counts: [(u32, u32); 2]) -> bool {
        counts[0].0 > 0 || (!self.is_alone() && counts[1].0 > 0)
    }

    pub(crate) fn developer_rows(&self) -> Vec<Row> {
        let [above, below] = self.display_order();
        let screen = |screen: Screen| {
            let ((w, h), hertz) = (self.size(screen), self.hertz[screen as usize]);
            format!("{w:.0} by {h:.0}, {hertz:.0} Hz")
        };
        let insert = self.insert_rate.filter(|all| self.has_frames(*all)).map_or(
            "None yet".to_owned(),
            |all| {
                let sum = if self.is_alone() {
                    all[0]
                } else {
                    (all[0].0 + all[1].0, all[0].1 + all[1].1)
                };
                let lite = if self.eases.lite { ", simpler consoles" } else { "" };
                format!("{} frames on time{lite}", on_time(sum))
            },
        );
        let (count, bytes) = self.art.weight();
        let mut rows = vec![Row::ShowRate, Row::Rehearse, Row::Fact(LAST_INSERT, insert)];
        rows.push(Row::FullSpeed);
        if self.is_alone() {
            rows.push(Row::Fact(SCREEN, screen(Screen::Upper)));
        } else {
            rows.push(Row::Fact(UPPER, screen(above)));
            rows.push(Row::Fact(LOWER, screen(below)));
        }
        if !self.chip.is_empty() {
            rows.push(Row::Fact(CHIP, self.chip.clone()));
        }
        rows.push(Row::Fact(
            IN_MEMORY,
            format!("{count} pictures, {} MB", bytes.div_ceil(1 << 20)),
        ));
        rows.extend([Row::Reload, Row::Report, Row::AndroidDeveloper]);
        if self.prefs.show_rate {
            let labels = if self.is_alone() { &[UPLOADS][..] } else { &[ABOVE, BELOW][..] };
            for (&label, side) in labels.iter().zip([above, below]) {
                if let Some(stats) = self.picture_stats[side as usize] {
                    rows.push(Row::Fact(label, uploads(stats)));
                }
            }
        }
        rows
    }

    /// Whether what never stops may move with half the frames now.
    pub(crate) fn slows_down(&self, now: f64) -> bool {
        let after = f64::from(self.prefs.full_speed);
        after > 0.0 && now - self.last_input >= after
    }

    pub(crate) fn load_again(&mut self, now: f64) {
        self.art.clear();
        self.sound(Sound::Toggle);
        self.say("The pictures load again as you see them.", now);
        self.animate(now, 0.5);
    }

    // Switches ------------------------------------------------------------------------------------

    /// Which way the switch of a row points, if it has one.
    pub(crate) fn switched(&self, row: &Row) -> Option<bool> {
        if !Self::is_switch(row) {
            return None;
        }
        match self.row_text(row).1.as_str() {
            "On" => Some(true),
            "Off" => Some(false),
            _ => None,
        }
    }

    pub(crate) fn flip_switch(&mut self, row: &Row, now: f64) {
        // One that was still on its way turns back from where it is.
        let left = match &self.flip {
            Some((last, since)) if last == row => (FLIP - (now - since)).max(0.0),
            _ => 0.0,
        };
        self.flip = Some((row.clone(), now - left));
        self.animate(now, FLIP + 0.03);
    }

    /// Where the knob of a switch is, from 0 for off to 1 for on.
    pub(crate) fn knob(&self, row: &Row, on: bool, now: f64) -> f32 {
        let gone = match &self.flip {
            Some((last, since)) if last == row && !self.prefs.reduced_motion => {
                ease_in_out(((now - since) / FLIP) as f32)
            }
            _ => 1.0,
        };
        if on { gone } else { 1.0 - gone }
    }

    // Every loading animation -----------------------------------------------------------------------

    pub(crate) fn is_rehearsing(&self) -> bool {
        self.rehearsal.is_some()
    }

    pub(crate) fn rehearse(&mut self, now: f64) {
        let refusal = if self.games().is_empty() {
            Some("Add some games first. Each one brings the machine of its system.")
        } else if self.prefs.reduced_motion {
            Some("Turn off Reduce motion first. It leaves these animations out.")
        } else if self.session_game().is_some() {
            Some("Take out the game that is still inserted first.")
        } else {
            None
        };
        if let Some(text) = refusal {
            self.say(text, now);
            return self.sound(Sound::Edge);
        }
        let mut systems: Vec<&str> = Vec::new();
        let mut left: Vec<String> = Vec::new();
        for game in self.games() {
            if !systems.contains(&game.system.as_str()) {
                systems.push(&game.system);
                left.push(game.id.clone());
            }
        }
        left.reverse();
        let from = (self.filters[self.filter].clone(), self.game().map(|game| game.id.clone()));
        self.rehearsal = Some(Rehearsal {
            left,
            played: 0,
            counts: [(0, 0); 2],
            worst: None,
            system: String::new(),
            from,
        });
        self.filter = self.place_of(&Filter::All);
        self.next_rehearsal(now);
    }

    /// Goes on with the next one, or back to the settings after the last.
    pub(crate) fn next_rehearsal(&mut self, now: f64) {
        let (insert, alone) = (self.insert_rate.take(), self.is_alone());
        let Some(rehearsal) = &mut self.rehearsal else { return };
        if let (View::Ritual { .. }, Some(insert)) = (self.view, insert) {
            for (all, (drawn, late)) in rehearsal.counts.iter_mut().zip(insert) {
                *all = (all.0 + drawn, all.1 + late);
            }
            // Alone, both counts are those of the one screen.
            let late = if alone { insert[0].1 } else { insert[0].1 + insert[1].1 };
            if late > rehearsal.worst.as_ref().map_or(0, |(_, most)| *most) {
                rehearsal.worst = Some((rehearsal.system.clone(), late));
            }
        }
        let next = loop {
            // A scan can take one away in the meantime.
            match rehearsal.left.pop() {
                Some(id) if !self.games.iter().any(|game| game.id == id) => {}
                next => break next,
            }
        };
        let Some(id) = next else { return self.end_rehearsal(now) };
        rehearsal.played += 1;
        if let Some(game) = self.games.iter().find(|game| game.id == id) {
            rehearsal.system.clone_from(&game.system);
        }
        self.insert_from = None;
        self.view = View::Ritual { start: now };
        self.apply_filter(Some(&id), now);
        // It is there at once, as after a press of Play.
        self.changed = f64::MIN;
        self.ritual_quick = false;
        self.ritual_sound = 0;
        self.sound(Sound::Game);
        self.animate(now, f64::from(self.ritual_long()) + 0.05);
    }

    pub(crate) fn end_rehearsal(&mut self, now: f64) {
        let Some(rehearsal) = self.rehearsal.take() else { return };
        let (filter, game) = rehearsal.from;
        self.view = View::Tab(Tab::Settings);
        self.settings_tab = DEVELOPER;
        self.page_scroll = Tween::still(0.0);
        self.stay_on(&Row::Rehearse);
        self.filter = self.place_of(&filter);
        self.apply_filter(game.as_deref(), now);
        self.last_input = now;
        let [upper, lower] = self.display_order().map(|side| rehearsal.counts[side as usize]);
        if !self.has_frames(rehearsal.counts) {
            return;
        }
        self.insert_rate = Some(rehearsal.counts);
        let what = match rehearsal.played {
            1 => "1 animation".to_owned(),
            count => format!("{count} animations"),
        };
        let mut text = if self.is_alone() {
            format!("{what}. Frames on time: {}.", on_time(upper))
        } else {
            format!("{what}. Frames on time: {} above, {} below.", on_time(upper), on_time(lower))
        };
        if let Some((system, late)) = rehearsal.worst {
            text += &format!(" Most missed: {system}, {late}.");
        }
        self.say(text, now);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    #[test]
    fn uploads_follow_physical_displays_and_never_invent_web_timings() {
        let mut app = App::new(Prefs { show_rate: true, ..Prefs::default() }, Fonts::new(None));
        let facts = |app: &App| {
            app.developer_rows()
                .into_iter()
                .filter(|row| matches!(row, Row::Fact(UPLOADS | ABOVE | BELOW, _)))
                .collect::<Vec<_>>()
        };
        assert!(facts(&app).is_empty());
        let mut upper = Pace::new(120.0);
        let mut lower = Pace::new(60.0);
        app.read_picture_stats(Screen::Upper, &mut upper);
        app.read_picture_stats(Screen::Lower, &mut lower);
        upper.frame(1.0, false);
        upper.submitted_pictures(Duration::from_micros(2100));
        upper.frame(1.02, false);
        app.read_picture_stats(Screen::Upper, &mut upper);
        assert_eq!(
            facts(&app),
            [Row::Fact(ABOVE, "2.1 ms peak, 1/1 late".into()), Row::Fact(BELOW, "None yet".into())]
        );
        app.prefs.swap_screens = true;
        app.resize(Screen::Lower, 1920.0, 1080.0);
        app.hertz = [60.0, 120.0];
        assert!(app.developer_rows().contains(&Row::Fact(UPPER, "1920 by 1080, 120 Hz".into())));
        assert_eq!(
            facts(&app),
            [Row::Fact(ABOVE, "None yet".into()), Row::Fact(BELOW, "2.1 ms peak, 1/1 late".into())]
        );
        assert!(app.has_frames([(6, 0), (0, 0)]));
        assert!(app.has_frames([(0, 0), (4, 1)]));
        app.stand_alone(Some((1080.0, 2400.0)));
        assert!(!app.has_frames([(0, 0), (4, 1)]));
        let mut shared = Pace::new(120.0);
        app.read_picture_stats(Screen::Upper, &mut shared);
        shared.frame(1.0, false);
        shared.submitted_pictures(Duration::from_millis(2) + Duration::from_millis(3));
        shared.frame(1.008, false);
        app.read_picture_stats(Screen::Upper, &mut shared);
        assert_eq!(facts(&app), [Row::Fact(UPLOADS, "5.0 ms peak, 0/1 late".into())]);
        app.prefs.show_rate = false;
        assert!(facts(&app).is_empty());
    }
}

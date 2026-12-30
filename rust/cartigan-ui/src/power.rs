//! Battery, light and sleep: what Android says about the device, and what Cartigan may change.

use serde::Deserialize;

use crate::app::{Access, App, Effect, Menu, Panel, Row, System, Tab, View, duration};
use crate::audio::Sound;

/// Seconds between two looks at the device while its page is open.
const LOOKS: f64 = 5.0;
/// Reports in this time after a change of its own can be older than the change.
const ECHO: f64 = 1.5;
/// What Android's brightness goes by, so that every step looks as large as the others.
const CURVE: f32 = 2.2;
/// Seconds until Android turns the screens off.
const TIMEOUTS: [u32; 7] = [15, 30, 60, 120, 300, 600, 1800];
/// Steps of the light on the lower screen, in percent.
pub(crate) const LIGHTS: [u8; 9] = [20, 30, 40, 50, 60, 70, 80, 90, 100];
/// How long the parts of Cartigan may take to start after an update.
const PATIENCE: f64 = 10.0;
/// How long the player may take in Android's list of keyboards.
const ERRAND: f64 = 10.0 * 60.0;
/// A game says little about the battery before it ran this long.
const FAIR: u32 = 15 * 60;

/// What Android says about the device. Everything can be missing.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Device {
    /// What goes out of the battery or into it.
    pub watts: Option<f32>,
    pub celsius: Option<f32>,
    /// Until it is empty, or full while it charges.
    pub minutes: Option<u32>,
    /// Bytes on the internal storage.
    pub free: u64,
    pub total: u64,
    /// Seconds until the screens turn off.
    pub timeout: u32,
    /// As Android keeps it, from 0 to 255.
    pub brightness: Option<u8>,
    /// The player let Cartigan change Android's settings.
    pub may_change: bool,
    /// Cartigan's keyboard: 0 while it is off, 1 while another one is chosen, 2 in use.
    pub keys: u8,
    /// Counts the versions of Cartigan, so an update can be told from the player.
    pub build: u32,
    /// The volume of the lower screen: 0 if there is none, 1 while its helper is missing, 2 in use.
    pub below: u8,
    /// Cartigan is the Home app.
    pub home: bool,
    /// Another maker's handheld, so it has no AYN button.
    pub no_ayn: bool,
    pub thor: crate::thor::Thor,
    pub clocks: crate::clocks::Clocks,
    pub rest: crate::rest::Rest,
    pub discord: crate::discord::Reach,
}

/// What the page remembers.
#[derive(Debug, Clone, Default)]
pub struct Power {
    pub(crate) device: Device,
    /// When Android was asked last.
    asked: Option<f64>,
    /// When Cartigan changed something last.
    changed: Option<f64>,
    /// When the player was sent to Android's page for that last.
    sent: Option<f64>,
    /// What Android heard about [`crate::prefs::Prefs::same_light`].
    told: Option<bool>,
    /// When something that worked before was found missing.
    missed: Option<f64>,
    /// The keyboard was put back, and Android hasn't confirmed it yet.
    mending: bool,
    /// When the player went to turn the keyboard on. Android still has to be told to use it.
    turned_keys: Option<f64>,
    /// What the device heard about [`crate::prefs::Prefs::underclock`].
    pub(crate) clocked: Option<u8>,
    /// The same about [`crate::prefs::Prefs::deep_rest`].
    pub(crate) rests: Option<bool>,
    /// The mode of the running game, as it was asked for last.
    pub(crate) game_speed: Option<u8>,
    /// What was just asked to go back after a game, in case that is refused.
    pub(crate) going_back: Option<crate::prefs::UsualSpeed>,
    /// It was refused. The next try is after the next game, or when the helper is allowed again.
    pub(crate) back_refused: bool,
    /// The battery when the game started, as long as nothing charged it.
    meter: Option<u8>,
}

impl Power {
    /// Cartigan changed something, so what Android says next can still be the old value.
    pub(crate) fn touched(&mut self, now: f64) {
        self.changed = Some(now);
    }
}

impl Device {
    /// From 0 to 1, as it looks.
    fn light(&self) -> Option<f32> {
        self.brightness.map(looks)
    }
}

/// How bright one of Android's 255 levels looks, from 0 to 1.
fn looks(level: u8) -> f32 {
    (f32::from(level.max(1) - 1) / 254.0).powf(1.0 / CURVE)
}

impl App {
    /// What Android says about the device.
    pub fn set_device(&mut self, mut device: Device, now: f64) {
        self.clock = now;
        if device.thor.state < 2 {
            self.power.back_refused = false;
        }
        self.watch_setup(device.keys, device.build, now);
        let page = match self.panel {
            Panel::Menu(menu @ (Menu::Power | Menu::Access)) => Some(menu),
            _ => None,
        };
        let chosen = page.and_then(|menu| self.menu_rows(menu).get(self.panel_row).cloned());
        let power = &mut self.power;
        if power.changed.is_some_and(|at| (0.0..ECHO).contains(&(now - at))) {
            device.brightness = power.device.brightness;
            device.timeout = power.device.timeout;
            device.thor = power.device.thor.clone();
        }
        if power.device != device {
            power.device = device;
            self.follow_fader(crate::mixer::Fader::Light, now);
            // The list can be longer or shorter now, and the choice stays what it was.
            if let Some(menu) = page {
                let rows = self.menu_rows(menu);
                let same = rows.iter().position(|row| Some(row) == chosen.as_ref());
                self.panel_row = same.unwrap_or(self.panel_row).min(rows.len() - 1);
            }
            self.revision += 1;
        }
        self.check_underclock(now);
        self.check_rest(now);
    }

    /// An update can turn the keyboard off, and that is put right by itself if possible. The AYN
    /// button can go off too. Then the page with the switch opens, once. A keyboard that goes off
    /// without an update, or another one in its place, is the player's own choice and stays.
    fn watch_setup(&mut self, keys: u8, build: u32, now: f64) {
        self.finish_keys(keys, now);
        let before = (self.prefs.used_keys, self.prefs.used_ayn, self.prefs.keys_build);
        let ayn = self.strip.allowed;
        self.prefs.used_ayn |= ayn;
        if keys == 2 {
            self.prefs.used_keys = true;
            self.prefs.keys_build = build;
            if std::mem::take(&mut self.power.mending) {
                self.say("Your keyboard was off. It is back in every app.", now);
            }
        } else if keys == 1 || self.prefs.keys_build == build {
            self.prefs.used_keys = false;
            self.power.mending = false;
        }
        if before != (self.prefs.used_keys, self.prefs.used_ayn, self.prefs.keys_build) {
            self.save();
        }
        let lost_keys = self.prefs.used_keys && keys < 2;
        let lost_ayn = self.prefs.used_ayn && !ayn;
        if !lost_keys && !lost_ayn {
            self.power.missed = None;
            return;
        }
        // The service of the AYN button takes some seconds to start.
        let since = match self.power.missed {
            Some(at) if (0.0..60.0).contains(&(now - at)) => at,
            _ => now,
        };
        self.power.missed = Some(since);
        // An older version didn't write down which one had the keyboard, so then it only asks.
        if lost_keys && ayn && self.prefs.keys_build > 0 && now - since < PATIENCE {
            self.power.mending = true;
            return self.effects.push(Effect::Mend);
        }
        let resting = self.view == View::Tab(Tab::Home) && self.panel == Panel::Closed;
        if now - since < PATIENCE || !resting || self.is_away() || self.needs_setup() {
            return;
        }
        let (row, text) = if lost_ayn {
            self.prefs.used_ayn = false;
            let text = self.by_maker(
                "The AYN button is off for Cartigan. Press A to turn it on again.",
                "Helper for both screens is off. Press A to turn it on again.",
            );
            (Row::Ayn, text)
        } else {
            self.prefs.used_keys = false;
            (Row::Keys, "Cartigan's keyboard is off. Press A to turn it on again.")
        };
        self.power.missed = None;
        self.save();
        self.open_menu(Menu::Access, now);
        let place = self.menu_rows(Menu::Access).iter().position(|other| *other == row);
        self.panel_row = place.unwrap_or(0);
        self.say(text, now);
    }

    /// The switch in Android's list only allows the keyboard. Android keeps using the one from before
    /// until the player chooses, so that question comes right after the switch.
    fn finish_keys(&mut self, keys: u8, now: f64) {
        let Some(at) = self.power.turned_keys else { return };
        if keys == 0 && (0.0..ERRAND).contains(&(now - at)) {
            return;
        }
        self.power.turned_keys = None;
        if keys == 1 && (0.0..ERRAND).contains(&(now - at)) {
            self.effects.push(Effect::Allow(Access::Keys));
        }
    }

    /// Android didn't take a change, so whatever it says next is right.
    pub fn refused(&mut self, now: f64) {
        self.power.changed = None;
        if let Some(usual) = self.power.going_back.take() {
            self.prefs.usual_speed = Some(usual);
            self.power.back_refused = true;
            self.save();
        }
        self.say("Android didn't let Cartigan change that.", now);
    }

    /// Whether a page shows numbers that change by themselves.
    fn watches_device(&self) -> bool {
        matches!(self.panel, Panel::Menu(Menu::Power | Menu::Access)) && !self.asleep
    }

    pub(crate) fn watch_device(&mut self, now: f64) {
        if !self.watches_device() {
            self.power.asked = None;
        } else if self.power.asked.is_none_or(|at| !(0.0..LOOKS).contains(&(now - at))) {
            self.power.asked = Some(now);
            self.effects.push(Effect::Device);
        }
    }

    pub(crate) fn device_wake(&self) -> Option<f64> {
        self.power.asked.filter(|_| self.watches_device()).map(|at| at + LOOKS)
    }

    // Light -------------------------------------------------------------------------------------

    /// How bright both screens are, from 0 to 1 as it looks.
    pub(crate) fn brightness(&self) -> f32 {
        self.power.device.light().unwrap_or(0.5)
    }

    /// Android's first levels are far apart for the eye, so a step is never less than one of them.
    pub(crate) fn next_light(&self, to: f32, up: bool) -> f32 {
        match self.power.device.brightness {
            Some(level) if up => to.max(looks(level.saturating_add(1))),
            Some(level) => to.min(looks(level.saturating_sub(1))),
            None => to,
        }
    }

    /// Returns false if the player has to allow it first. Android asks for that.
    pub(crate) fn set_light(&mut self, share: f32, now: f64) -> bool {
        if !self.power.device.may_change {
            // A finger that slides asks once.
            if self.power.sent.is_none_or(|at| !(0.0..3.0).contains(&(now - at))) {
                self.power.sent = Some(now);
                self.effects.push(Effect::Allow(Access::Change));
            }
            return false;
        }
        let level = (1.0 + 254.0 * share.clamp(0.03, 1.0).powf(CURVE)).round() as u8;
        if self.power.device.brightness != Some(level) {
            self.power.device.brightness = Some(level);
            self.power.changed = Some(now);
            self.effects.push(Effect::Light(level));
        }
        true
    }

    /// Tells Android whether one brightness counts for both screens.
    pub(crate) fn sync_light(&mut self) {
        let same = Some(self.prefs.same_light);
        if self.power.told != same {
            self.power.told = same;
            self.effects.push(Effect::SameLight(self.prefs.same_light));
        }
    }

    /// The windows that did it are gone.
    pub(crate) fn forget_light(&mut self) {
        self.power.told = None;
    }

    // Battery -----------------------------------------------------------------------------------

    /// A game starts or goes on, so its share of the battery counts from here.
    pub(crate) fn start_meter(&mut self) {
        self.power.meter = self.status.battery.filter(|_| !self.status.charging);
    }

    /// Counts what a game takes, as long as nothing charges the battery.
    pub(crate) fn meter_status(&mut self, status: crate::app::Status) {
        if status.charging {
            self.power.meter = None;
        }
        if self.status != status {
            self.status = status;
            self.revision += 1;
        }
    }

    /// Adds what the game took since it started.
    pub(crate) fn stop_meter(&mut self, id: &str, seconds: f64) {
        let (Some(from), Some(to)) = (self.power.meter.take(), self.status.battery) else { return };
        // A game that never came back up took nothing.
        if seconds <= 0.0 || to > from || self.status.charging {
            return;
        }
        let drain = self.prefs.drain.entry(id.to_owned()).or_default();
        drain.percent = drain.percent.saturating_add(u32::from(from - to));
        drain.seconds = drain.seconds.saturating_add(seconds as u32);
    }

    /// Percent of the battery that a game takes in an hour, once that is fair to say.
    pub(crate) fn drain_of(&self, id: &str) -> Option<u32> {
        let drain = self.prefs.drain.get(id).filter(|drain| drain.seconds >= FAIR)?;
        let share = f64::from(drain.percent) * 3600.0 / f64::from(drain.seconds);
        Some(share.round() as u32)
    }

    // Pages -------------------------------------------------------------------------------------

    pub(crate) fn power_rows(&self) -> Vec<Row> {
        let device = &self.power.device;
        let mut rows = vec![
            Row::Light,
            Row::SameLight,
            Row::Timeout,
            Row::Dim,
            Row::ChargeShow,
            Row::SleepNow,
            Row::BatterySaver,
        ];
        if !self.prefs.same_light {
            rows.insert(2, Row::LowerLight);
        }
        if let Some(rest) = self.rest_row() {
            let at = rows.iter().position(|row| *row == Row::SleepNow).unwrap_or(0);
            rows.insert(at, rest);
        }
        let knobs = self.knob_rows();
        // The two that matter during a game come first, and the lights after the screens.
        let (first, rest) = knobs.split_at(knobs.len().min(2));
        rows.splice(0..0, first.iter().cloned().chain(self.underclock_row()));
        rows.extend(rest.iter().cloned());
        rows.extend(self.rest_fact());
        rows.extend(self.clock_fact());
        if let Some(watts) = device.watts {
            let label = if self.status.charging { "Charges with" } else { "Uses now" };
            rows.push(Row::Fact(label, format!("{watts:.1} W")));
        }
        if let Some(celsius) = device.celsius {
            let text = format!("{celsius:.0} °C, {:.0} °F", celsius * 1.8 + 32.0);
            rows.push(Row::Fact("Battery temperature", text));
        }
        if device.total > 0 {
            let size = |bytes: u64| (bytes as f64 / 1e9).round() as u64;
            let text = format!("{} GB of {} GB", size(device.free), size(device.total));
            rows.push(Row::Fact("Free storage", text));
        }
        let mut hungry: Vec<_> = self
            .games()
            .iter()
            .enumerate()
            .filter_map(|(index, game)| Some((self.drain_of(&game.id)?, index)))
            .collect();
        hungry.sort_by_key(|(share, _)| std::cmp::Reverse(*share));
        rows.extend(hungry.into_iter().take(5).map(|(share, index)| {
            Row::Fact("Battery in an hour", format!("{share}%, {}", self.names[index]))
        }));
        rows
    }

    pub(crate) fn power_line(&self) -> String {
        let device = &self.power.device;
        let left = device.minutes.and_then(|minutes| duration(u64::from(minutes) * 60));
        match (self.status.battery, left) {
            (Some(level), Some(time)) if self.status.charging => {
                format!("{level}%, full in about {time}")
            }
            (Some(level), Some(time)) => format!("{level}%, about {time} left"),
            (Some(level), None) => format!("{level}%"),
            _ => String::new(),
        }
    }

    pub(crate) fn power_text(&self, row: &Row) -> (&'static str, String) {
        let device = &self.power.device;
        let ask = |text: Option<String>| match text {
            Some(text) if device.may_change => text,
            _ => "Allow first".to_owned(),
        };
        let given = |on: bool| if on { "Allowed" } else { "Turn on" }.to_owned();
        match row {
            Row::Knob(knob) => self.knob_text(*knob),
            Row::Underclock => ("Underclock", self.underclock_text()),
            Row::SpeakerFix => ("Speaker fix", self.speaker_text()),
            Row::DeepRest => ("Deep rest", if self.prefs.deep_rest { "On" } else { "Off" }.into()),
            Row::Light => {
                let text = device.light().map(|light| format!("{:.0}%", light * 100.0));
                ("Brightness", ask(text))
            }
            Row::SameLight => {
                ("Both screens alike", if self.prefs.same_light { "On" } else { "Off" }.into())
            }
            Row::LowerLight => ("Darker lower screen", format!("{}%", self.prefs.lower_light)),
            Row::Timeout => {
                ("Screens turn off", ask((device.timeout > 0).then(|| after(device.timeout))))
            }
            Row::SleepNow => {
                let needs = self.by_maker("Needs the AYN button", "Needs the helper");
                let text = if self.strip.allowed { "" } else { needs };
                ("Sleep now", text.into())
            }
            Row::BatterySaver => ("Battery saver", "Open".into()),
            Row::Power => ("Battery and screen", self.power_line().replace(", about ", ", ")),
            Row::Access => (
                "What Cartigan may do",
                format!("{} of {}", self.given(), 5 + usize::from(device.below > 0)),
            ),
            Row::MayChange => ("Change brightness", given(device.may_change)),
            Row::Below => ("Volume of both screens", given(device.below == 2)),
            Row::MayRead => ("See notifications", given(self.notices.allowed)),
            Row::Keys => {
                let text = ["Turn on", "Choose it", "In use"][usize::from(device.keys.min(2))];
                ("Keyboard in every app", text.into())
            }
            Row::Report => ("Device report", "Save as a file".into()),
            _ => ("", String::new()),
        }
    }

    /// How many of the things on the page Android already allows.
    fn given(&self) -> usize {
        let device = &self.power.device;
        [
            device.home,
            self.strip.allowed,
            device.keys == 2,
            self.notices.allowed,
            device.may_change,
            device.below == 2,
        ]
        .into_iter()
        .filter(|on| *on)
        .count()
    }

    /// Does what a row is for. Returns false if the row belongs to someone else.
    pub(crate) fn use_power(&mut self, row: &Row, forward: bool, pressed: bool, now: f64) -> bool {
        match row {
            Row::Light | Row::Timeout if !self.power.device.may_change => {
                if pressed {
                    self.effects.push(Effect::Allow(Access::Change));
                } else {
                    self.sound(Sound::Edge);
                }
                return true;
            }
            Row::Knob(knob) => {
                self.turn_knob(*knob, forward, pressed, now);
                return true;
            }
            Row::SpeakerFix => {
                self.turn_speaker(forward, pressed, now);
                return true;
            }
            Row::DeepRest => {
                self.turn_rest(now);
                return true;
            }
            Row::Underclock => {
                self.turn_underclock(forward, pressed, now);
                return true;
            }
            Row::Light => {
                let light = self.power.device.light().unwrap_or(0.5);
                let step = if forward { 0.05 } else { -0.05 };
                // A goes around. It never ends in the dark.
                let next = if pressed && light > 0.99 { 0.1 } else { light + step };
                let next = ((next * 20.0).round() / 20.0).clamp(0.1, 1.0);
                let before = self.power.device.brightness;
                self.set_light(next, now);
                self.follow_fader(crate::mixer::Fader::Light, now);
                if self.power.device.brightness == before {
                    self.sound(Sound::Edge);
                    return true;
                }
            }
            Row::Timeout => {
                let own = self.power.device.timeout;
                let at = TIMEOUTS.iter().rposition(|time| *time <= own).unwrap_or(0);
                let count = TIMEOUTS.len();
                let next = TIMEOUTS[(at + if forward { 1 } else { count - 1 }) % count];
                self.power.device.timeout = next;
                self.effects.push(Effect::Timeout(next));
            }
            Row::SameLight => {
                self.prefs.same_light = !self.prefs.same_light;
                self.save();
            }
            Row::LowerLight => {
                let own = self.prefs.lower_light;
                let at = LIGHTS.iter().rposition(|light| *light <= own).unwrap_or(0);
                let next = if forward { at + 1 } else { at.wrapping_sub(1) };
                let next = if pressed { next % LIGHTS.len() } else { next };
                let Some(light) = LIGHTS.get(next) else {
                    self.sound(Sound::Edge);
                    return true;
                };
                self.prefs.lower_light = *light;
                self.save();
            }
            Row::SleepNow if self.strip.allowed => {
                self.effects.push(Effect::System(System::Sleep));
                return true;
            }
            Row::SleepNow => {
                self.effects.push(Effect::Allow(Access::Ayn));
                return true;
            }
            Row::Below => {
                if self.power.device.below == 1 {
                    self.effects.push(Effect::Allow(Access::Below));
                }
                return true;
            }
            Row::BatterySaver => {
                self.effects.push(Effect::OpenAny(crate::app::Any::BatterySaver));
                return true;
            }
            Row::MayChange => {
                self.effects.push(Effect::Allow(Access::Change));
                return true;
            }
            Row::Keys => {
                self.power.turned_keys = (self.power.device.keys == 0).then_some(now);
                self.effects.push(Effect::Allow(Access::Keys));
                return true;
            }
            Row::MayRead => {
                self.effects.push(Effect::Allow(Access::Notices));
                return true;
            }
            Row::Report => {
                self.effects.push(Effect::Report);
                return true;
            }
            Row::Power => {
                self.open_menu(Menu::Power, now);
                return true;
            }
            Row::Access => {
                self.open_menu(Menu::Access, now);
                return true;
            }
            Row::Equalizer => {
                self.open_tones(now);
                return true;
            }
            _ => return false,
        }
        if !matches!(row, Row::LowerLight) {
            self.power.changed = Some(now);
        }
        self.sound(Sound::Toggle);
        self.animate(now, 0.05);
        true
    }
}

pub(crate) fn timeouts() -> Vec<String> {
    TIMEOUTS.into_iter().map(after).collect()
}

fn after(seconds: u32) -> String {
    if seconds > 86_400 {
        "Never".into()
    } else if seconds < 60 {
        format!("After {seconds} s")
    } else {
        format!("After {} min", seconds / 60)
    }
}

//! What only the Thor has: its performance modes, its fan, and the lights around the sticks. They are
//! settings of its own, and a small helper changes them, see `Below.java`.

use serde::Deserialize;

use crate::app::{Access, App, Effect, Row, View};
use crate::audio::Sound;
use crate::prefs::UsualSpeed;

const SMART: u8 = 4;
/// A speed of the player's own. The Thor's settings only offer it in high performance.
const CUSTOM: u8 = 6;
/// The Thor's numbers for its fan, from quiet to loud.
const FANS: [u8; 4] = [0, 1, SMART, 5];
/// Colors for the sticks.
const TINTS: [(&str, u32); 10] = [
    ("White", 0xffffff),
    ("Red", 0xff1f1f),
    ("Orange", 0xff7a00),
    ("Yellow", 0xffd000),
    ("Green", 0x22e03c),
    ("Aqua", 0x00e0c6),
    ("Sky", 0x19a8ff),
    ("Blue", 0x2a3cff),
    ("Purple", 0x9a35ff),
    ("Pink", 0xff3fa4),
];

/// One of those settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Knob {
    Speed,
    Fan,
    Sticks,
    Glow,
    Tint,
}

impl Knob {
    /// As the helper calls it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Speed => "speed",
            Self::Fan => "fan",
            Self::Sticks => "sticks",
            Self::Glow => "glow",
            Self::Tint => "tint",
        }
    }
}

/// What the Thor says about them. What it doesn't know stays out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Thor {
    /// 0 on another device, 1 while the helper is missing, and 2 once Cartigan can change them.
    pub state: u8,
    /// 0 is standard, 1 performance, and 2 high performance.
    pub speed: u8,
    pub fan: Option<u8>,
    pub sticks: Option<bool>,
    /// The brightness of the stick lights in percent.
    pub glow: Option<u8>,
    pub tint: Option<u32>,
}

impl Thor {
    /// The faster the Thor runs, the less quiet its fan may be. Its own menu goes by the same rule.
    fn fans(&self) -> &'static [u8] {
        &FANS[usize::from(self.speed.min(2))..]
    }

    fn turn(&mut self, knob: Knob, value: u32) {
        let small = u8::try_from(value).unwrap_or(0);
        match knob {
            Knob::Speed => {
                self.speed = small;
                // The helper does the same.
                let stays = |fan| self.fans().contains(&fan) || fan == CUSTOM && small == 2;
                if self.fan.is_some_and(|fan| !stays(fan)) {
                    self.fan = Some(SMART);
                }
            }
            Knob::Fan => self.fan = Some(small),
            Knob::Sticks => self.sticks = Some(value > 0),
            Knob::Glow => self.glow = Some(small),
            Knob::Tint => self.tint = Some(value),
        }
    }

    /// The values to choose from, and which one is in use.
    fn choices(&self, knob: Knob) -> (Vec<u32>, Option<usize>) {
        let (all, own): (Vec<u32>, _) = match knob {
            Knob::Speed => (vec![0, 1, 2], Some(self.speed.into())),
            Knob::Fan => {
                (self.fans().iter().copied().map(u32::from).collect(), self.fan.map(u32::from))
            }
            Knob::Sticks => (vec![0, 1], self.sticks.map(u32::from)),
            Knob::Glow => {
                let tens = self.glow.map(|glow| (u32::from(glow) + 5) / 10 * 10);
                ((1..=10).map(|step| 10 * step).collect(), tens.map(|glow| glow.clamp(10, 100)))
            }
            Knob::Tint => (TINTS.iter().map(|(_, color)| *color).collect(), self.tint),
        };
        let at = all.iter().position(|value| Some(*value) == own);
        (all, at)
    }

    fn label(&self, knob: Knob, value: u32) -> String {
        match (knob, value) {
            (Knob::Speed, 0) => "Standard".into(),
            (Knob::Speed, 1) => "Performance".into(),
            (Knob::Speed, _) => "High performance".into(),
            (Knob::Fan, 0) => "Off".into(),
            (Knob::Fan, 1) => "Quiet".into(),
            (Knob::Fan, 4) => "Smart".into(),
            (Knob::Fan, 5) => "Sport".into(),
            (Knob::Fan, _) => "Your own".into(),
            (Knob::Sticks, on) => if on > 0 { "On" } else { "Off" }.into(),
            (Knob::Glow, percent) => format!("{percent}%"),
            (Knob::Tint, color) => {
                let known = TINTS.iter().find(|(_, own)| *own == color);
                known.map_or("Your own", |(name, _)| name).into()
            }
        }
    }
}

impl App {
    fn thor(&self) -> &Thor {
        &self.power.device.thor
    }

    pub(crate) fn knob_rows(&self) -> Vec<Row> {
        let thor = self.thor();
        if thor.state == 0 {
            return Vec::new();
        }
        let lit = thor.sticks == Some(true);
        let all = [
            (Knob::Speed, true),
            (Knob::Fan, thor.fan.is_some()),
            (Knob::Sticks, thor.sticks.is_some()),
            (Knob::Glow, lit && thor.glow.is_some()),
            (Knob::Tint, lit && thor.tint.is_some()),
        ];
        all.into_iter().filter(|(_, there)| *there).map(|(knob, _)| Row::Knob(knob)).collect()
    }

    pub(crate) fn knob_text(&self, knob: Knob) -> (&'static str, String) {
        let thor = self.thor();
        let label = match knob {
            Knob::Speed => "Performance mode",
            Knob::Fan => "Fan",
            Knob::Sticks => "Stick lights",
            Knob::Glow => "Stick light brightness",
            Knob::Tint => "Stick light color",
        };
        let value = match knob {
            _ if thor.state < 2 => return (label, "Allow first".into()),
            Knob::Speed => Some(thor.speed.into()),
            Knob::Fan => thor.fan.map(u32::from),
            Knob::Sticks => thor.sticks.map(u32::from),
            Knob::Glow => thor.glow.map(u32::from),
            Knob::Tint => thor.tint,
        };
        (label, value.map(|value| thor.label(knob, value)).unwrap_or_default())
    }

    /// The names of everything to choose from, for the upper screen.
    pub(crate) fn knob_options(&self, knob: Knob) -> Vec<String> {
        let thor = self.thor();
        if thor.state < 2 || knob == Knob::Glow {
            return Vec::new();
        }
        thor.choices(knob).0.into_iter().map(|value| thor.label(knob, value)).collect()
    }

    /// The next choice, or the one before. A goes around at the end.
    pub(crate) fn turn_knob(&mut self, knob: Knob, forward: bool, pressed: bool, now: f64) {
        if self.thor().state < 2 {
            if pressed {
                self.effects.push(Effect::Allow(Access::Below));
            } else {
                self.sound(Sound::Edge);
            }
            return;
        }
        let (all, at) = self.thor().choices(knob);
        let next = match at {
            Some(at) if forward => at + 1,
            Some(at) => at.wrapping_sub(1),
            // From something of the player's own to a choice that is always there.
            None if knob == Knob::Fan => {
                all.iter().position(|fan| *fan == u32::from(SMART)).unwrap_or(0)
            }
            None => 0,
        };
        let next = if pressed { next % all.len() } else { next };
        let Some(value) = all.get(next).copied() else { return self.sound(Sound::Edge) };
        self.set_knob(knob, value, now);
        self.sound(Sound::Toggle);
        self.revision += 1;
        self.animate(now, 0.05);
    }

    fn set_knob(&mut self, knob: Knob, value: u32, now: f64) {
        self.power.device.thor.turn(knob, value);
        self.power.touched(now);
        self.effects.push(Effect::Knob(knob, value));
        if knob == Knob::Speed {
            self.forget_underclock();
        }
    }

    // One game ----------------------------------------------------------------------------------

    fn game_speed(&self, id: &str) -> Option<u8> {
        self.prefs.game_speeds.get(id).copied().filter(|speed| *speed <= 2)
    }

    pub(crate) fn game_speed_label(&self) -> &'static str {
        if self.thor().state < 2 {
            return "Power: Allow first";
        }
        match self.game().and_then(|game| self.game_speed(&game.id)) {
            None => "Power: As usual",
            Some(0) => "Power: Standard",
            Some(1) => "Power: Performance",
            Some(_) => "Power: High",
        }
    }

    /// The next mode for the chosen game. After the last one the game runs as the Thor does.
    pub(crate) fn next_game_speed(&mut self, now: f64) {
        let Some(id) = self.game().map(|game| game.id.clone()) else { return };
        if self.thor().state < 2 {
            return self.effects.push(Effect::Allow(Access::Below));
        }
        let (next, text) = match self.game_speed(&id) {
            None => (Some(0), "Standard while you play this game. It saves the battery."),
            Some(0) => (Some(1), "Performance while you play this game."),
            Some(1) => (Some(2), "High performance while you play this game."),
            Some(_) => (None, "This game runs in the Thor's own mode."),
        };
        match next {
            Some(speed) => self.prefs.game_speeds.insert(id, speed),
            None => self.prefs.game_speeds.remove(&id),
        };
        self.save();
        self.say(text, now);
        self.sound(Sound::Toggle);
        self.animate(now, 0.05);
    }

    /// Gives the running game its mode, and the Thor its own one afterwards.
    pub(crate) fn sync_game_speed(&mut self) {
        if self.thor().state < 2 {
            return;
        }
        let game = self.prefs.session.as_ref().filter(|_| self.view == View::Playing);
        let wanted = game.and_then(|session| self.game_speed(&session.id));
        let settled = self.prefs.usual_speed.is_none() || self.power.back_refused;
        if self.power.game_speed == wanted && (wanted.is_some() || settled) {
            return;
        }
        self.power.game_speed = wanted;
        let usual = self.prefs.usual_speed.take();
        match wanted {
            Some(wanted) => self.start_game_speed(wanted, usual),
            None => self.end_game_speed(usual),
        }
        self.save();
        self.revision += 1;
    }

    fn start_game_speed(&mut self, wanted: u8, usual: Option<UsualSpeed>) {
        self.power.back_refused = false;
        self.power.going_back = None;
        let (speed, fan) = (self.thor().speed, self.thor().fan);
        let usual = usual.filter(|usual| usual.game == speed);
        if wanted == speed {
            self.prefs.usual_speed = usual;
            return;
        }
        self.set_knob(Knob::Speed, wanted.into(), self.clock);
        let moved = fan.filter(|_| self.thor().fan != fan);
        let usual = usual.unwrap_or(UsualSpeed { speed, fan: None, game: wanted });
        let fan = usual.fan.or(moved);
        self.prefs.usual_speed = Some(UsualSpeed { fan, game: wanted, ..usual });
    }

    fn end_game_speed(&mut self, usual: Option<UsualSpeed>) {
        let Some(usual) = usual else { return };
        // Another mode than the one of the game is a choice that the player made meanwhile.
        if self.thor().speed == usual.game {
            self.set_knob(Knob::Speed, usual.speed.into(), self.clock);
            self.power.going_back = Some(usual);
        }
        let speed = self.thor().speed;
        let fits = |fan: &u8| self.thor().fans().contains(fan) || *fan == CUSTOM && speed == 2;
        let fan = usual.fan.filter(fits).filter(|_| self.thor().fan == Some(SMART));
        if let Some(fan) = fan {
            self.set_knob(Knob::Fan, fan.into(), self.clock);
        }
    }
}

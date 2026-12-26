//! What friends on Discord can see about the game that runs.
//!
//! Off until the player turns it on. Cartigan only talks to the Discord app on the same device,
//! which shows it for the account that is signed in there.

use crate::app::{App, Effect, View};

/// Whether this build and this device can show a game on Discord.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(from = "u8")]
pub enum Reach {
    /// Built without Discord's kit, which isn't open source.
    #[default]
    Never,
    /// The Discord app is missing, or too old for this.
    NoApp,
    Ready,
}

impl From<u8> for Reach {
    fn from(number: u8) -> Self {
        match number {
            0 => Self::Never,
            1 => Self::NoApp,
            _ => Self::Ready,
        }
    }
}

/// What Discord shows below the name of the player.
#[derive(Debug, Clone, PartialEq)]
pub struct Presence {
    pub game: String,
    pub system: String,
    /// Seconds in this session until now.
    pub played: f64,
}

/// What was told last, and how it went.
#[derive(Debug, Clone, Default)]
pub struct Discord {
    /// The game and its system. The outer level is empty while Android knows nothing yet.
    told: Option<Option<(String, String)>>,
    /// The last answer, which stays until there is another one.
    refused: bool,
}

/// Discord takes 128 bytes for each line.
const LINE: usize = 128;

impl App {
    /// Tells Android what to show, whenever the game or the choice changed.
    pub(crate) fn sync_discord(&mut self) {
        let presence = self.presence();
        let key = presence.as_ref().map(|shown| (shown.game.clone(), shown.system.clone()));
        if self.discord.told.as_ref() != Some(&key) {
            self.discord.told = Some(key);
            self.effects.push(Effect::Presence(presence));
        }
    }

    /// The game that is being played right now. A paused one and a sleeping device show nothing.
    fn presence(&self) -> Option<Presence> {
        let plays = self.view == View::Playing && self.begun && !self.asleep;
        if !plays || !self.prefs.discord || self.power.device.discord != Reach::Ready {
            return None;
        }
        let index = self.session_game()?;
        Some(Presence {
            game: line(&self.names[index]),
            system: line(&self.games[index].system),
            played: self.session_seconds(self.clock),
        })
    }

    /// Android's part starts over.
    pub(crate) fn forget_discord(&mut self) {
        self.discord.told = None;
    }

    /// Whether the Discord app took it.
    pub fn presence_told(&mut self, took: bool) {
        if self.discord.refused == took {
            self.discord.refused = !took;
            self.revision += 1;
        }
    }

    pub(crate) fn discord_line(&self) -> String {
        let text = match (self.prefs.discord, self.power.device.discord) {
            (false, _) => "Off",
            (true, Reach::Ready) if self.discord.refused => "Discord didn't answer",
            (true, Reach::Ready) => "On",
            (true, _) => "Install or update Discord",
        };
        text.into()
    }
}

/// Discord refuses lines that are too long or have only one letter.
fn line(text: &str) -> String {
    let mut line = text.trim().to_owned();
    if line.len() > LINE {
        let cut = (0..=LINE - 3).rev().find(|at| line.is_char_boundary(*at)).unwrap_or(0);
        line.truncate(cut);
        line.push('…');
    }
    while line.chars().count() < 2 {
        line.push('\u{200b}');
    }
    line
}

#[cfg(test)]
mod tests {
    use super::line;

    #[test]
    fn lines_fit_discord() {
        assert_eq!(line(" Harbor Lights "), "Harbor Lights");
        assert_eq!(line("N").chars().count(), 2);
        assert_eq!(line("").chars().count(), 2);
        for text in ["a".repeat(300), "ドラゴン".repeat(40)] {
            let cut = line(&text);
            assert!(cut.len() <= 128 && cut.ends_with('…'));
        }
    }
}

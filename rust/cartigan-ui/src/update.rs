//! New builds of Cartigan. The player asks, Android fetches and checks, see `Update.java`.
//! Nothing is looked for by itself.

use crate::app::{App, Effect};
use crate::audio::Sound;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum Update {
    #[default]
    Unknown,
    Looking,
    Newest,
    /// A newer version, and how large it is in megabytes.
    Found(String, u32),
    /// How much of it is here, from 0 to 100.
    Loading(u8),
    /// Android asks the player.
    Asking,
    Failed(String),
}

impl Update {
    pub(crate) fn value(&self) -> String {
        let own = crate::VERSION.unwrap_or("Preview");
        match self {
            Self::Unknown => format!("{own}, look for a newer one"),
            Self::Looking => "Looking".into(),
            Self::Newest => format!("{own} is the newest"),
            Self::Found(version, size) => format!("Get {version}, {size} MB"),
            Self::Loading(part) => format!("{part}%"),
            Self::Asking => "Android asks you now".into(),
            Self::Failed(_) => "Try again".into(),
        }
    }

    pub(crate) fn about(&self) -> &str {
        match self {
            Self::Found(..) => {
                "Loads the new version, checks that it is whole and from the same maker, and \
                 then Android asks you. Your choices, notes and play time stay."
            }
            Self::Loading(_) => "You can go on in the meantime.",
            Self::Asking => "Press this again if you can't see Android's question.",
            Self::Failed(reason) => reason,
            _ => {
                "Early builds are on GitHub. Cartigan looks there only when you press this, and \
                 installs nothing without asking."
            }
        }
    }
}

impl App {
    pub(crate) fn use_update(&mut self) {
        let get = match self.update {
            Update::Looking | Update::Loading(_) => return self.sound(Sound::Edge),
            // Android's question can come up once more.
            Update::Found(..) | Update::Asking => true,
            _ => false,
        };
        self.update = if get { Update::Loading(0) } else { Update::Looking };
        self.effects.push(Effect::Update { get });
        self.sound(Sound::Select);
        self.touch_state();
    }

    /// What Android found. Without a version this one is the newest.
    pub fn update_found(&mut self, version: &str, size: u32, now: f64) {
        if self.update != Update::Looking {
            return;
        }
        let fits = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
        let version: String = version.chars().filter(|c| fits(*c)).take(16).collect();
        self.update =
            if version.is_empty() { Update::Newest } else { Update::Found(version, size.max(1)) };
        self.animate(now, 0.05);
    }

    /// How much of it is here. With all of it Android asks the player.
    pub fn update_loads(&mut self, part: u8, now: f64) {
        if matches!(self.update, Update::Loading(_)) {
            self.update = if part >= 100 { Update::Asking } else { Update::Loading(part) };
            self.touch_state();
            self.animate(now, 0.05);
        }
    }

    /// It didn't work, or the player said no.
    pub fn update_failed(&mut self, reason: &str, now: f64) {
        self.update = Update::Failed(reason.to_owned());
        self.say(reason.to_owned(), now);
    }
}

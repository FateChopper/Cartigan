//! The colors of both screens, and how they change from one to the other.

use crate::app::App;
use crate::outfit::Outfit;
use crate::paper::over_picture;
use crate::scene::{Air, Scene, Wallpaper};
use crate::stage::Piece;
use crate::theme::{Color, FOLDERS, Theme, ThemeName, theme};
use crate::tween::ease_in_out;

/// Seconds from one to the next.
const TURNS: f64 = 0.5;
/// The day, in minutes since midnight.
const DAY: std::ops::Range<u32> = 7 * 60..19 * 60;

/// What decides about the colors.
pub(crate) type Key = (ThemeName, usize, usize, Wallpaper, Outfit);

/// The change that is going on.
#[derive(Debug, Clone, Default)]
pub(crate) struct Dress {
    key: Option<Key>,
    since: f64,
    /// How far it is, from 0 to 1.
    part: f32,
    before: Option<Before>,
    /// The theme of `key`. Making one takes longer than drawing a page.
    worn: Option<Theme>,
    /// The contrast of messages in that theme.
    messages: std::cell::RefCell<crate::messages::Cache>,
    /// The letters that the last drawing of Menu used, for its touches.
    pub(crate) hub_fonts: Option<(Outfit, f32)>,
    /// The wallpaper of the last frame.
    last: Option<Last>,
    /// What still lay over it in that frame, and how much of it was left.
    left: Leaving<Last>,
}

#[derive(Debug, Clone)]
struct Before {
    theme: Theme,
    scene: Last,
    /// What lay over that one.
    left: Leaving<Last>,
}

/// The wallpapers that fade away, from the last one to the one before it. An even older one is
/// hardly there any more.
pub type Leaving<T> = [Option<T>; 2];

#[derive(Debug, Clone, Copy)]
struct Last {
    wallpaper: Wallpaper,
    air: Air,
    shown: f32,
}

pub(crate) fn color(choice: usize) -> Option<Color> {
    choice.checked_sub(1).and_then(|at| FOLDERS.get(at)).map(|(_, rgb)| Color::hex(*rgb))
}

pub(crate) fn dressed((name, hue, accent, wallpaper, outfit): Key) -> Theme {
    let mut theme = outfit.theme().unwrap_or_else(|| theme(name).dyed(color(hue)));
    if let Some(color) = color(accent) {
        theme = theme.colored(color);
    }
    if wallpaper == Wallpaper::Picture {
        theme.muted = over_picture(&theme);
    }
    theme
}

impl App {
    /// The tint of the hour on the backgrounds, or none while the cycle is off.
    pub(crate) fn hour_tint(&self, theme: &Theme) -> [f32; 3] {
        if !self.prefs.day_night {
            return crate::daynight::NONE;
        }
        crate::daynight::tint(theme, self.status.minute, self.status.day != 0)
    }

    /// The theme of this hour.
    pub(crate) fn theme_name(&self) -> ThemeName {
        self.dress_key().0
    }

    /// Whether the theme that is on is a dark one, whatever is tried on in the store.
    pub(crate) fn is_night(&self) -> bool {
        self.prefs.outfit.base().unwrap_or_else(|| self.own_name()) != ThemeName::Light
    }

    fn own_name(&self) -> ThemeName {
        let known = self.status.day != 0;
        let night = known && !DAY.contains(&self.status.minute);
        self.prefs.nightfall.filter(|_| night).unwrap_or(self.prefs.theme)
    }

    /// A theme in the color that the player chose for all of them.
    pub(crate) fn dyed(&self, name: ThemeName) -> Theme {
        // A light one has colors for the dark too.
        self.prefs.outfit.night().unwrap_or_else(|| theme(name).dyed(color(self.prefs.hue)))
    }

    /// What decides about the colors, once the hour is known if they depend on it.
    fn dress_key(&self) -> Key {
        if let Some(tried) = self.tried_on() {
            return tried;
        }
        let prefs = &self.prefs;
        let name = prefs.outfit.base().unwrap_or_else(|| self.own_name());
        (name, prefs.hue, prefs.accent, prefs.wallpaper, prefs.outfit)
    }

    pub fn theme(&self) -> Theme {
        let key = self.dress_key();
        let worn = self.dress.worn.filter(|_| self.dress.key == Some(key));
        let theme = worn.unwrap_or_else(|| dressed(key));
        match &self.dress.before {
            Some(before) => before.theme.mix(theme, self.dress.part),
            None => theme,
        }
    }

    pub(crate) fn message_looks(&self, t: &Theme) -> crate::messages::Looks {
        self.dress.messages.borrow_mut().get(self.dress_key(), t)
    }

    /// The wallpaper that shows, while a theme is tried on too.
    pub(crate) fn wallpaper_now(&self) -> Wallpaper {
        self.dress_key().3
    }

    /// Notices other colors, and lets them come in slowly.
    pub(crate) fn follow_dress(&mut self, now: f64) {
        self.try_on();
        // At the start the hour can be unknown for a moment.
        let known = self.prefs.nightfall.is_none() || self.status.day != 0;
        let key = self.dress_key();
        let time = self.seconds(TURNS);
        if known && self.dress.key != Some(key) {
            let old = self.dress.key;
            let seen = old.zip(self.dress.last).filter(|_| time > 0.0);
            self.dress.before = seen.map(|(old, scene)| {
                // As it looks right now, which can be halfway from yet another one.
                let theme = dressed(old);
                let theme = match &self.dress.before {
                    Some(before) => before.theme.mix(theme, self.dress.part),
                    None => theme,
                };
                Before { theme, scene, left: self.dress.left }
            });
            self.dress.worn = Some(dressed(key));
            self.dress.key = Some(key);
            self.dress.since = now;
            if self.dress.before.is_some() {
                self.animate(now, time);
            }
        }
        let part = (now - self.dress.since) / TURNS;
        if part >= 1.0 {
            self.dress.before = None;
        }
        self.dress.part = ease_in_out(part as f32);
    }

    /// The live wallpaper, and those before it for as long as they can be seen over it. Only for the
    /// player's own theme. A game in the dark has colors of its own.
    pub(crate) fn scenes(&mut self, lower: bool, time: f64, now: f64) -> (Scene, Leaving<Scene>) {
        let (name, hue, _, wallpaper, _) = self.dress_key();
        let shade = self.shade(now);
        let mut air = Air::new(wallpaper, name, color(hue), shade);
        let part = self.dress.part;
        let mut left = [None; 2];
        if let Some(before) = &self.dress.before {
            // What fades already goes on from how it was.
            let fades = |last: Last| Last { shown: last.shown * (1.0 - part), ..last };
            let gone = |last: &Last| last.wallpaper == Wallpaper::Picture;
            let old = Some(before.scene).filter(|old| !gone(old));
            if before.scene.wallpaper == wallpaper {
                air = before.scene.air.mix(air, part);
                left = before.left.map(|last| last.map(fades));
            } else {
                left = [old, before.left[0]].map(|last| last.map(fades));
            }
        }
        self.dress.last = Some(Last { wallpaper, air, shown: 1.0 });
        self.dress.left = left;
        let scene = |last: Last| Scene {
            shown: last.shown,
            ..Scene::at(last.wallpaper, last.air, lower, time)
        };
        (Scene::at(behind(wallpaper), air, lower, time), left.map(|last| last.map(scene)))
    }

    pub(crate) fn night_scene(&mut self, name: ThemeName, time: f64, now: f64) -> Scene {
        let wallpaper = self.prefs.wallpaper;
        let shade = self.shade(now);
        let air = Air::new(wallpaper, name, color(self.prefs.hue), shade);
        Scene::at(behind(wallpaper), air, true, time)
    }

    /// The place of the avatar, while it stands on the upper screen. The player's own picture stays
    /// behind it, and so does the place of a big theme until the player picks a color for the room.
    pub(crate) fn room(&mut self, time: f64, now: f64) -> Option<Scene> {
        /// Seconds until it is there.
        const COMES: f64 = 0.45;
        let stands = self.piece == Piece::Avatar
            && self.visible_guest().is_none()
            && self.wallpaper_now() != Wallpaper::Picture
            && (self.dress_key().4 == Outfit::Classic || self.prefs.backdrop != 0);
        let to = f32::from(u8::from(stands));
        if self.enters.target() != to {
            let time = self.seconds(COMES);
            self.enters.go(now, to, time);
            self.animate(now, time);
        }
        let shown = self.enters.at(now);
        let (name, shade) = (self.theme_name(), crate::profile::backdrop(self));
        let air = Air::new(Wallpaper::Room, name, None, shade);
        (shown > 0.0).then(|| Scene { shown, ..Scene::at(Wallpaper::Room, air, false, time) })
    }
}

/// What is there until a picture is, and wherever it lets something through.
fn behind(wallpaper: Wallpaper) -> Wallpaper {
    if wallpaper == Wallpaper::Picture { Wallpaper::Waves } else { wallpaper }
}

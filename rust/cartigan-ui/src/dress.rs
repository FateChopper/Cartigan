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

/// What decides about the colors. A whole theme brings its own, for each hour of the day.
pub(crate) type Key = (ThemeName, usize, usize, Wallpaper, Option<&'static Outfit>);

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
    /// The wallpaper of the last frame.
    last: Option<Last>,
    /// What still lay over it in that frame, and how much of it was left.
    left: Leaving<Last>,
}

#[derive(Debug, Clone)]
struct Before {
    /// None if every shape changes too. Then one page takes the place of the other instead.
    theme: Option<Theme>,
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
    if let Some(outfit) = outfit {
        return outfit.colors(name);
    }
    let mut theme = theme(name).dyed(color(hue));
    if let Some(color) = color(accent) {
        theme = theme.colored(color);
    }
    if wallpaper == Wallpaper::Picture {
        theme.muted = over_picture(&theme);
    }
    theme
}

impl App {
    /// The theme of this hour.
    pub(crate) fn theme_name(&self) -> ThemeName {
        let known = self.status.day != 0;
        let night = known && !DAY.contains(&self.status.minute);
        self.prefs.nightfall.filter(|_| night).unwrap_or(self.prefs.theme)
    }

    /// A theme in the color that the player chose for all of them.
    pub(crate) fn dyed(&self, name: ThemeName) -> Theme {
        match self.outfit() {
            Some(outfit) => outfit.colors(name),
            None => theme(name).dyed(color(self.prefs.hue)),
        }
    }

    /// What decides about the colors, once the hour is known if they depend on it.
    fn dress_key(&self) -> Key {
        let prefs = &self.prefs;
        match self.outfit() {
            Some(outfit) => (self.theme_name(), 0, 0, outfit.scene, Some(outfit)),
            None => (self.theme_name(), prefs.hue, prefs.accent, prefs.wallpaper, None),
        }
    }

    /// The wallpaper that shows now, which can be the one of a theme.
    pub(crate) fn wallpaper_now(&self) -> Wallpaper {
        self.outfit().map_or(self.prefs.wallpaper, |outfit| outfit.scene)
    }

    /// What turns the colors of the wallpaper.
    fn dye(&self) -> Option<Color> {
        color(self.prefs.hue).filter(|_| self.outfit().is_none())
    }

    pub fn theme(&self) -> Theme {
        let key = self.dress_key();
        let worn = self.dress.worn.filter(|_| self.dress.key == Some(key));
        let theme = worn.unwrap_or_else(|| dressed(key));
        match &self.dress.before {
            Some(Before { theme: Some(old), .. }) => old.mix(theme, self.dress.part),
            _ => theme,
        }
    }

    /// Notices other colors, and lets them come in slowly.
    pub(crate) fn follow_dress(&mut self, now: f64) {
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
                    Some(Before { theme: Some(old), .. }) => old.mix(theme, self.dress.part),
                    _ => theme,
                };
                let theme = (old.4 == key.4).then_some(theme);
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
        let wallpaper = self.wallpaper_now();
        let shade = self.shade(now);
        let mut air = Air::new(wallpaper, self.theme_name(), self.dye(), shade);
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
        let (wallpaper, shade) = (self.wallpaper_now(), self.shade(now));
        let air = Air::new(wallpaper, name, self.dye(), shade);
        Scene::at(behind(wallpaper), air, true, time)
    }

    /// The place of the avatar, while it stands on the upper screen. The player's own picture stays
    /// behind it.
    pub(crate) fn room(&mut self, time: f64, now: f64) -> Option<Scene> {
        /// Seconds until it is there.
        const COMES: f64 = 0.45;
        let stands = self.piece == Piece::Avatar
            && self.visible_guest().is_none()
            && !matches!(self.wallpaper_now(), Wallpaper::Picture | Wallpaper::Paper);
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

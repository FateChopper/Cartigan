//! The colors of both screens, and how they change from one to the other.

use crate::app::App;
use crate::paper::over_picture;
use crate::scene::{self, Scene, Wallpaper};
use crate::theme::{Color, FOLDERS, Theme, ThemeName, theme};
use crate::tween::{ease_in_out, mix};

/// Seconds from one to the next.
const TURNS: f64 = 0.5;
/// The day, in minutes since midnight.
const DAY: std::ops::Range<u32> = 7 * 60..19 * 60;

/// What decides about the colors.
pub(crate) type Key = (ThemeName, usize, usize, Wallpaper);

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
    /// The one that faded away in the last frame, and how much of it was left.
    left: Option<(Wallpaper, f32)>,
}

#[derive(Debug, Clone)]
struct Before {
    theme: Theme,
    scene: Last,
    /// The waves could be seen.
    waves: bool,
    /// How much of the new wallpaper was there already.
    already: f32,
}

#[derive(Debug, Clone, Copy)]
struct Last {
    wallpaper: Wallpaper,
    colors: [Color; 6],
    shown: f32,
}

pub(crate) fn color(choice: usize) -> Option<Color> {
    choice.checked_sub(1).and_then(|at| FOLDERS.get(at)).map(|(_, rgb)| Color::hex(*rgb))
}

pub(crate) fn dressed((name, hue, accent, wallpaper): Key) -> Theme {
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
        theme(name).dyed(color(self.prefs.hue))
    }

    /// What decides about the colors, once the hour is known if they depend on it.
    fn dress_key(&self) -> Key {
        let prefs = &self.prefs;
        (self.theme_name(), prefs.hue, prefs.accent, prefs.wallpaper)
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
                    Some(before) => before.theme.mix(theme, self.dress.part),
                    None => theme,
                };
                let waves = scene.wallpaper == Wallpaper::Waves || scene.shown < 1.0;
                let already = self.dress.left.filter(|(left, _)| *left == key.3);
                Before { theme, scene, waves, already: already.map_or(0.0, |(_, shown)| shown) }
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

    /// The live wallpaper, and the one before it for as long as it can be seen. Only for the
    /// player's own theme. A game in the dark has colors of its own.
    pub(crate) fn scenes(&mut self, lower: bool, time: f64, now: f64) -> [Option<Scene>; 2] {
        let wallpaper = self.prefs.wallpaper;
        let shade = self.shade(now);
        // The waves have theirs in the theme.
        let mut own = [shade; 6];
        if is_scene(wallpaper) {
            own = scene::colors(wallpaper, self.theme_name(), color(self.prefs.hue), shade);
        }
        let mut leaving = None;
        let mut own_shown = 1.0;
        if let Some(before) = &self.dress.before {
            if before.waves {
                // It comes in over them.
                own_shown = mix(before.already, 1.0, self.dress.part);
            }
            let Last { wallpaper: old, colors, shown } = before.scene;
            if old == wallpaper {
                own = std::array::from_fn(|i| colors[i].mix(own[i], self.dress.part));
                own_shown = mix(shown, 1.0, self.dress.part);
            } else if is_scene(old) {
                let shown = shown * (1.0 - self.dress.part);
                leaving = Some(Scene { shown, ..Scene::at(old, colors, lower, time) });
            }
        }
        self.dress.last = Some(Last { wallpaper, colors: own, shown: own_shown });
        self.dress.left = leaving.map(|scene: Scene| (scene.wallpaper, scene.shown));
        let scene = || Scene { shown: own_shown, ..Scene::at(wallpaper, own, lower, time) };
        [is_scene(wallpaper).then(scene), leaving]
    }

    pub(crate) fn night_scene(&mut self, name: ThemeName, time: f64, now: f64) -> Option<Scene> {
        let (wallpaper, shade) = (self.prefs.wallpaper, self.shade(now));
        let colors = scene::colors(wallpaper, name, color(self.prefs.hue), shade);
        is_scene(wallpaper).then(|| Scene::at(wallpaper, colors, true, time))
    }
}

/// Whether a wallpaper is a [`Scene`]. Waves and pictures are drawn in ways of their own.
fn is_scene(wallpaper: Wallpaper) -> bool {
    !matches!(wallpaper, Wallpaper::Waves | Wallpaper::Picture)
}

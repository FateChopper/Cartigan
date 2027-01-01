//! The first page on the lower screen: how the systems, the games and the bubbles hang together, how
//! they give way under a finger, and the page with everything else.

use crate::app::{App, Button, Dock, Filter, Menu, Panel, Screen, Tab, View};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::kinds::Kind;
use crate::layout::Action;
use crate::outfit::Outfit;
use crate::paint::{Align, Painter};
use crate::papercraft;
use crate::prefs::Face;
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::{Color, SHADOW, Theme, ThemeName};
use crate::tween::{Tween, ease_out};

/// The bubbles below the games.
pub(crate) const BUBBLES: [Dock; 5] =
    [Dock::Store, Dock::Music, Dock::Browser, Dock::Trophies, Dock::Settings];
/// Everything on the page behind Menu.
pub(crate) const ROOMS: [Dock; 15] = [
    Dock::Tray,
    Dock::Keyboard,
    Dock::Profile,
    Dock::Music,
    Dock::Browser,
    Dock::Trophies,
    Dock::Activity,
    Dock::Notices,
    Dock::Pull,
    Dock::Widgets,
    Dock::Quick,
    Dock::Power,
    Dock::Settings,
    Dock::Stamps,
    Dock::Gallery,
];
/// How many of them stand side by side, so that three rows have room for all.
const ACROSS: usize = ROOMS.len().div_ceil(3);
/// From one of them to the next, and how long a name can be.
const APART: f32 = 392.5 / ACROSS as f32;

/// What there is to do with what was chosen when the page behind Menu opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Own {
    Favorite,
    Size,
    Pin,
    Layout,
    Folder,
    App,
    Apps,
}

impl Dock {
    /// Its color. The four rooms have the ones of R370.
    pub(crate) fn color(self) -> u32 {
        match self {
            Self::Profile => 0xff9d3c,
            Self::Store => 0xf58427,
            Self::Music => 0xf2618f,
            Self::Browser => 0x3f97f0,
            Self::Trophies => 0x17b3a2,
            Self::Activity => 0x7cb342,
            Self::Stamps => 0xd9a11e,
            Self::Notices => 0xe0535f,
            Self::Keyboard => 0x2fb0cf,
            Self::Quick => 0x8f7bf0,
            Self::Tray => 0x2f7fe0,
            Self::Pull => 0xf0803c,
            Self::Power => 0x3fae6b,
            Self::Widgets => 0xe0953a,
            Self::Gallery => 0xb35fd0,
            Self::Settings | Self::Kind(_) => 0x5f7488,
        }
    }

    pub(crate) fn icon(self) -> &'static Skin {
        match self {
            Self::Profile => &data::LINE_USER,
            Self::Store => &data::LINE_BAG,
            Self::Music => &data::LINE_MUSIC,
            Self::Browser => &data::LINE_GLOBE,
            Self::Trophies => &data::LINE_TROPHY,
            Self::Quick => &data::LINE_QUICK,
            Self::Keyboard => &data::LINE_SEARCH,
            Self::Settings => &data::LINE_SETTINGS,
            Self::Activity => &data::LINE_CHART,
            Self::Stamps => &data::LINE_STAR,
            Self::Notices => &data::LINE_BELL,
            Self::Tray => &data::LINE_RECENT,
            Self::Pull => &data::LINE_SHUFFLE,
            Self::Power => &data::LINE_BATTERY,
            Self::Widgets => &data::LINE_ALL,
            Self::Gallery => &data::LINE_IMAGE,
            Self::Kind(kind) => match kind {
                None => &data::LINE_ANDROID,
                Some(Kind::Emulators) => &data::LINE_STICK,
                Some(Kind::Games) => &data::LINE_GAMEPAD,
                Some(Kind::Media) => &data::LINE_PLAY,
                Some(Kind::Social) => &data::LINE_CHAT,
                Some(Kind::Internet) => &data::LINE_GLOBE,
                Some(Kind::Stores) => &data::LINE_BAG,
                Some(Kind::Tools) => &data::LINE_WRENCH,
            },
        }
    }

    /// What it is good for, for the upper screen.
    pub(crate) fn about(self) -> &'static str {
        match self {
            Self::Profile => {
                "Build your avatar, pick a pose for your picture, and see how much \
                              you played."
            }
            Self::Music => "Your own songs, Cartigan's, a playlist and a timer.",
            Self::Browser => "Websites on this screen, with a touchpad and a keyboard below.",
            Self::Store => "Opens an app of your choice.",
            Self::Trophies => "Your trophies from RetroAchievements.",
            Self::Quick => "Volume, theme, sounds and what the lower screen does during a game.",
            Self::Keyboard => "Finds a game by a part of its title.",
            Self::Settings => "Everything you can change. Start opens them too.",
            Self::Activity => "What you played, day by day and week by week.",
            Self::Stamps => {
                "Stamps for what you play and collect. They raise your level, and that brings frames for your picture."
            }
            Self::Notices => "Messages from your other apps, on this device only.",
            Self::Tray => {
                "The cartridges you played last. Two presses swap the one in the console."
            }
            Self::Pull => "Three games you haven't played yet, for when you can't decide.",
            Self::Widgets => {
                "Clocks, weather, players and more. When one opens its app, tap up here to come back."
            }
            Self::Power => {
                "Time left, brightness, sleep, and on a Thor its speed, fan and stick lights."
            }
            Self::Gallery => "Every screenshot from your games. They stay on this device.",
            Self::Kind(_) => "",
        }
    }
}

/// Something that gives way while a finger is on it, and springs back.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Touched {
    action: Action,
    since: f64,
    until: Option<f64>,
}

/// A round button that was pressed, and only does what it's for when it lands.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bounce {
    pub(crate) lands: f64,
    action: Action,
    /// What the pressed button was on, and where.
    page: (View, Panel),
    source: Rect,
}

/// Seconds that it takes to go down, and to come up again.
const DOWN: f64 = 0.06;
const RISE: f64 = 0.26;
/// The round buttons come up like a ball: past their place, and back.
const BOUNCE: f64 = 0.55;
/// Seconds until a round button does what it's for, so its bounce shows before the page changes.
const WAIT: f64 = 0.14;

/// Seconds until the games of another folder are in their places.
const ARRIVES: f64 = 0.3;

impl App {
    /// Whether the chosen folder has apps in it, not games.
    pub(crate) fn holds_apps(&self) -> bool {
        matches!(self.filters.get(self.filter), Some(Filter::Media | Filter::Android))
    }

    /// Whether the systems stay on the left while a folder is open.
    pub(crate) fn railed(&self) -> bool {
        self.prefs.face == Face::Together && !self.is_wide()
    }

    /// The kinds of apps to choose from, if the page shows them.
    pub(crate) fn kinds_shown(&self) -> Vec<Dock> {
        let open = self.inside || self.railed();
        if !open || self.is_quick() || self.filters.get(self.filter) != Some(&Filter::Android) {
            return Vec::new();
        }
        let kinds = Kind::ALL.into_iter().filter(|kind| self.kinds.contains(kind));
        std::iter::once(None).chain(kinds.map(Some)).map(Dock::Kind).collect()
    }

    /// How many games show below the large folder.
    pub(crate) fn tasted(&self) -> usize {
        let count = if self.holds_apps() { self.apps_shown().len() } else { self.shown.len() };
        count.min(crate::console::tasted(self).unwrap_or(6))
    }

    /// The keys next to the title, from the right.
    pub(crate) fn actions(&self) -> Vec<(Button, &'static str)> {
        let own = match self.lower_page() {
            View::Tab(Tab::Home) if self.is_quick() => Some("Details"),
            View::Tab(Tab::Home) => Some("Edit"),
            View::Tab(Tab::Collection) if self.something_chosen() => Some("Details"),
            View::Tab(Tab::Apps) if self.something_chosen() => Some("Options"),
            _ => None,
        };
        let x = match self.lower_page() {
            View::Tab(Tab::Collection) if self.game().is_some() => "Favorite",
            _ => "Menu",
        };
        let menu = std::iter::once((Button::X, x));
        let find = matches!(self.lower_page(), View::Tab(Tab::Home | Tab::Collection));
        let find = find.then_some((Button::L3, ""));
        menu.chain(own.map(|label| (Button::Y, label))).chain(find).collect()
    }

    // Touch -------------------------------------------------------------------------------------

    pub(crate) fn touch_down(&mut self, action: Option<Action>, now: f64) {
        self.touched = action.map(|action| Touched { action, since: now, until: None });
        self.animate_screen(Screen::Lower, now, DOWN + 0.02);
    }

    pub(crate) fn touch_up(&mut self, now: f64) {
        if let Some(touched) = &mut self.touched {
            touched.until.get_or_insert(now);
            self.animate_screen(Screen::Lower, now, BOUNCE + 0.02);
        }
    }

    /// One of the round buttons bounces, and then does what it's for. Returns whether that is only
    /// later.
    pub(crate) fn bounce(&mut self, action: Action, now: f64) -> bool {
        if self.voice == Some(Sound::Bubble) {
            // This is later.
            return false;
        }
        self.finish_bounce(now);
        self.sound(Sound::Bubble);
        let lands = now + if self.prefs.reduced_motion { 0.0 } else { WAIT };
        let page = (self.view, self.panel);
        self.bounces = Some(Bounce { lands, action, page, source: self.source });
        if self.prefs.reduced_motion {
            self.finish_bounce(now);
            return true;
        }
        let held = |touched: Touched| {
            touched.action == action && touched.until.is_none_or(|until| until >= now)
        };
        if !self.touched.is_some_and(held) {
            self.touched = Some(Touched { action, since: now, until: None });
        }
        self.touch_up(now);
        true
    }

    /// A host that can miss frame callbacks may wake just for this button.
    pub fn button_deadline(&self) -> Option<f64> {
        self.bounces.map(|bounce| bounce.lands)
    }

    /// Complete the pending press once, without advancing other animation or input.
    pub fn settle_button(&mut self, now: f64) {
        if self.button_deadline().is_some_and(|lands| now >= lands) {
            self.finish_bounce(now);
        }
    }

    /// Does at once what a round button that still bounces is for.
    pub fn finish_bounce(&mut self, now: f64) {
        let Some(bounce) = self.bounces.take() else { return };
        // The game ended, or the screen slept, while the button was still up.
        if bounce.page != (self.view, self.panel) || now > bounce.lands + 1.0 {
            return;
        }
        self.source = bounce.source;
        let before = self.voice.replace(Sound::Bubble);
        self.act(bounce.action, now);
        self.voice = before;
        self.touch_state();
    }

    /// How far something is pressed in, from 0 to 1. The round buttons also go below 0, when they
    /// jump.
    pub(crate) fn push(&self, action: Action, now: f64) -> f32 {
        let touched = self.touched.filter(|touched| touched.action == action);
        // The A button presses the large key too.
        let pressed = (action == Action::Primary).then_some(Touched {
            action,
            since: self.pressed,
            until: Some(self.pressed + DOWN),
        });
        [touched, pressed].into_iter().flatten().map(|t| t.depth(now)).fold(
            0.0,
            |most: f32, own| {
                if own.abs() > most.abs() { own } else { most }
            },
        )
    }

    // Motion ------------------------------------------------------------------------------------

    /// Whether the buttons move among the games: 0 for the systems, 1 for the games.
    pub(crate) fn focus(&mut self, now: f64) -> f32 {
        let to = f32::from(u8::from(self.lower_page() != View::Tab(Tab::Home)));
        let time = self.seconds(0.2);
        self.follow(|app| &mut app.focus, to, time, now)
    }

    /// Where the mark on the systems is, in systems.
    pub(crate) fn rail_mark(&mut self, now: f64) -> f32 {
        let time = self.seconds(0.22);
        let to = if self.is_quick() { -1.0 } else { self.filter as f32 };
        self.follow(|app| &mut app.mark, to, time, now)
    }

    pub(crate) fn follow(
        &mut self,
        tween: fn(&mut Self) -> &mut Tween,
        to: f32,
        time: f64,
        now: f64,
    ) -> f32 {
        if (tween(self).target() - to).abs() > 0.001 {
            tween(self).go(now, to, time);
        }
        let tween = *tween(self);
        if tween.end() > now {
            self.animate_screen(Screen::Lower, now, tween.end() - now);
        }
        tween.at(now)
    }

    /// The games of another folder come in from the side where the folder is.
    pub(crate) fn swap(&mut self, now: f64) {
        self.rushes = now - self.swapped < ARRIVES;
        self.swapped = if self.prefs.reduced_motion { f64::MIN } else { now };
        self.animate(now, 0.5);
    }

    /// How far a row of new games still has to go, and how much of it shows. While a direction is
    /// held they are there at once, because a new start every 85 ms would only flicker.
    pub(crate) fn arrival(&self, row: f32, now: f64) -> (f32, f32) {
        let t = ((now - self.swapped - 0.025 * f64::from(row.clamp(0.0, 4.0))) / ARRIVES) as f32;
        if t >= 1.0 {
            return (0.0, 1.0);
        }
        let left = 1.0 - ease_out(t.max(0.0));
        let way = if self.forward { left } else { -left };
        if self.rushes { (0.3 * way, 1.0) } else { (way, 1.0 - left * left) }
    }

    // The page behind Menu ----------------------------------------------------------------------

    pub(crate) fn open_hub(&mut self, now: f64) {
        self.dress.hub_fonts = None;
        self.open_room(Panel::Hub, Spot::Room(Dock::Tray), now);
    }

    /// What there is to do with the choice.
    pub(crate) fn owns(&self) -> Vec<(Own, &'static str, &'static Skin)> {
        let folder = (Own::Folder, "Edit folder", &data::LINE_EDIT);
        let layout = (Own::Layout, "Layout", &data::LINE_SHELF);
        let apps = (Own::Apps, "All apps", &data::LINE_ANDROID);
        let mut owns = match self.lower_page() {
            View::Tab(Tab::Collection) if self.something_chosen() => {
                let loved = self.game().is_some_and(|game| self.is_favorite(&game.id));
                let label = if loved { "Unfavorite" } else { "Favorite" };
                let pinned =
                    self.game().is_some_and(|game| self.prefs.pinned.as_ref() == Some(&game.id));
                let pin =
                    (Own::Pin, if pinned { "Unpin" } else { "Pin to Home" }, &data::LINE_HOUSE);
                vec![(Own::Favorite, label, &data::LINE_HEART), layout, pin, folder]
            }
            View::Tab(Tab::Apps) if self.something_chosen() => {
                vec![(Own::App, "This app", &data::LINE_WINDOWS), folder, apps]
            }
            _ if self.holds_apps() => vec![folder, apps],
            _ => vec![layout, folder, apps],
        };
        if self.has_sizes() {
            owns.push((Own::Size, "Size", &data::LINE_ALL));
        }
        // A wide scene has only one.
        owns.retain(|(own, ..)| *own != Own::Layout || !self.is_wide());
        owns
    }

    pub(crate) fn use_own(&mut self, own: Own, now: f64) {
        let before = self.voice.replace(Sound::Key);
        self.use_own_now(own, now);
        self.voice = before;
    }

    fn use_own_now(&mut self, own: Own, now: f64) {
        match own {
            Own::Favorite => {
                self.close_panel(now);
                self.toggle_favorite(now);
            }
            Own::Pin => {
                self.close_panel(now);
                match self.game().map(|game| game.id.clone()) {
                    Some(id) => self.toggle_pin(id, now),
                    None => self.sound(Sound::Edge),
                }
            }
            Own::Layout => {
                self.close_panel(now);
                self.next_layout(now);
            }
            Own::Size => {
                self.close_panel(now);
                if !self.next_size(now) {
                    self.sound(Sound::Edge);
                }
            }
            Own::Folder => self.open_menu(Menu::Folder, now),
            Own::App => self.open_menu(Menu::App, now),
            Own::Apps => {
                self.close_panel(now);
                self.open_apps(now);
            }
        }
    }
}

impl Touched {
    fn depth(self, now: f64) -> f32 {
        let down = |at: f64| ((at - self.since) / DOWN).clamp(0.0, 1.0) as f32;
        match self.until {
            None => down(now),
            Some(until) => {
                // Even a very short tap shows.
                let from = down(until).max(0.7);
                let round = matches!(
                    self.action,
                    Action::Dock(_)
                        | Action::Folder(_)
                        | Action::Play(_)
                        | Action::Spot(Spot::Room(_))
                );
                let t = ((now - until) / if round { BOUNCE } else { RISE }) as f32;
                if !(0.0..1.0).contains(&t) {
                    return 0.0;
                }
                if round {
                    let swing = (t * 1.6 * std::f32::consts::TAU).cos();
                    return from * swing * (-2.0 * t).exp() * (1.0 - t);
                }
                from * (1.0 - ease_out(t))
            }
        }
    }
}

/// A round button of glossy plastic.
pub(crate) fn bubble(
    p: &mut Painter,
    c: f32,
    rect: Rect,
    (color, icon, side): (Color, &Skin, f32),
    push: f32,
) {
    if p.is_paper() {
        return seal(p, c, rect, (color, icon, side), push);
    }
    let alpha = color.0[3];
    // Down it gives way, and above its place it hops, away from its shadow.
    let hop = (-push).max(0.0);
    let rect = rect.scaled(1.0 - 0.16 * push).offset(0.0, (1.4 * push.max(0.0) - 9.0 * hop) * c);
    let push = push.max(0.0);
    let round = rect.h / 2.0 * p.coat.disc();
    let near = 1.0 - 0.6 * push;
    let low = (1.9 * near + 11.0 * hop) * c;
    let faint = color.alpha(0.42 * (1.0 - 0.6 * hop));
    p.soft(rect.offset(0.0, low), round, (4.4 * near + 5.0 * hop) * c, faint);
    p.ball(rect, 1.0 - 0.4 * push, color);
    let ink = p.coat.button(color).1;
    let ((x, y), half) = (rect.center(), side * c / 2.0 * (1.0 - 0.06 * push));
    let place = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
    if p.coat.is_classic() {
        // White on white glass needs something to stand out from.
        let deep = color.mix(Color::BLACK.alpha(alpha), 0.55);
        p.icon(icon, place.offset(0.0, 1.2 * c), deep.alpha(0.55 * alpha));
    }
    p.icon(icon, place, ink);
}

/// The same button as a sticker of thick paper, for themes that are made of it.
fn seal(p: &mut Painter, c: f32, rect: Rect, (color, icon, side): (Color, &Skin, f32), push: f32) {
    let alpha = color.0[3];
    let tone = papercraft::tone(color);
    let hop = (-push).max(0.0);
    let push = push.max(0.0);
    let rect = rect.scaled(1.0 - 0.08 * push).offset(0.0, (1.6 * push - 9.0 * hop) * c);
    let far = 1.0 - 0.75 * push;
    let shade = p.shade(alpha * (0.42 - 0.2 * hop));
    p.soft(
        rect.offset(0.8 * far * c, (2.4 * far + 9.0 * hop) * c),
        rect.h / 2.0,
        (3.0 + 8.0 * hop) * c,
        shade,
    );
    p.ball(rect, 1.0, tone);
    let ((x, y), half) = (rect.center(), 0.5 * side * c * (1.0 - 0.04 * push));
    let place = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
    // The sign is cut from paper as well, and lies on the sticker.
    p.icon(icon, place.offset(0.4 * c, 1.0 * c), tone.mix(Color::BLACK.alpha(alpha), 0.42));
    p.icon(icon, place, Color::hex(0xfffaf0).alpha(alpha));
}

/// The light from above on glossy plastic. It is brightest at the upper edge, and has no edge of its
/// own, because anything above one looks like a dark rim.
pub(crate) fn gleam(p: &mut Painter, rect: Rect, alpha: f32) {
    if p.is_paper() {
        return;
    }
    p.gradient(rect, rect.h / 2.0, Color::WHITE.alpha(0.3 * alpha), Color::WHITE.alpha(0.0));
}

/// Glass that only carries words: the color of the panels, a little lighter than what is behind.
pub(crate) fn quiet_glass(t: &Theme) -> Color {
    if t.outfit != Outfit::Classic && t.name == ThemeName::Light {
        // A line around it sets it apart, and paper stays white.
        return t.panel;
    }
    let (toward, much) = if t.name == ThemeName::Light { (t.edge, 0.14) } else { (t.edge, 0.22) };
    t.panel.mix(toward, much)
}

/// A long button or plate of the same glass as the bubbles, with its shadow. `push` is how far it is
/// pressed in.
pub(crate) fn glass(p: &mut Painter, c: f32, rect: Rect, round: f32, color: Color, push: f32) {
    let push = push.clamp(0.0, 1.0);
    if p.is_paper() {
        return strip(p, c, rect, round, color, push);
    }
    if !p.coat.is_classic() {
        return p.plate(rect, round, 1.0, color);
    }
    let near = 1.0 - 0.6 * push;
    let alpha = color.0[3];
    let shade = SHADOW.mix(color.alpha(1.0 / alpha.max(0.01)), 0.4).alpha(0.3 * alpha);
    p.soft(rect.offset(0.0, 1.7 * near * c), round, 4.0 * near * c, shade);
    p.plate(rect, round, 1.0 - 0.5 * push, color);
    if color.luminance() > 0.7 {
        // White glass on a white page needs a line to stand out.
        p.stroke(rect, round, 0.8 * c, SHADOW.alpha(0.2 * alpha));
    }
}

/// The same as a strip of paper that lies on another one.
pub(crate) fn strip(p: &mut Painter, c: f32, rect: Rect, round: f32, color: Color, push: f32) {
    let solid = color.alpha(1.0 / color.0[3].max(0.01));
    // Glass can be see-through. Paper only is while it comes or goes.
    let alpha = if color.0[3] >= 0.8 { 1.0 } else { color.0[3] };
    let far = 1.0 - 0.8 * push;
    let shade = p.shade(0.34 * alpha);
    p.soft(rect.offset(0.5 * far * c, 2.6 * far * c), round, 2.8 * c, shade);
    let under = solid.mix(p.shade(1.0).alpha(1.0), 0.26).alpha(alpha);
    p.plate(rect.offset(0.0, 1.5 * far * c), round, 1.0, under);
    p.plate(rect.offset(0.0, 0.9 * push * c), round, 1.0, solid.alpha(alpha));
}

/// A sheet under words that stand in front of a wallpaper full of edges. The usual design needs none.
/// `wide` is how wide the words are.
pub(crate) fn label(
    p: &mut Painter,
    t: &Theme,
    u: f32,
    (middle, wide): (f32, f32),
    (top, low): (f32, f32),
    alpha: f32,
) {
    if !p.coat.is_classic() && alpha > 0.0 {
        let wide = (wide + 40.0 * u).min(p.size.0 - 12.0 * u);
        let rect = Rect::new(middle - wide / 2.0, top, wide, low - top);
        glass(p, u, rect, 16.0 * u, t.panel.alpha(alpha), 0.0);
    }
}

/// A plate in the theme's own panel color, so a name reads on any ground.
pub(crate) fn backing(p: &mut Painter, t: &Theme, rect: Rect, round: f32, alpha: f32) {
    if alpha > 0.0 {
        let panel = Color([t.panel.0[0], t.panel.0[1], t.panel.0[2], 0.92]);
        p.fill(rect, round, panel.alpha(alpha.clamp(0.0, 1.0)));
    }
}

/// A small plate under the name of a folder.
pub(crate) fn folder_backing(
    p: &mut Painter,
    t: &Theme,
    k: f32,
    line: Rect,
    wide: f32,
    alpha: f32,
) {
    let wide = (wide + 10.0 * k).min(line.w + 6.0 * k);
    let rect = Rect { x: line.center().0 - wide / 2.0, w: wide, ..line };
    backing(p, t, rect, rect.h / 2.0, alpha);
}

/// A quiet ground, without a line around it, for a small name on such a wallpaper. Paper is calm
/// there. The name is `wide` and in the middle of `line`.
pub(crate) fn tag(p: &mut Painter, t: &Theme, k: f32, line: Rect, wide: f32, alpha: f32) {
    if p.coat.is_classic() || p.is_paper() {
        return;
    }
    let wide = (wide + 10.0 * k).min(line.w + 6.0 * k);
    let rect = Rect { x: line.center().0 - wide / 2.0, w: wide, ..line };
    p.fill(rect, rect.h / 2.0 * p.coat.bend(), t.panel.alpha(0.88 * alpha));
}

/// The light around whatever is chosen, on every page. `near` is how far it has come out. It lies
/// behind its thing and fills it, so the thing itself may be see-through.
pub(crate) fn light(p: &mut Painter, t: &Theme, c: f32, rect: Rect, round: f32, near: f32) {
    if near <= 0.0 {
        return;
    }
    let far = c * near;
    let around = |out: f32| (rect.inset(-out * far), round + out * far);
    if p.is_paper() {
        // A band of colored paper behind it, with a gap of the lightest one.
        let ((wide, bend), (gap, inner)) = (around(3.6), around(1.2));
        let shade = p.shade(0.4 * near);
        p.soft(wide.offset(0.0, 2.2 * far), bend, 3.4 * far, shade);
        p.fill(wide, bend, t.rim().alpha(near));
        p.fill(gap, inner, t.panel.alpha(near));
        return;
    }
    let (wide, bend) = around(3.0);
    p.soft(wide, bend, 9.0 * far, t.cursor.alpha(0.5 * near));
    let (edge, bend) = around(3.0);
    p.fill(edge, bend, t.rim().alpha(near));
    let (band, bend) = around(2.3);
    p.fill(band, bend, t.cursor.alpha(near));
    p.fill(rect, round, t.panel.alpha(near));
}

/// A chosen row: glass in that light.
pub(crate) fn lit(p: &mut Painter, t: &Theme, c: f32, rect: Rect, round: f32, near: f32) {
    if near > 0.0 {
        light(p, t, c, rect, round, near);
        p.plate(rect, round, 0.6, t.chosen().alpha(near));
    }
}

/// The letter of a button in its disc. Every one in the app looks like this.
pub(crate) fn letter(p: &mut Painter, disc: Rect, (fill, ink): (Color, Color), text: &str) {
    let low = if p.is_paper() { 0.0 } else { 0.16 };
    p.gradient(disc, disc.h / 2.0, fill, fill.mix(ink, low));
    p.text_fit(disc.h * if text.len() > 1 { 0.56 } else { 0.62 }, disc, Align::Center, ink, text);
}

/// A letter in its disc and what the button does, in the middle of a key.
pub(crate) fn lettered(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    rect: Rect,
    (px, ink): (f32, Color),
    (key, text): (&str, &str),
) {
    let side = 17.0 * c;
    let long = p.fonts.width(px.round(), text).min(rect.w - side - 13.0 * c);
    // A word is lighter than a disc, so the disc keeps a little less room.
    let left = rect.center().0 - (side + 5.0 * c + long + c) / 2.0;
    let disc = Rect::new(left, rect.center().1 - side / 2.0, side, side);
    letter(p, disc, (t.ink, t.panel), key);
    let word = Rect::new(left + side + 5.0 * c, rect.y, long + 2.0 * c, rect.h);
    p.text_fit(px, word, Align::Left, ink, text);
}

/// A white card that lies on the page. Every one has the same corners, line and shadow.
pub(crate) fn card(p: &mut Painter, t: &Theme, c: f32, rect: Rect, alpha: f32) {
    let round = CARD * c;
    if p.is_paper() {
        return strip(p, c, rect, round, t.panel.alpha(alpha), 0.0);
    }
    p.soft(rect.offset(0.0, 1.8 * c), round, 5.0 * c, SHADOW.alpha(0.13 * alpha));
    p.fill(rect, round, t.panel.alpha(alpha));
    p.stroke(rect, round, 0.9 * c, t.edge.alpha(alpha));
}

/// The corners of a [`card`].
pub(crate) const CARD: f32 = 14.0;

/// The groove that a row of tabs lies in.
pub(crate) fn groove(p: &mut Painter, t: &Theme, c: f32, rect: Rect, round: f32) {
    p.fill(rect, round, t.edge.mix(t.panel, 0.65));
    p.fill(rect.inset(c), round - c, t.row);
}

/// A bar in a glass tube, filled from its left end or, if it stands, from below.
pub(crate) fn tube(p: &mut Painter, t: &Theme, c: f32, rect: Rect, share: f32, color: Color) {
    let alpha = color.0[3];
    let (thin, stands) = (rect.w.min(rect.h), rect.h > rect.w);
    let empty = t.edge.mix(t.panel, 0.4);
    p.gradient(rect, thin / 2.0, empty.mix(t.ink, 0.13).alpha(alpha), empty.alpha(alpha));
    let paper = p.is_paper();
    if share <= 0.0 {
        return;
    }
    let long = (rect.w.max(rect.h) * share.min(1.0)).max(thin);
    let full = if stands {
        Rect { y: rect.y + rect.h - long, h: long, ..rect }
    } else {
        Rect { w: long, ..rect }
    };
    let light = if paper { 0.0 } else { 0.2 };
    p.gradient(full, thin / 2.0, color.mix(Color::WHITE.alpha(alpha), light), color);
    // The light runs along it, but only where it is thick enough to show.
    if thin > 5.0 * c && !paper {
        let in_from = 0.42 * thin;
        let line = if stands {
            Rect::new(full.x + 0.2 * thin, full.y + in_from, 0.2 * thin, full.h - 2.0 * in_from)
        } else {
            Rect::new(full.x + in_from, full.y + 0.18 * thin, full.w - 2.0 * in_from, 0.2 * thin)
        };
        if line.w > 0.0 && line.h > 0.0 {
            p.fill(line, 0.1 * thin, Color::WHITE.alpha(0.3 * alpha));
        }
    }
}

/// What an empty page is for: a picture, a title and how it fills.
pub(crate) fn empty(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    (middle, top, wide): (f32, f32, f32),
    (icon, title, text): (&Skin, &str, &str),
) {
    let side = 48.0 * c;
    let disc = Rect::new(middle - side / 2.0, top, side, side);
    glass(p, c, disc, side / 2.0, t.chosen(), 0.0);
    p.icon(icon, disc.inset(12.0 * c), t.accent);
    let line = Rect::new(middle - wide / 2.0, top + 56.0 * c, wide, 20.0 * c);
    p.text_fit(14.0 * c, line, Align::Center, t.ink, title);
    for (row, text) in p.fonts.wrap(10.8 * c, text, wide - 16.0 * c, 3).iter().enumerate() {
        let line = line.offset(0.0, (22.0 + 15.0 * row as f32) * c);
        p.quiet_fit(10.8 * c, Rect { h: 15.0 * c, ..line }, Align::Center, t.muted, text);
    }
}

/// How many notifications wait, at the upper right of a button.
pub(crate) fn count_badge(p: &mut Painter, t: &Theme, c: f32, rect: Rect, count: usize) {
    if count == 0 {
        return;
    }
    let count = count.min(99).to_string();
    let wide = (p.fonts.width((9.6 * c).round(), &count) + 9.0 * c).max(16.0 * c);
    let badge = Rect::new(rect.x + rect.w - wide + 4.0 * c, rect.y - 3.0 * c, wide, 16.0 * c);
    p.fill(badge.inset(-1.4 * c), 9.4 * c, t.panel);
    p.plate(badge, 8.0 * c, 0.5, Color::hex(0xe0435c));
    p.text_fit(9.6 * c, badge, Align::Center, Color::WHITE, &count);
}

type Pill = (Own, &'static str, &'static Skin);

#[derive(Clone, Copy)]
struct PillSize {
    start: f32,
    total: f32,
    gap: f32,
    icon: f32,
    spacing: f32,
    padding: f32,
}

impl PillSize {
    fn of(count: usize) -> Self {
        if count >= 5 {
            Self { start: 10.0, total: 398.0, gap: 4.0, icon: 16.0, spacing: 3.0, padding: 10.0 }
        } else {
            Self { start: 17.0, total: 384.0, gap: 6.0, icon: 20.0, spacing: 6.0, padding: 14.0 }
        }
    }
}

struct PillLayout {
    px: f32,
    size: PillSize,
    spots: Vec<(Rect, Spot)>,
}

/// All pills use the largest size at which every full name fits.
fn pill_layout(
    fonts: &crate::text::Fonts,
    c: f32,
    own: &[Pill],
    at: impl Fn(f32, f32, f32, f32) -> Rect,
) -> PillLayout {
    let n = own.len();
    let size = PillSize::of(n);
    let PillSize { mut start, total, gap, icon, spacing, padding } = size;
    if n == 0 {
        return PillLayout { px: (13.0 * c).round(), size, spots: Vec::new() };
    }
    let room = total * c - gap * c * (n - 1) as f32;
    let fixed = (icon + spacing + padding) * c * n as f32;
    let most = (13.0 * c).round();
    let px = (0..)
        .map(|less| most - less as f32)
        .find(|&px| {
            px <= 6.0
                || fixed + own.iter().map(|(_, label, _)| fonts.width(px, label) + 1.0).sum::<f32>()
                    <= room
        })
        .unwrap_or(most);
    let room = total - gap * (n - 1) as f32;
    let fixed = icon + spacing;
    let words: f32 = own.iter().map(|(_, label, _)| fonts.width(px, label)).sum();
    // Each pill is as wide as its icon and words need; what is left is shared evenly.
    let extra = ((room - words / c) / n as f32 - fixed).max(0.0);
    let spots = own
        .iter()
        .map(|&(own, label, _)| {
            let wide = fixed + fonts.width(px, label) / c + extra;
            let spot = (at(start, 305.0, wide, 42.0), Spot::Own(own));
            start += wide + gap;
            spot
        })
        .collect();
    PillLayout { px, size, spots }
}

/// Every place on the page that can be pressed.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 10.0, 82.0, 34.0), Spot::Back)];
    for (index, room) in ROOMS.into_iter().enumerate() {
        let (column, row) = ((index % ACROSS) as f32, (index / ACROSS) as f32);
        all.push((
            at(13.0 + APART * column, 50.0 + 81.0 * row, APART - 0.5, 79.0),
            Spot::Room(room),
        ));
    }
    let own = app.owns();
    if !own.is_empty() {
        let c = crate::layout::lower(app);
        let mut fonts = app.fonts.clone();
        let (outfit, lead) =
            app.dress.hub_fonts.unwrap_or_else(|| (app.theme().outfit, app.lead(Screen::Lower)));
        (fonts.outfit, fonts.lead) = (outfit, lead);
        all.extend(pill_layout(&fonts, c, &own, at).spots);
    }
    all
}

pub(crate) fn draw(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    let (t, c) = (desk.t, desk.c);
    let title = Rect::new(x + 22.0 * c, y + 10.0 * c, 260.0 * c, 34.0 * c);
    p.text_fit(20.0 * c, title, Align::Left, t.ink, "Menu");
    let own = app.owns();
    let pills = pill_layout(&p.fonts, c, &own, |left, top, w, h| {
        Rect::new(x + left * c, y + top * c, w * c, h * c)
    });
    let pill_px = pills.px;
    // Every name has the size at which the longest one fits. Letters come in whole pixels.
    let long = |px: f32| {
        ROOMS.iter().map(|room| p.fonts.width(px, room.label())).fold(0.0, f32::max) <= APART * c
    };
    let most = (11.6 * c).round();
    let px = (0..).map(|less| most - less as f32).find(|px| *px < 8.0 || long(*px));
    let px = px.unwrap_or(most);
    for (rect, spot) in spots {
        let push = app.push(Action::Spot(*spot), now);
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Room(room) => {
                let side = 50.0 * c;
                let disc = Rect::new(rect.center().0 - side / 2.0, rect.y + 5.0 * c, side, side);
                let near = desk.near(*spot);
                if near > 0.0 {
                    let far = 4.6 * c * near;
                    if p.is_paper() {
                        light(p, t, c, disc, side / 2.0, near);
                    } else {
                        p.stroke(disc.inset(-far), side / 2.0 + far, 3.0 * c, t.cursor.alpha(near));
                    }
                }
                bubble(p, c, disc, (Color::hex(room.color()), room.icon(), 27.0), push);
                if room == Dock::Notices {
                    count_badge(p, t, c, disc, app.notice_count());
                }
                if room == Dock::Stamps {
                    count_badge(p, t, c, disc, app.fresh_stamps());
                }
                let (x, wide) = (rect.x - 1.0 * c, rect.w + 2.0 * c);
                let line = Rect::new(x, disc.y + side + 4.5 * c, wide, 17.0 * c);
                let ink = t.muted.mix(t.ink, near);
                p.text_fit(px, line, Align::Center, ink, room.label());
            }
            Spot::Own(which) => {
                let Some((_, label, icon)) = own.iter().find(|(own, ..)| *own == which) else {
                    continue;
                };
                let rect = &pills
                    .spots
                    .iter()
                    .find(|(_, pill)| *pill == *spot)
                    .map_or(*rect, |(rect, _)| *rect);
                let ink = desk.key(p, rect.scaled(1.0 - 0.05 * push), *spot, false);
                let PillSize { icon: side, spacing, .. } = pills.size;
                let long = p.fonts.width(pill_px, label);
                let left = rect.center().0 - (long + (side + spacing) * c) / 2.0;
                let mark = Rect::new(left, rect.center().1 - side * c / 2.0, side * c, side * c);
                p.icon(icon, mark, ink);
                let line = Rect::new(left + (side + spacing) * c, rect.y, long + 1.0, rect.h);
                p.text_fit(pill_px, line, Align::Left, ink, label);
            }
            _ => {}
        }
    }
}

impl App {
    /// The round buttons at the bottom, as the player wants them.
    pub(crate) fn bubbles(&self) -> Vec<Dock> {
        let own = &self.prefs.bubbles;
        if own.is_empty() { BUBBLES.to_vec() } else { own.clone() }
    }

    /// What one of them can be: everything behind Menu that isn't at the bottom already, and the
    /// button for an app.
    pub(crate) fn bubble_choices(&self, place: usize) -> Vec<Dock> {
        let now = self.bubbles();
        let free = |room: &Dock| now.get(place) == Some(room) || !now.contains(room);
        ROOMS.into_iter().chain([Dock::Store]).filter(free).collect()
    }

    /// The buttons on the bubbles. Everything else leads back to the games.
    pub(crate) fn dock_button(&mut self, place: usize, button: Button, now: f64) {
        let items = self.dock_items();
        match button {
            Button::Left if place > 0 => self.dock = Some(place - 1),
            Button::Right if place + 1 < items.len() => self.dock = Some(place + 1),
            Button::A if place < items.len() => return self.use_dock(items[place], now),
            Button::Up => {
                // Past the bubbles is the upper screen, where it has something to turn.
                self.dock = None;
                if self.can_focus_upper() {
                    return self.focus_upper(now);
                }
            }
            Button::Down | Button::B => self.dock = None,
            Button::Left | Button::Right | Button::A => return self.sound(Sound::Edge),
            // Everything else means the page, also from here.
            _ => {
                self.dock = None;
                return self.button(button, now);
            }
        }
        self.animate(now, 0.05);
        self.sound(Sound::Move);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{FOLDERS, theme};

    #[test]
    fn words_on_glass_are_readable_over_anything() {
        for name in ThemeName::ALL {
            let plain = theme(name);
            let dyes = FOLDERS.map(|(_, color)| plain.dyed(Some(Color::hex(color))));
            for t in dyes.into_iter().chain([plain]) {
                for behind in [Color::BLACK, Color::WHITE] {
                    // As much as the least solid plate lets through, and the light on it.
                    let glass = behind.mix(quiet_glass(&t), 0.84).mix(Color::WHITE, 0.04);
                    let contrast = glass.contrast(t.ink);
                    assert!(contrast >= 4.5, "{name:?}: {contrast:.1}");
                    let contrast = t.accent.mix(Color::WHITE, 0.06).contrast(t.on_accent);
                    assert!(contrast >= 4.5, "{name:?}, main key: {contrast:.1}");
                }
            }
        }
    }
}

#[cfg(test)]
mod folder_menu_tests {
    //! The menu as it opens over an open folder. Inside a folder X now marks a favorite,
    //! so these tests open that menu directly.

    use cartigan_core::game::Game;

    use crate::app::{Tab, View};
    use crate::prefs::{Arrange, Prefs};
    use crate::text::Fonts;
    use crate::{App, AppEntry, Button, Painter, Screen};

    const SYSTEMS: [&str; 6] = ["SNES", "PS1", "3DS", "GBA", "Switch", "NES"];

    fn game(i: usize) -> Game {
        Game {
            id: format!("id-{i}"),
            title: format!("Game {i:03}"),
            system: SYSTEMS[i % SYSTEMS.len()].into(),
            uri: format!("uri-{i}"),
            manual: (i % 3 == 0).then(|| format!("manual-{i}")),
            ..Game::default()
        }
    }

    fn home(prefs: Prefs, count: usize) -> App {
        let mut app = App::new(prefs, Fonts::new(None));
        let players = ["com.retroarch.aarch64", "org.azahar_emu.azahar", "dev.eden.eden_emulator"];
        app.set_apps(
            players
                .map(|p| AppEntry {
                    package: p.into(),
                    label: p.into(),
                    media: false,
                    category: -1,
                    ..AppEntry::default()
                })
                .into(),
            0.0,
        );
        app.set_games((0..count).map(game).collect(), 0.0);
        app
    }

    fn app(prefs: Prefs, count: usize) -> App {
        let mut app = home(prefs, count);
        if app.view() == View::Tab(Tab::Home) {
            press(&mut app, Button::A, 0.0);
            app.take_effects();
        }
        app
    }

    fn press(app: &mut App, button: Button, now: f64) {
        app.button(button, now);
        app.button_up(button, now);
        app.finish_bounce(now);
    }

    #[test]
    fn every_layout_keeps_the_selected_game() {
        let mut app = app(Prefs::default(), 200);
        let mut seen = Vec::new();
        for step in 0..5 {
            let now = 70.0 + f64::from(step);
            for _ in 0..7 {
                press(&mut app, Button::Down, now);
                press(&mut app, Button::Right, now);
            }
            let own = app.game_name().to_owned();
            // Layout stands behind the favorite, below three rows of rooms.
            app.open_hub(now + 0.1);
            (0..3).for_each(|_| press(&mut app, Button::Down, now + 0.1));
            press(&mut app, Button::Right, now + 0.1);
            press(&mut app, Button::A, now + 0.1);
            assert_eq!(app.game_name(), own);
            app.set_games((0..200).map(game).collect(), now + 0.2);
            assert_eq!(app.game_name(), own);
            seen.push(app.prefs.folder_views.values().next().copied().unwrap_or_default());
        }
        use Arrange::{Categories, Grid, List, Physical, Shelf};
        assert_eq!(seen, [Shelf, List, Categories, Physical, Grid]);
    }

    #[test]
    fn size_goes_from_one_by_one_to_five_by_five_and_around() {
        let mut app = home(Prefs::default(), 60);
        let (looks, folder) = (app.prefs.columns, app.game_name().to_owned());
        let mut sizes = Vec::new();
        for step in 0..6 {
            size_from_menu(&mut app, 2.0 + f64::from(step));
            sizes.push(app.prefs.folder_rows);
        }
        assert_eq!(sizes, [3, 4, 5, 1, 2, 3]);
        press(&mut app, Button::A, 10.0);
        (0..7).for_each(|_| press(&mut app, Button::Right, 11.0));
        let own = app.game_name().to_owned();
        sizes.clear();
        for step in 0..6 {
            size_from_menu(&mut app, 12.0 + f64::from(step));
            assert_eq!(app.game_name(), own, "the choice stays");
            sizes.push(app.prefs.grid);
        }
        assert_eq!(sizes, [4, 5, 1, 2, 3, 4]);
        assert_eq!(app.prefs.columns, looks);
        assert_ne!(own, folder);
    }

    #[test]
    fn another_size_moves_everything_without_a_picture_of_the_old_page() {
        let mut app = app(Prefs::default(), 60);
        let mut painter = Painter::new(Fonts::new(None));
        let mut frame = |app: &mut App, now: f64| {
            app.tick(now);
            app.draw(Screen::Lower, &mut painter, now);
            (painter.passage.is_some(), painter.bodies.len())
        };
        frame(&mut app, 2.9);
        let (_, before) = frame(&mut app, 3.0);
        size_from_menu(&mut app, 3.0);
        for step in 0..60 {
            let (passes, count) = frame(&mut app, 3.0 + f64::from(step) / 120.0);
            assert!(!passes && count >= before, "{step}: {count}");
        }
    }

    #[test]
    fn size_brings_a_list_back_to_the_grid_first() {
        let mut app = app(Prefs { arrange: Arrange::List, ..Prefs::default() }, 60);
        let own = app.game_name().to_owned();
        size_from_menu(&mut app, 2.0);
        assert_eq!(app.prefs.folder_views.values().next(), Some(&Arrange::Grid));
        assert_eq!((app.prefs.grid, app.game_name()), (0, own.as_str()));
        size_from_menu(&mut app, 3.0);
        assert_eq!(app.prefs.grid, 4);
    }

    /// Size, the last one below the rooms in the menu.
    fn size_from_menu(app: &mut App, now: f64) {
        if app.view() == View::Tab(Tab::Collection) {
            app.open_hub(now);
        } else {
            press(app, Button::X, now);
        }
        (0..3).for_each(|_| press(app, Button::Down, now));
        // Size is always last, however many come before it, and the end of the row holds.
        (0..6).for_each(|_| press(app, Button::Right, now));
        press(app, Button::A, now);
    }
}

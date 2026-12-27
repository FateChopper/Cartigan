//! The strip that the Thor's AYN button opens: the volume and what a console has on its quick
//! panel. It comes over the page that is open and leaves that page as it was.

use crate::app::{App, Button, Effect, Screen, System, View};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::guest::{self, Order};
use crate::layout;
use crate::mixer::{self, Fader};
use crate::paint::{Align, Painter};
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::{Color, Theme};
use crate::tween::{Tween, ease_in_out, ease_out, mix};

const COMES: f64 = 0.3;
const GOES: f64 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Home,
    Wifi,
    Bluetooth,
    Mute,
    Screenshot,
    Recents,
    Sleep,
}

impl Key {
    pub const ALL: [Self; 7] = [
        Self::Home,
        Self::Wifi,
        Self::Bluetooth,
        Self::Mute,
        Self::Screenshot,
        Self::Recents,
        Self::Sleep,
    ];

    fn label(self, quiet: bool) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Wifi => "Wi-Fi",
            Self::Bluetooth => "Bluetooth",
            Self::Mute if quiet => "Sound on",
            Self::Mute => "Mute",
            Self::Screenshot => "Capture",
            Self::Recents => "Recents",
            Self::Sleep => "Sleep",
        }
    }

    fn icon(self, quiet: bool) -> &'static Skin {
        match self {
            Self::Home => &data::LINE_HOUSE,
            Self::Wifi => &data::LINE_WIFI,
            Self::Bluetooth => &data::LINE_BLUETOOTH,
            Self::Mute if quiet => &data::LINE_VOLUME_UP,
            Self::Mute => &data::LINE_VOLUME_DOWN,
            Self::Screenshot => &data::LINE_CAMERA,
            Self::Recents => &data::LINE_WINDOWS,
            Self::Sleep => &data::LINE_MOON,
        }
    }
}

/// What a finger is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Grip {
    Key(Key),
    /// Somewhere along a slider, from 0 to 1.
    Level(Fader, f32),
    /// One step up or down, and on while it is held.
    Step(Fader, bool),
    /// What another app plays.
    Guest(Order),
}

/// The sliders, from the top. The keys come after them, and then what another app plays.
const SLIDERS: [Fader; 2] = [Fader::Media, Fader::Light];
const KEYS: usize = SLIDERS.len();
const GUEST: usize = KEYS + 1;
/// The place of the button to pause in the row of the guest.
const PLAY: usize = 2;

#[derive(Debug, Clone)]
pub struct Strip {
    /// The player turned the button on in Android's settings.
    pub(crate) allowed: bool,
    /// Where it is, and since when.
    open: Option<(Screen, f64)>,
    /// Where it was, and since when it leaves.
    leaves: Option<(Screen, f64)>,
    row: usize,
    /// The row that has the mark, the one before it, and how far the mark has come from there.
    marked: usize,
    before: usize,
    come: Tween,
    key: usize,
    glide: Tween,
    /// The button of the row at the end.
    order: usize,
    /// When its row left from under the choice.
    thrown: f64,
    /// How far that row is there, from 0 to 1.
    grown: Tween,
}

impl Default for Strip {
    fn default() -> Self {
        Self {
            allowed: false,
            open: None,
            leaves: None,
            row: 0,
            marked: 0,
            before: 0,
            come: Tween::still(1.0),
            key: 0,
            glide: Tween::still(0.0),
            order: PLAY,
            thrown: f64::MIN,
            grown: Tween::still(0.0),
        }
    }
}

impl Strip {
    /// How much a row is chosen, from 0 to 1.
    fn near(&self, row: usize, now: f64) -> f32 {
        let come = self.come.at(now);
        if row == self.marked {
            come
        } else if row == self.before {
            1.0 - come
        } else {
            0.0
        }
    }
}

impl App {
    /// Lets the mark in the strip fade over to another row.
    pub(crate) fn keep_strip(&mut self, now: f64) {
        let Some((screen, since)) = self.strip.open else { return };
        if self.strip.row == self.strip.marked {
            return;
        }
        // It opens with the mark in place.
        let time = if now - since < 0.05 { 0.0 } else { self.seconds(0.13) };
        (self.strip.before, self.strip.marked) = (self.strip.marked, self.strip.row);
        self.strip.come = Tween::still(0.0);
        self.strip.come.go(now, 1.0, time);
        self.animate_screen(screen, now, time + 0.02);
    }
}

/// The whole strip where it rests, and its unit.
fn sheet(app: &App, screen: Screen) -> (Rect, f32) {
    let size = app.size(screen);
    let u = match screen {
        Screen::Upper => 1.14 * layout::upper(app),
        Screen::Lower => layout::lower(app),
    };
    let wide = (388.0 * u).min(size.0 - 16.0 * u);
    (Rect::new((size.0 - wide) / 2.0, 10.0 * u, wide, 163.0 * u), u)
}

/// The row at the end, for what another app plays.
fn guest_row(sheet: Rect, u: f32) -> Rect {
    Rect::new(sheet.x + 10.0 * u, sheet.y + 159.0 * u, sheet.w - 20.0 * u, 52.0 * u)
}

fn track(sheet: Rect, u: f32, row: usize) -> Rect {
    let y = sheet.y + (22.0 + 35.0 * row as f32) * u;
    Rect::new(sheet.x + 84.0 * u, y, sheet.w - 184.0 * u, 11.0 * u)
}

fn place(sheet: Rect, u: f32, index: usize) -> Rect {
    let slot = (sheet.w - 20.0 * u) / Key::ALL.len() as f32;
    Rect::new(sheet.x + 10.0 * u + index as f32 * slot, sheet.y + 85.0 * u, slot, 72.0 * u)
}

impl App {
    /// Whether the player turned the AYN button on for Cartigan.
    pub fn set_ayn(&mut self, allowed: bool, now: f64) {
        if self.strip.allowed != allowed {
            self.strip.allowed = allowed;
            self.animate(now, 0.1);
        }
    }

    /// The AYN button. It never brings Cartigan over a game or changes the page below the strip.
    pub fn ayn(&mut self, now: f64) {
        self.finish_bounce(now);
        self.wake(now);
        if self.strip.open.is_some() {
            return self.close_strip(now);
        }
        // Whatever covers the upper screen, the lower one still belongs to Cartigan.
        // On the only one, that half has more room, unless a game that goes in pushed it out.
        let covered = if self.is_alone() {
            !self.is_bare()
        } else {
            self.is_away() || self.view == View::Playing
        };
        let screen = if covered { Screen::Lower } else { Screen::Upper };
        self.strip.open = Some((screen, now));
        self.strip.leaves = None;
        (self.strip.row, self.strip.key, self.strip.order) = (0, 0, PLAY);
        self.strip.grown = Tween::still(f32::from(u8::from(self.guest().is_some())));
        self.strip.glide = Tween::still(0.0);
        SLIDERS.into_iter().for_each(|fader| self.follow_fader(fader, now));
        // How bright it is now.
        self.effects.push(Effect::Device);
        self.sound(Sound::Open);
        self.animate(now, COMES + 0.05);
    }

    pub(crate) fn strip_allowed(&self) -> bool {
        self.strip.allowed
    }

    pub(crate) fn strip_open(&self) -> bool {
        self.strip.open.is_some()
    }

    /// Another screen takes over at once, without a farewell.
    pub(crate) fn drop_strip(&mut self) {
        (self.strip.open, self.strip.leaves) = (None, None);
    }

    /// Makes room for what another app plays, or takes it away.
    pub(crate) fn fit_strip(&mut self, guest: bool, now: f64) {
        if !guest && self.strip.row == GUEST {
            (self.strip.row, self.strip.thrown) = (KEYS, now);
        }
        if !self.guest_can(Order::ALL[self.strip.order]) {
            self.strip.order = PLAY;
        }
        let to = f32::from(u8::from(guest));
        if self.strip.grown.target() != to {
            let time = self.seconds(0.26);
            self.strip.grown.go(now, to, time);
        }
        if self.strip.open.is_some() {
            self.animate(now, 0.3);
        }
    }

    pub(crate) fn close_strip(&mut self, now: f64) {
        let Some((screen, _)) = self.strip.open.take() else { return };
        self.strip.leaves = Some((screen, now));
        self.sound(Sound::Back);
        self.animate(now, GOES + 0.05);
    }

    pub(crate) fn strip_button(&mut self, button: Button, now: f64) {
        let slider = SLIDERS.get(self.strip.row).copied();
        match (button, slider) {
            (Button::Left | Button::Right, Some(fader)) => {
                self.nudge(fader, button == Button::Right, now)
            }
            (Button::Left | Button::Right, None) if self.strip.row == GUEST => {
                let Some(next) = self.beside_order(self.strip.order, button) else {
                    return self.sound(Sound::Edge);
                };
                self.strip.order = next;
                self.sound(Sound::Move);
                self.animate(now, 0.2);
            }
            (Button::Left | Button::Right, None) => {
                let next = if button == Button::Right {
                    self.strip.key + 1
                } else {
                    self.strip.key.wrapping_sub(1)
                };
                if next >= Key::ALL.len() {
                    return self.sound(Sound::Edge);
                }
                self.strip.key = next;
                let time = self.seconds(0.18);
                self.strip.glide.go(now, next as f32, time);
                self.sound(Sound::Move);
                self.animate(now, 0.2);
            }
            (Button::Up | Button::Down, _) => {
                let row = self.strip.row;
                let next = if button == Button::Down { row + 1 } else { row.wrapping_sub(1) };
                if next > if self.guest().is_some() { GUEST } else { KEYS } {
                    return self.sound(Sound::Edge);
                }
                self.strip.row = next;
                self.sound(Sound::Move);
                self.animate(now, 0.2);
            }
            // It was meant for the row that just left.
            (Button::A, _) if now - self.strip.thrown < 0.7 => {}
            (Button::A, Some(fader)) => self.mute(fader, now),
            (Button::A, None) if self.strip.row == GUEST => {
                self.order_guest(Order::ALL[self.strip.order], now)
            }
            (Button::A, None) => self.use_key(Key::ALL[self.strip.key], now),
            (Button::B, _) => self.close_strip(now),
            _ => self.sound(Sound::Edge),
        }
    }

    fn use_key(&mut self, key: Key, now: f64) {
        let system = match key {
            Key::Home => {
                self.close_strip(now);
                return self.home(now);
            }
            Key::Mute => return self.mute(Fader::Media, now),
            Key::Wifi => System::Wifi,
            Key::Bluetooth => System::Bluetooth,
            Key::Screenshot => System::Screenshot,
            Key::Recents => System::Recents,
            Key::Sleep => System::Sleep,
        };
        self.close_strip(now);
        self.effects.push(Effect::System(system));
    }

    /// What a finger finds on the strip. `Err` means it is beside it.
    pub(crate) fn grip(&self, screen: Screen, x: f32, y: f32) -> Result<Option<Grip>, ()> {
        let (sheet, u) = sheet(self, screen);
        let guest = self.guest().is_some();
        let whole = Rect { h: sheet.h + if guest { guest::ROW * u } else { 0.0 }, ..sheet };
        if self.strip.open.is_none_or(|(on, _)| on != screen) || !whole.contains(x, y) {
            return Err(());
        }
        if guest && y > sheet.y + 158.0 * u {
            let places = guest::places(guest_row(sheet, u), u);
            let at = places.iter().position(|place| place.contains(x, y));
            return Ok(at.map(|at| Grip::Guest(Order::ALL[at])));
        }
        if y < sheet.y + 82.0 * u {
            let row = usize::from(y > sheet.y + 45.0 * u);
            let (fader, line) = (SLIDERS[row], track(sheet, u, row));
            if x < line.x - 42.0 * u {
                return Ok(None);
            }
            if x < line.x - 9.0 * u {
                return Ok(Some(Grip::Step(fader, false)));
            }
            if x > line.x + line.w + 9.0 * u {
                return Ok((x < line.x + line.w + 42.0 * u).then_some(Grip::Step(fader, true)));
            }
            return Ok(Some(Grip::Level(fader, ((x - line.x) / line.w).clamp(0.0, 1.0))));
        }
        let key = (0..Key::ALL.len()).find(|index| place(sheet, u, *index).contains(x, y));
        Ok(key.map(|index| Grip::Key(Key::ALL[index])))
    }

    /// How far along a slider a finger is that began there.
    pub(crate) fn along_strip(&self, screen: Screen, x: f32) -> f32 {
        let (sheet, u) = sheet(self, screen);
        let line = track(sheet, u, 0);
        ((x - line.x) / line.w).clamp(0.0, 1.0)
    }

    pub(crate) fn use_grip(&mut self, grip: Grip, now: f64) {
        match grip {
            Grip::Level(fader, share) => {
                self.strip.row = SLIDERS.iter().position(|own| *own == fader).unwrap_or(0);
                self.set_loudness(fader, share, now);
            }
            Grip::Step(fader, up) => {
                self.strip.row = SLIDERS.iter().position(|own| *own == fader).unwrap_or(0);
                self.hold_volume(fader, up, now);
            }
            Grip::Key(key) => {
                self.strip.row = KEYS;
                self.strip.key = Key::ALL.iter().position(|k| *k == key).unwrap_or(0);
                self.strip.glide = Tween::still(self.strip.key as f32);
                self.use_key(key, now);
            }
            Grip::Guest(order) => {
                self.strip.row = GUEST;
                self.strip.order = Order::ALL.iter().position(|own| *own == order).unwrap_or(PLAY);
                self.order_guest(order, now);
            }
        }
    }
}

pub(crate) fn draw(app: &mut App, p: &mut Painter, screen: Screen, t: &Theme, now: f64) {
    let still = app.prefs.reduced_motion;
    let shown = match (app.strip.open, app.strip.leaves) {
        (Some((on, since)), _) if on == screen => {
            if still {
                1.0
            } else {
                ease_out(((now - since) / COMES) as f32)
            }
        }
        (None, Some((on, since))) if on == screen && !still => {
            1.0 - ease_in_out(((now - since) / GOES) as f32)
        }
        _ => return,
    };
    if shown <= 0.0 {
        return;
    }
    let (sheet, u) = sheet(app, screen);
    p.above_figures();
    let (w, h) = p.size;
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::hex(0x0a1626).alpha(0.34 * shown));
    let grown = app.strip.grown.at(now).clamp(0.0, 1.0);
    let whole = Rect { h: sheet.h + guest::ROW * u * grown, ..sheet };
    let up = (shown - 1.0) * (whole.h + 26.0 * u);
    let (sheet, whole) = (sheet.offset(0.0, up), whole.offset(0.0, up));
    let round = 24.0 * u;
    p.soft(whole.offset(0.0, 5.0 * u), round, 14.0 * u, Color::BLACK.alpha(0.34 * shown));
    p.fill(whole, round, t.panel);
    if grown > 0.5 {
        let chosen = (app.strip.row == GUEST).then_some(app.strip.order);
        guest::draw(app, p, (t, u), guest_row(sheet, u), (chosen, 2.0 * grown - 1.0), now);
    }
    let quiet = app.loudness(Fader::Media) == 0.0;
    for (row, fader) in SLIDERS.into_iter().enumerate() {
        let near = app.strip.near(row, now);
        mixer::strip_slider(app, p, (t, u), track(sheet, u, row), (fader, near), now);
    }
    let keys = app.strip.near(KEYS, now);
    // One disc glides to the chosen key. The others are plain icons.
    let at = app.strip.glide.at(now);
    let (from, to) = (
        place(sheet, u, at as usize),
        place(sheet, u, (at.ceil() as usize).min(Key::ALL.len() - 1)),
    );
    let half = 22.0 * u;
    let disc = |cx: f32| Rect::new(cx - half, from.y + 2.0 * u, 2.0 * half, 2.0 * half);
    let here = disc(mix(from.center().0, to.center().0, at.fract()));
    if keys > 0.0 {
        let top = t.accent.mix(Color::WHITE, 0.16);
        p.gradient(here, half, top.alpha(keys), t.accent.alpha(keys));
    }
    for (index, key) in Key::ALL.into_iter().enumerate() {
        let slot = place(sheet, u, index);
        let near = keys * (1.0 - (index as f32 - at).abs()).clamp(0.0, 1.0);
        let spot = disc(slot.center().0);
        p.fill(spot, half, t.edge.mix(t.panel, 0.66).alpha(1.0 - near));
        let side = 24.0 * u;
        let icon =
            Rect::new(spot.center().0 - side / 2.0, spot.center().1 - side / 2.0, side, side);
        p.icon(key.icon(quiet), icon, t.ink.mix(t.on_accent, near));
        let line =
            Rect::new(slot.x - 2.0 * u, spot.y + spot.h + 3.0 * u, slot.w + 4.0 * u, 17.0 * u);
        p.quiet_fit(10.6 * u, line, Align::Center, t.muted.mix(t.ink, near), key.label(quiet));
    }
}

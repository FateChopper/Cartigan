//! What another app plays, like music or a video, for the strip of the AYN button. Android tells
//! it to Cartigan together with the notifications. It stays in memory only.

use std::sync::Arc;

use crate::app::{App, Button, Effect};
use crate::art::{Image, Source};
use crate::audio::Sound;
use crate::ayn::Grip;
use crate::geometry::Rect;
use crate::layout::Action;
use crate::paint::{Align, Painter};
use crate::skin_data as data;
use crate::songs;
use crate::theme::{Color, Theme};

/// How high its row is.
pub(crate) const ROW: f32 = 58.0;
/// Pixels of a cover.
const COVER: u32 = 256;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Guest {
    /// The app, and how Android calls it.
    pub app: String,
    pub title: String,
    pub maker: String,
    /// The number of its cover, which is another one for every picture. 0 without one.
    pub cover: u32,
    pub plays: bool,
    /// Whether it can go to the track before and after.
    pub back: bool,
    pub next: bool,
    /// Seconds. A length of 0 is unknown, like for a live stream.
    pub place: f64,
    pub length: f64,
    /// Seconds of the track in one second.
    pub speed: f64,
}

/// What the player wants from the other app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Shows the app.
    Open,
    Back,
    /// Pauses, or goes on.
    Toggle,
    Next,
}

impl Order {
    pub(crate) const ALL: [Self; 4] = [Self::Open, Self::Back, Self::Toggle, Self::Next];
}

/// With the time it was told.
#[derive(Debug, Clone, Default)]
pub(crate) struct Guests {
    now: Option<(Guest, f64)>,
    /// The last one, to show while its row leaves.
    last: Option<Guest>,
    /// Where the last one was.
    left: f64,
}

impl App {
    /// What another app plays now, or nothing.
    pub fn set_guest(&mut self, guest: Option<Guest>, now: f64) {
        let there = guest.is_some();
        let length = guest.as_ref().map_or(0.0, |guest| guest.length);
        let left = self.guest_place(now);
        if let Some((before, _)) = self.guests.now.take() {
            self.guests.left = left;
            self.guests.last = Some(before);
        }
        self.guests.now = guest
            .map(|guest| Guest {
                length: if length.is_finite() { length.max(0.0) } else { 0.0 },
                place: if guest.place.is_finite() { guest.place.max(0.0) } else { 0.0 },
                speed: if guest.speed.is_finite() { guest.speed.max(0.0) } else { 1.0 },
                ..guest
            })
            .map(|guest| (guest, now));
        self.fit_strip(there, now);
    }

    pub(crate) fn guest(&self) -> Option<&Guest> {
        self.guests.now.as_ref().map(|(guest, _)| guest)
    }

    fn shown_guest(&self) -> Option<&Guest> {
        self.guest().or(self.guests.last.as_ref())
    }

    /// Where its track is, in seconds.
    fn guest_place(&self, now: f64) -> f64 {
        let Some((guest, told)) = &self.guests.now else { return self.guests.left };
        let since = if guest.plays { (now - told).max(0.0) * guest.speed } else { 0.0 };
        guest.place + since
    }

    /// When the bar of its track has moved on a little.
    pub(crate) fn guest_wake(&self, now: f64) -> Option<f64> {
        let runs = self.guest().is_some_and(|guest| guest.plays && guest.length > 0.0);
        (runs && self.strip_open()).then_some(now + 0.25)
    }

    /// Whether the other app listens to that.
    pub(crate) fn guest_can(&self, order: Order) -> bool {
        self.guest().is_some_and(|guest| match order {
            Order::Back => guest.back,
            Order::Next => guest.next,
            Order::Open | Order::Toggle => true,
        })
    }

    pub(crate) fn order_guest(&mut self, order: Order, now: f64) {
        if !self.guest_can(order) {
            return self.sound(Sound::Edge);
        }
        let place = self.guest_place(now);
        match order {
            Order::Open => self.close_strip(now),
            Order::Toggle => {
                // It shows at once, and the app tells soon what it really did.
                if let Some((guest, told)) = &mut self.guests.now {
                    (guest.plays, guest.place, *told) = (!guest.plays, place, now);
                }
                self.sound(Sound::Select);
            }
            Order::Back | Order::Next => self.sound(Sound::Move),
        }
        self.effects.push(Effect::Guest(order));
        self.animate(now, 0.3);
    }

    /// The next place in the row that does something.
    pub(crate) fn beside_order(&self, from: usize, button: Button) -> Option<usize> {
        let open = |at: &usize| self.guest_can(Order::ALL[*at]);
        match button {
            Button::Left => (0..from).rev().find(open),
            _ => (from + 1..Order::ALL.len()).find(open),
        }
    }

    fn guest_cover(&mut self) -> Option<(String, Option<Arc<Image>>)> {
        let guest = self.shown_guest()?;
        let name = if guest.title.is_empty() { &guest.app } else { &guest.title };
        let print = Source::Sleeve { track: None, name: name.clone(), maker: guest.maker.clone() };
        let (key, source) = match guest.cover {
            0 => (format!("guest:{}|{name}", guest.maker), print.clone()),
            number => (format!("guest:{number}"), Source::Guest(number)),
        };
        let spare = (source != print).then_some(print);
        let image = self.art.get(&key, || (source, spare, (COVER, COVER)));
        Some((key, image))
    }
}

/// The places in the row, from the left: the track itself and three buttons.
pub(crate) fn places(row: Rect, u: f32) -> [Rect; 4] {
    let key = |at: f32| {
        let side = 36.0 * u;
        Rect::new(row.x + row.w - (3.0 - at) * 40.0 * u - 4.0 * u, row.y + 8.0 * u, side, side)
    };
    let track = Rect { w: row.w - 128.0 * u, ..row };
    [track, key(0.0), key(1.0), key(2.0)]
}

/// The row at the end of the strip. `chosen` is what the buttons of the device use there.
pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    (t, u): (&Theme, f32),
    row: Rect,
    (chosen, shown): (Option<usize>, f32),
    now: f64,
) {
    let Some((key, image)) = app.guest_cover() else { return };
    let (Some(guest), place) = (app.shown_guest(), app.guest_place(now)) else { return };
    p.fill(row, 17.0 * u, t.row.alpha(shown));
    let [track, keys @ ..] = places(row, u);
    if chosen == Some(0) {
        p.stroke(track.inset(1.0 * u), 16.0 * u, 2.4 * u, t.accent.alpha(shown));
    }
    let art = Rect::new(row.x + 7.0 * u, row.y + 7.0 * u, 38.0 * u, 38.0 * u);
    if !p.art(&key, image.as_ref(), art, 9.0 * u, shown) {
        p.fill(art, 9.0 * u, Color::hex(0x7f95a8).alpha(0.35 * shown));
    }
    let left = art.x + art.w + 9.0 * u;
    let line =
        |y: f32, h: f32| Rect::new(left, row.y + y * u, track.x + track.w - left - 4.0 * u, h * u);
    let (title, maker) = match (guest.title.as_str(), guest.maker.as_str()) {
        ("", _) => (guest.app.as_str(), "Plays now"),
        (title, "") => (title, guest.app.as_str()),
        both => both,
    };
    p.text_fit(13.6 * u, line(6.0, 16.0), Align::Left, t.ink.alpha(shown), title);
    p.quiet_fit(11.2 * u, line(22.0, 14.0), Align::Left, t.muted.alpha(shown), maker);
    if guest.length > 0.0 {
        let bar = line(40.0, 3.6);
        let share = (place / guest.length).clamp(0.0, 1.0) as f32;
        p.fill(bar, bar.h / 2.0, t.edge.alpha(0.45 * shown));
        let done = Rect { w: bar.h.max(bar.w * share), ..bar };
        p.fill(done, bar.h / 2.0, t.accent.alpha(shown));
    }
    let plays = guest.plays;
    for (at, rect) in keys.into_iter().enumerate() {
        let order = Order::ALL[at + 1];
        let push = app.push(Action::Strip(Grip::Guest(order)), now);
        let rect = rect.scaled(1.0 - 0.1 * push);
        let on = chosen == Some(at + 1);
        // The one in the middle always stands out a little.
        if on {
            p.gradient(rect, rect.h / 2.0, t.accent.mix(Color::WHITE, 0.16), t.accent);
        } else if order == Order::Toggle {
            p.fill(rect, rect.h / 2.0, t.panel.alpha(shown));
        }
        let ink = if on { t.on_accent } else { t.ink };
        let ink = ink.alpha(if app.guest_can(order) || app.guest().is_none() {
            shown
        } else {
            0.3 * shown
        });
        let icon = rect.scaled(0.5);
        match order {
            Order::Back => p.icon(&data::LINE_PREVIOUS, icon, ink),
            Order::Next => p.icon(&data::LINE_FORWARD, icon, ink),
            _ if plays => songs::pause(p, rect.center(), 0.86 * u, ink),
            _ => p.icon(&data::LINE_PLAY, icon, ink),
        }
    }
}

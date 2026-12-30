//! What shows that the charger went in: light spreads from the plug over both screens, drops rise
//! from it, and a battery fills up to where it is.

use crate::app::{App, Screen, Status, View};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::paint::{Align, Painter};
use crate::skin_data as data;
use crate::theme::{Color, SHADOW, Theme};
use crate::tween::{ease_back, ease_in_out, ease_out, phase};

/// Seconds that all of it takes, and how long another plug has to wait: a loose one can go in and
/// out many times.
const LONG: f64 = 3.1;
const AGAIN: f64 = 6.0;
/// Seconds until the light has crossed both screens.
const SPREADS: f32 = 1.5;
/// Drops that rise from the plug.
const DROPS: usize = 18;

const GREEN: u32 = 0x16ad76;
const MINT: u32 = 0x74f0b6;
/// Text on them.
const ON_GREEN: u32 = 0x04281b;

/// The edge of the device that the charger is at, as the player holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Port {
    /// Where the Thor has it.
    #[default]
    Bottom,
    Right,
    Top,
    Left,
    /// A charger without a cable, behind the middle of the screen.
    Behind,
}

impl Port {
    /// In the order of the constants in Native.java.
    pub const ALL: [Self; 5] = [Self::Bottom, Self::Right, Self::Top, Self::Left, Self::Behind];

    /// Its place on a screen, and the way from there into the screen.
    fn place(self, (w, h): (f32, f32)) -> ((f32, f32), (f32, f32)) {
        match self {
            Self::Bottom => ((w / 2.0, h), (0.0, -1.0)),
            Self::Right => ((w, h / 2.0), (-1.0, 0.0)),
            Self::Top => ((w / 2.0, 0.0), (0.0, 1.0)),
            Self::Left => ((0.0, h / 2.0), (1.0, 0.0)),
            Self::Behind => ((w / 2.0, h / 2.0), (0.0, 0.0)),
        }
    }
}

/// The last time that the charger went in.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Plug {
    since: f64,
    port: Port,
}

impl App {
    /// The battery or the clock moved. `port` is where a charger would be.
    pub fn set_status(&mut self, status: Status, port: Port, now: f64) {
        // Cartigan can also start with the charger in. That is nothing new.
        let known = self.status.battery.is_some();
        let plugged = known && status.charging && !self.status.charging;
        self.meter_status(status);
        self.status_at = Some(now);
        if plugged && self.prefs.charge_show {
            self.plug_in(port, now);
        }
    }

    fn plug_in(&mut self, port: Port, now: f64) {
        if self.absent() || self.plug.is_some_and(|plug| now - plug.since < AGAIN) {
            return;
        }
        self.plug = Some(Plug { since: now, port });
        // A game keeps its own sound, and its dark lower screen.
        if self.view != View::Playing {
            self.wake(now);
            self.sound(Sound::Charge);
        }
        self.animate(now, LONG + 0.05);
    }

    /// Seconds since the charger went in, as long as that shows.
    fn plugged(&self, now: f64) -> Option<(f32, Port)> {
        let plug = self.plug?;
        let since = now - plug.since;
        (0.0..LONG).contains(&since).then_some((since as f32, plug.port))
    }

    /// How much larger the battery at the top of the screen is when the light gets there.
    pub(crate) fn battery_beat(&self, now: f64) -> f32 {
        let Some((t, _)) = self.plugged(now) else { return 0.0 };
        if self.prefs.reduced_motion {
            return 0.0;
        }
        let t = phase(t, 0.62 * SPREADS, 0.62 * SPREADS + 0.5);
        0.22 * (t * std::f32::consts::PI).sin()
    }
}

/// The screen that the light falls on, as if both were one.
struct Field {
    /// The plug on this screen, which can be far below it, and the way into the screens.
    from: (f32, f32),
    into: (f32, f32),
    /// How far the light goes.
    reach: f32,
    /// Pixels per unit.
    c: f32,
    /// The battery belongs on this screen.
    has_plug: bool,
}

pub(crate) fn draw(app: &App, p: &mut Painter, screen: Screen, t: &Theme, now: f64) {
    let Some((time, port)) = app.plugged(now) else { return };
    let (w, h) = p.size;
    let field = if let Some(halves) = app.halves(now) {
        // One window. What stands in front of the scene also stands in front of the light, so the
        // light falls on both.
        let (whole, half) = (halves[0], halves[screen as usize]);
        if screen == Screen::Upper && app.is_row() {
            // The other half is as large as the window, and nothing hides behind it.
            return;
        }
        let ((x, y), into) = port.place((whole.w, whole.h));
        Field {
            from: (x - half.x, y - half.y),
            into,
            reach: whole.w.hypot(whole.h),
            c: whole.w.min(whole.h) / 394.0,
            has_plug: true,
        }
    } else {
        // The one with the port comes first, and the light goes on to the other one.
        let low = if app.prefs.swap_screens { Screen::Upper } else { Screen::Lower };
        let (_, below) = app.size(low);
        let (_, above) = app.size(if low == Screen::Lower { Screen::Upper } else { Screen::Lower });
        let ((x, y), into) = port.place((w, h));
        let on = screen == low;
        Field {
            from: (x, if on { y } else { y + below }),
            into,
            reach: below + above,
            c: w.min(h) / 394.0,
            has_plug: on,
        }
    };
    p.above_figures();
    if !app.prefs.reduced_motion {
        light(p, &field, time);
    }
    if field.has_plug {
        battery(app, p, t, &field, time);
    }
}

/// The light that spreads from the plug, and the drops that rise from it.
fn light(p: &mut Painter, field: &Field, time: f32) {
    let Field { from: (x, y), into, reach, c, has_plug } = *field;
    let ring = |r: f32| Rect::new(x - r, y - r, 2.0 * r, 2.0 * r);
    for (late, much) in [(0.0, 1.0), (0.26, 0.6), (0.52, 0.35)] {
        let t = phase(time, late, late + SPREADS);
        if t <= 0.0 || t >= 1.0 {
            continue;
        }
        let r = reach * (0.35 * t + 0.65 * ease_in_out(t));
        let left = much * (1.0 - t).powf(if has_plug { 0.7 } else { 0.35 }) * phase(t, 0.0, 0.06);
        // Wide and faint, then narrow and bright.
        for (wide, alpha) in [(76.0, 0.07), (40.0, 0.12), (14.0, 0.26), (3.0, 0.8)] {
            let color = Color::hex(if wide > 10.0 { GREEN } else { MINT }).alpha(alpha * left);
            p.stroke(ring(r), r, wide * c, color);
        }
    }
    if !has_plug {
        return;
    }
    let on = phase(time, 0.0, 0.18) * (1.0 - phase(time, 2.2, 2.9));
    let breath = 1.0 + 0.08 * (time * 7.0).sin();
    for (r, alpha) in [(130.0, 0.16), (74.0, 0.3), (30.0, 0.6)] {
        let r = r * c * breath;
        p.soft(
            ring(0.55 * r),
            0.55 * r,
            0.9 * r,
            Color::hex(GREEN).mix(Color::hex(MINT), 0.5).alpha(alpha * on),
        );
    }
    let to = goal(field);
    let side = (-into.1, into.0);
    for index in 0..DROPS {
        let share = index as f32 / DROPS as f32;
        // The same few numbers every time, but without a pattern to see.
        let odd = |n: f32| ((index as f32 * n).sin() * 43.7).fract();
        let start = 0.1 + 1.3 * share;
        let t = phase(time, start, start + 0.75 + 0.25 * odd(7.1).abs());
        if t <= 0.0 || t >= 1.0 {
            continue;
        }
        let along = ease_in_out(t);
        let bend = (t * std::f32::consts::PI).sin() * 62.0 * c * odd(3.7);
        let (dx, dy) = if into == (0.0, 0.0) {
            // Without a cable they come from all around.
            let turn = share * 5.0 * std::f32::consts::TAU;
            let far = 150.0 * c * (1.0 - along);
            (far * turn.cos(), far * turn.sin())
        } else {
            ((to.0 - x) * along + side.0 * bend, (to.1 - y) * along + side.1 * bend)
        };
        let r = (4.2 + 4.6 * odd(5.3).abs()) * c * (1.0 - 0.4 * t);
        let seen = phase(t, 0.0, 0.12) * (1.0 - phase(t, 0.82, 1.0));
        let drop = Rect::new(x + dx - r, y + dy - r, 2.0 * r, 2.0 * r);
        p.soft(drop, r, 5.0 * c, Color::hex(GREEN).alpha(0.45 * seen));
        p.gradient(
            drop,
            r,
            Color::hex(MINT).mix(Color::WHITE, 0.5).alpha(seen),
            Color::hex(GREEN).alpha(seen),
        );
    }
}

/// Where the battery is.
fn goal(field: &Field) -> (f32, f32) {
    let far = 148.0 * field.c;
    (field.from.0 + field.into.0 * far, field.from.1 + field.into.1 * far)
}

fn battery(app: &App, p: &mut Painter, t: &Theme, field: &Field, time: f32) {
    let Some(level) = app.status.battery else { return };
    let level = f32::from(level.min(100));
    let (come, go) = (phase(time, 0.2, 0.55), phase(time, 2.7, 3.05));
    let seen = come.min(1.0 - go);
    if seen <= 0.0 {
        return;
    }
    // It comes a little too far, and settles.
    let still = app.prefs.reduced_motion;
    let size = if still { 1.0 } else { ease_back(come) * (1.0 - 0.14 * ease_out(go)) };
    let c = field.c * size;
    let (x, y) = goal(field);
    let y = y + if still { 0.0 } else { 12.0 * field.c * ease_out(go) };
    let alpha = phase(seen, 0.0, 0.7);
    let body = Rect::new(x - 84.0 * c, y - 42.0 * c, 160.0 * c, 84.0 * c);
    let knob = Rect::new(body.x + body.w + 3.0 * c, y - 13.0 * c, 9.0 * c, 26.0 * c);
    let shell = t.panel.alpha(alpha);
    p.soft(body.offset(0.0, 5.0 * c), 26.0 * c, 18.0 * c, SHADOW.alpha(0.34 * alpha));
    p.fill(knob, 4.5 * c, shell);
    p.fill(body, 26.0 * c, shell);
    let well = body.inset(7.0 * c);
    p.fill(well, 19.0 * c, t.row.mix(t.edge, 0.35).alpha(alpha));
    // It fills up to where it is.
    let full = if still { 1.0 } else { ease_in_out(phase(time, 0.5, 1.7)) };
    let shown = level * full;
    let wide = (well.w * shown / 100.0).max(well.h * 0.5 * full);
    if wide > 0.0 {
        let before = p.clip(Rect::new(well.x, well.y, wide, well.h));
        let (top, low) = (Color::hex(GREEN).mix(Color::hex(MINT), 0.55), Color::hex(GREEN));
        p.gradient(well, 19.0 * c, top.alpha(alpha), low.alpha(alpha));
        if !still {
            // A shine that runs through it while it fills.
            let at = well.x + well.w * (1.4 * phase(time, 0.9, 2.2) - 0.2);
            let shine = Rect::new(at - 12.0 * c, well.y - 8.0 * c, 24.0 * c, well.h + 16.0 * c);
            p.soft(shine, 12.0 * c, 13.0 * c, Color::WHITE.alpha(0.5 * alpha));
        }
        p.unclip(before);
    }
    let number = format!("{}%", shown.round());
    let px = 34.0 * c;
    let bolt = 26.0 * c;
    let long = bolt + 3.0 * c + p.fonts.width(px.round(), &number);
    let left = x - 4.0 * c - long / 2.0;
    let sign = Rect::new(left, y - bolt / 2.0, bolt, bolt);
    let line = Rect::new(left + bolt + 3.0 * c, y - 22.0 * c, long, 44.0 * c);
    // Dark where the battery is full, and like other text on the rest.
    let rest = Rect::new(well.x + wide, well.y, well.w - wide, well.h);
    for (part, ink) in [(Rect { w: wide, ..well }, Color::hex(ON_GREEN)), (rest, t.ink)] {
        let before = p.clip(part);
        p.icon(&data::LINE_BOLT, sign, ink.alpha(alpha));
        p.text_fit(px, line, Align::Left, ink.alpha(alpha), &number);
        p.unclip(before);
    }
    let words = if level >= 100.0 { "Full" } else { "Charging" };
    let px = 14.0 * c;
    let long = p.fonts.width(px.round(), words) + 26.0 * c;
    // Beside a plug on the left or right there is as much room below it as anywhere.
    let below = Rect::new(x - long / 2.0, y + 52.0 * c, long, 28.0 * c);
    p.soft(below.offset(0.0, 2.0 * c), 14.0 * c, 8.0 * c, SHADOW.alpha(0.24 * alpha));
    p.fill(below, 14.0 * c, shell);
    p.text_fit(px, below, Align::Center, t.ink.alpha(alpha), words);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plug_is_on_its_edge_and_points_into_the_screen() {
        let size = (400.0, 300.0);
        for port in Port::ALL {
            let ((x, y), (dx, dy)) = port.place(size);
            let (x, y) = (x + 10.0 * dx, y + 10.0 * dy);
            assert!(x > 0.0 && x < size.0 && y > 0.0 && y < size.1, "{port:?}");
        }
        assert_eq!(Port::default().place(size).0, (200.0, 300.0));
    }
}

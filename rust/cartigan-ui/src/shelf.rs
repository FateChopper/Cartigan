//! The glass shelf that badges and a paused game stand on.

use crate::geometry::Rect;
use crate::paint::{Align, Painter};
use crate::theme::{Color, Theme, ThemeName};

/// How far something still has to fall onto its shelf, how hard it touches down, and how much of it
/// shows.
pub(crate) fn landed(t: f32) -> (f32, f32, f32) {
    let t = t.clamp(0.0, 1.0);
    let fall = if t < 0.62 { 1.0 - (t / 0.62).powi(2) } else { 0.0 };
    let hit = if t > 0.62 { ((t - 0.62) / 0.38 * std::f32::consts::PI).sin() } else { 0.0 };
    (fall, hit, (4.0 * t).min(1.0))
}

/// A shelf of frosted glass that goes on past both sides of the screen. `at` is where things stand.
pub(crate) fn plank(
    p: &mut Painter,
    (t, c): (&Theme, f32),
    left: f32,
    (at, tall): (f32, f32),
    glow: Option<(f32, Color, f32)>,
) {
    let w = p.size.0 - left;
    if p.is_paper() {
        // A strip that is folded once: its top, and its front edge.
        let shade = p.shade(0.34);
        p.soft(Rect::new(left, at + 0.6 * tall, w + 20.0 * c, tall), 0.0, 5.0 * c, shade);
        let front = Rect::new(left - 20.0 * c, at + 3.0 * c, w + 40.0 * c, tall);
        let top = Rect { y: at - 7.0 * c, h: 10.0 * c + 1.0, ..front };
        p.fill(top, 0.0, t.edge.mix(t.panel, 0.55));
        p.plate(front, 2.0 * c, 1.0, t.edge.mix(t.panel, 0.2));
        if let Some((x, shade, much)) = glow {
            let mark = Rect::new(x - 34.0 * c, front.y + 0.3 * tall, 68.0 * c, 0.34 * tall);
            p.fill(mark, 1.5 * c, shade.alpha(much));
        }
        return;
    }
    let light = t.name == ThemeName::Light;
    let dark = if light { Color::hex(0x0b3f58).alpha(0.2) } else { Color::BLACK.alpha(0.5) };
    p.soft(Rect::new(left, at + 0.6 * tall, w + 20.0 * c, tall), 0.0, 10.0 * c, dark);
    // Its top, seen a little from above.
    let top = Rect::new(left, at - 7.0 * c, w, 10.0 * c);
    let (back, front) = if light {
        (Color::WHITE.alpha(0.5), Color::WHITE.alpha(0.92))
    } else {
        (Color::WHITE.alpha(0.07), Color::WHITE.alpha(0.2))
    };
    p.gradient(top, 0.0, back, front);
    // Its front edge, with light along the top.
    let edge = Rect::new(left, at + 3.0 * c, w, tall);
    let (high, low) = if light {
        (Color::hex(0xf4fbff).alpha(0.94), Color::hex(0xc9e2ee).alpha(0.9))
    } else {
        (t.panel.mix(Color::WHITE, 0.13).alpha(0.94), t.panel.mix(Color::BLACK, 0.18).alpha(0.94))
    };
    p.gradient(edge, 0.0, high, low);
    let shine = Color::WHITE.alpha(if light { 1.0 } else { 0.32 });
    p.fill(Rect { h: 1.2 * c, ..edge }, 0.0, shine);
    // The chosen folder lights up the glass below it.
    if let Some((x, shade, much)) = glow {
        let pool = Rect::new(x - 40.0 * c, at - 2.0 * c, 80.0 * c, 4.0 * c);
        p.soft(pool, 2.0 * c, 12.0 * c, shade.alpha(0.85 * much));
        let line = Rect::new(x - 46.0 * c, edge.y, 92.0 * c, 1.8 * c);
        p.soft(line, 0.9 * c, 3.0 * c, shade.mix(Color::WHITE, 0.4).alpha(much));
    }
}

/// Where something touches its shelf.
pub(crate) fn shadow(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    foot: (f32, f32),
    wide: f32,
    (near, shown): (f32, f32),
) {
    let dark = if t.name == ThemeName::Light {
        Color::hex(0x0b3f58).alpha(0.36 * shown)
    } else {
        Color::BLACK.alpha(0.6 * shown)
    };
    let under = Rect::new(foot.0 - 0.46 * wide, foot.1 - 0.03 * wide, 0.92 * wide, 0.06 * wide);
    p.soft(under, under.h / 2.0, (3.0 + 5.0 * near).max(1.0) * c, dark);
}

/// The name of what is chosen, at the edge of its shelf.
pub(crate) fn tag(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    at: (f32, f32),
    room: Rect,
    name: &str,
    shown: f32,
) {
    let shown = shown.clamp(0.0, 1.0);
    let px = 12.2 * c;
    let long = p.fonts.width(px.round(), name).min(210.0 * c);
    let (wide, high) = (long + 18.0 * c, 17.0 * c);
    let x = (at.0 - wide / 2.0).clamp(room.x + 6.0 * c, room.x + room.w - wide - 6.0 * c);
    let plate = Rect::new(x, at.1 - high / 2.0, wide, high);
    p.soft(plate.offset(0.0, 1.5 * c), high / 2.0, 4.0 * c, Color::BLACK.alpha(0.24 * shown));
    p.fill(plate.inset(-1.5 * c), high / 2.0 + 1.5 * c, t.rim().alpha(shown));
    p.fill(plate.inset(-c), high / 2.0 + c, t.cursor.alpha(shown));
    p.fill(plate, high / 2.0, t.chosen().alpha(shown));
    let line = Rect::new(x + 9.0 * c, plate.y, long + c, high);
    p.text_fit(px, line, Align::Center, t.ink.alpha(shown), name);
}

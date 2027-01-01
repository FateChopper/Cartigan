//! Themes that are made like a console: not only their colors and shapes, but also where things are
//! on the lower screen. The drawings, names and sounds are Cartigan's own.
//!
//! A [`Plan`] says where everything is. The pages ask [`crate::layout`] as ever, which asks here
//! first, so drawing and touch agree without knowing.

use super::*;
use crate::app::{App, Panel, Screen};
use crate::geometry::Rect;
use crate::home::emblem;
use crate::hub;
use crate::layout::{self, Action};
use crate::paint::{Align, Painter};
use crate::quick;
use crate::regrid::Stand;
use crate::skin::Skin;
use crate::stage::{self, Cart, Piece};
use crate::text::Weight;
use crate::theme::{Color, Theme};
use crate::tween::mix;

// How it is drawn ---------------------------------------------------------------------------------

/// What is on a folder: its sign, how large that is compared to others, its color, and its games.
pub(super) struct Look {
    icon: &'static Skin,
    size: f32,
    color: Color,
    /// The first few games that stick out of it, and how many of them there are.
    inside: [Cart; 3],
    few: usize,
    count: Option<usize>,
    /// Which folder it is, so its scene stays the same from frame to frame.
    index: usize,
}

pub(super) fn look(app: &App, index: usize) -> Look {
    let color = app.folder_color(index);
    if index == quick::LAST {
        let mut inside = [Cart::Game(0); 3];
        let few = usize::from(app.quick_game().is_some());
        if let Some(game) = app.quick_game() {
            inside[0] = Cart::Game(game);
        }
        return Look { icon: quick::sign(), size: 0.8, color, inside, few, count: None, index };
    }
    let (icon, size) = emblem(&app.filters[index]);
    let mut inside = [Cart::Game(0); 3];
    let mut few = 0;
    for cart in app.folder_cart_iter(index).take(3) {
        inside[few] = cart;
        few += 1;
    }
    let count = app.closed.get(index).map(|folder| folder.count);
    Look { icon, size, color, inside, few, count, index }
}

/// A sign in the middle of a place.
pub(super) fn sign(p: &mut Painter, icon: &Skin, (x, y): (f32, f32), side: f32, color: Color) {
    p.icon(icon, Rect::new(x - side / 2.0, y - side / 2.0, side, side), color);
}

/// The first page.
pub(crate) fn page(app: &mut App, p: &mut Painter, t: &Theme, c: f32, plan: Plan, now: f64) {
    p.foreground();
    match plan {
        Plan::Crossbar => cross(app, p, t, c, now),
        Plan::Blades => blades(app, p, t, c, now),
        _ => cells(app, p, t, c, plan, now),
    }
}

/// Folders in cells, in one row or leaf by leaf.
pub(super) fn cells(app: &mut App, p: &mut Painter, t: &Theme, c: f32, plan: Plan, now: f64) {
    let page = layout::home(app);
    let scroll = app.rail.at(now);
    let chosen = app.home_place();
    let focused = app.dock.is_none();
    let clip = layout::tray(app);
    let before = p.clip(Rect { y: clip.y - 3.0 * c, h: clip.h + 6.0 * c, ..clip });
    let count = app.home_count();
    let mut last = None;
    for Stand { index: place, cell, shows, .. } in app.on_grid(&page, (count, chosen), scroll, now)
    {
        let folder = app.home_folder(place);
        let index = folder.unwrap_or(quick::LAST);
        let near = if place == chosen && focused { app.lift.at(now) } else { 0.0 };
        let push = app.push(folder.map_or(Action::BackIn, Action::Folder), now);
        let own = (index, cell, near, push, shows);
        if place == chosen {
            // It lies over its neighbors.
            last = Some(own);
        } else {
            cell_of(app, p, t, c, plan, own, now);
        }
    }
    if let Some(own) = last {
        cell_of(app, p, t, c, plan, own, now);
    }
    p.unclip(before);
    let leaves = page.rows(count);
    if page.has_leaves() && leaves > 1 {
        dots(p, t, c, plan, clip, (leaves, scroll));
    }
}

/// Which leaf shows.
pub(super) fn dots(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    plan: Plan,
    tray: Rect,
    (leaves, scroll): (usize, f32),
) {
    if plan == Plan::Channel {
        // An arrow at each side that has more.
        let y = tray.center().1;
        for (x, way, there) in
            [(9.5 * c, -1.0, scroll > 0.4), (tray.w - 9.5 * c, 1.0, scroll < leaves as f32 - 1.4)]
        {
            let color = t.cursor.alpha(if there { 1.0 } else { 0.0 });
            for up in [-1.0, 1.0] {
                let (from, to) = ((x - 3.0 * way * c, y + 9.0 * up * c), (x + 3.0 * way * c, y));
                p.dash(from, to, 3.4 * c, [color; 2]);
            }
        }
        return;
    }
    for leaf in 0..leaves {
        let near = 1.0 - (leaf as f32 - scroll).abs().min(1.0);
        let along = (leaf as f32 - (leaves as f32 - 1.0) / 2.0) * 13.0 * c;
        let (x, y) = if plan == Plan::Drops {
            (8.0 * c, tray.center().1 + along)
        } else {
            (tray.center().0 + along, tray.y + tray.h - 1.0 * c)
        };
        let half = mix(2.4, 4.0, near) * c;
        let color = t.muted.alpha(0.5).mix(t.cursor, near);
        p.ellipse(Rect::new(x - half, y - half, 2.0 * half, 2.0 * half), color);
    }
}

pub(super) type Own = (usize, Rect, f32, f32, f32);

pub(super) fn cell_of(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    plan: Plan,
    (index, cell, near, push, shown): Own,
    now: f64,
) {
    let look = look(app, index);
    let grow = (1.0 + 0.035 * near) * (1.0 - 0.05 * push);
    // The light of what is chosen breathes.
    let calm = app.prefs.reduced_motion || !app.prefs.waves;
    let beat = if calm { 1.0 } else { 0.86 + 0.14 * (now * 3.6).sin() as f32 };
    match plan {
        Plan::Channel => channel(
            app,
            p,
            t,
            c,
            cell.inset(4.0 * c).scaled(grow),
            &look,
            index,
            (near * beat, shown),
        ),
        Plan::Rails => {
            square(app, p, t, c, cell.inset(6.0 * c), &look, (near * beat, push, shown));
            if near > 0.0 {
                let name = app.folder_title(index);
                let px = 15.0 * c;
                let long = p.fonts.width(px.round(), &name).min(230.0 * c);
                let x = cell
                    .center()
                    .0
                    .max(long / 2.0 + 14.0 * c)
                    .min((p.size.0 - long / 2.0 - 14.0 * c).max(long / 2.0 + 14.0 * c));
                let line =
                    Rect::new(x - long / 2.0 - c, cell.y - 21.0 * c, long + 2.0 * c, 20.0 * c);
                p.text_fit(px, line, Align::Center, t.accent.alpha(near * shown), &name);
            }
        }
        Plan::Square => {
            let name = app.folder_title(index);
            tile(p, t, c, cell, &look, &name, (near * beat, grow, shown));
        }
        _ => {
            let name = app.folder_title(index);
            drop(p, t, c, cell, &look, &name, (near * beat, grow, shown));
        }
    }
}

/// A channel: a small stage with games on it, and its name along the lower edge.
#[allow(clippy::too_many_arguments)]
pub(super) fn channel(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    rect: Rect,
    look: &Look,
    index: usize,
    (near, shown): (f32, f32),
) {
    let round = 9.0 * c;
    if near > 0.0 {
        p.soft(rect.inset(-2.0 * c), round, 9.0 * c, t.cursor.alpha(0.55 * near * shown));
    }
    p.soft(rect.offset(0.0, 1.4 * c), round, 3.0 * c, Color::hex(0x24404e).alpha(0.3 * shown));
    let stage = look.color.mix(Color::WHITE, 0.45);
    p.gradient(rect, round, look.color.mix(Color::WHITE, 0.82).alpha(shown), stage.alpha(shown));
    // A scene of its own: a sun or a moon, and two hills in the color of the folder.
    let low = 18.0 * c;
    let before = p.clip(rect.inset(1.0 * c));
    let moon = look.index % 2 == 1;
    let sx = rect.x + (if moon { 0.24 } else { 0.76 }) * rect.w;
    let sy = rect.y + 0.2 * rect.h;
    let sr = 0.085 * rect.h;
    let glow = if moon { Color::WHITE } else { Color::hex(0xfff1c2) };
    p.soft(
        Rect::new(sx - 1.9 * sr, sy - 1.9 * sr, 3.8 * sr, 3.8 * sr),
        1.9 * sr,
        5.0 * c,
        glow.alpha(0.45 * shown),
    );
    p.ellipse(Rect::new(sx - sr, sy - sr, 2.0 * sr, 2.0 * sr), glow.alpha(0.9 * shown));
    let far = look.color.mix(Color::WHITE, 0.3);
    let near_hill = look.color.mix(Color::WHITE, 0.12);
    let hill = |p: &mut Painter, cx: f32, top: f32, wide: f32, color: Color| {
        p.ellipse(Rect::new(cx - wide, top, 2.0 * wide, 1.2 * wide), color.alpha(shown));
    };
    hill(p, rect.x + 0.28 * rect.w, rect.y + 0.5 * rect.h, 0.42 * rect.w, far);
    hill(p, rect.x + 0.8 * rect.w, rect.y + 0.54 * rect.h, 0.38 * rect.w, near_hill);
    p.unclip(before);
    // A floor, on which they stand.
    let floor = Rect::new(rect.x, rect.y + 0.56 * rect.h, rect.w, 0.44 * rect.h);
    p.gradient(
        floor.inset(0.8 * c),
        0.0,
        Color::WHITE.alpha(0.0),
        Color::WHITE.alpha(0.55 * shown),
    );
    let side = (rect.h - low - 7.0 * c).min(0.56 * rect.w);
    let y = rect.y + 4.0 * c + side / 2.0;
    let count = look.few;
    for (place, cart) in look.inside[..look.few].iter().enumerate().rev() {
        let away = place as f32 - (count as f32 - 1.0) / 2.0;
        let x = rect.center().0 + (away * 0.2 + 0.05) * rect.w;
        stage::flat(
            app,
            p,
            *cart,
            (x, y),
            if count > 1 { 0.84 } else { 0.92 } * side,
            0.07 * away,
            shown,
        );
    }
    // Its sign, on a round white badge at the corner.
    let half = 10.5 * c;
    let badge = Rect::new(rect.x + 4.0 * c, rect.y + 4.0 * c, 2.0 * half, 2.0 * half);
    p.soft(badge.offset(0.0, 0.8 * c), half, 2.0 * c, Color::BLACK.alpha(0.22 * shown));
    p.ellipse(badge, Color::WHITE.alpha(shown));
    let ink = look.color.mix(Color::BLACK, 0.2).alpha(shown);
    sign(p, look.icon, badge.center(), 13.5 * look.size * c, ink);
    let line = Rect::new(rect.x, rect.y + rect.h - low, rect.w, low);
    let inside = line.inset(1.2 * c);
    p.fill(inside, 6.0 * c, Color::WHITE.alpha(0.93 * shown));
    let words = Rect::new(line.x + 6.0 * c, line.y, line.w - 12.0 * c, line.h);
    p.text_fit(10.6 * c, words, Align::Center, t.ink.alpha(shown), &app.folder_title(index));
    p.stroke(rect, round, 1.5 * c, t.edge.alpha(shown));
    if near > 0.0 {
        p.stroke(rect.inset(-2.2 * c), round + 2.2 * c, 3.0 * c, t.cursor.alpha(near * shown));
    }
}

/// A large square in one color, with its games fanned out on it.
pub(super) fn square(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    rect: Rect,
    look: &Look,
    (near, push, shown): (f32, f32, f32),
) {
    let rect = rect.scaled(1.0 - 0.03 * push);
    p.soft(rect.offset(0.0, 1.6 * c), 0.0, 4.0 * c, Color::BLACK.alpha(0.35 * shown));
    let deep = look.color.mix(Color::BLACK, 0.16);
    p.gradient(rect, 0.0, look.color.mix(Color::WHITE, 0.1).alpha(shown), deep.alpha(shown));
    let count = look.few;
    let side = if count < 2 { 0.62 } else { 0.5 } * rect.w;
    for (place, cart) in look.inside[..look.few].iter().enumerate().rev() {
        let away = place as f32 - (count as f32 - 1.0) / 2.0;
        let at = (
            rect.center().0 + away * 0.25 * rect.w,
            rect.center().1 - 0.05 * rect.h + away.abs() * 0.03 * rect.h,
        );
        stage::flat(app, p, *cart, at, side, 0.13 * away, shown);
    }
    let half = 14.0 * c;
    let (x, y) = (rect.x + half + 7.0 * c, rect.y + rect.h - half - 7.0 * c);
    p.ellipse(Rect::new(x - half, y - half, 2.0 * half, 2.0 * half), Color::WHITE.alpha(shown));
    sign(p, look.icon, (x, y), 18.0 * look.size * c, deep.alpha(shown));
    if let Some(count) = look.count {
        let place = Rect::new(rect.x + rect.w - 48.0 * c, y - 9.0 * c, 40.0 * c, 18.0 * c);
        let mut digits = [0u8; 20];
        let mut n = count;
        let mut d = digits.len();
        loop {
            d -= 1;
            digits[d] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        let text = std::str::from_utf8(&digits[d..]).unwrap_or("");
        p.text_fit(13.0 * c, place, Align::Right, Color::WHITE.alpha(shown), text);
    }
    if near > 0.0 {
        // Two lines: one of the page, and one of light.
        p.stroke(rect.inset(-2.4 * c), 0.0, 2.6 * c, t.panel.alpha(near.min(1.0) * shown));
        p.stroke(rect.inset(-5.4 * c), 5.0 * c, 3.4 * c, t.cursor.alpha(near * shown));
    }
}

/// A small white tile with a colored sign. Only the chosen one says its name, in a bubble.
pub(super) fn tile(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    cell: Rect,
    look: &Look,
    name: &str,
    (near, grow, shown): (f32, f32, f32),
) {
    let side = (cell.w - 10.0 * c).min(cell.h - 14.0 * c) * grow;
    let (x, y) = (cell.center().0, cell.center().1 + 3.0 * c);
    let rect = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
    let round = 24.0 * c;
    p.soft(rect.offset(0.0, 2.0 * c), round, 4.0 * c, Color::hex(0x2a5d74).alpha(0.3 * shown));
    let low = Color::WHITE.mix(look.color, 0.14);
    p.gradient(rect, round, Color::WHITE.alpha(shown), low.alpha(shown));
    // A small scene behind the sign: a sky in its color, a sun, and a hill.
    // Inset far enough that the square clip stays inside the rounded corners.
    let before = p.clip(rect.inset(round * 0.3));
    let sky = look.color.mix(Color::WHITE, 0.62);
    p.gradient(
        Rect::new(rect.x, rect.y, side, 0.62 * side),
        0.0,
        sky.alpha(0.9 * shown),
        sky.alpha(0.0),
    );
    let sr = 0.07 * side;
    let (sx, sy) = (rect.x + 0.76 * side, rect.y + 0.2 * side);
    p.ellipse(Rect::new(sx - sr, sy - sr, 2.0 * sr, 2.0 * sr), Color::WHITE.alpha(0.85 * shown));
    let hill = look.color.mix(Color::WHITE, 0.38);
    p.ellipse(
        Rect::new(rect.x - 0.2 * side, rect.y + 0.5 * side, 0.9 * side, 0.5 * side),
        hill.alpha(0.8 * shown),
    );
    p.ellipse(
        Rect::new(rect.x + 0.45 * side, rect.y + 0.55 * side, 0.8 * side, 0.45 * side),
        look.color.mix(Color::WHITE, 0.5).alpha(0.8 * shown),
    );
    p.unclip(before);
    let ink = look.color.mix(Color::BLACK, 0.08);
    sign(p, look.icon, (x, y - 2.0 * c), 0.55 * side * look.size, ink.alpha(shown));
    let bar = Rect::new(x - 0.28 * side, rect.y + 0.84 * side, 0.56 * side, 3.0 * c);
    p.fill(bar, 3.0 * c, look.color.alpha(0.75 * shown));
    if near <= 0.0 {
        return;
    }
    p.stroke(rect.inset(-3.4 * c), round + 6.0 * c, 3.2 * c, t.cursor.alpha(near * shown));
    let px = 12.6 * c;
    let long = p.fonts.width(px.round(), name).min(190.0 * c) + 22.0 * c;
    let left = (x - long / 2.0).max(6.0 * c).min((p.size.0 - long - 6.0 * c).max(6.0 * c));
    let bubble = Rect::new(left, rect.y - 17.0 * c, long, 22.0 * c);
    p.soft(bubble.offset(0.0, 1.5 * c), 22.0 * c, 4.0 * c, Color::BLACK.alpha(0.28 * shown));
    p.fill(bubble, 22.0 * c, t.accent.alpha(near.min(1.0) * shown));
    p.text_fit(px, bubble, Align::Center, t.on_accent.alpha(near.min(1.0) * shown), name);
}

/// A round drop with its name below it.
pub(super) fn drop(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    cell: Rect,
    look: &Look,
    name: &str,
    (near, grow, shown): (f32, f32, f32),
) {
    let whole = (cell.h - 18.0 * c).min(cell.w - 8.0 * c);
    let side = whole * grow;
    let (x, y) = (cell.center().0, cell.y + whole / 2.0 + 1.0 * c);
    let rect = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
    p.soft(rect.offset(0.0, 2.4 * c), side / 2.0, 6.0 * c, Color::hex(0x03203f).alpha(0.5 * shown));
    if near > 0.0 {
        let far = rect.inset(-4.0 * c);
        p.soft(far, far.h / 2.0, 11.0 * c, t.cursor.alpha(0.55 * near * shown));
        p.ellipse(far, t.cursor.alpha(near * shown));
        p.ellipse(rect.inset(-1.6 * c), t.back.alpha(near.min(1.0) * shown));
    }
    p.ball(rect, 1.0, look.color.alpha(shown));
    let half = 0.5 * side * look.size;
    sign(p, look.icon, (x, y + 1.2 * c), half, Color::BLACK.alpha(0.25 * shown));
    sign(p, look.icon, (x, y), half, Color::WHITE.alpha(shown));
    let line = Rect::new(cell.x + 1.0 * c, cell.y + cell.h - 15.5 * c, cell.w - 2.0 * c, 14.0 * c);
    p.text_fit(10.8 * c, line, Align::Center, t.ink.alpha(shown), name);
}

/// The folders of a plan that turns, with that of the last game before the first one.
pub(super) fn turning(app: &App) -> impl Iterator<Item = (f32, usize)> + '_ {
    let last = app.quick_game().map(|_| (-1.0, quick::LAST));
    last.into_iter().chain((0..app.filters.len()).map(|index| (index as f32, index)))
}

/// A line about the last game, or the games of a folder, in rows.
pub(super) fn rows(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    if app.is_quick() {
        let shown = app.arrival(0.0, now).1;
        let line = layout::taste(app, 0, 1);
        return quick::below(app, p, t, c, (line.x + 90.0 * c, line.y + 4.0 * c), shown);
    }
    let apps = app.holds_apps();
    for place in 0..app.tasted() {
        let (shift, shown) = app.arrival(place as f32 * 0.6, now);
        let row = layout::taste(app, place, 0).offset(0.0, 18.0 * shift * c);
        let (cart, own) = if apps {
            let Some(own) = app.apps_shown().get(place).copied() else { break };
            (Cart::App(own), own)
        } else {
            let Some(own) = app.shown.get(place).copied() else { break };
            (Cart::Game(own), own)
        };
        let push = app.push(if apps { Action::App(place) } else { Action::Game(place) }, now);
        let side = 29.0 * c * (1.0 - 0.08 * push);
        stage::flat(app, p, cart, (row.x + 19.0 * c, row.center().1), side, 0.0, shown);
        if app.scheme() == Some(Plan::Crossbar) {
            // A thin line under each row, and a soft band of light on the chosen one.
            let at = if apps { app.app_selected } else { app.selected };
            let chosen = app.dock.is_none() && place == at;
            let under =
                Rect::new(row.x + 40.0 * c, row.y + row.h - 0.6 * c, row.w - 44.0 * c, 0.6 * c);
            p.fill(under, 0.0, t.ink.alpha(0.14 * shown));
            if chosen {
                let band =
                    Rect::new(row.x + 2.0 * c, row.y + 1.0 * c, row.w - 6.0 * c, row.h - 2.0 * c);
                p.gradient(
                    band,
                    4.0 * c,
                    t.cursor.alpha(0.16 * shown),
                    t.cursor.alpha(0.02 * shown),
                );
                p.fill(
                    Rect::new(row.x, row.y + 5.0 * c, 2.0 * c, row.h - 10.0 * c),
                    c,
                    t.cursor.alpha(shown),
                );
            }
        }
        let (name, about) = if apps {
            (app.apps[own].label.as_str(), "")
        } else {
            (app.names[own].as_str(), app.games[own].system.as_str())
        };
        let left = row.x + 42.0 * c;
        let line = Rect::new(left, row.y + 3.0 * c, row.x + row.w - left, 16.0 * c);
        let line = if about.is_empty() { line.offset(0.0, 5.5 * c) } else { line };
        p.text_fit(13.2 * c, line, Align::Left, t.ink.alpha(shown), name);
        let below = Rect { h: 12.0 * c, ..line.offset(0.0, 15.0 * c) };
        p.quiet_fit(9.6 * c, below, Align::Left, t.muted.alpha(shown), about);
    }
}

/// The name of the chosen folder, and how much is in it.
pub(super) fn chosen<'a>(
    app: &'a App,
    buf: &'a mut [u8; 32],
) -> (std::borrow::Cow<'a, str>, &'a str) {
    if app.is_quick() {
        return (app.folder_title(quick::LAST), "");
    }
    (app.folder_title(app.filter), app.folder_about(app.filter, buf))
}

/// On the upper screen the piece of a cross stands on the right, with its name beside it. A game is
/// in the middle again, between its pictures.
pub(crate) fn steps_aside(app: &mut App, p: &mut Painter, now: f64) {
    let own = matches!(app.scheme(), Some(Plan::Crossbar | Plan::Square));
    let rests = is_closed(app) && app.panel == Panel::Closed && !app.is_alone();
    let to = f32::from(u8::from(own && rests && matches!(app.piece, Piece::Folder(_))));
    if app.apart.target() != to {
        let time = app.seconds(0.42);
        app.apart.go(now, to, time);
        app.animate_screen(Screen::Upper, now, time);
    }
    let much = app.apart.at(now);
    if app.scheme() != Some(Plan::Crossbar) || much <= 0.0 {
        return;
    }
    p.stage.x += 0.2 * p.size.0 * much;
    p.caption = if much > 0.5 { (true, 2.0 * much - 1.0) } else { (false, 1.0 - 2.0 * much) };
}

/// Where the others stand around the chosen folder on a square: how far to the side and up, in
/// heights of the screen, and how large they are.
pub(super) const CROWD: [(f32, f32, f32); 8] = [
    (-0.47, 0.545, 0.082),
    (0.47, 0.545, 0.082),
    (-0.66, 0.62, 0.104),
    (0.66, 0.62, 0.104),
    (-0.505, 0.745, 0.128),
    (0.505, 0.745, 0.128),
    (-0.745, 0.80, 0.142),
    (0.745, 0.80, 0.142),
];

/// The other folders, as small tiles on the round floor.
pub(crate) fn crowd(app: &App, p: &mut Painter, u: f32, now: f64) {
    let much = app.apart.at(now);
    let Piece::Folder(chosen) = app.piece else { return };
    if app.scheme() != Some(Plan::Square) || much <= 0.0 {
        return;
    }
    let (w, h) = p.size;
    let calm = app.prefs.reduced_motion || !app.prefs.waves;
    let count = app.filters.len();
    // Everyone keeps their place, whichever is chosen.
    let others = (0..count).filter(|index| *index != 0).take(CROWD.len());
    for (index, (x, y, side)) in others.zip(CROWD) {
        // A slow bob, and a small sway, each on its own beat.
        let beat = now * 1.7 + 1.9 * index as f64;
        let hop = if calm { 0.0 } else { (0.5 + 0.5 * beat.sin()) as f32 };
        let sway = if calm { 0.0 } else { (0.012 * h) * (beat * 0.5).cos() as f32 };
        let shown = much * if index == chosen { 0.35 } else { 1.0 };
        let side = side * h * (0.6 + 0.4 * much);
        let (x, foot) = (w / 2.0 + x * h + sway, y * h);
        let shade = Rect::new(x - 0.42 * side, foot - 0.05 * side, 0.84 * side, 0.12 * side);
        p.soft(shade, shade.h, 5.0 * u, Color::hex(0x2a5d74).alpha((0.42 - 0.2 * hop) * shown));
        let rect = Rect::new(x - side / 2.0, foot - side - 0.09 * h * 0.35 * hop, side, side);
        let look = look(app, index);
        let round = 0.5 * side;
        let low = Color::WHITE.mix(look.color, 0.16);
        p.gradient(rect, round, Color::WHITE.alpha(shown), low.alpha(shown));
        p.stroke(rect, round, 1.2 * u, look.color.mix(Color::WHITE, 0.5).alpha(shown));
        let ink = look.color.mix(Color::BLACK, 0.08).alpha(shown);
        sign(p, look.icon, rect.center(), 0.58 * side * look.size, ink);
    }
}

/// Signs in a row, and the games of the chosen folder below its sign.
pub(super) fn cross(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::home(app);
    let scroll = app.rail.at(now);
    let focused = app.dock.is_none();
    for (place, index) in turning(app) {
        let Some(((x, y), wide)) = turned_to(app, &page, place, scroll) else { continue };
        if x < -wide || x > p.size.0 + wide {
            continue;
        }
        let look = look(app, index);
        let near = 1.0 - (place - scroll).abs().min(1.0);
        let own = if index == quick::LAST { Action::BackIn } else { Action::Folder(index) };
        let side = wide * look.size * (1.0 - 0.06 * app.push(own, now));
        if near > 0.0 && focused {
            let pool = Rect::new(x - 0.4 * wide, y - 0.4 * wide, 0.8 * wide, 0.8 * wide);
            p.soft(pool, pool.h / 2.0, 20.0 * c, look.color.mix(t.cursor, 0.4).alpha(0.75 * near));
        }
        // Depth: a shadow below, a darker copy of the sign behind, and light along its top.
        let shade = Rect::new(x - 0.34 * side, y + 0.40 * side, 0.68 * side, 0.14 * side);
        p.soft(shade, shade.h / 2.0, 4.0 * c, Color::BLACK.alpha(0.45 * mix(0.5, 1.0, near)));
        sign(p, look.icon, (x, y + 2.2 * c), side, Color::BLACK.alpha(0.5));
        sign(p, look.icon, (x, y + 1.0 * c), side, look.color.mix(Color::BLACK, 0.45).alpha(0.7));
        let ink = t.ink.mix(look.color.mix(Color::WHITE, 0.55), 0.35);
        sign(p, look.icon, (x, y), side, ink.alpha(mix(0.55, 1.0, near)));
        sign(
            p,
            look.icon,
            (x, y - 0.9 * c),
            side * 0.97,
            Color::WHITE.alpha(0.22 * mix(0.4, 1.0, near)),
        );
    }
    let mut buf = [0; 32];
    let (name, about) = chosen(app, &mut buf);
    let left = CROSS * page.area.w - 34.0 * c;
    let base = page.area.y + 84.0 * c;
    let shown = app.arrival(0.0, now).1;
    let px = 16.0 * c;
    let name = p.fonts.fit(px.round(), &name, page.area.w - left - 110.0 * c);
    let long = p.fonts.width_in(Weight::Plain, px.round(), &name);
    p.line(Weight::Plain, px, (left, base), t.ink.alpha(shown), &name);
    p.line(Weight::Quiet, 11.6 * c, (left + long + 9.0 * c, base), t.muted.alpha(shown), about);
    let under = Rect::new(left, base + 6.0 * c, page.area.w - left - 16.0 * c, 0.9 * c);
    p.fill(under, 0.0, t.ink.alpha(0.28));
    if focused {
        p.fill(Rect { w: long, h: 2.0 * c, ..under }, 0.0, t.cursor);
    }
    rows(app, p, t, c, now);
}

/// Blades side by side. The open one has its games on it.
pub(super) fn blades(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let tray = layout::tray(app);
    let scroll = app.rail.at(now);
    let focused = app.dock.is_none();
    let area = Rect::new(0.0, tray.y, p.size.0, tray.h + 2.0 * c);
    let before = p.clip(area);
    // Each lies over the next one, away from the open one: from the far ends inward.
    let mut low = if app.quick_game().is_some() { -1 } else { 0 };
    let mut high = app.filters.len() as i32 - 1;
    while low <= high {
        let place = if ((low as f32) - scroll).abs() >= ((high as f32) - scroll).abs() {
            low += 1;
            low - 1
        } else {
            high -= 1;
            high + 1
        };
        let index = if place < 0 { quick::LAST } else { place as usize };
        let place = place as f32;
        let away = place - scroll;
        let (left, right) = (edge(app, away), edge(app, away + 1.0));
        if right < -BLADE * c || left > p.size.0 + BLADE * c {
            continue;
        }
        let look = look(app, index);
        let near = 1.0 - away.abs().min(1.0);
        let own = if index == quick::LAST { Action::BackIn } else { Action::Folder(index) };
        let push = app.push(own, now);
        let high = t.row.mix(look.color, mix(0.34, 0.03, near));
        let low = t.panel.mix(look.color, mix(0.12, 0.0, near)).mix(Color::BLACK, 0.2 * push);
        // Its two edges bend outward, like those of a leaf of steel.
        let bend = 9.0 * c;
        for (x, line) in [(left, away <= 0.5), (right, away > -0.5)] {
            let bow = Rect::new(x - bend, area.y + 0.12 * area.h, 2.0 * bend, 0.76 * area.h);
            if line {
                p.ellipse(bow.inset(-1.4 * c), t.accent.alpha(mix(0.35, 1.0, near)));
            }
            p.ellipse(bow, high.mix(low, 0.5));
        }
        let body = Rect::new(left, area.y, right - left, area.h);
        p.soft(body, 0.0, 7.0 * c, Color::BLACK.alpha(0.5));
        p.gradient(body, 0.0, high, low);
        // Brushed metal: a lit band across the top, a darker foot, and a shine that passes slowly.
        let sheen = body.inset(0.0);
        p.gradient(
            Rect::new(sheen.x, sheen.y, sheen.w, 0.22 * sheen.h),
            0.0,
            Color::WHITE.alpha(0.10),
            Color::WHITE.alpha(0.0),
        );
        p.gradient(
            Rect::new(sheen.x, sheen.y + 0.8 * sheen.h, sheen.w, 0.2 * sheen.h),
            0.0,
            Color::BLACK.alpha(0.0),
            Color::BLACK.alpha(0.28),
        );
        p.fill(Rect::new(left + 0.8 * c, area.y, 0.8 * c, area.h), 0.0, Color::WHITE.alpha(0.10));
        let calm = app.prefs.reduced_motion || !app.prefs.waves;
        if near >= 0.5 && !calm {
            let pass = ((now * 0.18) % 1.0) as f32;
            let sx = left + (pass * 1.6 - 0.3) * (right - left);
            let wide = 0.16 * (right - left);
            let clip = p.clip(body);
            p.gradient(
                Rect::new(sx - wide, area.y, wide, area.h),
                0.0,
                Color::WHITE.alpha(0.0),
                Color::WHITE.alpha(0.07),
            );
            p.gradient(
                Rect::new(sx, area.y, wide, area.h),
                0.0,
                Color::WHITE.alpha(0.07),
                Color::WHITE.alpha(0.0),
            );
            p.unclip(clip);
        }
        let edge_ink = t.accent.alpha(mix(0.35, 1.0, near));
        if near < 0.5 {
            let y = area.center().1;
            sign(p, look.icon, (body.center().0, y), 19.0 * look.size * c, t.ink.alpha(0.8 - near));
            let x = if away < 0.0 { left } else { right - 1.2 * c };
            p.fill(Rect::new(x, area.y, 1.2 * c, 0.13 * area.h), 0.0, edge_ink);
            p.fill(Rect::new(x, area.y + 0.87 * area.h, 1.2 * c, 0.13 * area.h), 0.0, edge_ink);
            continue;
        }
        let shown = (near - 0.5) * 2.0;
        let half = 24.0 * c;
        let (x, y) = (left + half + 15.0 * c, area.y + half + 13.0 * c);
        let disc = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
        p.soft(disc, half / p.coat.bend(), 12.0 * c, t.accent.alpha(0.45 * shown));
        p.ellipse(disc, t.accent.alpha(shown));
        p.ellipse(disc.inset(2.6 * c), t.back.alpha(shown));
        sign(p, look.icon, (x, y), 27.0 * look.size * c, t.accent.alpha(shown));
        let name = app.folder_title(index);
        let mut buf = [0; 32];
        let about = if index == quick::LAST { "" } else { app.folder_about(index, &mut buf) };
        let words =
            Rect::new(x + half + 11.0 * c, y - 18.0 * c, right - x - half - 24.0 * c, 22.0 * c);
        p.text_fit(17.5 * c, words, Align::Left, t.ink.alpha(shown), &name);
        let below = Rect { h: 15.0 * c, ..words.offset(0.0, 21.0 * c) };
        p.quiet_fit(12.0 * c, below, Align::Left, t.muted.alpha(shown), about);
        let under = Rect::new(left + 14.0 * c, area.y + 79.0 * c, right - left - 28.0 * c, 1.6 * c);
        let color = if focused { t.cursor } else { t.edge };
        p.fill(under, 0.0, color.alpha(shown));
    }
    rows(app, p, t, c, now);
    p.unclip(before);
}

/// What the round buttons lie on. Returns how large they are.
pub(crate) fn footer(app: &App, p: &mut Painter, t: &Theme, c: f32) -> f32 {
    let Some(plan) = app.scheme() else { return 18.0 };
    let (w, h, _) = frame(app);
    let items = app.dock_items();
    let own = app.dock.and_then(|place| items.get(place).copied());
    match plan {
        Plan::Channel => {
            ledge(p, t, c, (w, h));
            bar(app, p, t, c, own.map(|item| item.label()));
            16.0
        }
        Plan::Rails => {
            p.fill(at(c, 14.0, h - 49.0, w - 28.0, 1.0), 0.0, t.muted);
            if let (Some(item), true) = (own, is_closed(app)) {
                let index = app.dock.unwrap_or(0);
                let x = layout::dock(app, index).center().0;
                let line = Rect::new(x - 60.0 * c, (h - 126.0) * c, 120.0 * c, 16.0 * c);
                let px = 13.0 * c;
                p.text_fit(px, line, Align::Center, t.accent, item.label());
            }
            20.0
        }
        Plan::Crossbar => {
            p.fill(at(c, 14.0, h - 47.0, w - 28.0, 0.9), 0.0, t.ink.alpha(0.28));
            15.0
        }
        Plan::Square if !items.is_empty() => {
            let (first, last) = (layout::dock(app, 0), layout::dock(app, items.len() - 1));
            let (left, right) = (first.x - 3.0 * c, last.x + last.w + 3.0 * c);
            let line = layout::dock_line(app);
            let plate = Rect::new(left, line - 23.0 * c, right - left, 46.0 * c);
            hub::glass(p, c, plate, plate.h / 2.0 / p.coat.bend(), t.panel.alpha(0.86), 0.0);
            17.0
        }
        _ => 18.0,
    }
}

/// The bar below the channels. Its ends are higher, around the two large keys.
pub(super) fn ledge(p: &mut Painter, t: &Theme, c: f32, (w, h): (f32, f32)) {
    let (low, high) = ((h - 85.0) * c, (h - 95.0) * c);
    let (from, to) = (0.26 * w * c, 0.40 * w * c);
    let middle = 0.5 * w * c;
    // How high its edge is, so far from the middle.
    let edge = |away: f32| {
        let share = ((away - from) / (to - from)).clamp(0.0, 1.0);
        mix(low, high, share * share * (3.0 - 2.0 * share))
    };
    let top = t.panel.mix(t.edge, 0.12);
    let wide = (2.0 * c).round().max(1.0);
    let whole = w * c;
    let before = p.clip(Rect::new(0.0, high - 8.0 * c, whole, low - high + 8.0 * c));
    p.soft(Rect::new(0.0, low, whole, 30.0 * c), 0.0, 9.0 * c, t.edge.alpha(0.5));
    // The flat parts are one rectangle each: the middle, and the raised end on each side.
    let bottom = low + 2.0;
    p.fill(Rect::new(middle - from, low, 2.0 * from, bottom - low), 0.0, top);
    p.fill(Rect::new(0.0, high, middle - to, bottom - high), 0.0, top);
    p.fill(Rect::new(middle + to, high, whole - middle - to, bottom - high), 0.0, top);
    // Only the two curves are drawn in strips.
    for side in [-1.0, 1.0] {
        let (start, end) = (middle + side * from, middle + side * to);
        let (start, end) = (start.min(end), start.max(end));
        let mut x = start;
        while x < end {
            let next = (x + wide).min(end);
            let away = ((x + next) / 2.0 - middle).abs();
            p.fill(Rect::new(x, edge(away), next - x + 0.5, bottom - edge(away)), 0.0, top);
            x = next;
        }
    }
    p.unclip(before);
    let rest = Rect::new(0.0, low.floor(), whole, h * c - low.floor());
    p.gradient(rest, 0.0, top, t.panel.mix(t.edge, 0.6));
    let line = |p: &mut Painter, a: f32, b: f32| {
        let (ya, yb) = (edge((a - middle).abs()), edge((b - middle).abs()));
        p.dash((a, ya), (b, yb), 2.6 * c, [t.cursor; 2]);
    };
    line(p, middle - from, middle + from);
    for side in [-1.0, 1.0] {
        let steps = 14;
        for step in 0..steps {
            let at = |step: i32| middle + side * mix(from, to, step as f32 / steps as f32);
            line(p, at(step), at(step + 1));
        }
        line(p, middle + side * to, middle + side * (middle + 4.0 * c));
    }
}

/// The time on the bar of the channels, in lit segments. Where a button is chosen, its name.
pub(crate) fn bar(app: &App, p: &mut Painter, t: &Theme, c: f32, name: Option<&str>) {
    let (w, h, _) = frame(app);
    let line = at(c, w / 2.0 - 34.0, h - 80.0, 120.0, 32.0);
    if let Some(name) = name {
        return p.text_fit(16.0 * c, line, Align::Center, t.ink, name);
    }
    let clock = app.status.clock.as_str();
    let (time, half) = clock.split_once(' ').unwrap_or((clock, ""));
    if !time.chars().all(|sign| sign.is_ascii_digit() || sign == ':') {
        return p.text_fit(19.0 * c, line, Align::Center, t.muted, clock);
    }
    let (wide, tall, gap) = (11.0 * c, 20.0 * c, 5.0 * c);
    let small = 10.0 * c;
    let after = if half.is_empty() { 0.0 } else { p.fonts.width(small.round(), half) + 5.0 * c };
    let step = |sign: char| if sign == ':' { 5.0 * c + gap } else { wide + gap };
    let long: f32 = time.chars().map(step).sum::<f32>() - gap + after;
    let (mut x, y) = (line.center().0 - long / 2.0, line.center().1 - tall / 2.0);
    let ink = t.muted;
    for sign in time.chars() {
        if sign == ':' {
            for share in [0.3, 0.7] {
                let half = 1.7 * c;
                let middle = (x + 2.5 * c, y + share * tall);
                p.ellipse(Rect::new(middle.0 - half, middle.1 - half, 2.0 * half, 2.0 * half), ink);
            }
        } else {
            segments(p, Rect::new(x, y, wide, tall), sign, ink);
        }
        x += step(sign);
    }
    let words = Rect::new(x + 1.0 * c, y + tall - 12.0 * c, after, 12.0 * c);
    p.text_fit(small, words, Align::Left, ink, half);
}

/// A figure made of seven strokes.
pub(super) fn segments(p: &mut Painter, rect: Rect, sign: char, color: Color) {
    // From the top, around to the right, and the middle one last.
    let lit = match sign {
        '0' => 0b0111111,
        '1' => 0b0000110,
        '2' => 0b1011011,
        '3' => 0b1001111,
        '4' => 0b1100110,
        '5' => 0b1101101,
        '6' => 0b1111101,
        '7' => 0b0000111,
        '8' => 0b1111111,
        _ => 0b1101111,
    };
    let (l, r) = (rect.x, rect.x + rect.w);
    let (t, m, b) = (rect.y, rect.center().1, rect.y + rect.h);
    let ends = [
        ((l, t), (r, t)),
        ((r, t), (r, m)),
        ((r, m), (r, b)),
        ((l, b), (r, b)),
        ((l, m), (l, b)),
        ((l, t), (l, m)),
        ((l, m), (r, m)),
    ];
    let (thick, gap) = (0.26 * rect.w, 0.15 * rect.w);
    for (index, ((ax, ay), (bx, by))) in ends.into_iter().enumerate() {
        if lit >> index & 1 == 1 {
            let (dx, dy) = ((bx - ax).signum() * gap, (by - ay).signum() * gap);
            let (dx, dy) = (if ax == bx { 0.0 } else { dx }, if ay == by { 0.0 } else { dy });
            p.dash((ax + dx, ay + dy), (bx - dx, by - dy), thick, [color; 2]);
        }
    }
}

/// A large round key of the channels, with its letter over its word.
pub(crate) fn round_key(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    rect: Rect,
    (key, word): (&str, &str),
    push: f32,
) {
    let rect = rect.scaled(1.0 - 0.05 * push);
    hub::glass(p, c, rect, rect.h / 2.0, t.panel, push);
    p.stroke(rect.inset(1.6 * c), rect.h / 2.0, 2.6 * c, t.cursor);
    let (x, y) = rect.center();
    let side = 20.0 * c;
    let disc = Rect::new(x - side / 2.0, y - 21.0 * c, side, side);
    hub::letter(p, disc, (t.accent, t.on_accent), key);
    let line = Rect::new(rect.x + 5.0 * c, y + 1.0 * c, rect.w - 10.0 * c, 16.0 * c);
    p.text_fit(12.4 * c, line, Align::Center, t.ink, word);
}

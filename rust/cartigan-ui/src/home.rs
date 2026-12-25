//! The pages of the lower screen that R370 had: the folders, an open folder and the bar.

use std::sync::Arc;

use crate::app::{App, Button, CLOSING, Dock, Filter, OPENING, Tab, View};
use crate::art::Image;
use crate::geometry::{Mat4, Rect};
use crate::hub::{self, CURSOR, bubble};
use crate::layout::{self, Action, Page};
use crate::media::sign;
use crate::paint::{Align, Camera, Painter, Soft};
use crate::prefs::{Arrange, Face};
use crate::sheets;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::{Color, Theme, ThemeName};
use crate::tween::{ease_in_out, ease_out, mix, phase};

/// R370 drew the case of a game this large.
const CASE: f32 = 54.6406;
/// How far a case leans to the side.
const LEAN: Mat4 = Mat4([
    0.984_808, 0.0, 0.173_648, 0.0, -0.042_009, 0.970_296, 0.238_247, 0.0, -0.168_49, -0.241_922,
    0.955_555, 0.0, -1.003_6, -1.440_99, 5.691_69, 1.0,
]);

fn by_theme<'a>(t: &Theme, skins: [&'a Skin; 3]) -> &'a Skin {
    match t.name {
        ThemeName::Light => skins[0],
        ThemeName::Dark => skins[1],
        ThemeName::Amoled => skins[2],
    }
}

pub fn ground(t: &Theme) -> &'static Skin {
    by_theme(t, [&data::GROUND_LIGHT, &data::GROUND_DARK, &data::GROUND_BLACK])
}

/// The sign on a folder, and how large it is compared to the others.
pub fn emblem(filter: &Filter) -> (&'static Skin, f32) {
    match filter {
        Filter::All => (&data::POCKET_ALL, 1.0),
        Filter::Favorites | Filter::Shelf(_) => (&data::POCKET_FAVORITE, 1.0),
        Filter::Recent => (&data::POCKET_RECENT, 1.0),
        Filter::Media => (&data::POCKET_MEDIA, 1.0),
        Filter::Android => (&data::POCKET_ANDROID, 1.0),
        Filter::Search => (&data::LINE_SEARCH, 0.9),
        Filter::System(name) => sign(name),
    }
}

/// How a folder deviates from how it rests.
#[derive(Clone, Copy)]
struct Fold {
    /// The chosen folder shows what is in it.
    chosen: bool,
    /// How far its games stick out.
    out: f32,
    games: f32,
    alpha: f32,
    scale: f32,
    down: f32,
    /// How far the pocket leans forward, from 0 to 1.
    flap: f32,
}

const REST: Fold =
    Fold { chosen: false, out: 0.0, games: 1.0, alpha: 1.0, scale: 1.0, down: 0.0, flap: 0.0 };

/// Middle and tilt in degrees of the games that stick out of a folder.
const PAIR: [(f32, f32, f32); 2] = [(26.6, 14.1, -9.0), (39.8, 11.7, 8.0)];
const FAN: [(f32, f32, f32); 3] = [(21.1, 14.9, -11.0), (45.9, 14.9, 11.0), (33.5, 10.1, -3.0)];

fn folder(app: &mut App, p: &mut Painter, c: f32, index: usize, file: (f32, f32), fold: Fold) {
    let s = c * fold.scale;
    let at = |x: f32, y: f32| {
        (file.0 + 32.2 * c + (x - 32.2) * s, file.1 + 28.0 * c + (y - 28.0) * s + fold.down * c)
    };
    let solid = Color::WHITE.alpha(fold.alpha);
    let tint = app.folder_color(index).alpha(fold.alpha);
    let (x, y) = at(1.9, 1.6);
    p.skin(&data::FOLDER_BACK, x, y, s, tint);
    if fold.chosen && fold.games > 0.0 {
        let art = app.folder_icons(index);
        // The first game is in the middle, in front of the others.
        let places: &[(usize, (f32, f32, f32))] = match art.len() {
            0 => &[],
            1 => &[(0, FAN[2])],
            2 => &[(0, PAIR[0]), (1, PAIR[1])],
            _ => &[(1, FAN[0]), (2, FAN[1]), (0, FAN[2])],
        };
        for (game, (x, y, tilt)) in places {
            let (key, image) = &art[*game];
            let (cx, cy) = at(*x, y - 11.1 * fold.out);
            let half = 13.0 * s;
            let card = Rect::new(cx - half, cy - half, 2.0 * half, 2.0 * half);
            let tilt = tilt.to_radians() * mix(0.55, 1.0, fold.out.min(1.0));
            let alpha = fold.alpha * fold.games;
            p.card(card, 3.7 * s, tilt, Color::WHITE.alpha(alpha), c);
            p.tilted_art(key, image.as_ref(), card.inset(1.2 * s), 2.7 * s, tilt, alpha);
        }
    }
    let [dx, dy, w, h] = data::FOLDER_POCKET.at;
    let (x, bottom) = at(1.9 + dx, 8.4 + dy + h);
    // A pocket that leans forward gets shorter and wider.
    let (wide, high) = (w * s * (1.0 + 0.05 * fold.flap), h * s * (1.0 - 0.17 * fold.flap));
    let pocket = Rect::new(x - (wide - w * s) / 2.0, bottom - high, wide, high);
    p.skin_in(&data::FOLDER_POCKET, pocket, tint);
    let (icon, size) = emblem(&app.filters[index]);
    let size = 30.6 * size * s;
    let (x, y) = at(32.2, 31.1);
    let y = y + 3.6 * s * fold.flap;
    p.icon(icon, Rect::new(x - size / 2.0, y - size / 2.0, size, size), solid);
    let count = app.closed[index].count.to_string();
    let px = 9.35 * s;
    let (left, top) = at(47.0, 4.4);
    let width = (p.fonts.width(px, &count) + 7.0 * s).max(15.4 * s);
    let badge = Rect::new(left.min(left + 20.4 * s - width), top, width, 15.4 * s);
    let shadow = Color([0.0, 0.106, 0.208, 0.29 * fold.alpha]);
    p.soft(badge.offset(0.0, 1.0 * s), 7.7 * s, 1.6 * s, shadow);
    p.fill(badge, 7.7 * s, solid);
    p.fill(badge.inset(s), 6.7 * s, Color::hex(0x113649).alpha(fold.alpha));
    p.text_fit(px, badge, Align::Center, solid, &count);
}

/// A closed folder by itself, with its games sticking out.
pub fn preview(app: &mut App, p: &mut Painter, c: f32, index: usize, at: (f32, f32)) {
    folder(app, p, c, index, at, Fold { chosen: true, out: 0.9, ..REST });
}

/// Where a closed folder is: its cell, its upper left corner and its unit.
fn folder_place(app: &App, page: &Page, index: usize, scroll: f32) -> (Rect, (f32, f32), f32) {
    let (cell, c) = (page.rect(index, scroll), layout::lower(app));
    if app.prefs.face == Face::Carousel {
        let away = index as f32 - scroll;
        let far = away.abs().min(3.0);
        let s = 1.95 * (1.0 - 0.25 * far) * c;
        let x = page.area.center().0 + away.signum() * far * (116.0 - 12.0 * far) * c;
        let y = page.area.y + 68.0 * c;
        return (cell, (x - 32.2 * s, y - 28.0 * s), s);
    }
    let s = 1.28 * cell.w / 121.0;
    (cell, (cell.center().0 - 32.2 * s, cell.y + 18.5 * cell.h / 121.0), s)
}

/// Everything on the lower screen that belongs to the folders and what is in them.
pub fn page(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let open = app.lower_page() != View::Tab(Tab::Home);
    if app.railed() {
        rail(app, p, t, c, now);
        content(app, p, t, c, now);
    } else if open {
        content(app, p, t, c, now);
    } else {
        match app.prefs.face {
            Face::Carousel => carousel(app, p, t, c, now),
            _ => tiles(app, p, t, c, now),
        }
        // What was in the folder goes back into it.
        if app.flight(now).is_some() {
            content(app, p, t, c, now);
        }
    }
    p.foreground();
    header(app, p, t, c, now);
    footer(app, p, t, c, now);
}

fn content(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    if app.holds_apps() { apps(app, p, t, c, now) } else { games(app, p, t, c, now) }
}

/// The systems on the left, each a bubble in its color.
fn rail(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::rail(app);
    let scroll = app.rail.at(now);
    let (at, focus) = (app.rail_mark(now), app.focus(now));
    let pale = if t.name == ThemeName::Light { 0.62 } else { 0.5 };
    p.fill(page.area, 0.0, t.panel.alpha(pale));
    let count = app.filters.len();
    let middle = |place: f32| page.area.y + page.pad + (place + 0.5 - scroll) * page.cell.1;
    // The chosen one opens toward its games.
    let mark = Rect::new(7.0 * c, middle(at) - 30.0 * c, 76.0 * c, 60.0 * c);
    let round = 30.0 * c;
    p.soft(mark.offset(0.0, 1.5 * c), round, 6.0 * c, Color::hex(0x0b4a50).alpha(0.16));
    p.fill(mark, round, t.panel);
    let resting = app.dock.is_some();
    let ring = (1.0 - focus) * if resting { 0.0 } else { 1.0 };
    for index in page.range(count, scroll) {
        let near = 1.0 - (index as f32 - at).abs().min(1.0);
        let half = mix(20.0, 24.0, near) * c;
        let y = middle(index as f32);
        let x = page.area.w / 2.0;
        let disc = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
        let (icon, size) = emblem(&app.filters[index]);
        let look = (app.folder_color(index), icon, size * mix(25.0, 30.0, near));
        bubble(p, c, disc, look, app.push(Action::Folder(index), now));
    }
    if ring > 0.0 {
        let half = 24.0 * c + 3.6 * c;
        let y = middle(at);
        let frame = Rect::new(page.area.w / 2.0 - half, y - half, 2.0 * half, 2.0 * half);
        p.stroke(frame, half, 3.0 * c, CURSOR.alpha(ring));
    }
}

/// Large folders in two rows, like on a HOME menu.
fn tiles(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::home(app);
    let scroll = app.rail.at(now);
    let chosen = app.filter;
    let focused = app.dock.is_none();
    let lift = if focused { app.lift.at(now) } else { 0.24 };
    // They come back while a folder closes, and the one that closes follows by itself.
    let closing = match app.flight(now) {
        Some((t, false)) => t * CLOSING as f32 * 1000.0,
        _ => f32::MAX,
    };
    let alpha = phase(closing, 130.0, 318.0);
    let flying = closing < CLOSING as f32 * 1000.0;
    let clip = layout::tray(app);
    let before = p.clip(Rect { y: clip.y - 4.0 * c, h: clip.h + 6.0 * c, ..clip });
    for index in page.range(app.filters.len(), scroll) {
        let (cell, file, s) = folder_place(app, &page, index, scroll);
        let on = index == chosen;
        let push = app.push(Action::Folder(index), now);
        tile(p, t, c, cell.inset(4.5 * c).scaled(1.0 - 0.05 * push), alpha);
        if !(on && flying) {
            let out = if on { 0.8 * lift } else { 0.0 };
            let fold = Fold { chosen: on, out, alpha, scale: 1.0 - 0.05 * push, ..REST };
            folder(app, p, s, index, file, fold);
        }
        let name = app.filter_label(index);
        let line = Rect::new(cell.x + 9.0 * c, cell.y + 0.79 * cell.h, cell.w - 18.0 * c, 16.0 * c);
        p.text_fit(12.6 * c, line, Align::Center, t.ink.alpha(alpha), &name);
    }
    if focused && !flying {
        let (from, to) = (page.rect(app.glide_from, scroll), page.rect(chosen, scroll));
        let g = app.glide.at(now);
        let frame = Rect::new(mix(from.x, to.x, g), mix(from.y, to.y, g), to.w, to.h);
        p.stroke(frame.inset(2.0 * c), 23.0 * c, 3.6 * c, CURSOR);
    }
    p.unclip(before);
}

/// The white tile under a folder.
fn tile(p: &mut Painter, t: &Theme, c: f32, rect: Rect, alpha: f32) {
    let round = 20.0 * c;
    p.soft(rect.offset(0.0, 2.2 * c), round, 5.0 * c, Color::hex(0x0b4a50).alpha(0.18 * alpha));
    let low = t.panel.mix(t.edge, 0.12);
    p.gradient(rect, round, t.panel.alpha(alpha), low.alpha(alpha));
}

/// One large folder with its neighbors, and its games right below.
fn carousel(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::home(app);
    let scroll = app.rail.at(now);
    let chosen = app.filter;
    let focused = app.dock.is_none();
    let closing = match app.flight(now) {
        Some((t, false)) => t * CLOSING as f32 * 1000.0,
        _ => f32::MAX,
    };
    let alpha = phase(closing, 130.0, 318.0);
    let flying = closing < CLOSING as f32 * 1000.0;
    let middle = page.area.center().0;
    let glow = Rect::new(middle - 80.0 * c, page.area.y - 8.0 * c, 160.0 * c, 150.0 * c);
    let light = if t.name == ThemeName::Light { 0.7 } else { 0.08 };
    p.soft(glow, 74.0 * c, 26.0 * c, Color::WHITE.alpha(light * alpha));
    // The nearest one comes last, over its neighbors.
    let mut order: Vec<usize> =
        (0..app.filters.len()).filter(|index| (*index as f32 - scroll).abs() < 2.9).collect();
    order.sort_by(|a, b| {
        let far = |index: &usize| (*index as f32 - scroll).abs();
        far(b).total_cmp(&far(a))
    });
    for index in order {
        let (_, file, s) = folder_place(app, &page, index, scroll);
        let far = (index as f32 - scroll).abs();
        let near = 1.0 - far.min(1.0);
        if index == chosen && flying {
            continue;
        }
        let push = app.push(Action::Folder(index), now);
        let fold = Fold {
            chosen: index == chosen,
            out: 0.9 * near,
            alpha: alpha * (1.0 - 0.16 * far) * (2.9 - far).min(1.0),
            scale: 1.0 - 0.05 * push,
            ..REST
        };
        folder(app, p, s, index, file, fold);
    }
    let tray = layout::tray(app);
    let name = app.filter_label(chosen);
    let line = Rect::new(tray.x + 40.0 * c, tray.y + 128.0 * c, tray.w - 80.0 * c, 26.0 * c);
    p.text_fit(20.0 * c, line, Align::Center, t.ink.alpha(alpha), &name);
    if focused && !flying {
        let long = p.fonts.width((20.0 * c).round(), &name).min(line.w);
        let under = Rect::new(line.center().0 - long / 2.0, line.y + 28.0 * c, long, 3.4 * c);
        p.fill(under, 1.7 * c, CURSOR.alpha(alpha));
    }
    let count = app.tasted();
    for place in 0..count {
        let (shift, shown) = app.arrival(place as f32 * 0.6, now);
        let cell = layout::taste(app, place, count);
        let (x, y) = cell.center();
        let spot = (x + shift * 26.0 * c, y);
        let push = if app.holds_apps() { Action::App(place) } else { Action::Game(place) };
        let side = 54.0 * c * (1.0 - 0.08 * app.push(push, now));
        taste(app, p, place, spot, side, shown * alpha);
    }
}

/// A game or an app of the chosen folder by itself.
fn taste(app: &mut App, p: &mut Painter, place: usize, at: (f32, f32), side: f32, alpha: f32) {
    let camera = Camera { x: 0.0, y: 0.0, distance: 0.0, scale: 1.0 };
    let m = Mat4::translate(at.0, at.1, 0.0)
        * Mat4::scale(side / CASE)
        * LEAN
        * Mat4::translate(-CASE / 2.0, -CASE / 2.0, 0.0);
    if app.holds_apps() {
        let Some(entry) = app.apps_shown().get(place).copied() else { return };
        let icon = app.app_icon(entry);
        let key = format!("app:{}", app.apps[entry].package);
        case(p, camera, m, alpha, &key, icon.as_ref());
    } else if let Some(game) = app.shown.get(place).copied() {
        let cover = app.cover(game, false);
        let key = format!("small:{}", app.games[game].id);
        case(p, camera, m, alpha, &key, cover.as_ref());
    }
}

/// Everything that a folder does while it opens or closes, by R370's clock.
struct Flight {
    /// Milliseconds since it began to open. Runs back to 0 while it closes.
    ms: f32,
    /// Where the folder is, and its unit.
    file: (f32, f32),
    unit: f32,
}

fn flight(app: &App, now: f64) -> Option<Flight> {
    let (t, opening) = app.flight(now)?;
    let ms = if opening { t * OPENING as f32 } else { (1.0 - t) * CLOSING as f32 } * 1000.0;
    let page = layout::home(app);
    let (_, file, unit) = folder_place(app, &page, app.filter, app.rail.target());
    Some(Flight { ms, file, unit })
}

/// The folder itself on its way: it rises, opens and tucks its cover behind the games.
fn flying_folder(app: &mut App, p: &mut Painter, c: f32, flight: &Flight) {
    let t = flight.ms / 390.0;
    let (raised, tucked) = (phase(t, 0.0, 0.32), phase(t, 0.32, 0.47));
    let fold = Fold {
        chosen: true,
        out: 1.0 + 1.2 * phase(flight.ms, 8.0, 130.0),
        games: 1.0 - phase(flight.ms, 130.0, 204.0),
        alpha: 1.0 - tucked,
        scale: mix(mix(1.0, 1.075, raised), 0.9, tucked),
        down: mix(-6.2 * raised, 6.7, tucked),
        flap: ease_out(flight.ms / 160.0),
    };
    let area = layout::grid(app).area;
    let plane = app.folder_color(app.filter);
    let grow = ease_in_out((flight.ms - 37.0) / 97.0);
    let glow = 0.5 * phase(flight.ms, 0.0, 37.0) * (1.0 - phase(flight.ms, 110.0, 168.0));
    let s = flight.unit;
    let small = Rect::new(flight.file.0, flight.file.1, 64.4 * s, 56.1 * s);
    let between = |a: f32, b: f32| mix(a, b, grow);
    let sheet = Rect::new(
        between(small.x, area.x),
        between(small.y, area.y + 6.0 * c),
        between(small.w, area.w),
        between(small.h, area.h - 10.0 * c),
    );
    p.gradient(sheet, 12.0 * c, plane.mix(Color::WHITE, 0.3).alpha(glow), plane.alpha(glow));
    folder(app, p, s, app.filter, flight.file, fold);
}

/// The other folders fade while one opens.
fn leaving(app: &mut App, p: &mut Painter, t: &Theme, c: f32, ms: f32) {
    let page = layout::home(app);
    let away = ease_in_out(ms / 122.0);
    if away >= 1.0 {
        return;
    }
    let scale = mix(1.0, 0.955, away);
    let (cx, cy) = page.area.center();
    let scroll = app.rail.target();
    for index in page.range(app.filters.len(), scroll) {
        let (cell, (x, y), s) = folder_place(app, &page, index, scroll);
        let alpha = 1.0 - away;
        if app.prefs.face == Face::Tiles {
            tile(p, t, c, cell.inset(4.5 * c), alpha);
        }
        if index == app.filter {
            continue;
        }
        let file = (cx + (x - cx) * scale, cy + (y - cy) * scale);
        folder(app, p, s, index, file, Fold { alpha, scale, ..REST });
    }
}

/// Where a case is on its way out of the folder, as shift, scale, turn and opacity.
fn journey(ms: f32, lead: bool, from: (f32, f32), size: (f32, f32), c: f32) -> [f32; 5] {
    let (dx, dy) = from;
    let distance = (dx / size.0).hypot(dy / size.1);
    let stagger = if lead { 0.0 } else { (13.0 + distance * 36.0).min(40.0) };
    let t = ((ms - 76.0 - stagger) / 248.0).clamp(0.0, 1.0);
    if t >= 1.0 {
        return [0.0, 0.0, 1.0, 0.0, 1.0];
    }
    let tilt = (-dx / size.0 * 24.0).clamp(-10.0, 10.0);
    let arc = (56.0 * c * 0.36).min((distance + 0.15) * size.1 * 0.12);
    let left = 1.0 - ease_out(t / 0.82);
    let settle = phase(t, 0.5, 0.82) * (1.0 - phase(t, 0.82, 1.0));
    let scale = mix(1.0, 0.32, left) + if lead { 0.03 * settle } else { 0.0 };
    [
        dx * left,
        dy * left - 4.0 * arc * left * (1.0 - left),
        scale,
        tilt * left,
        phase(t, 0.0, 0.095),
    ]
}

/// The games in an open folder.
pub fn games(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::grid(app);
    let closing = app.flight(now).is_some_and(|(_, opening)| !opening);
    let scroll = app.scroll.at(now);
    let flight = flight(app, now);
    // Beside the systems the games are there before the buttons get to them.
    let focus = if app.railed() { app.focus(now) } else { 1.0 };
    let ms = flight.as_ref().map_or(f32::MAX, |flight| flight.ms);
    let grid = app.arrange() == Arrange::Grid;
    if let Some(flight) = &flight {
        if !closing {
            leaving(app, p, t, c, flight.ms);
        }
        flying_folder(app, p, c, flight);
    }
    if !grid {
        let shown = phase(ms, 150.0, 330.0) * app.arrival(0.0, now).1;
        if shown > 0.0 {
            sheets::arranged(app, p, t, c, now, shown);
        }
        return;
    }
    let clip = layout::tray(app);
    p.quad_clip = clip;
    let before = p.clip(clip);
    let selected = app.selected;
    let lift = app.lift.at(now);
    let focused = app.dock.is_none();
    let settled = phase(ms, 211.0, 305.0);
    // A case fills most of its slot.
    let s = page.cell.0.min(page.cell.1) * 0.8 / CASE;
    let (from, to) = (page.rect(app.glide_from, scroll), page.rect(selected, scroll));
    let g = app.glide.at(now);
    let chosen = Rect::new(mix(from.x, to.x, g), mix(from.y, to.y, g), to.w, to.h);
    let count = app.shown_count();
    if count > 0 && settled > 0.0 {
        let alpha = if focused { settled } else { 0.35 * settled };
        let (shift, shown) = app.arrival((selected / page.columns) as f32 - scroll, now);
        // As round as what is in it, and as high as it is wide.
        let side = chosen.w.min(chosen.h) - 1.0 * c;
        let (x, y) = chosen.center();
        let frame = Rect::new(x - side / 2.0 - 1.5 * c, y - side / 2.0, side + 3.0 * c, side);
        cursor(p, t, c, frame.offset(0.0, shift * 30.0 * c), alpha * focus * shown);
    }
    let middle = flight.as_ref().map(|f| (f.file.0 + 32.2 * c, f.file.1 + 19.0 * c));
    let camera = Camera { x: 0.0, y: 0.0, distance: 0.0, scale: 1.0 };
    let mut hearts = Vec::new();
    let range = page.range(count, scroll);
    // The chosen game comes last, so it passes over the others.
    let order = range.clone().filter(|i| *i != selected).chain(range.filter(|i| *i == selected));
    for index in order {
        let cell = page.rect(index, scroll);
        let game = app.shown[index];
        let on = index == selected;
        let (cx, cy) = (cell.center().0 - 0.8 * s, cell.center().1 - 1.6 * s);
        let [dx, dy, mut scale, turn, alpha] = match middle {
            Some((x, y)) => journey(ms, on, (x - cx, y - cy), (page.area.w, page.area.h), c),
            None => [0.0, 0.0, 1.0, 0.0, 1.0],
        };
        let (shift, shown) = app.arrival((index / page.columns) as f32 - scroll, now);
        let (dy, alpha) = (dy + shift * 30.0 * c, alpha * shown);
        let lift = if on { lift * focus } else { 0.0 };
        let raise = 1.6 * lift;
        scale *= (1.0 + 0.04 * lift) * (1.0 - 0.08 * app.push(Action::Game(index), now));
        let rock = if on && focused && !app.prefs.reduced_motion && app.prefs.waves {
            let wave = (now * std::f64::consts::TAU / 4.8).sin() as f32;
            Mat4::rotate_y(0.10 * wave * lift) * Mat4::rotate_x(0.05 * wave * lift)
        } else {
            Mat4::IDENTITY
        };
        let at = Mat4::translate(cx + dx, cy + dy - raise * s, 0.0)
            * Mat4::scale(s * scale)
            * Mat4::rotate_z(turn.to_radians())
            * rock
            * LEAN
            * Mat4::translate(-CASE / 2.0, -CASE / 2.0, 0.0);
        let id = app.games[game].id.clone();
        let cover = app.cover(game, false);
        let key = format!("small:{id}");
        case(p, camera, at, alpha, &key, cover.as_ref());
        if app.is_favorite(&id) {
            hearts.push((cx + 23.0 * s, cy + dy + (22.0 - raise) * s, settled.min(alpha)));
        }
    }
    p.foreground();
    for (x, y, alpha) in hearts {
        let spot =
            |half: f32| Rect::new(x - half * s, y - half * s, 2.0 * half * s, 2.0 * half * s);
        p.soft(spot(7.4).offset(0.0, 0.8 * s), 7.4 * s, 2.0 * s, Color::BLACK.alpha(0.25 * alpha));
        p.fill(spot(7.4), 7.4 * s, Color::WHITE.alpha(alpha));
        p.fill(spot(5.7), 5.7 * s, Color::hex(0xf0355f).alpha(alpha));
        p.icon(&data::POCKET_FAVORITE, spot(4.0), Color::WHITE.alpha(alpha));
    }
    if count == 0 {
        let text = match app.filters[app.filter] {
            Filter::Search => "No game has that in its title",
            _ => "No games here yet",
        };
        p.text_fit(14.0 * c, layout::tray(app), Align::Center, t.ink, text);
    }
    p.unclip(before);
}

/// The frame around what is chosen.
fn cursor(p: &mut Painter, t: &Theme, c: f32, rect: Rect, alpha: f32) {
    let glow = Color::hex(0x00c6da);
    let round = 14.0 * c;
    p.soft(rect, round, 6.0 * c, glow.alpha(0.34 * alpha));
    let light = if t.name == ThemeName::Light { 0.62 } else { 0.1 };
    p.fill(rect, round, Color::WHITE.alpha(light * alpha));
    p.stroke(rect, round, 2.6 * c, glow.alpha(alpha));
}

/// What is open, and the keys for it.
fn header(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let line = layout::title(app);
    let own = app.dock.and_then(|place| app.dock_items().get(place).copied());
    let closed = app.lower_page() == View::Tab(Tab::Home);
    let (shift, shown) = app.arrival(0.0, now);
    let name = match (own, app.app_kind) {
        (Some(item), _) => item.label().to_owned(),
        // The large folder has its name right below.
        _ if closed && app.prefs.face == Face::Carousel => String::new(),
        (_, Some(kind)) if !app.kinds_shown().is_empty() => kind.label().to_owned(),
        _ => app.filter_label(app.filter),
    };
    if !name.is_empty() {
        let (shift, shown) = if own.is_some() { (0.0, 1.0) } else { (shift, shown) };
        let px = 20.0 * c;
        let line = line.offset(0.0, 7.0 * shift * c);
        let count = if own.is_none() { app.folder_size().to_string() } else { String::new() };
        let small = 13.0 * c;
        let room = line.w - p.fonts.width(small.round(), &count) - 10.0 * c;
        p.text_fit(px, Rect { w: room, ..line }, Align::Left, t.ink.alpha(shown), &name);
        let long = p.fonts.width(px.round(), &name).min(room);
        let rest =
            Rect::new(line.x + long + 8.0 * c, line.y + 2.4 * c, line.w - long - 8.0 * c, line.h);
        p.text_fit(small, rest, Align::Left, t.muted.alpha(shown), &count);
    }
    for (index, (key, label)) in app.actions().into_iter().enumerate() {
        let push = app.push(Action::Press(key), now);
        let spot = layout::action(app, index);
        let plate =
            Rect::new(spot.x + 2.0 * c, spot.center().1 - 15.0 * c, spot.w - 4.0 * c, 30.0 * c);
        let plate = plate.scaled(1.0 - 0.06 * push);
        let pale = if t.name == ThemeName::Light { 0.72 } else { 0.6 };
        p.fill(plate, plate.h / 2.0, t.panel.mix(t.edge, 0.4 * push).alpha(pale));
        let side = 18.0 * c;
        let dot = Rect::new(plate.x + 6.0 * c, plate.center().1 - side / 2.0, side, side);
        p.fill(dot, side / 2.0, t.ink);
        let letter = if key == Button::X { "X" } else { "Y" };
        p.text_fit(11.0 * c, dot, Align::Center, t.panel, letter);
        let left = dot.x + side + 5.0 * c;
        let word = Rect::new(left, plate.y, plate.x + plate.w - left - 4.0 * c, plate.h);
        p.text_fit(12.8 * c, word, Align::Left, t.ink, label);
        if key == Button::X {
            let corner = plate.offset(4.0 * c, -4.0 * c);
            hub::count_badge(p, t, 0.88 * c, corner, app.notice_count());
        }
    }
    for (index, item) in app.kinds_shown().into_iter().enumerate() {
        let spot = layout::kind(app, index);
        let half = 15.0 * c * (1.0 - 0.08 * app.push(Action::Dock(item), now));
        let (x, y) = (spot.center().0, spot.y + 17.0 * c);
        let disc = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
        let on = item == Dock::Kind(app.app_kind);
        if on {
            p.gradient(disc, half, t.accent.mix(Color::WHITE, 0.2), t.accent);
        } else {
            p.fill(disc, half, t.panel.alpha(0.66));
        }
        p.icon(item.icon(), disc.inset(0.38 * half), if on { t.on_accent } else { t.ink });
    }
}

/// The bubbles that lead to the other rooms, and the large key.
fn footer(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let items = app.dock_items();
    let ring = app.ring(now);
    let disc = |app: &App, index: usize| {
        let (x, _) = layout::dock(app, index).center();
        let (y, half) = (layout::primary(app).center().1, 18.0 * c);
        Rect::new(x - half, y - half, 2.0 * half, 2.0 * half)
    };
    for (index, item) in items.iter().enumerate() {
        let look = (Color::hex(item.color()), item.icon(), 20.0);
        bubble(p, c, disc(app, index), look, app.push(Action::Dock(*item), now));
    }
    if let (Some((at, shown)), false) = (ring, items.is_empty()) {
        let last = items.len() - 1;
        let a = disc(app, (at as usize).min(last));
        let b = disc(app, (at.ceil() as usize).min(last));
        let frame = Rect { x: mix(a.x, b.x, at.fract()), ..a };
        let frame = frame.inset(-(3.4 + 5.0 * (1.0 - shown)) * c);
        p.stroke(frame, frame.h / 2.0, 2.8 * c, CURSOR.alpha(shown));
    }
    let Some(verb) = app.verb() else { return };
    // It gives way under the thumb and springs back.
    let push = app.push(Action::Primary, now);
    let button = layout::primary(app).scaled(1.0 - 0.05 * push).offset(0.0, 1.6 * push * c);
    let round = button.h / 2.0;
    p.soft(button.offset(0.0, 2.4 * (1.0 - push) * c), round, 5.0 * c, t.accent.alpha(0.34));
    let top = t.accent.mix(Color::WHITE, 0.24 - 0.16 * push);
    p.gradient(button, round, top, t.accent.mix(Color::BLACK, 0.1 * push));
    // The gloss of a plastic button.
    let gloss = Rect::new(button.x + 10.0 * c, button.y + 2.2 * c, button.w - 20.0 * c, 14.0 * c);
    p.gradient(gloss, 7.0 * c, Color::WHITE.alpha(0.3), Color::WHITE.alpha(0.02));
    let px = 15.0 * c;
    let side = 19.0 * c;
    let long = p.fonts.width(px.round(), verb);
    let left = button.center().0 - (long + side + 7.0 * c) / 2.0;
    let dot = Rect::new(left, button.center().1 - side / 2.0, side, side);
    p.fill(dot, side / 2.0, t.on_accent);
    p.text_fit(12.0 * c, dot, Align::Center, t.accent, "A");
    let line = Rect::new(left + side + 7.0 * c, button.y, long + 2.0 * c, button.h);
    p.text_fit(px, line, Align::Left, t.on_accent, verb);
}

fn case(
    p: &mut Painter,
    camera: Camera,
    at: Mat4,
    alpha: f32,
    key: &str,
    art: Option<&Arc<Image>>,
) {
    let mut object = p.object(camera);
    object.opacity = alpha;
    let soft = Soft {
        depth: 12.0,
        radius: 15.0,
        edge: 5.0,
        color: Color::hex(0xf1f5f8),
        gloss: 0.6,
        fine: false,
    };
    p.puff(&mut object, &at, (CASE, CASE), soft);
    let inset = 3.0;
    let side = CASE - 2.0 * inset;
    if let Some(paint) = p.art_paint(key, art, 1.0, 12.0) {
        let at = at * Mat4::translate(inset, inset, 0.2);
        p.plane(&mut object, &at, (side, side), false, paint, Color::WHITE);
    }
    p.finish(object);
}

/// The apps in an open folder. They look like the games.
pub fn apps(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::apps(app);
    let scroll = app.app_scroll.at(now);
    let flight = flight(app, now);
    let focus = if app.railed() { app.focus(now) } else { 1.0 };
    let ms = flight.as_ref().map_or(f32::MAX, |flight| flight.ms);
    let opening = app.flight(now).is_none_or(|(_, opens)| opens);
    if let Some(flight) = &flight {
        if opening {
            leaving(app, p, t, c, flight.ms);
        }
        flying_folder(app, p, c, flight);
    }
    let clip = layout::tray(app);
    p.quad_clip = clip;
    let before = p.clip(clip);
    let shown = app.apps_shown();
    let settled = phase(ms, 211.0, 305.0);
    let focused = app.dock.is_none();
    let middle = flight.as_ref().map(|f| (f.file.0 + 32.2 * c, f.file.1 + 19.0 * c));
    let camera = Camera { x: 0.0, y: 0.0, distance: 0.0, scale: 1.0 };
    let unit = (page.cell.1 - 21.0 * c).min(62.0 * c) / 62.0;
    let mut names = Vec::new();
    for index in page.range(shown.len(), scroll) {
        let cell = page.rect(index, scroll);
        let entry = shown[index];
        let on = index == app.app_selected;
        let lift = if on { app.lift.at(now) * focus } else { 0.0 };
        let (shift, new) = app.arrival((index / page.columns) as f32 - scroll, now);
        let cell = cell.offset(0.0, shift * 30.0 * c);
        let push = app.push(Action::App(index), now);
        let (cx, cy) = (cell.center().0, cell.y + 0.42 * cell.h);
        if on && focused {
            cursor(p, t, c, cell.inset(2.4 * c), settled * focus * new * lift.max(0.4));
        }
        let [dx, dy, scale, turn, alpha] = match middle {
            Some((x, y)) => journey(ms, on, (x - cx, y - cy), (page.area.w, page.area.h), c),
            None => [0.0, 0.0, 1.0, 0.0, 1.0],
        };
        let at = Mat4::translate(cx + dx, cy + dy - 2.0 * lift * c, 0.0)
            * Mat4::scale(unit * scale * (1.0 - 0.08 * push))
            * Mat4::rotate_z(turn.to_radians())
            * LEAN
            * Mat4::translate(-CASE / 2.0, -CASE / 2.0, 0.0);
        let icon = app.app_icon(entry);
        let key = format!("app:{}", app.apps[entry].package);
        case(p, camera, at, alpha * new, &key, icon.as_ref());
        let line =
            Rect::new(cell.x + 3.0 * c, cell.y + cell.h - 18.5 * c, cell.w - 6.0 * c, 14.0 * c);
        names.push((line, t.ink.alpha(settled * new), app.apps[entry].label.clone()));
    }
    p.foreground();
    for (line, ink, name) in names {
        p.text_fit(10.8 * c, line, Align::Center, ink, &name);
    }
    if shown.is_empty() {
        let text = if app.apps_ready { "No apps here" } else { "Loading your apps" };
        p.text_fit(14.0 * c, layout::tray(app), Align::Center, t.ink, text);
    }
    p.unclip(before);
}

impl App {
    /// Small pictures of up to three games or apps in a folder, with their names in the atlas.
    fn folder_icons(&mut self, index: usize) -> Vec<(String, Option<Arc<Image>>)> {
        let apps = matches!(self.filters[index], Filter::Media | Filter::Android);
        let inside = self.closed[index].inside.clone();
        inside
            .into_iter()
            .map(|item| {
                if apps {
                    (format!("app:{}", self.apps[item].package), self.app_icon(item))
                } else {
                    (format!("small:{}", self.games[item].id), self.cover(item, false))
                }
            })
            .collect()
    }

    /// The page that shows on the lower screen, also while a game goes in.
    pub(crate) fn lower_page(&self) -> View {
        if matches!(self.view, View::Ritual { .. }) { self.page() } else { self.view }
    }

    /// What the large key does.
    fn verb(&self) -> Option<&'static str> {
        if self.dock.is_some() {
            return Some("Open");
        }
        let own = self.session_game();
        match self.lower_page() {
            _ if !self.something_chosen() => None,
            View::Tab(Tab::Collection) => {
                let resumes = own.is_some() && own == self.shown.get(self.selected).copied();
                Some(if resumes { "Resume" } else { "Start" })
            }
            _ => Some("Open"),
        }
    }

    /// How much the page of the chosen folder shows.
    fn folder_size(&self) -> usize {
        if self.holds_apps() { self.apps_shown().len() } else { self.shown.len() }
    }

    /// How much is in a folder, in words.
    pub(crate) fn folder_line(&self, index: usize) -> String {
        let count = self.closed.get(index).map_or(0, |folder| folder.count);
        let apps = matches!(self.filters.get(index), Some(Filter::Media | Filter::Android));
        match (apps, count) {
            (true, 1) => "1 app".into(),
            (true, _) => format!("{count} apps"),
            (false, 1) => "1 game".into(),
            (false, _) => format!("{count} games"),
        }
    }

    /// The system of a game, and how long it was played.
    pub(crate) fn game_line(&self, index: usize) -> String {
        let game = &self.games[index];
        format!("{}, {}", game.system, self.play_line(&game.id))
    }
}

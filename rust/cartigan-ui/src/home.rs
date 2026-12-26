//! The pages of the lower screen that R370 had: the folders, an open folder and the bar.

use std::sync::Arc;

use crate::app::{App, Button, Dock, Filter, Tab, View};
use crate::art::{self, Image};
use crate::geometry::{Mat4, Rect};
use crate::hub::{self, bubble};
use crate::layout::{self, Action, Page};
use crate::media::sign;
use crate::paint::{Align, Camera, Cut, GAP, Painter, Soft, WELL, Well};
use crate::prefs::{Arrange, Face, Progress};
use crate::regrid::Stand;
use crate::sheets;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage;
use crate::theme::{Color, HEART, SHADOW, Theme, ThemeName};
use crate::tween::mix;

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

/// A thin haze over the moving wallpaper, so what stands before it reads well.
pub fn veil(app: &mut App, p: &mut Painter, t: &Theme, now: f64) {
    let (w, h) = p.size;
    let shade = app.shade(now);
    let (top, low) = match t.name {
        ThemeName::Light => (Color::WHITE.alpha(0.42), shade.mix(Color::WHITE, 0.86).alpha(0.32)),
        _ => (t.back.alpha(0.3), t.back.mix(shade, 0.12).alpha(0.45)),
    };
    p.gradient(Rect::new(0.0, 0.0, w, h), 0.0, top, low);
}

/// The sign on a folder, and how large it is compared to the others.
pub fn emblem(filter: &Filter) -> (&'static Skin, f32) {
    match filter {
        Filter::All => (&data::POCKET_ALL, 1.0),
        Filter::Progress(Progress::Playing) => (&data::LINE_PLAY, 0.9),
        Filter::Progress(Progress::Finished) => (&data::LINE_CHECK, 0.9),
        Filter::Progress(Progress::Someday) => (&data::LINE_CLOCK, 0.9),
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
        let art = app.folder_art(index, false);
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
    if app.is_carousel() {
        let away = index as f32 - scroll;
        let far = away.abs().min(3.0);
        let s = 1.95 * (1.0 - 0.25 * far) * c;
        let x = page.area.center().0 + away.signum() * far * (116.0 - 12.0 * far) * c;
        let y = page.area.y + 68.0 * c;
        return (cell, (x - 32.2 * s, y - 28.0 * s), s);
    }
    let s = 1.28 * cell.w.min(cell.h) / 121.0;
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
            _ if app.is_wide() => tiles(app, p, t, c, now),
            Face::Carousel => carousel(app, p, t, c, now),
            _ => tiles(app, p, t, c, now),
        }
    }
    // What lies on top of the games is there already.
    if p.split == usize::MAX {
        p.foreground();
    }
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
    p.soft(mark.offset(0.0, 1.5 * c), round, 6.0 * c, SHADOW.alpha(0.16));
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
        p.stroke(frame, half, 3.0 * c, t.cursor.alpha(ring));
    }
}

/// Large folders in two rows, like on a HOME menu.
fn tiles(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::home(app);
    let scroll = app.rail.at(now);
    let chosen = app.filter;
    // Words and numbers grow with the folders, but never get too small to read.
    let words = |cell: &Rect| (cell.w.min(cell.h) / 121.0).clamp(0.76 * c, 1.8 * c);
    let goal = page.rect(0, 0.0);
    let own = words(&goal);
    let moves = app.regridding(now).is_some();
    let focused = app.dock.is_none();
    let lift = if focused { app.lift.at(now) } else { 0.24 };
    let clip = layout::tray(app);
    let before = p.clip(Rect { y: clip.y - 4.0 * c, h: clip.h + 6.0 * c, ..clip });
    let light = t.name == ThemeName::Light;
    // Only what is chosen lies on a plate. It glides from one folder to the next.
    let at = |index: usize| app.placed(index, &page, scroll, now);
    let (from, to) = (at(app.glide_from), at(chosen));
    let g = app.glide.at(now);
    let plate = Rect::new(mix(from.x, to.x, g), mix(from.y, to.y, g), to.w, to.h).inset(4.0 * c);
    let (side, k) = (to.w.min(to.h), words(&to));
    let shown = if focused { 1.0 } else { 0.0 };
    if shown > 0.0 {
        let round = (0.2 * side).min(24.0 * k);
        let shade = app.shade(now);
        p.soft(plate.offset(0.0, 3.0 * c), round, 15.0 * c, shade.alpha(0.42));
        let top = if light { Color::WHITE } else { t.panel.mix(shade, 0.12) };
        p.gradient(plate, round, top, top.mix(shade, if light { 0.1 } else { 0.22 }));
        p.stroke(plate.inset(-1.6 * c), round + 1.6 * c, 3.2 * c, t.cursor);
    }
    let name_at = |top: f32, high: f32, k: f32| top + (0.8 * high).min(high - 21.0 * k);
    p.quad_clip = clip;
    let mut badges = Vec::new();
    for stand in app.on_grid(&page, (app.filters.len(), chosen), scroll, now) {
        let Stand { index, cell, shows: here, .. } = stand;
        let (side, k) = (cell.w.min(cell.h), words(&cell));
        let on = index == chosen;
        let near = if on { lift * shown } else { 0.0 };
        let push = app.push(Action::Folder(index), now);
        // In a low cell it moves up, so the name stays below it.
        let above = name_at(0.0, cell.h, k) - 0.21 * side;
        let high = (0.46 * cell.h).min(above) - 0.02 * near * cell.h;
        let (x, y) = (cell.center().0, cell.y + high);
        let wide = 0.71 * side * (1.0 + 0.07 * near) * (1.0 - 0.06 * push);
        // It stands on the ground.
        let foot = Rect::new(x - 0.42 * wide, y + 0.27 * wide, 0.84 * wide, 0.1 * wide);
        let dark = if light { SHADOW.alpha(0.3) } else { Color::BLACK.alpha(0.5) };
        p.soft(foot, foot.h / 2.0, 7.0 * c, dark.alpha(dark.0[3] * here));
        stage::small_folder(app, p, index, (x, y), wide, near, here, now);
        let name = app.filter_label(index);
        let line =
            Rect::new(cell.x + 9.0 * c, name_at(cell.y, cell.h, k), cell.w - 18.0 * c, 16.0 * k);
        let ink = t.ink.alpha(if on { here } else { 0.78 * here });
        if moves {
            p.text_glide(12.6 * k, (12.6 * own, goal.w - 18.0 * c), line, ink, &name);
        } else {
            p.text_fit(12.6 * k, line, Align::Center, ink, &name);
        }
        badges.push((index, cell, here));
    }
    p.foreground();
    for (index, cell, here) in badges {
        let (side, k) = (cell.w.min(cell.h), words(&cell));
        let count = app.closed[index].count.to_string();
        let px = 10.6 * k;
        let wide = (p.fonts.width(px.round(), &count) + 9.0 * k).max(18.0 * k);
        let right = cell.center().0 + 0.36 * side;
        let badge = Rect::new(right - wide, cell.y + 0.13 * cell.h, wide, 18.0 * k);
        p.soft(badge.offset(0.0, 1.2 * k), 9.0 * k, 2.0 * k, Color::BLACK.alpha(0.24 * here));
        p.fill(badge, 9.0 * k, t.panel.alpha(t.panel.0[3] * here));
        let ink = t.ink.alpha(here);
        if moves {
            p.text_glide(px, (10.6 * own, f32::MAX), badge, ink, &count);
        } else {
            p.text_fit(px, badge, Align::Center, ink, &count);
        }
    }
    p.unclip(before);
}

/// One large folder with its neighbors, and its games right below.
fn carousel(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::home(app);
    let scroll = app.rail.at(now);
    let chosen = app.filter;
    let focused = app.dock.is_none();
    let alpha = 1.0;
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
    if focused {
        let long = p.fonts.width((20.0 * c).round(), &name).min(line.w);
        let under = Rect::new(line.center().0 - long / 2.0, line.y + 28.0 * c, long, 3.4 * c);
        p.fill(under, 1.7 * c, t.cursor.alpha(alpha));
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
        let key = art::small(&app.games[game].id);
        case(p, camera, m, alpha, &key, cover.as_ref());
    }
}

/// The place of a folder on the first page, from where it opens.
pub fn folder_rect(app: &App, index: usize) -> Rect {
    let (page, scroll) = (layout::home(app), app.rail.target());
    let (cell, (x, y), s) = folder_place(app, &page, index, scroll);
    if app.is_carousel() { Rect::new(x, y, 64.4 * s, 56.1 * s) } else { cell }
}

/// The games in an open folder.
pub fn games(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::grid(app);
    let scroll = app.scroll.at(now);
    // Beside the systems the games are there before the buttons get to them.
    let focus = if app.railed() { app.focus(now) } else { 1.0 };
    let grid = app.arrange() == Arrange::Grid;
    if !grid {
        let shown = app.arrival(0.0, now).1;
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
    // A case fills most of its slot.
    let fills = |cell: &Rect| cell.w.min(cell.h) * 0.8 / CASE;
    let at = |index: usize| app.placed(index, &page, scroll, now);
    let (from, to) = (at(app.glide_from), at(selected));
    let g = app.glide.at(now);
    let chosen = Rect::new(mix(from.x, to.x, g), mix(from.y, to.y, g), to.w, to.h);
    let count = app.shown_count();
    if count > 0 {
        let alpha = if focused { 1.0 } else { 0.35 };
        let (shift, shown) = app.arrival((selected / page.columns) as f32 - scroll, now);
        // As round as what is in it, and as high as it is wide.
        let side = chosen.w.min(chosen.h) - 1.0 * c;
        let (x, y) = chosen.center();
        let frame = Rect::new(x - side / 2.0 - 1.5 * c, y - side / 2.0, side + 3.0 * c, side);
        cursor(p, t, c, frame.offset(0.0, shift * 30.0 * c), alpha * focus * shown);
    }
    let camera = Camera { x: 0.0, y: 0.0, distance: 0.0, scale: 1.0 };
    let mut hearts = Vec::new();
    for Stand { index, line, cell, shows } in app.on_grid(&page, (count, selected), scroll, now) {
        let s = fills(&cell);
        let game = app.shown[index];
        let on = index == selected;
        let (cx, cy) = (cell.center().0 - 0.8 * s, cell.center().1 - 1.6 * s);
        let (shift, alpha) = app.arrival(line as f32 - scroll, now);
        let alpha = alpha * app.solid(game) * shows;
        let dy = shift * 30.0 * c;
        let lift = if on { lift * focus } else { 0.0 };
        let raise = 1.6 * lift;
        let scale = (1.0 + 0.04 * lift) * (1.0 - 0.08 * app.push(Action::Game(index), now));
        let rock = if on && focused && !app.prefs.reduced_motion && app.prefs.waves {
            let wave = (now * std::f64::consts::TAU / 4.8).sin() as f32;
            Mat4::rotate_y(0.10 * wave * lift) * Mat4::rotate_x(0.05 * wave * lift)
        } else {
            Mat4::IDENTITY
        };
        let at = Mat4::translate(cx, cy + dy - raise * s, 0.0)
            * Mat4::scale(s * scale)
            * rock
            * LEAN
            * Mat4::translate(-CASE / 2.0, -CASE / 2.0, 0.0);
        let id = app.games[game].id.clone();
        let cover = app.cover(game, false);
        let key = art::small(&id);
        case(p, camera, at, alpha, &key, cover.as_ref());
        if app.is_favorite(&id) {
            hearts.push((cx + 23.0 * s, cy + dy + (22.0 - raise) * s, s, alpha));
        }
    }
    p.foreground();
    for (x, y, s, alpha) in hearts {
        let spot =
            |half: f32| Rect::new(x - half * s, y - half * s, 2.0 * half * s, 2.0 * half * s);
        p.soft(spot(7.4).offset(0.0, 0.8 * s), 7.4 * s, 2.0 * s, Color::BLACK.alpha(0.25 * alpha));
        p.fill(spot(7.4), 7.4 * s, Color::WHITE.alpha(alpha));
        p.fill(spot(5.7), 5.7 * s, HEART.alpha(alpha));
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
    let glow = t.cursor;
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
        _ if closed && (app.is_wide() || app.is_carousel()) => String::new(),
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
        p.quiet_fit(small, rest, Align::Left, t.muted.alpha(shown), &count);
    }
    for (index, (key, label)) in app.actions().into_iter().enumerate() {
        if label.is_empty() {
            let (x, y) = layout::action(app, index).center();
            let half = 14.0 * c;
            let disc = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
            let look = (Color::hex(Dock::Keyboard.color()), Dock::Keyboard.icon(), 15.0);
            bubble(p, c, disc, look, app.push(Action::Dock(Dock::Keyboard), now));
            continue;
        }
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
    if app.is_wide() && !items.is_empty() {
        let (first, last) = (layout::dock(app, 0), layout::dock(app, items.len() - 1));
        let y = layout::primary(app).center().1;
        let plate = Rect::new(
            first.x - 4.0 * c,
            y - 23.0 * c,
            last.x + last.w - first.x + 8.0 * c,
            46.0 * c,
        );
        p.soft(plate.offset(0.0, 2.0 * c), 23.0 * c, 7.0 * c, SHADOW.alpha(0.18));
        p.fill(plate, 23.0 * c, t.panel.alpha(0.78));
    }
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
        p.stroke(frame, frame.h / 2.0, 2.8 * c, t.cursor.alpha(shown));
    }
    back_in(app, p, t, c, now);
    let Some(verb) = app.verb() else { return };
    // It gives way under the thumb and springs back.
    let push = app.push(Action::Primary, now);
    let button = layout::primary(app).scaled(1.0 - 0.05 * push).offset(0.0, 1.6 * push * c);
    let round = button.h / 2.0;
    p.soft(button.offset(0.0, 2.4 * (1.0 - push) * c), round, 5.0 * c, t.accent.alpha(0.34));
    let top = t.accent.mix(Color::WHITE, 0.24 - 0.16 * push);
    p.gradient(button, round, top, t.accent.mix(Color::BLACK, 0.1 * push));
    hub::gleam(p, button, 0.7);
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

/// The game that waits. A finger brings it back.
fn back_in(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let (Some(rect), Some(game)) = (layout::back_in(app), app.session_game()) else { return };
    let rect = rect.scaled(1.0 - 0.05 * app.push(Action::BackIn, now));
    let round = rect.h / 2.0;
    p.soft(rect.offset(0.0, 2.0 * c), round, 7.0 * c, SHADOW.alpha(0.18));
    p.fill(rect, round, t.panel.alpha(0.9));
    p.stroke(rect, round, 1.6 * c, t.accent);
    let side = rect.h - 10.0 * c;
    let place = Rect::new(rect.x + 9.0 * c, rect.y + 5.0 * c, side, side);
    let cover = app.cover(game, false);
    let key = art::small(&app.games[game].id);
    p.art(&key, cover.as_ref(), place, 8.0 * c, 1.0);
    let left = place.x + side + 8.0 * c;
    let line = Rect::new(left, rect.y + 5.0 * c, rect.x + rect.w - left - 12.0 * c, 16.0 * c);
    p.text_fit(12.2 * c, line, Align::Left, t.accent, "Jump back in");
    let name = app.names[game].clone();
    p.quiet_fit(10.4 * c, line.offset(0.0, 14.5 * c), Align::Left, t.muted, &name);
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
        depth: 24.0,
        radius: 30.0,
        edge: 8.0,
        color: Color::hex(0xf1f5f8),
        gloss: 0.6,
        ..Soft::PLAIN
    };
    // Twice as fine as the grid, so that the recess is half as deep.
    let at = at * Mat4::scale(0.5);
    let whole = 2.0 * CASE;
    let inset = 6.0;
    let mouth = whole - 2.0 * inset;
    let round = 21.0;
    let cut = Cut {
        corners: [30.0; 4],
        well: Some([inset, inset, mouth, mouth]),
        round,
        ..Cut::default()
    };
    p.mold(&mut object, &at, (whole, whole), soft, cut);
    let side = mouth - 2.0 * GAP;
    if let Some(paint) = p.art_paint(key, art, 1.0, 0.0) {
        object.gloss = 0.6;
        let middle = at * Mat4::translate(CASE, CASE, 0.0);
        object.over = Some(0.0);
        object.well = Some(Well { at: middle, size: (mouth, mouth), round });
        let at = at * Mat4::translate(inset + GAP, inset + GAP, 0.2 - WELL);
        p.plane(&mut object, &at, (side, side), false, paint, Color::WHITE);
    }
    p.finish(object);
}

/// The apps in an open folder. They look like the games.
pub fn apps(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::apps(app);
    let scroll = app.app_scroll.at(now);
    let focus = if app.railed() { app.focus(now) } else { 1.0 };
    let clip = layout::tray(app);
    p.quad_clip = clip;
    let before = p.clip(clip);
    let shown = app.apps_shown();
    let focused = app.dock.is_none();
    let camera = Camera { x: 0.0, y: 0.0, distance: 0.0, scale: 1.0 };
    let unit = app.unit_at(layout::app_unit(app, &page), now);
    let moves = app.regridding(now).is_some();
    let mut names = Vec::new();
    let all = app.on_grid(&page, (shown.len(), app.app_selected), scroll, now);
    for Stand { index, line, cell, shows } in all {
        let entry = shown[index];
        let on = index == app.app_selected;
        let lift = if on { app.lift.at(now) * focus } else { 0.0 };
        let (shift, new) = app.arrival(line as f32 - scroll, now);
        let new = new * shows;
        let cell = cell.offset(0.0, shift * 30.0 * c);
        let push = app.push(Action::App(index), now);
        let (cx, cy) = (cell.center().0, cell.y + 0.42 * cell.h);
        if on && focused {
            cursor(p, t, c, cell.inset(2.4 * c), focus * new * lift.max(0.4));
        }
        let at = Mat4::translate(cx, cy - 2.0 * lift * c, 0.0)
            * Mat4::scale(unit * (1.0 - 0.08 * push))
            * LEAN
            * Mat4::translate(-CASE / 2.0, -CASE / 2.0, 0.0);
        let icon = app.app_icon(entry);
        let key = format!("app:{}", app.apps[entry].package);
        case(p, camera, at, new, &key, icon.as_ref());
        let line =
            Rect::new(cell.x + 3.0 * c, cell.y + cell.h - 18.5 * c, cell.w - 6.0 * c, 14.0 * c);
        names.push((line, t.ink.alpha(new), app.apps[entry].label.clone()));
    }
    p.foreground();
    for (line, ink, name) in names {
        if moves {
            p.text_glide(10.8 * c, (10.8 * c, page.cell.0 - 6.0 * c), line, ink, &name);
        } else {
            p.text_fit(10.8 * c, line, Align::Center, ink, &name);
        }
    }
    if shown.is_empty() {
        let text = if app.apps_ready { "No apps here" } else { "Loading your apps" };
        p.text_fit(14.0 * c, layout::tray(app), Align::Center, t.ink, text);
    }
    p.unclip(before);
}

impl App {
    /// The page that shows on the lower screen, also while a game goes in.
    pub(crate) fn lower_page(&self) -> View {
        match self.view {
            // Whoever watches the machines comes back to the settings.
            View::Ritual { .. } if self.is_rehearsing() => View::Tab(Tab::Settings),
            View::Ritual { .. } => self.page(),
            view => view,
        }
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
        if self.is_out(index) {
            return format!("{}, on a card that is out", game.system);
        }
        format!("{}, {}", game.system, self.play_line(&game.id))
    }
}

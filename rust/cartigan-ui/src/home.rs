//! The pages of the lower screen that R370 had: the folders, an open folder and the bar.

use std::sync::Arc;

use crate::app::{App, CLOSING, Dock, Filter, OPENING, View};
use crate::art::Image;
use crate::geometry::{Mat4, Rect};
use crate::layout::{self, Page};
use crate::media::sign;
use crate::paint::{Align, Camera, Paint, Painter};
use crate::prefs::Arrange;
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

fn folder_place(page: &Page, index: usize, scroll: f32, c: f32) -> (Rect, (f32, f32)) {
    let cell = page.rect(index, scroll);
    (cell, (cell.x + (cell.w - 64.4 * c) / 2.0, cell.y + 9.8 * c))
}

/// The closed folders.
pub fn folders(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::home(app);
    let scroll = app.scroll.at(now);
    let before = p.clip(page.area.inset(-16.0 * c));
    let focused = app.dock.is_none();
    let chosen = app.filter;
    let lift = if focused { app.lift.at(now) } else { 0.24 };
    // They come back while a folder closes, and the one that closes follows by itself.
    let closing = match app.flight(now) {
        Some((t, false)) => t * CLOSING as f32 * 1000.0,
        _ => f32::MAX,
    };
    let alpha = phase(closing, 130.0, 318.0);
    let flying = closing < CLOSING as f32 * 1000.0;
    if focused && !flying {
        let (from, to) = (page.rect(app.glide_from, scroll), page.rect(chosen, scroll));
        let g = app.glide.at(now);
        // It stretches a little on its way.
        let pull = (g * std::f32::consts::PI).sin() * 0.05;
        let x = mix(from.x, to.x, g) + (to.w - 64.4 * c) / 2.0;
        let y = mix(from.y, to.y, g) + 9.8 * c;
        let skin = by_theme(t, [&data::FOCUS_LIGHT, &data::FOCUS_DARK, &data::FOCUS_BLACK]);
        let [dx, dy, w, h] = skin.at;
        let frame = Rect::new(x + dx * c, y + dy * c, w * c, h * c).scaled(1.0 + pull);
        p.skin_in(skin, frame, Color::WHITE);
    }
    for index in page.range(app.filters.len(), scroll) {
        let (cell, file) = folder_place(&page, index, scroll, c);
        let on = index == chosen;
        let out = if on { lift } else { 0.0 };
        if !(on && flying) {
            folder(app, p, c, index, file, Fold { chosen: on, out, alpha, ..REST });
        }
        let name = app.filter_label(index);
        let px = 12.38 * c;
        let room = cell.w - 2.0 * c;
        let line = Rect::new(cell.x + c, cell.y + 74.1 * c, room, 17.6 * c);
        let mut ink = t.ink;
        if on && focused {
            let g = lift.min(1.0);
            let name = p.fonts.fit(px, &name, room - 8.0 * c);
            let w = p.fonts.width(px, &name) + 8.4 * c;
            let w = w * mix(0.7, 1.0, g);
            let pill = Rect::new(cell.center().0 - w / 2.0, line.y, w, line.h);
            let shadow = Color([0.0, 0.302, 0.298, 0.2 * alpha * g]);
            p.soft(pill.offset(0.0, 1.5 * c), 8.8 * c, 2.7 * c, shadow);
            p.fill(pill, 8.8 * c, t.accent.alpha(alpha * g));
            ink = t.ink.mix(t.on_accent, g);
        } else if t.name != ThemeName::Light {
            p.text_fit(
                px,
                line.offset(0.0, c),
                Align::Center,
                Color::BLACK.alpha(0.8 * alpha),
                &name,
            );
        }
        p.text_fit(px, line.inset(4.0 * c), Align::Center, ink.alpha(alpha), &name);
    }
    p.unclip(before);
}

/// Everything that a folder does while it opens or closes, by R370's clock.
struct Flight {
    /// Milliseconds since it began to open. Runs back to 0 while it closes.
    ms: f32,
    /// Where the folder is.
    file: (f32, f32),
}

fn flight(app: &App, c: f32, now: f64) -> Option<Flight> {
    let (t, opening) = app.flight(now)?;
    let ms = if opening { t * OPENING as f32 } else { (1.0 - t) * CLOSING as f32 } * 1000.0;
    let page = layout::home(app);
    Some(Flight { ms, file: folder_place(&page, app.filter, app.home_scroll, c).1 })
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
    let small = Rect::new(flight.file.0, flight.file.1, 64.4 * c, 56.1 * c);
    let between = |a: f32, b: f32| mix(a, b, grow);
    let sheet = Rect::new(
        between(small.x, area.x),
        between(small.y, area.y + 6.0 * c),
        between(small.w, area.w),
        between(small.h, area.h - 10.0 * c),
    );
    p.gradient(sheet, 12.0 * c, plane.mix(Color::WHITE, 0.3).alpha(glow), plane.alpha(glow));
    folder(app, p, c, app.filter, flight.file, fold);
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
    for index in page.range(app.filters.len(), app.home_scroll) {
        if index == app.filter {
            continue;
        }
        let (cell, (x, y)) = folder_place(&page, index, app.home_scroll, c);
        let file = (cx + (x - cx) * scale, cy + (y - cy) * scale);
        folder(app, p, c, index, file, Fold { alpha: 1.0 - away, scale, ..REST });
        let line = Rect::new(cell.x, cell.y + 74.1 * c, cell.w, 17.6 * c);
        let name = app.filter_label(index);
        p.text_fit(12.38 * c, line, Align::Center, t.ink.alpha(1.0 - away), &name);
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

/// The games or apps of a folder that is closing.
pub fn returning(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    if app.flight(now).is_some() {
        if matches!(app.filters[app.filter], Filter::Media | Filter::Android) {
            apps(app, p, t, c, now);
        } else {
            games(app, p, t, c, now);
        }
    }
}

/// The games in an open folder.
pub fn games(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::grid(app);
    let closing = app.flight(now).is_some_and(|(_, opening)| !opening);
    let scroll = if closing { app.grid_scroll } else { app.scroll.at(now) };
    let flight = flight(app, c, now);
    let ms = flight.as_ref().map_or(f32::MAX, |flight| flight.ms);
    if let Some(flight) = &flight {
        if !closing {
            leaving(app, p, t, c, flight.ms);
        }
        flying_folder(app, p, c, flight);
    }
    if app.arrange() != Arrange::Grid {
        let shown = phase(ms, 150.0, 330.0);
        if shown > 0.0 {
            sheets::arranged(app, p, t, c, now, shown);
        }
        return;
    }
    let s = page.cell.0 / 96.1;
    let clip = page.area.inset(-10.0 * c).intersect(&Rect::new(0.0, 0.0, p.size.0, page.area.h));
    p.quad_clip = clip;
    let before = p.clip(clip);
    let selected = app.selected;
    let lift = app.lift.at(now);
    let focused = app.dock.is_none();
    let settled = phase(ms, 211.0, 305.0);
    // The plate and the name travel with the choice.
    let (from, to) = (page.rect(app.glide_from, scroll), page.rect(selected, scroll));
    let g = app.glide.at(now);
    let chosen = Rect::new(mix(from.x, to.x, g), mix(from.y, to.y, g), to.w, to.h);
    let count = app.shown_count();
    if count > 0 && settled > 0.0 {
        let plate = Rect::new(chosen.x + 18.2 * s, chosen.y + 15.7 * s, 59.8 * s, 74.9 * s);
        let shadow = Color([0.0, 0.2, 0.3, 0.22 * settled]);
        p.soft(plate.offset(0.0, 1.5 * c), 12.0 * s, 4.0 * c, shadow);
        let color =
            if focused { Color::hex(0x00c6da) } else { Color::hex(0x00c6da).mix(t.panel, 0.45) };
        p.fill(plate, 12.0 * s, color.alpha(settled));
        let line = Rect::new(plate.x, plate.y + 58.0 * s, plate.w, 16.0 * s);
        p.text_fit(10.8 * s, line, Align::Center, Color::hex(0x003846).alpha(settled), "Start");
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
        let (cx, cy) = (cell.x + (20.7 + CASE / 2.0) * s, cell.y + (19.9 + CASE / 2.0) * s);
        let [dx, dy, mut scale, turn, alpha] = match middle {
            Some((x, y)) => journey(ms, on, (x - cx, y - cy), (page.area.w, page.area.h), c),
            None => [0.0, 0.0, 1.0, 0.0, 1.0],
        };
        let raise = if on { 3.3 * lift } else { 0.0 };
        if on {
            scale *= 1.0 + 0.03 * lift;
        }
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
            hearts.push((cell.x + 69.6 * s, cell.y + (69.2 - raise) * s, settled.min(alpha)));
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
        let line = Rect::new(page.area.x, page.area.h * 0.45, page.area.w, 24.0 * c);
        let text = match app.filters[app.filter] {
            Filter::Search => "No game has that in its title",
            _ => "No games here yet",
        };
        p.text_fit(14.0 * c, line, Align::Center, t.ink, text);
    } else if settled > 0.0 {
        let name = app.game_name().to_owned();
        let x = chosen.x + 48.1 * s;
        bubble(p, t, c, (x, chosen.y + 12.4 * s), &name, settled);
    }
    p.unclip(before);
}

/// A name with a pointer below it.
fn bubble(p: &mut Painter, t: &Theme, c: f32, (x, bottom): (f32, f32), name: &str, alpha: f32) {
    let px = 11.93 * c;
    let name = p.fonts.fit(px, name, 190.0 * c);
    let w = p.fonts.width(px, &name) + 19.8 * c;
    let left = (x - w / 2.0).clamp(8.0 * c, (p.size.0 - 8.0 * c - w).max(8.0 * c));
    // It stays on the screen above the first row.
    let pill = Rect::new(left, (bottom - 17.8 * c).max(2.0 * c), w, 17.8 * c);
    p.soft(pill.offset(0.0, 1.4 * c), 8.6 * c, 4.0 * c, Color([0.0, 0.12, 0.2, 0.22 * alpha]));
    p.diamond((x, pill.y + pill.h), 4.4 * c, t.panel.alpha(alpha));
    p.fill(pill, 8.6 * c, t.panel.alpha(alpha));
    p.text_fit(px, pill, Align::Center, t.ink.alpha(alpha), &name);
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
    for plane in data::TILE.planes {
        let Some(picture) = plane.picture else { continue };
        let paint = Paint::Skin(picture);
        let at = at * plane.matrix();
        let depth = p.plane(&mut object, &at, plane.size, plane.cull, paint, Color::WHITE);
        if plane.name == "case-face" {
            object.over = Some(depth);
            let inset = 2.6;
            let side = CASE - 2.0 * inset;
            if let Some(paint) = p.art_paint(key, art, 1.0, 6.9) {
                let at = at * Mat4::translate(inset, inset, 0.2);
                p.plane(&mut object, &at, (side, side), false, paint, Color::WHITE);
            }
            object.over = None;
        }
    }
    p.finish(object);
}

/// The apps in an open folder. They look like the games.
pub fn apps(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::apps(app);
    let scroll = app.page_scroll.at(now);
    let flight = flight(app, c, now);
    let ms = flight.as_ref().map_or(f32::MAX, |flight| flight.ms);
    if let Some(flight) = &flight {
        if app.flight(now).is_some_and(|(_, opening)| opening) {
            leaving(app, p, t, c, flight.ms);
        }
        flying_folder(app, p, c, flight);
    }
    let clip = Rect::new(0.0, 0.0, p.size.0, page.area.h);
    p.quad_clip = clip;
    let before = p.clip(clip);
    let shown = app.apps_shown();
    let settled = phase(ms, 211.0, 305.0);
    let focused = app.dock.is_none();
    let middle = flight.as_ref().map(|f| (f.file.0 + 32.2 * c, f.file.1 + 19.0 * c));
    let camera = Camera { x: 0.0, y: 0.0, distance: 0.0, scale: 1.0 };
    let mut names = Vec::new();
    for index in page.range(shown.len(), scroll) {
        let cell = page.rect(index, scroll);
        let entry = shown[index];
        let on = index == app.app_selected;
        let lift = if on { app.lift.at(now) } else { 0.0 };
        let (cx, cy) = (cell.center().0, cell.y + 32.0 * c);
        if on && focused {
            let plate = Rect::new(cx - 34.0 * c, cell.y - c, 68.0 * c, 80.0 * c);
            p.fill(plate, 12.0 * c, Color::hex(0x00c6da).alpha(settled * lift));
        }
        let [dx, dy, scale, turn, alpha] = match middle {
            Some((x, y)) => journey(ms, on, (x - cx, y - cy), (page.area.w, page.area.h), c),
            None => [0.0, 0.0, 1.0, 0.0, 1.0],
        };
        let at = Mat4::translate(cx + dx, cy + dy - 2.0 * lift * c, 0.0)
            * Mat4::scale(c * 0.95 * scale)
            * Mat4::rotate_z(turn.to_radians())
            * LEAN
            * Mat4::translate(-CASE / 2.0, -CASE / 2.0, 0.0);
        let icon = app.app_icon(entry);
        let key = format!("app:{}", app.apps[entry].package);
        case(p, camera, at, alpha, &key, icon.as_ref());
        let line = Rect::new(cell.x + 3.0 * c, cell.y + 63.0 * c, cell.w - 6.0 * c, 15.0 * c);
        let ink = if on && focused { Color::hex(0x003846) } else { t.ink };
        names.push((line, ink.alpha(settled), app.apps[entry].label.clone()));
    }
    p.foreground();
    for (line, ink, name) in names {
        p.text_fit(10.8 * c, line, Align::Center, ink, &name);
    }
    if shown.is_empty() {
        let line = Rect::new(page.area.x, page.area.h * 0.45, page.area.w, 24.0 * c);
        p.text_fit(14.0 * c, line, Align::Center, t.ink, "Loading your apps");
    }
    p.unclip(before);
}

fn dock_skin(item: Dock) -> Result<&'static Skin, &'static Skin> {
    Err(match item {
        Dock::Profile => return Ok(&data::DOCK_PROFILE),
        Dock::Music => return Ok(&data::DOCK_MUSIC),
        Dock::Browser => return Ok(&data::DOCK_BROWSER),
        Dock::Trophies => return Ok(&data::DOCK_TROPHIES),
        Dock::Quick => &data::LINE_QUICK,
        Dock::Keyboard => &data::LINE_KEYBOARD,
        Dock::Settings => &data::LINE_SETTINGS,
        Dock::Edit => &data::LINE_EDIT,
        Dock::Back => &data::LINE_BACK,
        Dock::Folders => &data::LINE_DOWN,
        Dock::Layout => &data::LINE_SHELF,
        Dock::More => &data::LINE_MORE,
    })
}

/// The bar at the bottom.
pub fn dock(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let bar = layout::bar_area(app);
    let round = 14.56 * c;
    let shadow = Color([0.086, 0.224, 0.278, 0.29]);
    p.soft(bar.offset(0.0, 3.64 * c), round, 7.28 * c, shadow);
    p.fill(bar.offset(0.0, 2.37 * c), round, t.edge);
    p.fill(bar, round, t.panel);
    p.stroke(bar, round, 0.8 * c, t.edge.alpha(0.55));
    let items = app.dock_items();
    // The buttons change places while a folder opens or closes.
    let fresh = app.flight(now).map_or(1.0, |(t, _)| ease_out(t * 2.2));
    let solid = Color::WHITE.alpha(fresh);
    let ink = t.ink.alpha(fresh);
    let slide = 5.0 * c * (1.0 - fresh);
    for (index, item) in items.iter().enumerate() {
        let slot = layout::dock(app, index).offset(slide, 0.0);
        let (cx, cy) = slot.center();
        let focused = app.dock == Some(index);
        if *item == Dock::Folders {
            let (icon, _) = emblem(&app.filters[app.filter]);
            let tint = app.folder_color(app.filter).mix(t.ink, 0.35).alpha(fresh);
            let side = 18.5 * c;
            p.icon(icon, Rect::new(slot.x + 6.0 * c, cy - side / 2.0, side, side), tint);
            let count = app.closed[app.filter].count.to_string();
            let px = 11.0 * c;
            let w = (p.fonts.width(px, &count) + 10.6 * c).max(18.9 * c);
            let pill = Rect::new(slot.x + slot.w - 7.0 * c - w, cy - 9.45 * c, w, 18.9 * c);
            p.stroke(pill, 9.45 * c, c, Color::hex(0x9cc7f0).alpha(fresh));
            p.text_fit(px, pill, Align::Center, ink, &count);
            let down = Rect::new(pill.x - 37.0 * c, cy - 8.0 * c, 16.0 * c, 16.0 * c);
            p.icon(&data::LINE_DOWN, down, ink);
            let left = slot.x + 27.5 * c;
            let name = Rect::new(left, slot.y, down.x - left - 2.0 * c, slot.h);
            p.text_fit(14.2 * c, name, Align::Left, ink, &app.filter_label(app.filter));
            if focused {
                p.stroke(slot.inset(3.0 * c), 11.0 * c, 2.0 * c, t.ink);
            }
            continue;
        }
        let ring = match dock_skin(*item) {
            Ok(square) => {
                p.skin(square, cx - 24.0 * c, cy - 24.0 * c, c, solid);
                20.7 * c
            }
            Err(_) if *item == Dock::More => {
                for place in [-1.0, 0.0, 1.0] {
                    let dot =
                        Rect::new(cx + (place * 6.0 - 2.2) * c, cy - 2.2 * c, 4.4 * c, 4.4 * c);
                    p.fill(dot, 2.2 * c, ink);
                }
                19.0 * c
            }
            Err(line) => {
                let half = 10.9 * c;
                p.icon(line, Rect::new(cx - half, cy - half, 2.0 * half, 2.0 * half), ink);
                19.0 * c
            }
        };
        if focused {
            let frame = Rect::new(cx - ring, cy - ring, 2.0 * ring, 2.0 * ring);
            p.stroke(frame, 11.0 * c, 2.0 * c, t.ink);
        }
    }
    if let Some(index) = app.dock {
        let slot = layout::dock(app, index);
        let label = items[index].label();
        let px = 12.4 * c;
        let w = p.fonts.width(px, label) + 15.0 * c;
        let x = (slot.center().0 - w / 2.0).clamp(4.0 * c, p.size.0 - w - 4.0 * c);
        let tip = Rect::new(x, bar.y - 23.0 * c, w, 21.0 * c);
        p.fill(tip, 10.5 * c, t.ink);
        p.text_fit(px, tip, Align::Center, t.panel, label);
    }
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
}

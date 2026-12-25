//! The pages of the lower screen that R370 had: the folders, an open folder and the bar.

use std::sync::Arc;

use crate::app::{App, Button, Dock, Filter, Screen, Tab, View};
use crate::art::Image;
use crate::geometry::{Mat4, Rect};
use crate::hub::{self, CURSOR, bubble};
use crate::layout::{self, Action, Page};
use crate::media::sign;
use crate::paint::{Align, Camera, Painter, Soft};
use crate::prefs::{Arrange, Face, Progress};
use crate::sheets;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage;
use crate::theme::{Color, Theme, ThemeName};
use crate::tween::{ease_back, mix};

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

/// What the folders and games stand on: a plain matte surface with some light from above and a
/// breath of the chosen folder's color. The wallpaper stays on the upper screen.
pub fn floor(app: &mut App, p: &mut Painter, t: &Theme, now: f64) {
    let (w, h) = p.size;
    let shade = app.shade(now);
    let whole = Rect::new(0.0, 0.0, w, h);
    let (top, low) = match t.name {
        ThemeName::Light => {
            (Color::hex(0xfbfdfe), Color::hex(0xf0f6f8).mix(shade.mix(Color::WHITE, 0.45), 0.3))
        }
        ThemeName::Dark => (Color::hex(0x17273f), Color::hex(0x0c1830).mix(shade, 0.12)),
        ThemeName::Amoled => (Color::BLACK, Color::BLACK.mix(shade, 0.1)),
    };
    p.gradient(whole, 0.0, top, low);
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

/// Frosted glass behind the title and behind the bubbles.
fn glass(p: &mut Painter, t: &Theme, c: f32, rect: Rect) {
    let round = rect.h / 2.0;
    let light = t.name == ThemeName::Light;
    let dark = if light { Color::hex(0x0b3f58).alpha(0.16) } else { Color::BLACK.alpha(0.36) };
    p.soft(rect.offset(0.0, 2.0 * c), round, 8.0 * c, dark);
    let pale = if light { 0.74 } else { 0.66 };
    p.gradient(rect, round, t.panel.mix(Color::WHITE, 0.06).alpha(pale), t.panel.alpha(pale + 0.1));
    let rim = Color::WHITE.alpha(if light { 0.95 } else { 0.16 });
    p.stroke(rect.inset(0.6 * c), round - 0.6 * c, 1.2 * c, rim);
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

/// How far down its cell a folder stands, and how high the shelf below it is, in cells.
const STAND: f32 = 0.755;
const PLANK: f32 = 0.165;
/// How wide a folder is.
const BODY: f32 = 0.69;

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

/// Folders that stand on two shelves. The chosen one steps forward, its neighbors make room, and all
/// of them lean while the shelves slide by.
fn tiles(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::home(app);
    let scroll = app.rail.at(now);
    let chosen = app.filter;
    let still = app.prefs.reduced_motion;
    if app.shelves.1 + 1 != app.pictures {
        // The page wasn't there a moment ago, so the folders drop onto their shelves.
        app.shelves.0 = if still { f64::MIN } else { now };
        app.animate_screen(Screen::Lower, now, 0.9);
    }
    app.shelves.1 = app.pictures;
    let landing = now - app.shelves.0;
    let focused = app.dock.is_none();
    let bright = if focused { 1.0 } else { 0.45 };
    let clip = layout::tray(app);
    let before = p.clip(Rect { y: clip.y - 8.0 * c, h: clip.h + 14.0 * c, ..clip });
    // The mark on the folder before fades while the next one comes forward.
    let from = app.glide_from;
    let g = if from == chosen { 1.0 } else { app.glide.at(now).clamp(0.0, 1.0) };
    let hop = ease_back(app.lift.at(now)) * bright;
    let weight = |index: usize| {
        if index == chosen {
            hop
        } else if index == from {
            (1.0 - g) * bright
        } else {
            0.0
        }
    };
    let rows = page.columns;
    let aside = |index: usize| {
        let push = |of: usize| {
            let far = (index / rows) as f32 - (of / rows) as f32;
            let same = index % rows == of % rows && index != of;
            if same { far.signum() * weight(of) * 13.0 * c / far.abs() } else { 0.0 }
        };
        push(chosen) + if from == chosen { 0.0 } else { push(from) }
    };
    // How fast the shelves slide, in cells per second.
    let speed = if still { 0.0 } else { (app.rail.at(now) - app.rail.at(now - 0.02)) / 0.02 };
    let lean = (2.6 * speed).clamp(-9.0, 9.0);
    let shade = app.shade(now);
    let tall = PLANK * page.cell.1;
    for row in 0..rows {
        let cell = page.rect(row, 0.0);
        let glow = (0..2).find_map(|turn| {
            let index = [chosen, from][turn];
            let own = index % rows == row && weight(index) > 0.01;
            let x = page.rect(index, scroll).center().0;
            own.then(|| (x, shade, weight(index).min(1.0)))
        });
        plank(p, (t, c), 0.0, (cell.y + STAND * page.cell.1, tall), glow);
    }
    p.quad_clip = Rect { y: clip.y - 8.0 * c, h: clip.h + 8.0 * c, ..clip };
    let range = page.range(app.filters.len(), scroll);
    // The chosen one comes last, in front of its neighbors.
    let order =
        range.clone().filter(|i| *i != chosen).chain(range.clone().filter(|i| *i == chosen));
    for index in order {
        let cell = page.rect(index, scroll);
        let near = weight(index);
        let push = app.push(Action::Folder(index), now);
        let across = ((cell.center().0 - page.area.x) / page.cell.0).max(0.0);
        // Falls, touches down and springs back a little.
        let wait = 0.045 * f64::from(across + 1.5 * (index % rows) as f32);
        let (fall, hit, shown) = landed(((landing - wait) / 0.42) as f32);
        let foot = (cell.center().0 + aside(index), cell.y + (STAND + 0.012 * near) * cell.h);
        let wide = BODY * cell.w * (1.0 + 0.2 * near);
        shadow(p, t, c, foot, wide, (near, shown));
        // Now and then a breath goes through all of them, from the left to the right.
        let breath = if still || !app.prefs.waves {
            0.0
        } else {
            let place = (now * 0.32 - 0.09 * f64::from(across)).rem_euclid(3.0) as f32;
            if place < 1.0 { (place * std::f32::consts::PI).sin().powi(2) } else { 0.0 }
        };
        let stand = stage::Stand {
            foot: (foot.0, foot.1 - (46.0 * fall + 2.6 * breath * (1.0 - near)) * c),
            width: wide,
            lift: near,
            lean: lean + 7.0 * fall,
            squash: 0.1 * push + 0.09 * hit,
            shown,
        };
        stage::small_folder(app, p, index, stand, now);
    }
    p.foreground();
    for index in range {
        let cell = page.rect(index, scroll);
        let near = weight(index).clamp(0.0, 1.0);
        // While the bubbles have the buttons, no name is marked.
        let mark = if focused { near } else { 0.0 };
        let x = cell.center().0 + 0.4 * aside(index);
        // Its name is on a tag at the edge of the shelf.
        let name = app.filter_label(index);
        let px = mix(12.2, 13.2, mark) * c;
        let long = p.fonts.width(px.round(), &name).min(cell.w - 22.0 * c);
        let y = cell.y + STAND * cell.h + 3.0 * c + tall / 2.0;
        let high = 18.0 * c;
        let tag = Rect::new(x - long / 2.0 - 8.0 * c, y - high / 2.0, long + 16.0 * c, high);
        if mark > 0.0 {
            p.soft(tag.offset(0.0, 1.5 * c), high / 2.0, 5.0 * c, shade.alpha(0.5 * mark));
            p.fill(tag, high / 2.0, t.accent.alpha(mark));
        }
        let line = Rect::new(tag.x + 8.0 * c, tag.y, long + c, tag.h);
        p.text_fit(px, line, Align::Center, t.ink.mix(t.on_accent, mark), &name);
        // How many games are in it.
        let count = app.closed[index].count.to_string();
        let px = 10.4 * c;
        let wide = (p.fonts.width(px.round(), &count) + 9.0 * c).max(18.0 * c);
        let body = BODY * cell.w * (1.0 + 0.2 * near);
        let right = cell.center().0 + aside(index) + 0.5 * body;
        let top = cell.y + STAND * cell.h - (0.76 + 0.12 * near) * body;
        let badge = Rect::new(right - wide, top, wide, 18.0 * c);
        p.soft(badge.offset(0.0, 1.2 * c), 9.0 * c, 2.0 * c, Color::BLACK.alpha(0.24));
        p.fill(badge, 9.0 * c, t.panel);
        p.text_fit(px, badge, Align::Center, t.ink, &count);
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

/// The place of a folder on the first page, from where it opens.
pub fn folder_rect(app: &App, index: usize) -> Rect {
    let (page, scroll) = (layout::home(app), app.rail.target());
    let (cell, (x, y), s) = folder_place(app, &page, index, scroll);
    if app.prefs.face == Face::Carousel { Rect::new(x, y, 64.4 * s, 56.1 * s) } else { cell }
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
    let focused = app.dock.is_none();
    let count = app.shown_count();
    let shelf = Ledge::new(app, &page, now);
    let shade = app.shade(now);
    // All shelves are there, also those that nothing stands on yet.
    let tall = 11.0 * c;
    for row in 0..=(page.visible.ceil() as usize + 1) {
        let row = scroll.floor() + row as f32 - 1.0;
        if row < 0.0 {
            continue;
        }
        let y = page.area.y + (row - scroll) * page.cell.1 + GAME_STAND * page.cell.1;
        let glow = (count > 0 && (selected / page.columns) as f32 == row)
            .then(|| (page.rect(selected, scroll).center().0, shade, shelf.lift * focus));
        plank(p, (t, c), clip.x, (y, tall), glow);
    }
    // A case fills most of its slot.
    let s = (page.cell.0 * 0.8).min(page.cell.1 * 0.74) / CASE;
    let camera = Camera { x: 0.0, y: 0.0, distance: 0.0, scale: 1.0 };
    let mut hearts = Vec::new();
    let mut chosen = None;
    let range = page.range(count, scroll);
    // The chosen game comes last, so it passes over the others.
    let order = range.clone().filter(|i| *i != selected).chain(range.filter(|i| *i == selected));
    for index in order {
        let cell = page.rect(index, scroll);
        let game = app.shown[index];
        let near = shelf.weight(index) * focus;
        let (shift, alpha) = app.arrival((index / page.columns) as f32 - scroll, now);
        let scale = s * (1.0 + 0.16 * near);
        let foot = (
            cell.center().0 + focus * shelf.aside(index) * c,
            cell.y + (GAME_STAND + 0.02 * near) * cell.h + 26.0 * shift * c,
        );
        let wide = CASE * scale;
        shadow(p, t, c, foot, wide, (near, alpha));
        let press = app.push(Action::Game(index), now);
        let turn = if index == selected && focused { shelf.sway * near } else { 0.0 };
        let at = Mat4::translate(foot.0, foot.1, 0.0)
            * Mat4::scale(scale)
            * Mat4::stretch(1.0 + 0.05 * press, 1.0 - 0.09 * press)
            * Mat4::rotate_y((-9.0 + 9.0 * near + 13.0 * turn).to_radians())
            * Mat4::rotate_x(-3.0_f32.to_radians())
            * Mat4::translate(-CASE / 2.0, -CASE, 0.0);
        let id = app.games[game].id.clone();
        let cover = app.cover(game, false);
        let key = format!("small:{id}");
        case(p, camera, at, alpha, &key, cover.as_ref());
        if app.is_favorite(&id) {
            hearts.push((foot.0 + 21.0 * scale, foot.1 - 6.0 * scale, alpha));
        }
        if index == selected {
            chosen = Some((foot, wide, near * alpha, app.names[game].clone()));
        }
    }
    p.foreground();
    if let Some((foot, wide, near, name)) = chosen {
        let bright = if focused { near } else { 0.35 * near };
        let frame = Rect::new(foot.0 - wide / 2.0, foot.1 - wide, wide, wide).inset(-2.6 * c);
        p.stroke(frame, 0.27 * wide, 2.6 * c, CURSOR.alpha(bright));
        if focused {
            let edge = (foot.0, foot.1 + 3.0 * c + tall / 2.0);
            tag(p, t, c, edge, clip, &name, near);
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

/// How far down its row a game stands.
const GAME_STAND: f32 = 0.83;

/// How the chosen thing on a shelf steps forward, and those next to it make room.
struct Ledge {
    selected: usize,
    from: usize,
    columns: usize,
    /// How far the chosen one is in front, a little past 1 on its way.
    lift: f32,
    /// How far the one before still is.
    left: f32,
    /// Where the chosen one is on its way from one side to the other, from -0.5 to 0.5.
    sway: f32,
}

impl Ledge {
    fn new(app: &App, page: &Page, now: f64) -> Self {
        let apps = app.holds_apps();
        let selected = if apps { app.app_selected } else { app.selected };
        let calm = app.prefs.reduced_motion || !app.prefs.waves;
        let left = if app.glide_from == selected { 0.0 } else { 1.0 - app.glide.at(now) };
        Self {
            selected,
            from: app.glide_from,
            columns: page.columns,
            lift: ease_back(app.lift.at(now)),
            left: left.clamp(0.0, 1.0),
            sway: if calm { 0.0 } else { stage::swing(now, 4.8) - 0.5 },
        }
    }
    fn weight(&self, index: usize) -> f32 {
        if index == self.selected {
            self.lift
        } else if index == self.from {
            self.left
        } else {
            0.0
        }
    }
    /// How far something moves to the side, in units.
    fn aside(&self, index: usize) -> f32 {
        let push = |of: usize, much: f32| {
            let far = index as f32 - of as f32;
            let same = index / self.columns == of / self.columns && index != of;
            if same { 6.0 * much * far.signum() / far.abs() } else { 0.0 }
        };
        push(self.selected, self.lift) + push(self.from, self.left)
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
    p.fill(plate, high / 2.0, t.accent.alpha(shown));
    let line = Rect::new(x + 9.0 * c, plate.y, long + c, high);
    p.text_fit(px, line, Align::Center, t.on_accent.alpha(shown), name);
}

/// What is open, and the keys for it.
fn header(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let pane = layout::pane(app);
    let face = app.prefs.face;
    if face == Face::Tiles {
        glass(p, t, c, Rect::new(pane.x + 6.0 * c, 5.0 * c, pane.w - 12.0 * c, 38.0 * c));
    }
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
        p.quiet_fit(small, rest, Align::Left, t.muted.alpha(shown), &count);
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
    if app.prefs.face == Face::Tiles {
        let (pane, key) = (layout::pane(app), layout::primary(app));
        glass(p, t, c, Rect::new(pane.x + 6.0 * c, key.y - 4.0 * c, pane.w - 12.0 * c, 48.0 * c));
    }
    let disc = |app: &App, index: usize| {
        let (x, _) = layout::dock(app, index).center();
        // The chosen one grows out of the bar, and those next to it a little too.
        let near = ring.map_or(0.0, |(at, shown)| {
            shown * (1.0 - 0.7 * (index as f32 - at).abs()).clamp(0.0, 1.0)
        });
        let half = (18.0 + 3.5 * near) * c;
        let y = layout::primary(app).center().1 - 5.0 * near * c;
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
        let g = at.fract();
        let frame = Rect {
            x: mix(a.x, b.x, g),
            y: mix(a.y, b.y, g),
            w: mix(a.w, b.w, g),
            h: mix(a.h, b.h, g),
        };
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
        ..Soft::PLAIN
    };
    p.puff(&mut object, &at, (CASE, CASE), soft);
    let inset = 3.0;
    let side = CASE - 2.0 * inset;
    if let Some(paint) = p.art_paint(key, art, 1.0, 12.0) {
        object.gloss = 0.6;
        let at = at * Mat4::translate(inset, inset, 0.2);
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
    let shelf = Ledge::new(app, &page, now);
    let shade = app.shade(now);
    let tall = 15.0 * c;
    // The names are on the edges of the shelves.
    let stand = page.cell.1 - tall - 4.0 * c;
    for row in 0..=(page.visible.ceil() as usize + 1) {
        let row = scroll.floor() + row as f32 - 1.0;
        if row < 0.0 {
            continue;
        }
        let y = page.area.y + (row - scroll) * page.cell.1 + stand;
        let glow = (!shown.is_empty() && (app.app_selected / page.columns) as f32 == row)
            .then(|| (page.rect(app.app_selected, scroll).center().0, shade, shelf.lift * focus));
        plank(p, (t, c), clip.x, (y, tall), glow);
    }
    let unit = (stand - 9.0 * c).min(0.72 * page.cell.0) / CASE;
    let mut names = Vec::new();
    let mut ring = None;
    let selected = app.app_selected;
    let range = page.range(shown.len(), scroll);
    let order = range.clone().filter(|i| *i != selected).chain(range.filter(|i| *i == selected));
    for index in order {
        let cell = page.rect(index, scroll);
        let entry = shown[index];
        let near = shelf.weight(index) * focus;
        let (shift, new) = app.arrival((index / page.columns) as f32 - scroll, now);
        let scale = unit * (1.0 + 0.14 * near);
        let aside = focus * shelf.aside(index) * c;
        let foot = (cell.center().0 + aside, cell.y + stand + (26.0 * shift + 1.5 * near) * c);
        let wide = CASE * scale;
        shadow(p, t, c, foot, wide, (near, new));
        let push = app.push(Action::App(index), now);
        let turn = if index == selected && focused { shelf.sway * near } else { 0.0 };
        let at = Mat4::translate(foot.0, foot.1, 0.0)
            * Mat4::scale(scale)
            * Mat4::stretch(1.0 + 0.05 * push, 1.0 - 0.09 * push)
            * Mat4::rotate_y((-9.0 + 9.0 * near + 13.0 * turn).to_radians())
            * Mat4::rotate_x(-3.0_f32.to_radians())
            * Mat4::translate(-CASE / 2.0, -CASE, 0.0);
        let icon = app.app_icon(entry);
        let key = format!("app:{}", app.apps[entry].package);
        case(p, camera, at, new, &key, icon.as_ref());
        let name = app.apps[entry].label.clone();
        let edge = (cell.center().0, cell.y + stand + 3.0 * c + tall / 2.0);
        if index == selected && focused {
            ring = Some((foot, wide, near * new, edge, name));
        } else {
            let line = Rect::new(cell.x + 3.0 * c, edge.1 - tall / 2.0, cell.w - 6.0 * c, tall);
            names.push((line, t.ink.alpha(new), name));
        }
    }
    p.foreground();
    for (line, ink, name) in names {
        p.text_fit(10.8 * c, line, Align::Center, ink, &name);
    }
    if let Some((foot, wide, near, edge, name)) = ring {
        let frame = Rect::new(foot.0 - wide / 2.0, foot.1 - wide, wide, wide).inset(-2.6 * c);
        p.stroke(frame, 0.27 * wide, 2.6 * c, CURSOR.alpha(near.clamp(0.0, 1.0)));
        tag(p, t, c, edge, clip, &name, near);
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

//! The pages of the lower screen that R370 had: the folders, an open folder and the bar.

use crate::app::{App, Button, Dock, Filter, Screen, Tab, View};
use crate::console::{self, Plan};
use crate::geometry::Rect;
use crate::hub::{self, bubble};
use crate::layout::{self, Action, Page};
use crate::media::sign;
use crate::outfit::Outfit;
use crate::paint::{Align, Painter};
use crate::prefs::{Arrange, Face, Progress};
use crate::quick;
use crate::regrid::Stand;
use crate::scene::Wallpaper;
use crate::sheets;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage::{self, Cart, Detail};
use crate::text::Weight;
use crate::theme::{Color, HEART, SHADOW, Theme, ThemeName};
use crate::tween::{Tween, mix};

/// A thin haze over the moving wallpaper, so what stands before it reads well.
pub fn veil(app: &mut App, p: &mut Painter, t: &Theme, now: f64) {
    if app.wallpaper_now() == Wallpaper::Paper {
        // It leaves room for the page by itself.
        return;
    }
    let (w, h) = p.size;
    if t.outfit != Outfit::Classic {
        // Their lower screens are quiet by themselves, but any wallpaper can be behind them.
        let own = app.wallpaper_now() == t.outfit.wallpaper().unwrap_or_default();
        let much = if own { 0.12 } else { 0.62 };
        return p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.back.alpha(much));
    }
    let shade = app.shade(now);
    // They are calm enough by themselves, and what a finger does to them has to be seen.
    let much = if app.wallpaper_now().is_sheet() { 0.45 } else { 1.0 };
    let (top, low, most) = match t.name {
        ThemeName::Light => (Color::WHITE, shade.mix(Color::WHITE, 0.86), (0.42, 0.32)),
        _ => (t.back, t.back.mix(shade, 0.12), (0.3, 0.45)),
    };
    let (top, low) = (top.alpha(much * most.0), low.alpha(much * most.1));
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
        Filter::Source(_) => (&data::LINE_FOLDER, 0.9),
    }
}

/// A folder standing on the page, with its shadow on the ground. `near` is how much it is the
/// chosen one, and `shown` how much of it is there.
#[allow(clippy::too_many_arguments)]
pub(crate) fn standing(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    index: usize,
    (at, wide): ((f32, f32), f32),
    (near, shown): (f32, f32),
    now: f64,
) {
    let (x, y) = at;
    let foot = Rect::new(x - 0.42 * wide, y + 0.27 * wide, 0.84 * wide, 0.1 * wide);
    let light = t.name == ThemeName::Light;
    let dark = if light { SHADOW.alpha(0.3) } else { Color::BLACK.alpha(0.5) };
    p.soft(foot, foot.h / 2.0, 7.0 * c, dark.alpha(dark.0[3] * shown));
    stage::small_folder(app, p, index, at, wide, near, shown, now);
}

/// The light around the chosen folder, in its shape. `share` is how far it has come out.
fn folder_light(
    app: &App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    ((x, y), wide): ((f32, f32), f32),
    (near, share): (f32, f32),
    now: f64,
) {
    // It gets thinner with a small folder.
    let c = c.min(wide / 86.0) * share;
    if p.is_paper() {
        // Two sheets behind it, in place of a light.
        let lines = [(7.0 * c, t.rim()), (2.4 * c, t.panel)];
        return stage::folder_line(app, p, (x, y), wide, near, &lines, now);
    }
    let glow = Rect::new(x - 0.5 * wide, y - 0.3 * wide, wide, 0.62 * wide);
    p.soft(glow.inset(-5.0 * c), 0.12 * wide, 15.0 * c, t.cursor.alpha(0.6 * share.sqrt()));
    let inner = if t.name == ThemeName::Light {
        t.cursor.mix(Color::WHITE, 0.88)
    } else {
        t.back.mix(t.cursor, 0.1)
    };
    let lines = [(6.6 * c, t.rim()), (6.0 * c, t.cursor), (2.6 * c, inner)];
    stage::folder_line(app, p, (x, y), wide, near, &lines, now);
}

/// How many games are in a folder, at its upper right.
fn folder_count(p: &mut Painter, t: &Theme, k: f32, at: (f32, f32), count: &str, shown: f32) {
    let px = 10.6 * k;
    let wide = (p.fonts.width(px.round(), count) + 9.0 * k).max(18.0 * k);
    let badge = Rect::new(at.0 - wide, at.1, wide, 18.0 * k);
    p.soft(badge.offset(0.0, 1.2 * k), 9.0 * k, 2.0 * k, Color::BLACK.alpha(0.24 * shown));
    p.fill(badge, 9.0 * k, t.panel.alpha(t.panel.0[3] * shown));
    p.text_fit(px, badge, Align::Center, t.ink.alpha(shown), count);
}

/// A closed folder by itself. Its middle is `at`, and `near` is how far its games stick out.
#[allow(clippy::too_many_arguments)]
pub fn preview(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    index: usize,
    (at, wide): ((f32, f32), f32),
    near: f32,
    now: f64,
) {
    standing(app, p, t, c, index, (at, wide), (near, 1.0), now);
}

/// The middle of a folder in the carousel, and how wide it is. The last game stands before the first
/// one, at -1.
pub(crate) fn turned_to(app: &App, page: &Page, place: f32, scroll: f32) -> ((f32, f32), f32) {
    if let Some(spot) = console::turned_to(app, page, place, scroll) {
        return spot;
    }
    let c = layout::lower(app);
    let away = place - scroll;
    let far = away.abs().min(3.0);
    let x = page.area.center().0 + away.signum() * far * (116.0 - 12.0 * far) * c;
    ((x, page.area.y + 68.0 * c), 128.0 * (1.0 - 0.25 * far) * c)
}

/// Everything on the lower screen that belongs to the folders and what is in them.
pub fn page(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let open = app.lower_page() != View::Tab(Tab::Home);
    if app.railed() {
        rail(app, p, t, c, now);
        content(app, p, t, c, now);
    } else if open {
        content(app, p, t, c, now);
    } else if let Some(plan) = app.scheme() {
        console::page(app, p, t, c, plan, now);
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
    let half = console::footer(app, p, t, c);
    header(app, p, t, c, now);
    footer(app, p, t, (c, half), now);
}

fn content(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    if app.railed() && app.is_quick() {
        return quick::beside(app, p, t, c, now);
    }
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
    if app.quick_game().is_some() && scroll < 0.0 {
        // The last game is above them.
        let near = 1.0 - (at + 1.0).abs().min(1.0);
        let half = mix(20.0, 24.0, near) * c;
        let (x, y) = (page.area.w / 2.0, middle(-1.0));
        let disc = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
        let look = (app.folder_color(quick::LAST), quick::sign(), mix(20.0, 24.0, near));
        bubble(p, c, disc, look, app.push(Action::BackIn, now));
    }
    if ring > 0.0 {
        let half = 24.0 * c + 3.6 * c;
        let y = middle(at);
        let frame = Rect::new(page.area.w / 2.0 - half, y - half, 2.0 * half, 2.0 * half);
        p.stroke(frame, half, 3.0 * c, t.cursor.alpha(ring));
    }
}

/// Where the name of a folder is in its cell. `k` is the size of its words.
fn name_at(top: f32, high: f32, k: f32) -> f32 {
    top + (0.8 * high).min(high - 21.0 * k)
}

/// The middle of a folder in its cell, and how wide it is.
fn folder_spot(cell: &Rect, k: f32, near: f32, push: f32) -> ((f32, f32), f32) {
    let side = cell.w.min(cell.h);
    // In a low cell it moves up, so the name stays below it.
    let above = name_at(0.0, cell.h, k) - 0.21 * side;
    let high = (0.46 * cell.h).min(above) - 0.02 * near * cell.h;
    let wide = 0.71 * side * (1.0 + 0.07 * near) * (1.0 - 0.06 * push);
    ((cell.center().0, cell.y + high), wide)
}

fn folder_words(cell: &Rect, c: f32) -> f32 {
    (cell.w.min(cell.h) / 121.0).clamp(0.76 * c, 1.8 * c)
}

/// The slot between the dock and the keys on the right of a wide home.
pub(crate) fn wide_toast_gap(app: &App, c: f32) -> Option<Rect> {
    let (w, h) = app.size(Screen::Lower);
    // Swapped screens of two put the home page on the wider upper one, too.
    let wide = app.is_wide() || w >= 1.6 * h;
    if !wide
        || app.lower_page() != View::Tab(Tab::Home)
        || app.panel != crate::app::Panel::Closed
        || app.needs_setup()
        || app.railed()
        || app.scheme().is_some()
        || (app.prefs.face == Face::Carousel && !app.is_wide())
        || layout::back_in(app).is_some()
    {
        return None;
    }
    let items = app.dock_items().len();
    let keys = app.actions().len();
    let key = layout::primary(app);
    let left = if items > 0 {
        let last = layout::dock(app, items - 1);
        if app.is_wide() { last.x + last.w + 4.0 * c } else { last.center().0 + 18.0 * c }
    } else {
        0.0
    };
    let right = if app.is_wide() && keys > 0 && !app.is_narrow_row() {
        layout::action(app, keys - 1).x
    } else {
        key.x
    };
    let high = if app.is_wide() && items > 0 { 46.0 * c } else { key.h };
    let gap = Rect::new(
        left + 8.0 * c,
        layout::dock_line(app) - high / 2.0,
        (right - left - 16.0 * c).max(0.0),
        high,
    );
    wide_toast_fits(gap, c, 1).then_some(gap)
}

/// Whether there is room for a short message and all of its lines.
pub(crate) fn wide_toast_fits(gap: Rect, c: f32, lines: usize) -> bool {
    // Two lines use smaller letters. The usual 40-unit key holds them with less padding.
    let least = if lines > 1 { 36.0 } else { 31.0 };
    gap.w >= 80.0 * c && gap.h >= least * c
}

/// Puts a message on home in the gap above the dock and the primary button, or between them on a
/// wide screen.
pub(crate) fn toast_place(
    app: &App,
    c: f32,
    rect: Rect,
    shortened: bool,
    gap: Option<Rect>,
) -> Rect {
    if let Some(gap) = gap {
        let high = rect.h.min(gap.h);
        let width = rect.w.min(gap.w);
        return Rect::new(gap.x + (gap.w - width) / 2.0, gap.y + (gap.h - high) / 2.0, width, high);
    }
    if app.lower_page() != View::Tab(Tab::Home)
        || app.panel != crate::app::Panel::Closed
        || app.needs_setup()
        || app.railed()
        || app.scheme().is_some()
        || (app.prefs.face == Face::Carousel && !app.is_wide())
    {
        return rect;
    }
    let page = layout::home(app);
    let last = Rect::new(
        page.area.x,
        page.area.y + page.columns.saturating_sub(1) as f32 * page.cell.1,
        page.cell.0,
        page.cell.1,
    );
    let k = folder_words(&last, c);
    let start = name_at(last.y, last.h, k) + 16.0 * k + c;
    let mut floor = layout::primary(app).y;
    if !app.dock_items().is_empty() {
        let half = if app.is_wide() { 23.0 } else { 18.0 };
        floor = floor.min(layout::dock_line(app) - half * c);
    }
    let end = floor - 1.5 * c;
    // With a single line, less padding makes it fit. Longer messages keep their size.
    let least = if shortened { 18.0 } else { 24.0 } * c;
    let high =
        if rect.h < 31.0 * c && end - start >= least { rect.h.min(end - start) } else { rect.h };
    if high <= end - start {
        return Rect { y: start + (end - start - high) / 2.0, h: high, ..rect };
    }
    // A longer message stays above the dock and the primary button.
    Rect { y: end - high, h: high, ..rect }
}

/// Where a name stands on home.
enum HomeName {
    Header(f32),
    Tile { cell: Rect, game: bool },
    Carousel,
}

/// The line of a name on home, and the pill behind it.
fn name_pill(app: &App, p: &Painter, c: f32, at: HomeName, name: &str) -> (Rect, Rect) {
    let (line, k, px) = match at {
        HomeName::Header(wide) => {
            let line = layout::title(app);
            // The row of a wide screen begins right below. With keys on the same line it stands like them.
            let up = match (app.is_wide(), app.is_narrow_row()) {
                (true, true) => 19.0,
                (true, false) => 22.0,
                _ => 15.0,
            } * c;
            let plate = Rect::new(line.x, line.center().1 - up, wide, 30.0 * c);
            return (plate, plate);
        }
        HomeName::Tile { cell, game } => {
            let k = folder_words(&cell, c);
            // The name of a game is longer than that of a folder.
            let edge = if game { 3.0 } else { 9.0 } * c;
            let line =
                Rect::new(cell.x + edge, name_at(cell.y, cell.h, k), cell.w - 2.0 * edge, 16.0 * k);
            (line, k, 12.6 * k)
        }
        HomeName::Carousel => {
            let tray = layout::tray(app);
            let line =
                Rect::new(tray.x + 40.0 * c, tray.y + 128.0 * c, tray.w - 80.0 * c, 26.0 * c);
            (line, 1.6 * c, 20.0 * c)
        }
    };
    let long = p.fonts.width(px.round(), name);
    let wide = (long + 10.0 * k).min(line.w + 6.0 * k);
    (line, Rect { x: line.center().0 - wide / 2.0, w: wide, ..line })
}

/// Keeps a stamp announcement off the pills that name All games.
pub(crate) fn stamp_toast_place(app: &App, p: &Painter, c: f32, placed: Rect, now: f64) -> Rect {
    if app.view != View::Tab(Tab::Home)
        || app.panel != crate::app::Panel::Closed
        || app.toast.is_none()
        || app.stamps.message != app.toast
    {
        return placed;
    }
    let mut pills = Vec::new();
    let title = layout::title(app);
    if app.dock.is_none()
        && app.filters.get(app.filter) == Some(&Filter::All)
        && !app.is_quick()
        && !app.is_wide()
        && !app.is_carousel()
        && !matches!(app.scheme(), Some(Plan::Channel | Plan::Rails))
    {
        pills.push(name_pill(app, p, c, HomeName::Header(app.label.at(now)), "").1);
    }
    if let Some(index) = app.filters.iter().position(|filter| *filter == Filter::All) {
        let page = layout::home(app);
        let tray = layout::tray(app);
        let name = app.folder_name(index);
        if app.is_carousel() {
            if app.filter == index && !app.is_quick() {
                pills.push(name_pill(app, p, c, HomeName::Carousel, &name).1);
            }
        } else if !app.railed() && app.scheme().is_none() {
            let cell = app.placed(app.place_on_home(index), &page, app.rail.at(now), now);
            let (line, pill) = name_pill(app, p, c, HomeName::Tile { cell, game: false }, &name);
            if line.y < tray.y + tray.h
                && line.y + line.h > tray.y
                && line.x < tray.x + tray.w
                && line.x + line.w > tray.x
            {
                pills.push(pill);
            }
        }
    }
    let overlaps = |rect: Rect| {
        pills.iter().any(|pill| {
            rect.x < pill.x + pill.w
                && rect.x + rect.w > pill.x
                && rect.y < pill.y + pill.h
                && rect.y + rect.h > pill.y
        })
    };
    if !overlaps(placed) {
        return placed;
    }
    let gap = 4.0 * c;
    let (_, h) = p.size;
    let floor = layout::primary(app).y.min(layout::dock_line(app) - 18.0 * c);
    let mut candidates = Vec::new();
    for pill in &pills {
        candidates.push(pill.y - placed.h - gap);
        candidates.push(pill.y + pill.h + gap);
    }
    candidates.push(floor - placed.h - gap);
    candidates.push(title.y + title.h + gap);
    candidates
        .into_iter()
        .filter(|y| *y >= 4.0 * c && *y + placed.h <= h - 4.0 * c)
        .map(|y| Rect { y, ..placed })
        .find(|rect| !overlaps(*rect))
        .unwrap_or(placed)
}

/// Large folders in two rows, like on a HOME menu. The first one can be that of the last game.
fn tiles(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::home(app);
    let scroll = app.rail.at(now);
    let chosen = app.home_place();
    // Words and numbers grow with the folders, but never get too small to read.
    let words = |cell: &Rect| folder_words(cell, c);
    let goal = page.rect(0, 0.0);
    let own = words(&goal);
    let moves = app.regridding(now).is_some();
    let focused = app.dock.is_none();
    let lift = if focused { app.lift.at(now) } else { 0.24 };
    let pushed = |app: &App, folder: Option<usize>| {
        app.push(folder.map_or(Action::BackIn, Action::Folder), now)
    };
    let clip = layout::tray(app);
    let before = p.clip(Rect { y: clip.y - 4.0 * c, h: clip.h + 6.0 * c, ..clip });
    // Only what is chosen has a light, in the shape of the folder.
    for (place, share) in app.lights(chosen, now) {
        if !focused || share < 0.01 || place >= app.home_count() {
            continue;
        }
        let cell = app.placed(place, &page, scroll, now);
        let near = if place == chosen { lift } else { 0.0 };
        let push = pushed(app, app.home_folder(place));
        let spot = folder_spot(&cell, words(&cell), near, push);
        folder_light(app, p, t, c, spot, (near, share), now);
    }
    p.quad_clip = clip;
    let mut badges = Vec::new();
    for stand in app.on_grid(&page, (app.home_count(), chosen), scroll, now) {
        let Stand { index: place, cell, shows: here, .. } = stand;
        let k = words(&cell);
        let on = place == chosen;
        let near = if on && focused { lift } else { 0.0 };
        let folder = app.home_folder(place);
        let push = pushed(app, folder);
        let index = folder.unwrap_or(quick::LAST);
        standing(app, p, t, c, index, folder_spot(&cell, k, near, push), (near, here), now);
        let name = app.folder_name(index);
        let game = folder.is_none();
        let edge = if game { 3.0 } else { 9.0 } * c;
        let (line, pill) = name_pill(app, p, c, HomeName::Tile { cell, game }, &name);
        // There is less haze behind it.
        let ink = t.ink.alpha(here);
        hub::backing(p, t, pill, pill.h / 2.0, here);
        if moves {
            p.text_glide(12.6 * k, (12.6 * own, goal.w - 2.0 * edge), line, ink, &name);
        } else {
            p.text_fit(12.6 * k, line, Align::Center, ink, &name);
        }
        badges.push((folder, cell, here));
    }
    p.foreground();
    for (folder, cell, here) in badges {
        let (side, k) = (cell.w.min(cell.h), words(&cell));
        let (right, top) = (cell.center().0 + 0.36 * side, cell.y + 0.13 * cell.h);
        let Some(index) = folder else {
            quick::badge(app, p, t, k, (right, top), here);
            continue;
        };
        let count = app.closed[index].count.to_string();
        let px = 10.6 * k;
        let wide = (p.fonts.width(px.round(), &count) + 9.0 * k).max(18.0 * k);
        let badge = Rect::new(right - wide, top, wide, 18.0 * k);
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
    let focused = app.dock.is_none();
    // The folder of the last game is before the first one.
    let last = app.quick_game().map(|_| (-1.0, quick::LAST));
    let chosen = if app.is_quick() { quick::LAST } else { app.filter };
    // The nearest one comes last, over its neighbors.
    let far = |place: f32| (place - scroll).abs();
    let all = (0..app.filters.len()).map(|index| (index as f32, index));
    let mut order: Vec<_> = last.into_iter().chain(all).filter(|(at, _)| far(*at) < 2.9).collect();
    order.sort_by(|a, b| far(b.0).total_cmp(&far(a.0)));
    let mut counts = Vec::new();
    for (place, index) in order {
        let ((x, y), wide) = turned_to(app, &page, place, scroll);
        let far = far(place);
        let near = 1.0 - far.min(1.0);
        let own = if index == quick::LAST { Action::BackIn } else { Action::Folder(index) };
        let place = ((x, y), wide * (1.0 - 0.05 * app.push(own, now)));
        // Solid until it leaves at the side, or its games would shine through its front.
        let shown = ((2.9 - far) / 0.6).min(1.0);
        if focused && index == chosen {
            folder_light(app, p, t, c, place, (near, near), now);
        }
        standing(app, p, t, c, index, place, (near, shown), now);
        counts.push((
            (x + mix(0.36, 0.5, near) * wide, y - 0.4 * wide),
            wide / 100.0,
            index,
            shown,
        ));
    }
    p.foreground();
    for (at, k, index, shown) in counts {
        if index == quick::LAST {
            quick::badge(app, p, t, k, at, shown);
            continue;
        }
        folder_count(p, t, k, at, &app.closed[index].count.to_string(), shown);
    }
    let tray = layout::tray(app);
    let name = app.folder_name(chosen);
    let (line, pill) = name_pill(app, p, c, HomeName::Carousel, &name);
    hub::backing(p, t, pill, pill.h / 2.0, 1.0);
    p.text_fit(20.0 * c, line, Align::Center, t.ink, &name);
    if focused {
        let long = p.fonts.width((20.0 * c).round(), &name).min(line.w);
        let under = Rect::new(line.center().0 - long / 2.0, line.y + 28.0 * c, long, 3.4 * c);
        p.fill(under, 1.7 * c, t.cursor);
    }
    if app.is_quick() {
        let shown = app.arrival(0.0, now).1;
        let at = (tray.center().0, line.y + 42.0 * c);
        return quick::below(app, p, t, c, at, shown);
    }
    let count = app.tasted();
    for place in 0..count {
        let (shift, shown) = app.arrival(place as f32 * 0.6, now);
        let cell = layout::taste(app, place, count);
        let (x, y) = cell.center();
        let spot = (x + shift * 26.0 * c, y);
        let push = if app.holds_apps() { Action::App(place) } else { Action::Game(place) };
        let side = 54.0 * c * (1.0 - 0.08 * app.push(push, now));
        taste(app, p, place, spot, side, shown);
    }
}

/// A game or an app of the chosen folder by itself.
fn taste(app: &mut App, p: &mut Painter, place: usize, at: (f32, f32), side: f32, alpha: f32) {
    let cart = if app.holds_apps() {
        app.apps_shown().get(place).copied().map(Cart::App)
    } else {
        app.shown.get(place).copied().map(Cart::Game)
    };
    let Some(cart) = cart else { return };
    stage::cart(app, p, cart, at, 1.06 * side, leaning(0.0, false, 0.0), alpha, Detail::Small);
}

/// The place of a folder on the first page, from where it opens.
pub fn folder_rect(app: &App, index: usize) -> Rect {
    let (page, scroll) = (layout::home(app), app.rail.target());
    if !app.is_carousel() {
        return page.rect(app.place_on_home(index), scroll);
    }
    let ((x, y), wide) = turned_to(app, &page, index as f32, scroll);
    Rect::new(x - 0.5 * wide, y - 0.42 * wide, wide, 0.84 * wide)
}

/// The place of what is chosen on the first page.
pub(crate) fn chosen_rect(app: &App) -> Rect {
    if app.is_carousel() || app.railed() {
        return folder_rect(app, app.filter);
    }
    layout::home(app).rect(app.home_place(), app.rail.target())
}

/// How much larger what is chosen gets.
const CHOSEN: f32 = 0.07;

/// How large a cartridge or disc is in its cell.
fn piece_size(cell: &Rect) -> f32 {
    0.84 * cell.w.min(cell.h)
}

/// A small picture has enough pixels for every size but the largest, and there is one place for a
/// large one.
fn piece_detail(size: f32, chosen: bool) -> Detail {
    if size > 480.0 && chosen { Detail::Front } else { Detail::Small }
}

/// How a piece in a folder is turned. The chosen one looks at the player and sways.
fn leaning(lift: f32, sways: bool, now: f64) -> [f32; 3] {
    let wave = if sways { (now * std::f64::consts::TAU / 4.8).sin() as f32 * lift } else { 0.0 };
    [mix(-7.0, -2.0, lift) + 3.0 * wave, mix(-13.0, 0.0, lift) + 8.0 * wave, 0.0]
}

/// How far something new is from its place: beside it on a page with leaves, or else below it.
fn arriving(page: &Page, shift: f32) -> (f32, f32) {
    let far = 30.0 * shift;
    if page.has_leaves() { (far, 0.0) } else { (0.0, far) }
}

/// Sends the pictures of the next leaf to the graphics chip while the page rests, one in a frame.
/// All of them at once would cost the first frame of the turn too much time.
fn place_next(app: &mut App, p: &mut Painter, page: &Page, count: usize, scroll: f32, now: f64) {
    // With the leaves before and behind, and some room for what else is on the page.
    if !page.has_leaves() || scroll.fract() != 0.0 || 2 * page.step() + 8 > p.cells() {
        return;
    }
    for index in page.range(count, scroll + 1.0) {
        let key = app.small_key(app.shown[index]);
        let Some(image) = app.art.kept(&key) else { continue };
        if p.place_soon(&key, &image) {
            return app.animate_screen(Screen::Lower, now, 0.02);
        }
    }
}

/// What is on the leaves next to the one that shows, once for each. Their pictures are there then
/// before a finger or a button turns the page. Whoever asks for them does so before anything that
/// shows, because the newest request goes first.
fn beside_leaf(app: &mut App, page: &Page, count: usize, scroll: f32) -> Vec<usize> {
    let leaf = (app.filter, scroll as usize, count);
    if !page.has_leaves() || scroll.fract() != 0.0 || app.beside_leaf == leaf {
        return Vec::new();
    }
    app.beside_leaf = leaf;
    let (before, after) = (page.range(count, scroll - 1.0), page.range(count, scroll + 1.0));
    before.chain(after).collect()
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
    let at = |index: usize| app.placed(index, &page, scroll, now);
    let count = app.shown_count();
    if count > 0 {
        let alpha = if focused { 1.0 } else { 0.35 };
        let (shift, shown) = app.arrival(page.depth(selected / page.columns, scroll), now);
        let (dx, dy) = arriving(&page, shift * c);
        let rise = 1.0 + CHOSEN * lift * focus;
        for (index, share) in app.lights(selected, now) {
            if share < 0.01 || index >= count {
                continue;
            }
            let cell = at(index);
            let size = piece_size(&cell) * if index == selected { rise } else { 1.0 };
            let cart = Cart::Game(app.shown[index]);
            let light = stage::outline(app, cart, cell.offset(dx, dy).center(), size);
            stage::halo(p, c, light, t.cursor, alpha * focus * shown, share);
        }
    }
    for index in beside_leaf(app, &page, count, scroll) {
        app.small_art(app.shown[index]);
    }
    let mut hearts = Vec::new();
    for Stand { index, line, cell, shows } in app.on_grid(&page, (count, selected), scroll, now) {
        let game = app.shown[index];
        let on = index == selected;
        let (shift, alpha) = app.arrival(page.depth(line, scroll), now);
        let alpha = alpha * shows;
        let (dx, dy) = arriving(&page, shift * c);
        let (x, y) = (cell.center().0 + dx, cell.center().1 + dy);
        let lift = if on { lift * focus } else { 0.0 };
        let push = app.push(Action::Game(index), now);
        let size = piece_size(&cell) * (1.0 + CHOSEN * lift) * (1.0 - 0.08 * push);
        let sways = on && focused && !app.prefs.reduced_motion && app.prefs.waves;
        let turn = leaning(lift, sways, now);
        let detail = piece_detail(size, on);
        stage::cart(app, p, Cart::Game(game), (x, y), size, turn, alpha, detail);
        if app.is_favorite(&app.games[game].id) {
            let (seen, _) = stage::outline(app, Cart::Game(game), (x, y), size);
            let alpha = alpha * app.solid(game);
            hearts.push((seen.x + 0.95 * seen.w, seen.y + 0.06 * seen.h, size / 78.0, alpha));
        }
        if app.is_parked(&app.games[game].id) {
            let (seen, _) = stage::outline(app, Cart::Game(game), (x, y), size);
            paused_mark(p, t, (seen.x + 0.08 * seen.w, seen.y + 0.06 * seen.h), size / 78.0, alpha);
        }
    }
    place_next(app, p, &page, count, scroll, now);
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

/// The same pause mark as the last-game folder, on a cartridge that is still open.
fn paused_mark(p: &mut Painter, t: &Theme, at: (f32, f32), k: f32, alpha: f32) {
    let disc = Rect::new(at.0, at.1, 16.0 * k, 16.0 * k);
    p.soft(disc.offset(0.0, 1.0 * k), 8.0 * k, 2.0 * k, Color::BLACK.alpha(0.24 * alpha));
    p.fill(disc, 8.0 * k, t.accent.alpha(alpha));
    for x in [5.0, 9.0] {
        let bar = Rect::new(disc.x + x * k, disc.y + 4.6 * k, 2.0 * k, 6.6 * k);
        p.fill(bar, 1.0 * k, t.on_accent.alpha(alpha));
    }
}

/// What is open, and the keys for it.
fn header(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let line = layout::title(app);
    let own = app.dock.and_then(|place| app.dock_items().get(place).copied());
    let closed = app.lower_page() == View::Tab(Tab::Home);
    // The words of another folder are there at once. Only a single press also moves them.
    let shift = if app.rushes { 0.0 } else { app.arrival(0.0, now).0 };
    let last = own.is_none() && app.is_quick();
    let scheme = app.scheme();
    // Some themes say what is chosen elsewhere on the first page.
    let names = matches!(scheme, Some(Plan::Channel | Plan::Rails));
    let own = own.filter(|_| !names);
    let name = match (own, app.app_kind) {
        (Some(Dock::Store), _) => match app.store_app() {
            Some(index) => app.apps[index].label.clone(),
            None => Dock::Store.label().to_owned(),
        },
        (Some(item), _) => item.label().to_owned(),
        // The large folder has its name right below.
        _ if closed && (app.is_wide() || app.is_carousel() || names) => String::new(),
        _ if last => "Last game".into(),
        (_, Some(kind)) if !app.kinds_shown().is_empty() => kind.label().to_owned(),
        _ => app.filter_label(app.filter),
    };
    if name.is_empty() {
        // The next one doesn't grow out of an old one.
        app.label = Tween::still(0.0);
    } else {
        // One more piece of the glass beside it: whose it is, its name, and how much is in it.
        let shift = if own.is_some() { 0.0 } else { shift };
        let (small, gap) = (12.8 * c, 7.0 * c);
        let look = match own {
            Some(item) => Some((Color::hex(item.color()), item.icon(), 14.0)),
            // The rail has it already.
            None if app.railed() => None,
            None if last => Some((t.accent, &data::LINE_PLAY, 12.0)),
            None => {
                let (icon, size) = emblem(&app.filters[app.filter]);
                Some((app.folder_color(app.filter), icon, 15.0 * size))
            }
        };
        let left = if look.is_some() { 32.5 } else { 13.0 } * c;
        // Instead of a number, the last game tells that it goes on.
        let count = match own {
            Some(_) => String::new(),
            None if last && !app.quick_resumes() => String::new(),
            None if last => app.quick_word().into(),
            None => app.folder_size().to_string(),
        };
        let counted = p.fonts.width_in(Weight::Quiet, small.round(), &count);
        let after = if count.is_empty() { 0.0 } else { gap + counted };
        let whole = line.w - left - 13.0 * c;
        // A long name gets as small as the words beside it, then it stands without the count, which
        // the folder shows too. Only then it is cut.
        let fits = |px: f32, after: f32| {
            p.fonts.width_in(Weight::Plain, px.round(), &name) <= whole - after
        };
        let sizes = [15.6, 14.2, 12.8].map(|size| size * c);
        let (px, after) = match sizes.into_iter().find(|px| fits(*px, after)) {
            Some(px) => (px, after),
            None => (small, 0.0),
        };
        // Strong letters are a little wider than `fit` thinks.
        let name =
            if fits(px, after) { name } else { p.fonts.fit(px.round(), &name, 0.98 * whole) };
        let long = p.fonts.width_in(Weight::Plain, px.round(), &name);
        let time = app.seconds(0.25);
        let wide = left + long + after + 13.0 * c;
        if app.label.at(now) < wide {
            // The words are there at once, so their glass is too. Around fewer it closes slowly.
            app.label = Tween::still(wide);
        }
        let wide = app.follow(|app| &mut app.label, wide, time, now);
        let plate = name_pill(app, p, c, HomeName::Header(wide), "").1;
        hub::glass(p, c, plate, plate.h / 2.0, hub::quiet_glass(t).alpha(0.84), 0.0);
        if let Some((color, icon, side)) = look {
            let disc = Rect::new(plate.x + 3.0 * c, plate.y + 3.0 * c, 24.0 * c, 24.0 * c);
            bubble(p, c, disc, (color, icon, side), 0.0);
        }
        let before = p.clip(plate);
        // Both words stand on one line, with their capitals in the middle of the glass.
        let (x, base) = (plate.x + left, plate.center().1 + 0.365 * px + 7.0 * shift * c);
        p.line(Weight::Plain, px, (x, base), t.ink, &name);
        if after > 0.0 {
            p.line(Weight::Quiet, small, (x + long + gap, base), t.muted, &count);
        }
        p.unclip(before);
    }
    for (index, (key, label)) in app.actions().into_iter().enumerate() {
        if label.is_empty() {
            let (x, y) = layout::action(app, index).center();
            // As high as the keys beside it.
            let half = 15.0 * c;
            let disc = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
            let look = (Color::hex(Dock::Keyboard.color()), Dock::Keyboard.icon(), 16.0);
            bubble(p, c, disc, look, app.push(Action::Dock(Dock::Keyboard), now));
            continue;
        }
        let push = app.push(Action::Press(key), now);
        let spot = layout::action(app, index);
        if scheme == Some(Plan::Channel) && key == Button::X {
            console::round_key(p, t, c, spot, ("X", label), push);
            let corner = spot.offset(-4.0 * c, 4.0 * c);
            hub::count_badge(p, t, 1.1 * c, corner, app.notice_count());
            continue;
        }
        // Where keys are only words on a line, they have no glass.
        let bare = matches!(scheme, Some(Plan::Rails | Plan::Crossbar));
        let plate =
            Rect::new(spot.x + 2.0 * c, spot.center().1 - 15.0 * c, spot.w - 4.0 * c, 30.0 * c);
        let plate = plate.scaled(1.0 - 0.06 * push);
        if !bare {
            hub::glass(p, c, plate, plate.h / 2.0, hub::quiet_glass(t).alpha(0.84), push);
        }
        let (side, px) = (18.0 * c, 12.8 * c);
        let long = p.fonts.width(px.round(), label);
        // A word is lighter than a disc, so the disc keeps a little less room.
        let left = plate.center().0 - (side + 5.0 * c + long + 1.0 * c) / 2.0;
        let dot = Rect::new(left, plate.center().1 - side / 2.0, side, side);
        hub::letter(p, dot, (t.ink, t.panel), if key == Button::X { "X" } else { "Y" });
        // A pressed key is smaller for a moment, and its word stays whole.
        let word = Rect::new(left + side + 5.0 * c, plate.y, long + 2.0 * c, plate.h);
        p.text_fit(px, word, Align::Left, t.ink, label);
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
        let look = if on { t.accent } else { hub::quiet_glass(t).alpha(0.84) };
        hub::glass(p, c, disc, disc.h / 2.0, look, 0.0);
        p.icon(item.icon(), disc.inset(0.38 * half), if on { t.on_accent } else { t.ink });
    }
}

/// The bubbles that lead to the other rooms, and the large key.
/// `half` is half of how large the bubbles are, in units `c`.
fn footer(app: &mut App, p: &mut Painter, t: &Theme, (c, half): (f32, f32), now: f64) {
    let items = app.dock_items();
    let ring = app.ring(now);
    let scheme = app.scheme();
    if app.is_wide() && !items.is_empty() {
        let (first, last) = (layout::dock(app, 0), layout::dock(app, items.len() - 1));
        let y = layout::dock_line(app);
        let plate = Rect::new(
            first.x - 4.0 * c,
            y - 23.0 * c,
            last.x + last.w - first.x + 8.0 * c,
            46.0 * c,
        );
        hub::glass(p, c, plate, 23.0 * c, hub::quiet_glass(t).alpha(0.78), 0.0);
    }
    let disc = |app: &App, index: usize| {
        let (x, _) = layout::dock(app, index).center();
        let (y, half) = (layout::dock_line(app), half * c);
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
        p.stroke(frame, frame.h / 2.0 * p.coat.disc(), 2.8 * c, t.cursor.alpha(shown));
    }
    back_in(app, p, t, c, now);
    let Some(verb) = app.verb() else { return };
    // It gives way under the thumb and springs back.
    let push = app.push(Action::Primary, now);
    let button = layout::primary(app).scaled(1.0 - 0.05 * push).offset(0.0, 1.6 * push * c);
    if scheme == Some(Plan::Channel) {
        return console::round_key(p, t, c, layout::primary(app), ("A", verb), push);
    }
    // The same words in a line of its own look like those of the other keys.
    let bare = matches!(scheme, Some(Plan::Rails | Plan::Crossbar));
    let (ink, over) = if bare { (t.ink, t.panel) } else { (t.on_accent, t.accent) };
    if !bare {
        hub::glass(p, c, button, button.h / 2.0, t.accent, push);
    }
    let px = 15.0 * c;
    let side = 19.0 * c;
    let long = p.fonts.width(px.round(), verb);
    let left = button.center().0 - (long + side + 7.0 * c) / 2.0;
    let dot = Rect::new(left, button.center().1 - side / 2.0, side, side);
    hub::letter(p, dot, (ink, over), "A");
    let line = Rect::new(left + side + 7.0 * c, button.y, long + 2.0 * c, button.h);
    p.text_fit(px, line, Align::Left, ink, verb);
}

/// The game that waits. A finger brings it back.
fn back_in(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let (Some(rect), Some(game)) = (layout::back_in(app), app.session_game()) else { return };
    let push = app.push(Action::BackIn, now);
    let rect = rect.scaled(1.0 - 0.05 * push);
    let round = rect.h / 2.0;
    hub::glass(p, c, rect, round, hub::quiet_glass(t).alpha(0.9), push);
    p.stroke(rect, round, 1.6 * c, t.accent);
    let side = rect.h - 10.0 * c;
    let place = Rect::new(rect.x + 9.0 * c, rect.y + 5.0 * c, side, side);
    stage::flat(app, p, Cart::Game(game), place.center(), side, 0.0, 1.0);
    let left = place.x + side + 8.0 * c;
    let line = Rect::new(left, rect.y + 5.0 * c, rect.x + rect.w - left - 12.0 * c, 16.0 * c);
    p.text_fit(12.2 * c, line, Align::Left, t.accent, "Jump back in");
    let name = app.names[game].clone();
    p.quiet_fit(10.4 * c, line.offset(0.0, 14.5 * c), Align::Left, t.muted, &name);
}

/// The apps in an open folder. They look like the games, with their icon on the label.
pub fn apps(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let page = layout::apps(app);
    let scroll = app.app_scroll.at(now);
    let focus = if app.railed() { app.focus(now) } else { 1.0 };
    let clip = layout::tray(app);
    p.quad_clip = clip;
    let before = p.clip(clip);
    let shown = app.apps_shown();
    let focused = app.dock.is_none();
    let unit = app.unit_at(layout::app_unit(app, &page), now);
    let moves = app.regridding(now).is_some();
    // Its name is below it.
    let size = 60.0 * unit;
    let middle = |cell: Rect| (cell.center().0, cell.y + 1.5 * c + size / 2.0);
    if focused && !shown.is_empty() {
        let lift = app.lift.at(now) * focus;
        let own = app.app_selected.min(shown.len() - 1);
        let (shift, new) = app.arrival(page.depth(own / page.columns, scroll), now);
        let (dx, dy) = arriving(&page, shift * c);
        for (index, share) in app.lights(own, now) {
            if share < 0.01 || index >= shown.len() {
                continue;
            }
            let cell = app.placed(index, &page, scroll, now).offset(dx, dy);
            let size = size * if index == own { 1.0 + CHOSEN * lift } else { 1.0 };
            let light = stage::outline(app, Cart::App(shown[index]), middle(cell), size);
            stage::halo(p, c, light, t.cursor, focus * new, share);
        }
    }
    let mut names = Vec::new();
    for index in beside_leaf(app, &page, shown.len(), scroll) {
        app.app_icon(shown[index]);
    }
    let all = app.on_grid(&page, (shown.len(), app.app_selected), scroll, now);
    for Stand { index, line, cell, shows } in all {
        let entry = shown[index];
        let on = index == app.app_selected;
        let lift = if on { app.lift.at(now) * focus } else { 0.0 };
        let (shift, new) = app.arrival(page.depth(line, scroll), now);
        let new = new * shows;
        let (dx, dy) = arriving(&page, shift * c);
        let cell = cell.offset(dx, dy);
        let push = app.push(Action::App(index), now);
        let size = size * (1.0 + CHOSEN * lift) * (1.0 - 0.08 * push);
        let sways = on && focused && !app.prefs.reduced_motion && app.prefs.waves;
        let turn = leaning(lift, sways, now);
        let detail = piece_detail(size, on);
        stage::cart(app, p, Cart::App(entry), middle(cell), size, turn, new, detail);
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
        match self.lower_page() {
            _ if !self.something_chosen() => None,
            View::Tab(Tab::Home) if self.is_quick() => Some(self.quick_verb()),
            View::Tab(Tab::Collection) => {
                let selected = self.shown.get(self.selected).copied();
                let resumes = selected.is_some_and(|index| self.is_parked(&self.games[index].id));
                Some(if resumes { "Resume" } else { "Start" })
            }
            _ => Some("Open"),
        }
    }

    /// How much the page of the chosen folder shows.
    fn folder_size(&self) -> usize {
        if self.holds_apps() { self.apps_shown().len() } else { self.shown.len() }
    }

    /// What is below a folder on the first page.
    pub(crate) fn folder_name(&self, index: usize) -> String {
        match self.quick_game().filter(|_| index == quick::LAST) {
            Some(game) => self.names[game].clone(),
            None => self.filter_label(index),
        }
    }

    /// The same name, borrowed, so drawing it every frame allocates nothing.
    pub(crate) fn folder_title(&self, index: usize) -> std::borrow::Cow<'_, str> {
        use std::borrow::Cow;
        if let Some(game) = self.quick_game().filter(|_| index == quick::LAST) {
            return Cow::Borrowed(&self.names[game]);
        }
        if let Some(name) = self.custom_label(index) {
            return Cow::Borrowed(name);
        }
        self.usual_title(index)
    }

    /// The name and the count of a folder for the upper screen. Inside All apps, a chosen kind
    /// of apps names itself and counts only its own apps, as the chips below do.
    pub(crate) fn folder_caption(&self, index: usize) -> (String, String) {
        let kind = self
            .app_kind
            .filter(|_| self.inside && self.filters.get(index) == Some(&Filter::Android));
        let Some(kind) = kind else {
            return (self.filter_label(index), self.folder_line(index));
        };
        let count = self.apps_shown().len();
        let word = if count == 1 { "app" } else { "apps" };
        (kind.label().to_owned(), format!("{count} {word}"))
    }

    /// How much is in a folder, in words.
    pub(crate) fn folder_line(&self, index: usize) -> String {
        let mut buf = [0; 32];
        self.folder_about(index, &mut buf).to_owned()
    }

    /// How much is in a folder, written into `buf`, so drawing it allocates nothing.
    pub(crate) fn folder_about<'a>(&self, index: usize, buf: &'a mut [u8; 32]) -> &'a str {
        let count = self.closed.get(index).map_or(0, |folder| folder.count);
        let apps = matches!(self.filters.get(index), Some(Filter::Media | Filter::Android));
        let word = match (apps, count) {
            (true, 1) => "app",
            (true, _) => "apps",
            (false, 1) => "game",
            (false, _) => "games",
        };
        let mut digits = [0u8; 20];
        let written = Self::decimal(count, &mut digits);
        let mut len = 0;
        for b in written.as_bytes().iter().chain(std::iter::once(&b' ')).chain(word.as_bytes()) {
            buf[len] = *b;
            len += 1;
        }
        std::str::from_utf8(&buf[..len]).unwrap_or("")
    }

    /// A number written into `digits`, without allocating.
    pub(crate) fn decimal(mut n: usize, digits: &mut [u8; 20]) -> &str {
        let mut d = digits.len();
        loop {
            d -= 1;
            digits[d] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        std::str::from_utf8(&digits[d..]).unwrap_or("")
    }

    /// The system of a game, and how long it was played.
    pub(crate) fn game_line(&self, index: usize) -> String {
        let game = &self.games[index];
        if self.is_out(index) {
            return format!("{}, on a card that is out", game.system);
        }
        if self.is_parked(&game.id) {
            return format!("{}, paused", game.system);
        }
        format!("{}, {}", game.system, self.play_line(&game.id))
    }
}

#[cfg(test)]
mod tests {
    use cartigan_core::game::Game;

    use super::*;
    use crate::art::printed;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    fn closed(prefs: Prefs) -> App {
        let prefs = Prefs { face: Face::Tiles, folder_rows: 3, ..prefs };
        let mut app = App::new(prefs, Fonts::new(None));
        let games = (0..24).map(|at| Game {
            id: at.to_string(),
            title: format!("Game {at}"),
            system: ["GBA", "NDS", "PSP", "PS1", "N64", "GBC"][at % 6].into(),
            ..Game::default()
        });
        app.set_games(games.collect(), 0.0);
        app
    }

    #[test]
    fn a_message_on_a_cramped_wide_home_goes_above_the_dock() {
        for alone in [false, true] {
            let mut app = closed(Prefs::default());
            if alone {
                app.stand_alone(Some((1920.0, 1080.0)));
            } else {
                app.resize(Screen::Lower, 1920.0, 1080.0);
            }
            app.view = View::Tab(Tab::Home);
            let c = layout::lower(&app);
            let gap = wide_toast_gap(&app, c).expect("room between the dock and Open");
            assert!(wide_toast_fits(gap, c, 1));
            assert!(wide_toast_fits(gap, c, 2));
            let lower = Rect { h: 34.0 * c, ..gap };
            assert!(wide_toast_fits(lower, c, 1));
            assert!(!wide_toast_fits(lower, c, 2));
            assert!(!wide_toast_fits(Rect { h: 30.0 * c, ..gap }, c, 1));
            assert!(!wide_toast_fits(Rect { w: 79.0 * c, ..gap }, c, 1));

            let usual = Rect::new(100.0, 100.0, 100.0 * c, 30.8 * c);
            let inside = toast_place(&app, c, usual, false, Some(gap));
            assert!((inside.center().1 - layout::dock_line(&app)).abs() < 0.01);

            app.prefs.bubbles = vec![Dock::Store; 40];
            let gap = wide_toast_gap(&app, c);
            assert_eq!(gap, None, "alone: {alone}");
            for short in [false, true] {
                let placed = toast_place(&app, c, usual, short, gap);
                assert_eq!(placed.w, usual.w);
                assert!(placed.h > 0.0);
                let dock = if app.is_wide() { 23.0 } else { 18.0 };
                let floor = layout::primary(&app).y.min(layout::dock_line(&app) - dock * c);
                assert!(placed.y >= 0.0 && placed.y + placed.h <= floor + 0.01, "{placed:?}");
            }

            app.prefs.bubbles.clear();
            assert!(wide_toast_gap(&app, c).is_some());
        }
    }

    #[test]
    fn the_light_turns_around_from_where_it_is() {
        let mut app = closed(Prefs::default());
        let share = |app: &App, place: usize, now: f64| -> f32 {
            let all = app.lights(app.filter, now);
            assert!((all.iter().map(|light| light.1).sum::<f32>() - 1.0).abs() < 0.001);
            all.iter().filter(|light| light.0 == place).map(|light| light.1).sum()
        };
        let old = app.filter;
        assert_eq!(share(&app, old, 1.0), 1.0);
        app.button(Button::Right, 1.0);
        app.button_up(Button::Right, 1.0);
        let new = app.filter;
        let there = (share(&app, old, 1.05), share(&app, new, 1.05));
        assert!(there.0 > 0.05 && there.1 > 0.05, "it is on its way: {there:?}");
        app.button(Button::Left, 1.05);
        let here = (share(&app, old, 1.05), share(&app, new, 1.05));
        assert!((here.0 - there.0).abs() < 0.001 && (here.1 - there.1).abs() < 0.001, "{here:?}");
        assert_eq!((share(&app, old, 2.0), share(&app, new, 2.0)), (1.0, 0.0));
    }

    /// Draws the lower screen until every picture that it asks for is there.
    fn drawn(app: &mut App, p: &mut Painter, now: f64) {
        for _ in 0..40 {
            app.draw(Screen::Lower, p, now);
            for request in std::iter::from_fn(|| app.art.next_request()).collect::<Vec<_>>() {
                app.art.put(&request, printed(&app.fonts, &request.source, request.max));
            }
        }
    }

    /// With a folder for each of twenty systems.
    fn twenty(prefs: Prefs) -> App {
        let mut app = App::new(prefs, Fonts::new(None));
        let games = (0..80).map(|at| Game {
            id: at.to_string(),
            title: format!("Game {at}"),
            system: format!("System {:02}", at % 20),
            ..Game::default()
        });
        app.set_games(games.collect(), 0.0);
        app
    }

    #[test]
    fn a_held_direction_slides_the_row_and_never_fades_it() {
        use crate::prefs::Arrange;
        /// As the controller repeats a held direction.
        const STEPS: (f64, f64) = (0.32, 0.085);
        let screens = [
            (None, (1240.0, 1080.0)),
            (None, (640.0, 480.0)),
            (Some((1920.0, 1080.0)), (0.0, 0.0)),
            (Some((720.0, 720.0)), (0.0, 0.0)),
        ];
        let faces = [Face::Tiles, Face::Carousel, Face::Together];
        let ways = faces.into_iter().flat_map(|face| [(face, 0), (face, 1), (face, 3)]);
        for ((face, folder_rows), (alone, size)) in
            ways.flat_map(|way| screens.map(|screen| (way, screen)))
        {
            let mut app = twenty(Prefs { face, folder_rows, ..Prefs::default() });
            // Some folders show their games in a way of their own, which is nothing that Home shows.
            for index in (0..app.filters.len()).step_by(3) {
                app.filter = index;
                let key = app.folder_key().expect("a name");
                app.prefs.folder_views.insert(key, Arrange::Shelf);
            }
            app.filter = 0;
            match alone {
                Some(_) => app.stand_alone(alone),
                None => app.resize(Screen::Lower, size.0, size.1),
            }
            let mut p = Painter::new(Fonts::new(None));
            app.draw(Screen::Lower, &mut p, 1.0);
            let (on, back) = match face {
                Face::Together if alone.is_none() => (Button::Down, Button::Up),
                _ => (Button::Right, Button::Left),
            };
            let mut now = 3.0;
            for way in [on, back] {
                app.button(way, now);
                let mut next = now + STEPS.0;
                let (mut still, mut steps, mut last) = (0, 0, app.filter);
                while still < 12 {
                    now += 1.0 / 60.0;
                    if now >= next {
                        app.button(way, now);
                        next += STEPS.1;
                        still = if app.filter == last { still + 1 } else { 0 };
                    }
                    app.draw(Screen::Lower, &mut p, now);
                    let what = format!("{face:?} {folder_rows} {alone:?} {size:?} {way:?} {last}");
                    assert!(p.passage.is_none(), "{what}: the row fades");
                    let (page, scroll) = (layout::home(&app), app.rail.at(now));
                    let (cell, area) = (page.rect(app.home_place(), scroll), page.area);
                    let seen = cell.intersect(&area);
                    let share = seen.w * seen.h / (cell.w * cell.h);
                    steps += u32::from(app.filter != last);
                    let faint = (0..5).any(|line| app.arrival(line as f32, now).1 < 1.0);
                    assert!(steps < 2 || !faint, "{what}, step {steps}: the games fade in again");
                    // The first ones start from a page that stands still, like single presses. Where
                    // only one folder fits, it has come in for the most part before the next.
                    let one = page.visible < 2.0;
                    if steps >= 5 && (!one || now + 1.0 / 60.0 >= next) {
                        let least = if one { 0.6 } else { 0.9 };
                        assert!(share > least, "{what}, step {steps}: {share:.2} of it shows");
                    }
                    last = app.filter;
                }
                app.button_up(way, now);
                now += 1.0;
            }
        }
    }

    #[test]
    fn single_presses_and_less_motion_stay_as_they_are() {
        for reduced_motion in [false, true] {
            let mut app = twenty(Prefs { reduced_motion, ..Prefs::default() });
            app.resize(Screen::Lower, 1240.0, 1080.0);
            let mut p = Painter::new(Fonts::new(None));
            app.draw(Screen::Lower, &mut p, 1.0);
            for step in 0..8 {
                // Held with less motion, one by one without.
                let now = 3.0 + f64::from(step) * if reduced_motion { 0.085 } else { 0.6 };
                let (from, to) = (app.rail.at(now), app.rail.target());
                assert!((from - to).abs() < 1e-4, "it came to rest");
                app.button(Button::Right, now);
                let page = layout::home(&app);
                let row = (app.home_place() / page.columns) as f32;
                let to = to.clamp((row + 1.0 - page.visible).max(0.0), row);
                let to = to.min(page.limit(app.home_count()));
                assert!((app.rail.target() - to).abs() < 1e-4, "{step}");
                let time = if reduced_motion { 0.0 } else { 0.28 };
                assert!((app.rail.end() - now - time).abs() < 1e-6, "{step}");
                app.draw(Screen::Lower, &mut p, now);
                assert!(p.passage.is_none(), "{step}");
                if reduced_motion {
                    assert!((app.rail.at(now) - to).abs() < 1e-4, "it is there at once");
                }
            }
        }
    }

    #[test]
    fn the_name_of_a_folder_never_leaves_its_glass() {
        use crate::paint::{KIND_GLYPH, KIND_PLATE};
        let mut app = twenty(Prefs::default());
        app.resize(Screen::Lower, 1240.0, 1080.0);
        let names =
            ["GB", "PC Engine", "Game Boy Advance", "Wii", "A name that is far too long for it"];
        for index in 0..app.filters.len() {
            app.filter = index;
            let key = app.folder_key().expect("a name");
            app.prefs.folder_names.insert(key, names[index % names.len()].into());
        }
        app.filter = 0;
        let mut p = Painter::new(Fonts::new(None));
        app.draw(Screen::Lower, &mut p, 1.0);
        let mut seen = 0;
        for frame in 0..180 {
            let now = 3.0 + f64::from(frame) / 60.0;
            if frame % 5 == 0 {
                app.button(Button::Right, now);
            }
            app.draw(Screen::Lower, &mut p, now);
            let c = layout::lower(&app);
            let ends = |s: &crate::paint::Sprite| (s.rect[0] - s.rect[2], s.rect[0] + s.rect[2]);
            let mut top = p.sprites.iter().filter(|s| s.rect[1] < 42.0 * c);
            let glass = top.find(|s| s.shape[3] == KIND_PLATE).map(ends).expect("a plate");
            let words =
                p.sprites.iter().filter(|s| s.shape[3] == KIND_GLYPH && s.rect[1] < 42.0 * c);
            let words: Vec<_> = words.map(ends).filter(|word| word.0 < glass.1).collect();
            seen += words.len();
            let last = words.iter().fold(0.0, |last: f32, word| last.max(word.1));
            assert!(last <= glass.1 - 8.0 * c, "{frame}: {last} in {glass:?}");
        }
        assert!(seen > 500, "{seen}");
    }

    #[test]
    fn a_menu_stays_while_it_moves_the_folder() {
        use crate::app::{Menu, Row};
        let mut app = twenty(Prefs::default());
        app.resize(Screen::Lower, 1240.0, 1080.0);
        app.filter = 3;
        let mut p = Painter::new(Fonts::new(None));
        app.draw(Screen::Lower, &mut p, 1.0);
        app.open_menu(Menu::Folder, 1.0);
        let rows = app.menu_rows(Menu::Folder);
        app.panel_row = rows.iter().position(|row| *row == Row::FolderLater).expect("it");
        for now in [1.0, 2.0] {
            app.draw(Screen::Lower, &mut p, now);
        }
        assert!(p.passage.is_none(), "it is open");
        for step in 0..5 {
            let (now, before) = (3.0 + f64::from(step), app.filter);
            app.button(Button::A, now);
            app.button_up(Button::A, now);
            app.draw(Screen::Lower, &mut p, now + 0.02);
            assert_eq!(app.filter, before + 1);
            assert!(p.passage.is_none(), "{step}: the menu fades");
        }
    }

    #[test]
    fn a_held_direction_never_fades_what_is_in_a_folder() {
        use crate::prefs::Arrange;
        for arrange in Arrange::ALL {
            let mut app = closed(Prefs { arrange, ..Prefs::default() });
            app.resize(Screen::Lower, 1240.0, 1080.0);
            let mut p = Painter::new(Fonts::new(None));
            app.draw(Screen::Lower, &mut p, 1.0);
            app.button(Button::A, 1.0);
            app.button_up(Button::A, 1.0);
            app.draw(Screen::Lower, &mut p, 1.1);
            for way in [Button::Right, Button::Left] {
                for step in 0..60 {
                    let now = 3.0 + f64::from(step) * 0.085;
                    app.button(way, now);
                    for frame in 0..5 {
                        app.draw(Screen::Lower, &mut p, now + 0.017 * f64::from(frame));
                        assert!(p.passage.is_none(), "{arrange:?} {way:?} {step}");
                    }
                }
                app.button_up(way, 9.0);
            }
        }
    }

    #[test]
    fn the_light_is_never_between_two_games() {
        let mut app = closed(Prefs::default());
        app.resize(Screen::Lower, 1240.0, 1080.0);
        let mut p = Painter::new(Fonts::new(None));
        app.button(Button::A, 1.0);
        app.button_up(Button::A, 1.0);
        drawn(&mut app, &mut p, 3.0);
        app.button(Button::Right, 3.0);
        app.button_up(Button::Right, 3.0);
        let page = layout::grid(&app);
        let cells = [0, 1].map(|place| page.rect(place, 0.0).center().0);
        let light = app.theme().cursor.0;
        let mut seen = [0; 2];
        for frame in 0..15 {
            app.draw(Screen::Lower, &mut p, 3.0 + f64::from(frame) / 60.0);
            for sprite in p.sprites.iter().filter(|sprite| sprite.top[..3] == light[..3]) {
                let on = cells.iter().position(|x| (x - sprite.rect[0]).abs() < 3.0);
                let on = on.unwrap_or_else(|| panic!("frame {frame}: {:?}", sprite.rect));
                seen[on] += 1;
            }
        }
        assert!(seen.iter().all(|many| *many > 5), "{seen:?}");
    }

    #[test]
    fn covers_stay_after_a_game_while_they_are_on_the_graphics_chip() {
        // Its plastic has the color of the cover, so that has to stay too.
        let finishes = (0..24).map(|at| (at.to_string(), 8)).collect();
        let dyes = Prefs { grid: 5, finishes, reduced_motion: true, ..Prefs::default() };
        for opened in [false, true] {
            let mut app = closed(dyes.clone());
            app.resize(Screen::Lower, 1240.0, 1080.0);
            let mut p = Painter::new(Fonts::new(None));
            if opened {
                app.button(Button::A, 1.0);
                app.button_up(Button::A, 1.0);
            }
            drawn(&mut app, &mut p, 3.0);
            let before = (p.quads.clone(), p.bodies.clone());
            let prints = |quads: &[crate::paint::Quad]| {
                quads.iter().filter(|quad| quad.info[0] == crate::paint::LAYER_ART as f32).count()
            };
            assert!(prints(&before.0) > 12, "more than a game leaves in memory");
            app.art.rest();
            app.draw(Screen::Lower, &mut p, 3.0);
            assert_eq!(prints(&p.quads), prints(&before.0), "opened: {opened}");
            assert!(p.quads == before.0 && p.bodies == before.1, "opened: {opened}");
        }
    }

    #[test]
    fn a_folder_holds_its_own_games_as_what_they_are() {
        let app = closed(Prefs::default());
        for index in 0..app.filters.len() {
            let inside = app.folder_carts(index);
            assert_eq!(inside.len(), app.closed[index].count.min(3));
            for cart in inside {
                let Cart::Game(game) = cart else { panic!("{cart:?}") };
                if let Filter::System(system) = &app.filters[index] {
                    assert_eq!(app.games[game].system, *system);
                }
                let round = ["PSP", "PS1"].contains(&app.games[game].system.as_str());
                assert_eq!(cart.die(&app).is_disc(), round);
                // The light around it has its shape.
                let (seen, bend) = stage::outline(&app, cart, (100.0, 100.0), 80.0);
                assert_eq!((seen.w == seen.h && bend == seen.w / 2.0), round, "{seen:?}");
            }
        }
    }

    #[test]
    fn borrowed_folder_names_match_the_old_names_for_every_filter() {
        let mut app = closed(Prefs::default());
        app.filters = vec![
            Filter::All,
            Filter::Favorites,
            Filter::Recent,
            Filter::Media,
            Filter::Android,
            Filter::Progress(Progress::Playing),
            Filter::Progress(Progress::Finished),
            Filter::Progress(Progress::Someday),
            Filter::Shelf("Shelf".into()),
            Filter::System("GBA".into()),
            Filter::Source("content://roms/tree/1234".into()),
            Filter::Search,
        ];
        app.query = "kart".into();
        app.sources = vec![("content://roms/tree/1234".into(), "ROMs".into())];
        let check = |app: &App| {
            for index in 0..app.filters.len() {
                assert_eq!(
                    app.folder_name(index),
                    app.folder_title(index),
                    "{:?}",
                    app.filters[index]
                );
            }
        };
        check(&app);
        for (key, name) in [
            ("all", "Everything"),
            ("favorites", "Loved"),
            ("recent", "Latest"),
            ("media", "Songs"),
            ("android", "Apps"),
            ("progress:Playing", "Now"),
            ("progress:Finished", "Done"),
            ("progress:Someday", "Later"),
            ("shelf:Shelf", "Mine"),
            ("system:GBA", "Handheld"),
            ("source:content://roms/tree/1234", "Card"),
        ] {
            app.prefs.folder_names.insert(key.into(), name.into());
        }
        check(&app);
        assert_eq!(app.folder_title(0), "Everything");
        assert_eq!(app.folder_title(9), "Handheld");
        assert_eq!(app.folder_title(10), "Card");
    }
}

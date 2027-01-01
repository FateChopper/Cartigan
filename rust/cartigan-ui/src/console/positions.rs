//! Themes that are made like a console: not only their colors and shapes, but also where things are
//! on the lower screen. The drawings, names and sounds are Cartigan's own.
//!
//! A [`Plan`] says where everything is. The pages ask [`crate::layout`] as ever, which asks here
//! first, so drawing and touch agree without knowing.

use super::*;
use crate::app::{App, Button, Tab, View};
use crate::geometry::Rect;
use crate::layout::{self, HEAD, KINDS, Page};
use crate::tween::mix;

// Where everything is -----------------------------------------------------------------------------

/// Width and height of the lower screen in units, and the unit.
pub(super) fn frame(app: &App) -> (f32, f32, f32) {
    let ((w, h), c) = (app.size(crate::app::Screen::Lower), layout::lower(app));
    (w / c, h / c, c)
}

pub(super) fn at(c: f32, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x * c, y * c, w * c, h * c)
}

pub(super) fn is_closed(app: &App) -> bool {
    app.lower_page() == View::Tab(Tab::Home)
}

pub(crate) fn tray(app: &App) -> Option<Rect> {
    let plan = app.scheme()?;
    let (w, h, c) = frame(app);
    let kinds = if app.kinds_shown().is_empty() { 0.0 } else { KINDS };
    // Channels go up to the edge.
    let top = match plan {
        Plan::Channel if is_closed(app) => 7.0,
        Plan::Rails if is_closed(app) => 16.0,
        _ => HEAD,
    } + kinds;
    let foot = match plan {
        Plan::Channel => 98.0,
        Plan::Rails if is_closed(app) => 126.0,
        Plan::Rails => 112.0,
        Plan::Crossbar => 50.0,
        _ => 58.0,
    };
    Some(at(c, 0.0, top, w, h - top - foot))
}

/// Leaves of `columns` cells side by side.
pub(super) fn leaves(
    app: &App,
    tray: Rect,
    pad: f32,
    columns: usize,
    high: f32,
    lean: f32,
) -> Page {
    let c = layout::lower(app);
    let wide = (tray.w - 2.0 * pad * c) / (columns as f32 + lean);
    let lines = (tray.h / (high * c) + 0.2).floor().max(1.0);
    Page {
        area: tray,
        pad: pad * c,
        columns,
        cell: (wide, tray.h / lines),
        visible: 1.0,
        across: true,
        lines: lines as usize,
        lean,
    }
}

/// The folders.
pub(crate) fn home(app: &App) -> Page {
    let (tray, c) = (layout::tray(app), layout::lower(app));
    let row = |area: Rect, pad: f32, wide: f32| Page {
        area,
        pad,
        columns: 1,
        cell: (wide, area.h),
        visible: ((area.w - 2.0 * pad) / wide).max(1.0),
        across: true,
        lines: 0,
        lean: 0.0,
    };
    match app.scheme() {
        Some(Plan::Channel) => leaves(app, tray, 20.0, 4, 84.0, 0.0),
        Some(Plan::Square) => leaves(app, tray, 18.0, 5, 82.0, 0.0),
        Some(Plan::Crossbar) => {
            let wide = STEP * c;
            let pad = CROSS * tray.w - wide / 2.0;
            let mut page = row(Rect { h: 100.0 * c, ..tray }, pad, wide);
            page.visible = 1.0;
            page
        }
        Some(Plan::Blades) => {
            let wide = 120.0 * c;
            let mut page = row(tray, (tray.w - wide) / 2.0, wide);
            page.visible = 1.0;
            page
        }
        Some(Plan::Rails) => {
            let side = (tray.h - 26.0 * c).min(190.0 * c);
            let area = Rect::new(tray.x, tray.y + 24.0 * c, tray.w, side);
            row(area, 20.0 * c, side + 2.0 * c)
        }
        _ => leaves(app, tray, 16.0, 4, 84.0, 0.5),
    }
}

/// Where the last game is, on a blade of its own.
pub(crate) fn last_place(app: &App, scroll: f32) -> Option<Rect> {
    (app.scheme()? == Plan::Blades).then(|| {
        let (area, away) = (layout::tray(app), -1.0 - scroll);
        let (left, right) = (edge(app, away), edge(app, away + 1.0));
        Rect::new(left, area.y, right - left, area.h)
    })
}

/// How far apart the signs of a cross are, and where the chosen one is.
pub(super) const STEP: f32 = 80.0;
pub(super) const CROSS: f32 = 0.27;
/// How wide a closed blade is, and how many of them there are on each side.
pub(super) const BLADE: f32 = 31.0;
pub(super) const SIDES: f32 = 2.0;

/// The left edge of a blade that is so many places away from the open one.
pub(super) fn edge(app: &App, away: f32) -> f32 {
    let (w, _, c) = frame(app);
    let (left, right) = (SIDES * BLADE, w - SIDES * BLADE);
    c * if away <= 0.0 {
        left + BLADE * away
    } else if away <= 1.0 {
        mix(left, right, away)
    } else {
        right + BLADE * (away - 1.0)
    }
}

/// The middle of a sign or an open blade, and how wide it is, for plans that turn.
pub(crate) fn turned_to(
    app: &App,
    page: &Page,
    place: f32,
    scroll: f32,
) -> Option<((f32, f32), f32)> {
    let c = layout::lower(app);
    let away = place - scroll;
    let near = 1.0 - away.abs().min(1.0);
    match app.scheme()? {
        Plan::Crossbar => {
            let x = page.area.x + CROSS * page.area.w + away * STEP * c;
            Some(((x, page.area.y + 38.0 * c), mix(38.0, 54.0, near) * c))
        }
        Plan::Blades => {
            let (left, right) = (edge(app, away), edge(app, away + 1.0));
            Some((((left + right) / 2.0, page.area.y + 40.0 * c), mix(30.0, 60.0, near) * c))
        }
        _ => None,
    }
}

/// The folder under a finger, where they aren't in cells. Nothing if the cells know.
pub(crate) fn hit(app: &App, scroll: f32, (x, y): (f32, f32)) -> Option<Option<usize>> {
    (app.scheme()? == Plan::Blades).then(|| {
        let area = layout::tray(app);
        if y < area.y || y > area.y + area.h {
            return None;
        }
        (0..app.home_count()).find(|index| {
            let away = *index as f32 - scroll;
            // The open one has its games, which are found on their own.
            let open = away.abs() < 0.5;
            (edge(app, away)..edge(app, away + 1.0)).contains(&x) && (!open || y < taste_top(app))
        })
    })
}

pub(super) fn taste_top(app: &App) -> f32 {
    let (tray, c) = (layout::tray(app), layout::lower(app));
    tray.y + if app.scheme() == Some(Plan::Blades) { 86.0 } else { 98.0 } * c
}

/// How many games of the chosen folder show below it.
pub(crate) fn tasted(app: &App) -> Option<usize> {
    app.scheme().filter(|plan| plan.turns())?;
    let (tray, c) = (layout::tray(app), layout::lower(app));
    Some(((tray.y + tray.h - taste_top(app)) / (LINE * c)).max(0.0) as usize)
}

/// How high a row of them is.
pub(super) const LINE: f32 = 33.0;

/// One of these games.
pub(crate) fn taste(app: &App, place: usize) -> Option<Rect> {
    let plan = app.scheme().filter(|plan| plan.turns())?;
    let (w, _, c) = frame(app);
    let top = taste_top(app) + place as f32 * LINE * c;
    let (left, right) = if plan == Plan::Blades {
        (SIDES * BLADE + 14.0, w - SIDES * BLADE - 12.0)
    } else {
        (CROSS * w - 20.0, w - 14.0)
    };
    Some(Rect::new(left * c, top, (right - left) * c, LINE * c))
}

/// What is open.
pub(crate) fn title(app: &App) -> Option<Rect> {
    let plan = app.scheme()?;
    let (w, _, c) = frame(app);
    let right = match plan {
        Plan::Channel | Plan::Rails => w - 14.0,
        Plan::Crossbar if app.dock_items().is_empty() => w - 14.0,
        Plan::Crossbar => layout::dock(app, 0).x / c - 8.0,
        _ => return None,
    };
    Some(at(c, 16.0, 9.0, right - 16.0, 32.0))
}

/// How wide the key for a word is.
pub(super) fn key_wide(label: &str) -> f32 {
    match label.len() {
        0 => 38.0,
        1..=5 => 75.0,
        _ => 91.0,
    }
}

/// The keys for what else can be done.
pub(crate) fn action(app: &App, index: usize) -> Option<Rect> {
    let plan = app.scheme()?;
    let (w, h, c) = frame(app);
    let all = app.actions();
    let (key, label) = *all.get(index)?;
    let before: f32 = all.iter().take(index).map(|(_, label)| key_wide(label)).sum();
    Some(match (plan, key) {
        (Plan::Channel, Button::X) => at(c, 10.0, h - 77.0, 68.0, 68.0),
        (Plan::Channel, Button::L3) => at(c, w - 122.0, h - 84.0, 38.0, 40.0),
        (Plan::Channel, _) => at(c, 84.0, h - 84.0, key_wide(label), 40.0),
        (Plan::Crossbar, _) => at(c, 12.0 + before, h - 45.0, key_wide(label), 40.0),
        (Plan::Rails, _) => {
            let right = layout::primary(app).x / c - 6.0;
            at(c, right - before - key_wide(label), h - 46.0, key_wide(label), 40.0)
        }
        _ => return None,
    })
}

/// The key that opens or starts what is chosen.
pub(crate) fn primary(app: &App) -> Option<Rect> {
    let (w, h, c) = frame(app);
    Some(match app.scheme()? {
        Plan::Channel => at(c, w - 78.0, h - 77.0, 68.0, 68.0),
        Plan::Crossbar => at(c, w - 118.0, h - 45.0, 106.0, 40.0),
        Plan::Rails => at(c, w - 124.0, h - 46.0, 112.0, 40.0),
        _ => return None,
    })
}

/// One of the round buttons.
pub(crate) fn dock(app: &App, index: usize) -> Option<Rect> {
    let plan = app.scheme()?;
    let (w, h, c) = frame(app);
    let count = app.dock_items().len() as f32;
    let index = index as f32;
    Some(match plan {
        Plan::Channel => {
            let step = (40.0f32).min((w - 176.0) / count.max(1.0));
            at(c, w / 2.0 + (index - count / 2.0) * step, h - 47.0, step, 44.0)
        }
        Plan::Crossbar => {
            let step = (38.0f32).min((w - 160.0) / count.max(1.0));
            at(c, w - 10.0 - (count - index) * step, 3.0, step, 42.0)
        }
        Plan::Rails => {
            let step = (54.0f32).min((w - 20.0) / count.max(1.0));
            at(c, w / 2.0 + (index - count / 2.0) * step, h - 108.0, step, 54.0)
        }
        _ => return None,
    })
}

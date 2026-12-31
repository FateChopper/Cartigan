//! Themes that are made like a console: not only their colors and shapes, but also where things are
//! on the lower screen. The drawings, names and sounds are Cartigan's own.
//!
//! A [`Plan`] says where everything is. The pages ask [`crate::layout`] as ever, which asks here
//! first, so drawing and touch agree without knowing.

use crate::app::{App, Button, Panel, Screen, Tab, View};
use crate::geometry::Rect;
use crate::home::emblem;
use crate::hub;
use crate::layout::{self, Action, HEAD, KINDS, Page};
use crate::outfit::{Coat, Outfit};
use crate::paint::{Align, Painter};
use crate::prefs::Face;
use crate::quick;
use crate::regrid::Stand;
use crate::skin::Skin;
use crate::stage::{self, Cart, Piece};
use crate::text::Weight;
use crate::theme::{Color, Theme, Waves};
use crate::tween::mix;

/// Where things are on the lower screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Plan {
    /// Round drops, every other line half a drop further.
    Drops,
    /// Signs in a row, and what is in the chosen one below it.
    Crossbar,
    /// Upright blades. The chosen one is open.
    Blades,
    /// One row of large squares, with the round buttons below it.
    Rails,
    /// Four by three channels over a bar with two large round keys.
    Channel,
    /// Many small squares.
    Square,
}

impl Plan {
    pub(crate) fn of(outfit: Outfit) -> Option<Self> {
        Some(match outfit {
            Outfit::Drops => Self::Drops,
            Outfit::Crossbar => Self::Crossbar,
            Outfit::Blades => Self::Blades,
            Outfit::Rails => Self::Rails,
            Outfit::Channel => Self::Channel,
            Outfit::Square => Self::Square,
            _ => return None,
        })
    }

    /// Whether one folder is always in the middle of it, and the others turn past.
    pub(crate) fn turns(self) -> bool {
        matches!(self, Self::Crossbar | Self::Blades)
    }
}

impl App {
    /// The plan of the lower screen, if the theme has one and the player wants it. A single wide
    /// screen has one row in every theme.
    pub(crate) fn scheme(&self) -> Option<Plan> {
        let own = self.prefs.face == Face::Own && !self.is_wide();
        Plan::of(self.prefs.outfit).filter(|_| own)
    }
}

// What they are made of ---------------------------------------------------------------------------

/// The colors of a console theme. `own` is the usual theme that it stands on.
pub(crate) fn theme(outfit: Outfit, own: Theme) -> Theme {
    let bare = Color::BLACK.alpha(0.0);
    let (all, shadow) = match outfit {
        Outfit::Drops => (
            [
                0x0b3f78, 0x0d3a70, 0x15497f, 0xffffff, 0xd9eaf9, 0x74e6ff, 0x06294f, 0x5aa9de,
                0x8df3ff,
            ],
            Color::hex(0x062a52).alpha(0.6),
        ),
        Outfit::Crossbar => (
            [
                0x0b2340, 0x12304f, 0x1b3d60, 0xffffff, 0xb9cce0, 0xd7ecff, 0x0b2340, 0x6f97bd,
                0x9fd4ff,
            ],
            Color::BLACK.alpha(0.45),
        ),
        Outfit::Blades => (
            [
                0x0a0f0a, 0x141b13, 0x1f2a1d, 0xf4fff0, 0xaec4a8, 0x9be22d, 0x0c1504, 0x4f7a24,
                0xb8ff45,
            ],
            Color::BLACK.alpha(0.5),
        ),
        Outfit::Rails => (
            [
                0xebebeb, 0xfbfbfb, 0xf0f0f0, 0x2d2d2d, 0x5c5c5c, 0x2f4fe0, 0xffffff, 0xcdcdcd,
                0x00a7c0,
            ],
            bare,
        ),
        Outfit::Channel => (
            [
                0xf0f2f4, 0xffffff, 0xeef3f6, 0x3a3f45, 0x5c646b, 0x00739e, 0xffffff, 0xb4bfc6,
                0x35b4e0,
            ],
            Color::WHITE.alpha(0.9),
        ),
        _ => (
            [
                0xeaf5fa, 0xffffff, 0xebf6fb, 0x34444c, 0x54646c, 0x1467b8, 0xffffff, 0xa9d3e5,
                0x2aa9dc,
            ],
            Color::WHITE.alpha(0.9),
        ),
    };
    made(outfit, own, all, shadow)
}

/// Those that are light have the same things in the dark, for the screen beside a game.
pub(crate) fn night(outfit: Outfit) -> Option<[u32; 9]> {
    Some(match outfit {
        Outfit::Rails => [
            0x2d2d2d, 0x3a3a3a, 0x464646, 0xffffff, 0xc6c6c6, 0x35e0f2, 0x14262a, 0x6a6a6a,
            0x35e0f2,
        ],
        Outfit::Channel => [
            0x1e2328, 0x2b3238, 0x363e45, 0xf4f8fa, 0xbac6ce, 0x52cdf2, 0x10222b, 0x67757f,
            0x52cdf2,
        ],
        Outfit::Square => [
            0x15242e, 0x213541, 0x2c4351, 0xf3fafd, 0xb5c9d3, 0x6fd0f5, 0x10232d, 0x4f7487,
            0x6fd0f5,
        ],
        _ => return None,
    })
}

fn made(outfit: Outfit, own: Theme, all: [u32; 9], title_shadow: Color) -> Theme {
    let [back, panel, row, ink, muted, accent, on_accent, edge, cursor] = all.map(Color::hex);
    Theme {
        outfit,
        back,
        panel,
        row,
        ink,
        muted,
        accent,
        on_accent,
        edge,
        cursor,
        reading: ink,
        title: ink,
        title_shadow,
        waves: Waves {
            sky: back.mix(Color::WHITE, 0.2),
            base: back,
            deep: panel.mix(edge, 0.4),
            crest: cursor,
            glint: Color::WHITE,
            accent,
        },
        ..own
    }
}

/// See [`crate::outfit::bend`].
pub(crate) fn bend(outfit: Outfit) -> f32 {
    match outfit {
        Outfit::Crossbar => 0.2,
        Outfit::Blades => 0.4,
        Outfit::Rails => 0.16,
        Outfit::Square => 0.5,
        _ => 1.0,
    }
}

/// See [`Coat::button`].
pub(crate) fn button(coat: &Coat, color: Color) -> (Color, Color) {
    match coat.outfit {
        Outfit::Drops => {
            // As deep as white signs need it.
            let mut deep = (0..8).map(|step| color.mix(Color::BLACK, 0.06 * step as f32));
            let found = deep.clone().find(|deep| 1.05 / (deep.luminance() + 0.05) > 3.1);
            (found.or(deep.next_back()).unwrap_or(color), Color::WHITE)
        }
        Outfit::Crossbar => (coat.panel.mix(color, 0.12), coat.ink),
        Outfit::Blades => (coat.panel.mix(color, 0.08), coat.accent),
        Outfit::Channel => (coat.panel, coat.accent),
        // The sign has the color. A pale one gets darker on white.
        _ if coat.panel.luminance() > 0.5 => (coat.panel, color.mix(Color::BLACK, 0.28)),
        _ => (coat.panel, color.mix(Color::WHITE, 0.35)),
    }
}

/// See [`crate::outfit::plate`].
pub(crate) fn plate(
    p: &mut Painter,
    rect: Rect,
    round: f32,
    (solid, line): (Color, Option<Color>),
    unit: f32,
) {
    let coat = p.coat;
    let alpha = solid.0[3];
    let strong = solid.luminance().max(coat.panel.luminance()) + 0.05
        > 2.0 * (solid.luminance().min(coat.panel.luminance()) + 0.05);
    match coat.outfit {
        Outfit::Drops => {
            p.gradient(rect, round, solid.mix(Color::WHITE.alpha(alpha), 0.22), solid);
            p.stroke(rect, round, 1.1 * unit, Color::WHITE.alpha(0.45 * alpha));
        }
        Outfit::Crossbar => {
            // Barely there, with light along its upper edge.
            let thin = if strong { solid } else { solid.alpha(0.82) };
            p.gradient(rect, round, thin, thin.alpha(0.86));
            p.stroke(rect, round, 0.7 * unit, coat.edge.alpha(0.65 * alpha));
        }
        Outfit::Blades => {
            let low = solid.mix(Color::BLACK.alpha(alpha), 0.35);
            p.gradient(rect, round, solid.mix(Color::WHITE.alpha(alpha), 0.08), low);
            p.stroke(rect, round, 1.1 * unit, coat.accent.alpha(0.55 * alpha));
        }
        Outfit::Rails => {
            p.fill(rect, round, solid);
            if !strong {
                p.stroke(rect, round, 0.8 * unit, coat.edge.alpha(alpha));
            }
        }
        _ => {
            let shade = Color::hex(0x1c3442).alpha(0.22 * alpha);
            p.soft(rect.offset(0.0, 1.1 * unit), round, 2.6 * unit, shade);
            let low = solid.mix(coat.edge.alpha(alpha), if strong { 0.12 } else { 0.28 });
            p.gradient(rect, round, solid.mix(Color::WHITE.alpha(alpha), 0.1), low);
            let edge = if strong { solid.mix(Color::BLACK.alpha(alpha), 0.2) } else { coat.edge };
            let edge = line.map_or(edge, |line| coat.edge.mix(line, 0.25));
            p.stroke(rect, round, unit, edge.alpha(alpha / edge.0[3].max(0.01)));
        }
    }
}

/// How the large folder on the upper screen is made.
pub(crate) struct Shell {
    pub round: f32,
    pub line: f32,
    pub edge: Color,
    pub back: Color,
    pub front: Color,
    /// A bright line near the bottom.
    pub strip: Option<Color>,
    pub sign: Color,
}

pub(crate) fn folder(coat: &Coat, tint: Color) -> Shell {
    let white = Color::WHITE;
    match coat.outfit {
        Outfit::Drops => Shell {
            round: 34.0,
            line: 4.0,
            edge: tint.mix(white, 0.6),
            back: tint.mix(Color::BLACK, 0.35),
            front: tint,
            strip: None,
            sign: white,
        },
        Outfit::Crossbar => Shell {
            round: 5.0,
            line: 2.0,
            edge: coat.edge.mix(white, 0.35),
            back: coat.panel.mix(Color::BLACK, 0.3),
            front: coat.panel.mix(tint, 0.22),
            strip: Some(tint.mix(white, 0.4)),
            sign: white,
        },
        Outfit::Blades => Shell {
            round: 9.0,
            line: 4.0,
            edge: coat.accent.mix(coat.panel, 0.25),
            back: coat.panel.mix(Color::BLACK, 0.4),
            front: coat.panel.mix(white, 0.05),
            strip: Some(coat.accent),
            sign: coat.accent,
        },
        Outfit::Rails => Shell {
            round: 8.0,
            line: 0.0,
            edge: tint,
            back: tint.mix(Color::BLACK, 0.28),
            front: tint,
            strip: None,
            sign: white,
        },
        _ => Shell {
            round: 20.0,
            line: 4.0,
            edge: coat.edge,
            back: coat.panel.mix(coat.edge, 0.45),
            front: coat.panel,
            strip: Some(tint),
            sign: button(coat, tint).1,
        },
    }
}

/// The picture of its lower screen for the store.
pub(crate) fn sample(p: &mut Painter, rect: Rect, c: f32, t: &Theme) {
    let Some(plan) = Plan::of(t.outfit) else { return };
    let Some(wallpaper) = t.outfit.wallpaper() else { return };
    let [sky, ground, first, second] = crate::scene::colors(wallpaper, t.name, None);
    let at = |x: f32, y: f32, w: f32, h: f32| {
        Rect::new(rect.x + x * rect.w, rect.y + y * rect.h, w * rect.w, h * rect.h)
    };
    let colors = [0x2998f6, 0xff507f, 0x25b79d, 0xf5a13c, 0x7f6fe8].map(Color::hex);
    p.gradient(rect, 0.0, sky, ground);
    match plan {
        Plan::Channel => {
            for index in 0..6 {
                let (x, y) = ((index % 3) as f32, (index / 3) as f32);
                let tile = at(0.46 + 0.17 * x, 0.1 + 0.25 * y, 0.15, 0.21);
                p.fill(tile, 2.0 * c, colors[index % 5].mix(Color::WHITE, 0.6));
                p.stroke(tile, 2.0 * c, 0.7 * c, t.edge);
            }
            p.fill(at(0.0, 0.66, 1.0, 0.34), 0.0, t.back.mix(t.edge, 0.35));
            p.fill(at(0.0, 0.65, 1.0, 0.025), 0.0, first);
        }
        Plan::Crossbar => {
            for index in 0..4 {
                let side = if index == 1 { 0.13 } else { 0.08 };
                let (x, y) = (0.5 + 0.13 * index as f32, 0.3);
                let place = at(x - side / 2.0, y - side, side, 2.0 * side);
                p.fill(place, 3.0 * c, t.ink.alpha(if index == 1 { 1.0 } else { 0.5 }));
                if index > 0 {
                    p.fill(at(0.59, 0.36 + 0.1 * index as f32, 0.28, 0.035), 0.0, second);
                }
            }
        }
        Plan::Blades => {
            for index in 0..3 {
                let x = 0.52 + 0.06 * index as f32;
                p.fill(at(x, 0.0, 0.05, 1.0), 0.0, second.mix(first, 0.12 * index as f32));
            }
            p.fill(at(0.7, 0.0, 0.3, 1.0), 0.0, t.row);
            p.fill(at(0.695, 0.0, 0.012, 1.0), 0.0, first);
        }
        Plan::Drops => {
            for index in 0..6 {
                let (x, y) = ((index % 3) as f32 + 0.5 * (index / 3) as f32, (index / 3) as f32);
                let side = 0.25 * rect.h;
                let spot = at(0.44 + 0.17 * x, 0.1 + 0.29 * y, 0.0, 0.0);
                p.ball(Rect { w: side, h: side, ..spot }, 1.0, colors[index % 5]);
            }
        }
        Plan::Rails => {
            p.fill(at(0.0, 0.0, 0.035, 1.0), 0.0, second);
            p.fill(at(0.965, 0.0, 0.035, 1.0), 0.0, first);
            for (index, color) in colors.into_iter().take(2).enumerate() {
                p.fill(at(0.5 + 0.23 * index as f32, 0.16, 0.2, 0.42), 0.0, color);
            }
            p.stroke(at(0.49, 0.13, 0.22, 0.48), 0.0, 1.4 * c, t.cursor);
        }
        Plan::Square => {
            for index in 0..8 {
                let (x, y) = ((index % 4) as f32, (index / 4) as f32);
                let tile = at(0.46 + 0.125 * x, 0.12 + 0.24 * y, 0.1, 0.19);
                p.fill(tile, 4.0 * c, Color::WHITE);
                p.fill(tile.scaled(0.5), 2.0 * c, colors[index % 5]);
            }
        }
    }
}

// Where everything is -----------------------------------------------------------------------------

/// Width and height of the lower screen in units, and the unit.
fn frame(app: &App) -> (f32, f32, f32) {
    let ((w, h), c) = (app.size(crate::app::Screen::Lower), layout::lower(app));
    (w / c, h / c, c)
}

fn at(c: f32, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x * c, y * c, w * c, h * c)
}

fn is_closed(app: &App) -> bool {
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
fn leaves(app: &App, tray: Rect, pad: f32, columns: usize, high: f32, lean: f32) -> Page {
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
const STEP: f32 = 80.0;
const CROSS: f32 = 0.27;
/// How wide a closed blade is, and how many of them there are on each side.
const BLADE: f32 = 31.0;
const SIDES: f32 = 2.0;

/// The left edge of a blade that is so many places away from the open one.
fn edge(app: &App, away: f32) -> f32 {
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

fn taste_top(app: &App) -> f32 {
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
const LINE: f32 = 33.0;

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
fn key_wide(label: &str) -> f32 {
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

// How it is drawn ---------------------------------------------------------------------------------

/// What is on a folder: its sign, how large that is compared to others, its color, and its games.
struct Look {
    icon: &'static Skin,
    size: f32,
    color: Color,
    inside: Vec<Cart>,
    count: Option<usize>,
}

fn look(app: &App, index: usize) -> Look {
    let color = app.folder_color(index);
    if index == quick::LAST {
        let inside = app.quick_game().map(Cart::Game).into_iter().collect();
        return Look { icon: quick::sign(), size: 0.8, color, inside, count: None };
    }
    let (icon, size) = emblem(&app.filters[index]);
    let mut inside = app.folder_carts(index);
    inside.truncate(3);
    let count = app.closed.get(index).map(|folder| folder.count);
    Look { icon, size, color, inside, count }
}

/// A sign in the middle of a place.
fn sign(p: &mut Painter, icon: &Skin, (x, y): (f32, f32), side: f32, color: Color) {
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
fn cells(app: &mut App, p: &mut Painter, t: &Theme, c: f32, plan: Plan, now: f64) {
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
fn dots(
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

type Own = (usize, Rect, f32, f32, f32);

fn cell_of(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    plan: Plan,
    (index, cell, near, push, shown): Own,
    now: f64,
) {
    let look = look(app, index);
    let name = app.folder_name(index);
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
            &name,
            (near * beat, shown),
        ),
        Plan::Rails => {
            square(app, p, t, c, cell.inset(6.0 * c), &look, (near * beat, push, shown));
            if near > 0.0 {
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
        Plan::Square => tile(p, t, c, cell, &look, &name, (near * beat, grow, shown)),
        _ => drop(p, t, c, cell, &look, &name, (near * beat, grow, shown)),
    }
}

/// A channel: a small stage with games on it, and its name along the lower edge.
#[allow(clippy::too_many_arguments)]
fn channel(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    rect: Rect,
    look: &Look,
    name: &str,
    (near, shown): (f32, f32),
) {
    let round = 9.0 * c;
    if near > 0.0 {
        p.soft(rect.inset(-2.0 * c), round, 9.0 * c, t.cursor.alpha(0.55 * near * shown));
    }
    p.soft(rect.offset(0.0, 1.4 * c), round, 3.0 * c, Color::hex(0x24404e).alpha(0.3 * shown));
    let stage = look.color.mix(Color::WHITE, 0.45);
    p.gradient(rect, round, look.color.mix(Color::WHITE, 0.82).alpha(shown), stage.alpha(shown));
    // A floor, on which they stand.
    let low = 18.0 * c;
    let floor = Rect::new(rect.x, rect.y + 0.56 * rect.h, rect.w, 0.44 * rect.h);
    p.gradient(
        floor.inset(0.8 * c),
        0.0,
        Color::WHITE.alpha(0.0),
        Color::WHITE.alpha(0.55 * shown),
    );
    let side = (rect.h - low - 7.0 * c).min(0.56 * rect.w);
    let y = rect.y + 4.0 * c + side / 2.0;
    let count = look.inside.len();
    for (place, cart) in look.inside.iter().enumerate().rev() {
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
    p.text_fit(10.6 * c, words, Align::Center, t.ink.alpha(shown), name);
    p.stroke(rect, round, 1.5 * c, t.edge.alpha(shown));
    if near > 0.0 {
        p.stroke(rect.inset(-2.2 * c), round + 2.2 * c, 3.0 * c, t.cursor.alpha(near * shown));
    }
}

/// A large square in one color, with its games fanned out on it.
fn square(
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
    let count = look.inside.len();
    let side = if count < 2 { 0.62 } else { 0.5 } * rect.w;
    for (place, cart) in look.inside.iter().enumerate().rev() {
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
        p.text_fit(13.0 * c, place, Align::Right, Color::WHITE.alpha(shown), &count.to_string());
    }
    if near > 0.0 {
        // Two lines: one of the page, and one of light.
        p.stroke(rect.inset(-2.4 * c), 0.0, 2.6 * c, t.panel.alpha(near.min(1.0) * shown));
        p.stroke(rect.inset(-5.4 * c), 5.0 * c, 3.4 * c, t.cursor.alpha(near * shown));
    }
}

/// A small white tile with a colored sign. Only the chosen one says its name, in a bubble.
fn tile(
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
fn drop(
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
fn turning(app: &App) -> Vec<(f32, usize)> {
    let last = app.quick_game().map(|_| (-1.0, quick::LAST));
    last.into_iter().chain((0..app.filters.len()).map(|index| (index as f32, index))).collect()
}

/// A line about the last game, or the games of a folder, in rows.
fn rows(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    if app.is_quick() {
        let shown = app.arrival(0.0, now).1;
        let line = layout::taste(app, 0, 1);
        return quick::below(app, p, t, c, (line.x + 90.0 * c, line.y + 4.0 * c), shown);
    }
    let apps = app.holds_apps();
    for place in 0..app.tasted() {
        let (shift, shown) = app.arrival(place as f32 * 0.6, now);
        let row = layout::taste(app, place, 0).offset(0.0, 18.0 * shift * c);
        let (cart, name, about) = if apps {
            let Some(own) = app.apps_shown().get(place).copied() else { break };
            (Cart::App(own), app.apps[own].label.clone(), String::new())
        } else {
            let Some(own) = app.shown.get(place).copied() else { break };
            (Cart::Game(own), app.names[own].clone(), app.games[own].system.clone())
        };
        let push = app.push(if apps { Action::App(place) } else { Action::Game(place) }, now);
        let side = 29.0 * c * (1.0 - 0.08 * push);
        stage::flat(app, p, cart, (row.x + 19.0 * c, row.center().1), side, 0.0, shown);
        let left = row.x + 42.0 * c;
        let line = Rect::new(left, row.y + 3.0 * c, row.x + row.w - left, 16.0 * c);
        let line = if about.is_empty() { line.offset(0.0, 5.5 * c) } else { line };
        p.text_fit(13.2 * c, line, Align::Left, t.ink.alpha(shown), &name);
        let below = Rect { h: 12.0 * c, ..line.offset(0.0, 15.0 * c) };
        p.quiet_fit(9.6 * c, below, Align::Left, t.muted.alpha(shown), &about);
    }
}

/// The name of the chosen folder, and how much is in it.
fn chosen(app: &App) -> (String, String) {
    if app.is_quick() {
        return (app.folder_name(quick::LAST), String::new());
    }
    (app.folder_name(app.filter), app.folder_line(app.filter))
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
const CROWD: [(f32, f32, f32); 8] = [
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
        let hop = if calm { 0.0 } else { (now * 1.7 + 1.9 * index as f64).sin().max(0.0) as f32 };
        let shown = much * if index == chosen { 0.35 } else { 1.0 };
        let side = side * h * (0.6 + 0.4 * much);
        let (x, foot) = (w / 2.0 + x * h, y * h);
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
fn cross(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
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
        sign(p, look.icon, (x, y + 1.4 * c), side, Color::BLACK.alpha(0.35));
        let ink = t.ink.mix(look.color.mix(Color::WHITE, 0.55), 0.35);
        sign(p, look.icon, (x, y), side, ink.alpha(mix(0.55, 1.0, near)));
    }
    let (name, about) = chosen(app);
    let left = CROSS * page.area.w - 34.0 * c;
    let base = page.area.y + 84.0 * c;
    let shown = app.arrival(0.0, now).1;
    let px = 16.0 * c;
    let name = p.fonts.fit(px.round(), &name, page.area.w - left - 110.0 * c);
    let long = p.fonts.width_in(Weight::Plain, px.round(), &name);
    p.line(Weight::Plain, px, (left, base), t.ink.alpha(shown), &name);
    p.line(Weight::Quiet, 11.6 * c, (left + long + 9.0 * c, base), t.muted.alpha(shown), &about);
    let under = Rect::new(left, base + 6.0 * c, page.area.w - left - 16.0 * c, 0.9 * c);
    p.fill(under, 0.0, t.ink.alpha(0.28));
    if focused {
        p.fill(Rect { w: long, h: 2.0 * c, ..under }, 0.0, t.cursor);
    }
    rows(app, p, t, c, now);
}

/// Blades side by side. The open one has its games on it.
fn blades(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let tray = layout::tray(app);
    let scroll = app.rail.at(now);
    let focused = app.dock.is_none();
    let area = Rect::new(0.0, tray.y, p.size.0, tray.h + 2.0 * c);
    let before = p.clip(area);
    let mut all = turning(app);
    // Each lies over the next one, away from the open one.
    all.sort_by(|a, b| (b.0 - scroll).abs().total_cmp(&(a.0 - scroll).abs()));
    for (place, index) in all {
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
        let (name, about) = if index == quick::LAST {
            (app.folder_name(index), String::new())
        } else {
            (app.folder_name(index), app.folder_line(index))
        };
        let words =
            Rect::new(x + half + 11.0 * c, y - 18.0 * c, right - x - half - 24.0 * c, 22.0 * c);
        p.text_fit(17.5 * c, words, Align::Left, t.ink.alpha(shown), &name);
        let below = Rect { h: 15.0 * c, ..words.offset(0.0, 21.0 * c) };
        p.quiet_fit(12.0 * c, below, Align::Left, t.muted.alpha(shown), &about);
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
fn ledge(p: &mut Painter, t: &Theme, c: f32, (w, h): (f32, f32)) {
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
    let clock = app.status.clock.clone();
    let (time, half) = clock.split_once(' ').unwrap_or((&clock, ""));
    if !time.chars().all(|sign| sign.is_ascii_digit() || sign == ':') {
        return p.text_fit(19.0 * c, line, Align::Center, t.muted, &clock);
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
fn segments(p: &mut Painter, rect: Rect, sign: char, color: Color) {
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
    let (thick, gap) = (0.17 * rect.w, 0.17 * rect.w);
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

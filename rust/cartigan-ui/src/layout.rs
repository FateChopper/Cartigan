//! Where everything on the lower screen is. Drawing and touch use the same rectangles.

use crate::app::{App, PlayTool, Screen, Tab, View};
use crate::geometry::Rect;
use crate::prefs::Arrangement;
use crate::text::Face;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Game(usize),
    Filter(usize),
    Tab(Tab),
    App(usize),
    Row(usize),
    Tool(usize),
    Play(PlayTool),
    Setup(usize),
    Key(char),
    /// Turn a page of the manual, forward or back.
    Page(bool),
    Back,
    Skip,
}

pub const ERASE: char = '\u{8}';
pub const DONE: char = '\n';
pub const KEYS: [&str; 5] = ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm", " \u{8}\n"];

/// Size of a layout unit in pixels. The Thor's lower screen is 620 × 540 units, about 210 to an
/// inch, so a 60-unit target is a comfortable 7 mm.
pub fn unit(size: (f32, f32), screen: Screen) -> f32 {
    match screen {
        Screen::Upper => (size.0 / 1280.0).min(size.1 / 720.0),
        Screen::Lower => (size.0 / 620.0).min(size.1 / 540.0),
    }
}

/// A scrolling page of equal cells.
#[derive(Debug, Clone, Copy)]
pub struct Page {
    pub area: Rect,
    pub columns: usize,
    pub cell: (f32, f32),
    /// Rows that fit, including a partial one.
    pub visible: f32,
}

impl Page {
    fn new(area: Rect, columns: usize, height: f32) -> Self {
        Self { area, columns, cell: (area.w / columns as f32, height), visible: area.h / height }
    }
    pub fn rows(&self, count: usize) -> usize {
        count.div_ceil(self.columns)
    }
    pub fn rect(&self, index: usize, scroll: f32) -> Rect {
        let (row, column) = (index / self.columns, index % self.columns);
        Rect::new(
            self.area.x + column as f32 * self.cell.0,
            self.area.y + (row as f32 - scroll) * self.cell.1,
            self.cell.0,
            self.cell.1,
        )
    }
    /// Items that are at least partly on screen.
    pub fn range(&self, count: usize, scroll: f32) -> std::ops::Range<usize> {
        let first = scroll.max(0.0) as usize * self.columns;
        let last = (scroll + self.visible).ceil().max(0.0) as usize * self.columns;
        first.min(count)..last.min(count)
    }
    fn hit(&self, count: usize, scroll: f32, x: f32, y: f32) -> Option<usize> {
        if !self.area.contains(x, y) {
            return None;
        }
        self.range(count, scroll).find(|index| self.rect(*index, scroll).contains(x, y))
    }
}

struct Frame {
    w: f32,
    h: f32,
    u: f32,
}

fn frame(app: &App) -> Frame {
    let (w, h) = app.size(Screen::Lower);
    Frame { w, h, u: unit((w, h), Screen::Lower) }
}

const TABS: f32 = 60.0;
const CHIPS: f32 = 58.0;
const PAD: f32 = 14.0;

fn page_area(app: &App, top: f32) -> Rect {
    let Frame { w, h, u } = frame(app);
    Rect::new(PAD * u, top * u, w - 2.0 * PAD * u, h - (top + TABS) * u)
}

pub fn grid(app: &App) -> Page {
    let Frame { w, u, .. } = frame(app);
    let area = page_area(app, CHIPS);
    // Wider screens get more games, not bigger ones.
    let wide = (w / u / 620.0).max(1.0);
    match app.prefs.arrangement {
        Arrangement::Tray => {
            let columns = (app.prefs.columns as f32 * wide).round() as usize;
            Page::new(area, columns, area.w / columns as f32 + 20.0 * u)
        }
        Arrangement::Spines => {
            let columns = ((area.w / (u * 180.0 / app.prefs.columns as f32)) as usize).max(4);
            Page::new(area, columns, area.h / 2.0)
        }
    }
}

pub fn apps(app: &App) -> Page {
    let Frame { w, u, .. } = frame(app);
    let area = page_area(app, 12.0);
    Page::new(area, (5.0 * (w / u / 620.0).max(1.0)) as usize, 112.0 * u)
}

pub fn settings(app: &App) -> Page {
    let u = frame(app).u;
    Page::new(page_area(app, 12.0), 1, 58.0 * u)
}

pub fn tab(app: &App, index: usize) -> Rect {
    let Frame { w, h, u } = frame(app);
    let width = w / Tab::ALL.len() as f32;
    Rect::new(index as f32 * width, h - TABS * u, width, TABS * u)
}

/// Filter chips before scrolling. The first and last leave room for the L1 and R1 marks.
pub fn chips(app: &App) -> Vec<Rect> {
    let u = frame(app).u;
    let mut x = 48.0 * u;
    (0..app.filters.len())
        .map(|index| {
            let width = app.fonts.width(Face::Body, (18.0 * u).round(), &app.filter_label(index))
                + 30.0 * u;
            let rect = Rect::new(x, 9.0 * u, width, 42.0 * u);
            x += width + 6.0 * u;
            rect
        })
        .collect()
}

pub fn chip_area(app: &App) -> Rect {
    let Frame { w, u, .. } = frame(app);
    Rect::new(46.0 * u, 0.0, w - 92.0 * u, CHIPS * u)
}

pub fn filter_scroll_limit(app: &App) -> f32 {
    let area = chip_area(app);
    chips(app).last().map_or(0.0, |last| (last.x + last.w - area.x - area.w + 2.0).max(0.0))
}

/// Scroll position that centers the current filter.
pub fn filter_scroll(app: &App) -> f32 {
    let area = chip_area(app);
    let center = chips(app).get(app.filter).map_or(0.0, |chip| chip.center().0);
    (center - area.center().0).clamp(0.0, filter_scroll_limit(app))
}

pub fn tool(app: &App, index: usize) -> Rect {
    let Frame { w, h, u } = frame(app);
    let rows = app.tools().len().div_ceil(2) as f32;
    let (width, height) = ((w - 40.0 * u) / 2.0, 62.0 * u);
    let top = h - 14.0 * u - rows * (height + 8.0 * u);
    Rect::new(
        16.0 * u + (index % 2) as f32 * (width + 8.0 * u),
        top + (index / 2) as f32 * (height + 8.0 * u),
        width,
        height,
    )
}

pub fn play_tool(app: &App, index: usize) -> Rect {
    let Frame { w, h, u } = frame(app);
    let count = app.play_tools().len() as f32;
    let width = (w - (24.0 + 8.0 * count) * u) / count;
    Rect::new(16.0 * u + index as f32 * (width + 8.0 * u), h - 92.0 * u, width, 76.0 * u)
}

pub fn setup(app: &App, index: usize) -> Rect {
    let Frame { w, h, u } = frame(app);
    let width = 420.0 * u;
    Rect::new((w - width) / 2.0, h * 0.44 + index as f32 * 80.0 * u, width, 66.0 * u)
}

pub fn key(app: &App, row: usize, column: usize) -> Rect {
    let Frame { w, h, u } = frame(app);
    let height = 60.0 * u;
    let top = h - TABS * u - 5.0 * height - 6.0 * u;
    let y = top + row as f32 * height;
    if row == 4 {
        let whole = 580.0 * u;
        let (x, width) = [(0.0, 0.5), (0.5, 0.25), (0.75, 0.25)][column];
        return Rect::new((w - whole) / 2.0 + x * whole, y, width * whole, height).inset(3.0 * u);
    }
    let width = 58.0 * u;
    let count = KEYS[row].len() as f32;
    let left = (w - count * width) / 2.0;
    Rect::new(left + column as f32 * width, y, width, height).inset(3.0 * u)
}

/// The three controls under a manual page: back a page, close, forward.
pub fn manual_tool(app: &App, index: usize) -> Rect {
    let Frame { w, h, u } = frame(app);
    let width = (w - 48.0 * u) / 3.0;
    Rect::new(16.0 * u + index as f32 * (width + 8.0 * u), h - 100.0 * u, width, 84.0 * u)
}

pub fn hit(app: &App, screen: Screen, x: f32, y: f32, now: f64) -> Option<Action> {
    if screen == Screen::Upper {
        return match app.view() {
            View::Ritual { .. } => Some(Action::Skip),
            View::Manual { .. } => Some(Action::Page(x > app.size(screen).0 / 2.0)),
            _ => None,
        };
    }
    let find =
        |count: usize, rect: &dyn Fn(usize) -> Rect| (0..count).find(|i| rect(*i).contains(x, y));
    match app.view() {
        View::Ritual { .. } => Some(Action::Skip),
        View::Playing | View::Paused => find(app.play_tools().len(), &|i| play_tool(app, i))
            .map(|i| Action::Play(app.play_tools()[i])),
        View::Inspect => {
            if y < 60.0 * frame(app).u && x < 120.0 * frame(app).u {
                return Some(Action::Back);
            }
            find(app.tools().len(), &|i| tool(app, i)).map(Action::Tool)
        }
        View::Manual { .. } => find(3, &|i| manual_tool(app, i))
            .map(|i| [Action::Page(false), Action::Back, Action::Page(true)][i]),
        View::Tab(current) => {
            if let Some(index) = find(Tab::ALL.len(), &|i| tab(app, i)) {
                return Some(Action::Tab(Tab::ALL[index]));
            }
            match current {
                Tab::Collection if app.games().is_empty() => {
                    find(2, &|i| setup(app, i)).map(Action::Setup)
                }
                Tab::Collection => {
                    if chip_area(app).contains(x, y) {
                        let x = x + app.filter_scroll.at(now);
                        return chips(app)
                            .iter()
                            .position(|chip| chip.contains(x, y))
                            .map(Action::Filter);
                    }
                    let edge = frame(app).u * 46.0;
                    if y < CHIPS * frame(app).u {
                        let count = app.filters.len();
                        let step = if x < edge { count - 1 } else { 1 };
                        return Some(Action::Filter((app.filter + step) % count));
                    }
                    grid(app).hit(app.shown_count(), app.scroll.at(now), x, y).map(Action::Game)
                }
                Tab::Apps => {
                    apps(app).hit(app.apps.len(), app.page_scroll.at(now), x, y).map(Action::App)
                }
                Tab::Settings => settings(app)
                    .hit(app.rows().len(), app.page_scroll.at(now), x, y)
                    .map(Action::Row),
                Tab::Search => KEYS.iter().enumerate().find_map(|(row, keys)| {
                    let mut keys = keys.chars().enumerate();
                    keys.find(|(column, _)| key(app, row, *column).contains(x, y))
                        .map(|(_, c)| Action::Key(c))
                }),
            }
        }
    }
}

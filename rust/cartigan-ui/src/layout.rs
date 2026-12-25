//! Where everything on the lower screen is. Drawing and touch use the same rectangles.

use crate::app::{App, Dock, LibraryState, Menu, Panel, PlayTool, SETTINGS, Screen, Tab, View};
use crate::geometry::Rect;
use crate::prefs::Arrange;
pub use crate::rooms::seek_bar;
use crate::rooms::{self, Spot};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Game(usize),
    Folder(usize),
    Dock(Dock),
    /// Open or start what is chosen.
    Primary,
    /// The other button for what is chosen.
    Second,
    /// An app, by its place in the open folder.
    App(usize),
    Row(usize),
    /// A group of settings.
    Group(usize),
    /// A row of the open menu.
    Menu(usize),
    Tool(usize),
    Play(PlayTool),
    Setup(usize),
    Key(char),
    /// Turn a page of the manual, forward or back.
    Page(bool),
    /// A button below a page over the lower screen.
    Bar(usize),
    /// A row on the page of shelves.
    Shelf(usize),
    /// Something on one of the pages in [`crate::rooms`].
    Spot(Spot),
    /// A place in the track, from 0 to 1.
    Seek(f32),
    Back,
    Skip,
}

pub const ERASE: char = '\u{8}';
pub const DONE: char = '\n';
pub const KEYS: [&str; 5] = ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm", " \u{8}\n"];

const SIGNS: [&str; 5] = ["1234567890", "!?.,:;'\"()", "-+=/*#%&@", "<>[]_~^", " \u{8}\n"];

/// The keys that are showing.
pub fn keys(app: &App) -> [&'static str; 5] {
    if app.symbols && app.panel != Panel::Closed { SIGNS } else { KEYS }
}

/// Size of a layout unit in pixels. The Thor's lower screen is 620 × 540 units, about 210 to an
/// inch, so a 60-unit target is a comfortable 7 mm.
pub fn unit(size: (f32, f32), screen: Screen) -> f32 {
    match screen {
        Screen::Upper => (size.0 / 1280.0).min(size.1 / 720.0),
        Screen::Lower => (size.0 / 620.0).min(size.1 / 540.0),
    }
}

/// Size in pixels of one unit of R370's layout. Its pages were laid out for 701 × 394 units on the
/// upper screen and 418 × 364 on the lower one.
pub fn base(size: (f32, f32), screen: Screen) -> f32 {
    match screen {
        Screen::Upper => (size.0 / 701.0).min(size.1 / 394.0),
        Screen::Lower => (size.0 / 418.0).min(size.1 / 364.0),
    }
}

/// A scrolling page of equal cells.
#[derive(Debug, Clone, Copy)]
pub struct Page {
    /// Where cells can be seen and touched.
    pub area: Rect,
    /// Free room above the first row.
    pub pad: f32,
    pub columns: usize,
    pub cell: (f32, f32),
    /// Rows that fit below the free room, including a partial one.
    pub visible: f32,
}

impl Page {
    fn new(area: Rect, columns: usize, height: f32) -> Self {
        Self::padded(area, 0.0, columns, (area.w / columns as f32, height))
    }
    fn padded(area: Rect, pad: f32, columns: usize, cell: (f32, f32)) -> Self {
        Self { area, pad, columns, cell, visible: (area.h - pad) / cell.1 }
    }
    pub fn rows(&self, count: usize) -> usize {
        count.div_ceil(self.columns)
    }
    pub fn rect(&self, index: usize, scroll: f32) -> Rect {
        let (row, column) = (index / self.columns, index % self.columns);
        Rect::new(
            self.area.x + column as f32 * self.cell.0,
            self.area.y + self.pad + (row as f32 - scroll) * self.cell.1,
            self.cell.0,
            self.cell.1,
        )
    }
    /// Items that are at least partly on screen.
    pub fn range(&self, count: usize, scroll: f32) -> std::ops::Range<usize> {
        let first = (scroll - self.pad / self.cell.1).max(0.0) as usize * self.columns;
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
const PAD: f32 = 14.0;

fn page_area(app: &App, top: f32) -> Rect {
    let Frame { w, h, u } = frame(app);
    Rect::new(PAD * u, top * u, w - 2.0 * PAD * u, h - (top + TABS) * u)
}

/// Pixels per unit of R370's layout on the lower screen.
pub fn lower(app: &App) -> f32 {
    base(app.size(Screen::Lower), Screen::Lower)
}

/// The tray that everything sits in, like on a handheld's lower screen: buttons above it, and what
/// is chosen below it.
pub fn tray(app: &App) -> Rect {
    let ((w, h), c) = (app.size(Screen::Lower), lower(app));
    Rect::new(9.0 * c, 46.0 * c, w - 18.0 * c, h - 104.0 * c)
}

/// The slots inside the tray. Only whole rows show, so nothing is ever cut off at rest.
fn slots(app: &App, columns: usize, high: f32) -> Page {
    let inner = tray(app).inset(6.0 * lower(app));
    let rows = (inner.h / high + 0.35).floor().max(1.0);
    Page::padded(inner, 0.0, columns, (inner.w / columns as f32, inner.h / rows))
}

/// The folders.
pub fn home(app: &App) -> Page {
    let (inner, c) = (tray(app).inset(6.0 * lower(app)), lower(app));
    let columns = ((inner.w / (76.9 * c) + 0.05) as usize).max(3);
    slots(app, columns, 82.0 * c)
}

/// The sheet that holds the games of a folder that isn't shown as a grid.
pub fn window(app: &App) -> Rect {
    tray(app)
}

/// What is chosen, with the buttons for it.
pub fn chosen(app: &App) -> Rect {
    let ((w, h), c) = (app.size(Screen::Lower), lower(app));
    Rect::new(9.0 * c, h - 52.0 * c, w - 18.0 * c, 45.0 * c)
}

/// The large button that opens or starts what is chosen.
pub fn primary(app: &App) -> Rect {
    let (bar, c) = (chosen(app), lower(app));
    Rect::new(bar.x + bar.w - 109.0 * c, bar.y + 5.0 * c, 104.0 * c, bar.h - 10.0 * c)
}

/// The smaller one beside it.
pub fn second(app: &App) -> Rect {
    let (big, c) = (primary(app), lower(app));
    Rect::new(big.x - 87.0 * c, big.y, 82.0 * c, big.h)
}

/// One of the three systems at the top of the categories: the one before, the open one and the
/// one behind it.
pub fn category(app: &App, place: usize) -> Rect {
    let (sheet, c) = (window(app), lower(app));
    let width = (sheet.w - 16.0 * c) / 3.0;
    Rect::new(sheet.x + 8.0 * c + place as f32 * width, sheet.y + 7.0 * c, width, 30.0 * c)
}

/// How far apart the games on the shelf stand.
pub fn shelf_step(app: &App) -> f32 {
    window(app).w / 5.6
}

/// Games in the open folder.
pub fn grid(app: &App) -> Page {
    let c = lower(app);
    let top = match app.arrange() {
        Arrange::List => 8.0,
        Arrange::Categories => 43.0,
        _ => return tiles(app),
    };
    let sheet = window(app);
    let area = Rect::new(
        sheet.x + 8.0 * c,
        sheet.y + top * c,
        sheet.w - 16.0 * c,
        sheet.h - (top + 6.0) * c,
    );
    Page::new(area, 1, if top > 8.0 { 77.0 } else { 54.0 } * c)
}

fn tiles(app: &App) -> Page {
    let (wide, c) = (tray(app).w - 12.0 * lower(app), lower(app));
    // Wider screens get more games, not bigger ones.
    let columns = app.prefs.columns as f32 * (wide / (388.0 * c)).max(1.0);
    let columns = (columns + 0.05) as usize;
    slots(app, columns, wide / columns as f32 * 0.9)
}

pub fn apps(app: &App) -> Page {
    let c = lower(app);
    let columns = (((tray(app).w - 12.0 * c) / (76.9 * c) + 0.05) as usize).max(4);
    slots(app, columns, 82.0 * c)
}

/// The row of buttons at the top.
pub fn bar_area(app: &App) -> Rect {
    let c = lower(app);
    Rect::new(9.0 * c, 6.0 * c, app.size(Screen::Lower).0 - 18.0 * c, 34.0 * c)
}

/// A button in that row. One with a name takes the room that the others leave.
pub fn dock(app: &App, index: usize) -> Rect {
    let (bar, c, items) = (bar_area(app), lower(app), app.dock_items());
    let Some(wide) = items.iter().position(|item| app.is_wide(*item)) else {
        let slot = bar.w / items.len().max(1) as f32;
        return Rect::new(bar.x + index as f32 * slot, bar.y, slot, bar.h);
    };
    let slot = 38.0 * c;
    let rest = bar.w - slot * (items.len() - 1) as f32;
    let x = index as f32 * slot + if index > wide { rest - slot } else { 0.0 };
    Rect::new(bar.x + x, bar.y, if index == wide { rest } else { slot }, bar.h)
}

/// The card of a menu, as tall as its rows need.
pub fn card(app: &App, menu: Menu) -> Rect {
    let ((w, h), c) = (app.size(Screen::Lower), lower(app));
    let rows = app.menu_rows(menu).len() as f32;
    let height = (76.0 * c + rows * 51.0 * c + 10.0 * c).min(h - 24.0 * c);
    let width = 383.0 * c;
    Rect::new((w - width) / 2.0, (h - height) / 2.0, width, height)
}

pub fn menu(app: &App, menu: Menu) -> Page {
    let (card, c) = (card(app, menu), lower(app));
    let area =
        Rect::new(card.x + 13.0 * c, card.y + 72.0 * c, card.w - 26.0 * c, card.h - 80.0 * c);
    Page::new(area, 1, 51.0 * c)
}

/// One of the groups at the top of the settings.
pub fn group(app: &App, index: usize) -> Rect {
    let (w, c) = (app.size(Screen::Lower).0, lower(app));
    let width = (w - 28.0 * c) / SETTINGS.len() as f32;
    Rect::new(14.0 * c + index as f32 * width, 47.0 * c, width, 37.5 * c)
}

pub fn settings(app: &App) -> Page {
    let ((w, h), c) = (app.size(Screen::Lower), lower(app));
    Page::new(Rect::new(11.0 * c, 116.0 * c, w - 22.0 * c, h - 116.0 * c), 1, 51.0 * c)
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

/// The buttons below a page, where the tabs otherwise are.
pub fn bar(app: &App, index: usize) -> Rect {
    let Frame { w, h, u } = frame(app);
    let width = w / app.bar().len().max(1) as f32;
    Rect::new(index as f32 * width, h - TABS * u, width, TABS * u)
}

/// What a page over the lower screen has to itself, above its buttons.
pub fn panel_area(app: &App) -> Rect {
    let Frame { w, h, u } = frame(app);
    Rect::new(0.0, 0.0, w, h - TABS * u)
}

pub fn shelves(app: &App) -> Page {
    let u = frame(app).u;
    Page::new(page_area(app, 62.0), 1, 58.0 * u)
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
    let count = keys(app)[row].len() as f32;
    let left = (w - count * width) / 2.0;
    Rect::new(left + column as f32 * width, y, width, height).inset(3.0 * u)
}

/// The three controls under a manual page: back a page, close, forward.
pub fn manual_tool(app: &App, index: usize) -> Rect {
    let Frame { w, h, u } = frame(app);
    let width = (w - 48.0 * u) / 3.0;
    Rect::new(16.0 * u + index as f32 * (width + 8.0 * u), h - 100.0 * u, width, 84.0 * u)
}

/// The way out of a page without a bar.
fn leave(app: &App) -> Rect {
    let c = lower(app);
    Rect::new(app.size(Screen::Lower).0 - 74.0 * c, 0.0, 74.0 * c, 42.0 * c)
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
    let pressed = || {
        keys(app).iter().enumerate().find_map(|(row, keys)| {
            let mut keys = keys.chars().enumerate();
            keys.find(|(column, _)| key(app, row, *column).contains(x, y)).map(|(_, c)| c)
        })
    };
    if app.panel != Panel::Closed {
        if let Some(index) = find(app.bar().len(), &|i| bar(app, i)) {
            return Some(Action::Bar(index));
        }
        return match app.panel {
            Panel::Shelves => {
                shelves(app).hit(app.shelf_rows(), app.page_scroll.at(now), x, y).map(Action::Shelf)
            }
            Panel::Notes { writing: true } | Panel::Name => pressed().map(Action::Key),
            Panel::Menu(open) => {
                if !card(app, open).contains(x, y) {
                    return Some(Action::Back);
                }
                let count = app.menu_rows(open).len();
                menu(app, open).hit(count, app.page_scroll.at(now), x, y).map(Action::Menu)
            }
            Panel::Music => {
                let bar = seek_bar(app);
                if bar.inset(-0.12 * bar.w).contains(x, y) {
                    return Some(Action::Seek(((x - bar.x) / bar.w).clamp(0.0, 0.999)));
                }
                rooms::hit(app, x, y).map(Action::Spot)
            }
            panel if rooms::is_room(panel) => rooms::hit(app, x, y).map(Action::Spot),
            _ => None,
        };
    }
    match app.view() {
        View::Ritual { .. } => Some(Action::Skip),
        View::Playing | View::Paused => find(app.play_tools().len(), &|i| play_tool(app, i))
            .map(|i| Action::Play(app.play_tools()[i])),
        View::Inspect => {
            if leave(app).contains(x, y) {
                return Some(Action::Back);
            }
            find(app.tools().len(), &|i| tool(app, i)).map(Action::Tool)
        }
        View::Manual { .. } => find(3, &|i| manual_tool(app, i))
            .map(|i| [Action::Page(false), Action::Back, Action::Page(true)][i]),
        View::Tab(current) => {
            let items = if app.needs_setup() { Vec::new() } else { app.dock_items() };
            if let Some(index) = find(items.len(), &|i| dock(app, i)) {
                return Some(Action::Dock(items[index]));
            }
            if !items.is_empty() && app.something_chosen() {
                if primary(app).contains(x, y) {
                    return Some(Action::Primary);
                }
                if app.second_label().is_some() && second(app).contains(x, y) {
                    return Some(Action::Second);
                }
            }
            if matches!(current, Tab::Settings | Tab::Search) && leave(app).contains(x, y) {
                return Some(Action::Back);
            }
            match current {
                Tab::Home if app.needs_setup() => {
                    if app.library == LibraryState::Scanning {
                        return None;
                    }
                    find(2, &|i| setup(app, i)).map(Action::Setup)
                }
                Tab::Home => {
                    home(app).hit(app.filters.len(), app.scroll.at(now), x, y).map(Action::Folder)
                }
                Tab::Collection => games(app, x, y, now).map(Action::Game),
                Tab::Apps => apps(app)
                    .hit(app.apps_shown().len(), app.page_scroll.at(now), x, y)
                    .map(Action::App),
                Tab::Settings => {
                    if let Some(index) = find(SETTINGS.len(), &|i| group(app, i)) {
                        return Some(Action::Group(index));
                    }
                    settings(app)
                        .hit(app.rows().len(), app.page_scroll.at(now), x, y)
                        .map(Action::Row)
                }
                Tab::Search => pressed().map(Action::Key),
            }
        }
    }
}

/// The game under a finger in an open folder.
fn games(app: &App, x: f32, y: f32, now: f64) -> Option<usize> {
    let sheet = window(app);
    let (middle, _) = sheet.center();
    let away = match app.arrange() {
        Arrange::Shelf if sheet.contains(x, y) => {
            let place = app.scroll.at(now) + (x - middle) / shelf_step(app);
            return Some(place.round())
                .filter(|at| (0.0..app.shown_count() as f32).contains(at))
                .map(|at| at as usize);
        }
        // Beside the game are the ways to the next one and the one before.
        Arrange::Physical if sheet.contains(x, y) => {
            ((x - middle) / (sheet.w * 0.29)).clamp(-1.0, 1.0) as isize
        }
        Arrange::Shelf | Arrange::Physical => return None,
        Arrange::Categories => {
            let place = (0..3).find(|place| category(app, *place).contains(x, y));
            let Some(place) = place else {
                let span = app.span();
                let line = grid(app).hit(span.len(), app.scroll.at(now), x, y);
                return line.map(|line| span.start + line);
            };
            let all = app.categories();
            let own = all.iter().position(|(_, range)| range.contains(&app.selected))?;
            let to = (own + place).checked_sub(1).filter(|to| *to != own)?;
            return all.get(to).map(|(_, range)| range.start);
        }
        _ => return grid(app).hit(app.shown_count(), app.scroll.at(now), x, y),
    };
    app.selected.checked_add_signed(away).filter(|to| *to < app.shown_count())
}

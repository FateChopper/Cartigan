//! Where everything on the lower screen is. Drawing and touch use the same rectangles.

use crate::app::{
    App, Button, Dock, LibraryState, Menu, Panel, PlayTool, SETTINGS, Screen, Tab, View,
};
use crate::ayn::Grip;
use crate::companion;
use crate::geometry::Rect;
use crate::prefs::{Arrange, Face};
use crate::rooms::{self, Spot};
pub use crate::songs::seek_bar;
use crate::typing::{SHIFT, SIGNS};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Game(usize),
    Folder(usize),
    Dock(Dock),
    /// Open or start what is chosen.
    Primary,
    /// One of the keys at the top, by the button that does the same.
    Press(Button),
    /// An app, by its place in the open folder.
    App(usize),
    Row(usize),
    /// A group of settings.
    Group(usize),
    /// A row of the open menu.
    Menu(usize),
    Tool(usize),
    Play(PlayTool),
    /// What is told about the game that runs.
    Card,
    Setup(usize),
    /// The pad or the rail for a website.
    Glass(crate::surf::Glass),
    Key(char),
    /// A suggested word.
    Guess(usize),
    /// The strip of the AYN button.
    Strip(Grip),
    /// A volume, and how far along its slider the finger is.
    Fader(usize, f32),
    /// A band of the equalizer, and how high the finger is.
    Band(usize, f32),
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
    /// Back into the game that waits.
    BackIn,
}

pub const ERASE: char = '\u{8}';
pub const DONE: char = '\n';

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

/// Pixels per unit of R370's layout on the upper half. Next to the lower half it is narrow, so what
/// stands in the middle decides, not the empty room around it.
pub fn upper(app: &App) -> f32 {
    match app.stand() {
        Some((stage, high)) => (stage.w / NARROW).min(stage.h / high),
        None => base(app.size(Screen::Upper), Screen::Upper),
    }
}

/// Units that the upper half needs at least from side to side.
pub(crate) const NARROW: f32 = 366.0;

/// A scrolling page of equal cells.
#[derive(Debug, Clone, Copy)]
pub struct Page {
    /// Where cells can be seen and touched.
    pub area: Rect,
    /// Free room above the first row.
    pub pad: f32,
    /// Cells in a row, or in a column of a page that goes on to the side.
    pub columns: usize,
    pub cell: (f32, f32),
    /// Rows that fit below the free room, including a partial one.
    pub visible: f32,
    /// It goes on to the side, so its rows stand upright.
    pub across: bool,
}

impl Page {
    fn new(area: Rect, columns: usize, height: f32) -> Self {
        Self::padded(area, 0.0, columns, (area.w / columns as f32, height))
    }
    fn padded(area: Rect, pad: f32, columns: usize, cell: (f32, f32)) -> Self {
        Self { area, pad, columns, cell, visible: (area.h - pad) / cell.1, across: false }
    }
    fn sideways(area: Rect, pad: f32, columns: usize, cell: (f32, f32)) -> Self {
        Self { area, pad, columns, cell, visible: (area.w - 2.0 * pad) / cell.0, across: true }
    }
    /// How far apart its rows are.
    pub fn pitch(&self) -> f32 {
        if self.across { self.cell.0 } else { self.cell.1 }
    }
    /// How far it can go.
    pub fn limit(&self, count: usize) -> f32 {
        (self.rows(count) as f32 - self.visible).max(0.0)
    }
    pub fn rows(&self, count: usize) -> usize {
        count.div_ceil(self.columns)
    }
    pub fn rect(&self, index: usize, scroll: f32) -> Rect {
        self.place((index / self.columns) as f32 - scroll, (index % self.columns) as f32)
    }
    /// A place that is so many rows and columns from the first one. It can be beside the page.
    pub(crate) fn place(&self, row: f32, aside: f32) -> Rect {
        let along = self.pad + row * self.pitch();
        let (x, y) =
            if self.across { (along, aside * self.cell.1) } else { (aside * self.cell.0, along) };
        Rect::new(self.area.x + x, self.area.y + y, self.cell.0, self.cell.1)
    }
    /// Items that are at least partly on screen.
    pub fn range(&self, count: usize, scroll: f32) -> std::ops::Range<usize> {
        let pad = self.pad / self.pitch();
        let first = (scroll - pad).max(0.0) as usize * self.columns;
        // A page can keep its last row off the edge. What is there is still drawn.
        let room = if self.across { self.visible + pad } else { self.area.h / self.pitch() };
        let last = (scroll + room).ceil().max(0.0) as usize * self.columns;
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
    let size = app.size(Screen::Lower);
    let small = if app.is_wide() && !app.is_card() { 0.8 } else { 1.0 };
    small * base(size, Screen::Lower)
}

/// Where the row of folders or games is, as shares of the height of a scene with everything on it.
const ROW: (f32, f32) = (0.575, 0.265);

/// The room at both ends of that row.
fn margin(app: &App) -> f32 {
    24.0 * lower(app)
}

/// The row of folders or games on a scene with everything on it.
fn row(app: &App) -> Page {
    let (w, h) = app.size(Screen::Lower);
    let high = ROW.1 * h;
    Page::sideways(Rect::new(0.0, ROW.0 * h, w, high), margin(app), 1, (high, high))
}

/// Width of the systems on the left.
const RAIL: f32 = 76.0;
/// Heights of the title above the games, of the kinds of apps below it, and of the bubbles.
const HEAD: f32 = 46.0;
const KINDS: f32 = 36.0;
const FOOT: f32 = 58.0;

/// The part of the lower screen that belongs to what is in a folder.
pub fn pane(app: &App) -> Rect {
    let ((w, h), c) = (app.size(Screen::Lower), lower(app));
    let left = if app.railed() { RAIL * c } else { 0.0 };
    Rect::new(left, 0.0, w - left, h)
}

/// The systems on the left. Their page is as high as the screen.
pub fn rail(app: &App) -> Page {
    let (h, c) = (app.size(Screen::Lower).1, lower(app));
    let mut page = Page::padded(Rect::new(0.0, 0.0, RAIL * c, h), 5.0 * c, 1, (RAIL * c, 59.0 * c));
    page.visible = (h - 10.0 * c) / page.cell.1;
    page
}

/// Where the folders and games are, between the title and the bubbles.
pub fn tray(app: &App) -> Rect {
    let (pane, c) = (pane(app), lower(app));
    if app.is_wide() {
        return Rect::new(0.0, ROW.0 * pane.h, pane.w, ROW.1 * pane.h);
    }
    let top = if app.kinds_shown().is_empty() { HEAD } else { HEAD + KINDS };
    Rect::new(pane.x, top * c, pane.w, pane.h - (top + FOOT) * c)
}

/// What the tray has inside: next to the systems there is less room to give away.
fn inner(app: &App) -> Rect {
    let (tray, c) = (tray(app), lower(app));
    let (left, right) = if app.railed() { (18.0, 6.0) } else { (12.0, 12.0) };
    Rect::new(tray.x + left * c, tray.y + 3.0 * c, tray.w - (left + right) * c, tray.h - 6.0 * c)
}

/// The slots inside the tray. Only whole rows show, so nothing is ever cut off at rest.
fn slots(app: &App, columns: usize, high: f32) -> Page {
    let inner = inner(app);
    // A tall screen has room for more than were asked for.
    let rows = (inner.h / high + 0.35).floor().max(app.prefs.grid as f32).max(1.0);
    Page::padded(inner, 0.0, columns, (inner.w / columns as f32, inner.h / rows))
}

/// The folders.
pub fn home(app: &App) -> Page {
    let (tray, c) = (tray(app), lower(app));
    if app.is_wide() {
        return row(app);
    }
    match app.prefs.face {
        Face::Together => rail(app),
        Face::Tiles => {
            let (side, own) = (121.0 * c, app.prefs.folder_rows as f32);
            if own > 0.0 {
                let wide = (tray.w - 19.0 * c) / own;
                let rows = (tray.h / wide).floor().max(own);
                return Page::sideways(tray, 9.5 * c, rows as usize, (wide, tray.h / rows));
            }
            let rows = ((tray.h / side + 0.05).floor()).max(1.0);
            let high = side.min(tray.h / rows);
            let area = Rect::new(tray.x, tray.center().1 - rows * high / 2.0, tray.w, rows * high);
            Page::sideways(area, 9.5 * c, rows as usize, (high, high))
        }
        Face::Carousel => {
            let wide = 104.0 * c;
            let area = Rect::new(tray.x, tray.y, tray.w, tray.h * 0.6);
            let mut page = Page::sideways(area, (area.w - wide) / 2.0, 1, (wide, area.h));
            // Every folder can be in the middle.
            page.visible = 1.0;
            page
        }
    }
}

/// One of the games below the large folder.
pub fn taste(app: &App, place: usize, count: usize) -> Rect {
    let (tray, c) = (tray(app), lower(app));
    let step = 66.0 * c;
    let x = tray.center().0 + (place as f32 - count as f32 / 2.0) * step;
    Rect::new(x, tray.y + tray.h - step - 3.0 * c, step, step)
}

/// The sheet that holds the games of a folder that isn't shown as a grid.
pub fn window(app: &App) -> Rect {
    let (tray, c) = (tray(app), lower(app));
    let left = if app.railed() { 20.0 } else { 9.0 };
    Rect::new(tray.x + left * c, tray.y, tray.w - (left + 9.0) * c, tray.h)
}

/// The title above the games.
pub fn title(app: &App) -> Rect {
    let (pane, c) = (pane(app), lower(app));
    if app.is_wide() {
        return Rect::new(margin(app) + 6.0 * c, 0.515 * pane.h, 0.42 * pane.w, 32.0 * c);
    }
    let left = if app.railed() { 28.0 } else { 16.0 };
    let right = action(app, app.actions().len().saturating_sub(1)).x;
    Rect::new(pane.x + left * c, 9.0 * c, right - pane.x - (left + 8.0) * c, 32.0 * c)
}

/// The keys next to the title, from the right.
pub fn action(app: &App, index: usize) -> Rect {
    let (pane, c) = (pane(app), lower(app));
    let solo = app.is_wide();
    let mut right = if solo { primary(app).x - 6.0 * c } else { pane.x + pane.w - 8.0 * c };
    let top = if solo { primary(app).y } else { 5.0 * c };
    let mut wide = 0.0;
    for (at, (_, label)) in app.actions().iter().enumerate().take(index + 1) {
        right -= wide;
        wide = match label.len() {
            // Only a sign.
            0 => 38.0,
            1..=5 => 71.0,
            _ => 87.0,
        } * c;
        if at == index {
            break;
        }
    }
    Rect::new(right - wide, top, wide, 40.0 * c)
}

/// One of the kinds of apps, below the title.
pub fn kind(app: &App, index: usize) -> Rect {
    let (tray, c) = (tray(app), lower(app));
    if app.is_wide() {
        // On the line above the row, where the large piece leaves room.
        let step = 40.0 * c;
        return Rect::new(
            margin(app) + (138.0 + 40.0 * index as f32) * c,
            tray.y - KINDS * c,
            step,
            KINDS * c,
        );
    }
    let left = if app.railed() { 24.0 } else { 12.0 };
    let step = ((tray.w - (left + 10.0) * c) / app.kinds_shown().len().max(1) as f32).min(48.0 * c);
    Rect::new(tray.x + left * c + index as f32 * step, HEAD * c, step, KINDS * c)
}

/// The large button that opens or starts what is chosen.
pub fn primary(app: &App) -> Rect {
    let (pane, c) = (pane(app), lower(app));
    let wide = if app.railed() { 108.0 } else { 122.0 } * c;
    if app.is_wide() {
        let right = pane.w - margin(app);
        return Rect::new(right - wide, pane.h - 52.0 * c, wide, 40.0 * c);
    }
    Rect::new(pane.x + pane.w - wide - 11.0 * c, pane.h - 51.0 * c, wide, 40.0 * c)
}

/// The way back into a game that waits, between the bubbles and the keys of a wide scene.
pub fn back_in(app: &App) -> Option<Rect> {
    let (items, keys) = (app.dock_items().len(), app.actions().len());
    if !app.is_wide() || app.session_game().is_none() || items == 0 || keys == 0 {
        return None;
    }
    let (last, c) = (dock(app, items - 1), lower(app));
    let (left, right) = (last.x + last.w + 14.0 * c, action(app, keys - 1).x - 10.0 * c);
    let wide = (right - left).min(170.0 * c);
    let key = primary(app);
    (wide >= 104.0 * c).then(|| Rect::new((left + right - wide) / 2.0, key.y, wide, key.h))
}

/// Where a finger finds one of the bubbles. They are drawn smaller.
pub fn dock(app: &App, index: usize) -> Rect {
    let (pane, c) = (pane(app), lower(app));
    if app.is_wide() {
        let left = margin(app) + 4.0 * c;
        // The keys on the other side come first when the window is hardly wider than high.
        let keys = app.actions().len();
        let end = if keys == 0 { pane.w } else { action(app, keys - 1).x };
        let step = (44.0 * c).min((end - left) / app.dock_items().len().max(1) as f32);
        return Rect::new(left + step * index as f32, pane.h - 59.0 * c, step, 54.0 * c);
    }
    let (left, step) = if app.railed() { (9.0, 41.0) } else { (11.0, 46.0) };
    let x = pane.x + (left + step * index as f32) * c;
    Rect::new(x, pane.h - 58.0 * c, step * c, 54.0 * c)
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
    if app.is_wide() {
        return row(app);
    }
    let (columns, wide) = columns(app);
    slots(app, columns, wide * 0.88)
}

/// How many games, or apps in a size of the player's choice, are next to each other, and how wide each of them is.
fn columns(app: &App) -> (usize, f32) {
    if app.prefs.grid > 0 {
        return (app.prefs.grid, inner(app).w / app.prefs.grid as f32);
    }
    let (inner, c) = (inner(app), lower(app));
    // Next to the systems there is room for one game less. Wider screens get more games, not
    // bigger ones.
    let columns = if app.railed() {
        (app.prefs.columns - 1) as f32 * (inner.w / (318.0 * c)).max(1.0)
    } else {
        app.prefs.columns as f32 * (inner.w / (388.0 * c)).max(1.0)
    };
    let columns = (columns + 0.05) as usize;
    (columns, inner.w / columns as f32)
}

pub fn apps(app: &App) -> Page {
    if app.is_wide() {
        return row(app);
    }
    let c = lower(app);
    if app.prefs.grid == 0 {
        // As many as fit.
        let columns = ((inner(app).w / (78.0 * c) + 0.05) as usize).max(3);
        return slots(app, columns, 82.0 * c);
    }
    let (columns, wide) = columns(app);
    // Large ones need room for a name, too.
    let high = if wide > 120.0 * c { 0.88 * wide } else { 82.0 * c };
    slots(app, columns, high.min(wide + 14.0 * c))
}

/// How large the picture of an app is on a page.
pub(crate) fn app_unit(app: &App, page: &Page) -> f32 {
    let c = lower(app);
    let most = if page.cell.0 < 120.0 * c { 62.0 * c } else { 0.8 * page.cell.0 };
    (page.cell.1 - 21.0 * c).min(most) / 62.0
}

/// How high a row of a list is.
const LINE: f32 = 47.0;
/// Where the list of settings begins.
const TOP: f32 = 104.0;

/// The card of a menu, as tall as its rows need.
pub fn card(app: &App, menu: Menu) -> Rect {
    let ((w, h), c) = (app.size(Screen::Lower), lower(app));
    let rows = app.menu_rows(menu).len() as f32;
    let height = (76.0 * c + rows * LINE * c + 10.0 * c).min(h - 24.0 * c);
    let width = 383.0 * c;
    // In front of a wide scene it leaves room for what the row says about itself.
    let beside = app.is_wide() && !app.is_card();
    let x = if beside { w - width - margin(app) } else { (w - width) / 2.0 };
    Rect::new(x, (h - height) / 2.0, width, height)
}

pub fn menu(app: &App, menu: Menu) -> Page {
    let (card, c) = (card(app, menu), lower(app));
    let area = Rect::new(card.x + 6.0 * c, card.y + 72.0 * c, card.w - 17.0 * c, card.h - 80.0 * c);
    Page::new(area, 1, LINE * c)
}

/// One of the groups at the top of the settings.
pub fn group(app: &App, index: usize) -> Rect {
    let (w, c) = (app.size(Screen::Lower).0, lower(app));
    let width = (w - 28.0 * c) / SETTINGS.len() as f32;
    Rect::new(14.0 * c + index as f32 * width, 47.0 * c, width, 46.0 * c)
}

pub fn settings(app: &App) -> Page {
    let ((w, h), c) = (app.size(Screen::Lower), lower(app));
    let mut page = Page::new(Rect::new(11.0 * c, TOP * c, w - 22.0 * c, h - TOP * c), 1, LINE * c);
    // The last row stays off the edge.
    page.visible -= 0.2;
    page
}

pub fn tool(app: &App, index: usize) -> Rect {
    let Frame { w, h, u } = frame(app);
    let rows = app.tools().len().div_ceil(2) as f32;
    // With more of them, the description keeps its room.
    let height = if rows > 4.0 { 50.0 * u } else { 62.0 * u };
    let width = (w - 40.0 * u) / 2.0;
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

/// Units that a row of ten keys takes across.
const KEY: f32 = 58.0;
const KEY_HIGH: f32 = 54.0;

fn keys_top(app: &App) -> f32 {
    let Frame { h, u, .. } = frame(app);
    h - TABS * u - (5.0 * KEY_HIGH + 6.0) * u
}

pub fn key(app: &App, row: usize, column: usize) -> Rect {
    let Frame { w, u, .. } = frame(app);
    let wide = |c: char| match c {
        SHIFT | SIGNS | ERASE | DONE => 1.5,
        ' ' => 3.0,
        _ => 1.0,
    };
    let keys = app.keys()[row];
    let whole: f32 = keys.chars().map(wide).sum();
    let before: f32 = keys.chars().take(column).map(wide).sum();
    let own = keys.chars().nth(column).map_or(1.0, wide);
    let left = (w - whole * KEY * u) / 2.0 + before * KEY * u;
    let y = keys_top(app) + row as f32 * KEY_HIGH * u;
    Rect::new(left, y, own * KEY * u, KEY_HIGH * u).inset(3.0 * u)
}

/// A suggested word above the keys.
pub fn guess(app: &App, index: usize) -> Rect {
    let Frame { w, u, .. } = frame(app);
    let width = 10.0 * KEY * u / 3.0;
    let x = (w - 3.0 * width) / 2.0 + index as f32 * width;
    // Games that were found have a picture, too.
    let high = if app.is_searching() { 60.0 } else { 34.0 };
    Rect::new(x, keys_top(app) - (high + 3.0) * u, width, high * u).inset(3.0 * u)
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
        if let Some(index) = find(app.typing.guesses.len(), &|i| guess(app, i)) {
            return Some(Action::Guess(index));
        }
        app.keys().iter().enumerate().find_map(|(row, keys)| {
            let mut keys = keys.chars().enumerate();
            keys.find(|(column, _)| key(app, row, *column).contains(x, y))
                .map(|(_, c)| Action::Key(c))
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
            Panel::Notes { writing: true } | Panel::Name => pressed(),
            Panel::Menu(open) => {
                if !card(app, open).contains(x, y) {
                    return Some(Action::Back);
                }
                let count = app.menu_rows(open).len();
                menu(app, open).hit(count, app.page_scroll.at(now), x, y).map(Action::Menu)
            }
            Panel::Music => {
                crate::songs::grab(app, x, y).or_else(|| rooms::hit(app, x, y).map(Action::Spot))
            }
            Panel::Mixer => match crate::mixer::grab(app, x, y) {
                Some((index, share)) => Some(Action::Fader(index, share)),
                None => rooms::hit(app, x, y).map(Action::Spot),
            },
            Panel::Equalizer => match crate::tones::grab(app, x, y) {
                Some((index, share)) => Some(Action::Band(index, share)),
                None => rooms::hit(app, x, y).map(Action::Spot),
            },
            Panel::Surf => match crate::surf::glass(app, x, y) {
                Some(glass) => Some(Action::Glass(glass)),
                None => rooms::hit(app, x, y).map(Action::Spot),
            },
            panel if rooms::is_room(panel) => rooms::hit(app, x, y).map(Action::Spot),
            _ => None,
        };
    }
    match app.view() {
        View::Ritual { .. } => Some(Action::Skip),
        View::Playing => find(app.play_tools().len(), &|i| companion::tool(app, i))
            .map(|i| Action::Play(app.play_tools()[i]))
            .or_else(|| companion::card_place(app).contains(x, y).then_some(Action::Card)),
        View::Paused => find(app.play_tools().len(), &|i| play_tool(app, i))
            .map(|i| Action::Play(app.play_tools()[i])),
        View::Inspect => {
            if leave(app).contains(x, y) {
                return Some(Action::Back);
            }
            find(app.tools().len(), &|i| tool(app, i)).map(Action::Tool)
        }
        View::Manual { .. } => find(3, &|i| manual_tool(app, i))
            .map(|i| [Action::Page(false), Action::Back, Action::Page(true)][i]),
        View::Tab(Tab::Home | Tab::Collection | Tab::Apps) if !app.needs_setup() => {
            menu_page(app, x, y, now)
        }
        View::Tab(current) => {
            if matches!(current, Tab::Settings | Tab::Search) && leave(app).contains(x, y) {
                return Some(Action::Back);
            }
            match current {
                Tab::Home | Tab::Collection | Tab::Apps => {
                    if app.library == LibraryState::Scanning {
                        return None;
                    }
                    find(2, &|i| setup(app, i)).map(Action::Setup)
                }
                Tab::Settings => {
                    if let Some(index) = find(SETTINGS.len(), &|i| group(app, i)) {
                        return Some(Action::Group(index));
                    }
                    settings(app)
                        .hit(app.rows().len(), app.page_scroll.at(now), x, y)
                        .map(Action::Row)
                }
                Tab::Search => pressed(),
            }
        }
    }
}

/// What a finger finds on the pages with the folders, the games and the apps.
fn menu_page(app: &App, x: f32, y: f32, now: f64) -> Option<Action> {
    let find =
        |count: usize, rect: &dyn Fn(usize) -> Rect| (0..count).find(|i| rect(*i).contains(x, y));
    let items = app.dock_items();
    if let Some(index) = find(items.len(), &|i| dock(app, i)) {
        return Some(Action::Dock(items[index]));
    }
    if app.something_chosen() && primary(app).inset(-5.0 * lower(app)).contains(x, y) {
        return Some(Action::Primary);
    }
    if back_in(app).is_some_and(|rect| rect.contains(x, y)) {
        return Some(Action::BackIn);
    }
    let keys = app.actions();
    if let Some(index) = find(keys.len(), &|i| action(app, i)) {
        return Some(match keys[index].0 {
            Button::L3 => Action::Dock(Dock::Keyboard),
            key => Action::Press(key),
        });
    }
    let kinds = app.kinds_shown();
    if let Some(index) = find(kinds.len(), &|i| kind(app, i)) {
        return Some(Action::Dock(kinds[index]));
    }
    let closed = app.view() == View::Tab(Tab::Home);
    if closed || app.railed() {
        let count = app.filters.len();
        if let Some(index) = home(app).hit(count, app.rail.at(now), x, y) {
            return Some(Action::Folder(index));
        }
    }
    if closed && app.is_carousel() {
        let count = app.tasted();
        let place = find(count, &|i| taste(app, i, count));
        return place.map(if app.holds_apps() { Action::App } else { Action::Game });
    }
    if closed && !app.railed() {
        return None;
    }
    if app.holds_apps() {
        let count = app.apps_shown().len();
        return apps(app).hit(count, app.app_scroll.at(now), x, y).map(Action::App);
    }
    games(app, x, y, now).map(Action::Game)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::{Prefs, SIZES};

    #[test]
    fn every_size_of_the_grid_shows_that_many_both_ways() {
        // The Thor's lower screen, with the systems beside the games and without.
        for face in Face::ALL {
            for size in 1..=SIZES {
                let prefs = Prefs { grid: size, folder_rows: size, face, ..Prefs::default() };
                let mut app = App::new(prefs, crate::text::Fonts::new(None));
                app.resize(Screen::Lower, 1240.0, 1080.0);
                for page in [grid(&app), apps(&app)] {
                    let shown = (page.columns, (page.visible + 0.01) as usize);
                    assert_eq!(shown, (size, size), "{face:?}");
                }
                if face == Face::Tiles {
                    let page = home(&app);
                    assert_eq!((page.columns, (page.visible + 0.01) as usize), (size, size));
                }
            }
        }
    }
}

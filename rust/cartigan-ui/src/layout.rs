//! Where everything on the lower screen is. Drawing and touch use the same rectangles.

use crate::app::{
    App, Button, Dock, LibraryState, Menu, Panel, PlayTool, SETTINGS, Screen, Tab, View,
};
use crate::ayn::Grip;
use crate::companion;
use crate::console;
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
    /// A size of the avatar, and how far along its slider the finger is.
    Slide(usize, f32),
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
        Screen::Upper => (size.0 / across(size)).min(size.1 / 394.0),
        Screen::Lower => (size.0 / 418.0).min(size.1 / 364.0),
    }
}

/// How many units an upper screen has from side to side. A wide one has those of R370. On a squarer
/// one, like that of an old handheld, everything would be small with empty room above and below, so
/// it has fewer and larger ones.
fn across((w, h): (f32, f32)) -> f32 {
    if w >= 1.6 * h { 701.0 } else { (394.0 * w / h).max(SQUARE) }
}

/// The fewest units from side to side that an upper screen of its own has.
pub(crate) const SQUARE: f32 = 560.0;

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
    /// Lines of cells on one leaf of a page that is turned leaf by leaf, like a book. Every leaf
    /// reads from left to right and then down, the next one is on its right, and the page scrolls
    /// by whole leaves. Without leaves it is 0.
    pub lines: usize,
    /// How far every other line of a leaf is moved to the side, in cells.
    pub lean: f32,
}

impl Page {
    fn new(area: Rect, columns: usize, height: f32) -> Self {
        Self::padded(area, 0.0, columns, (area.w / columns as f32, height))
    }
    fn padded(area: Rect, pad: f32, columns: usize, cell: (f32, f32)) -> Self {
        Self {
            area,
            pad,
            columns,
            cell,
            visible: (area.h - pad) / cell.1,
            across: false,
            lines: 0,
            lean: 0.0,
        }
    }
    fn sideways(area: Rect, pad: f32, columns: usize, cell: (f32, f32)) -> Self {
        let visible = (area.w - 2.0 * pad) / cell.0;
        Self { area, pad, columns, cell, visible, across: true, lines: 0, lean: 0.0 }
    }
    /// Whether it is turned leaf by leaf.
    pub fn has_leaves(&self) -> bool {
        self.lines > 0
    }
    /// How many cells it goes on by at a time: a row of them, or a whole leaf.
    pub fn step(&self) -> usize {
        self.columns * self.lines.max(1)
    }
    /// How far apart its rows or leaves are.
    pub fn pitch(&self) -> f32 {
        match (self.has_leaves(), self.across) {
            (true, _) => self.area.w,
            (_, true) => self.cell.0,
            _ => self.cell.1,
        }
    }
    /// How many cells show at once.
    pub fn screenful(&self) -> usize {
        self.step() * (self.visible as usize).max(1)
    }
    /// How far a line of cells is from the top, for what comes in line by line.
    pub fn depth(&self, line: usize, scroll: f32) -> f32 {
        if self.has_leaves() { (line % self.lines) as f32 } else { line as f32 - scroll }
    }
    /// How far to scroll from `from` until something shows.
    pub fn follow(&self, index: usize, count: usize, from: f32) -> f32 {
        let row = (index / self.step()) as f32;
        // Not even one row fits on a very low page. Then its start is what shows.
        let low = (row + 1.0 - self.visible).clamp(0.0, row);
        from.clamp(low, row).min(self.limit(count))
    }
    /// How far it can go.
    pub fn limit(&self, count: usize) -> f32 {
        (self.rows(count) as f32 - self.visible).max(0.0)
    }
    pub fn rows(&self, count: usize) -> usize {
        count.div_ceil(self.step())
    }
    pub fn rect(&self, index: usize, scroll: f32) -> Rect {
        let (line, aside) = (index / self.columns, (index % self.columns) as f32);
        if !self.has_leaves() {
            return self.place(line, aside, scroll);
        }
        let away = (line / self.lines) as f32 - scroll;
        self.on_leaf((line % self.lines) as f32, aside).offset(away * self.pitch(), 0.0)
    }
    fn on_leaf(&self, line: f32, aside: f32) -> Rect {
        let lean = self.lean * line.rem_euclid(2.0);
        let (x, y) = (self.pad + (aside + lean) * self.cell.0, line * self.cell.1);
        Rect::new(self.area.x + x, self.area.y + y, self.cell.0, self.cell.1)
    }
    /// A place so far along one of its lines. It can be beside the page. The lines of other leaves
    /// are above and below the one that shows, because that is how they flow into another grid.
    pub(crate) fn place(&self, line: usize, aside: f32, scroll: f32) -> Rect {
        if self.has_leaves() {
            let first = scroll.round() * self.lines as f32;
            return self.on_leaf(line as f32 - first, aside);
        }
        let along = self.pad + (line as f32 - scroll) * self.pitch();
        let (x, y) =
            if self.across { (along, aside * self.cell.1) } else { (aside * self.cell.0, along) };
        Rect::new(self.area.x + x, self.area.y + y, self.cell.0, self.cell.1)
    }
    /// Items that are at least partly on screen.
    pub fn range(&self, count: usize, scroll: f32) -> std::ops::Range<usize> {
        if self.has_leaves() {
            let (first, last) = (scroll.floor().max(0.0), (scroll + 1.0).ceil().max(0.0));
            let item = |leaf: f32| (leaf as usize * self.step()).min(count);
            return item(first)..item(last);
        }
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
    let base = base(size, Screen::Lower);
    if !app.is_wide() || app.is_card() {
        return base;
    }
    // Small screens are often the ones that are hardly wider than high, so there it is larger.
    if app.is_narrow_row() { (size.0 / ACROSS).min(0.9 * base) } else { 0.8 * base }
}

/// Units that a row of folders with all its keys needs at least from side to side.
const ACROSS: f32 = 522.0;

/// Where the row of folders or games is, as shares of the height of a scene with everything on it.
const ROW: (f32, f32) = (0.575, 0.265);
/// Where the title above that row is.
const TITLE: f32 = 0.515;

/// The room at both ends of that row.
fn margin(app: &App) -> f32 {
    24.0 * lower(app)
}

/// The row of folders or games on a scene with everything on it.
fn row(app: &App) -> Page {
    let (w, h) = app.size(Screen::Lower);
    let high = ROW.1 * h;
    let pad = margin(app);
    // Only whole columns show, so none is sliced by the edge.
    let shown = ((w - 2.0 * pad) / high).max(1.0);
    let whole = shown.floor().max(1.0);
    let wide = if shown - whole > 0.01 { (w - 2.0 * pad) / whole } else { high };
    Page::sideways(Rect::new(0.0, ROW.0 * h, w, high), pad, 1, (wide, high))
}

/// Width of the systems on the left.
const RAIL: f32 = 76.0;
/// Heights of the title above the games, of the kinds of apps below it, and of the bubbles.
pub(crate) const HEAD: f32 = 46.0;
pub(crate) const KINDS: f32 = 36.0;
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
    if let Some(tray) = console::tray(app) {
        return tray;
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

/// The slots inside the tray, leaf by leaf from left to right. Only a whole leaf shows, so nothing is
/// ever cut off at rest.
fn slots(app: &App, columns: usize, high: f32) -> Page {
    let (tray, inner) = (tray(app), inner(app));
    // A tall screen has room for more than were asked for.
    let rows = (inner.h / high + 0.35).floor().max(app.prefs.grid as f32).max(1.0);
    Page {
        // A leaf is as wide as the tray, so its neighbors begin right behind the edges.
        area: Rect { x: tray.x, w: tray.w, ..inner },
        pad: inner.x - tray.x,
        columns,
        cell: (inner.w / columns as f32, inner.h / rows),
        visible: 1.0,
        across: true,
        lines: rows as usize,
        lean: 0.0,
    }
}

/// The folders.
pub fn home(app: &App) -> Page {
    let (tray, c) = (tray(app), lower(app));
    if app.is_wide() {
        return row(app);
    }
    match app.prefs.face {
        Face::Together => rail(app),
        Face::Own if app.scheme().is_some() => console::home(app),
        Face::Tiles | Face::Own => {
            let (side, own) = (121.0 * c, app.prefs.folder_rows as f32);
            if own > 0.0 {
                let wide = (tray.w - 19.0 * c) / own;
                let rows = (tray.h / wide).floor().max(own);
                return Page::sideways(tray, 9.5 * c, rows as usize, (wide, tray.h / rows));
            }
            let rows = ((tray.h / side + 0.05).floor()).max(1.0);
            let high = side.min(tray.h / rows);
            let area = Rect::new(tray.x, tray.center().1 - rows * high / 2.0, tray.w, rows * high);
            // Four columns fit fully when the fourth would otherwise be cut off. Otherwise only
            // whole columns show, so none is sliced by the edge.
            let shown = (tray.w - 19.0 * c) / high;
            let whole = if shown > 3.0 && shown < 4.0 { 4.0 } else { shown.floor().max(1.0) };
            let wide =
                if (shown - whole).abs() > 0.01 { (tray.w - 19.0 * c) / whole } else { high };
            Page::sideways(area, 9.5 * c, rows as usize, (wide, high))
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
    if let Some(row) = console::taste(app, place) {
        return row;
    }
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
        return Rect::new(margin(app) + 6.0 * c, TITLE * pane.h, 0.42 * pane.w, 32.0 * c);
    }
    if let Some(title) = console::title(app) {
        return title;
    }
    let left = if app.railed() { 28.0 } else { 16.0 };
    let right = action(app, app.actions().len().saturating_sub(1)).x;
    Rect::new(pane.x + left * c, 9.0 * c, right - pane.x - (left + 8.0) * c, 32.0 * c)
}

/// The keys next to the title, from the right.
pub fn action(app: &App, index: usize) -> Rect {
    if let Some(key) = console::action(app, index) {
        return key;
    }
    let (pane, c) = (pane(app), lower(app));
    let (mut right, top) = if app.is_narrow_row() {
        // There is no room beside the bubbles, but there is next to the title.
        (pane.w - margin(app) + 4.0 * c, TITLE * pane.h - 8.0 * c)
    } else if app.is_wide() {
        (primary(app).x - 6.0 * c, primary(app).y)
    } else {
        (pane.x + pane.w - 8.0 * c, 5.0 * c)
    };
    let mut wide = 0.0;
    for (at, (_, label)) in app.actions().iter().enumerate().take(index + 1) {
        right -= wide;
        wide = match label.len() {
            // Only a sign.
            0 => 38.0,
            1..=5 => 75.0,
            _ => 91.0,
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
        let step = if app.is_narrow_row() { 33.0 } else { 40.0 } * c;
        return Rect::new(
            margin(app) + 138.0 * c + step * index as f32,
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
    if let Some(key) = console::primary(app) {
        return key;
    }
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
    if app.lower_page() == View::Tab(Tab::Home) && app.quick_game().is_some() {
        // It has a folder of its own there.
        return None;
    }
    let (last, c) = (dock(app, items - 1), lower(app));
    let end = if app.is_narrow_row() { primary(app).x } else { action(app, keys - 1).x };
    let (left, right) = (last.x + last.w + 14.0 * c, end - 10.0 * c);
    let wide = (right - left).min(170.0 * c);
    let key = primary(app);
    (wide >= 104.0 * c).then(|| Rect::new((left + right - wide) / 2.0, key.y, wide, key.h))
}

/// How high the middle of the bubbles is.
pub fn dock_line(app: &App) -> f32 {
    let own = console::dock(app, 0);
    own.map_or_else(|| primary(app).center().1, |bubble| bubble.center().1)
}

/// Where a finger finds one of the bubbles. They are drawn smaller.
pub fn dock(app: &App, index: usize) -> Rect {
    if let Some(bubble) = console::dock(app, index) {
        return bubble;
    }
    let (pane, c) = (pane(app), lower(app));
    if app.is_wide() {
        let left = margin(app) + 4.0 * c;
        // The keys on the other side come first when the window is hardly wider than high.
        let keys = app.actions().len();
        let end = match keys {
            0 => pane.w,
            _ if app.is_narrow_row() => primary(app).x,
            _ => action(app, keys - 1).x,
        };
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
    let columns = columns.round() as usize;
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
    let most = if page.cell.0 < 120.0 * c && !app.is_wide() { 62.0 * c } else { 0.8 * page.cell.0 };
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
    if app.issue_covers() {
        // The report needs the room, and only its last row is needed.
        let height = (LINE + 14.0) * c;
        return Rect::new((w - width) / 2.0, h - height - 10.0 * c, width, height);
    }
    if app.is_square() && !app.is_card() {
        // Below what the row says about itself, as a card is.
        let top = crate::alone::DOWN * h;
        let height = height.min(h - top - 12.0 * c);
        return Rect::new((w - width) / 2.0, top + (h - top - height) / 2.0, width, height);
    }
    // In front of a wide scene it leaves room for what the row says about itself.
    let beside = app.is_wide() && !app.is_card();
    let x = if beside { w - width - margin(app) } else { (w - width) / 2.0 };
    Rect::new(x, (h - height) / 2.0, width, height)
}

/// The text of a report above the last row of its menu, when it has the only screen for itself.
pub(crate) fn report(app: &App) -> Rect {
    let gap = 8.0 * lower(app);
    let wide = app.size(Screen::Lower).0;
    Rect::new(gap, gap, wide - 2.0 * gap, card(app, Menu::Issue).y - 2.0 * gap)
}

pub fn menu(app: &App, menu: Menu) -> Page {
    let (card, c) = (card(app, menu), lower(app));
    let (top, all) = if app.issue_covers() { (7.0, 14.0) } else { (72.0, 80.0) };
    let area = Rect::new(card.x + 6.0 * c, card.y + top * c, card.w - 17.0 * c, card.h - all * c);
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
/// How wide a key gets on a screen with more room.
const KEY_MOST: f32 = 68.0;
const KEY_HIGH: f32 = 54.0;

/// Width of a key in pixels.
fn key_wide(app: &App) -> f32 {
    let Frame { w, u, .. } = frame(app);
    ((w / u - 40.0) / 10.0).clamp(KEY, KEY_MOST) * u
}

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
    let wide = key_wide(app);
    let left = (w - whole * wide) / 2.0 + before * wide;
    let y = keys_top(app) + row as f32 * KEY_HIGH * u;
    Rect::new(left, y, own * wide, KEY_HIGH * u).inset(3.0 * u)
}

/// A suggested word above the keys.
pub fn guess(app: &App, index: usize) -> Rect {
    let Frame { w, u, .. } = frame(app);
    let width = 10.0 * key_wide(app) / 3.0;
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
    Rect::new(app.size(Screen::Lower).0 - 83.0 * c, 0.0, 83.0 * c, 42.0 * c)
}

/// The key beside it in the settings, which goes to the next group like R.
fn next_group(app: &App) -> Rect {
    let c = lower(app);
    let back = leave(app);
    Rect::new(back.x - 92.0 * c, back.y, 92.0 * c, back.h)
}

pub fn hit(app: &App, screen: Screen, x: f32, y: f32, now: f64) -> Option<Action> {
    if screen == Screen::Upper {
        return match app.view() {
            View::Ritual { .. } => Some(Action::Skip),
            View::Manual { .. } => Some(Action::Page(x > app.size(screen).0 / 2.0)),
            _ => app.hit_shot(x, y),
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
                let card = card(app, open);
                if app.issue_covers() && y < card.y {
                    // A finger on the text of the report only follows the lines.
                    return None;
                }
                if !card.contains(x, y) {
                    return Some(Action::Back);
                }
                let count = app.menu_rows(open).len();
                menu(app, open).hit(count, app.menu_scroll(now), x, y).map(Action::Menu)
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
            Panel::Passport => crate::maker::hit(app, x, y),
            panel if rooms::is_room(panel) => rooms::hit(app, x, y).map(Action::Spot),
            _ => None,
        };
    }
    match app.view() {
        View::Ritual { .. } => Some(Action::Skip),
        View::Playing => find(app.play_tools().len(), &|i| companion::tool(app, i))
            .map(|i| Action::Play(app.play_tools()[i]))
            .or_else(|| companion::turning_place(app).contains(x, y).then_some(Action::Card)),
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
                    find(crate::app::SETUP_CHOICES, &|i| setup(app, i)).map(Action::Setup)
                }
                Tab::Settings => {
                    if next_group(app).contains(x, y) {
                        return Some(Action::Group((app.settings_tab + 1) % SETTINGS.len()));
                    }
                    if let Some(index) = find(SETTINGS.len(), &|i| group(app, i)) {
                        return Some(Action::Group(index));
                    }
                    let scroll = app.page_scroll.at(now);
                    settings(app)
                        .hit(app.rows().len(), scroll, x, y)
                        .filter(|&index| scroll <= 0.0 || index >= (scroll - 0.001).ceil() as usize)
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
    let quick = crate::quick::place(app, now);
    if quick.is_some_and(|rect| rect.contains(x, y)) {
        return Some(Action::BackIn);
    }
    if closed || app.railed() {
        let (count, scroll) = (app.home_count(), app.rail.at(now));
        let own = console::hit(app, scroll, (x, y));
        if let Some(place) = own.unwrap_or_else(|| home(app).hit(count, scroll, x, y)) {
            return Some(app.home_folder(place).map_or(Action::BackIn, Action::Folder));
        }
    }
    if closed && app.is_carousel() && !app.is_quick() {
        let count = app.tasted();
        let place = find(count, &|i| taste(app, i, count));
        return place.map(if app.holds_apps() { Action::App } else { Action::Game });
    }
    if closed && (!app.railed() || app.is_quick()) {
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
    use crate::app::Touch;
    use crate::art::Image;
    use crate::paint::{LAYER_ART, Painter, Upload};
    use crate::prefs::{Prefs, SIZES};
    use crate::text::Fonts;

    #[test]
    fn every_size_of_the_grid_shows_that_many_both_ways() {
        // The Thor's lower screen, with the systems beside the games and without.
        for face in Face::ALL {
            for size in 1..=SIZES {
                let prefs = Prefs { grid: size, folder_rows: size, face, ..Prefs::default() };
                let mut app = App::new(prefs, crate::text::Fonts::new(None));
                app.resize(Screen::Lower, 1240.0, 1080.0);
                for page in [grid(&app), apps(&app)] {
                    assert_eq!((page.columns, page.lines), (size, size), "{face:?}");
                    assert_eq!((page.visible, page.screenful()), (1.0, size * size));
                }
                if face == Face::Tiles {
                    let page = home(&app);
                    assert_eq!((page.columns, (page.visible + 0.01) as usize), (size, size));
                }
            }
        }
    }

    #[test]
    fn every_pair_of_screens_is_filled_well() {
        // The Thor and the Sugar 1, then the Duo, the Pocket DS, the RG DDS and the RG DS.
        let pairs = [
            ((1920.0, 1080.0), (1240.0, 1080.0), [4, 3]),
            ((2160.0, 1080.0), (1240.0, 1080.0), [4, 3]),
            ((1920.0, 1080.0), (1280.0, 960.0), [5, 4]),
            ((1920.0, 1080.0), (1024.0, 768.0), [5, 4]),
            ((1200.0, 720.0), (960.0, 720.0), [5, 4]),
            ((640.0, 480.0), (640.0, 480.0), [5, 4]),
        ];
        for (upper, (w, h), games) in pairs {
            let across = upper.0 / base(upper, Screen::Upper);
            let high = upper.1 / base(upper, Screen::Upper);
            // Everything on the upper screen was made for 394 units from top to bottom.
            assert!((393.9..430.0).contains(&high), "{upper:?} is {across} by {high}");
            assert!(across >= SQUARE - 0.1);
            for (face, count) in [Face::Tiles, Face::Together].into_iter().zip(games) {
                let mut app = App::new(Prefs { face, ..Prefs::default() }, Fonts::new(None));
                app.resize(Screen::Upper, upper.0, upper.1);
                app.resize(Screen::Lower, w, h);
                assert_eq!(
                    (grid(&app).columns, grid(&app).lines),
                    (count, 3),
                    "{w} x {h}, {face:?}"
                );
                if face == Face::Tiles {
                    // The last folder is whole, or so much of it is missing that it means more.
                    let rest = (home(&app).visible + 0.001).fract();
                    assert!((0.0..0.01).contains(&rest) || (0.2..0.71).contains(&rest), "{rest}");
                }
                for row in 0..app.keys().len() {
                    for column in 0..app.keys()[row].chars().count() {
                        let key = key(&app, row, column);
                        assert!(key.x > 0.0 && key.x + key.w < w && key.y + key.h < h, "{key:?}");
                    }
                }
            }
        }
        // Nothing moved on the Thor.
        let mut app = App::new(Prefs { face: Face::Tiles, ..Prefs::default() }, Fonts::new(None));
        app.resize(Screen::Lower, 1240.0, 1080.0);
        let c = lower(&app);
        // Four columns fit fully, so each cell is narrower than the old square.
        let cell = home(&app).cell;
        assert_eq!(cell.1, 121.0 * c);
        assert!(cell.0 < cell.1, "{cell:?}");
        assert!(home(&app).visible >= 3.99, "{}", home(&app).visible);
        assert_eq!(key_wide(&app), 58.0 * frame(&app).u);
        assert_eq!(base((1920.0, 1080.0), Screen::Upper), 1920.0 / 701.0);
    }

    /// Cartigan with an open folder of `count` games, and the systems beside them or not.
    fn folder(size: usize, face: Face, count: usize) -> App {
        let prefs = Prefs { grid: size, face, ..Prefs::default() };
        let mut app = App::new(prefs, crate::text::Fonts::new(None));
        app.resize(Screen::Lower, 1240.0, 1080.0);
        let game = |i: usize| cartigan_core::game::Game {
            id: format!("id-{i:03}"),
            title: format!("Game {i:03}"),
            system: "SNES".into(),
            ..Default::default()
        };
        app.set_games((0..count).map(game).collect(), 0.0);
        app.open_folder(0.0);
        app
    }

    #[test]
    fn a_leaf_reads_from_left_to_right_and_the_next_one_is_on_its_right() {
        for face in Face::ALL {
            for size in 0..=SIZES {
                let app = folder(size, face, 200);
                let tray = tray(&app);
                for page in [grid(&app), apps(&app)] {
                    let (wide, leaf) = (page.columns, page.step());
                    assert_eq!(page.range(200, 0.0), 0..leaf.min(200), "only one leaf at rest");
                    for index in 0..leaf {
                        let (cell, on) = (page.rect(index, 0.0), page.rect(index + leaf, 1.0));
                        assert!((cell.x - on.x).abs() < 0.01 && cell.y == on.y);
                        assert!(cell.x >= tray.x && cell.x + cell.w <= tray.x + tray.w + 0.01);
                        assert!(cell.y >= tray.y && cell.y + cell.h <= tray.y + tray.h + 0.01);
                        assert!(page.rect(index + leaf, 0.0).x >= tray.x + tray.w);
                        if index % wide > 0 {
                            let before = page.rect(index - 1, 0.0);
                            assert!(before.y == cell.y && before.x < cell.x);
                        }
                        let (x, y) = cell.center();
                        assert_eq!(
                            page.hit(200, 1.0, x, y),
                            Some(index + leaf).filter(|i| *i < 200)
                        );
                    }
                    assert_eq!(page.limit(leaf + 1), 1.0);
                    assert_eq!(page.range(200, -1.0), 0..0, "nothing before the first");
                }
            }
        }
    }

    #[test]
    fn a_page_too_low_for_a_single_row_still_follows_the_choice() {
        let page = Page::new(Rect::new(0.0, 0.0, 400.0, 60.0), 4, 100.0);
        assert!(page.visible < 1.0);
        for (index, row) in [(0, 0.0), (3, 0.0), (4, 1.0), (39, 9.0)] {
            assert_eq!(page.follow(index, 40, 5.0), row);
        }
    }

    #[test]
    fn the_screen_stays_awake_until_a_leaf_has_turned() {
        for (size, button) in [(2, Button::Right), (4, Button::R2), (5, Button::R2)] {
            let mut app = folder(size, Face::Tiles, 200);
            app.prefs.waves = false;
            app.selected = size - 1;
            app.button(button, 9.0);
            app.button_up(button, 9.0);
            assert_eq!(app.scroll.target(), 1.0);
            let mut now = 9.0;
            while app.scroll.at(now) < 1.0 {
                let next = app.next_frame(Screen::Lower, now);
                assert!(next.is_some_and(|next| next <= now + 0.02), "{size} at {now}: {next:?}");
                now += 1.0 / 60.0;
            }
            assert!(now > 9.2, "it takes its time");
        }
    }

    #[test]
    fn one_screen_turns_leaves_too_and_a_wide_one_keeps_its_row() {
        for (size, leaves) in
            [((1080.0, 1920.0), true), ((1080.0, 1240.0), true), ((1080.0, 1080.0), false)]
        {
            let mut app = folder(0, Face::Tiles, 200);
            app.stand_alone(Some(size));
            for page in [grid(&app), apps(&app)] {
                assert!(page.across && page.has_leaves() == leaves, "{size:?}");
                assert!(page.rect(page.step(), 0.0).x > page.rect(0, 0.0).x);
            }
        }
    }

    #[test]
    fn a_finger_turns_the_leaves_sideways_and_never_up_or_down() {
        for face in Face::ALL {
            for size in 0..=SIZES {
                let mut app = folder(size, face, 200);
                let ((x, y), leaf) = (tray(&app).center(), grid(&app).step());
                let mut now = 1.0;
                let mut swipe = |app: &mut App, dx: f32, dy: f32| {
                    app.touch(Screen::Lower, Touch::Down, x, y, now);
                    for part in 1..=5 {
                        let part = part as f32 / 5.0;
                        now += 0.016;
                        app.touch(Screen::Lower, Touch::Move, x + dx * part, y + dy * part, now);
                    }
                    app.touch(Screen::Lower, Touch::Up, x + dx, y + dy, now + 0.01);
                    now += 1.0;
                    let (cx, cy) = grid(app).rect(0, 0.0).center();
                    (app.scroll.at(now), games(app, cx, cy, now))
                };
                assert_eq!(swipe(&mut app, 0.0, -300.0), (0.0, Some(0)), "{face:?} {size}");
                assert_eq!(swipe(&mut app, -160.0, 20.0), (1.0, Some(leaf)), "{face:?} {size}");
                assert_eq!(swipe(&mut app, -160.0, 0.0), (2.0, Some(2 * leaf)));
                assert_eq!(swipe(&mut app, 160.0, 0.0), (1.0, Some(leaf)));
                assert_eq!(swipe(&mut app, 160.0, 0.0), (0.0, Some(0)));
                assert_eq!(swipe(&mut app, 160.0, 0.0), (0.0, Some(0)), "it ends there");
            }
        }
    }

    #[test]
    fn the_leaf_with_the_chosen_game_shows() {
        for size in 0..=SIZES {
            let mut app = folder(size, Face::Tiles, 200);
            let page = grid(&app);
            let (wide, leaf) = (page.columns, page.step());
            let mut now = 1.0;
            let mut press = |app: &mut App, button| {
                now += 1.0;
                app.button(button, now);
                app.button_up(button, now);
                let page = grid(app);
                let scroll = app.scroll.at(now + 0.9);
                assert_eq!(scroll, (app.selected / page.step()) as f32, "{size} {button:?}");
                app.selected
            };
            for index in 1..wide {
                assert_eq!(press(&mut app, Button::Right), index);
            }
            assert_eq!(press(&mut app, Button::Right), leaf);
            if page.lines > 1 {
                assert_eq!(press(&mut app, Button::Down), leaf + wide);
                assert_eq!(press(&mut app, Button::Left), 2 * wide - 1);
                assert_eq!(press(&mut app, Button::Right), leaf + wide);
                assert_eq!(press(&mut app, Button::Up), leaf);
            }
            assert_eq!(press(&mut app, Button::Left), wide - 1);
            assert_eq!(press(&mut app, Button::R2), wide - 1 + leaf);
            assert_eq!(press(&mut app, Button::L2), wide - 1);
        }
    }

    #[test]
    fn the_pictures_of_the_next_leaf_are_on_the_chip_before_it_turns() {
        for size in [2, 3, 4, 5] {
            let mut app = folder(size, Face::Tiles, 140);
            let mut p = Painter::new(Fonts::new(None));
            let mut draw = |app: &mut App, now: f64| {
                p.begin(1240.0, 1080.0);
                app.draw(Screen::Lower, &mut p, now);
                while let Some(request) = app.art.next_request() {
                    let image = Image::new(8, 8, vec![200; 256]).expect("a picture");
                    app.art.put(&request, Some(image));
                }
                let new = p.uploads.iter().filter(|one| matches!(one, Upload::Art { .. })).count();
                p.uploads.clear();
                new
            };
            draw(&mut app, 1.0);
            assert_eq!(draw(&mut app, 1.02), size * size + 1);
            // Then one in a frame, and no frame more than it takes.
            let mut frames = 0;
            while app.next_frame(Screen::Lower, 1.6).is_some_and(|next| next <= 1.7) && frames < 60
            {
                let new = draw(&mut app, 1.6);
                assert!(new <= 1);
                frames += 1;
                if new == 0 {
                    break;
                }
            }
            assert_eq!(frames, size * size);
            app.button(Button::R2, 2.0);
            app.button_up(Button::R2, 2.0);
            assert_eq!(draw(&mut app, 2.02), 0, "nothing is left for the turn");
        }
    }

    #[test]
    fn every_cover_comes_within_a_few_frames_and_none_is_left_behind() {
        let screens = [(60.0, 640.0, 480.0), (60.0, 1240.0, 1080.0), (120.0, 2480.0, 2160.0)];
        for (hertz, w, h) in screens {
            let mut app = folder(5, Face::Tiles, 25);
            app.resize(Screen::Lower, w, h);
            let mut p = Painter::new(Fonts::new(None));
            let (mut most, mut frames, mut rested) = (0, 0, 0);
            for frame in 0.. {
                let now = 1.0 + f64::from(frame) / hertz;
                app.tick(now);
                app.draw(Screen::Lower, &mut p, now);
                while let Some(request) = app.art.next_request() {
                    let image = Image::new(408, 512, vec![200; 4 * 408 * 512]).expect("a picture");
                    app.art.put(&request, Some(image));
                }
                let new = p.uploads.iter().filter(|one| matches!(one, Upload::Art { .. })).count();
                p.uploads.clear();
                assert!(new <= 4, "a frame has no time for {new}");
                let there = p.quads.iter().filter(|quad| quad.info[0] == LAYER_ART as f32).count();
                if there > most {
                    (most, frames) = (there, frame);
                }
                // After sending something the renderer asks for some more frames, and only then.
                rested = if new > 0 || frame == 0 { 0 } else { rested + 1 };
                if rested > 2 {
                    break;
                }
            }
            assert!(most >= 25, "{w}x{h}: only {most}");
            assert!(frames <= 8, "{w}x{h}: the last one took {frames} frames");
        }
    }
}

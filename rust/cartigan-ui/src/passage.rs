//! How one page of a screen makes way for the next. The renderer keeps a picture of the old page
//! and moves both, so every page gets this without knowing about it.

use crate::app::{App, Button, Filter, Menu, Panel, Tab, View};
use crate::geometry::Rect;
use crate::kinds::Kind;
use crate::paint::Painter;
use crate::theme::{Color, VEIL};
use crate::tween::{Tween, ease_in_out, mix, phase, settle};
use crate::{Screen, home, layout, rooms};

/// How a page makes way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Way {
    /// The new page grows out of what was pressed, until it fills a part of the screen.
    In(Growth),
    /// The old page shrinks back into where it came from.
    Out(Growth),
    /// To a neighbor on the right, or on the left. The bands at the top and at the bottom that
    /// both pages share stand still.
    Right([f32; 2]),
    Left([f32; 2]),
    /// One goes, then the other comes. The bands that both pages share stand still.
    Through([f32; 2]),
    Fade,
    /// Another theme. The same page spreads out from here in its new shapes, on a sheet of this
    /// color that thins out once the wallpaper behind it has changed too.
    Spread(Rect, Color),
}

/// A page on its way between a button and its place on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Growth {
    pub source: Rect,
    pub target: Rect,
    /// Corners at both ends.
    pub round: (f32, f32),
    /// What it is made of until its content shows.
    pub tint: Color,
    /// It stays a card, so what is behind it stays too and only gets darker.
    pub dim: Color,
    pub card: bool,
    /// Bands that belong to the new page all the time.
    pub hold: [f32; 2],
}

/// How a page lies on the screen: how large, how far to the side and down as a part of the
/// screen, and how visible.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub scale: f32,
    pub shift: [f32; 2],
    pub weight: f32,
}

const REST: Pose = Pose { scale: 1.0, shift: [0.0; 2], weight: 1.0 };

/// The part of the screen where one page lies over the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    pub rect: Rect,
    pub round: f32,
    pub tint: Color,
    /// What lies on the page below.
    pub dim: Color,
    pub shadow: f32,
    /// The new page is the one on top.
    pub rising: bool,
    /// How visible it is. It melts into the button that it goes back to.
    pub weight: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Passage {
    pub old: Pose,
    pub new: Pose,
    pub sheet: Option<Sheet>,
    /// Heights in pixels, at the top and at the bottom, where only the new page shows.
    pub hold: [f32; 2],
    /// The first frame, so the picture of the old page must be taken now.
    pub begins: bool,
    /// The last passage goes back the way it came, so the two pictures trade places.
    pub turns: bool,
}

/// A passage under way.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Travel {
    way: Way,
    /// Where it started, which is where it leads if it turns around.
    from: Place,
    since: f64,
    /// How far it is, for a way that something moves along. It keeps its speed when it turns around
    /// or when the next one goes the same way.
    run: Tween,
}

impl Passage {
    /// One that shows only the new page, where it belongs.
    pub fn still() -> Self {
        let old = Pose { weight: 0.0, ..REST };
        Self { old, new: REST, sheet: None, hold: [0.0; 2], begins: false, turns: false }
    }
}

impl Growth {
    fn soften(mut self, most: f32) -> Self {
        self.round.0 = self.round.0.min(most);
        self
    }

    /// The page on top, the page below and what is between them. `open` runs from 0 to 1.
    fn at(&self, open: f32, size: (f32, f32), rising: bool) -> (Pose, Pose, Sheet) {
        let (from, to) = (self.source, self.target);
        let between = |a: f32, b: f32| mix(a, b, open);
        // It has the shape of the button there, and the page fills it without being squeezed.
        let rect = Rect::new(
            between(from.x, to.x),
            between(from.y, to.y),
            between(from.w, to.w).max(1.0),
            between(from.h, to.h).max(1.0),
        );
        let scale = (rect.w / to.w).max(rect.h / to.h);
        let ((x, y), (tx, ty)) = (rect.center(), to.center());
        let shift = [
            (x - size.0 / 2.0 - (tx - size.0 / 2.0) * scale) / size.0,
            (y - size.1 / 2.0 - (ty - size.1 / 2.0) * scale) / size.1,
        ];
        let top = Pose { scale, shift, weight: phase(open, 0.0, 0.36) };
        let tint = self.tint.alpha(self.tint.0[3] * (1.0 - phase(open, 0.3, 1.0)));
        let sheet = Sheet {
            rect,
            round: mix(self.round.0, self.round.1, phase(open, 0.0, 1.0))
                .min(rect.h.min(rect.w) / 2.0),
            tint: if self.card { self.tint } else { tint },
            dim: self.dim.alpha(self.dim.0[3] * open),
            shadow: if self.card { 1.0 } else { 1.0 - phase(open, 0.7, 1.0) },
            rising,
            weight: phase(open, 0.0, 0.2),
        };
        (top, REST, sheet)
    }
}

impl Way {
    fn seconds(self) -> f64 {
        match self {
            Self::In(_) => 0.5,
            Self::Out(_) => 0.42,
            Self::Right(_) | Self::Left(_) => 0.46,
            Self::Through(_) => 0.3,
            Self::Fade => 0.22,
            Self::Spread(..) => 0.7,
        }
    }

    /// Something moves along it, instead of only fading.
    fn moves(self) -> bool {
        !matches!(self, Self::Through(_) | Self::Fade)
    }

    /// The same way back, if `next` is that. It ends exactly where this one began.
    fn back(self, next: Self) -> Option<Self> {
        match (self, next) {
            (Self::In(growth), Self::Out(_)) => Some(Self::Out(growth)),
            (Self::Out(growth), Self::In(_)) => Some(Self::In(growth)),
            (Self::Right(hold), Self::Left(_)) => Some(Self::Left(hold)),
            (Self::Left(hold), Self::Right(_)) => Some(Self::Right(hold)),
            (Self::Fade, Self::Fade) => Some(Self::Fade),
            _ => None,
        }
    }

    /// `t` is how far something has moved, or how much of the time is over.
    fn passage(self, t: f32, size: (f32, f32)) -> Passage {
        let pose = |scale, x, y, weight| Pose { scale, shift: [x, y], weight };
        let plain =
            |old, new, hold| Passage { old, new, sheet: None, hold, begins: false, turns: false };
        match self {
            Self::In(growth) => {
                let (new, old, sheet) = growth.at(t, size, true);
                Passage {
                    old,
                    new,
                    sheet: Some(sheet),
                    hold: growth.hold,
                    begins: false,
                    turns: false,
                }
            }
            Self::Out(growth) => {
                let (old, new, sheet) = growth.at(1.0 - t, size, false);
                Passage {
                    old,
                    new,
                    sheet: Some(sheet),
                    hold: growth.hold,
                    begins: false,
                    turns: false,
                }
            }
            Self::Right(hold) | Self::Left(hold) => {
                let side = if matches!(self, Self::Right(_)) { 1.0 } else { -1.0 };
                plain(pose(1.0, -side * t, 0.0, 1.0), pose(1.0, side * (1.0 - t), 0.0, 1.0), hold)
            }
            Self::Through(hold) => {
                let (gone, there) = (phase(t, 0.0, 0.42), phase(t, 0.34, 1.0));
                let old = pose(mix(1.0, 0.97, gone), 0.0, -0.02 * gone, 1.0 - gone);
                let new =
                    pose(1.0, 0.0, 0.035 * (1.0 - settle(0.0, 0.0, 1.0, (t - 0.3) / 0.7)), there);
                plain(old, new, hold)
            }
            Self::Fade => {
                let shown = ease_in_out(t);
                plain(pose(1.0, 0.0, 0.0, 1.0 - shown), pose(1.0, 0.0, 0.0, shown), [0.0; 2])
            }
            Self::Spread(source, tint) => {
                // Neither page moves. Only the edge of the new one does, until it is out of sight.
                let out = 0.04 * size.1;
                let to = Rect::new(-out, -out, size.0 + 2.0 * out, size.1 + 2.0 * out);
                let open = phase(t, 0.0, 0.86);
                let between = |a: f32, b: f32| mix(a, b, open);
                let rect = Rect::new(
                    between(source.x, to.x),
                    between(source.y, to.y),
                    between(source.w, to.w).max(1.0),
                    between(source.h, to.h).max(1.0),
                );
                let sheet = Sheet {
                    rect,
                    round: between(0.05, 0.02) * size.1,
                    tint: tint.alpha(1.0 - phase(t, 0.72, 1.0)),
                    dim: Color::BLACK.alpha(0.12 * open),
                    shadow: 1.0,
                    rising: true,
                    weight: 1.0,
                };
                Passage { sheet: Some(sheet), ..plain(REST, REST, [0.0; 2]) }
            }
        }
    }
}

/// How dark it gets behind a card.
pub(crate) const MENU_DIM: f32 = 0.62;

/// Where a screen is. Another place needs a passage.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    depth: u8,
    page: Page,
    /// Place among pages of the same kind.
    order: usize,
    /// The card that lies over it.
    menu: Option<Menu>,
    /// How many folders or games stand side by side, if the player chose that, and how the games are
    /// arranged.
    size: [usize; 3],
    /// The folder that is chosen. Alone it makes no other place, or a menu would go and come again
    /// when a row of it moves the folder.
    folder: usize,
    /// The number of the theme.
    outfit: usize,
}

impl PartialEq for Place {
    fn eq(&self, other: &Self) -> bool {
        let place = |at: &Self| (at.depth, at.page, at.order, at.menu, at.size, at.outfit);
        place(self) == place(other)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Home,
    Folder,
    Settings,
    Search,
    Game,
    Manual,
    Playing,
    Paused,
    Room(std::mem::Discriminant<Panel>),
    Pieces,
    /// The pictures of a game. The place is the one that shows.
    Details,
    /// What a list on the lower screen is about.
    Card,
}

impl Travel {
    /// Sets out for `place`, and says whether that is only the way back of the `last` one, which is
    /// still going.
    fn new(way: Way, from: Place, last: Option<Self>, place: Place, now: f64) -> (Self, bool) {
        let time = way.seconds();
        let back = last.filter(|last| last.from == place).and_then(|last| {
            let way = last.way.back(way)?;
            // What was behind is ahead now.
            let run = last.run.mirrored(now, time);
            let since = now - (1.0 - f64::from(last.at(now))) * time;
            Some(Self { way, from, since, run })
        });
        if let Some(back) = back {
            return (back, true);
        }
        let mut run = Tween::still(0.0);
        match last {
            // Page after page, without a stop at each of them.
            Some(last) if last.way == way && matches!(way, Way::Right(_) | Way::Left(_)) => {
                run = last.run.again(now, time);
            }
            _ => run.go(now, 1.0, time),
        }
        (Self { way, from, since: now, run }, false)
    }

    fn end(&self) -> f64 {
        if self.way.moves() { self.run.end() } else { self.since + self.way.seconds() }
    }

    fn is_on(&self, now: f64) -> bool {
        now < self.end()
    }

    /// How far it is, from 0 to 1.
    fn at(&self, now: f64) -> f32 {
        if self.way.moves() {
            return self.run.at(now);
        }
        ((now - self.since) / self.way.seconds()).clamp(0.0, 1.0) as f32
    }
}

impl App {
    fn place(&self, screen: Screen) -> Place {
        let menu = match self.panel {
            Panel::Menu(menu) => Some(menu),
            _ => None,
        };
        let at = |depth, page, order| Place {
            depth,
            page,
            order,
            menu: None,
            size: [0; 3],
            folder: 0,
            outfit: self.outfit().map_or(0, |outfit| outfit.number),
        };
        if screen == Screen::Upper {
            return match self.view {
                View::Manual { page, .. } => at(1, Page::Manual, page),
                View::Playing => at(0, Page::Playing, 0),
                View::Paused => at(0, Page::Paused, 0),
                _ if self.shows_about() => at(0, Page::Details, self.about.still),
                _ if self.has_card() => at(0, Page::Card, 0),
                _ => at(0, Page::Pieces, 0),
            };
        }
        if self.panel != Panel::Closed && menu.is_none() {
            let order = if let Panel::Manual { page, .. } = self.panel { page } else { 0 };
            let depth = if matches!(self.panel, Panel::Covers | Panel::Name) { 5 } else { 4 };
            let over = u8::from(rooms::is_room(self.panel)) * 10;
            return at(depth + over, Page::Room(std::mem::discriminant(&self.panel)), order);
        }
        let place = match self.lower_page() {
            // Beside the systems only the games change, and they have their own way in.
            View::Tab(Tab::Home | Tab::Collection | Tab::Apps) if self.railed() => {
                at(0, Page::Home, 0)
            }
            View::Tab(Tab::Home) => at(0, Page::Home, 0),
            View::Tab(Tab::Collection) => at(1, Page::Folder, self.filter * 100),
            View::Tab(Tab::Apps) => {
                let kind = match self.filters.get(self.filter) {
                    Some(Filter::Android) => {
                        self.app_kind.and_then(|kind| Kind::ALL.iter().position(|k| *k == kind))
                    }
                    _ => None,
                };
                at(1, Page::Folder, self.filter * 100 + kind.map_or(0, |kind| kind + 1))
            }
            View::Tab(Tab::Settings) => at(1, Page::Settings, self.settings_tab),
            View::Tab(Tab::Search) => at(1, Page::Search, 0),
            View::Inspect => at(2, Page::Game, 0),
            View::Manual { page, .. } => at(3, Page::Manual, page),
            View::Paused => at(2, Page::Paused, 0),
            _ => at(3, Page::Playing, 0),
        };
        let size = match place.page {
            // It only shows the folders, whatever is in them looks like.
            Page::Home if !self.railed() => [self.prefs.folder_rows, 0, 0],
            Page::Home | Page::Folder => {
                [self.prefs.folder_rows, self.prefs.grid, self.arrange() as usize]
            }
            _ => [0; 3],
        };
        Place { menu, size, folder: self.filter, ..place }
    }

    /// Between two sizes or arrangements of the same page.
    fn regrouped(&self, old: Place, new: Place) -> Option<Way> {
        if old.size == new.size || self.regridding(self.clock).is_some() {
            // Everything finds its new place by itself.
            return None;
        }
        if old.folder != new.folder {
            // Another folder, that shows its games in another way. They come in by themselves.
            return None;
        }
        // Beside the systems, which stay, one can't go before the other comes.
        let stays = self.railed() || self.is_wide();
        Some(if stays { Way::Fade } else { Way::Through(self.frame_of_tray()) })
    }

    /// How to get from one place to another, if it takes a passage.
    fn way(&mut self, screen: Screen, old: Place, new: Place) -> Option<Way> {
        if old.outfit != new.outfit {
            let same = (old.page, old.order, old.menu) == (new.page, new.order, new.menu);
            if same {
                return Some(Way::Spread(self.spread_from(screen), self.theme().back));
            } else if self.is_alone() {
                return Some(Way::Fade);
            }
        }
        if old.page == new.page && old.order == new.order {
            return match (old.menu, new.menu) {
                (None, Some(menu)) => Some(Way::In(self.card_growth(menu, true))),
                (Some(menu), None) => Some(Way::Out(self.card_growth(menu, false))),
                (Some(_), Some(_)) => Some(Way::Fade),
                (None, None) => self.regrouped(old, new),
            };
        }
        if (old.page, new.page) == (Page::Details, Page::Details) {
            return Some(Way::Fade);
        }
        if old.page == new.page {
            // From the last folder to the first one is still a step forward.
            let folder = old.page == Page::Folder && old.order / 100 != new.order / 100;
            let forward = if folder { self.forward } else { new.order > old.order };
            let hold = match new.page {
                Page::Folder => self.frame_of_tray(),
                Page::Settings => [layout::settings(self).area.y - 5.0 * layout::lower(self), 0.0],
                _ => [0.0; 2],
            };
            return Some(if forward { Way::Right(hold) } else { Way::Left(hold) });
        }
        if screen == Screen::Upper {
            let still = |page| matches!(page, Page::Playing | Page::Manual | Page::Details);
            let band = 52.0 * layout::upper(self);
            let fades = still(old.page) || still(new.page);
            return Some(if fades { Way::Fade } else { Way::Through([band, 0.0]) });
        }
        match (old.page, new.page) {
            (Page::Playing, _) | (_, Page::Playing) => Some(Way::Fade),
            // In front of a scene there is no page that a folder could cover.
            (Page::Home, Page::Folder) | (Page::Folder, Page::Home) if self.is_alone() => {
                Some(Way::Through(self.frame_of_tray()))
            }
            // A folder opens between the title and the buttons, which both pages share.
            (Page::Home, Page::Folder) => Some(Way::In(self.folder_growth())),
            (Page::Folder, Page::Home) => Some(Way::Out(self.folder_growth())),
            _ if new.depth >= old.depth => {
                let source = self.source;
                self.origins.retain(|(page, _)| *page != new.page);
                self.origins.push((new.page, source));
                Some(Way::In(self.page_growth(source)))
            }
            _ => {
                let at = self.origins.iter().rposition(|(page, _)| *page == old.page);
                let source = at.map_or(self.source, |at| self.origins.remove(at).1);
                Some(Way::Out(self.page_growth(source)))
            }
        }
    }

    /// Where another theme comes from: its card below, and the lower edge above.
    fn spread_from(&self, screen: Screen) -> Rect {
        let (w, h) = self.size(screen);
        let card = self.chosen_rect().filter(|_| screen == Screen::Lower);
        card.unwrap_or_else(|| Rect::new(0.3 * w, h, 0.4 * w, 0.0))
    }

    /// Heights of the title and of the buttons, around the folders.
    fn frame_of_tray(&self) -> [f32; 2] {
        let tray = layout::tray(self);
        let low = self.size(Screen::Lower).1 - tray.y - tray.h;
        if self.is_wide() {
            // The title goes along with the row, because there is nothing else above it. The frame
            // around the choice reaches a little below the row.
            return [0.0, low - 5.0 * layout::lower(self)];
        }
        [tray.y, low]
    }

    fn page_growth(&self, source: Rect) -> Growth {
        let ((w, h), c) = (self.size(Screen::Lower), layout::lower(self));
        Growth {
            source,
            target: Rect::new(0.0, 0.0, w, h),
            round: (source.h.min(source.w) / 2.0, 0.0),
            tint: self.theme().panel,
            dim: VEIL.alpha(0.3),
            card: false,
            hold: [0.0; 2],
        }
        .soften(26.0 * c)
    }

    fn folder_growth(&self) -> Growth {
        let c = layout::lower(self);
        let source = home::folder_rect(self, self.filter);
        let color = self.folder_color(self.filter);
        Growth {
            source,
            target: layout::tray(self),
            round: (20.0 * c, 8.0 * c),
            tint: color.mix(self.theme().panel, 0.7),
            dim: VEIL.alpha(0.0),
            card: false,
            hold: self.frame_of_tray(),
        }
    }

    fn card_growth(&mut self, menu: Menu, opens: bool) -> Growth {
        let c = layout::lower(self);
        if opens {
            self.last_card = (layout::card(self, menu), self.source);
        }
        let (target, source) = self.last_card;
        Growth {
            source,
            target,
            round: (source.h.min(source.w) / 2.0, 20.0 * c),
            tint: self.theme().panel,
            dim: VEIL.alpha(MENU_DIM),
            card: true,
            hold: [0.0; 2],
        }
    }

    /// Remembers what a button is about to use, because the next page grows out of it.
    pub(crate) fn press_from(&mut self, button: Button) {
        let actions = self.actions();
        let browsing =
            matches!(self.lower_page(), View::Tab(Tab::Home | Tab::Collection | Tab::Apps));
        let key = actions.iter().position(|(key, _)| *key == button);
        let rect = match (self.panel, button) {
            (Panel::Closed, _) if browsing && key.is_some() => {
                key.map(|key| layout::action(self, key))
            }
            (_, Button::A) => self.chosen_rect(),
            _ => None,
        };
        // Everything else comes from the edge where the other buttons are.
        let ((w, h), c) = (self.size(Screen::Lower), layout::lower(self));
        let edge = Rect::new(w / 2.0 - 60.0 * c, h - 50.0 * c, 120.0 * c, 40.0 * c);
        self.source = rect.unwrap_or(edge);
    }

    /// Where the frame around the choice is on the lower screen.
    fn chosen_rect(&self) -> Option<Rect> {
        let scroll = self.page_scroll.target();
        match self.panel {
            Panel::Menu(menu) => Some(layout::menu(self, menu).rect(self.panel_row, scroll)),
            panel if rooms::is_room(panel) => {
                let spots = rooms::spots(self);
                spots.into_iter().find(|(_, spot)| *spot == self.spot).map(|(rect, _)| rect)
            }
            Panel::Closed => match (self.dock, self.lower_page()) {
                (Some(place), _) => Some(layout::dock(self, place)),
                (_, View::Tab(Tab::Home)) => Some(home::folder_rect(self, self.filter)),
                (_, View::Tab(Tab::Collection)) => {
                    Some(layout::grid(self).rect(self.selected, self.scroll.target()))
                }
                (_, View::Tab(Tab::Settings)) => {
                    Some(layout::settings(self).rect(self.row_selected, scroll))
                }
                (_, View::Inspect) => Some(layout::tool(self, self.tool_selected)),
                _ => None,
            },
            _ => None,
        }
    }

    /// Finds out whether a screen shows another page than in its last frame.
    pub(crate) fn pass(&mut self, screen: Screen, painter: &mut Painter, now: f64) {
        let index = screen as usize;
        let place = self.place(screen);
        let before = self.places[index].replace(place);
        // On one screen the halves move in front of one scene instead. Only what trades places in the
        // row, or lies over it, has its own way there.
        let alone = self.is_alone();
        let passes = |old: &Place| {
            let row = |place: &Place| matches!(place.page, Page::Home | Page::Folder);
            let dressed = old.outfit != place.outfit;
            !alone || dressed || screen == Screen::Lower && row(old) && row(&place)
        };
        let changed = before.filter(|old| *old != place);
        if changed.is_some_and(|old| !passes(&old)) {
            // What was still on its way there is over.
            self.passages[index] = None;
            if let Some(menu) = place.menu {
                // It has to know where to go back to.
                self.card_growth(menu, true);
            }
        }
        let way = changed.filter(|old| passes(old)).and_then(|old| self.way(screen, old, place));
        let mut turns = false;
        let begins = way.is_some() && !self.prefs.reduced_motion;
        if let (Some(way), Some(from), true) = (way, before, begins) {
            let last = self.passages[index];
            let travel = Travel::new(way, from, last.filter(|last| last.is_on(now)), place, now);
            turns = travel.1;
            self.passages[index] = Some(travel.0);
            self.animate_screen(screen, now, travel.0.end() - now + 0.03);
        }
        painter.passage = self.passages[index].filter(|travel| travel.is_on(now)).map(|travel| {
            let passage = travel.way.passage(travel.at(now), painter.size);
            Passage { begins: begins && !turns, turns, ..passage }
        });
        if painter.passage.is_none() {
            self.passages[index] = None;
        }
    }

    /// Where the frame around the chosen row is, in rows. It glides there.
    pub(crate) fn pointer(&mut self, row: usize, now: f64) -> f32 {
        let place = self.places[Screen::Lower as usize];
        let row = row as f32;
        if self.pointer.0 != place {
            self.pointer = (place, Tween::still(row));
        } else if self.pointer.1.target().to_bits() != row.to_bits() {
            let time = self.seconds(0.2);
            self.pointer.1.go(now, row, time);
            self.animate_screen(Screen::Lower, now, 0.22);
        }
        self.pointer.1.at(now)
    }

    /// The frame in the row of buttons: its place, in buttons, and how much of it shows.
    pub(crate) fn ring(&mut self, now: f64) -> Option<(f32, f32)> {
        let time = self.seconds(0.18);
        let (place, shown) = &mut self.ring;
        match self.dock {
            Some(index) if shown.target() < 1.0 => {
                *place = Tween::still(index as f32);
                shown.go(now, 1.0, time);
            }
            Some(index) if (place.target() - index as f32).abs() > 0.1 => {
                place.go(now, index as f32, time);
            }
            None if shown.target() > 0.0 => shown.go(now, 0.0, time),
            _ => {}
        }
        let (place, shown) = self.ring;
        let until = place.end().max(shown.end());
        if until > now {
            self.animate_screen(Screen::Lower, now, until - now);
        }
        let alpha = shown.at(now);
        (alpha > 0.01).then(|| (place.at(now), alpha))
    }

    /// The color that the wallpaper takes from the chosen folder. It flows from one to the next.
    pub(crate) fn shade(&mut self, now: f64) -> Color {
        let wanted = self.folder_color(self.filter);
        let time = self.seconds(0.9);
        for (tween, to) in self.shade.iter_mut().zip(wanted.0) {
            if tween.target() != to {
                tween.go(now, to, time);
                self.active_until = self.active_until.map(|until| until.max(now + time));
            }
        }
        let [r, g, b] = self.shade.map(|tween| tween.at(now));
        Color([r, g, b, 1.0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (f32, f32) = (1240.0, 1080.0);

    fn growth(card: bool) -> Growth {
        Growth {
            source: Rect::new(1000.0, 20.0, 180.0, 90.0),
            target: Rect::new(60.0, 90.0, 1100.0, 900.0),
            round: (40.0, 20.0),
            tint: Color::WHITE,
            dim: Color::BLACK.alpha(0.6),
            card,
            hold: [0.0; 2],
        }
    }

    #[test]
    fn a_passage_starts_with_the_old_page_and_ends_with_the_new_one() {
        for way in [Way::Right([0.0; 2]), Way::Left([0.0; 2]), Way::Through([0.0; 2]), Way::Fade] {
            let (first, last) = (way.passage(0.0, SIZE), way.passage(1.0, SIZE));
            assert_eq!(first.old, REST, "{way:?}");
            assert!(first.new.weight == 0.0 || first.new.shift[0].abs() == 1.0, "{way:?}");
            assert!((last.new.shift[0].abs() + last.new.shift[1].abs()) < 0.001, "{way:?}");
            assert_eq!((last.new.scale, last.new.weight), (1.0, 1.0), "{way:?}");
            assert!(last.old.weight == 0.0 || last.old.shift[0].abs() > 0.999, "{way:?}");
        }
    }

    #[test]
    fn a_menu_that_closes_halfway_turns_around_without_a_jump() {
        let at = |order| Place {
            outfit: 0,
            depth: 0,
            page: Page::Home,
            order,
            menu: None,
            size: [0; 3],
            folder: 0,
        };
        let (home, menu) = (at(0), at(1));
        let (there, _) = Travel::new(Way::In(growth(true)), home, None, menu, 5.0);
        for turn in 0..50 {
            let now = 5.0 + f64::from(turn) / 120.0;
            let (back, turns) = Travel::new(Way::Out(growth(false)), menu, Some(there), home, now);
            assert!(turns);
            let open = |travel: &Travel, now| match travel.way {
                Way::Out(_) => 1.0 - travel.at(now),
                _ => travel.at(now),
            };
            assert!((open(&there, now) - open(&back, now)).abs() < 0.001);
            let moment = 1.0 / 1200.0;
            let before = open(&there, now) - open(&there, now - moment);
            let after = open(&back, now + moment) - open(&back, now);
            assert!(turn == 0 || (before - after).abs() < 0.0025, "{turn}: {before} {after}");
            assert!(open(&back, now + 0.5).abs() < 0.001 && !back.is_on(now + 0.5));
        }
        // The same button again and again never leads back.
        let next = Travel::new(Way::Right([0.0; 2]), home, None, menu, 5.0).0;
        let (on, turns) = Travel::new(Way::Right([0.0; 2]), menu, Some(next), at(2), 5.1);
        assert!(!turns && on.at(5.1) == 0.0 && on.at(5.11) > 0.02, "it keeps its speed");
    }

    #[test]
    fn neighbors_leave_no_gap_and_never_show_through_each_other() {
        for step in 0..=60 {
            let t = step as f32 / 60.0;
            let side = Way::Right([0.0; 2]).passage(t, SIZE);
            assert!((side.new.shift[0] - side.old.shift[0] - 1.0).abs() < 0.001);
            let through = Way::Through([0.0; 2]).passage(t, SIZE);
            assert!(through.old.weight * through.new.weight < 0.03, "two pages at once");
        }
    }

    #[test]
    fn a_page_grows_out_of_its_button_and_shrinks_back() {
        for card in [false, true] {
            let growth = growth(card);
            let near = |a: Rect, b: Rect| {
                (a.x - b.x).abs() + (a.y - b.y).abs() + (a.w - b.w).abs() + (a.h - b.h).abs() < 0.1
            };
            let sheet = |way: Way, t| way.passage(t, SIZE).sheet.expect("a sheet");
            let (first, last) = (sheet(Way::In(growth), 0.0), sheet(Way::In(growth), 1.0));
            assert!(near(first.rect, growth.source) && near(last.rect, growth.target));
            assert!(first.weight == 0.0 && last.weight == 1.0, "nothing pops up or away");
            assert!(near(sheet(Way::Out(growth), 0.0).rect, growth.target));
            let end = sheet(Way::Out(growth), 1.0);
            assert!(near(end.rect, growth.source) && end.weight < 0.01);
            // In place, the page is exactly what the next frame draws.
            let new = Way::In(growth).passage(1.0, SIZE).new;
            assert!((new.scale - 1.0).abs() < 0.001 && new.weight == 1.0);
            assert!(new.shift[0].abs() + new.shift[1].abs() < 0.001);
            let mut before = 0.0;
            for step in 0..=60 {
                let wide = sheet(Way::In(growth), step as f32 / 60.0).rect.w;
                assert!(wide >= before, "it never goes back");
                before = wide;
            }
        }
    }
}

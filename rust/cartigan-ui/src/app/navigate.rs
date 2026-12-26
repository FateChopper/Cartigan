//! The chosen game or page, scrolling, and the bar at the bottom.

use super::{Any, App, Dock, Effect, Filter, Menu, Naming, Panel, Tab, View};
use crate::audio::Sound;
use crate::kinds::Kind;
use crate::layout;
use crate::prefs::Arrange;
use crate::rooms::Spot;
use crate::spin::Spin;
use crate::stage::{self, Piece};
use crate::tray::Tray;
use crate::tween::Tween;

impl App {
    /// Lets a sheet come in.
    pub(super) fn unfold(&mut self, now: f64) {
        self.sheet = Tween::still(1.0);
        let time = self.seconds(0.22);
        self.sheet.go(now, 0.0, time);
        self.animate(now, 0.24);
    }

    pub(crate) fn sheet_shift(&self, now: f64) -> f32 {
        self.sheet.at(now)
    }

    /// Lets the frame around the choice travel from where it is.
    pub(super) fn glide(&mut self, from: usize, now: f64) {
        self.glide_from = from;
        self.glide = Tween::still(0.0);
        let time = self.seconds(0.2);
        self.glide.go(now, 1.0, time);
        self.lift = Tween::still(0.0);
        let time = self.seconds(0.26);
        self.lift.go(now, 1.0, time);
        self.animate(now, 0.28);
    }

    /// Moves the belt on by one piece if a piece of the same kind follows. Holding a direction keeps
    /// it running evenly.
    fn roll(&mut self, now: f64) {
        let alike = match (self.before, self.piece) {
            (Some(Piece::Game(_)), Piece::Game(_)) => {
                self.other_slot = !self.other_slot;
                true
            }
            (Some(Piece::Folder(_)), Piece::Folder(_)) => true,
            _ => false,
        };
        if !alike || now >= self.belt.end() {
            self.belt = Tween::still(0.0);
        }
        if alike {
            let next = self.belt.target() + if self.forward { 1.0 } else { -1.0 };
            let time = self.seconds(0.44);
            self.belt.go(now, next, time);
        }
    }

    /// Puts what the pages are about on the upper screen.
    pub(crate) fn show(&mut self, now: f64) {
        let folder = matches!(self.view, View::Tab(Tab::Home | Tab::Apps | Tab::Settings));
        let game = match self.view {
            View::Paused | View::Playing => self.session_game(),
            _ => self.shown.get(self.selected).copied(),
        };
        let piece = match game {
            _ if matches!(self.panel, Panel::Passport | Panel::Stamps) => Piece::Avatar,
            _ if self.panel == Panel::Name && self.naming == Naming::Nickname => Piece::Avatar,
            _ if self.panel == Panel::Music => Piece::Record(self.track()),
            _ if self.panel == Panel::FolderMusic => {
                Piece::Record(self.music.trial.unwrap_or_else(|| self.track()))
            }
            _ if self.panel == Panel::Menu(Menu::Folders) => {
                Piece::Folder(self.panel_row.min(self.filters.len() - 1))
            }
            _ if self.panel == Panel::Tray => self.tray_game().map_or(Piece::Nothing, Piece::Game),
            _ if self.panel == Panel::Activity && self.logged_game().is_some() => {
                self.logged_game().map_or(Piece::Nothing, Piece::Game)
            }
            Some(game) if !folder => Piece::Game(game),
            _ if self.needs_setup() => Piece::Nothing,
            _ => Piece::Folder(self.filter),
        };
        if piece == self.piece {
            self.spin.settle(now);
        } else {
            // Whatever comes starts its turn from the front.
            let left = stage::stance(self, now);
            self.spin = Spin::new(now, left);
            self.before = Some(std::mem::replace(&mut self.piece, piece));
            self.roll(now);
            self.changed = if self.prefs.reduced_motion { f64::MIN } else { now };
        }
        // The avatar and the record wait until the one before them is on its way.
        let late = matches!(self.piece, Piece::Avatar | Piece::Record(_));
        self.animate(now, if late { 0.65 } else { 0.46 });
    }

    /// Brings what is chosen on every page into sight again, after the pages changed their shape.
    pub(crate) fn follow_pages(&mut self, now: f64) {
        self.follow_folder(now, true);
        self.follow_selection(now, true);
        self.follow_apps(now);
    }

    pub(super) fn follow_selection(&mut self, now: f64, jump: bool) {
        if matches!(self.arrange(), Arrange::Shelf | Arrange::Physical) {
            let time = if jump { 0.0 } else { self.seconds(0.26) };
            return self.scroll.go(now, self.selected as f32, time);
        }
        let (grid, span) = (layout::grid(self), self.span());
        let row = ((self.selected - span.start.min(self.selected)) / grid.columns) as f32;
        let last = (grid.rows(span.len()) as f32 - grid.visible).max(0.0);
        let scroll = self.scroll.target().clamp((row + 1.0 - grid.visible).max(0.0), row).min(last);
        let time = if jump { 0.0 } else { self.seconds(0.2) };
        self.scroll.go(now, scroll, time);
    }

    pub(crate) fn select(&mut self, index: usize, now: f64) {
        if index >= self.shown.len() || index == self.selected {
            self.sound(Sound::Edge);
            return;
        }
        self.glide(self.selected, now);
        self.forward = index > self.selected;
        let before = self.span();
        self.selected = index;
        // Another category is another list.
        self.follow_selection(now, self.span() != before);
        self.show(now);
        self.sound(Sound::Move);
    }

    pub(crate) fn toggle_favorite(&mut self, now: f64) {
        let Some(id) = self.game().map(|game| game.id.clone()) else { return };
        let name = self.game_name().to_owned();
        if self.prefs.favorites.remove(&id) {
            self.say(format!("Removed {name} from Favorites"), now);
        } else {
            self.prefs.favorites.insert(id.clone());
            self.stamps.due = true;
            self.say(format!("Added {name} to Favorites"), now);
        }
        let loved = self.prefs.favorites.contains(&id);
        self.sound(if loved { Sound::Favorite } else { Sound::Toggle });
        self.save();
        let (place, filter) = (self.selected, self.filters[self.filter].clone());
        self.rebuild_filters();
        // A game in the player's hand stays there. The page behind it changes when it goes back.
        if self.view != View::Inspect && matches!(filter, Filter::Favorites) {
            self.apply_filter(Some(&id), now);
            if self.game().is_none_or(|game| game.id != id) {
                // It left this page, so its neighbor takes its place.
                self.selected = place.min(self.shown.len().saturating_sub(1));
                self.follow_selection(now, true);
                self.show(now);
            }
        }
        if self.shown.is_empty() && self.view == View::Tab(Tab::Collection) {
            self.close_folder(now);
        }
    }

    /// Jumps between favorites. Without any in this view, moves by a screenful.
    pub(super) fn jump(&mut self, forward: bool, now: f64) {
        let favorite = |i: &usize| self.prefs.favorites.contains(&self.games[self.shown[*i]].id);
        let any = (0..self.shown.len()).any(|i| favorite(&i));
        let target = if any {
            if forward {
                (self.selected + 1..self.shown.len()).find(favorite)
            } else {
                (0..self.selected).rev().find(favorite)
            }
        } else {
            let grid = layout::grid(self);
            let page = grid.columns * (grid.visible as usize).max(1);
            Some(if forward {
                (self.selected + page).min(self.shown.len().saturating_sub(1))
            } else {
                self.selected.saturating_sub(page)
            })
        };
        self.select(target.unwrap_or(self.selected), now);
    }

    pub(super) fn open_tab(&mut self, tab: Tab, now: f64) {
        self.view = View::Tab(tab);
        self.dock = None;
        self.page_scroll = Tween::still(0.0);
        self.row_selected = 0;
        self.follow_page(now);
        if tab == Tab::Search {
            self.begin_typing();
        }
        self.sound(Sound::Open);
        self.show(now);
        self.unfold(now);
    }

    /// Leaves the settings or the search for the page before it.
    pub(super) fn leave(&mut self, now: f64) {
        if !self.inside && self.filters[self.filter] == Filter::Search {
            self.query.clear();
            self.rebuild_filters();
            self.apply_filter(None, now);
            self.follow_folder(now, true);
        }
        self.view = self.page();
        self.dock = None;
        self.sound(Sound::Back);
        self.show(now);
    }

    /// The buttons at the bottom of the page that is showing.
    pub(crate) fn dock_items(&self) -> Vec<Dock> {
        // While a game goes in, the page that it came from stays.
        match self.lower_page() {
            View::Tab(Tab::Home | Tab::Collection | Tab::Apps) => self.bubbles(),
            _ => Vec::new(),
        }
    }

    /// Whether the open page has something to open or start.
    pub(crate) fn something_chosen(&self) -> bool {
        match self.lower_page() {
            View::Tab(Tab::Home) => true,
            View::Tab(Tab::Collection) => !self.shown.is_empty(),
            View::Tab(Tab::Apps) => !self.apps_shown().is_empty(),
            _ => false,
        }
    }

    fn choose_kind(&mut self, kind: Option<Kind>, now: f64) {
        if kind == self.app_kind {
            return self.sound(Sound::Edge);
        }
        self.app_kind = kind;
        self.app_selected = 0;
        self.app_scroll = Tween::still(0.0);
        self.glide(0, now);
        self.swap(now);
        self.sound(Sound::Slide);
    }

    /// The next kind of apps, or the one before.
    pub(super) fn next_kind(&mut self, forward: bool, now: f64) {
        let kinds: Vec<_> = self
            .kinds_shown()
            .into_iter()
            .filter_map(|item| if let Dock::Kind(kind) = item { Some(kind) } else { None })
            .collect();
        let Some(own) = kinds.iter().position(|kind| *kind == self.app_kind) else {
            return self.sound(Sound::Edge);
        };
        let step = if forward { 1 } else { kinds.len() - 1 };
        self.choose_kind(kinds[(own + step) % kinds.len()], now);
    }

    pub(crate) fn use_dock(&mut self, item: Dock, now: f64) {
        if !matches!(item, Dock::Kind(_)) && self.bounce(layout::Action::Dock(item), now) {
            return;
        }
        match item {
            Dock::Quick => self.open_menu(Menu::Quick, now),
            Dock::Keyboard => self.open_tab(Tab::Search, now),
            Dock::Profile => {
                self.maker = 0;
                self.closeup = Tween::still(0.0);
                self.open_room(Panel::Passport, Spot::Nickname, now);
            }
            Dock::Music => self.open_room(Panel::Music, Spot::Power, now),
            Dock::Browser if !self.is_alone() => self.open_surf(now),
            Dock::Browser => self.open_any(Any::Browser),
            Dock::Trophies => self.open_cabinet(now),
            Dock::Steam => self.open_steam(now),
            Dock::Settings => self.open_tab(Tab::Settings, now),
            Dock::Activity => self.open_diary(now),
            Dock::Stamps => self.open_stamps(now),
            Dock::Power => self.open_menu(Menu::Power, now),
            Dock::Widgets => self.open_widgets(now),
            Dock::Notices => self.open_notices(now),
            Dock::Tray => self.open_tray(now),
            Dock::Pull => {
                self.tray = Tray::default();
                self.pull(now);
            }
            Dock::Kind(kind) => {
                let forward = Kind::ALL.iter().position(|k| Some(*k) == kind)
                    > Kind::ALL.iter().position(|k| Some(*k) == self.app_kind);
                self.forward = forward;
                self.choose_kind(kind, now);
            }
        }
    }

    fn open_any(&mut self, any: Any) {
        self.effects.push(Effect::OpenAny(any));
        self.sound(Sound::Select);
    }

    pub(crate) fn inspect(&mut self, now: f64) {
        if self.game().is_none() {
            return self.sound(Sound::Edge);
        }
        self.view = View::Inspect;
        self.dock = None;
        self.tool_selected = 0;
        self.sound(Sound::Open);
        self.show(now);
    }

    /// Keeps the selected app or setting on screen.
    pub(super) fn follow_page(&mut self, now: f64) {
        match self.view {
            View::Tab(Tab::Apps) => self.follow_apps(now),
            View::Tab(Tab::Settings) => {
                let page = layout::settings(self);
                let row = self.row_selected as f32;
                let low = (row + 1.0 - page.visible).max(0.0);
                let scroll = self.page_scroll.target().clamp(low, row.max(low));
                let time = self.seconds(0.18);
                self.page_scroll.go(now, scroll, time);
                self.animate(now, 0.2);
            }
            _ => {}
        }
    }

    pub(super) fn follow_apps(&mut self, now: f64) {
        let page = layout::apps(self);
        let row = (self.app_selected / page.columns) as f32;
        let low = (row + 1.0 - page.visible).max(0.0);
        let limit = page.limit(self.apps_shown().len());
        let scroll = self.app_scroll.target().clamp(low, row.max(low)).min(limit);
        let time = self.seconds(0.18);
        self.app_scroll.go(now, scroll, time);
        self.animate(now, 0.2);
    }

    pub(crate) fn search(&mut self, now: f64) {
        self.rebuild_filters();
        let index = self.filters.iter().position(|f| *f == Filter::Search).unwrap_or(0);
        self.filter = index;
        self.apply_filter(None, now);
    }
}

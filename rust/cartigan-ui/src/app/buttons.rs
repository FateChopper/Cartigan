//! What each button does on each page.

use super::{
    App, Button, Effect, Filter, LibraryState, Menu, Panel, PlayTool, SETTINGS, Screen, Tab, Tool,
    View,
};
use crate::audio::Sound;
use crate::ayn::Grip;
use crate::layout::{self, Action, Page};
use crate::media::FINISHES;
use crate::mixer::Fader;
use crate::prefs::{Arrange, Face, SIZES};
use crate::rooms::Spot;
use crate::tween::Tween;

/// How long A must be held to eject a paused game.
pub(super) const HOLD: f64 = 0.65;

/// Two presses of a direction that are closer than this come from holding it down.
const AGAIN: f64 = 0.12;

impl App {
    /// Moves within a list of `count` items in rows of `columns`. `None` means it left the list.
    pub(super) fn step(
        selected: usize,
        count: usize,
        columns: usize,
        button: Button,
    ) -> Option<usize> {
        let next = match button {
            Button::Left => selected.checked_sub(1)?,
            Button::Right => selected + 1,
            Button::Up => selected.checked_sub(columns)?,
            // From a full row above a short last row, Down still reaches the last item.
            Button::Down if selected / columns < count.saturating_sub(1) / columns => {
                (selected + columns).min(count - 1)
            }
            _ => return None,
        };
        (next < count).then_some(next)
    }

    /// The same on a page of cells. Left and right stop at the edge of a page beside the systems,
    /// and a page that goes on to the side is walked column by column.
    fn step_on(page: &Page, selected: usize, count: usize, button: Button) -> Option<usize> {
        if page.has_leaves() {
            return Self::step_on_leaf(page, selected, count, button);
        }
        let (place, last) = (selected % page.columns, page.columns - 1);
        let button = match (page.across, button) {
            (false, _) => button,
            (true, Button::Left) => Button::Up,
            (true, Button::Right) => Button::Down,
            (true, Button::Up) if place > 0 => Button::Left,
            (true, Button::Down) if place < last => Button::Right,
            _ => return None,
        };
        if !page.across && button == Button::Left && place == 0 {
            return None;
        }
        Self::step(selected, count, page.columns, button)
    }

    /// Every button goes the way it points: left and right stay on their line, also on the next
    /// leaf, and up and down stay on their leaf.
    fn step_on_leaf(page: &Page, at: usize, count: usize, button: Button) -> Option<usize> {
        let (wide, leaf, last) = (page.columns, page.step(), count.checked_sub(1)?);
        let (start, line, place) = (at - at % leaf, at % leaf / wide, at % wide);
        // The last leaf can have fewer lines, and its last line fewer cells.
        let next = match button {
            Button::Left if place > 0 => at - 1,
            Button::Left => start.checked_sub(leaf)? + line * wide + wide - 1,
            Button::Right if place + 1 < wide => at + 1,
            Button::Right => {
                let first = Some(start + leaf).filter(|to| *to <= last)?;
                first + line.min((last - first) / wide) * wide
            }
            Button::Up if line > 0 => at - wide,
            Button::Down if line + 1 < page.lines && at / wide < last / wide => {
                (at + wide).min(last)
            }
            _ => return None,
        };
        Some(next).filter(|to| *to <= last)
    }

    pub fn button(&mut self, button: Button, now: f64) {
        if self.picker_locked() {
            return;
        }
        if self.in_guestbook() {
            self.release_guest_press(now);
        }
        self.touch_state();
        self.finish_bounce(now);
        // A held direction comes again every 85 ms, faster than a thumb.
        self.repeats = self.turned.0 == Some(button) && now - self.turned.1 < AGAIN;
        let way = matches!(button, Button::Up | Button::Down | Button::Left | Button::Right);
        self.turned = (way.then_some(button), now);
        if self.eject.is_some() {
            return;
        }
        if self.problem.is_some() {
            return self.problem_button(button, now);
        }
        if self.skip_entry(now) || self.hold_opening(button == Button::B, now) {
            return;
        }
        self.press_from(button);
        if button == Button::A {
            self.pressed = now;
            self.animate_screen(Screen::Lower, now, 0.22);
        }
        // The first press only wakes a dark screen.
        if self.wake(now) {
            return;
        }
        if self.upper_focus && self.upper_button(button, now) {
            return;
        }
        self.look_along(button, now);
        if self.strip_open() {
            return self.strip_button(button, now);
        }
        if button == Button::L3 && self.show_more(now) {
            return;
        }
        self.forget_quick();
        if self.panel != Panel::Closed {
            return self.panel_button(button, now);
        }
        // Elsewhere R3 keeps its own job, such as accents while typing.
        if button == Button::R3 && (self.upper_focus || self.can_focus_upper()) {
            return self.focus_upper(now);
        }
        use Button::{A, B, Down, L1, L2, Left, R1, R2, Right, Select, Start, Up, X, Y};
        if let Some(place) = self.dock {
            return self.dock_button(place, button, now);
        }
        match self.view {
            View::Ritual { .. } => match button {
                B => {
                    self.cancel_ritual(now);
                    self.sound(Sound::Back);
                }
                _ => self.finish_ritual(now),
            },
            View::Playing | View::Paused => {
                let tools = self.play_tools();
                match button {
                    Left | Right => {
                        let next = Self::step(self.play_selected, tools.len(), tools.len(), button);
                        self.sound(if next.is_some() { Sound::Move } else { Sound::Edge });
                        self.play_selected = next.unwrap_or(self.play_selected);
                    }
                    // Resuming waits for the release, because holding A ejects.
                    A if tools.get(self.play_selected) == Some(&PlayTool::Resume) => {
                        self.hold = Some(now);
                        self.animate(now, HOLD + 0.05);
                    }
                    A => {
                        if let Some(tool) = tools.get(self.play_selected) {
                            self.use_play_tool(*tool, now);
                        }
                    }
                    X | Y | B if self.view == View::Paused => {
                        match tools.iter().find(|tool| tool.key() == Some(button)) {
                            Some(tool) => self.use_play_tool(*tool, now),
                            None => self.sound(Sound::Edge),
                        }
                    }
                    _ => {}
                }
            }
            View::Manual { .. } => match button {
                Left | L1 => self.turn_page(false, now),
                Right | R1 | A => self.turn_page(true, now),
                Up | Down => self.scroll_page(button == Down, now),
                B => {
                    self.view = View::Inspect;
                    self.art.keep_page(None);
                    self.sound(Sound::Back);
                    self.animate(now, 0.05);
                }
                _ => {}
            },
            View::Inspect => match button {
                A => {
                    if let Some(tool) = self.tools().get(self.tool_selected) {
                        self.use_tool(*tool, now);
                    }
                }
                B => {
                    self.sound(Sound::Back);
                    self.put_back(now);
                }
                X => self.toggle_favorite(now),
                Y => self.use_tool(Tool::Flip, now),
                L1 => self.turn_piece(-0.5, now),
                R1 => self.turn_piece(0.5, now),
                L2 => self.change_finish(FINISHES.len() - 1, now),
                R2 => self.change_finish(1, now),
                Start => self.play(now),
                _ => match Self::step(self.tool_selected, self.tools().len(), 2, button) {
                    Some(next) => {
                        self.tool_selected = next;
                        self.sound(Sound::Move);
                    }
                    None => self.sound(Sound::Edge),
                },
            },
            View::Tab(tab) => match (button, tab) {
                (Start, Tab::Settings) => self.leave(now),
                (Start, Tab::Search) => self.search_button(button, now),
                (Start, _) => self.open_tab(Tab::Settings, now),
                // Held, Select swaps the screens, so a short press waits for the release.
                (Select, _) if !self.is_alone() => {
                    self.select_hold = Some(now);
                    self.animate(now, HOLD + 0.05);
                }
                (Select, _) => self.select_page(now),
                (_, Tab::Home) if self.needs_setup() => self.setup_button(button, now),
                (_, Tab::Home) if self.quick_button(button, now) => {}
                (_, Tab::Home) => match button {
                    A => self.open_folder(now),
                    X => self.open_hub(now),
                    Y => self.open_menu(Menu::Folder, now),
                    L1 | R1 => {
                        let home = layout::home(self);
                        // With one row, or one folder in the middle, a page is a few of them.
                        let sized = self.prefs.folder_rows > 0 && !self.is_wide();
                        let sized = sized && self.prefs.face == Face::Tiles;
                        let leaves = home.has_leaves() && self.scheme().is_some();
                        let least = if sized || leaves { 1 } else { 3 };
                        let step = if leaves { home.step() } else { home.columns };
                        let page = step * (home.visible as usize).max(least);
                        let (place, last) = (self.home_place(), self.home_count() - 1);
                        let to = if button == R1 {
                            (place + page).min(last)
                        } else {
                            place.saturating_sub(page)
                        };
                        self.choose_place(to, now);
                    }
                    L2 | R2 if self.railed() => self.next_kind(button == R2, now),
                    B if self.filter != 0 => self.choose_folder(0, now),
                    Right if self.railed() => self.open_folder(now),
                    Left if self.railed() => self.sound(Sound::Edge),
                    Down if self.is_carousel() => self.open_folder(now),
                    _ => {
                        let page = layout::home(self);
                        let (place, count) = (self.home_place(), self.home_count());
                        match Self::step_on(&page, place, count, button) {
                            Some(next) => self.choose_place(next, now),
                            None => self.leave_list(button),
                        }
                    }
                },
                (_, Tab::Collection) => self.collection_button(button, now),
                (_, Tab::Apps) => match button {
                    A => self.act(Action::App(self.app_selected), now),
                    X => self.open_hub(now),
                    Y if self.chosen_app().is_some() => self.open_menu(Menu::App, now),
                    B => self.close_folder(now),
                    L1 | R1 => self.next_folder(button == R1, now),
                    L2 | R2 => self.next_kind(button == R2, now),
                    _ => {
                        let page = layout::apps(self);
                        let count = self.apps_shown().len();
                        match Self::step_on(&page, self.app_selected, count, button) {
                            Some(next) => {
                                self.glide(self.app_selected, now);
                                self.app_selected = next;
                                self.follow_page(now);
                                self.sound(Sound::Move);
                            }
                            None => self.leave_games(button, now),
                        }
                    }
                },
                (_, Tab::Settings) => {
                    let rows = self.rows();
                    match button {
                        A | Right | Left => {
                            let row = rows[self.row_selected.min(rows.len() - 1)].clone();
                            self.use_row(&row, button, now);
                        }
                        B => self.leave(now),
                        L1 | R1 => {
                            let step = if button == R1 { 1 } else { SETTINGS.len() - 1 };
                            self.act(
                                Action::Group((self.settings_tab + step) % SETTINGS.len()),
                                now,
                            );
                        }
                        _ => match Self::step(self.row_selected, rows.len(), 1, button) {
                            Some(next) => {
                                self.row_selected = next;
                                self.follow_page(now);
                                self.sound(Sound::Move);
                            }
                            None => self.sound(Sound::Edge),
                        },
                    }
                }
                (_, Tab::Search) => self.search_button(button, now),
            },
        }
    }

    /// The left stick opens the page about what is chosen, and closes it again. Among the folders
    /// it opens the search. Returns whether this page has a use for it.
    fn show_more(&mut self, now: f64) -> bool {
        if self.panel == Panel::About {
            self.use_spot(Spot::Back, now);
            return true;
        }
        if self.panel != Panel::Closed {
            return false;
        }
        match self.view {
            View::Tab(Tab::Home) if !self.needs_setup() => self.open_tab(Tab::Search, now),
            View::Tab(Tab::Collection) | View::Inspect | View::Playing | View::Paused => {
                self.open_about(now);
            }
            View::Tab(Tab::Apps) if self.chosen_app().is_some() => self.open_menu(Menu::App, now),
            _ => return false,
        }
        true
    }

    /// Whether a page can show more or fewer at once.
    pub(crate) fn has_sizes(&self) -> bool {
        matches!(self.view, View::Tab(Tab::Home | Tab::Collection | Tab::Apps))
            && !self.needs_setup()
    }

    /// Size in the menu shows more on one page: 1 by 1, 2 by 2, and so on up to 5 by 5, and then
    /// from the start. Returns whether this page has a use for it.
    pub(crate) fn next_size(&mut self, now: f64) -> bool {
        let folders = self.view == View::Tab(Tab::Home) && !self.railed();
        if !matches!(self.view, View::Tab(Tab::Home | Tab::Collection | Tab::Apps))
            || self.needs_setup()
        {
            return false;
        }
        if self.is_wide() || folders && (self.is_carousel() || self.scheme().is_some()) {
            let own = self.scheme().is_some_and(|plan| !plan.turns());
            let row = "These always stand in one row here";
            self.say(if own { "This theme has its own page" } else { row }, now);
            self.sound(Sound::Edge);
            return true;
        }
        let grid = folders || self.holds_apps() || self.arrange() == Arrange::Grid;
        let left = self.leave_grid(now);
        let size = if folders { &mut self.prefs.folder_rows } else { &mut self.prefs.grid };
        // After the one that looks best by itself comes the next one with more.
        let own = match *size {
            0 if folders => 2,
            0 => 3,
            own => own,
        };
        let next = own % SIZES + 1;
        if grid {
            *size = next;
        } else if let Some(key) = self.folder_key() {
            // First back to where games have a size.
            self.prefs.folder_views.insert(key, Arrange::Grid);
            self.rearrange(now);
        }
        if folders {
            self.follow_folder(now, true);
        } else {
            self.follow_selection(now, true);
            self.follow_page(now);
        }
        if grid {
            self.enter_grid(left, now);
        }
        let words = if grid { format!("{next} by {next}") } else { Arrange::Grid.label().into() };
        self.say_for(1.2, words, now);
        self.sound(Sound::Slide);
        self.save();
        true
    }

    /// What a short press of Select does on a page.
    fn select_page(&mut self, now: f64) {
        match self.view {
            View::Tab(Tab::Apps) => self.close_folder(now),
            View::Tab(_) => self.open_apps(now),
            _ => {}
        }
    }

    /// Puts what is above below and the other way round, as the setting in Settings does.
    pub(super) fn swap_screens(&mut self, now: f64) {
        self.prefs.swap_screens = !self.prefs.swap_screens;
        self.save();
        self.sound(Sound::Toggle);
        self.say("Screens swapped. Hold Select to swap them back.", now);
        self.animate(now, 0.05);
    }

    /// Buttons that are down no longer count, for example because another window took over.
    pub fn let_go(&mut self) {
        self.hold = None;
        self.select_hold = None;
        self.stop_erase();
        self.release_volume();
    }

    /// A button came up again. Only a paused game cares, where a short press of A resumes.
    pub fn button_up(&mut self, button: Button, now: f64) {
        if button == Button::X {
            self.stop_erase();
        }
        if button == Button::A && self.hold.take().is_some() {
            if self.view == View::Paused {
                self.resume(now);
            } else if self.view == View::Tab(Tab::Collection)
                && self.game().is_some_and(|game| self.is_parked(&game.id))
            {
                self.play(now);
            }
        }
        if button == Button::Select && self.select_hold.take().is_some() {
            self.select_page(now);
        }
    }

    /// Above the first and below the last one in a list are the bubbles, and further up is the
    /// upper screen.
    pub(crate) fn leave_list(&mut self, button: Button) {
        if matches!(button, Button::Up | Button::Down) {
            self.dock = Some(0);
            self.sound(Sound::Move);
        } else {
            self.sound(Sound::Edge);
        }
    }

    /// The same for the games and apps, which have the systems on their left.
    fn leave_games(&mut self, button: Button, now: f64) {
        if button == Button::Left && self.railed() {
            self.close_folder(now);
        } else {
            self.leave_list(button);
        }
    }

    /// Whether the controller can go to the upper screen: there are two, nothing is being typed, and the piece there turns.
    pub(crate) fn can_focus_upper(&self) -> bool {
        !self.is_alone()
            && self.panel == Panel::Closed
            && self.dock.is_none()
            && !self.is_typing()
            && self.turns()
    }

    /// The controller goes to the upper screen, or comes back from it.
    pub(crate) fn focus_upper(&mut self, now: f64) {
        if self.upper_focus || !self.can_focus_upper() {
            return self.leave_upper(now);
        }
        self.upper_focus = true;
        self.sound(Sound::Move);
        self.animate(now, 0.05);
    }

    fn leave_upper(&mut self, now: f64) {
        if !std::mem::take(&mut self.upper_focus) {
            return self.sound(Sound::Edge);
        }
        self.sound(Sound::Back);
        self.animate(now, 0.05);
    }

    /// On the upper screen the pad turns the piece, A opens the page about it, and B or Down come
    /// back. Any other button comes back and does what it does below. Returns whether it was used.
    fn upper_button(&mut self, button: Button, now: f64) -> bool {
        match button {
            Button::Left | Button::Right => {
                self.turn_piece(if button == Button::Left { -0.5 } else { 0.5 }, now);
                self.sound(Sound::Move);
            }
            Button::Up => self.sound(Sound::Edge),
            Button::A => {
                self.upper_focus = false;
                self.open_about(now);
            }
            Button::B | Button::Down | Button::R3 => self.leave_upper(now),
            _ => {
                self.upper_focus = false;
                self.animate(now, 0.05);
                return false;
            }
        }
        true
    }

    /// Whether the controller is on the upper screen.
    pub fn upper_focused(&self) -> bool {
        self.upper_focus
    }

    /// The first start, before there is anything to show.
    fn setup_button(&mut self, button: Button, now: f64) {
        match button {
            Button::Up if self.setup_selected > 0 => {
                self.setup_selected -= 1;
                self.sound(Sound::Move);
            }
            Button::Down if self.setup_selected + 1 < crate::app::SETUP_CHOICES => {
                self.setup_selected += 1;
                self.sound(Sound::Move);
            }
            Button::A if self.library != LibraryState::Scanning => {
                self.act(Action::Setup(self.setup_selected), now)
            }
            _ => self.sound(Sound::Edge),
        }
    }

    /// Goes on with an empty library. Settings keeps the way to add a ROMs folder.
    fn skip_setup(&mut self, now: f64) {
        self.prefs.skipped_setup = true;
        self.save();
        self.sound(Sound::Select);
        self.say("Add a ROMs folder anytime in Settings, under Games.", now);
    }

    fn next_folder(&mut self, forward: bool, now: f64) {
        let count = self.filters.len();
        let step = if forward { 1 } else { count - 1 };
        self.change_folder((self.filter + step) % count, now);
    }

    fn collection_button(&mut self, button: Button, now: f64) {
        match button {
            // A paused or waiting game resumes on release, because holding A closes it.
            Button::A
                if self.game().is_some_and(|game| self.is_parked(&game.id))
                    && self.panel == Panel::Closed =>
            {
                self.hold = Some(now);
                self.animate(now, HOLD + 0.05);
            }
            Button::A => self.act(Action::Game(self.selected), now),
            Button::B => self.close_folder(now),
            Button::X if self.game().is_some() => self.toggle_favorite(now),
            Button::X => self.open_hub(now),
            Button::Y => self.inspect(now),
            Button::L1 | Button::R1 => self.next_folder(button == Button::R1, now),
            Button::L2 | Button::R2 => self.jump(button == Button::R2, now),
            _ if self.arrange() != Arrange::Grid => self.walk(button, now),
            _ => {
                let page = layout::grid(self);
                match Self::step_on(&page, self.selected, self.shown.len(), button) {
                    Some(next) => self.select(next, now),
                    None => self.leave_games(button, now),
                }
            }
        }
    }

    /// Moves in a folder that isn't shown as a grid.
    pub(super) fn walk(&mut self, button: Button, now: f64) {
        let sideways = matches!(button, Button::Left | Button::Right);
        let forward = matches!(button, Button::Right | Button::Down);
        let step = |by: usize| {
            if forward { Some(self.selected + by) } else { self.selected.checked_sub(by) }
        };
        let span = self.span();
        let next = match (self.arrange(), sideways) {
            (Arrange::Shelf | Arrange::Physical, true) | (Arrange::List, false) => step(1),
            (Arrange::List, true) => step(5).or(Some(0)).map(|to| to.min(span.len().max(1) - 1)),
            (Arrange::Categories, true) if forward => Some(span.end),
            (Arrange::Categories, true) => span.start.checked_sub(1).and_then(|last| {
                let all = self.categories();
                all.iter().find(|(_, range)| range.contains(&last)).map(|(_, range)| range.start)
            }),
            (Arrange::Categories, false) => step(1).filter(|to| span.contains(to)),
            _ => None,
        };
        match next.filter(|to| *to < self.shown.len()) {
            Some(to) if to != self.selected => self.select(to, now),
            _ => self.leave_games(button, now),
        }
    }

    fn search_button(&mut self, button: Button, now: f64) {
        match button {
            Button::B => {
                self.query.clear();
                let folder = self.filters[self.filter].clone();
                self.rebuild_filters();
                if folder == Filter::Search {
                    self.inside = false;
                    self.apply_filter(None, now);
                }
                self.leave(now);
            }
            Button::Start => self.write(layout::DONE, now),
            _ if self.typing_button(button, now) => {}
            _ => self.sound(Sound::Edge),
        }
    }

    /// Types a character from a hardware keyboard into the search field.
    pub fn type_char(&mut self, c: char, now: f64) {
        if self.picker_locked() {
            return;
        }
        self.finish_bounce(now);
        let writing = matches!(self.panel, Panel::Notes { writing: true } | Panel::Name);
        if writing || self.view == View::Tab(Tab::Search) {
            self.wake(now);
            self.act(Action::Key(c), now);
        }
    }

    pub(crate) fn act(&mut self, action: Action, now: f64) {
        match action {
            // Nobody aims at a game while its folder still opens.
            Action::Game(_) | Action::App(_) if now < self.opened + 0.3 => {}
            // Beside the systems a finger goes straight to the games.
            Action::Game(index) if !self.inside => {
                self.open_folder(now);
                if index != self.selected {
                    self.select(index, now);
                }
            }
            Action::Game(index) if index == self.selected => self.play(now),
            Action::Game(index) => self.select(index, now),
            Action::Folder(index) if self.inside => {
                let wanted = self.filters.get(index).cloned();
                self.close_folder(now);
                let place = self.filters.iter().position(|filter| Some(filter) == wanted.as_ref());
                if let Some(place) = place.filter(|place| *place != self.filter) {
                    self.choose_folder(place, now);
                }
            }
            Action::Folder(index) if index == self.filter && !self.is_quick() => {
                self.open_folder(now)
            }
            Action::Folder(index) => self.choose_folder(index, now),
            Action::Dock(item) => self.use_dock(item, now),
            Action::Glass(glass) => self.tap_glass(glass),
            // While a bubble has the buttons, the large key opens that one.
            Action::Primary => match self.left_dock.take() {
                Some(place) if place < self.dock_items().len() => {
                    self.use_dock(self.dock_items()[place], now);
                }
                _ => self.button(Button::A, now),
            },
            Action::Press(button) => self.button(button, now),
            Action::Group(index) => {
                self.settings_tab = index;
                self.row_selected = 0;
                self.page_scroll = Tween::still(0.0);
                self.sound(Sound::Slide);
                self.animate(now, 0.05);
            }
            Action::Menu(row) => {
                let Panel::Menu(menu) = self.panel else { return };
                self.panel_row = row;
                if let Some(row) = self.menu_rows(menu).get(row).cloned() {
                    self.use_row(&row, Button::A, now);
                }
            }
            Action::App(index) => {
                let app = self.apps_shown().get(index).map(|app| self.apps[*app].clone());
                if let Some(app) = app {
                    self.app_selected = index;
                    if !self.inside {
                        self.open_folder(now);
                    }
                    self.effects.push(Effect::OpenApp(app.package.clone()));
                    self.sound(Sound::Game);
                }
            }
            Action::Row(index) => {
                self.row_selected = index;
                if let Some(row) = self.rows().get(index).cloned() {
                    self.use_row(&row, Button::A, now);
                }
            }
            Action::Tool(index) => {
                self.tool_selected = index;
                if let Some(tool) = self.tools().get(index) {
                    self.use_tool(*tool, now);
                }
            }
            Action::Play(tool) => self.use_play_tool(tool, now),
            Action::Card => self.turn_card(now),
            Action::Setup(index) => {
                let effect = match index {
                    0 => Effect::PickRomFolder,
                    1 => Effect::PickEsDeFolder,
                    _ => return self.skip_setup(now),
                };
                self.effects.push(effect);
                self.sound(Sound::Select);
            }
            Action::Bar(index) => self.use_bar(index, now),
            Action::Shelf(row) => self.use_shelf(row, now),
            Action::Key(c) => self.write(c, now),
            Action::Guess(index) => self.take_guess(index, now),
            // A finger on it already did that.
            Action::Strip(Grip::Step(..)) => {}
            Action::Strip(grip) => self.use_grip(grip, now),
            Action::Fader(index, share) => {
                self.set_loudness(Fader::ALL[index], share, now);
                self.save();
            }
            // The finger set it on its way.
            Action::Slide(..) => self.release_slide(now),
            Action::Band(..) => self.save(),
            Action::Spot(spot) => self.use_spot(spot, now),
            Action::Seek(share) => self.seek_share(share, now),
            Action::Page(forward) => self.turn_page(forward, now),
            Action::Back => self.button(Button::B, now),
            Action::Skip => self.finish_ritual(now),
            Action::BackIn => self.quick_tap(now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Touch;
    use crate::geometry::Rect;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    #[test]
    fn buttons_stay_on_their_line_and_on_what_is_there() {
        // Leaves of three lines of four. The last one has a line of four and one of two.
        let area = Rect::new(0.0, 0.0, 400.0, 300.0);
        let cell = (100.0, 100.0);
        let page = Page {
            area,
            pad: 0.0,
            columns: 4,
            cell,
            visible: 1.0,
            across: true,
            lines: 3,
            lean: 0.0,
        };
        let to = |at, button| App::step_on(&page, at, 18, button);
        assert_eq!(
            [0, 3, 7, 11].map(|at| to(at, Button::Right)),
            [Some(1), Some(12), Some(16), Some(16)]
        );
        assert_eq!(
            [12, 16, 1, 0, 8].map(|at| to(at, Button::Left)),
            [Some(3), Some(7), Some(0), None, None]
        );
        assert_eq!([0, 7, 9].map(|at| to(at, Button::Down)), [Some(4), Some(11), None]);
        assert_eq!(
            [13, 15, 16, 17].map(|at| to(at, Button::Down)),
            [Some(17), Some(17), None, None]
        );
        assert_eq!([4, 3, 17, 12].map(|at| to(at, Button::Up)), [Some(0), None, Some(13), None]);
        assert_eq!([15, 17].map(|at| to(at, Button::Right)), [None, None]);
        assert_eq!(App::step_on(&page, 0, 0, Button::Right), None);
        assert_eq!(App::step_on(&page, 0, 1, Button::Down), None);
    }

    /// Enough folders that a page of them is shorter than the whole.
    fn many_folders(prefs: Prefs) -> App {
        let mut app = App::new(prefs, crate::text::Fonts::new(None));
        let systems = [
            "SNES",
            "PS1",
            "3DS",
            "GBA",
            "Switch",
            "NES",
            "NDS",
            "PS2",
            "GC",
            "Wii",
            "N64",
            "GB",
            "GBC",
            "PSP",
            "Genesis",
            "Saturn",
            "Dreamcast",
            "VB",
            "WS",
            "NGP",
            "Atari",
            "Coleco",
        ];
        let games = (0..40)
            .map(|i| cartigan_core::game::Game {
                id: format!("id-{i}"),
                title: format!("Game {i:03}"),
                system: systems[i % systems.len()].into(),
                ..Default::default()
            })
            .collect();
        app.set_games(games, 0.0);
        app
    }

    fn press(app: &mut App, button: Button, now: f64) {
        app.button(button, now);
        app.button_up(button, now);
        app.finish_bounce(now);
    }

    #[test]
    fn pages_of_folders_move_as_before_and_console_leaves_by_the_leaf() {
        use crate::outfit::Outfit;
        use crate::prefs::Face;
        // Old layouts: a page is the columns times at least three of what is in sight.
        for face in [Face::Tiles, Face::Carousel, Face::Together] {
            let mut app = many_folders(Prefs { face, guided: true, ..Prefs::default() });
            let home = crate::layout::home(&app);
            let page = home.columns * (home.visible as usize).max(3);
            let count = app.home_count();
            assert!(page > 1 && page < count, "{face:?}: page {page} of {count}");
            press(&mut app, Button::R1, 1.0);
            assert_eq!(app.home_place(), page, "{face:?}");
            press(&mut app, Button::R1, 2.0);
            assert_eq!(app.home_place(), (2 * page).min(count - 1), "{face:?}");
            press(&mut app, Button::L1, 3.0);
            assert_eq!(app.home_place(), (2 * page).min(count - 1) - page, "{face:?}");
        }
        // Channels: a page is one whole leaf.
        let prefs =
            Prefs { outfit: Outfit::Channel, face: Face::Own, guided: true, ..Prefs::default() };
        let mut app = many_folders(prefs);
        let home = crate::layout::home(&app);
        assert!(home.has_leaves());
        let leaf = home.step();
        let count = app.home_count();
        assert!(leaf < count, "leaf {leaf} of {count}");
        assert_eq!(leaf, 12);
        press(&mut app, Button::R1, 1.0);
        assert_eq!(app.home_place(), leaf);
        press(&mut app, Button::L1, 2.0);
        assert_eq!(app.home_place(), 0);
    }

    fn picker_app() -> App {
        App::new(Prefs::default(), Fonts::new(None))
    }

    #[test]
    fn lower_touch_is_ignored_and_drag_is_cancelled_while_picking() {
        let mut app = picker_app();
        app.touch(Screen::Lower, Touch::Down, 100.0, 100.0, 1.0);
        assert!(app.drag.is_some());
        app.show_picker(true, 1.1);
        app.touch(Screen::Lower, Touch::Move, 100.0, 300.0, 1.2);
        assert!(app.drag.is_none());

        for phase in [Touch::Down, Touch::Move, Touch::Up, Touch::Cancel] {
            app.last_input = 0.0;
            app.touch(Screen::Lower, phase, 100.0, 100.0, 1.3);
            assert!(app.drag.is_none());
            assert_eq!(app.last_input, 0.0);
        }
        app.show_picker(false, 2.0);
        app.touch(Screen::Lower, Touch::Down, 100.0, 100.0, 2.1);
        assert!(app.drag.is_some());
        let view = app.view;
        app.show_picker(true, 3.0);
        app.touch(Screen::Lower, Touch::Up, 100.0, 100.0, 3.1);
        assert!(app.drag.is_none());
        assert_eq!(app.view, view);
    }

    #[test]
    fn upper_touch_still_reaches_cartigan_while_picking() {
        let mut app = picker_app();
        app.show_picker(true, 1.0);
        app.touch(Screen::Upper, Touch::Down, 100.0, 100.0, 1.1);
        assert!(app.drag.is_some());
    }

    #[test]
    fn a_single_screen_is_not_locked_by_the_picker() {
        let mut app = picker_app();
        app.stand_alone(Some((1920.0, 1080.0)));
        app.show_picker(true, 1.0);
        app.touch(Screen::Lower, Touch::Down, 100.0, 100.0, 1.1);
        assert!(app.drag.is_some());
    }

    #[test]
    fn button_presses_are_ignored_but_releases_clear_held_buttons_while_picking() {
        let mut app = picker_app();
        app.button(Button::Select, 1.0);
        assert!(app.select_hold.is_some());
        app.show_picker(true, 1.1);
        app.button(Button::Start, 1.2);
        assert_eq!(app.view, View::Tab(Tab::Home));
        app.button_up(Button::Select, 1.3);
        assert!(app.select_hold.is_none());
        app.button(Button::Select, 1.4);
        assert!(app.select_hold.is_none());
    }

    #[test]
    fn stick_and_typing_are_ignored_while_picking() {
        let mut app = picker_app();
        app.view = View::Tab(Tab::Search);
        app.show_picker(true, 1.0);
        let before = format!("{:?}", app.life);
        app.stick(1.0, 0.0, 1.1);
        app.stick(0.0, 0.0, 1.2);
        assert_eq!(format!("{:?}", app.life), before);
        app.type_char('a', 1.3);
        assert_eq!(app.query, "");
    }

    #[test]
    fn input_works_normally_when_no_picker_is_open() {
        let mut app = picker_app();
        app.touch(Screen::Lower, Touch::Down, 100.0, 100.0, 1.0);
        assert!(app.drag.is_some());
        app.touch(Screen::Lower, Touch::Cancel, 100.0, 100.0, 1.1);
        let before = format!("{:?}", app.life);
        app.stick(1.0, 0.0, 1.2);
        assert_ne!(format!("{:?}", app.life), before);
        app.button(Button::Start, 1.3);
        assert_eq!(app.view, View::Tab(Tab::Settings));
        app.view = View::Tab(Tab::Search);
        app.type_char('a', 1.4);
        assert_eq!(app.query, "a");
    }

    #[test]
    fn canceling_the_picker_clears_the_lock_before_the_fade_ends() {
        let mut app = picker_app();
        app.prefs.reduced_motion = false;
        app.show_picker(true, 1.0);
        assert!(app.picker_open);
        app.show_picker(false, 1.1);
        assert!(!app.picker_open);
        assert!(app.picker_fade.at(1.1) > 0.0);
        app.touch(Screen::Lower, Touch::Down, 100.0, 100.0, 1.12);
        assert!(app.drag.is_some());
        app.touch(Screen::Lower, Touch::Cancel, 100.0, 100.0, 1.13);
        app.button(Button::Select, 1.14);
        assert!(app.select_hold.is_some());
    }

    #[test]
    fn a_single_screen_picker_does_not_ignore_buttons() {
        let mut app = picker_app();
        app.stand_alone(Some((1920.0, 1080.0)));
        app.show_picker(true, 1.0);
        app.button(Button::Start, 1.1);
        assert_eq!(app.view, View::Tab(Tab::Settings));
    }
}

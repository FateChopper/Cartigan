//! Fingers on the lower screen, and the right stick.

use super::{App, Button, Drag, List, Panel, Screen, Tab, Touch, View};
use crate::ayn::Grip;
use crate::geometry::Rect;
use crate::layout::{self, Action, Page};
use crate::mixer::Fader;
use crate::prefs::Arrange;
use crate::rooms::Spot;
use crate::tween::Tween;

/// Leaves a second that a finger needs at least to turn one.
const FLICK: f32 = 0.5;

impl App {
    /// Lets go of a message under a finger, because another one may be there now.
    pub(crate) fn forget_notice_press(&mut self) {
        if let Some(drag) = &mut self.drag {
            if matches!(drag.action, Some(Action::Spot(Spot::Notice(_) | Spot::Dismiss(_)))) {
                drag.action = None;
            }
        }
    }

    /// Forgets a finger, because what was under it is somewhere else now.
    pub(crate) fn forget_finger(&mut self, now: f64) {
        self.drag = None;
        self.drop_character(now);
    }

    /// Where a finger holds the bar of the song that plays, from 0 to 1.
    pub(crate) fn seeks(&self) -> Option<f32> {
        match self.drag.as_ref()?.action {
            Some(Action::Seek(share)) => Some(share),
            _ => None,
        }
    }

    /// Handles a finger. Positions are in pixels of the touched screen.
    pub fn touch(&mut self, screen: Screen, touch: Touch, x: f32, y: f32, now: f64) {
        if self.picker_open && screen == Screen::Lower && !self.is_alone() {
            self.cancel_picker_touch(now);
            return;
        }
        self.touch_state();
        self.stir(screen, touch, x, y, now);
        if self.eject.is_some() {
            self.forget_finger(now);
            return;
        }
        if self.entry.is_some() && (touch != Touch::Down || self.skip_entry(now)) {
            self.forget_finger(now);
            return;
        }
        if self.hold_opening(false, now) {
            self.forget_finger(now);
            return;
        }
        if self.hold_character(screen, touch, x, y, now) {
            return;
        }
        let unit = layout::unit(self.size(screen), screen);
        if screen == Screen::Lower {
            let side = 52.0 * layout::lower(self);
            self.source = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
        }
        match touch {
            Touch::Down => {
                self.finish_bounce(now);
                self.forget_quick();
                // A finger below takes the controller back down.
                self.upper_focus &= screen == Screen::Upper;
                if self.wake(now) {
                    return;
                }
                if self.strip_open() {
                    (self.drag, self.list) = (None, None);
                    match self.grip(screen, x, y) {
                        Err(()) => self.close_strip(now),
                        Ok(None) => {}
                        Ok(Some(grip)) => {
                            self.touch_down(Some(Action::Strip(grip)), now);
                            if let Grip::Level(..) | Grip::Step(..) = grip {
                                self.use_grip(grip, now);
                            }
                            self.drag = Some(Drag {
                                x,
                                y,
                                last: (x, y),
                                time: now,
                                velocity: 0.0,
                                moved: false,
                                action: Some(Action::Strip(grip)),
                            });
                        }
                    }
                    return;
                }
                if screen == Screen::Lower && self.tap_banner(x, y, now) {
                    self.drag = None;
                    return;
                }
                if screen == Screen::Lower && self.accompanies() && self.end_party() {
                    self.drag = None;
                    return;
                }
                if self.grab_character(screen, x, y, now) {
                    (self.drag, self.list) = (None, None);
                    return;
                }
                let action = layout::hit(self, screen, x, y, now);
                if screen == Screen::Lower {
                    self.left_dock = self.dock.take();
                    if self.accompanies() && action.is_none() {
                        self.touch_company(x, y, now);
                    }
                } else if action.is_none() && self.turns() && self.panel != Panel::Gallery {
                    self.spin.hold(now);
                }
                self.swipe = 0.0;
                // A finger on a moving list stops it.
                for tween in
                    [&mut self.scroll, &mut self.page_scroll, &mut self.app_scroll, &mut self.rail]
                {
                    *tween = Tween::still(tween.at(now));
                }
                if screen == Screen::Lower {
                    self.hold_songs(x, y, now);
                    self.hold_choices(x, y, now);
                }
                self.hold_shots(screen, x, y, now);
                let action = match action {
                    Some(Action::Key(layout::ERASE)) => {
                        self.hold_erase(now);
                        None
                    }
                    Some(Action::Spot(Spot::Nudge(index, up))) => {
                        self.spot = Spot::Fader(index);
                        self.hold_volume(Fader::ALL[index], up, now);
                        action
                    }
                    Some(Action::Band(index, share)) => {
                        self.spot = Spot::Band(index);
                        self.set_band(index, share, now);
                        action
                    }
                    Some(Action::Slide(index, share)) => {
                        self.slide_look(index, share, now);
                        action
                    }
                    Some(Action::Fader(index, share)) => {
                        self.spot = Spot::Fader(index);
                        self.set_loudness(Fader::ALL[index], share, now);
                        action
                    }
                    _ => action,
                };
                self.list = (screen == Screen::Lower).then(|| self.list_at(x, y)).flatten();
                self.touch_down(action, now);
                self.drag = Some(Drag {
                    x,
                    y,
                    last: (x, y),
                    time: now,
                    velocity: 0.0,
                    moved: false,
                    action,
                });
            }
            Touch::Move => {
                let Some(mut drag) = self.drag.take() else { return };
                self.last_input = now;
                if let Some(Action::Fader(index, _)) = drag.action {
                    if let Some(share) = crate::mixer::follow(self, index, x) {
                        drag.action = Some(Action::Fader(index, share));
                        self.set_loudness(Fader::ALL[index], share, now);
                    }
                    self.drag = Some(drag);
                    return;
                }
                if let Some(Action::Slide(index, _)) = drag.action {
                    self.follow_slide(index, x, now);
                    self.drag = Some(drag);
                    return;
                }
                if let Some(Action::Band(index, _)) = drag.action {
                    if let Some(share) = crate::tones::follow(self, index, y) {
                        self.set_band(index, share, now);
                    }
                    self.drag = Some(drag);
                    return;
                }
                if let Some(Action::Strip(Grip::Level(fader, _))) = drag.action {
                    let grip = Grip::Level(fader, self.along_strip(screen, x));
                    drag.action = Some(Action::Strip(grip));
                    self.use_grip(grip, now);
                    self.drag = Some(drag);
                    return;
                }
                if let Some(Action::Seek(share)) = &mut drag.action {
                    let bar = layout::seek_bar(self);
                    *share = ((x - bar.x) / bar.w).clamp(0.0, 0.999);
                    self.animate(now, 0.02);
                    self.drag = Some(drag);
                    return;
                }
                if (x - drag.x).hypot(y - drag.y) > 10.0 * unit {
                    drag.moved = true;
                    self.touch_up(now);
                }
                if let (Some(Action::Glass(glass)), true) = (drag.action, drag.moved) {
                    let (dx, dy) = (x - drag.last.0, y - drag.last.1);
                    self.slide_glass(glass, dx, dy, now - drag.time);
                    (drag.last, drag.time) = ((x, y), now);
                    self.drag = Some(drag);
                    return;
                }
                if drag.moved && !matches!(drag.action, Some(Action::Strip(_))) {
                    let (dx, dy) = (x - drag.last.0, y - drag.last.1);
                    self.drag_by(screen, dx, dy, now, &mut drag.velocity, now - drag.time);
                    drag.last = (x, y);
                    drag.time = now;
                }
                self.drag = Some(drag);
            }
            Touch::Up => {
                self.let_go_of_piece(now);
                self.stop_erase();
                self.release_volume();
                self.touch_up(now);
                let Some(drag) = self.drag.take() else { return };
                if !drag.moved {
                    // The finger may have stopped a list between two rows.
                    if self.list == Some(List::Folders) {
                        self.follow_folder(now, false);
                    } else {
                        self.fling(0.0, now);
                    }
                    if let Some(action) = drag.action {
                        self.act(action, now);
                    }
                } else {
                    self.fling(if now - drag.time < 0.08 { drag.velocity } else { 0.0 }, now);
                }
            }
            Touch::Cancel => self.cancel_touch(now),
        }
    }

    fn cancel_touch(&mut self, now: f64) {
        self.let_go_of_piece(now);
        self.stop_erase();
        self.release_volume();
        self.touch_up(now);
        let drag = self.drag.take().and_then(|drag| drag.action);
        if matches!(drag, Some(Action::Band(..) | Action::Fader(..))) {
            // The slider moved already.
            self.save();
        }
        self.fling(0.0, now);
    }

    /// Forgets the finger under the picker's overlay without choosing anything.
    pub(super) fn cancel_picker_touch(&mut self, now: f64) {
        if self.drag.is_some() || self.holds_character() {
            self.drop_character(now);
            self.cancel_touch(now);
        }
    }

    /// Moves the rows of a panel with the finger.
    fn drag_rows(&mut self, page: &layout::Page, rows: usize, dy: f32, now: f64) {
        if self.issue_covers() {
            return;
        }
        let limit = (rows as f32 - page.visible).max(0.0);
        let to = (self.page_scroll.at(now) - dy / page.cell.1).clamp(0.0, limit);
        self.page_scroll = Tween::still(to);
    }

    fn drag_by(
        &mut self,
        screen: Screen,
        dx: f32,
        dy: f32,
        now: f64,
        velocity: &mut f32,
        elapsed: f64,
    ) {
        let on_lower = screen == Screen::Lower;
        match (self.view, self.panel) {
            (View::Manual { .. }, _) if !on_lower => return self.drag_page(dy, now),
            (_, Panel::Manual { .. } | Panel::Notes { writing: false }) if on_lower => {
                return self.drag_page(dy, now);
            }
            (_, Panel::Shelves) if on_lower => {
                return self.drag_rows(&layout::shelves(self), self.shelf_rows(), dy, now);
            }
            (_, Panel::Menu(menu)) if on_lower => {
                let rows = self.menu_rows(menu).len();
                return self.drag_rows(&layout::menu(self, menu), rows, dy, now);
            }
            (_, Panel::About) if on_lower => return self.drag_strip(dx, now),
            (_, Panel::Gallery) => return self.drag_shots((dx, dy), now, velocity, elapsed),
            (_, Panel::Music | Panel::FolderMusic) if on_lower => {
                return self.drag_songs(dy, now, velocity, elapsed);
            }
            (_, Panel::Passport) if on_lower => {
                return self.drag_choices(dy, now, velocity, elapsed);
            }
            (_, Panel::Closed) => {}
            _ if on_lower => return,
            _ => {}
        }
        if on_lower && self.accompanies() {
            return self.drag_company((dx, dy), now);
        }
        if self.view == View::Inspect || !on_lower && self.turns() {
            let size = self.size(screen);
            self.spin.drag([dx / size.1 * 4.0, dy / size.1 * 3.0], now);
            self.animate(now, 0.02);
            return;
        }
        if screen == Screen::Upper {
            return;
        }
        let Some(list) = self.list else { return };
        if self.walks(list) {
            if !self.inside {
                self.open_folder(now);
            }
            self.swipe -= dx / layout::lower(self);
            // The finger takes the next game along after a part of the way.
            let far = if self.arrange() == Arrange::Shelf { 62.0 } else { 90.0 };
            if self.swipe.abs() >= far {
                let step = if self.swipe > 0.0 { Button::Right } else { Button::Left };
                self.swipe -= far.copysign(self.swipe);
                let last = self.shown.len().saturating_sub(1);
                if self.selected != if step == Button::Right { last } else { 0 } {
                    self.walk(step, now);
                }
            }
            return;
        }
        let room = self.quick_room();
        let (page, count, scroll) = self.moves(list);
        let limit = page.limit(count);
        let first = if list == List::Folders { -room } else { 0.0 };
        let mut rows = -(if page.across { dx } else { dy }) / page.pitch();
        if elapsed > 0.0 {
            *velocity = *velocity * 0.4 + 0.6 * rows / elapsed as f32;
        }
        // Beyond the end it follows the finger only a little.
        let from = scroll.at(now);
        if from + rows < first || from + rows > limit {
            rows *= 0.35;
        }
        *scroll = Tween::still((from + rows).clamp(first - 0.5, limit + 0.5));
        if page.has_leaves() && rows != 0.0 {
            // What still flows into another grid can't follow the finger.
            self.regrid = None;
        }
    }

    /// Whether a finger goes through the games one by one, instead of moving a list.
    fn walks(&self, list: List) -> bool {
        list == List::Games && matches!(self.arrange(), Arrange::Shelf | Arrange::Physical)
    }

    /// The list under a finger.
    fn list_at(&self, x: f32, y: f32) -> Option<List> {
        let View::Tab(tab) = self.view else { return None };
        let inside = if self.holds_apps() { List::Apps } else { List::Games };
        match tab {
            Tab::Settings => Some(List::Rows),
            Tab::Search => None,
            _ if self.needs_setup() => None,
            _ if self.railed() => {
                let rail = layout::rail(self).area.contains(x, y);
                if !rail && self.is_quick() {
                    return None;
                }
                Some(if rail { List::Folders } else { inside })
            }
            Tab::Home => Some(List::Folders),
            _ => Some(inside),
        }
    }

    /// The page of a list, how much is in it, and where it is.
    fn moves(&mut self, list: List) -> (Page, usize, &mut Tween) {
        match list {
            List::Folders => (layout::home(self), self.home_count(), &mut self.rail),
            List::Games => (layout::grid(self), self.span().len(), &mut self.scroll),
            List::Apps => (layout::apps(self), self.apps_shown().len(), &mut self.app_scroll),
            List::Rows => (layout::settings(self), self.rows().len(), &mut self.page_scroll),
        }
    }

    fn drag_page(&mut self, dy: f32, now: f64) {
        if self.page_overflow > 0.0 {
            let to = (self.page_scroll.at(now) - dy / self.page_overflow).clamp(0.0, 1.0);
            self.page_scroll = Tween::still(to);
        }
    }

    fn fling(&mut self, velocity: f32, now: f64) {
        self.fling_songs(velocity, now);
        self.fling_choices(velocity, now);
        self.release_slide(now);
        self.fling_shots(velocity, now);
        let Some(list) = self.list.filter(|list| !self.walks(*list)) else { return };
        if self.panel != Panel::Closed {
            return;
        }
        let one = list == List::Folders && self.is_carousel();
        let room = if list == List::Folders { self.quick_room() } else { 0.0 };
        let (page, count, scroll) = self.moves(list);
        let limit = page.limit(count);
        let from = scroll.at(now);
        let out = !(-room - 0.001..=limit + 0.001).contains(&from);
        // An ease-out cubic leaves at three times its average speed, so motion continues smoothly.
        let mut to = from + velocity * 0.8 / 3.0;
        // Pages with whole rows also stop on one.
        let whole = page.across || (page.visible - page.visible.round()).abs() < 0.01;
        if page.has_leaves() {
            // A flick turns one leaf, however short it is.
            to = if velocity.abs() < FLICK { from.round() } else { to.round() };
            if velocity >= FLICK {
                to = to.max(from.floor() + 1.0);
            } else if velocity <= -FLICK {
                to = to.min(from.ceil() - 1.0);
            }
        } else if whole && (to - limit).abs() > (to - to.round()).abs() {
            to = to.round();
        } else if velocity.abs() < 0.5 && !out {
            return;
        }
        // The last game stands there as a whole or not at all.
        let to = match to {
            to if to >= 0.0 || page.has_leaves() => to.clamp(0.0, limit),
            to if to < -0.5 * room => -room,
            _ => 0.0,
        };
        let time = if velocity.abs() < 0.5 { 0.24 } else { 0.8 };
        let time = if one || page.has_leaves() { 0.4 } else { time };
        scroll.go(now, to, time);
        if one && to < 0.0 {
            if !self.is_quick() {
                self.choose_quick(now);
            }
        } else if one && (to as usize != self.filter || self.is_quick()) {
            self.choose_folder(to as usize, now);
        }
        self.animate(now, time + 0.02);
    }

    /// The large piece rolls on. In someone's hand it stays the way it was turned, and on the shelf
    /// its front comes back.
    fn let_go_of_piece(&mut self, now: f64) {
        self.let_go_of_company(now);
        self.spin.release(self.view != View::Inspect, now);
        self.animate_upper(now, 3.0);
    }

    /// Turns the large folder or game with the right stick. It keeps
    /// going until the next call.
    pub fn stick(&mut self, x: f32, y: f32, now: f64) {
        if x.hypot(y) <= 0.15 || self.picker_open {
            return;
        }
        if self.is_saving() {
            self.wake(now);
            return;
        }
        self.stick_character(x, y, now);
        if self.turns() {
            self.wake(now);
            self.spin.push([x * 6.5, y * 3.5], self.view != View::Inspect, now);
            self.animate_upper(now, 3.0);
        }
    }
}

#[cfg(test)]
mod picker_input_tests {
    use super::*;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    fn app() -> App {
        App::new(Prefs::default(), Fonts::new(None))
    }

    #[test]
    fn lower_touch_is_ignored_and_drag_is_cancelled_while_picking() {
        let mut app = app();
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
        let mut app = app();
        app.show_picker(true, 1.0);
        app.touch(Screen::Upper, Touch::Down, 100.0, 100.0, 1.1);
        assert!(app.drag.is_some());
    }

    #[test]
    fn a_single_screen_is_not_locked_by_the_picker() {
        let mut app = app();
        app.stand_alone(Some((1920.0, 1080.0)));
        app.show_picker(true, 1.0);
        app.touch(Screen::Lower, Touch::Down, 100.0, 100.0, 1.1);
        assert!(app.drag.is_some());
    }

    #[test]
    fn button_presses_are_ignored_but_releases_clear_held_buttons_while_picking() {
        let mut app = app();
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
        let mut app = app();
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
        let mut app = app();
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
        let mut app = app();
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
}

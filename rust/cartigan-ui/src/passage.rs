//! How one page of a screen makes way for the next. The renderer keeps a picture of the old page
//! and moves both, so every page gets this without knowing about it.

use crate::app::{App, Filter, Panel, Tab, View};
use crate::kinds::Kind;
use crate::paint::Painter;
use crate::theme::Color;
use crate::tween::{Tween, ease_back, ease_in_out, ease_out, mix};
use crate::{Screen, rooms};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Deeper: the new page grows out of the old one.
    In,
    /// Back again.
    Out,
    /// To a neighbor on the right, or on the left.
    Right,
    Left,
    Fade,
}

/// How a page lies on the screen: how large, how far to the side and down as a part of the
/// screen, and how visible.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub scale: f32,
    pub shift: [f32; 2],
    pub weight: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Passage {
    pub old: Pose,
    pub new: Pose,
    /// The first frame, so the picture of the old page must be taken now.
    pub begins: bool,
}

impl Way {
    fn seconds(self) -> f64 {
        match self {
            Self::In => 0.38,
            Self::Out => 0.32,
            Self::Right | Self::Left => 0.36,
            Self::Fade => 0.2,
        }
    }

    fn poses(self, t: f32) -> (Pose, Pose) {
        let pose = |scale, x, y, weight| Pose { scale, shift: [x, y], weight };
        match self {
            Self::In => {
                let (e, shown) = (ease_back(t), ease_in_out(t * 1.9));
                let old = pose(mix(1.0, 1.1, ease_out(t)), 0.0, 0.0, 1.0 - shown);
                (old, pose(mix(0.84, 1.0, e), 0.0, mix(0.05, 0.0, e), shown))
            }
            Self::Out => {
                let (e, shown) = (ease_out(t), ease_in_out(t * 1.7));
                let old = pose(mix(1.0, 0.84, e), 0.0, mix(0.0, 0.05, e), 1.0 - shown);
                (old, pose(mix(1.1, 1.0, e), 0.0, 0.0, shown))
            }
            Self::Right | Self::Left => {
                let side = if self == Self::Right { 1.0 } else { -1.0 };
                let (e, shown) = (ease_out(ease_out(t)), ease_in_out(t * 1.8));
                let old = pose(1.0, -0.3 * side * e, 0.0, 1.0 - shown);
                (old, pose(1.0, 0.42 * side * (1.0 - e), 0.0, shown))
            }
            Self::Fade => {
                let shown = ease_in_out(t);
                (pose(1.0, 0.0, 0.0, 1.0 - shown), pose(1.0, 0.0, 0.0, shown))
            }
        }
    }
}

/// Where a screen is. Another place needs a passage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    depth: u8,
    page: Page,
    /// Place among pages of the same kind.
    order: usize,
    menu: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Folder,
    Settings,
    Search,
    Game,
    Manual,
    Playing,
    Paused,
    Saver,
    Room(std::mem::Discriminant<Panel>),
    Pieces,
    /// What a list on the lower screen is about.
    Card,
}

impl App {
    fn place(&self, screen: Screen) -> Place {
        let menu = matches!(self.panel, Panel::Menu(_));
        let at = |depth, page, order| Place { depth, page, order, menu: false };
        if self.saver.is_some() {
            return at(0, Page::Saver, 0);
        }
        if screen == Screen::Upper {
            return match self.view {
                View::Manual { page, .. } => at(1, Page::Manual, page),
                View::Playing => at(0, Page::Playing, 0),
                View::Paused => at(0, Page::Paused, 0),
                _ if self.has_card() => at(0, Page::Card, 0),
                _ => at(0, Page::Pieces, 0),
            };
        }
        if self.panel != Panel::Closed && !menu {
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
        Place { menu, ..place }
    }

    /// How to get from one place to another, if it takes a passage.
    fn way(&self, screen: Screen, old: Place, new: Place) -> Option<Way> {
        if old.page == new.page {
            if old.order != new.order {
                // From the last folder to the first one is still a step forward.
                let folder = old.page == Page::Folder && old.order / 100 != new.order / 100;
                let forward = if folder { self.forward } else { new.order > old.order };
                return Some(if forward { Way::Right } else { Way::Left });
            }
            // A menu comes in by itself.
            return (old.menu && !new.menu).then_some(Way::Fade);
        }
        match (old.page, new.page) {
            // A folder has its own way to open and close.
            (Page::Home, Page::Folder) | (Page::Folder, Page::Home) => None,
            (Page::Saver | Page::Playing, _) | (_, Page::Saver | Page::Playing) => Some(Way::Fade),
            _ if screen == Screen::Upper && new.depth == old.depth => Some(Way::Fade),
            _ if new.depth >= old.depth => Some(Way::In),
            _ => Some(Way::Out),
        }
    }

    /// Finds out whether a screen shows another page than in its last frame.
    pub(crate) fn pass(&mut self, screen: Screen, painter: &mut Painter, now: f64) {
        let index = screen as usize;
        let place = self.place(screen);
        let before = self.places[index].replace(place);
        let way = before.filter(|old| *old != place).and_then(|old| self.way(screen, old, place));
        let begins = way.is_some() && !self.prefs.reduced_motion;
        if begins {
            self.passages[index] = way.map(|way| (now, way));
            self.animate_screen(screen, now, way.map_or(0.0, Way::seconds) + 0.03);
        }
        painter.passage = self.passages[index].and_then(|(start, way)| {
            let t = ((now - start) / way.seconds()) as f32;
            let (old, new) = way.poses(t.max(0.0));
            (t < 1.0).then_some(Passage { old, new, begins })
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

    #[test]
    fn a_passage_starts_with_the_old_page_and_ends_with_the_new_one() {
        for way in [Way::In, Way::Out, Way::Right, Way::Left, Way::Fade] {
            let rest = Pose { scale: 1.0, shift: [0.0; 2], weight: 1.0 };
            let ((old, new), (gone, there)) = (way.poses(0.0), way.poses(1.0));
            assert_eq!((old, new.weight), (rest, 0.0), "{way:?}");
            assert_eq!(gone.weight, 0.0, "{way:?}");
            assert!((there.scale - 1.0).abs() < 0.001 && there.shift[0].abs() < 0.001);
            assert_eq!(there.weight, 1.0);
            for step in 0..=60 {
                let (old, new) = way.poses(step as f32 / 60.0);
                assert!((old.weight + new.weight - 1.0).abs() < 0.001, "nothing gets darker");
            }
        }
    }
}

//! How folders, games and apps get from their places in one grid to those in another. They flow like
//! the words of a text when its lines get longer: every line glides and grows as a whole, what no
//! longer fits leaves at one end, and it comes in at the end of the next line. So nothing ever
//! passes over anything else but what is chosen, which goes straight to its new place. A new size
//! on the way there takes over every place and its speed.

use std::ops::Range;

use crate::app::{App, Tab, View};
use crate::geometry::Rect;
use crate::kinds::Kind;
use crate::layout::{self, Page};
use crate::prefs::Arrange;
use crate::tween::{phase, settle};

/// Seconds until everything has its new place.
const TIME: f64 = 0.46;
/// Between two looks at something that moves, to tell its speed.
const MOMENT: f64 = 1.0 / 480.0;
/// Changes in a row that still show in how something moves. What was before them has faded.
const MEMORY: usize = 4;

#[derive(Debug, Clone)]
pub(crate) struct Regrid {
    since: f64,
    on: Sort,
    /// Where everything stood.
    page: Page,
    scroll: f32,
    /// What is chosen.
    chosen: usize,
    /// The size of an app's picture.
    unit: f32,
    /// The change before, if this one cut it short.
    before: Option<Box<Self>>,
}

/// Which games or folders these are, and how they are arranged. Others start in their own places.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sort {
    view: View,
    filter: usize,
    kind: Option<Kind>,
    arrange: Arrange,
}

/// Something on the page, or one of the two ends of a line that it is between.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stand {
    pub index: usize,
    pub line: usize,
    pub cell: Rect,
    /// How much of it shows.
    pub shows: f32,
}

/// The page whose size can change, how far it is scrolled and what is chosen.
struct Shown {
    page: Page,
    scroll: f32,
    chosen: usize,
}

/// Where something is in a line that it may be too far ahead or behind for, or else in its own.
fn stood(page: &Page, index: usize, line: Option<usize>, scroll: f32) -> Rect {
    let line = line.unwrap_or(index / page.columns);
    page.place(line, index as f32 - (line * page.columns) as f32, scroll)
}

fn combine(a: Rect, b: Rect, with: impl Fn(f32, f32) -> f32) -> Rect {
    Rect::new(with(a.x, b.x), with(a.y, b.y), with(a.w, b.w), with(a.h, b.h))
}

impl Regrid {
    /// How far along it is, from 0 to 1, unless it is over.
    fn time(&self, now: f64) -> Option<f32> {
        let t = ((now - self.since) / TIME) as f32;
        (t < 1.0).then_some(t.max(0.0))
    }

    /// Keeps only the last `count` changes. Every one of them doubles the work.
    fn forget(&mut self, count: usize) {
        match &mut self.before {
            Some(before) if count > 1 => before.forget(count - 1),
            before => *before = None,
        }
    }

    fn at(&self, index: usize, line: Option<usize>, goal: Rect, now: f64) -> Rect {
        self.glides(goal, &|page, scroll| stood(page, index, line, scroll), now)
    }

    /// The same for anything that has a place on every page. `on` finds it.
    fn glides(&self, goal: Rect, on: &dyn Fn(&Page, f32) -> Rect, now: f64) -> Rect {
        let Some(t) = self.time(now) else { return goal };
        let stood = on(&self.page, self.scroll);
        let (from, speed) = match &self.before {
            None => (stood, Rect::default()),
            Some(before) => {
                let at = before.glides(stood, on, self.since);
                let ago = before.glides(stood, on, self.since - MOMENT);
                (at, combine(at, ago, |a, b| (a - b) * (TIME / MOMENT) as f32))
            }
        };
        let axis = |from: f32, speed: f32, goal: f32| settle(from, speed, goal, t);
        Rect::new(
            axis(from.x, speed.x, goal.x),
            axis(from.y, speed.y, goal.y),
            axis(from.w, speed.w, goal.w).max(1.0),
            axis(from.h, speed.h, goal.h).max(1.0),
        )
    }

    /// Everything on its way to a place on `page`.
    fn stands(&self, page: &Page, count: usize, scroll: f32, now: f64) -> Vec<Stand> {
        let t = self.time(now).unwrap_or(1.0);
        let (old, new) = (self.page.range(count, self.scroll), page.range(count, scroll));
        let (goes, comes) = (1.0 - phase(t, 0.0, 0.5), phase(t, 0.0, 0.35));
        let within = |range: &Range<usize>, page: &Page, line: usize| {
            (range.start / page.columns..range.end.div_ceil(page.columns)).contains(&line)
        };
        let mut all = Vec::with_capacity(2 * new.len());
        for index in old.start.min(new.start)..old.end.max(new.end) {
            let straight = index == self.chosen;
            let (last, own) = (index / self.page.columns, index / page.columns);
            let leaves = Some(last).filter(|last| !straight && *last != own);
            for line in leaves.into_iter().chain([own]) {
                let held = (!straight).then_some(line);
                let cell = self.at(index, held, stood(page, index, held, scroll), now);
                let was = straight || within(&old, &self.page, line);
                let shows = match (was, straight || within(&new, page, line)) {
                    (true, true) => 1.0,
                    (true, false) => goes,
                    (false, true) => comes,
                    (false, false) => 0.0,
                };
                let area = page.area;
                let apart = |at: f32, long: f32, from: f32, size: f32| {
                    at >= from + size || at + long <= from
                };
                if shows > 0.0
                    && !apart(cell.x, cell.w, area.x, area.w)
                    && !apart(cell.y, cell.h, area.y, area.h)
                {
                    all.push(Stand { index, line, cell, shows });
                }
            }
        }
        all
    }
}

impl App {
    fn sort(&self) -> Sort {
        let view = self.lower_page();
        // On the first page the folder is only what is chosen, and how it shows its games is nothing
        // to see there.
        let (filter, arrange) = if view == View::Tab(Tab::Home) && !self.railed() {
            (0, Arrange::Grid)
        } else {
            (self.filter, self.arrange())
        };
        Sort { view, filter, kind: self.app_kind, arrange }
    }

    /// The change that is under way, if it is still about what shows.
    fn flows(&self, now: f64) -> Option<&Regrid> {
        self.regrid.as_ref().filter(|regrid| regrid.time(now).is_some() && regrid.on == self.sort())
    }

    fn sized(&self, now: f64) -> Shown {
        match self.view {
            View::Tab(Tab::Home) if !self.railed() => {
                Shown { page: layout::home(self), scroll: self.rail.at(now), chosen: self.filter }
            }
            _ if self.holds_apps() => Shown {
                page: layout::apps(self),
                scroll: self.app_scroll.at(now),
                chosen: self.app_selected,
            },
            _ => Shown {
                page: layout::grid(self),
                scroll: self.scroll.at(now),
                chosen: self.selected,
            },
        }
    }

    /// Remembers where everything is, right before the size of the grid changes.
    pub(crate) fn leave_grid(&self, now: f64) -> Regrid {
        let Shown { page, scroll, chosen, .. } = self.sized(now);
        let before = self.flows(now).map(|regrid| {
            let mut regrid = Box::new(regrid.clone());
            regrid.forget(MEMORY - 1);
            regrid
        });
        // What goes straight to its place goes on like that.
        let chosen = before.as_ref().map_or(chosen, |before| before.chosen);
        let unit = self.unit_at(layout::app_unit(self, &page), now);
        Regrid { since: now, on: self.sort(), page, scroll, chosen, unit, before }
    }

    /// Lets everything go from there to where it belongs now.
    pub(crate) fn enter_grid(&mut self, from: Regrid, now: f64) {
        // From here on it is about the new size, which can come with another arrangement.
        let on = self.sort();
        self.regrid = (!self.prefs.reduced_motion).then_some(Regrid { on, ..from });
        self.animate(now, TIME);
    }

    pub(crate) fn regridding(&self, now: f64) -> Option<f32> {
        self.flows(now)?.time(now)
    }

    /// Everything that can be seen, and also what is about to leave. What is chosen comes last.
    pub(crate) fn on_grid(
        &self,
        page: &Page,
        (count, chosen): (usize, usize),
        scroll: f32,
        now: f64,
    ) -> Vec<Stand> {
        let mut all = match self.flows(now) {
            Some(regrid) => regrid.stands(page, count, scroll, now),
            _ => page
                .range(count, scroll)
                .map(|index| {
                    let (line, cell) = (index / page.columns, page.rect(index, scroll));
                    Stand { index, line, cell, shows: 1.0 }
                })
                .collect(),
        };
        all.sort_by_key(|stand| stand.index == chosen);
        all
    }

    /// Where the frame around something is.
    pub(crate) fn placed(&self, index: usize, page: &Page, scroll: f32, now: f64) -> Rect {
        let goal = page.rect(index, scroll);
        self.flows(now).map_or(goal, |regrid| {
            let line = (index != regrid.chosen).then_some(index / page.columns);
            regrid.at(index, line, goal, now)
        })
    }

    /// Where something is that isn't one of the things on the grid, but goes along with them.
    pub(crate) fn glided(&self, goal: Rect, on: impl Fn(&Page, f32) -> Rect, now: f64) -> Rect {
        self.flows(now).map_or(goal, |regrid| regrid.glides(goal, &on, now))
    }

    /// The size of an app's picture on the way to `goal`.
    pub(crate) fn unit_at(&self, goal: f32, now: f64) -> f32 {
        match (self.flows(now), self.regridding(now)) {
            (Some(regrid), Some(t)) => settle(regrid.unit, 0.0, goal, t),
            _ => goal,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(columns: usize) -> Page {
        let area = Rect::new(36.0, 140.0, 1168.0, 770.0);
        let cell = (area.w / columns as f32, area.h / columns as f32);
        Page { area, pad: 0.0, columns, cell, visible: columns as f32, across: false, lines: 0 }
    }

    fn leave(columns: usize, chosen: usize, since: f64, before: Option<Regrid>) -> Regrid {
        let before = before.map(Box::new);
        let on = Sort {
            view: View::Tab(Tab::Collection),
            filter: 0,
            kind: None,
            arrange: Arrange::Grid,
        };
        Regrid { since, on, page: page(columns), scroll: 0.0, chosen, unit: 1.0, before }
    }

    fn far(a: Rect, b: Rect) -> f32 {
        let d = combine(a, b, |a, b| (a - b).abs());
        d.x.max(d.y).max(d.w).max(d.h)
    }

    #[test]
    fn nothing_passes_over_anything_but_what_is_chosen() {
        let sizes = [(2, 3), (3, 4), (4, 5), (5, 1), (1, 2)];
        let ways = sizes.iter().flat_map(|sizes| [(*sizes, 0), (*sizes, 7), (*sizes, 23)]);
        for (((from, to), chosen), leaves) in ways.flat_map(|way| [(way, false), (way, true)]) {
            // Rows, and leaves with as many lines as cells in one.
            let (mut regrid, mut goal, mut scroll) =
                (leave(from, chosen, 10.0, None), page(to), 0.0);
            if leaves {
                (regrid.page.lines, goal.lines) = (from, to);
                (regrid.page.visible, goal.visible) = (1.0, 1.0);
                regrid.scroll = (chosen / regrid.page.step()) as f32;
                scroll = (chosen / goal.step()) as f32;
            }
            for frame in 0..=56 {
                let now = 10.0 + f64::from(frame) / 120.0;
                let all = regrid.stands(&goal, 60, scroll, now);
                for (at, one) in all.iter().enumerate().filter(|(_, one)| one.index != chosen) {
                    for other in all[at + 1..].iter().filter(|other| other.index != chosen) {
                        let both = one.cell.inset(1.0).intersect(&other.cell.inset(1.0));
                        assert!(
                            both.w <= 0.0 || both.h <= 0.0,
                            "{from} to {to}, frame {frame}: {one:?} and {other:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn pressing_fast_stays_light() {
        let mut all = leave(2, 0, 0.0, None);
        for press in 1..200 {
            all.forget(MEMORY - 1);
            all = leave(2 + press % 4, 0, f64::from(press as u32) * 0.05, Some(all));
        }
        let depth = std::iter::successors(Some(&all), |one| one.before.as_deref()).count();
        assert_eq!(depth, MEMORY);
    }

    #[test]
    fn it_begins_and_ends_in_place_and_never_jumps_on_the_way() {
        // The size changes three times, each time before the last change is over.
        let first = leave(2, 5, 10.0, None);
        let second = leave(3, 5, 10.15, Some(first.clone()));
        let third = leave(4, 5, 10.24, Some(second.clone()));
        let steps = [(&first, page(3), 10.0), (&second, page(4), 10.15), (&third, page(5), 10.24)];
        for index in [0, 5, 7] {
            for line in [None, Some(0), Some(1), Some(2)] {
                let place = |now: f64| {
                    let (regrid, page, _) =
                        steps.iter().rev().find(|(.., since)| now >= *since).expect("a change");
                    regrid.at(index, line, stood(page, index, line, 0.0), now)
                };
                assert!(far(place(10.0), stood(&page(2), index, line, 0.0)) < 0.01);
                assert_eq!(place(10.8), stood(&page(5), index, line, 0.0));
                let frames: Vec<Rect> =
                    (0..100).map(|frame| place(10.0 + f64::from(frame) / 120.0)).collect();
                // How much the way of one frame differs from that of the one before.
                let whole = far(frames[0], frames[99]).max(400.0);
                for three in frames.windows(3) {
                    let one = combine(three[1], three[0], |a, b| a - b);
                    let two = combine(three[2], three[1], |a, b| a - b);
                    assert!(far(one, two) < 0.045 * whole, "{index} {line:?}: {one:?} {two:?}");
                }
            }
        }
    }
}

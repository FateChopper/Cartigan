//! The tray of recent cartridges, and three from the back of the collection for when the player
//! can't decide.

use std::collections::BTreeSet;

use cartigan_core::game::Game;

use crate::app::{App, Button, Filter, Panel, View};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::hub;
use crate::paint::{Align, Painter};
use crate::prefs::Progress;
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::stage;
use crate::theme::{Color, ThemeName};
use crate::tween::{ease_out, mix};

/// Cartridges that fit in the tray, and in one row of it.
const PLACES: usize = 8;
const ROW: usize = 4;
/// Games that are pulled at once.
const PULLED: usize = 3;
/// Seconds that a cartridge takes to come up, and until the next one follows.
const RISE: f64 = 0.42;
const NEXT: f64 = 0.08;

#[derive(Debug, Clone, Default)]
pub(crate) struct Tray {
    /// Games by their id, because a scan can move them.
    games: Vec<String>,
    /// They were pulled for the player, and are not the recent ones.
    pulled: bool,
    /// When they came up, and when the choice moved.
    since: f64,
    moved: f64,
    /// The place that was chosen before.
    last: usize,
    /// The name of the game that a second press takes out of the console.
    pub(crate) asked: String,
    /// What was pulled since the page opened, so it doesn't come right back.
    seen: BTreeSet<String>,
}

impl App {
    /// The games in the tray, by their place in the library.
    pub(crate) fn tray_games(&self) -> impl Iterator<Item = usize> + '_ {
        self.tray.games.iter().filter_map(|id| self.index_of(id))
    }

    /// The one that the player is about to take.
    pub(crate) fn tray_game(&self) -> Option<usize> {
        let place = if let Spot::Cart(place) = self.spot { place } else { 0 };
        self.tray_games().nth(place)
    }

    /// The chosen game in the tray.
    pub fn tray_choice(&self) -> Option<&Game> {
        (self.panel == Panel::Tray).then(|| self.tray_game().map(|index| &self.games[index]))?
    }

    pub(crate) fn open_tray(&mut self, now: f64) {
        let known = |id: &&String| self.index_of(id).is_some();
        let games = self.prefs.recent.iter().filter(known).take(PLACES).cloned().collect();
        self.tray = Tray { games, ..Tray::default() };
        // The second one, because the first one is what was played just now.
        let place = usize::from(self.session_game().is_some() && self.tray.games.len() > 1);
        let spot = if self.tray.games.is_empty() { Spot::Pull } else { Spot::Cart(place) };
        self.fill_tray(spot, now);
    }

    /// Three games that the player never started. Those kept for someday come first, then the ones
    /// that were not touched for the longest time.
    pub(crate) fn pull(&mut self, now: f64) {
        if self.games.is_empty() {
            return self.sound(Sound::Edge);
        }
        let inserted = self.session_game();
        let mut pool: Vec<(u8, f64, usize)> = (0..self.games.len())
            .filter(|index| Some(*index) != inserted)
            .map(|index| {
                let id = &self.games[index].id;
                let fresh = !self.prefs.starts.contains_key(id)
                    && self.prefs.play_seconds.get(id).is_none_or(|seconds| *seconds == 0);
                let rank = match self.prefs.progress.get(id) {
                    Some(Progress::Finished) => 7,
                    Some(Progress::Someday) => 0,
                    _ if fresh => 1,
                    _ => 4,
                };
                // Behind everything of its kind that didn't come up yet, also one for someday.
                let again = 2 * u8::from(self.tray.seen.contains(id));
                (rank + again, self.random(1 << 20, now + index as f64) as f64, index)
            })
            .collect();
        pool.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        // Of different systems, as long as that takes nothing worse.
        let mut taken: Vec<usize> = Vec::new();
        for alike in [false, true] {
            let best = pool.get(PULLED - 1).map_or(u8::MAX, |last| last.0);
            for (rank, _, index) in &pool {
                let twin = |other: &usize| self.games[*other].system == self.games[*index].system;
                let fits = alike || (*rank <= best && !taken.iter().any(twin));
                if taken.len() < PULLED && fits && !taken.contains(index) {
                    taken.push(*index);
                }
            }
        }
        let games: Vec<String> = taken.iter().map(|index| self.games[*index].id.clone()).collect();
        let mut seen = std::mem::take(&mut self.tray.seen);
        seen.extend(games.iter().cloned());
        self.tray = Tray { games, pulled: true, seen, ..Tray::default() };
        self.fill_tray(Spot::Cart(0), now);
        self.sound(Sound::Slide);
    }

    /// After a scan. `id` is the game that was chosen before it.
    pub(crate) fn refill_tray(&mut self, id: &str) {
        let Tray { games, .. } = &mut self.tray;
        games.retain(|id| self.games.iter().any(|game| game.id == *id));
        if matches!(self.spot, Spot::Cart(_)) {
            self.spot = match games.iter().position(|other| other == id) {
                Some(place) => Spot::Cart(place),
                None if games.is_empty() => Spot::Pull,
                None => Spot::Cart(0),
            };
        }
    }

    fn fill_tray(&mut self, spot: Spot, now: f64) {
        (self.tray.since, self.tray.moved) = (now, f64::MIN);
        if self.panel == Panel::Tray {
            self.spot = spot;
            self.show(now);
        } else {
            self.open_room(Panel::Tray, spot, now);
        }
        self.animate(now, RISE + NEXT * PLACES as f64);
    }

    pub(crate) fn tray_button(&mut self, button: Button, now: f64) {
        match button {
            Button::X => self.pull(now),
            Button::Y => self.find_in_tray(now),
            _ => self.sound(Sound::Edge),
        }
    }

    /// Another cartridge comes forward.
    pub(crate) fn lean(&mut self, from: Spot, now: f64) {
        if from != self.spot {
            self.tray.last = if let Spot::Cart(place) = from { place } else { usize::MAX };
            self.tray.moved = now;
            self.show(now);
            self.animate(now, 0.24);
        }
    }

    /// Takes a cartridge out and starts it. If another one is in the console, only on a second press.
    pub(crate) fn take(&mut self, place: usize, now: f64) {
        let index = self.tray_games().nth(place);
        let Some(index) = index else {
            return self.sound(Sound::Edge);
        };
        let from = std::mem::replace(&mut self.spot, Spot::Cart(place));
        if from != self.spot {
            // A finger chooses first, like everywhere else.
            self.lean(from, now);
            return self.sound(Sound::Move);
        }
        let id = self.games[index].id.clone();
        let other = self.session_game().filter(|inserted| *inserted != index);
        if let Some(inserted) = other
            && !self.swaps_to(&id, now)
        {
            self.arm_swap(id, now);
            self.tray.asked = self.names[inserted].clone();
            return self.sound(Sound::Insert);
        }
        self.leave_for(&id, now);
        self.play(now);
    }

    /// Goes to the page of the game itself.
    fn find_in_tray(&mut self, now: f64) {
        let Some(index) = self.tray_game() else { return self.sound(Sound::Edge) };
        let id = self.games[index].id.clone();
        self.leave_for(&id, now);
        self.inspect(now);
    }

    fn leave_for(&mut self, id: &str, now: f64) {
        self.close_panel(now);
        self.reveal(&Filter::All, id, now);
    }

    /// Whether a paused game stands in its slot on the upper screen.
    pub(crate) fn seated(&self) -> bool {
        self.view == View::Paused && self.panel != Panel::Tray
    }

    /// The line under the title of a game in the tray.
    fn tray_line(&self, index: usize, inserted: Option<usize>, now: f64) -> (&str, bool) {
        let game = &self.games[index];
        if self.swaps_to(&game.id, now) {
            return ("Press again", true);
        }
        if inserted == Some(index) {
            return ("Inserted", true);
        }
        if self.is_waiting(&game.id) {
            return ("Paused", true);
        }
        (&game.system, false)
    }
}

/// How the cartridges stand: rows, columns, and the height of a row.
fn shape(app: &App) -> (usize, usize, f32) {
    if app.tray.pulled {
        (1, PULLED, 214.0)
    } else if app.tray.games.len() > ROW {
        (2, ROW, 123.0)
    } else {
        (1, ROW, 190.0)
    }
}

/// Every place on the page that can be pressed.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 10.0, 82.0, 34.0), Spot::Back)];
    let (_, columns, high) = shape(app);
    let wide = 394.0 / columns as f32;
    for place in 0..app.tray_games().count() {
        let (column, row) = ((place % columns) as f32, (place / columns) as f32);
        let top = 54.0 + (high + 4.0) * row;
        all.push((at(12.0 + wide * column, top, wide, high), Spot::Cart(place)));
    }
    if app.tray.pulled {
        all.push((at(12.0, 312.0, 194.0, 40.0), Spot::Recent));
        all.push((at(212.0, 312.0, 194.0, 40.0), Spot::Pull));
    } else {
        all.push((at(12.0, 312.0, 394.0, 40.0), Spot::Pull));
    }
    all
}

pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    use Align::{Center, Left};
    let (t, c) = (desk.t, desk.c);
    let pulled = app.tray.pulled;
    // Drawing a cartridge needs mutable access to the app. Keep the small list
    // of slots on the stack while the painter processes both passes.
    let mut slots = [0; PLACES];
    let mut count = 0;
    for (slot, index) in slots.iter_mut().zip(app.tray_games()) {
        *slot = index;
        count += 1;
    }
    let games = &slots[..count];
    let (title, hint) = if pulled {
        ("Pull one for me", "From your collection, and waiting for you")
    } else {
        ("Recent games", "The latest is on the left")
    };
    let asked = games.iter().any(|index| app.swaps_to(&app.games[*index].id, now));
    let inserted = asked.then(|| format!("{} is still inserted", app.tray.asked));
    let hint = inserted.as_deref().unwrap_or(hint);
    let ink = if asked { t.ink } else { t.muted };
    let line = Rect::new(x + 20.0 * c, y + 8.0 * c, 296.0 * c, 24.0 * c);
    p.text_fit(18.0 * c, line, Left, t.ink, title);
    p.text_fit(11.0 * c, line.offset(0.0, 21.0 * c), Left, ink, hint);
    let (rows, columns, high) = shape(app);
    // Room for the names on the edge in front.
    let lip = 38.0;
    let lane = |row: usize| {
        let top = y + (54.0 + (high + 4.0) * row as f32) * c;
        Rect::new(x + 12.0 * c, top, 394.0 * c, high * c)
    };
    let dark = t.name != ThemeName::Light;
    let deep = if dark { t.back.mix(Color::BLACK, 0.45) } else { t.edge.mix(t.ink, 0.12) };
    for row in (0..rows).filter(|_| !games.is_empty()) {
        let hole = lane(row);
        p.fill(hole, 16.0 * c, t.edge);
        p.gradient(hole.inset(1.0 * c), 15.0 * c, deep, deep.mix(t.panel, 0.55));
    }
    if games.is_empty() {
        // There is nothing to stand in it yet.
        let whole = lane(0);
        let high = lane(rows - 1).y + lane(rows - 1).h - whole.y;
        hub::card(p, t, c, Rect { h: high, ..whole }, 1.0);
        let (title, text) = if pulled {
            ("Nothing to pull yet", "Add your games, and three of them wait here.")
        } else {
            ("No games played yet", "Play one, and its cartridge or disc waits here.")
        };
        let place = (whole.center().0, whole.y + (high - 100.0 * c) / 2.0, 300.0 * c);
        hub::empty(p, t, c, place, (&data::LINE_RECENT, title, text));
    }
    let still = app.prefs.reduced_motion;
    let part = |since: f64, long: f64| {
        if still { 1.0 } else { ease_out(((now - since) / long).clamp(0.0, 1.0) as f32) }
    };
    let turn = part(app.tray.moved, 0.24);
    let wide = 394.0 / columns as f32;
    for (rect, spot) in spots {
        let Spot::Cart(place) = *spot else { continue };
        let Some(game) = games.get(place).copied() else { continue };
        let chosen = desk.spot == *spot;
        // The one before it goes down while this one comes up.
        let near = match (chosen, app.tray.last == place) {
            (true, _) => turn,
            (_, true) => 1.0 - turn,
            _ => 0.0,
        };
        let came = part(app.tray.since + NEXT * place as f64, RISE);
        let size = (wide - 12.0).min(high - lip + 2.0) * c;
        let middle = rect.y + (high - lip) / 2.0 * c;
        let spot = (rect.center().0, middle + mix(46.0, 5.0 - 6.0 * near, came) * c);
        let tilt = [mix(-8.0, -3.0, near), mix(-14.0, 6.0, near), 0.0];
        let size = size * mix(0.86, 0.95, near);
        if pulled {
            stage::game(app, p, game, spot, size, tilt, came, stage::Detail::Near);
        } else {
            stage::game(app, p, game, spot, size, tilt, came, stage::Detail::Small);
        }
    }
    p.foreground();
    p.above_figures();
    let session = app.session_game();
    for row in (0..rows).filter(|_| !games.is_empty()) {
        let hole = lane(row);
        let front = Rect::new(hole.x, hole.y + (high - lip) * c, hole.w, lip * c);
        p.soft(front.offset(0.0, -1.5 * c), 14.0 * c, 5.0 * c, Color::BLACK.alpha(0.2));
        p.fill(front, 14.0 * c, t.panel);
        p.stroke(front, 14.0 * c, 0.9 * c, t.edge);
    }
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Cart(place) => {
                let Some(game) = games.get(place).copied() else { continue };
                let label = Rect::new(rect.x, rect.y + (high - lip) * c, rect.w, lip * c);
                let (own, near) = (label.inset(3.0 * c), desk.near(*spot));
                hub::lit(p, t, c, own, 11.0 * c, near);
                let (line, marked) = app.tray_line(game, session, now);
                let ink = t.ink;
                let soft = if marked { t.accent.mix(t.ink, 0.35) } else { t.quiet(near) };
                let text =
                    Rect::new(label.x + 7.0 * c, label.y + 4.0 * c, label.w - 14.0 * c, 17.0 * c);
                p.text_fit(11.6 * c, text, Center, ink, &app.names[game]);
                p.text_fit(9.8 * c, text.offset(0.0, 13.5 * c), Center, soft, line);
            }
            Spot::Pull | Spot::Recent => {
                let main = *spot == Spot::Pull;
                let (icon, label) = match (main, pulled) {
                    (true, true) => (&data::LINE_SHUFFLE, "Three others"),
                    (true, false) => (&data::LINE_SHUFFLE, "Pull one for me"),
                    _ => (&data::LINE_RECENT, "Recent games"),
                };
                let ink = desk.key(p, *rect, *spot, false);
                let long = p.fonts.width((13.0 * c).round(), label);
                let left = rect.center().0 - (long + 26.0 * c) / 2.0;
                let mark = Rect::new(left, rect.center().1 - 9.0 * c, 18.0 * c, 18.0 * c);
                p.icon(icon, mark, ink);
                let line = Rect::new(left + 26.0 * c, rect.y, long + 4.0 * c, rect.h);
                p.text_fit(13.0 * c, line, Left, ink, label);
            }
            _ => {}
        }
    }
}

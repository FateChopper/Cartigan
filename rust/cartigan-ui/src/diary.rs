//! What was played on which day, and the page that shows it.

use std::collections::BTreeMap;

use crate::app::{App, Button, Filter, Panel, duration};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::paint::{Align, Painter};
use crate::prefs::Prefs;
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::theme::Color;
use crate::tween::{ease_out, mix};

/// Days with play time that stay in the diary. The totals stay forever.
const KEPT: usize = 800;
/// January 1, 2024. A clock that says less was never set.
const CLOCK_SET: i64 = 19_723;
/// Games on the page at once.
pub const LINES: usize = 4;
const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Seconds by game, by day. Days count from January 1, 1970, where the player is.
pub type Diary = BTreeMap<i64, BTreeMap<String, u64>>;

/// Where in the week a day is, from Monday at 0.
fn weekday(day: i64) -> usize {
    (day + 3).rem_euclid(7) as usize
}

/// Year, month from 0, and day of the month.
pub(crate) fn date(day: i64) -> (i64, usize, i64) {
    // Years that start in March have their odd day at the end.
    let day = day + 719_468;
    let era_day = day.rem_euclid(146_097);
    let year_of_era = (era_day - era_day / 1460 + era_day / 36_524 - era_day / 146_096) / 365;
    let year_day = era_day - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month = (5 * year_day + 2) / 153;
    let year = 400 * day.div_euclid(146_097) + year_of_era + i64::from(month >= 10);
    (year, ((month + 2) % 12) as usize, year_day - (153 * month + 2) / 5 + 1)
}

pub(crate) fn date_text(day: i64) -> String {
    let (_, month, day) = date(day);
    format!("{} {day}", MONTHS[month])
}

/// When a day was, as seen from `today`.
fn ago(day: i64, today: i64) -> String {
    match today - day {
        0 => "today".into(),
        1 => "yesterday".into(),
        days @ 2..=6 => format!("{days} days ago"),
        _ => format!("on {}", date_text(day)),
    }
}

impl Prefs {
    /// Writes down `seconds` of a game that end now. What was played before midnight belongs to the
    /// day before.
    pub fn note_play(&mut self, id: &str, seconds: u64, today: i64, minute: u32) {
        if today < CLOCK_SET {
            return;
        }
        let mut left = seconds;
        let (mut day, mut room) = (today, u64::from(minute) * 60 + 59);
        while left > 0 && today - day < 7 {
            let part = left.min(room);
            if part > 0 {
                *self.diary.entry(day).or_default().entry(id.to_owned()).or_default() += part;
            }
            (left, day, room) = (left - part, day - 1, 86_400);
        }
        while self.diary.len() > KEPT {
            self.diary.pop_first();
        }
    }

    fn last_played(&self, id: &str) -> Option<i64> {
        self.diary.iter().rev().find(|(_, games)| games.contains_key(id)).map(|(day, _)| *day)
    }

    fn first_played(&self, id: &str) -> Option<i64> {
        self.diary.iter().find(|(_, games)| games.contains_key(id)).map(|(day, _)| *day)
    }
}

impl App {
    /// The games that were played, most time first.
    pub(crate) fn played_games(&self) -> Vec<(usize, u64)> {
        let mut games: Vec<(usize, u64)> = (0..self.games.len())
            .filter_map(|i| Some((i, *self.prefs.play_seconds.get(&self.games[i].id)?)))
            .filter(|(_, seconds)| *seconds > 0)
            .collect();
        games.sort_by_key(|(_, seconds)| std::cmp::Reverse(*seconds));
        games
    }

    /// The game that the page is about.
    pub(crate) fn logged_game(&self) -> Option<usize> {
        let games = self.played_games();
        Some(games.get(self.log_line.min(games.len().checked_sub(1)?))?.0)
    }

    /// How often and since when a game was played, for the line under its name.
    pub(crate) fn play_facts(&self, game: usize) -> String {
        let id = &self.games[game].id;
        let mut parts = Vec::new();
        parts.extend(self.prefs.play_seconds.get(id).copied().and_then(duration));
        match self.prefs.starts.get(id) {
            Some(1) => parts.push("started once".into()),
            Some(times) => parts.push(format!("started {times} times")),
            None => {}
        }
        if let Some(day) = self.prefs.first_played(id) {
            parts.push(format!("first {}", ago(day, self.status.day)));
        }
        if let Some(time) = self.steam_seconds(&self.games[game]).and_then(duration) {
            parts.push(format!("{time} on Steam"));
        }
        if parts.is_empty() { self.games[game].system.clone() } else { parts.join(", ") }
    }

    /// The time and the day that a game was last played, for the bar below the games.
    pub(crate) fn play_line(&self, id: &str) -> String {
        let time = self.prefs.play_seconds.get(id).copied().and_then(duration);
        // Looking through the whole diary takes a while, and this runs for every picture.
        let played = self.prefs.play_seconds.contains_key(id) || self.prefs.starts.contains_key(id);
        let day = played.then(|| self.prefs.last_played(id)).flatten();
        match (time, day) {
            (Some(time), Some(day)) => format!("{time}, last {}", ago(day, self.status.day)),
            (Some(time), None) => format!("{time} played"),
            (None, Some(day)) => format!("played {}", ago(day, self.status.day)),
            (None, None) => match self.steam_time(id) {
                Some(time) => format!("{time} on Steam"),
                None => "not played yet".into(),
            },
        }
    }

    /// Keeps the page on a game that is still there after the library changed.
    pub(crate) fn clamp_log(&mut self) {
        let count = self.played_games().len();
        self.log_line = self.log_line.min(count.saturating_sub(1));
        self.log_top = self.log_top.min(count.saturating_sub(LINES));
        if let Spot::Log(_) = self.spot {
            self.spot = if count == 0 { Spot::Back } else { Spot::Log(self.log_line) };
            self.log_top =
                self.log_top.clamp((self.log_line + 1).saturating_sub(LINES), self.log_line);
        }
    }

    pub(crate) fn open_diary(&mut self, now: f64) {
        (self.log_line, self.log_top, self.log_week) = (0, 0, 0);
        self.log_since = now;
        self.log_moved = f64::MIN;
        let spot = if self.played_games().is_empty() { Spot::Back } else { Spot::Log(0) };
        self.open_room(Panel::Activity, spot, now);
        self.animate(now, 0.7);
    }

    /// Goes to another week. 0 is the one that ends today.
    pub(crate) fn turn_week(&mut self, back: bool, now: f64) {
        let first = self.prefs.diary.keys().next().copied().unwrap_or(self.status.day);
        let next = if back { self.log_week + 1 } else { self.log_week - 1 };
        if next < 0 || (back && self.status.day - 7 * next < first) {
            return self.sound(Sound::Edge);
        }
        self.log_week = next;
        self.log_since = now;
        self.log_moved = f64::MIN;
        self.sound(Sound::Slide);
        self.animate(now, 0.7);
    }

    /// Up and down through the games, also past the ones that show. Returns whether it moved.
    pub(crate) fn move_log(&mut self, button: Button, now: f64) -> bool {
        let Spot::Log(line) = self.spot else { return false };
        let next = match button {
            Button::Down if line + 1 < self.played_games().len() => line + 1,
            Button::Up if line > 0 => line - 1,
            _ => return false,
        };
        self.choose_log(next, now);
        self.sound(Sound::Move);
        true
    }

    /// Seconds of the chosen game on each day of the week that shows, on their way from the game
    /// before it.
    fn log_parts(&self, now: f64) -> [f32; 7] {
        let last = self.status.day - 7 * self.log_week;
        let id = self.logged_game().map(|game| &self.games[game].id);
        let t = if self.prefs.reduced_motion { 1.0 } else { (now - self.log_moved) / 0.32 };
        let t = ease_out(t.clamp(0.0, 1.0) as f32);
        std::array::from_fn(|index| {
            let day = self.prefs.diary.get(&(last - 6 + index as i64));
            let part = day.and_then(|day| day.get(id?)).copied().unwrap_or(0) as f32;
            mix(self.log_from[index], part, t)
        })
    }

    pub(crate) fn choose_log(&mut self, line: usize, now: f64) {
        // The bars stay. Only the share of the game changes, from what shows right now.
        self.log_from = self.log_parts(now);
        self.log_moved = now;
        self.spot = Spot::Log(line);
        self.log_line = line;
        self.log_top = self.log_top.clamp((line + 1).saturating_sub(LINES), line);
        self.show(now);
        self.animate(now, 0.45);
    }

    /// Leaves for the game itself.
    pub(crate) fn find_logged(&mut self, now: f64) {
        let Some(game) = self.logged_game() else { return };
        let id = self.games[game].id.clone();
        self.close_panel(now);
        self.reveal(&Filter::All, &id, now);
    }
}

/// Every place on the page that can be pressed.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![
        (at(326.0, 12.0, 82.0, 34.0), Spot::Back),
        (at(330.0, 64.0, 32.0, 28.0), Spot::Week(true)),
        (at(368.0, 64.0, 32.0, 28.0), Spot::Week(false)),
    ];
    let count = app.played_games().len();
    for (row, line) in (app.log_top..count).take(LINES).enumerate() {
        all.push((at(13.0, 203.0 + 38.0 * row as f32, 392.0, 34.0), Spot::Log(line)));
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
    use Align::{Center, Left, Right};
    let (t, c) = (desk.t, desk.c);
    let (w, h) = p.size;
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.back);
    p.text(16.0 * c, x + 14.0 * c, y + 35.0 * c, Left, t.ink, "Activity log");
    let card = Rect::new(x + 10.0 * c, y + 55.0 * c, 398.0 * c, 141.0 * c);
    p.soft(card.offset(0.0, 2.0 * c), 15.0 * c, 6.0 * c, Color::hex(0x0b4a50).alpha(0.12));
    p.fill(card, 15.0 * c, t.panel);
    p.stroke(card, 15.0 * c, 0.9 * c, t.edge);
    // The week.
    let last = app.status.day - 7 * app.log_week;
    let days: Vec<(i64, u64, f32)> = (last - 6..=last)
        .zip(app.log_parts(now))
        .map(|(day, part)| {
            let games = app.prefs.diary.get(&day);
            (day, games.map_or(0, |games| games.values().sum()), part)
        })
        .collect();
    let total: u64 = days.iter().map(|day| day.1).sum();
    let name = match app.log_week {
        0 => "The last 7 days".into(),
        _ => format!("{} to {}", date_text(last - 6), date_text(last)),
    };
    p.text(13.0 * c, x + 24.0 * c, y + 76.0 * c, Left, t.ink, &name);
    let sum = duration(total).unwrap_or_else(|| "Nothing played".into());
    p.quiet(11.0 * c, x + 24.0 * c, y + 91.0 * c, Left, t.muted, &sum);
    let most = days.iter().map(|day| day.1).max().unwrap_or(0).max(1800) as f32;
    let (floor, tall) = (y + 178.0 * c, 66.0 * c);
    p.fill(Rect::new(x + 24.0 * c, floor, 370.0 * c, 0.9 * c), 0.0, t.edge.alpha(0.7));
    for (index, (day, all, part)) in days.into_iter().enumerate() {
        // One after the other, from the left.
        let since = (now - app.log_since) as f32 - 0.03 * index as f32;
        let grow = if app.prefs.reduced_motion { 1.0 } else { ease_out(since / 0.45) };
        let middle = x + (24.0 + 370.0 * (index as f32 + 0.5) / 7.0) * c;
        let bar = |seconds: f32| {
            let least = seconds.min(1.0) * 3.0 * c;
            let high = (seconds / most * tall * grow).max(least);
            Rect::new(middle - 13.0 * c, floor - high, 26.0 * c, high)
        };
        let whole = bar(all as f32);
        p.fill(whole, 5.0 * c, t.accent.mix(t.panel, 0.68));
        p.fill(bar(part), 5.0 * c, t.accent);
        if let Some(text) = duration(all) {
            // Short, because there is little room: hours only from an hour on.
            let text = if all >= 3600 { format!("{:.1} h", all as f32 / 3600.0) } else { text };
            let top = whole.y - 4.0 * c;
            p.quiet(9.0 * c, middle, top, Center, t.muted.alpha(grow), &text);
        }
        let today = day == app.status.day;
        let ink = if today { t.accent } else { t.muted };
        let name = if today { "Today" } else { WEEKDAYS[weekday(day)] };
        p.text(9.6 * c, middle, floor + 12.0 * c, Center, ink, name);
    }
    let games = app.played_games();
    if games.is_empty() {
        let line = Rect::new(x, y + 240.0 * c, 418.0 * c, 24.0 * c);
        p.text_fit(13.0 * c, line, Center, t.ink, "Play a game and it shows up here.");
    }
    // One frame glides to the chosen game.
    let glides = matches!(desk.spot, Spot::Log(_));
    let at = app.pointer(app.log_line, now);
    if glides && !games.is_empty() {
        let row = (at - app.log_top as f32).clamp(0.0, (LINES - 1) as f32);
        let line = Rect::new(x + 13.0 * c, y + (203.0 + 38.0 * row) * c, 392.0 * c, 34.0 * c);
        desk.ring(p, line, 10.0 * c);
        p.fill(line, 10.0 * c, t.accent);
    }
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Week(back) => {
                let ink = desk.key(p, *rect, *spot, false);
                let icon = if back { &data::LINE_PREV } else { &data::LINE_NEXT };
                let idle = !back && app.log_week == 0;
                desk.icon(p, *rect, icon, 13.0, if idle { ink.alpha(0.3) } else { ink });
            }
            Spot::Log(line) => {
                let Some((game, seconds)) = games.get(line).copied() else { continue };
                let near = 1.0 - ((line as f32 - at).abs() * 2.0).min(1.0);
                let near = if glides { near } else { 0.0 };
                let (ink, soft) = (t.ink.mix(t.on_accent, near), t.muted.mix(t.on_accent, near));
                let art = Rect::new(rect.x + 4.0 * c, rect.y + 3.0 * c, 28.0 * c, 28.0 * c);
                let id = app.games[game].id.clone();
                let cover = app.cover(game, false);
                p.tilted_art(&format!("small:{id}"), cover.as_ref(), art, 6.0 * c, 0.0, 1.0);
                let time = duration(seconds).unwrap_or_else(|| "Under a minute".into());
                let long = p.fonts.width((12.6 * c).round(), &time) + 12.0 * c;
                let text = Rect::new(
                    art.x + 37.0 * c,
                    rect.y + 2.0 * c,
                    rect.w - 48.0 * c - long,
                    17.0 * c,
                );
                p.text_fit(12.6 * c, text, Left, ink, &app.names[game]);
                let when = app.prefs.last_played(&id).map_or_else(
                    || app.games[game].system.clone(),
                    |day| format!("{}, last {}", app.games[game].system, ago(day, app.status.day)),
                );
                p.text_fit(9.6 * c, text.offset(0.0, 14.5 * c), Left, soft, &when);
                let place = Rect::new(rect.x, rect.y, rect.w - 12.0 * c, rect.h);
                p.text_fit(12.6 * c, place, Right, ink, &time);
            }
            _ => {}
        }
    }
    if games.len() > LINES {
        let track = Rect::new(x + 410.0 * c, y + 205.0 * c, 3.0 * c, 144.0 * c);
        p.fill(track, 1.5 * c, t.edge.alpha(0.5));
        let part = LINES as f32 / games.len() as f32;
        let at = app.log_top as f32 / (games.len() - LINES) as f32;
        let high = (track.h * part).max(16.0 * c);
        let thumb = Rect { y: mix(track.y, track.y + track.h - high, at), h: high, ..track };
        p.fill(thumb, 1.5 * c, t.accent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_have_names_and_dates() {
        // Christmas Eve 2026 was a Thursday.
        let day = 20_811;
        assert_eq!((WEEKDAYS[weekday(day)], date_text(day)), ("Thu", "Dec 24".into()));
        assert_eq!(date_text(0), "Jan 1");
        assert_eq!(date_text(19_782), "Feb 29");
        assert_eq!(date_text(19_783), "Mar 1");
        assert_eq!(ago(day - 1, day), "yesterday");
    }

    #[test]
    fn a_night_is_split_at_midnight() {
        let mut prefs = Prefs::default();
        // Three hours that end at half past one.
        let today = CLOCK_SET + 100;
        prefs.note_play("a", 3 * 3600, today, 90);
        let (late, early) = (prefs.diary[&(today - 1)]["a"], prefs.diary[&today]["a"]);
        assert_eq!(late + early, 3 * 3600);
        assert_eq!(early, 90 * 60 + 59);
        assert_eq!(
            (prefs.first_played("a"), prefs.last_played("a")),
            (Some(today - 1), Some(today))
        );
        prefs.note_play("b", 60, 3, 600);
        assert_eq!(prefs.last_played("b"), None, "the clock was not set yet");
        for day in 1..=KEPT as i64 {
            prefs.note_play("b", 60, today + day, 600);
        }
        assert_eq!((prefs.diary.len(), prefs.last_played("a")), (KEPT, None));
    }
}

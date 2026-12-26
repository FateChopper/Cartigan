//! The trophy cabinet: the player's newest badges on a shelf, how far each game is, and a page with
//! every badge of one game, the easiest that is still missing first.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use crate::app::{Any, App, Button, Effect, Menu, Panel, View};
use crate::art::{Image, Source};
use crate::audio::Sound;
use crate::diary;
use crate::finds::{Answer, Reading};
use crate::geometry::Rect;
use crate::paint::{Align, Painter};
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::shelf;
use crate::skin_data as data;
use crate::theme::{Color, Theme};
use crate::trophies::{Badge, Progress, State, page_of};
use crate::tween::ease_out;

/// Badges on the shelf.
pub const SHELF: usize = 6;
/// Games below it at once.
const LINES: usize = 3;
/// Badges side by side on the page of a game, and rows of them at once.
const COLUMNS: usize = 7;
const ROWS: usize = 4;
/// The number of the question about one game.
pub const PAGE: usize = 50;
/// Pictures on their way at once.
const LANES: usize = 6;
/// Badges are 64 pixels wide, icons 96.
const PIXELS: (u32, u32) = (128, 128);
/// Where the badges on the shelf stand.
const STAND: f32 = 113.0;
pub(crate) const GOLD: Color = Color([1.0, 0.72, 0.16, 1.0]);

#[derive(Debug, Default)]
pub struct Cabinet {
    /// The game whose badges are open.
    pub(crate) game: Option<u32>,
    state: State,
    /// The game that was asked about last.
    asked: u32,
    round: u32,
    badges: BTreeMap<u32, Vec<Badge>>,
    /// The first line that shows.
    top: usize,
    /// When this page came up, and when the choice moved.
    since: f64,
    moved: f64,
    /// The choice, the one before it, and the first line before it moved.
    chosen: Option<Spot>,
    before: Option<Spot>,
    from: usize,
    /// Pictures that are there, on their way, and still to be asked for.
    there: BTreeSet<String>,
    flying: BTreeMap<u32, String>,
    waiting: VecDeque<String>,
}

/// The file for a picture such as `Badge/123_lock`.
fn file_of(picture: &str) -> String {
    let (kind, name) = picture.split_once('/').unwrap_or(("", picture));
    let mark = if kind == "Images" { "i" } else { "" };
    format!("badge-{mark}{name}.webp")
}

/// Every place on the page that can be pressed.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 12.0, 82.0, 34.0), Spot::Back)];
    let top = app.cabinet.top;
    if app.cabinet.game.is_some() {
        let count = app.open_badges().len();
        let shown = (top * COLUMNS..count).take(COLUMNS * ROWS).enumerate();
        all.extend(shown.map(|(place, index)| {
            let (column, row) = ((place % COLUMNS) as f32, (place / COLUMNS) as f32);
            (at(14.0 + 56.4 * column, 84.0 + 52.0 * row, 48.0, 48.0), Spot::Badge(index))
        }));
        return all;
    }
    let latest = app.trophies.latest.len().min(SHELF);
    all.extend((0..latest).map(|index| {
        let left = 21.0 + 65.0 * index as f32;
        (at(left, STAND - 52.0, 52.0, 52.0), Spot::Unlock(index))
    }));
    let games = (top..app.trophies.games.len()).take(LINES).enumerate();
    all.extend(games.map(|(row, index)| {
        (at(11.0, 146.0 + 56.0 * row as f32, 396.0, 50.0), Spot::Trophies(index))
    }));
    let keys = [Spot::Again, Spot::Keeper, Spot::Website];
    all.extend(
        keys.into_iter()
            .enumerate()
            .map(|(index, spot)| (at(11.0 + 134.0 * index as f32, 320.0, 128.0, 32.0), spot)),
    );
    all
}

impl Cabinet {
    /// Another page comes up, so nothing glides there from the old one.
    fn turn(&mut self, now: f64) {
        (self.since, self.moved) = (now, now);
        (self.chosen, self.before, self.from) = (None, None, self.top);
    }
}

impl App {
    pub(crate) fn open_cabinet(&mut self, now: f64) {
        if !self.signed_in() {
            return self.open_menu(Menu::Trophies, now);
        }
        (self.cabinet.game, self.cabinet.top) = (None, 0);
        self.cabinet.turn(now);
        self.open_room(Panel::Trophies, self.first_trophy(), now);
        self.cabinet.chosen = Some(self.spot);
        if self.trophies.state != State::Ready {
            self.ask_trophies(now);
        }
        self.want_badges(now);
    }

    fn first_trophy(&self) -> Spot {
        match (self.trophies.latest.is_empty(), self.trophies.games.is_empty()) {
            (false, _) => Spot::Unlock(0),
            (true, false) => Spot::Trophies(0),
            _ => Spot::Again,
        }
    }

    /// The player signed out or asks again, so what is known about single games is old.
    pub(crate) fn empty_cabinet(&mut self, gone: bool) {
        self.cabinet.round += 1;
        self.cabinet.badges.clear();
        self.cabinet.state = State::Unknown;
        if gone {
            let files = std::mem::take(&mut self.cabinet.there);
            self.effects.push(Effect::DropArt(files.iter().map(|file| file_of(file)).collect()));
            let round = self.cabinet.round;
            self.cabinet = Cabinet { round, ..Cabinet::default() };
        }
    }

    /// The window is new, and with the old one went the answers.
    pub(crate) fn forget_badge_questions(&mut self) {
        self.cabinet.flying.clear();
        if self.cabinet.state == State::Asking {
            self.cabinet.state = State::Unknown;
        }
    }

    pub(crate) fn open_badges(&self) -> &[Badge] {
        self.cabinet.game.and_then(|game| self.cabinet.badges.get(&game)).map_or(&[], Vec::as_slice)
    }

    fn open_progress(&self) -> Option<&Progress> {
        let game = self.cabinet.game?;
        self.trophies.games.iter().find(|progress| progress.id == game)
    }

    /// The badge that is chosen, on either page.
    pub(crate) fn chosen_badge(&self) -> Option<&Badge> {
        match self.spot {
            Spot::Unlock(index) => self.trophies.latest.get(index),
            Spot::Badge(index) => self.open_badges().get(index),
            _ => None,
        }
    }

    pub(crate) fn chosen_progress(&self) -> Option<&Progress> {
        match self.spot {
            Spot::Trophies(index) => self.trophies.games.get(index),
            _ => self.open_progress(),
        }
    }

    fn open_trophy_game(&mut self, game: u32, now: f64) {
        self.sound(Sound::Select);
        (self.cabinet.game, self.cabinet.top) = (Some(game), 0);
        self.cabinet.turn(now);
        self.spot = if self.open_badges().is_empty() { Spot::Back } else { Spot::Badge(0) };
        if !self.cabinet.badges.contains_key(&game) {
            self.ask_badges(game);
        }
        self.want_badges(now);
        self.animate(now, 0.9);
    }

    pub(crate) fn ask_badges(&mut self, game: u32) {
        let Some(account) = &self.account else { return };
        self.cabinet.asked = game;
        self.cabinet.round += 1;
        self.cabinet.state = State::Asking;
        let url = account.page_url(game);
        self.effects.push(Effect::Ask { round: self.cabinet.round, part: PAGE, url });
    }

    pub(crate) fn badges_answered(&mut self, round: u32, status: u16, body: &str, now: f64) {
        if round != self.cabinet.round || self.cabinet.state != State::Asking {
            return;
        }
        let game = self.cabinet.asked;
        match page_of(game, status, body) {
            Ok(badges) => {
                self.cabinet.state = State::Ready;
                self.cabinet.badges.insert(game, badges);
                if self.panel == Panel::Trophies {
                    self.cabinet.turn(now);
                    self.cabinet.top = 0;
                    let none = self.open_badges().is_empty();
                    self.spot = if none { Spot::Back } else { Spot::Badge(0) };
                    self.want_badges(now);
                }
                self.company_badges(game, now);
            }
            Err(why) => self.cabinet.state = State::Failed(why),
        }
        self.animate(now, 0.9);
    }

    /// More of the first page is known.
    pub(crate) fn trophies_came(&mut self, now: f64) {
        self.company_known(now);
        if self.panel != Panel::Trophies || self.cabinet.game.is_some() {
            return;
        }
        if self.trophies.state == State::Ready {
            self.cabinet.turn(now);
            if matches!(self.spot, Spot::Again) {
                self.spot = self.first_trophy();
            }
            self.cabinet.chosen = Some(self.spot);
        }
        self.want_badges(now);
        self.animate(now, 0.9);
    }

    /// Asks for the pictures of the open page, in the order in which they stand there.
    fn want_badges(&mut self, now: f64) {
        let mut wanted: Vec<String> = Vec::new();
        if self.cabinet.game.is_some() {
            wanted.extend(self.open_badges().iter().filter_map(|badge| badge.picture.clone()));
            wanted.extend(self.open_progress().and_then(|game| game.icon.clone()));
        } else {
            let latest = self.trophies.latest.iter().take(SHELF);
            wanted.extend(latest.filter_map(|badge| badge.picture.clone()));
            wanted.extend(self.trophies.games.iter().filter_map(|game| game.icon.clone()));
        }
        self.want_pictures(wanted, now);
    }

    pub(crate) fn want_pictures(&mut self, wanted: Vec<String>, now: f64) {
        let cabinet = &self.cabinet;
        let new = |picture: &String| {
            !cabinet.there.contains(picture) && !cabinet.flying.values().any(|one| one == picture)
        };
        self.cabinet.waiting = wanted.into_iter().filter(new).collect();
        self.fetch_badges(now);
    }

    fn fetch_badges(&mut self, now: f64) {
        let seen = self.panel == Panel::Trophies || self.view == View::Playing;
        while self.cabinet.flying.len() < LANES && seen {
            let Some(picture) = self.cabinet.waiting.pop_front() else { break };
            if self.cabinet.flying.values().any(|one| *one == picture) {
                continue;
            }
            let id = self.next_question();
            let url = format!("https://media.retroachievements.org/{picture}.png");
            let file = Some(file_of(&picture));
            self.cabinet.flying.insert(id, picture);
            self.effects.push(Effect::Fetch {
                id,
                url,
                key: None,
                reading: Reading::File,
                file,
                room: 0,
            });
        }
        self.animate(now, 0.05);
    }

    /// Takes a picture that was asked for here. Returns whether it was one.
    pub(crate) fn badge_fetched(&mut self, id: u32, answer: &Answer, now: f64) -> bool {
        let Some(picture) = self.cabinet.flying.remove(&id) else { return false };
        if matches!(answer, Answer::Saved) {
            self.cabinet.there.insert(picture);
        }
        self.fetch_badges(now);
        true
    }

    /// A badge or the icon of a game, once it is there.
    pub(crate) fn badge_image(&mut self, picture: &str) -> Option<Arc<Image>> {
        if !self.cabinet.there.contains(picture) {
            return None;
        }
        let uri = format!("{}{}", self.art_root, file_of(picture));
        self.art.get(&format!("badge:{picture}"), || (Source::Uri(uri), None, PIXELS))
    }

    /// The buttons that only this page has. Returns whether it was one of them.
    pub(crate) fn cabinet_button(&mut self, button: Button, now: f64) -> bool {
        use Button::{Down, L1, Left, R1, Right, Up, X};
        let games = self.trophies.games.len();
        let badges = self.open_badges().len();
        let next = match (button, self.spot) {
            (X, _) => {
                self.use_cabinet(Spot::Again, now);
                return true;
            }
            (Down, Spot::Trophies(index)) if index + 1 < games => Spot::Trophies(index + 1),
            (Up, Spot::Trophies(index)) if index > 0 => Spot::Trophies(index - 1),
            (Down, Spot::Unlock(_)) if games > 0 => Spot::Trophies(self.cabinet.top),
            (Up, Spot::Again | Spot::Keeper | Spot::Website) if games > 0 => {
                Spot::Trophies(games - 1)
            }
            (Down, Spot::Badge(index)) if index / COLUMNS < badges.saturating_sub(1) / COLUMNS => {
                Spot::Badge((index + COLUMNS).min(badges.saturating_sub(1)))
            }
            (Up, Spot::Badge(index)) if index >= COLUMNS => Spot::Badge(index - COLUMNS),
            (Left, Spot::Badge(index)) if index > 0 => Spot::Badge(index - 1),
            (Right, Spot::Badge(index)) if index + 1 < badges => Spot::Badge(index + 1),
            (R1, Spot::Badge(index)) => {
                Spot::Badge((index + COLUMNS * ROWS).min(badges.saturating_sub(1)))
            }
            (L1, Spot::Badge(index)) => Spot::Badge(index.saturating_sub(COLUMNS * ROWS)),
            _ => return false,
        };
        self.spot = next;
        self.follow_badge(now);
        self.sound(Sound::Move);
        true
    }

    /// The choice moved, so the page shows it and the upper screen tells about it.
    pub(crate) fn follow_badge(&mut self, now: f64) {
        self.cabinet.moved = now;
        self.cabinet.before = self.cabinet.chosen.replace(self.spot);
        self.cabinet.from = self.cabinet.top;
        let (line, lines) = match self.spot {
            Spot::Trophies(index) => (index, LINES),
            Spot::Badge(index) => (index / COLUMNS, ROWS),
            _ => return self.animate(now, 0.3),
        };
        self.cabinet.top = self.cabinet.top.clamp((line + 1).saturating_sub(lines), line);
        self.animate(now, 0.3);
    }

    pub(crate) fn use_cabinet(&mut self, spot: Spot, now: f64) {
        match spot {
            Spot::Unlock(index) => {
                let game = self.trophies.latest.get(index).map(|badge| badge.game);
                let known = game.filter(|id| self.trophies.games.iter().any(|g| g.id == *id));
                match known {
                    Some(game) => self.open_trophy_game(game, now),
                    None => self.sound(Sound::Edge),
                }
            }
            Spot::Trophies(index) => {
                if let Some(game) = self.trophies.games.get(index).map(|game| game.id) {
                    self.open_trophy_game(game, now);
                }
            }
            Spot::Badge(_) => {
                self.follow_badge(now);
                self.sound(Sound::Move);
            }
            Spot::Again => {
                self.sound(Sound::Select);
                if let Some(game) = self.cabinet.game {
                    self.ask_badges(game);
                    return self.animate(now, 0.1);
                }
                // An answer that got lost never blocks the next question.
                self.trophies.state = State::Unknown;
                self.ask_trophies(now);
            }
            Spot::Keeper => {
                self.sound(Sound::Select);
                self.open_menu(Menu::Trophies, now);
            }
            Spot::Website => self.effects.push(Effect::OpenAny(Any::Achievements)),
            _ => {}
        }
    }

    /// Goes from a game back to all of them. Returns whether there was one.
    pub(crate) fn leave_badges(&mut self, now: f64) -> bool {
        let Some(game) = self.cabinet.game.take() else { return false };
        if self.cabinet.state == State::Asking {
            self.cabinet.round += 1;
            self.cabinet.state = State::Unknown;
        }
        let place = self.trophies.games.iter().position(|progress| progress.id == game);
        self.spot = place.map_or(Spot::Again, Spot::Trophies);
        self.cabinet.top = 0;
        self.follow_badge(now);
        self.cabinet.turn(now);
        self.cabinet.chosen = Some(self.spot);
        self.want_badges(now);
        self.animate(now, 0.9);
        true
    }

    /// When something happened, from what the server calls it.
    pub(crate) fn when(&self, day: Option<i64>) -> String {
        day.map(|day| diary::ago(day.min(self.status.day), self.status.day)).unwrap_or_default()
    }
}

impl App {
    pub(crate) fn is_asking_badges(&self) -> bool {
        self.cabinet.state == State::Asking
    }

    pub(crate) fn badges_of(&self, game: u32) -> &[Badge] {
        self.cabinet.badges.get(&game).map_or(&[], Vec::as_slice)
    }
}

/// A badge or an icon, or an empty place until the picture is there.
fn badge(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    picture: Option<&str>,
    rect: Rect,
    much: f32,
) {
    self::picture(app, p, desk.t, picture, rect, much);
}

/// The same for a page that isn't a room.
pub(crate) fn picture(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    picture: Option<&str>,
    rect: Rect,
    much: f32,
) {
    let round = rect.w * 0.17;
    let image = picture.and_then(|picture| app.badge_image(picture));
    match (picture, image) {
        (Some(picture), Some(image)) => {
            p.tilted_art(&format!("badge:{picture}"), Some(&image), rect, round, 0.0, much);
        }
        _ => {
            p.fill(rect, round, t.panel.mix(t.edge, 0.5).alpha(0.9 * much));
            let half = 0.23 * rect.w;
            let (x, y) = rect.center();
            let sign = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
            p.icon(&data::LINE_TROPHY, sign, t.muted.alpha(0.6 * much));
        }
    }
}

/// How much of a game is done. A finished one is gold.
fn bar(p: &mut Painter, desk: &Desk, rect: Rect, share: f32, grown: f32) {
    let t = desk.t;
    p.fill(rect, rect.h / 2.0, t.edge.mix(t.muted, 0.12));
    if share > 0.0 {
        let color = if share >= 1.0 { GOLD } else { t.accent };
        let wide = (rect.w * share * grown).max(rect.h);
        p.gradient(Rect { w: wide, ..rect }, rect.h / 2.0, color.mix(Color::WHITE, 0.22), color);
    }
}

pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    let calm = app.prefs.reduced_motion;
    let since = if calm { 10.0 } else { (now - app.cabinet.since) as f32 };
    let moved = if calm { 1.0 } else { ease_out(((now - app.cabinet.moved) / 0.24) as f32) };
    if app.cabinet.game.is_some() {
        let y = y + 14.0 * desk.c * (1.0 - ease_out(since / 0.3));
        page(app, p, desk, (x, y), spots, (since, moved));
    } else {
        overview(app, p, desk, (x, y), spots, (since, moved));
    }
    if let Some((rect, _)) = spots.iter().find(|(_, spot)| *spot == Spot::Back) {
        desk.back(p, *rect);
    }
}

fn overview(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    (since, moved): (f32, f32),
) {
    use Align::{Center, Left};
    let (t, c) = (desk.t, desk.c);
    let end = p.text(16.0 * c, x + 14.0 * c, y + 35.0 * c, Left, t.ink, "Achievements");
    let points = app.trophies.points + app.trophies.softcore;
    if points > 0 {
        let text = format!("{} points", thousands(points));
        let px = 12.0 * c;
        let wide = p.fonts.width(px.round(), &text) + 37.0 * c;
        let pill = Rect::new(x + 14.0 * c + end + 12.0 * c, y + 17.0 * c, wide, 25.0 * c);
        p.fill(pill, pill.h / 2.0, t.panel);
        p.stroke(pill, pill.h / 2.0, 0.9 * c, t.edge);
        let sign = Rect::new(pill.x + 6.0 * c, pill.y, 18.0 * c, pill.h);
        desk.icon(p, sign, &data::LINE_TROPHY, 15.0, GOLD.mix(Color::BLACK, 0.1));
        let line = Rect::new(pill.x + 27.0 * c, pill.y, wide - 30.0 * c, pill.h);
        p.text_fit(px, line, Left, t.ink, &text);
    }
    // The shelf with the newest badges.
    let stand = y + STAND * c;
    let chosen =
        spots.iter().find(|(_, spot)| *spot == app.spot && matches!(spot, Spot::Unlock(_)));
    let glow = chosen.map(|(rect, _)| (rect.center().0, t.accent, moved));
    shelf::plank(p, (t, c), 0.0, (stand, 13.0 * c), glow);
    let mut name = None;
    for (rect, spot) in spots {
        let Spot::Unlock(index) = *spot else { continue };
        let Some(one) = app.trophies.latest.get(index).cloned() else { continue };
        let own = desk.spot == *spot;
        let (fall, hit, shown) = shelf::landed((since - 0.055 * index as f32) / 0.42);
        let up = if own { moved } else { 0.0 };
        shelf::shadow(p, t, c, (rect.center().0, stand), rect.w, (up + 2.0 * fall, shown));
        let grown = rect.w * (1.0 + 0.14 * up);
        let high = grown * (1.0 - 0.07 * hit);
        let place = Rect::new(
            rect.center().0 - grown / 2.0,
            stand - high - (5.0 * up + 46.0 * fall) * c,
            grown,
            high,
        );
        if own {
            p.soft(place.inset(-2.0 * c), 10.0 * c, 9.0 * c, t.accent.alpha(0.55 * up));
        }
        badge(app, p, desk, one.picture.as_deref(), place, shown);
        if one.hard {
            p.stroke(place.inset(-0.8 * c), 0.17 * place.w, 1.8 * c, GOLD.alpha(shown));
        }
        if own {
            name = Some((rect.center().0, one.title));
        }
    }
    if let Some((middle, name)) = name {
        let room = Rect::new(0.0, 0.0, p.size.0, 0.0);
        shelf::tag(p, t, c, (middle, stand + 9.5 * c), room, &name, moved);
    }
    if app.trophies.latest.is_empty() {
        let text = match &app.trophies.state {
            State::Asking => "Asking RetroAchievements",
            State::Failed(why) => why,
            _ => "What you unlock from now on stands here",
        };
        let line = Rect::new(x + 20.0 * c, stand - 40.0 * c, 378.0 * c, 24.0 * c);
        p.text_fit(13.0 * c, line, Center, t.ink, text);
    } else if let State::Failed(why) = &app.trophies.state {
        let line = Rect::new(x + 14.0 * c, y + 40.0 * c, 300.0 * c, 16.0 * c);
        p.quiet_fit(10.6 * c, line, Left, t.ink, why);
    }
    for (rect, spot) in spots {
        let own = desk.spot == *spot;
        match *spot {
            Spot::Trophies(index) => {
                let Some(game) = app.trophies.games.get(index).cloned() else { continue };
                let line = index - app.cabinet.top;
                let come = ease_out((since - 0.12 - 0.05 * line as f32) / 0.3);
                // The list glides to its new place, and what was hidden before fades in.
                let from = index as f32 - app.cabinet.from as f32;
                let glide = (from - line as f32).clamp(-1.0, 1.0) * (1.0 - moved);
                let hidden = !(0.0..LINES as f32).contains(&from);
                let shown = come * if hidden { moved } else { 1.0 };
                let rect = rect.offset(0.0, (12.0 * (1.0 - come) + 56.0 * glide) * c);
                let up = match own {
                    true => moved,
                    false if app.cabinet.before == Some(*spot) => 1.0 - moved,
                    false => 0.0,
                };
                progress_line(app, p, desk, rect, &game, (own, up, shown));
            }
            Spot::Again | Spot::Keeper | Spot::Website => {
                let ink = desk.key(p, *rect, *spot, false);
                let label = match spot {
                    Spot::Again if app.trophies.state == State::Asking => "Asking",
                    Spot::Again => "Look again (X)",
                    Spot::Keeper => "Account",
                    _ => "Website",
                };
                p.text_fit(12.4 * c, *rect, Center, ink, label);
            }
            _ => {}
        }
    }
    let games = app.trophies.games.len();
    if games > LINES {
        // How far down the list is.
        let track = Rect::new(x + 410.0 * c, y + 148.0 * c, 3.0 * c, 158.0 * c);
        p.fill(track, 1.5 * c, t.edge);
        let high = track.h * LINES as f32 / games as f32;
        let top = track.y + track.h * app.cabinet.top as f32 / games as f32;
        p.fill(Rect { y: top, h: high, ..track }, 1.5 * c, t.muted);
    }
}

fn progress_line(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    rect: Rect,
    game: &Progress,
    (own, up, come): (bool, f32, f32),
) {
    use Align::{Center, Left, Right};
    let (t, c) = (desk.t, desk.c);
    let round = 13.0 * c;
    desk.ring(p, rect, round, if own { up } else { 0.0 });
    p.fill(rect, round, t.panel.alpha(0.92 * come));
    p.fill(rect, round, t.accent.alpha(up * come));
    if !own {
        p.stroke(rect, round, 0.9 * c, t.edge.alpha(come));
    }
    let art = Rect::new(rect.x + 6.0 * c, rect.y + 5.0 * c, 40.0 * c, 40.0 * c);
    badge(app, p, desk, game.icon.as_deref(), art, come);
    let (ink, soft) = (t.ink.mix(t.on_accent, up), t.muted.mix(t.on_accent, up));
    let left = art.x + 50.0 * c;
    let room = rect.x + rect.w - 12.0 * c - left;
    let count = format!("{} of {}", game.got, game.of);
    let long = p.fonts.width((12.2 * c).round(), &count) + 4.0 * c;
    let head = Rect::new(left, rect.y + 5.0 * c, room, 18.0 * c);
    p.text_fit(
        13.2 * c,
        Rect { w: room - long - 8.0 * c, ..head },
        Left,
        ink.alpha(come),
        &game.title,
    );
    p.text_fit(12.2 * c, head, Right, ink.alpha(come), &count);
    // A finished game wears its medal, and one that is nearly there says how many are missing.
    let share = game.share();
    let word = match game.of.saturating_sub(game.got) {
        _ if game.of == 0 => "No achievements".to_owned(),
        0 => "Mastered".to_owned(),
        1 => "Only 1 left".to_owned(),
        left if share >= 0.8 => format!("Only {left} left"),
        _ => game.console.clone(),
    };
    let foot = Rect::new(left, rect.y + 25.0 * c, room, 17.0 * c);
    let medal = share >= 0.8;
    let long = (p.fonts.width((10.6 * c).round(), &word) + 14.0 * c).min(130.0 * c);
    let tag = Rect::new(foot.x + foot.w - long, foot.y + 0.5 * c, long, 16.0 * c);
    if medal {
        p.fill(tag, tag.h / 2.0, GOLD.alpha(come));
        p.text_fit(10.6 * c, tag, Center, Color::hex(0x3b2500).alpha(come), &word);
    } else {
        p.quiet_fit(10.6 * c, tag, Right, soft.alpha(come), &word);
    }
    let line = Rect::new(foot.x, foot.y + 5.4 * c, foot.w - 142.0 * c, 6.4 * c);
    if up > 0.5 {
        // The accent is behind it, so the bar is light.
        p.fill(line, line.h / 2.0, t.on_accent.alpha(0.28 * come));
        let color = if share >= 1.0 { GOLD } else { t.on_accent };
        let wide = (line.w * share).max(line.h);
        p.fill(Rect { w: wide, ..line }, line.h / 2.0, color.alpha(come));
    } else if come > 0.05 {
        bar(p, desk, line, share, come);
    }
}

fn page(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    (since, moved): (f32, f32),
) {
    use Align::{Center, Left, Right};
    let (t, c) = (desk.t, desk.c);
    let Some(game) = app.open_progress().cloned() else { return };
    let come = ease_out(since / 0.3);
    let ink = t.ink.alpha(come);
    let art = Rect::new(x + 14.0 * c, y + 11.0 * c, 44.0 * c, 44.0 * c);
    badge(app, p, desk, game.icon.as_deref(), art, come);
    let left = art.x + 54.0 * c;
    let head = Rect::new(left, y + 11.0 * c, 246.0 * c, 23.0 * c);
    p.text_fit(16.0 * c, head, Left, ink, &game.title);
    let line = format!("{}, {} of {}", game.console, game.got, game.of);
    p.quiet_fit(11.4 * c, Rect::new(left, y + 34.0 * c, 246.0 * c, 18.0 * c), Left, ink, &line);
    let track = Rect::new(x + 14.0 * c, y + 64.0 * c, 390.0 * c, 7.0 * c);
    bar(p, desk, track, game.share(), ease_out(since / 0.6));
    let badges = app.open_badges().len();
    if badges == 0 {
        let text = match &app.cabinet.state {
            State::Failed(why) => why,
            State::Ready => "This game has no achievements yet.",
            _ => "Getting the badges",
        };
        let line = Rect::new(x + 14.0 * c, y + 170.0 * c, 390.0 * c, 24.0 * c);
        p.text_fit(13.0 * c, line, Center, ink, text);
    }
    let mut last = None;
    for (rect, spot) in spots {
        let Spot::Badge(index) = *spot else { continue };
        if desk.spot == *spot {
            last = Some((*rect, index));
            continue;
        }
        one_badge(app, p, desk, *rect, (index, 0.0), since);
    }
    // The chosen one is in front of its neighbors.
    if let Some((rect, index)) = last {
        one_badge(app, p, desk, rect, (index, moved), since);
    }
    let Some(one) = app.chosen_badge().cloned() else { return };
    let foot = Rect::new(x + 11.0 * c, y + 299.0 * c, 396.0 * c, 53.0 * c);
    p.fill(foot, 14.0 * c, t.panel.alpha(0.95 * come));
    p.stroke(foot, 14.0 * c, 0.9 * c, t.edge.alpha(come));
    let inside = Rect::new(foot.x + 13.0 * c, foot.y + 6.0 * c, foot.w - 26.0 * c, 20.0 * c);
    let points = if one.points == 1 { "1 point".into() } else { format!("{} points", one.points) };
    let long = p.fonts.width((12.0 * c).round(), &points) + 8.0 * c;
    p.text_fit(13.4 * c, Rect { w: inside.w - long, ..inside }, Left, ink, &one.title);
    p.text_fit(12.0 * c, inside, Right, ink, &points);
    p.quiet_fit(11.4 * c, inside.offset(0.0, 20.0 * c), Left, t.muted.alpha(come), &one.about);
}

fn one_badge(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    rect: Rect,
    (index, up): (usize, f32),
    since: f32,
) {
    let (t, c) = (desk.t, desk.c);
    let Some(one) = app.open_badges().get(index).cloned() else { return };
    let line = (index / COLUMNS - app.cabinet.top.min(index / COLUMNS)) + index % COLUMNS;
    let (_, hit, shown) = shelf::landed((since - 0.028 * line as f32) / 0.34);
    let place = rect.scaled((0.8 + 0.2 * shown) * (1.0 + 0.16 * up + 0.05 * hit));
    let round = 0.17 * place.w;
    p.soft(
        place.offset(0.0, (1.6 + 2.0 * up) * c),
        round,
        (4.0 + 5.0 * up) * c,
        Color::BLACK.alpha(0.3 * shown),
    );
    if up > 0.0 {
        p.fill(place.inset(-2.6 * c * up), round + 2.6 * c * up, t.accent);
    }
    let much = if one.day.is_some() { shown } else { 0.82 * shown };
    badge(app, p, desk, one.picture.as_deref(), place, much);
    if one.hard && up == 0.0 {
        p.stroke(place.inset(-0.6 * c), round, 1.7 * c, GOLD.alpha(shown));
    }
}

/// A number with a comma before every three digits.
pub(crate) fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// What the upper screen says next to the page: a picture, a title, a text and some facts.
pub(crate) fn told(app: &App) -> Option<(Option<String>, String, String, Vec<String>)> {
    if let Some(badge) = app.chosen_badge() {
        let mut facts = vec![if badge.points == 1 {
            "1 point".to_owned()
        } else {
            format!("{} points", badge.points)
        }];
        if badge.day.is_some() {
            let mode = if badge.hard { ", hardcore" } else { "" };
            facts.push(format!("Unlocked {}{mode}", app.when(badge.day)));
        }
        if let Some(share) = badge.share {
            facts.push(if share < 0.01 {
                "Fewer than 1% of players have it".to_owned()
            } else {
                format!("{:.0}% of players have it", 100.0 * share)
            });
        }
        let text = match badge.game_title.as_str() {
            "" => badge.about.clone(),
            game => format!("{} From {game}.", badge.about),
        };
        return Some((badge.picture.clone(), badge.title.clone(), text, facts));
    }
    let game = app.chosen_progress()?;
    let mut facts = vec![format!("{} of {}", game.got, game.of)];
    if game.hard > 0 {
        facts.push(format!("{} in hardcore", game.hard));
    }
    if game.day.is_some() {
        facts.push(format!("Played {}", app.when(game.day)));
    }
    Some((game.icon.clone(), game.title.clone(), game.console.clone(), facts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_have_plain_file_names() {
        assert_eq!(file_of("Badge/66952_lock"), "badge-66952_lock.webp");
        assert_eq!(file_of("Images/067895"), "badge-i067895.webp");
        assert_eq!(thousands(1_234_567), "1,234,567");
        assert_eq!(thousands(999), "999");
    }
}

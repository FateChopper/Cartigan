//! Everything about one game: a page with its description, facts and pictures, whose upper screen
//! shows the chosen picture or the video large, and prints that stand beside a game that rests on
//! the upper screen. What it shows comes from [`crate::details`].

use std::sync::Arc;

use crate::app::{App, Effect, Panel, Screen, Tab, View};
use crate::art::{Image, Source};
use crate::audio::Sound;
use crate::draw::side_room;
use crate::geometry::{Mat4, Rect};
use crate::layout;
use crate::paint::{ART_CELL, Align, Matter, Paint, Painter, Soft};
use crate::prefs::Motion;
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::stage::{self, Piece};
use crate::theme::Color;
use crate::tween::{ease_out, mix, phase};

/// Largest size of a picture on the upper screen, and of a print.
const LARGE: (u32, u32) = (1408, 1024);
const PRINT: (u32, u32) = (640, 512);
/// Seconds that a game rests before its prints come out, and before its video plays.
const RESTS: f64 = 0.8;
const PLAYS: f64 = 2.4;
const COMES: f64 = 0.5;
/// How far the prints stand from the middle, and the room for one.
const ASIDE: f32 = 222.0;
const ROOM: (f32, f32) = (176.0, 128.0);
const RIM: f32 = 6.0;
/// The picture on the page's upper screen: its middle and its room.
const FRAME: (f32, f32, f32, f32) = (350.5, 163.0, 440.0, 250.0);
/// Free units that a picture keeps at both sides on a narrow stage.
const BORDER: f32 = 14.0;
/// Lines of the description that fit on the page.
const LINES: usize = 8;
/// Pictures in the strip.
pub(crate) const STRIP: usize = 5;

/// A video that Android plays over a part of the upper screen, without sound and in a loop.
#[derive(Debug, Clone, PartialEq)]
pub struct Film {
    pub uri: String,
    /// Left, top, width and height in shares of the upper screen.
    pub place: [f32; 4],
    /// Its corners, as a share of its height.
    pub round: f32,
}

#[derive(Debug, Default)]
pub(crate) struct About {
    /// The chosen picture, and when it was chosen.
    pub still: usize,
    since: f64,
    /// The part of the description that shows.
    part: usize,
    /// The game whose prints are out, and since when.
    out: Option<(String, f64)>,
    told: Option<Film>,
}

/// One thing in the strip of pictures.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Item {
    Film(String),
    Still(String),
}

impl App {
    fn items(&self, index: usize) -> Vec<Item> {
        let film = self.clip_of(index).map(Item::Film);
        let stills = self.stills_of(index).into_iter().map(|still| Item::Still(still.uri));
        film.into_iter().chain(stills).take(STRIP).collect()
    }

    /// Whether the upper screen shows the pictures of the open page.
    pub(crate) fn shows_about(&self) -> bool {
        let any = |index: usize| {
            self.clip_of(index).is_some()
                || self.backdrop_of(index).is_some()
                || !self.shots_of(index).is_empty()
        };
        self.panel == Panel::About && self.subject().is_some_and(any)
    }

    pub(crate) fn open_about(&mut self, now: f64) {
        let Some(index) = self.subject() else { return self.sound(Sound::Edge) };
        self.about.still = 0;
        self.about.part = 0;
        self.about.since = now;
        let spot = match (self.items(index).is_empty(), self.about_of(index).is_some()) {
            (false, _) => Spot::Still(0),
            (true, true) => Spot::Text,
            (true, false) => Spot::More,
        };
        self.open_room(Panel::About, spot, now);
        self.animate(now, 0.6);
    }

    pub(crate) fn use_about(&mut self, spot: Spot, now: f64) {
        let Some(index) = self.subject() else { return };
        match spot {
            Spot::Still(place) => self.choose_still(place, now),
            Spot::Text => self.about.part += 1,
            Spot::More => return self.search_for(index, now),
            _ => {}
        }
        self.sound(Sound::Select);
        self.animate(now, 0.4);
    }

    /// The upper screen follows the frame around a picture.
    pub(crate) fn choose_still(&mut self, place: usize, now: f64) {
        if self.about.still != place {
            self.about.still = place;
            self.about.since = now;
            self.animate(now, 0.6);
        }
    }

    /// One of the shoulder buttons, which go through the pictures from anywhere.
    pub(crate) fn turn_still(&mut self, forward: bool, now: f64) {
        let count = self.subject().map_or(0, |index| self.items(index).len());
        if count < 2 {
            return self.sound(Sound::Edge);
        }
        let place = (self.about.still + if forward { 1 } else { count - 1 }) % count;
        self.spot = Spot::Still(place);
        self.choose_still(place, now);
        self.sound(Sound::Slide);
    }

    // Prints beside the game --------------------------------------------------------------------

    /// The game that rests on the upper screen with nothing in the way.
    fn resting(&self) -> Option<usize> {
        let Piece::Game(index) = self.piece else { return None };
        let page = matches!(self.view, View::Tab(Tab::Collection) | View::Inspect);
        let free = page
            && matches!(self.panel, Panel::Closed)
            && self.prefs.prints
            && self.saver.is_none()
            && !self.absent()
            && !self.has_card()
            && self.has_side_room()
            && index < self.games.len();
        free.then_some(index)
    }

    /// Whether the prints fit beside the game. A card or the row can be in their place.
    fn has_side_room(&self) -> bool {
        self.stand().is_none_or(|(place, _)| {
            let row = self.is_wide() && !self.is_card();
            !row && place.w / layout::upper(self) >= 2.0 * (ASIDE + ROOM.0 / 2.0 + RIM)
        })
    }

    /// The room for the large picture of the page, in units.
    fn frame_room(&self) -> (f32, f32) {
        let (.., w, h) = FRAME;
        let narrow =
            self.stand().map_or(w, |(place, _)| place.w / layout::upper(self) - 2.0 * BORDER);
        (w.min(narrow), h)
    }

    /// When the upper screen has to be drawn for them, if nothing else moves there.
    pub(crate) fn prints_wake(&self, now: f64) -> Option<f64> {
        self.resting()?;
        let since = now - self.changed;
        let came = self.about.out.as_ref().map_or(f64::INFINITY, |(_, at)| now - at);
        if came < COMES {
            return Some(now);
        }
        let due = [RESTS, PLAYS].into_iter().find(|at| since < *at)?;
        Some(self.changed + due + 0.01)
    }

    fn plays_films(&self) -> bool {
        !self.prefs.reduced_motion && self.prefs.motion != Motion::Still
    }

    /// The video on the right print, once the game rested for a while.
    fn film_beside(&self, now: f64) -> Option<String> {
        let index = self.resting()?;
        let out = self.about.out.as_ref().is_some_and(|(game, _)| *game == self.games[index].id);
        let due = out && now - self.changed >= PLAYS && self.plays_films();
        self.clip_of(index).filter(|_| due)
    }

    /// Tells Android what to play and where, or that it has to stop.
    pub(crate) fn sync_film(&mut self) {
        let now = self.clock;
        let film = self.wanted_film(now);
        if film != self.about.told {
            self.about.told.clone_from(&film);
            self.effects.push(Effect::Film(film));
        }
    }

    fn wanted_film(&self, now: f64) -> Option<Film> {
        if self.absent() || self.saver.is_some() || self.strip_open() || !self.has_arrived() {
            return None;
        }
        let size = self.size(Screen::Upper);
        let u = layout::upper(self);
        let stage = self.stand().map_or(Rect::new(0.0, 0.0, size.0, size.1), |(place, _)| place);
        let place = |(x, y): (f32, f32), (w, h): (f32, f32)| {
            let (left, top) = stage::corner_of(stage, u);
            let (x, y) = (x - w / 2.0 + left, y - h / 2.0 + top);
            [x * u / size.0, y * u / size.1, w * u / size.0, h * u / size.1]
        };
        if self.panel == Panel::About {
            let items = self.items(self.subject()?);
            let Item::Film(uri) = items.get(self.about.still)? else { return None };
            let (x, y, ..) = FRAME;
            let (w, h) = within((16.0, 9.0), self.frame_room());
            // The page comes first, and a finger that only passes by starts nothing.
            return (now - self.about.since > 0.5).then(|| Film {
                uri: uri.clone(),
                place: place((x, y), (w, h)),
                round: 12.0 / h,
            });
        }
        let uri = self.film_beside(now)?;
        let (w, h) = within((16.0, 9.0), ROOM);
        let middle = (stage::GAME.0 + ASIDE, stage::SHELF - h / 2.0 - RIM);
        Some(Film { uri, place: place(middle, (w, h)), round: 7.0 / h })
    }

    /// The window is new, and the video went with the old one.
    pub fn forget_film(&mut self) {
        self.about.told = None;
    }

    fn still_art(&mut self, uri: &str, max: (u32, u32), name: &str) -> Option<Arc<Image>> {
        self.art.get(&format!("large:{name}:{uri}"), || (Source::Uri(uri.to_owned()), None, max))
    }
}

/// The largest size of a shape that fits into a room.
fn within((w, h): (f32, f32), room: (f32, f32)) -> (f32, f32) {
    let scale = (room.0 / w).min(room.1 / h);
    (w * scale, h * scale)
}

fn shape_of(image: &Image) -> (f32, f32) {
    // Old consoles stretched their pictures to the shape of a TV.
    let (w, h) = (image.width as f32, image.height as f32);
    if image.height <= 300 && (1.0..1.25).contains(&(w / h)) && image.width >= 240 {
        (4.0, 3.0)
    } else {
        (w, h)
    }
}

/// Two prints that stand on the shelf beside a game that rests there.
pub(crate) fn prints(app: &mut App, p: &mut Painter, u: f32, now: f64) {
    let Some(index) = app.resting().filter(|_| now - app.changed >= RESTS) else { return };
    let (left, top) = stage::corner(p, u);
    let film = app.clip_of(index).filter(|_| app.plays_films());
    let shots = app.shots_of(index);
    let mut sides: Vec<(f32, Option<String>)> = Vec::new();
    match (&film, &shots[..]) {
        (None, []) => return,
        (None, [only]) => sides.push((1.0, Some(only.clone()))),
        (None, [one, two, ..]) => {
            sides.extend([(-1.0, Some(one.clone())), (1.0, Some(two.clone()))])
        }
        (Some(_), []) => sides.push((1.0, app.backdrop_of(index))),
        (Some(_), [only]) => sides.push((1.0, Some(only.clone()))),
        (Some(_), [one, two, ..]) => {
            sides.extend([(-1.0, Some(one.clone())), (1.0, Some(two.clone()))]);
        }
    }
    let mut ready = Vec::new();
    for (side, uri) in &sides {
        let image = uri.as_ref().and_then(|uri| app.still_art(uri, PRINT, "print"));
        // Without a picture, there is still the video.
        if image.is_some() || (film.is_some() && *side > 0.0 && uri.is_none()) {
            ready.push((*side, image));
        }
    }
    if ready.is_empty() {
        return;
    }
    let id = &app.games[index].id;
    let still = app.prefs.reduced_motion;
    if app.about.out.as_ref().is_none_or(|(game, _)| game != id) {
        app.about.out = Some((id.clone(), if still { f64::MIN } else { now }));
        app.animate_screen(Screen::Upper, now, COMES + 0.1);
    }
    let since = app.about.out.as_ref().map_or(0.0, |(_, at)| now - at);
    let come = ease_out((since / COMES) as f32);
    let flat = if film.is_some() { phase((now - app.changed) as f32, 1.7, 2.3) } else { 0.0 };
    let camera = stage::camera(p, u);
    for (slot, (side, image)) in ready.into_iter().enumerate() {
        let films = film.is_some() && side > 0.0;
        let shape =
            if films { (16.0, 9.0) } else { image.as_ref().map_or((16.0, 9.0), |i| shape_of(i)) };
        let (w, h) = within(shape, ROOM);
        let x = stage::GAME.0 + side * mix(70.0, ASIDE, come);
        let y = stage::SHELF - h / 2.0 - RIM + top;
        let lean = if films { 1.0 - flat } else { 1.0 };
        let away = -50.0 * if films { lean } else { 1.0 };
        let turn = Mat4::rotate_x((-3.0 * lean).to_radians())
            * Mat4::rotate_y((-side * (17.0 * lean + 40.0 * (1.0 - come))).to_radians());
        let at = Mat4::translate(x + left, y, away) * turn;
        let mut object = p.object(camera);
        object.opacity = come;
        let card = Soft {
            depth: 7.0,
            radius: 12.0,
            edge: 3.5,
            color: Color::hex(0xf4f7fa),
            gloss: 0.4,
            matter: Matter::Plastic,
            wear: 0.0,
        };
        let size = (w + 2.0 * RIM, h + 2.0 * RIM);
        let corner = at * Mat4::translate(-size.0 / 2.0, -size.1 / 2.0, 0.0);
        p.puff(&mut object, &corner, size, card);
        object.over = Some(away + 1.0);
        let spot = corner * Mat4::translate(RIM, RIM, 0.3);
        let dark = Color::hex(0x10151c);
        let paint = match &image {
            Some(image) => {
                p.picture(slot, Some(image));
                Paint::Raw {
                    layer: crate::paint::LAYER_PICTURE + slot,
                    uv: cut(image, w / h),
                    radius: 7.0,
                }
            }
            None => Paint::Fill(dark, dark, 7.0),
        };
        p.plane(&mut object, &spot, (w, h), true, paint, Color::WHITE);
        p.finish(object);
        stage::shade(p, u, x + left, (17.0 * -side * lean, 0.0), (size.0, 9.0), 0.7 * come);
    }
}

/// The part of a picture that fills a shape. A picture that is meant to be stretched stays whole.
fn cut(image: &Image, aspect: f32) -> [f32; 4] {
    let (w, h) = shape_of(image);
    let own = w / h;
    if own > aspect {
        let trim = (1.0 - aspect / own) / 2.0;
        [trim, 0.0, 1.0 - trim, 1.0]
    } else {
        let trim = (1.0 - own / aspect) / 2.0;
        [0.0, trim, 1.0, 1.0 - trim]
    }
}

// The page ------------------------------------------------------------------------------------------

/// Everything on the page that can be pressed.
pub(crate) fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 12.0, 82.0, 34.0), Spot::Back)];
    let Some(index) = app.subject() else { return all };
    if app.about_of(index).is_some() {
        all.push((at(11.0, 78.0, 396.0, 154.0), Spot::Text));
    }
    for place in 0..app.items(index).len() {
        all.push((at(11.0 + 79.6 * place as f32, 240.0, 76.0, 62.0), Spot::Still(place)));
    }
    all.push((at(11.0, 314.0, 396.0, 40.0), Spot::More));
    all
}

/// Facts in the order in which people ask for them.
pub(crate) fn facts(app: &App, index: usize) -> Vec<String> {
    let own = |text: Option<&str>| text.map(str::to_owned);
    let rating = app.rating_of(index).map(|share| format!("{share}% like it"));
    let all = [
        app.released(index),
        own(app.developer_of(index)),
        own(app.genre_of(index)),
        app.players_of(index),
        rating,
    ];
    all.into_iter().flatten().collect()
}

pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
) {
    use Align::{Center, Left, Right};
    let (t, c) = (desk.t, desk.c);
    let Some(index) = app.subject() else { return };
    let name = p.fonts.fit((17.0 * c).round(), &app.names[index], 300.0 * c);
    p.text(17.0 * c, x + 14.0 * c, y + 35.0 * c, Left, t.ink, &name);
    let line = Rect::new(x + 14.0 * c, y + 52.0 * c, 390.0 * c, 18.0 * c);
    p.quiet_fit(12.0 * c, line, Left, t.muted, &facts(app, index).join(", "));
    let text = app.about_of(index).map(str::to_owned);
    let items = app.items(index);
    if text.is_none() {
        let line = Rect::new(x + 40.0 * c, y + 136.0 * c, 338.0 * c, 20.0 * c);
        p.quiet_fit(13.0 * c, line, Center, t.muted, "Nobody told anything about this game yet.");
    }
    if items.is_empty() {
        let line = Rect::new(x + 40.0 * c, y + 260.0 * c, 338.0 * c, 20.0 * c);
        p.quiet_fit(12.0 * c, line, Center, t.muted, "No pictures from the game yet");
    }
    let running = app.scraper.running;
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Text => {
                let chosen = desk.spot == *spot;
                if chosen {
                    desk.ring(p, *rect, 14.0 * c);
                }
                p.fill(*rect, 14.0 * c, t.panel);
                p.stroke(*rect, 14.0 * c, 0.9 * c, t.edge);
                // A short text is larger, so it doesn't look lost.
                let text = text.as_deref().unwrap_or("");
                let large = p.fonts.wrap(15.0 * c, text, 374.0 * c, LINES);
                let short = large.len() < LINES - 1;
                let (px, step) = if short { (15.0, 18.6) } else { (12.4, 14.9) };
                let rows = if short { large } else { p.fonts.wrap(px * c, text, 374.0 * c, 80) };
                let parts = rows.len().div_ceil(LINES).max(1);
                app.about.part %= parts;
                // A long text goes on when it's pressed.
                let first = app.about.part * LINES;
                for (row, line) in rows.iter().skip(first).take(LINES).enumerate() {
                    let base = rect.y + (5.0 + px + step * row as f32) * c;
                    p.quiet(px * c, rect.x + 11.0 * c, base, Left, t.ink, line);
                }
                let low = Rect::new(
                    rect.x + 11.0 * c,
                    rect.y + rect.h - 18.0 * c,
                    rect.w - 22.0 * c,
                    14.0 * c,
                );
                if let Some(author) = app.author_of(index) {
                    p.quiet_fit(10.0 * c, low, Left, t.muted, &format!("From {author}"));
                }
                if parts > 1 {
                    let place = format!("{} of {parts}", app.about.part + 1);
                    p.quiet_fit(10.0 * c, low, Right, t.muted, &place);
                }
            }
            Spot::Still(place) => {
                let Some(item) = items.get(place) else { continue };
                let round = 10.0 * c;
                if desk.spot == *spot {
                    desk.ring(p, *rect, round);
                }
                p.fill(*rect, round, Color::hex(0x10151c));
                let uri = match item {
                    Item::Still(uri) => Some(uri.clone()),
                    Item::Film(_) => {
                        app.shots_of(index).into_iter().next().or_else(|| app.backdrop_of(index))
                    }
                };
                if let Some(uri) = uri {
                    let key = format!("still:{uri}");
                    let image = app.art.get(&key, || (Source::Uri(uri), None, ART_CELL));
                    let shown = if app.about.still == place { 1.0 } else { 0.72 };
                    p.art(&key, image.as_ref(), rect.inset(1.6 * c), round - 1.6 * c, shown);
                }
                if matches!(item, Item::Film(_)) {
                    let ((x, y), half) = (rect.center(), 13.0 * c);
                    let disc = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
                    p.fill(disc, half, Color::BLACK.alpha(0.55));
                    p.icon(&data::LINE_PLAY, disc.inset(6.5 * c), Color::WHITE);
                }
            }
            Spot::More => {
                let ink = desk.key(p, *rect, *spot, false);
                let label = if running { "Looking for more" } else { "Look for more online" };
                p.text_fit(14.0 * c, *rect, Center, ink, label);
            }
            _ => {}
        }
    }
}

/// The upper screen of the page: the chosen picture in front of the game's wide art. Returns
/// whether there is anything to show.
pub(crate) fn upper(app: &mut App, p: &mut Painter, u: f32, now: f64) -> bool {
    let Some(index) = app.subject() else { return false };
    let items = app.items(index);
    let Some(item) = items.get(app.about.still).or(items.first()).cloned() else { return false };
    let (w, h) = p.size;
    let (left, top) = stage::corner(p, u);
    let backdrop = app.backdrop_of(index);
    let behind = backdrop.clone().and_then(|uri| app.still_art(&uri, LARGE, "still"));
    if let Some(image) = &behind {
        // It fills the screen, and what doesn't fit hangs over the edges.
        let (iw, ih) = (image.width as f32, image.height as f32);
        let scale = (w / iw).max(h / ih);
        let whole =
            Rect::new((w - iw * scale) / 2.0, (h - ih * scale) / 2.0, iw * scale, ih * scale);
        p.page(image, whole);
    }
    let veil = Color::hex(0x070b12);
    p.gradient(Rect::new(0.0, 0.0, w, h), 0.0, veil.alpha(0.5), veil.alpha(0.86));
    let (x, y, ..) = FRAME;
    let room = app.frame_room();
    let (middle, side) = (p.stage.center().0, side_room(p, u, 90.0));
    let (uri, films) = match item {
        Item::Still(uri) => (Some(uri), false),
        Item::Film(_) => (app.shots_of(index).into_iter().next().or(backdrop), true),
    };
    let image = uri.and_then(|uri| app.still_art(&uri, LARGE, "still"));
    let shape = match &image {
        _ if films => (16.0, 9.0),
        Some(image) => shape_of(image),
        None => (16.0, 9.0),
    };
    let still = app.prefs.reduced_motion;
    let come = if still { 1.0 } else { ease_out(((now - app.about.since) / 0.35) as f32) };
    let (fw, fh) = within(shape, room);
    let camera = stage::camera(p, u);
    let mut object = p.object(camera);
    object.opacity = come;
    let grow = mix(0.94, 1.0, come);
    let corner = Mat4::translate(x + left, y + top, 0.0)
        * Mat4::scale(grow)
        * Mat4::translate(-fw / 2.0, -fh / 2.0, 0.0);
    let dark = Color::hex(0x10151c);
    let rim = Color::WHITE.alpha(0.24);
    let around = corner * Mat4::translate(-1.4, -1.4, -0.2);
    p.plane(&mut object, &around, (fw + 2.8, fh + 2.8), true, Paint::Fill(rim, rim, 13.4), rim);
    let paint = match &image {
        Some(image) => {
            p.picture(0, Some(image));
            Paint::Raw { layer: crate::paint::LAYER_PICTURE, uv: cut(image, fw / fh), radius: 12.0 }
        }
        None => Paint::Fill(dark, dark, 12.0),
    };
    p.plane(&mut object, &corner, (fw, fh), true, paint, Color::WHITE);
    let logo = app.logo_of(index).and_then(|uri| app.still_art(&uri, PRINT, "logo"));
    if let Some(image) = &logo {
        let (lw, lh) =
            within((image.width as f32, image.height as f32), (250.0_f32.min(room.0), 58.0));
        let spot = Mat4::translate(x + left - lw / 2.0, 328.0 + top - lh / 2.0, 1.0);
        p.picture(1, Some(image));
        p.plane(&mut object, &spot, (lw, lh), true, Paint::Slot(1, 0.0), Color::WHITE);
    }
    p.finish(object);
    p.foreground();
    if logo.is_none() {
        let px = 28.96 * u;
        let name = p.fonts.fit(px.round(), &app.names[index], side);
        p.text(px, middle, (top + 337.0) * u, Align::Center, Color::WHITE, &name);
    }
    let line = facts(app, index).join(", ");
    let line = p.fonts.fit((14.0 * u).round(), &line, side);
    let ink = Color::WHITE.alpha(0.8);
    p.text(14.0 * u, middle, (top + 376.0) * u, Align::Center, ink, &line);
    true
}

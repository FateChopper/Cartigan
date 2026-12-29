//! Everything about one game: a page with its description, facts and pictures, whose upper screen
//! shows the chosen picture or the video large, and prints that stand beside a game that rests on
//! the upper screen. What it shows comes from [`crate::details`].

use std::cell::RefCell;
use std::sync::Arc;

use crate::app::{App, Effect, Panel, Screen, Tab, View};
use crate::art::{Image, Source};
use crate::audio::Sound;
use crate::draw::side_room;
use crate::geometry::{Mat4, Rect};
use crate::hub;
use crate::layout;
use crate::paint::{ART_CELL, Align, Matter, PAGE_SLOT, Paint, Painter, Soft};
use crate::prefs::Motion;
use crate::rooms::{self, Spot};
use crate::sheets::Desk;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage::{self, Piece};
use crate::text::Fonts;
use crate::theme::Color;
use crate::tween::{Tween, ease_in_out, ease_out, mix, phase};

/// Largest size of a picture on the upper screen, and of a print.
const LARGE: (u32, u32) = (1920, 1440);
const PRINT: (u32, u32) = (640, 512);
/// Seconds that a game rests before its prints come out.
const RESTS: f64 = 0.8;
/// Seconds that a print is out before it turns to the front for its video, and before that plays.
const FRONT: (f64, f64) = (0.9, 1.5);
const FILM: f64 = 1.6;
const COMES: f64 = 0.5;
/// Seconds that they take to leave when the game starts or moves on.
const LEAVES: f64 = 0.28;
/// Seconds until the left print turns to the next picture, and that it takes for it.
const STAYS: f64 = 6.0;
const TURNS: f64 = 0.7;
/// How far the prints stand from the middle, and the room for one.
const ASIDE: f32 = 222.0;
const ROOM: (f32, f32) = (176.0, 128.0);
/// The same on an upper screen that is squarer and has fewer units from side to side.
const NEAR: f32 = 188.0;
const NARROW_ROOM: (f32, f32) = (124.0, 94.0);
const RIM: f32 = 6.0;
/// The picture on the page's upper screen: its middle and its room.
const FRAME: (f32, f32, f32, f32) = (449.0, 197.0, 452.0, 338.0);
/// The same on a stage that has no room for anything beside it.
const ABOVE: (f32, f32, f32, f32) = (350.5, 163.0, 440.0, 250.0);
/// The same above the page on a square screen, where the page has all the words.
const ONLY: (f32, f32, f32, f32) = (350.5, 181.0, 520.0, 296.0);
/// The logo and the facts beside the picture: where they start, and their width.
const COLUMN: (f32, f32) = (28.0, 172.0);
/// Units from side to side that both of them need.
const BOTH: f32 = 690.0;
/// Free units that a picture keeps at both sides on a narrow stage.
const BORDER: f32 = 14.0;
/// Seconds in which a picture grows to the whole screen, and in which the strip moves on.
const GROWS: f64 = 0.32;
/// The story and the strip share the page from here to there.
const TOP: f32 = 88.0;
const LOW: f32 = 354.0;
const GAP: f32 = 12.0;
/// Units from the edge of the page, and the width of what stands there.
const EDGE: f32 = 11.0;
const WIDE: f32 = 396.0;
/// Lines of the story beside the smallest strip.
const LINES: usize = 9;
/// Lowest and highest picture in the strip.
const PICTURE: (f32, f32) = (72.0, 132.0);
/// Free units around the story, and for the line below it.
const PAD: f32 = 10.0;
const FOOT: f32 = 16.0;

/// A video that Android plays over a part of the upper screen, without sound and in a loop.
#[derive(Debug, Clone, PartialEq)]
pub struct Film {
    pub uri: String,
    /// Left, top, width and height in shares of the upper screen.
    pub place: [f32; 4],
    /// Its corners, as a share of its height.
    pub round: f32,
}

#[derive(Debug)]
pub(crate) struct About {
    /// The chosen picture, and when it was chosen.
    pub still: usize,
    /// What the strip had when it was looked at last.
    seen: Vec<Item>,
    since: f64,
    /// The page of the story that shows.
    part: usize,
    /// How much of the upper screen the picture takes: 0 for its frame, 1 for everything.
    whole: Tween,
    /// How far the strip moved to the left, in units.
    strip: Tween,
    /// The story in lines, which only change with the game and the size of the screen.
    story: RefCell<Option<(StoryKey, Arc<Story>)>>,
    /// The same story for the small card during a game.
    pieces: RefCell<Option<(StoryKey, Arc<Story>)>>,
    /// The game whose prints are out, and since when.
    out: Option<(String, f64)>,
    /// The prints as they were drawn last, and since when they leave.
    beside: Vec<Print>,
    leaves: Option<f64>,
    told: Option<Film>,
}

impl Default for About {
    fn default() -> Self {
        Self {
            still: 0,
            seen: Vec::new(),
            since: 0.0,
            part: 0,
            whole: Tween::still(0.0),
            strip: Tween::still(0.0),
            story: RefCell::new(None),
            pieces: RefCell::new(None),
            out: None,
            beside: Vec::new(),
            leaves: None,
            told: None,
        }
    }
}

impl About {
    /// The prints that the last picture had.
    pub(crate) fn take_beside(&mut self) -> Vec<Print> {
        std::mem::take(&mut self.beside)
    }
}

/// The game, the length of its text, the size of the letters and the width of a line.
type StoryKey = (String, usize, [u32; 2]);

/// A picture in its frame that stands beside a game.
#[derive(Debug, Clone)]
pub(crate) struct Print {
    slot: usize,
    /// -1 for the left one and 1 for the right one.
    side: f32,
    image: Option<Arc<Image>>,
    /// Whether the video plays on it, and how far it turned to the front for that.
    films: bool,
    flat: f32,
    /// Degrees that it turned on its way to the next picture.
    flip: f32,
    /// How far it came out, from 0 to 1.
    come: f32,
}

/// A description, ready to be read.
#[derive(Debug, Default)]
struct Story {
    /// Size of the letters and height of a line, in units.
    px: f32,
    step: f32,
    pages: Vec<Vec<String>>,
}

impl Story {
    /// Lines of the longest page.
    fn rows(&self) -> usize {
        self.pages.iter().map(Vec::len).max().unwrap_or(0)
    }
}

/// Where the parts of the page are, in units.
struct Plan {
    /// Height of the story's card, if there is a story.
    card: Option<f32>,
    /// Top and height of the pictures.
    strip: (f32, f32),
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
        film.into_iter().chain(stills).collect()
    }

    fn story(&self, index: usize) -> Arc<Story> {
        let text = self.about_of(index).unwrap_or("");
        let c = layout::lower(self);
        let key = (self.games[index].id.clone(), text.len(), [c, WIDE].map(f32::to_bits));
        if let Some((_, story)) = self.about.story.borrow().as_ref().filter(|(own, _)| *own == key)
        {
            return story.clone();
        }
        let width = (WIDE - 2.0 * PAD - 4.0) * c;
        // A short text is larger, so it doesn't look lost.
        let large = pages(&self.fonts, 15.0 * c, text, width, LINES);
        let (px, step, pages) = if large.len() < 2 && large.iter().all(|page| page.len() < 7) {
            (15.0, 19.0, large)
        } else {
            (13.0, 16.2, pages(&self.fonts, 13.0 * c, text, width, LINES))
        };
        let story = Arc::new(Story { px, step, pages });
        *self.about.story.borrow_mut() = Some((key, story.clone()));
        story
    }

    /// The description in pieces of a few lines, for the card during a game.
    pub(crate) fn pieces(&self, index: usize, (px, width): (f32, f32), rows: usize) -> Vec<String> {
        let text = self.about_of(index).unwrap_or("");
        let key = (self.games[index].id.clone(), text.len(), [px, width].map(f32::to_bits));
        let mut kept = self.about.pieces.borrow_mut();
        if kept.as_ref().is_none_or(|(own, _)| *own != key) {
            let pages = pages(&self.fonts, px, text, width, rows);
            *kept = Some((key, Arc::new(Story { pages, ..Story::default() })));
        }
        let all = kept.iter().flat_map(|(_, story)| &story.pages);
        all.map(|lines| joined(lines)).collect()
    }

    /// The story takes what it needs, and the pictures grow into the rest.
    fn about_plan(&self, index: usize) -> Plan {
        let story = self.story(index);
        let foot = story.pages.len() > 1 || self.author_of(index).is_some();
        let card = (story.rows() > 0)
            .then(|| 2.0 * PAD + story.step * story.rows() as f32 + if foot { FOOT } else { 0.0 });
        let top = TOP + card.map_or(0.0, |high| high + GAP);
        Plan { card, strip: (top, (LOW - top).clamp(PICTURE.0, PICTURE.1)) }
    }

    /// Left edge and width of everything in the strip, before it moves. The last one looks for more.
    fn row(&self, index: usize) -> Vec<(f32, f32)> {
        let (_, high) = self.about_plan(index).strip;
        let mut left = EDGE;
        let shapes = self.items(index).into_iter().map(|item| match item {
            Item::Film(_) => 16.0 / 9.0,
            Item::Still(uri) if self.backdrop_of(index).as_ref() == Some(&uri) => 16.0 / 9.0,
            Item::Still(_) => 4.0 / 3.0,
        });
        let widths = shapes.map(|shape| shape * high).chain([high.max(96.0)]);
        let place = |width: f32| {
            let own = (left, width);
            left += width + 8.0;
            own
        };
        widths.map(place).collect()
    }

    /// Moves the strip so that one place in it can be seen, and a part of the next.
    fn move_strip(&mut self, place: usize, now: f64) {
        let Some(index) = self.subject() else { return };
        let row = self.row(index);
        let Some((left, width)) = row.get(place).copied() else { return };
        let most = strip_end(&row);
        let peek = 34.0;
        let was = self.about.strip.target();
        let to =
            was.max(left + width + peek - EDGE - WIDE).min(left - EDGE - peek).clamp(0.0, most);
        let time = self.seconds(GROWS);
        self.about.strip.go(now, to, time);
        self.animate(now, GROWS);
    }

    /// A finger moves the strip.
    pub(crate) fn drag_strip(&mut self, dx: f32, now: f64) {
        let Some(index) = self.subject() else { return };
        let most = strip_end(&self.row(index));
        let to = self.about.strip.at(now) - dx / layout::lower(self);
        self.about.strip = Tween::still(to.clamp(0.0, most));
    }

    /// Whether a finger can reach this part of the strip. On a single screen it ends with the page.
    pub(crate) fn reaches(&self, x: f32) -> bool {
        let (c, left, _) = rooms::origin(self);
        !self.is_alone() || (left..left + 418.0 * c).contains(&x)
    }

    /// A search can bring pictures while the page is open. Whatever was chosen stays chosen.
    fn keep_place(&mut self, now: f64) {
        let Some(index) = self.subject().filter(|_| self.panel == Panel::About) else { return };
        let items = self.items(index);
        if items == self.about.seen {
            return;
        }
        let was = self.about.seen.get(self.about.still);
        let place = was.and_then(|was| items.iter().position(|item| item == was)).unwrap_or(0);
        self.about.still = place;
        self.about.seen = items;
        if let Spot::Still(spot) = &mut self.spot {
            *spot = place;
        }
        let last = self.about.seen.len();
        if last == 0 && matches!(self.spot, Spot::Still(_)) {
            self.spot = Spot::More;
        }
        self.move_strip(if self.spot == Spot::More { last } else { place }, now);
    }

    /// The picture fills the upper screen, or goes back to its frame.
    fn change_size(&mut self, now: f64) {
        let to = 1.0 - self.about.whole.target();
        let time = self.seconds(GROWS);
        self.about.whole.go(now, to, time);
        self.animate(now, GROWS);
    }

    /// Down leads to the picture that shows, not to the one that happens to be below.
    pub(crate) fn enter_strip(&mut self, now: f64) -> bool {
        let Some(index) = self.subject().filter(|_| matches!(self.spot, Spot::Text)) else {
            return false;
        };
        let place = self.about.still;
        self.spot = if place < self.items(index).len() { Spot::Still(place) } else { Spot::More };
        self.see_spot(now);
        self.sound(Sound::Move);
        self.animate(now, GROWS);
        true
    }

    /// Keeps the chosen place of the strip in sight, and shows its picture above.
    pub(crate) fn see_spot(&mut self, now: f64) {
        match self.spot {
            Spot::Still(place) => self.choose_still(place, now),
            Spot::More => {
                let last = self.subject().map_or(0, |index| self.items(index).len());
                self.move_strip(last, now);
                self.animate(now, GROWS);
            }
            _ => {}
        }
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
        self.about.seen = self.items(index);
        self.about.whole = Tween::still(0.0);
        self.about.strip = Tween::still(0.0);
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
            Spot::Still(place) if place != self.about.still => self.choose_still(place, now),
            Spot::Still(_) if self.shows_about() => self.change_size(now),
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
        self.move_strip(place, now);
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

    /// Width and height of the upper screen in units, or of its part above the page.
    fn stage_units(&self) -> (f32, f32) {
        let u = layout::upper(self);
        let (w, h) = self.stand().map_or(self.size(Screen::Upper), |(place, _)| (place.w, place.h));
        (w / u, h / u)
    }

    /// Whether that part is too small for words that the page below it has, too.
    fn is_only_picture(&self) -> bool {
        self.is_square() && self.is_stacked()
    }

    /// Middle and size of a picture of this shape on the page's upper screen, in units. `whole` is
    /// how much of the screen it takes.
    fn frame(&self, shape: (f32, f32), whole: f32) -> [f32; 4] {
        let stage = self.stage_units();
        let (x, y, w, h) = match stage.0 {
            _ if self.is_only_picture() => ONLY,
            wide if wide >= BOTH => FRAME,
            _ => ABOVE,
        };
        let (w, h) = within(shape, (w.min(stage.0 - 2.0 * BORDER), h));
        let full = within(shape, stage);
        let middle = (stage::WIDTH / 2.0, stage::HEIGHT / 2.0);
        [
            mix(x, middle.0, whole),
            mix(y, middle.1, whole),
            mix(w, full.0, whole),
            mix(h, full.1, whole),
        ]
    }

    /// When the upper screen has to be drawn for them, if nothing else moves there.
    pub(crate) fn prints_wake(&self, now: f64) -> Option<f64> {
        self.resting()?;
        let since = now - self.changed;
        let came = self.about.out.as_ref().map_or(f64::INFINITY, |(_, at)| now - at);
        if came < COMES {
            return Some(now);
        }
        if since < RESTS {
            return Some(self.changed + RESTS + 0.01);
        }
        if self.plays_films() && self.clip_of(self.resting()?).is_some() && came < FILM {
            // It turns to the front, and then the video plays.
            return Some(now + (FRONT.0 - came).max(0.0));
        }
        // Once around, and then it rests, so a device that lies there has nothing to draw.
        let turns = self.album(self.resting()?).len();
        let (turn, way) = Self::turned(since);
        if turn > 0 && turn <= turns && way < 1.0 {
            return Some(now);
        }
        (turn < turns).then(|| self.changed + RESTS + STAYS * (turn + 1) as f64 + 0.01)
    }

    /// The pictures that take turns on the left print. A single one just stays.
    fn album(&self, index: usize) -> Vec<String> {
        let mut shots = self.shots_of(index);
        if self.clip_of(index).is_none() && shots.len() > 1 {
            // That one is on the right.
            shots.remove(1);
        }
        if shots.len() < 2 || !self.plays_films() {
            shots.clear();
        }
        shots
    }

    /// How often the left print turned after this many seconds, and how far the last turn is.
    fn turned(since: f64) -> (usize, f32) {
        let time = (since - RESTS).max(0.0);
        ((time / STAYS) as usize, ((time % STAYS) / TURNS).min(1.0) as f32)
    }

    fn plays_films(&self) -> bool {
        !self.prefs.reduced_motion && self.prefs.motion != Motion::Still
    }

    /// The video on the right print, once the game rested for a while.
    fn film_beside(&self, now: f64) -> Option<String> {
        let index = self.resting()?;
        let own = |(game, at): &(String, f64)| *game == self.games[index].id && now - at >= FILM;
        let due = self.about.out.as_ref().is_some_and(own) && self.plays_films();
        self.clip_of(index).filter(|_| due)
    }

    /// Tells Android what to play and where, or that it has to stop.
    pub(crate) fn sync_film(&mut self) {
        let now = self.clock;
        self.keep_place(now);
        let film = self.wanted_film(now);
        if film != self.about.told {
            self.about.told.clone_from(&film);
            self.effects.push(Effect::Film(film));
        }
    }

    fn wanted_film(&self, now: f64) -> Option<Film> {
        if self.absent() || self.strip_open() || self.is_saving() || !self.has_arrived() {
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
            let whole = self.about.whole.target();
            let [x, y, w, h] = self.frame((16.0, 9.0), whole);
            // The page comes first, and a finger that only passes by starts nothing.
            return (now - self.about.since > 0.5).then(|| Film {
                uri: uri.clone(),
                place: place((x, y), (w, h)),
                round: 12.0 * (1.0 - whole) / h,
            });
        }
        let uri = self.film_beside(now)?;
        let (aside, room) = beside_room(self.stage_units().0);
        let (w, h) = within((16.0, 9.0), room);
        let middle = (stage::GAME.0 + aside, stage::SHELF - h / 2.0 - RIM);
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

/// Two prints that stand on the shelf beside a game that rests there. `were` are those of the
/// picture before this one, and they leave when it isn't their turn any more.
pub(crate) fn prints(app: &mut App, p: &mut Painter, u: f32, now: f64, were: Vec<Print>) {
    let own = beside(app, now);
    if !own.is_empty() {
        app.about.leaves = None;
        own.iter().for_each(|print| stand(p, u, print, 0.0));
        app.about.beside = own;
        return;
    }
    if were.is_empty() || app.prefs.reduced_motion {
        return;
    }
    let from = *app.about.leaves.get_or_insert(now);
    if from == now {
        // Those of the same game come out again when it is back at rest.
        app.about.out = None;
        app.animate_screen(Screen::Upper, now, LEAVES + 0.1);
    }
    let gone = ((now - from) / LEAVES) as f32;
    if gone < 1.0 {
        were.iter().for_each(|print| stand(p, u, print, ease_in_out(gone)));
        app.about.beside = were;
    }
}

/// The prints for the game that rests there now.
fn beside(app: &mut App, now: f64) -> Vec<Print> {
    let mut ready = Vec::new();
    let Some(index) = app.resting().filter(|_| now - app.changed >= RESTS) else { return ready };
    let film = app.clip_of(index).filter(|_| app.plays_films());
    let shots = app.shots_of(index);
    let mut sides: Vec<(f32, Option<String>)> = Vec::new();
    match (&film, &shots[..]) {
        (None, []) => return ready,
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
    let album = app.album(index);
    let mut flip = 0.0;
    if let Some((_, print)) = sides.iter_mut().find(|(side, _)| *side < 0.0)
        && !album.is_empty()
    {
        let (turn, way) = App::turned(now - app.changed);
        let turn = turn.min(album.len());
        let was = &album[turn.saturating_sub(1) % album.len()];
        let own = &album[turn % album.len()];
        // The next one loads while this one shows, and nothing turns to an empty print.
        let next = album[(turn + 1) % album.len()].clone();
        let there = [own, &next].map(|uri| app.still_art(uri, PRINT, "print").is_some())[0];
        let way = if turn == 0 || now - app.changed > RESTS + STAYS * (album.len() + 1) as f64 {
            1.0
        } else {
            way
        };
        *print = Some(if there && way >= 0.5 { own } else { was }.clone());
        if there && way < 1.0 {
            let half = ease_in_out(way);
            flip = 180.0 * if way < 0.5 { half } else { half - 1.0 };
        }
    }
    for (side, uri) in &sides {
        let image = uri.as_ref().and_then(|uri| app.still_art(uri, PRINT, "print"));
        // Without a picture, there is still the video.
        if image.is_some() || (film.is_some() && *side > 0.0 && uri.is_none()) {
            let films = film.is_some() && *side > 0.0;
            let flip = if *side < 0.0 { flip } else { 0.0 };
            let slot = ready.len();
            ready.push(Print { slot, side: *side, image, films, flat: 0.0, flip, come: 1.0 });
        }
    }
    if ready.is_empty() {
        return ready;
    }
    let id = &app.games[index].id;
    let still = app.prefs.reduced_motion;
    if app.about.out.as_ref().is_none_or(|(game, _)| game != id) {
        // Some may still be on their way out, and turn back from there.
        let gone = app.about.leaves.map_or(1.0, |from| ((now - from) / LEAVES) as f32);
        let ahead = f64::from(1.0 - ease_in_out(gone.min(1.0)).cbrt()) * COMES;
        app.about.out = Some((id.clone(), if still { f64::MIN } else { now - ahead }));
        app.animate_screen(Screen::Upper, now, COMES + 0.1);
    }
    let since = app.about.out.as_ref().map_or(0.0, |(_, at)| now - at);
    for print in &mut ready {
        print.come = ease_out((since / COMES) as f32);
        print.flat =
            if print.films { phase(since as f32, FRONT.0 as f32, FRONT.1 as f32) } else { 0.0 };
    }
    ready
}

/// How far the middle of a print is from the game, and the most room it takes, on a screen with so
/// many units from side to side.
fn beside_room(wide: f32) -> (f32, (f32, f32)) {
    let fits = wide >= 2.0 * (ASIDE + ROOM.0 / 2.0 + RIM);
    if fits { (ASIDE, ROOM) } else { (NEAR, NARROW_ROOM) }
}

/// Draws one of them. `gone` is how far it left, from 0 to 1.
fn stand(p: &mut Painter, u: f32, print: &Print, gone: f32) {
    let Print { slot, side, ref image, films, flat, flip, come } = *print;
    let (left, top) = stage::corner(p, u);
    let camera = stage::camera(p, u);
    let seen = come * (1.0 - gone);
    let shape =
        if films { (16.0, 9.0) } else { image.as_ref().map_or((16.0, 9.0), |i| shape_of(i)) };
    let (aside, room) = beside_room(p.stage.w / u);
    let (w, h) = within(shape, room);
    let x = stage::GAME.0 + side * (mix(70.0, aside, come) + 46.0 * gone);
    let y = stage::SHELF - h / 2.0 - RIM + top;
    let lean = if films { 1.0 - flat } else { 1.0 };
    let away = -50.0 * if films { lean } else { 1.0 };
    let turn = Mat4::rotate_x((-3.0 * lean).to_radians())
        * Mat4::rotate_y((-side * (17.0 * lean + 40.0 * (1.0 - come)) + flip).to_radians());
    let at = Mat4::translate(x + left, y, away) * turn;
    let mut object = p.object(camera);
    object.opacity = seen;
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
    let paint = match image {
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
    stage::shade(
        p,
        u,
        (x + left, away),
        (17.0 * -side * lean, 0.0),
        (size.0, 9.0, 12.0),
        0.7 * seen,
    );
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
    let plan = app.about_plan(index);
    if let Some(high) = plan.card {
        all.push((at(EDGE, TOP, WIDE, high), Spot::Text));
    }
    let moved = app.about.strip.at(app.clock);
    let row = app.row(index);
    let last = row.len() - 1;
    for (place, (left, width)) in row.into_iter().enumerate() {
        let spot = if place == last { Spot::More } else { Spot::Still(place) };
        all.push((at(left - moved, plan.strip.0, width, plan.strip.1), spot));
    }
    all
}

/// Something short to know about a game, with a color of its own.
pub(crate) struct Fact {
    icon: &'static Skin,
    color: Color,
    text: String,
}

/// Facts in the order in which people ask for them.
pub(crate) fn facts(app: &App, index: usize) -> Vec<Fact> {
    let fact = |icon, color, text: Option<String>| {
        text.map(|text| Fact { icon, color: Color::hex(color), text })
    };
    let genre = app.genre_of(index).map(str::to_owned);
    let rating = app.rating_of(index).map(|share| format!("{share}%"));
    let all = [
        fact(&data::LINE_HEART, 0xf0607d, rating),
        fact(&data::LINE_GAMEPAD, 0x7f6fe8, genre),
        fact(&data::LINE_USER, 0x25b79d, app.players_of(index)),
        fact(&data::LINE_CLOCK, 0x4f8ff0, app.released(index)),
    ];
    all.into_iter().flatten().collect()
}

/// Who made a game, and for what.
fn made(app: &App, index: usize) -> String {
    let system = &app.games[index].system;
    match app.developer_of(index) {
        Some(maker) => format!("{maker} for {system}"),
        None => system.clone(),
    }
}

/// The facts in a row, each with its bubble. They get smaller together if there is no room.
pub(crate) fn chips(p: &mut Painter, c: f32, line: Rect, ink: Color, facts: &[Fact]) {
    let (disc, px, near, gap) = (20.0, 12.0, 5.0, 13.0);
    let size = (px * c).round();
    let words: Vec<f32> = facts.iter().map(|fact| p.fonts.width(size, &fact.text)).collect();
    let fixed = facts.len() as f32 * (disc + near) + (facts.len().max(1) - 1) as f32 * gap;
    let wide = words.iter().sum::<f32>() + fixed * c;
    let less = (line.w / wide.max(1.0)).min(1.0);
    let c = c * less;
    let mut x = line.x;
    let y = line.center().1;
    for (fact, word) in facts.iter().zip(words) {
        let round = Rect::new(x, y - disc * c / 2.0, disc * c, disc * c);
        hub::bubble(p, c, round, (fact.color, fact.icon, 11.5), 0.0);
        x += (disc + near) * c;
        // A rounded size can be a little wider than the room for it.
        let room = Rect::new(x, line.y, word * less + 3.0 * c, line.h);
        p.text_fit(px * c, room, Align::Left, ink, &fact.text);
        x += word * less + gap * c;
    }
}

/// How far the strip can move, in units.
fn strip_end(row: &[(f32, f32)]) -> f32 {
    row.last().map_or(0.0, |(left, width)| (left + width - EDGE - WIDE).max(0.0))
}

/// Lines as one text again. Between two signs of a script without spaces there is none.
fn joined(lines: &[String]) -> String {
    let mut all = String::new();
    for line in lines {
        let dense = |c: Option<char>| c.is_some_and(|c| c >= '\u{2e80}');
        if !all.is_empty() && !(dense(all.chars().last()) && dense(line.chars().next())) {
            all.push(' ');
        }
        all.push_str(line);
    }
    all
}

/// How a word follows the one before it.
#[derive(Clone, Copy, PartialEq)]
enum Join {
    Line,
    Space,
    Tight,
}

/// Breaks a text into pages that end with a sentence, if one ends late enough on the page.
fn pages(fonts: &Fonts, px: f32, text: &str, width: f32, most: usize) -> Vec<Vec<String>> {
    // Lists come as one paragraph with dots in it.
    let text = text.replace(" • ", "\n• ");
    let mut words: Vec<(&str, Join)> = Vec::new();
    for line in text.lines() {
        for (at, word) in line.split_whitespace().enumerate() {
            let join = if at == 0 { Join::Line } else { Join::Space };
            if fonts.width(px, word) <= width {
                words.push((word, join));
                continue;
            }
            // Wider than the line, such as Japanese text, so it breaks between characters.
            words.extend(word.char_indices().map(|(at, c)| {
                (&word[at..at + c.len_utf8()], if at == 0 { join } else { Join::Tight })
            }));
        }
    }
    let mut all = Vec::new();
    let mut from = 0;
    while from < words.len() {
        let mut lines: Vec<String> = Vec::new();
        // Lines and words up to the last end of a sentence.
        let mut stop = None;
        let mut at = from;
        while let Some((word, join)) = words.get(at) {
            let line = lines.last().and_then(|line| match join {
                Join::Line => None,
                Join::Space => Some(format!("{line} {word}")),
                Join::Tight => Some(format!("{line}{word}")),
            });
            match line.filter(|line| fonts.width(px, line) <= width) {
                Some(line) => *lines.last_mut().expect("a line exists") = line,
                None if lines.len() == most => break,
                None => lines.push((*word).to_owned()),
            }
            at += 1;
            let next = words.get(at).map(|(_, join)| *join);
            let ends = word.trim_end_matches(['"', '\'', ')', '”']).ends_with(['.', '!', '?']);
            let ends = ends && next != Some(Join::Tight) || word.ends_with(['。', '！', '？']);
            if ends || next.is_none_or(|join| join == Join::Line) {
                let last = lines.last().cloned().unwrap_or_default();
                stop = Some((at, lines.len(), last));
            }
        }
        if at < words.len()
            && let Some((end, count, last)) = stop.filter(|(_, count, _)| 2 * count > most)
        {
            lines.truncate(count);
            lines[count - 1] = last;
            at = end;
        }
        all.push(lines);
        from = at;
    }
    all
}

pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
) {
    use Align::{Center, Left};
    let (t, c) = (desk.t, desk.c);
    let Some(index) = app.subject() else { return };
    let line = Rect::new(x + 14.0 * c, y + 10.0 * c, 304.0 * c, 24.0 * c);
    p.text_fit(18.0 * c, line, Left, t.ink, &app.names[index]);
    let line = Rect::new(x + 14.0 * c, y + 33.0 * c, 304.0 * c, 16.0 * c);
    p.quiet_fit(12.0 * c, line, Left, t.muted, &made(app, index));
    let line = Rect::new(x + 14.0 * c, y + 56.0 * c, 390.0 * c, 24.0 * c);
    chips(p, c, line, t.ink, &facts(app, index));
    if app.about_of(index).is_none() {
        let line = Rect::new(x + 14.0 * c, y + 234.0 * c, 390.0 * c, 20.0 * c);
        p.quiet_fit(13.0 * c, line, Left, t.muted, "There is no description yet.");
    }
    let items = app.items(index);
    // The strip ends with the page, which is only a part of a single screen.
    let page = if app.is_alone() { Rect::new(x, 0.0, 418.0 * c, p.size.1) } else { all_of(p) };
    let before = p.clip(page);
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Text => story(app, p, desk, index, *rect),
            Spot::Still(place) => {
                if let Some(item) = items.get(place) {
                    picture(app, p, desk, (index, place), item, *rect);
                }
            }
            Spot::More => {
                let ink = desk.key(p, *rect, *spot, false);
                let (x, y) = rect.center();
                let half = 11.0 * c;
                let sign = Rect::new(x - half, y - 20.0 * c, 2.0 * half, 2.0 * half);
                p.icon(&data::LINE_SEARCH, sign, ink);
                let label = if app.scraper.running { "Looking" } else { "Find more" };
                let line = Rect::new(rect.x, y + 7.0 * c, rect.w, 16.0 * c);
                p.text_fit(12.4 * c, line, Center, ink, label);
            }
            _ => {}
        }
    }
    p.unclip(before);
}

fn all_of(p: &Painter) -> Rect {
    Rect::new(0.0, 0.0, p.size.0, p.size.1)
}

/// The description, one page at a time.
fn story(app: &mut App, p: &mut Painter, desk: &Desk, index: usize, rect: Rect) {
    use Align::{Left, Right};
    let (t, c) = (desk.t, desk.c);
    desk.ring(p, rect, hub::CARD * c, desk.near(Spot::Text));
    hub::card(p, t, c, rect, 1.0);
    let story = app.story(index);
    let count = story.pages.len().max(1);
    app.about.part %= count;
    let left = rect.x + (PAD + 2.0) * c;
    for (row, line) in story.pages.get(app.about.part).into_iter().flatten().enumerate() {
        let base = rect.y + (PAD + 0.8 * story.px + 1.0 + story.step * row as f32) * c;
        p.quiet(story.px * c, left, base, Left, t.ink, line);
    }
    let right = rect.x + rect.w - (PAD + 2.0) * c;
    let low = Rect::new(left, rect.y + rect.h - 21.0 * c, right - left, 14.0 * c);
    if let Some(author) = app.author_of(index) {
        p.quiet_fit(10.4 * c, low, Left, t.muted, &format!("From {author}"));
    }
    if count > 1 {
        let place = format!("Page {} of {count}", app.about.part + 1);
        p.quiet_fit(10.4 * c, low, Right, t.muted, &place);
    }
}

/// One picture of the strip.
fn picture(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (index, place): (usize, usize),
    item: &Item,
    rect: Rect,
) {
    if rect.x > p.size.0 || rect.x + rect.w < 0.0 {
        return;
    }
    let c = desk.c;
    let round = 10.0 * c;
    desk.ring(p, rect, round, desk.near(Spot::Still(place)));
    p.fill(rect, round, Color::hex(0x10151c));
    let uri = match item {
        Item::Still(uri) => Some(uri.clone()),
        // A video looks like the wide art, because the first picture is right beside it.
        Item::Film(_) => app.backdrop_of(index).or_else(|| app.shots_of(index).into_iter().next()),
    };
    if let Some(uri) = uri {
        let key = format!("still:{uri}");
        let image = app.art.get(&key, || (Source::Uri(uri), None, ART_CELL));
        let own = app.about.still == place;
        let shown = if own { 1.0 } else { 0.8 };
        let (inside, bend) = (rect.inset(1.4 * c), round - 1.4 * c);
        // The upper screen has the chosen one large already. The small one stands in until then.
        let large = match item {
            Item::Still(uri) if own => app.still_art(uri, LARGE, "still"),
            _ => None,
        };
        match large.filter(|image| p.takes(PAGE_SLOT, image)) {
            Some(image) => {
                p.page_cut(&image, inside, cut(&image, inside.w / inside.h), (bend, 1.0))
            }
            None => _ = p.art(&key, image.as_ref(), inside, bend, shown),
        }
    }
    if matches!(item, Item::Film(_)) {
        let ((x, y), half) = (rect.center(), 15.0 * c);
        let disc = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
        p.fill(disc, half, Color::BLACK.alpha(0.55));
        p.icon(&data::LINE_PLAY, disc.inset(7.5 * c), Color::WHITE);
    }
}

/// The upper screen of the page: the chosen picture in front of the game's wide art, and beside it
/// the logo and what people think. Returns whether there is anything to show.
pub(crate) fn upper(app: &mut App, p: &mut Painter, u: f32, now: f64) -> bool {
    let Some(index) = app.subject() else { return false };
    let items = app.items(index);
    let Some(item) = items.get(app.about.still).or(items.first()).cloned() else { return false };
    let (w, h) = p.size;
    let (left, top) = stage::corner(p, u);
    let backdrop = app.backdrop_of(index);
    let behind = backdrop.clone().and_then(|uri| app.still_art(&uri, LARGE, "still"));
    // Without this the wallpaper shines through while the page fades.
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK);
    if let Some(image) = &behind {
        // It fills the screen, and what doesn't fit hangs over the edges.
        let (iw, ih) = (image.width as f32, image.height as f32);
        let scale = (w / iw).max(h / ih);
        let whole =
            Rect::new((w - iw * scale) / 2.0, (h - ih * scale) / 2.0, iw * scale, ih * scale);
        p.page(image, whole);
    }
    let whole = app.about.whole.at(now).clamp(0.0, 1.0);
    let veil = Color::hex(0x070b12);
    p.gradient(
        Rect::new(0.0, 0.0, w, h),
        0.0,
        veil.alpha(mix(0.36, 1.0, whole)),
        veil.alpha(mix(0.66, 1.0, whole)),
    );
    let both = app.stage_units().0 >= BOTH;
    if both {
        // Darker behind the words, and it fades out before the picture.
        let shade = Rect::new(-0.3 * w, -0.2 * h, 0.44 * w, 1.4 * h);
        p.soft(shade, 0.0, 0.3 * w, veil.alpha(0.72 * (1.0 - whole)));
    }
    let (uri, films) = match item {
        Item::Still(uri) => (Some(uri), false),
        Item::Film(_) => (backdrop.or_else(|| app.shots_of(index).into_iter().next()), true),
    };
    let small = uri.clone().map(|uri| format!("still:{uri}"));
    let image = uri.and_then(|uri| app.still_art(&uri, LARGE, "still"));
    // The one from the strip stands in until the large one is there.
    let image = image.or_else(|| small.and_then(|key| app.art.kept(&key)));
    let shape = match &image {
        Some(image) if !films => shape_of(image),
        _ => (16.0, 9.0),
    };
    let still = app.prefs.reduced_motion;
    let come = if still { 1.0 } else { ease_out(((now - app.about.since) / 0.35) as f32) };
    // With two screens the picture before it fades out while this one comes.
    let shown = if app.is_alone() { come } else { 1.0 };
    let [x, y, fw, fh] = app.frame(shape, whole);
    let camera = stage::camera(p, u);
    let mut object = p.object(camera);
    object.opacity = shown;
    let grow = mix(0.94, 1.0, come);
    let corner = Mat4::translate(x + left, y + top, 0.0)
        * Mat4::scale(grow)
        * Mat4::translate(-fw / 2.0, -fh / 2.0, 0.0);
    let dark = Color::hex(0x10151c);
    let round = 12.0 * (1.0 - whole);
    let rim = Color::WHITE.alpha(0.3 * (1.0 - whole));
    let around = corner * Mat4::translate(-1.4, -1.4, -0.2);
    let edge = Paint::Fill(rim, rim, round + 1.4);
    p.plane(&mut object, &around, (fw + 2.8, fh + 2.8), true, edge, rim);
    let paint = match &image {
        Some(image) => {
            p.picture(0, Some(image));
            Paint::Raw {
                layer: crate::paint::LAYER_PICTURE,
                uv: cut(image, fw / fh),
                radius: round,
            }
        }
        None => Paint::Fill(dark, dark, round),
    };
    // An old video doesn't fill a wide screen, and then only the video should be bright.
    let light = if films { Color::WHITE.mix(Color::BLACK, 0.8 * whole) } else { Color::WHITE };
    p.plane(&mut object, &corner, (fw, fh), true, paint, light);
    p.finish(object);
    if app.is_only_picture() {
        p.foreground();
    } else if whole < 1.0 {
        if both {
            column(app, p, u, index, 1.0 - whole);
        } else {
            below(app, p, u, index, 1.0 - whole);
        }
    }
    true
}

/// Draws the logo with its middle or its left edge at a place. Returns its height in units.
fn logo(
    app: &mut App,
    p: &mut Painter,
    u: f32,
    index: usize,
    room: (f32, f32),
    shown: f32,
    place: impl Fn((f32, f32)) -> (f32, f32),
) -> Option<f32> {
    let uri = app.logo_of(index)?;
    let image = app.still_art(&uri, PRINT, "logo")?;
    let (w, h) = within((image.width as f32, image.height as f32), room);
    let (left, top) = stage::corner(p, u);
    let (x, y) = place((w, h));
    let mut object = p.object(stage::camera(p, u));
    object.opacity = shown;
    p.picture(1, Some(&image));
    let spot = Mat4::translate(x + left, y + top, 1.0);
    p.plane(&mut object, &spot, (w, h), true, Paint::Slot(1, 0.0), Color::WHITE);
    p.finish(object);
    Some(h)
}

/// The logo, who made it and how much people like it, to the left of the picture.
fn column(app: &mut App, p: &mut Painter, u: f32, index: usize, shown: f32) {
    use Align::Left;
    let (left, top) = stage::corner(p, u);
    let (x, wide) = COLUMN;
    // The logo stands on a line, and everything else hangs from it.
    let line = 206.0;
    let seen = logo(app, p, u, index, (wide, 112.0), shown, |(_, h)| (x, line - h));
    p.foreground();
    let ink = Color::WHITE.alpha(shown);
    let soft = Color::WHITE.alpha(0.8 * shown);
    let at = (left + x) * u;
    if seen.is_none() {
        let lines = p.fonts.wrap(25.0 * u, &app.names[index], wide * u, 4);
        let first = line - 8.0 - 29.0 * (lines.len() as f32 - 1.0);
        for (row, text) in lines.iter().enumerate() {
            let base = (top + first + 29.0 * row as f32) * u;
            p.text(25.0 * u, at, base, Left, ink, text);
        }
    }
    let mut y = line + 30.0;
    if let Some(share) = app.rating_of(index) {
        hearts(p, u, (at, (top + y - 13.0) * u), share, shown);
        y += 27.0;
    }
    for text in p.fonts.wrap(14.0 * u, &made(app, index), wide * u, 2) {
        p.quiet(14.0 * u, at, (top + y) * u, Left, soft, &text);
        y += 18.0;
    }
    if let Some(year) = app.year_of(index) {
        p.quiet(14.0 * u, at, (top + y) * u, Left, soft, year);
    }
}

/// The logo and one line below the picture, where nothing fits beside it.
fn below(app: &mut App, p: &mut Painter, u: f32, index: usize, shown: f32) {
    let (_, top) = stage::corner(p, u);
    let middle = stage::WIDTH / 2.0;
    let room = (250.0_f32.min(app.stage_units().0 - 2.0 * BORDER), 58.0);
    let seen = logo(app, p, u, index, room, shown, |(w, h)| (middle - w / 2.0, 328.0 - h / 2.0));
    p.foreground();
    let (x, side) = (p.stage.center().0, side_room(p, u, 90.0));
    if seen.is_none() {
        let px = 28.96 * u;
        let name = p.fonts.fit(px.round(), &app.names[index], side);
        p.text(px, x, (top + 337.0) * u, Align::Center, Color::WHITE.alpha(shown), &name);
    }
    let line = p.fonts.fit((14.0 * u).round(), &made(app, index), side);
    let ink = Color::WHITE.alpha(0.8 * shown);
    p.text(14.0 * u, x, (top + 376.0) * u, Align::Center, ink, &line);
}

/// Five hearts, filled as far as people like the game.
fn hearts(p: &mut Painter, u: f32, (x, y): (f32, f32), share: u8, shown: f32) {
    let (side, step) = (18.0 * u, 22.0 * u);
    let full = 5.0 * f32::from(share.min(100)) / 100.0;
    for (color, much) in [(Color::hex(0x5d6673), 5.0), (Color::hex(0xff5f7e), full)] {
        let wide = much.floor() * step + much.fract() * side;
        let before = p.clip(Rect::new(x, y, wide, side));
        for place in 0..5 {
            // A square on its corner, with a round half on both upper sides.
            let color = color.alpha(shown);
            let middle = (x + place as f32 * step + 0.5 * side, y + 0.55 * side);
            p.diamond(middle, 0.39 * side, color);
            for lobe in [-0.194, 0.194] {
                let (x, y) = (middle.0 + lobe * side, middle.1 - 0.194 * side);
                let half = 0.275 * side;
                p.fill(Rect::new(x - half, y - half, 2.0 * half, 2.0 * half), half, color);
            }
        }
        p.unclip(before);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_end_with_a_sentence_and_lose_no_word() {
        let fonts = Fonts::new(None);
        let text =
            "One short line. ".repeat(30) + "• A list • with parts • 日本語".repeat(3).as_str();
        let pages = pages(&fonts, 20.0, &text, 300.0, 6);
        assert!(pages.len() > 2 && pages.iter().all(|page| (1..=6).contains(&page.len())));
        assert!(pages[0].last().is_some_and(|line| line.ends_with('.')), "{pages:?}");
        let plain = |text: &str| text.split_whitespace().collect::<String>();
        assert_eq!(plain(&pages.concat().join(" ")), plain(&text));
        let dense = "灯台のある静かな町".repeat(60);
        let pages = super::pages(&fonts, 20.0, &dense, 300.0, 6);
        assert!(pages.len() > 1);
        assert_eq!(pages.iter().map(|page| joined(page)).collect::<String>(), dense);
    }

    #[test]
    fn prints_leave_step_by_step_when_the_game_starts() {
        let prefs = crate::prefs::Prefs { guided: true, ..Default::default() };
        let mut app = App::new(prefs, Fonts::new(None));
        let game = cartigan_core::game::Game {
            id: "one".into(),
            title: "One".into(),
            system: "GBA".into(),
            shots: vec!["1.png".into(), "2.png".into()],
            ..Default::default()
        };
        app.set_games(vec![game], 0.0);
        app.button(crate::app::Button::A, 1.0);
        let mut painter = Painter::new(Fonts::new(None));
        let mut look = |app: &mut App, from: f64, to: f64| {
            let steps = ((to - from) * 60.0).round() as usize;
            for step in 0..=steps {
                let now = from + step as f64 / 60.0;
                app.tick(now);
                painter.begin(1920.0, 1080.0);
                app.draw(Screen::Upper, &mut painter, now);
                while let Some(request) = app.art.next_request() {
                    let pixels = [90, 120, 150, 255].repeat(32 * 18);
                    app.art.put(&request, Image::new(32, 18, pixels));
                }
            }
            app.about.beside.len()
        };
        assert_eq!(look(&mut app, 1.0, 4.0), 2);
        app.view = View::Ritual { start: 4.1 };
        assert_eq!(look(&mut app, 4.1, 4.2), 2, "on their way out");
        assert_eq!(look(&mut app, 4.2, 4.6), 0);
        assert_eq!(app.about.out, None);
        // Back at rest they come out again, and the video waits until they stand.
        app.games[0].video = Some("1.mp4".into());
        app.view = View::Tab(Tab::Collection);
        assert_eq!(look(&mut app, 4.7, 5.0), 2);
        assert!(app.film_beside(5.0).is_none() && app.prints_wake(5.0) == Some(5.0));
        look(&mut app, 5.0, 6.5);
        assert!(app.film_beside(6.5).is_some());
        // Turned back on their way out, they go on from there.
        app.view = View::Ritual { start: 6.6 };
        look(&mut app, 6.6, 6.7);
        app.view = View::Tab(Tab::Collection);
        look(&mut app, 6.7, 6.7);
        assert!(app.about.beside[0].come > 0.4, "{}", app.about.beside[0].come);
    }
}

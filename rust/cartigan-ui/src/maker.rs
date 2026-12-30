//! The page where the player's character is made. Its groups stand at the left edge, what a group
//! has to choose from is a list that rolls under a finger, and colors and sizes are beside it, so
//! everything about a part is on one page. The character itself is on the upper screen, and beside
//! or above the page where there is only one.

use crate::app::{App, Button, Panel, Screen};
use crate::audio::Sound;
use crate::avatar::{
    self, BACKDROPS, COUNTS, FIGURE, Focus, GROUPS, Look, ME, PORTRAIT, Pose, STANCES, TABS,
};
use crate::geometry::Rect;
use crate::hub;
use crate::layout::{self, Action};
use crate::lively;
use crate::mixer;
use crate::paint::{Align, Painter};
use crate::profile;
use crate::rooms::{self, Spot};
use crate::sheets::Desk;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::{Color, Theme};
use crate::tween::{Tween, ease_out, mix};

use Align::{Center, Left, Right};

/// How many steps back there are.
const STEPS_BACK: usize = 60;
/// Seconds that a page takes to come in, and the large character to move closer or away.
const COMES: f64 = 0.3;
const NEARS: f64 = 0.5;
/// The pages of the first group that open from it.
/// What Down reaches first from the name must do no harm, so starting over stands further away.
const WAYS: [Spot; 4] = [Spot::Portrait, Spot::History, Spot::Original, Spot::Guestbook];
const ICONS: [&Skin; GROUPS.len()] = [
    &data::LINE_USER,
    &data::LINE_FACE,
    &data::LINE_HAIR,
    &data::LINE_EYE,
    &data::LINE_MOUTH,
    &data::LINE_BODY,
    &data::LINE_IMAGE,
];

/// What goes on while a character is made.
#[derive(Debug)]
pub(crate) struct Making {
    /// How far the list has rolled, in units.
    scroll: Tween,
    held: bool,
    /// What the character looked like before each change.
    undo: Vec<Look>,
    /// What the large character shows, and what it showed before.
    focus: [Focus; 2],
    near: Tween,
    /// A page comes in from the side it is on.
    come: Tween,
    side: f32,
    /// The slider under a finger, and how far along it that is.
    slide: Option<(usize, f32)>,
    /// Whether it already changed something. All of one movement is one step back.
    slid: bool,
}

impl Default for Making {
    fn default() -> Self {
        Self {
            scroll: Tween::still(0.0),
            held: false,
            undo: Vec::new(),
            focus: [Focus::Whole; 2],
            near: Tween::still(1.0),
            come: Tween::still(1.0),
            side: 0.0,
            slide: None,
            slid: false,
        }
    }
}

impl Making {
    /// How much of the way from the whole character to a part of it the large one is.
    pub fn closeness(&self, now: f64) -> f32 {
        let far = |focus: Focus| if focus == Focus::Whole { 0.0 } else { 1.0 };
        mix(far(self.focus[0]), far(self.focus[1]), self.near.at(now))
    }

    /// On one screen the clock is right above, so the head stays whole there.
    pub fn view(&self, look: &Look, aspect: f32, alone: bool, now: f64) -> (f32, f32) {
        let [a, b] = self.focus.map(|focus| {
            let (high, middle) = focus.view(look, aspect, true);
            let low = middle - high / 2.0;
            let high = if alone { high.max(avatar::over(look) - low) } else { high };
            (high, low + high / 2.0)
        });
        let t = self.near.at(now);
        (mix(a.0, b.0, t), mix(a.1, b.1, t))
    }
}

/// Where everything is, in units from the upper left corner of the page.
struct Plan {
    c: f32,
    left: f32,
    /// How wide and high the page is.
    size: (f32, f32),
    /// The list and one of its cells.
    list: Rect,
    columns: usize,
    cell: (f32, f32),
    /// Colors and sizes.
    side: Option<Rect>,
}

/// Left end of the page beside the groups, its top, and what stays free at the edges.
const LEFT: f32 = 64.0;
const TOP: f32 = 52.0;
const EDGE: f32 = 12.0;
/// Width of the colors and sizes, with what is between them and the list.
const SIDE: (f32, f32) = (110.0, 8.0);
/// What a card leaves free around its list.
const INSIDE: f32 = 5.0;
/// Height of a slider with its name, and of a line above colors.
const SLIDER: f32 = 37.0;
const LINE: f32 = 15.0;
/// Height of what stands above the characters to begin with.
const HEAD: f32 = 182.0;

impl Plan {
    fn new(app: &App) -> Self {
        let ((w, h), c) = (app.size(Screen::Lower), layout::lower(app));
        let size = ((w / c).min(660.0), h / c);
        let page = app.maker;
        let tab = &TABS[page];
        let right = size.0 - EDGE;
        let low = size.1 - EDGE;
        let has_side = page == PORTRAIT || !tab.tints.is_empty() || !tab.steps.is_empty();
        let side = has_side.then(|| Rect::new(right - SIDE.0, TOP, SIDE.0, low - TOP));
        let end = if has_side { right - SIDE.0 - SIDE.1 } else { right };
        let top = if page == ME { TOP + HEAD } else { TOP };
        let list = Rect::new(LEFT, top, end - LEFT, low - top);
        let room = list.w - 2.0 * INSIDE;
        let columns = (room / 62.0).floor().clamp(3.0, 8.0) as usize;
        let wide = room / columns as f32;
        let high = match page {
            ME => (list.h - 24.0 - INSIDE).clamp(70.0, 1.5 * wide),
            FIGURE | PORTRAIT => 1.24 * wide,
            _ => wide,
        };
        Self { c, left: (w - size.0 * c) / 2.0, size, list, columns, cell: (wide, high), side }
    }

    /// Pixels.
    fn at(&self, rect: Rect) -> Rect {
        let c = self.c;
        Rect::new(self.left + rect.x * c, rect.y * c, rect.w * c, rect.h * c)
    }

    /// The part of the list that shows its cells.
    fn window(&self, page: usize) -> Rect {
        let line = if page == ME { 24.0 } else { 0.0 };
        let list = self.list;
        Rect::new(list.x + 1.0, list.y + line + 1.0, list.w - 2.0, list.h - line - 2.0)
    }

    fn cell(&self, page: usize, index: usize, scroll: f32) -> Rect {
        let window = self.window(page);
        let (column, row) = (index % self.columns, index / self.columns);
        let top = if page == ME { 0.0 } else { INSIDE - 1.0 };
        Rect::new(
            self.list.x + INSIDE + column as f32 * self.cell.0,
            window.y + top + row as f32 * self.cell.1 - scroll,
            self.cell.0,
            self.cell.1,
        )
        .inset(3.0)
    }

    /// How far the list can roll.
    fn limit(&self, page: usize) -> f32 {
        let rows = avatar::choices(page).div_ceil(self.columns) as f32;
        (rows * self.cell.1 + 2.0 * INSIDE - 2.0 - self.window(page).h).max(0.0)
    }
}

/// The group that a page belongs to.
fn group_of(page: usize) -> usize {
    GROUPS.iter().position(|(_, pages)| pages.contains(&page)).unwrap_or(0)
}

/// The spot of a choice in the list.
fn choice(page: usize, index: usize) -> Spot {
    if page == PORTRAIT { Spot::Stance(index) } else { Spot::Choice(index as u8) }
}

fn index_of(spot: Spot) -> Option<usize> {
    match spot {
        Spot::Choice(index) => Some(usize::from(index)),
        Spot::Stance(index) => Some(index),
        _ => None,
    }
}

/// Where the colors of a page are.
#[derive(Default)]
struct Colors {
    dots: Vec<(Rect, Spot)>,
    /// The lines above them.
    names: Vec<(Rect, &'static str)>,
    /// The sliders begin here.
    end: f32,
}

fn colors(plan: &Plan, page: usize) -> Colors {
    let Colors { mut dots, mut names, .. } = Colors::default();
    let Some(side) = plan.side else { return Colors::default() };
    let (left, wide) = (side.x + 8.0, side.w - 16.0);
    let mut top = side.y + 6.0;
    let mut row = |top: &mut f32, name, count: usize, spot: &dyn Fn(usize) -> Spot| {
        names.push((Rect::new(left + 2.0, *top, wide - 4.0, LINE), name));
        *top += LINE + 1.0;
        let pitch = wide / 4.0;
        for index in 0..count {
            let (x, y) = ((index % 4) as f32 * pitch, (index / 4) as f32 * pitch);
            dots.push((Rect::new(left + x, *top + y, pitch, pitch).inset(2.0), spot(index)));
        }
        *top += count.div_ceil(4) as f32 * pitch + 5.0;
    };
    if page == PORTRAIT {
        // The picture itself is above them.
        top += 96.0;
        row(&mut top, "Background", BACKDROPS.len(), &Spot::Backdrop);
    }
    for (at, (_, name, colors)) in TABS[page].tints.iter().enumerate() {
        row(&mut top, name, colors.len(), &|index| Spot::Tint(at, index as u8));
    }
    Colors { dots, names, end: top }
}

/// The line that a knob moves along.
fn track(slider: Rect) -> Rect {
    Rect::new(slider.x + 13.0, slider.y + 21.0, slider.w - 26.0, 6.0)
}

fn slider(plan: &Plan, page: usize, index: usize) -> Option<Rect> {
    let side = plan.side?;
    let top = colors(plan, page).end;
    Some(Rect::new(side.x + 4.0, top + index as f32 * SLIDER, side.w - 8.0, SLIDER - 3.0))
}

/// Everything on the page that can be pressed. Of the list, only what shows.
pub fn spots(app: &App) -> Vec<(Rect, Spot)> {
    spots_at(app, app.making.scroll.at(app.clock))
}

/// The same where the list comes to rest, for buttons that are faster than it.
pub fn settled(app: &App) -> Vec<(Rect, Spot)> {
    spots_at(app, app.making.scroll.target())
}

fn spots_at(app: &App, scroll: f32) -> Vec<(Rect, Spot)> {
    let plan = Plan::new(app);
    let page = app.maker;
    let (wide, high) = plan.size;
    let mut all = vec![
        (Rect::new(wide - 92.0, 10.0, 80.0, 34.0), Spot::Back),
        (Rect::new(wide - 132.0, 10.0, 34.0, 34.0), Spot::Surprise),
        (Rect::new(wide - 170.0, 10.0, 34.0, 34.0), Spot::Undo),
    ];
    let pitch = ((high - TOP - 4.0) / GROUPS.len() as f32).min(58.0);
    for index in 0..GROUPS.len() {
        let place = Rect::new(8.0, TOP - 2.0 + index as f32 * pitch, 48.0, pitch);
        all.push((place, Spot::Group(index)));
    }
    let own = GROUPS[group_of(page)].1.clone();
    if own.len() > 1 {
        // As wide as their words, more or less.
        let long = |page: usize| 17.0 + 6.0 * TABS[page].name.len() as f32;
        let whole: f32 = own.clone().map(long).sum();
        let room = wide - 176.0 - LEFT - 4.0;
        let share = (room / whole).min(1.15);
        let mut x = LEFT + 2.0;
        for page in own {
            all.push((Rect::new(x, 12.0, long(page) * share, 30.0), Spot::Tab(page)));
            x += long(page) * share;
        }
    }
    if page == ME {
        let (left, room) = (LEFT, wide - EDGE - LEFT);
        all.push((Rect::new(left + 98.0, TOP + 14.0, room - 110.0, 36.0), Spot::Nickname));
        for (index, spot) in WAYS.into_iter().enumerate() {
            let (w, x) = ((room - 8.0) / 2.0, (index % 2) as f32);
            let y = TOP + 98.0 + (index / 2) as f32 * 39.0;
            all.push((Rect::new(left + x * (w + 8.0), y, w, 34.0), spot));
        }
    }
    all.extend(colors(&plan, page).dots);
    for index in 0..TABS[page].steps.len() {
        all.extend(slider(&plan, page, index).map(|rect| (rect, Spot::Slide(index))));
    }
    let window = plan.window(page);
    for index in 0..avatar::choices(page) {
        let seen = plan.cell(page, index, scroll).intersect(&window);
        if seen.w > 0.0 && seen.h > 4.0 {
            all.push((seen, choice(page, index)));
        }
    }
    all.into_iter().map(|(rect, spot)| (plan.at(rect), spot)).collect()
}

/// The slider under a finger, and how far along it the finger is.
pub fn grab(app: &App, x: f32, y: f32) -> Option<Action> {
    let plan = Plan::new(app);
    (0..TABS[app.maker].steps.len()).find_map(|index| {
        let rect = slider(&plan, app.maker, index)?;
        plan.at(rect).contains(x, y).then(|| Action::Slide(index, along(&plan, rect, x)))
    })
}

fn along(plan: &Plan, slider: Rect, x: f32) -> f32 {
    let line = plan.at(track(slider));
    ((x - line.x) / line.w).clamp(0.0, 1.0)
}

impl App {
    /// Opens the page of the player's character.
    pub(crate) fn open_passport(&mut self, now: f64) {
        self.maker = ME;
        self.making = Making::default();
        self.open_room(Panel::Passport, Spot::Nickname, now);
    }

    /// Opens a page of the maker, and moves the large character to what it is about.
    pub(crate) fn open_tab_of_maker(&mut self, page: usize, now: f64) {
        let from = std::mem::replace(&mut self.maker, page);
        let (time, comes) = (self.seconds(NEARS), self.seconds(COMES));
        let making = &mut self.making;
        let to = TABS[page].focus;
        if making.focus[1] != to {
            // On the way somewhere else it goes on from what is closer.
            let on = if making.near.at(now) < 0.5 { making.focus[0] } else { making.focus[1] };
            making.focus = [on, to];
            making.near = Tween::still(0.0);
            making.near.go(now, 1.0, time);
        }
        if from != page {
            making.side = if page > from { 1.0 } else { -1.0 };
            making.come = Tween::still(0.0);
            making.come.go(now, 1.0, comes);
            making.scroll = Tween::still(0.0);
        }
        // What the character wears is chosen, so that a press beside it tries the next one.
        self.spot = match self.worn() {
            _ if page == ME => Spot::Nickname,
            Some(index) => choice(page, index),
            None => choice(page, 0),
        };
        self.see_choice(false, now);
        self.sound(Sound::Slide);
        self.animate(now, NEARS + 0.05);
    }

    /// The choice on this page that the character has.
    fn worn(&self) -> Option<usize> {
        let (page, look) = (self.maker, self.prefs.look);
        match page {
            PORTRAIT => Some(self.prefs.stance),
            ME => None,
            _ => (0..avatar::choices(page)).find(|index| avatar::with(page, *index, &look) == look),
        }
    }

    /// Rolls the list to the chosen one.
    pub(crate) fn see_choice(&mut self, glide: bool, now: f64) {
        let Some(index) = index_of(self.spot) else { return };
        let (plan, page) = (Plan::new(self), self.maker);
        let (cell, window) = (plan.cell(page, index, 0.0), plan.window(page));
        let row = (index / plan.columns) as f32;
        let least = cell.y + cell.h + 7.0 - window.y - window.h;
        // A little of the next row shows that there is more.
        let peek = if row > 0.0 { 14.0 } else { 7.0 };
        let most = cell.y - window.y - peek;
        let to = self.making.scroll.target().clamp(least.min(most), most.max(least));
        let to = to.clamp(0.0, plan.limit(page));
        if glide {
            let time = self.seconds(0.22);
            self.making.scroll.go(now, to, time);
        } else {
            self.making.scroll = Tween::still(to);
        }
    }

    /// Keeps what the character looked like, so that there is a way back.
    pub(crate) fn change_look(&mut self, look: Look, now: f64) {
        if look != self.prefs.look {
            let before = std::mem::replace(&mut self.prefs.look, look);
            let undo = &mut self.making.undo;
            if undo.len() == STEPS_BACK {
                undo.remove(0);
            }
            undo.push(before);
            self.look_changed = now;
        }
        self.animate(now, 0.45);
    }

    /// Takes the last change back.
    pub(crate) fn undo_avatar(&mut self, now: f64) {
        match self.making.undo.pop() {
            Some(look) => {
                self.prefs.look = look;
                self.look_changed = now;
                self.sound(Sound::Back);
                self.save();
                self.animate(now, 0.45);
            }
            None => self.sound(Sound::Edge),
        }
    }

    /// Sets a size or a place, from 0 to 1 along its slider.
    pub(crate) fn slide_look(&mut self, index: usize, share: f32, now: f64) {
        let Some((part, _)) = TABS[self.maker].steps.get(index) else { return };
        if self.making.slide.is_none_or(|(own, _)| own != index) {
            self.making.slid = false;
        }
        self.spot = Spot::Slide(index);
        self.making.slide = Some((index, share));
        let mut look = self.prefs.look;
        look[*part] = (share * f32::from(COUNTS[*part] - 1)).round() as u8;
        if look != self.prefs.look {
            if std::mem::replace(&mut self.making.slid, true) {
                self.prefs.look = look;
                self.look_changed = now;
            } else {
                self.change_look(look, now);
            }
            self.sound(Sound::Move);
        }
        self.animate(now, 0.3);
    }

    /// The finger on a slider moved on.
    pub(crate) fn follow_slide(&mut self, index: usize, x: f32, now: f64) {
        let plan = Plan::new(self);
        if let Some(rect) = slider(&plan, self.maker, index) {
            self.slide_look(index, along(&plan, rect, x), now);
        }
    }

    pub(crate) fn release_slide(&mut self, now: f64) {
        if self.making.slide.take().is_some() {
            self.save();
            self.animate(now, 0.2);
        }
    }

    /// A finger came down. It stops the list.
    pub(crate) fn hold_choices(&mut self, x: f32, y: f32, now: f64) {
        self.making.held = false;
        if self.panel == Panel::Passport {
            let plan = Plan::new(self);
            self.making.held = plan.at(plan.window(self.maker)).contains(x, y);
            if self.making.held {
                self.making.scroll = Tween::still(self.making.scroll.at(now));
            }
        }
    }

    pub(crate) fn drag_choices(&mut self, dy: f32, now: f64, velocity: &mut f32, elapsed: f64) {
        if !self.making.held {
            return;
        }
        let plan = Plan::new(self);
        let mut far = -dy / plan.c;
        if elapsed > 0.0 {
            *velocity = *velocity * 0.4 + 0.6 * far / elapsed as f32;
        }
        let (from, limit) = (self.making.scroll.at(now), plan.limit(self.maker));
        // Beyond the end it follows the finger only a little.
        if from + far < 0.0 || from + far > limit {
            far *= 0.35;
        }
        self.making.scroll = Tween::still((from + far).clamp(-30.0, limit + 30.0));
        self.animate(now, 0.02);
    }

    /// The finger let go, and the list rolls on.
    pub(crate) fn fling_choices(&mut self, velocity: f32, now: f64) {
        if !std::mem::take(&mut self.making.held) {
            return;
        }
        let (from, limit) = (self.making.scroll.at(now), Plan::new(self).limit(self.maker));
        let to = (from + velocity * 0.8 / 3.0).clamp(0.0, limit);
        if (to - from).abs() > 0.05 {
            let time = if velocity.abs() < 20.0 { 0.24 } else { 0.8 };
            self.making.scroll.go(now, to, time);
            self.animate(now, time + 0.02);
        }
    }

    /// The buttons that do something else here. Returns whether this was one.
    pub(crate) fn maker_button(&mut self, button: Button, now: f64) -> bool {
        use Button::{Down, L1, L2, Left, R1, R2, Right, Up, X, Y};
        let page = self.maker;
        match button {
            L1 | R1 => {
                let step = if button == R1 { 1 } else { TABS.len() - 1 };
                self.open_tab_of_maker((page + step) % TABS.len(), now);
            }
            L2 | R2 => {
                let step = if button == R2 { 1 } else { GROUPS.len() - 1 };
                let group = (group_of(page) + step) % GROUPS.len();
                self.open_tab_of_maker(GROUPS[group].1.start, now);
            }
            X => {
                let spot = self.spot;
                self.use_spot(Spot::Surprise, now);
                self.spot = spot;
            }
            Y => self.gesture(now),
            Left | Right if matches!(self.spot, Spot::Slide(_)) => {
                let Spot::Slide(index) = self.spot else { return false };
                let Some((part, _)) = TABS[page].steps.get(index) else { return false };
                let (own, last) = (self.prefs.look[*part], COUNTS[*part] - 1);
                let next = if button == Right { own + 1 } else { own.wrapping_sub(1) };
                if next > last {
                    self.sound(Sound::Edge);
                    return true;
                }
                self.slide_look(index, f32::from(next) / f32::from(last), now);
                self.making.slide = None;
                self.save();
            }
            Up | Down | Left | Right => {
                let Some(index) = index_of(self.spot) else { return false };
                let columns = Plan::new(self).columns;
                let next = match button {
                    Left if index % columns > 0 => index - 1,
                    Right if index % columns + 1 < columns => index + 1,
                    Up if index >= columns => index - columns,
                    Down => {
                        // Into a last row that is shorter, too.
                        let last = avatar::choices(page) - 1;
                        let ahead = index / columns < last / columns;
                        if ahead { (index + columns).min(last) } else { usize::MAX }
                    }
                    _ => return false,
                };
                if next >= avatar::choices(page) {
                    return button == Down && {
                        self.sound(Sound::Edge);
                        true
                    };
                }
                self.spot = choice(page, next);
                self.see_choice(true, now);
                self.sound(Sound::Move);
                self.animate(now, 0.25);
            }
            _ => return false,
        }
        true
    }
}

/// Ink on something in the color of the light around what is chosen.
fn on_light(t: &Theme) -> Color {
    if t.cursor.luminance() > 0.22 { Color::hex(0x0b2a33) } else { Color::WHITE }
}

/// An arrow that bends back to where it came from.
fn back(p: &mut Painter, (x, y): (f32, f32), c: f32, ink: Color) {
    const STRIPS: usize = 14;
    let ring = Rect::new(x - 7.2 * c, y - 3.6 * c, 14.4 * c, 9.6 * c);
    // The left half of the loop is open, only its two lines go there.
    let before = p.clip(Rect::new(x, ring.y - c, 8.0 * c, ring.h + 2.0 * c));
    p.stroke(ring, 4.8 * c, 1.8 * c, ink);
    p.unclip(before);
    for (y, long) in [(ring.y, 4.4), (ring.y + ring.h - 1.8 * c, 3.2)] {
        p.fill(Rect::new(x - long * c, y, long * c + 0.3 * c, 1.8 * c), 0.0, ink);
    }
    for strip in 0..STRIPS {
        let part = strip as f32 / STRIPS as f32;
        let high = 7.4 * c * (1.0 - part);
        let left = x + (-3.4 - 4.6 * part) * c;
        p.fill(Rect::new(left, ring.y + 0.9 * c - high / 2.0, 0.5 * c, high), 0.0, ink);
    }
}

/// A check in a small disc, on the choice that the character has.
fn badge(p: &mut Painter, t: &Theme, c: f32, (x, y): (f32, f32)) {
    let disc = Rect::new(x - 7.0 * c, y - 7.0 * c, 14.0 * c, 14.0 * c);
    p.soft(disc.offset(0.0, c), 7.0 * c, 2.4 * c, Color::BLACK.alpha(0.25));
    p.fill(disc, 7.0 * c, t.cursor);
    p.icon(&data::LINE_CHECK, disc.inset(2.6 * c), on_light(t));
}

pub(crate) fn draw(app: &App, p: &mut Painter, desk: &Desk, spots: &[(Rect, Spot)], now: f64) {
    let (t, c) = (desk.t, desk.c);
    let plan = Plan::new(app);
    let page = app.maker;
    let down = |rect: Rect| plan.at(rect).offset(0.0, desk.lift);
    let come = ease_out(app.making.come.at(now));
    // A new page slides in from the side that it is on.
    let slide = 26.0 * c * app.making.side * (1.0 - come);
    let look = app.prefs.look;
    app.stands(lively::Spot::Pass, None);
    if page == ME {
        me(app, p, desk, &plan, now);
    }
    if group_of(page) == 0 || GROUPS[group_of(page)].1.len() == 1 {
        let title = down(Rect::new(LEFT + 4.0, 10.0, plan.size.0 - 176.0 - LEFT - 10.0, 34.0));
        p.text_fit(16.0 * c, title, Left, t.ink, TABS[page].name);
    }
    for (index, name) in ["L1", "R1"].into_iter().enumerate() {
        let disc = down(Rect::new(9.0 + 24.0 * index as f32, 16.0, 22.0, 22.0));
        hub::letter(p, disc, (t.ink, t.panel), name);
    }
    hub::card(p, t, c, down(plan.list), 1.0);
    if page == ME {
        let line = down(Rect::new(plan.list.x + 10.0, plan.list.y + 3.0, plan.list.w - 20.0, 20.0));
        p.text_fit(11.0 * c, line, Left, t.ink, "Start from one of these");
    }
    if let Some(side) = plan.side {
        hub::card(p, t, c, down(side), 1.0);
        for (line, name) in colors(&plan, page).names {
            p.quiet_fit(9.8 * c, down(line), Left, t.muted, name);
        }
        if page == PORTRAIT {
            let picture = Rect::new(side.x + (side.w - 84.0) / 2.0, side.y + 10.0, 84.0, 84.0);
            picture_of(app, p, down(picture), now);
        }
    }
    let worn = app.worn();
    let window = down(plan.window(page));
    let scroll = app.making.scroll.at(now);
    for (rect, spot) in spots {
        let near = desk.near(*spot);
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Surprise => {
                let ink = desk.key(p, *rect, *spot, false);
                desk.icon(p, *rect, &data::LINE_SHUFFLE, 17.0, ink);
            }
            Spot::Undo => {
                let ink = desk.key(p, *rect, *spot, false);
                let some = !app.making.undo.is_empty();
                let ink = if some { ink } else { hub::quiet_glass(t).mix(ink, 0.4) };
                back(p, rect.center(), c, ink);
            }
            Spot::Group(index) => group(p, desk, *rect, index, group_of(page) == index),
            Spot::Tab(index) => {
                let inside = rect.inset(1.5 * c);
                desk.ring(p, inside, 12.0 * c, near);
                let open = index == page;
                if open {
                    hub::glass(p, 0.8 * c, inside, 12.0 * c, t.cursor, 0.0);
                }
                let ink = if open { on_light(t) } else { t.ink.alpha(0.8) };
                p.text_fit(10.8 * c, inside.inset(3.0 * c), Center, ink, TABS[index].name);
            }
            Spot::Nickname => {
                let ink = desk.key(p, *rect, *spot, false);
                let icon = Rect::new(rect.x + rect.w - 32.0 * c, rect.y, 26.0 * c, rect.h);
                desk.icon(p, icon, &data::LINE_EDIT, 14.0, ink);
                let name = Rect::new(rect.x + 14.0 * c, rect.y, rect.w - 48.0 * c, rect.h);
                p.text_fit(14.0 * c, name, Left, ink, app.nickname());
            }
            Spot::Portrait | Spot::Original | Spot::History | Spot::Guestbook => {
                way(app, p, desk, *rect, *spot);
            }
            Spot::Tint(row, color) => {
                let Some((part, _, all)) = TABS[page].tints.get(row).copied() else { continue };
                let paint = Color::hex(all[usize::from(color)]);
                dot(p, desk, *rect, (*spot, paint), look[part] == color);
            }
            Spot::Backdrop(index) => {
                let paint = Color::hex(BACKDROPS[index]);
                dot(p, desk, *rect, (*spot, paint), app.prefs.backdrop == index);
            }
            Spot::Slide(index) => {
                let (part, name) = TABS[page].steps[index];
                let share = match app.making.slide {
                    Some((own, share)) if own == index => share,
                    _ => f32::from(look[part]) / f32::from(COUNTS[part] - 1),
                };
                size(p, desk, *rect, (*spot, name), share);
            }
            _ => {}
        }
    }
    let before = p.clip(window);
    // The chosen one is drawn last, because its light goes beyond its own place.
    let mut tiles: Vec<_> =
        spots.iter().filter_map(|(_, spot)| Some((index_of(*spot)?, *spot))).collect();
    tiles.sort_by_key(|(_, spot)| *spot == desk.spot);
    for (index, spot) in tiles {
        let rect = down(plan.cell(page, index, scroll)).offset(slide, 0.0);
        let own = worn == Some(index);
        tile(app, p, desk, rect, (index, spot), own, now);
    }
    p.unclip(before);
    // Checks lie on the characters.
    p.above_figures();
    if let Some(index) = worn {
        let rect = down(plan.cell(page, index, scroll)).offset(slide, 0.0);
        if rect.intersect(&window).h > 0.0 {
            let before = p.clip(window);
            badge(p, t, c, (rect.x + rect.w - 9.0 * c, rect.y + 9.0 * c));
            p.unclip(before);
        }
    }
    roll(p, t, c, &plan, page, (scroll, desk.lift));
}

/// A bar at the edge of the list says how long it is.
fn roll(p: &mut Painter, t: &Theme, c: f32, plan: &Plan, page: usize, (scroll, lift): (f32, f32)) {
    let limit = plan.limit(page);
    if limit <= 0.0 {
        return;
    }
    let window = plan.window(page);
    let line = plan.at(Rect::new(window.x + window.w - 4.5, window.y + 12.0, 2.6, window.h - 24.0));
    let line = line.offset(0.0, lift);
    let long = line.h * window.h / (window.h + limit);
    let from = line.y + (line.h - long) * (scroll / limit).clamp(0.0, 1.0);
    p.fill(Rect::new(line.x, from, line.w, long), 1.3 * c, t.ink.alpha(0.28));
}

/// A group at the left edge: a glass bubble, with its name below.
fn group(p: &mut Painter, desk: &Desk, rect: Rect, index: usize, open: bool) {
    let (t, c, spot) = (desk.t, desk.c, Spot::Group(index));
    let side = (rect.h - 13.0 * c).min(38.0 * c);
    let place = Rect::new(rect.center().0 - side / 2.0, rect.y + 1.0 * c, side, side);
    desk.ring(p, place, side / 2.0, desk.near(spot));
    let icon = 0.52 * side / c;
    if open && (p.coat.is_classic() || p.is_paper()) {
        hub::bubble(p, c, place, (t.cursor, ICONS[index], icon), 0.0);
    } else if open {
        // Some big themes have the same bubble for every color, so it is a tab there.
        hub::glass(p, 0.8 * c, place, side / 2.0, t.cursor, 0.0);
        desk.icon(p, place, ICONS[index], icon, on_light(t));
    } else {
        hub::glass(p, 0.8 * c, place, side / 2.0, hub::quiet_glass(t), 0.0);
        desk.icon(p, place, ICONS[index], icon, t.ink.alpha(0.85));
    }
    let line = Rect::new(rect.x - 4.0 * c, place.y + side + 0.5 * c, rect.w + 8.0 * c, 11.0 * c);
    p.text_fit(8.6 * c, line, Center, if open { t.ink } else { t.muted }, GROUPS[index].0);
}

/// A color, with a check on the one that is worn.
fn dot(p: &mut Painter, desk: &Desk, rect: Rect, (spot, paint): (Spot, Color), own: bool) {
    let (t, c) = (desk.t, desk.c);
    let round = rect.w / 2.0;
    desk.ring(p, rect, round, desk.near(spot));
    hub::glass(p, 0.7 * c, rect, round, paint, 0.0);
    p.stroke(rect, round, 0.8 * c, t.edge.alpha(0.8));
    if own {
        let ink = if paint.luminance() > 0.4 { Color::hex(0x1d2a33) } else { Color::WHITE };
        desk.icon(p, rect, &data::LINE_CHECK, 0.6 * rect.w / c, ink);
    }
}

/// A slider for a size or a place, with its name above it.
fn size(p: &mut Painter, desk: &Desk, rect: Rect, (spot, name): (Spot, &str), share: f32) {
    let (t, c) = (desk.t, desk.c);
    hub::lit(p, t, c, rect, 10.0 * c, desk.near(spot));
    let line = Rect::new(rect.x + 7.0 * c, rect.y + 2.0 * c, rect.w - 14.0 * c, 15.0 * c);
    p.text_fit(10.0 * c, line, Left, t.ink, name);
    let own = Rect::new(rect.x / c, rect.y / c, rect.w / c, rect.h / c);
    let line = track(own);
    let line = Rect::new(line.x * c, line.y * c, line.w * c, line.h * c);
    hub::groove(p, t, 0.8 * c, line, line.h / 2.0);
    // The color begins in the middle, because that is the usual size.
    let (middle, x) = (line.x + line.w / 2.0, line.x + line.w * share);
    let filled = Rect::new(middle.min(x), line.y + 1.2 * c, (x - middle).abs(), line.h - 2.4 * c);
    p.fill(filled, filled.h / 2.0, t.cursor);
    mixer::knob(p, t, 0.8 * c, (x, line.center().1), 16.0 * c, t.cursor);
}

/// One of the choices: the character with it.
fn tile(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    rect: Rect,
    (index, spot): (usize, Spot),
    own: bool,
    now: f64,
) {
    let (t, c, near) = (desk.t, desk.c, desk.near(spot));
    let page = app.maker;
    let round = 11.0 * c;
    desk.ring(p, rect, round, near);
    let back = t.row.mix(t.edge, 0.10).mix(t.cursor, if own { 0.22 } else { 0.0 });
    p.gradient(rect, round, back.mix(t.panel, 0.55), back);
    let edge = if own { t.cursor } else { t.edge.alpha(0.55) };
    p.stroke(rect, round, if own { 1.6 } else { 0.8 } * c, edge);
    let line = if page == PORTRAIT { 13.0 * c } else { 0.0 };
    let space = Rect::new(rect.x, rect.y, rect.w, rect.h - line).inset(0.8 * c);
    let look = avatar::with(page, index, &app.prefs.look);
    let mut pose = Pose { yaw: 0.16, corner: round - 0.8 * c, ..Pose::default() };
    if page == PORTRAIT {
        (pose.stance, pose.yaw) = (STANCES[index].1, 0.0);
    }
    // The chosen one shows itself from both sides.
    if near > 0.0 && !app.prefs.reduced_motion {
        let turn = (now * 1.9).sin() as f32;
        pose.yaw += near * 0.42 * turn;
    }
    let aspect = space.w / space.h.max(1.0);
    let (high, middle) = if page == PORTRAIT {
        avatar::whole(&look, &pose.stance, aspect, false)
    } else {
        TABS[page].focus.view(&look, aspect, false)
    };
    pose.view = Some((high * (1.0 - 0.05 * near), middle));
    p.figure(&look, false, space, pose);
    if page == PORTRAIT {
        let line = Rect::new(rect.x + 2.0 * c, space.y + space.h - 1.0 * c, rect.w - 4.0 * c, line);
        p.text_fit(8.8 * c, line, Center, t.ink, STANCES[index].0);
    }
}

/// The first page: the picture, the name, and where else it goes from here.
fn me(app: &App, p: &mut Painter, desk: &Desk, plan: &Plan, now: f64) {
    let (t, c) = (desk.t, desk.c);
    let down = |rect: Rect| plan.at(rect).offset(0.0, desk.lift);
    let card = Rect::new(LEFT, TOP, plan.size.0 - EDGE - LEFT, 90.0);
    hub::card(p, t, c, down(card), 1.0);
    let picture = down(Rect::new(card.x + 10.0, card.y + 7.0, 76.0, 76.0));
    picture_of(app, p, picture, now);
    let line = down(Rect::new(card.x + 102.0, card.y + 55.0, card.w - 114.0, 14.0));
    let level = format!("Level {}", app.level_of_player());
    p.quiet_fit(10.4 * c, line, Left, t.muted, &level);
    let hint = "Drag your avatar to turn it. Y makes it move.";
    p.quiet_fit(9.4 * c, line.offset(0.0, 14.0 * c), Left, t.muted, hint);
}

/// The profile picture. A finger can poke and turn it like the large character.
fn picture_of(app: &App, p: &mut Painter, area: Rect, now: f64) {
    let mut pose = app.alive(app.held(now), now);
    pose.yaw += app.life.spin.turned(now)[0];
    let view = avatar::seen(&app.prefs.look, area, &Pose { close: 0.92, ..pose });
    app.stands(lively::Spot::Pass, Some((area, view)));
    profile::portrait(app, p, area, pose);
}

/// A key of the first page, with what is behind it.
fn way(app: &App, p: &mut Painter, desk: &Desk, rect: Rect, spot: Spot) {
    let c = desk.c;
    let ink = desk.key(p, rect, spot, false);
    let icon = match spot {
        Spot::Portrait => &data::LINE_CAMERA,
        Spot::Original => &data::LINE_REMOVE,
        Spot::History => &data::LINE_CLOCK,
        _ => &data::LINE_HEART,
    };
    desk.icon(p, Rect::new(rect.x + 6.0 * c, rect.y, 26.0 * c, rect.h), icon, 15.0, ink);
    let (label, value) = app.maker_text(spot);
    // Hours are enough here, and its own page has the minutes.
    let value = value.split_once(" h ").map_or(value.clone(), |(hours, _)| format!("{hours} h"));
    let inside = Rect::new(rect.x + 35.0 * c, rect.y, rect.w - 45.0 * c, rect.h);
    let long = p.fonts.width((10.8 * c).round(), label) + 6.0 * c;
    p.text_fit(10.8 * c, inside, Left, ink, label);
    let rest = Rect::new(inside.x + long, inside.y, (inside.w - long).max(1.0), inside.h);
    p.quiet_fit(9.6 * c, rest, Right, desk.t.muted, &value);
}

/// The large character while it is made. It stands on the ground, and what is close goes down to
/// the edge of the screen.
pub(crate) fn stage(app: &App, p: &mut Painter, rise: f32, now: f64) {
    if rise <= 0.0 {
        return;
    }
    let stage = p.stage;
    let look = app.prefs.look;
    let mut pose = profile::at_home(app, now);
    pose.yaw += 2.4 * (1.0 - rise);
    let aspect = stage.w / stage.h.max(1.0);
    let alone = app.is_alone();
    let (high, middle) = if app.maker == PORTRAIT {
        let own = app.making.view(&look, aspect, alone, now);
        let all = avatar::whole(&look, &pose.stance, aspect, true);
        // On the way from another page it goes from what showed there.
        let t = app.making.near.at(now);
        (mix(own.0, all.0, t), mix(own.1, all.1, t))
    } else {
        app.making.view(&look, aspect, alone, now)
    };
    // It grows up from the ground, because it can't be seen through.
    let part = 0.06 + 0.94 * rise;
    let low = middle - high / 2.0;
    let high = high / part;
    let view = (high, low + high / 2.0);
    pose.view = Some(view);
    profile::shadow(p, stage, view, avatar::footprint(&look, &pose, view), rise);
    app.stands(lively::Spot::Stage, (rise > 0.9).then_some((stage, view)));
    p.figure(&look, true, stage, pose);
}

/// Whether a press beside the page has nothing to do.
pub fn hit(app: &App, x: f32, y: f32) -> Option<Action> {
    grab(app, x, y).or_else(|| rooms::hit(app, x, y).map(Action::Spot))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clock is right above the character on one screen, and a head that is cut there ends in a
    /// line.
    #[test]
    fn a_close_look_keeps_the_head_whole_on_one_screen() {
        for tab in TABS {
            let making = Making { focus: [tab.focus; 2], ..Making::default() };
            for height in 0..COUNTS[avatar::HEIGHT] {
                let mut look = avatar::START;
                look[avatar::HEIGHT] = height;
                for aspect in [0.6, 1.0, 1.8] {
                    let (high, middle) = making.view(&look, aspect, true, 0.0);
                    assert!(middle + high / 2.0 >= avatar::over(&look) - 0.001, "{}", tab.name);
                    let (near, at) = making.view(&look, aspect, false, 0.0);
                    assert!(high >= near && middle - high / 2.0 - (at - near / 2.0) < 0.001);
                }
            }
        }
    }
}

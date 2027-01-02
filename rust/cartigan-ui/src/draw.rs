//! Draws both screens from the current state.

use std::sync::Arc;

use crate::app::change::is_choice;
use crate::app::{
    App, Button, LibraryState, Menu, Naming, Panel, PlayTool, RITUAL_FULL, Row, SETTINGS, Screen,
    Tab, Tool, View, duration,
};
use crate::art::{Image, Source};
use crate::companion;
use crate::geometry::Rect;
use crate::guide;
use crate::home;
use crate::hub;
use crate::layout::{self, unit};
use crate::lively;
use crate::machines::LONG;
use crate::pace::Cost;
use crate::paint::{Align, Painter, Studio};
use crate::passage::MENU_DIM;
use crate::prefs::{Motion, Progress, Ritual};
use crate::profile;
use crate::rooms;
use crate::scene::{Scene, Wallpaper};
use crate::sheets;
use crate::shelf;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage::{self, Piece};
use crate::text::{self, Weight};
use crate::theme::{Color, NIGHT_INK, NIGHT_MUTED, SHADOW, Theme, ThemeName, VEIL};
use crate::tween::{mix, phase, swing};
use crate::{
    about, ayn, charge, entry, finds, gallery, messages, mixer, notices, saver, stamps, store,
    tones, typing,
};

use Align::{Center, Left, Right};

/// How much the lower screen dims while the controller works the upper one.
const UPPER_DIM: f32 = 0.5;

impl App {
    /// The size from which letters are titles. On a Thor it is 42 pixels on both screens.
    pub(crate) fn lead(&self, screen: Screen) -> f32 {
        let (own, thor) = match screen {
            Screen::Upper => (layout::upper(self), layout::base((1920.0, 1080.0), screen)),
            Screen::Lower => (layout::lower(self), layout::base((1240.0, 1080.0), screen)),
        };
        text::TITLE * own / thor
    }

    /// Draws one screen into its painter. The painter then holds everything the GPU needs.
    pub fn draw(&mut self, screen: Screen, painter: &mut Painter, now: f64) {
        let (w, h) = self.size(screen);
        painter.begin(w, h);
        painter.fonts.lead = self.lead(screen);
        painter.unit =
            if screen == Screen::Upper { layout::upper(self) } else { layout::lower(self) };
        self.follow_dress(now);
        self.follow_water(now);
        let theme = self.theme();
        painter.wear(&theme);
        painter.tint = self.hour_tint(&theme);
        painter.console = self.scheme().is_some();
        if let (Some((stage, _)), Screen::Upper) = (self.stand(), screen) {
            (painter.stage, painter.caption) = (stage, self.caption());
        } else if screen == Screen::Upper {
            crate::console::steps_aside(self, painter, now);
        }
        painter.over_all = self.is_overlay() && screen == Screen::Lower;
        if painter.over_all && self.entry.is_some() {
            // One window has the whole animation, and it is on the other half.
            return painter.foreground();
        }
        if saver::draw(self, painter, screen, now) {
            if self.prefs.show_rate {
                rate(self, painter, screen);
            }
            return;
        }
        match screen {
            Screen::Upper if self.problem.is_some() => crate::error::upper(self, painter, now),
            Screen::Upper => upper(self, painter, now),
            Screen::Lower => lower(self, painter, now),
        }
        if painter.split == usize::MAX {
            painter.foreground();
        }
        self.pass(screen, painter, now);
        let bare = !painter.has_wallpaper() && !painter.over_all;
        if painter.passage.is_some() && bare {
            // Around a page that is still growing.
            self.wallpaper(painter, screen, now);
        }
        let t = self.theme();
        painter.wear(&t);
        let u = if screen == Screen::Upper { layout::upper(self) } else { layout::lower(self) };
        // After the passage from one page to another, so it stays where it is meanwhile.
        if screen == Screen::Lower {
            toast(self, painter, &t, u, now);
        }
        saver::veil(self, painter, now);
        // Below, only where the upper screen belongs to a game.
        if screen == Screen::Upper || self.view == View::Playing {
            notices::banner(self, painter, screen, &t, u, now);
            mixer::bar(self, painter, screen, &t, u, now);
        }
        store::draw(self, painter, screen, now);
        ayn::draw(self, painter, screen, &t, now);
        charge::draw(self, painter, screen, &t, now);
        let covered = entry::draw(self, painter, screen, now);
        picker_overlay(self, painter, &t, screen, u, now);
        let own_light = !self.prefs.same_light && self.alone.is_none();
        let mut dark = 0.0;
        if screen == Screen::Lower && own_light && self.prefs.lower_light < 100 {
            // The Thor's lower screen is an OLED too, so darker pixels really take less.
            dark = 1.0 - f32::from(self.prefs.lower_light) / 100.0;
        }
        if screen == Screen::Lower && self.upper_focus {
            // The controller is above, so this one steps back.
            dark = 1.0 - (1.0 - dark) * (1.0 - UPPER_DIM);
        }
        if dark > 0.0 {
            if !covered {
                painter.above_figures();
            }
            painter.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK.alpha(dark));
        }
        if self.prefs.show_rate {
            rate(self, painter, screen);
        }
    }

    /// The wallpaper. Both screens show the same moment, so they line up.
    fn wallpaper(&mut self, painter: &mut Painter, screen: Screen, now: f64) {
        let theme = self.theme();
        self.wallpaper_in(painter, screen, &theme, false, now);
    }

    /// The wallpaper in the colors of any theme. `night` is for a game, in the dark theme.
    pub(crate) fn wallpaper_in(
        &mut self,
        painter: &mut Painter,
        screen: Screen,
        theme: &Theme,
        night: bool,
        now: f64,
    ) {
        // Where they stand still, they stand like this.
        let moves = self.prefs.waves && !self.prefs.reduced_motion;
        let time = if moves { now } else { 3.2 };
        let lower = screen == Screen::Lower;
        let all = theme.waves;
        let mood = self.mood(now);
        painter.studio = Studio::new(all.sky, all.deep, all.glint, mood);
        if self.wallpaper_now() == Wallpaper::Picture {
            painter.paper = self.paper(screen, theme.name, moves, painter.tint, now);
            if let Some(paper) = &painter.paper {
                // Glass and varnish take on its colors.
                let [ink, ..] = paper.image.inks;
                let sky = all.sky.mix(paper.image.tint, 0.4);
                painter.studio = Studio::new(sky, all.deep.mix(ink, 0.4), all.glint, mood);
                if paper.shown >= 1.0 {
                    return;
                }
            }
        } else {
            self.put_papers_away();
        }
        // Behind a picture too, until it is there.
        let (scene, leaving) = if night {
            (self.night_scene(theme.name, time, now), [None; 2])
        } else {
            self.scenes(lower, time, now)
        };
        let (walk, rings) = self.water(now);
        let beside = self.is_overlay() && !self.is_stacked();
        let stirred = |scene: Scene| Scene { walk, rings, beside, ..scene };
        (painter.scene, painter.leaving) =
            (Some(stirred(scene)), leaving.map(|old| old.map(stirred)));
        if !lower && let Some(room) = self.room(time, now) {
            if room.shown < 1.0 {
                painter.room = Some(room);
            } else {
                (painter.scene, painter.leaving) = (Some(room), [None; 2]);
            }
        }
    }
}

/// The pages of the folders stand before the same moving wallpaper as the upper screen.
fn floor(app: &mut App, p: &mut Painter, t: &Theme, now: f64) {
    if app.is_overlay() {
        // The scene is there already, but its light falls on the small pieces too. Only a page of
        // its own needs a card.
        app.wallpaper(p, Screen::Lower, now);
        (p.scene, p.leaving, p.paper) = (None, [None; 2], None);
        if app.is_card() {
            // In a tall window its lower corners are below the edge.
            let ((w, h), c) = (p.size, layout::lower(app));
            let below = if app.is_stacked() { 30.0 * c } else { 0.0 };
            p.fill(Rect::new(0.0, 0.0, w, h + below), 18.0 * c, t.panel.alpha(0.94));
        }
        return;
    }
    app.wallpaper(p, Screen::Lower, now);
    home::veil(app, p, t, now);
}

/// The same behind a page full of text, under a thicker haze.
fn quiet_floor(app: &mut App, p: &mut Painter, t: &Theme, now: f64) {
    floor(app, p, t, now);
    if app.is_overlay() {
        return;
    }
    let much = if t.name == ThemeName::Light { 0.5 } else { 0.42 };
    p.fill(Rect::new(0.0, 0.0, p.size.0, p.size.1), 0.0, t.back.alpha(much));
}

/// How smoothly the screen really runs.
fn rate(app: &App, p: &mut Painter, screen: Screen) {
    let u = if screen == Screen::Upper { layout::upper(app) } else { layout::lower(app) };
    let (frames, missed) = app.rates[screen as usize];
    let mut text = format!("{frames} fps, {missed} missed");
    if let Some(all) = app.insert_rate {
        let (drawn, late) = all[screen as usize];
        text += &format!(". Insert: {drawn} of {} frames", drawn + late);
    }
    // What one frame costs, and what it may cost.
    let part = |name: &str, cost: Option<Cost>| {
        cost.map(|cost| format!("{name} {:.1} ms, worst {:.1}", cost.typical, cost.worst))
    };
    let [processor, chip] = app.costs[screen as usize];
    let parts: Vec<String> =
        [part("Frame", processor), part("GPU", chip)].into_iter().flatten().collect();
    let mut lines = vec![text];
    if !parts.is_empty() {
        let room = 1000.0 / app.hertz[screen as usize].max(1.0);
        lines.push(format!("{}. Limit {room:.1} ms", parts.join(". ")));
    }
    p.above_figures();
    let px = 11.0 * u;
    let wide = lines.iter().map(|line| p.fonts.width(px.round(), line)).fold(0.0, f32::max);
    let tall = 15.0 * u * lines.len() as f32;
    let rect = Rect::new(8.0 * u, p.size.1 - 11.0 * u - tall, wide + 16.0 * u, tall + 3.0 * u);
    p.fill(rect, 9.0 * u, Color::BLACK.alpha(0.72));
    for (i, line) in lines.iter().enumerate() {
        let y = rect.y + (1.5 + 15.0 * i as f32) * u;
        p.text_fit(px, Rect::new(rect.x + 8.0 * u, y, wide, 15.0 * u), Left, Color::WHITE, line);
    }
}

// Upper screen ------------------------------------------------------------------------------------

/// The player and the date on the left, and the time and battery on the right.
fn status(app: &App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let u = if app.is_wide() { p.size.1 / 460.0 } else { u };
    let (w, _) = p.size;
    // The player, like the account on a console.
    let face = Rect::new(17.0 * u, 9.0 * u, 36.0 * u, 36.0 * u);
    // It gets a little larger while something happens to it.
    let much = app.feeling(now).filter(|_| !app.prefs.reduced_motion).map_or(0.0, |(mood, age)| {
        let long = mood.seconds().min(2.0);
        phase(age, 0.0, 0.3) * (1.0 - phase(age, long - 0.45, long))
    });
    // Both ends of the line lie on glass, like the keys below.
    let glass = hub::quiet_glass(t).alpha(0.84);
    let plate = |x: f32, wide: f32| Rect::new(x, 7.0 * u, wide, 40.0 * u);
    let gap = 15.0 * u;
    // Some pages of a square screen have their piece between the two.
    let tight = app.is_square() && app.is_stacked();
    let mut pad = if tight { 11.0 } else { 16.0 } * u;
    let level = app.status.battery;
    let share = level.map(|level| format!("{level}%"));
    let share = share.as_deref();
    // Only the time is strong.
    let (strong, quiet) = (Weight::Plain, Weight::Quiet);
    // Beside the letters: the picture and the battery, and the room around them.
    let picture = 46.0 * u;
    let cell = share.map_or(0.0, |_| (15.0 + 7.0 + CELL.0 + 4.0) * u);
    let end = |pad: f32| if share.is_some() { 12.0 * u } else { pad };
    let room = |pad: f32| w - 40.0 * u - picture - 2.0 * pad - cell - end(pad);
    // Some languages write a day or a time at length. Then the letters get smaller.
    let mut size = u;
    let widths = |p: &mut Painter, size: f32| {
        let day = reading(p, size, None, quiet, &app.status.date);
        let time = reading(p, size, None, strong, &app.status.clock);
        (day, time, share.map_or(0.0, |text| reading(p, size, None, quiet, text)))
    };
    let (mut date, mut clock, mut charge) = widths(p, size);
    if date + clock + charge > room(pad) {
        pad = 11.0 * u;
    }
    while date + clock + charge > room(pad) && size > 0.8 * u {
        size -= 0.04 * u;
        (date, clock, charge) = widths(p, size);
    }
    // And the few that are still too long end earlier.
    let left_over = (room(pad) - clock - charge).max(0.0);
    let mut day = std::borrow::Cow::from(&app.status.date);
    if date > left_over {
        day = p.fonts.fit((READING * size).round(), &day, left_over).into();
        date = reading(p, size, None, quiet, &day);
    }
    let wide = pad + clock + cell + charge + end(pad);
    let bell = 20.0 * u;
    let count = app.notice_count().min(99).to_string();
    let notes = gap + bell + reading(p, size, None, quiet, &count);
    let short = picture + date + pad;
    // The menu shows how many there are, too, so they only stand here where there is room.
    let apart = if tight { 110.0 } else { 10.0 } * u;
    let fits = w > 400.0 * u && w - 30.0 * u - short - notes - wide >= apart;
    let notes = if fits && app.notice_count() > 0 { notes } else { 0.0 };
    let left = plate(15.0 * u, short + notes);
    hub::glass(p, u, left, left.h / 2.0, glass, 0.0);
    let face = face.scaled(1.0 + 0.2 * much);
    // The picture and the day beside it. Behind them is the bell.
    let own = Rect { w: short.min(left.w), ..left };
    app.stands(lively::Spot::Picture, Some((own, (1.0, 0.0))));
    p.soft(face.offset(0.0, 1.4 * u), 18.0 * u, 3.6 * u, Color([0.024, 0.094, 0.208, 0.22]));
    let frame = app.picture_frame();
    let (edge, inner) = if frame == 0 { (0.0, 1.6) } else { (1.6, 1.8) };
    stamps::frame(p, face.inset(-edge * u), frame);
    profile::portrait(app, p, face.inset(inner * u), app.alive(app.held(now), now));
    // Capitals and figures stand in the middle of the glass.
    let base = left.center().1 + 0.365 * READING * size;
    let mut x = left.x + picture;
    reading(p, size, Some(((x, base), t.ink)), quiet, &day);
    if notes > 0.0 {
        x += date + gap;
        let side = 16.0 * u;
        p.icon(&data::LINE_BELL, Rect::new(x, left.center().1 - side / 2.0, side, side), t.ink);
        reading(p, size, Some(((x + bell, base), t.ink)), quiet, &count);
    }
    let right = plate(w - 15.0 * u - wide, wide);
    hub::glass(p, u, right, right.h / 2.0, glass, 0.0);
    let x = right.x + pad;
    reading(p, size, Some(((x, base), t.ink)), strong, &app.status.clock);
    let (Some(level), Some(text)) = (level, share) else { return };
    reading(p, size, Some(((x + clock + 15.0 * u, base), t.ink)), quiet, text);
    let (w, h) = (CELL.0 * u, CELL.1 * u);
    let place = Rect::new(right.x + wide - 16.0 * u - w, right.center().1 - h / 2.0, w, h);
    // It grows for a moment when the charger goes in.
    battery(app, p, t, place.scaled(1.0 + app.battery_beat(now)), level, now);
}

/// Size of what the upper screen says about the day.
const READING: f32 = 15.4;

/// A date, a time or a share. What belongs to a number, such as PM or %, is smaller than it. Returns
/// how wide it is, and only measures without a place.
fn reading(
    p: &mut Painter,
    u: f32,
    place: Option<((f32, f32), Color)>,
    weight: Weight,
    text: &str,
) -> f32 {
    let (large, small) = ((READING * u).round(), (11.2 * u).round());
    let numbers = text.chars().any(|c| c.is_ascii_digit());
    // Words are only signs where a time or a share stands: a date has them on their own.
    let whole = !text.contains([':', '%']) || !numbers;
    let mut wide = 0.0;
    let mut part = |p: &mut Painter, weight: Weight, px: f32, up: f32, text: &str| {
        if let Some(((x, y), color)) = place {
            p.line(weight, px, (x + wide, y - up), color, text);
        }
        wide += p.fonts.width_in(weight, px, text);
    };
    if whole {
        part(p, weight, large, 0.0, text);
        return wide;
    }
    let mut buffer = [0; 4];
    for c in text.chars() {
        let sign = &*c.encode_utf8(&mut buffer);
        match c {
            '0'..='9' => part(p, weight, large, 0.0, sign),
            // Between figures it stands in the middle of their height.
            ':' => part(p, weight, large, 0.08 * large, sign),
            // As narrow as the smaller size.
            _ => part(p, Weight::Quiet, small, 0.0, sign),
        }
    }
    wide
}

/// The battery at the top of the screen, without its nose.
const CELL: (f32, f32) = (33.0, 19.0);

/// A small toy: a thick shell, and a glossy candy in it that is as long as the battery is full. It
/// never moves by itself.
fn battery(app: &App, p: &mut Painter, t: &Theme, body: Rect, level: u8, now: f64) {
    const NIGHT: Color = Color::hex(0x123038);
    let u = body.w / CELL.0;
    let charging = app.status.charging;
    let [light, deep] = match level {
        0..=15 if !charging => [0xff9c8a, 0xee4632],
        0..=35 if !charging => [0xffdc78, 0xf59f1b],
        _ => [0x8df5b8, 0x17b87b],
    }
    .map(Color::hex);
    let (shell, well) = match t.name {
        ThemeName::Light => (NIGHT, Color::WHITE),
        _ => (Color::WHITE, NIGHT),
    };
    let round = 7.6 * u;
    let nose = Rect::new(body.x + body.w - 2.0 * u, body.center().1 - 3.8 * u, 5.2 * u, 7.6 * u);
    p.fill(nose, 2.4 * u, shell);
    p.fill(body, round, shell);
    p.fill(body.inset(2.0 * u), round - 2.0 * u, well);
    let room = body.inset(3.3 * u);
    let share = f32::from(level.min(100)) / 100.0;
    // Nearly empty it is a ball, and it grows from there.
    let candy = Rect { w: mix(0.82 * room.h, room.w, share), ..room };
    let soft = round - 3.3 * u;
    p.gradient(candy, soft, light, deep);
    let before = p.clip(candy.inset(1.2 * u));
    if charging && app.prefs.waves && !app.prefs.reduced_motion {
        // A shine runs through it, as long as the wallpaper moves anyway.
        let at = candy.x + candy.w * (1.6 * (now / 2.6).fract() as f32 - 0.3);
        let shine = Rect::new(at - 1.6 * u, candy.y + 2.0 * u, 3.2 * u, candy.h - 4.0 * u);
        p.soft(shine, 1.6 * u, 2.4 * u, Color::WHITE.alpha(0.7));
    }
    p.unclip(before);
    // Its gloss: a dash, and a dot where there is room for one.
    let (x, y) = (candy.x + 3.3 * u, candy.y + 2.8 * u);
    let long = (candy.w - 11.0 * u).clamp(0.6 * u, 6.0 * u);
    let gloss = [Color::WHITE.alpha(0.9); 2];
    p.dash((x, y), (x + long, y), 1.9 * u, gloss);
    if long > 3.0 * u {
        p.dash((x + long + 3.2 * u, y), (x + long + 3.3 * u, y), 1.9 * u, gloss);
    }
    if charging {
        // A bolt of its own, across the shell.
        let (x, y) = body.center();
        let at = |(dx, dy): (f32, f32)| (x + dx * u, y + dy * u);
        let lines =
            [((2.4, -8.2), (-3.4, 0.7)), ((-3.4, 0.7), (3.4, -0.7)), ((3.4, -0.7), (-2.4, 8.2))];
        for (thick, color) in [(6.2, NIGHT), (3.2, Color::hex(0xffd23f))] {
            for (from, to) in lines {
                p.dash(at(from), at(to), thick * u, [color; 2]);
            }
        }
    }
}

/// Size of the name of whatever stands on the upper screen.
pub(crate) const TITLE: f32 = 28.96;

/// Text on the wallpaper, with a shadow under it.
pub(crate) fn title(
    p: &mut Painter,
    t: &Theme,
    px: f32,
    x: f32,
    y: f32,
    align: Align,
    alpha: f32,
    text: &str,
) -> f32 {
    p.text(px, x, y + px * 0.07, align, t.title_shadow.alpha(alpha), text);
    p.text(px, x, y, align, t.title.alpha(alpha), text)
}

/// How wide a line on the upper half can be. `margin` is what stays free on a screen of its own.
pub(crate) fn side_room(p: &Painter, u: f32, margin: f32) -> f32 {
    let narrow = p.stage.w < 600.0 * u;
    p.stage.w - if narrow { margin.min(28.0) } else { margin } * u
}

/// On one screen the name stands where things of the wallpaper float. The air behind it is a little
/// thicker there, up to the edges of the screen, so the words are easy to read. It lies behind the
/// piece, and there is none before a wallpaper that is calm at that place.
fn haze(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let (much, colors) = app.prefs.wallpaper.air(t.name, crate::dress::color(app.prefs.hue));
    let much = if app.names_piece() { much } else { 0.0 };
    if app.haze.target().to_bits() != much.to_bits() {
        let time = app.seconds(0.3);
        app.haze.go(now, much, time);
        app.animate_screen(Screen::Upper, now, time);
    }
    let much = app.haze.at(now);
    if much <= 0.0 {
        return;
    }
    let (w, h) = p.size;
    let (air, blur) = if app.is_wide() {
        (Rect::new(-0.3 * w, 0.21 * h, 0.78 * w, 0.31 * h), 0.17 * h)
    } else {
        let (_, top) = stage::corner(p, u);
        (Rect::new(-0.3 * w, (top + 314.0) * u, 1.6 * w, 80.0 * u), 44.0 * u)
    };
    p.mist(air, blur, colors.map(|color| color.alpha(much)));
}

/// The name of whatever stands on the upper screen, and one line about it. Folders, games and all
/// the others look the same here.
fn piece_caption(
    p: &mut Painter,
    t: &Theme,
    u: f32,
    (alpha, dx, dy): (f32, f32, f32),
    name: &str,
    line: &str,
) {
    let (_, top) = stage::corner(p, u);
    let (beside, shown) = p.caption;
    if beside {
        let alpha = alpha * shown;
        if alpha <= 0.0 {
            return;
        }
        // Beside the piece, like the logo of a game.
        // A screen of its own has more room below the line at the top.
        let console = crate::console::Plan::of(p.coat.outfit).is_some();
        let high = if console && p.stage.h >= p.size.1 { 0.45 } else { 0.34 };
        let (x, y) = (0.055 * p.size.0 + dx * u, (high * p.size.1) + dy * u);
        let room = 0.47 * p.size.0;
        let large = 0.085 * p.size.1;
        let long = p.fonts.wrap(large, name, room, 3).len() > 2;
        let size = if long { 0.068 * p.size.1 } else { large };
        let lines = p.fonts.wrap(size, name, room, 2);
        let first = y - (lines.len() as f32 - 1.0) * 0.6 * size;
        let below = first + (lines.len() as f32 - 1.0) * 1.12 * size + 0.065 * p.size.1;
        let long = lines.iter().map(|text| p.fonts.width_in(Weight::Title, size, text));
        let long = long.fold(p.fonts.width(0.042 * p.size.1, line).min(room), f32::max);
        let ends = (first - 1.05 * size, below + 0.03 * p.size.1);
        // Other themes keep the sheet they already have.
        if !p.coat.is_classic() && !p.is_paper() && !(console && p.stage.h >= p.size.1) {
            hub::label(p, t, u, (x + long / 2.0, long), ends, alpha);
        } else {
            let wide = (long + 40.0 * u).min(p.size.0 - 12.0 * u);
            let rect = Rect::new(x - 20.0 * u, ends.0, wide, ends.1 - ends.0);
            hub::backing(p, t, rect, 16.0 * u, alpha);
        }
        for (at, text) in lines.iter().enumerate() {
            title(p, t, size, x, first + at as f32 * 1.12 * size, Left, alpha, text);
        }
        // On a square screen a long one would reach the piece.
        let small = 0.042 * p.size.1;
        let wide = p.fonts.width(small.round(), line);
        let px = if wide > room { (small * (room / wide).max(0.7)).floor() } else { small };
        let line = p.fonts.fit(px.round(), line, room);
        title(p, t, px, x, below, Left, alpha, &line);
        return;
    }
    // Only a console theme moves its caption aside and fades it.
    let console = p.console;
    let alpha = if console { alpha * shown } else { alpha };
    let px = TITLE * u;
    let name = p.fonts.fit(px.round(), name, side_room(p, u, 90.0));
    let x = p.stage.center().0 + dx * u;
    let wide = p.fonts.width(px.round(), &name).max(p.fonts.width((15.4 * u).round(), line));
    let ends = ((top + 316.0 + dy) * u, (top + 380.0 + dy) * u);
    if p.size.1 > p.size.0 && !p.coat.is_classic() {
        // A tall window has the hills of a wallpaper here, not its foreground.
        hub::label(p, t, u, (x, wide), ((top + 311.0 + dy) * u, (top + 382.0 + dy) * u), alpha);
    } else {
        let wide = (wide + 40.0 * u).min(p.size.0 - 12.0 * u);
        let rect = Rect::new(x - wide / 2.0, ends.0, wide, ends.1 - ends.0);
        hub::backing(p, t, rect, 16.0 * u, alpha);
    }
    title(p, t, px, x, (top + 344.8 + dy) * u, Center, alpha, &name);
    subtitle(p, t, u, x, (top + 370.0 + dy) * u, alpha, line);
}

fn subtitle(p: &mut Painter, t: &Theme, u: f32, x: f32, y: f32, alpha: f32, text: &str) {
    let px = 15.4 * u;
    let text = p.fonts.fit(px.round(), text, side_room(p, u, 90.0));
    title(p, t, px, x, y, Center, alpha, &text);
}

/// A button's letter in a circle, and what it does. Returns where the next one starts.
fn hint(p: &mut Painter, u: f32, x: f32, y: f32, colors: [Color; 3], key: &str, text: &str) -> f32 {
    let [disc, letter, ink] = colors;
    let circle = Rect::new(x, y - 9.0 * u, 18.0 * u, 18.0 * u);
    hub::letter(p, circle, (disc, letter), key);
    x + 23.0 * u + p.text(12.0 * u, x + 23.0 * u, y + 4.2 * u, Left, ink, text) + 12.0 * u
}

/// A key at the top of a page, like the ones on Home. It ends at `right`. Returns where the next one
/// ends.
fn head_key(p: &mut Painter, t: &Theme, c: f32, right: f32, key: &str, text: &str) -> f32 {
    let (side, px) = (18.0 * c, 12.8 * c);
    let long = p.fonts.width(px.round(), text);
    let wide = side + long + 21.0 * c;
    let plate = Rect::new(right - wide, 8.0 * c, wide, 30.0 * c);
    hub::glass(p, c, plate, plate.h / 2.0, hub::quiet_glass(t), 0.0);
    let dot = Rect::new(plate.x + 7.0 * c, plate.center().1 - side / 2.0, side, side);
    hub::letter(p, dot, (t.ink, t.panel), key);
    let word = Rect::new(dot.x + side + 5.0 * c, plate.y, long + 2.0 * c, plate.h);
    p.text_fit(px, word, Left, t.ink, text);
    plate.x - 6.0 * c
}

/// The name of a folder or a game, and the line below it.
fn named(app: &App, piece: Piece) -> Option<(String, String)> {
    match piece {
        Piece::Folder(index) if index < app.filters.len() => Some(app.folder_caption(index)),
        Piece::Game(index) if index < app.games.len() => {
            let facts = app.panel == Panel::Activity;
            let line = match facts {
                true => app.play_facts(index),
                _ if app.shows_quick(index) => app.quick_line(index),
                _ => app.game_line(index),
            };
            Some((app.names[index].clone(), line))
        }
        Piece::Record(song) => {
            let state = if app.hears_music() { "" } else { "Paused · " };
            Some((app.song_title(song).to_owned(), format!("{state}{}", app.song_line(song))))
        }
        _ => None,
    }
}

fn upper(app: &mut App, p: &mut Painter, now: f64) {
    app.stands(lively::Spot::Stage, None);
    app.stands(lively::Spot::Picture, None);
    // Another page forgets them.
    let beside = app.about.take_beside();
    let (w, h) = p.size;
    let u = layout::upper(app);
    let t = app.theme();
    if let View::Manual { page, .. } = app.view {
        p.drop_pictures();
        return manual_page(app, p, page, now);
    }
    if app.panel == Panel::About && about::upper(app, p, u, now) {
        return;
    }
    p.drop_page_art();
    app.wallpaper(p, Screen::Upper, now);
    if app.view == View::Playing {
        p.drop_pictures();
        p.foreground();
        let below = app.plays_below();
        if below && app.dim(now) >= 1.0 {
            // The game is on the other screen, and this one is an OLED.
            return p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK);
        }
        status(app, p, &t, u, now);
        let words =
            if below { "Running below. Tap here to pause it." } else { "Running in your emulator" };
        let name = app.session_game().map_or("", |index| &app.names[index]);
        let name = p.fonts.fit((TITLE * u).round(), name, w * 0.8);
        let wide = [(TITLE * u, &*name), (15.4 * u, words)];
        let wide = wide.map(|(px, text)| p.fonts.width(px.round(), text));
        let (x, y) = (w / 2.0, h * 0.5);
        hub::label(p, &t, u, (x, wide[0].max(wide[1])), (y - 34.0 * u, y + 41.0 * u), 1.0);
        title(p, &t, TITLE * u, w / 2.0, h * 0.5, Center, 1.0, &name);
        subtitle(p, &t, u, w / 2.0, h * 0.5 + 27.0 * u, 1.0, words);
        return;
    }
    if app.is_overlay() && app.issue_covers() {
        // The other half lies over all of it.
        return p.foreground();
    }
    if app.shows_shots() {
        let away = app.shot_whole(now);
        if !app.is_stacked() && away < 1.0 {
            // A picture that fills the screen gets the place of the line at the top.
            let from = p.mark();
            status(app, p, &t, u, now);
            p.lift(from, 60.0 * u * away);
        }
        return gallery::upper(app, p, &t, now);
    }
    if app.is_covered() {
        return covered(app, p, &t, u, now);
    }
    if app.shows_finds() {
        p.foreground();
        status(app, p, &t, u, now);
        return finds::upper(app, p, &t, u, now);
    }
    if app.panel == Panel::Equalizer {
        p.foreground();
        status(app, p, &t, u, now);
        return tones::upper(app, p, &t, u, now);
    }
    if app.shows_issue() && !app.is_slim() {
        p.foreground();
        status(app, p, &t, u, now);
        let size = crate::issue::draw(app, p, &t, u, None);
        app.drew_issue(Screen::Upper, size.is_some());
        return;
    }
    if let Some(card) = app.card() {
        p.foreground();
        status(app, p, &t, u, now);
        if app.is_row() {
            // The menu brings its own words.
            return;
        }
        return guide::draw(app, p, &t, u, &card, now);
    }
    crate::console::crowd(app, p, u, now);
    about::prints(app, p, u, now, beside);
    haze(app, p, &t, u, now);
    let scene = stage::build(app, p, u, now);
    p.foreground();
    if let Some(t) = scene.insert {
        stage::slot(p, u, t, !app.upside_down());
    }
    status(app, p, &t, u, now);
    if app.seated() {
        return paused(app, p, &t, u, scene.caption.0);
    }
    if let Some((name, line)) = app.store_caption() {
        return piece_caption(p, &t, u, scene.caption, &name, &line);
    }
    if let Some((name, line)) = app.before.and_then(|piece| named(app, piece))
        && let Some(leaving) = scene.leaving
    {
        piece_caption(p, &t, u, leaving, &name, &line);
    }
    if let Some((name, line)) = named(app, app.piece) {
        return piece_caption(p, &t, u, scene.caption, &name, &line);
    }
    match app.piece {
        Piece::Avatar if app.in_guestbook() => {
            let (title, note) = app.guest_caption();
            piece_caption(p, &t, u, scene.caption, title, note);
        }
        // Its own page has the name, and it needs the room.
        Piece::Avatar if app.panel == Panel::Passport => {}
        Piece::Avatar => {
            let level = format!("Level {}", app.level_of_player());
            piece_caption(p, &t, u, scene.caption, app.nickname(), &level);
        }
        _ => {
            let (name, text) = if app.library == LibraryState::Scanning {
                ("Looking for games", "This can take a minute for a large library.")
            } else {
                let alone = "Pick your ROMs folder to begin.";
                let usual = "Pick your ROMs folder on the lower screen.";
                ("Cartigan", if app.is_alone() { alone } else { usual })
            };
            let (w, h) = (p.stage.w, p.stage.h);
            let u = if app.is_card() && !app.is_stacked() { guide::word_unit(p, u) } else { u };
            let side = 92.0 * u;
            let mark = Rect::new((w - side) / 2.0, h * 0.24, side, side);
            p.icon(&data::BRAND, mark, t.title);
            let px = 15.0 * u;
            let lines = p.fonts.wrap(px, text, side_room(p, u, 90.0), 3);
            let wide = lines
                .iter()
                .map(|line| p.fonts.width(px.round(), line))
                .fold(p.fonts.width((TITLE * u).round(), name), f32::max);
            let wide = (wide + 40.0 * u).min(p.size.0 - 12.0 * u);
            let high =
                (TITLE + 8.0) * u + 26.0 * u + 20.0 * u * lines.len().saturating_sub(1) as f32;
            let plate =
                Rect::new((w - wide) / 2.0, h * 0.61 - (TITLE + 4.0) * u, wide, high + 4.0 * u);
            hub::backing(p, &t, plate, 16.0 * u, 1.0);
            title(p, &t, TITLE * u, w / 2.0, h * 0.61, Center, 1.0, name);
            for (at, line) in lines.iter().enumerate() {
                let y = h * 0.61 + (26.0 + 20.0 * at as f32) * u;
                p.text(px, w / 2.0, y, Center, t.title, line);
            }
        }
    }
}

/// The upper half where a card leaves only a strip of it: what the chosen thing does, or the time.
fn covered(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    if !app.has_arrived() {
        // The large piece is still there until the card is.
        stage::build(app, p, u, now);
    }
    p.foreground();
    match app.card() {
        // The menu brings its own words.
        _ if app.is_row() => {}
        // The list has the name of the chosen row.
        Some(card) if matches!(app.panel, Panel::Closed | Panel::Menu(_)) => {
            strip(p, t, None, &card.text);
        }
        Some(card) => strip(p, t, Some(&card.title), &card.text),
        None if app.seated() => strip(p, t, None, waits(app)),
        None => status(app, p, t, u, now),
    }
}

/// Words in the strip above a card.
fn strip(p: &mut Painter, t: &Theme, name: Option<&str>, text: &str) {
    let (w, h) = p.size;
    let (x, room) = (0.05 * h, w - 0.1 * h);
    let end = crate::alone::DOWN * h;
    let head = if name.is_some() { 0.04 * h } else { 0.0 };
    let tall =
        |px: f32, p: &Painter| head + 1.28 * px * p.fonts.wrap(px, text, room, 9).len() as f32;
    // As large as it can be and still be there in full.
    let sizes = [0.032, 0.029, 0.026, 0.0235, 0.021].map(|size| (size * h).round());
    let px = sizes.into_iter().find(|px| tall(*px, p) <= 0.8 * end).unwrap_or(sizes[4]);
    let mut y = (end - tall(px, p)) / 2.0;
    if let Some(name) = name {
        let size = (0.036 * h).round();
        let name = p.fonts.fit(size, name, room);
        title(p, t, size, x, y + 0.031 * h, Left, 1.0, &name);
        y += head;
    }
    for line in p.fonts.wrap(px, text, room, 9) {
        p.text(px, x, y + 0.98 * px, Left, t.title.alpha(0.9), &line);
        y += 1.28 * px;
    }
}

/// What to know about a game that waits in the slot.
fn waits(app: &App) -> &'static str {
    if app.fresh() {
        "Your device restarted, so the game starts from its title screen. Load your save there."
    } else {
        "Android can close a paused game when memory runs low. Save in your emulator to keep your progress."
    }
}

/// The game is still in the slot, half out of sight.
fn paused(app: &App, p: &mut Painter, t: &Theme, u: f32, alpha: f32) {
    let (w, h) = (p.stage.w, p.stage.h);
    let Some(index) = app.session_game() else { return };
    let fresh = app.fresh();
    let x = w / 2.0;
    if !app.is_alone() {
        let name = p.fonts.fit((TITLE * u).round(), &app.names[index], w - 90.0 * u);
        let wide = p.fonts.width((TITLE * u).round(), &name);
        hub::label(p, t, u, (x, wide), (52.0 * u, 126.0 * u), alpha);
        title(p, t, TITLE * u, x, 88.0 * u, Center, alpha, &name);
    }
    let state = if fresh { "Still inserted" } else { "Paused" };
    let word = if app.is_wide() { guide::word_unit(p, u) } else { u };
    let note = waits(app);
    if app.is_alone() {
        let room = (w - 40.0 * word).min(440.0 * word);
        let lines = p.fonts.wrap(13.0 * word, note, room, 4);
        let wide = lines.iter().map(|line| p.fonts.width((13.0 * word).round(), line));
        let (wide, count) = (wide.fold(0.0, f32::max), lines.len() as f32);
        let low = (141.0 + 18.0 * count) * word;
        hub::label(p, t, word, (x, wide), (88.0 * word, low), alpha);
    }
    subtitle(p, t, word, x, 114.0 * word, alpha, state);
    if app.is_alone() {
        // The buttons are right beside it, or below.
        let u = if app.is_wide() { guide::word_unit(p, u) } else { u };
        let px = 13.0 * u;
        for (i, line) in p.fonts.wrap(px, note, (w - 40.0 * u).min(440.0 * u), 4).iter().enumerate()
        {
            let y = (140.0 + 18.0 * i as f32) * u;
            p.text(px, x, y, Center, t.title.alpha(0.86 * alpha), line);
        }
        return;
    }
    let px = 12.0 * u;
    let lines = p.fonts.wrap(px, note, 190.0 * u, 6);
    let tall = 16.5 * u * lines.len() as f32;
    hub::label(p, t, u, (116.0 * u, 172.0 * u), (h - 150.0 * u, h - 131.0 * u + tall), alpha);
    for (i, line) in lines.iter().enumerate() {
        let y = h - 128.0 * u + 16.5 * u * i as f32;
        p.text(px, 21.0 * u, y, Left, t.title.alpha(alpha), line);
    }
    let colors = [t.ink, t.panel, t.title].map(|color| color.alpha(alpha));
    let right = w - 190.0 * u;
    let act = if fresh { "Start" } else { "Resume" };
    let browse = "Browse your folders";
    let long = 23.0 * u + p.fonts.width((12.0 * u).round(), browse);
    let sheet = (right + long / 2.0, long - 16.0 * u);
    hub::label(p, t, u, sheet, (h - 95.0 * u, h - 13.0 * u), alpha);
    hint(p, u, right, h - 78.0 * u, colors, "A", act);
    hint(p, u, right, h - 54.0 * u, colors, "B", browse);
    hint(p, u, right, h - 30.0 * u, colors, "Y", "Eject");
}

fn page_image(app: &mut App, page: usize) -> Option<Arc<Image>> {
    let uri = app.games[app.subject()?].manual.clone()?;
    // The lower screen is smaller, and a running game needs the memory.
    let small = app.panel != Panel::Closed;
    let max = if small { (1240, 1772) } else { (1400, 2000) };
    let key = format!("large:page:{}:{page}:{uri}", max.0);
    app.art.keep_page(Some(&key));
    app.art.get(&key, || (Source::Page(uri, page), None, max))
}

fn manual_page(app: &mut App, p: &mut Painter, page: usize, now: f64) {
    let (w, h) = p.size;
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::hex(0x101114));
    p.foreground();
    let u = unit(p.size, Screen::Upper);
    let Some(image) = page_image(app, page) else {
        p.text(26.0 * u, w / 2.0, h / 2.0, Center, NIGHT_MUTED, "Opening page");
        return;
    };
    // Wide pages fit whole. Tall pages are readable at two thirds of the width, and scroll.
    let aspect = image.height as f32 / image.width as f32;
    let width = if aspect < 0.8 { (h / aspect).min(w) } else { w * 0.66 };
    let height = width * aspect;
    app.page_overflow = (height - h).max(0.0);
    let scroll = app.page_scroll.at(now) * app.page_overflow;
    let top = if height <= h { (h - height) / 2.0 } else { -scroll };
    p.page(&image, Rect::new((w - width) / 2.0, top, width, height));
}

// Lower screen ------------------------------------------------------------------------------------

fn lower(app: &mut App, p: &mut Painter, now: f64) {
    let u = unit(p.size, Screen::Lower);
    let c = layout::lower(app);
    let t = app.theme();
    if app.is_typing() {
        app.follow_key(now);
    }
    // The page about a game has its chosen picture there.
    if !matches!(app.panel, Panel::Manual { .. } | Panel::About) {
        p.drop_page_art();
    }
    gallery::give_back(app, p, now);
    let menu = match app.panel {
        Panel::Menu(menu) => Some(menu),
        _ => None,
    };
    if rooms::is_room(app.panel) {
        if matches!(app.panel, Panel::Studio | Panel::Covers) {
            // The page that opened it stays behind it.
            floor(app, p, &t, now);
            if !app.is_alone() {
                home::page(app, p, &t, c, now);
            }
        } else {
            quiet_floor(app, p, &t, now);
        }
        p.foreground();
        sheets::draw(app, p, &t, now);
        return;
    }
    match app.lower_page() {
        View::Playing if app.panel == Panel::Closed || app.dim(now) >= 1.0 => {
            companion::draw(app, p, now);
        }
        _ if app.panel != Panel::Closed && menu.is_none() => {
            quiet_floor(app, p, &t, now);
            panel(app, p, &t, u, now);
        }
        View::Tab(tab) => match tab {
            Tab::Home | Tab::Collection | Tab::Apps => {
                floor(app, p, &t, now);
                if app.needs_setup() {
                    setup(app, p, &t, u);
                } else {
                    home::page(app, p, &t, c, now);
                }
            }
            Tab::Search => search(app, p, &t, u, c, now),
            Tab::Settings => settings(app, p, &t, c, now),
        },
        View::Inspect => {
            quiet_floor(app, p, &t, now);
            inspect(app, p, &t, u, c);
        }
        View::Manual { page, count } => {
            quiet_floor(app, p, &t, now);
            manual_controls(app, p, &t, u, page, count);
        }
        _ => {
            quiet_floor(app, p, &t, now);
            now_playing(app, p, &t, u, now);
        }
    }
    if let Some(menu) = menu {
        menu_card(app, p, &t, c, menu, now);
    }
    let back = app.rewinding(now).map(|rewind| (rewind.at(now), rewind.quick));
    let goes = match app.view {
        View::Ritual { start } => Some(((now - start) as f32, app.ritual_quick)),
        _ => back,
    };
    if let Some((t, quick)) = goes {
        let shows = app.prefs.ritual != Ritual::Off || app.is_rehearsing();
        if shows && !app.prefs.reduced_motion {
            let t = if quick {
                (t / RITUAL_FULL).clamp(0.0, 1.0)
            } else {
                stage::slot_time(t.clamp(0.0, LONG))
            };
            stage::slot(p, c, t, app.upside_down());
        }
    }
}

/// A short message, on glass that slides in from above. Down there it would lie on whatever was just
/// chosen, and on the keys. Up here there is only a title.
fn toast(app: &App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let Some(text) = app.toast().map(str::to_owned) else { return };
    let shown = app.said.at(now);
    if shown <= 0.0 {
        return;
    }
    let (w, _) = p.size;
    p.above_figures();
    let usual_px = 12.6 * c;
    let mut px = usual_px;
    let (mut lines, cut) = p.fonts.wrap_cut(px, &text, w - 90.0 * c, 3);
    let mut long = lines.iter().map(|line| p.fonts.width(px.round(), line)).fold(0.0, f32::max);
    let mut gap =
        if app.view == View::Tab(Tab::Home) { home::wide_toast_gap(app, c) } else { None };
    if let Some(slot) = gap {
        if lines.len() > 1 || cut || long + 34.0 * c > slot.w {
            // Wide home: smaller letters, then two lines in the dock row, and only then an ellipsis.
            px = 11.0 * c;
            let room = (slot.w - 34.0 * c).max(1.0);
            let whole = text.split_whitespace().collect::<Vec<_>>().join(" ");
            lines = p.fonts.wrap_cut(px, &whole, room, 2).0;
            for line in &mut lines {
                if p.fonts.width(px.round(), line) > room {
                    *line = p.fonts.fit(px.round(), line, room);
                }
            }
            long = lines
                .iter()
                .map(|line| p.fonts.width(px.round(), line))
                .fold(0.0, f32::max)
                .min(room);
        }
        if !home::wide_toast_fits(slot, c, lines.len()) {
            gap = None;
            // The dock row is too low for these lines. Show the message above the dock instead.
            px = usual_px;
            lines = p.fonts.wrap_cut(px, &text, w - 90.0 * c, 3).0;
            long = lines.iter().map(|line| p.fonts.width(px.round(), line)).fold(0.0, f32::max);
        }
    }

    let shortened = app.view == View::Tab(Tab::Home) && gap.is_none() && (lines.len() > 1 || cut);
    if shortened {
        // On home, a long message widens towards the edges, then takes smaller letters, and only
        // then is cut. It stays one line in the gap above the dock.
        let room = (w - 16.0 * c - 34.0 * c).max(0.0);
        let whole = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if p.fonts.width(px, &whole) > room || p.fonts.width(px.round(), &whole) > room {
            px = 11.0 * c;
        }
        let mut line = p.fonts.fit(px, &whole, room);
        if p.fonts.width(px.round(), &line) > room {
            line = p.fonts.fit(px.round(), &line, room);
        }
        long = p.fonts.width(px.round(), &line).min(room);
        lines = vec![line];
    }
    let (width, height) = (long + 34.0 * c, (15.0 + 15.8 * lines.len() as f32) * c);
    // The volume and a new notice come from there, too, and stay on top.
    let above =
        |app: &App| mixer::bar_end(app, w, Screen::Lower, c, now).max(notices::end(app, w, c, now));
    // Up here it lies on the title or the folder header, so it sits low instead, above the
    // buttons or the dock. While playing it stays under the volume and the notices.
    let (_, h) = p.size;
    let (top, rise) = if app.view == View::Playing {
        let top = above(app) + 9.0 * c;
        (top, -(1.0 - shown) * (top + height))
    } else {
        let floor =
            if app.view == View::Inspect { layout::tool(app, 0).y } else { layout::primary(app).y };
        ((floor - height - 8.0 * c).min(h - height - 8.0 * c), (1.0 - shown) * 14.0 * c)
    };
    let usual = Rect::new((w - width) / 2.0, top, width, height);
    let placed = if app.view == View::Tab(Tab::Home) {
        home::toast_place(app, c, usual, shortened, gap)
    } else {
        usual
    };
    let clear = home::stamp_toast_place(app, p, c, placed, now);
    let moved = clear != placed;
    let placed = clear;
    let rise = if moved {
        0.0
    } else if placed == usual {
        rise
    } else if placed.y < top {
        // Come in from the side away from the names below, or stay within the room available.
        -rise
    } else {
        0.0
    };
    let rise = if placed.h < height { 0.0 } else { rise };
    let rect = placed.offset(0.0, rise);
    let round = (rect.h / 2.0).min(17.0 * c);
    let looks = app.message_looks(t);
    p.soft(rect.offset(0.0, 3.0 * c), round, 10.0 * c, messages::shadow(t, &looks, 0.26 * shown));
    let ink = messages::draw(p, t, &looks, c, rect, round, messages::Kind::Toast).ink;
    for (i, line) in lines.iter().enumerate() {
        let y = rect.y + (19.6 + 15.8 * i as f32) * c
            - (height - rect.h) / 2.0
            - (usual_px - px) * 0.34;
        p.text(px, rect.center().0, y, Center, ink, line);
    }
}

/// How much of the folder picker's overlay this screen shows, also while it fades away.
fn picker_overlay_shown(app: &App, screen: Screen, now: f64) -> f32 {
    // After closing, the overlay still fades away although input is free again.
    let fading = !app.picker_open && !app.is_alone();
    if screen == Screen::Lower && (app.picker_locked() || fading) {
        app.picker_fade.at(now).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn picker_overlay(app: &App, p: &mut Painter, t: &Theme, screen: Screen, c: f32, now: f64) {
    let shown = picker_overlay_shown(app, screen, now);
    if shown <= 0.0 {
        return;
    }
    let (w, h) = p.size;
    p.above_figures();
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, VEIL.alpha(MENU_DIM * shown));
    let text = "Picking a folder on the top screen";
    let mut px = 15.5 * c;
    let room = (w - 72.0 * c).max(1.0);
    let wide = p.fonts.width(px.round(), text);
    if wide > room {
        px *= room / wide;
    }
    let width = (p.fonts.width(px.round(), text) + 48.0 * c).min(w - 24.0 * c);
    let height = 84.0 * c;
    let card = Rect::new((w - width) / 2.0, (h - height) / 2.0, width, height);
    p.soft(card.offset(0.0, 4.0 * c), 20.0 * c, 14.0 * c, Color::BLACK.alpha(0.3 * shown));
    p.fill(card.inset(-c), 21.0 * c, t.edge.alpha(shown));
    p.fill(card, 20.0 * c, t.panel.alpha(shown));
    let line = card.inset(16.0 * c);
    p.text_fit(px, line, Center, t.ink.alpha(shown), text);
}

/// The mark and a title at the top of a sheet.
fn sheet_title(p: &mut Painter, t: &Theme, c: f32, x: f32, y: f32, room: f32, text: &str) {
    let mark = Rect::new(x, y - 9.0 * c, 18.0 * c, 18.0 * c);
    p.icon(&data::BRAND, mark, t.ink);
    let line = Rect::new(x + 26.0 * c, y - 14.0 * c, room, 28.0 * c);
    p.text_fit(19.0 * c, line, Left, t.ink, text);
}

/// Where a row of a list is within its cell.
fn row_box(c: f32, cell: Rect) -> Rect {
    Rect::new(cell.x + 3.5 * c, cell.y + 2.2 * c, cell.w - 7.0 * c, cell.h - 4.4 * c)
}

/// The rows of a page, with a frame that glides to the chosen one.
fn rows(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    page: &layout::Page,
    scroll: f32,
    (list, chosen): (&[Row], usize),
    now: f64,
) {
    let at = app.pointer(chosen, now);
    let shown = page.range(list.len(), scroll);
    let near = |index: usize| (1.0 - (index as f32 - at).abs()).clamp(0.0, 1.0);
    // Fine lines between the rows, which make room for the chosen one.
    for index in shown.clone().skip(1) {
        let cell = page.rect(index, scroll);
        let much = 1.0 - near(index).max(near(index - 1));
        let line = Rect::new(cell.x + 44.0 * c, cell.y - 0.4 * c, cell.w - 55.0 * c, 0.8 * c);
        p.fill(line, 0.0, t.edge.alpha(0.5 * much));
    }
    if !list.is_empty() {
        let (from, to) = (page.rect(at as usize, scroll), page.rect(at.ceil() as usize, scroll));
        let cell = Rect { y: mix(from.y, to.y, at.fract()), ..from };
        let rect = row_box(c, cell);
        hub::lit(p, t, c, rect, 12.8 * c, 1.0);
    }
    for index in shown {
        // What belongs to the chosen one comes when half of the row is covered.
        let near = phase(near(index), 0.35, 0.65);
        row(app, p, (t, c), row_box(c, page.rect(index, scroll)), &list[index], near, now);
    }
}

/// A thin mark beside a list that goes on.
fn scroll_mark(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    track: Rect,
    page: &layout::Page,
    count: usize,
    scroll: f32,
) {
    let all = page.rows(count) as f32;
    if all <= page.visible {
        return;
    }
    let high = (track.h * page.visible / all).max(24.0 * c);
    let along = (scroll / (all - page.visible)).clamp(0.0, 1.0);
    p.fill(track, track.w / 2.0, t.ink.alpha(0.1));
    let mark = Rect { y: track.y + (track.h - high) * along, h: high, ..track };
    p.fill(mark, track.w / 2.0, t.ink.alpha(0.45));
}

#[allow(clippy::too_many_arguments)]
fn row(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    rect: Rect,
    own: &Row,
    near: f32,
    now: f64,
) {
    let (label, value) = app.row_text(own);
    let (ink, soft) = (t.ink, t.quiet(near));
    let (icon, color, _) = app.tells(own);
    let side = 27.0 * c;
    let tile = Rect::new(rect.x + 8.0 * c, rect.center().1 - side / 2.0, side, side);
    guide::chip(p, tile, color, icon);
    let left = tile.x + side + 10.0 * c;
    let mut right = rect.x + rect.w - 11.0 * c;
    if let Some(on) = app.switched(own) {
        let knob = app.knob(own, on, now);
        let track = Rect::new(right - 36.0 * c, rect.center().1 - 10.5 * c, 36.0 * c, 21.0 * c);
        toggle(p, t, c, track, knob, near);
        let line = Rect::new(left, rect.y, track.x - 10.0 * c - left, rect.h);
        return p.text_fit(13.0 * c, line, Left, ink, &label);
    }
    let (changes, opens) = (is_choice(own), opens(own));
    let small = 11.0 * c;
    let arrow = |x: f32| Rect::new(x, rect.center().1 - small / 2.0, small, small);
    if opens {
        let badge = Rect::new(right - 20.0 * c, rect.center().1 - 10.0 * c, 20.0 * c, 20.0 * c);
        p.fill(badge.scaled(near.max(0.01)), 10.0 * c * near, t.ink.alpha(near));
        p.text_fit(11.6 * c, badge, Center, t.panel.alpha(near), "A");
        p.icon(&data::LINE_NEXT, arrow(right - small), t.muted.alpha(0.7 * (1.0 - near)));
        right -= mix(17.0, 27.0, near) * c;
    }
    if changes {
        // Left and right change it, so it stands between two arrows.
        p.icon(&data::LINE_NEXT, arrow(right - small), t.ink.alpha(near));
        right -= 16.0 * c * near;
    }
    let before = 16.0 * c * near * f32::from(u8::from(changes));
    let long = p.fonts.width((13.0 * c).round(), &label).min((right - left) * 0.68);
    p.text_fit(13.0 * c, Rect::new(left, rect.y, long + 2.0, rect.h), Left, ink, &label);
    let start = left + long + 12.0 * c + before;
    let rest = Rect::new(start, rect.y, right - start, rect.h);
    p.text_fit(11.6 * c, rest, Right, soft, &value);
    if changes {
        let wide = p.fonts.width((11.6 * c).round(), &value).min(rest.w);
        p.icon(&data::LINE_PREV, arrow(right - wide - before), t.ink.alpha(near));
    }
}

/// A switch, with its knob anywhere between off, 0, and on, 1. `near` is how much of the row is chosen.
fn toggle(p: &mut Painter, t: &Theme, c: f32, track: Rect, knob: f32, near: f32) {
    let round = track.h / 2.0;
    let off = t.edge.mix(t.muted, 0.35);
    let on = Color::hex(0x35b869);
    p.fill(track.inset(-1.4 * c), round + 1.4 * c, t.panel.alpha(near));
    let color = off.mix(on, knob);
    p.gradient(track, round, color.mix(Color::BLACK, 0.12), color.mix(Color::WHITE, 0.1));
    let size = track.h - 4.0 * c;
    let x = mix(track.x + 2.0 * c, track.x + track.w - 2.0 * c - size, knob);
    let disc = Rect::new(x, track.y + 2.0 * c, size, size);
    p.soft(disc.offset(0.0, 1.0 * c), size / 2.0, 2.5 * c, Color::BLACK.alpha(0.3));
    p.gradient(disc, size / 2.0, Color::WHITE, Color::WHITE.mix(SHADOW, 0.1));
}

/// Whether A does more with a row than left and right do.
fn opens(row: &Row) -> bool {
    match row {
        Row::Fact(..) => false,
        Row::Mixer | Row::Player(_) => true,
        _ => !is_choice(row),
    }
}

fn settings(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let (w, h) = p.size;
    quiet_floor(app, p, t, now);
    p.foreground();
    let page = layout::settings(app);
    let scroll = app.page_scroll.at(now);
    let list = app.rows();
    // A row that is partly under the tabs doesn't show as a sliver.
    let top = if scroll > 0.0 && !list.is_empty() {
        let first = (scroll - 0.001).ceil().max(0.0) as usize;
        page.rect(first, scroll).y.max(page.area.y - 4.0 * c)
    } else {
        page.area.y - 4.0 * c
    };
    let before = p.clip(Rect::new(0.0, top, w, (h - top).max(0.0)));
    if !list.is_empty() && !app.is_alone() {
        // All of them lie on one sheet, which goes along.
        let (first, last) = (page.rect(0, scroll), page.rect(list.len() - 1, scroll));
        let sheet = Rect { h: last.y + last.h - first.y, ..first }.inset(-1.6 * c);
        p.soft(sheet.offset(0.0, 2.0 * c), 17.0 * c, 8.0 * c, Color::BLACK.alpha(0.14));
        p.fill(sheet, 17.0 * c, t.panel.mix(t.row, 0.5));
    }
    rows(app, p, t, c, &page, scroll, (&list, app.row_selected), now);
    p.unclip(before);
    let track = Rect::new(w - 6.4 * c, page.area.y + 8.0 * c, 3.0 * c, page.area.h - 18.0 * c);
    scroll_mark(p, t, c, track, &page, list.len(), scroll);
    sheet_title(p, t, c, 11.0 * c, 23.0 * c, 180.0 * c, "Settings");
    let next = head_key(p, t, c, w - 9.0 * c, "B", "Back");
    head_key(p, t, c, next, "R", "Groups");
    let bar = Rect::new(11.0 * c, 44.5 * c, w - 22.0 * c, 51.0 * c);
    hub::groove(p, t, c, bar, 16.0 * c);
    // The mark glides to the open group.
    let open = app.settings_tab as f32;
    if app.group_mark.target().to_bits() != open.to_bits() {
        let time = app.seconds(0.4);
        app.group_mark.go(now, open, time);
    }
    let mark = app.group_mark.at(now);
    let first = layout::group(app, 0);
    let under = first.offset(first.w * mark, 0.0);
    hub::glass(p, c, under, 13.0 * c, t.accent, 0.0);
    for (index, (name, icon)) in SETTINGS.iter().enumerate() {
        let tab = layout::group(app, index);
        let side = 19.0 * c;
        let picture = Rect::new(tab.center().0 - side / 2.0, tab.y + 6.0 * c, side, side);
        let line = Rect::new(tab.x + 2.0 * c, tab.y + 27.0 * c, tab.w - 4.0 * c, 14.0 * c);
        // The mark turns what it covers, wherever it is.
        p.icon(icon, picture, t.ink);
        p.text_fit(10.8 * c, line, Center, t.ink, name);
        let before = p.clip(under);
        p.icon(icon, picture, t.on_accent);
        p.text_fit(10.8 * c, line, Center, t.on_accent, name);
        p.unclip(before);
    }
}

/// A card with a short list, over the page that opened it.
fn menu_card(app: &mut App, p: &mut Painter, t: &Theme, c: f32, menu: Menu, now: f64) {
    let (w, h) = p.size;
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, VEIL.alpha(MENU_DIM));
    let card = layout::card(app, menu);
    p.soft(card.offset(0.0, 4.0 * c), 20.0 * c, 14.0 * c, Color::BLACK.alpha(0.3));
    p.fill(card.inset(-c), 21.0 * c, t.edge);
    p.fill(card, 20.0 * c, t.panel);
    let covers = app.issue_covers();
    if !covers {
        let (name, text) = app.menu_title(menu);
        sheet_title(p, t, c, card.x + 13.0 * c, card.y + 23.0 * c, card.w - 60.0 * c, &name);
        let line = Rect::new(card.x + 13.0 * c, card.y + 42.0 * c, card.w - 26.0 * c, 20.0 * c);
        p.quiet_fit(12.4 * c, line, Left, t.muted, &text);
    }
    let page = layout::menu(app, menu);
    let scroll = app.menu_scroll(now);
    let list = app.menu_rows(menu);
    // The rows can be cut by the card, but never its round corners.
    let top = page.area.y - 5.0 * c;
    let inside = Rect::new(card.x, top, card.w, card.y + card.h - 6.0 * c - top);
    let before = p.clip(if covers { card } else { inside });
    rows(app, p, t, c, &page, scroll, (&list, app.panel_row), now);
    p.unclip(before);
    let track = Rect::new(
        card.x + card.w - 7.4 * c,
        page.area.y + 6.0 * c,
        3.0 * c,
        page.area.h - 12.0 * c,
    );
    if !covers {
        scroll_mark(p, t, c, track, &page, list.len(), scroll);
    } else {
        let size = crate::issue::draw(app, p, t, c, Some(layout::report(app)));
        app.drew_issue(Screen::Lower, size.is_some());
    }
    if let (true, Some((stage, _)), Some(card)) = (app.is_row(), app.stand(), app.card()) {
        // On one screen the veil lies over the upper half too, so the words go on top of it.
        let u = layout::upper(app);
        let night = Theme { title: Color::WHITE, title_shadow: Color::BLACK.alpha(0.0), ..*t };
        if app.is_square() {
            return strip(p, &night, None, &card.text);
        }
        let before = std::mem::replace(&mut p.stage, stage);
        guide::draw(app, p, &night, u, &card, now);
        p.stage = before;
    }
}

fn search(app: &mut App, p: &mut Painter, t: &Theme, u: f32, c: f32, now: f64) {
    let (w, h) = p.size;
    quiet_floor(app, p, t, now);
    p.foreground();
    typing::finds(app, p, t, u, now);
    let app = &*app;
    sheet_title(p, t, c, 13.0 * c, 23.0 * c, 220.0 * c, "Search");
    let count = match app.shown_count() {
        _ if app.query.is_empty() => format!("{} games", app.games().len()),
        0 => "Nothing found".to_owned(),
        1 => "1 game".to_owned(),
        count => format!("{count} games"),
    };
    let line = Rect::new(118.0 * c, 13.0 * c, w - 260.0 * c, 22.0 * c);
    p.quiet_fit(13.0 * c, line, Left, t.muted, &count);
    head_key(p, t, c, w - 9.0 * c, "B", "Back");
    let field = Rect::new(20.0 * u, 70.0 * u, w - 40.0 * u, 58.0 * u);
    text_field(app, p, t, u, field, &app.query, "Part of a title, or a system");
    typing::draw(app, p, t, u, "Show", true, now);
    let keys = [("X", "Delete"), ("Y", "Space"), ("L2", "Signs"), ("R2", "Shift")];
    for (at, (key, label)) in keys.into_iter().enumerate() {
        let x = 30.0 * u + at as f32 * (w - 40.0 * u) / 4.0;
        hint(p, c, x, h - 24.0 * u, [t.muted, t.panel, t.muted], key, label);
    }
}

/// The unit of [`hub`] for pages that count 620 units across. Those of R370 have 418.
fn base(u: f32) -> f32 {
    u * 620.0 / 418.0
}

#[allow(clippy::too_many_arguments)]
/// A button on a sheet. The main one has the accent color.
fn button(
    p: &mut Painter,
    t: &Theme,
    u: f32,
    rect: Rect,
    icon: Option<&Skin>,
    label: &str,
    focused: bool,
    primary: bool,
) {
    let round = 17.0 * u;
    let (fill, ink) = if primary { (t.accent, t.on_accent) } else { (hub::quiet_glass(t), t.ink) };
    if focused {
        hub::light(p, t, base(u), rect, round, 1.0);
    }
    hub::glass(p, u, rect, round, fill, 0.0);
    let (px, inside) = (18.0 * u, rect.inset(10.0 * u));
    let Some(icon) = icon else { return p.text_fit(px, inside, Center, ink, label) };
    let side = 24.0 * u;
    if rect.w < p.size.0 * 0.2 && rect.h > 60.0 * u {
        // One of many in a row, with its name below.
        let mark = Rect::new(rect.center().0 - side / 2.0, rect.y + 13.0 * u, side, side);
        p.icon(icon, mark, ink);
        let line = Rect::new(rect.x + 5.0 * u, rect.y + 42.0 * u, rect.w - 10.0 * u, 24.0 * u);
        return p.text_fit(16.0 * u, line, Center, ink, label);
    }
    let room = inside.w - side - 8.0 * u;
    let long = p.fonts.width(px.round(), label).min(room);
    let left = inside.x + (room - long) / 2.0;
    p.icon(icon, Rect::new(left, rect.center().1 - side / 2.0, side, side), ink);
    let line = Rect::new(left + side + 8.0 * u, inside.y, long + 2.0, inside.h);
    p.text_fit(px, line, Left, ink, label);
}

fn setup(app: &App, p: &mut Painter, t: &Theme, u: f32) {
    let (w, h) = p.size;
    let sheet = Rect::new(34.0 * u, h * 0.07, w - 68.0 * u, h * 0.82);
    p.foreground();
    p.fill(sheet.inset(-1.6 * u), 33.0 * u, t.edge);
    p.fill(sheet, 32.0 * u, t.panel);
    if app.library == LibraryState::Scanning {
        p.text(28.0 * u, w / 2.0, h * 0.44, Center, t.ink, "Looking for games");
        return;
    }
    p.text(32.0 * u, w / 2.0, h * 0.2, Center, t.ink, "Set up your collection");
    let text = "Cartigan reads your folders and never changes them. Add the ES-DE folder too if you want your covers, titles and manuals.";
    for (i, line) in p.fonts.wrap(18.0 * u, text, w - 140.0 * u, 5).iter().enumerate() {
        p.quiet(18.0 * u, w / 2.0, h * 0.2 + (32.0 + 25.0 * i as f32) * u, Center, t.muted, line);
    }
    let choices = [
        ("Choose ROMs folder", &data::LINE_FOLDER),
        ("Choose ES-DE folder", &data::LINE_FOLDER),
        ("Skip for now", &data::LINE_HOUSE),
    ];
    for (index, (label, icon)) in choices.iter().enumerate() {
        let focused = app.setup_selected == index;
        button(p, t, u, layout::setup(app, index), Some(*icon), label, focused, index == 0);
    }
}

/// A page over the lower screen, with its buttons below it.
fn panel(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let area = layout::panel_area(app);
    let name = app.subject().map(|index| app.names[index].clone());
    if name.is_none() && app.panel != Panel::Name {
        return;
    }
    let name = name.unwrap_or_default();
    let left = 24.0 * u;
    let title = |p: &mut Painter, text: &str| {
        let text = p.fonts.fit(27.0 * u, text, area.w - 2.0 * left - 38.0 * u);
        p.icon(&data::BRAND, Rect::new(left, 19.0 * u, 27.0 * u, 27.0 * u), t.ink);
        p.text(27.0 * u, left + 38.0 * u, 42.0 * u, Left, t.ink, &text);
    };
    match app.panel {
        Panel::Manual { page, count } => {
            p.fill(area, 0.0, Color::hex(0x101114));
            if let Some(image) = page_image(app, page) {
                let aspect = image.height as f32 / image.width as f32;
                let width = if aspect < 0.8 { (area.h / aspect).min(area.w) } else { area.w };
                let height = width * aspect;
                app.page_overflow = (height - area.h).max(0.0);
                let scroll = app.page_scroll.at(now) * app.page_overflow;
                let top = if height <= area.h { (area.h - height) / 2.0 } else { -scroll };
                p.page(&image, Rect::new((area.w - width) / 2.0, top, width, height));
            } else {
                let (x, y) = area.center();
                p.text(20.0 * u, x, y, Center, NIGHT_MUTED, "Opening page");
            }
            let place = format!("{} of {count}", page + 1);
            let width = p.fonts.width((17.0 * u).round(), &place) + 24.0 * u;
            let tag = Rect::new(area.w - width - 12.0 * u, 12.0 * u, width, 32.0 * u);
            p.fill(tag, 16.0 * u, Color::BLACK.alpha(0.75));
            p.text_fit(17.0 * u, tag, Center, NIGHT_INK, &place);
        }
        Panel::Notes { writing } => {
            title(p, &name);
            let top = 58.0 * u;
            let bottom =
                if writing { layout::key(app, 0, 0).y - 8.0 * u } else { area.h - 8.0 * u };
            let paper = Rect::new(16.0 * u, top, area.w - 32.0 * u, bottom - top);
            p.fill(paper, 10.0 * u, t.row);
            let (px, step) = (19.0 * u, 26.0 * u);
            let inside = paper.inset(14.0 * u);
            let mut lines = Vec::new();
            for line in app.note().split('\n') {
                let before = lines.len();
                lines.extend(p.fonts.wrap(px, line, inside.w, 500));
                if lines.len() == before {
                    lines.push(String::new());
                }
            }
            let fits = (inside.h / step).max(1.0).floor();
            // Where the cursor is: the last line of what is before it, with the word it is in.
            let ahead = app.before_cursor();
            let rest = &app.note()[ahead.len()..];
            let rest = &rest[..rest.find(char::is_whitespace).unwrap_or(rest.len())];
            let mut at = 0;
            let mut end = String::new();
            for line in format!("{ahead}{rest}").split('\n') {
                let broken = p.fonts.wrap(px, line, inside.w, 500);
                at += broken.len().max(1);
                end = broken.into_iter().last().unwrap_or_default();
            }
            let extra = (lines.len() as f32 - fits).max(0.0);
            // While writing, the cursor stays in view.
            let scroll = if writing {
                (at as f32 - fits).clamp(0.0, extra)
            } else {
                app.page_scroll.at(now) * extra
            };
            let before = p.clip(inside.inset(-4.0 * u));
            for (index, line) in lines.iter().enumerate() {
                let y = inside.y + 19.0 * u + (index as f32 - scroll) * step;
                if y > paper.y - step && y < paper.y + paper.h + step {
                    p.text(px, inside.x, y, Left, t.ink, line);
                }
            }
            if writing {
                let ahead = app.before_cursor();
                // Spaces at the end count for the cursor although they print nothing.
                let spaces = ahead.len() - ahead.trim_end_matches(' ').len();
                let gap = p.fonts.advance(px, ' ') * spaces as f32;
                let shown = end.strip_suffix(rest).unwrap_or(&end).trim_end_matches(' ');
                let x = p.fonts.width(px.round(), shown) + gap;
                let y = inside.y + (at as f32 - 1.0 - scroll) * step;
                let caret = Rect::new(inside.x + x.min(inside.w) + 1.0 * u, y, 2.4 * u, 24.0 * u);
                p.fill(caret, 0.0, t.accent);
            }
            app.page_overflow = extra * step;
            p.unclip(before);
            if writing {
                typing::draw(app, p, t, u, "Line", false, now);
            }
        }
        Panel::Shelves => {
            title(p, &format!("Shelves for {name}"));
            let page = layout::shelves(app);
            let scroll = app.page_scroll.at(now);
            let before = p.clip(page.area.inset(-6.0 * u));
            for index in page.range(app.shelf_rows(), scroll) {
                let rect = page.rect(index, scroll).inset(3.0 * u);
                if index == app.panel_row {
                    hub::lit(p, t, base(u), rect, 12.0 * u, 1.0);
                } else {
                    p.fill(rect, 12.0 * u, t.row);
                }
                let inside = rect.inset(14.0 * u);
                let stage = Progress::ALL.get(index).copied();
                let shelf = index.checked_sub(Progress::ALL.len());
                let shelf = shelf.and_then(|index| app.prefs.shelves.iter().nth(index));
                let label = match (stage, shelf) {
                    (Some(stage), _) => stage.label(),
                    (_, Some((label, _))) => label,
                    _ => "New shelf",
                };
                let on = |stage| app.prefs.progress.values().filter(|own| **own == stage).count();
                let count = stage.map_or(shelf.map_or(0, |(_, games)| games.len()), on);
                let own =
                    if stage.is_some() { app.progress() == stage } else { app.on_shelf(label) };
                let name = Rect::new(inside.x, inside.y, inside.w * 0.65, inside.h);
                p.text_fit(18.0 * u, name, Left, t.ink, label);
                let rest = Rect::new(name.x + name.w, inside.y, inside.w - name.w, inside.h);
                let (value, color) = match (stage.is_some() || shelf.is_some(), own, count) {
                    (false, ..) => ("Name it".to_owned(), t.muted),
                    (_, true, _) => ("On this shelf".to_owned(), t.accent.mix(t.ink, 0.35)),
                    (_, _, 1) => ("1 game".to_owned(), t.muted),
                    (_, _, count) => (format!("{count} games"), t.muted),
                };
                p.text_fit(18.0 * u, rest, Right, color, &value);
            }
            p.unclip(before);
        }
        Panel::Name => {
            let (heading, hint, done) = match app.naming {
                Naming::Shelf => ("Name the new shelf", "For example Couch games", "Save"),
                Naming::Folder => ("Rename the folder", "Leave empty for the usual name", "Save"),
                Naming::Nickname => ("Nickname", "Player", "Save"),
                Naming::Visitor => ("Guest nickname", "Guest", "Done"),
                Naming::Color => ("Custom color", "Such as 359ACC", "Save"),
                Naming::User => ("RetroAchievements name", "Your username there", "Next"),
                Naming::GridKey => {
                    ("SteamGridDB key", "From steamgriddb.com, Preferences, API", "Save")
                }
                Naming::IgdbId => {
                    ("IGDB client ID", "From dev.twitch.tv, your application", "Next")
                }
                Naming::IgdbSecret => {
                    ("IGDB client secret", "From the same page, New Secret", "Save")
                }
                Naming::Address => ("Search the web", "Words, or an address", "Go"),
                Naming::Field if app.is_secret() => ("Password", "For the website above", "Done"),
                Naming::Field => ("Type into the page", "", "Done"),
                Naming::Issue => ("What happened?", "For example what you pressed", "Done"),
                Naming::Key => ("Web API key", "From your settings on the website", "Sign in"),
            };
            title(p, heading);
            let field = Rect::new(20.0 * u, 70.0 * u, area.w - 40.0 * u, 60.0 * u);
            text_field(app, p, t, u, field, &app.draft, hint);
            let note = match app.naming {
                Naming::User => "Only retroachievements.org is asked, and only for this account.",
                Naming::GridKey | Naming::IgdbId => {
                    "It stays on this device. Leave it empty to remove it."
                }
                Naming::Field => "Goes to the website above, and nowhere else.",
                Naming::Issue => "Everyone can read a report. Leave out names and passwords.",
                Naming::Key | Naming::IgdbSecret => {
                    "It stays on this device and is never part of a backup."
                }
                _ => "",
            };
            let line = Rect::new(24.0 * u, 134.0 * u, area.w - 48.0 * u, 22.0 * u);
            p.quiet_fit(16.0 * u, line, Left, t.muted, note);
            typing::draw(app, p, t, u, done, true, now);
        }
        _ => {}
    }
    for (index, label) in app.bar().iter().enumerate() {
        let rect = layout::bar(app, index).inset(8.0 * u);
        button(p, t, u, rect.offset(0.0, -2.0 * u), None, label, false, false);
    }
}

/// A line of text with the cursor in it.
fn text_field(app: &App, p: &mut Painter, t: &Theme, u: f32, field: Rect, text: &str, hint: &str) {
    typing::card(p, t, u, field);
    let inside = field.inset(16.0 * u);
    let px = 22.0 * u;
    // The start of a long text goes out of sight, so the cursor never does.
    let dots = |part: &str| "\u{2022}".repeat(part.chars().count());
    let (start, rest) = text.split_at(app.before_cursor().len());
    let hidden = (dots(start), dots(rest));
    let (mut before, after) =
        if app.is_secret() { (&*hidden.0, &*hidden.1) } else { (start, rest) };
    while p.fonts.width(px.round(), before) > inside.w - 4.0 * u {
        before = &before[before.chars().next().map_or(before.len(), char::len_utf8)..];
    }
    let spaces = before.len() - before.trim_end_matches(' ').len();
    let caret = p.fonts.width(px.round(), before.trim_end_matches(' '))
        + p.fonts.advance(px, ' ') * spaces as f32;
    p.fill(Rect::new(inside.x + caret + 1.0 * u, inside.y, 2.4 * u, inside.h), 0.0, t.accent);
    if text.is_empty() {
        return p.quiet_fit(px, inside.offset(8.0 * u, 0.0), Left, t.muted, hint);
    }
    p.text_fit(px, inside, Left, t.ink, &format!("{before}{after}"));
}

fn inspect(app: &App, p: &mut Painter, t: &Theme, u: f32, c: f32) {
    let (w, _) = p.size;
    let Some(index) = app.shown.get(app.selected).copied() else { return };
    sheet_title(p, t, c, 13.0 * c, 23.0 * c, w - 115.0 * c, app.game_name());
    head_key(p, t, c, w - 9.0 * c, "B", "Back");
    let mut y = 82.0 * u;
    let facts = about::facts(app, index);
    if !facts.is_empty() {
        let line = Rect::new(24.0 * u, y - 14.0 * u, w - 48.0 * u, 30.0 * u);
        about::chips(p, c, line, t.ink, &facts);
        y += 34.0 * u;
    }
    let tools = app.tools();
    let bottom = layout::tool(app, 0).y;
    let lines = ((bottom - y - 6.0 * u) / (24.0 * u)).max(1.0) as usize;
    let usual = if app.is_alone() {
        "Drag the large game to turn it around."
    } else {
        "Drag on either screen to turn the game around."
    };
    let text = app.about_of(index).unwrap_or(usual);
    let (shown, cut) = p.fonts.wrap_cut(17.0 * u, text, w - 48.0 * u, lines);
    for line in &shown {
        p.text(17.0 * u, 24.0 * u, y + 6.0 * u, Left, t.ink, line);
        y += 24.0 * u;
    }
    if cut && y + 16.0 * u <= bottom {
        p.quiet(12.5 * u, 24.0 * u, y + 4.0 * u, Left, t.muted, "More in Story and pictures");
    }
    for (index, tool) in tools.iter().enumerate() {
        button(
            p,
            t,
            u,
            layout::tool(app, index),
            Some(match tool {
                Tool::Play => &data::LINE_PLAY,
                Tool::Flip => &data::LINE_FLIP,
                Tool::Finish => &data::LINE_PALETTE,
                Tool::Favorite => &data::LINE_FAVORITE,
                Tool::Pin => &data::LINE_HOUSE,
                Tool::Shelves => &data::LINE_FOLDER,
                Tool::Disc => &data::LINE_RECORD,
                Tool::Notes => &data::LINE_NOTE,
                Tool::Cover => &data::LINE_IMAGE,
                Tool::Runs => &data::LINE_STICK,
                Tool::Manual => &data::LINE_MEDIA,
                Tool::About => &data::LINE_ALL,
                Tool::Speed => &data::LINE_BOLT,
            }),
            &app.tool_label(*tool),
            index == app.tool_selected,
            *tool == Tool::Play,
        );
    }
}

fn manual_controls(app: &App, p: &mut Painter, t: &Theme, u: f32, page: usize, count: usize) {
    let (w, h) = p.size;
    let title = p.fonts.fit(30.0 * u, app.game_name(), w - 48.0 * u);
    p.text(30.0 * u, w / 2.0, h * 0.34, Center, t.ink, &title);
    let place = format!("Page {} of {count}", page + 1);
    p.quiet(21.0 * u, w / 2.0, h * 0.34 + 42.0 * u, Center, t.muted, &place);
    p.quiet(17.0 * u, w / 2.0, h * 0.34 + 78.0 * u, Center, t.muted, "Up and Down scroll the page");
    for (index, label) in ["Previous", "Close", "Next"].iter().enumerate() {
        button(p, t, u, layout::manual_tool(app, index), None, label, false, index == 2);
    }
}

/// What stands on a button of the Thor.
fn letter(button: Button) -> Option<&'static str> {
    match button {
        Button::A => Some("A"),
        Button::B => Some("B"),
        Button::X => Some("X"),
        Button::Y => Some("Y"),
        _ => None,
    }
}

fn now_playing(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let (w, _) = p.size;
    let (ink, muted) = (t.ink, t.muted);
    let accent = t.accent.mix(t.ink, 0.2);
    let seconds = app.session_seconds(now) as u64;
    let Some(index) = app.session_game() else { return };
    // The game itself stands on a shelf, and turns a little while it waits.
    let stand = 316.0 * u;
    // On the only screen it is large beside this already, if there is room for that.
    let solo = app.is_wide() && !app.is_slim();
    let tall = 15.0 * u;
    if !solo {
        shelf::plank(p, (t, u), 0.0, (stand, tall), None);
    }
    let art = Rect::new(20.0 * u, 34.0 * u, 230.0 * u, stand - 34.0 * u);
    let middle = art.center().0;
    let calm = app.prefs.reduced_motion || app.prefs.motion == Motion::Still;
    let turn = if calm { 0.0 } else { swing(now, 6.4) - 0.5 };
    let turn = [-3.0, -14.0 + 26.0 * turn, 0.0];
    let size = 0.86 * art.h;
    let place = (middle, stand + 1.0 * u - stage::height(app, index, size) / 2.0);
    if !solo {
        stage::game(app, p, index, place, size, turn, 1.0, stage::Detail::Small);
    }
    p.foreground();
    let x = if solo { 28.0 * u } else { art.x + art.w + 26.0 * u };
    let room = w - x - 24.0 * u;
    let mut y = 66.0 * u;
    for line in p.fonts.wrap(31.0 * u, &app.names[index], room, 3) {
        p.text(31.0 * u, x, y, Left, ink, &line);
        y += 36.0 * u;
    }
    p.quiet(18.0 * u, x, y - 4.0 * u, Left, muted, &app.games[index].system);
    let clock = if seconds >= 3600 {
        format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    };
    p.text(60.0 * u, x, 252.0 * u, Left, accent, &clock);
    let total = app.prefs.play_seconds.get(&app.games[index].id).copied().unwrap_or(0)
        + app.prefs.session.as_ref().map_or(0, |s| seconds - s.played as u64);
    let total = duration(total)
        .map_or("This session".to_owned(), |time| format!("This session, {time} in all"));
    let line = Rect::new(x, 262.0 * u, room, 28.0 * u);
    p.quiet_fit(18.0 * u, line, Left, muted, &total);
    p.text(22.0 * u, w - 24.0 * u, 366.0 * u, Right, muted, &app.status.clock);
    let state = if app.fresh() { "Starts from the beginning" } else { "Paused" };
    let wide = p.fonts.width((19.0 * u).round(), state) + 30.0 * u;
    let chip = Rect::new(24.0 * u, 344.0 * u, wide, 32.0 * u);
    p.fill(chip, chip.h / 2.0, t.accent);
    p.text_fit(19.0 * u, chip, Center, t.on_accent, state);
    let main = PlayTool::Resume;
    for (index, tool) in app.play_tools().iter().enumerate() {
        let (icon, label) = match tool {
            PlayTool::Resume if app.fresh() => (&data::LINE_PLAY, "Start"),
            PlayTool::Resume => (&data::LINE_PLAY, "Resume"),
            PlayTool::Manual => (&data::LINE_MEDIA, "Manual"),
            PlayTool::Notes => (&data::LINE_NOTE, "Notes"),
            PlayTool::Browse => (&data::LINE_FOLDER, "Browse"),
            PlayTool::Swap => (&data::LINE_RECENT, "Swap"),
            _ => (&data::LINE_EJECT, "Eject"),
        };
        button(
            p,
            t,
            u,
            layout::play_tool(app, index),
            Some(icon),
            label,
            app.play_selected == index,
            *tool == main,
        );
        let key = tool.key();
        if let Some(letter) = key.and_then(letter) {
            // The button that does it, on the corner.
            let spot = layout::play_tool(app, index);
            let side = 24.0 * u;
            let badge = Rect::new(spot.x + 6.0 * u, spot.y - 7.0 * u, side, side);
            p.fill(badge.inset(-2.0 * u), side / 2.0 + 2.0 * u, t.panel);
            p.fill(badge, side / 2.0, t.ink);
            p.text_fit(14.0 * u, badge, Center, t.panel, letter);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Filter;

    #[test]
    fn the_upper_screen_names_the_chosen_kind_of_apps() {
        let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
        let entry = |package: &str, category: i32| crate::app::AppEntry {
            package: package.into(),
            label: package.into(),
            category,
            ..Default::default()
        };
        app.set_apps(
            vec![entry("a.one", 0), entry("b.two", 0), entry("c.three", -1), entry("d.four", 4)],
            0.0,
        );
        let index = app.filters.iter().position(|f| *f == Filter::Android).unwrap();
        app.filter = index;
        app.inside = true;
        app.view = View::Tab(Tab::Apps);
        // Every app: the folder keeps its own name and count.
        assert_eq!(named(&app, Piece::Folder(index)), Some(("Android".into(), "4 apps".into())));
        app.app_kind = Some(crate::kinds::Kind::Games);
        assert_eq!(named(&app, Piece::Folder(index)), Some(("Games".into(), "2 apps".into())));
        app.app_kind = Some(crate::kinds::Kind::Social);
        assert_eq!(named(&app, Piece::Folder(index)), Some(("Social".into(), "1 app".into())));
        // Back on the folders, the Android folder is the Android folder again.
        app.inside = false;
        app.view = View::Tab(Tab::Home);
        assert_eq!(named(&app, Piece::Folder(index)), Some(("Android".into(), "4 apps".into())));
    }

    fn over(back: Color, front: [f32; 4]) -> Color {
        let a = front[3];
        Color([
            back.0[0] * (1.0 - a) + front[0] * a,
            back.0[1] * (1.0 - a) + front[1] * a,
            back.0[2] * (1.0 - a) + front[2] * a,
            1.0,
        ])
    }

    #[test]
    fn every_theme_has_a_readable_title_and_subline_on_the_upper_screen() {
        use crate::outfit::Outfit;
        use crate::paint::{KIND_FILL, KIND_GLYPH};

        let mut cases = Vec::new();
        for name in ThemeName::ALL {
            for hue in 0..=crate::theme::FOLDERS.len() {
                cases.push((Outfit::Classic, name, hue));
            }
        }
        for outfit in Outfit::ALL {
            if outfit != Outfit::Classic {
                cases.push((outfit, ThemeName::Dark, 0));
            }
        }
        let mut failures = Vec::new();
        for (outfit, name, hue) in cases {
            let prefs = crate::prefs::Prefs {
                theme: name,
                outfit,
                hue,
                wallpaper: outfit.wallpaper().unwrap_or(Wallpaper::Waves),
                reduced_motion: true,
                waves: false,
                ..Default::default()
            };
            let mut app = App::new(prefs, crate::text::Fonts::new(None));
            app.resize(Screen::Upper, 1920.0, 1080.0);
            let game = cartigan_core::game::Game {
                id: "a".into(),
                title: "HIM".into(),
                system: "GB".into(),
                uri: "uri".into(),
                ..Default::default()
            };
            app.set_games(vec![game], 0.0);
            let mut p = Painter::new(crate::text::Fonts::new(None));
            for now in [1.0, 2.0, 3.0] {
                app.tick(now);
                app.piece = Piece::Game(0);
                app.draw(Screen::Upper, &mut p, now);
            }
            let t = app.theme();
            let u = layout::upper(&app);
            let (_, top) = stage::corner(&p, u);
            let split = (top + 353.0) * u;
            let plate = p.sprites.iter().enumerate().find(|(_, s)| {
                s.shape[3] == KIND_FILL
                    && (s.rect[0] - 960.0).abs() < 1.0
                    && s.rect[1] > 850.0
                    && s.top[..3] == t.panel.0[..3]
                    && s.rect[3] > 40.0
            });
            let Some((plate_at, plate)) = plate else {
                panic!("{outfit:?} {name:?} hue {hue}: no plate behind the upper caption");
            };
            for (label, is_title, least) in [("title", true, 7.0), ("subline", false, 4.5)] {
                let glyphs: Vec<_> = p
                    .sprites
                    .iter()
                    .enumerate()
                    .skip(plate_at + 1)
                    .filter(|(_, s)| {
                        s.shape[3] == KIND_GLYPH
                            && (s.rect[0] - plate.rect[0]).abs() <= plate.rect[2]
                            && (s.rect[1] - plate.rect[1]).abs() <= plate.rect[3]
                            && (s.rect[1] < split) == is_title
                    })
                    .collect();
                assert!(
                    !glyphs.is_empty(),
                    "{outfit:?} {name:?} hue {hue}: no {label} on the upper screen"
                );
                // The letters are drawn after their shadow.
                let (_, front) = glyphs[glyphs.len() - 1];
                let mut worst = f32::MAX;
                for ground in [t.back, Color::BLACK, Color::WHITE] {
                    let back = over(ground, plate.top);
                    worst = worst.min(over(back, front.top).contrast(back));
                }
                if worst < least {
                    failures.push(format!(
                        "{outfit:?} {name:?} hue {hue}: {label} {worst:.2}:1, needs {least:.1}:1"
                    ));
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn the_air_behind_the_name_comes_gently_and_only_on_one_screen() {
        let shapes = [(1920.0, 1080.0), (960.0, 720.0), (720.0, 720.0), (1080.0, 2400.0)];
        for window in shapes.into_iter().map(Some).chain([None]) {
            let wallpaper = Wallpaper::Balloons;
            let prefs = crate::prefs::Prefs { wallpaper, ..Default::default() };
            let mut app = App::new(prefs, crate::text::Fonts::new(None));
            app.stand_alone(window);
            app.resize(Screen::Upper, 1920.0, 1080.0);
            let game = cartigan_core::game::Game {
                id: "a".into(),
                title: "Cedar".into(),
                system: "SNES".into(),
                uri: "uri".into(),
                ..Default::default()
            };
            app.set_games(vec![game], 0.0);
            let mut p = Painter::new(crate::text::Fonts::new(None));
            let mut frames = |app: &mut App, from: f64, count: u32| {
                let mut seen = Vec::new();
                for frame in 0..count {
                    let now = from + f64::from(frame) / 120.0;
                    app.tick(now);
                    app.draw(Screen::Upper, &mut p, now);
                    seen.push(app.haze.at(now));
                }
                seen
            };
            let come = frames(&mut app, 1.0, 120);
            let (much, _) = wallpaper.air(ThemeName::Light, None);
            let own = if window.is_some() { much } else { 0.0 };
            assert_eq!(come.last(), Some(&own), "{window:?}");
            // It goes with the name while a game goes in.
            app.view = View::Ritual { start: 2.0 };
            let goes = frames(&mut app, 2.0, 60);
            assert_eq!(goes.last(), Some(&0.0), "{window:?}");
            app.view = app.page();
            assert_eq!(frames(&mut app, 2.5, 120).pop(), Some(own), "{window:?}");
            // A calm wallpaper doesn't need it.
            app.prefs.wallpaper = Wallpaper::Waves;
            let gone = frames(&mut app, 6.0, 120);
            assert_eq!(gone.last(), Some(&0.0), "{window:?}");
            for pair in come.windows(2).chain(goes.windows(2)).chain(gone.windows(2)) {
                assert!((pair[1] - pair[0]).abs() < 0.08, "{window:?} jumps: {pair:?}");
            }
        }
    }

    #[test]
    fn a_message_slides_in_and_out_and_then_the_screen_rests() {
        for reduced_motion in [false, true] {
            let prefs = crate::prefs::Prefs { reduced_motion, waves: false, ..Default::default() };
            let mut app = App::new(prefs, crate::text::Fonts::new(None));
            app.resize(Screen::Lower, 1240.0, 1080.0);
            app.tick(1.0);
            app.say("Saved", 10.0);
            let mut p = Painter::new(crate::text::Fonts::new(None));
            // How far the glass has come, on every frame that is drawn.
            let mut seen = Vec::new();
            for frame in 0..(4.5 * 120.0) as u32 {
                let now = 10.0 + f64::from(frame) / 120.0;
                app.tick(now);
                app.draw(Screen::Lower, &mut p, now);
                let share = app.toast().map_or(0.0, |_| app.said.at(now));
                seen.push(share);
                assert!((0.0..=1.0).contains(&share));
            }
            let steps = seen.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            let most = steps.fold(0.0, f32::max);
            if reduced_motion {
                assert_eq!(seen[0], 1.0, "at once");
            } else {
                assert!(most < 0.13, "it jumps: {most}");
            }
            assert_eq!((seen[120], seen[seen.len() - 1]), (1.0, 0.0));
            assert_eq!(app.toast(), None);
        }
        // Another message takes its place without coming in again.
        let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
        app.say("One", 1.0);
        app.say("Two", 2.0);
        assert_eq!((app.toast(), app.said.at(2.0)), (Some("Two"), 1.0));
    }

    #[test]
    fn a_chosen_button_has_the_same_light_as_everything_else() {
        for name in [ThemeName::Light, ThemeName::Dark, ThemeName::Amoled] {
            let t = crate::theme::theme(name);
            for (focused, primary) in [(true, false), (true, true), (false, false)] {
                let mut p = Painter::new(crate::text::Fonts::new(None));
                p.begin(1240.0, 1080.0);
                let rect = Rect::new(20.0, 20.0, 280.0, 50.0);
                button(&mut p, &t, 1.5, rect, None, "Play", focused, primary);
                let lit = p.sprites.iter().any(|sprite| sprite.top == t.rim().0);
                assert_eq!(lit, focused, "{name:?}");
            }
        }
    }

    #[test]
    fn the_clock_is_as_wide_at_every_time() {
        let mut p = Painter::new(crate::text::Fonts::new(None));
        let mut wide = |text: &str| reading(&mut p, 2.35, None, Weight::Plain, text);
        for (one, other) in [("11:11 PM", "08:58 AM"), ("21:11", "00:48"), ("11%", "80%")] {
            let (one, other) = (wide(one), wide(other));
            assert!((one - other).abs() < 0.12 * READING * 2.35, "{one} and {other}");
        }
        // A sign is smaller than its number, and a date has no signs.
        assert!(wide("3:13 PM") < wide("3:13 3P"));
    }

    #[test]
    fn the_day_and_the_time_never_meet() {
        // How Android writes them in some languages. No space is that of a line.
        let long = [
            ("Wed, Sep 30", "12:59 PM"),
            ("dom, 27 de sept", "12:59 p. m."),
            ("28 A\u{11f}ustos Cum", "10:08 \u{d6}\u{d6}"),
            ("ceturtd., 26. marts", "10:08"),
            ("domingo, 27/12", "10:08 da manh\u{e3}"),
            ("a very long name of a day, 27 of a very long month", "10:08 in the morning"),
        ];
        for size in [(720.0, 720.0), (1240.0, 1080.0), (1080.0, 2400.0), (640.0, 480.0)] {
            let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
            app.library = LibraryState::Ready;
            app.stand_alone(Some(size));
            app.arrange_halves(1.0);
            let mut p = Painter::new(crate::text::Fonts::new(None));
            app.draw(Screen::Lower, &mut p, 2.0);
            for ((date, clock), battery) in
                long.into_iter().flat_map(|l| [(l, None), (l, Some(100))])
            {
                (app.status.date, app.status.clock) = (date.into(), clock.into());
                app.status.battery = battery;
                let from = p.sprites.len();
                let (t, u) = (app.theme(), layout::upper(&app));
                status(&app, &mut p, &t, u, 2.0);
                let new = &p.sprites[from..];
                let ends =
                    |s: &crate::paint::Sprite| (s.rect[0] - s.rect[2], s.rect[0] + s.rect[2]);
                let plates: Vec<_> = new
                    .iter()
                    .filter(|s| s.shape[3] == crate::paint::KIND_PLATE)
                    .map(ends)
                    .collect();
                let [left, right] = plates[..] else { panic!("{} plates", plates.len()) };
                assert!(
                    left.1 + 8.0 * u <= right.0,
                    "{size:?}, {date}, {clock}: {left:?} {right:?}"
                );
                assert!(left.0 > 0.0 && right.1 < size.0, "{size:?}, {date}, {clock}");
                // Every letter lies on one of them.
                for s in new.iter().filter(|s| s.shape[3] == crate::paint::KIND_GLYPH) {
                    let (a, b) = ends(s);
                    let on = |plate: (f32, f32)| a >= plate.0 && b <= plate.1;
                    assert!(on(left) || on(right), "{size:?}, {date}, {clock}");
                }
            }
        }
    }

    #[test]
    fn a_finger_finds_every_key_at_the_top_of_a_page() {
        for (one, tab) in [
            (None, Tab::Settings),
            (None, Tab::Search),
            (Some((720.0, 720.0)), Tab::Settings),
            (Some((640.0, 480.0)), Tab::Settings),
        ] {
            let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
            app.library = LibraryState::Ready;
            app.stand_alone(one);
            app.view = View::Tab(tab);
            [1.0, 3.0].into_iter().for_each(|now| app.arrange_halves(now));
            let c = layout::lower(&app);
            let mut p = Painter::new(crate::text::Fonts::new(None));
            let t = app.theme();
            let (wide, high) = app.size(Screen::Lower);
            p.begin(wide, high);
            match tab {
                Tab::Settings => settings(&mut app, &mut p, &t, c, 3.0),
                _ => search(&mut app, &mut p, &t, c, c, 3.0),
            }
            let high = |s: &&crate::paint::Sprite| s.rect[1] < 42.0 * c;
            let plates = p.sprites.iter().filter(|s| s.shape[3] == crate::paint::KIND_PLATE);
            let mut found = vec![];
            for s in plates.filter(high) {
                let [x, y, wide, _] = s.rect;
                let ends = [x - 0.98 * wide, x, x + 0.98 * wide];
                let hits = ends.map(|x| layout::hit(&app, Screen::Lower, x, y, 3.0));
                assert!(hits[0].is_some() && hits.iter().all(|hit| *hit == hits[0]), "{hits:?}");
                found.push(hits[0]);
            }
            let next = Some(crate::layout::Action::Group((app.settings_tab + 1) % 6));
            let back = Some(crate::layout::Action::Back);
            assert_eq!(found, if tab == Tab::Settings { vec![back, next] } else { vec![back] });
        }
    }
}

#[cfg(test)]
mod picker_overlay_tests {
    use super::*;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    #[test]
    fn the_folder_picker_covers_only_the_lower_screen_and_fades_away() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.prefs.reduced_motion = false;
        assert_eq!(picker_overlay_shown(&app, Screen::Lower, 0.0), 0.0);
        app.show_picker(true, 1.0);
        let opening = picker_overlay_shown(&app, Screen::Lower, 1.1);
        assert!(opening > 0.0 && opening < 1.0);
        assert_eq!(picker_overlay_shown(&app, Screen::Lower, 2.0), 1.0);
        assert_eq!(picker_overlay_shown(&app, Screen::Upper, 2.0), 0.0);

        app.stand_alone(Some((1920.0, 1080.0)));
        assert_eq!(picker_overlay_shown(&app, Screen::Lower, 2.0), 0.0);
        app.stand_alone(None);

        app.show_picker(false, 2.0);
        let closing = picker_overlay_shown(&app, Screen::Lower, 2.1);
        assert!(closing > 0.0 && closing < 1.0);
        assert_eq!(picker_overlay_shown(&app, Screen::Lower, 3.0), 0.0);

        app.prefs.reduced_motion = true;
        app.show_picker(true, 3.0);
        assert_eq!(picker_overlay_shown(&app, Screen::Lower, 3.0), 1.0);
    }
}

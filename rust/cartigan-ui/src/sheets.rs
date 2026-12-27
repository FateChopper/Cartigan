//! Draws R370's pages with a layout of their own, and the record on the upper screen.

use crate::app::{App, Panel, Screen, Tab, View};
use crate::art;
use crate::avatar::{self, BACKDROPS, Pose, STANCES, TABS};
use crate::geometry::{Mat4, Rect};
use crate::guide;
use crate::layout;
use crate::lively;
use crate::paint::{Align, Camera, Object, Paint, Painter};
use crate::prefs::Arrange;
use crate::profile;
use crate::rooms::{self, SWATCHES, Spot};
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage;
use crate::surf;
use crate::theme::{Color, HEART, Theme, VEIL};
use crate::tween::{Tween, mix, phase, swing};
use crate::{
    about, cabinet, diary, finds, looks, mixer, notices, songs, stamps, tones, tray, widgets,
};
use crate::{home, hub};

use Align::{Center, Left, Right};

/// The deep green of the passport and of the folder's sleeve.
pub(crate) const PASS_TOP: Color = Color::hex(0x0f8a78);
pub(crate) const PASS_LOW: Color = Color::hex(0x1b2f57);

/// What the parts of these pages have in common.
pub(crate) struct Desk<'a> {
    pub t: &'a Theme,
    pub c: f32,
    /// How far the page still has to rise.
    pub lift: f32,
    pub spot: Spot,
    /// What was chosen before, and how far the choice has moved on from there.
    pub before: Spot,
    pub come: f32,
}

/// What is chosen on a page, and what was chosen there before.
#[derive(Debug)]
pub(crate) struct Choice {
    page: Panel,
    spot: Spot,
    before: Spot,
    come: Tween,
}

impl Default for Choice {
    fn default() -> Self {
        let come = Tween::still(1.0);
        Self { page: Panel::Closed, spot: Spot::Back, before: Spot::Back, come }
    }
}

impl Choice {
    /// What is chosen has another number now, but is the same.
    pub(crate) fn stay(&mut self, spot: Spot) {
        (self.spot, self.before, self.come) = (spot, spot, Tween::still(1.0));
    }

    fn at(&self, now: f64) -> (Spot, f32) {
        (self.before, self.come.at(now))
    }
}

impl App {
    /// Lets the mark leave the one before when another is chosen on the same page.
    pub(crate) fn keep_choice(&mut self, now: f64) {
        let (page, spot) = (self.panel, self.spot);
        if (page, spot) == (self.choice.page, self.choice.spot) {
            return;
        }
        let mut come = Tween::still(1.0);
        if page == self.choice.page {
            let time = self.seconds(0.13);
            come = Tween::still(0.0);
            come.go(now, 1.0, time);
            self.animate_screen(Screen::Lower, now, time + 0.02);
        }
        self.choice = Choice { page, spot, before: self.choice.spot, come };
    }
}

impl Desk<'_> {
    /// The two lines around whatever is chosen. They grow with `near`.
    pub fn ring(&self, p: &mut Painter, rect: Rect, round: f32, near: f32) {
        if near <= 0.0 {
            return;
        }
        let far = self.c * near;
        p.fill(rect.inset(-3.0 * far), round + 3.0 * far, self.t.ink.alpha(near));
        p.fill(rect.inset(-1.9 * far), round + 1.9 * far, self.t.panel.alpha(near));
    }

    /// How much something is chosen. It comes from 0, and the one before it goes back there.
    pub fn near(&self, spot: Spot) -> f32 {
        if spot == self.spot {
            self.come
        } else if spot == self.before {
            1.0 - self.come
        } else {
            0.0
        }
    }

    /// A round button. `on` fills it with the accent color.
    pub fn key(&self, p: &mut Painter, rect: Rect, spot: Spot, on: bool) -> Color {
        let (t, c) = (self.t, self.c);
        let round = (rect.h / 2.0).min(24.0 * c);
        self.ring(p, rect, round, self.near(spot));
        let face = if on { t.accent } else { t.row.mix(t.edge, 0.16) };
        p.fill(rect.offset(0.0, 1.6 * c), round, if on { t.accent } else { t.edge });
        p.fill(rect, round, face);
        if !on {
            p.stroke(rect, round, 0.9 * c, t.edge);
        }
        if on { t.on_accent } else { t.ink }
    }

    pub fn icon(&self, p: &mut Painter, rect: Rect, icon: &Skin, side: f32, ink: Color) {
        let ((x, y), half) = (rect.center(), side * self.c / 2.0);
        p.icon(icon, Rect::new(x - half, y - half, 2.0 * half, 2.0 * half), ink);
    }

    /// The way back, with the button that does the same.
    pub fn back(&self, p: &mut Painter, rect: Rect) {
        let c = self.c;
        let ink = self.key(p, rect, Spot::Back, false);
        let whole = 21.0 * c + p.fonts.width((12.4 * c).round(), "Back");
        let left = (rect.center().0 - whole / 2.0).max(rect.x + 5.0 * c);
        let badge = Rect::new(left, rect.center().1 - 9.0 * c, 18.0 * c, 18.0 * c);
        p.fill(badge, 9.0 * c, Color::hex(0xc23a5b));
        p.text_fit(11.0 * c, badge, Center, Color::WHITE, "B");
        let line = Rect::new(badge.x + 21.0 * c, rect.y, whole, rect.h);
        p.text_fit(12.4 * c, line, Left, ink, "Back");
    }

    /// A line of a plain list.
    fn line(&self, p: &mut Painter, rect: Rect, spot: Spot, label: &str, value: &str) {
        let (t, c) = (self.t, self.c);
        let near = self.near(spot);
        self.ring(p, rect, 9.5 * c, near);
        p.fill(rect, 9.5 * c, t.accent.alpha(near));
        let ink = t.ink.mix(t.on_accent, near);
        let inside = Rect::new(rect.x + 9.5 * c, rect.y, rect.w - 19.0 * c, rect.h);
        let long = p.fonts.width((11.6 * c).round(), label) + 8.0 * c;
        p.text_fit(11.6 * c, inside, Left, ink, label);
        let rest = Rect::new(inside.x + long, inside.y, (inside.w - long).max(1.0), inside.h);
        p.text_fit(10.4 * c, rest, Right, t.muted.mix(t.on_accent, near), value);
    }
}

pub fn draw(app: &mut App, p: &mut Painter, t: &Theme, now: f64) {
    let (w, h) = p.size;
    let (c, x, y) = rooms::origin(app);
    let (before, come) = app.choice.at(now);
    let lift = 14.0 * c * app.sheet_shift(now);
    let desk = Desk { t, c, lift, spot: app.spot, before, come };
    let mut spots = rooms::spots(app);
    for (rect, _) in &mut spots {
        rect.y += desk.lift;
    }
    let origin = (x, y + desk.lift);
    let over = matches!(app.panel, Panel::Passport | Panel::Studio | Panel::Covers);
    if over && !app.is_alone() {
        let away = app.sheet_shift(now);
        p.fill(Rect::new(0.0, 0.0, w, h), 0.0, VEIL.alpha(0.68 * (1.0 - 0.6 * away)));
    }
    match app.panel {
        Panel::Passport => passport(app, p, &desk, origin, &spots, now),
        Panel::Music => songs::draw(app, p, &desk, origin, &spots, now),
        Panel::Hub => hub::draw(app, p, &desk, origin, &spots, now),
        Panel::Looks => looks::draw(app, p, &desk, origin, &spots),
        Panel::Stamps => stamps::draw(app, p, &desk, origin, &spots, now),
        Panel::Widgets => widgets::draw(app, p, &desk, origin, &spots),
        Panel::Surf => surf::draw(app, p, &desk, origin, &spots),
        Panel::Tray => tray::draw(app, p, &desk, origin, &spots, now),
        Panel::Mixer => mixer::draw(app, p, &desk, origin, &spots, now),
        Panel::Equalizer => tones::draw(app, p, &desk, origin, &spots, now),
        Panel::Guide => guide::tour(app, p, &desk, origin, &spots),
        Panel::Notices => notices::draw(app, p, &desk, origin, &spots),
        Panel::Trophies => cabinet::draw(app, p, &desk, origin, &spots, now),
        Panel::Finds | Panel::Picker => finds::draw(app, p, &desk, origin, &spots, now),
        Panel::About => about::draw(app, p, &desk, origin, &spots),
        Panel::Activity => diary::draw(app, p, &desk, origin, &spots, now),
        Panel::Studio | Panel::Covers => studio(app, p, &desk, origin, &spots),
        _ => songs::draw_folder(app, p, &desk, origin, &spots, now),
    }
}

type Spots = [(Rect, Spot)];

fn sheet(p: &mut Painter, t: &Theme, c: f32, rect: Rect, round: f32) {
    p.soft(rect.offset(0.0, 4.0 * c), round, 12.0 * c, Color::BLACK.alpha(0.28));
    p.fill(rect.offset(0.0, 2.2 * c), round, t.edge);
    p.fill(rect, round, t.panel);
    p.stroke(rect, round, 0.8 * c, t.edge.alpha(0.6));
}

fn passport(app: &App, p: &mut Painter, desk: &Desk, (x, y): (f32, f32), spots: &Spots, now: f64) {
    let (t, c) = (desk.t, desk.c);
    sheet(p, t, c, Rect::new(x + 10.5 * c, y + 10.9 * c, 397.1 * c, 342.2 * c), 15.4 * c);
    p.skin(&data::PASS, x + 19.4 * c, y + 21.1 * c, c, Color::WHITE);
    let middle = x + 91.4 * c;
    profile::ribbon(p, c, (middle, y + 52.8 * c), "PLAYER PASSPORT");
    let card = Rect::new(x + 26.0 * c, y + 62.0 * c, 131.0 * c, 196.0 * c);
    p.soft(
        Rect::new(middle - 34.0 * c, card.y + card.h - 11.0 * c, 68.0 * c, 9.0 * c),
        4.5 * c,
        7.0 * c,
        Color::BLACK.alpha(0.34),
    );
    let look = app.prefs.look;
    let mut pose = profile::at_home(app, now);
    pose.yaw += 0.16;
    app.stands(lively::Spot::Pass, Some((card, 0.0)));
    p.figure(&look, true, card, pose);
    let name = Rect::new(x + 27.0 * c, y + 263.0 * c, 129.0 * c, 20.0 * c);
    p.text_fit(13.2 * c, name, Center, Color::WHITE, app.nickname());
    let hint = Rect::new(x + 14.0 * c, y + 304.0 * c, 155.0 * c, 13.0 * c);
    p.quiet_fit(8.8 * c, hint, Center, t.muted, "L1 and R1 change pages.");
    let play = "Touch it, or press Y.";
    p.quiet_fit(8.8 * c, hint.offset(0.0, 11.5 * c), Center, t.muted, play);
    p.quiet_fit(
        8.8 * c,
        hint.offset(0.0, 23.0 * c),
        Center,
        t.muted,
        "Changes save by themselves.",
    );
    let tab = &TABS[app.maker];
    let title = Rect::new(x + 175.0 * c, y + 17.0 * c, 220.0 * c, 28.0 * c);
    p.text_fit(16.5 * c, title, Left, t.ink, tab.name);
    for (rect, spot) in spots {
        match *spot {
            Spot::Tab(index) => {
                let open = index == app.maker;
                desk.ring(p, rect.inset(1.0 * c), 8.0 * c, desk.near(*spot));
                if open {
                    p.fill(rect.inset(1.0 * c), 8.0 * c, t.accent);
                }
                let ink = if open { t.on_accent } else { t.ink.alpha(0.75) };
                if index == HEADWEAR {
                    cap(p, c, rect.center(), ink);
                } else {
                    desk.icon(p, *rect, MAKER_ICONS[index], 13.8, ink);
                }
            }
            Spot::Choice(choice) => {
                let own = tab.part.is_some_and(|part| look[part] == choice);
                let round = 10.0 * c;
                desk.ring(p, *rect, round, desk.near(*spot));
                let back = if own { t.accent } else { t.row.mix(t.edge, 0.16) };
                p.fill(*rect, round, back);
                p.stroke(*rect, round, 0.9 * c, if own { t.accent } else { t.edge.alpha(0.7) });
                let mut other = look;
                if let Some(part) = tab.part {
                    other[part] = choice;
                }
                let near = match tab.part {
                    Some(avatar::OUTFIT) => 0.0,
                    Some(avatar::HAT) => 0.8,
                    Some(avatar::FACE | avatar::HAIR) => 1.0,
                    _ => 1.55,
                };
                let pose = Pose { close: near, yaw: 0.1, ..Pose::default() };
                p.figure(&other, false, rect.inset(1.5 * c), pose);
            }
            Spot::Stance(index) => {
                let own = index == app.prefs.stance;
                let round = 12.0 * c;
                desk.ring(p, *rect, round, desk.near(*spot));
                p.fill(*rect, round, if own { t.accent } else { t.row.mix(t.edge, 0.16) });
                let side = rect.h - 17.0 * c;
                let face = Rect::new(rect.center().0 - side / 2.0, rect.y + 3.0 * c, side, side);
                profile::portrait(
                    app,
                    p,
                    face,
                    Pose { stance: STANCES[index].1, ..Pose::default() },
                );
                let line = Rect::new(rect.x, rect.y + rect.h - 14.0 * c, rect.w, 12.0 * c);
                let ink = if own { t.on_accent } else { t.ink };
                p.text_fit(9.2 * c, line, Center, ink, STANCES[index].0);
            }
            Spot::Backdrop(index) => {
                let round = rect.w / 2.0;
                desk.ring(p, *rect, round, desk.near(*spot));
                p.fill(*rect, round, Color::hex(BACKDROPS[index]));
                p.stroke(*rect, round, 0.9 * c, t.edge);
                if index == app.prefs.backdrop {
                    let ink = if index == 6 { Color::hex(0x1d2a33) } else { Color::WHITE };
                    desk.icon(p, *rect, &data::LINE_CHECK, 13.0, ink);
                }
            }
            Spot::Tint(row, color) => {
                let Some((part, colors)) = tab.tints.get(row).copied() else { continue };
                let round = rect.w / 2.0;
                desk.ring(p, *rect, round, desk.near(*spot));
                p.fill(*rect, round, Color::hex(colors[usize::from(color)]));
                p.stroke(*rect, round, 0.9 * c, t.edge);
                if look[part] == color {
                    let paint = Color::hex(colors[usize::from(color)]);
                    let ink =
                        if paint.luminance() > 0.45 { Color::hex(0x1d2a33) } else { Color::WHITE };
                    desk.icon(p, *rect, &data::LINE_CHECK, 0.56 * rect.w / c, ink);
                }
            }
            Spot::Step(index, up) => {
                let ink = desk.key(p, *rect, *spot, false);
                let icon = if up { &data::LINE_PLUS } else { &data::LINE_MINUS };
                desk.icon(p, *rect, icon, 12.0, ink);
                if !up {
                    let (part, label) = tab.steps[index];
                    let share = 226.0 / tab.steps.len() as f32;
                    let text = Rect::new(rect.x + rect.w, rect.y, (share - 48.0) * c, 13.0 * c);
                    let px = if tab.steps.len() > 2 { 7.6 } else { 8.4 };
                    p.text_fit(px * c, text, Center, t.ink, label);
                    // Seven small dots say how far it goes.
                    let gap = (text.w / 7.0).min(5.0 * c);
                    for dot in 0..7u8 {
                        let on = dot == look[part];
                        let side = if on { 4.2 } else { 2.2 } * c;
                        let x = text.x + text.w / 2.0 + (f32::from(dot) - 3.0) * gap;
                        let y = rect.y + 18.0 * c;
                        let place = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
                        p.fill(place, side / 2.0, if on { t.accent } else { t.muted.alpha(0.6) });
                    }
                }
            }
            _ => {
                let (label, value) = app.maker_text(*spot);
                desk.line(p, *rect, *spot, label, &value);
                let under = Rect::new(rect.x, rect.y + rect.h + 4.0 * c, rect.w, 0.8 * c);
                p.fill(under, 0.0, t.edge.alpha(0.45 * (1.0 - desk.near(*spot))));
            }
        }
    }
}

/// The page of the maker whose icon is drawn here.
const HEADWEAR: usize = 4;

/// A cap from the side, in the lines of the other icons.
fn cap(p: &mut Painter, c: f32, (x, y): (f32, f32), ink: Color) {
    let line = 1.15 * c;
    let dome = Rect::new(x - 5.4 * c, y - 4.6 * c, 9.0 * c, 8.2 * c);
    p.stroke(dome, 4.2 * c, line, ink);
    p.fill(Rect::new(x - 5.4 * c, y + 2.5 * c, 12.2 * c, 1.5 * c), 0.75 * c, ink);
    p.fill(Rect::new(x - 1.9 * c, y - 5.6 * c, 2.0 * c, 1.4 * c), 0.7 * c, ink);
}

/// One for every page of the maker.
const MAKER_ICONS: [&Skin; TABS.len()] = [
    &data::LINE_USER,
    &data::LINE_BODY,
    &data::LINE_FACE,
    &data::LINE_HAIR,
    &data::LINE_STAR,
    &data::LINE_BROW,
    &data::LINE_EYE,
    &data::LINE_NOSE,
    &data::LINE_MOUTH,
    &data::LINE_GLASSES,
    &data::LINE_BEARD,
    &data::LINE_MARKS,
    &data::LINE_IMAGE,
];

fn studio(app: &mut App, p: &mut Painter, desk: &Desk, (x, y): (f32, f32), spots: &Spots) {
    let (t, c) = (desk.t, desk.c);
    let covers = app.panel == Panel::Covers;
    let body = Rect::new(x + 2.0 * c, y + 27.0 * c, 414.0 * c, 309.0 * c);
    sheet(p, t, c, body, 15.4 * c);
    let title = if covers { "Front cover" } else { "Folder studio" };
    p.text(15.5 * c, x + 10.8 * c, y + 60.0 * c, Left, t.ink, title);
    if !covers {
        let index = app.filter;
        home::preview(app, p, 1.5 * c, index, (x + 58.0 * c, y + 89.0 * c));
        let name = Rect::new(x + 12.0 * c, y + 180.0 * c, 190.0 * c, 18.0 * c);
        p.text_fit(12.4 * c, name, Center, t.ink, &app.filter_label(index));
    }
    let key = app.folder_key();
    let tint = key.as_ref().and_then(|key| app.prefs.folder_tints.get(key).copied());
    let front = key.as_ref().and_then(|key| app.prefs.folder_covers.get(key).cloned());
    for (rect, spot) in spots {
        let near = desk.near(*spot);
        // A plain button with a thin outline.
        let plain = |p: &mut Painter, text: &str| {
            desk.ring(p, *rect, 9.5 * c, near);
            p.fill(*rect, 9.5 * c, t.row.mix(t.accent, near));
            p.stroke(*rect, 9.5 * c, 0.9 * c, t.edge);
            let ink = t.ink.mix(t.on_accent, near);
            p.text_fit(11.6 * c, rect.inset(9.0 * c), Center, ink, text);
        };
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Swatch(index) => {
                let color = match index {
                    0 => app.folder_color(app.filter),
                    _ => Color::hex(SWATCHES[index].1),
                };
                desk.ring(p, *rect, rect.w / 2.0, near);
                p.gradient(*rect, rect.w / 2.0, color.mix(Color::WHITE, 0.16), color);
                let chosen = match tint {
                    None => index == 0,
                    Some(tint) => index > 0 && SWATCHES[index].1 == tint,
                };
                if index == 0 {
                    let word = rect.inset(5.0 * c).offset(0.0, if chosen { 9.0 * c } else { 0.0 });
                    p.text_fit(8.8 * c, word, Center, Color::WHITE, "Auto");
                }
                if chosen {
                    let up = if index == 0 { -5.0 * c } else { 0.0 };
                    desk.icon(p, rect.offset(0.0, up), &data::LINE_CHECK, 17.0, Color::WHITE);
                }
            }
            Spot::Custom => {
                let custom = tint.filter(|tint| !SWATCHES.iter().any(|(_, color)| color == tint));
                let text =
                    custom.map_or("Custom color".to_owned(), |tint| format!("Custom #{tint:06X}"));
                plain(p, &text);
            }
            Spot::Cover => {
                plain(p, if front.is_some() { "Front cover, chosen" } else { "Front cover" });
            }
            Spot::Save => {
                desk.ring(p, *rect, 9.5 * c, near);
                p.fill(*rect, 9.5 * c, t.accent);
                p.text_fit(12.4 * c, *rect, Center, t.on_accent, "Save");
            }
            Spot::Automatic => plain(p, "Automatic"),
            Spot::Before => plain(p, "Previous"),
            Spot::After => plain(p, "Next"),
            Spot::Pick(place) => {
                let Some(game) = app.shown.get(place).copied() else { continue };
                desk.ring(p, *rect, 9.5 * c, near);
                let id = app.games[game].id.clone();
                p.fill(*rect, 9.5 * c, t.row.mix(t.accent, near));
                let mine = front.as_ref() == Some(&id);
                let edge = if mine { t.accent } else { t.edge };
                p.stroke(*rect, 9.5 * c, if mine { 2.4 } else { 0.9 } * c, edge);
                let art =
                    Rect::new(rect.center().0 - 35.0 * c, rect.y + 4.0 * c, 70.0 * c, 70.0 * c);
                let cover = app.cover(game, false);
                p.art(&art::small(&id), cover.as_ref(), art, 6.0 * c, 1.0);
                let line =
                    Rect::new(rect.x + 6.0 * c, rect.y + 76.0 * c, rect.w - 12.0 * c, 16.0 * c);
                let ink = t.ink.mix(t.on_accent, near);
                p.text_fit(10.4 * c, line, Center, ink, &app.names[game]);
            }
            _ => {}
        }
    }
}

// The record on the upper screen ------------------------------------------------------------------

/// Side of the sleeve in R370's units, and where the whole thing starts.
const SLEEVE: f32 = 201.0;
const RECORD: (f32, f32, f32) = (177.7, 70.9, 345.6);

/// A sleeve that floats, with its record half out. `out` runs from 0 to 1 while it comes in. After
/// that `gone` does, while another one takes its place.
pub fn record(
    app: &mut App,
    p: &mut Painter,
    u: f32,
    corner: (f32, f32),
    song: usize,
    (out, gone): (f32, f32),
    now: f64,
) {
    let (x, y, w) = (RECORD.0 + corner.0, RECORD.1 + corner.1, RECORD.2);
    let middle = (x + w / 2.0, y + SLEEVE / 2.0);
    let camera = Camera { x: middle.0, y: middle.1, distance: SLEEVE * 5.2, scale: u };
    let still = app.prefs.reduced_motion;
    let sway = if still { 0.4 } else { swing(now, 28.0) };
    let (front, label, tint) = songs::sleeve(app, p, song, gone > 0.0);
    let mut object = p.object(camera);
    object.opacity = out * (1.0 - gone);
    let lift = 40.0 * (1.0 - out) - 34.0 * gone * gone;
    let at = Mat4::translate(middle.0, middle.1 + lift, 0.0)
        * Mat4::rotate_z(mix(-4.0, -2.0, sway).to_radians())
        * Mat4::rotate_x(mix(16.0, 11.0, sway).to_radians())
        * Mat4::rotate_y(mix(18.0, -12.0, sway).to_radians())
        * Mat4::translate(-w / 2.0, -SLEEVE / 2.0, 0.0);
    let (board, wax) = (SLEEVE * 0.044, SLEEVE * 0.016);
    let put = |p: &mut Painter, object: &mut Object, at: Mat4, skin: &Skin, over: Option<f32>| {
        let [dx, dy, w, h] = skin.at;
        object.over = over;
        let at = at * Mat4::translate(dx, dy, 0.0);
        p.plane(object, &at, (w, h), false, Paint::Skin(skin.picture), Color::WHITE)
    };
    let back = Mat4::translate(0.0, 0.0, -board);
    put(p, &mut object, at * back, &data::SLEEVE_BACK, None);
    // It slides out of its sleeve, and turns while the music plays.
    let side = SLEEVE * 0.96;
    let left = mix(20.0, w - side, phase(out, 0.35, 1.0));
    let disc = at * Mat4::translate(left, SLEEVE * 0.02, wax);
    let turn = if app.hears_music() && !still {
        (app.music_place(now) / 6.0).fract() as f32 * std::f32::consts::TAU
    } else {
        0.4
    };
    let depth = put(p, &mut object, disc, &data::RECORD, None);
    let around = |size: f32| {
        Mat4::translate(side / 2.0, side / 2.0, 0.0)
            * Mat4::rotate_z(turn)
            * Mat4::translate(-size / 2.0, -size / 2.0, 0.0)
    };
    put(p, &mut object, disc * around(side), &data::RECORD_SHINE, Some(depth));
    // Its label has the same picture as the sleeve.
    for (size, paint, round) in [
        (0.36, label, 0.18),
        (0.05, Paint::Fill(Color::hex(0x14181d), Color::hex(0x14181d), 0.025 * side), 0.025),
    ] {
        let paint = match paint {
            Paint::Raw { layer, uv, .. } => Paint::Raw { layer, uv, radius: round * side },
            Paint::Fill(top, low, _) => Paint::Fill(top, low, round * side),
            other => other,
        };
        let size = size * side;
        object.over = Some(depth);
        p.plane(&mut object, &(disc * around(size)), (size, size), false, paint, Color::WHITE);
    }
    let quarter = std::f32::consts::FRAC_PI_2;
    let spine = Paint::Fill(tint.mix(Color::BLACK, 0.22), tint.mix(Color::BLACK, 0.42), 0.0);
    object.over = None;
    let edge = at * back * Mat4::rotate_y(-quarter);
    p.plane(&mut object, &edge, (2.0 * board, SLEEVE), false, spine, Color::WHITE);
    for top in [0.0, SLEEVE] {
        let seam = at * Mat4::translate(0.0, top, -board) * Mat4::rotate_x(quarter);
        put(p, &mut object, seam, &data::SLEEVE_EDGE, None);
    }
    let cover = at * Mat4::translate(0.0, 0.0, board);
    object.over = None;
    p.plane(&mut object, &cover, (SLEEVE, SLEEVE), true, front, Color::WHITE);
    p.finish(object);
}

// Folders that aren't shown as a grid -------------------------------------------------------------

/// The games of the open folder on a sheet, in the layout that the player chose for it.
pub fn arranged(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64, shown: f32) {
    let sheet = layout::window(app).offset(0.0, 10.0 * c * (1.0 - shown));
    if app.shown.is_empty() {
        let text = "No games here yet";
        return p.text_fit(14.0 * c, sheet, Center, t.ink.alpha(shown), text);
    }
    match app.arrange() {
        Arrange::Shelf => shelf(app, p, t, c, now, sheet, shown),
        Arrange::Physical => physical(app, p, t, c, now, sheet, shown),
        _ => list(app, p, t, c, now, shown),
    }
}

fn list(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64, shown: f32) {
    let page = layout::grid(app);
    let span = app.span();
    let large = app.arrange() == Arrange::Categories;
    if large {
        let all = app.categories();
        let own = all.iter().position(|(_, range)| *range == span).unwrap_or(0);
        for place in 0..3 {
            let Some(at) = (own + place).checked_sub(1).filter(|at| *at < all.len()) else {
                continue;
            };
            let rect = layout::category(app, place).inset(2.0 * c);
            let (fill, ink) = if place == 1 { (t.ink, t.panel) } else { (t.row, t.ink) };
            p.fill(rect, rect.h / 2.0, fill.alpha(shown));
            let text = format!("{}  {}", all[at].0, all[at].1.len());
            p.text_fit(11.0 * c, rect.inset(6.0 * c), Center, ink.alpha(shown), &text);
        }
    }
    let scroll = app.scroll.at(now);
    let focused = app.dock.is_none() && app.lower_page() != View::Tab(Tab::Home);
    let before = p.clip(page.area);
    let row = |line: usize| page.rect(line, scroll).inset(2.6 * c);
    // The filled row travels with the choice.
    let own = app.selected.saturating_sub(span.start);
    let to = row(own);
    let from = if span.contains(&app.glide_from) { row(app.glide_from - span.start) } else { to };
    let mark = Rect::new(to.x, mix(from.y, to.y, app.glide.at(now)), to.w, to.h);
    let fill = if focused { t.accent } else { t.accent.mix(t.panel, 0.35) };
    p.fill(mark, 14.0 * c, fill.alpha(shown));
    for line in page.range(span.len(), scroll) {
        let rect = row(line);
        let game = app.shown[span.start + line];
        let id = app.games[game].id.clone();
        let art = rect.inset(4.0 * c);
        let art = Rect::new(art.x + 2.0 * c, art.y, art.h, art.h);
        let cover = app.cover(game, false);
        p.card(art, 7.0 * c, 0.0, Color::WHITE.alpha(shown), c);
        p.art(&art::small(&id), cover.as_ref(), art.inset(0.9 * c), 6.2 * c, shown);
        // The text changes color together with what is under it.
        let near = 1.0 - ((mark.y - rect.y).abs() / rect.h).min(1.0);
        let ink = t.ink.mix(t.on_accent, near).alpha(shown);
        let left = art.x + art.w + 9.0 * c;
        let place = format!("{} / {}", line + 1, span.len());
        let end = Rect::new(rect.x + rect.w - 62.0 * c, rect.y, 52.0 * c, rect.h);
        p.text_fit(10.4 * c, end, Right, ink, &place);
        let room = end.x - left - 22.0 * c;
        let (_, middle) = rect.center();
        let name = Rect::new(left, middle - 16.0 * c, room, 18.0 * c);
        p.text_fit(12.8 * c, name, Left, ink, &app.names[game]);
        let system = Rect::new(left, middle + 1.0 * c, room, 14.0 * c);
        let soft = t.muted.mix(t.on_accent, near).alpha(shown);
        p.text_fit(10.2 * c, system, Left, soft, &app.games[game].system);
        if app.is_favorite(&id) {
            let half = 6.5 * c;
            let heart = Rect::new(end.x - 2.0 * half, middle - half, 2.0 * half, 2.0 * half);
            p.icon(&data::POCKET_FAVORITE, heart, HEART.mix(ink, near).alpha(shown));
        }
    }
    p.unclip(before);
}

/// The name and the system of the chosen game.
fn name_plate(app: &App, p: &mut Painter, t: &Theme, c: f32, (x, y): (f32, f32), shown: f32) {
    let name = Rect::new(x - 170.0 * c, y, 340.0 * c, 20.0 * c);
    p.text_fit(14.5 * c, name, Center, t.ink.alpha(shown), app.game_name());
    let system = app.game().map_or("", |game| &game.system);
    let line = name.offset(0.0, 19.0 * c);
    p.quiet_fit(11.0 * c, line, Center, t.muted.alpha(shown), system);
}

fn shelf(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64, sheet: Rect, shown: f32) {
    let at = app.scroll.at(now);
    let step = layout::shelf_step(app);
    let (middle, _) = sheet.center();
    let line = sheet.y + sheet.h * 0.4;
    let clip = sheet.inset(3.0 * c);
    p.quad_clip = clip;
    let before = p.clip(clip);
    // The board they stand on.
    let board = Rect::new(sheet.x + 14.0 * c, line + 42.0 * c, sheet.w - 28.0 * c, 5.0 * c);
    p.fill(board.offset(0.0, 1.6 * c), 2.5 * c, t.edge.alpha(shown));
    p.fill(board, 2.5 * c, t.row.alpha(shown));
    let count = app.shown.len();
    let first = (at - 4.0).max(0.0) as usize;
    for place in first..((at + 5.0) as usize).min(count) {
        let away = place as f32 - at;
        let near = 1.0 - away.abs().min(1.0);
        let game = app.shown[place];
        let spot = (middle + away * step, line - 7.0 * c * near);
        let size = step * mix(0.8, 0.9, near);
        stage::game(
            app,
            p,
            game,
            spot,
            size,
            [-4.0, -14.0 * away.clamp(-1.0, 1.0), 0.0],
            shown,
            stage::Detail::Small,
        );
    }
    p.foreground();
    name_plate(app, p, t, c, (middle, sheet.y + sheet.h * 0.72), shown);
    dots(p, t, c, (middle, sheet.y + sheet.h - 22.0 * c), at, count, shown);
    p.unclip(before);
}

/// One dot per game, or a moving window of them. The chosen one is wide.
pub fn dots(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    (x, y): (f32, f32),
    at: f32,
    count: usize,
    shown: f32,
) {
    const MOST: usize = 11;
    let many = count.min(MOST);
    let first = (at.round() as usize).saturating_sub(MOST / 2).min(count - many);
    let step = 8.0 * c;
    let left = x - step * (many as f32 - 1.0) / 2.0;
    for place in 0..many {
        let near = 1.0 - ((first + place) as f32 - at).abs().min(1.0);
        let (wide, high) = (mix(4.0, 11.0, near) * c, 4.0 * c);
        let dot = Rect::new(left + step * place as f32 - wide / 2.0, y, wide, high);
        p.fill(dot, 2.0 * c, t.edge.mix(t.ink, near).alpha(shown));
    }
}

fn physical(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64, sheet: Rect, shown: f32) {
    let at = app.scroll.at(now);
    let (middle, _) = sheet.center();
    let line = sheet.y + sheet.h * 0.39;
    let clip = sheet.inset(3.0 * c);
    p.quad_clip = clip;
    let before = p.clip(clip);
    let still = app.prefs.reduced_motion;
    let sway = if still { 0.3 } else { swing(now, 9.0) };
    // The rings on the water, like on the upper screen.
    let rings = home::ground(t);
    let [_, _, w, h] = rings.at;
    let wide = 0.52 * c * mix(1.0, 0.86, sway);
    let y = sheet.y + sheet.h * 0.745;
    let ground = Rect::new(middle - w * wide / 2.0, y - h * wide / 2.0, w * wide, h * wide);
    p.skin_in(rings, ground, Color::WHITE.alpha(mix(1.0, 0.75, sway) * shown));
    let count = app.shown.len();
    // The next game pushes the last one off the sheet.
    for place in [at.floor() as usize, at.floor() as usize + 1] {
        let away = place as f32 - at;
        if place >= count || away.abs() >= 1.0 {
            continue;
        }
        let game = app.shown[place];
        let spot = (middle + away * sheet.w * 0.72, line - 4.0 * c * sway);
        let turn = [mix(-6.0, 2.0, sway), mix(-20.0, 20.0, sway) - 40.0 * away, 0.0];
        let alpha = shown * (1.0 - away.abs()).sqrt();
        stage::game(app, p, game, spot, 178.0 * c, turn, alpha, stage::Detail::Full);
    }
    p.foreground();
    for (side, icon) in [(-1.0, &data::LINE_PREV), (1.0, &data::LINE_NEXT)] {
        let own = app.selected as isize + side as isize;
        if own < 0 || own as usize >= count {
            continue;
        }
        let (x, half) = (middle + side * (sheet.w / 2.0 - 32.0 * c), 19.0 * c);
        let key = Rect::new(x - half, line - half, 2.0 * half, 2.0 * half);
        let arrow = key.inset(8.0 * c);
        p.icon(icon, arrow, t.ink.alpha(shown));
    }
    name_plate(app, p, t, c, (middle, sheet.y + sheet.h * 0.8), shown);
    p.unclip(before);
}

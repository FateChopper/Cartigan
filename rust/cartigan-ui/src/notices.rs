//! Notifications of other apps: a list, a bell and a banner. They stay in memory only.

use std::collections::BTreeMap;

use crate::app::{Access, App, Button, Effect, Panel, Screen, View};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::hub;
use crate::lively::Mood;
use crate::paint::{Align, Painter};
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::theme::Theme;
use crate::tween::ease_out;

/// How long a banner stays.
const STAYS: f64 = 4.8;
/// Notices on the page at once.
const LINES: usize = 5;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Notice {
    /// Android's name for it.
    pub key: String,
    pub package: String,
    pub app: String,
    pub title: String,
    pub text: String,
    /// The time it came, as the clock shows it.
    pub when: String,
    /// It may not make a sound or come up by itself.
    pub silent: bool,
    /// Only its first appearance is news, not what changes in it later.
    pub once: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Notices {
    /// The player let Cartigan read them.
    pub(crate) allowed: bool,
    pub(crate) all: Vec<Notice>,
    /// What each said that was there already, or `None` before the first list.
    known: Option<BTreeMap<String, (String, String)>>,
    banner: Option<(Notice, f64)>,
    top: usize,
}

impl Notices {
    pub(crate) fn active_banner(&self, now: f64) -> Option<(&Notice, f32)> {
        let (notice, since) = self.banner.as_ref()?;
        let time = (now - since) as f32;
        (0.0..STAYS as f32 + 0.3).contains(&time).then_some((notice, time))
    }
}

/// Every place on the page that can be pressed.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 12.0, 82.0, 34.0), Spot::Back)];
    if !app.notices.allowed {
        all.push((at(99.0, 262.0, 220.0, 44.0), Spot::Allow));
        return all;
    }
    all.push((at(11.0, 318.0, 196.0, 34.0), Spot::Banners));
    let count = app.notices.all.len();
    if count > 0 {
        all.push((at(211.0, 318.0, 196.0, 34.0), Spot::ClearAll));
    }
    for (row, line) in (app.notices.top..count).take(LINES).enumerate() {
        let y = 56.0 + 51.5 * row as f32;
        all.push((at(366.0, y + 5.0, 36.0, 36.0), Spot::Dismiss(line)));
        all.push((at(11.0, y, 391.0, 47.0), Spot::Notice(line)));
    }
    all
}

impl App {
    /// All notices, newest first. `allowed` says whether the player let Cartigan see them.
    pub fn set_notices(&mut self, allowed: bool, all: Vec<Notice>, now: f64) {
        let first = self.notices.known.is_none();
        if !first && allowed == self.notices.allowed && all == self.notices.all {
            return;
        }
        let said = |notice: &Notice| (notice.title.clone(), notice.text.clone());
        let keys: BTreeMap<String, (String, String)> =
            all.iter().map(|notice| (notice.key.clone(), said(notice))).collect();
        // Those that were there before Cartigan looked are no news.
        let news = |known: &BTreeMap<_, _>, notice: &Notice| match known.get(&notice.key) {
            _ if notice.silent => false,
            Some(before) => !notice.once && *before != said(notice),
            None => true,
        };
        let known = self.notices.known.as_ref();
        let fresh = known.and_then(|known| all.iter().find(|notice| news(known, notice)).cloned());
        let gone = |banner: &(Notice, f64)| !keys.contains_key(&banner.0.key);
        if self.notices.banner.as_ref().is_some_and(gone) {
            self.notices.banner = None;
        }
        self.notices.known = allowed.then_some(keys);
        // The choice stays on the same message, wherever that is now.
        if let Spot::Notice(line) = self.spot {
            let key = self.notices.all.get(line).map(|notice| &notice.key);
            let place = all.iter().position(|notice| Some(&notice.key) == key);
            self.spot = Spot::Notice(place.unwrap_or(line));
            // Nobody chose another one, so nothing fades.
            self.choice.stay(self.spot);
        }
        if self.notices.all != all {
            // A finger that is down meant what was there before.
            self.forget_notice_press();
        }
        (self.notices.allowed, self.notices.all) = (allowed, all);
        self.clamp_notices();
        if let Some(notice) = fresh.filter(|_| self.prefs.banners) {
            self.notices.banner = Some((notice, now));
            // A game keeps its own sound.
            if self.view != View::Playing && !self.is_away() {
                self.sound(Sound::Favorite);
            }
            self.animate(now, STAYS + 0.4);
            self.feel(Mood::Curious, now);
        }
        self.animate(now, 0.3);
    }

    /// Android didn't hand over the list yet. What it sends first is then no news.
    pub fn await_notices(&mut self, allowed: bool, now: f64) {
        (self.notices.allowed, self.notices.known) = (allowed, None);
        self.notices.all.clear();
        self.notices.banner = None;
        self.clamp_notices();
        self.animate(now, 0.1);
    }

    fn clamp_notices(&mut self) {
        let count = self.notices.all.len();
        self.notices.top = self.notices.top.min(count.saturating_sub(LINES));
        if self.panel != Panel::Notices {
            return;
        }
        let there = match self.spot {
            Spot::Notice(line) | Spot::Dismiss(line) if line < count => Spot::Notice(line),
            Spot::Banners if self.notices.allowed => Spot::Banners,
            Spot::ClearAll if count > 0 => Spot::ClearAll,
            Spot::Allow if !self.notices.allowed => Spot::Allow,
            Spot::Back => Spot::Back,
            _ if count > 0 => Spot::Notice(count - 1),
            _ => Spot::Back,
        };
        self.spot = there;
        if let Spot::Notice(line) = there {
            self.notices.top = self.notices.top.clamp((line + 1).saturating_sub(LINES), line);
        }
    }

    pub fn notices(&self) -> &[Notice] {
        &self.notices.all
    }

    pub(crate) fn chosen_notice(&self) -> Option<&Notice> {
        match self.spot {
            Spot::Notice(line) | Spot::Dismiss(line) => self.notices.all.get(line),
            _ => self.notices.all.first(),
        }
    }

    pub(crate) fn notice_count(&self) -> usize {
        self.notices.all.len()
    }

    /// A finger on the banner opens the page. Only the lower screen feels fingers during a game.
    pub(crate) fn tap_banner(&mut self, x: f32, y: f32, now: f64) -> bool {
        let there = self.view == View::Playing
            && self.panel == Panel::Closed
            && self.notices.banner.as_ref().is_some_and(|(_, since)| now - since < STAYS)
            && place(self.size(Screen::Lower).0, Screen::Lower, crate::layout::lower(self))
                .0
                .contains(x, y);
        if there {
            self.open_notices(now);
        }
        there
    }

    pub(crate) fn open_notices(&mut self, now: f64) {
        self.notices.top = 0;
        self.notices.banner = None;
        let spot = match (self.notices.allowed, self.notices.all.is_empty()) {
            (false, _) => Spot::Allow,
            (true, true) => Spot::Back,
            _ => Spot::Notice(0),
        };
        self.open_room(Panel::Notices, spot, now);
    }

    /// The buttons that only this page has. Returns whether it was one of them.
    pub(crate) fn notice_button(&mut self, button: Button, now: f64) -> bool {
        match (button, self.spot) {
            (Button::X, Spot::Notice(line)) => self.use_notice(Spot::Dismiss(line), now),
            (Button::Y, _) if !self.notices.all.is_empty() => {
                self.use_notice(Spot::ClearAll, now);
            }
            (Button::Down, Spot::Notice(line)) if line + 1 < self.notices.all.len() => {
                self.go_to_notice(line + 1, now);
            }
            (Button::Up, Spot::Notice(line)) if line > 0 => self.go_to_notice(line - 1, now),
            _ => return false,
        }
        true
    }

    fn go_to_notice(&mut self, line: usize, now: f64) {
        self.spot = Spot::Notice(line);
        self.notices.top = self.notices.top.clamp((line + 1).saturating_sub(LINES), line);
        self.sound(Sound::Move);
        self.animate(now, 0.1);
    }

    pub(crate) fn use_notice(&mut self, spot: Spot, now: f64) {
        match spot {
            Spot::Allow => {
                self.effects.push(Effect::Allow(Access::Notices));
                self.sound(Sound::Select);
            }
            Spot::Banners => {
                self.prefs.banners = !self.prefs.banners;
                self.save();
                self.sound(Sound::Toggle);
            }
            Spot::ClearAll => {
                self.effects.push(Effect::Notice { key: String::new(), open: false });
                self.notices.all.clear();
                self.sound(Sound::Slide);
            }
            Spot::Notice(line) | Spot::Dismiss(line) if line < self.notices.all.len() => {
                let open = matches!(spot, Spot::Notice(_));
                let notice = self.notices.all.remove(line);
                self.effects.push(Effect::Notice { key: notice.key, open });
                self.sound(if open { Sound::Select } else { Sound::Slide });
                if open {
                    return self.close_panel(now);
                }
            }
            _ => return,
        }
        self.clamp_notices();
        self.animate(now, 0.2);
    }
}

/// The icon of the app that sent it.
fn icon(app: &mut App, p: &mut Painter, notice: &Notice, rect: Rect, round: f32) {
    let image = app.package_icon(&notice.package);
    p.tilted_art(&format!("app:{}", notice.package), image.as_ref(), rect, round, 0.0, 1.0);
}

fn lines(notice: &Notice) -> (&str, &str) {
    if notice.title.is_empty() {
        (&notice.app, &notice.text)
    } else {
        (&notice.title, &notice.text)
    }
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
    p.text(16.0 * c, x + 14.0 * c, y + 35.0 * c, Left, t.ink, "Notifications");
    let looks = app.message_looks(t);
    if !app.notices.allowed {
        let side = 58.0 * c;
        let middle = x + 209.0 * c;
        let badge = Rect::new(middle - side / 2.0, y + 62.0 * c, side, side);
        p.fill(badge, side / 2.0, t.accent);
        desk.icon(p, badge, &data::LINE_BELL, 32.0, t.on_accent);
        let text = "See messages from your other apps here, and as a banner while you play. \
                    Android asks you to turn on Cartigan in a list. They stay on this device and \
                    are never saved. If Android calls it restricted, open App info for Cartigan, \
                    then the menu, then Allow restricted settings.";
        for (i, line) in p.fonts.wrap(12.0 * c, text, 330.0 * c, 7).iter().enumerate() {
            p.quiet(12.0 * c, middle, y + (142.0 + 16.5 * i as f32) * c, Center, t.muted, line);
        }
    } else if app.notices.all.is_empty() {
        let line = Rect::new(x, y + 160.0 * c, 418.0 * c, 24.0 * c);
        p.text_fit(13.0 * c, line, Center, t.ink, "Nothing new");
    }
    for (rect, spot) in spots {
        let Spot::Notice(line) = *spot else { continue };
        let Some(notice) = app.notices.all.get(line).cloned() else { continue };
        let (round, near) = (12.0 * c, desk.near(*spot));
        let crate::messages::Look { ink, soft } =
            crate::messages::row(p, t, &looks, c, *rect, round, near);
        let art = Rect::new(rect.x + 7.0 * c, rect.y + 7.0 * c, 33.0 * c, 33.0 * c);
        icon(app, p, &notice, art, 8.0 * c);
        let (title, text) = lines(&notice);
        let left = art.x + 41.0 * c;
        let room = rect.x + rect.w - 44.0 * c - left;
        let when = format!("{}, {}", notice.app, notice.when);
        let small = 9.4 * c;
        let long = (p.fonts.width(small.round(), &when) + 3.0 * c).min(0.45 * room);
        let head = Rect::new(left, rect.y + 6.0 * c, room, 17.0 * c);
        p.text_fit(12.4 * c, Rect { w: room - long - 6.0 * c, ..head }, Left, ink, title);
        let right = Rect { x: head.x + head.w - long, w: long, ..head };
        p.text_fit(small, right, Right, soft, &when);
        let body = Rect::new(left, rect.y + 24.0 * c, room, 16.0 * c);
        p.text_fit(10.8 * c, body, Left, soft, text);
    }
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Allow | Spot::Banners | Spot::ClearAll => {
                let ink = desk.key(p, *rect, *spot, *spot == Spot::Allow);
                if *spot == Spot::ClearAll {
                    hub::lettered(p, t, c, *rect, (12.6 * c, ink), ("Y", "Clear all"));
                    continue;
                }
                let label = match spot {
                    Spot::Allow => "Allow notifications",
                    _ if app.prefs.banners => "Banners: On",
                    _ => "Banners: Off",
                };
                p.text_fit(12.6 * c, *rect, Center, ink, label);
            }
            Spot::Dismiss(line) => {
                let ink = crate::messages::row_look(t, &looks, desk.near(Spot::Notice(line))).soft;
                desk.icon(p, *rect, &data::LINE_REMOVE, 16.0, ink);
            }
            _ => {}
        }
    }
}

/// Where the banner rests, and its unit. The upper one stays clear of the clock.
fn place(w: f32, screen: Screen, u: f32) -> (Rect, f32) {
    let (mut u, wide, top) =
        if screen == Screen::Upper { (1.3 * u, 320.0, 35.0) } else { (u, 372.0, 11.0) };
    // The upper half can be narrow on a device with one screen.
    u = u.min(w / (wide + 16.0));
    (Rect::new((w - wide * u) / 2.0, top * u, wide * u, 54.0 * u), u)
}

/// The notice that shows on a screen now, how much of it that is, where, and its unit.
fn shows(app: &App, w: f32, screen: Screen, u: f32, now: f64) -> Option<(Notice, f32, Rect, f32)> {
    let (notice, time) = app.notices.active_banner(now)?;
    // During a game only the free panel has room for it.
    let busy = app.panel == Panel::Notices
        || screen == Screen::Lower && app.panel != Panel::Closed
        || app.strip_open();
    if busy {
        return None;
    }
    let shown = if app.prefs.reduced_motion {
        1.0
    } else {
        ease_out(time / 0.34) * (1.0 - ((time - STAYS as f32) / 0.28).clamp(0.0, 1.0))
    };
    let (rect, u) = place(w, screen, u);
    // Off the screen until it comes, however far down it stays.
    let rect = rect.offset(0.0, (shown - 1.0) * (rect.y + rect.h + 14.0 * u));
    Some((notice.clone(), shown, rect, u))
}

/// Where the banner ends at the top of the lower screen, or 0 without one.
pub(crate) fn end(app: &App, w: f32, u: f32, now: f64) -> f32 {
    let place = shows(app, w, Screen::Lower, u, now);
    place.map_or(0.0, |(_, _, rect, _)| (rect.y + rect.h).max(0.0))
}

/// A new notice slides in from above and leaves again by itself.
pub(crate) fn banner(app: &mut App, p: &mut Painter, screen: Screen, t: &Theme, u: f32, now: f64) {
    let Some((notice, shown, rect, u)) = shows(app, p.size.0, screen, u, now) else { return };
    let round = 17.0 * u;
    p.above_figures();
    let looks = app.message_looks(t);
    p.soft(
        rect.offset(0.0, 3.4 * u),
        round,
        10.0 * u,
        crate::messages::shadow(t, &looks, 0.34 * shown),
    );
    let look = crate::messages::draw(p, t, &looks, u, rect, round, crate::messages::Kind::Notice);
    let art = Rect::new(rect.x + 9.0 * u, rect.y + 9.0 * u, 36.0 * u, 36.0 * u);
    icon(app, p, &notice, art, 9.0 * u);
    let (title, text) = lines(&notice);
    let left = art.x + 45.0 * u;
    let room = rect.x + rect.w - 14.0 * u - left;
    let head = Rect::new(left, rect.y + 8.0 * u, room, 19.0 * u);
    p.text_fit(13.4 * u, head, Align::Left, look.ink, title);
    p.quiet_fit(11.4 * u, head.offset(0.0, 19.0 * u), Align::Left, look.soft, text);
}

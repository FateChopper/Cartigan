//! A friend can sign a game recommendation on this handheld. Only the game ID and
//! the choices on the card are stored. A visit has no effect on play history.
use serde::{Deserialize, Deserializer, Serialize};

use crate::app::{App, Button, Filter, Naming, Panel};
use crate::audio::Sound;
use crate::avatar::{self, Look, Pose, STANCES};
use crate::geometry::Rect;
use crate::lively::{self, Mood};
use crate::paint::{Align, Painter};
use crate::prefs::Motion;
use crate::profile::MAX_NICKNAME;
use crate::rooms::Spot;
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::theme::{Color, HEART, SHADOW};

const LIMIT: usize = 12;
// Stored by position. Add new notes and styles at the end.
const NOTES: [(&str, usize); 5] = [
    ("Let's play together", avatar::HELLO),
    ("My all-time favorite", avatar::HOORAY),
    ("A hidden gem", avatar::TADA),
    ("Beat my score", avatar::HERO),
    ("This made me laugh", avatar::LAUGHING),
];
const STYLES: [(&str, [u8; 7]); 6] = [
    ("Sunny", [2, 3, 9, 0, 0, 2, 1]),
    ("Mint", [12, 1, 15, 2, 3, 1, 0]),
    ("Plum", [8, 5, 14, 0, 0, 5, 4]),
    ("Cherry", [0, 0, 4, 6, 2, 3, 0]),
    ("Sky", [6, 10, 7, 1, 0, 4, 3]),
    ("Peach", [7, 2, 17, 3, 1, 6, 0]),
];

fn look(style: usize) -> Look {
    let mut look = avatar::START;
    use avatar::{GLASSES, HAIR, HAIR_COLOR, HAT, HAT_COLOR, OUTFIT, SHIRT, SKIN};
    for (key, val) in
        [SHIRT, SKIN, HAIR, HAIR_COLOR, GLASSES, OUTFIT, HAT].into_iter().zip(STYLES[style].1)
    {
        look[key] = val;
    }
    look[HAT_COLOR] = look[SHIRT];
    look
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pick {
    id: String,
    name: String,
    style: usize,
    note: usize,
}

fn signature(name: &str) -> String {
    name.trim().chars().filter(|c| !c.is_control()).take(MAX_NICKNAME).collect()
}
impl Pick {
    fn signed_by(&self) -> &str {
        if self.name.is_empty() { "Guest" } else { &self.name }
    }
}

pub(crate) fn read<'de, D: Deserializer<'de>>(data: D) -> Result<Vec<Pick>, D::Error> {
    let raw = serde_json::Value::deserialize(data)?;
    let serde_json::Value::Array(items) = raw else { return Ok(Vec::new()) };
    Ok(items
        .into_iter()
        .filter_map(|item| serde_json::from_value::<Pick>(item).ok())
        .filter(|p| {
            !p.id.is_empty() && p.id.len() <= 4096 && p.style < STYLES.len() && p.note < NOTES.len()
        })
        .take(LIMIT)
        .map(|mut p| {
            p.name = signature(&p.name);
            p
        })
        .collect())
}

#[derive(Default)]
pub(crate) struct Book {
    page: usize,
    draft: Option<Pick>,
    removing: bool,
    // Re-resolve only on entry, page changes and library scans, never on each frame.
    game: Option<usize>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Game,
    Look,
    Note,
    Card,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Name,
    Add,
    Turn(Field, bool),
    Save,
    Find,
    Remove,
    Confirm,
    Keep,
}

fn step(value: usize, len: usize, next: bool, amount: usize) -> usize {
    (value + if next { amount } else { len - amount % len }) % len
}

impl Book {
    pub(crate) fn hand_on(&mut self, saved: &mut [Pick], from: &str, to: &str) {
        for pick in saved.iter_mut().chain(&mut self.draft) {
            if pick.id == from {
                to.clone_into(&mut pick.id);
            }
        }
    }
}

impl App {
    // A held touch still points at the previous card or the visitor keyboard.
    pub(crate) fn release_guest_press(&mut self, now: f64) {
        self.forget_finger(now);
        self.touch_up(now);
        self.stop_erase();
    }

    /// Whether the guest card or its signature keyboard covers the shelf.
    pub fn in_guestbook(&self) -> bool {
        self.panel == Panel::Guestbook
            || (self.panel == Panel::Name && self.naming == Naming::Visitor)
    }

    fn pick(&self) -> Option<&Pick> {
        self.book_page.draft.as_ref().or_else(|| self.prefs.guestbook.get(self.book_page.page))
    }
    pub(crate) fn visible_guest(&self) -> Option<&Pick> {
        if self.in_guestbook() { self.pick() } else { None }
    }
    pub(crate) fn refresh_guest_game(&mut self) {
        if self.in_guestbook() {
            self.book_page.game = self.pick().and_then(|p| self.index_of(&p.id));
            // Remove is the fallback on a missing card. Never carry that
            // action to a playable pick when paging or restoring a library.
            if self.book_page.game.is_some() && self.spot == Spot::Guest(Key::Remove) {
                self.spot = Spot::Guest(Key::Find);
            }
        }
    }
    fn pick_title(&self) -> &str {
        self.book_page
            .game
            .and_then(|i| self.names.get(i))
            .map_or("Game unavailable", String::as_str)
    }
    pub(crate) fn guest_caption(&self) -> (&str, &str) {
        match self.pick() {
            None => ("Guestbook", "Game picks from friends"),
            Some(p) => (self.pick_title(), NOTES[p.note].0),
        }
    }
    fn focus_card(&mut self) {
        self.refresh_guest_game();
        self.spot = if self.prefs.guestbook.is_empty() {
            Spot::Guest(Key::Add)
        } else if self.book_page.game.is_some() {
            Spot::Guest(Key::Find)
        } else {
            Spot::Guest(Key::Remove)
        };
    }
    pub(crate) fn open_guestbook(&mut self, now: f64) {
        self.book_page = Book::default();
        self.open_room(Panel::Guestbook, Spot::Guest(Key::Add), now);
        self.focus_card();
    }
    pub(crate) fn back_from_guestbook(&mut self, now: f64) {
        if self.book_page.removing || self.book_page.draft.is_some() {
            self.book_page.removing = false;
            self.book_page.draft = None;
            self.focus_card();
        } else {
            self.panel = Panel::Passport;
            self.spot = Spot::Guestbook;
            self.show(now);
        }
        self.animate(now, 0.2);
    }
    pub(crate) fn set_guest_name(&mut self, text: String) {
        if let Some(draft) = &mut self.book_page.draft {
            draft.name = signature(&text);
        }
    }
    fn turn_guest(&mut self, field: Field, next: bool, jump: usize, now: f64) {
        let book = &mut self.book_page;
        if let Some(draft) = &mut book.draft {
            match field {
                Field::Game if !self.games.is_empty() => {
                    let len = self.games.len();
                    let jump = if jump < len { jump } else { 1 };
                    let i = book.game.map_or(0, |i| step(i, len, next, jump));
                    book.game = Some(i);
                    draft.id = self.games[i].id.clone();
                }
                Field::Look => draft.style = step(draft.style, STYLES.len(), next, 1),
                Field::Note => draft.note = step(draft.note, NOTES.len(), next, 1),
                _ => return self.sound(Sound::Edge),
            }
        } else if field == Field::Card && !book.removing && self.prefs.guestbook.len() > 1 {
            book.page = step(book.page, self.prefs.guestbook.len(), next, 1);
            self.refresh_guest_game();
        } else {
            return self.sound(Sound::Edge);
        }
        self.sound(if field == Field::Note { Sound::Bubble } else { Sound::Slide });
        self.animate(now, 0.25);
    }
    pub(crate) fn guest_button(&mut self, button: Button, now: f64) -> bool {
        use Button::{L1, Left, R1, Right, Start};
        match (self.spot, button) {
            (Spot::Guest(Key::Turn(field, _)), Left | Right) => {
                self.spot = Spot::Guest(Key::Turn(field, button == Right));
                self.turn_guest(field, button == Right, 1, now);
            }
            (_, L1 | R1) if self.book_page.draft.is_some() => {
                self.turn_guest(Field::Game, button == R1, 10, now)
            }
            (_, L1 | R1) if !self.book_page.removing => {
                self.turn_guest(Field::Card, button == R1, 1, now)
            }
            (_, Start) if self.book_page.draft.is_some() => self.use_guest(Key::Save, now),
            _ => return false,
        }
        true
    }
    pub(crate) fn use_guest(&mut self, key: Key, now: f64) {
        let drafting = self.book_page.draft.is_some();
        let reading = !drafting && !self.book_page.removing;
        let room = self.prefs.guestbook.len() < LIMIT;
        let mut sound = Sound::Select;
        match key {
            Key::Turn(field, next) => return self.turn_guest(field, next, 1, now),
            Key::Add if reading && room => {
                let Some(i) = self.subject().or_else(|| (!self.games.is_empty()).then_some(0))
                else {
                    self.say("Add games to your library first.", now);
                    return self.sound(Sound::Edge);
                };
                self.book_page.game = Some(i);
                self.book_page.draft = Some(Pick {
                    id: self.games[i].id.clone(),
                    name: String::new(),
                    style: 0,
                    note: 0,
                });
                self.spot = Spot::Guest(Key::Turn(Field::Game, true));
                sound = Sound::Open;
            }
            Key::Name if drafting => {
                if let Some(p) = self.pick() {
                    return self.ask_name(Naming::Visitor, p.name.clone(), now);
                }
            }
            Key::Save if drafting && room => {
                let Some(p) = self.book_page.draft.as_ref() else { return };
                if self.book_page.game.is_none() || p.id.is_empty() || p.id.len() > 4096 {
                    self.say("Choose a game in your library.", now);
                    return self.sound(Sound::Edge);
                }
                self.prefs.guestbook.insert(0, p.clone());
                self.book_page = Book::default();
                self.focus_card();
                self.save();
                self.feel(Mood::Show(avatar::HOORAY), now);
                sound = Sound::Favorite;
            }
            Key::Find if reading => {
                let Some(id) =
                    self.pick().map(|p| p.id.clone()).filter(|id| self.index_of(id).is_some())
                else {
                    self.say("This game is missing from the library.", now);
                    return self.sound(Sound::Edge);
                };
                self.close_panel(now);
                self.reveal(&Filter::All, &id, now);
                self.art.prioritize_pick(&id);
                self.show(now);
            }
            Key::Remove if reading && self.pick().is_some() => {
                self.book_page.removing = true;
                self.spot = Spot::Guest(Key::Keep);
            }
            Key::Keep if self.book_page.removing => return self.leave_room(now),
            Key::Confirm if self.book_page.removing && self.pick().is_some() => {
                self.prefs.guestbook.remove(self.book_page.page);
                self.book_page.removing = false;
                self.book_page.page =
                    self.book_page.page.min(self.prefs.guestbook.len().saturating_sub(1));
                self.focus_card();
                self.save();
                sound = Sound::Back;
            }
            _ => return self.sound(Sound::Edge),
        }
        self.sound(sound);
        self.animate(now, 0.35);
    }
}

pub(crate) fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326., 12., 80., 32.), Spot::Back)];
    let mut add = |x, y, w, h, key| all.push((at(x, y, w, h), Spot::Guest(key)));
    if app.book_page.draft.is_some() {
        add(16., 56., 386., 41., Key::Name);
        for (i, field) in [Field::Game, Field::Look, Field::Note].into_iter().enumerate() {
            let y = 107. + i as f32 * 56.;
            add(16., y, 193., 47., Key::Turn(field, false));
            add(209., y, 193., 47., Key::Turn(field, true));
        }
        add(110., 297., 198., 43., Key::Save);
    } else if app.book_page.removing {
        add(34., 292., 170., 43., Key::Keep);
        add(214., 292., 170., 43., Key::Confirm);
    } else if app.prefs.guestbook.is_empty() {
        add(104., 284., 210., 45., Key::Add);
    } else {
        if app.prefs.guestbook.len() > 1 {
            add(18., 233., 58., 36., Key::Turn(Field::Card, false));
            add(342., 233., 58., 36., Key::Turn(Field::Card, true));
        }
        add(16., 294., 96., 42., Key::Remove);
        if app.prefs.guestbook.len() < LIMIT {
            add(120., 294., 144., 42., Key::Add);
        }
        add(272., 294., 130., 42., Key::Find);
    }
    all
}

pub(crate) fn pair(
    app: &App,
    p: &mut Painter,
    pick: &Pick,
    (left, top): (f32, f32),
    u: f32,
    came: f32,
    now: f64,
) {
    if came <= 0. {
        return;
    }
    let scale = (p.stage.w / (412. * u)).min(1.);
    let mid = left + 350.55;
    let high = 214. * came * scale;
    let still = app.prefs.reduced_motion || app.prefs.motion == Motion::Still;
    let wave = if still { 0. } else { (now * 2.4).sin() as f32 };
    let heart = (27. + 2. * wave) * came * scale;
    p.icon(
        &data::LINE_HEART,
        Rect::new((mid - heart / 2.) * u, (top + 77.) * u, heart * u, heart * u),
        HEART,
    );
    for (x, guest) in [(mid - 82. * scale, false), (mid + 82. * scale, true)] {
        let area = Rect::new((x - high / 2.) * u, (top + 281. - high) * u, high * u, high * u);
        if guest {
            let pose = Pose {
                yaw: -0.19,
                stance: STANCES[NOTES[pick.note].1].1,
                breath: wave * 0.75,
                sway: wave,
                ..Pose::default()
            };
            let own = look(pick.style);
            let view = avatar::seen(&own, area, &pose);
            crate::profile::shadow(p, area, view, avatar::footprint(&own, &pose, view), came);
            p.figure(&own, true, area, pose);
        } else {
            let mut pose = app.alive(STANCES[avatar::HELLO].1, now);
            pose.yaw += 0.19 + app.life.spin.turned(now)[0];
            let own = &app.prefs.look;
            let view = avatar::seen(own, area, &pose);
            crate::profile::shadow(p, area, view, avatar::footprint(own, &pose, view), came);
            app.stands(lively::Spot::Stage, (came > 0.9).then_some((area, view)));
            p.figure(own, true, area, pose);
        }
    }
}

fn portrait(p: &mut Painter, rect: Rect, style: usize, pose: usize) {
    let r = rect.w / 2.;
    let tint = Color::hex(avatar::SHIRTS[STYLES[style].1[0] as usize]);
    p.fill(rect.inset(-r * 0.07), r * 1.07, Color::WHITE);
    p.gradient(rect, r, tint.mix(Color::WHITE, 0.63), tint);
    p.figure(
        &look(style),
        false,
        rect,
        Pose { close: 0.92, round: true, stance: STANCES[pose].1, ..Pose::default() },
    );
}

pub(crate) fn draw(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
) {
    use Align::{Center, Left, Right};
    let (c, t) = (desk.c, desk.t);
    let at = |a: f32, b: f32, w: f32, h: f32| Rect::new(x + a * c, y + b * c, w * c, h * c);
    let book = &app.book_page;
    let count = app.prefs.guestbook.len();
    let title = if book.draft.is_some() { "Leave a pick" } else { "Guestbook" };
    p.text_fit(18. * c, at(16., 9., 204., 37.), Left, t.ink, title);
    if let Some(draft) = &book.draft {
        let rows = [
            ("Name", draft.signed_by(), None),
            ("Game", app.pick_title(), Some(Field::Game)),
            ("Look", STYLES[draft.style].0, Some(Field::Look)),
            ("Note", NOTES[draft.note].0, Some(Field::Note)),
        ];
        for (row, (label, text, field)) in rows.into_iter().enumerate() {
            let rect = if row == 0 {
                at(16., 56., 386., 41.)
            } else {
                at(16., 51. + 56. * row as f32, 386., 47.)
            };
            let near = field.map_or_else(
                || desk.near(Spot::Guest(Key::Name)),
                |f| {
                    desk.near(Spot::Guest(Key::Turn(f, false)))
                        .max(desk.near(Spot::Guest(Key::Turn(f, true))))
                },
            );
            desk.ring(p, rect, 14. * c, near);
            p.fill(rect, 14. * c, t.panel.mix(t.chosen(), near));
            p.stroke(rect, 14. * c, c, t.edge.mix(t.cursor, near));
            let line = |a: f32, w: f32| Rect::new(x + c * a, rect.y, w * c, rect.h);
            p.quiet_fit(12. * c, line(31., 53.), Left, t.muted, label);
            if field.is_some() {
                for (side, icon) in [(88., &data::LINE_PREV), (360., &data::LINE_NEXT)] {
                    desk.icon(p, line(side, 30.), icon, 15., t.ink);
                }
                if field == Some(Field::Game)
                    && let Some(i) = book.game
                    && let Some(game) = app.games.get(i)
                {
                    p.text_fit(14. * c, at(120., 109., 238., 23.), Center, t.ink, text);
                    let system = format!("{}   ·   {} of {}", game.system, i + 1, app.games.len());
                    p.quiet_fit(10.5 * c, at(120., 131., 238., 18.), Center, t.muted, &system);
                } else {
                    p.text_fit(14. * c, line(120., 238.), Center, t.ink, text);
                }
            } else {
                p.text_fit(14. * c, line(112., 252.), Center, t.ink, text);
                p.quiet_fit(11.5 * c, line(342., 43.), Right, t.muted, "Edit");
            }
        }
        let helper =
            if app.games.len() > 10 { "L / R skips ten games" } else { "Tap the arrows to choose" };
        p.quiet_fit(11. * c, at(16., 268., 386., 24.), Center, t.muted, helper);
    } else {
        let empty = app.pick().is_none();
        let card = at(16., 57., 386., if empty { 205. } else { 158. });
        p.soft(card.offset(0., 3. * c), 21. * c, 6. * c, SHADOW.alpha(0.14));
        p.gradient(card, 21. * c, t.panel.mix(t.accent, 0.12), t.panel);
        p.stroke(card, 21. * c, c, t.edge);
        if let Some(pick) = app.pick() {
            portrait(p, at(39., 84., 98., 98.), pick.style, NOTES[pick.note].1);
            for dot in 0..16 {
                p.fill(at(156., 75. + 7.8 * dot as f32, 1.4, 3.9), 0.7 * c, t.edge);
            }
            p.quiet_fit(
                12. * c,
                at(175., 71., 190., 25.),
                Left,
                t.muted,
                &format!("From {}", pick.signed_by()),
            );
            p.text_fit(17. * c, at(175., 99., 211., 34.), Left, t.ink, app.pick_title());
            p.text_fit(13. * c, at(175., 135., 211., 26.), Left, t.ink, NOTES[pick.note].0);
            if let Some(game) = book.game.and_then(|i| app.games.get(i)) {
                p.quiet_fit(11. * c, at(175., 169., 207., 23.), Left, t.muted, &game.system);
            }
            desk.icon(p, at(367., 72., 19., 20.), &data::LINE_HEART, 16., HEART);
            let status = if book.removing {
                "Remove this pick?".to_string()
            } else {
                format!("Pick {} of {count}", book.page + 1)
            };
            p.text_fit(14. * c, at(78., 230., 262., 40.), Center, t.ink, &status);
            if count == LIMIT && !book.removing {
                p.quiet_fit(11. * c, at(116., 290., 152., 50.), Center, t.muted, "Guestbook full");
            }
        } else {
            portrait(p, at(96., 101., 68., 68.), 1, avatar::TADA);
            portrait(p, at(254., 101., 68., 68.), 2, avatar::LAUGHING);
            portrait(p, at(164., 74., 90., 90.), 0, avatar::HELLO);
            for (a, b, r) in [(70., 113., 5.), (84., 92., 3.), (339., 102., 4.), (356., 127., 6.)] {
                p.diamond((x + a * c, y + b * c), r * c, Color::hex(0xf3b530));
            }
            p.text_fit(17. * c, at(28., 178., 362., 32.), Center, t.ink, "Pass it to a friend");
            let prompt = if app.games.is_empty() {
                "Add a game to your library to get started."
            } else {
                "Let them pick a game for you to try."
            };
            p.quiet_fit(13. * c, at(26., 211., 366., 26.), Center, t.muted, prompt);
            p.quiet_fit(11. * c, at(24., 332., 370., 26.), Center, t.muted, "Saved on this device");
        }
    }
    for &(rect, spot) in spots {
        let Spot::Guest(key) = spot else {
            desk.back(p, rect);
            continue;
        };
        let (label, primary) = match key {
            Key::Turn(Field::Card, next) => {
                let ink = desk.key(p, rect, spot, false);
                desk.icon(
                    p,
                    rect,
                    if next { &data::LINE_NEXT } else { &data::LINE_PREV },
                    16.,
                    ink,
                );
                continue;
            }
            Key::Add => ("Leave a pick", count == 0 && !app.games.is_empty()),
            Key::Save => ("Save pick", book.game.is_some()),
            Key::Find if book.game.is_none() => ("Unavailable", false),
            Key::Find => ("Find game", true),
            Key::Remove => ("Remove", false),
            Key::Confirm => ("Remove", false),
            Key::Keep => ("Keep", true),
            _ => continue,
        };
        let ink = desk.key(p, rect, spot, primary);
        p.text_fit(13.5 * c, rect, Center, ink, label);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::{Prefs, Session};
    use crate::text::Fonts;
    use Button::*;
    use cartigan_core::game::Game;

    fn game(id: &str) -> Game {
        Game { id: id.to_owned(), title: id.to_owned(), system: "SNES".into(), ..Game::default() }
    }
    fn setup() -> App {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.set_games(vec![game("Cedar"), game("Robin"), game("Willow")], 0.);
        app
    }
    fn tap(app: &mut App, buttons: &[Button]) {
        for &button in buttons {
            app.button(button, 2.);
            app.button_up(button, 2.);
            app.finish_bounce(2.);
        }
    }
    #[test]
    fn a_new_banner_can_load_its_icon_over_the_guestbook() {
        use crate::Screen;
        use crate::art::Source;
        use crate::notices::Notice;

        let mut app = setup();
        app.prefs.banners = true;
        app.set_notices(true, vec![], 0.);
        app.cover(0, true);
        app.open_guestbook(1.);
        let notice = Notice { key: "1".into(), package: "test.one".into(), ..Notice::default() };
        app.set_notices(true, vec![notice], 2.);
        let mut upper = Painter::new(app.fonts.clone());
        app.tick(2.5);
        app.draw(Screen::Upper, &mut upper, 2.5);
        assert_eq!(app.next_picture().unwrap().source, Source::App("test.one".into()));
        assert!(app.next_picture().is_none());
        let next = Notice { key: "2".into(), package: "test.two".into(), ..Notice::default() };
        app.set_notices(true, vec![next], 3.);
        app.tick(3.5);
        app.draw(Screen::Upper, &mut upper, 3.5);
        app.tick(10.);
        assert!(app.next_picture().is_none(), "a late worker skips an expired banner");
        app.back_from_guestbook(10.);
        assert_eq!(app.next_picture().unwrap().source, Source::App("test.two".into()));
    }

    #[test]
    fn hidden_covers_wait_through_signing_then_resume_on_back_or_find() {
        for find in [false, true] {
            let mut app = setup();
            app.cover(1, true);
            app.cover(0, false);
            app.open_guestbook(1.);
            assert!(app.next_picture().is_none());
            tap(&mut app, &[A, Right, Up, A]);
            assert_eq!(app.panel, Panel::Name);
            assert!(app.next_picture().is_none());
            app.finish_name(2.);
            tap(&mut app, &[Down, Down, Down, Down, A]);
            assert_eq!(app.panel, Panel::Guestbook);
            assert!(app.next_picture().is_none());
            tap(&mut app, &[if find { A } else { B }]);
            assert_eq!(app.panel, if find { Panel::Closed } else { Panel::Passport });
            let order = [app.next_picture().unwrap().key, app.next_picture().unwrap().key];
            let mut expected = ["small:Cedar", "large:Robin"];
            if find {
                assert_eq!(app.game_name(), "Robin");
                expected.reverse();
            }
            assert_eq!(order, expected);
            assert!(app.next_picture().is_none());
        }
    }

    #[test]
    fn a_guest_can_sign_save_and_reveal_a_game_without_starting_it() {
        let mut app = setup();
        tap(&mut app, &[X, Right, Right, A, Down, Down, A]);
        assert_eq!(app.panel, Panel::Guestbook);
        tap(&mut app, &[A, Right, Up, A]);
        assert_eq!(app.panel, Panel::Name);
        app.draft = " Ira ".into();
        app.finish_name(2.);
        assert!(app.prefs.guestbook.is_empty());
        tap(&mut app, &[Down, Down, Right, Down, Left, Down, A]);
        let p = &app.prefs.guestbook[0];
        assert_eq!((p.name.as_str(), p.style, p.note), ("Ira", 1, NOTES.len() - 1));
        assert_eq!(p.id, "Robin");
        assert!(app.prefs.nickname.is_empty());
        let restored = Prefs::parse(&serde_json::to_string(&app.prefs).unwrap()).unwrap();
        assert_eq!(restored.guestbook, app.prefs.guestbook);
        app.set_games(vec![game("Ash"), game("Cedar"), game("Robin")], 3.);
        assert_eq!(app.pick_title(), "Robin");
        app.prefs.session = Some(Session {
            id: "Cedar".into(),
            since: None,
            played: 12.,
            player: None,
            disc: None,
            boot: 1,
            kept: 0,
        });
        let session = app.prefs.session.clone();
        tap(&mut app, &[A]);
        assert_eq!(app.panel, Panel::Closed);
        assert_eq!(app.game_name(), "Robin");
        assert_eq!(app.prefs.session, session);
        assert!(app.prefs.play_seconds.is_empty());
    }
    #[test]
    fn back_discards_only_the_draft_and_delete_requires_confirmation() {
        let mut app = setup();
        app.open_guestbook(1.);
        tap(&mut app, &[A, Start]);
        let old = app.prefs.guestbook.clone();
        assert_eq!(old.len(), 1);
        tap(&mut app, &[Left, A, Right, B]);
        assert_eq!(app.prefs.guestbook, old);
        assert!(app.book_page.draft.is_none());
        tap(&mut app, &[Left, Left, A, A]);
        assert_eq!(app.prefs.guestbook, old);
        tap(&mut app, &[Left, Left, A, B]);
        assert_eq!(app.prefs.guestbook, old);
        tap(&mut app, &[Left, Left, A, Right, A, B]);
        assert!(app.prefs.guestbook.is_empty());
        assert_eq!((app.panel, app.spot), (Panel::Passport, Spot::Guestbook));
    }
    #[test]
    fn paging_from_a_missing_pick_makes_the_next_game_one_press_away() {
        let mut app = setup();
        app.open_guestbook(1.);
        tap(&mut app, &[A, Start, Left, A, Right, Start]);
        assert_eq!(app.prefs.guestbook[0].id, "Robin");
        app.set_games(vec![game("Cedar")], 2.);
        app.open_guestbook(2.);
        assert_eq!(app.spot, Spot::Guest(Key::Remove));
        tap(&mut app, &[R1, A]);
        assert_eq!(app.panel, Panel::Closed);
        assert_eq!(app.game_name(), "Cedar");
        assert_eq!(app.prefs.guestbook.len(), 2);
    }
    #[test]
    fn missing_picks_do_not_fall_back_to_unrelated_games() {
        let mut app = setup();
        app.open_guestbook(1.);
        tap(&mut app, &[A]);
        app.set_games(vec![], 3.);
        app.use_guest(Key::Save, 4.);
        assert!(app.prefs.guestbook.is_empty());
        app.set_games(vec![game("Robin")], 5.);
        tap(&mut app, &[Right, Start]);
        assert_eq!(app.prefs.guestbook[0].id, "Robin");
        app.set_games(vec![game("Cedar")], 6.);
        app.use_guest(Key::Find, 7.);
        assert_eq!(app.panel, Panel::Guestbook);
        assert!(app.book_page.game.is_none());
        app.open_guestbook(7.);
        assert_eq!(app.spot, Spot::Guest(Key::Remove));
        app.set_games(vec![game("Robin")], 8.);
        assert_eq!(app.spot, Spot::Guest(Key::Find));
        assert_eq!(app.pick_title(), "Robin");
    }
    #[test]
    fn saved_and_unsigned_picks_follow_the_first_disc_after_a_rescan() {
        let disc = |i: usize| Game {
            id: format!("disc{i}"),
            system: "PS1".into(),
            title: format!("Far Shore (Disc {i})"),
            path: format!("psx/Far Shore (Disc {i}).cue"),
            ..Game::default()
        };
        let mut app = setup();
        app.set_games(vec![disc(2)], 1.);
        app.open_guestbook(1.);
        tap(&mut app, &[A, Start, Left, A]);
        assert_eq!(app.book_page.draft.as_ref().unwrap().id, "disc2");
        app.set_games(vec![disc(1), disc(2)], 3.);
        assert_eq!(app.prefs.guestbook[0].id, "disc1");
        assert_eq!(app.book_page.draft.as_ref().unwrap().id, "disc1");
        assert_eq!(app.book_page.game, Some(0));
    }

    #[test]
    fn controller_input_cancels_a_finger_on_the_old_card_or_guest_keyboard() {
        use crate::app::{Screen, Touch};
        let mut app = setup();
        app.open_guestbook(1.);
        tap(&mut app, &[A, Up, A]);
        let (x, y) = crate::layout::key(&app, 1, 2).center();
        app.touch(Screen::Lower, Touch::Down, x, y, 2.);
        tap(&mut app, &[B]);
        app.touch(Screen::Lower, Touch::Up, x, y, 2.2);
        assert!(app.prefs.notes.is_empty());
        tap(&mut app, &[Start, Left, A, Right, Start, Left, Left, A]);
        assert!(app.book_page.removing);
        let (x, y) = crate::rooms::spots(&app)
            .iter()
            .find(|(_, s)| *s == Spot::Guest(Key::Confirm))
            .unwrap()
            .0
            .center();
        let saved = app.prefs.guestbook.clone();
        assert_eq!(saved.len(), 2);
        app.touch(Screen::Lower, Touch::Down, x, y, 3.);
        tap(&mut app, &[B, R1, Left, Left, A]);
        assert_eq!(app.book_page.page, 1);
        assert!(app.book_page.removing);
        app.touch(Screen::Lower, Touch::Up, x, y, 3.2);
        assert_eq!(app.prefs.guestbook, saved);
        assert_eq!(app.spot, Spot::Guest(Key::Keep));
    }

    #[test]
    fn tracks_cards_by_id_and_never_silently_evicts() {
        let mut app = setup();
        app.open_guestbook(1.);
        for index in 0..LIMIT {
            app.use_guest(Key::Add, 1.);
            app.set_guest_name(index.to_string());
            app.use_guest(Key::Save, 2.);
        }
        let full = app.prefs.guestbook.clone();
        app.use_guest(Key::Add, 3.);
        assert!(app.book_page.draft.is_none());
        assert_eq!(app.prefs.guestbook, full);
        tap(&mut app, &[L1]);
        assert_eq!(app.pick().unwrap().name, "0");
        tap(&mut app, &[R1]);
        assert_eq!(app.pick().unwrap().name, (LIMIT - 1).to_string());
        app.use_guest(Key::Remove, 4.);
        app.use_guest(Key::Confirm, 5.);
        assert_eq!(app.prefs.guestbook, &full[1..]);
    }
    #[test]
    fn malformed_and_oversized_cards_cannot_break_a_profile() {
        let valid =
            serde_json::json!({"id":"one","name":"  x\n12345678901234567890","style":4,"note":0});
        let mut list = vec![
            serde_json::Value::Null,
            serde_json::json!({"id":"x","name":"","style":99,"note":0}),
        ];
        list.extend(vec![valid; 40]);
        let prefs =
            Prefs::parse(&serde_json::json!({"nickname":"Sam","guestbook":list}).to_string())
                .unwrap();
        assert_eq!(prefs.nickname, "Sam");
        assert_eq!(prefs.guestbook.len(), LIMIT);
        assert!(prefs.guestbook.iter().all(|p| p.name == "x12345678901234567"));
        assert!(Prefs::parse(r#"{"guestbook":false}"#).unwrap().guestbook.is_empty());
        assert!(!serde_json::to_string(&Prefs::default()).unwrap().contains("guestbook"));
        for i in 0..STYLES.len() {
            assert_eq!(avatar::sane(&look(i)), look(i));
        }
    }
}

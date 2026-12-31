//! The lower screen while a game runs above: the game floats in light of its own colors, a clock
//! rolls, cards about it take turns, and a finger can play with all of it. After a while it settles
//! into the dark, and it never runs faster than it has to, because the game comes first.

use std::collections::BTreeSet;
use std::f32::consts::TAU;

use cartigan_core::titles;

use crate::app::{App, Panel, PlayTool, Screen, View, beat, duration};
use crate::art::Source;
use crate::audio::Sound;
use crate::cabinet;
use crate::follow;
use crate::geometry::Rect;
use crate::hub;
use crate::layout::{self, Action};
use crate::paint::{ART_CELL, Align, Painter};
use crate::prefs::Motion;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::spin::Spin;
use crate::stage;
use crate::theme::{Color, Theme, ThemeName};
use crate::trophies::Badge;
use crate::tween::{ease_back, ease_in_out, ease_out, mix, swing};

/// Pictures each second while the panel is lit, and once it settled. A finger gets every one that
/// the screen can show.
const LIT: f64 = 1.0 / 60.0;
const RESTING: f64 = 1.0 / 30.0;
/// Nobody looks after this many seconds in the dark, so then one picture a second is enough and the
/// game has the device to itself.
const RESTS: f64 = 90.0;
const ASLEEP: f64 = 1.0;
/// Seconds that it takes to settle.
const SETTLES: f64 = 1.8;
/// Seconds that a card stays, and that the next one takes to come.
const CARD: f64 = 9.0;
const TURNS: f32 = 0.55;
/// The head of the card about [`follow`].
const LIVE: &str = "See your game live here";
/// Size of the text on a card, its lines, and how many cards the description gets at most.
const TEXT: f32 = 11.4;
const ROWS: usize = 3;
const PARTS: usize = 6;
/// Seconds that a ring on the water lasts.
const RIPPLE: f32 = 1.6;
const SPARKS: usize = 16;
/// Seconds between two looks for new badges.
const LOOKS: f64 = 90.0;
/// How many of the missing badges are shown.
const NEXT: usize = 3;
/// Seconds that a new badge has the screen.
const PARTY: f64 = 7.0;
/// Middle and size of the floating game.
const PIECE: (f32, f32, f32) = (98.0, 121.0, 142.0);

#[derive(Debug)]
pub struct Companion {
    /// When the game began, or the panel came back to it.
    pub(crate) since: f64,
    pub(crate) spin: Spin,
    /// Where fingers touched the water, and when.
    ripples: Vec<(f32, f32, f64)>,
    /// Which card shows, and when it came.
    card: usize,
    turned: f64,
    /// When RetroAchievements was asked last about the game.
    looked: Option<f64>,
    /// Which of its badges were there then.
    had: Option<BTreeSet<(String, Option<String>)>>,
    /// The badge that was unlocked just now.
    party: Option<(Badge, f64)>,
    /// How dark the panel was when it began.
    dark: f32,
    /// Whether the card about RetroArch's touch controls is one of them.
    pub(crate) overlay: bool,
}

impl Default for Companion {
    fn default() -> Self {
        Self {
            since: 0.0,
            spin: Spin::new(0.0, [0.0; 3]),
            ripples: Vec::new(),
            card: 0,
            turned: 0.0,
            looked: None,
            had: None,
            party: None,
            dark: 0.0,
            overlay: false,
        }
    }
}

/// The head of the card about RetroArch's touch controls on this screen.
const OVERLAY: &str = "RetroArch's touch controls";
/// For how many starts of RetroArch games that card is one of them. Coming back to a game
/// isn't a start.
pub(crate) const OVERLAY_TIPS: u8 = 3;

/// One of the cards that take turns.
struct Card {
    icon: &'static Skin,
    head: String,
    text: String,
    /// Badges to show instead of the icon, and which of them the text is about.
    badges: Vec<(Option<String>, bool)>,
    /// A picture from the game to show instead of the icon.
    still: Option<String>,
}

/// Where a button is. The last one ejects, and is a wide key.
pub fn tool(app: &App, index: usize) -> Rect {
    let ((w, h), c) = (app.size(Screen::Lower), layout::lower(app));
    let count = app.play_tools().len();
    let y = h - 57.0 * c;
    if index + 1 == count {
        return Rect::new(w - 122.0 * c, y - 1.0 * c, 108.0 * c, 40.0 * c);
    }
    let step = ((w - 140.0 * c) / (count - 1) as f32).min(56.0 * c);
    Rect::new(8.0 * c + index as f32 * step, y - 2.0 * c, step, 54.0 * c)
}

/// What a finger turns: the card, or the map where there is one, which then shows more or less.
pub(crate) fn turning_place(app: &App) -> Rect {
    if app.follows() { follow::map_place(app, 0.0) } else { card_place(app) }
}

pub fn card_place(app: &App) -> Rect {
    let ((w, h), c) = (app.size(Screen::Lower), layout::lower(app));
    Rect::new(14.0 * c, h - 141.0 * c, w - 28.0 * c, 70.0 * c)
}

impl App {
    /// The heads of the cards that take turns below the game that plays.
    pub fn companion_heads(&self, now: f64) -> Vec<String> {
        let Some(index) = self.session_game() else { return Vec::new() };
        self.cards(index, now).into_iter().map(|card| card.head).collect()
    }

    /// The middle of this tool on the lower screen while a game plays, if it is there.
    pub fn play_tool_middle(&self, tool: PlayTool) -> Option<(f32, f32)> {
        let index = self.play_tools().iter().position(|has| *has == tool)?;
        Some(self::tool(self, index).center())
    }

    /// Whether the panel of a running game shows, and nothing else is on it.
    pub(crate) fn accompanies(&self) -> bool {
        self.view == View::Playing && self.panel == Panel::Closed
    }

    pub(crate) fn begin_company(&mut self, now: f64) {
        self.companion = Companion {
            since: now,
            turned: now,
            spin: Spin::new(now, [0.0; 3]),
            overlay: self.overlay_due,
            ..Companion::default()
        };
    }

    /// 0 while the panel is lit, and 1 once it settled into the dark.
    pub(crate) fn settled_by(&self, now: f64) -> f32 {
        if self.dim(now) < 1.0 {
            // The celebration comes straight out of the dark, and the panel lights up behind it.
            let came = self.companion.party.as_ref().map_or(1.0, |(_, at)| (now - at) as f32 / 1.2);
            if self.prefs.reduced_motion {
                return 0.0;
            }
            return self.companion.dark * (1.0 - ease_in_out(came.clamp(0.0, 1.0)));
        }
        let time = (now - self.last_input - self.dim_after()) / SETTLES;
        if self.prefs.reduced_motion { 1.0 } else { ease_in_out((time as f32).clamp(0.0, 1.0)) }
    }

    /// How far the floating came to rest in the dark, from 0 to 1.
    fn rested_by(&self, now: f64) -> f32 {
        if self.dim(now) < 1.0 {
            return 0.0;
        }
        let time = now - self.last_input - self.dim_after() - RESTS + 12.0;
        ease_in_out((time as f32 / 12.0).clamp(0.0, 1.0))
    }

    /// When the panel needs its next picture, if it moves at all.
    pub(crate) fn company_wake(&self, now: f64) -> Option<f64> {
        let shown = self.accompanies() || self.view == View::Playing && self.dim(now) >= 1.0;
        if shown && self.follow_shown(now) >= 1.0 && self.companion.party.is_none() {
            let settles = self.last_input + self.dim_after();
            let dims = self.prefs.dim_while_playing;
            if self.settled_by(now) >= 1.0 && self.prefs.black_when_dim {
                return None;
            }
            if dims && !self.prefs.reduced_motion && (settles..settles + SETTLES).contains(&now) {
                return Some(now);
            }
            return Some(self.follow_wake(now, dims.then_some(settles)));
        }
        if !shown || self.prefs.reduced_motion {
            return None;
        }
        let settled = self.settled_by(now) >= 1.0;
        if !settled && self.dim(now) >= 1.0 {
            return Some(beat(now, LIT));
        }
        if settled && self.prefs.black_when_dim {
            return None;
        }
        // A finger just let go, so what it moved gets every picture.
        let lively = self.companion.spin.is_moving(now) || !self.companion.ripples.is_empty();
        let step = match (settled, lively) {
            (true, _) if self.rested_by(now) >= 1.0 => ASLEEP,
            (true, _) => RESTING,
            (_, true) => return Some(now),
            _ => LIT,
        };
        (self.prefs.waves || self.prefs.motion != Motion::Still).then(|| beat(now, step))
    }

    /// A finger on the water, or on the game.
    pub(crate) fn touch_company(&mut self, x: f32, y: f32, now: f64) {
        if self.follows() {
            return;
        }
        let c = layout::lower(self);
        if (x - PIECE.0 * c).hypot(y - PIECE.1 * c) < 0.6 * PIECE.2 * c {
            self.companion.spin.hold(now);
        }
        self.ripple(x, y, now);
    }

    /// A finger ends the celebration early. Returns whether there was one.
    pub(crate) fn end_party(&mut self) -> bool {
        self.companion.party.take().is_some()
    }

    pub(crate) fn let_go_of_company(&mut self, now: f64) {
        if self.prefs.reduced_motion {
            // Nothing draws on the way back, so it doesn't travel.
            self.companion.spin = Spin::new(now, [0.0; 3]);
        } else {
            self.companion.spin.release(true, now);
        }
    }

    /// The finger turns the game, or draws on the water.
    pub(crate) fn drag_company(&mut self, (dx, dy): (f32, f32), now: f64) {
        if self.follows() {
            return self.drag_follow((dx, dy), now);
        }
        let (w, _) = self.size(Screen::Lower);
        self.companion.spin.drag([dx / w * 5.0, dy / w * 4.0], now);
        self.animate_screen(Screen::Lower, now, 0.02);
    }

    fn ripple(&mut self, x: f32, y: f32, now: f64) {
        if self.prefs.reduced_motion {
            return;
        }
        self.companion.ripples.retain(|(_, _, at)| now - at < f64::from(RIPPLE));
        if self.companion.ripples.len() < 6 {
            self.companion.ripples.push((x, y, now));
        }
    }

    pub(crate) fn turn_card(&mut self, now: f64) {
        if self.follows_map() {
            self.sound(Sound::Slide);
            return self.zoom_follow(now);
        }
        if self.follows() || self.follow_small(now) > 0.0 {
            return;
        }
        self.companion.card += 1;
        self.companion.turned = now;
        self.sound(Sound::Slide);
        self.animate(now, 0.7);
    }

    /// The running game at RetroAchievements, if the player has it there.
    fn company_id(&self) -> Option<u32> {
        let name = titles::key(&self.names[self.session_game()?]);
        let game = self.trophies.games.iter().find(|game| titles::key(&game.title) == name)?;
        Some(game.id)
    }

    /// Looks for badges now and then, but only for a player who signed in.
    pub(crate) fn keep_company(&mut self, now: f64) {
        if self.say_follow_hint(now) {
            (self.companion.card, self.companion.turned) = (0, now);
        }
        self.companion.ripples.retain(|(_, _, at)| now - at < f64::from(RIPPLE));
        if self.companion.party.as_ref().is_some_and(|(_, at)| now - at > PARTY) {
            self.companion.party = None;
        }
        if self.view != View::Playing || self.asleep || !self.signed_in() {
            return;
        }
        // A game that the player never played there is worth fewer questions.
        let every = if self.company_id().is_some() { LOOKS } else { 4.0 * LOOKS };
        let due = self.companion.looked.is_none_or(|at| !(0.0..every).contains(&(now - at)));
        if !due {
            return;
        }
        self.companion.looked = Some(now);
        match self.company_id() {
            Some(game) => self.ask_badges(game),
            None => self.ask_trophies(now),
        }
    }

    /// The badges of the running game came. One more than before is worth a party.
    pub(crate) fn company_badges(&mut self, game: u32, now: f64) {
        if self.view != View::Playing || self.company_id() != Some(game) {
            return;
        }
        let badges = self.badges_of(game);
        let got: Vec<_> = badges.iter().filter(|badge| badge.day.is_some()).cloned().collect();
        let had = self.companion.had.replace(got.iter().map(name_of).collect());
        let new = had.and_then(|had| got.into_iter().find(|badge| !had.contains(&name_of(badge))));
        let next = badges_missing(self.badges_of(game)).take(NEXT);
        let wanted = new.iter().chain(next).filter_map(|badge| badge.picture.clone()).collect();
        self.want_pictures(wanted, now);
        if let Some(badge) = new {
            self.companion.dark = self.settled_by(now);
            self.companion.party = Some((badge, now));
            // A dark panel lights up for it.
            self.last_input = now;
            self.sound(Sound::Welcome);
            self.life.won = true;
            self.animate(now, PARTY);
        }
    }

    /// The first questions are answered, so the game may be known now.
    pub(crate) fn company_known(&mut self, now: f64) {
        if self.view == View::Playing && self.companion.had.is_none() && !self.is_asking_badges() {
            if let Some(game) = self.company_id() {
                self.companion.looked = Some(now);
                self.ask_badges(game);
            }
        }
    }

    fn cards(&self, index: usize, now: f64) -> Vec<Card> {
        let mut cards = Vec::new();
        let mut card = |icon, head: String, text: String| {
            if !text.trim().is_empty() {
                cards.push(Card { icon, head, text, badges: Vec::new(), still: None });
            }
        };
        let game = &self.games[index];
        let tip = self.follow_tip(now);
        if let Some((true, text)) = tip {
            card(&data::LINE_WINDOWS, LIVE.into(), text.into());
        }
        if let Some(note) = self.prefs.notes.get(&game.id) {
            let line = note.lines().find(|line| !line.trim().is_empty()).unwrap_or("");
            card(&data::LINE_NOTE, "Your note".into(), line.into());
        }
        let week: u64 = (0..7)
            .filter_map(|ago| self.prefs.diary.get(&(self.status.day - ago))?.get(&game.id))
            .copied()
            .sum();
        let session = self.prefs.session.as_ref().map_or(0.0, |session| session.played);
        // The diary has what was played before the last pause.
        let session = (self.session_seconds(now) - session).max(0.0) as u64;
        if let Some(time) = duration(week.saturating_add(session)).filter(|_| week > 600) {
            card(&data::LINE_CLOCK, "This week".into(), format!("{time} with this game"));
        }
        // A few lines at a time, so there is something new to read.
        let c = layout::lower(self);
        let room =
            card_place(self).w - if self.stills_of(index).is_empty() { 82.0 } else { 105.0 } * c;
        for part in self.pieces(index, (TEXT * c, room), ROWS).into_iter().take(PARTS) {
            card(&data::LINE_ALL, "About the game".into(), part);
        }
        let facts = [self.developer_of(index), self.year_of(index), self.genre_of(index)];
        let facts: Vec<&str> = facts.into_iter().flatten().collect();
        card(&data::LINE_MEDIA, "Made by".into(), facts.join(", "));
        let liked = self.rating_of(index).map(|share| format!("{share}% of its players like it"));
        let more: Vec<String> = self.players_of(index).into_iter().chain(liked).collect();
        card(&data::LINE_USER, "Good to know".into(), more.join(". "));
        // Everything about the game itself comes with a picture from it, each with another one.
        let stills = self.stills_of(index);
        if !stills.is_empty() {
            let yours = |card: &Card| {
                matches!(card.head.as_str(), LIVE | "Your note" | "This week" | OVERLAY)
            };
            let own = cards.iter_mut().filter(|card| !yours(card));
            for (place, card) in own.enumerate() {
                card.still = Some(stills[place % stills.len()].uri.clone());
            }
        }
        if let Some(id) = self.company_id() {
            let badges = self.badges_of(id);
            let missing: Vec<_> = badges_missing(badges).collect();
            let got = badges.len() - missing.len();
            for (place, badge) in missing.iter().take(NEXT).enumerate().rev() {
                let row = missing.iter().take(NEXT).enumerate();
                let next = Card {
                    icon: &data::LINE_TROPHY,
                    head: format!("Next up, {got} of {}", badges.len()),
                    text: format!("{}: {}", badge.title, badge.about),
                    badges: row.map(|(at, badge)| (badge.picture.clone(), at == place)).collect(),
                    still: None,
                };
                // They take turns with the rest.
                cards.insert((2 * place).min(cards.len()), next);
            }
        }
        if self.companion.overlay {
            let text = "If its touch controls cover this screen: Settings, On-Screen Display, \
                        On-Screen Overlay, Hide Overlay When Controller Connected.";
            let (icon, head) = (&data::LINE_GAMEPAD, OVERLAY.into());
            cards.push(Card { icon, head, text: text.into(), badges: Vec::new(), still: None });
        }
        if let Some((false, text)) = tip {
            // Last, so the others keep their places when it goes.
            let (head, text) = (LIVE.into(), text.into());
            let icon = &data::LINE_WINDOWS;
            cards.push(Card { icon, head, text, badges: Vec::new(), still: None });
        }
        cards
    }
}

/// Some games have two badges with one title.
fn name_of(badge: &Badge) -> (String, Option<String>) {
    (badge.title.clone(), badge.picture.clone())
}

fn badges_missing(badges: &[Badge]) -> impl Iterator<Item = &Badge> {
    badges.iter().filter(|badge| badge.day.is_none())
}

/// The colors of the running game, the most colorful first.
fn inks(app: &mut App, index: usize) -> [Color; 3] {
    match app.cover(index, false) {
        Some(image) => {
            let mut inks = image.inks;
            inks.sort_by(|a, b| depth(*b).total_cmp(&depth(*a)));
            inks
        }
        None => [Color::hex(0x2fa7b8), Color::hex(0x5b7be0), Color::hex(0x8fd9d0)],
    }
}

/// How much of a color a color has.
fn depth(color: Color) -> f32 {
    let [r, g, b, _] = color.0;
    r.max(g).max(b) - r.min(g).min(b)
}

/// A color that glows on a dark ground, whatever it was.
fn bright(color: Color) -> Color {
    let [r, g, b, _] = color.0;
    let most = r.max(g).max(b).max(0.05);
    let least = r.min(g).min(b);
    // A pale color gets stronger, so the light isn't gray.
    let pull = if most - least < 0.08 { 0.0 } else { 0.6 * least };
    let strong = |v: f32| (v - pull) / (most - pull);
    Color([strong(r), strong(g), strong(b), 1.0]).mix(Color::WHITE, 0.08)
}

pub(crate) fn draw(app: &mut App, p: &mut Painter, now: f64) {
    let (w, h) = p.size;
    let c = layout::lower(app);
    let whole = Rect::new(0.0, 0.0, w, h);
    let Some(index) = app.session_game() else {
        return p.fill(whole, 0.0, Color::BLACK);
    };
    let settled = app.settled_by(now);
    if settled >= 1.0 && app.prefs.black_when_dim {
        return p.fill(whole, 0.0, Color::BLACK);
    }
    let night =
        if app.theme_name() == ThemeName::Amoled { ThemeName::Amoled } else { ThemeName::Dark };
    let t = app.dyed(night);
    p.wear(&t);
    let calm = app.prefs.reduced_motion || app.prefs.motion == Motion::Still;
    let since = if app.prefs.reduced_motion { 60.0 } else { (now - app.companion.since) as f32 };
    let lit = 1.0 - settled;
    let map = app.follow_shown(now);
    if map < 1.0 {
        usual(app, p, (&t, c), index, (since, settled, calm), now);
    }
    p.foreground();
    follow::draw(app, p, settled, now);
    if lit > 0.0 {
        keys(app, p, (&t, c), (since, lit), now);
    }
    // The map has to stay easy to read, so it hardly goes darker.
    let veil = if app.prefs.black_when_dim { 1.0 } else { mix(0.5, 0.12, map) };
    if settled > 0.0 {
        p.fill(whole, 0.0, Color::BLACK.alpha(settled * veil));
    }
    if let Some((badge, at)) = app.companion.party.clone() {
        party(app, p, (&t, c), &badge, ((now - at) as f32, calm));
    }
}

/// The panel of any game: it floats in its own light, with the time and the cards about it.
fn usual(
    app: &mut App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    index: usize,
    (since, settled, calm): (f32, f32, bool),
    now: f64,
) {
    let (w, h) = p.size;
    let whole = Rect::new(0.0, 0.0, w, h);
    let lit = 1.0 - settled;
    let time = if calm { 0.0 } else { now - app.companion.since };
    let mut ink = inks(app, index);
    if !p.is_paper() {
        // A theme of one color stays that way.
        ink = ink.map(|color| p.coat.tint(color));
    }
    let glow = bright(ink[0]);
    // The live wallpaper at night, in the light of the game.
    app.wallpaper_in(p, Screen::Lower, t, true, now);
    // Two of them drift through each other like northern lights.
    // Yellow turns to mud in the dark, so the night itself takes the coolest color.
    let cool = |color: &Color| color.0[2] - 0.5 * (color.0[0] + color.0[1]);
    let other = ink.into_iter().map(bright).max_by(|a, b| cool(a).total_cmp(&cool(b)));
    let other = other.filter(|color| cool(color) > 0.1).unwrap_or(Color::hex(0x4c62ff));
    // A big theme keeps its own place, and more of its own color.
    let classic = p.coat.is_classic();
    let (veil, light) = if classic { (0.7, 0.36) } else { (0.3, 0.2) };
    let dark = if classic { other.mix(Color::BLACK, 0.78) } else { t.back };
    p.fill(whole, 0.0, dark.alpha(veil));
    let far = if calm { 0.3 } else { swing(now, 23.0) };
    for (color, x, y, reach) in [
        (other, 0.1 + 0.25 * far, 0.22, 0.66),
        (other, 1.0 - 0.3 * far, 0.12 + 0.2 * far, 0.5),
        (other, 0.15 + 0.3 * far, 1.02, 0.45),
        (glow, 0.95 - 0.2 * far, 0.9 - 0.1 * far, 0.36),
    ] {
        let half = reach * w;
        let cloud = Rect::new(x * w - half, y * h - half, 2.0 * half, 2.0 * half);
        p.soft(cloud.inset(0.55 * half), 0.45 * half, half, color.alpha(light));
    }
    // It breathes.
    let breath = if calm { 0.5 } else { swing(now, 7.0) };
    // Nothing stays in one place for hours, so nothing burns in.
    let drift = if calm {
        (0.0, 0.0)
    } else {
        let turn = (now / 97.0).rem_euclid(1.0) as f32 * TAU;
        (5.0 * c * turn.sin() * settled, 4.0 * c * (2.0 * turn).cos() * settled)
    };
    let middle = (PIECE.0 * c + drift.0, PIECE.1 * c + drift.1);
    for (reach, much) in [(118.0, 0.34), (66.0, 0.42)] {
        let half = reach * c * (0.94 + 0.12 * breath);
        let halo = Rect::new(middle.0 - half, middle.1 - half, 2.0 * half, 2.0 * half);
        p.soft(halo.inset(0.45 * half), half, 0.9 * half, glow.alpha(much * (0.7 + 0.3 * lit)));
    }
    if !calm {
        sparks(
            p,
            c,
            (middle, time, lit, 1.0 - app.rested_by(now)),
            [bright(ink[1]), glow, bright(ink[2])],
        );
        ripples(app, p, c, glow, now);
    }
    floating(app, p, (index, c), (middle, since), now, calm);
    p.foreground();
    words(app, p, (t, c), index, (since, settled, drift, glow), now);
    // A few live numbers take the place of the card.
    let few = app.follow_small(now);
    if lit * (1.0 - few) > 0.0 {
        about(app, p, (t, c), (index, other), (since, lit * (1.0 - few)), now);
    }
    if lit * few > 0.0 {
        follow::draw_small(app, p, (t, c), (card_place(app), lit * few), now);
    }
}

/// Motes of light that rise out of the dark.
fn sparks(
    p: &mut Painter,
    c: f32,
    ((x, y), time, lit, much): ((f32, f32), f64, f32, f32),
    inks: [Color; 3],
) {
    let (w, h) = p.size;
    for index in 0..SPARKS {
        let seed = index as f64;
        let period = 9.0 + (seed * 5.0) % 7.0;
        let way = (time / period + seed * 0.618).rem_euclid(1.0) as f32;
        let sway = ((time * 0.4 + seed * 2.1).sin() as f32) * 10.0 * c;
        let left = (seed * 0.381_966).rem_euclid(1.0) as f32;
        // Half of them come up around the game.
        let from = if index % 2 == 0 { x + (left - 0.5) * 170.0 * c } else { left * w };
        let place = (from + sway, mix(h + 10.0 * c, y - 130.0 * c, way));
        let half = (1.4 + (seed * 1.7) % 2.6) as f32 * c;
        let shown = (way * std::f32::consts::PI).sin().powi(2) * (0.35 + 0.35 * lit) * much;
        let mote = Rect::new(place.0 - half, place.1 - half, 2.0 * half, 2.0 * half);
        let color = inks[index % 3];
        p.soft(mote.inset(-half), 2.0 * half, 2.4 * half, color.alpha(0.5 * shown));
        p.fill(mote, half, color.mix(Color::WHITE, 0.55).alpha(shown));
    }
}

/// Rings that run out from where a finger touched.
fn ripples(app: &App, p: &mut Painter, c: f32, glow: Color, now: f64) {
    for (x, y, at) in &app.companion.ripples {
        for late in [0.0, 0.16] {
            let way = (((now - at) as f32 - late) / (RIPPLE - 0.2)).clamp(0.0, 1.0);
            if way <= 0.0 {
                continue;
            }
            let half = (6.0 + 74.0 * ease_out(way)) * c;
            let ring = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
            let shown = (1.0 - way).powi(2);
            p.stroke(
                ring,
                half,
                (3.4 - 2.4 * way) * c,
                glow.mix(Color::WHITE, 0.5).alpha(0.8 * shown),
            );
        }
    }
}

fn floating(
    app: &mut App,
    p: &mut Painter,
    (index, c): (usize, f32),
    ((x, y), since): ((f32, f32), f32),
    now: f64,
    calm: bool,
) {
    // It drops in from the slot above and swings out.
    let come = (since / 0.9).clamp(0.0, 1.0);
    let fall = 1.0 - ease_back(come);
    let much = 1.0 - app.rested_by(now);
    let bob = if calm { 0.0 } else { much * (swing(now, 5.2) - 0.5) };
    let sway = if calm { -0.18 } else { mix(-0.18, swing(now, 9.0) - 0.5, much) };
    let [yaw, pitch] = app.companion.spin.turned(now);
    let turn = [
        -4.0 + 7.0 * bob - pitch.to_degrees(),
        52.0 * sway + yaw.to_degrees() + 200.0 * (1.0 - ease_out(come)),
        3.0 * sway,
    ];
    let size = PIECE.2 * c;
    let place = (x, y + (9.0 * bob - 210.0 * fall) * c);
    stage::game(app, p, index, place, size, turn, 1.0, stage::Detail::Near);
}

/// The title, and the time that rolls on.
fn words(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    index: usize,
    (since, settled, drift, glow): (f32, f32, (f32, f32), Color),
    now: f64,
) {
    use Align::{Left, Right};
    let (w, _) = p.size;
    let come = |after: f32| ease_out(((since - after) / 0.5).clamp(0.0, 1.0));
    let left = 192.0 * c + drift.0;
    let room = w - 192.0 * c - 16.0 * c;
    // Time and battery, for games that hide them.
    let base = 20.0 * c + drift.1;
    let mut x = w - 16.0 * c + drift.0;
    if let Some(level) = app.status.battery {
        let text = format!("{level}%");
        x -= p.quiet(12.0 * c, x, base, Right, t.muted, &text) + 9.0 * c;
    }
    p.text(12.0 * c, x, base, Right, t.ink, &app.status.clock);
    let show = come(0.35);
    let slide = 16.0 * c * (1.0 - show);
    let mut y = 50.0 * c + drift.1;
    let long = p.fonts.width((21.0 * c).round(), &app.names[index]) > room;
    let (px, step) = if long { (17.5 * c, 19.5 * c) } else { (21.0 * c, 24.0 * c) };
    for line in p.fonts.wrap(px, &app.names[index], room, 2) {
        p.text(px, left + slide, y, Left, t.ink.alpha(show), &line);
        y += step;
    }
    let system = &app.games[index].system;
    p.quiet(12.4 * c, left + slide, y - 5.0 * c, Left, glow.mix(t.ink, 0.45).alpha(show), system);
    let show = come(0.5);
    let base = 140.0 * c + drift.1;
    rolling(app, p, c, (left, base), t.ink.alpha(show), now);
    let seconds = app.session_seconds(now) as u64;
    let own = &app.games[index].id;
    let before = app.prefs.play_seconds.get(own).copied().unwrap_or(0);
    let played = app.prefs.session.as_ref().map_or(0, |session| session.played as u64);
    let total = before + seconds.saturating_sub(played);
    let line = Rect::new(left, base + 6.0 * c, room, 18.0 * c);
    let text = duration(total).map_or("This session".into(), |time| format!("{time} in all"));
    p.quiet_fit(12.0 * c, line, Left, t.muted.alpha(show), &text);
    // How far that is on the way through the game.
    if let Some(minutes) = app.games[index].time_to_beat_minutes.filter(|minutes| *minutes > 0) {
        let share = (total as f32 / 60.0 / minutes as f32).min(1.0);
        let bar = Rect::new(left, base + 28.0 * c, room, 6.0 * c);
        p.fill(bar, 3.0 * c, Color::WHITE.alpha(0.16 * show));
        let wide = (bar.w * share * come(0.7)).max(bar.h);
        let color = glow.mix(Color::WHITE, 0.2);
        p.gradient(
            Rect { w: wide, ..bar },
            3.0 * c,
            color.mix(Color::WHITE, 0.4).alpha(show),
            color.alpha(show),
        );
        // A light runs along it now and then.
        if !app.prefs.reduced_motion && settled < 1.0 {
            let way = ((now / 4.6).rem_euclid(1.0) as f32 * 2.2).min(1.0);
            let half = 7.0 * c;
            let at = bar.x + way * wide;
            let shine = Rect::new((at - half).max(bar.x), bar.y, (2.0 * half).min(wide), bar.h);
            if shine.x + shine.w <= bar.x + wide {
                let much = 0.6 * (way * std::f32::consts::PI).sin();
                p.soft(shine, 3.0 * c, 3.0 * c, Color::WHITE.alpha(much));
            }
        }
        let hours = duration(minutes * 60).unwrap_or_default();
        let line = Rect::new(left, base + 37.0 * c, room, 16.0 * c);
        p.quiet_fit(10.8 * c, line, Left, t.muted.alpha(show), &format!("Takes about {hours}"));
    }
}

/// The time of this session. A digit that changes rolls over like on an old alarm clock.
fn rolling(app: &App, p: &mut Painter, c: f32, (left, base): (f32, f32), ink: Color, now: f64) {
    let time = app.session_seconds(now);
    let text = |seconds: u64| {
        let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
        if hours > 0 {
            format!("{hours}:{minutes:02}:{seconds:02}")
        } else {
            format!("{minutes}:{seconds:02}")
        }
    };
    let seconds = time as u64;
    let (new, old) = (text(seconds), text(seconds.saturating_sub(1)));
    let px = if new.len() > 5 { 42.0 * c } else { 50.0 * c };
    let wide = (0..10).map(|n| p.fonts.width(px.round(), &n.to_string())).fold(0.0, f32::max);
    let way = if app.prefs.reduced_motion || app.dim(now) >= 1.0 {
        1.0
    } else {
        ease_out((time.fract() as f32 / 0.38).min(1.0))
    };
    let high = 0.86 * px;
    let before = p.clip(Rect::new(left, base - high, p.size.0 - left, 1.08 * high));
    let mut x = left;
    let same = new.len() == old.len();
    for (place, digit) in new.chars().enumerate() {
        let step = if digit == ':' { 0.46 * wide } else { wide };
        let middle = x + step / 2.0;
        let was = old.chars().nth(place).filter(|was| same && *was != digit);
        match was {
            Some(was) if way < 1.0 => {
                let up = base - high * way;
                p.text(
                    px,
                    middle,
                    up,
                    Align::Center,
                    ink.alpha(ink.0[3] * (1.0 - way)),
                    &was.to_string(),
                );
                let low = base + high * (1.0 - way);
                p.text(
                    px,
                    middle,
                    low,
                    Align::Center,
                    ink.alpha(ink.0[3] * way),
                    &digit.to_string(),
                );
            }
            _ => {
                p.text(px, middle, base, Align::Center, ink, &digit.to_string());
            }
        }
        x += step;
    }
    p.unclip(before);
}

/// The card with something about the game. Another one comes by itself, or when it is touched.
fn about(
    app: &mut App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    (index, tint): (usize, Color),
    (since, lit): (f32, f32),
    now: f64,
) {
    let cards = app.cards(index, now);
    if cards.is_empty() {
        return;
    }
    if cards.len() > 1 && now - app.companion.turned > CARD && !app.prefs.reduced_motion {
        app.companion.card += 1;
        app.companion.turned = now;
    }
    let come = ease_out(((since - 0.6) / 0.5).clamp(0.0, 1.0));
    let push = app.push(Action::Card, now);
    let place = card_place(app).offset(0.0, 30.0 * c * (1.0 - come)).scaled(1.0 - 0.03 * push);
    let shown = come * lit;
    if shown < 0.02 {
        return;
    }
    let glass = tint.mix(Color::hex(0x0b1220), 0.76);
    if p.is_paper() {
        hub::strip(p, c, place, 18.0 * c, t.panel.mix(tint, 0.08).alpha(shown), push);
    } else if !p.coat.is_classic() {
        hub::glass(p, c, place, 18.0 * c, t.panel.alpha(shown), push);
    } else {
        p.soft(place.offset(0.0, 3.0 * c), 18.0 * c, 10.0 * c, Color::BLACK.alpha(0.3 * shown));
        p.gradient(place, 18.0 * c, glass.alpha(0.74 * shown), glass.alpha(0.86 * shown));
        p.stroke(place.inset(0.6 * c), 17.4 * c, 1.1 * c, Color::WHITE.alpha(0.16 * shown));
    }
    let number = app.companion.card % cards.len();
    let way = ((now - app.companion.turned) as f32 / TURNS).clamp(0.0, 1.0);
    let way = if app.companion.card == 0 || app.prefs.reduced_motion { 1.0 } else { way };
    if way >= 1.0 && app.note_follow_tip(app.companion.card, cards[number].head == LIVE) {
        app.companion.card %= cards.len();
    }
    let before = p.clip(place.inset(1.5 * c));
    let g = ease_out(way);
    if way < 1.0 {
        let last = &cards[(app.companion.card - 1) % cards.len()];
        one_card(app, p, (t, c), place.offset(-0.35 * place.w * g, 0.0), last, shown * (1.0 - g));
    }
    let own = place.offset(0.35 * place.w * (1.0 - g), 0.0);
    one_card(app, p, (t, c), own, &cards[number], shown * g);
    p.unclip(before);
    // Which of them it is.
    let count = cards.len().min(9);
    let first = place.x + place.w - 14.0 * c - (count as f32 - 1.0) * 7.0 * c;
    for dot in 0..count {
        let on = dot == number % count;
        let half = if on { 1.9 } else { 1.4 } * c;
        let (x, y) = (first + dot as f32 * 7.0 * c, place.y + 15.0 * c);
        let dot = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
        p.fill(dot, half, t.ink.alpha(if on { 0.9 } else { 0.35 } * shown));
    }
}

fn one_card(
    app: &mut App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    place: Rect,
    card: &Card,
    shown: f32,
) {
    use Align::Left;
    let mut left = place.x + 13.0 * c;
    let still = card.still.as_ref().and_then(|uri| {
        let key = format!("still:{uri}");
        let image = app.art.get(&key, || (Source::Uri(uri.clone()), None, ART_CELL))?;
        Some((key, image))
    });
    if let Some((key, image)) = still {
        let spot = Rect::new(place.x + 8.0 * c, place.y + 8.0 * c, 72.0 * c, place.h - 16.0 * c);
        p.art(&key, Some(&image), spot, 11.0 * c, shown);
        p.stroke(spot, 11.0 * c, 0.9 * c, Color::WHITE.alpha(0.2 * shown));
        left = spot.x + spot.w + 6.0 * c;
    } else if card.badges.is_empty() {
        let disc = Rect::new(left, place.y + 14.0 * c, 38.0 * c, 38.0 * c);
        p.fill(disc, 19.0 * c, t.accent.alpha(0.2 * shown));
        p.icon(card.icon, disc.inset(9.5 * c), t.accent.alpha(shown));
        left += 50.0 * c;
    }
    for (picture, own) in &card.badges {
        let side = if *own { 44.0 } else { 26.0 } * c;
        let spot = Rect::new(left, place.y + 33.0 * c - side / 2.0, side, side);
        cabinet::picture(
            app,
            p,
            t,
            picture.as_deref(),
            spot,
            shown * if *own { 1.0 } else { 0.55 },
        );
        left += side + 6.0 * c;
    }
    left += 5.0 * c;
    let room = place.x + place.w - 14.0 * c - left;
    // The dots are at the end of the first line.
    let head = Rect::new(left, place.y + 7.0 * c, room - 70.0 * c, 16.0 * c);
    p.text_fit(12.2 * c, head, Left, t.accent.alpha(shown), &card.head);
    let lines = p.fonts.wrap(TEXT * c, &card.text, room, ROWS);
    for (index, line) in lines.iter().enumerate() {
        let y = place.y + (35.0 + 13.8 * index as f32) * c;
        p.quiet(TEXT * c, left, y, Left, t.ink.alpha(shown), line);
    }
}

/// Bubbles like on the first page, and a wide key that ejects.
fn keys(app: &App, p: &mut Painter, (t, c): (&Theme, f32), (since, lit): (f32, f32), now: f64) {
    let tools = app.play_tools();
    for (index, tool) in tools.iter().enumerate() {
        let come = ((since - 0.7 - 0.06 * index as f32) / 0.45).clamp(0.0, 1.0);
        let shown = come.min(1.0) * lit;
        if shown < 0.02 {
            continue;
        }
        let rise = 34.0 * c * (1.0 - ease_back(come));
        let place = self::tool(app, index).offset(0.0, rise);
        let push = app.push(Action::Play(*tool), now);
        let hue = |hex| Some(Color::hex(hex));
        // The quick menu has the accent of the theme.
        let (icon, label, color): (&Skin, &str, Option<Color>) = match tool {
            PlayTool::Pause => (&data::LINE_STOP, "Pause", None),
            PlayTool::Swap => (&data::LINE_RECENT, "Swap", None),
            PlayTool::SaveState => (&data::LINE_DOWN, "Save", None),
            PlayTool::LoadState => (&data::LINE_UP, "Load", None),
            PlayTool::Volume => (&data::LINE_SPEAKER, "Sound", hue(0xf2679a)),
            PlayTool::Manual => (&data::LINE_MEDIA, "Manual", hue(0x4f8ff0)),
            PlayTool::Notes => (&data::LINE_NOTE, "Notes", hue(0xf5a13c)),
            PlayTool::Beside => (&data::LINE_CHAT, "App", hue(0x25b79d)),
            PlayTool::Dim => (&data::LINE_MOON, "Dim", hue(0x7f6fe8)),
            _ => (&data::LINE_EJECT, "Eject", None),
        };
        if *tool == PlayTool::Eject {
            let key = place.scaled(1.0 - 0.05 * push).offset(0.0, 1.6 * push * c);
            hub::glass(p, c, key, key.h / 2.0, t.accent.alpha(shown), push);
            let long = p.fonts.width((14.6 * c).round(), label);
            let left = key.center().0 - (long + 25.0 * c) / 2.0;
            let sign = Rect::new(left, key.center().1 - 9.0 * c, 18.0 * c, 18.0 * c);
            p.icon(icon, sign, t.on_accent.alpha(shown));
            let line = Rect::new(left + 25.0 * c, key.y, long + 2.0 * c, key.h);
            p.text_fit(14.6 * c, line, Align::Left, t.on_accent.alpha(shown), label);
            continue;
        }
        // Saving states needs RetroArch; elsewhere they stay in their places, dim.
        let state = matches!(tool, PlayTool::SaveState | PlayTool::LoadState);
        let shown = if state && !app.keeps_states() { 0.35 * shown } else { shown };
        // With many tools on a small screen the bubbles get smaller, so they don't touch.
        let half = (17.5 * c).min(place.w / 2.0 - 1.5 * c);
        let disc = Rect::new(place.center().0 - half, place.y + 1.0 * c, 2.0 * half, 2.0 * half);
        let color = color.unwrap_or(t.accent).alpha(shown);
        hub::bubble(p, c, disc, (color, icon, 19.0 * half / (17.5 * c)), push);
        let line = Rect::new(place.x, disc.y + disc.h + 2.0 * c, place.w, 13.0 * c);
        p.quiet_fit(10.2 * c, line, Align::Center, t.ink.alpha(0.86 * shown), label);
    }
}

/// A new badge has the whole panel for some seconds.
fn party(
    app: &mut App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    badge: &Badge,
    (time, calm): (f32, bool),
) {
    let (w, h) = p.size;
    let gone = ((PARTY as f32 - time) / 0.5).clamp(0.0, 1.0);
    let come = if calm { 1.0 } else { (time / 0.6).clamp(0.0, 1.0) };
    let shown = ease_out(come) * gone;
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::hex(0x07101f).alpha(0.9 * shown));
    let (x, y) = (w / 2.0, 0.4 * h);
    let gold = cabinet::GOLD;
    p.soft(
        Rect::new(x - 46.0 * c, y - 46.0 * c, 92.0 * c, 92.0 * c),
        46.0 * c,
        60.0 * c,
        gold.alpha(0.5 * shown),
    );
    if !calm {
        // Confetti in rings that slow down.
        for index in 0..36 {
            let turn = index as f32 * 2.399_963 + 0.3 * time;
            let far = (54.0
                + 120.0 * ease_out((time / 1.8).min(1.0)) * (0.5 + (index % 7) as f32 / 9.0))
                * c;
            let fall = 26.0 * c * time.min(4.0);
            let half = (1.6 + (index % 4) as f32 * 0.7) * c;
            let place = (x + far * turn.cos(), y + 0.8 * far * turn.sin() + fall);
            let color = [gold, t.accent, Color::hex(0xf2679a), Color::hex(0x7fb2ff)][index % 4];
            let much = shown * (1.0 - (time / 5.0).min(1.0)).powf(0.7);
            let dot = Rect::new(place.0 - half, place.1 - half, 2.0 * half, 2.0 * half);
            p.fill(dot, if index % 3 == 0 { half } else { 0.5 * c }, color.alpha(much));
        }
    }
    // The player's character comes up from below and is happy about it.
    let up = if calm { 1.0 } else { ease_back(((time - 0.35) / 0.6).clamp(0.0, 1.0)) } * gone;
    let tall = 160.0 * c;
    let place = Rect::new(x - tall / 2.0, h - 0.72 * tall * up, tall, tall);
    p.figure(&app.prefs.look, true, place, app.cheering(time));
    p.above_figures();
    let side = 84.0 * c * if calm { 1.0 } else { ease_back(come) };
    let spot = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
    p.fill(spot.inset(-3.2 * c), 0.2 * side, gold.alpha(shown));
    cabinet::picture(app, p, t, badge.picture.as_deref(), spot, shown);
    let line = Rect::new(20.0 * c, y + 62.0 * c, w - 40.0 * c, 20.0 * c);
    p.text_fit(13.0 * c, line, Align::Center, gold.alpha(shown), "Achievement unlocked");
    p.text_fit(
        20.0 * c,
        line.offset(0.0, 23.0 * c),
        Align::Center,
        t.ink.alpha(shown),
        &badge.title,
    );
    p.quiet_fit(
        12.4 * c,
        line.offset(0.0, 46.0 * c),
        Align::Center,
        t.muted.alpha(shown),
        &badge.about,
    );
}

#[cfg(test)]
mod tests {
    use cartigan_core::game::Game;
    use cartigan_core::live::Heard;

    use super::*;
    use crate::app::{AppEntry, Effect};
    use crate::prefs::{Prefs, Session};
    use crate::text::Fonts;

    #[test]
    fn dark_covers_still_glow() {
        for color in [Color::hex(0x050308), Color::hex(0x203010), Color::hex(0xffffff)] {
            let [r, g, b, a] = bright(color).0;
            assert!(r.max(g).max(b) > 0.9 && a == 1.0 || color.0[0] < 0.05, "{color:?}");
        }
    }

    /// Plays Sonic without an answer from RetroArch, and returns which card shows in each second.
    /// The advice is `true`.
    fn turns(tips: u8) -> (App, f64, Vec<bool>) {
        let mut app = App::new(
            Prefs { follow_tips: tips, dim_while_playing: false, ..Prefs::default() },
            Fonts::new(None),
        );
        let player = AppEntry { package: "com.retroarch".into(), ..AppEntry::default() };
        app.set_apps(vec![player], 0.0);
        let game = Game {
            id: "one".into(),
            title: "Sonic the Hedgehog".into(),
            system: "Genesis".into(),
            path: "Sonic the Hedgehog.md".into(),
            ..Game::default()
        };
        app.set_games(vec![game], 0.0);
        app.prefs.notes.insert("one".into(), "The door in the second act".into());
        app.prefs.session = Some(Session {
            id: "one".into(),
            player: Some("com.retroarch".into()),
            ..Session::default()
        });
        app.view = View::Playing;
        app.begun = true;
        app.begin_company(0.0);
        let seen = watch(&mut app, 0.0, 70);
        (app, 70.0, seen)
    }

    /// Starts a game in this player, with another one in the recent ones.
    fn playing(player: Option<&str>, tips: u8) -> App {
        let mut app = App::new(Prefs { overlay_tips: tips, ..Prefs::default() }, Fonts::new(None));
        app.resize(Screen::Upper, 1920.0, 1080.0);
        app.resize(Screen::Lower, 1240.0, 1080.0);
        let game = |id: &str| Game {
            id: id.into(),
            title: id.into(),
            system: "Genesis".into(),
            path: format!("{id}.md"),
            ..Game::default()
        };
        app.set_games(vec![game("one"), game("two")], 0.0);
        app.prefs.recent = vec!["one".into(), "two".into()];
        let player = player.map(str::to_owned);
        app.prefs.session = Some(Session { id: "one".into(), player, ..Session::default() });
        app.view = View::Playing;
        app.started(app.launch_now());
        app.begin_company(0.0);
        app
    }

    /// The commands that went to RetroArch.
    fn told(app: &mut App) -> Vec<&'static str> {
        let effects = app.take_effects().into_iter();
        effects
            .filter_map(|effect| if let Effect::RetroArch(it) = effect { Some(it) } else { None })
            .collect()
    }

    #[test]
    fn the_quick_menu_saves_and_loads_states_in_retroarch_on_a_second_tap() {
        let mut app = playing(Some("com.retroarch.aarch64"), 0);
        let tools = app.play_tools();
        let menu = [PlayTool::Pause, PlayTool::Swap, PlayTool::SaveState, PlayTool::LoadState];
        assert_eq!(tools[..4], menu, "{tools:?}");
        assert_eq!(tools.last(), Some(&PlayTool::Eject));
        app.retroarch_heard(app.launch_now(), true);
        assert!(app.keeps_states());
        app.take_effects();
        app.keep_state(false, 1.0);
        assert!(told(&mut app).is_empty(), "one tap loads nothing");
        app.keep_state(false, 1.5);
        assert_eq!(told(&mut app), ["LOAD_STATE"]);
        app.keep_state(true, 2.0);
        app.keep_state(false, 2.5);
        assert!(told(&mut app).is_empty(), "the second tap must be on the same one");
        app.keep_state(true, 3.0);
        app.keep_state(true, 3.5);
        assert_eq!(told(&mut app), ["SAVE_STATE"]);
        app.keep_state(true, 4.0);
        app.keep_state(true, 400.0);
        assert!(told(&mut app).is_empty(), "a late second tap is a first one");
    }

    #[test]
    fn states_wait_until_retroarch_answers() {
        let mut app = playing(Some("com.retroarch"), 0);
        let launch = app.launch_now();
        app.started(launch);
        let asked = app.take_effects().into_iter().any(|e| matches!(e, Effect::ProbeRetroArch { launch: l, file } if l == launch && file == "one"));
        assert!(asked, "every RetroArch game is asked, with a map or not");
        assert!(!app.keeps_states(), "not before it answered");
        app.retroarch_heard(launch + 1, true);
        assert!(!app.keeps_states(), "an answer about another start doesn't count");
        app.retroarch_heard(launch, false);
        assert!(!app.keeps_states(), "Network Commands are off");
        for now in [1.0, 1.5] {
            app.keep_state(true, now);
        }
        assert!(told(&mut app).is_empty());
        app.retroarch_heard(launch, true);
        assert!(app.keeps_states());
    }

    #[test]
    fn a_tap_on_dim_states_asks_retroarch_once_more() {
        let mut app = playing(Some("com.retroarch"), 0);
        app.retroarch_heard(app.launch_now(), false);
        app.take_effects();
        let asks = |app: &mut App| {
            let effects = app.take_effects();
            effects.iter().filter(|e| matches!(e, Effect::ProbeRetroArch { .. })).count()
        };
        app.keep_state(true, 1.0);
        assert_eq!(asks(&mut app), 1);
        app.retroarch_heard(app.launch_now(), false);
        app.keep_state(true, 2.0);
        assert_eq!(asks(&mut app), 0, "only once a game");
    }

    #[test]
    fn a_command_that_cant_be_sent_turns_states_off() {
        let mut app = playing(Some("com.retroarch"), 0);
        app.retroarch_heard(app.launch_now(), true);
        app.retroarch_unheard();
        assert!(!app.keeps_states());
    }

    #[test]
    fn states_only_reach_the_game_that_began() {
        let mut app = playing(Some("com.retroarch"), 0);
        app.retroarch_heard(app.launch_now(), true);
        app.begun = false;
        assert!(!app.keeps_states(), "the next game is still starting");
        app.begun = true;
        app.view = View::Paused;
        assert!(!app.keeps_states());
    }

    #[test]
    fn other_games_show_the_states_but_cant_use_them() {
        for player in [None, Some("com.dsemu.drastic")] {
            let mut app = playing(player, 0);
            assert!(app.play_tools().contains(&PlayTool::SaveState), "{player:?}");
            app.retroarch_heard(app.launch_now(), true);
            assert!(!app.keeps_states(), "{player:?}");
            app.take_effects();
            app.keep_state(true, 1.0);
            app.keep_state(true, 1.5);
            assert!(told(&mut app).is_empty(), "{player:?}");
        }
    }

    #[test]
    fn the_quick_menu_fits_beside_eject() {
        let app = playing(Some("com.retroarch"), 0);
        let count = app.play_tools().len();
        let c = layout::lower(&app);
        for index in 0..count - 1 {
            let place = tool(&app, index);
            assert!(place.w >= 2.0 * 12.0 * c, "bubble {index} too small: {}", place.w / c);
            assert!(
                place.x + place.w <= tool(&app, count - 1).x + 1.0,
                "bubble {index} under Eject"
            );
        }
    }

    #[test]
    fn the_touch_controls_tip_comes_with_the_first_retroarch_starts() {
        let has = |app: &App| app.cards(0, 1.0).iter().any(|card| card.head == OVERLAY);
        let mut app = playing(Some("com.retroarch"), 0);
        assert!(has(&app));
        assert_eq!(app.prefs.overlay_tips, 1);
        app.begin_company(5.0);
        assert_eq!(app.prefs.overlay_tips, 1, "coming back to the game isn't a start");
        for _ in 0..2 {
            app.begun = false;
            app.started(app.launch_now());
            app.begin_company(9.0);
            assert!(has(&app));
        }
        assert_eq!(app.prefs.overlay_tips, OVERLAY_TIPS);
        app.begun = false;
        app.started(app.launch_now());
        app.begin_company(12.0);
        assert!(!has(&app), "only for the first {OVERLAY_TIPS} starts");
        assert!(!has(&playing(None, 0)), "not for games outside RetroArch");
    }
    fn watch(app: &mut App, from: f64, seconds: usize) -> Vec<bool> {
        let mut painter = Painter::new(Fonts::new(None));
        let mut seen = Vec::new();
        for tenth in 0..seconds * 10 {
            let now = from + tenth as f64 / 10.0;
            app.tick(now);
            app.take_effects();
            app.followed(Heard::Nobody, now);
            app.draw(Screen::Lower, &mut painter, now);
            if tenth % 10 == 9 {
                let cards = app.cards(0, now);
                seen.push(cards[app.companion.card % cards.len()].head == LIVE);
            }
        }
        seen
    }

    #[test]
    fn the_advice_for_the_live_screen_doesnt_nag() {
        let came = |seen: &[bool]| {
            usize::from(seen[0]) + seen.windows(2).filter(|two| !two[0] && two[1]).count()
        };
        let (app, _, seen) = turns(0);
        assert_eq!(app.prefs.follow_tips, 1);
        assert!(seen[17], "it comes before the others: {seen:?}");
        assert!(came(&seen) > 1, "it stays one of the cards: {seen:?}");
        let (mut app, mut now, seen) = turns(TIPS_LATER);
        assert_eq!(app.prefs.follow_tips, TIPS_LATER);
        assert_eq!(came(&seen), 1, "once for each start: {seen:?}");
        assert!((7..=11).contains(&seen.iter().filter(|own| **own).count()), "{seen:?}");
        for _ in 0..2 {
            app.sleep(true, now);
            app.tick(now + 1.0);
            app.take_effects();
            app.sleep(false, now + 2.0);
            let seen = watch(&mut app, now + 2.0, 60);
            assert_eq!(came(&seen), 0, "not again after sleep: {seen:?}");
            now += 70.0;
        }
    }
    const TIPS_LATER: u8 = 3;
}

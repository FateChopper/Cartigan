//! What makes the character feel alive: it breathes, blinks and looks around, and it notices what
//! happens. It only moves in frames that are drawn anyway, so a still screen stays still, and only
//! a reaction asks for frames of its own. The player can poke it, stroke its head and turn it.

use std::cell::Cell;
use std::f32::consts::TAU;

use crate::app::{App, Button, Panel, Screen, Touch, View};
use crate::audio::Sound;
use crate::avatar::{
    self, ASLEEP, DANCING, HELLO, HERO, HOORAY, JUMPING, LAUGHING, PEACE, Part, Pose, STANCES,
    STRONG, SURPRISED, Stance, TADA,
};
use crate::geometry::Rect;
use crate::haptics::{Beat, Feel, Kind};
use crate::layout;
use crate::prefs::Motion;
use crate::spin::Spin;
use crate::tween::{Tween, phase};

/// Something that the character reacts to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// The player came back.
    Hello,
    /// A game goes in.
    Ready,
    /// A new achievement.
    Proud,
    /// The charger went in.
    Fed,
    /// A new message.
    Curious,
    // What the player does to it.
    Poked,
    Hop,
    /// It was turned around too often.
    Dizzy,
    /// It shows one of its poses for a moment.
    Show(usize),
}

impl Mood {
    pub(crate) fn seconds(self) -> f32 {
        match self {
            Self::Hello => 2.4,
            Self::Ready => 2.0,
            Self::Proud => 6.0,
            Self::Fed | Self::Curious => 2.6,
            Self::Poked | Self::Hop => 1.3,
            Self::Dizzy => 2.8,
            Self::Show(_) => 2.2,
        }
    }

    /// A small matter doesn't end the reaction to a larger one.
    fn weight(self) -> u8 {
        match self {
            Self::Curious => 0,
            Self::Hello | Self::Fed => 1,
            Self::Ready => 2,
            // Whoever touches it always gets an answer.
            Self::Proud | Self::Poked | Self::Hop | Self::Dizzy | Self::Show(_) => 3,
        }
    }

    fn by_hand(self) -> bool {
        matches!(self, Self::Poked | Self::Hop | Self::Dizzy | Self::Show(_))
    }
}

/// Everything that Y goes through.
const GESTURES: [Mood; 12] = [
    Mood::Show(HELLO),
    Mood::Hop,
    Mood::Show(LAUGHING),
    Mood::Show(HOORAY),
    Mood::Show(SURPRISED),
    Mood::Show(TADA),
    Mood::Show(HERO),
    Mood::Proud,
    Mood::Show(DANCING),
    Mood::Show(STRONG),
    Mood::Show(PEACE),
    Mood::Show(JUMPING),
];
/// Seconds between two pokes that belong together.
const AGAIN: f64 = 1.6;

/// Where a character was drawn last, in pixels of its screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spot {
    /// The large one on the upper screen.
    Stage,
    /// The one on the passport.
    Pass,
    /// The profile picture.
    Picture,
}

/// A space with a character in it, and what of its height shows there, as [`avatar::seen`] says.
type Place = (Rect, (f32, f32));

/// A finger on the character.
#[derive(Debug, Clone, Copy)]
struct Grab {
    screen: Screen,
    spot: Spot,
    part: Part,
    from: (f32, f32),
    last: (f32, f32),
    moved: bool,
}

#[derive(Debug)]
pub(crate) struct Life {
    places: [Cell<Option<Place>>; 3],
    grab: Option<Grab>,
    /// How the player turned it.
    pub(crate) spin: Spin,
    /// How far around it was when it last stood still.
    faced: f32,
    /// It went around so often that it will be dizzy.
    whirled: bool,
    /// How much it enjoys a hand on its head, from 0 to 1.
    stroke: Tween,
    /// How often it was poked in a row, and when last.
    pokes: (u32, f64),
    gesture: usize,
    mood: Option<(Mood, f64)>,
    /// Where the eyes go when the player moves around, and until when they stay there.
    look: [Tween; 2],
    until: f64,
    /// Whether it was charging, once that is known.
    charging: Option<bool>,
    /// There was an achievement in the game that runs.
    pub(crate) won: bool,
}

impl Default for Life {
    fn default() -> Self {
        Self {
            places: Default::default(),
            grab: None,
            spin: Spin::new(0.0, [0.0; 3]),
            faced: 0.0,
            whirled: false,
            stroke: Tween::still(0.0),
            pokes: (0, f64::NEG_INFINITY),
            gesture: 0,
            mood: None,
            look: [Tween::still(0.0); 2],
            until: f64::NEG_INFINITY,
            charging: None,
            won: false,
        }
    }
}

/// A number from 0 to 1 that is always the same for the same turn.
fn chance(turn: f64, salt: f64) -> f32 {
    ((turn * 12.9898 + salt * 78.233).sin() * 43_758.547).rem_euclid(1.0) as f32
}

/// How far the eyes are closed. A blink comes every few seconds, and now and then two.
fn blink(now: f64) -> f32 {
    const EVERY: f64 = 3.7;
    let turn = (now / EVERY).floor();
    let since = (now - turn * EVERY) as f32 - 2.4 * chance(turn, 1.0) - 0.2;
    // It closes faster than it opens.
    let shut = |t: f32| phase(t, 0.0, 0.07) * (1.0 - phase(t, 0.09, 0.22));
    let again = if chance(turn, 2.0) > 0.78 { shut(since - 0.32) } else { 0.0 };
    shut(since).max(again)
}

/// Where the eyes wander by themselves. They rest in the middle about half of the time.
fn wander(now: f64) -> [f32; 2] {
    const EVERY: f64 = 2.3;
    let turn = (now / EVERY).floor();
    let place = |turn: f64| {
        if chance(turn, 3.0) < 0.5 {
            [0.0; 2]
        } else {
            [1.8 * chance(turn, 4.0) - 0.9, 1.2 * chance(turn, 5.0) - 0.5]
        }
    };
    let (from, to) = (place(turn - 1.0), place(turn));
    // Eyes jump, they don't glide.
    let t = phase((now - turn * EVERY) as f32, 0.0, 0.11);
    [0, 1].map(|i| from[i] + (to[i] - from[i]) * t)
}

impl App {
    fn is_calm(&self) -> bool {
        self.prefs.reduced_motion || self.prefs.motion == Motion::Still
    }

    /// Lets the character react, on the upper screen where it always is.
    pub(crate) fn feel(&mut self, mood: Mood, now: f64) {
        if self.absent() || self.is_calm() && !mood.by_hand() {
            return;
        }
        let busy = self.feeling(now).is_some_and(|(old, _)| old.weight() > mood.weight());
        if !busy {
            self.life.mood = Some((mood, now));
            // One picture more, so that it ends the way it began.
            let time = f64::from(mood.seconds()) + 0.1;
            self.animate_screen(Screen::Upper, now, time);
            if self.panel == Panel::Passport {
                self.animate_screen(Screen::Lower, now, time);
            }
        }
    }

    /// What it reacts to, and for how long already.
    pub(crate) fn feeling(&self, now: f64) -> Option<(Mood, f32)> {
        let (mood, since) = self.life.mood?;
        let age = (now - since) as f32;
        (0.0..mood.seconds()).contains(&age).then_some((mood, age))
    }

    /// The player comes back from a game, maybe with something to be proud of.
    pub(crate) fn welcome_back(&mut self, now: f64) {
        let won = std::mem::take(&mut self.life.won);
        self.feel(if won { Mood::Proud } else { Mood::Hello }, now);
    }

    pub(crate) fn look_along(&mut self, button: Button, now: f64) {
        match button {
            Button::Left | Button::L1 => self.look_toward(-1.0, 0.0, now),
            Button::Right | Button::R1 => self.look_toward(1.0, 0.0, now),
            Button::Up => self.look_toward(0.0, 0.9, now),
            Button::Down => self.look_toward(0.0, -0.9, now),
            _ => {}
        }
    }

    /// The eyes follow the player for a moment. This asks for no frames, because whoever moves
    /// draws anyway.
    fn look_toward(&mut self, x: f32, y: f32, now: f64) {
        for (eye, to) in self.life.look.iter_mut().zip([x, y]) {
            eye.go(now, to, 0.16);
        }
        self.life.until = now + 1.1;
    }

    /// Notes where a character is drawn and what it shows, so that a finger finds it.
    pub(crate) fn stands(&self, spot: Spot, place: Option<Place>) {
        self.life.places[spot as usize].set(place);
    }

    fn touched(&self, screen: Screen, x: f32, y: f32) -> Option<(Spot, Part)> {
        if matches!(self.view, View::Ritual { .. } | View::Manual { .. } | View::Playing) {
            return None;
        }
        let spots: &[Spot] = match screen {
            Screen::Upper => &[Spot::Picture, Spot::Stage],
            Screen::Lower if self.panel == Panel::Passport => &[Spot::Pass],
            Screen::Lower => &[],
        };
        spots.iter().find_map(|spot| {
            let (area, view) = self.life.places[*spot as usize].get()?;
            let part = match spot {
                // All of the glass down to the edge, because the picture alone is small for a finger.
                Spot::Picture => {
                    let (right, low) = (area.x + area.w, area.y + 1.25 * area.h);
                    (x < right && y < low).then_some(Part::Head)
                }
                _ => avatar::part_at(&self.prefs.look, area, view, (x, y)),
            };
            part.map(|part| (*spot, part))
        })
    }

    /// A finger comes down. Returns whether it is on the character.
    pub(crate) fn grab_character(&mut self, screen: Screen, x: f32, y: f32, now: f64) -> bool {
        let Some((spot, part)) = self.touched(screen, x, y) else {
            // It still looks where the finger is, down to the lower screen if it has to.
            let (w, h) = self.size(screen);
            let across = (2.0 * x / w.max(1.0) - 1.0).clamp(-1.0, 1.0);
            let up = if screen == Screen::Lower { -1.0 } else { 1.0 - 2.0 * y / h.max(1.0) };
            self.look_toward(across, up.clamp(-1.0, 1.0), now);
            return false;
        };
        let at = (x, y);
        self.life.grab = Some(Grab { screen, spot, part, from: at, last: at, moved: false });
        self.follow_hand(x, y, now);
        if part != Part::Head {
            self.life.spin.hold(now);
        }
        true
    }

    /// Whatever a finger does that came down on the character. Returns whether there is one.
    pub(crate) fn hold_character(
        &mut self,
        screen: Screen,
        touch: Touch,
        x: f32,
        y: f32,
        now: f64,
    ) -> bool {
        let Some(mut grab) = self.life.grab.filter(|grab| grab.screen == screen) else {
            return false;
        };
        let place = self.life.places[grab.spot as usize].get();
        let Some((Rect { h: unit, .. }, _)) = place.filter(|_| touch != Touch::Down) else {
            // Another finger comes down, or its page closed in the meantime.
            self.drop_character(now);
            return false;
        };
        self.life.grab = None;
        self.last_input = now;
        match touch {
            Touch::Down => {}
            Touch::Move => {
                let far = (x - grab.from.0).hypot(y - grab.from.1);
                // A thumb on the small picture slips more than it means to.
                let slips = if grab.spot == Spot::Picture { 0.3 } else { 0.05 };
                if !grab.moved && far > slips * unit {
                    grab.moved = true;
                    if grab.part == Part::Head {
                        let time = self.seconds(0.3);
                        self.life.stroke.go(now, 1.0, time);
                        self.haptic(Feel(vec![Beat { at: 0, kind: Kind::Tick, force: 0.5 }]));
                    }
                }
                if grab.moved && grab.part != Part::Head {
                    self.life.spin.drag([5.0 * (x - grab.last.0) / unit, 0.0], now);
                }
                grab.last = (x, y);
                self.life.grab = Some(grab);
                self.follow_hand(x, y, now);
            }
            Touch::Up | Touch::Cancel => {
                let time = self.seconds(0.5);
                self.life.stroke.go(now, 0.0, time);
                self.let_go_of_character(now);
                if touch == Touch::Up && !grab.moved {
                    if self.leads_to_passport() {
                        self.visit_passport(now);
                    } else {
                        self.poke(grab.part, now);
                    }
                }
            }
        }
        true
    }

    /// Whether a tap on the character opens its page. There it is poked instead, and so it is where
    /// leaving would lose what is being typed, or the tour, which comes by itself only once.
    fn leads_to_passport(&self) -> bool {
        let types = matches!(self.panel, Panel::Name | Panel::Notes { writing: true });
        let stays = types || matches!(self.panel, Panel::Passport | Panel::Guide);
        matches!(self.view, View::Tab(_)) && !stays
    }

    fn visit_passport(&mut self, now: f64) {
        // Whatever was open puts its things away first.
        self.close_panel(now);
        // It grows out of the corner below the picture.
        let side = 52.0 * layout::lower(self);
        self.source = Rect::new(-side / 2.0, -side / 2.0, side, side);
        self.open_passport(now);
    }

    pub(crate) fn holds_character(&self) -> bool {
        self.life.grab.is_some()
    }

    /// Lets go of the character without any answer to the finger.
    pub(crate) fn drop_character(&mut self, now: f64) {
        if self.life.grab.take().is_some() {
            let time = self.seconds(0.5);
            self.life.stroke.go(now, 0.0, time);
            self.let_go_of_character(now);
        }
    }

    fn follow_hand(&mut self, x: f32, y: f32, now: f64) {
        let Some(grab) = self.life.grab else { return };
        let Some((area, _)) = self.life.places[grab.spot as usize].get() else { return };
        let (_, cy) = area.center();
        // The picture is at the left end of its glass.
        let cx = if grab.spot == Spot::Picture { area.x + area.h / 2.0 } else { area.center().0 };
        let reach = |far: f32| (3.0 * far / area.h).clamp(-1.0, 1.0);
        self.look_toward(reach(x - cx), reach(cy - 0.2 * area.h - y), now);
        self.life.until = now + 2.0;
        self.animate(now, 0.5);
    }

    fn poke(&mut self, part: Part, now: f64) {
        let (count, last) = self.life.pokes;
        let count = if now - last < AGAIN { count + 1 } else { 1 };
        self.life.pokes = (count, now);
        let mood = match part {
            // Whoever keeps poking it makes it laugh.
            _ if count >= 6 => {
                self.life.pokes.0 = 0;
                Mood::Dizzy
            }
            _ if count >= 3 => Mood::Show(LAUGHING),
            Part::Head => Mood::Poked,
            Part::Belly => Mood::Show(LAUGHING),
            Part::Hand => Mood::Show(HELLO),
            Part::Feet => Mood::Hop,
        };
        self.answer_player(mood, now);
    }

    /// The next gesture, for a player with the buttons in hand.
    pub(crate) fn gesture(&mut self, now: f64) {
        let mood = GESTURES[self.life.gesture % GESTURES.len()];
        self.life.gesture += 1;
        self.answer_player(mood, now);
    }

    /// The same reaction sounds and feels the same by touch and by button.
    fn answer_player(&mut self, mood: Mood, now: f64) {
        self.sound(match mood {
            Mood::Show(HELLO) => Sound::Slide,
            Mood::Hop => Sound::Select,
            Mood::Show(LAUGHING) => Sound::Row,
            Mood::Show(HOORAY) => Sound::On,
            Mood::Show(SURPRISED) => Sound::Toggle,
            Mood::Show(TADA) => Sound::Open,
            Mood::Show(HERO) => Sound::Key,
            Mood::Proud => Sound::Favorite,
            Mood::Dizzy => Sound::Off,
            _ => Sound::Bubble,
        });
        // In Still or Reduce motion, Y can ask for the proud pose even though
        // an achievement won't start a celebration on its own.
        let mood = if mood == Mood::Proud && self.is_calm() { Mood::Show(HOORAY) } else { mood };
        self.feel(mood, now);
    }

    /// The right stick: the character turns on its page, and looks there everywhere else.
    pub(crate) fn stick_character(&mut self, x: f32, y: f32, now: f64) {
        self.look_toward(x.clamp(-1.0, 1.0), (-y).clamp(-1.0, 1.0), now);
        if self.panel == Panel::Passport {
            self.wake(now);
            self.life.spin.push([7.0 * x, 0.0], true, now);
            self.let_go_of_character(now);
        }
    }

    /// It rolls out and faces the player again.
    fn let_go_of_character(&mut self, now: f64) {
        self.life.spin.release(true, now);
        if self.prefs.reduced_motion {
            // Nothing draws on the way back, so it doesn't travel.
            self.life.spin = Spin::new(now, [0.0; 3]);
            self.life.faced = 0.0;
            return self.animate(now, 0.05);
        }
        let around = self.life.spin.turned(now)[0] - self.life.faced;
        let ahead = self.life.spin.rolls(now);
        self.life.whirled |= (around - ahead).abs() > 1.6 * TAU;
        self.animate(now, 3.0);
    }

    pub(crate) fn keep_alive(&mut self, now: f64) {
        if self.life.whirled && self.life.spin.rolls(now).abs() < 0.25 {
            self.life.whirled = false;
            self.feel(Mood::Dizzy, now);
        }
        if !self.life.spin.is_moving(now) {
            self.life.faced = self.life.spin.turned(now)[0];
        }
        let charging = self.status.charging;
        if self.life.charging.replace(charging).is_some_and(|before| !before && charging) {
            self.feel(Mood::Fed, now);
        }
        if now > self.life.until
            && self.life.look[0].target().abs() + self.life.look[1].target().abs() > 0.0
        {
            self.life.look.iter_mut().for_each(|eye| eye.go(now, 0.0, 0.3));
        }
    }

    /// The character in its own stance, with everything that goes on right now.
    pub(crate) fn alive(&self, stance: Stance, now: f64) -> Pose {
        let mut pose = Pose { stance, ..Pose::default() };
        let tired = self.tiredness();
        let sleeps = stance.lids > 0.9;
        if tired > 0.0 && !sleeps {
            let drowsy = pose.stance.toward(&STANCES[ASLEEP].1, 0.34 * tired);
            pose.stance = if stance.is_settled() {
                // One that sits or lies stays there, and only its face gets tired.
                Stance { lids: drowsy.lids, face: drowsy.face, ..pose.stance }
            } else {
                drowsy
            };
            pose.stance.face.brows -= 0.25 * tired;
        }
        let stroke = self.life.stroke.at(now);
        if stroke > 0.0 {
            let face = &mut pose.stance.face;
            face.glad = face.glad.max(stroke);
            face.brows += 0.4 * stroke;
        }
        let by_hand = self.feeling(now).is_some_and(|(mood, _)| mood.by_hand());
        if self.prefs.reduced_motion {
            if let Some((mood, _)) = self.feeling(now) {
                // Only its face answers, and nothing moves on the way there.
                pose.stance.face = self.answer(mood, &pose.stance).face;
            }
            return pose;
        }
        if self.is_calm() {
            // It only answers, and stands still before and after.
            if by_hand {
                self.react(&mut pose, now);
            }
            return pose;
        }
        let turn = |period: f64| ((now / period) * std::f64::consts::TAU).sin() as f32;
        pose.breath = turn(if sleeps { 5.2 } else { 3.6 });
        pose.sway = turn(1.25);
        pose.lean = 0.55 * turn(9.0);
        pose.swing = [0.035 * turn(3.6), 0.05 * turn(2.9)];
        if !sleeps {
            pose.blink = blink(now);
            let [x, y] = [0, 1].map(|i| self.life.look[i].at(now));
            let own = wander(now);
            let follows = (x.abs() + y.abs()).min(1.0);
            let gaze = &mut pose.stance.face.gaze;
            gaze[0] = (gaze[0] + own[0] * (1.0 - follows) + x).clamp(-1.0, 1.0);
            gaze[1] = (gaze[1] + own[1] * (1.0 - follows) + y).clamp(-1.0, 1.0);
            // The head goes a bit of the way.
            pose.stance.head[2] += 0.09 * (x + 0.5 * own[0] * (1.0 - follows));
            pose.stance.head[1] -= 0.05 * y;
        }
        if stroke > 0.0 {
            // It leans into the hand.
            let [x, _] = [0, 1].map(|i| self.life.look[i].at(now));
            pose.stance.head[0] -= stroke * (0.13 * x + 0.03 * (now * 5.0).sin() as f32);
            pose.stance.head[1] += 0.1 * stroke;
            pose.squash += 0.015 * stroke;
        }
        if self.hears_music() && !sleeps {
            self.dance(&mut pose, now);
        }
        self.react(&mut pose, now);
        pose
    }

    /// It celebrates `time` seconds after an achievement, on the panel of a running game.
    pub(crate) fn cheering(&self, time: f32) -> Pose {
        let mut pose = Pose { stance: STANCES[HOORAY].1, ..Pose::default() };
        if !self.is_calm() {
            let turn = time * 7.0;
            pose.sway = turn.sin();
            pose.lean = 0.8 * (0.5 * turn).sin();
            pose.hop = 0.09 * turn.sin().abs();
            pose.swing = [0.12 * turn.cos(), 0.0];
        }
        pose
    }

    /// 0 when it is awake, and up to 1 late at night or with an empty battery.
    fn tiredness(&self) -> f32 {
        if self.status.clock.is_empty() {
            return 0.0;
        }
        let hour = self.status.minute as f32 / 60.0;
        let night = if hour < 5.0 { 1.0 } else { (hour - 22.5).clamp(0.0, 1.0) };
        let empty = self.status.battery.is_some_and(|level| level <= 15) && !self.status.charging;
        if empty { 1.0 } else { 0.8 * night }
    }

    /// It nods and steps from one leg to the other with the music.
    fn dance(&self, pose: &mut Pose, now: f64) {
        let beat = self.music_place(now) * self.song_beats() / 60.0;
        // A fast track is felt at half its pace.
        let beat = if self.song_beats() > 100.0 { beat / 2.0 } else { beat };
        let nod = (0.5 + 0.5 * (beat * std::f64::consts::TAU).cos() as f32).powi(3);
        let step = (beat * std::f64::consts::PI).sin() as f32;
        pose.stance.head[1] += 0.055 * nod;
        pose.stance.head[0] += 0.03 * step;
        pose.lean += 0.8 * step;
        pose.squash += 0.012 * nod;
        pose.swing[1] += 0.09 * step;
    }

    fn react(&self, pose: &mut Pose, now: f64) {
        let Some((mood, age)) = self.feeling(now) else { return };
        let long = mood.seconds();
        let much = phase(age, 0.0, 0.28) * (1.0 - phase(age, long - 0.45, long));
        let wag = (age * 11.0).sin();
        // Small jumps, one after the other. The landing presses it together.
        let jumps = |pose: &mut Pose, count: f32, high: f32| {
            let t = (age - 0.15) / 0.46;
            if (0.0..count).contains(&t) {
                let up = t.fract();
                pose.hop += high * 4.0 * up * (1.0 - up);
                pose.squash += 0.05 * (1.0 - (up * 6.0).min(1.0)).max((up * 6.0 - 5.0).max(0.0));
                pose.swing[0] += 0.3 * (up - 0.5);
            }
        };
        match mood {
            Mood::Hello => pose.sway = wag,
            Mood::Show(HELLO) => pose.sway = wag,
            Mood::Proud => {
                pose.sway = wag;
                jumps(pose, 9.0, 0.17);
            }
            Mood::Show(HOORAY) => jumps(pose, 3.0, 0.14),
            Mood::Show(LAUGHING) => pose.sway = (age * 16.0).sin(),
            Mood::Show(DANCING) => (pose.sway, pose.lean) = ((age * 8.0).sin(), (age * 4.0).sin()),
            Mood::Show(SURPRISED) => jumps(pose, 1.0, 0.16),
            Mood::Show(_) | Mood::Curious => {}
            Mood::Ready => jumps(pose, 2.0, 0.12),
            Mood::Fed => jumps(pose, 1.0, 0.1),
            Mood::Hop => jumps(pose, 2.0, 0.34),
            Mood::Poked => {
                // Pressed together, and it swings back like a spring.
                let spring = (-5.5 * age).exp() * (age * 17.0).cos();
                pose.squash += 0.1 * spring;
                pose.swing[0] += 0.35 * spring;
                pose.stance.head[0] += 0.12 * spring;
            }
            Mood::Dizzy => {
                pose.lean += 1.1 * much * (age * 5.0).sin();
                pose.stance.head[0] += 0.16 * much * (age * 5.0).sin();
                pose.stance.head[1] += 0.12 * much * (age * 5.0).cos();
            }
        }
        let to = self.answer(mood, &pose.stance);
        let own = pose.stance;
        pose.stance = own.toward(&to, much);
        pose.blink *= 1.0 - much * to.face.glad;
    }
    /// How it holds itself while it feels something.
    fn answer(&self, mood: Mood, own: &Stance) -> Stance {
        let mut to = *own;
        match mood {
            Mood::Hello => return STANCES[HELLO].1,
            Mood::Proud => return STANCES[HOORAY].1,
            Mood::Show(index) => return STANCES[index].1,
            Mood::Ready => {
                (to.face.smile, to.face.brows, to.lids) = (1.0, 0.8, 0.0);
                to.arms = [[0.5, 0.75]; 2];
                to.elbows = [[0.5, 1.1]; 2];
            }
            Mood::Fed => {
                (to.face.smile, to.face.glad, to.lids) = (1.0, 1.0, 0.0);
                to.head = [0.1, -0.06, to.head[2]];
            }
            Mood::Curious => {
                // The bell is on its left.
                (to.face.gaze, to.face.brows, to.lids) = ([1.0, 0.25], 1.0, 0.0);
                to.head = [-0.08, to.head[1], 0.42];
            }
            Mood::Poked => {
                (to.face.brows, to.face.smile, to.lids) = (1.0, 0.8, 0.0);
            }
            Mood::Hop => {
                (to.face.smile, to.face.brows, to.lids) = (1.0, 0.6, 0.0);
                to.arms = [[1.0, 0.1]; 2];
                to.elbows = [[0.3, 0.2]; 2];
            }
            Mood::Dizzy => {
                (to.lids, to.face.brows, to.face.gaze) = (0.55, 0.6, [0.0, 0.5]);
                to.arms = [[0.7, 0.3]; 2];
            }
        }
        to
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Effect;
    use crate::paint::Painter;
    use crate::prefs::Prefs;
    use crate::text::Fonts;

    fn check_answer(app: &mut App, now: f64, mood: Mood, sound: Sound) {
        assert_eq!(app.feeling(now), Some((mood, 0.0)));
        let shape = Feel::new(sound, app.prefs.clicks).scaled(app.prefs.rumble);
        assert!(matches!(app.effects.as_slice(),
            [Effect::Haptic(feel), Effect::Sound(cue, _)] if *feel == shape && *cue == sound
        ));
        app.effects.clear();
    }

    /// Taps the middle of the character's place, or another part of it, on whatever screen it is.
    fn tap(app: &mut App, p: &mut Painter, spot: Spot, share: (f32, f32), now: f64) -> bool {
        app.tick(now);
        app.draw(Screen::Upper, p, now);
        app.draw(Screen::Lower, p, now);
        let Some((area, _)) = app.life.places[spot as usize].get() else { return false };
        let (x, y) = (area.x + share.0 * area.w, area.y + share.1 * area.h);
        if let Some([upper, _]) = app.halves(now) {
            app.touch_alone(Touch::Down, upper.x + x, upper.y + y, now + 0.01);
            app.touch_alone(Touch::Up, upper.x + x, upper.y + y, now + 0.08);
        } else {
            app.touch(Screen::Upper, Touch::Down, x, y, now + 0.01);
            app.touch(Screen::Upper, Touch::Up, x, y, now + 0.08);
        }
        true
    }

    #[test]
    fn a_tap_on_the_character_opens_its_page_from_everywhere() {
        let two = |w, h, wide, high| (Some(((w, h), (wide, high))), None);
        let one = |w, h| (None, Some((w, h)));
        let shapes = [
            two(1920.0, 1080.0, 1240.0, 1080.0),
            two(640.0, 480.0, 640.0, 480.0),
            two(3840.0, 2160.0, 2480.0, 2160.0),
            one(1920.0, 1080.0),
            one(1280.0, 960.0),
            one(720.0, 720.0),
            one(1080.0, 2400.0),
        ];
        let rooms = [
            Panel::Closed,
            Panel::Hub,
            Panel::Tray,
            Panel::Mixer,
            Panel::Activity,
            Panel::Looks,
            Panel::Stamps,
            Panel::Guestbook,
        ];
        let mut p = Painter::new(Fonts::new(None));
        for (screens, alone) in shapes {
            let mut stages = 0;
            for room in rooms {
                for spot in [Spot::Picture, Spot::Stage] {
                    let mut app = App::new(Prefs::default(), Fonts::new(None));
                    if let Some((upper, lower)) = screens {
                        app.resize(Screen::Upper, upper.0, upper.1);
                        app.resize(Screen::Lower, lower.0, lower.1);
                    }
                    app.stand_alone(alone);
                    if room != Panel::Closed {
                        app.open_room(room, crate::rooms::Spot::Back, 1.0);
                    }
                    let what = format!("{screens:?} {alone:?} {room:?} {spot:?}");
                    let shares: &[(f32, f32)] = match spot {
                        // Its middle, and close to the corners of the glass.
                        Spot::Picture => &[(0.2, 0.5), (0.02, 0.05), (0.95, 0.95)],
                        _ => &[(0.5, 0.5)],
                    };
                    let own = app.view;
                    for (step, share) in shares.iter().enumerate() {
                        let now = 5.0 + 5.0 * step as f64;
                        if !tap(&mut app, &mut p, spot, *share, now) {
                            let hidden = app.is_alone() && room != Panel::Closed;
                            assert!(spot == Spot::Stage || hidden, "{what}: no picture");
                            continue;
                        }
                        stages += u32::from(spot == Spot::Stage);
                        assert_eq!(app.panel, Panel::Passport, "{what} {share:?}");
                        // On its own page it is poked, and B leads back.
                        app.effects.clear();
                        if tap(&mut app, &mut p, Spot::Stage, (0.5, 0.5), now + 1.5) {
                            assert_eq!(app.panel, Panel::Passport, "{what}: a poke");
                            assert!(!app.effects.is_empty(), "{what}: it answers");
                        }
                        app.button(Button::B, now + 3.0);
                        assert_eq!((app.panel, app.view), (Panel::Closed, own), "{what}");
                    }
                }
            }
            assert!(stages >= 2 || alone.is_some(), "{screens:?}: the large one was there");
        }
    }

    #[test]
    fn a_drag_or_typing_never_leaves_the_page() {
        let mut p = Painter::new(Fonts::new(None));
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.draw(Screen::Upper, &mut p, 1.0);
        let (area, _) = app.life.places[Spot::Picture as usize].get().expect("the picture");
        let (x, y) = area.center();
        app.touch(Screen::Upper, Touch::Down, x, y, 2.0);
        app.touch(Screen::Upper, Touch::Move, x + area.h, y, 2.1);
        app.touch(Screen::Upper, Touch::Up, x + area.h, y, 2.2);
        assert_eq!(app.panel, Panel::Closed);
        // A thumb that slips a little still taps.
        app.touch(Screen::Upper, Touch::Down, x, y, 3.0);
        app.touch(Screen::Upper, Touch::Move, x + 0.2 * area.h, y, 3.1);
        app.touch(Screen::Upper, Touch::Up, x + 0.2 * area.h, y, 3.2);
        assert_eq!(app.panel, Panel::Passport);
        // The bell and the clock are no part of it.
        app.close_panel(4.0);
        app.touch(Screen::Upper, Touch::Down, x + 3.0 * area.w, y, 5.0);
        app.touch(Screen::Upper, Touch::Up, x + 3.0 * area.w, y, 5.1);
        assert_eq!(app.panel, Panel::Closed);
        app.ask_name(crate::app::Naming::Folder, "Half a na".into(), 6.0);
        tap(&mut app, &mut p, Spot::Picture, (0.2, 0.5), 9.0);
        assert_eq!(app.panel, Panel::Name, "what was typed stays");
        app.close_panel(10.0);
        app.open_guide(11.0);
        tap(&mut app, &mut p, Spot::Picture, (0.2, 0.5), 14.0);
        assert_eq!(app.panel, Panel::Guide, "the tour goes on");
    }

    #[test]
    fn y_always_gets_an_answer_even_when_achievements_are_quiet() {
        for (motion, reduced_motion) in
            [(Motion::Turn, false), (Motion::Still, false), (Motion::Turn, true)]
        {
            let prefs = Prefs { motion, reduced_motion, ..Prefs::default() };
            let mut app = App::new(prefs, Fonts::new(None));
            app.panel = Panel::Passport;
            app.life.won = true;
            app.welcome_back(0.0);
            let calm = reduced_motion || motion == Motion::Still;
            assert_eq!(app.feeling(0.0), (!calm).then_some((Mood::Proud, 0.0)));
            let finale = if calm { Mood::Show(HOORAY) } else { Mood::Proud };
            let answers = [
                (Mood::Show(HELLO), Sound::Slide),
                (Mood::Hop, Sound::Select),
                (Mood::Show(LAUGHING), Sound::Row),
                (Mood::Show(HOORAY), Sound::On),
                (Mood::Show(SURPRISED), Sound::Toggle),
                (Mood::Show(TADA), Sound::Open),
                (Mood::Show(HERO), Sound::Key),
                (finale, Sound::Favorite),
            ];
            for (i, (mood, sound)) in answers.into_iter().enumerate() {
                let now = 1.0 + i as f64;
                app.room_button(Button::Y, now);
                check_answer(&mut app, now, mood, sound);
            }
            let pose = app.alive(Stance::default(), 8.4);
            assert_eq!(pose.stance.face, STANCES[HOORAY].1.face);
            if reduced_motion {
                assert_eq!(pose.hop, 0.0);
                assert_eq!(pose.stance.arms, Stance::default().arms);
            }
        }
    }

    #[test]
    fn a_poke_follows_the_part_then_the_laughter_and_dizziness() {
        for clicks in [false, true] {
            let mut app = App::new(Prefs { clicks, ..Prefs::default() }, Fonts::new(None));
            let mut now = 0.0;
            for (part, mood, sound) in [
                (Part::Head, Mood::Poked, Sound::Bubble),
                (Part::Feet, Mood::Hop, Sound::Select),
                (Part::Hand, Mood::Show(HELLO), Sound::Slide),
                (Part::Belly, Mood::Show(LAUGHING), Sound::Row),
            ] {
                now += 2.0;
                app.poke(part, now);
                check_answer(&mut app, now, mood, sound);
            }
            now += 2.0;
            for i in 1..=7 {
                now += 0.25;
                app.poke(Part::Head, now);
                let (mood, sound) = match i {
                    3..=5 => (Mood::Show(LAUGHING), Sound::Row),
                    6 => (Mood::Dizzy, Sound::Off),
                    _ => (Mood::Poked, Sound::Bubble),
                };
                check_answer(&mut app, now, mood, sound);
            }
        }
    }

    #[test]
    fn muting_and_turning_off_vibration_are_independent() {
        let mut app = App::new(Prefs { volume: 0, ..Prefs::default() }, Fonts::new(None));
        app.poke(Part::Feet, 1.0);
        assert!(matches!(app.effects.as_slice(), [Effect::Haptic(feel)] if !feel.0.is_empty()));
        app.effects.clear();
        app.prefs.volume = 1;
        app.prefs.haptics = false;
        app.gesture(2.0);
        assert!(matches!(app.effects.as_slice(), [Effect::Sound(Sound::Slide, _)]));
    }

    #[test]
    fn it_blinks_now_and_then_and_looks_ahead_most_of_the_time() {
        let times = (0..60_000).map(|i| f64::from(i) / 100.0);
        let shut = times.clone().filter(|t| blink(*t) > 0.5).count();
        assert!((400..3000).contains(&shut), "{shut} of 60000");
        for time in times {
            let [x, y] = wander(time);
            assert!(x.abs() <= 1.0 && y.abs() <= 1.0);
        }
    }

    #[test]
    fn nothing_jumps_from_one_frame_to_the_next() {
        for frame in 0..24_000 {
            let (a, b) = (f64::from(frame) / 120.0, f64::from(frame + 1) / 120.0);
            assert!((blink(a) - blink(b)).abs() < 0.3, "{a}");
            let (from, to) = (wander(a), wander(b));
            assert!((0..2).all(|i| (from[i] - to[i]).abs() < 0.3), "{a}");
        }
    }
}

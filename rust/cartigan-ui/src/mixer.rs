//! Everything that makes a noise, with a slider each, and the bar for the volume buttons.

use crate::app::{Access, App, Button, Effect, Panel, Screen};
use crate::audio::Sound;
use crate::ayn::Grip;
use crate::geometry::Rect;
use crate::haptics::Feel;
use crate::hub;
use crate::layout::Action;
use crate::paint::{Align, Painter};
use crate::prefs::VOLUMES;
use crate::rooms::{self, Spot};
use crate::sheets::Desk;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::theme::{Color, SHADOW, Theme};
use crate::tween::{Tween, ease_out};

/// How long the bar stays after the last press.
const STAYS: f64 = 1.7;
/// Sound that comes back after it was turned all the way down starts here. Rocker.java has the same.
const QUIET: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fader {
    /// Games, videos and Cartigan itself.
    Media,
    /// How bright both screens are.
    Light,
    Music,
    Sounds,
    Notices,
    Alarm,
}

impl Fader {
    pub const ALL: [Self; 6] =
        [Self::Media, Self::Light, Self::Music, Self::Sounds, Self::Notices, Self::Alarm];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Media => "Games and media",
            Self::Light => "Brightness",
            Self::Music => "Cartigan music",
            Self::Sounds => "Cartigan sounds",
            Self::Notices => "Notifications",
            Self::Alarm => "Alarm",
        }
    }

    pub(crate) fn about(self) -> &'static str {
        match self {
            Self::Media => "How loud games, videos and Cartigan are together.",
            Self::Light => "One slider for both screens. A makes them dim, and bright again.",
            Self::Music => "The music while you browse. It stays quiet during a game.",
            Self::Sounds => "The chimes and clicks of buttons and menus.",
            Self::Notices => "Messages from your other apps.",
            Self::Alarm => "Android keeps the alarm from going silent.",
        }
    }

    pub(crate) fn icon(self) -> &'static Skin {
        match self {
            Self::Media => &data::LINE_SPEAKER,
            Self::Light => &data::LINE_SUN,
            Self::Music => &data::LINE_MUSIC,
            Self::Sounds => &data::LINE_GAMEPAD,
            Self::Notices => &data::LINE_BELL,
            Self::Alarm => &data::LINE_CLOCK,
        }
    }

    /// Its place among the volumes that Android keeps.
    fn stream(self) -> Option<usize> {
        match self {
            Self::Media => Some(0),
            Self::Notices => Some(1),
            Self::Alarm => Some(2),
            Self::Light | Self::Music | Self::Sounds => None,
        }
    }
}

/// Android's volumes for media, notifications and the alarm, in its own steps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Levels {
    pub now: [u8; 3],
    /// The alarm can't be silent.
    pub min: [u8; 3],
    pub max: [u8; 3],
    /// Where the sound goes, such as the name of headphones.
    pub output: String,
}

/// What the page and the bar remember.
#[derive(Debug, Clone)]
pub struct Mixer {
    pub(crate) levels: Levels,
    /// How loud each was before it was muted, until it moves by itself or by hand.
    before: [f32; 6],
    /// Where each slider is on its way to.
    shown: [Tween; 6],
    /// When the bar came up, and the last press.
    bar: Option<(f64, f64)>,
    /// When the same slider last showed a press on top of the app above.
    above: f64,
    /// When Cartigan changed each of Android's volumes last.
    own: [f64; 3],
    /// When each of them moved last, and whether it wanted to go past its end.
    moved: [(f64, bool); 6],
    hold: Option<Hold>,
}

/// A volume that goes on up or down while a button or a finger stays on it.
#[derive(Debug, Clone, Copy)]
struct Hold {
    fader: Fader,
    up: bool,
    next: f64,
    steps: u32,
}

/// Seconds until a held button repeats, and between the steps, which get closer.
const WAIT: f64 = 0.32;
const SLOW: f64 = 0.11;
const FAST: f64 = 0.045;

/// Reports in this time after a change of its own can be older than the change.
const ECHO: f64 = 0.4;

impl Default for Mixer {
    fn default() -> Self {
        Self {
            levels: Levels::default(),
            before: [0.0; 6],
            shown: [Tween::still(0.0); 6],
            bar: None,
            above: f64::MIN,
            own: [f64::MIN; 3],
            moved: [(f64::MIN, false); 6],
            hold: None,
        }
    }
}

/// Where a slider's track is within its row.
fn track(row: Rect, c: f32) -> Rect {
    Rect::new(row.x + 92.0 * c, row.y + 25.0 * c, row.w - 140.0 * c, 11.0 * c)
}

/// The keys at the ends of a track, one step down and one step up.
fn ends(line: Rect, c: f32) -> [Rect; 2] {
    let half = 14.0 * c;
    let (_, y) = line.center();
    [line.x - 22.0 * c, line.x + line.w + 22.0 * c]
        .map(|x| Rect::new(x - half, y - half, 2.0 * half, 2.0 * half))
}

/// Every place on the page that can be pressed.
pub fn spots(at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![
        (at(326.0, 12.0, 82.0, 34.0), Spot::Back),
        (at(214.0, 12.0, 104.0, 34.0), Spot::ToTones),
    ];
    for index in 0..Fader::ALL.len() {
        let y = 54.0 + 51.0 * index as f32;
        // The button to mute lies on its row, so it goes first.
        all.push((at(17.0, y + 4.5, 39.0, 39.0), Spot::Mute(index)));
        for (up, x) in [(false, 67.0), (true, 361.0)] {
            all.push((at(x, y + 13.0, 34.0, 35.0), Spot::Nudge(index, up)));
        }
        all.push((at(11.0, y, 396.0, 48.0), Spot::Fader(index)));
    }
    all
}

/// The slider under a finger, and how far along it the finger is.
pub fn grab(app: &App, x: f32, y: f32) -> Option<(usize, f32)> {
    let c = rooms::origin(app).0;
    if matches!(rooms::hit(app, x, y), Some(Spot::Nudge(..))) {
        return None;
    }
    rooms::spots(app).into_iter().find_map(|(rect, spot)| match spot {
        Spot::Fader(index) if rect.contains(x, y) => {
            let line = track(rect, c);
            (x > line.x - 10.0 * c).then(|| (index, share_at(line, x)))
        }
        _ => None,
    })
}

/// How far along its slider a finger is that began there.
pub fn follow(app: &App, index: usize, x: f32) -> Option<f32> {
    let (rect, _) = rooms::spots(app).into_iter().find(|(_, spot)| *spot == Spot::Fader(index))?;
    Some(share_at(track(rect, rooms::origin(app).0), x))
}

fn share_at(line: Rect, x: f32) -> f32 {
    ((x - line.x) / line.w).clamp(0.0, 1.0)
}

impl App {
    /// What Android says its volumes are. Changes show in the bar, whoever made them.
    pub fn set_levels(&mut self, mut levels: Levels, now: f64) {
        for at in 0..levels.now.len() {
            if now - self.mixer.own[at] < ECHO {
                levels.now[at] = self.mixer.levels.now[at];
            }
            if levels.now[at] != self.mixer.levels.now[at] {
                // Another app or Android's own slider did it.
                for fader in Fader::ALL.into_iter().filter(|fader| fader.stream() == Some(at)) {
                    self.mixer.before[fader as usize] = 0.0;
                }
            }
        }
        let known = self.mixer.levels.max[0] > 0;
        let louder = self.mixer.levels.now[0] != levels.now[0];
        let moved = self.mixer.levels.output != levels.output;
        self.mixer.levels = levels;
        if moved {
            // The speakers and headphones have their own sound.
            self.follow_bands(now, false);
        }
        for fader in [Fader::Media, Fader::Notices, Fader::Alarm] {
            self.follow_fader(fader, now);
        }
        let above = now - self.mixer.above < STAYS;
        if known && louder && !above && self.panel != Panel::Mixer && !self.strip_open() {
            self.show_bar(now);
        }
    }

    /// One step now, and more of them until [`Self::release_volume`].
    pub(crate) fn hold_volume(&mut self, fader: Fader, up: bool, now: f64) {
        self.nudge(fader, up, now);
        self.mixer.hold = Some(Hold { fader, up, next: now + WAIT, steps: 0 });
    }

    pub fn release_volume(&mut self) {
        if self.mixer.hold.take().is_some_and(|hold| hold.fader.stream().is_none()) {
            self.save();
        }
    }

    pub(crate) fn is_holding_volume(&self) -> bool {
        self.mixer.hold.is_some()
    }

    pub(crate) fn keep_nudging(&mut self, now: f64) {
        let Some(mut hold) = self.mixer.hold.filter(|hold| now >= hold.next) else { return };
        // At the end there is nothing left to do.
        let share = self.loudness(hold.fader);
        if share == if hold.up { 1.0 } else { 0.0 } {
            return self.release_volume();
        }
        self.nudge(hold.fader, hold.up, now);
        hold.steps += 1;
        // Never several steps at once after a slow frame.
        hold.next = now + (SLOW - 0.009 * f64::from(hold.steps)).max(FAST);
        self.mixer.hold = Some(hold);
        let shows = self.panel == Panel::Mixer || self.strip_open();
        if hold.fader == Fader::Media && !shows {
            self.show_bar(now);
        }
    }

    /// How much a volume still shows that it moved, from 1 to 0.
    fn kick(&self, fader: Fader, now: f64) -> f32 {
        let since = (now - self.mixer.moved[fader as usize].0) as f32;
        if self.prefs.reduced_motion || since < 0.0 { 0.0 } else { (1.0 - since / 0.3).max(0.0) }
    }

    /// How far it shakes because it can't go on, from -1 to 1.
    fn shake(&self, fader: Fader, now: f64) -> f32 {
        let (_, past) = self.mixer.moved[fader as usize];
        let kick = self.kick(fader, now);
        if past { kick * (kick * 14.0).sin() } else { 0.0 }
    }

    /// The volume buttons on the device: up, down, or 0 to mute. Until [`Self::release_volume`]
    /// it goes on.
    pub fn rocker(&mut self, step: i32, now: f64) {
        if step == 0 {
            self.mute(Fader::Media, now);
        } else {
            self.hold_volume(Fader::Media, step > 0, now);
        }
        if self.panel != Panel::Mixer && !self.strip_open() {
            self.show_bar(now);
        }
    }

    /// The slider on top of the app above shows this press, so the lower screen needs no second one.
    pub fn volume_above(&mut self, now: f64) {
        self.mixer.above = now;
        if self.mixer.bar.take().is_some() {
            self.animate(now, 0.05);
        }
    }

    pub(crate) fn open_mixer(&mut self, now: f64) {
        for fader in Fader::ALL {
            self.follow_fader(fader, now);
        }
        self.open_room(Panel::Mixer, Spot::Fader(0), now);
    }

    fn show_bar(&mut self, now: f64) {
        let since = self.mixer.bar.filter(|(_, last)| now - last < STAYS);
        self.mixer.bar = Some((since.map_or(now, |(since, _)| since), now));
        self.animate(now, STAYS + 0.3);
    }

    /// From 0 to 1.
    pub(crate) fn loudness(&self, fader: Fader) -> f32 {
        match (fader.stream(), fader) {
            (Some(at), _) => {
                let low = self.mixer.levels.min[at];
                f32::from(self.mixer.levels.now[at].saturating_sub(low)) / self.steps(at)
            }
            (_, Fader::Light) => self.brightness(),
            (_, Fader::Music) => f32::from(self.prefs.music_volume) / 100.0,
            _ => f32::from(self.prefs.volume) / f32::from(VOLUMES),
        }
    }

    /// How many steps one of Android's volumes has.
    fn steps(&self, at: usize) -> f32 {
        let levels = &self.mixer.levels;
        f32::from(levels.max[at].saturating_sub(levels.min[at]).max(1))
    }

    /// The media volume in words, for a row of a menu.
    pub(crate) fn loudness_text(&self) -> String {
        if self.mixer.levels.max[0] == 0 {
            String::new()
        } else {
            percent(self.loudness(Fader::Media))
        }
    }

    /// Whether Android still has to let Cartigan change it. Then every touch leads to its page.
    pub(crate) fn is_locked(&self, fader: Fader) -> bool {
        fader == Fader::Light && !self.power.device.may_change
    }

    pub(crate) fn loudness_label(&self, fader: Fader) -> String {
        if self.is_locked(fader) {
            return "Allow first".into();
        }
        let share = self.loudness(fader);
        // Android never lets some of them go silent.
        let least = fader.stream().is_some_and(|at| self.mixer.levels.min[at] > 0);
        match (share < 0.005, least) {
            (true, _) if fader == Fader::Light => "Lowest".into(),
            (true, false) => "Muted".into(),
            (true, true) => "Lowest".into(),
            _ => percent(share),
        }
    }

    pub(crate) fn follow_fader(&mut self, fader: Fader, now: f64) {
        let (to, time) = (self.loudness(fader), self.seconds(0.2));
        self.mixer.shown[fader as usize].go(now, to, time);
    }

    pub(crate) fn set_loudness(&mut self, fader: Fader, share: f32, now: f64) {
        let share = share.clamp(0.0, 1.0);
        let before = self.loudness(fader);
        self.mixer.before[fader as usize] = 0.0;
        match (fader.stream(), fader) {
            (Some(at), _) => {
                let level = self.mixer.levels.min[at] + (share * self.steps(at)).round() as u8;
                if level != self.mixer.levels.now[at] {
                    self.mixer.levels.now[at] = level;
                    self.mixer.own[at] = now;
                    self.effects.push(Effect::Level { stream: at, level });
                }
            }
            (_, Fader::Light) => {
                if !self.set_light(share, now) {
                    return;
                }
            }
            (_, Fader::Music) => {
                self.prefs.music_volume = (share * 100.0).round() as u8;
                // Turning it up is asking for it.
                if self.prefs.music_volume > 0 && before == 0.0 {
                    self.prefs.music_on = true;
                    (self.music.on, self.music.asked) = (true, true);
                }
            }
            _ => self.prefs.volume = (share * f32::from(VOLUMES)).round() as u8,
        }
        self.follow_fader(fader, now);
        if self.loudness(fader) != before {
            self.mixer.moved[fader as usize] = (now, false);
        }
        self.animate(now, 0.32);
        // A sample of how loud it is now.
        if self.loudness(fader) != before && !matches!(fader, Fader::Music | Fader::Light) {
            self.sound(Sound::Move);
        }
    }

    pub(crate) fn nudge(&mut self, fader: Fader, up: bool, now: f64) {
        let step = match (fader.stream(), fader) {
            (Some(at), _) => 1.0 / self.steps(at),
            (_, Fader::Light | Fader::Music) => 0.05,
            _ => 1.0 / f32::from(VOLUMES),
        };
        let from = self.loudness(fader);
        let to = (from + if up { step } else { -step }).clamp(0.0, 1.0);
        let to = if fader == Fader::Light { self.next_light(to, up) } else { to };
        self.mixer.moved[fader as usize] = (now, (to - from).abs() < 0.001);
        self.animate(now, 0.32);
        if (to - from).abs() < 0.001 {
            return self.sound(Sound::Edge);
        }
        self.set_loudness(fader, to, now);
        self.haptic(Feel::notch(self.loudness(fader)));
    }

    pub(crate) fn mute(&mut self, fader: Fader, now: f64) {
        let loud = self.loudness(fader);
        let back = self.mixer.before[fader as usize];
        if fader == Fader::Light {
            // Never in the dark.
            let dim = loud > 0.15;
            let bright = if back > 0.15 { back } else { 0.7 };
            self.set_loudness(fader, if dim { 0.1 } else { bright }, now);
            if dim {
                self.mixer.before[fader as usize] = loud;
            }
        } else if loud > 0.0 {
            self.set_loudness(fader, 0.0, now);
            self.mixer.before[fader as usize] = loud;
        } else {
            // Whoever turned it all the way down didn't ask for what it was once.
            self.set_loudness(fader, if back > 0.0 { back } else { QUIET }, now);
        }
    }

    pub(crate) fn mixer_button(&mut self, button: Button, now: f64) {
        let own = match self.spot {
            Spot::Fader(index) => Some(index),
            _ => None,
        };
        match (button, own) {
            (Button::Left | Button::Right, Some(index)) => {
                self.nudge(Fader::ALL[index], button == Button::Right, now);
                self.save();
            }
            (Button::Up | Button::Down, _) => {
                let place = own.map_or(0, |index| index + 1);
                let next = if button == Button::Down { place + 1 } else { place.wrapping_sub(1) };
                if next > Fader::ALL.len() {
                    return self.sound(Sound::Edge);
                }
                self.spot = if next == 0 { Spot::Back } else { Spot::Fader(next - 1) };
                self.sound(Sound::Move);
                self.animate(now, 0.1);
            }
            (Button::Y, _) => self.open_tones(now),
            (Button::X, _) if self.power.device.below == 1 => {
                self.effects.push(Effect::Allow(Access::Below));
            }
            _ => self.sound(Sound::Edge),
        }
    }
}

fn percent(share: f32) -> String {
    format!("{}%", (share * 100.0).round())
}

/// A slider like on the 3DS: a deep groove, a filled part and a knob to grab.
/// `kick` swells the knob right after a step.
fn slider(p: &mut Painter, t: &Theme, c: f32, line: Rect, (share, kick): (f32, f32), near: f32) {
    let round = line.h / 2.0;
    let x = line.x + round + (line.w - line.h) * share;
    let full = if share > 0.0 { (x - line.x + round) / line.w } else { 0.0 };
    hub::tube(p, t, c, line, full, t.accent);
    let side = (20.0 + 3.0 * near + 4.0 * kick) * c;
    if kick > 0.0 {
        let glow = side + 9.0 * kick * c;
        let halo = Rect::new(x - glow / 2.0, line.center().1 - glow / 2.0, glow, glow);
        p.fill(halo, glow / 2.0, t.accent.alpha(0.26 * kick));
    }
    let dot = t.edge.mix(t.accent, near);
    knob(p, t, c, (x, line.center().1), side, dot);
}

/// The white knob of a slider, with a dot in the middle.
pub(crate) fn knob(p: &mut Painter, t: &Theme, c: f32, (x, y): (f32, f32), side: f32, dot: Color) {
    let knob = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
    p.soft(knob.offset(0.0, 1.8 * c), side / 2.0, 3.0 * c, Color::BLACK.alpha(0.3));
    p.gradient(knob, side / 2.0, Color::WHITE, Color::WHITE.mix(SHADOW, 0.1));
    p.stroke(knob, side / 2.0, 0.9 * c, t.edge);
    p.fill(knob.inset(side * 0.32), side, dot);
}

/// The speaker, with a wave that leaves it when it gets louder or quieter.
fn speaker(p: &mut Painter, c: f32, rect: Rect, share: f32, kick: f32, ink: Color) {
    let icon = if share < 0.005 { &data::LINE_VOLUME_DOWN } else { &data::LINE_VOLUME_UP };
    if kick > 0.0 {
        let ring = rect.scaled(1.0 + 0.75 * (1.0 - kick));
        p.stroke(ring, ring.h / 2.0, 1.8 * c, ink.alpha(0.3 * kick));
    }
    p.icon(icon, rect.scaled(1.0 + 0.16 * kick), ink);
}

/// A key at the end of a slider.
fn end_key(p: &mut Painter, t: &Theme, c: f32, rect: Rect, up: bool, push: f32) {
    let rect = rect.scaled(1.0 - 0.12 * push);
    let round = rect.h / 2.0;
    hub::glass(p, 0.7 * c, rect, round, hub::quiet_glass(t), push);
    let icon = if up { &data::LINE_PLUS } else { &data::LINE_MINUS };
    p.icon(icon, rect.inset(6.6 * c), t.ink);
}

/// A slider with everything around it, for the strip of the AYN button.
pub(crate) fn strip_slider(
    app: &App,
    p: &mut Painter,
    (t, u): (&Theme, f32),
    line: Rect,
    (fader, near): (Fader, f32),
    now: f64,
) {
    let share = app.mixer.shown[fader as usize].at(now).clamp(0.0, 1.0);
    let line = line.offset(3.0 * u * app.shake(fader, now), 0.0);
    let kick = app.kick(fader, now);
    let side = 22.0 * u;
    let icon = Rect::new(line.x - 68.0 * u, line.center().1 - side / 2.0, side, side);
    if fader == Fader::Media {
        speaker(p, u, icon, share, kick, t.ink);
    } else {
        p.icon(fader.icon(), icon.scaled(1.0 + 0.16 * kick), t.ink);
    }
    if app.is_locked(fader) {
        // One large key instead of a slider that would do nothing.
        let key = Rect::new(line.x - 36.0 * u, line.center().1 - 14.0 * u, 0.0, 28.0 * u);
        let key = Rect { w: line.x + line.w + 82.0 * u - key.x, ..key };
        let (fill, ink) = (t.row.mix(t.chosen(), near), t.ink);
        hub::light(p, t, u, key, key.h / 2.0, near);
        p.fill(key, key.h / 2.0, fill);
        return p.text_fit(13.0 * u, key, Align::Center, ink, "Let Cartigan change the brightness");
    }
    hub::light(p, t, u, line, line.h / 2.0, near);
    slider(p, t, u, line, (share, kick), near);
    for (up, rect) in [false, true].into_iter().zip(ends(line, u)) {
        let push = app.push(Action::Strip(Grip::Step(fader, up)), now);
        let held = app.mixer.hold.is_some_and(|hold| hold.fader == fader && hold.up == up);
        end_key(p, t, u, rect, up, push.max(f32::from(u8::from(held)) * 0.8));
    }
    let value =
        Rect::new(line.x + line.w + 40.0 * u, line.center().1 - 12.0 * u, 42.0 * u, 24.0 * u);
    if fader == Fader::Light || app.mixer.levels.max[0] > 0 {
        p.text_fit((13.0 + 1.4 * kick) * u, value, Align::Right, t.ink, &percent(share));
    }
}

pub(crate) fn draw(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    use Align::{Left, Right};
    let (t, c) = (desk.t, desk.c);
    p.text(16.0 * c, x + 14.0 * c, y + 28.0 * c, Left, t.ink, "Sound and light");
    let output = match app.mixer.levels.output.as_str() {
        _ if app.power.device.below == 1 => "Upper screen only. X adds the lower one".to_owned(),
        "" => "A mutes".to_owned(),
        name => format!("{name}. A mutes"),
    };
    let line = Rect::new(x + 14.0 * c, y + 33.0 * c, 194.0 * c, 15.0 * c);
    p.quiet_fit(10.4 * c, line, Left, t.muted, &output);
    // Rows first, then what lies on them.
    for (rect, spot) in spots {
        let Spot::Fader(index) = *spot else { continue };
        let fader = Fader::ALL[index];
        let near = desk.near(*spot);
        let round = 14.0 * c;
        desk.ring(p, *rect, round, near);
        p.fill(*rect, round, t.panel.alpha(near));
        let share = app.mixer.shown[index].at(now).clamp(0.0, 1.0);
        let groove = track(*rect, c);
        let name = Rect::new(groove.x, rect.y + 3.0 * c, groove.w, 17.0 * c);
        p.text_fit(12.4 * c, name, Left, t.ink, fader.name());
        let kick = app.kick(fader, now);
        // The number runs along with the knob.
        let moving = app.mixer.shown[index].end() > now;
        let label = if moving { percent(share) } else { app.loudness_label(fader) };
        let ink = t.muted.mix(t.ink, kick);
        p.text_fit((12.0 + 1.4 * kick) * c, name, Right, ink, &label);
        let groove = groove.offset(3.0 * c * app.shake(fader, now), 0.0);
        slider(p, t, c, groove, (share, kick), near);
        for (up, rect) in [false, true].into_iter().zip(ends(groove, c)) {
            let push = app.push(Action::Spot(Spot::Nudge(index, up)), now);
            end_key(p, t, c, rect, up, push);
        }
    }
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::ToTones => {
                let ink = desk.key(p, *rect, *spot, app.tone().on);
                hub::lettered(p, t, c, *rect, (12.0 * c, ink), ("Y", "Equalizer"));
            }
            Spot::Mute(index) => {
                let fader = Fader::ALL[index];
                let quiet = app.loudness(fader) == 0.0;
                let round = 13.0 * c;
                let key = rect.inset(2.0 * c).scaled(1.0 + 0.07 * app.kick(fader, now));
                let look = if quiet { hub::quiet_glass(t) } else { t.accent };
                hub::glass(p, c, key, round, look, 0.0);
                let ink = if quiet { t.muted } else { t.on_accent };
                desk.icon(p, key, fader.icon(), 20.0, ink);
            }
            _ => {}
        }
    }
}

/// Pixels in a unit of the bar on this screen. On a device with one screen, pages have units of
/// their own. The bar doesn't, so it is as large over a page as `Glide.java` makes it over a game.
fn bar_unit(app: &App, u: f32) -> f32 {
    app.alone_unit().unwrap_or(u)
}

/// Where the bar is while it shows, how much of it that is, and its unit.
fn bar_place(app: &App, w: f32, screen: Screen, u: f32, now: f64) -> Option<(Rect, f32, f32)> {
    let (since, last) = app.mixer.bar.filter(|(_, last)| now - last < STAYS + 0.25)?;
    let u = bar_unit(app, u);
    // The upper screen is further away. There it stays below the clock and the bell.
    let (u, rest) = if screen == Screen::Upper { (1.25 * u, 42.0) } else { (u, 8.0) };
    let still = app.prefs.reduced_motion;
    let come = if still { 1.0 } else { ease_out((now - since) as f32 / 0.24) };
    let go = if still { 0.0 } else { ((now - last - STAYS) as f32 / 0.22).clamp(0.0, 1.0) };
    let shown = come * (1.0 - go);
    let width = if screen == Screen::Upper { 262.0 } else { 300.0 } * u;
    let shake = 4.0 * u * app.shake(Fader::Media, now);
    let top = (rest - (1.0 - shown) * (rest + 54.0)) * u;
    Some((Rect::new((w - width) / 2.0 + shake, top, width, 42.0 * u), shown, u))
}

/// Where the bar ends at the top of a screen, or 0 without one.
pub(crate) fn bar_end(app: &App, w: f32, screen: Screen, u: f32, now: f64) -> f32 {
    bar_place(app, w, screen, u, now).map_or(0.0, |(rect, ..)| (rect.y + rect.h).max(0.0))
}

/// The bar that comes up with the volume buttons, over whatever is on the screen.
pub(crate) fn bar(app: &App, p: &mut Painter, screen: Screen, t: &Theme, u: f32, now: f64) {
    let Some((rect, shown, u)) = bar_place(app, p.size.0, screen, u, now) else { return };
    let (width, high) = (rect.w, rect.h);
    let round = high / 2.0;
    p.above_figures();
    p.soft(rect.offset(0.0, 3.0 * u), round, 9.0 * u, Color::BLACK.alpha(0.26 * shown));
    hub::glass(p, u, rect, round, t.panel, 0.0);
    let share = app.mixer.shown[Fader::Media as usize].at(now).clamp(0.0, 1.0);
    let kick = app.kick(Fader::Media, now);
    let side = 21.0 * u;
    let icon = Rect::new(rect.x + 15.0 * u, rect.y + (high - side) / 2.0, side, side);
    speaker(p, u, icon, share, kick, t.ink);
    let line = Rect::new(rect.x + 50.0 * u, rect.y + 16.0 * u, width - 112.0 * u, 10.0 * u);
    slider(p, t, u * 0.86, line, (share, kick), 1.0);
    let value = Rect::new(rect.x + width - 54.0 * u, rect.y, 42.0 * u, high);
    // In the strongest letters, whatever size the page around it has.
    let lead = std::mem::take(&mut p.fonts.lead);
    p.text_fit((13.0 + 1.4 * kick) * u, value, Align::Right, t.ink, &percent(share));
    p.fonts.lead = lead;
}

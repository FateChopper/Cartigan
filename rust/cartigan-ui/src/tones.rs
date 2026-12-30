//! The equalizer: ten bands for all sound of the device, one setting for the speakers and one for
//! headphones. Android does the work, see `Tones.java`.

use serde::{Deserialize, Serialize};

use crate::app::{App, Button, Effect, Panel};
use crate::audio::Sound;
use crate::draw::side_room;
use crate::fit::Fit;
use crate::geometry::Rect;
use crate::hub;
use crate::mixer;
use crate::paint::{Align, Painter};
use crate::rooms::{self, Spot};
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::speaker::{self, Press};
use crate::stage;
use crate::theme::{Color, Theme};
use crate::tween::{Tween, ease_in_out, mix};

/// The middle of each band, in hertz.
pub const BANDS: [f32; 10] =
    [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
const NAMES: [&str; 10] = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];
/// How far a band goes up or down, and how much louder everything can get, in decibels.
const MOST: i8 = 12;
const LOUDEST: i8 = 9;
/// Bands that Android gets, three for each octave.
pub const FINE: usize = 31;
/// The middle of a fine band in hertz.
pub(crate) fn middle_of(index: usize) -> f32 {
    1000.0 * 2.0_f32.powf((index as f32 - 17.0) / 3.0)
}

/// The upper edge of each fine band above its middle: a sixth of an octave.
const EDGE: f32 = 1.122_462;

pub const PRESETS: [(&str, [i8; 10]); 6] = [
    ("Flat", [0; 10]),
    ("Bass", [6, 6, 4, 2, 0, 0, 0, 0, 1, 1]),
    ("Voices", [-4, -3, -1, 1, 3, 4, 4, 2, 0, -1]),
    ("Bright", [0, 0, 0, -1, -1, 0, 2, 4, 5, 5]),
    ("Night", [-8, -6, -3, 0, 2, 3, 2, 0, -2, -4]),
    // Small speakers can't play the lowest notes, so those only cost loudness.
    ("Small", [-9, -4, 3, 4, 1, -1, 0, 2, 3, 2]),
];

/// What the player set for the speakers or for headphones, in decibels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tone {
    pub on: bool,
    pub bands: [i8; 10],
    /// What the player set by hand before choosing a preset, so it can come back.
    pub own: [i8; 10],
    /// Everything louder. A limiter keeps it from cracking.
    pub boost: i8,
}

/// What Android has to do to all sound.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// The upper edge of each fine band in hertz, and its gain in decibels.
    pub bands: Vec<(f32, f32)>,
    /// The gain before the limiter.
    pub gain: f32,
    /// What the speaker fix does after it, part by part.
    pub presses: Vec<Press>,
}

/// The gain at a place between the bands, which count from 0 to 9. It bends softly from one to the
/// next.
fn between(bands: &[f32; 10], place: f32) -> f32 {
    let low = (place as usize).min(8);
    mix(bands[low], bands[low + 1], ease_in_out(place - low as f32))
}

impl Tone {
    /// Only what a file can't break.
    pub(crate) fn sane(self) -> Self {
        Self {
            on: self.on,
            bands: self.bands.map(|band| band.clamp(-MOST, MOST)),
            own: self.own.map(|band| band.clamp(-MOST, MOST)),
            boost: self.boost.clamp(0, LOUDEST),
        }
    }

    /// The gain at a frequency. It bends softly from band to band.
    fn at(&self, hertz: f32) -> f32 {
        let place = (hertz / BANDS[0]).log2().clamp(0.0, 9.0);
        between(&self.bands.map(f32::from), place)
    }

    /// `level` is that of the speaker fix, which works without the equalizer too.
    pub fn shape(self, fit: Option<&Fit>, level: u8) -> Option<Shape> {
        let (tone, fit) = if self.on { (self.sane(), fit) } else { (Self::default(), None) };
        let idle = tone.boost == 0 && tone.bands == [0; 10] && fit.is_none();
        if idle && level == 0 {
            return None;
        }
        let bands: Vec<(f32, f32)> = (0..FINE)
            .map(|index| {
                let middle = middle_of(index);
                let under = fit.map_or(0.0, |fit| fit.gain(index));
                (middle * EDGE, tone.at(middle) + under + speaker::cut(level, middle))
            })
            .collect();
        // What goes up needs room first, so the limiter only has to catch the boost.
        let top = bands.iter().map(|(_, gain)| *gain).fold(0.0, f32::max);
        let presses = speaker::presses(level).to_vec();
        Some(Shape { bands, gain: f32::from(tone.boost) - top, presses })
    }

    fn preset(&self) -> Option<usize> {
        PRESETS.iter().position(|(_, bands)| *bands == self.bands)
    }

    /// The presets, and what the player set by hand after them.
    fn choices(&self) -> Vec<(&'static str, [i8; 10])> {
        let own = if self.preset().is_none() { self.bands } else { self.own };
        let own = Some(("Own", own)).filter(|(_, own)| *own != [0; 10]);
        PRESETS.into_iter().chain(own).collect()
    }

    fn choice(&self) -> Option<usize> {
        self.choices().iter().position(|(_, bands)| *bands == self.bands)
    }

    fn choose(&mut self, index: usize) {
        let Some((_, bands)) = self.choices().get(index).copied() else { return };
        if self.preset().is_none() {
            self.own = self.bands;
        }
        self.bands = bands;
    }
}

/// What the page remembers.
#[derive(Debug, Clone)]
pub struct Tones {
    /// What Android was told last. Nothing yet, or no change to the sound.
    told: Option<Shape>,
    /// Android refused, so nothing changes.
    refused: bool,
    shown: [Tween; 10],
}

impl Default for Tones {
    fn default() -> Self {
        Self { told: None, refused: false, shown: [Tween::still(0.0); 10] }
    }
}

/// The groove of a band within its column.
fn groove(column: Rect, c: f32) -> Rect {
    let wide = 9.0 * c;
    Rect::new(column.center().0 - wide / 2.0, column.y + 20.0 * c, wide, column.h - 42.0 * c)
}

/// Every place on the page that can be pressed.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all =
        vec![(at(326.0, 10.0, 82.0, 34.0), Spot::Back), (at(222.0, 10.0, 98.0, 34.0), Spot::ToFit)];
    for index in 0..BANDS.len() {
        all.push((at(12.0 + 39.4 * index as f32, 54.0, 39.4, 200.0), Spot::Band(index)));
    }
    let count = app.tone().choices().len();
    let step = 398.0 / count as f32;
    for index in 0..count {
        all.push((at(12.0 + step * index as f32, 264.0, step - 4.0, 34.0), Spot::Preset(index)));
    }
    all.push((at(12.0, 312.0, 74.0, 40.0), Spot::Tones));
    all.push((at(92.0, 312.0, 106.0, 40.0), Spot::ToDsp));
    all.push((at(206.0, 312.0, 44.0, 40.0), Spot::Boost(false)));
    all.push((at(362.0, 312.0, 44.0, 40.0), Spot::Boost(true)));
    all
}

/// The band under a finger, and its gain from 0 to 1.
pub fn grab(app: &App, x: f32, y: f32) -> Option<(usize, f32)> {
    rooms::spots(app).into_iter().find_map(|(rect, spot)| match spot {
        Spot::Band(index) if rect.contains(x, y) => Some((index, share_at(app, rect, y))),
        _ => None,
    })
}

/// The gain that a finger wants that began on this band.
pub fn follow(app: &App, index: usize, y: f32) -> Option<f32> {
    let (rect, _) = rooms::spots(app).into_iter().find(|(_, spot)| *spot == Spot::Band(index))?;
    Some(share_at(app, rect, y))
}

fn share_at(app: &App, rect: Rect, y: f32) -> f32 {
    let line = groove(rect, rooms::origin(app).0);
    (1.0 - (y - line.y) / line.h).clamp(0.0, 1.0)
}

impl App {
    /// 0 for the speakers, 1 for headphones.
    fn ear(&self) -> usize {
        usize::from(!matches!(self.mixer.levels.output.as_str(), "" | "Speakers" | "HDMI"))
    }

    pub(crate) fn tone(&self) -> Tone {
        self.prefs.tones[self.ear()]
    }

    /// The correction for what is plugged in.
    fn fit(&self) -> Option<&Fit> {
        self.prefs.fit.as_ref().filter(|_| self.ear() == 1)
    }

    /// Tells Android when something else should happen to the sound than before.
    pub(crate) fn sync_tone(&mut self) {
        let shape =
            if self.dsp_on() { None } else { self.tone().shape(self.fit(), self.speaker_level()) };
        if shape != self.tones.told {
            self.tones.told.clone_from(&shape);
            self.effects.push(Effect::Tone(shape));
        }
    }

    /// The equalizer went with the old window, so Android hears about it again.
    pub(crate) fn forget_tone(&mut self) {
        self.tones.told = None;
    }

    /// Whether Android did what [`Effect::Tone`] asked for.
    pub fn toned(&mut self, worked: bool, now: f64) {
        if !worked && !self.tones.refused {
            self.say("Android doesn't let Cartigan change the sound here.", now);
        }
        self.tones.refused = !worked;
        self.revision += 1;
    }

    pub(crate) fn open_tones(&mut self, now: f64) {
        if self.dsp_on() {
            return self.open_dsp(now);
        }
        self.follow_bands(now, true);
        self.open_room(Panel::Equalizer, Spot::Band(0), now);
    }

    pub(crate) fn follow_bands(&mut self, now: f64, jump: bool) {
        let (tone, time) = (self.tone(), if jump { 0.0 } else { self.seconds(0.2) });
        for (shown, band) in self.tones.shown.iter_mut().zip(tone.bands) {
            shown.go(now, f32::from(band), time);
        }
        self.animate(now, 0.25);
    }

    /// Changes the setting for what is plugged in. Whoever turns a knob wants to hear it.
    fn change_tone(&mut self, change: impl FnOnce(&mut Tone), now: f64) {
        let ear = self.ear();
        let mut tone = self.prefs.tones[ear].sane();
        tone.on = true;
        change(&mut tone);
        self.prefs.tones[ear] = tone.sane();
        self.follow_bands(now, false);
    }

    pub(crate) fn set_band(&mut self, index: usize, share: f32, now: f64) {
        let gain = ((share * 2.0 - 1.0) * f32::from(MOST)).round() as i8;
        if self.tone().bands[index] != gain || !self.tone().on {
            self.change_tone(|tone| tone.bands[index] = gain, now);
            self.sound(Sound::Move);
        }
    }

    pub(crate) fn use_tone(&mut self, spot: Spot, now: f64) {
        let before = self.tone();
        match spot {
            Spot::Band(index) => {
                self.spot = spot;
                self.change_tone(|tone| tone.bands[index] = 0, now);
            }
            Spot::Preset(index) => self.change_tone(|tone| tone.choose(index), now),
            Spot::Boost(up) => {
                self.change_tone(|tone| tone.boost += if up { 1 } else { -1 }, now);
            }
            _ => self.change_tone(|tone| tone.on = !before.on, now),
        }
        self.sound(if before == self.tone() { Sound::Edge } else { Sound::Toggle });
        self.save();
    }

    pub(crate) fn tone_button(&mut self, button: Button, now: f64) {
        let Spot::Band(band) = self.spot else {
            // A finger was on another key.
            self.spot = Spot::Band(0);
            return self.tone_button(button, now);
        };
        match button {
            Button::Left | Button::Right => {
                let next = if button == Button::Right { band + 1 } else { band.wrapping_sub(1) };
                if next >= BANDS.len() {
                    return self.sound(Sound::Edge);
                }
                self.spot = Spot::Band(next);
                self.sound(Sound::Move);
                self.animate(now, 0.1);
            }
            Button::Up | Button::Down => {
                let before = self.tone();
                let step = if button == Button::Up { 1 } else { -1 };
                self.change_tone(|tone| tone.bands[band] += step, now);
                let same = before.bands == self.tone().bands;
                self.sound(if same { Sound::Edge } else { Sound::Move });
                self.save();
            }
            Button::X => {
                let next =
                    self.tone().choice().map_or(0, |at| (at + 1) % self.tone().choices().len());
                self.use_tone(Spot::Preset(next), now);
            }
            Button::Select => return self.open_fit(now),
            Button::Start => return self.open_dsp(now),
            Button::Y => self.use_tone(Spot::Tones, now),
            Button::L1 | Button::R1 => self.use_tone(Spot::Boost(button == Button::R1), now),
            _ => return self.sound(Sound::Edge),
        }
        // A key with a letter leaves the choice among the bands.
        if !matches!(self.spot, Spot::Band(_)) {
            self.spot = Spot::Band(band);
        }
    }

    pub(crate) fn tone_text(&self) -> String {
        let tone = self.tone();
        match tone.preset() {
            _ if self.dsp_on() => "JamesDSP".into(),
            _ if !tone.on => "Off".into(),
            Some(index) => PRESETS[index].0.into(),
            None => "Own setting".into(),
        }
    }

    fn ear_name(&self) -> &str {
        match self.mixer.levels.output.as_str() {
            "" => "Speakers",
            name => name,
        }
    }
}

fn decibels(gain: f32) -> String {
    let gain = gain.round() as i32;
    if gain > 0 { format!("+{gain}") } else { gain.to_string() }
}

pub(crate) fn draw(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    use Align::{Center, Left};
    let (t, c) = (desk.t, desk.c);
    let tone = app.tone();
    let line = Rect::new(x + 20.0 * c, y + 8.0 * c, 196.0 * c, 24.0 * c);
    p.text_fit(18.0 * c, line, Left, t.ink, "Equalizer");
    let hint = format!("{}. X preset, Y on or off", app.ear_name());
    p.quiet_fit(11.0 * c, line.offset(0.0, 21.0 * c), Left, t.muted, &hint);
    let card = Rect::new(x + 12.0 * c, y + 54.0 * c, 394.0 * c, 200.0 * c);
    hub::card(p, t, c, card, 1.0);
    let live = if tone.on { 1.0 } else { 0.4 };
    for (rect, spot) in spots {
        let ring = desk.spot == *spot;
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::ToFit => {
                let ink = desk.key(p, *rect, *spot, app.fit().is_some() && tone.on);
                p.text_fit(12.2 * c, rect.inset(4.0 * c), Center, ink, "Headphones");
            }
            Spot::ToDsp => {
                let ink = desk.key(p, *rect, *spot, false);
                p.text_fit(12.2 * c, rect.inset(4.0 * c), Center, ink, "JamesDSP");
            }
            Spot::Band(index) => {
                let line = groove(*rect, c);
                if index == 0 {
                    let zero = Rect::new(card.x + 10.0 * c, line.center().1, card.w - 20.0 * c, c);
                    p.fill(zero, 0.0, t.edge);
                }
                if ring {
                    hub::lit(p, t, c, rect.inset(2.0 * c), 11.0 * c, 1.0);
                }
                let gain = app.tones.shown[index].at(now);
                hub::tube(p, t, c, line, 0.0, t.accent);
                let (middle, half) = (line.center().1, line.h / 2.0);
                let to = middle - half * gain / f32::from(MOST);
                let bar = Rect::new(line.x, to.min(middle), line.w, (to - middle).abs());
                let ink = t.edge.mix(t.accent, live);
                p.fill(bar, 2.0 * c, ink);
                let side = if ring { 21.0 } else { 18.0 } * c;
                mixer::knob(p, t, c, (line.center().0, to), side, ink);
                let text = Rect::new(rect.x, rect.y + 3.0 * c, rect.w, 14.0 * c);
                p.text_fit(9.6 * c, text, Center, t.ink, &decibels(gain));
                let text = text.offset(0.0, rect.h - 19.0 * c);
                p.quiet_fit(9.6 * c, text, Center, t.muted, NAMES[index]);
            }
            Spot::Preset(index) => {
                let on = tone.on && tone.choice() == Some(index);
                let ink = desk.key(p, *rect, *spot, on);
                p.text_fit(11.2 * c, rect.inset(4.0 * c), Center, ink, tone.choices()[index].0);
            }
            Spot::Tones => {
                let ink = desk.key(p, *rect, *spot, tone.on);
                p.text_fit(13.0 * c, *rect, Center, ink, if tone.on { "On" } else { "Off" });
            }
            Spot::Boost(up) => {
                let ink = desk.key(p, *rect, *spot, false);
                let icon = if up { &data::LINE_PLUS } else { &data::LINE_MINUS };
                desk.icon(p, *rect, icon, 17.0, ink);
            }
            _ => {}
        }
    }
    let line = Rect::new(x + 252.0 * c, y + 312.0 * c, 108.0 * c, 40.0 * c);
    let text = match tone.boost {
        0 => "Usual loudness".to_owned(),
        boost => format!("{} dB louder", decibels(f32::from(boost))),
    };
    p.text_fit(12.4 * c, line, Center, t.ink, &text);
}

/// The upper screen: the whole curve as a row of glass bars.
pub(crate) fn upper(app: &App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    const BARS: usize = 72;
    let w = p.stage.w;
    let u = if app.is_card() && !app.is_stacked() { crate::guide::word_unit(p, u) } else { u };
    let (_, top) = stage::corner(p, u);
    let tone = app.tone();
    let wide = side_room(p, u, 140.0).min(820.0 * u) - if app.is_alone() { 50.0 * u } else { 0.0 };
    let (left, middle, reach) = ((w - wide) / 2.0, (top + 150.0) * u, 82.0 * u);
    let step = wide / BARS as f32;
    let gains = app.tones.shown.map(|band| band.at(now));
    let fit = app.fit();
    for index in 0..BARS {
        let place = index as f32 / (BARS - 1) as f32 * 9.0;
        // The fine bands begin a little below the first of the ten.
        let fine = 2.0 + place * 3.0;
        let under = fit.map_or(0.0, |fit| {
            let below = (fine as usize).min(FINE - 1);
            let above = (below + 1).min(FINE - 1);
            mix(fit.gain(below), fit.gain(above), fine - below as f32)
        });
        let gain = between(&gains, place) + under;
        let gain = gain.clamp(-1.3 * f32::from(MOST), 1.3 * f32::from(MOST));
        let lift = reach * gain / f32::from(MOST);
        let x = left + step * index as f32;
        let bar =
            Rect::new(x, middle - lift.max(0.0) - 5.0 * u, step * 0.62, lift.abs() + 10.0 * u);
        let low = Color::hex(0x2f7fe0).mix(Color::hex(0xf2618f), index as f32 / BARS as f32);
        let ink = if tone.on { low } else { t.muted };
        p.gradient(bar, step * 0.31, ink.mix(Color::WHITE, 0.35), ink);
    }
    for index in (0..BANDS.len()).step_by(3) {
        let at = Rect::new(
            left + wide * index as f32 / 9.0 - 40.0 * u,
            middle + 92.0 * u,
            80.0 * u,
            18.0 * u,
        );
        p.text_fit(
            12.0 * u,
            at,
            Align::Center,
            t.title.alpha(0.7),
            ["31 Hz", "250 Hz", "2 kHz", "16 kHz"][index / 3],
        );
    }
    let px = 28.96 * u;
    let y = (top + 322.0) * u;
    let ear = fit.map_or(app.ear_name(), |fit| &fit.name);
    let name = format!("{ear}, {}", app.tone_text().to_lowercase());
    let name = p.fonts.fit(px.round(), &name, side_room(p, u, 120.0));
    p.text(px, w / 2.0, y + px * 0.07, Align::Center, t.title_shadow, &name);
    p.text(px, w / 2.0, y, Align::Center, t.title, &name);
    let line = if app.tones.refused {
        "Android doesn't let Cartigan change the sound of this device."
    } else {
        "For games, videos and music in every app. A few apps go around it."
    };
    let px = 15.0 * u;
    for (index, line) in p.fonts.wrap(px, line, side_room(p, u, 40.0), 4).iter().enumerate() {
        let y = y + (27.0 + 20.0 * index as f32) * u;
        p.text(px, w / 2.0, y, Align::Center, t.title.alpha(0.86), line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_never_goes_over_what_is_clean() {
        assert_eq!(Tone::default().shape(None, 0), None);
        assert_eq!(Tone { on: true, ..Tone::default() }.shape(None, 0), None, "nothing to do");
        let tone = Tone {
            on: true,
            bands: [99, 0, 0, 0, 0, 6, 0, 0, 0, -99],
            boost: 50,
            ..Tone::default()
        };
        let shape = tone.shape(None, 0).unwrap();
        assert_eq!(shape.bands.len(), FINE);
        assert!(shape.bands.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert!(shape.bands[0].0 < 30.0 && shape.bands[FINE - 1].0 > 20_000.0);
        assert!(shape.bands.iter().all(|(_, gain)| gain.abs() <= f32::from(MOST)));
        let loudest = shape.bands.iter().map(|(_, gain)| *gain).fold(f32::MIN, f32::max);
        assert!(loudest + shape.gain <= f32::from(LOUDEST));
        // The band at 1000 Hz gets what the player set.
        assert!((shape.bands[17].1 - 6.0).abs() < 0.1);
    }

    #[test]
    fn the_speaker_fix_needs_no_equalizer() {
        let off = Tone { bands: [6; 10], boost: 4, ..Tone::default() };
        let shape = off.shape(None, 2).unwrap();
        assert_eq!((shape.gain, shape.bands[17].1), (0.0, 0.0), "the equalizer is off");
        assert!(shape.bands[0].1 < -12.0 && shape.presses.len() == 4);
        // Together they are the sum of both.
        let both = Tone { on: true, ..off }.shape(None, 2).unwrap();
        assert!((both.bands[17].1 - 6.0).abs() < 0.01);
        assert_eq!(both.presses, shape.presses);
    }

    #[test]
    fn a_preset_never_loses_what_the_player_set() {
        let own = [1, 2, 3, 4, 5, 4, 3, 2, 1, 0];
        let mut tone = Tone { on: true, bands: own, ..Tone::default() };
        assert_eq!((tone.choices().len(), tone.choice()), (7, Some(6)));
        tone.choose(1);
        tone.choose(4);
        assert_eq!((tone.bands, tone.choice()), (PRESETS[4].1, Some(4)));
        tone.choose(6);
        assert_eq!(tone.bands, own);
        assert_eq!(Tone::default().choices().len(), 6);
    }
}

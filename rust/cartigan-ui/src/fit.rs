//! A headphone correction from a file, as AutoEq and Equalizer APO write them. It lies under the ten
//! bands, so the player's own taste comes on top.

use serde::{Deserialize, Serialize};

use crate::app::{Any, App, Effect, Menu, Row};
use crate::audio::Sound;
use crate::tones::{FINE, middle_of};

/// The rate that filters are worked out for. Any usual one gives the same curve.
const RATE: f64 = 48_000.0;
/// The most that a correction does to a band, in decibels.
const MOST: f64 = 15.0;
/// Longer files are something else.
pub const LONGEST: usize = 64 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fit {
    /// The headphones it is for.
    pub name: String,
    /// The gain of each fine band in tenths of a decibel.
    pub gains: Vec<i16>,
}

/// The gain of one filter at a frequency, in decibels, after the formulas of Robert
/// Bristow-Johnson's cookbook.
fn filter(kind: &str, center: f64, gain: f64, q: f64, hertz: f64) -> f64 {
    let turn = std::f64::consts::TAU / RATE;
    let a = 10f64.powf(gain / 40.0);
    let (sin, cos) = (center * turn).sin_cos();
    let alpha = sin / (2.0 * q);
    let root = 2.0 * a.sqrt() * alpha;
    let (b, d) = match kind {
        "PK" => (
            [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
            [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a],
        ),
        _ => {
            // A high shelf is a low one with its sides swapped.
            let s = if kind == "HS" { -1.0 } else { 1.0 };
            let (up, down) = (a + 1.0, a - 1.0);
            (
                [
                    a * (up - s * down * cos + root),
                    2.0 * s * a * (down - s * up * cos),
                    a * (up - s * down * cos - root),
                ],
                [
                    up + s * down * cos + root,
                    -2.0 * s * (down + s * up * cos),
                    up + s * down * cos - root,
                ],
            )
        }
    };
    let (s1, c1) = (hertz * turn).sin_cos();
    let (s2, c2) = (2.0 * hertz * turn).sin_cos();
    let power =
        |k: [f64; 3]| (k[0] + k[1] * c1 + k[2] * c2).powi(2) + (k[1] * s1 + k[2] * s2).powi(2);
    10.0 * (power(b) / power(d)).log10()
}

/// The number after a word in a line, such as `Gain -3.2 dB`.
fn after(words: &[&str], name: &str) -> Option<f64> {
    let at = words.iter().position(|word| word.eq_ignore_ascii_case(name))?;
    words.get(at + 1)?.replace(',', ".").parse().ok().filter(|value: &f64| value.is_finite())
}

/// `Filter 1: ON PK Fc 105 Hz Gain 4.5 dB Q 0.70`, one to a line.
fn filters(text: &str) -> Vec<(&'static str, f64, f64, f64)> {
    text.lines()
        .filter(|line| line.trim_start().starts_with("Filter"))
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let on = words.iter().position(|word| word.eq_ignore_ascii_case("ON"))?;
            let kind = match words.get(on + 1)?.to_ascii_uppercase().as_str() {
                "PK" | "PEQ" => "PK",
                "LS" | "LSC" | "LSQ" => "LS",
                "HS" | "HSC" | "HSQ" => "HS",
                _ => return None,
            };
            let center = after(&words, "Fc").filter(|hertz| (5.0..23_000.0).contains(hertz))?;
            let gain = after(&words, "Gain").filter(|gain| gain.abs() <= 40.0)?;
            let q = after(&words, "Q").filter(|q| (0.05..=50.0).contains(q)).unwrap_or(0.707);
            Some((kind, center, gain, q))
        })
        .collect()
}

/// `GraphicEQ: 20 -7.9; 21 -7.8; …`, all in one line.
fn points(text: &str) -> Vec<(f64, f64)> {
    let line = text.lines().find_map(|line| line.trim_start().strip_prefix("GraphicEQ:"));
    let mut all: Vec<(f64, f64)> = line
        .into_iter()
        .flat_map(|line| line.split(';'))
        .filter_map(|pair| {
            let mut numbers = pair.split_whitespace().map(str::parse::<f64>);
            let (hertz, gain) = (numbers.next()?.ok()?, numbers.next()?.ok()?);
            (hertz.is_finite() && hertz > 0.0 && gain.abs() <= 60.0).then_some((hertz, gain))
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

fn between(points: &[(f64, f64)], hertz: f64) -> f64 {
    let next = points.partition_point(|(at, _)| *at < hertz);
    let (Some(high), Some(low)) = (points.get(next), next.checked_sub(1).map(|at| points[at]))
    else {
        return if next == 0 { points[0].1 } else { points[points.len() - 1].1 };
    };
    let part = (hertz / low.0).ln() / (high.0 / low.0).ln();
    low.1 + (high.1 - low.1) * part
}

impl Fit {
    /// Reads either kind of file. `file` is its name.
    pub fn parse(file: &str, text: &str) -> Option<Self> {
        if text.len() > LONGEST {
            return None;
        }
        let text = text.trim_start_matches('\u{feff}');
        let (filters, points) = (filters(text), points(text));
        if filters.is_empty() && points.len() < 2 {
            return None;
        }
        let mut gains: Vec<f64> = (0..FINE)
            .map(|index| {
                let hertz = f64::from(middle_of(index));
                if filters.is_empty() {
                    return between(&points, hertz);
                }
                filters
                    .iter()
                    .map(|(kind, center, gain, q)| filter(kind, *center, *gain, *q, hertz))
                    .sum()
            })
            .collect();
        if filters.is_empty() {
            // These files are turned down as a whole so that nothing cracks. That is done elsewhere.
            let mean = gains.iter().sum::<f64>() / FINE as f64;
            gains.iter_mut().for_each(|gain| *gain -= mean);
        }
        let name = file.rsplit('/').next().unwrap_or(file);
        let name = name.strip_suffix(".txt").unwrap_or(name);
        let ends = [" ParametricEQ", " GraphicEQ", " FixedBandEQ", " ParametricEq", " GraphicEq"];
        let name = ends.iter().find_map(|end| name.strip_suffix(end)).unwrap_or(name);
        let name: String = name.chars().filter(|c| !c.is_control()).take(48).collect();
        let gains = gains.into_iter().map(|gain| (gain.clamp(-MOST, MOST) * 10.0).round() as i16);
        Some(Self {
            name: if name.trim().is_empty() { "Your headphones".into() } else { name },
            gains: gains.collect(),
        })
    }

    /// Whether a file from the device is whole.
    pub(crate) fn is_sane(&self) -> bool {
        self.gains.len() == FINE && self.gains.iter().all(|gain| gain.abs() <= 150)
    }

    /// The gain of a fine band in decibels.
    pub(crate) fn gain(&self, index: usize) -> f32 {
        self.gains.get(index).map_or(0.0, |gain| f32::from(*gain) / 10.0)
    }
}

impl App {
    pub(crate) fn fit_rows(&self) -> Vec<Row> {
        let mut rows = vec![Row::FitOpen, Row::FitSite];
        rows.extend(self.prefs.fit.is_some().then_some(Row::FitRemove));
        rows
    }

    pub(crate) fn fit_text(&self, row: &Row) -> (String, String) {
        let name = self.prefs.fit.as_ref().map_or("None", |fit| &fit.name);
        let (label, value) = match row {
            Row::FitOpen => ("Correction file", name),
            Row::FitSite => ("Find your headphones", "autoeq.app"),
            _ => ("Remove the correction", ""),
        };
        (label.into(), value.into())
    }

    pub(crate) fn use_fit(&mut self, row: &Row, now: f64) {
        self.sound(Sound::Select);
        match row {
            Row::FitOpen => self.effects.push(Effect::PickFit),
            Row::FitSite => self.effects.push(Effect::OpenAny(Any::AutoEq)),
            _ => {
                self.prefs.fit = None;
                self.save();
                self.open_tones(now);
            }
        }
    }

    pub(crate) fn open_fit(&mut self, now: f64) {
        self.open_menu(Menu::Fit, now);
    }

    /// Takes the file that the player picked.
    pub fn set_fit(&mut self, file: &str, text: &str, now: f64) {
        let Some(fit) = Fit::parse(file, text) else {
            return self.say("That file has no equalizer in it. Pick one from AutoEq.", now);
        };
        let message = format!("{} sounds right from now on, on headphones", fit.name);
        self.prefs.fit = Some(fit);
        self.prefs.tones[1].on = true;
        self.save();
        self.open_tones(now);
        self.say(&message, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(hertz: f32) -> usize {
        (0..FINE).min_by_key(|index| (middle_of(*index) - hertz).abs() as i32).unwrap()
    }

    #[test]
    fn a_parametric_file_becomes_its_curve() {
        let text = "Preamp: -6.2 dB\r\nFilter 1: ON LSC Fc 105 Hz Gain 6.0 dB Q 0.70\r\n\
            Filter 2: ON PK Fc 1000 Hz Gain -4.0 dB Q 2.00\r\n\
            Filter 3: OFF PK Fc 3000 Hz Gain 9 dB Q 1\r\n\
            Filter 4: ON HSC Fc 10000 Hz Gain -3.0 dB Q 0.70";
        let fit = Fit::parse("Demo One ParametricEQ.txt", text).unwrap();
        assert_eq!(fit.name, "Demo One");
        assert!(fit.is_sane());
        assert!((fit.gain(0) - 6.0).abs() < 0.3, "{}", fit.gain(0));
        assert!((fit.gain(near(100.0)) - 3.0).abs() < 0.6);
        assert!((fit.gain(near(1000.0)) + 4.0).abs() < 0.2);
        assert!(fit.gain(near(3150.0)).abs() < 0.5);
        assert!((fit.gain(FINE - 1) + 3.0).abs() < 0.4, "{}", fit.gain(FINE - 1));
    }

    #[test]
    fn a_graphic_file_becomes_its_curve() {
        let text = "GraphicEQ: 20 -2.0; 200 -2.0; 2000 -12.0; 20000 -12.0";
        let fit = Fit::parse("a/Demo Two GraphicEQ.txt", text).unwrap();
        assert_eq!(fit.name, "Demo Two");
        assert!((fit.gain(0) - fit.gain(FINE - 1) - 10.0).abs() < 0.2);
        assert!((fit.gain(0) - fit.gain(near(630.0)) - 5.0).abs() < 0.3);
    }

    #[test]
    fn anything_else_is_left_alone() {
        for text in ["", "hello", "GraphicEQ: 20", "Filter 1: ON PK Fc NaN Hz Gain 3 dB Q 1"] {
            assert_eq!(Fit::parse("x.txt", text), None, "{text}");
        }
        assert_eq!(Fit::parse("x", &"GraphicEQ: 20 1; 30 2".repeat(9000)), None);
    }
}

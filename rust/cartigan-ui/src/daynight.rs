//! The day-night cycle: an optional tint of the backgrounds and the lighting by the hour.

use crate::theme::{Color, Theme, ThemeName};

/// No tint at all.
pub const NONE: [f32; 3] = [1.0; 3];

/// How far the light of the objects follows the tint of the backgrounds.
const LIGHT: f32 = 0.6;

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much it is night, and how much it is dawn or dusk, at this hour.
fn phases(hour: f32) -> (f32, f32) {
    let night = 1.0 - smooth(5.0, 7.5, hour) + smooth(18.5, 21.0, hour);
    let dawn = smooth(5.0, 6.5, hour) * (1.0 - smooth(6.5, 8.5, hour));
    let dusk = smooth(17.0, 18.5, hour) * (1.0 - smooth(18.5, 20.5, hour));
    (night, dawn.max(dusk))
}

/// The color of `color`, as bright as white.
fn hue(color: Color) -> [f32; 3] {
    let [r, g, b, _] = color.0;
    let most = r.max(g).max(b).max(0.001);
    [r / most, g / most, b / most]
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// The tint of the backgrounds of `theme` at `minute` minutes after midnight. None of it while
/// the hour isn't known yet.
pub fn tint(theme: &Theme, minute: u32, known: bool) -> [f32; 3] {
    if !known {
        return NONE;
    }
    let (night, golden) = phases((minute % 1440) as f32 / 60.0);
    // Cool, from the sky of the theme. Light themes stay bright enough to read.
    let dim = if theme.name == ThemeName::Light { 0.84 } else { 0.66 };
    let cool = mix([0.70, 0.80, 1.0], hue(theme.waves.sky), 0.35).map(|v| v * dim);
    // Warm, from the glint of the theme, and never brighter than the day.
    let mut warm = mix([1.0, 0.84, 0.66], hue(theme.waves.glint), 0.3);
    // Warm whatever the glint is: red, then green, then blue.
    warm[1] = warm[1].min(warm[0] * 0.9);
    warm[2] = warm[2].min(warm[1] * 0.88);
    let most = warm[0].max(warm[1]).max(warm[2]);
    let warm = warm.map(|v| v / most);
    mix(mix(NONE, cool, night), warm, golden)
}

/// The same, weaker, for the light on the objects.
pub fn light(tint: [f32; 3]) -> [f32; 3] {
    mix(NONE, tint, LIGHT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::theme;

    fn at(name: ThemeName, hour: f32) -> [f32; 3] {
        tint(&theme(name), (hour * 60.0) as u32, true)
    }

    #[test]
    fn noon_is_the_day_as_it_is() {
        for name in [ThemeName::Light, ThemeName::Dark, ThemeName::Amoled] {
            for hour in [9.0, 12.0, 16.0] {
                assert_eq!(at(name, hour), NONE, "{name:?} at {hour}");
            }
        }
    }

    #[test]
    fn night_is_cooler_and_dimmer() {
        for name in [ThemeName::Light, ThemeName::Dark, ThemeName::Amoled] {
            let [r, g, b] = at(name, 0.0);
            assert!(b > r && b > g, "{name:?} midnight {r} {g} {b}");
            assert!(r < 0.9 && b <= 1.0, "{name:?} midnight {r} {g} {b}");
        }
        // A light theme stays brighter than a dark one.
        assert!(at(ThemeName::Light, 0.0)[1] > at(ThemeName::Dark, 0.0)[1]);
    }

    #[test]
    fn dawn_and_dusk_are_warm() {
        for hour in [6.5, 18.5] {
            let [r, g, b] = at(ThemeName::Dark, hour);
            assert!(r > g && g > b, "at {hour}: {r} {g} {b}");
            assert!(r <= 1.0);
        }
    }

    #[test]
    fn the_tint_moves_smoothly_and_the_light_follows_less() {
        let mut last = at(ThemeName::Dark, 0.0);
        for minute in 1..1440 {
            let now = tint(&theme(ThemeName::Dark), minute, true);
            for i in 0..3 {
                assert!((now[i] - last[i]).abs() < 0.02, "jump at minute {minute}");
            }
            last = now;
        }
        assert_eq!(tint(&theme(ThemeName::Dark), 0, false), NONE);
        let night = at(ThemeName::Dark, 0.0);
        let soft = light(night);
        assert!(soft[0] > night[0] && soft[0] < 1.0);
        assert_eq!(light(NONE), NONE);
    }
}

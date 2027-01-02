//! Toasts and in-app notifications, in the panels and letters of the active theme.

use crate::geometry::Rect;
use crate::hub;
use crate::outfit::{self, Outfit};
use crate::paint::Painter;
use crate::theme::{Color, Theme, ThemeName};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Toast,
    Notice,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Look {
    pub ink: Color,
    pub soft: Color,
}

fn solid(c: Color) -> Color {
    Color([c.0[0], c.0[1], c.0[2], 1.0])
}

fn over(c: Color, back: Color) -> Color {
    let a = c.0[3];
    Color(std::array::from_fn(|i| {
        if i == 3 { 1.0 } else { (back.0[i] + (c.0[i] - back.0[i]) * a).clamp(0.0, 1.0) }
    }))
}

/// The original Light, Dark and AMOLED palettes, whatever their wallpaper.
pub(crate) fn original(t: &Theme) -> bool {
    let own = crate::theme::theme(t.name);
    t.outfit == Outfit::Classic
        && t.panel == own.panel
        && t.ink == own.ink
        && t.accent == own.accent
        && t.edge == own.edge
}

pub(crate) fn shadow(t: &Theme, looks: &Looks, alpha: f32) -> Color {
    if looks.original {
        return Color::BLACK.alpha(alpha);
    }
    let dark = if t.back.luminance() < t.ink.luminance() { t.back } else { t.ink };
    solid(dark).alpha(alpha)
}

/// The top and bottom of a panel over the darkest and lightest things behind it.
fn grounds(t: &Theme, plate: Color, original: bool) -> [Color; 4] {
    let strong = plate.contrast(t.panel) > 2.0;
    let plate = solid(plate);
    let (top, bottom) = match t.outfit {
        Outfit::Classic if original => glass_ends(plate, 1.0),
        Outfit::Classic => (plate.mix(solid(t.waves.glint), 0.12), plate),
        Outfit::Drops => (plate.mix(Color::WHITE, 0.22), plate),
        Outfit::Crossbar => {
            let thin = if strong { plate } else { plate.alpha(0.82) };
            (thin, thin.alpha(0.86))
        }
        Outfit::Blades => (plate.mix(Color::WHITE, 0.08), plate.mix(Color::BLACK, 0.35)),
        Outfit::Channel | Outfit::Square => {
            (plate.mix(Color::WHITE, 0.1), plate.mix(t.edge, if strong { 0.12 } else { 0.28 }))
        }
        Outfit::Papercraft => {
            let vary = |f: f32| {
                Color([
                    (plate.0[0] * f).min(1.0),
                    (plate.0[1] * f).min(1.0),
                    (plate.0[2] * f).min(1.0),
                    1.0,
                ])
            };
            (vary(0.96), vary(1.04))
        }
        _ => (plate, plate),
    };
    [
        over(top, Color::BLACK),
        over(bottom, Color::BLACK),
        over(top, Color::WHITE),
        over(bottom, Color::WHITE),
    ]
}

/// The middle of plain glass, where its shader puts the words.
fn glass_ends(plate: Color, calm: f32) -> (Color, Color) {
    let pale = plate.mix(Color::WHITE, 0.62);
    (plate.mix(pale, calm * 0.14), plate.mix(pale, -calm * 0.04))
}

fn contrast(text: Color, grounds: &[Color]) -> f32 {
    grounds.iter().map(|ground| text.contrast(*ground)).fold(f32::MAX, f32::min)
}

fn readable(text: Color, t: &Theme, grounds: &[Color]) -> Color {
    if contrast(text, grounds) >= 4.5 {
        return text;
    }
    for end in [solid(t.ink), Color::BLACK, Color::WHITE] {
        for step in 1..=20 {
            let color = solid(text).mix(end, step as f32 / 20.0);
            if contrast(color, grounds) >= 4.5 {
                return color;
            }
        }
    }
    if contrast(Color::BLACK, grounds) >= contrast(Color::WHITE, grounds) {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

fn plate(t: &Theme, kind: Kind, original: bool) -> Color {
    if !original {
        solid(if t.outfit == Outfit::Classic { hub::quiet_glass(t) } else { t.panel })
    } else if kind == Kind::Notice {
        t.panel
    } else {
        match t.name {
            // Darker or brighter than the keys that it lies on.
            ThemeName::Light => t.ink,
            _ => t.panel.mix(Color::WHITE, 0.2),
        }
    }
}

fn look(t: &Theme, kind: Kind, plate: Color, original: bool) -> Look {
    let grounds = grounds(t, plate, original);
    let ink = match (original, kind, t.name) {
        (true, Kind::Toast, ThemeName::Light) => t.panel,
        _ => t.ink,
    };
    Look { ink: readable(ink, t, &grounds), soft: readable(t.muted, t, &grounds) }
}

/// The contrast of every kind of message in one theme, solved once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Looks {
    original: bool,
    plates: [Color; 2],
    messages: [Look; 2],
    rows: [(f32, Look); 2],
}

impl Looks {
    pub(crate) fn new(t: &Theme) -> Self {
        let original = original(t);
        let plates = [plate(t, Kind::Toast, original), plate(t, Kind::Notice, original)];
        Self {
            original,
            plates,
            messages: [
                look(t, Kind::Toast, plates[0], original),
                look(t, Kind::Notice, plates[1], original),
            ],
            rows: [solve_row(t, 0.0, original), solve_row(t, 1.0, original)],
        }
    }

    fn row(&self, t: &Theme, near: f32) -> (f32, Look) {
        if near <= 0.0 {
            self.rows[0]
        } else if near >= 1.0 {
            self.rows[1]
        } else {
            solve_row(t, near, self.original)
        }
    }
}

/// The looks of the dressed theme, kept beside it.
#[derive(Debug, Default, Clone)]
pub(crate) struct Cache {
    kept: Option<(crate::dress::Key, Theme, Looks)>,
}

impl Cache {
    pub(crate) fn get(&mut self, key: crate::dress::Key, t: &Theme) -> Looks {
        if let Some((was, theme, looks)) = &self.kept {
            if *was == key && theme == t {
                return *looks;
            }
        }
        let looks = Looks::new(t);
        self.kept = Some((key, *t, looks));
        looks
    }
}

pub(crate) fn draw(
    p: &mut Painter,
    t: &Theme,
    looks: &Looks,
    c: f32,
    rect: Rect,
    round: f32,
    kind: Kind,
) -> Look {
    let i = match kind {
        Kind::Toast => 0,
        Kind::Notice => 1,
    };
    let plate = looks.plates[i];
    if looks.original {
        hub::glass(p, c, rect, round, plate, 0.0);
    } else {
        draw_panel(p, t, looks, c, rect, round, plate);
    }
    looks.messages[i]
}

fn draw_panel(
    p: &mut Painter,
    t: &Theme,
    looks: &Looks,
    c: f32,
    rect: Rect,
    round: f32,
    plate: Color,
) {
    let glint = solid(t.waves.glint);
    match t.outfit {
        Outfit::Classic => {
            p.soft(rect.offset(0.0, 1.7 * c), round, 4.0 * c, shadow(t, looks, 0.14));
            p.gradient(rect, round, plate.mix(glint, 0.12), plate);
            p.stroke(rect, round, c, t.edge);
        }
        Outfit::Nightdrive => outfit::plate(p, rect, round, plate, Some(t.accent)),
        // Console panels keep their own lines and surfaces.
        _ => outfit::plate(p, rect, round, plate, None),
    }

    // Light and color stay along the edges, away from the words.
    let actual = round.min(rect.h / 2.0) * outfit::bend(t.outfit);
    let side = actual.max(6.0 * c).min(rect.w / 2.0);
    let width = (rect.w - 2.0 * side).max(0.0);
    if t.outfit == Outfit::Pixel {
        let step = 2.0 * (rect.w.min(rect.h) / 28.0).clamp(1.0, 3.5);
        p.fill(Rect { h: step, ..rect.inset(step) }, 0.0, plate.mix(glint, 0.5));
    } else {
        let top = if matches!(t.outfit, Outfit::Pop | Outfit::Nightdrive) { 3.2 } else { 2.4 };
        p.fill(
            Rect::new(rect.x + side, rect.y + top * c, width, 0.8 * c),
            0.4 * c,
            glint.alpha(if t.name == ThemeName::Light { 0.85 } else { 0.45 }),
        );
    }
    if t.outfit == Outfit::Rails {
        let high = (rect.h - 12.0 * c).max(0.0);
        p.fill(Rect::new(rect.x + 3.0 * c, rect.y + 6.0 * c, 2.0 * c, high), 0.0, t.accent);
        p.fill(
            Rect::new(rect.x + rect.w - 5.0 * c, rect.y + 6.0 * c, 2.0 * c, high),
            0.0,
            t.cursor,
        );
    } else {
        let long = (width * 0.3).min(32.0 * c);
        p.fill(
            Rect::new(rect.x + (rect.w - long) / 2.0, rect.y + rect.h - 3.4 * c, long, 1.1 * c),
            0.55 * c,
            t.accent.alpha(if t.outfit == Outfit::Classic { 0.55 } else { 0.9 }),
        );
    }
}

fn row_grounds(t: &Theme, near: f32, original: bool) -> [Color; 8] {
    let base = if original {
        [t.panel; 4]
    } else if t.outfit == Outfit::Classic {
        [hub::quiet_glass(t); 4]
    } else {
        grounds(t, t.row, original)
    };
    if near <= 0.0 {
        return std::array::from_fn(|i| base[i % 4]);
    }
    let chosen = if t.outfit == Outfit::Classic {
        let (a, b) = glass_ends(t.chosen(), 0.6);
        [a, b, a, b]
    } else {
        grounds(t, t.chosen(), original)
    };
    if near >= 1.0 {
        return std::array::from_fn(|i| chosen[i % 4]);
    }
    // On the way, the light under the chosen row shows the panel, and then its light.
    std::array::from_fn(|i| {
        let under = over(t.panel.alpha(near), base[i % 4]);
        over(chosen[i % 4].alpha(near), under)
    })
}

/// If the light of a chosen row is too bright for its words, a veil of the panel calms it down.
fn row_veil(t: &Theme, under: [Color; 8]) -> (f32, [Color; 8]) {
    let mut last = under;
    for step in 0..=20 {
        let alpha = step as f32 / 20.0;
        last = under.map(|c| over(t.panel.alpha(alpha), c));
        let ink = readable(t.ink, t, &last);
        let soft = readable(t.muted, t, &last);
        if contrast(ink, &last) >= 4.5 && contrast(soft, &last) >= 4.5 {
            return (alpha, last);
        }
    }
    (1.0, last)
}

fn row_text(t: &Theme, near: f32, original: bool) -> (f32, [Color; 8]) {
    row_veil(t, row_grounds(t, near, original))
}

fn solve_row(t: &Theme, near: f32, original: bool) -> (f32, Look) {
    let (veil, grounds) = row_text(t, near, original);
    (veil, Look { ink: readable(t.ink, t, &grounds), soft: readable(t.quiet(near), t, &grounds) })
}

pub(crate) fn row_look(t: &Theme, looks: &Looks, near: f32) -> Look {
    looks.row(t, near).1
}

/// A row of the notification list. The chosen one keeps its usual light.
pub(crate) fn row(
    p: &mut Painter,
    t: &Theme,
    looks: &Looks,
    c: f32,
    rect: Rect,
    round: f32,
    near: f32,
) -> Look {
    if !looks.original && near < 1.0 {
        match t.outfit {
            Outfit::Classic => {
                p.fill(rect, round, hub::quiet_glass(t));
                p.stroke(rect, round, 0.9 * c, t.edge);
            }
            Outfit::Nightdrive => outfit::plate(p, rect, round, t.row, Some(t.edge)),
            _ => outfit::plate(p, rect, round, t.row, None),
        }
    }
    hub::lit(p, t, c, rect, round, near);
    let (veil, look) = looks.row(t, near);
    if veil > 0.0 {
        p.fill(rect, round, solid(t.panel).alpha(veil));
    }
    look
}

#[cfg(test)]
mod tests;

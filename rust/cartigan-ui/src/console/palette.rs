//! Themes that are made like a console: not only their colors and shapes, but also where things are
//! on the lower screen. The drawings, names and sounds are Cartigan's own.
//!
//! A [`Plan`] says where everything is. The pages ask [`crate::layout`] as ever, which asks here
//! first, so drawing and touch agree without knowing.

use super::*;
use crate::geometry::Rect;
use crate::outfit::{Coat, Outfit};
use crate::paint::Painter;
use crate::theme::{Color, Theme, Waves};

// What they are made of ---------------------------------------------------------------------------

/// The colors of a console theme. `own` is the usual theme that it stands on.
pub(crate) fn theme(outfit: Outfit, own: Theme) -> Theme {
    let bare = Color::BLACK.alpha(0.0);
    let (all, shadow) = match outfit {
        Outfit::Drops => (
            [
                0x0b3f78, 0x0d3a70, 0x15497f, 0xffffff, 0xd9eaf9, 0x74e6ff, 0x06294f, 0x5aa9de,
                0x8df3ff,
            ],
            Color::hex(0x062a52).alpha(0.6),
        ),
        Outfit::Crossbar => (
            [
                0x0b2340, 0x12304f, 0x1b3d60, 0xffffff, 0xb9cce0, 0xd7ecff, 0x0b2340, 0x6f97bd,
                0x9fd4ff,
            ],
            Color::BLACK.alpha(0.45),
        ),
        Outfit::Blades => (
            [
                0x0a0f0a, 0x141b13, 0x1f2a1d, 0xf4fff0, 0xaec4a8, 0x9be22d, 0x0c1504, 0x4f7a24,
                0xb8ff45,
            ],
            Color::BLACK.alpha(0.5),
        ),
        Outfit::Rails => (
            [
                0xebebeb, 0xfbfbfb, 0xf0f0f0, 0x2d2d2d, 0x5c5c5c, 0x2f4fe0, 0xffffff, 0xcdcdcd,
                0x00a7c0,
            ],
            bare,
        ),
        Outfit::Channel => (
            [
                0xf0f2f4, 0xffffff, 0xeef3f6, 0x3a3f45, 0x5c646b, 0x00739e, 0xffffff, 0xb4bfc6,
                0x35b4e0,
            ],
            Color::WHITE.alpha(0.9),
        ),
        _ => (
            [
                0xeaf5fa, 0xffffff, 0xebf6fb, 0x34444c, 0x54646c, 0x1467b8, 0xffffff, 0xa9d3e5,
                0x2aa9dc,
            ],
            Color::WHITE.alpha(0.9),
        ),
    };
    made(outfit, own, all, shadow)
}

/// Those that are light have the same things in the dark, for the screen beside a game.
pub(crate) fn night(outfit: Outfit) -> Option<[u32; 9]> {
    Some(match outfit {
        Outfit::Rails => [
            0x2d2d2d, 0x3a3a3a, 0x464646, 0xffffff, 0xc6c6c6, 0x35e0f2, 0x14262a, 0x6a6a6a,
            0x35e0f2,
        ],
        Outfit::Channel => [
            0x1e2328, 0x2b3238, 0x363e45, 0xf4f8fa, 0xbac6ce, 0x52cdf2, 0x10222b, 0x67757f,
            0x52cdf2,
        ],
        Outfit::Square => [
            0x15242e, 0x213541, 0x2c4351, 0xf3fafd, 0xb5c9d3, 0x6fd0f5, 0x10232d, 0x4f7487,
            0x6fd0f5,
        ],
        _ => return None,
    })
}

pub(super) fn made(outfit: Outfit, own: Theme, all: [u32; 9], title_shadow: Color) -> Theme {
    let [back, panel, row, ink, muted, accent, on_accent, edge, cursor] = all.map(Color::hex);
    Theme {
        outfit,
        back,
        panel,
        row,
        ink,
        muted,
        accent,
        on_accent,
        edge,
        cursor,
        reading: ink,
        title: ink,
        title_shadow,
        waves: Waves {
            sky: back.mix(Color::WHITE, 0.2),
            base: back,
            deep: panel.mix(edge, 0.4),
            crest: cursor,
            glint: Color::WHITE,
            accent,
        },
        ..own
    }
}

/// See [`crate::outfit::bend`].
pub(crate) fn bend(outfit: Outfit) -> f32 {
    match outfit {
        Outfit::Crossbar => 0.2,
        Outfit::Blades => 0.4,
        Outfit::Rails => 0.16,
        Outfit::Square => 0.5,
        _ => 1.0,
    }
}

/// See [`Coat::button`].
pub(crate) fn button(coat: &Coat, color: Color) -> (Color, Color) {
    match coat.outfit {
        Outfit::Drops => {
            // As deep as white signs need it.
            let mut deep = (0..8).map(|step| color.mix(Color::BLACK, 0.06 * step as f32));
            let found = deep.clone().find(|deep| 1.05 / (deep.luminance() + 0.05) > 3.1);
            (found.or(deep.next_back()).unwrap_or(color), Color::WHITE)
        }
        Outfit::Crossbar => (coat.panel.mix(color, 0.12), coat.ink),
        Outfit::Blades => (coat.panel.mix(color, 0.08), coat.accent),
        Outfit::Channel => (coat.panel, coat.accent),
        // The sign has the color. A pale one gets darker on white.
        _ if coat.panel.luminance() > 0.5 => (coat.panel, color.mix(Color::BLACK, 0.28)),
        _ => (coat.panel, color.mix(Color::WHITE, 0.35)),
    }
}

/// See [`crate::outfit::plate`].
pub(crate) fn plate(
    p: &mut Painter,
    rect: Rect,
    round: f32,
    (solid, line): (Color, Option<Color>),
    unit: f32,
) {
    let coat = p.coat;
    let alpha = solid.0[3];
    let strong = solid.luminance().max(coat.panel.luminance()) + 0.05
        > 2.0 * (solid.luminance().min(coat.panel.luminance()) + 0.05);
    match coat.outfit {
        Outfit::Drops => {
            p.gradient(rect, round, solid.mix(Color::WHITE.alpha(alpha), 0.22), solid);
            p.stroke(rect, round, 1.1 * unit, Color::WHITE.alpha(0.45 * alpha));
        }
        Outfit::Crossbar => {
            // Barely there, with light along its upper edge.
            let thin = if strong { solid } else { solid.alpha(0.82) };
            p.gradient(rect, round, thin, thin.alpha(0.86));
            p.stroke(rect, round, 0.7 * unit, coat.edge.alpha(0.65 * alpha));
        }
        Outfit::Blades => {
            let low = solid.mix(Color::BLACK.alpha(alpha), 0.35);
            p.gradient(rect, round, solid.mix(Color::WHITE.alpha(alpha), 0.08), low);
            p.stroke(rect, round, 1.1 * unit, coat.accent.alpha(0.55 * alpha));
        }
        Outfit::Rails => {
            p.fill(rect, round, solid);
            if !strong {
                p.stroke(rect, round, 0.8 * unit, coat.edge.alpha(alpha));
            }
        }
        _ => {
            let shade = Color::hex(0x1c3442).alpha(0.22 * alpha);
            p.soft(rect.offset(0.0, 1.1 * unit), round, 2.6 * unit, shade);
            let low = solid.mix(coat.edge.alpha(alpha), if strong { 0.12 } else { 0.28 });
            p.gradient(rect, round, solid.mix(Color::WHITE.alpha(alpha), 0.1), low);
            let edge = if strong { solid.mix(Color::BLACK.alpha(alpha), 0.2) } else { coat.edge };
            let edge = line.map_or(edge, |line| coat.edge.mix(line, 0.25));
            p.stroke(rect, round, unit, edge.alpha(alpha / edge.0[3].max(0.01)));
        }
    }
}

/// How the large folder on the upper screen is made.
pub(crate) struct Shell {
    pub round: f32,
    pub line: f32,
    pub edge: Color,
    pub back: Color,
    pub front: Color,
    /// A bright line near the bottom.
    pub strip: Option<Color>,
    pub sign: Color,
}

pub(crate) fn folder(coat: &Coat, tint: Color) -> Shell {
    let white = Color::WHITE;
    match coat.outfit {
        Outfit::Drops => Shell {
            round: 34.0,
            line: 4.0,
            edge: tint.mix(white, 0.6),
            back: tint.mix(Color::BLACK, 0.35),
            front: tint,
            strip: None,
            sign: white,
        },
        Outfit::Crossbar => Shell {
            round: 5.0,
            line: 2.0,
            edge: coat.accent.mix(white, 0.25),
            back: Color::hex(0x0b2340),
            front: Color::hex(0x123a63).mix(tint, 0.12),
            strip: Some(coat.accent.mix(white, 0.3)),
            sign: white,
        },
        Outfit::Blades => Shell {
            round: 9.0,
            line: 4.0,
            edge: coat.accent.mix(coat.panel, 0.25),
            back: coat.panel.mix(Color::BLACK, 0.4),
            front: coat.panel.mix(white, 0.05),
            strip: Some(coat.accent),
            sign: coat.accent,
        },
        Outfit::Rails => Shell {
            round: 8.0,
            line: 0.0,
            edge: tint,
            back: tint.mix(Color::BLACK, 0.28),
            front: tint,
            strip: None,
            sign: white,
        },
        _ => Shell {
            round: 20.0,
            line: 4.0,
            edge: coat.edge,
            back: coat.panel.mix(coat.edge, 0.45),
            front: coat.panel,
            strip: Some(tint),
            sign: button(coat, tint).1,
        },
    }
}

/// The picture of its lower screen for the store.
pub(crate) fn sample(p: &mut Painter, rect: Rect, c: f32, t: &Theme) {
    let Some(plan) = Plan::of(t.outfit) else { return };
    let Some(wallpaper) = t.outfit.wallpaper() else { return };
    let [sky, ground, first, second] = crate::scene::colors(wallpaper, t.name, None);
    let at = |x: f32, y: f32, w: f32, h: f32| {
        Rect::new(rect.x + x * rect.w, rect.y + y * rect.h, w * rect.w, h * rect.h)
    };
    let colors = [0x2998f6, 0xff507f, 0x25b79d, 0xf5a13c, 0x7f6fe8].map(Color::hex);
    p.gradient(rect, 0.0, sky, ground);
    match plan {
        Plan::Channel => {
            for index in 0..6 {
                let (x, y) = ((index % 3) as f32, (index / 3) as f32);
                let tile = at(0.46 + 0.17 * x, 0.1 + 0.25 * y, 0.15, 0.21);
                p.fill(tile, 2.0 * c, colors[index % 5].mix(Color::WHITE, 0.6));
                p.stroke(tile, 2.0 * c, 0.7 * c, t.edge);
            }
            p.fill(at(0.0, 0.66, 1.0, 0.34), 0.0, t.back.mix(t.edge, 0.35));
            p.fill(at(0.0, 0.65, 1.0, 0.025), 0.0, first);
        }
        Plan::Crossbar => {
            for index in 0..4 {
                let side = if index == 1 { 0.13 } else { 0.08 };
                let (x, y) = (0.5 + 0.13 * index as f32, 0.3);
                let place = at(x - side / 2.0, y - side, side, 2.0 * side);
                p.fill(place, 3.0 * c, t.ink.alpha(if index == 1 { 1.0 } else { 0.5 }));
                if index > 0 {
                    p.fill(at(0.59, 0.36 + 0.1 * index as f32, 0.28, 0.035), 0.0, second);
                }
            }
        }
        Plan::Blades => {
            for index in 0..3 {
                let x = 0.52 + 0.06 * index as f32;
                p.fill(at(x, 0.0, 0.05, 1.0), 0.0, second.mix(first, 0.12 * index as f32));
            }
            p.fill(at(0.7, 0.0, 0.3, 1.0), 0.0, t.row);
            p.fill(at(0.695, 0.0, 0.012, 1.0), 0.0, first);
        }
        Plan::Drops => {
            for index in 0..6 {
                let (x, y) = ((index % 3) as f32 + 0.5 * (index / 3) as f32, (index / 3) as f32);
                let side = 0.25 * rect.h;
                let spot = at(0.44 + 0.17 * x, 0.1 + 0.29 * y, 0.0, 0.0);
                p.ball(Rect { w: side, h: side, ..spot }, 1.0, colors[index % 5]);
            }
        }
        Plan::Rails => {
            p.fill(at(0.0, 0.0, 0.035, 1.0), 0.0, second);
            p.fill(at(0.965, 0.0, 0.035, 1.0), 0.0, first);
            for (index, color) in colors.into_iter().take(2).enumerate() {
                p.fill(at(0.5 + 0.23 * index as f32, 0.16, 0.2, 0.42), 0.0, color);
            }
            p.stroke(at(0.49, 0.13, 0.22, 0.48), 0.0, 1.4 * c, t.cursor);
        }
        Plan::Square => {
            for index in 0..8 {
                let (x, y) = ((index % 4) as f32, (index / 4) as f32);
                let tile = at(0.46 + 0.125 * x, 0.12 + 0.24 * y, 0.1, 0.19);
                p.fill(tile, 4.0 * c, Color::WHITE);
                p.fill(tile.scaled(0.5), 2.0 * c, colors[index % 5]);
            }
        }
    }
}

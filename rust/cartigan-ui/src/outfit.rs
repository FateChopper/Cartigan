//! Themes that change everything: colors, letters, shapes, folders and what is behind them.
//!
//! An [`Outfit`] says how things are made. What it paints with is a [`Theme`] like any other, so
//! every page wears it without knowing. The painter carries a [`Coat`] for what no color can say.

use serde::{Deserialize, Serialize};

use crate::console;
use crate::geometry::{Mat4, Rect};
use crate::paint::{Align, Object, Paint, Painter};
use crate::papercraft;
use crate::prefs::{Arrange, Face};
use crate::scene::Wallpaper;
use crate::text::Weight;
use crate::theme::{Color, Theme, ThemeName, Waves, theme};

/// How everything in Cartigan is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum Outfit {
    /// Glass and round corners, in the colors of a [`ThemeName`].
    #[default]
    Classic,
    /// Tubes of light in the dark.
    Nightdrive,
    /// Large square pixels.
    Pixel,
    /// Ink and tape on ruled paper.
    Notebook,
    /// One color on a black tube screen.
    Terminal,
    /// Thick lines and flat colors, like a printed comic.
    Pop,
    /// White walls, black type and few colors.
    Gallery,
    /// A small stage of cut and folded paper.
    Papercraft,
    /// Round drops on colored waves. This one and the next five are made like a console: see
    /// [`crate::console`].
    Drops,
    /// Signs in a row that a list crosses, before silk in the dark.
    Crossbar,
    /// Upright blades beside each other, with a green light behind them.
    Blades,
    /// One row of large squares on a plain ground, between two bright rails.
    Rails,
    /// A wall of white channels, and a bar with two round keys.
    Channel,
    /// Many small squares on a bright place.
    Square,
}

impl Outfit {
    pub const ALL: [Self; 14] = [
        Self::Classic,
        Self::Nightdrive,
        Self::Pixel,
        Self::Notebook,
        Self::Terminal,
        Self::Pop,
        Self::Gallery,
        Self::Papercraft,
        Self::Drops,
        Self::Crossbar,
        Self::Blades,
        Self::Rails,
        Self::Channel,
        Self::Square,
    ];

    /// Whether it is light or dark, for whatever only knows that.
    pub(crate) fn base(self) -> Option<ThemeName> {
        match self {
            Self::Classic => None,
            Self::Nightdrive | Self::Terminal => Some(ThemeName::Amoled),
            Self::Drops | Self::Crossbar | Self::Blades => Some(ThemeName::Dark),
            Self::Pixel
            | Self::Notebook
            | Self::Pop
            | Self::Gallery
            | Self::Papercraft
            | Self::Rails
            | Self::Channel
            | Self::Square => Some(ThemeName::Light),
        }
    }

    /// The place that belongs to it.
    pub(crate) fn wallpaper(self) -> Option<Wallpaper> {
        Some(match self {
            Self::Classic => return None,
            Self::Nightdrive => Wallpaper::Sunset,
            Self::Pixel => Wallpaper::Pixels,
            Self::Notebook => Wallpaper::Page,
            Self::Terminal => Wallpaper::Tube,
            Self::Pop => Wallpaper::Halftone,
            Self::Gallery => Wallpaper::Shapes,
            Self::Papercraft => Wallpaper::Paper,
            Self::Drops => Wallpaper::Swirl,
            Self::Crossbar => Wallpaper::Silk,
            Self::Blades => Wallpaper::Core,
            Self::Rails => Wallpaper::Slate,
            Self::Channel => Wallpaper::Stripes,
            Self::Square => Wallpaper::Ground,
        })
    }

    /// The first page, and how folders open.
    pub(crate) fn layout(self) -> Option<(Face, Arrange)> {
        Some(match self {
            Self::Classic => return None,
            Self::Nightdrive => (Face::Carousel, Arrange::Shelf),
            Self::Pixel | Self::Notebook => (Face::Tiles, Arrange::Grid),
            Self::Terminal => (Face::Together, Arrange::List),
            Self::Pop => (Face::Tiles, Arrange::Shelf),
            Self::Gallery => (Face::Carousel, Arrange::Physical),
            Self::Papercraft => (Face::Together, Arrange::Grid),
            Self::Crossbar | Self::Blades => (Face::Own, Arrange::List),
            Self::Rails => (Face::Own, Arrange::Shelf),
            Self::Drops | Self::Channel | Self::Square => (Face::Own, Arrange::Grid),
        })
    }

    pub(crate) fn theme(self) -> Option<Theme> {
        const fn hex(rgb: u32) -> Color {
            Color::hex(rgb)
        }
        let own = theme(self.base()?);
        let bare = Color::BLACK.alpha(0.0);
        let waves = |sky, base, deep, crest, glint, accent| Waves {
            sky: hex(sky),
            base: hex(base),
            deep: hex(deep),
            crest: hex(crest),
            glint: hex(glint),
            accent: hex(accent),
        };
        Some(match self {
            Self::Classic => return None,
            Self::Drops
            | Self::Crossbar
            | Self::Blades
            | Self::Rails
            | Self::Channel
            | Self::Square => console::theme(self, own),
            Self::Nightdrive => Theme {
                outfit: self,
                back: hex(0x0b0418),
                panel: hex(0x160a2b),
                row: hex(0x1f0f3a),
                ink: hex(0xfdf3ff),
                muted: hex(0xc3a6e6),
                accent: hex(0xff4fc3),
                on_accent: hex(0x12001f),
                edge: hex(0x8a3ff0),
                cursor: hex(0x21e6ff),
                reading: hex(0xffffff),
                title: hex(0xffffff),
                title_shadow: hex(0xff2fa8).alpha(0.9),
                waves: waves(0x12052e, 0x1a0838, 0x3a0f6b, 0xff4fc3, 0xffd36b, 0x21e6ff),
                ..own
            },
            Self::Pixel => Theme {
                outfit: self,
                back: hex(0xbfe9ff),
                panel: hex(0xfff6dc),
                row: hex(0xffeec0),
                ink: hex(0x1b1c33),
                muted: hex(0x54506b),
                accent: hex(0xb4233a),
                on_accent: hex(0xffffff),
                edge: hex(0x1b1c33),
                cursor: hex(0xffb300),
                reading: hex(0x1b1c33),
                title: hex(0x1b1c33),
                title_shadow: hex(0xffffff).alpha(0.7),
                waves: waves(0x9fe0ff, 0x93dd6c, 0x3aa655, 0x7ed957, 0xffffff, 0xffd84d),
                ..own
            },
            Self::Notebook => Theme {
                outfit: self,
                back: hex(0xfbf6e6),
                panel: hex(0xfffdf4),
                row: hex(0xf7f0da),
                ink: hex(0x1f2a56),
                muted: hex(0x5a6285),
                accent: hex(0xb32c2c),
                on_accent: hex(0xffffff),
                edge: hex(0x4a5688),
                cursor: hex(0xffd23f),
                reading: hex(0x1f2a56),
                title: hex(0x1f2a56),
                title_shadow: bare,
                waves: waves(0xfbf6e6, 0xf8f1da, 0xc9d5e8, 0xe4574f, 0xffffff, 0xffd23f),
                ..own
            },
            Self::Terminal => Theme {
                outfit: self,
                back: hex(0x010803),
                panel: hex(0x031208),
                row: hex(0x06200e),
                ink: hex(0x7dff9b),
                muted: hex(0x4fc46d),
                accent: hex(0x5cff85),
                on_accent: hex(0x001a08),
                edge: hex(0x1f7a3c),
                cursor: hex(0x5cff85),
                reading: hex(0x7dff9b),
                title: hex(0x9dffb4),
                title_shadow: hex(0x18c04a).alpha(0.45),
                waves: waves(0x010803, 0x020d05, 0x0a3a1a, 0x1c9c45, 0x8dffa8, 0x5cff85),
                ..own
            },
            Self::Pop => Theme {
                outfit: self,
                back: hex(0xffe14d),
                panel: hex(0xffffff),
                row: hex(0xfff2a8),
                ink: hex(0x111111),
                muted: hex(0x4a4436),
                accent: hex(0xd6163c),
                on_accent: hex(0xffffff),
                edge: hex(0x111111),
                cursor: hex(0x19b5fe),
                reading: hex(0x111111),
                title: hex(0x111111),
                title_shadow: hex(0xffffff),
                waves: waves(0xffd91f, 0xffe768, 0xff8a1f, 0xff4f7b, 0xffffff, 0x19b5fe),
                ..own
            },
            Self::Papercraft => Theme {
                outfit: self,
                back: hex(0xf3e7d3),
                panel: hex(0xfffaf0),
                row: hex(0xf8efdf),
                ink: hex(0x2b2a33),
                muted: hex(0x655b50),
                accent: hex(0xc23a24),
                on_accent: hex(0xffffff),
                edge: hex(0xd9c6a4),
                cursor: hex(0x2f62e0),
                reading: hex(0x2b2a33),
                title: hex(0x2b2a33),
                title_shadow: hex(0xfffaf0).alpha(0.6),
                waves: waves(0xfbeed2, 0xf9dfae, 0x1d5a6e, 0x63b5a5, 0xfffaf0, 0xf0a04a),
                ..own
            },
            Self::Gallery => Theme {
                outfit: self,
                back: hex(0xf3f1ec),
                panel: hex(0xffffff),
                row: hex(0xf3f1ec),
                ink: hex(0x111111),
                muted: hex(0x5d5a54),
                accent: hex(0x111111),
                on_accent: hex(0xffffff),
                edge: hex(0xb9b5ac),
                cursor: hex(0xe5391f),
                reading: hex(0x111111),
                title: hex(0x111111),
                title_shadow: bare,
                waves: waves(0xf3f1ec, 0xebe8e1, 0xd8d4ca, 0xe5391f, 0xffffff, 0x1f49c9),
                ..own
            },
        })
    }

    /// The same theme with its lights off, for the lower screen beside a game. One that is dark
    /// already stays as it is.
    pub(crate) fn night(self) -> Option<Theme> {
        let day = self.theme()?;
        if day.name != ThemeName::Light {
            return Some(day);
        }
        let own = theme(ThemeName::Dark);
        let night = |[back, panel, row, ink, muted, accent, on_accent, edge, cursor]: [u32; 9]| {
            let [back, panel, row] = [back, panel, row].map(Color::hex);
            let [ink, accent, edge] = [ink, accent, edge].map(Color::hex);
            Theme {
                outfit: self,
                back,
                panel,
                row,
                ink,
                muted: Color::hex(muted),
                accent,
                on_accent: Color::hex(on_accent),
                edge,
                cursor: Color::hex(cursor),
                reading: ink,
                title: ink,
                title_shadow: Color::BLACK.alpha(0.0),
                waves: Waves {
                    sky: back,
                    base: back,
                    deep: panel,
                    crest: edge,
                    glint: ink,
                    accent,
                },
                ..own
            }
        };
        Some(night(match self {
            // The window of an old role-playing game.
            Self::Pixel => [
                0x10142e, 0x1f2450, 0x2a3066, 0xfff6dc, 0xb9bde6, 0xffb300, 0x1b1c33, 0xfff6dc,
                0xff5d73,
            ],
            // A blackboard with chalk.
            Self::Notebook => [
                0x1d352c, 0x25453a, 0x2d5246, 0xf6f2e4, 0xbdd2c5, 0xffd76a, 0x1d352c, 0xf6f2e4,
                0xff9d8a,
            ],
            Self::Pop => [
                0x1a1446, 0x33278a, 0x3d30a0, 0xffffff, 0xd8d0fb, 0xffd91f, 0x111111, 0x070518,
                0x19b5fe,
            ],
            // After closing time.
            Self::Gallery => [
                0x141413, 0x1f1e1c, 0x2a2926, 0xf3f1ec, 0xb8b4ab, 0xf3f1ec, 0x111111, 0x6b6760,
                0xff5a3c,
            ],
            Self::Papercraft => [
                0x1d2350, 0x2e3370, 0x383e82, 0xfffaf0, 0xcdc9e6, 0xffc05c, 0x2b2a33, 0x4a5096,
                0xff8a5c,
            ],
            Self::Classic | Self::Nightdrive | Self::Terminal => return Some(day),
            Self::Drops
            | Self::Crossbar
            | Self::Blades
            | Self::Rails
            | Self::Channel
            | Self::Square => console::night(self)?,
        }))
    }
}

/// How round corners are, compared to the usual ones.
pub(crate) fn bend(outfit: Outfit) -> f32 {
    match outfit {
        // Paper finds its corners by itself, since a pill loses more than a card.
        Outfit::Classic | Outfit::Papercraft => 1.0,
        Outfit::Nightdrive => 0.3,
        Outfit::Notebook => 0.28,
        Outfit::Pop => 0.42,
        Outfit::Pixel | Outfit::Terminal | Outfit::Gallery => 0.0,
        Outfit::Drops
        | Outfit::Crossbar
        | Outfit::Blades
        | Outfit::Rails
        | Outfit::Channel
        | Outfit::Square => console::bend(outfit),
    }
}

/// A key of a keyboard and the letter on it, in any outfit but the usual one. One that is off has
/// only a breath of its color.
pub(crate) fn key(t: &Theme, color: Option<(Color, bool)>) -> (Color, Color) {
    let coat = Coat::of(t);
    match color {
        None => (t.panel, t.ink),
        Some((color, true)) if color == t.accent => (color, t.on_accent),
        Some((color, true)) => {
            // A word is thinner than a sign, so it can need another color.
            let (fill, sign) = coat.button(color);
            (fill, if sign.contrast(fill) < 3.0 { t.ink } else { sign })
        }
        Some((color, false)) => {
            // The color of the theme is one of its papers already.
            let own = if color == t.accent { color } else { coat.tint(color) };
            (t.panel.mix(own, 0.3), t.ink)
        }
    }
}

/// How the painter makes shapes.
#[derive(Debug, Clone, Copy)]
pub struct Coat {
    pub outfit: Outfit,
    pub(crate) ink: Color,
    pub(crate) panel: Color,
    pub(crate) accent: Color,
    pub(crate) edge: Color,
}

impl Default for Coat {
    fn default() -> Self {
        let [ink, panel, accent] = [Color::BLACK, Color::WHITE, Color::WHITE];
        Self { outfit: Outfit::Classic, ink, panel, accent, edge: ink }
    }
}

impl Coat {
    pub(crate) fn of(t: &Theme) -> Self {
        // A comic is drawn in black, also where its letters are white.
        let ink = if t.outfit == Outfit::Pop { t.edge } else { t.ink };
        Self { outfit: t.outfit, ink, panel: t.panel, accent: t.accent, edge: t.edge }
    }

    pub(crate) fn is_classic(&self) -> bool {
        self.outfit == Outfit::Classic
    }

    /// Whether things go from one color to another, and aren't flat.
    pub(crate) fn is_smooth(&self) -> bool {
        matches!(self.outfit, Outfit::Classic | Outfit::Nightdrive)
            || console::Plan::of(self.outfit).is_some_and(|plan| plan != console::Plan::Rails)
    }

    /// How round a round button is, so that it stays round where other corners aren't.
    pub(crate) fn disc(&self) -> f32 {
        if self.outfit == Outfit::Rails { 1.0 / self.bend() } else { 1.0 }
    }

    /// See [`bend`].
    pub(crate) fn bend(&self) -> f32 {
        bend(self.outfit)
    }

    /// How much of soft shadows and pools of light there is.
    pub(crate) fn haze(&self) -> f32 {
        match self.outfit {
            Outfit::Classic | Outfit::Nightdrive | Outfit::Papercraft => 1.0,
            Outfit::Terminal => 0.35,
            Outfit::Gallery => 0.5,
            Outfit::Pixel | Outfit::Notebook | Outfit::Pop => 0.0,
            Outfit::Rails => 0.4,
            Outfit::Drops
            | Outfit::Crossbar
            | Outfit::Blades
            | Outfit::Channel
            | Outfit::Square => 1.0,
        }
    }

    /// The color of a thing that is `color` in the usual theme.
    pub(crate) fn tint(&self, color: Color) -> Color {
        let own = match self.outfit {
            Outfit::Terminal => self.accent,
            Outfit::Gallery => self.ink,
            Outfit::Papercraft => return papercraft::tone(color),
            _ => return color,
        };
        own.alpha(color.0[3])
    }

    /// The inside of a round button of this color, and the sign on it.
    pub(crate) fn button(&self, color: Color) -> (Color, Color) {
        let alpha = color.0[3];
        let (fill, ink) = match self.outfit {
            Outfit::Classic | Outfit::Pixel => (color, Color::WHITE),
            Outfit::Nightdrive => (self.panel.mix(color, 0.16), color.mix(Color::WHITE, 0.45)),
            Outfit::Notebook => (self.panel.mix(color, 0.25), self.ink),
            Outfit::Terminal => (self.panel, self.accent),
            Outfit::Pop => (color.mix(Color::WHITE, 0.2), self.ink),
            Outfit::Gallery => (self.panel, self.ink),
            Outfit::Papercraft => (papercraft::tone(color), papercraft::CREAM),
            Outfit::Drops
            | Outfit::Crossbar
            | Outfit::Blades
            | Outfit::Rails
            | Outfit::Channel
            | Outfit::Square => console::button(self, color),
        };
        (Color([fill.0[0], fill.0[1], fill.0[2], alpha]), ink.alpha(alpha / ink.0[3]))
    }
}

/// A plate or a button, in place of one of glass.
pub(crate) fn plate(p: &mut Painter, rect: Rect, round: f32, color: Color, line: Option<Color>) {
    let coat = p.coat;
    let alpha = color.0[3];
    // About a pixel on a Thor for every 28 of the height. Glass that is nearly solid is solid here.
    let unit = (rect.w.min(rect.h) / 28.0).clamp(1.0, 3.5);
    let solid = Color([color.0[0], color.0[1], color.0[2], (alpha / 0.7).min(1.0)]);
    let ink = coat.ink.alpha(alpha);
    match coat.outfit {
        // These have a shader for it.
        Outfit::Classic | Outfit::Papercraft => p.plate(rect, round, 1.0, color),
        Outfit::Nightdrive => {
            let light = line.unwrap_or(color.mix(coat.accent, 0.6)).alpha(alpha);
            p.soft(rect.inset(-unit), round, 7.0 * unit, light.alpha(0.5));
            p.fill(rect, round, solid);
            p.stroke(rect, round, 1.6 * unit, light);
        }
        Outfit::Pixel => {
            // Steps in place of corners: two bars that cross.
            let step = 2.0 * unit;
            p.fill(Rect { x: rect.x + step, w: rect.w - 2.0 * step, ..rect }, 0.0, ink);
            p.fill(Rect { y: rect.y + step, h: rect.h - 2.0 * step, ..rect }, 0.0, ink);
            let inside = rect.inset(step);
            p.fill(inside, 0.0, solid);
            p.fill(Rect { h: step, ..inside }, 0.0, Color::WHITE.alpha(0.5 * alpha));
            let low = Rect { y: inside.y + inside.h - step, h: step, ..inside };
            p.fill(low, 0.0, Color::BLACK.alpha(0.22 * alpha));
        }
        Outfit::Notebook => {
            p.fill(rect, round, solid);
            // Drawn twice, and never quite the same.
            p.stroke(rect, round, 1.3 * unit, ink);
            let again = Rect::new(rect.x + unit, rect.y - unit, rect.w - unit, rect.h + 1.6 * unit);
            p.stroke(again, 1.3 * round, 0.8 * unit, ink.alpha(0.55));
        }
        Outfit::Terminal => {
            p.fill(rect, 0.0, solid);
            p.stroke(rect, 0.0, 1.2 * unit, coat.accent.alpha(0.8 * alpha));
        }
        Outfit::Pop => {
            p.fill(rect.offset(2.6 * unit, 2.6 * unit), round, ink);
            p.fill(rect, round, solid);
            p.stroke(rect, round, 2.4 * unit, ink);
        }
        Outfit::Gallery => {
            p.fill(rect, 0.0, solid);
            p.stroke(rect, 0.0, 0.9 * unit, ink);
        }
        Outfit::Drops
        | Outfit::Crossbar
        | Outfit::Blades
        | Outfit::Rails
        | Outfit::Channel
        | Outfit::Square => console::plate(p, rect, round, (solid, line), unit),
    }
}

/// Lays a flat piece on a folder: from its corner, how far in front, its size, corners and color.
fn sheet(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    [x, y, z, w, h]: [f32; 5],
    (round, color): (f32, Color),
) {
    let at = *at * Mat4::translate(x, y, z);
    p.plane(object, &at, (w, h), false, Paint::Fill(color, color, round), Color::WHITE);
}

/// A flat piece with a line around it.
fn framed(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    ([x, y, z, w, h], round): ([f32; 5], f32),
    (line, ink, fill): (f32, Color, Color),
) {
    sheet(p, object, at, [x, y, z, w, h], (round, ink));
    let inside = [x + line, y + line, z + 1.0, w - 2.0 * line, h - 2.0 * line];
    sheet(p, object, at, inside, ((round - line).max(0.0), fill));
}

/// What is behind the games in a folder.
pub(crate) fn folder_back(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    (w, h): (f32, f32),
    tint: Color,
) {
    let coat = p.coat;
    let whole = [0.0, 14.0, -28.0, w, h - 14.0];
    match coat.outfit {
        Outfit::Classic => {}
        Outfit::Papercraft => papercraft::paper_back(p, object, at, tint),
        Outfit::Nightdrive => {
            let dark = coat.panel.mix(tint, 0.1);
            framed(p, object, at, (whole, 10.0), (4.5, tint, dark));
        }
        Outfit::Pixel => {
            let dark = tint.mix(Color::BLACK, 0.32);
            // The corners are steps.
            sheet(p, object, at, [10.0, 4.0, -30.0, w - 20.0, h - 4.0], (0.0, coat.ink));
            framed(p, object, at, (whole, 0.0), (9.0, coat.ink, dark));
        }
        Outfit::Notebook => {
            // Two loose sheets, not quite on top of each other.
            let turned = *at
                * Mat4::translate(w / 2.0, h / 2.0, 0.0)
                * Mat4::rotate_z(-0.045)
                * Mat4::translate(-w / 2.0, -h / 2.0, 0.0);
            let far = [4.0, 12.0, -34.0, w - 8.0, h - 16.0];
            framed(p, object, &turned, (far, 3.0), (3.0, coat.ink, coat.panel));
            let fill = coat.panel.mix(tint, 0.35);
            framed(p, object, at, (whole, 5.0), (3.5, coat.ink, fill));
        }
        Outfit::Terminal => {
            framed(p, object, at, (whole, 0.0), (3.5, coat.accent, coat.panel));
            sheet(p, object, at, [0.0, 14.0, -26.0, w, 24.0], (0.0, coat.accent));
            for index in 0..3 {
                let x = w - 22.0 - 20.0 * index as f32;
                sheet(p, object, at, [x, 20.0, -24.5, 12.0, 12.0], (0.0, coat.panel));
            }
        }
        Outfit::Pop => {
            let shade = [15.0, 29.0, -34.0, w, h - 14.0];
            sheet(p, object, at, shade, (14.0, coat.ink));
            let fill = tint.mix(Color::WHITE, 0.45);
            framed(p, object, at, (whole, 14.0), (7.0, coat.ink, fill));
        }
        Outfit::Gallery => {
            framed(p, object, at, (whole, 0.0), (2.5, coat.ink, coat.panel));
        }
        Outfit::Drops
        | Outfit::Crossbar
        | Outfit::Blades
        | Outfit::Rails
        | Outfit::Channel
        | Outfit::Square => {
            let look = console::folder(&coat, tint);
            framed(p, object, at, (whole, look.round), (look.line, look.edge, look.back));
        }
    }
}

/// The front of a folder. Returns the color of the sign on it. Nothing on it is see-through, because
/// what is drawn first would hide the front behind it.
pub(crate) fn folder_front(
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    (w, h): (f32, f32),
    tint: Color,
) -> Color {
    let coat = p.coat;
    let whole = [0.0, 0.0, 1.0, w, h];
    match coat.outfit {
        Outfit::Classic => Color::WHITE,
        Outfit::Papercraft => papercraft::paper_front(p, object, at, tint),
        Outfit::Nightdrive => {
            let light = tint.mix(Color::WHITE, 0.3);
            let fill = coat.panel.mix(tint, 0.2);
            framed(p, object, at, (whole, 10.0), (5.0, light, fill));
            // Three fins, like on the back of a car.
            for index in 0..3 {
                let y = 34.0 + 20.0 * index as f32;
                for x in [22.0, w - 82.0] {
                    sheet(p, object, at, [x, y, 3.0, 60.0, 5.0], (2.0, fill.mix(light, 0.75)));
                }
            }
            light.mix(Color::WHITE, 0.4)
        }
        Outfit::Pixel => {
            let step = 9.0;
            sheet(p, object, at, [-step, step, 0.0, w + 2.0 * step, h - step], (0.0, coat.ink));
            framed(p, object, at, (whole, 0.0), (step, coat.ink, tint));
            let long = w - 2.0 * step;
            let pale = tint.mix(Color::WHITE, 0.45);
            sheet(p, object, at, [step, step, 3.0, long, step], (0.0, pale));
            sheet(p, object, at, [step, step, 3.0, step, h - 2.0 * step], (0.0, pale));
            let low = [step, h - 2.0 * step, 3.5, long, step];
            sheet(p, object, at, low, (0.0, tint.mix(Color::BLACK, 0.28)));
            Color::WHITE
        }
        Outfit::Notebook => {
            framed(p, object, at, (whole, 5.0), (3.5, coat.ink, coat.panel));
            // Ruled like the page, and held by a piece of tape.
            for index in 0..4 {
                let y = 28.0 + 22.0 * index as f32;
                let line = [6.0, y, 2.6, w - 12.0, 1.6];
                sheet(p, object, at, line, (0.0, Color::hex(0xa5bfe2)));
            }
            sheet(
                p,
                object,
                at,
                [w / 2.0 - 46.0, -13.0, 3.2, 92.0, 27.0],
                (1.0, tint.mix(coat.panel, 0.1)),
            );
            coat.ink
        }
        Outfit::Terminal => {
            framed(p, object, at, (whole, 0.0), (3.5, coat.accent, coat.panel));
            coat.accent
        }
        Outfit::Pop => {
            framed(p, object, at, (whole, 14.0), (7.0, coat.ink, tint));
            // Printed dots that get smaller away from the corner.
            for index in 0..18 {
                let (column, row) = (index % 6, index / 6);
                let side = 15.0 - 2.0 * column as f32 - 1.5 * row as f32;
                let (x, y) = (24.0 + 18.0 * column as f32, h - 24.0 - 18.0 * row as f32);
                let dot = [x - side / 2.0, y - side / 2.0, 5.0, side, side];
                sheet(p, object, at, dot, (side / 2.0, tint.mix(Color::WHITE, 0.5)));
            }
            Color::WHITE
        }
        Outfit::Gallery => {
            sheet(p, object, at, whole, (0.0, coat.ink));
            coat.panel
        }
        Outfit::Drops
        | Outfit::Crossbar
        | Outfit::Blades
        | Outfit::Rails
        | Outfit::Channel
        | Outfit::Square => {
            let look = console::folder(&coat, tint);
            framed(p, object, at, (whole, look.round), (look.line, look.edge, look.front));
            if let Some(color) = look.strip {
                let low = [look.line, h - 26.0, 3.0, w - 2.0 * look.line, 8.0];
                sheet(p, object, at, low, (0.0, color));
            }
            look.sign
        }
    }
}

/// A small picture of an outfit for the store: its place, its letters, a folder and a key.
pub(crate) fn sample(p: &mut Painter, rect: Rect, c: f32, t: &Theme) {
    let Some(wallpaper) = t.outfit.wallpaper() else { return };
    let [sky, ground, first, second] = crate::scene::colors(wallpaper, t.name, None);
    let at = |x: f32, y: f32, w: f32, h: f32| {
        Rect::new(rect.x + x * rect.w, rect.y + y * rect.h, w * rect.w, h * rect.h)
    };
    p.fill(rect, 0.0, sky);
    match t.outfit {
        Outfit::Classic => {}
        Outfit::Papercraft => {
            let side = 0.42 * rect.h;
            p.ellipse(Rect::new(rect.x + 0.56 * rect.w, rect.y + 0.14 * rect.h, side, side), first);
            p.fill(at(0.0, 0.5, 0.62, 0.5), 0.0, second);
            p.fill(at(0.0, 0.0, 0.045, 1.0), 0.0, Color::hex(0x2a7f86));
            p.fill(at(0.955, 0.0, 0.045, 1.0), 0.0, Color::hex(0x2a7f86));
            p.fill(at(0.0, 0.62, 1.0, 0.38), 0.0, t.panel);
        }
        Outfit::Nightdrive => {
            p.gradient(at(0.0, 0.0, 1.0, 0.6), 0.0, ground, sky.mix(first, 0.5));
            let side = 0.62 * rect.h;
            let sun = Rect::new(rect.center().0 - side / 2.0, rect.y + 0.12 * rect.h, side, side);
            // A round one, whatever the corners are.
            p.gradient(sun, side / 2.0 / p.coat.bend(), second, first);
            p.fill(at(0.0, 0.6, 1.0, 0.4), 0.0, ground);
            for index in 0..4 {
                let y = 0.6 + 0.028 * (index * index + index) as f32;
                p.fill(at(0.0, y, 1.0, 0.012), 0.0, first.alpha(0.8));
            }
        }
        Outfit::Pixel => {
            let side = 0.05 * rect.w;
            for (x, y, w) in [(0.1, 0.14, 4.0), (0.15, 0.08, 2.0), (0.66, 0.2, 5.0)] {
                let place = at(x, y, 0.0, 0.0);
                p.fill(Rect { w: w * side, h: side, ..place }, 0.0, Color::WHITE);
            }
            p.fill(at(0.0, 0.62, 1.0, 0.4), 0.0, second);
            p.fill(at(0.55, 0.52, 0.45, 0.4), 0.0, second);
            p.fill(at(0.0, 0.74, 1.0, 0.3), 0.0, ground);
        }
        Outfit::Notebook => {
            for index in 1..8 {
                p.fill(at(0.0, 0.13 * index as f32, 1.0, 0.012), 0.0, second.alpha(0.7));
            }
            p.fill(at(0.12, 0.0, 0.01, 1.0), 0.0, first);
        }
        Outfit::Terminal => {
            for index in 0..60 {
                let (column, row) = (index * 7 % 20, index * 13 % 11);
                let place = at(0.05 * column as f32 + 0.01, 0.09 * row as f32 + 0.02, 0.026, 0.05);
                p.fill(place, 0.0, first.alpha(0.12 + 0.05 * (index % 7) as f32));
            }
        }
        Outfit::Pop => {
            for index in 0..63 {
                // Printed dots that grow toward the lower corner.
                let (column, row) = ((index % 9) as f32, (index / 9) as f32);
                let side = 0.0105 * (column + 1.4 * row) * rect.w;
                let (x, y) = (rect.x + (column + 0.5) / 9.0 * rect.w, rect.y + row / 6.4 * rect.h);
                p.ellipse(Rect::new(x - side / 2.0, y - side / 2.0, side, side), first);
            }
        }
        Outfit::Gallery => {
            let side = 0.8 * rect.h;
            let spot = Rect::new(rect.x + 0.62 * rect.w, rect.y - 0.12 * rect.h, side, side);
            p.ellipse(spot, first);
            p.fill(at(0.0, 0.78, 0.4, 0.22), 0.0, second);
        }
        Outfit::Drops
        | Outfit::Crossbar
        | Outfit::Blades
        | Outfit::Rails
        | Outfit::Channel
        | Outfit::Square => console::sample(p, rect, c, t),
    }
    let title = at(0.07, 0.07, 0.6, 0.36);
    let mut px = 0.3 * rect.h;
    // Console previews put their drawing on the right; keep the letters clear of it.
    if matches!(
        t.outfit,
        Outfit::Drops
            | Outfit::Crossbar
            | Outfit::Blades
            | Outfit::Rails
            | Outfit::Channel
            | Outfit::Square
    ) {
        let room = 0.34 * rect.w;
        let wide = p.fonts.width_in(Weight::Title, px, "Aa");
        if wide > room {
            px *= room / wide;
        }
    }
    let line = (title.x, title.y + 0.85 * px);
    if t.title_shadow.0[3] > 0.0 {
        let shade = (line.0 + 0.06 * px, line.1 + 0.06 * px);
        p.line(Weight::Title, px, shade, t.title_shadow, "Aa");
    }
    p.line(Weight::Title, px, line, t.title, "Aa");
    let colors = [0x2998f6, 0xff507f].map(Color::hex);
    for (index, color) in colors.into_iter().enumerate() {
        let side = 0.2 * rect.h;
        let x = rect.x + 0.08 * rect.w + 1.35 * side * index as f32;
        let place = Rect::new(x, rect.y + 0.7 * rect.h, side, side);
        p.ball(place, 1.0, p.coat.tint(color));
    }
    let key = at(0.64, 0.7, 0.28, 0.2);
    plate(p, key, key.h / 2.0, t.accent, None);
    p.text_fit(0.62 * key.h.max(8.0 * c), key, Align::Center, t.on_accent, "A");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_can_be_read_beside_a_game() {
        for outfit in Outfit::ALL {
            let Some(t) = outfit.night() else { continue };
            assert!(t.outfit == outfit && t.name != ThemeName::Light);
            for (what, text, surface) in [
                ("name", t.ink, t.back),
                ("time", t.muted, t.back),
                ("card", t.ink, t.panel),
                ("head", t.accent, t.panel),
                ("eject", t.on_accent, t.accent),
            ] {
                let contrast = text.contrast(surface);
                assert!(contrast >= 4.5, "{outfit:?} {what}: {contrast:.2}");
            }
        }
    }

    #[test]
    fn words_can_be_read_in_every_outfit() {
        for outfit in Outfit::ALL {
            let Some(t) = outfit.theme() else { continue };
            assert_eq!((t.outfit, Some(t.name)), (outfit, outfit.base()));
            let ground = crate::scene::colors(outfit.wallpaper().unwrap(), t.name, None)[1];
            for (what, text, surface) in [
                ("panel", t.ink, t.panel),
                ("row", t.ink, t.row),
                ("quiet panel", t.muted, t.panel),
                ("quiet row", t.muted, t.row),
                ("accent", t.on_accent, t.accent),
                ("key", t.panel, t.ink),
                ("status", t.reading, t.panel),
                ("title", t.title, ground),
                ("chosen", t.ink, t.chosen()),
                ("quiet chosen", t.quiet(1.0), t.chosen()),
                ("glass", t.ink, crate::hub::quiet_glass(&t)),
            ] {
                let contrast = text.contrast(surface);
                assert!(contrast >= 4.5, "{outfit:?} {what}: {contrast:.2}");
            }
            assert!(t.rim().contrast(t.panel) >= 3.0, "{outfit:?} light");
            assert!(t.accent.contrast(t.panel) >= 3.0, "{outfit:?} accent");
        }
    }
}

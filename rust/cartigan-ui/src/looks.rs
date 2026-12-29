//! The page with looks: some that Cartigan brings, and those that the player keeps.

use crate::app::{App, Button, Panel};
use crate::audio::Sound;
use crate::dress::{Key, color, dressed};
use crate::geometry::Rect;
use crate::hub;
use crate::paint::{Align, Painter};
use crate::rooms::Spot;
use crate::scene::{self, Wallpaper};
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::style::Style;
use crate::theme::{Color, ThemeName};

/// How many looks the player can keep.
pub(crate) const KEPT: usize = 4;
const COLUMNS: usize = 4;

/// Name, theme, color and wallpaper. They leave layout, folders and round buttons as they are.
const READY: [(&str, ThemeName, usize, Wallpaper); 8] = [
    ("Original", ThemeName::Light, 0, Wallpaper::Waves),
    ("Blossom", ThemeName::Light, 2, Wallpaper::Bubbles),
    ("Meadow", ThemeName::Light, 0, Wallpaper::Hills),
    ("Lavender", ThemeName::Light, 3, Wallpaper::Ribbons),
    ("Sketchbook", ThemeName::Light, 1, Wallpaper::Symbols),
    ("Starlight", ThemeName::Dark, 6, Wallpaper::Stars),
    ("Dusk", ThemeName::Dark, 11, Wallpaper::Waves),
    ("Arcade", ThemeName::Amoled, 9, Wallpaper::Tiles),
];

#[derive(Debug, Clone, Default)]
pub(crate) struct Looks {
    /// The look from when the page was opened.
    before: Option<Box<Style>>,
    /// The one that was just taken away, and its place.
    removed: Option<(usize, Style)>,
}

pub(crate) fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 10.0, 82.0, 34.0), Spot::Back)];
    if app.prefs.style_before.is_some() {
        all.push((at(200.0, 10.0, 120.0, 34.0), Spot::LookBefore));
    }
    let wide = 394.0 / COLUMNS as f32;
    let place = |index: usize, top: f32| {
        let (column, row) = ((index % COLUMNS) as f32, (index / COLUMNS) as f32);
        at(14.0 + column * wide, top + row * 94.0, wide - 4.0, 88.0)
    };
    all.extend((0..READY.len()).map(|index| (place(index, 54.0), Spot::Dress(index))));
    all.extend((0..KEPT).map(|index| (place(index, 268.0), Spot::Kept(index))));
    all
}

impl App {
    fn ready(&self, index: usize) -> Style {
        let (_, theme, hue, wallpaper) = READY[index];
        self.style().in_colors(theme, hue, wallpaper)
    }

    fn kept_look(&self, index: usize) -> Option<&Style> {
        self.prefs.looks.get(index).and_then(Option::as_ref)
    }

    pub(crate) fn open_looks(&mut self, now: f64) {
        self.looks = Looks { before: Some(Box::new(self.style())), removed: None };
        let own = self.style();
        let kept = (0..KEPT)
            .find(|index| {
                self.kept_look(*index).is_some_and(|kept| kept.clone().beside(own.clone()) == own)
            })
            .map(Spot::Kept);
        let ready = (0..READY.len()).find(|index| self.ready(*index) == own).map(Spot::Dress);
        self.open_room(Panel::Looks, kept.or(ready).unwrap_or(Spot::Dress(0)), now);
    }

    fn put_on(&mut self, style: Style, now: f64) {
        if style == self.style() {
            return self.sound(Sound::Edge);
        }
        // However many the player tries, one press leads back to where it began.
        if let Some(before) = self.looks.before.clone() {
            self.prefs.style_before = Some(before);
        }
        self.wear_style(style, now);
        self.sound(Sound::Select);
    }

    pub(crate) fn use_look(&mut self, spot: Spot, now: f64) {
        match spot {
            Spot::Dress(index) => self.put_on(self.ready(index), now),
            Spot::Kept(index) => match self.kept_look(index).cloned() {
                Some(style) => self.put_on(style.beside(self.style()), now),
                None => self.keep_look(index, self.style(), now),
            },
            _ => {
                self.undo_look(now);
                self.sound(Sound::Select);
            }
        }
    }

    fn keep_look(&mut self, index: usize, style: Style, now: f64) {
        let looks = &mut self.prefs.looks;
        if looks.len() <= index {
            looks.resize(index + 1, None);
        }
        looks[index] = Some(style);
        self.looks.removed = None;
        self.save();
        self.sound(Sound::Select);
        self.animate(now, 0.3);
    }

    /// X takes one of the player's own away, and brings it back. Y is for the look before.
    pub(crate) fn look_button(&mut self, button: Button, now: f64) {
        match (button, self.spot) {
            (Button::Y, _) if self.prefs.style_before.is_some() => {
                self.use_look(Spot::LookBefore, now);
            }
            (Button::X, Spot::Kept(index)) => {
                let gone = self.looks.removed.take_if(|(place, _)| *place == index);
                if self.kept_look(index).is_none() {
                    let Some((_, style)) = gone else { return self.sound(Sound::Edge) };
                    return self.keep_look(index, style, now);
                }
                self.looks.removed = self.prefs.looks[index].take().map(|style| (index, style));
                self.save();
                self.sound(Sound::Back);
                self.say("That look is gone. X brings it back.", now);
                self.animate(now, 0.3);
            }
            _ => self.sound(Sound::Edge),
        }
    }
}

/// A small picture of a look: its wallpaper behind, a folder, and a key below.
fn picture(app: &App, p: &mut Painter, rect: Rect, c: f32, key: Key) {
    let (name, hue, _, wallpaper) = key;
    let t = dressed(key);
    let round = 9.0 * c;
    let folder = app.folder_color(app.filter);
    let [mut top, mut low, mut first, mut second, ..] =
        scene::colors(wallpaper, name, color(hue), folder);
    if matches!(wallpaper, Wallpaper::Waves | Wallpaper::Picture) {
        (top, low, first, second) = (t.waves.sky, t.waves.base, t.waves.crest, t.waves.deep);
    }
    p.gradient(rect, round, top, low);
    let at = |x: f32, y: f32, w: f32, h: f32| {
        Rect::new(rect.x + x * rect.w, rect.y + y * rect.h, w * rect.w, h * rect.h)
    };
    // What floats behind, only hinted at.
    let small = |p: &mut Painter, x: f32, y: f32, side: f32, color: Color| {
        let half = side * c / 2.0;
        let (x, y) = (rect.x + x * rect.w, rect.y + y * rect.h);
        let round = if wallpaper == Wallpaper::Tiles { 2.0 * c } else { half };
        p.fill(Rect::new(x - half, y - half, 2.0 * half, 2.0 * half), round, color);
    };
    match wallpaper {
        Wallpaper::Waves | Wallpaper::Hills | Wallpaper::Ribbons | Wallpaper::Candy => {
            p.fill(at(0.0, 0.44, 1.0, 0.56), round, second.alpha(0.55));
            p.fill(at(0.0, 0.62, 1.0, 0.38), round, first.alpha(0.65));
        }
        _ => {
            let places = [(0.1, 0.2, 5.0), (0.24, 0.62, 8.0), (0.86, 0.24, 9.0), (0.74, 0.7, 5.0)];
            for (index, (x, y, side)) in places.into_iter().enumerate() {
                let side = if wallpaper == Wallpaper::Stars { side * 0.4 } else { side };
                small(p, x, y, side, if index % 2 == 0 { first } else { second });
            }
        }
    }
    // A folder as it stands on Home: its back with the tab, a game, and the front.
    let back = folder.mix(Color::BLACK, 0.24);
    p.soft(at(0.34, 0.56, 0.32, 0.06), 2.0 * c, 2.4 * c, Color::BLACK.alpha(0.3));
    p.fill(at(0.37, 0.15, 0.14, 0.14), 2.0 * c, back);
    p.fill(at(0.36, 0.21, 0.28, 0.36), 2.6 * c, back);
    p.fill(at(0.43, 0.16, 0.14, 0.24), 1.6 * c, Color::WHITE.mix(folder, 0.12));
    p.gradient(at(0.335, 0.34, 0.33, 0.27), 3.2 * c, folder.mix(Color::WHITE, 0.26), folder);
    // The light of what is chosen, and the large key.
    let (bar, half) = (at(0.1, 0.74, 0.46, 0.17), c);
    p.fill(bar.inset(-half), bar.h / 2.0 + half, t.cursor);
    p.fill(bar, bar.h / 2.0, t.panel);
    let start = at(0.64, 0.74, 0.26, 0.17);
    p.gradient(start, start.h / 2.0, t.accent.mix(Color::WHITE, 0.24), t.accent);
}

pub(crate) fn draw(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
) {
    use Align::{Center, Left};
    let (t, c) = (desk.t, desk.c);
    let own = app.style();
    let line = Rect::new(x + 20.0 * c, y + 8.0 * c, 176.0 * c, 24.0 * c);
    p.text_fit(18.0 * c, line, Left, t.ink, "Looks");
    p.text_fit(11.0 * c, line.offset(0.0, 21.0 * c), Left, t.muted, "A puts one on");
    let line = Rect::new(x + 20.0 * c, y + 244.0 * c, 380.0 * c, 20.0 * c);
    let hint = match desk.spot {
        Spot::Kept(index) if app.kept_look(index).is_some() => "Your own. X takes it away",
        _ => "Your own",
    };
    p.text_fit(12.4 * c, line, Left, t.ink, hint);
    for (rect, spot) in spots {
        let near = desk.near(*spot);
        let (key, label, worn) = match *spot {
            Spot::Back => {
                desk.back(p, *rect);
                continue;
            }
            Spot::LookBefore => {
                let ink = desk.key(p, *rect, *spot, false);
                hub::lettered(p, t, c, *rect, (11.6 * c, ink), ("Y", "Look before"));
                continue;
            }
            Spot::Dress(index) => {
                let style = app.ready(index);
                (Some(style.colors()), READY[index].0.to_owned(), style == own)
            }
            Spot::Kept(index) => match app.kept_look(index) {
                Some(style) => (
                    Some(style.colors()),
                    format!("Look {}", index + 1),
                    style.clone().beside(own.clone()) == own,
                ),
                None => (None, "Keep this one".to_owned(), false),
            },
            _ => continue,
        };
        let round = 12.0 * c;
        desk.ring(p, *rect, round, near);
        p.fill(rect.offset(0.0, 1.4 * c), round, t.edge);
        p.fill(*rect, round, t.panel.mix(t.chosen(), near));
        let inside = rect.inset(4.0 * c);
        let view = Rect { h: inside.h - 19.0 * c, ..inside };
        match key {
            Some(key) => picture(app, p, view, c, key),
            None => {
                p.fill(view, 9.0 * c, t.row);
                p.stroke(view, 9.0 * c, 0.9 * c, t.edge);
                desk.icon(p, view, &data::LINE_PLUS, 20.0, t.muted);
            }
        }
        let ink = t.ink;
        let words = Rect::new(inside.x, view.y + view.h, inside.w, inside.h - view.h);
        p.text_fit(10.8 * c, words.offset(0.0, 1.0 * c), Center, ink, &label);
        if worn {
            let mark = Rect::new(view.x + view.w - 17.0 * c, view.y + 3.0 * c, 14.0 * c, 14.0 * c);
            p.fill(mark, 7.0 * c, t.accent);
            p.stroke(mark, 7.0 * c, 0.9 * c, t.on_accent);
            desk.icon(p, mark, &data::LINE_CHECK, 9.0, t.on_accent);
        }
    }
}

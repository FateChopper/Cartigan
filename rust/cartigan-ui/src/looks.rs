//! The theme store: everything that decides how Cartigan looks, in one place. Some themes change all
//! of it, some only its colors, and some are the player's own. The whole interface wears the theme
//! under the light until the page closes, and A keeps it on.

use crate::app::{App, Button, Panel};
use crate::audio::Sound;
use crate::dress::{Key, color, dressed};
use crate::geometry::Rect;
use crate::home;
use crate::hub;
use crate::outfit::{self, Outfit};
use crate::paint::{Align, Painter};
use crate::rooms::Spot;
use crate::scene::{self, Wallpaper};
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::style::Style;
use crate::theme::{Color, ThemeName};

/// How many themes the player can keep.
pub(crate) const KEPT: usize = 4;

/// The aisles of the store, and what is said about each.
const AISLES: [(&str, &str); 4] = [
    ("Consoles", "Made like a console, also where things are"),
    ("Big changes", "They change letters, shapes, folders and layout too"),
    ("Colors", "Another color and wallpaper, the same Cartigan"),
    ("Yours", "Room for four of your own"),
];

/// What a theme of the store is made of.
#[derive(Debug, Clone, Copy)]
enum Goods {
    /// Theme, color and wallpaper. Folders and round buttons stay as they are.
    Colors(ThemeName, usize, Wallpaper),
    Outfit(Outfit),
}

use Goods::Colors;

/// Name, contents, and a line about it. The first three are the usual ones.
const READY: [(&str, Goods, &str); 23] = [
    ("Light", Colors(ThemeName::Light, 0, Wallpaper::Waves), "Calm water under a bright sky"),
    ("Dark", Colors(ThemeName::Dark, 0, Wallpaper::Waves), "The same water at night"),
    ("AMOLED", Colors(ThemeName::Amoled, 0, Wallpaper::Waves), "True black, so pixels rest"),
    ("Blossom", Colors(ThemeName::Light, 2, Wallpaper::Blossom), "Cherry petals in pink"),
    ("Meadow", Colors(ThemeName::Light, 0, Wallpaper::Hills), "Round hills and trees"),
    ("Lavender", Colors(ThemeName::Light, 3, Wallpaper::Ribbons), "Bands of lilac silk"),
    ("Sketchbook", Colors(ThemeName::Light, 1, Wallpaper::Symbols), "Small things in blue"),
    ("Starlight", Colors(ThemeName::Dark, 6, Wallpaper::Stars), "Over the clouds at night"),
    ("Dusk", Colors(ThemeName::Dark, 11, Wallpaper::Waves), "Water after the sun went down"),
    ("Arcade", Colors(ThemeName::Amoled, 9, Wallpaper::Tiles), "Violet glass on black"),
    ("Channels", Goods::Outfit(Outfit::Channel), "A white wall of channels and two round keys"),
    ("Crossbar", Goods::Outfit(Outfit::Crossbar), "A row of signs, crossed by a list"),
    ("Side Rails", Goods::Outfit(Outfit::Rails), "One row of large squares, red and blue"),
    ("Blades", Goods::Outfit(Outfit::Blades), "Upright blades around a green light"),
    ("Drops", Goods::Outfit(Outfit::Drops), "Round drops on colored waves"),
    ("Town Square", Goods::Outfit(Outfit::Square), "Small tiles and a place to meet"),
    ("Nightdrive", Goods::Outfit(Outfit::Nightdrive), "Neon tubes and a sun that never sets"),
    ("Pixel Quest", Goods::Outfit(Outfit::Pixel), "Everything in large square pixels"),
    ("Notebook", Goods::Outfit(Outfit::Notebook), "Ink, tape and a page from school"),
    ("Terminal", Goods::Outfit(Outfit::Terminal), "Green letters on an old tube screen"),
    ("Comic", Goods::Outfit(Outfit::Pop), "Thick lines, loud colors, printed dots"),
    ("Gallery", Goods::Outfit(Outfit::Gallery), "White walls and black type"),
    ("Papercraft", Goods::Outfit(Outfit::Papercraft), "Everything cut from paper"),
];
/// The first one that is made like a console, and the first other one that changes everything.
const CONSOLES: usize = 10;
const BIG: usize = 16;

#[derive(Debug, Clone, Default)]
pub(crate) struct Looks {
    /// The theme from when the page was opened.
    before: Option<Box<Style>>,
    /// The one that was just taken away, and its place.
    removed: Option<(usize, Style)>,
    aisle: usize,
    /// The colors of the one under the light.
    tried: Option<Key>,
}

pub(crate) fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 10.0, 82.0, 34.0), Spot::Back)];
    if app.prefs.style_before.is_some() {
        all.push((at(192.0, 10.0, 128.0, 34.0), Spot::LookBefore));
    }
    for index in 0..AISLES.len() {
        all.push((at(14.0 + 98.5 * index as f32, 52.0, 94.0, 28.0), Spot::Aisle(index)));
    }
    let (goods, columns, high): (Vec<Spot>, usize, f32) = match app.looks.aisle {
        0 => ((CONSOLES..BIG).map(Spot::Dress).collect(), 3, 122.0),
        1 => ((BIG..READY.len()).map(Spot::Dress).collect(), 4, 122.0),
        2 => ((0..CONSOLES).map(Spot::Dress).collect(), 4, 82.0),
        _ => ((0..KEPT).map(Spot::Kept).collect(), 2, 122.0),
    };
    let wide = 394.0 / columns as f32;
    for (index, spot) in goods.into_iter().enumerate() {
        let (column, row) = ((index % columns) as f32, (index / columns) as f32);
        let place = at(14.0 + column * wide, 106.0 + row * (high + 5.0), wide - 6.0, high);
        all.push((place, spot));
    }
    all
}

impl App {
    fn ready(&self, index: usize) -> Style {
        match READY[index].1 {
            Colors(theme, hue, wallpaper) => self.style().in_colors(theme, hue, wallpaper),
            Goods::Outfit(outfit) => self.style().in_outfit(outfit),
        }
    }

    fn kept_look(&self, index: usize) -> Option<&Style> {
        self.prefs.looks.get(index).and_then(Option::as_ref)
    }

    /// The theme of the store that is on.
    fn worn_ready(&self) -> Option<usize> {
        let own = self.style().colors();
        (0..READY.len()).find(|index| self.ready(*index).colors() == own)
    }

    /// What Settings calls the theme that is on.
    pub(crate) fn theme_title(&self) -> String {
        if let Some(index) = self.worn_ready() {
            return READY[index].0.to_owned();
        }
        let outfit = self.prefs.outfit;
        let base = READY.iter().find(|(_, goods, _)| match goods {
            Colors(theme, ..) => outfit == Outfit::Classic && *theme == self.prefs.theme,
            Goods::Outfit(own) => *own == outfit,
        });
        format!("{}, changed by you", base.map_or("Light", |(name, ..)| name))
    }

    pub(crate) fn open_looks(&mut self, now: f64) {
        // Where a big one is on, it has the light. Otherwise nothing changes until the player moves.
        let worn = self.worn_ready().filter(|index| *index >= CONSOLES);
        let aisle = usize::from(worn.is_some_and(|index| index >= BIG));
        self.looks = Looks { before: Some(Box::new(self.style())), aisle, ..Looks::default() };
        self.open_room(Panel::Looks, worn.map_or(Spot::Aisle(0), Spot::Dress), now);
    }

    /// The theme under the light, as long as the store is open.
    pub(crate) fn tried_on(&self) -> Option<Key> {
        self.looks.tried.filter(|_| self.panel == Panel::Looks)
    }

    /// Notices which theme is under the light. Called once for each frame.
    pub(crate) fn try_on(&mut self) {
        if self.panel != Panel::Looks {
            return;
        }
        let own = |style: Style| {
            // The pictures of another theme aren't in memory.
            let same = style.colors() == self.style().colors();
            (same || !style.has_picture()).then_some(style.colors())
        };
        self.looks.tried = match self.spot {
            Spot::Dress(index) => own(self.ready(index)),
            Spot::Kept(index) => self.kept_look(index).cloned().and_then(own),
            _ => None,
        };
    }

    /// What the upper screen says while the store is open: a name, and a line about it.
    pub(crate) fn store_caption(&self) -> Option<(String, String)> {
        if self.panel != Panel::Looks {
            return None;
        }
        Some(match self.spot {
            Spot::Dress(index) => (READY[index].0.to_owned(), READY[index].2.to_owned()),
            Spot::Kept(index) if self.kept_look(index).is_some() => {
                (format!("Theme {}", index + 1), "One of your own".to_owned())
            }
            Spot::Kept(_) => ("An empty place".to_owned(), "A keeps the theme that is on".into()),
            _ => (self.theme_title(), "The theme that is on".to_owned()),
        })
    }

    pub(crate) fn open_aisle(&mut self, index: usize, now: f64) {
        if self.looks.aisle != index {
            self.looks.aisle = index;
            self.sound(Sound::Slide);
            self.animate(now, 0.3);
        }
    }

    fn put_on(&mut self, style: Style, now: f64) {
        if style == self.style() {
            return self.sound(Sound::Edge);
        }
        self.dress.hub_fonts = None;
        // However many the player tries, one press leads back to where it began.
        if let Some(before) = self.looks.before.clone() {
            self.prefs.style_before = Some(before);
        }
        self.wear_style(style, now);
        self.sound(Sound::Select);
    }

    pub(crate) fn use_look(&mut self, spot: Spot, now: f64) {
        match spot {
            Spot::Aisle(index) => {
                self.spot = spot;
                self.open_aisle(index, now);
            }
            Spot::Dress(index) => self.put_on(self.ready(index), now),
            Spot::Kept(index) => match self.kept_look(index).cloned() {
                Some(style) => self.put_on(style.beside(self.style()), now),
                None => self.keep_look(index, self.style(), now),
            },
            _ => {
                self.undo_look(now);
                // Its key can be gone now.
                self.spot = Spot::Aisle(self.looks.aisle);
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

    /// X takes one of the player's own away, and brings it back. Y is for the theme before, and L1
    /// and R1 walk through the aisles.
    pub(crate) fn look_button(&mut self, button: Button, now: f64) {
        match (button, self.spot) {
            (Button::L1 | Button::R1, _) => {
                let step = if button == Button::R1 { 1 } else { AISLES.len() - 1 };
                self.use_look(Spot::Aisle((self.looks.aisle + step) % AISLES.len()), now);
            }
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
                self.say("That theme is gone. X brings it back.", now);
                self.animate(now, 0.3);
            }
            _ => self.sound(Sound::Edge),
        }
    }
}

/// A small picture of a theme: its wallpaper behind, a folder, and a key below.
fn picture(app: &mut App, p: &mut Painter, rect: Rect, c: f32, key: Key, now: f64) {
    let (name, hue, _, wallpaper, _) = key;
    let t = dressed(key);
    p.wear(&t);
    let round = 9.0 * c;
    let [sky, ground, first, second] = scene::colors(wallpaper, name, color(hue));
    let place = !matches!(wallpaper, Wallpaper::Tiles | Wallpaper::Ribbons | Wallpaper::Symbols);
    p.gradient(rect, round, sky, sky.mix(ground, 0.8));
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
    if wallpaper == Wallpaper::Ribbons {
        p.fill(at(0.0, 0.2, 1.0, 0.16), 3.0 * c, first);
        p.fill(at(0.0, 0.42, 1.0, 0.12), 3.0 * c, second);
    }
    // Far behind, and closer the lower half that everything stands on.
    if place {
        p.fill(at(0.0, 0.5, 1.0, 0.5), round, ground);
    }
    let places = [(0.1, 0.2, 5.0), (0.24, 0.42, 8.0), (0.86, 0.24, 9.0), (0.74, 0.44, 5.0)];
    for (index, (x, y, side)) in places.into_iter().enumerate() {
        let side = if wallpaper == Wallpaper::Stars { side * 0.5 } else { side };
        small(p, x, y, side, if index % 2 == 0 { first } else { second });
    }
    // The folder as it stands on Home.
    let (index, middle) = (app.filter, at(0.5, 0.38, 0.0, 0.0));
    home::preview(app, p, &t, c, index, ((middle.x, middle.y), 0.47 * rect.w), 0.0, now);
    // The light of what is chosen, and the large key.
    let (bar, half) = (at(0.1, 0.74, 0.46, 0.17), c);
    p.fill(bar.inset(-half), bar.h / 2.0 + half, t.cursor);
    p.fill(bar, bar.h / 2.0, t.panel);
    let start = at(0.64, 0.74, 0.26, 0.17);
    p.gradient(start, start.h / 2.0, t.accent.mix(Color::WHITE, 0.24), t.accent);
}

pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    use Align::{Center, Left};
    let (t, c) = (desk.t, desk.c);
    let own = app.style().colors();
    let line = Rect::new(x + 20.0 * c, y + 8.0 * c, 166.0 * c, 24.0 * c);
    p.text_fit(18.0 * c, line, Left, t.ink, "Themes");
    p.text_fit(11.0 * c, line.offset(0.0, 21.0 * c), Left, t.muted, "Move to try, A to keep on");
    let line = Rect::new(x + 20.0 * c, y + 83.0 * c, 380.0 * c, 18.0 * c);
    let hint = match desk.spot {
        Spot::Kept(index) if app.kept_look(index).is_some() => "X takes this one away",
        _ => AISLES[app.looks.aisle].1,
    };
    p.quiet_fit(11.4 * c, line, Left, t.muted, hint);
    for (rect, spot) in spots {
        let near = desk.near(*spot);
        let (key, label) = match *spot {
            Spot::Back => {
                desk.back(p, *rect);
                continue;
            }
            Spot::LookBefore => {
                let ink = desk.key(p, *rect, *spot, false);
                hub::lettered(p, t, c, *rect, (11.6 * c, ink), ("Y", "Theme before"));
                continue;
            }
            Spot::Aisle(index) => {
                let ink = desk.key(p, *rect, *spot, index == app.looks.aisle);
                p.text_fit(12.0 * c, rect.inset(3.0 * c), Center, ink, AISLES[index].0);
                continue;
            }
            Spot::Dress(index) => (Some(app.ready(index).colors()), READY[index].0.to_owned()),
            Spot::Kept(index) => match app.kept_look(index) {
                Some(style) => (Some(style.colors()), format!("Theme {}", index + 1)),
                None => (None, "Keep the one that is on".to_owned()),
            },
            _ => continue,
        };
        let worn = key == Some(own);
        let round = 12.0 * c;
        desk.ring(p, *rect, round, near);
        p.fill(rect.offset(0.0, 1.4 * c), round, t.edge);
        p.fill(*rect, round, t.panel.mix(t.chosen(), near));
        let inside = rect.inset(4.0 * c);
        let view = Rect { h: inside.h - 19.0 * c, ..inside };
        match key {
            Some(key) if key.4 != Outfit::Classic => {
                // In its own shapes and letters.
                p.wear(&dressed(key));
                let before = p.clip(view);
                outfit::sample(p, view, c, &dressed(key));
                p.unclip(before);
                p.wear(t);
            }
            Some(key) => {
                picture(app, p, view, c, key, now);
                p.wear(t);
            }
            None => {
                p.fill(view, 9.0 * c, t.row);
                p.stroke(view, 9.0 * c, 0.9 * c, t.edge);
                desk.icon(p, view, &data::LINE_PLUS, 20.0, t.muted);
            }
        }
        let words = Rect::new(inside.x, view.y + view.h, inside.w, inside.h - view.h);
        p.text_fit(10.8 * c, words.offset(0.0, 1.0 * c), Center, t.ink, &label);
        if worn {
            let mark = Rect::new(view.x + view.w - 17.0 * c, view.y + 3.0 * c, 14.0 * c, 14.0 * c);
            p.fill(mark, 7.0 * c, t.accent);
            p.stroke(mark, 7.0 * c, 0.9 * c, t.on_accent);
            desk.icon(p, mark, &data::LINE_CHECK, 9.0, t.on_accent);
        }
    }
    // The folders stand in front of all this.
    p.foreground();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Screen;
    use crate::prefs::Prefs;
    use crate::rooms;
    use crate::text::Fonts;

    #[test]
    fn every_theme_card_is_visible_and_reachable() {
        for single in [
            None,
            Some((640.0, 480.0)),
            Some((1280.0, 720.0)),
            Some((1920.0, 1080.0)),
            Some((720.0, 1280.0)),
        ] {
            let mut app = App::new(Prefs::default(), Fonts::new(None));
            app.resize(Screen::Lower, 1240.0, 1080.0);
            app.stand_alone(single);
            app.open_looks(0.0);
            for aisle in 0..AISLES.len() {
                app.looks.aisle = aisle;
                let (w, h) = app.size(Screen::Lower);
                let all = rooms::spots(&app);
                let mut seen = vec![Spot::Aisle(aisle)];
                let mut next = 0;
                while next < seen.len() {
                    let from = seen[next];
                    next += 1;
                    for button in [Button::Up, Button::Down, Button::Left, Button::Right] {
                        app.spot = from;
                        app.room_button(button, 0.0);
                        // Moving onto another aisle changes the page.
                        if !seen.contains(&app.spot) {
                            seen.push(app.spot);
                        }
                        app.looks.aisle = aisle;
                    }
                }
                for (rect, spot) in &all {
                    assert!(
                        rect.x >= 0.0
                            && rect.y >= 0.0
                            && rect.x + rect.w <= w + 0.01
                            && rect.y + rect.h <= h + 0.01,
                        "{single:?}, aisle {aisle}: {spot:?} at {rect:?} outside {w} x {h}"
                    );
                    assert!(seen.contains(spot), "{single:?}, aisle {aisle}: {spot:?} unreachable");
                    let (x, y) = rect.center();
                    assert_eq!(rooms::hit(&app, x, y), Some(*spot));
                }
            }
        }
    }
}

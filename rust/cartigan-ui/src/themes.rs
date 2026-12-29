//! The theme store: whole themes to try on and to keep. Whatever is chosen there is on both screens
//! at once, and only stays if the player keeps it.

use crate::app::{App, Panel, Row};
use crate::audio::Sound;
use crate::dress::{self, dressed};
use crate::geometry::Rect;
use crate::hub;
use crate::outfit::{self, Outfit};
use crate::paint::{Align, Painter};
use crate::rooms::Spot;
use crate::scene::{self, Wallpaper};
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::stage;
use crate::theme::{Color, Theme};

/// What is going on in the store.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Fitting {
    /// The theme that is only tried on, or Cartigan's own look.
    trying: Option<Option<&'static Outfit>>,
}

/// How many cards stand side by side at most.
const ACROSS: usize = 3;

/// The themes in the order of their cards. The first one is Cartigan's own look.
fn racks() -> impl Iterator<Item = Option<&'static Outfit>> {
    std::iter::once(None).chain(outfit::all().iter().map(Some))
}

impl App {
    /// The theme that everything is drawn in, or `None` for Cartigan's own look.
    pub(crate) fn outfit(&self) -> Option<&'static Outfit> {
        // However the store is left, only a theme that was kept stays.
        let trying = self.fitting.trying.filter(|_| self.panel == Panel::Themes);
        trying.unwrap_or_else(|| self.worn())
    }

    /// The theme that the player keeps.
    pub(crate) fn worn(&self) -> Option<&'static Outfit> {
        self.prefs.outfit.as_deref().and_then(outfit::find)
    }

    /// A color of a folder or a round button, as the theme has it.
    pub(crate) fn papered(&self, rgb: u32) -> u32 {
        self.outfit().map_or(rgb, |outfit| outfit.dye(rgb))
    }

    pub(crate) fn open_themes(&mut self, now: f64) {
        self.fitting = Fitting::default();
        let own = racks().position(|outfit| outfit == self.worn()).unwrap_or(0);
        self.open_room(Panel::Themes, Spot::Wear(own), now);
    }

    /// Puts on whatever the choice is on, without keeping it.
    pub(crate) fn try_theme(&mut self, now: f64) {
        let Spot::Wear(index) = self.spot else { return };
        let Some(outfit) = racks().nth(index) else { return };
        if self.panel == Panel::Themes && outfit != self.outfit() {
            self.fitting.trying = Some(outfit);
            self.animate(now, 0.7);
        }
    }

    /// A on a card, a tap on it, or the large key.
    pub(crate) fn use_theme(&mut self, spot: Spot, now: f64) {
        if let Spot::Wear(index) = spot
            && racks().nth(index).is_some_and(|outfit| outfit != self.outfit())
        {
            // The first tap tries it on, and the second one keeps it.
            self.try_theme(now);
            return self.sound(Sound::Open);
        }
        let outfit = self.outfit();
        if outfit == self.worn() {
            return self.sound(Sound::Edge);
        }
        self.prefs.outfit = outfit.map(|outfit| outfit.id.clone());
        self.fitting = Fitting::default();
        self.save();
        self.sound(Sound::Favorite);
        self.animate(now, 0.4);
        match outfit {
            Some(outfit) => {
                self.say(format!("{} is on. Your own look waits here", outfit.name), now)
            }
            None => self.say("Your own look is back", now),
        }
    }

    /// The name and the line of what is tried on, for the upper screen.
    pub(crate) fn store_words(&self) -> Option<(String, String)> {
        (self.panel == Panel::Themes).then(|| {
            let (name, line, _) = self.words_of(self.outfit());
            (name.to_owned(), line.to_owned())
        })
    }

    fn words_of(
        &self,
        outfit: Option<&'static Outfit>,
    ) -> (&'static str, &'static str, &'static str) {
        match outfit {
            Some(outfit) => (&outfit.name, &outfit.line, &outfit.about),
            None => (
                "Cartigan",
                "Your own look",
                "The look that Cartigan comes with, in the colors and with the wallpaper that you \
                 chose. No theme ever changes those.",
            ),
        }
    }

    /// Whether a theme brings what this row is about.
    pub(crate) fn is_themed(row: &Row) -> bool {
        matches!(row, Row::Hue | Row::Accent | Row::Wallpaper)
    }

    /// Where a setting comes from while a theme has a say in it.
    pub(crate) fn theme_line(&self) -> Option<String> {
        self.outfit().map(|outfit| format!("From {}", outfit.name))
    }

    fn colors_in(&self, outfit: Option<&'static Outfit>) -> dress::Key {
        let prefs = &self.prefs;
        let name = self.theme_name();
        match outfit {
            Some(outfit) => (name, 0, 0, outfit.scene, Some(outfit)),
            None => (name, prefs.hue, prefs.accent, prefs.wallpaper, None),
        }
    }
}

pub(crate) fn spots(at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 10.0, 82.0, 34.0), Spot::Back)];
    let count = racks().count();
    let across = count.clamp(2, ACROSS);
    let (wide, high) = (396.0 / across as f32, 216.0 / count.div_ceil(across) as f32);
    for index in 0..count {
        let (column, row) = ((index % across) as f32, (index / across) as f32);
        let place = at(12.0 + wide * column, 54.0 + high * row, wide - 8.0, high - 8.0);
        all.push((place, Spot::Wear(index)));
    }
    all.push((at(253.0, 308.0, 151.0, 40.0), Spot::Keep));
    all
}

/// Draws something as it is in a theme, whatever the rest of the page wears.
fn worn_as(
    app: &mut App,
    p: &mut Painter,
    outfit: Option<&'static Outfit>,
    draw: impl FnOnce(&mut App, &mut Painter, &Theme),
) {
    let before = (app.fitting, p.kit, p.fonts.set);
    app.fitting.trying = Some(outfit);
    let set = outfit.map_or(0, |outfit| outfit.number);
    (p.kit, p.fonts.set, app.fonts.set) = (outfit, set, set);
    let theme = dressed(app.colors_in(outfit));
    draw(app, p, &theme);
    (app.fitting, p.kit, p.fonts.set) = before;
    app.fonts.set = before.2;
}

/// The place behind everything, only hinted at.
fn backdrop(p: &mut Painter, rect: Rect, k: f32, key: dress::Key) {
    let (name, hue, _, wallpaper, _) = key;
    let round = 8.0 * k;
    let [sky, ground, first, second] = scene::colors(wallpaper, name, dress::color(hue));
    let at = |x: f32, y: f32, w: f32, h: f32| {
        Rect::new(rect.x + x * rect.w, rect.y + y * rect.h, w * rect.w, h * rect.h)
    };
    if wallpaper != Wallpaper::Paper {
        p.gradient(rect, round, sky, sky.mix(ground, 0.8));
        let places = [(0.10, 0.36, 12.0), (0.20, 0.56, 7.0), (0.86, 0.34, 17.0), (0.93, 0.56, 9.0)];
        for (index, (x, y, side)) in places.into_iter().enumerate() {
            let side = side * k;
            let (x, y) = (rect.x + x * rect.w - side / 2.0, rect.y + y * rect.h - side / 2.0);
            let color = if index % 2 == 0 { first } else { second };
            p.fill(Rect::new(x, y, side, side), side / 2.0, color.alpha(0.8));
        }
        return p.gradient(at(0.0, 0.62, 1.0, 0.38), round, ground.alpha(0.5), ground);
    }
    // Sheets with a round edge, one in front of the other, and a sun or a moon of paper.
    p.fill(rect, round, sky);
    let before = p.clip(rect.inset(0.5 * k));
    p.as_is(|p| {
        let disc = |p: &mut Painter, (x, y): (f32, f32), half: f32, color: Color| {
            let half = half * rect.w;
            let (x, y) = (rect.x + x * rect.w, rect.y + y * rect.h);
            let place = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
            let dark = p.shade(0.3);
            p.soft(place.offset(0.6 * k, 1.4 * k), half, 2.4 * k, dark);
            p.fill(place, half, color);
        };
        disc(p, (0.82, 0.36), 0.105, first);
        disc(p, (0.82, 0.36), 0.078, first.mix(Color::WHITE, 0.2));
        disc(p, (0.90, 0.98), 0.30, second.mix(sky, 0.4));
        disc(p, (0.12, 0.90), 0.28, second);
    });
    let table = Rect { y: rect.y + 0.625 * rect.h, h: 0.375 * rect.h, ..rect };
    let dark = p.shade(0.34);
    p.soft(table.offset(0.0, -0.8 * k), round, 2.4 * k, dark);
    p.unclip(before);
    p.fill(table, round, ground);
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
    let (worn, shown) = (app.worn(), app.outfit());
    let line = Rect::new(x + 20.0 * c, y + 8.0 * c, 290.0 * c, 24.0 * c);
    p.text_fit(18.0 * c, line, Left, t.ink, "Theme store");
    let hint = if worn == shown { "Choose one to try it on" } else { "B puts yours back" };
    p.text_fit(11.0 * c, line.offset(0.0, 21.0 * c), Left, t.muted, hint);
    let cards: Vec<_> = spots
        .iter()
        .filter_map(|(rect, spot)| match spot {
            Spot::Wear(index) => Some((*rect, *spot, racks().nth(*index)?)),
            _ => None,
        })
        .map(|(rect, spot, outfit)| {
            let inside = rect.inset(6.0 * c);
            let view = Rect { h: inside.h - 38.0 * c, ..inside };
            // Units of the small page in it.
            let k = (view.w / 180.0).min(view.h / 158.0);
            (rect, spot, outfit, view, k)
        })
        .collect();
    for (rect, spot, outfit, view, k) in &cards {
        let round = 15.0 * c;
        desk.ring(p, *rect, round, desk.near(*spot));
        hub::card(p, t, c, *rect, 1.0);
        let key = app.colors_in(*outfit);
        worn_as(app, p, *outfit, |_, p, _| backdrop(p, *view, *k, key));
    }
    // A folder of the player in each of them.
    for (_, spot, outfit, view, k) in &cards {
        let index = app.filter;
        let (near, wide) = (desk.near(*spot), 82.0 * k);
        let at = (view.center().0, view.y + 0.44 * view.h);
        if index < app.filters.len() {
            worn_as(app, p, *outfit, |app, p, _| {
                let foot =
                    Rect::new(at.0 - 0.42 * wide, at.1 + 0.27 * wide, 0.84 * wide, 0.1 * wide);
                p.soft(foot, foot.h / 2.0, 6.0 * k, Color::BLACK.alpha(0.22));
                stage::small_folder(app, p, index, at, wide, near, 1.0, now);
            });
        }
    }
    p.foreground();
    for (_, _, outfit, view, k) in &cards {
        let (outfit, view, k) = (*outfit, *view, *k);
        worn_as(app, p, outfit, |app, p, t| front(app, p, t, view, k));
        let (name, words, _) = app.words_of(outfit);
        let title =
            Rect::new(view.x + 4.0 * c, view.y + view.h + 3.0 * c, view.w - 8.0 * c, 20.0 * c);
        worn_as(app, p, outfit, |_, p, _| {
            p.text_fit(15.0 * c, title, Center, t.ink, name);
        });
        let line = Rect::new(title.x, title.y + 18.0 * c, title.w, 14.0 * c);
        p.quiet_fit(10.4 * c, line, Center, t.muted, words);
        if outfit == worn {
            // On the corner of its card, in front of everything.
            let (right, top) = (view.x + view.w, view.y);
            let mark = Rect::new(right - 9.0 * c, top - 10.0 * c, 20.0 * c, 20.0 * c);
            hub::glass(p, 0.7 * c, mark, mark.h / 2.0, t.accent, 0.0);
            desk.icon(p, mark, &data::LINE_CHECK, 12.0, t.on_accent);
        }
    }
    let about = app.words_of(shown).2;
    let area = Rect::new(x + 20.0 * c, y + 273.0 * c, 224.0 * c, 15.0 * c);
    let px = 10.8 * c;
    for (row, text) in p.fonts.wrap(px.round(), about, area.w, 5).iter().enumerate() {
        let line = area.offset(0.0, 15.0 * c * row as f32);
        p.quiet_fit(px, line, Left, t.ink, text);
    }
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Keep => {
                let fresh = worn != shown;
                let ink = desk.key(p, *rect, *spot, fresh);
                if fresh {
                    let key = (15.0 * c, ink);
                    let (disc, letter) = (t.on_accent, t.accent);
                    keep_words(p, c, *rect, key, (disc, letter));
                } else {
                    let long = p.fonts.width((13.0 * c).round(), "On now");
                    let left = rect.center().0 - (long + 20.0 * c) / 2.0;
                    let mark = Rect::new(left, rect.y, 14.0 * c, rect.h);
                    desk.icon(p, mark, &data::LINE_CHECK, 13.0, t.muted);
                    let word = Rect::new(left + 20.0 * c, rect.y, long + 2.0 * c, rect.h);
                    p.text_fit(13.0 * c, word, Left, t.muted, "On now");
                }
            }
            _ => {}
        }
    }
}

/// The words on the large key.
fn keep_words(p: &mut Painter, c: f32, rect: Rect, (px, ink): (f32, Color), disc: (Color, Color)) {
    const WORDS: &str = "Keep it";
    let (side, long) = (19.0 * c, p.fonts.width(px.round(), WORDS));
    let left = rect.center().0 - (side + 7.0 * c + long) / 2.0;
    hub::letter(p, Rect::new(left, rect.center().1 - side / 2.0, side, side), disc, "A");
    let word = Rect::new(left + side + 7.0 * c, rect.y, long + 2.0 * c, rect.h);
    p.text_fit(px, word, Align::Left, ink, WORDS);
}

/// What stands on the small page in front of the folder: the time, a name, round buttons and a key.
fn front(app: &App, p: &mut Painter, t: &Theme, view: Rect, k: f32) {
    use crate::app::Dock;
    let clock = &app.status.clock;
    let px = 9.0 * k;
    let long = p.fonts.width(px.round(), clock) + 14.0 * k;
    let plate = Rect::new(view.x + view.w - long - 6.0 * k, view.y + 6.0 * k, long, 17.0 * k);
    hub::glass(p, 0.7 * k, plate, plate.h / 2.0, hub::quiet_glass(t), 0.0);
    p.text_fit(px, plate, Align::Center, t.ink, clock);
    let bell = Rect::new(view.x + 6.0 * k, view.y + 6.0 * k, 17.0 * k, 17.0 * k);
    hub::glass(p, 0.7 * k, bell, bell.h / 2.0, hub::quiet_glass(t), 0.0);
    p.icon(&data::LINE_BELL, bell.inset(3.6 * k), t.ink);
    if app.filter < app.filters.len() {
        let name =
            Rect::new(view.x + 10.0 * k, view.y + 0.665 * view.h, view.w - 20.0 * k, 15.0 * k);
        p.text_fit(11.0 * k, name, Align::Center, t.ink, &app.filter_label(app.filter));
    }
    let low = view.y + view.h - 27.0 * k;
    for (index, room) in [Dock::Profile, Dock::Music, Dock::Settings].into_iter().enumerate() {
        let disc = Rect::new(view.x + (8.0 + 25.0 * index as f32) * k, low, 20.0 * k, 20.0 * k);
        let look = (Color::hex(room.color()), room.icon(), 11.5);
        hub::bubble(p, k, disc, look, 0.0);
    }
    let key = Rect::new(view.x + view.w - 80.0 * k, low - k, 54.0 * k, 22.0 * k);
    hub::glass(p, 0.8 * k, key, key.h / 2.0, t.accent, 0.0);
    p.text_fit(10.4 * k, key, Align::Center, t.on_accent, "Open");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Button, Screen};
    use crate::prefs::Prefs;
    use crate::text::Fonts;
    use crate::theme::ThemeName;

    fn store() -> App {
        let prefs = Prefs { hue: 3, accent: 2, wallpaper: Wallpaper::Hills, ..Prefs::default() };
        let mut app = App::new(prefs, Fonts::new(None));
        app.resize(Screen::Upper, 1920.0, 1080.0);
        app.resize(Screen::Lower, 1240.0, 1080.0);
        app.open_themes(1.0);
        app
    }

    #[test]
    fn a_theme_is_tried_on_at_once_and_only_stays_if_it_is_kept() {
        let mut app = store();
        let own = app.prefs.clone();
        let usual = app.theme();
        assert_eq!((app.outfit(), app.spot), (None, Spot::Wear(0)));
        app.button(Button::Right, 2.0);
        assert_eq!(app.outfit(), outfit::all().first());
        assert_eq!(app.prefs, own, "nothing is saved yet");
        app.button(Button::B, 3.0);
        assert_eq!((app.panel, app.outfit()), (Panel::Closed, None));
        assert_eq!(app.theme().panel, usual.panel);
        // Whatever else leads away does the same.
        app.open_themes(4.0);
        app.button(Button::Right, 5.0);
        app.home(6.0);
        assert_eq!(app.outfit(), None);
        assert_eq!(app.prefs, own);
    }

    #[test]
    fn taking_a_theme_off_brings_back_every_choice() {
        let mut app = store();
        let own = app.prefs.clone();
        app.button(Button::Right, 2.0);
        app.button(Button::A, 3.0);
        app.button(Button::B, 4.0);
        let theme = outfit::all().first();
        assert_eq!(app.outfit(), theme);
        let kept = Prefs { outfit: app.prefs.outfit.clone(), ..own.clone() };
        assert_eq!(app.prefs, kept, "only the theme was saved");
        // It is still on after a restart.
        let text = serde_json::to_string(&app.prefs).unwrap();
        let again = App::new(Prefs::parse(&text).unwrap(), Fonts::new(None));
        assert_eq!(again.outfit(), theme);
        // The first card is the way back.
        app.open_themes(5.0);
        assert_eq!(app.spot, Spot::Wear(1));
        app.button(Button::Left, 6.0);
        app.button(Button::A, 7.0);
        app.button(Button::B, 8.0);
        assert_eq!((app.outfit(), &app.prefs), (None, &own));
    }

    #[test]
    fn a_theme_that_is_gone_leaves_the_usual_look() {
        let text = r#"{"lookVersion": 9, "outfit": "from-another-version"}"#;
        let app = App::new(Prefs::parse(text).unwrap(), Fonts::new(None));
        assert_eq!(app.outfit(), None);
        // One that can't even be read is no reason to lose everything else.
        let text = r#"{"lookVersion": 9, "outfit": 7, "hue": 3}"#;
        let prefs = Prefs::parse(text).unwrap();
        assert_eq!((prefs.outfit, prefs.hue), (None, 3));
    }

    #[test]
    fn two_taps_put_a_theme_on() {
        let mut app = store();
        let all = crate::rooms::spots(&app);
        let (rect, _) = all.into_iter().find(|(_, spot)| *spot == Spot::Wear(1)).unwrap();
        let tap = |app: &mut App, now: f64| {
            let (x, y) = rect.center();
            app.touch(Screen::Lower, crate::Touch::Down, x, y, now);
            app.touch(Screen::Lower, crate::Touch::Up, x, y, now + 0.05);
            app.tick(now + 0.5);
        };
        tap(&mut app, 2.0);
        assert_eq!((app.outfit(), app.worn()), (outfit::all().first(), None));
        tap(&mut app, 3.0);
        assert_eq!(app.worn(), outfit::all().first());
    }

    #[test]
    fn a_look_or_a_picture_of_the_player_takes_the_theme_off() {
        let worn = Prefs { outfit: Some(outfit::all()[0].id.clone()), ..Prefs::default() };
        let mut app = App::new(worn, Fonts::new(None));
        let style = app.style();
        app.wear_style(style, 1.0);
        assert_eq!(app.prefs.outfit, None);
    }

    #[test]
    fn every_card_fits_on_the_page_and_every_theme_has_one() {
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(x, y, w, h);
        let all = spots(at);
        let cards = all.iter().filter(|(_, spot)| matches!(spot, Spot::Wear(_)));
        assert_eq!(cards.count(), outfit::all().len() + 1);
        for (index, (rect, spot)) in all.iter().enumerate() {
            assert!(rect.x >= 0.0 && rect.x + rect.w <= 418.0, "{spot:?}");
            assert!(rect.y >= 0.0 && rect.y + rect.h <= 364.0, "{spot:?}");
            for (other, _) in &all[index + 1..] {
                let both = rect.intersect(other);
                assert!(both.w <= 0.0 || both.h <= 0.0, "{spot:?}");
            }
        }
    }

    #[test]
    fn both_screens_draw_in_every_theme_and_hour() {
        let mut p = [Screen::Upper, Screen::Lower].map(|_| Painter::new(Fonts::new(None)));
        for outfit in racks() {
            for name in ThemeName::ALL {
                let mut app = store();
                app.prefs.theme = name;
                app.prefs.outfit = outfit.map(|outfit| outfit.id.clone());
                for (step, screen) in [Screen::Upper, Screen::Lower].into_iter().enumerate() {
                    app.draw(screen, &mut p[step], 5.0);
                    let paper = p[step].sprites.iter().any(|sprite| {
                        let kind = sprite.shape[3];
                        kind == crate::paint::KIND_SHEET || kind == crate::paint::KIND_SEAL
                    });
                    // The store has a card of every theme, so there is always some of it below.
                    assert!(paper || outfit.is_none() && screen == Screen::Upper, "{name:?}");
                    assert_eq!(p[step].kit, outfit);
                }
            }
        }
    }
}

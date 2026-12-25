//! A page for the widgets of other apps. Android draws them over the lower screen, see
//! `Widgets.java`. Cartigan only knows their names and leaves room for them.

use crate::app::{App, Effect, Menu, Panel, Row, Screen};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::paint::{Align, Painter};
use crate::rooms::{self, Spot};
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::theme::Color;

/// Where they stand, in units of the page.
const PLACE: (f32, f32, f32, f32) = (11.0, 52.0, 396.0, 304.0);
/// As many as Android keeps up to date without a thought.
const MOST: usize = 12;

/// A widget that an app offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// What Android calls it.
    pub key: String,
    pub label: String,
    pub app: String,
    pub package: String,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Widgets {
    pub offers: Vec<Offer>,
    /// The names of those on the page.
    pub names: Vec<String>,
    /// Where Android was told to show them, as parts of the screen.
    told: Option<[f32; 4]>,
}

/// Every place on the page that can be pressed.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![
        (at(326.0, 10.0, 82.0, 34.0), Spot::Back),
        (at(238.0, 10.0, 82.0, 34.0), Spot::WidgetAdd),
    ];
    if !app.widgets.names.is_empty() {
        all.push((at(150.0, 10.0, 82.0, 34.0), Spot::WidgetEdit));
    }
    all
}

impl App {
    /// The widgets on the page, by name.
    pub fn set_widgets(&mut self, names: Vec<String>, now: f64) {
        if self.widgets.names != names {
            self.widgets.names = names;
            self.animate(now, 0.05);
        }
    }

    /// What the apps offer.
    pub fn set_widget_offers(&mut self, offers: Vec<Offer>, now: f64) {
        self.widgets.offers = offers;
        self.animate(now, 0.05);
    }

    /// Tells Android where the widgets go, or that something else needs the place.
    pub(crate) fn sync_widgets(&mut self) {
        // Android builds them again for every place, so they wait until their page has arrived.
        let free = self.panel == Panel::Widgets
            && !self.strip_open()
            && !self.absent()
            && self.has_arrived();
        let place = free.then(|| {
            let (c, x, y) = rooms::origin(self);
            let (w, h) = self.size(Screen::Lower);
            let (left, top, wide, high) = PLACE;
            [(x + left * c) / w, (y + top * c) / h, wide * c / w, high * c / h]
        });
        let place = place.map(|place| self.in_window(place));
        if place != self.widgets.told {
            self.widgets.told = place;
            self.effects.push(Effect::Widgets(place));
        }
    }

    /// They went with the old window.
    pub fn forget_widgets(&mut self) {
        self.widgets.told = None;
    }

    pub(crate) fn open_widgets(&mut self, now: f64) {
        let spot = if self.widgets.names.is_empty() { Spot::WidgetAdd } else { Spot::Back };
        self.open_room(Panel::Widgets, spot, now);
    }

    pub(crate) fn use_widget_key(&mut self, spot: Spot, now: f64) {
        if spot == Spot::WidgetEdit {
            return self.open_menu(Menu::WidgetEdit, now);
        }
        if self.widgets.names.len() >= MOST {
            return self.say("That's as many widgets as fit. Remove one first.", now);
        }
        self.effects.push(Effect::WidgetOffers);
        self.open_menu(Menu::WidgetAdd, now);
    }

    pub(crate) fn widget_rows(&self, menu: Menu) -> Vec<Row> {
        if menu == Menu::WidgetEdit {
            return (0..self.widgets.names.len()).map(Row::WidgetRemove).collect();
        }
        if self.widgets.offers.is_empty() {
            return vec![Row::Fact("Looking for widgets", String::new())];
        }
        (0..self.widgets.offers.len()).map(Row::WidgetAdd).collect()
    }

    pub(crate) fn widget_text(&self, row: &Row) -> (String, String) {
        match row {
            Row::WidgetAdd(index) => self
                .widgets
                .offers
                .get(*index)
                .map_or_else(Default::default, |offer| (offer.label.clone(), offer.app.clone())),
            Row::WidgetRemove(index) => {
                (self.widgets.names.get(*index).cloned().unwrap_or_default(), "Remove".into())
            }
            _ => Default::default(),
        }
    }

    pub(crate) fn use_widget(&mut self, row: &Row, now: f64) {
        match row {
            Row::WidgetAdd(index) => {
                let Some(offer) = self.widgets.offers.get(*index) else { return };
                self.effects.push(Effect::AddWidget(offer.key.clone()));
            }
            Row::WidgetRemove(index) => {
                if *index >= self.widgets.names.len() {
                    return;
                }
                self.widgets.names.remove(*index);
                self.effects.push(Effect::RemoveWidget(*index));
            }
            _ => return,
        }
        self.open_widgets(now);
        self.sound(Sound::Select);
    }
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
    let title = Rect::new(x + 20.0 * c, y + 10.0 * c, 126.0 * c, 34.0 * c);
    p.text_fit(19.0 * c, title, Left, t.ink, "Widgets");
    for (rect, spot) in spots {
        let (label, icon) = match spot {
            Spot::Back => {
                desk.back(p, *rect);
                continue;
            }
            Spot::WidgetAdd => ("Add", &data::LINE_PLUS),
            _ => ("Edit", &data::LINE_EDIT),
        };
        let ink = desk.key(p, *rect, *spot, false);
        let mark = Rect::new(rect.x + 12.0 * c, rect.center().1 - 8.0 * c, 16.0 * c, 16.0 * c);
        p.icon(icon, mark, ink);
        let line = Rect::new(mark.x + 21.0 * c, rect.y, rect.w - 42.0 * c, rect.h);
        p.text_fit(12.4 * c, line, Left, ink, label);
    }
    let (left, top, wide, high) = PLACE;
    let place = Rect::new(x + left * c, y + top * c, wide * c, high * c);
    // Most widgets are made for a wallpaper, with white letters.
    let ground =
        if app.widgets.names.is_empty() { t.panel.mix(t.back, 0.5) } else { Color::hex(0x24505a) };
    p.fill(place, 16.0 * c, ground);
    p.stroke(place, 16.0 * c, c, t.edge);
    if app.widgets.names.is_empty() {
        let side = 44.0 * c;
        let (middle, high) = place.center();
        let mark = Rect::new(middle - side / 2.0, high - 62.0 * c, side, side);
        p.icon(&data::LINE_ALL, mark, t.muted);
        let line = Rect::new(place.x, high - 4.0 * c, place.w, 24.0 * c);
        p.text_fit(15.0 * c, line, Center, t.ink, "A clock, the weather, your next track");
        let line = line.offset(0.0, 23.0 * c);
        p.quiet_fit(12.0 * c, line, Center, t.muted, "Add shows what your apps offer.");
    }
}

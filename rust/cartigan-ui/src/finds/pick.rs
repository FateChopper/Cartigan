//! Split from `finds.rs` so this part can be read on its own.

use super::*;

/// Every place on both pages that can be pressed.
pub(crate) fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let mut all = vec![(at(326.0, 12.0, 82.0, 34.0), Spot::Back)];
    if app.panel == Panel::Finds {
        let rows = [Spot::Stills, Spot::Clips, Spot::Medals, Spot::IgdbKey, Spot::GridKey];
        for (row, spot) in rows.into_iter().enumerate() {
            all.push((at(11.0, 141.0 + 27.5 * row as f32, 396.0, 25.5), spot));
        }
        all.push((at(11.0, 314.0, 396.0, 40.0), Spot::Scrape));
        return all;
    }
    for place in 0..app.scraper.picker.offers.len() {
        let (column, row) = ((place % 4) as f32, (place / 4) as f32);
        all.push((at(13.0 + 99.0 * column, 60.0 + 122.0 * row, 95.0, 116.0), Spot::Offer(place)));
    }
    let game = &app.scraper.picker.game;
    if app.finds.get(game).is_some_and(|find| find.cover.is_some()) {
        all.push((at(11.0, 312.0, 396.0, 40.0), Spot::OwnCover));
    }
    all
}

impl App {
    pub(crate) fn ask_key(&mut self, naming: Naming, now: f64) {
        if self.scraper.running {
            return self.say("Stop the search first.", now);
        }
        self.ask_name(naming, String::new(), now);
    }
}

pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    use Align::{Center, Left, Right};
    let (t, c) = (desk.t, desk.c);
    let at =
        |left: f32, top: f32, w: f32, h: f32| Rect::new(x + left * c, y + top * c, w * c, h * c);
    if app.panel == Panel::Picker {
        return picker(app, p, desk, (x, y), spots);
    }
    p.text(16.0 * c, x + 14.0 * c, y + 35.0 * c, Left, t.ink, "Game art and info");
    let running = app.scraper.running;
    let numbers = if running || app.scraper.done {
        [
            (app.scraper.covers.to_string(), format!("of {} covers found", app.scraper.total)),
            (app.scraper.facts.len().to_string(), "games with new facts".to_owned()),
        ]
    } else {
        [
            match (app.bare(), app.dull()) {
                (0, dull) if dull > 0 => (dull.to_string(), "covers may get sharper".to_owned()),
                (bare, _) => (bare.to_string(), "games without a cover".to_owned()),
            },
            (app.plain().to_string(), "games with more to find".to_owned()),
        ]
    };
    for (index, (number, label)) in numbers.iter().enumerate() {
        let card = at(11.0 + 202.0 * index as f32, 53.0, 194.0, 56.0);
        hub::card(p, t, c, card, 1.0);
        let (middle, _) = card.center();
        p.text(26.0 * c, middle, card.y + 29.0 * c, Center, t.ink, number);
        let line = Rect::new(card.x + 8.0 * c, card.y + 34.0 * c, card.w - 16.0 * c, 18.0 * c);
        p.quiet_fit(11.4 * c, line, Center, t.muted, label);
    }
    let row = at(11.0, 114.0, 396.0, 25.5);
    // The sources lie on one sheet, like the rows of the settings.
    let listed = |spot: &Spot| {
        matches!(spot, Spot::Stills | Spot::Clips | Spot::Medals | Spot::IgdbKey | Spot::GridKey)
    };
    let own: Vec<Rect> =
        spots.iter().filter(|(_, spot)| listed(spot)).map(|(rect, _)| *rect).collect();
    let end = own.iter().map(|rect| rect.y + rect.h).fold(row.y + row.h, f32::max);
    let sheet = Rect { h: end - row.y, ..row };
    hub::card(p, t, c, sheet, 1.0);
    for rect in own {
        let line = Rect::new(rect.x + 37.0 * c, rect.y - 2.0 * c, rect.w - 49.0 * c, 0.8 * c);
        p.fill(line, 0.0, t.edge.alpha(0.5));
    }
    let mark = |p: &mut Painter, rect: Rect, color: u32, icon: &Skin| {
        let side = 20.0 * c;
        let tile = Rect::new(rect.x + 9.0 * c, rect.center().1 - side / 2.0, side, side);
        guide::chip(p, tile, color, icon);
        Rect::new(rect.x + 37.0 * c, rect.y, rect.w - 49.0 * c, rect.h)
    };
    let inside = mark(p, row, GREEN, &data::LINE_GLOBE);
    p.text_fit(13.0 * c, inside, Left, t.ink, "libretro, LaunchBox and more");
    p.quiet_fit(11.4 * c, inside, Right, t.muted, "On, no account needed");
    let text = match (app.scraper.problem, running) {
        (Some(problem), _) => problem.to_owned(),
        (None, true) if app.search_wake(now).is_some() => {
            "A server asked for a short break. The search goes on by itself.".into()
        }
        // Everything else can be through by then, and nothing would move.
        (None, true) if app.scraper.flying.values().all(|task| *task == Task::Book) => {
            "Reading LaunchBox's list of all games, 110 MB. You can leave this page.".into()
        }
        (None, true) => {
            "You can leave this page. The search goes on and waits during games.".into()
        }
        (None, false) if app.scraper.done => app.outcome(),
        (None, false) => "Servers see systems and pictures. Steam, Wikipedia, ArcadeDB and \
             SteamGridDB also see titles. Lists take up to 110 MB."
            .into(),
    };
    let lines = p.fonts.wrap(11.4 * c, &text, 380.0 * c, 2);
    for (index, line) in lines.iter().enumerate() {
        p.quiet(
            11.4 * c,
            x + 209.0 * c,
            y + (289.0 + 12.5 * index as f32) * c,
            Center,
            t.muted,
            line,
        );
    }
    if running || app.scraper.done {
        let bar = at(11.0, 305.5, 396.0, 5.0);
        p.fill(bar, 3.0 * c, t.edge);
        let share = app.scraper.bar.at(now).clamp(0.0, 1.0);
        p.fill(Rect { w: (bar.w * share).max(bar.h), ..bar }, 3.0 * c, t.accent);
    }
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::Stills | Spot::Clips | Spot::Medals | Spot::IgdbKey | Spot::GridKey => {
                let near = desk.near(*spot);
                hub::lit(p, t, c, *rect, 12.0 * c, near);
                let (ink, soft) = (t.ink, t.quiet(near));
                let (color, icon) = match *spot {
                    Spot::Stills => (PINK, &data::LINE_IMAGE),
                    Spot::Clips => (PURPLE, &data::LINE_MEDIA),
                    Spot::Medals => (GREEN, &data::LINE_TROPHY),
                    Spot::IgdbKey => (BLUE, &data::LINE_GAMEPAD),
                    _ => (ORANGE, &data::LINE_STAR),
                };
                let inside = mark(p, *rect, color, icon);
                let room = match *spot {
                    Spot::Stills => Some(("Pictures besides covers", app.prefs.stills)),
                    Spot::Clips => Some(("Videos", app.prefs.clips)),
                    _ => None,
                };
                if let Some((name, size)) = room {
                    p.text_fit(13.0 * c, inside, Left, ink, name);
                    p.text_fit(11.4 * c, inside, Right, soft, &App::room_text(size));
                    continue;
                }
                let (name, on, off) = match *spot {
                    Spot::Medals => ("RetroAchievements", app.signed_in(), "Sign in"),
                    Spot::IgdbKey => ("IGDB", app.igdb_ready(), "Add your free key"),
                    _ => ("SteamGridDB", app.grid_key.is_some(), "Add your free key"),
                };
                p.text_fit(13.0 * c, inside, Left, ink, name);
                let own = if *spot == Spot::Medals { "account" } else { "key" };
                let value = if on { format!("On, with your {own}") } else { off.to_owned() };
                let value = &value;
                p.text_fit(11.4 * c, inside, Right, soft, value);
            }
            Spot::Scrape => {
                let ink = desk.key(p, *rect, *spot, !running);
                let icon = if running { &data::LINE_STOP } else { &data::LINE_IMAGE };
                let label = if running { "Stop" } else { "Find covers and info" };
                let wide = p.fonts.width((15.0 * c).round(), label) + 28.0 * c;
                let left = rect.x + (rect.w - wide) / 2.0;
                desk.icon(p, Rect { x: left, w: 20.0 * c, ..*rect }, icon, 20.0, ink);
                let line = Rect::new(left + 28.0 * c, rect.y, wide, rect.h);
                p.text_fit(15.0 * c, line, Left, ink, label);
            }
            _ => {}
        }
    }
}

pub(super) fn picker(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
) {
    use Align::{Center, Left};
    let (t, c) = (desk.t, desk.c);
    p.text(16.0 * c, x + 14.0 * c, y + 35.0 * c, Left, t.ink, "Choose a cover");
    let offers = app.scraper.picker.offers.clone();
    let waits = app.picker_waits();
    if offers.is_empty() {
        let text = match (app.scraper.problem, waits, app.grid_key.is_some()) {
            (Some(problem), ..) => problem,
            (None, true, _) => "Looking for covers",
            (None, false, true) => "Nobody has a cover under this title.",
            (None, false, false) => {
                "Nothing under this title in the free lists. SteamGridDB may have one. Add your key \
                 in Settings, Games, Game art and info."
            }
        };
        for (index, line) in p.fonts.wrap(13.0 * c, text, 330.0 * c, 4).iter().enumerate() {
            let y = y + (170.0 + 18.0 * index as f32) * c;
            p.quiet(13.0 * c, x + 209.0 * c, y, Center, t.muted, line);
        }
    }
    if (1..=4).contains(&offers.len()) {
        let text = match (waits, app.grid_key.is_some()) {
            (true, _) => "Still looking",
            _ if app.scraper.problem.is_some() => app.scraper.problem.unwrap_or_default(),
            (false, true) => "That is all there is under this title.",
            (false, false) => {
                "SteamGridDB has more. Add your free key in Settings, Games, Game art and info."
            }
        };
        for (index, line) in p.fonts.wrap(12.0 * c, text, 330.0 * c, 3).iter().enumerate() {
            let y = y + (232.0 + 17.0 * index as f32) * c;
            p.quiet(12.0 * c, x + 209.0 * c, y, Center, t.muted, line);
        }
    }
    for (rect, spot) in spots {
        match *spot {
            Spot::Back => desk.back(p, *rect),
            Spot::OwnCover => {
                let ink = desk.key(p, *rect, *spot, false);
                p.text_fit(12.6 * c, *rect, Center, ink, "Back to my own files");
            }
            Spot::Offer(place) => {
                let Some(offer) = offers.get(place) else { continue };
                let (round, near) = (11.0 * c, desk.near(*spot));
                desk.ring(p, *rect, round, near);
                p.fill(*rect, round, t.panel.mix(t.chosen(), near));
                let art =
                    Rect::new(rect.x + 15.0 * c, rect.y + 6.0 * c, rect.w - 30.0 * c, 88.0 * c);
                let busy = app.scraper.picker.taking == Some(place);
                let key = format!("try:{}:{}", app.scraper.samples, offer.number);
                let uri = app.sample_uri(offer.number);
                let image = app.art.get(&key, || (Source::Uri(uri), None, ART_CELL));
                let art = image.as_ref().map_or(art, |image| standing(art, image));
                p.art(&key, image.as_ref(), art, 7.0 * c, if busy { 0.4 } else { 1.0 });
                let ink = t.quiet(near);
                let line =
                    Rect::new(rect.x + 3.0 * c, rect.y + 96.0 * c, rect.w - 6.0 * c, 17.0 * c);
                p.text_fit(9.8 * c, line, Center, ink, if busy { "Loading" } else { offer.from });
            }
            _ => {}
        }
    }
}

/// A place for the whole picture. Boxes are tall, square or wide, and all stand on the same line.
pub(super) fn standing(place: Rect, image: &Image) -> Rect {
    let (w, h) = (image.width as f32, image.height as f32);
    let fit = (place.w / w).min(place.h / h);
    // A sliver around the edge comes from rounding the small picture, and isn't worth a gap.
    let (w, h) = ((w * fit).max(1.0), (h * fit).max(1.0));
    let (w, h) = if w > place.w * 0.94 && h > place.h * 0.94 { (place.w, place.h) } else { (w, h) };
    Rect::new(place.x + (place.w - w) / 2.0, place.y + place.h - h, w, h)
}

impl App {
    /// Whether the upper screen shows the covers that came in.
    pub(crate) fn shows_finds(&self) -> bool {
        let done = self.scraper.done && !self.scraper.latest.is_empty();
        let explained = matches!(
            self.spot,
            Spot::Stills | Spot::Clips | Spot::Medals | Spot::IgdbKey | Spot::GridKey
        );
        self.panel == Panel::Finds && !explained && (self.scraper.running || done)
    }
}

/// The upper screen during a search: the covers that came in, newest on the right.
pub(crate) fn upper(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let w = p.stage.w;
    let u = if app.is_card() && !app.is_stacked() { crate::guide::word_unit(p, u) } else { u };
    let (_, top) = stage::corner(p, u);
    let still = app.prefs.reduced_motion;
    let latest = app.scraper.latest.clone();
    // All of them fit, also next to the lower half.
    let k = (w / (ROW as f32 * 114.0)).min(u);
    let (wide, high, step) = (100.0 * k, 140.0 * k, 114.0 * k);
    let since = latest.last().map_or(1.0, |(_, came)| ((now - came) / 0.4) as f32);
    let glide = if still { 1.0 } else { ease_out(since.clamp(0.0, 1.0)) };
    // Up to five in the middle. Once the row is full, the oldest leaves on the left.
    let first = latest.len().saturating_sub(ROW + 1);
    let row = &latest[first..];
    let full = row.len() > ROW;
    let half = |count: usize| (count.min(ROW) as f32 - 1.0) / 2.0;
    let before = if full { half(ROW) } else { half(row.len()) - 0.5 };
    let from = before + (half(row.len()) - before) * glide;
    let moved = if full { glide } else { 0.0 };
    for (place, (id, _)) in row.iter().enumerate() {
        let Some(index) = app.index_of(id) else { continue };
        let x = (w - wide) / 2.0 + step * (place as f32 - moved - from);
        let shown = match place {
            _ if place + 1 == row.len() => glide,
            0 if full => 1.0 - glide,
            _ => 1.0,
        };
        let rect = Rect::new(x, (top + 76.0) * u, wide, high)
            .offset(0.0, -30.0 * u * if place > 0 { 1.0 - shown } else { 0.0 })
            .scaled(0.8 + 0.2 * shown);
        let Some(cover) = app.cover(index, false) else { continue };
        let rect = standing(rect, &cover);
        p.soft(rect.offset(0.0, 4.0 * u), 12.0 * u, 12.0 * u, t.title.alpha(0.16 * shown));
        p.art(&art::small(id), Some(&cover), rect, 11.0 * u, shown);
    }
    let (head, line) = match latest.last() {
        _ if !app.scraper.running => ("All done".to_owned(), app.outcome()),
        Some((id, _)) => {
            let name = app.index_of(id);
            (name.map_or(String::new(), |index| app.names[index].clone()), "New cover".into())
        }
        None => ("Looking for your games".to_owned(), "This can take a few minutes".into()),
    };
    let y = (top + 262.0) * u;
    let px = draw::TITLE * u;
    let name = p.fonts.fit(px.round(), &head, side_room(p, u, 120.0));
    draw::title(p, t, px, w / 2.0, y, Align::Center, 1.0, &name);
    p.text(16.0 * u, w / 2.0, y + 27.0 * u, Align::Center, t.title.alpha(0.86), &line);
}

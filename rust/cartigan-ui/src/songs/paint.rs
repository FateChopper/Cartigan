//! Split from `songs.rs` so this part can be read on its own.

use super::*;

// Drawing ----------------------------------------------------------------------------------------

/// A cover, or its place until it is there.
pub(super) fn cover(
    app: &mut App,
    p: &mut Painter,
    song: usize,
    rect: Rect,
    round: f32,
    (side, shown): (u32, f32),
) {
    let (key, image) = app.ask_cover(song, side);
    if !p.art(&key, image.as_ref(), rect, round, shown) {
        p.fill(rect, round, Color::hex(0x7f95a8).alpha(0.35 * shown));
    }
}

/// Two bars for a pause.
pub(crate) fn pause(p: &mut Painter, (x, y): (f32, f32), c: f32, ink: Color) {
    for side in [-1.0, 1.0] {
        let (w, h) = (5.0 * c, 17.0 * c);
        p.fill(Rect::new(x + side * 5.0 * c - w / 2.0, y - h / 2.0, w, h), 1.8 * c, ink);
    }
}

/// A loop with an arrow, and a 1 in it if only one song repeats.
pub(super) fn repeat(
    p: &mut Painter,
    (x, y): (f32, f32),
    c: f32,
    ink: Color,
    face: Color,
    one: bool,
) {
    const STRIPS: usize = 16;
    let high = if one { 13.6 } else { 11.6 } * c;
    let ring = Rect::new(x - 8.5 * c, y - high / 2.0, 17.0 * c, high);
    p.stroke(ring, 4.6 * c, 1.7 * c, ink);
    for (way, top) in [(1.0, ring.y + 0.85 * c), (-1.0, ring.y + ring.h - 0.85 * c)] {
        // Room for the arrow, and its head out of thinner and thinner strips.
        let gap = Rect::new(x + way * 1.5 * c - 3.2 * c, top - 1.8 * c, 6.4 * c, 3.6 * c);
        p.fill(gap, 0.0, face);
        for strip in 0..STRIPS {
            let part = strip as f32 / STRIPS as f32;
            let high = if one { 4.6 } else { 6.0 } * c * (1.0 - part);
            let left = x + way * (-1.2 + 4.8 * part) * c;
            let wide = 0.5 * c;
            p.fill(Rect::new(left - wide / 2.0, top - high / 2.0, wide, high), 0.0, ink);
        }
    }
    if one {
        let middle = Rect::new(x - 5.0 * c, y - 5.0 * c, 10.0 * c, 10.0 * c);
        p.text_fit(7.4 * c, middle, Center, ink, "1");
    }
}

/// Three bars that dance while a song plays.
pub(super) fn bars(p: &mut Painter, (x, y): (f32, f32), c: f32, ink: Color, now: f64) {
    for (index, speed) in [2.3, 3.1, 2.7].into_iter().enumerate() {
        let wave = (now * speed * 2.0 + index as f64).sin() as f32;
        let high = (8.0 + 5.0 * wave) * c;
        let left = x + (index as f32 * 4.6 - 6.2) * c;
        p.fill(Rect::new(left, y + 6.5 * c - high, 3.2 * c, high), 1.5 * c, ink);
    }
}

pub(super) fn panel(p: &mut Painter, desk: &Desk, rect: Rect) {
    let (t, c) = (desk.t, desk.c);
    hub::card(p, t, c, rect, 1.0);
}

/// The list of the open page, with a mark at its side that says where it is.
pub(super) fn list(app: &mut App, p: &mut Painter, desk: &Desk, at: Place, now: f64) {
    let (t, c) = (desk.t, desk.c);
    let (left, top, wide, high) = window(app);
    let area = at(left, top, wide, high);
    let before = p.clip(area.inset(-0.6 * c));
    let folder = app.panel == Panel::FolderMusic;
    let saved = app.folder_song();
    for (rect, spot) in shown_lines(app, at) {
        let song = song_of(spot).unwrap_or_else(|| app.main_song());
        let chosen = desk.spot == spot;
        let current = if folder {
            spot == saved.map_or(Spot::MainTrack, Spot::FolderTrack)
        } else {
            song == app.track()
        };
        let round = 11.0 * c;
        if current {
            p.fill(rect, round, t.row.mix(t.accent, 0.16));
        }
        let near = desk.near(spot);
        hub::lit(p, t, c, rect, round, near);
        let (ink, quiet) = (t.ink, t.quiet(near));
        let side = 32.0 * c;
        let art = Rect::new(rect.x + 4.0 * c, rect.y + 4.0 * c, side, side);
        cover(app, p, song, art, 6.0 * c, (128, 1.0));
        if song == app.track() && app.hears_music() && (!folder || chosen) {
            p.fill(art, 6.0 * c, Color::BLACK.alpha(0.46));
            bars(p, art.center(), c, Color::WHITE, now);
        }
        let keys = if folder { Vec::new() } else { line_keys(app, song) };
        let end = if folder { 30.0 } else { 28.0 * keys.len() as f32 + 6.0 };
        let text = Rect::new(rect.x + 43.0 * c, rect.y, rect.w - (43.0 + end) * c, rect.h);
        let (title, line) = if spot == Spot::MainTrack {
            ("Main music".to_owned(), "Whatever plays everywhere else".to_owned())
        } else {
            let length = app.song_length(song);
            let maker = app.tape(song).map(|tape| tape.artist.as_str()).unwrap_or_default();
            let time = if length > 0.0 { clock(length) } else { String::new() };
            let apart = if maker.is_empty() || time.is_empty() { "" } else { " · " };
            (app.song_title(song).to_owned(), format!("{time}{apart}{maker}"))
        };
        let upper = Rect::new(text.x, text.y + 5.0 * c, text.w, 16.0 * c);
        p.text_fit(12.4 * c, upper, Left, ink, &title);
        let lower = Rect::new(text.x, text.y + 21.5 * c, text.w, 13.0 * c);
        p.quiet_fit(9.8 * c, lower, Left, quiet, &line);
        if folder && current {
            let mark = Rect::new(rect.x + rect.w - 28.0 * c, rect.y, 22.0 * c, rect.h);
            desk.icon(p, mark, &data::LINE_CHECK, 14.0, ink);
        }
        for (index, key) in keys.into_iter().enumerate() {
            let x = rect.x + rect.w - (28.0 * (index + 1) as f32 + 3.0) * c;
            let place = Rect::new(x, rect.y + 6.0 * c, 28.0 * c, 28.0 * c);
            line_key(app, p, desk, place, key, near);
        }
    }
    p.unclip(before);
    let (last, all) = (app.last_line(), lines(app).len() as f32);
    if last > 0.0 {
        let long = (high * (all - last) / all).max(22.0);
        let part = (app.music.scroll.at(now) / last).clamp(0.0, 1.0);
        let mark = at(left + wide + 0.8, top + (high - long) * part, 2.2, long);
        p.fill(mark, 1.1 * c, t.ink.alpha(0.28));
    }
}

/// A heart, a plus or an arrow at the end of a line.
pub(super) fn line_key(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    rect: Rect,
    spot: Spot,
    on_line: f32,
) {
    let (t, c) = (desk.t, desk.c);
    let Some(id) = song_of(spot).and_then(|song| app.song_id(song)) else { return };
    let near = desk.near(spot);
    hub::lit(p, t, c, rect, 9.0 * c, near);
    // Its line is as bright as the key itself.
    let bright = near.max(on_line);
    let ink = t.quiet(bright);
    let icon = match spot {
        Spot::Star(_) if app.prefs.music_stars.contains(&id) => {
            return heart(p, rect.center(), c, HEART);
        }
        Spot::Star(_) => &data::LINE_HEART,
        Spot::Earlier(_) => &data::LINE_UP,
        Spot::Later(_) => &data::LINE_DOWN,
        _ if app.music_shelf == LIST => &data::LINE_REMOVE,
        _ if app.prefs.music_queue.contains(&id) => {
            let ink = t.accent;
            return desk.icon(p, rect, &data::LINE_CHECK, 16.0, ink);
        }
        _ => &data::LINE_PLUS,
    };
    desk.icon(p, rect, icon, 16.0, ink);
}

pub(super) fn heart(p: &mut Painter, (x, y): (f32, f32), c: f32, ink: Color) {
    let half = 7.4 * c;
    p.icon(&data::POCKET_FAVORITE, Rect::new(x - half, y - half, 2.0 * half, 2.0 * half), ink);
}

/// The player: the song and its buttons on the left, and the shelves on the right.
pub(crate) fn draw(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    let (t, c) = (desk.t, desk.c);
    let at =
        |left: f32, top: f32, w: f32, h: f32| Rect::new(x + left * c, y + top * c, w * c, h * c);
    p.text(16.0 * c, x + 8.4 * c, y + 37.0 * c, Left, t.ink, "Music");
    panel(p, desk, at(8.4, 56.0, 158.0, 300.0));
    panel(p, desk, at(174.0, 56.0, 235.7, 300.0));
    let (song, on) = (app.track(), app.hears_music());
    let art = at(27.4, 66.0, 120.0, 120.0);
    p.soft(art.offset(0.0, 3.0 * c), 10.0 * c, 7.0 * c, Color::BLACK.alpha(0.24));
    cover(app, p, song, art, 10.0 * c, (400, 1.0));
    // The one before melts away. One text goes before the other comes, so both can be read.
    let time = ((now - app.changed) / 0.32).clamp(0.0, 1.0) as f32;
    let before = match (app.before, app.piece) {
        (Some(Piece::Record(old)), Piece::Record(_)) if time < 1.0 && old != song => Some(old),
        _ => None,
    };
    if let Some(old) = before {
        cover(app, p, old, art, 10.0 * c, (400, 1.0 - ease_in_out(time)));
    }
    let come = if before.is_some() { phase(time, 0.45, 1.0) } else { 1.0 };
    let texts = before.map(|old| (old, 1.0 - phase(time, 0.0, 0.45)));
    for (song, shown) in texts.into_iter().chain([(song, come)]).filter(|text| text.1 > 0.0) {
        let title = app.song_title(song);
        let long = p.fonts.width((14.5 * c).round(), title) > 142.0 * c;
        let size = if long { 12.0 } else { 14.5 };
        let (ink, muted) = (t.ink.alpha(shown), t.muted.alpha(shown));
        p.text_fit(size * c, at(16.4, 191.0, 142.0, 19.0), Center, ink, title);
        p.quiet_fit(10.4 * c, at(16.4, 210.5, 142.0, 14.0), Center, muted, &app.song_line(song));
    }
    progress(app, p, desk, now);
    list(app, p, desk, &at, now);
    // The mark glides to the open list.
    let open = app.music_shelf as f32;
    if app.shelf_mark.target().to_bits() != open.to_bits() {
        let time = app.seconds(0.3);
        app.shelf_mark.go(now, open, time);
    }
    if let Some((first, _)) = spots.iter().find(|(_, spot)| *spot == Spot::Shelf(0)) {
        let tab = first.offset(first.w * app.shelf_mark.at(now), 0.0).inset(1.6 * c);
        hub::light(p, t, c, tab, 9.0 * c, desk.near(Spot::Shelf(app.music_shelf)));
        hub::glass(p, c, tab, 9.0 * c, t.accent, 0.0);
    }
    for (rect, spot) in spots {
        key(app, p, desk, *rect, *spot, on, now);
    }
    shelf_text(app, p, desk, &at);
}

/// One of the buttons around the list.
pub(super) fn key(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    rect: Rect,
    spot: Spot,
    on: bool,
    now: f64,
) {
    let (t, c) = (desk.t, desk.c);
    let face = |on: bool| if on { t.accent } else { t.row.mix(t.edge, 0.16) };
    match spot {
        Spot::Back => desk.back(p, rect),
        Spot::Volume => {
            let ink = desk.key(p, rect, spot, false);
            let text = match app.prefs.music_volume {
                0 => "Muted".to_owned(),
                volume => format!("{volume}%"),
            };
            p.text_fit(11.6 * c, rect.inset(2.0 * c), Center, ink, &text);
        }
        Spot::Sleep => {
            let ink = desk.key(p, rect, spot, app.music.until.is_some());
            match app.sleep_left(now) {
                Some(left) => {
                    p.text_fit(11.6 * c, rect.inset(2.0 * c), Center, ink, &format!("{left}m"));
                }
                None => desk.icon(p, rect, &data::LINE_SLEEP, 18.0, ink),
            }
        }
        Spot::Power => {
            let ink = desk.key(p, rect, spot, true);
            if on {
                pause(p, rect.center(), c, ink);
            } else {
                desk.icon(p, rect.offset(1.0 * c, 0.0), &data::LINE_GO, 25.0, ink);
            }
        }
        Spot::Previous | Spot::Next => {
            let ink = desk.key(p, rect, spot, false);
            let back = spot == Spot::Previous;
            let icon = if back { &data::LINE_PREVIOUS } else { &data::LINE_FORWARD };
            desk.icon(p, rect, icon, 19.0, ink);
        }
        Spot::Shuffle => {
            let ink = desk.key(p, rect, spot, app.prefs.shuffle);
            desk.icon(p, rect, &data::LINE_SHUFFLE, 17.0, ink);
        }
        Spot::Repeat => {
            let one = app.prefs.repeat_one;
            let ink = desk.key(p, rect, spot, one);
            repeat(p, rect.center(), c, ink, face(one), one);
        }
        Spot::Love => {
            let ink = desk.key(p, rect, spot, false);
            let id = app.song_id(app.track());
            if id.is_some_and(|id| app.prefs.music_stars.contains(&id)) {
                heart(p, rect.center(), c, HEART);
            } else {
                desk.icon(p, rect, &data::LINE_HEART, 17.0, ink);
            }
        }
        Spot::Shelf(shelf) => {
            let inside = rect.inset(1.6 * c);
            let away = (app.shelf_mark.at(now) - shelf as f32).abs().min(1.0);
            let ink = t.on_accent.mix(t.ink.alpha(0.85), away);
            p.text_fit(10.4 * c, inside.inset(1.0 * c), Center, ink, SHELVES[shelf]);
        }
        Spot::Songs if app.music.tapes.is_empty() => {
            let ink = desk.key(p, rect, spot, true);
            p.text_fit(12.4 * c, rect.inset(4.0 * c), Center, ink, "Choose a folder");
        }
        Spot::Songs => {
            let ink = desk.key(p, rect, spot, false);
            let inside = rect.inset(1.0 * c);
            let icon = Rect::new(inside.x + 6.0 * c, inside.y, 18.0 * c, inside.h);
            desk.icon(p, icon, &data::LINE_FOLDER, 15.0, ink);
            let change = Rect::new(inside.x + inside.w - 56.0 * c, inside.y, 48.0 * c, inside.h);
            p.text_fit(10.6 * c, change, Right, ink, "Change");
            let count = app.music.looking.unwrap_or(0).max(app.music.tapes.len());
            let name = app.music.folder.as_deref().unwrap_or("Music");
            let songs = if count == 1 { "song" } else { "songs" };
            let line =
                Rect::new(icon.x + 23.0 * c, inside.y, change.x - icon.x - 27.0 * c, inside.h);
            p.quiet_fit(10.4 * c, line, Left, t.muted, &format!("{name} · {count} {songs}"));
        }
        _ => {}
    }
}

/// How far the song is, and under a finger how far it would be.
pub(super) fn progress(app: &App, p: &mut Painter, desk: &Desk, now: f64) {
    let (t, c) = (desk.t, desk.c);
    let (bar, long) = (seek_bar(app).offset(0.0, desk.lift), app.song_length(app.track()));
    let held = app.seeks();
    let place = held.map_or_else(|| app.music_place(now), |share| f64::from(share) * long);
    let share = if long > 0.0 { (place / long) as f32 } else { 0.0 };
    let half = if held.is_some() { 7.5 } else { 5.5 } * c;
    let reach = bar.x + half + (bar.w - 2.0 * half) * share.clamp(0.0, 1.0);
    hub::tube(p, t, c, bar, (reach - bar.x) / bar.w, t.accent);
    let knob = Rect::new(reach - half, bar.center().1 - half, 2.0 * half, 2.0 * half);
    p.soft(knob.offset(0.0, c), half, 2.4 * c, SHADOW.alpha(0.3));
    p.gradient(knob, half, t.accent.mix(Color::WHITE, 0.24), t.accent);
    let line = Rect::new(bar.x, bar.y + 8.0 * c, bar.w, 13.0 * c);
    p.quiet_fit(9.6 * c, line, Left, t.muted, &clock(place));
    if long > 0.0 {
        p.quiet_fit(9.6 * c, line, Right, t.muted, &clock(long));
    }
}

/// What an empty shelf is for.
pub(super) fn shelf_text(app: &App, p: &mut Painter, desk: &Desk, at: Place) {
    if !app.shelf_songs(app.music_shelf).is_empty() {
        return;
    }
    let (t, c) = (desk.t, desk.c);
    let own = format!("No songs in {}", app.music.folder.as_deref().unwrap_or_default());
    let found = app.music.looking.map(|count| format!("{count} found so far")).unwrap_or_default();
    let (icon, title, text) = match (app.music_shelf, &app.music.folder) {
        (MINE, _) if app.music.looking.is_some() => {
            (&data::LINE_SEARCH, "Looking for songs", found.as_str())
        }
        (MINE, Some(_)) => {
            (&data::LINE_FOLDER, own.as_str(), "MP3, FLAC, M4A, OGG, Opus and WAV files work.")
        }
        (MINE, None) => (
            &data::LINE_MUSIC,
            "Play your own music",
            "Choose the folder with your songs. Covers that are missing are looked up online.",
        ),
        (LIST, _) => {
            (&data::LINE_PLAYLIST, "Your playlist is empty", "Press Y on a song, or tap its plus.")
        }
        _ => (&data::LINE_HEART, "No favorites yet", "Press X on a song, or tap its heart."),
    };
    let place = at(186.0, 124.0, 212.0, 0.0);
    hub::empty(p, t, c, (place.center().0, place.y, place.w), (icon, title, text));
}

/// The music of one folder.
pub(crate) fn draw_folder(
    app: &mut App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
    now: f64,
) {
    let (t, c) = (desk.t, desk.c);
    let (w, h) = p.size;
    let at =
        |left: f32, top: f32, w: f32, h: f32| Rect::new(x + left * c, y + top * c, w * c, h * c);
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.panel);
    p.text(15.5 * c, x + 8.4 * c, y + 32.0 * c, Left, t.ink, "Folder music");
    p.gradient(at(8.0, 52.0, 147.0, 304.0), 14.0 * c, PASS_TOP.mix(Color::BLACK, 0.12), PASS_LOW);
    let song = song_of(desk.spot).unwrap_or_else(|| app.main_song());
    let line = |top: f32, high: f32| at(16.0, top, 131.0, high);
    let folder = app.filter_label(app.filter);
    p.text_fit(12.0 * c, line(78.0, 18.0), Center, Color::WHITE, &folder);
    let art = at(23.5, 108.0, 116.0, 116.0);
    p.soft(art.offset(0.0, 3.0 * c), 10.0 * c, 7.0 * c, Color::BLACK.alpha(0.35));
    cover(app, p, song, art, 10.0 * c, (400, 1.0));
    p.text_fit(14.0 * c, line(236.0, 20.0), Center, Color::WHITE, app.song_title(song));
    let soft = Color::hex(0xd2faf1);
    p.quiet_fit(10.4 * c, line(255.0, 15.0), Center, soft, &app.song_line(song));
    let hint = match (app.hears_music(), desk.spot) {
        (_, Spot::Back) => "Back without saving",
        (true, _) => "A saves it for this folder",
        _ => "Music is off, A saves",
    };
    p.text_fit(10.4 * c, line(292.0, 16.0), Center, soft, hint);
    if !app.music.tapes.is_empty() {
        p.quiet_fit(9.4 * c, line(312.0, 13.0), Center, soft, "Your songs with a heart");
        p.quiet_fit(9.4 * c, line(324.0, 13.0), Center, soft, "are in this list too");
    }
    list(app, p, desk, &at, now);
    for (rect, spot) in spots.iter().filter(|(_, spot)| *spot == Spot::Back) {
        let _ = spot;
        desk.back(p, *rect);
    }
}

/// The front of a record on the upper screen, its label, and the color of its spine.
/// The large picture has only one place, so a record that `leaves` goes without it.
pub(crate) fn sleeve(
    app: &mut App,
    p: &mut Painter,
    song: usize,
    leaves: bool,
) -> (Paint, Paint, Color) {
    let (key, small) = app.ask_cover(song, 400);
    let large = if leaves { None } else { app.ask_cover(song, 768).1 };
    let plain = Paint::Fill(Color::hex(0x5b7186), Color::hex(0x3b4d5f), 2.5);
    let tint = small.as_ref().or(large.as_ref()).map_or(Color::hex(0x5b7186), |image| image.tint);
    let few = p.art_paint(&key, small.as_ref(), 1.0, 2.5).unwrap_or(plain);
    let front = p.picture(SLOT, large.as_ref()).map_or(few, |slot| Paint::Slot(slot, 2.5));
    (front, p.art_paint(&key, small.as_ref(), 1.0, 1e3).unwrap_or(plain), tint)
}

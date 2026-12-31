//! Split from `draw.rs` so this part can be read on its own.

use super::*;

// Upper screen ------------------------------------------------------------------------------------

/// The player and the date on the left, and the time and battery on the right.
pub(super) fn status(app: &App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let u = if app.is_wide() { p.size.1 / 460.0 } else { u };
    let (w, _) = p.size;
    // The player, like the account on a console.
    let face = Rect::new(17.0 * u, 9.0 * u, 36.0 * u, 36.0 * u);
    // It gets a little larger while something happens to it.
    let much = app.feeling(now).filter(|_| !app.prefs.reduced_motion).map_or(0.0, |(mood, age)| {
        let long = mood.seconds().min(2.0);
        phase(age, 0.0, 0.3) * (1.0 - phase(age, long - 0.45, long))
    });
    // Both ends of the line lie on glass, like the keys below.
    let glass = hub::quiet_glass(t).alpha(0.84);
    let plate = |x: f32, wide: f32| Rect::new(x, 7.0 * u, wide, 40.0 * u);
    let gap = 15.0 * u;
    // Some pages of a square screen have their piece between the two.
    let tight = app.is_square() && app.is_stacked();
    let mut pad = if tight { 11.0 } else { 16.0 } * u;
    let level = app.status.battery;
    let share = level.map(|level| format!("{level}%"));
    let share = share.as_deref();
    // Only the time is strong.
    let (strong, quiet) = (Weight::Plain, Weight::Quiet);
    // Beside the letters: the picture and the battery, and the room around them.
    let picture = 46.0 * u;
    let cell = share.map_or(0.0, |_| (15.0 + 7.0 + CELL.0 + 4.0) * u);
    let end = |pad: f32| if share.is_some() { 12.0 * u } else { pad };
    let room = |pad: f32| w - 40.0 * u - picture - 2.0 * pad - cell - end(pad);
    // Some languages write a day or a time at length. Then the letters get smaller.
    let mut size = u;
    let widths = |p: &mut Painter, size: f32| {
        let day = reading(p, size, None, quiet, &app.status.date);
        let time = reading(p, size, None, strong, &app.status.clock);
        (day, time, share.map_or(0.0, |text| reading(p, size, None, quiet, text)))
    };
    let (mut date, mut clock, mut charge) = widths(p, size);
    if date + clock + charge > room(pad) {
        pad = 11.0 * u;
    }
    while date + clock + charge > room(pad) && size > 0.8 * u {
        size -= 0.04 * u;
        (date, clock, charge) = widths(p, size);
    }
    // And the few that are still too long end earlier.
    let left_over = (room(pad) - clock - charge).max(0.0);
    let mut day = std::borrow::Cow::from(&app.status.date);
    if date > left_over {
        day = p.fonts.fit((READING * size).round(), &day, left_over).into();
        date = reading(p, size, None, quiet, &day);
    }
    let wide = pad + clock + cell + charge + end(pad);
    let bell = 20.0 * u;
    let count = app.notice_count().min(99).to_string();
    let notes = gap + bell + reading(p, size, None, quiet, &count);
    let short = picture + date + pad;
    // The menu shows how many there are, too, so they only stand here where there is room.
    let apart = if tight { 110.0 } else { 10.0 } * u;
    let fits = w > 400.0 * u && w - 30.0 * u - short - notes - wide >= apart;
    let notes = if fits && app.notice_count() > 0 { notes } else { 0.0 };
    let left = plate(15.0 * u, short + notes);
    hub::glass(p, u, left, left.h / 2.0, glass, 0.0);
    let face = face.scaled(1.0 + 0.2 * much);
    // The picture and the day beside it. Behind them is the bell.
    let own = Rect { w: short.min(left.w), ..left };
    app.stands(lively::Spot::Picture, Some((own, (1.0, 0.0))));
    p.soft(face.offset(0.0, 1.4 * u), 18.0 * u, 3.6 * u, Color([0.024, 0.094, 0.208, 0.22]));
    let frame = app.picture_frame();
    let (edge, inner) = if frame == 0 { (0.0, 1.6) } else { (1.6, 1.8) };
    stamps::frame(p, face.inset(-edge * u), frame);
    profile::portrait(app, p, face.inset(inner * u), app.alive(app.held(now), now));
    // Capitals and figures stand in the middle of the glass.
    let base = left.center().1 + 0.365 * READING * size;
    let mut x = left.x + picture;
    reading(p, size, Some(((x, base), t.ink)), quiet, &day);
    if notes > 0.0 {
        x += date + gap;
        let side = 16.0 * u;
        p.icon(&data::LINE_BELL, Rect::new(x, left.center().1 - side / 2.0, side, side), t.ink);
        reading(p, size, Some(((x + bell, base), t.ink)), quiet, &count);
    }
    let right = plate(w - 15.0 * u - wide, wide);
    hub::glass(p, u, right, right.h / 2.0, glass, 0.0);
    let x = right.x + pad;
    reading(p, size, Some(((x, base), t.ink)), strong, &app.status.clock);
    let (Some(level), Some(text)) = (level, share) else { return };
    reading(p, size, Some(((x + clock + 15.0 * u, base), t.ink)), quiet, text);
    let (w, h) = (CELL.0 * u, CELL.1 * u);
    let place = Rect::new(right.x + wide - 16.0 * u - w, right.center().1 - h / 2.0, w, h);
    // It grows for a moment when the charger goes in.
    battery(app, p, t, place.scaled(1.0 + app.battery_beat(now)), level, now);
}

/// Size of what the upper screen says about the day.
pub(super) const READING: f32 = 15.4;

/// A date, a time or a share. What belongs to a number, such as PM or %, is smaller than it. Returns
/// how wide it is, and only measures without a place.
pub(super) fn reading(
    p: &mut Painter,
    u: f32,
    place: Option<((f32, f32), Color)>,
    weight: Weight,
    text: &str,
) -> f32 {
    let (large, small) = ((READING * u).round(), (11.2 * u).round());
    let numbers = text.chars().any(|c| c.is_ascii_digit());
    // Words are only signs where a time or a share stands: a date has them on their own.
    let whole = !text.contains([':', '%']) || !numbers;
    let mut wide = 0.0;
    let mut part = |p: &mut Painter, weight: Weight, px: f32, up: f32, text: &str| {
        if let Some(((x, y), color)) = place {
            p.line(weight, px, (x + wide, y - up), color, text);
        }
        wide += p.fonts.width_in(weight, px, text);
    };
    if whole {
        part(p, weight, large, 0.0, text);
        return wide;
    }
    let mut buffer = [0; 4];
    for c in text.chars() {
        let sign = &*c.encode_utf8(&mut buffer);
        match c {
            '0'..='9' => part(p, weight, large, 0.0, sign),
            // Between figures it stands in the middle of their height.
            ':' => part(p, weight, large, 0.08 * large, sign),
            // As narrow as the smaller size.
            _ => part(p, Weight::Quiet, small, 0.0, sign),
        }
    }
    wide
}

/// The battery at the top of the screen, without its nose.
pub(super) const CELL: (f32, f32) = (33.0, 19.0);

/// A small toy: a thick shell, and a glossy candy in it that is as long as the battery is full. It
/// never moves by itself.
pub(super) fn battery(app: &App, p: &mut Painter, t: &Theme, body: Rect, level: u8, now: f64) {
    const NIGHT: Color = Color::hex(0x123038);
    let u = body.w / CELL.0;
    let charging = app.status.charging;
    let [light, deep] = match level {
        0..=15 if !charging => [0xff9c8a, 0xee4632],
        0..=35 if !charging => [0xffdc78, 0xf59f1b],
        _ => [0x8df5b8, 0x17b87b],
    }
    .map(Color::hex);
    let (shell, well) = match t.name {
        ThemeName::Light => (NIGHT, Color::WHITE),
        _ => (Color::WHITE, NIGHT),
    };
    let round = 7.6 * u;
    let nose = Rect::new(body.x + body.w - 2.0 * u, body.center().1 - 3.8 * u, 5.2 * u, 7.6 * u);
    p.fill(nose, 2.4 * u, shell);
    p.fill(body, round, shell);
    p.fill(body.inset(2.0 * u), round - 2.0 * u, well);
    let room = body.inset(3.3 * u);
    let share = f32::from(level.min(100)) / 100.0;
    // Nearly empty it is a ball, and it grows from there.
    let candy = Rect { w: mix(0.82 * room.h, room.w, share), ..room };
    let soft = round - 3.3 * u;
    p.gradient(candy, soft, light, deep);
    let before = p.clip(candy.inset(1.2 * u));
    if charging && app.prefs.waves && !app.prefs.reduced_motion {
        // A shine runs through it, as long as the wallpaper moves anyway.
        let at = candy.x + candy.w * (1.6 * (now / 2.6).fract() as f32 - 0.3);
        let shine = Rect::new(at - 1.6 * u, candy.y + 2.0 * u, 3.2 * u, candy.h - 4.0 * u);
        p.soft(shine, 1.6 * u, 2.4 * u, Color::WHITE.alpha(0.7));
    }
    p.unclip(before);
    // Its gloss: a dash, and a dot where there is room for one.
    let (x, y) = (candy.x + 3.3 * u, candy.y + 2.8 * u);
    let long = (candy.w - 11.0 * u).clamp(0.6 * u, 6.0 * u);
    let gloss = [Color::WHITE.alpha(0.9); 2];
    p.dash((x, y), (x + long, y), 1.9 * u, gloss);
    if long > 3.0 * u {
        p.dash((x + long + 3.2 * u, y), (x + long + 3.3 * u, y), 1.9 * u, gloss);
    }
    if charging {
        // A bolt of its own, across the shell.
        let (x, y) = body.center();
        let at = |(dx, dy): (f32, f32)| (x + dx * u, y + dy * u);
        let lines =
            [((2.4, -8.2), (-3.4, 0.7)), ((-3.4, 0.7), (3.4, -0.7)), ((3.4, -0.7), (-2.4, 8.2))];
        for (thick, color) in [(6.2, NIGHT), (3.2, Color::hex(0xffd23f))] {
            for (from, to) in lines {
                p.dash(at(from), at(to), thick * u, [color; 2]);
            }
        }
    }
}

/// Size of the name of whatever stands on the upper screen.
pub(crate) const TITLE: f32 = 28.96;

/// Text on the wallpaper, with a shadow under it.
pub(crate) fn title(
    p: &mut Painter,
    t: &Theme,
    px: f32,
    x: f32,
    y: f32,
    align: Align,
    alpha: f32,
    text: &str,
) -> f32 {
    p.text(px, x, y + px * 0.07, align, t.title_shadow.alpha(alpha), text);
    p.text(px, x, y, align, t.title.alpha(alpha), text)
}

/// How wide a line on the upper half can be. `margin` is what stays free on a screen of its own.
pub(crate) fn side_room(p: &Painter, u: f32, margin: f32) -> f32 {
    let narrow = p.stage.w < 600.0 * u;
    p.stage.w - if narrow { margin.min(28.0) } else { margin } * u
}

/// On one screen the name stands where things of the wallpaper float. The air behind it is a little
/// thicker there, up to the edges of the screen, so the words are easy to read. It lies behind the
/// piece, and there is none before a wallpaper that is calm at that place.
pub(super) fn haze(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let (much, colors) = app.prefs.wallpaper.air(t.name, crate::dress::color(app.prefs.hue));
    let much = if app.names_piece() { much } else { 0.0 };
    if app.haze.target().to_bits() != much.to_bits() {
        let time = app.seconds(0.3);
        app.haze.go(now, much, time);
        app.animate_screen(Screen::Upper, now, time);
    }
    let much = app.haze.at(now);
    if much <= 0.0 {
        return;
    }
    let (w, h) = p.size;
    let (air, blur) = if app.is_wide() {
        (Rect::new(-0.3 * w, 0.21 * h, 0.78 * w, 0.31 * h), 0.17 * h)
    } else {
        let (_, top) = stage::corner(p, u);
        (Rect::new(-0.3 * w, (top + 314.0) * u, 1.6 * w, 80.0 * u), 44.0 * u)
    };
    p.mist(air, blur, colors.map(|color| color.alpha(much)));
}

/// The name of whatever stands on the upper screen, and one line about it. Folders, games and all
/// the others look the same here.
pub(super) fn piece_caption(
    p: &mut Painter,
    t: &Theme,
    u: f32,
    (alpha, dx, dy): (f32, f32, f32),
    name: &str,
    line: &str,
) {
    let (_, top) = stage::corner(p, u);
    let (beside, shown) = p.caption;
    if beside {
        let alpha = alpha * shown;
        if alpha <= 0.0 {
            return;
        }
        // Beside the piece, like the logo of a game.
        let (x, y) = (0.055 * p.size.0 + dx * u, (0.34 * p.size.1) + dy * u);
        let room = 0.47 * p.size.0;
        let large = 0.085 * p.size.1;
        let long = p.fonts.wrap(large, name, room, 3).len() > 2;
        let size = if long { 0.068 * p.size.1 } else { large };
        let lines = p.fonts.wrap(size, name, room, 2);
        let first = y - (lines.len() as f32 - 1.0) * 0.6 * size;
        let below = first + (lines.len() as f32 - 1.0) * 1.12 * size + 0.065 * p.size.1;
        if !p.is_paper() {
            // Paper is calm there.
            let long = lines.iter().map(|text| p.fonts.width_in(Weight::Title, size, text));
            let long = long.fold(p.fonts.width(0.042 * p.size.1, line).min(room), f32::max);
            let ends = (first - 1.05 * size, below + 0.03 * p.size.1);
            hub::label(p, t, u, (x + long / 2.0, long), ends, alpha);
        }
        for (at, text) in lines.iter().enumerate() {
            title(p, t, size, x, first + at as f32 * 1.12 * size, Left, alpha, text);
        }
        // On a square screen a long one would reach the piece.
        let small = 0.042 * p.size.1;
        let wide = p.fonts.width(small.round(), line);
        let px = if wide > room { (small * (room / wide).max(0.7)).floor() } else { small };
        let line = p.fonts.fit(px.round(), line, room);
        title(p, t, px, x, below, Left, 0.92 * alpha, &line);
        return;
    }
    let px = TITLE * u;
    let name = p.fonts.fit(px.round(), name, side_room(p, u, 90.0));
    let x = p.stage.center().0 + dx * u;
    if p.size.1 > p.size.0 {
        // A tall window has the hills of a wallpaper here, not its foreground.
        let wide = p.fonts.width(px.round(), &name).max(p.fonts.width((15.4 * u).round(), line));
        hub::label(p, t, u, (x, wide), ((top + 311.0 + dy) * u, (top + 382.0 + dy) * u), alpha);
    }
    title(p, t, px, x, (top + 344.8 + dy) * u, Center, alpha, &name);
    subtitle(p, t, u, x, (top + 370.0 + dy) * u, alpha, line);
}

pub(super) fn subtitle(p: &mut Painter, t: &Theme, u: f32, x: f32, y: f32, alpha: f32, text: &str) {
    let px = 15.4 * u;
    let text = p.fonts.fit(px.round(), text, side_room(p, u, 90.0));
    // On a single screen more of the wallpaper moves behind it.
    let shares = p.stage.h < p.size.1;
    let soft = if p.paper.is_some() || shares { 0.92 } else { 0.74 };
    title(p, t, px, x, y, Center, soft * alpha, &text);
}

/// A button's letter in a circle, and what it does. Returns where the next one starts.
pub(super) fn hint(
    p: &mut Painter,
    u: f32,
    x: f32,
    y: f32,
    colors: [Color; 3],
    key: &str,
    text: &str,
) -> f32 {
    let [disc, letter, ink] = colors;
    let circle = Rect::new(x, y - 9.0 * u, 18.0 * u, 18.0 * u);
    hub::letter(p, circle, (disc, letter), key);
    x + 23.0 * u + p.text(12.0 * u, x + 23.0 * u, y + 4.2 * u, Left, ink, text) + 12.0 * u
}

/// A key at the top of a page, like the ones on Home. It ends at `right`. Returns where the next one
/// ends.
pub(super) fn head_key(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    right: f32,
    key: &str,
    text: &str,
) -> f32 {
    let (side, px) = (18.0 * c, 12.8 * c);
    let long = p.fonts.width(px.round(), text);
    let wide = side + long + 21.0 * c;
    let plate = Rect::new(right - wide, 8.0 * c, wide, 30.0 * c);
    hub::glass(p, c, plate, plate.h / 2.0, hub::quiet_glass(t), 0.0);
    let dot = Rect::new(plate.x + 7.0 * c, plate.center().1 - side / 2.0, side, side);
    hub::letter(p, dot, (t.ink, t.panel), key);
    let word = Rect::new(dot.x + side + 5.0 * c, plate.y, long + 2.0 * c, plate.h);
    p.text_fit(px, word, Left, t.ink, text);
    plate.x - 6.0 * c
}

/// The name of a folder or a game, and the line below it.
pub(super) fn named(app: &App, piece: Piece) -> Option<(String, String)> {
    match piece {
        Piece::Folder(index) if index < app.filters.len() => {
            Some((app.filter_label(index), app.folder_line(index)))
        }
        Piece::Game(index) if index < app.games.len() => {
            let facts = app.panel == Panel::Activity;
            let line = match facts {
                true => app.play_facts(index),
                _ if app.shows_quick(index) => app.quick_line(index),
                _ => app.game_line(index),
            };
            Some((app.names[index].clone(), line))
        }
        Piece::Record(song) => {
            let state = if app.hears_music() { "" } else { "Paused · " };
            Some((app.song_title(song).to_owned(), format!("{state}{}", app.song_line(song))))
        }
        _ => None,
    }
}

pub(super) fn upper(app: &mut App, p: &mut Painter, now: f64) {
    app.stands(lively::Spot::Stage, None);
    app.stands(lively::Spot::Picture, None);
    // Another page forgets them.
    let beside = app.about.take_beside();
    let (w, h) = p.size;
    let u = layout::upper(app);
    let t = app.theme();
    if let View::Manual { page, .. } = app.view {
        p.drop_pictures();
        return manual_page(app, p, page, now);
    }
    if app.panel == Panel::About && about::upper(app, p, u, now) {
        return;
    }
    p.drop_page_art();
    app.wallpaper(p, Screen::Upper, now);
    if app.view == View::Playing {
        p.drop_pictures();
        p.foreground();
        let below = app.plays_below();
        if below && app.dim(now) >= 1.0 {
            // The game is on the other screen, and this one is an OLED.
            return p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK);
        }
        status(app, p, &t, u, now);
        let words =
            if below { "Running below. Tap here to pause it." } else { "Running in your emulator" };
        let name = app.session_game().map_or("", |index| &app.names[index]);
        let name = p.fonts.fit((TITLE * u).round(), name, w * 0.8);
        let wide = [(TITLE * u, &*name), (15.4 * u, words)];
        let wide = wide.map(|(px, text)| p.fonts.width(px.round(), text));
        let (x, y) = (w / 2.0, h * 0.5);
        hub::label(p, &t, u, (x, wide[0].max(wide[1])), (y - 34.0 * u, y + 41.0 * u), 1.0);
        title(p, &t, TITLE * u, w / 2.0, h * 0.5, Center, 1.0, &name);
        subtitle(p, &t, u, w / 2.0, h * 0.5 + 27.0 * u, 1.0, words);
        return;
    }
    if app.is_alone() && app.issue_covers() {
        // The other half lies over all of it.
        return p.foreground();
    }
    if app.shows_shots() {
        let away = app.shot_whole(now);
        if !app.is_stacked() && away < 1.0 {
            // A picture that fills the screen gets the place of the line at the top.
            let from = p.mark();
            status(app, p, &t, u, now);
            p.lift(from, 60.0 * u * away);
        }
        return gallery::upper(app, p, &t, now);
    }
    if app.is_covered() {
        return covered(app, p, &t, u, now);
    }
    if app.shows_finds() {
        p.foreground();
        status(app, p, &t, u, now);
        return finds::upper(app, p, &t, u, now);
    }
    if app.panel == Panel::Equalizer {
        p.foreground();
        status(app, p, &t, u, now);
        return tones::upper(app, p, &t, u, now);
    }
    if app.shows_issue() && !app.is_slim() {
        p.foreground();
        status(app, p, &t, u, now);
        let size = crate::issue::draw(app, p, &t, u, None);
        app.drew_issue(Screen::Upper, size.is_some());
        return;
    }
    if let Some(card) = app.card() {
        p.foreground();
        status(app, p, &t, u, now);
        if app.is_row() {
            // The menu brings its own words.
            return;
        }
        return guide::draw(app, p, &t, u, &card, now);
    }
    about::prints(app, p, u, now, beside);
    haze(app, p, &t, u, now);
    let scene = stage::build(app, p, u, now);
    p.foreground();
    if let Some(t) = scene.insert {
        stage::slot(p, u, t, !app.upside_down());
    }
    status(app, p, &t, u, now);
    if app.seated() {
        return paused(app, p, &t, u, scene.caption.0);
    }
    if let Some((name, line)) = app.store_caption() {
        return piece_caption(p, &t, u, scene.caption, &name, &line);
    }
    if let Some((name, line)) = app.before.and_then(|piece| named(app, piece))
        && let Some(leaving) = scene.leaving
    {
        piece_caption(p, &t, u, leaving, &name, &line);
    }
    if let Some((name, line)) = named(app, app.piece) {
        return piece_caption(p, &t, u, scene.caption, &name, &line);
    }
    match app.piece {
        Piece::Avatar if app.in_guestbook() => {
            let (title, note) = app.guest_caption();
            piece_caption(p, &t, u, scene.caption, title, note);
        }
        // Its own page has the name, and it needs the room.
        Piece::Avatar if app.panel == Panel::Passport => {}
        Piece::Avatar => {
            let level = format!("Level {}", app.level_of_player());
            piece_caption(p, &t, u, scene.caption, app.nickname(), &level);
        }
        _ => {
            let (name, text) = if app.library == LibraryState::Scanning {
                ("Looking for games", "This can take a minute for a large library.")
            } else {
                let alone = "Pick your ROMs folder to begin.";
                let usual = "Pick your ROMs folder on the lower screen.";
                ("Cartigan", if app.is_alone() { alone } else { usual })
            };
            let (w, h) = (p.stage.w, p.stage.h);
            let u = if app.is_card() && !app.is_stacked() { guide::word_unit(p, u) } else { u };
            let side = 92.0 * u;
            let mark = Rect::new((w - side) / 2.0, h * 0.24, side, side);
            p.icon(&data::BRAND, mark, t.title);
            title(p, &t, TITLE * u, w / 2.0, h * 0.61, Center, 1.0, name);
            let px = 15.0 * u;
            for (at, line) in p.fonts.wrap(px, text, side_room(p, u, 90.0), 3).iter().enumerate() {
                let y = h * 0.61 + (26.0 + 20.0 * at as f32) * u;
                p.text(px, w / 2.0, y, Center, t.title, line);
            }
        }
    }
}

/// The upper half where a card leaves only a strip of it: what the chosen thing does, or the time.
pub(super) fn covered(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    if !app.has_arrived() {
        // The large piece is still there until the card is.
        stage::build(app, p, u, now);
    }
    p.foreground();
    match app.card() {
        // The menu brings its own words.
        _ if app.is_row() => {}
        // The list has the name of the chosen row.
        Some(card) if matches!(app.panel, Panel::Closed | Panel::Menu(_)) => {
            strip(p, t, None, &card.text);
        }
        Some(card) => strip(p, t, Some(&card.title), &card.text),
        None if app.seated() => strip(p, t, None, waits(app)),
        None => status(app, p, t, u, now),
    }
}

/// Words in the strip above a card.
pub(super) fn strip(p: &mut Painter, t: &Theme, name: Option<&str>, text: &str) {
    let (w, h) = p.size;
    let (x, room) = (0.05 * h, w - 0.1 * h);
    let end = crate::alone::DOWN * h;
    let head = if name.is_some() { 0.04 * h } else { 0.0 };
    let tall =
        |px: f32, p: &Painter| head + 1.28 * px * p.fonts.wrap(px, text, room, 9).len() as f32;
    // As large as it can be and still be there in full.
    let sizes = [0.032, 0.029, 0.026, 0.0235, 0.021].map(|size| (size * h).round());
    let px = sizes.into_iter().find(|px| tall(*px, p) <= 0.8 * end).unwrap_or(sizes[4]);
    let mut y = (end - tall(px, p)) / 2.0;
    if let Some(name) = name {
        let size = (0.036 * h).round();
        let name = p.fonts.fit(size, name, room);
        title(p, t, size, x, y + 0.031 * h, Left, 1.0, &name);
        y += head;
    }
    for line in p.fonts.wrap(px, text, room, 9) {
        p.text(px, x, y + 0.98 * px, Left, t.title.alpha(0.9), &line);
        y += 1.28 * px;
    }
}

/// What to know about a game that waits in the slot.
pub(super) fn waits(app: &App) -> &'static str {
    if app.fresh() {
        "Your device restarted, so the game starts from its title screen. Load your save there."
    } else {
        "Android can close a paused game when memory runs low. Save in your emulator to keep your progress."
    }
}

/// The game is still in the slot, half out of sight.
pub(super) fn paused(app: &App, p: &mut Painter, t: &Theme, u: f32, alpha: f32) {
    let (w, h) = (p.stage.w, p.stage.h);
    let Some(index) = app.session_game() else { return };
    let fresh = app.fresh();
    let x = w / 2.0;
    if !app.is_alone() {
        let name = p.fonts.fit((TITLE * u).round(), &app.names[index], w - 90.0 * u);
        let wide = p.fonts.width((TITLE * u).round(), &name);
        hub::label(p, t, u, (x, wide), (52.0 * u, 126.0 * u), alpha);
        title(p, t, TITLE * u, x, 88.0 * u, Center, alpha, &name);
    }
    let state = if fresh { "Still inserted" } else { "Paused" };
    let word = if app.is_wide() { guide::word_unit(p, u) } else { u };
    let note = waits(app);
    if app.is_alone() {
        let room = (w - 40.0 * word).min(440.0 * word);
        let lines = p.fonts.wrap(13.0 * word, note, room, 4);
        let wide = lines.iter().map(|line| p.fonts.width((13.0 * word).round(), line));
        let (wide, count) = (wide.fold(0.0, f32::max), lines.len() as f32);
        let low = (141.0 + 18.0 * count) * word;
        hub::label(p, t, word, (x, wide), (88.0 * word, low), alpha);
    }
    subtitle(p, t, word, x, 114.0 * word, alpha, state);
    if app.is_alone() {
        // The buttons are right beside it, or below.
        let u = if app.is_wide() { guide::word_unit(p, u) } else { u };
        let px = 13.0 * u;
        for (i, line) in p.fonts.wrap(px, note, (w - 40.0 * u).min(440.0 * u), 4).iter().enumerate()
        {
            let y = (140.0 + 18.0 * i as f32) * u;
            p.text(px, x, y, Center, t.title.alpha(0.86 * alpha), line);
        }
        return;
    }
    let px = 12.0 * u;
    let lines = p.fonts.wrap(px, note, 190.0 * u, 6);
    let tall = 16.5 * u * lines.len() as f32;
    hub::label(p, t, u, (116.0 * u, 172.0 * u), (h - 150.0 * u, h - 131.0 * u + tall), alpha);
    for (i, line) in lines.iter().enumerate() {
        let y = h - 128.0 * u + 16.5 * u * i as f32;
        p.text(px, 21.0 * u, y, Left, t.title.alpha(alpha), line);
    }
    let colors = [t.ink, t.panel, t.title].map(|color| color.alpha(alpha));
    let right = w - 190.0 * u;
    let act = if fresh { "Start" } else { "Resume" };
    let browse = "Browse your folders";
    let long = 23.0 * u + p.fonts.width((12.0 * u).round(), browse);
    let sheet = (right + long / 2.0, long - 16.0 * u);
    hub::label(p, t, u, sheet, (h - 95.0 * u, h - 13.0 * u), alpha);
    hint(p, u, right, h - 78.0 * u, colors, "A", act);
    hint(p, u, right, h - 54.0 * u, colors, "B", browse);
    hint(p, u, right, h - 30.0 * u, colors, "Y", "Eject");
}

pub(super) fn page_image(app: &mut App, page: usize) -> Option<Arc<Image>> {
    let uri = app.games[app.subject()?].manual.clone()?;
    // The lower screen is smaller, and a running game needs the memory.
    let small = app.panel != Panel::Closed;
    let max = if small { (1240, 1772) } else { (1400, 2000) };
    let key = format!("large:page:{}:{page}:{uri}", max.0);
    app.art.keep_page(Some(&key));
    app.art.get(&key, || (Source::Page(uri, page), None, max))
}

pub(super) fn manual_page(app: &mut App, p: &mut Painter, page: usize, now: f64) {
    let (w, h) = p.size;
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::hex(0x101114));
    p.foreground();
    let u = unit(p.size, Screen::Upper);
    let Some(image) = page_image(app, page) else {
        p.text(26.0 * u, w / 2.0, h / 2.0, Center, NIGHT_MUTED, "Opening page");
        return;
    };
    // Wide pages fit whole. Tall pages are readable at two thirds of the width, and scroll.
    let aspect = image.height as f32 / image.width as f32;
    let width = if aspect < 0.8 { (h / aspect).min(w) } else { w * 0.66 };
    let height = width * aspect;
    app.page_overflow = (height - h).max(0.0);
    let scroll = app.page_scroll.at(now) * app.page_overflow;
    let top = if height <= h { (h - height) / 2.0 } else { -scroll };
    p.page(&image, Rect::new((w - width) / 2.0, top, width, height));
}

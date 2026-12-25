//! Draws both screens from the current state.

use std::sync::Arc;

use crate::app::{
    App, Filter, LibraryState, Menu, Naming, Panel, PlayTool, RITUAL_FULL, Row, SETTINGS, Screen,
    Tab, Tool, View, duration,
};
use crate::art::{Image, Source};
use crate::avatar::TABS;
use crate::geometry::Rect;
use crate::home;
use crate::layout::{self, DONE, ERASE, base, unit};
use crate::music::TRACKS;
use crate::paint::{Align, Painter};
use crate::prefs::Ritual;
use crate::profile;
use crate::rooms;
use crate::scene::{Scene, Wallpaper};
use crate::sheets;
use crate::skin::Skin;
use crate::skin_data as data;
use crate::stage::{self, Piece};
use crate::theme::{Color, NIGHT_INK, NIGHT_MUTED, Theme, ThemeName};
use crate::tween::{mix, phase};
use crate::wave::Waves;

use Align::{Center, Left, Right};

impl App {
    /// Draws one screen into its painter. The painter then holds everything the GPU needs.
    pub fn draw(&mut self, screen: Screen, painter: &mut Painter, now: f64) {
        let (w, h) = self.size(screen);
        painter.begin(w, h);
        match screen {
            Screen::Upper => upper(self, painter, now),
            Screen::Lower => lower(self, painter, now),
        }
        if painter.split == usize::MAX {
            painter.foreground();
        }
        self.pass(screen, painter, now);
        if painter.passage.is_some() && painter.waves.is_none() && painter.scene.is_none() {
            // Around a page that is still growing.
            self.wallpaper(painter, screen, now);
        }
        if self.prefs.show_rate {
            rate(self, painter, screen);
        }
    }

    /// The wallpaper. Both screens show the same moment, so the waves line up.
    fn wallpaper(&mut self, painter: &mut Painter, screen: Screen, now: f64) {
        // Where they stand still, they stand like this.
        let time = if self.prefs.waves && !self.prefs.reduced_motion { now } else { 3.2 };
        let (theme, lower) = (self.prefs.theme, screen == Screen::Lower);
        if self.prefs.wallpaper == Wallpaper::Waves {
            painter.waves = Some(Waves::at(theme, lower, time));
        } else {
            let shade = self.shade(now);
            let scene = Scene::at(self.prefs.wallpaper, theme, shade, lower, time);
            painter.scene = Some(scene);
        }
    }
}

/// How smoothly the screen really runs.
fn rate(app: &App, p: &mut Painter, screen: Screen) {
    let u = if screen == Screen::Upper { base(p.size, screen) } else { layout::lower(app) };
    let (frames, missed) = app.rates[screen as usize];
    let text = format!("{frames} fps, {missed} missed");
    p.above_figures();
    let px = 11.0 * u;
    let wide = p.fonts.width(px.round(), &text) + 16.0 * u;
    let rect = Rect::new(8.0 * u, p.size.1 - 26.0 * u, wide, 18.0 * u);
    p.fill(rect, 9.0 * u, Color::BLACK.alpha(0.72));
    p.text_fit(px, rect, Center, Color::WHITE, &text);
}

// Upper screen ------------------------------------------------------------------------------------

/// The date on the left, and the time and battery on the right.
fn status(app: &App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let (w, _) = p.size;
    let shadow = Color([0.024, 0.094, 0.208, 0.25]);
    let pill = |p: &mut Painter, rect: Rect| {
        p.soft(rect.offset(0.0, 1.16 * u), rect.h / 2.0, 2.6 * u, shadow);
        p.fill(rect, rect.h / 2.0, t.panel);
    };
    // The player, like the account on a console.
    let face = Rect::new(17.0 * u, 7.0 * u, 42.0 * u, 42.0 * u);
    p.soft(face.offset(0.0, 1.6 * u), 21.0 * u, 3.6 * u, shadow);
    p.fill(face, 21.0 * u, if t.name == ThemeName::Light { Color::WHITE } else { t.panel });
    let still = app.prefs.reduced_motion;
    let time = if still { 0.0 } else { now };
    let breath = (time * std::f64::consts::TAU / 3.6).sin() as f32;
    let sway = (time * std::f64::consts::TAU / 1.25).sin() as f32;
    profile::portrait(app, p, face.inset(2.4 * u), app.held(now), (breath, sway));
    if !app.status.date.is_empty() {
        let px = 15.0 * u;
        let long = p.fonts.width(px.round(), &app.status.date);
        let rect = Rect::new(67.0 * u, 10.7 * u, long + 43.0 * u, 27.0 * u);
        pill(p, rect);
        let side = 16.2 * u;
        let icon = Rect::new(rect.x + 9.8 * u, rect.y + (rect.h - side) / 2.0, side, side);
        p.icon(&data::BRAND, icon, t.ink);
        let text = Rect::new(rect.x + 33.0 * u, rect.y, long + 2.0 * u, rect.h);
        p.text_fit(px, text, Left, t.ink, &app.status.date);
    }
    let (time, half) = match app.status.clock.split_once(' ') {
        Some((time, half)) => (time.to_owned(), half.to_owned()),
        None => (app.status.clock.clone(), String::new()),
    };
    let (big, small) = (16.74 * u, 10.9 * u);
    let mut width = p.fonts.width(big.round(), &time) + 19.2 * u;
    if !half.is_empty() {
        width += p.fonts.width(small.round(), &half) + 5.2 * u;
    }
    let level = app.status.battery.map(|level| format!("{level}%"));
    if let Some(level) = &level {
        width += p.fonts.width((13.6 * u).round(), level) + 58.4 * u;
    }
    let rect = Rect::new(w - 21.0 * u - width, 9.3 * u, width, 30.0 * u);
    pill(p, rect);
    let base = rect.y + 20.9 * u;
    let mut x = rect.x + 9.6 * u;
    x += p.text(big, x, base, Left, t.reading, &time) + 5.2 * u;
    if !half.is_empty() {
        x += p.text(small, x, base, Left, t.reading, &half);
    } else {
        x -= 5.2 * u;
    }
    let (Some(level), Some(charge)) = (level, app.status.battery) else { return };
    p.fill(
        Rect::new(x + 12.2 * u, rect.y + 9.0 * u, 1.16 * u, 12.0 * u),
        0.0,
        t.reading.alpha(0.42),
    );
    x += 26.0 * u;
    x += p.text(13.6 * u, x, base - 0.8 * u, Left, t.reading, &level) + 7.0 * u;
    let body = Rect::new(x, rect.y + 8.1 * u, 23.4 * u, 13.8 * u);
    p.stroke(body, 3.9 * u, 1.1 * u, t.reading);
    p.fill(Rect::new(x + 24.0 * u, rect.y + 12.0 * u, 1.6 * u, 6.0 * u), 0.8 * u, t.reading);
    let charge = f32::from(charge.min(100)) / 100.0;
    let color = if charge <= 0.15 && !app.status.charging {
        Color::hex(0xe8503a)
    } else {
        Color::hex(0x16ad76)
    };
    let inside = body.inset(2.2 * u);
    p.fill(Rect::new(inside.x, inside.y, inside.w * charge.max(0.08), inside.h), 1.8 * u, color);
    if app.status.charging {
        // A plus inside the battery.
        let ((cx, cy), long, thin) = (body.center(), 7.0 * u, 1.8 * u);
        for (w, h) in [(long, thin), (thin, long)] {
            p.fill(Rect::new(cx - w / 2.0, cy - h / 2.0, w, h), 0.9 * u, Color::WHITE);
        }
    }
}

/// Text on the wallpaper, with a shadow under it.
fn title(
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

/// The name and the number of games of a folder.
fn folder_caption(
    app: &App,
    p: &mut Painter,
    t: &Theme,
    u: f32,
    index: usize,
    (alpha, dx, dy): (f32, f32, f32),
) {
    let (_, top) = stage::corner(p, u);
    let all = app.filters.get(index) == Some(&Filter::All);
    let name = if all { "Game Library".to_owned() } else { app.filter_label(index) };
    let count = app.closed.get(index).map_or(0, |folder| folder.count).to_string();
    let px = 29.35 * u;
    let name = p.fonts.fit(px.round(), &name, 380.0 * u);
    let long = p.fonts.width(px.round(), &name);
    let digits = p.fonts.width((17.5 * u).round(), &count);
    let pill = 48.0 * u + digits;
    let x = p.size.0 / 2.0 - (long + 13.7 * u + pill) / 2.0 + dx * u;
    let middle = (top + 345.8 + dy) * u;
    title(p, t, px, x, middle + 10.2 * u, Left, alpha, &name);
    let tint = app.folder_color(index);
    let rect = Rect::new(x + long + 13.7 * u, middle - 13.6 * u, pill, 28.8 * u);
    let pale = tint.mix(Color::WHITE, 0.87);
    p.fill(rect.offset(0.0, 1.2 * u), rect.h / 2.0, tint.mix(Color::WHITE, 0.55).alpha(alpha));
    p.fill(rect, rect.h / 2.0, pale.alpha(alpha));
    p.stroke(rect, rect.h / 2.0, 1.2 * u, tint.mix(Color::WHITE, 0.62).alpha(alpha));
    let ink = tint.mix(Color::hex(0x101c2c), 0.52).alpha(alpha);
    let [_, _, cw, ch] = data::CARDS.at;
    let icon = Rect::new(rect.x - 1.4 * u, middle - 14.0 * u, cw * u, ch * u);
    p.icon(&data::CARDS, icon, ink);
    p.text(
        17.5 * u,
        rect.x + rect.w - 10.0 * u,
        middle + 6.4 * u,
        Right,
        ink.mix(Color::hex(0x102437), 0.5).alpha(alpha),
        &count,
    );
}

/// The name of a game with the system below it.
fn game_caption(
    app: &App,
    p: &mut Painter,
    t: &Theme,
    u: f32,
    index: usize,
    (alpha, dx, dy): (f32, f32, f32),
) {
    let name = app.names[index].clone();
    let system = app.games[index].system.clone();
    piece_caption(p, t, u, (alpha, dx, dy), &name, &system);
}

fn piece_caption(
    p: &mut Painter,
    t: &Theme,
    u: f32,
    (alpha, dx, dy): (f32, f32, f32),
    name: &str,
    line: &str,
) {
    let (_, top) = stage::corner(p, u);
    let px = 28.96 * u;
    let name = p.fonts.fit(px.round(), name, p.size.0 - 90.0 * u);
    let x = p.size.0 / 2.0 + dx * u;
    title(p, t, px, x, (top + 344.8 + dy) * u, Center, alpha, &name);
    dashed(p, t, u, x, (top + 372.0 + dy) * u, alpha, line);
}

/// A smaller line between two dashes.
fn dashed(p: &mut Painter, t: &Theme, u: f32, x: f32, y: f32, alpha: f32, text: &str) {
    let px = 16.35 * u;
    let long = title(p, t, px, x, y, Center, alpha, text);
    let [_, _, w, h] = data::DASH.at;
    // The dash ends 85 units into its picture. Its mirror image goes to the right of the text.
    let rect = Rect::new(x - long / 2.0 - 95.8 * u, y - 16.0 * u, w * u, h * u);
    let ink = t.accent.alpha(alpha);
    p.icon(&data::DASH, rect, ink);
    let mut mirror = data::DASH;
    mirror.picture.uv.swap(0, 2);
    p.icon(&mirror, Rect::new(2.0 * x - rect.x - rect.w, rect.y, rect.w, rect.h), ink);
}

/// A button's letter in a circle, and what it does. Returns where the next one starts.
fn hint(p: &mut Painter, u: f32, x: f32, y: f32, colors: [Color; 3], key: &str, text: &str) -> f32 {
    let [disc, letter, ink] = colors;
    let circle = Rect::new(x, y - 9.0 * u, 18.0 * u, 18.0 * u);
    p.fill(circle, 9.0 * u, disc);
    p.text_fit(10.5 * u, circle, Center, letter, key);
    x + 23.0 * u + p.text(12.0 * u, x + 23.0 * u, y + 4.2 * u, Left, ink, text) + 12.0 * u
}

fn upper(app: &mut App, p: &mut Painter, now: f64) {
    let (w, h) = p.size;
    let u = base(p.size, Screen::Upper);
    let t = app.theme();
    if let View::Manual { page, .. } = app.view {
        p.drop_pictures();
        return manual_page(app, p, page, now);
    }
    p.drop_page_art();
    if let Some((index, age)) = app.saver_game(now) {
        p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK);
        stage::build(app, p, u, now);
        p.foreground();
        // Dark at both ends, so nothing stays in one place for long and games don't jump.
        let light = phase(age, 0.0, 1.2) * (1.0 - phase(age, 10.8, 12.0));
        let name = p.fonts.fit((24.0 * u).round(), &app.names[index], w * 0.8);
        p.text(24.0 * u, w / 2.0, h * 0.89, Center, NIGHT_INK, &name);
        p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK.alpha(1.0 - light));
        return;
    }
    app.wallpaper(p, Screen::Upper, now);
    if app.view == View::Playing {
        p.drop_pictures();
        p.foreground();
        status(app, p, &t, u, now);
        let name = app.session_game().map_or("", |index| &app.names[index]);
        let name = p.fonts.fit((28.96 * u).round(), name, w * 0.8);
        title(p, &t, 28.96 * u, w / 2.0, h * 0.5, Center, 1.0, &name);
        dashed(p, &t, u, w / 2.0, h * 0.5 + 27.0 * u, 1.0, "Running in your emulator");
        return;
    }
    // The rings go under the pieces, but the pieces say where they are.
    let scene = stage::build(app, p, u, now);
    let (left, top) = stage::corner(p, u);
    let (size, strength) = scene.ground;
    if size > 0.01 {
        let (gw, gh) = (296.7 * u * size, 33.4 * u * size);
        let (cx, cy) = ((left + 350.55) * u, (top + 281.9) * u);
        let skin: &Skin = home::ground(&t);
        let [dx, dy, sw, sh] = skin.at;
        let by = size * u;
        let rect = Rect::new(cx - gw / 2.0 + dx * by, cy - gh / 2.0 + dy * by, sw * by, sh * by);
        p.skin_in(skin, rect, Color::WHITE.alpha(strength));
    }
    p.foreground();
    if let Some(t) = scene.insert {
        stage::slot(p, u, t, !app.prefs.swap_screens);
    }
    status(app, p, &t, u, now);
    if app.view == View::Paused {
        return paused(app, p, &t, u, scene.caption.0);
    }
    match app.piece {
        Piece::Folder(index) => folder_caption(app, p, &t, u, index, scene.caption),
        Piece::Game(index) if app.panel == Panel::Activity => {
            let (name, facts) = (app.names[index].clone(), app.play_facts(index));
            piece_caption(p, &t, u, scene.caption, &name, &facts);
        }
        Piece::Game(index) => game_caption(app, p, &t, u, index, scene.caption),
        Piece::Avatar => {
            let page = TABS[app.maker].name;
            piece_caption(p, &t, u, scene.caption, app.nickname(), page);
        }
        Piece::Record(track) => {
            let state = if app.hears_music() { "Now playing" } else { "Stopped" };
            let line = format!("{state} · {:02} / {}", track + 1, TRACKS.len());
            piece_caption(p, &t, u, scene.caption, TRACKS[track], &line);
        }
        Piece::Nothing => {
            let (name, text) = if app.library == LibraryState::Scanning {
                ("Looking for games", "This can take a minute for a large library.")
            } else {
                ("Cartigan", "Pick your ROMs folder on the lower screen.")
            };
            let side = 92.0 * u;
            let mark = Rect::new((w - side) / 2.0, h * 0.24, side, side);
            p.icon(&data::BRAND, mark, t.title);
            title(p, &t, 28.96 * u, w / 2.0, h * 0.61, Center, 1.0, name);
            p.text(15.0 * u, w / 2.0, h * 0.61 + 26.0 * u, Center, t.title, text);
        }
    }
}

/// The game is still in the slot, half out of sight.
fn paused(app: &App, p: &mut Painter, t: &Theme, u: f32, alpha: f32) {
    let (w, h) = p.size;
    let Some(index) = app.session_game() else { return };
    let fresh = app.fresh();
    let x = w / 2.0;
    let name = p.fonts.fit((28.96 * u).round(), &app.names[index], w - 90.0 * u);
    title(p, t, 28.96 * u, x, 88.0 * u, Center, alpha, &name);
    dashed(p, t, u, x, 114.0 * u, alpha, if fresh { "Still inserted" } else { "Paused" });
    let note = if fresh {
        "Your device restarted, so the game starts from its title screen. Load your save there."
    } else {
        "Android can close a paused game when memory runs low. Save in your emulator to keep your progress."
    };
    let px = 12.0 * u;
    for (i, line) in p.fonts.wrap(px, note, 190.0 * u, 6).iter().enumerate() {
        let y = h - 128.0 * u + 16.5 * u * i as f32;
        p.text(px, 21.0 * u, y, Left, t.title.alpha(alpha), line);
    }
    let colors = [t.ink, t.panel, t.title].map(|color| color.alpha(alpha));
    let right = w - 190.0 * u;
    let act = if fresh { "Start, hold to eject" } else { "Resume, hold to eject" };
    hint(p, u, right, h - 54.0 * u, colors, "A", act);
    hint(p, u, right, h - 30.0 * u, colors, "B", "Browse your folders");
}

fn page_image(app: &mut App, page: usize) -> Option<Arc<Image>> {
    let uri = app.games[app.subject()?].manual.clone()?;
    // The lower screen is smaller, and a running game needs the memory.
    let small = app.panel != Panel::Closed;
    let max = if small { (1240, 1772) } else { (1400, 2000) };
    let key = format!("large:page:{}:{page}:{uri}", max.0);
    app.art.keep_page(Some(&key));
    app.art.get(&key, || (Source::Page(uri, page), None, max))
}

fn manual_page(app: &mut App, p: &mut Painter, page: usize, now: f64) {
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

// Lower screen ------------------------------------------------------------------------------------

fn lower(app: &mut App, p: &mut Painter, now: f64) {
    let (w, h) = p.size;
    let u = unit(p.size, Screen::Lower);
    let c = layout::lower(app);
    let t = app.theme();
    if app.saver.is_some() {
        return p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK);
    }
    if !matches!(app.panel, Panel::Manual { .. }) {
        p.drop_page_art();
    }
    let menu = match app.panel {
        Panel::Menu(menu) => Some(menu),
        _ => None,
    };
    if rooms::is_room(app.panel) {
        if !matches!(app.panel, Panel::Music | Panel::FolderMusic | Panel::Activity) {
            // The page that opened it stays behind it.
            app.wallpaper(p, Screen::Lower, now);
            home::folders(app, p, &t, c, now);
            home::dock(app, p, &t, c, now);
        }
        p.foreground();
        sheets::draw(app, p, &t, now);
        return toast(app, p, &t, c);
    }
    match app.lower_page() {
        View::Playing if app.panel == Panel::Closed || app.dim(now) >= 1.0 => {
            p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::BLACK);
            now_playing(app, p, &t, u, now);
        }
        _ if app.panel != Panel::Closed && menu.is_none() => {
            p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.panel);
            panel(app, p, &t, u, now);
        }
        View::Tab(tab) => {
            match tab {
                Tab::Home | Tab::Collection | Tab::Apps => {
                    app.wallpaper(p, Screen::Lower, now);
                    match tab {
                        Tab::Home if app.needs_setup() => setup(app, p, &t, u),
                        Tab::Home => {
                            home::folders(app, p, &t, c, now);
                            // What was in the folder goes back into it.
                            home::returning(app, p, &t, c, now);
                        }
                        Tab::Collection => home::games(app, p, &t, c, now),
                        _ => home::apps(app, p, &t, c, now),
                    }
                    if painter_open(p) {
                        p.foreground();
                    }
                    if !app.needs_setup() {
                        home::dock(app, p, &t, c, now);
                    }
                }
                Tab::Search => search(app, p, &t, u, c),
                Tab::Settings => settings(app, p, &t, c, now),
            }
            if let Some(menu) = menu {
                menu_card(app, p, &t, c, menu, now);
            }
        }
        View::Inspect => {
            p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.panel);
            inspect(app, p, &t, u, c);
        }
        View::Manual { page, count } => {
            p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.panel);
            manual_controls(app, p, &t, u, page, count);
        }
        _ => {
            p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.panel);
            now_playing(app, p, &t, u, now);
        }
    }
    if let View::Ritual { start } = app.view {
        if app.prefs.ritual != Ritual::Off && !app.prefs.reduced_motion {
            let t = ((now - start) as f32 / RITUAL_FULL).clamp(0.0, 1.0);
            stage::slot(p, c, t, app.prefs.swap_screens);
        }
    }
    toast(app, p, &t, c);
}

/// A short message near the bottom.
fn toast(app: &App, p: &mut Painter, t: &Theme, c: f32) {
    let (w, h) = p.size;
    if let Some(text) = app.toast().map(str::to_owned) {
        p.above_figures();
        let px = 12.4 * c;
        let lines = p.fonts.wrap(px, &text, w - 90.0 * c, 3);
        let long = lines.iter().map(|line| p.fonts.width(px.round(), line)).fold(0.0, f32::max);
        let height = (11.0 + 15.5 * lines.len() as f32) * c;
        let width = long + 30.0 * c;
        let rect = Rect::new((w - width) / 2.0, h - 66.0 * c - height, width, height);
        let round = (height / 2.0).min(14.0 * c);
        p.soft(rect.offset(0.0, 2.0 * c), round, 8.0 * c, Color::BLACK.alpha(0.3));
        p.fill(rect, round, t.ink);
        for (i, line) in lines.iter().enumerate() {
            let y = rect.y + (17.3 + 15.5 * i as f32) * c;
            p.text(px, w / 2.0, y, Center, t.panel, line);
        }
    }
}

fn painter_open(p: &Painter) -> bool {
    p.split == usize::MAX
}

/// The mark and a title at the top of a sheet.
fn sheet_title(p: &mut Painter, t: &Theme, c: f32, x: f32, y: f32, room: f32, text: &str) {
    let mark = Rect::new(x, y - 9.0 * c, 18.0 * c, 18.0 * c);
    p.icon(&data::BRAND, mark, t.ink);
    let line = Rect::new(x + 26.0 * c, y - 14.0 * c, room, 28.0 * c);
    p.text_fit(19.0 * c, line, Left, t.ink, text);
}

/// A row of a list. The chosen one is filled and says which button uses it.
#[allow(clippy::too_many_arguments)]
fn row_box(c: f32, cell: Rect) -> Rect {
    Rect::new(cell.x + 3.5 * c, cell.y + 2.3 * c, cell.w - 7.0 * c, 46.4 * c)
}

/// The rows of a page, with a frame that glides to the chosen one.
fn rows(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    c: f32,
    page: &layout::Page,
    scroll: f32,
    (dx, dy): (f32, f32),
    (list, chosen): (&[Row], usize),
    now: f64,
) {
    let at = app.pointer(chosen, now);
    let shown = page.range(list.len(), scroll);
    for index in shown.clone() {
        let rect = row_box(c, page.rect(index, scroll).offset(dx, dy));
        p.fill(rect, 12.0 * c, t.row);
    }
    if !list.is_empty() {
        let (from, to) = (page.rect(at as usize, scroll), page.rect(at.ceil() as usize, scroll));
        let cell = Rect { y: mix(from.y, to.y, at.fract()), ..from }.offset(dx, dy);
        let rect = row_box(c, cell);
        p.fill(rect.inset(-3.4 * c), 14.5 * c, t.ink);
        p.fill(rect.inset(-2.4 * c), 13.8 * c, t.panel);
        p.fill(rect, 12.0 * c, t.accent);
    }
    for index in shown {
        // The ink changes when half of the row is covered, so it is never lost on the other color.
        let near = phase(1.0 - (index as f32 - at).abs(), 0.35, 0.65);
        let (label, value) = app.row_text(&list[index]);
        let rect = row_box(c, page.rect(index, scroll).offset(dx, dy));
        row(p, t, c, rect, &label, &value, near, uses(&list[index]));
    }
}

fn row(
    p: &mut Painter,
    t: &Theme,
    c: f32,
    rect: Rect,
    label: &str,
    value: &str,
    near: f32,
    uses: bool,
) {
    let (ink, soft) = (t.ink.mix(t.on_accent, near), t.muted.mix(t.on_accent, near));
    let mut right = rect.x + rect.w - 11.0 * c;
    if uses {
        let badge = Rect::new(right - 21.0 * c, rect.center().1 - 10.5 * c, 21.0 * c, 21.0 * c);
        p.fill(badge.scaled(near.max(0.01)), 10.5 * c, t.on_accent.alpha(near));
        p.text_fit(12.0 * c, badge, Center, t.accent.alpha(near), "A");
        let side = 13.0 * c;
        let arrow = Rect::new(right - side, rect.center().1 - side / 2.0, side, side);
        p.icon(&data::LINE_NEXT, arrow, t.muted.alpha(0.8 * (1.0 - near)));
        right = badge.x - 7.0 * c;
    }
    let left = rect.x + 14.0 * c;
    let long = p.fonts.width((13.0 * c).round(), label).min((right - left) * 0.68);
    p.text_fit(13.0 * c, Rect::new(left, rect.y, long + 2.0, rect.h), Left, ink, label);
    let start = left + long + 12.0 * c;
    let rest = Rect::new(start, rect.y, right - start, rect.h);
    p.text_fit(11.6 * c, rest, Right, soft, value);
}

/// Whether A does something with a row.
fn uses(row: &Row) -> bool {
    !matches!(row, Row::Fact(..))
}

fn settings(app: &mut App, p: &mut Painter, t: &Theme, c: f32, now: f64) {
    let (w, h) = p.size;
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.panel);
    p.foreground();
    let page = layout::settings(app);
    let scroll = app.page_scroll.at(now);
    let list = app.rows();
    let before = p.clip(Rect::new(0.0, page.area.y - 3.0 * c, w, h));
    let slide = app.sheet_shift(now) * 9.0 * c;
    rows(app, p, t, c, &page, scroll, (slide, 0.0), (&list, app.row_selected), now);
    p.unclip(before);
    sheet_title(p, t, c, 11.0 * c, 23.0 * c, 180.0 * c, "Settings");
    let colors = [t.ink, t.panel, t.ink];
    let next = w - 62.0 * c;
    hint(p, c, next, 23.0 * c, colors, "B", "Back");
    hint(p, c, next - 86.0 * c, 23.0 * c, colors, "R", "Groups");
    let bar = Rect::new(11.0 * c, 45.0 * c, w - 22.0 * c, 42.0 * c);
    p.fill(bar, 14.0 * c, t.edge.mix(t.panel, 0.65));
    p.fill(bar.inset(c), 13.0 * c, t.row);
    for (index, (name, _)) in SETTINGS.iter().enumerate() {
        let tab = layout::group(app, index);
        let ink = if index == app.settings_tab {
            p.fill(tab, 11.0 * c, t.ink);
            t.panel
        } else {
            t.ink
        };
        p.text_fit(12.4 * c, tab, Center, ink, name);
    }
    let label = SETTINGS[app.settings_tab].1;
    let long = p.text(12.4 * c, 14.0 * c, 107.5 * c, Left, t.muted, label);
    let line = 14.0 * c + long + 9.0 * c;
    p.fill(Rect::new(line, 103.0 * c, w - 14.0 * c - line, c), 0.0, t.edge.mix(t.panel, 0.65));
}

/// A card with a short list, over the page that opened it.
fn menu_card(app: &mut App, p: &mut Painter, t: &Theme, c: f32, menu: Menu, now: f64) {
    let (w, h) = p.size;
    let away = app.sheet_shift(now);
    let dim = Color::hex(0x141f3a).alpha(0.68 * (1.0 - away));
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, dim);
    let lift = 34.0 * c * away;
    let card = layout::card(app, menu).offset(0.0, lift);
    p.soft(card.offset(0.0, 4.0 * c), 20.0 * c, 14.0 * c, Color::BLACK.alpha(0.3));
    p.fill(card.inset(-c), 21.0 * c, t.edge);
    p.fill(card, 20.0 * c, t.panel);
    let (name, text) = app.menu_title(menu);
    sheet_title(p, t, c, card.x + 13.0 * c, card.y + 23.0 * c, card.w - 60.0 * c, &name);
    let line = Rect::new(card.x + 13.0 * c, card.y + 42.0 * c, card.w - 26.0 * c, 20.0 * c);
    p.text_fit(12.4 * c, line, Left, t.muted, &text);
    let page = layout::menu(app, menu);
    let scroll = app.page_scroll.at(now);
    let list = app.menu_rows(menu);
    // The rows can be cut by the card, but never its round corners.
    let inside = Rect::new(card.x, card.y + 67.0 * c, card.w, card.h - 73.0 * c);
    let before = p.clip(inside);
    rows(app, p, t, c, &page, scroll, (0.0, lift), (&list, app.panel_row), now);
    p.unclip(before);
}

fn search(app: &App, p: &mut Painter, t: &Theme, u: f32, c: f32) {
    let (w, h) = p.size;
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, t.panel);
    p.foreground();
    sheet_title(p, t, c, 13.0 * c, 23.0 * c, 220.0 * c, "Search");
    hint(p, c, w - 62.0 * c, 23.0 * c, [t.ink, t.panel, t.ink], "B", "Back");
    let field = Rect::new(20.0 * u, 70.0 * u, w - 40.0 * u, 58.0 * u);
    text_field(p, t, u, field, &app.query, "Type part of a title");
    if !app.query.is_empty() {
        let count = match app.shown_count() {
            0 => "No games found".to_owned(),
            1 => app.game_name().to_owned(),
            count => format!("{count} games, starting with {}", app.game_name()),
        };
        let line = Rect::new(22.0 * u, 132.0 * u, w - 44.0 * u, 26.0 * u);
        p.text_fit(17.0 * u, line, Left, t.muted, &count);
    }
    keyboard(app, p, t, u, "Show", true);
}

#[allow(clippy::too_many_arguments)]
/// A button on a sheet. The main one has the accent color.
fn button(
    p: &mut Painter,
    t: &Theme,
    u: f32,
    rect: Rect,
    icon: Option<&Skin>,
    label: &str,
    focused: bool,
    primary: bool,
) {
    let round = 17.0 * u;
    let (fill, ink) = if primary { (t.accent, t.on_accent) } else { (t.row, t.ink) };
    if focused {
        p.fill(rect.inset(-5.0 * u), round + 5.0 * u, t.ink);
        p.fill(rect.inset(-3.4 * u), round + 3.4 * u, t.panel);
    }
    let lip = if primary { t.accent.mix(Color::BLACK, 0.25) } else { t.edge };
    p.fill(rect.offset(0.0, 2.6 * u), round, lip);
    p.fill(rect, round, fill);
    if !primary {
        p.stroke(rect, round, 1.3 * u, t.edge.alpha(0.6));
    }
    let (px, inside) = (18.0 * u, rect.inset(10.0 * u));
    let Some(icon) = icon else { return p.text_fit(px, inside, Center, ink, label) };
    let side = 24.0 * u;
    let room = inside.w - side - 8.0 * u;
    let long = p.fonts.width(px.round(), label).min(room);
    let left = inside.x + (room - long) / 2.0;
    p.icon(icon, Rect::new(left, rect.center().1 - side / 2.0, side, side), ink);
    let line = Rect::new(left + side + 8.0 * u, inside.y, long + 2.0, inside.h);
    p.text_fit(px, line, Left, ink, label);
}

fn setup(app: &App, p: &mut Painter, t: &Theme, u: f32) {
    let (w, h) = p.size;
    let sheet = Rect::new(34.0 * u, h * 0.07, w - 68.0 * u, h * 0.82);
    p.foreground();
    p.fill(sheet.inset(-1.6 * u), 33.0 * u, t.edge);
    p.fill(sheet, 32.0 * u, t.panel);
    if app.library == LibraryState::Scanning {
        p.text(28.0 * u, w / 2.0, h * 0.44, Center, t.ink, "Looking for games");
        return;
    }
    p.text(32.0 * u, w / 2.0, h * 0.2, Center, t.ink, "Set up your collection");
    let text = "Cartigan reads your folders and never changes them. Add the ES-DE folder too if you want your covers, titles and manuals.";
    for (i, line) in p.fonts.wrap(18.0 * u, text, w - 140.0 * u, 5).iter().enumerate() {
        p.text(18.0 * u, w / 2.0, h * 0.2 + (32.0 + 25.0 * i as f32) * u, Center, t.muted, line);
    }
    for (index, label) in ["Choose ROMs folder", "Choose ES-DE folder"].iter().enumerate() {
        let focused = app.setup_selected == index;
        button(
            p,
            t,
            u,
            layout::setup(app, index),
            Some(&data::LINE_FOLDER),
            label,
            focused,
            index == 0,
        );
    }
}

/// A page over the lower screen, with its buttons below it.
fn panel(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let area = layout::panel_area(app);
    let name = app.subject().map(|index| app.names[index].clone());
    if name.is_none() && app.panel != Panel::Name {
        return;
    }
    let name = name.unwrap_or_default();
    p.fill(area, 0.0, t.panel);
    let left = 24.0 * u;
    let title = |p: &mut Painter, text: &str| {
        let text = p.fonts.fit(27.0 * u, text, area.w - 2.0 * left - 38.0 * u);
        p.icon(&data::BRAND, Rect::new(left, 19.0 * u, 27.0 * u, 27.0 * u), t.ink);
        p.text(27.0 * u, left + 38.0 * u, 42.0 * u, Left, t.ink, &text);
    };
    match app.panel {
        Panel::Closed
        | Panel::Menu(_)
        | Panel::Passport
        | Panel::Music
        | Panel::Studio
        | Panel::Covers
        | Panel::FolderMusic
        | Panel::Activity => {}
        Panel::Manual { page, count } => {
            p.fill(area, 0.0, Color::hex(0x101114));
            if let Some(image) = page_image(app, page) {
                let aspect = image.height as f32 / image.width as f32;
                let width = if aspect < 0.8 { (area.h / aspect).min(area.w) } else { area.w };
                let height = width * aspect;
                app.page_overflow = (height - area.h).max(0.0);
                let scroll = app.page_scroll.at(now) * app.page_overflow;
                let top = if height <= area.h { (area.h - height) / 2.0 } else { -scroll };
                p.page(&image, Rect::new((area.w - width) / 2.0, top, width, height));
            } else {
                let (x, y) = area.center();
                p.text(20.0 * u, x, y, Center, NIGHT_MUTED, "Opening page");
            }
            let place = format!("{} of {count}", page + 1);
            let width = p.fonts.width((17.0 * u).round(), &place) + 24.0 * u;
            let tag = Rect::new(area.w - width - 12.0 * u, 12.0 * u, width, 32.0 * u);
            p.fill(tag, 16.0 * u, Color::BLACK.alpha(0.75));
            p.text_fit(17.0 * u, tag, Center, NIGHT_INK, &place);
        }
        Panel::Notes { writing } => {
            title(p, &name);
            let top = 58.0 * u;
            let bottom =
                if writing { layout::key(app, 0, 0).y - 8.0 * u } else { area.h - 8.0 * u };
            let paper = Rect::new(16.0 * u, top, area.w - 32.0 * u, bottom - top);
            p.fill(paper, 10.0 * u, t.row);
            let (px, step) = (19.0 * u, 26.0 * u);
            let inside = paper.inset(14.0 * u);
            let mut lines = Vec::new();
            for line in app.note().split('\n') {
                let before = lines.len();
                lines.extend(p.fonts.wrap(px, line, inside.w, 500));
                if lines.len() == before {
                    lines.push(String::new());
                }
            }
            let fits = (inside.h / step).max(1.0).floor();
            let extra = (lines.len() as f32 - fits).max(0.0);
            // While writing, the end stays in view.
            app.page_overflow = extra * step;
            let scroll = if writing { extra } else { app.page_scroll.at(now) * extra };
            let before = p.clip(inside.inset(-4.0 * u));
            for (index, line) in lines.iter().enumerate() {
                let y = inside.y + 19.0 * u + (index as f32 - scroll) * step;
                if y > paper.y - step && y < paper.y + paper.h + step {
                    p.text(px, inside.x, y, Left, t.ink, line);
                }
            }
            if writing {
                let last = lines.len() - 1;
                // Spaces at the end count for the caret although they print nothing.
                let spaces = app.note().len() - app.note().trim_end_matches(' ').len();
                let gap = p.fonts.advance(px, ' ') * spaces as f32;
                let x = p.fonts.width(px.round(), &lines[last]) + gap;
                let y = inside.y + (last as f32 - scroll) * step;
                let caret = Rect::new(inside.x + x.min(inside.w) + 2.0 * u, y, 2.0 * u, 24.0 * u);
                p.fill(caret, 0.0, t.accent);
            }
            p.unclip(before);
            if writing {
                keyboard(app, p, t, u, "New line", false);
            }
        }
        Panel::Shelves => {
            title(p, &format!("Shelves for {name}"));
            let page = layout::shelves(app);
            let scroll = app.page_scroll.at(now);
            let before = p.clip(page.area.inset(-6.0 * u));
            for index in page.range(app.shelf_rows(), scroll) {
                let rect = page.rect(index, scroll).inset(3.0 * u);
                p.fill(rect, 12.0 * u, t.row);
                if index == app.panel_row {
                    p.stroke(rect.inset(-u), 11.0 * u, 3.5 * u, t.accent);
                }
                let inside = rect.inset(14.0 * u);
                let shelf = app.prefs.shelves.iter().nth(index);
                let label = shelf.map_or("New shelf", |(label, _)| label);
                let count = shelf.map_or(0, |(_, games)| games.len());
                let name = Rect::new(inside.x, inside.y, inside.w * 0.65, inside.h);
                p.text_fit(18.0 * u, name, Left, t.ink, label);
                let rest = Rect::new(name.x + name.w, inside.y, inside.w - name.w, inside.h);
                let (value, color) = match (shelf.is_some(), app.on_shelf(label), count) {
                    (false, ..) => ("Name it".to_owned(), t.muted),
                    (_, true, _) => ("On this shelf".to_owned(), t.accent.mix(t.ink, 0.35)),
                    (_, _, 1) => ("1 game".to_owned(), t.muted),
                    (_, _, count) => (format!("{count} games"), t.muted),
                };
                p.text_fit(18.0 * u, rest, Right, color, &value);
            }
            p.unclip(before);
        }
        Panel::Name => {
            let (heading, hint, done) = match app.naming {
                Naming::Shelf => ("Name the new shelf", "For example Couch games", "Save"),
                Naming::Folder => ("Rename the folder", "Leave empty for the usual name", "Save"),
                Naming::Nickname => ("Nickname", "Player", "Save"),
                Naming::Color => ("Custom color", "Such as 359ACC", "Save"),
                Naming::User => ("RetroAchievements name", "Your username there", "Next"),
                Naming::Key => ("Web API key", "From your settings on the website", "Sign in"),
            };
            title(p, heading);
            let field = Rect::new(20.0 * u, 70.0 * u, area.w - 40.0 * u, 60.0 * u);
            text_field(p, t, u, field, &app.draft, hint);
            let note = match app.naming {
                Naming::User => "Only retroachievements.org is asked, and only for this account.",
                Naming::Key => "It stays on this device and is never part of a backup.",
                _ => "",
            };
            let line = Rect::new(24.0 * u, 134.0 * u, area.w - 48.0 * u, 22.0 * u);
            p.text_fit(16.0 * u, line, Left, t.muted, note);
            keyboard(app, p, t, u, done, true);
        }
    }
    for (index, label) in app.bar().iter().enumerate() {
        let rect = layout::bar(app, index).inset(8.0 * u);
        button(p, t, u, rect.offset(0.0, -2.0 * u), None, label, false, false);
    }
}

fn text_field(p: &mut Painter, t: &Theme, u: f32, field: Rect, text: &str, hint: &str) {
    p.fill(field, 12.0 * u, t.row);
    p.stroke(field, 12.0 * u, 2.0 * u, t.edge);
    let inside = field.inset(16.0 * u);
    if text.is_empty() {
        return p.text_fit(22.0 * u, inside, Left, t.muted, hint);
    }
    p.text_fit(22.0 * u, inside, Left, t.ink, text);
    let caret = p.fonts.width((22.0 * u).round(), text).min(inside.w);
    p.fill(Rect::new(inside.x + caret + 3.0 * u, inside.y, 2.0 * u, inside.h), 0.0, t.accent);
}

/// The on-screen keyboard. `done` names its last key, which stands out if `finishes` is set.
fn keyboard(app: &App, p: &mut Painter, t: &Theme, u: f32, done: &str, finishes: bool) {
    let exact = app.panel == Panel::Name && matches!(app.naming, Naming::User | Naming::Key);
    for (row, keys) in layout::keys(app).iter().enumerate() {
        for (column, key) in keys.chars().enumerate() {
            let rect = layout::key(app, row, column);
            let bright = key == DONE && finishes;
            p.fill(rect.offset(0.0, 2.0 * u), 9.0 * u, t.edge);
            p.fill(rect, 9.0 * u, if bright { t.accent } else { t.row });
            if app.key == (row, column) {
                p.stroke(rect.inset(-3.5 * u), 12.0 * u, 3.0 * u, t.ink);
            }
            let label = match key {
                ' ' => "Space".to_owned(),
                ERASE => "Delete".to_owned(),
                DONE => done.to_owned(),
                // An account name or key has to be exact, so the keys show what they type.
                key if exact && !app.capitals => key.to_string(),
                key => key.to_uppercase().to_string(),
            };
            let size = if row == 4 { 18.0 } else { 22.0 };
            let ink = if bright { t.on_accent } else { t.ink };
            p.text_fit(size * u, rect, Center, ink, &label);
        }
    }
}

fn inspect(app: &App, p: &mut Painter, t: &Theme, u: f32, c: f32) {
    let (w, _) = p.size;
    let Some(game) = app.game() else { return };
    sheet_title(p, t, c, 13.0 * c, 23.0 * c, w - 115.0 * c, app.game_name());
    hint(p, c, w - 62.0 * c, 23.0 * c, [t.ink, t.panel, t.ink], "B", "Back");
    let mut y = 82.0 * u;
    let year = game.release_date.as_deref().and_then(|date| date.get(..4)).filter(|y| *y != "0000");
    let maker = match (&game.developer, year) {
        (Some(maker), Some(year)) => Some(format!("{maker}, {year}")),
        (Some(maker), None) => Some(maker.clone()),
        (None, year) => year.map(str::to_owned),
    };
    if let Some(maker) = maker {
        p.text_fit(
            18.0 * u,
            Rect::new(24.0 * u, y - 12.0 * u, w - 48.0 * u, 24.0 * u),
            Left,
            t.muted,
            &maker,
        );
        y += 30.0 * u;
    }
    let tools = app.tools();
    let bottom = layout::tool(app, 0).y;
    let lines = ((bottom - y - 6.0 * u) / (24.0 * u)).max(1.0) as usize;
    let text =
        game.description.as_deref().unwrap_or("Drag on either screen to turn the game around.");
    for line in p.fonts.wrap(17.0 * u, text, w - 48.0 * u, lines) {
        p.text(17.0 * u, 24.0 * u, y + 6.0 * u, Left, t.ink, &line);
        y += 24.0 * u;
    }
    for (index, tool) in tools.iter().enumerate() {
        button(
            p,
            t,
            u,
            layout::tool(app, index),
            Some(match tool {
                Tool::Play => &data::LINE_PLAY,
                Tool::Flip => &data::LINE_FLIP,
                Tool::Finish => &data::LINE_PALETTE,
                Tool::Favorite => &data::LINE_FAVORITE,
                Tool::Shelves => &data::LINE_FOLDER,
                Tool::Notes => &data::LINE_NOTE,
                Tool::Manual => &data::LINE_MEDIA,
            }),
            &app.tool_label(*tool),
            index == app.tool_selected,
            *tool == Tool::Play,
        );
    }
}

fn manual_controls(app: &App, p: &mut Painter, t: &Theme, u: f32, page: usize, count: usize) {
    let (w, h) = p.size;
    let title = p.fonts.fit(30.0 * u, app.game_name(), w - 48.0 * u);
    p.text(30.0 * u, w / 2.0, h * 0.34, Center, t.ink, &title);
    let place = format!("Page {} of {count}", page + 1);
    p.text(21.0 * u, w / 2.0, h * 0.34 + 42.0 * u, Center, t.muted, &place);
    p.text(17.0 * u, w / 2.0, h * 0.34 + 78.0 * u, Center, t.muted, "Up and Down scroll the page");
    for (index, label) in ["Previous", "Close", "Next"].iter().enumerate() {
        button(p, t, u, layout::manual_tool(app, index), None, label, false, index == 2);
    }
}

fn now_playing(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let (w, h) = p.size;
    let paused = app.view == View::Paused;
    // The panel is black during a game and has the theme's color while it is paused.
    let (ink, muted) = if paused { (t.ink, t.muted) } else { (NIGHT_INK, NIGHT_MUTED) };
    let accent = if paused { t.accent.mix(t.ink, 0.2) } else { t.accent.mix(NIGHT_INK, 0.2) };
    let seconds = app.session_seconds(now) as u64;
    if app.dim(now) >= 1.0 {
        if app.prefs.black_when_dim {
            return;
        }
        // Only a faint clock, moved every minute so it can't burn in.
        let step = (seconds / 60 % 9) as f32;
        let x = w * (0.3 + 0.05 * step);
        let y = h * (0.35 + 0.04 * (step * 4.0 % 9.0));
        p.text(44.0 * u, x, y, Center, Color::WHITE.alpha(0.22), &app.status.clock);
        return;
    }
    let Some(index) = app.session_game() else { return };
    let cover = app.cover(index, false);
    let key = format!("small:{}", app.games[index].id);
    let art = Rect::new(24.0 * u, 28.0 * u, 210.0 * u, 270.0 * u);
    p.fill(art, 14.0 * u, t.edge);
    p.art(&key, cover.as_ref(), art.inset(3.0 * u), 12.0 * u, 1.0);
    let x = art.x + art.w + 26.0 * u;
    let room = w - x - 24.0 * u;
    let mut y = 62.0 * u;
    for line in p.fonts.wrap(31.0 * u, &app.names[index], room, 3) {
        p.text(31.0 * u, x, y, Left, ink, &line);
        y += 36.0 * u;
    }
    p.text(18.0 * u, x, y, Left, muted, &app.games[index].system);
    let clock = if seconds >= 3600 {
        format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    };
    p.text(60.0 * u, x, 262.0 * u, Left, accent, &clock);
    let total = app.prefs.play_seconds.get(&app.games[index].id).copied().unwrap_or(0)
        + app.prefs.session.as_ref().map_or(0, |s| seconds - s.played as u64);
    let total = duration(total)
        .map_or("This session".to_owned(), |time| format!("This session, {time} in all"));
    p.text_fit(18.0 * u, Rect::new(x, 270.0 * u, room, 28.0 * u), Left, muted, &total);
    p.text(22.0 * u, 24.0 * u, 352.0 * u, Left, muted, &app.status.clock);
    if paused {
        let state = if app.fresh() { "Starts from the beginning" } else { "Paused" };
        p.text(22.0 * u, w - 24.0 * u, 352.0 * u, Right, ink, state);
    }
    let main = if paused { PlayTool::Resume } else { PlayTool::Eject };
    for (index, tool) in app.play_tools().iter().enumerate() {
        let (icon, label) = match tool {
            PlayTool::Resume if app.fresh() => (&data::LINE_PLAY, "Start"),
            PlayTool::Resume => (&data::LINE_PLAY, "Resume"),
            PlayTool::Manual => (&data::LINE_MEDIA, "Manual"),
            PlayTool::Notes => (&data::LINE_NOTE, "Notes"),
            PlayTool::Browse => (&data::LINE_FOLDER, "Browse"),
            PlayTool::VolumeDown => (&data::LINE_VOLUME_DOWN, "Down"),
            PlayTool::VolumeUp => (&data::LINE_VOLUME_UP, "Up"),
            PlayTool::Dim => (&data::LINE_MOON, "Dim"),
            PlayTool::Eject => (&data::LINE_EJECT, "Eject"),
        };
        button(
            p,
            t,
            u,
            layout::play_tool(app, index),
            Some(icon),
            label,
            app.play_selected == index,
            *tool == main,
        );
    }
}

//! Draws both screens from the current state.

use crate::app::{App, Filter, LibraryState, PlayTool, RITUAL_FULL, Screen, Tab, Tool, View};
use crate::art::Source;
use crate::geometry::Rect;
use crate::layout::{self, DONE, ERASE, KEYS, Page, unit};
use crate::media::{Form, finish, media};
use crate::paint::{Align, Painter};
use crate::prefs::Arrangement;
use crate::stage;
use crate::text::Face;
use crate::theme::{CASE_INK, CASE_MUTED, Color, Theme};
use crate::tween::phase;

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
    }
}

/// "2 h 5 min", or `None` for less than a minute.
pub fn duration(seconds: u64) -> Option<String> {
    match (seconds / 3600, seconds / 60 % 60) {
        (0, 0) => None,
        (0, minutes) => Some(format!("{minutes} min")),
        (hours, 0) => Some(format!("{hours} h")),
        (hours, minutes) => Some(format!("{hours} h {minutes} min")),
    }
}

// Upper screen ------------------------------------------------------------------------------------

/// The inside of the display case: a felt wall, a shelf and spotlights from above.
fn cabinet(p: &mut Painter, t: &Theme, u: f32, tint: Option<Color>, focus: f32) {
    let (w, h) = p.size;
    let shelf = h * 0.8;
    p.gradient(Rect::new(0.0, 0.0, w, shelf), 0.0, t.wall.mix(Color::BLACK, 0.55), t.wall);
    p.gradient(
        Rect::new(0.0, shelf, w, h - shelf),
        0.0,
        t.wall.mix(Color::BLACK, 0.35),
        t.wall.mix(Color::BLACK, 0.75),
    );
    let light = Color::hex(0xffe9bf).mix(tint.unwrap_or(Color::hex(0xffe9bf)), 0.45);
    // Two lamps overlap on the wall behind the game.
    for (x, lean, strength) in [(focus - 0.09, -1.0, 0.3), (focus + 0.1, 1.0, 0.24)] {
        let pool = Rect::new(w * x - 190.0 * u, h * 0.42 - 230.0 * u, 380.0 * u, 460.0 * u);
        p.soft(pool, 190.0 * u, 230.0 * u, light.alpha(strength));
        for spread in [-0.16, 0.0, 0.16] {
            // Turned around the lamp, not around the middle of the beam.
            let tilt: f32 = spread - 0.05 * lean;
            let (length, half) = (560.0 * u, 30.0 * u);
            let (cx, cy) = (w * x - tilt.sin() * length / 2.0, tilt.cos() * length / 2.0);
            let beam = Rect::new(cx - half, cy - length / 2.0, 2.0 * half, length);
            p.beam(beam, 46.0 * u, tilt, light.alpha(0.13));
        }
        let lamp = Rect::new(w * x - 46.0 * u, -10.0 * u, 92.0 * u, 16.0 * u);
        p.soft(lamp.offset(0.0, 6.0 * u), 8.0 * u, 34.0 * u, light.alpha(0.55));
        p.fill(lamp, 5.0 * u, Color::hex(0xfff6df));
    }
    // Light on the shelf, and its polished front edge.
    p.soft(
        Rect::new(w * focus - 330.0 * u, shelf + 8.0 * u, 660.0 * u, 50.0 * u),
        25.0 * u,
        90.0 * u,
        light.alpha(0.28),
    );
    p.fill(Rect::new(0.0, shelf, w, 1.5 * u), 0.0, light.alpha(0.3));
}

fn status(app: &App, p: &mut Painter, u: f32) {
    let (w, _) = p.size;
    let mut right = w - 48.0 * u;
    if let Some(level) = app.status.battery {
        let body = Rect::new(right - 40.0 * u, 35.0 * u, 36.0 * u, 18.0 * u);
        p.stroke(body, 5.0 * u, 2.0 * u, CASE_INK);
        p.fill(Rect::new(right - 3.0 * u, 40.0 * u, 3.0 * u, 8.0 * u), 1.0 * u, CASE_INK);
        let level = f32::from(level.min(100)) / 100.0;
        let color = if app.status.charging {
            Color::hex(0x7fd694)
        } else if level <= 0.15 {
            Color::hex(0xff7a5c)
        } else {
            CASE_INK
        };
        let inside = body.inset(4.0 * u);
        p.fill(Rect::new(inside.x, inside.y, inside.w * level, inside.h), 2.0 * u, color);
        right -= 54.0 * u;
        let text = format!("{}%", app.status.battery.unwrap_or(0));
        right -= p.text(Face::Body, 22.0 * u, right, 52.0 * u, Right, CASE_MUTED, &text) + 24.0 * u;
    }
    p.text(Face::Body, 22.0 * u, right, 52.0 * u, Right, CASE_INK, &app.status.clock);
}

fn hint(p: &mut Painter, u: f32, x: f32, y: f32, key: &str, text: &str) -> f32 {
    p.stroke(Rect::new(x, y - 22.0 * u, 30.0 * u, 30.0 * u), 15.0 * u, 2.0 * u, CASE_MUTED);
    p.text(Face::Body, 18.0 * u, x + 15.0 * u, y - 0.5 * u, Center, CASE_INK, key);
    x + 40.0 * u + p.text(Face::Body, 20.0 * u, x + 40.0 * u, y, Left, CASE_MUTED, text) + 30.0 * u
}

fn upper(app: &mut App, p: &mut Painter, now: f64) {
    let (w, h) = p.size;
    let u = unit(p.size, Screen::Upper);
    let t = app.theme();
    if let View::Manual { page, .. } = app.view {
        return manual_page(app, p, page, now);
    }
    // Models are collected first because the cover lights the room.
    let tint = stage::build(app, p, now);
    let in_ritual = matches!(app.view, View::Ritual { .. });
    let focus = if in_ritual { 0.5 } else { 0.72 };
    cabinet(p, &t, u, tint, focus);
    if !p.models.is_empty() && !in_ritual {
        let shadow = Rect::new(w * 0.6, h * 0.84, w * 0.3, 20.0 * u);
        p.soft(shadow, 10.0 * u, 44.0 * u, Color::BLACK.alpha(0.6));
    }
    p.foreground();

    let left = 64.0 * u;
    match app.view {
        View::Ritual { start } => {
            let time = (now - start) as f32;
            p.text(
                Face::Body,
                20.0 * u,
                w - 48.0 * u,
                52.0 * u,
                Right,
                CASE_MUTED,
                "Press any button to skip, B to go back",
            );
            p.fill(
                Rect::new(0.0, 0.0, w, h),
                0.0,
                Color::BLACK.alpha(phase(time, RITUAL_FULL - 0.45, RITUAL_FULL)),
            );
            return;
        }
        View::Paused => {
            status(app, p, u);
            let Some(index) = app.session_game() else { return };
            let name = app.names[index].clone();
            let mut y = h * 0.4;
            p.text(
                Face::Body,
                24.0 * u,
                left,
                y - 78.0 * u,
                Left,
                t.accent.mix(CASE_INK, 0.35),
                "Paused, still inserted",
            );
            for line in p.fonts.wrap(Face::Label, 76.0 * u, &name, 500.0 * u, 3) {
                p.text(Face::Label, 76.0 * u, left, y, Left, CASE_INK, &line);
                y += 72.0 * u;
            }
            let note = "Android can close a paused game when memory runs low. Save in your emulator to keep your progress.";
            for line in p.fonts.wrap(Face::Body, 22.0 * u, note, 480.0 * u, 3) {
                p.text(Face::Body, 22.0 * u, left, y - 24.0 * u, Left, CASE_MUTED, &line);
                y += 30.0 * u;
            }
            let base = h - 40.0 * u;
            let next = hint(p, u, left, base, "A", "Resume, hold to eject");
            hint(p, u, next, base, "B", "Browse");
            return;
        }
        View::Playing => {
            let name = app.game_name().to_owned();
            p.text(
                Face::Label,
                64.0 * u,
                w / 2.0,
                h * 0.46,
                Center,
                CASE_INK,
                &p.fonts.fit(Face::Label, 64.0 * u, &name, w * 0.8),
            );
            p.text(
                Face::Body,
                24.0 * u,
                w / 2.0,
                h * 0.46 + 52.0 * u,
                Center,
                CASE_MUTED,
                "Running in your emulator",
            );
            return;
        }
        _ => {}
    }
    status(app, p, u);
    let Some(game) = app.game().cloned() else {
        let (title, text) = match (app.library, app.games().is_empty()) {
            (LibraryState::Scanning, _) => (
                "Unpacking your collection",
                "Reading your ROM folders. This can take a minute for a large library.",
            ),
            (_, true) => {
                ("Your case is empty", "Pick your ROMs folder on the lower screen to fill it.")
            }
            _ => ("Nothing here", "No games match. Pick another group on the lower screen."),
        };
        p.text(Face::Label, 78.0 * u, left, h * 0.46, Left, CASE_INK, title);
        for (i, line) in p.fonts.wrap(Face::Body, 26.0 * u, text, 520.0 * u, 3).iter().enumerate() {
            p.text(
                Face::Body,
                26.0 * u,
                left,
                h * 0.46 + (50.0 + 34.0 * i as f32) * u,
                Left,
                CASE_MUTED,
                line,
            );
        }
        return;
    };

    // The nameplate: system, title, and what is known about the game.
    let room = 500.0 * u;
    let name = app.game_name().to_owned();
    let mut size = 88.0 * u;
    let mut lines = p.fonts.wrap(Face::Label, size, &name, room, 3);
    if lines.len() > 2 {
        size = 62.0 * u;
        lines = p.fonts.wrap(Face::Label, size, &name, room, 3);
    }
    let mut facts = Vec::new();
    if app.is_favorite(&game.id) {
        facts.push("A favorite of yours".to_owned());
    }
    facts.extend(game.genre.clone());
    let played = app.prefs.play_seconds.get(&game.id).copied().and_then(duration);
    facts.extend(played.map(|time| format!("Played for {time}")));
    let beat = game.time_to_beat_minutes.and_then(|minutes| {
        duration(if minutes >= 120 { minutes / 60 * 3600 } else { minutes * 60 })
    });
    facts.extend(beat.map(|time| format!("Takes about {time} to finish")));
    facts.extend(game.disc_count.map(|count| format!("{count} discs")));
    facts.truncate(4);
    let block = lines.len() as f32 * size * 0.95 + facts.len() as f32 * 34.0 * u;
    let mut y = (h * 0.44 - block / 2.0).max(120.0 * u);
    p.text_fit(
        Face::Body,
        24.0 * u,
        Rect::new(left, y - 44.0 * u, room, 30.0 * u),
        Left,
        t.accent.mix(CASE_INK, 0.35),
        &game.system,
    );
    y += size * 0.78;
    for line in &lines {
        p.text(Face::Label, size, left, y, Left, CASE_INK, line);
        y += size * 0.95;
    }
    y -= size * 0.78 - 26.0 * u;
    for fact in &facts {
        p.text_fit(
            Face::Body,
            23.0 * u,
            Rect::new(left, y - 16.0 * u, room, 32.0 * u),
            Left,
            CASE_MUTED,
            fact,
        );
        y += 34.0 * u;
    }
    let base = h - 40.0 * u;
    match app.view {
        View::Inspect => {
            let next = hint(
                p,
                u,
                left,
                base,
                "Y",
                if app.open.target() > 0.5 { "Close case" } else { "Open case" },
            );
            let next = hint(p, u, next, base, "R", "Turn");
            hint(p, u, next, base, "B", "Put back");
        }
        View::Tab(Tab::Collection) => {
            let next = hint(p, u, left, base, "A", "Play");
            let next = hint(p, u, next, base, "Y", "Take out");
            hint(p, u, next, base, "X", "Favorite");
        }
        _ => {}
    }
}

fn manual_page(app: &mut App, p: &mut Painter, page: usize, now: f64) {
    let (w, h) = p.size;
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, Color::hex(0x101114));
    p.foreground();
    let Some(uri) = app.game().and_then(|game| game.manual.clone()) else { return };
    let key = format!("large:page:{page}:{uri}");
    let image = app.art.get(&key, || (Source::Page(uri, page), None, (1400, 2000)));
    let u = unit(p.size, Screen::Upper);
    let Some(image) = image else {
        p.text(Face::Body, 26.0 * u, w / 2.0, h / 2.0, Center, CASE_MUTED, "Opening page");
        return;
    };
    // Wide pages fit whole. Tall pages are readable at two thirds of the width, and scroll.
    let aspect = image.height as f32 / image.width as f32;
    let width = if aspect < 0.8 { (h / aspect).min(w) } else { w * 0.66 };
    let height = width * aspect;
    let scroll = app.page_scroll.at(now) * (height - h).max(0.0);
    let top = if height <= h { (h - height) / 2.0 } else { -scroll };
    p.page(&image, Rect::new((w - width) / 2.0, top, width, height));
}

// Lower screen ------------------------------------------------------------------------------------

fn lower(app: &mut App, p: &mut Painter, now: f64) {
    let (w, h) = p.size;
    let u = unit(p.size, Screen::Lower);
    let t = app.theme();
    let playing = app.view == View::Playing;
    let wall = if playing { Color::BLACK } else { t.tray };
    p.fill(Rect::new(0.0, 0.0, w, h), 0.0, wall);
    match app.view {
        View::Tab(tab) => {
            match tab {
                Tab::Collection if app.games().is_empty() => setup(app, p, &t, u),
                Tab::Collection => collection(app, p, &t, u, now),
                Tab::Apps => app_drawer(app, p, &t, u, now),
                Tab::Search => search(app, p, &t, u),
                Tab::Settings => settings(app, p, &t, u, now),
            }
            tabs(app, p, &t, u, tab);
        }
        View::Inspect => inspect(app, p, &t, u),
        View::Manual { page, count } => manual_controls(app, p, &t, u, page, count),
        View::Ritual { .. } => {
            let name = p.fonts.fit(Face::Label, 40.0 * u, app.game_name(), w - 60.0 * u);
            p.text(Face::Label, 40.0 * u, w / 2.0, h / 2.0, Center, t.ink, &name);
            p.text(
                Face::Body,
                18.0 * u,
                w / 2.0,
                h / 2.0 + 34.0 * u,
                Center,
                t.muted,
                "Tap to start right away",
            );
        }
        View::Playing | View::Paused => now_playing(app, p, &t, u, now),
    }
    if let Some(text) = app.toast().map(str::to_owned) {
        let lines = p.fonts.wrap(Face::Body, 18.0 * u, &text, w - 100.0 * u, 3);
        let height = (24.0 + 24.0 * lines.len() as f32) * u;
        let rect = Rect::new(24.0 * u, h - 74.0 * u - height, w - 48.0 * u, height);
        p.soft(rect.offset(0.0, 4.0 * u), 12.0 * u, 20.0 * u, Color::BLACK.alpha(0.4));
        p.fill(rect, 12.0 * u, t.ink);
        for (i, line) in lines.iter().enumerate() {
            p.text(
                Face::Body,
                18.0 * u,
                w / 2.0,
                rect.y + (30.0 + 24.0 * i as f32) * u,
                Center,
                t.tray,
                line,
            );
        }
    }
}

fn tabs(app: &App, p: &mut Painter, t: &Theme, u: f32, current: Tab) {
    for (index, tab) in Tab::ALL.iter().enumerate() {
        let rect = layout::tab(app, index);
        p.fill(rect, 0.0, t.panel);
        let focused = app.tabs_focused == Some(index);
        let chip =
            Rect::new(rect.x + 8.0 * u, rect.y + 9.0 * u, rect.w - 16.0 * u, rect.h - 18.0 * u);
        if *tab == current {
            p.fill(chip, 10.0 * u, t.recess);
        }
        if focused {
            p.stroke(chip, 10.0 * u, 3.0 * u, t.accent);
        }
        let color = if *tab == current || focused { t.ink } else { t.muted };
        p.text_fit(Face::Body, 19.0 * u, chip, Center, color, tab.label());
    }
}

fn setup(app: &App, p: &mut Painter, t: &Theme, u: f32) {
    let (w, h) = p.size;
    if app.library == LibraryState::Scanning {
        p.text(Face::Label, 36.0 * u, w / 2.0, h * 0.44, Center, t.ink, "Looking for games");
        return;
    }
    p.text(Face::Label, 40.0 * u, w / 2.0, h * 0.2, Center, t.ink, "Set up your collection");
    let text = "Cartigan reads your folders and never changes them. Add the ES-DE folder too if you want your covers, titles and manuals.";
    for (i, line) in p.fonts.wrap(Face::Body, 18.0 * u, text, w - 110.0 * u, 4).iter().enumerate() {
        p.text(
            Face::Body,
            18.0 * u,
            w / 2.0,
            h * 0.2 + (32.0 + 25.0 * i as f32) * u,
            Center,
            t.muted,
            line,
        );
    }
    for (index, label) in ["Choose ROMs folder", "Choose ES-DE folder"].iter().enumerate() {
        let focused = app.tabs_focused.is_none() && app.setup_selected == index;
        button(p, t, u, layout::setup(app, index), label, focused, index == 0);
    }
}

fn button(
    p: &mut Painter,
    t: &Theme,
    u: f32,
    rect: Rect,
    label: &str,
    focused: bool,
    primary: bool,
) {
    let (fill, ink) = if primary { (t.accent, t.on_accent) } else { (t.panel, t.ink) };
    p.fill(rect.offset(0.0, 3.0 * u), 12.0 * u, Color::BLACK.alpha(0.25));
    p.fill(rect, 12.0 * u, fill);
    if focused {
        p.stroke(rect.inset(-5.0 * u), 16.0 * u, 3.0 * u, t.accent);
    }
    p.text_fit(Face::Body, 20.0 * u, rect.inset(12.0 * u), Center, ink, label);
}

fn collection(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let grid = layout::grid(app);
    let scroll = app.scroll.at(now);
    let before = p.clip(grid.area.inset(-14.0 * u));
    let range = grid.range(app.shown_count(), scroll);
    let selected = app.selected;
    for index in range.clone().filter(|index| *index != selected) {
        item(app, p, t, u, &grid, index, scroll, 0.0);
    }
    // Last, so its shadow falls on the neighbors.
    if range.contains(&selected) {
        let lift = app.lift.at(now);
        item(app, p, t, u, &grid, selected, scroll, lift);
    }
    if app.shown_count() == 0 {
        let text = match app.filters[app.filter] {
            Filter::Search => "No game has that in its title",
            _ => "No games here yet",
        };
        p.text(
            Face::Body,
            20.0 * u,
            p.size.0 / 2.0,
            grid.area.y + grid.area.h / 2.0,
            Center,
            t.muted,
            text,
        );
    }
    p.unclip(before);
    filters(app, p, t, u, now);
}

fn filters(app: &App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let area = layout::chip_area(app);
    let (w, _) = p.size;
    p.fill(Rect::new(0.0, 0.0, w, area.h), 0.0, t.tray);
    for (label, x) in [("L1", 24.0 * u), ("R1", w - 24.0 * u)] {
        p.text(Face::Label, 19.0 * u, x, 37.0 * u, Center, t.muted, label);
    }
    let before = p.clip(area);
    let scroll = app.filter_scroll.at(now);
    for (index, chip) in layout::chips(app).iter().enumerate() {
        let chip = chip.offset(-scroll, 0.0);
        let current = index == app.filter;
        if current {
            p.fill(chip, 21.0 * u, t.accent);
        }
        let ink = if current { t.on_accent } else { t.muted };
        p.text_fit(Face::Body, 18.0 * u, chip, Center, ink, &app.filter_label(index));
    }
    p.unclip(before);
}

fn item(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    u: f32,
    grid: &Page,
    index: usize,
    scroll: f32,
    lift: f32,
) {
    let cell = grid.rect(index, scroll);
    let game = app.shown[index];
    let selected = index == app.selected;
    if app.prefs.arrangement == Arrangement::Spines {
        return spine(app, p, t, u, cell, game, selected, lift);
    }
    let id = app.games[game].id.clone();
    let kind = media(&app.games[game].system);
    let shell = app.prefs.finishes.get(&id).and_then(|i| finish(*i)).unwrap_or(kind.shell);
    let slot = Rect::new(cell.x, cell.y, cell.w, cell.w).inset(5.0 * u);
    // A slot pressed into the felt: dark inside, light on its lower lip.
    p.fill(slot.offset(0.0, 1.5 * u), 12.0 * u, t.edge);
    p.gradient(slot, 12.0 * u, t.recess.mix(Color::BLACK, 0.25), t.recess);

    let scale = (slot.w * 0.8 / kind.size.0).min(slot.h * 0.8 / kind.size.1) * (1.0 + 0.1 * lift);
    let (cx, cy) = slot.center();
    let (gw, gh) = (kind.size.0 * scale, kind.size.1 * scale);
    let body = Rect::new(cx - gw / 2.0, cy - gh / 2.0 - 5.0 * u * lift, gw, gh);
    let round = if kind.form == Form::Disc { gw / 2.0 } else { 7.0 * u };
    p.soft(
        body.offset(0.0, (3.0 + 8.0 * lift) * u),
        round,
        (8.0 + 12.0 * lift) * u,
        Color::BLACK.alpha(0.5),
    );
    let cover = app.label_art(game, false);
    let key = format!("label:{id}");
    match kind.form {
        Form::Disc => {
            p.gradient(body, round, shell.mix(Color::WHITE, 0.3), shell.mix(Color::BLACK, 0.15));
            p.art(&key, cover.as_ref(), body.inset(gw * 0.025), round, 1.0);
            let hub = Rect::new(body.center().0, body.center().1, 0.0, 0.0);
            p.fill(hub.inset(-gw * 0.13), gw * 0.13, Color::hex(0xd8dae2).alpha(0.85));
            p.fill(hub.inset(-gw * 0.065), gw * 0.065, t.recess);
            // Light sweeping across the surface.
            p.stroke(body.inset(1.0 * u), round, 1.5 * u, Color::WHITE.alpha(0.35));
        }
        form => {
            p.gradient(body, round, shell.mix(Color::WHITE, 0.16), shell.mix(Color::BLACK, 0.16));
            let (top, height) = if form == Form::Cartridge { (0.2, 0.7) } else { (0.07, 0.8) };
            if form == Form::Cartridge {
                for ridge in 0..3 {
                    let y = body.y + gh * (0.055 + 0.045 * ridge as f32);
                    p.fill(
                        Rect::new(body.x + gw * 0.22, y, gw * 0.56, gh * 0.018),
                        1.0 * u,
                        Color::BLACK.alpha(0.3),
                    );
                }
            }
            let print = Rect::new(body.x + gw * 0.08, body.y + gh * top, gw * 0.84, gh * height);
            p.fill(print.inset(-1.5 * u), 5.0 * u, Color::BLACK.alpha(0.35));
            p.fill(print, 4.0 * u, shell.mix(Color::WHITE, 0.5));
            p.art(&key, cover.as_ref(), print, 4.0 * u, 1.0);
            p.stroke(body, round, 1.0 * u, Color::WHITE.alpha(0.16));
        }
    }
    if app.is_favorite(&id) {
        let pin = Rect::new(slot.x + slot.w - 20.0 * u, slot.y + 8.0 * u, 12.0 * u, 12.0 * u);
        p.fill(pin.offset(0.0, 1.0 * u), 6.0 * u, Color::BLACK.alpha(0.5));
        p.gradient(pin, 6.0 * u, Color::hex(0xffe3a1), Color::hex(0xc48d2c));
    }
    let focused = selected && app.tabs_focused.is_none();
    if selected {
        let ring = if focused { t.accent } else { t.muted };
        p.stroke(slot.inset(-3.0 * u), 15.0 * u, 3.5 * u, ring);
    }
    let name = Rect::new(cell.x + 5.0 * u, cell.y + cell.w - 3.0 * u, cell.w - 10.0 * u, 20.0 * u);
    let size = if grid.cell.0 < 115.0 * u { 14.0 } else { 16.0 };
    p.text_fit(
        Face::Body,
        size * u,
        name,
        Center,
        if selected { t.ink } else { t.muted },
        &app.names[game],
    );
}

fn spine(
    app: &mut App,
    p: &mut Painter,
    t: &Theme,
    u: f32,
    cell: Rect,
    game: usize,
    selected: bool,
    lift: f32,
) {
    let id = app.games[game].id.clone();
    let board = Rect::new(cell.x, cell.y + cell.h - 14.0 * u, cell.w, 9.0 * u);
    p.gradient(board, 0.0, t.edge, t.panel);
    let height = cell.h - 34.0 * u;
    let color = app
        .prefs
        .finishes
        .get(&id)
        .and_then(|i| finish(*i))
        .or_else(|| app.cover(game, false).map(|image| image.tint.mix(Color::BLACK, 0.35)))
        .unwrap_or(Color::hex(0x3a3d47));
    let body =
        Rect::new(cell.x + 1.5 * u, cell.y + 20.0 * u - 12.0 * u * lift, cell.w - 3.0 * u, height);
    p.gradient(body, 3.0 * u, color.mix(Color::WHITE, 0.12), color.mix(Color::BLACK, 0.2));
    p.fill(Rect::new(body.x + 2.0 * u, body.y, 1.5 * u, body.h), 0.0, Color::WHITE.alpha(0.2));
    let band = Rect::new(body.x, body.y, body.w, 26.0 * u);
    p.fill(band, 3.0 * u, media(&app.games[game].system).shell);
    let ink = if color.contrast(Color::WHITE) >= 3.0 { Color::WHITE } else { Color::hex(0x15161f) };
    let size = (body.w * 0.6).min(22.0 * u);
    let name = p.fonts.fit(Face::Label, size.round(), &app.names[game], height - 44.0 * u);
    p.text_down(Face::Label, size, body.center().0, body.y + 36.0 * u, ink, &name);
    if app.is_favorite(&id) {
        let pin = Rect::new(body.center().0 - 5.0 * u, body.y + 8.0 * u, 10.0 * u, 10.0 * u);
        p.gradient(pin, 5.0 * u, Color::hex(0xffe3a1), Color::hex(0xc48d2c));
    }
    if selected {
        let ring = if app.tabs_focused.is_none() { t.accent } else { t.muted };
        p.stroke(body.inset(-3.0 * u), 6.0 * u, 3.5 * u, ring);
    }
}

fn app_drawer(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let page = layout::apps(app);
    let scroll = app.page_scroll.at(now);
    if app.apps.is_empty() {
        p.text(
            Face::Body,
            20.0 * u,
            p.size.0 / 2.0,
            p.size.1 * 0.45,
            Center,
            t.muted,
            "Loading your apps",
        );
        return;
    }
    let before = p.clip(page.area.inset(-8.0 * u));
    for index in page.range(app.apps.len(), scroll) {
        let cell = page.rect(index, scroll);
        let entry = app.apps[index].clone();
        let icon = Rect::new(cell.center().0 - 32.0 * u, cell.y + 10.0 * u, 64.0 * u, 64.0 * u);
        let key = format!("app:{}", entry.package);
        let image = app.art.get(&key, || (Source::App(entry.package.clone()), None, (192, 192)));
        if !p.art(&key, image.as_ref(), icon, 14.0 * u, 1.0) {
            p.fill(icon, 14.0 * u, t.panel);
            let initial: String = entry.label.chars().take(1).collect();
            p.text_fit(Face::Label, 34.0 * u, icon, Center, t.ink, &initial);
        }
        let selected = index == app.app_selected;
        if selected && app.tabs_focused.is_none() {
            p.stroke(cell.inset(3.0 * u), 14.0 * u, 3.5 * u, t.accent);
        }
        let name = Rect::new(cell.x + 8.0 * u, cell.y + 78.0 * u, cell.w - 16.0 * u, 22.0 * u);
        p.text_fit(
            Face::Body,
            15.0 * u,
            name,
            Center,
            if selected { t.ink } else { t.muted },
            &entry.label,
        );
    }
    p.unclip(before);
}

fn settings(app: &App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let page = layout::settings(app);
    let scroll = app.page_scroll.at(now);
    let rows = app.rows();
    let before = p.clip(page.area.inset(-6.0 * u));
    for index in page.range(rows.len(), scroll) {
        let rect = page.rect(index, scroll).inset(3.0 * u);
        let (label, value) = app.row_text(&rows[index]);
        p.fill(rect, 10.0 * u, t.panel);
        if index == app.row_selected && app.tabs_focused.is_none() {
            p.stroke(rect.inset(-u), 11.0 * u, 3.5 * u, t.accent);
        }
        let inside = rect.inset(14.0 * u);
        let space = p.fonts.width(Face::Body, (18.0 * u).round(), &label).min(inside.w * 0.62);
        let name = Rect::new(inside.x, inside.y, space + 1.0, inside.h);
        p.text_fit(Face::Body, 18.0 * u, name, Left, t.ink, &label);
        let rest =
            Rect::new(inside.x + space + 16.0 * u, inside.y, inside.w - space - 16.0 * u, inside.h);
        p.text_fit(Face::Body, 18.0 * u, rest, Right, t.muted, &value);
    }
    p.unclip(before);
}

fn search(app: &App, p: &mut Painter, t: &Theme, u: f32) {
    let (w, _) = p.size;
    let field = Rect::new(20.0 * u, 18.0 * u, w - 40.0 * u, 60.0 * u);
    p.fill(field, 12.0 * u, t.recess);
    p.stroke(field, 12.0 * u, 2.0 * u, t.edge);
    let inside = field.inset(16.0 * u);
    if app.query.is_empty() {
        p.text_fit(Face::Body, 22.0 * u, inside, Left, t.muted, "Type part of a title");
    } else {
        p.text_fit(Face::Body, 22.0 * u, inside, Left, t.ink, &app.query);
        let caret = p.fonts.width(Face::Body, (22.0 * u).round(), &app.query).min(inside.w);
        p.fill(Rect::new(inside.x + caret + 3.0 * u, inside.y, 2.0 * u, inside.h), 0.0, t.accent);
        let count = match app.shown_count() {
            0 => "No games found".to_owned(),
            1 => app.game_name().to_owned(),
            count => format!("{count} games, starting with {}", app.game_name()),
        };
        let line = Rect::new(22.0 * u, 82.0 * u, w - 44.0 * u, 30.0 * u);
        p.text_fit(Face::Body, 18.0 * u, line, Left, t.muted, &count);
    }
    for (row, keys) in KEYS.iter().enumerate() {
        for (column, key) in keys.chars().enumerate() {
            let rect = layout::key(app, row, column);
            let done = key == DONE;
            p.fill(rect.offset(0.0, 2.0 * u), 9.0 * u, Color::BLACK.alpha(0.3));
            p.fill(rect, 9.0 * u, if done { t.accent } else { t.panel });
            if app.key == (row, column) && app.tabs_focused.is_none() {
                p.stroke(
                    rect.inset(-2.0 * u),
                    11.0 * u,
                    3.5 * u,
                    if done { t.ink } else { t.accent },
                );
            }
            let label = match key {
                ' ' => "Space".to_owned(),
                ERASE => "Delete".to_owned(),
                DONE => "Show".to_owned(),
                key => key.to_uppercase().to_string(),
            };
            let size = if row == 4 { 18.0 } else { 22.0 };
            p.text_fit(
                Face::Body,
                size * u,
                rect,
                Center,
                if done { t.on_accent } else { t.ink },
                &label,
            );
        }
    }
}

fn inspect(app: &App, p: &mut Painter, t: &Theme, u: f32) {
    let (w, _) = p.size;
    let Some(game) = app.game() else { return };
    p.text(Face::Body, 18.0 * u, 24.0 * u, 38.0 * u, Left, t.muted, "Put back");
    let title = p.fonts.fit(Face::Label, 38.0 * u, app.game_name(), w - 48.0 * u);
    p.text(Face::Label, 38.0 * u, 24.0 * u, 88.0 * u, Left, t.ink, &title);
    let mut y = 120.0 * u;
    let year = game.release_date.as_deref().and_then(|date| date.get(..4)).filter(|y| *y != "0000");
    let maker = match (&game.developer, year) {
        (Some(maker), Some(year)) => Some(format!("{maker}, {year}")),
        (Some(maker), None) => Some(maker.clone()),
        (None, year) => year.map(str::to_owned),
    };
    if let Some(maker) = maker {
        p.text_fit(
            Face::Body,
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
        game.description.as_deref().unwrap_or("Drag on either screen to turn the case around.");
    for line in p.fonts.wrap(Face::Body, 17.0 * u, text, w - 48.0 * u, lines) {
        p.text(Face::Body, 17.0 * u, 24.0 * u, y + 6.0 * u, Left, t.ink, &line);
        y += 24.0 * u;
    }
    for (index, tool) in tools.iter().enumerate() {
        button(
            p,
            t,
            u,
            layout::tool(app, index),
            &app.tool_label(*tool),
            index == app.tool_selected,
            *tool == Tool::Play,
        );
    }
}

fn manual_controls(app: &App, p: &mut Painter, t: &Theme, u: f32, page: usize, count: usize) {
    let (w, h) = p.size;
    let title = p.fonts.fit(Face::Label, 36.0 * u, app.game_name(), w - 48.0 * u);
    p.text(Face::Label, 36.0 * u, w / 2.0, h * 0.34, Center, t.ink, &title);
    let place = format!("Page {} of {count}", page + 1);
    p.text(Face::Body, 24.0 * u, w / 2.0, h * 0.34 + 42.0 * u, Center, t.muted, &place);
    p.text(
        Face::Body,
        17.0 * u,
        w / 2.0,
        h * 0.34 + 78.0 * u,
        Center,
        t.muted,
        "Up and Down scroll the page",
    );
    for (index, label) in ["Previous", "Close", "Next"].iter().enumerate() {
        button(p, t, u, layout::manual_tool(app, index), label, false, index == 2);
    }
}

fn now_playing(app: &mut App, p: &mut Painter, t: &Theme, u: f32, now: f64) {
    let (w, h) = p.size;
    let paused = app.view == View::Paused;
    let seconds = app.session_seconds(now) as u64;
    if app.dim(now) >= 1.0 {
        // Only a faint clock, moved every minute so it can't burn in.
        let step = (seconds / 60 % 9) as f32;
        let x = w * (0.3 + 0.05 * step);
        let y = h * (0.35 + 0.04 * (step * 4.0 % 9.0));
        p.text(Face::Label, 44.0 * u, x, y, Center, Color::WHITE.alpha(0.22), &app.status.clock);
        return;
    }
    let Some(index) = app.session_game() else { return };
    let cover = app.cover(index, false);
    let key = format!("small:{}", app.games[index].id);
    let art = Rect::new(24.0 * u, 28.0 * u, 210.0 * u, 270.0 * u);
    p.fill(art, 10.0 * u, t.panel);
    p.art(&key, cover.as_ref(), art, 10.0 * u, 1.0);
    let x = art.x + art.w + 26.0 * u;
    let room = w - x - 24.0 * u;
    let mut y = 62.0 * u;
    for line in p.fonts.wrap(Face::Label, 40.0 * u, &app.names[index], room, 3) {
        p.text(Face::Label, 40.0 * u, x, y, Left, CASE_INK, &line);
        y += 40.0 * u;
    }
    p.text(Face::Body, 18.0 * u, x, y, Left, CASE_MUTED, &app.games[index].system);
    let clock = if seconds >= 3600 {
        format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    };
    p.text(Face::Label, 76.0 * u, x, 262.0 * u, Left, t.accent.mix(CASE_INK, 0.2), &clock);
    let total = app.prefs.play_seconds.get(&app.games[index].id).copied().unwrap_or(0)
        + app.prefs.session.as_ref().map_or(0, |s| seconds - s.played as u64);
    let total = duration(total)
        .map_or("This session".to_owned(), |time| format!("This session, {time} in all"));
    p.text_fit(
        Face::Body,
        18.0 * u,
        Rect::new(x, 270.0 * u, room, 28.0 * u),
        Left,
        CASE_MUTED,
        &total,
    );
    p.text(Face::Body, 22.0 * u, 24.0 * u, 352.0 * u, Left, CASE_MUTED, &app.status.clock);
    if paused {
        p.text(Face::Body, 22.0 * u, w - 24.0 * u, 352.0 * u, Right, t.ink, "Paused");
    }
    let main = if paused { PlayTool::Resume } else { PlayTool::Eject };
    for (index, tool) in app.play_tools().iter().enumerate() {
        let label = match tool {
            PlayTool::Resume => "Resume",
            PlayTool::Browse => "Browse",
            PlayTool::VolumeDown => "Quieter",
            PlayTool::VolumeUp => "Louder",
            PlayTool::Dim => "Dim",
            PlayTool::Eject => "Eject",
        };
        button(
            p,
            t,
            u,
            layout::play_tool(app, index),
            label,
            app.play_selected == index,
            *tool == main,
        );
    }
}

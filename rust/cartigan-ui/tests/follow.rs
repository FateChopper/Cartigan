//! The lower screen that follows a running game, from the first question to the last picture.

use cartigan_core::game::Game;
use cartigan_core::live::{Chart, Gauge, Goal, Heard, Known, Mate, Metroid, Page, Stock, Wish};
use cartigan_ui::app::View;
use cartigan_ui::prefs::Prefs;
use cartigan_ui::text::Fonts;
use cartigan_ui::{App, AppEntry, Button, Effect, Painter, Screen, Touch};

const RETROARCH: &str = "com.retroarch.aarch64";

/// Every wish that Cartigan told the platform since the last time, and answers for the rest.
fn wishes(app: &mut App, now: f64) -> Vec<Option<Wish>> {
    let mut wishes = Vec::new();
    loop {
        let effects = app.take_effects();
        if effects.is_empty() {
            return wishes;
        }
        for effect in effects {
            match effect {
                Effect::Check { launch, .. } => app.checked(launch, None, now),
                Effect::Launch { launch, .. } => app.started(launch),
                Effect::Follow(wish) => wishes.push(wish),
                _ => {}
            }
        }
    }
}

/// Starts a game. Returns the time, and what Cartigan asked to follow.
fn play(prefs: Prefs, system: &str, path: &str, package: &str) -> (App, f64, Vec<Option<Wish>>) {
    let mut app = App::new(prefs, Fonts::new(None));
    let entry = AppEntry { package: package.into(), label: "Player".into(), ..Default::default() };
    app.set_apps(vec![entry], 0.0);
    let title = path.rsplit('/').next().unwrap().split('.').next().unwrap();
    let game = Game {
        id: "one".into(),
        title: title.into(),
        system: system.into(),
        uri: "uri".into(),
        path: path.into(),
        ..Game::default()
    };
    app.set_games(vec![game], 0.0);
    let (mut now, mut asked) = (1.0, Vec::new());
    for _ in 0..12 {
        if app.view() == View::Playing {
            break;
        }
        app.button(Button::A, now);
        app.button_up(Button::A, now);
        for _ in 0..60 {
            now += 0.05;
            app.tick(now);
            asked.extend(wishes(&mut app, now));
        }
    }
    assert_eq!(app.view(), View::Playing);
    (app, now, asked)
}

fn metroid() -> (App, f64) {
    let (app, now, asked) =
        play(Prefs::default(), "SNES", "snes/Super Metroid (Japan, USA).sfc", RETROARCH);
    let wish = Wish { game: Known::SuperMetroid, file: "Super Metroid (Japan, USA)".into() };
    assert_eq!(asked, [Some(wish)]);
    (app, now)
}

fn look(area: u8, x: f32, y: f32) -> Box<Metroid> {
    let mut map = [0; 256];
    for x in 5..=x as usize {
        map[x / 32 * 128 + y as usize * 4 + x % 32 / 8] |= 0x80 >> (x % 8);
    }
    Box::new(Metroid {
        area,
        room: [5, y as u8, 8, 1],
        at: (x, y),
        energy: Stock { now: 187, most: 299 },
        reserve: Stock::default(),
        missiles: Stock { now: 5, most: 10 },
        supers: Stock::default(),
        bombs: Stock::default(),
        chosen: 1,
        map,
        paused: false,
    })
}

/// Shapes on the lower screen.
fn shapes(app: &mut App, painter: &mut Painter, now: f64) -> usize {
    app.tick(now);
    app.draw(Screen::Lower, painter, now);
    let frame = painter.shown();
    frame.sprites.len() + frame.quads.len()
}

#[test]
fn only_a_known_game_in_retroarch_is_asked() {
    metroid();
    let none = |prefs: Prefs, system, path, package| {
        let (_, _, asked) = play(prefs, system, path, package);
        assert!(asked.iter().all(Option::is_none), "{system} {path} {package}: {asked:?}");
    };
    none(Prefs::default(), "SNES", "snes/Another Game.sfc", RETROARCH);
    none(Prefs::default(), "GBA", "gba/Super Metroid.gba", RETROARCH);
    none(Prefs::default(), "SNES", "snes/Super Metroid.sfc", "com.explusalpha.Snes9xPlus");
    let off = Prefs { follow: false, ..Prefs::default() };
    none(off, "SNES", "snes/Super Metroid.sfc", RETROARCH);
}

#[test]
fn switched_off_or_with_another_game_nothing_of_it_shows() {
    let off = Prefs { follow: false, ..Prefs::default() };
    for (prefs, path) in [(off, "snes/Super Metroid.sfc"), (Prefs::default(), "snes/Another.sfc")] {
        let (mut app, now, _) = play(prefs.clone(), "SNES", path, RETROARCH);
        let (mut other, then, _) = play(prefs, "SNES", path, RETROARCH);
        assert!((now - then).abs() < 1e-9);
        let mut painters = [Painter::new(Fonts::new(None)), Painter::new(Fonts::new(None))];
        for step in 1..80 {
            let now = now + f64::from(step) * 0.25;
            let before = app.revision();
            // Even an answer that nobody asked for changes nothing.
            let live = step % 2 == 0;
            app.followed(if live { Heard::Live(look(1, 7.5, 5.5)) } else { Heard::Nobody }, now);
            assert_eq!(app.revision(), before);
            let [own, plain] = &mut painters;
            assert_eq!(shapes(&mut app, own, now), shapes(&mut other, plain, now), "{path} {step}");
            let next = [&app, &other].map(|app| app.next_frame(Screen::Lower, now));
            assert_eq!(next[0], next[1]);
            assert!(wishes(&mut app, now).is_empty());
        }
    }
}

#[test]
fn listening_ends_with_the_game_and_with_sleep() {
    let (mut app, now) = metroid();
    app.sleep(true, now);
    assert_eq!(wishes(&mut app, now), [None]);
    app.sleep(false, now + 1.0);
    assert!(matches!(wishes(&mut app, now)[..], [Some(_)]));
    app.home(now + 2.0);
    assert_eq!(wishes(&mut app, now), [None]);
    // An answer that comes late changes nothing.
    let before = app.revision();
    app.followed(Heard::Live(look(1, 7.5, 5.5)), now + 2.1);
    assert_eq!(app.revision(), before);
}

/// Starts Phantasy Star, whose map Cartigan draws from where the player walks.
fn star(prefs: Prefs) -> (App, f64) {
    let (app, now, asked) =
        play(prefs, "Master System", "ms/Phantasy Star (USA, Europe).sms", RETROARCH);
    assert!(matches!(asked[..], [Some(_)]), "{asked:?}");
    (app, now)
}

/// Lets time go by, with this answer twice a second.
fn hear(app: &mut App, now: &mut f64, heard: &Heard, seconds: usize) {
    for _ in 0..seconds * 2 {
        app.followed(heard.clone(), *now);
        for _ in 0..5 {
            *now += 0.1;
            app.tick(*now);
            wishes(app, *now);
        }
    }
}

/// The three pauses of a game: sleep, Home, and Android making Cartigan's window anew.
fn pause(app: &mut App, now: &mut f64, way: usize) {
    match way {
        0 => app.sleep(true, *now),
        1 => app.home(*now),
        _ => app.rebuilt(*now),
    }
    for _ in 0..30 {
        *now += 0.1;
        app.tick(*now);
        wishes(app, *now);
    }
    match way {
        0 => app.sleep(false, *now),
        _ => {
            app.button(Button::A, *now);
            app.button_up(Button::A, *now);
        }
    }
    for _ in 0..30 {
        *now += 0.1;
        app.tick(*now);
        wishes(app, *now);
    }
    assert_eq!(app.view(), View::Playing, "{way}");
}

#[test]
fn a_drawn_map_keeps_the_way_until_the_game_starts_over() {
    let at = |x: f32| {
        let chart = Chart { key: 3, size: (16, 16), at: (x, 4.5), ..Chart::default() };
        Heard::Page(Box::new(Page { chart: Some(chart), ..Page::default() }))
    };
    let mut painter = Painter::new(Fonts::new(None));
    for way in 0..3 {
        let (mut app, mut now) = star(Prefs::default());
        hear(&mut app, &mut now, &at(2.5), 3);
        let one = shapes(&mut app, &mut painter, now);
        for x in 3..9 {
            hear(&mut app, &mut now, &at(x as f32 + 0.5), 1);
        }
        hear(&mut app, &mut now, &at(8.5), 3);
        let seven = shapes(&mut app, &mut painter, now);
        assert!(seven > one, "{seven} {one}");
        pause(&mut app, &mut now, way);
        hear(&mut app, &mut now, &at(8.5), 4);
        assert_eq!(shapes(&mut app, &mut painter, now), seven, "{way}");
        // Out with it, and once more from the title page.
        let (w, h) = app.size(Screen::Lower);
        app.touch(Screen::Lower, Touch::Down, 0.86 * w, 0.89 * h, now);
        app.touch(Screen::Lower, Touch::Up, 0.86 * w, 0.89 * h, now + 0.05);
        for step in 0..400 {
            now += 0.05;
            app.tick(now);
            wishes(&mut app, now);
            if step % 60 == 59 && app.view() != View::Playing {
                app.button(Button::A, now);
                app.button_up(Button::A, now);
            }
        }
        assert_eq!(app.view(), View::Playing);
        hear(&mut app, &mut now, &at(8.5), 4);
        assert!(shapes(&mut app, &mut painter, now) < seven, "{way}");
    }
}

#[test]
fn the_advice_comes_first_at_three_starts_only() {
    let mut prefs = Prefs::default();
    for start in 1..6 {
        let (mut app, mut now) = star(prefs);
        for way in 0..3 {
            hear(&mut app, &mut now, &Heard::Nobody, 20);
            assert_eq!(app.prefs.follow_tips, start.min(3), "once for each start");
            pause(&mut app, &mut now, way);
        }
        prefs = Prefs { session: None, ..app.prefs.clone() };
    }
}

#[test]
fn a_still_map_costs_nothing() {
    let (mut app, mut now) = metroid();
    let mut painter = Painter::new(Fonts::new(None));
    let before = app.revision();
    app.followed(Heard::Live(look(1, 7.5, 5.5)), now);
    assert_ne!(app.revision(), before, "the first answer draws at once");
    assert!(app.next_frame(Screen::Lower, now).is_some_and(|next| next <= now + 0.05 + 1e-6));
    now += 2.0;
    shapes(&mut app, &mut painter, now);
    // The same answer four times a second makes no picture.
    let before = app.revision();
    for _ in 0..40 {
        now += 0.25;
        app.followed(Heard::Live(look(1, 7.5, 5.5)), now);
        let next = app.next_frame(Screen::Lower, now).expect("the panel goes dark later");
        assert!(next > now + 1.0, "{}", next - now);
    }
    assert_eq!(app.revision(), before);
    // One step does.
    app.followed(Heard::Live(look(1, 8.0, 5.5)), now);
    assert_ne!(app.revision(), before);
    assert!(app.next_frame(Screen::Lower, now).is_some_and(|next| next <= now + 0.05 + 1e-6));
    // It is quiet again after the way there.
    now += 0.6;
    assert!(app.next_frame(Screen::Lower, now).is_none_or(|next| next > now + 1.0));
}

#[test]
fn the_map_comes_and_goes_with_the_answers() {
    let (mut app, mut now) = metroid();
    let mut painter = Painter::new(Fonts::new(None));
    for heard in [Heard::Nobody, Heard::Silence, Heard::Other, Heard::Blind, Heard::Waits] {
        app.followed(heard, now);
        now += 0.3;
        shapes(&mut app, &mut painter, now);
    }
    let usual = shapes(&mut app, &mut painter, now);
    app.followed(Heard::Live(look(1, 7.5, 5.5)), now);
    now += 1.0;
    let map = shapes(&mut app, &mut painter, now);
    assert_ne!(usual, map);
    // More explored squares, another area, and one that doesn't exist.
    for (area, x) in [(1, 9.5), (1, 40.5), (4, 63.9), (0, 5.0), (200, 6.0)] {
        app.followed(Heard::Live(look(area, x, 31.9)), now);
        for step in 1..8 {
            shapes(&mut app, &mut painter, now + 0.1 * f64::from(step));
        }
        now += 0.8;
    }
    // Back on the title page of the game.
    app.followed(Heard::Waits, now);
    now += 1.0;
    shapes(&mut app, &mut painter, now);
    assert!(app.next_frame(Screen::Lower, now).is_some_and(|next| next < now + 0.1));
}

#[test]
fn fingers_move_the_map_and_the_keys_still_work() {
    let (mut app, mut now) = metroid();
    app.followed(Heard::Live(look(1, 40.5, 5.5)), now);
    now += 1.0;
    let (w, h) = app.size(Screen::Lower);
    let mut painter = Painter::new(Fonts::new(None));
    for _ in 0..2 {
        // A press shows everything, and another one goes back.
        app.touch(Screen::Lower, Touch::Down, 0.5 * w, 0.3 * h, now);
        app.touch(Screen::Lower, Touch::Up, 0.5 * w, 0.3 * h, now + 0.1);
        assert!(
            app.next_frame(Screen::Lower, now + 0.1)
                .is_some_and(|next| next <= now + 0.1 + 0.05 + 1e-6)
        );
        now += 1.0;
        shapes(&mut app, &mut painter, now);
    }
    // A finger can go as far as it wants.
    app.touch(Screen::Lower, Touch::Down, 0.5 * w, 0.3 * h, now);
    for step in 0..200 {
        now += 0.01;
        app.touch(Screen::Lower, Touch::Move, (step % 2) as f32 * w, 0.3 * h, now);
        shapes(&mut app, &mut painter, now);
    }
    app.touch(Screen::Lower, Touch::Up, w, 0.3 * h, now);
    now += 6.0;
    shapes(&mut app, &mut painter, now);
    // The key at the lower right ejects.
    app.touch(Screen::Lower, Touch::Down, 0.86 * w, 0.89 * h, now);
    app.touch(Screen::Lower, Touch::Up, 0.86 * w, 0.89 * h, now + 0.05);
    for _ in 0..60 {
        now += 0.05;
        app.tick(now);
    }
    assert_ne!(app.view(), View::Playing);
}

#[test]
fn every_screen_and_every_number_draws() {
    for size in
        [(1240.0, 1080.0), (640.0, 480.0), (1024.0, 768.0), (1920.0, 1080.0), (720.0, 1280.0)]
    {
        for dark in [false, true] {
            let (mut app, mut now) = metroid();
            app.prefs.black_when_dim = dark;
            app.resize(Screen::Lower, size.0, size.1);
            let mut painter = Painter::new(Fonts::new(None));
            for now_and_most in [(0, 99), (99, 99), (1499, 1499), (2099, 2099), (3, 1299)] {
                let mut look = look(2, 20.5, 9.5);
                look.energy = Stock { now: now_and_most.0, most: now_and_most.1 };
                look.reserve = Stock { now: 400, most: 400 };
                look.missiles = Stock { now: 999, most: 999 };
                look.supers = Stock { now: 50, most: 50 };
                look.bombs = Stock { now: 0, most: 50 };
                look.chosen = 3;
                look.map = [0xff; 256];
                app.followed(Heard::Live(look), now);
                for _ in 0..70 {
                    now += 1.0;
                    shapes(&mut app, &mut painter, now);
                }
                app.touch(Screen::Lower, Touch::Down, 1.0, 1.0, now);
                app.touch(Screen::Lower, Touch::Up, 1.0, 1.0, now);
            }
        }
    }
}

#[test]
fn it_says_what_to_turn_on() {
    let (mut app, now) = metroid();
    let mut painter = Painter::new(Fonts::new(None));
    app.followed(Heard::Nobody, now);
    let before = shapes(&mut app, &mut painter, now + 14.0);
    let after = shapes(&mut app, &mut painter, now + 16.0);
    assert_ne!(before, after);
}

/// Pages of all kinds: maps, teams, numbers, and all of them at once.
fn pages() -> Vec<Page> {
    let chart = Chart { key: 1, size: (16, 8), at: (3.5, 4.5), land: true, ..Chart::default() };
    let whole = Chart {
        key: 2,
        size: (64, 64),
        at: (63.9, 63.9),
        seen: Some(vec![u64::MAX; 64]),
        room: Some([60, 60, 16, 16]),
        land: false,
    };
    let mate = |now, most| Mate {
        name: "\u{2642}\u{30d4} A very long name that nobody has".into(),
        level: 100,
        health: Stock { now, most },
    };
    let gauges = vec![
        Gauge::hearts(159u16, 160u16, 8),
        Gauge::bar("Magic", 0u8, 128u8),
        Gauge::count("Money", 999_999_999u32),
        Gauge::of("Things that are many", 65_535u32, 65_535u32),
        Gauge::clock("Time", 359_999u32),
        Gauge::clock("Left", 0u32),
        Gauge::count("Lives", 0u8),
        Gauge::count("Score", 10_000u32),
        Gauge::bar("Power", 3u8, 3u8),
        Gauge::hearts(1u8, 60u8, 4),
    ];
    let goals: Vec<_> =
        (0..16).map(|index| Goal { name: "Thunder Medallion", done: index % 2 == 0 }).collect();
    let mut pages = vec![Page { place: "Nowhere".into(), ..Page::default() }];
    for count in [1, 2, 3, 4, 5, 10] {
        for skip in [0, 2] {
            let own = gauges.iter().skip(skip).take(count).cloned().collect();
            pages.push(Page { gauges: own, ..Page::default() });
        }
    }
    for chart in [chart, whole] {
        pages.push(Page { chart: Some(chart), gauges: gauges.clone(), ..Page::default() });
    }
    for mates in 1..=8u16 {
        let team = (0..mates).map(|index| mate(index * 20, 150)).collect();
        let own = gauges.iter().take(usize::from(mates) - 1).cloned().collect();
        let page = Page { team, gauges: own, goals: goals.clone(), ..Page::default() };
        let chart = pages[13].chart.clone();
        pages.push(Page { chart, ..page.clone() });
        pages.push(page);
    }
    pages.push(Page { gauges, goals: goals.clone(), paused: true, ..Page::default() });
    pages.push(Page { goals, ..Page::default() });
    pages
}

#[test]
fn every_kind_of_page_draws_on_every_screen() {
    for size in [(1240.0, 1080.0), (640.0, 480.0), (1920.0, 1080.0), (720.0, 1280.0)] {
        let (mut app, mut now) = metroid();
        app.resize(Screen::Lower, size.0, size.1);
        let mut painter = Painter::new(Fonts::new(None));
        for page in pages() {
            app.followed(Heard::Page(Box::new(page)), now);
            for _ in 0..4 {
                now += 0.3;
                assert!(shapes(&mut app, &mut painter, now) > 0);
            }
            // A finger on it does no harm, whether there is a map or not.
            let place = (0.5 * size.0, 0.3 * size.1);
            app.touch(Screen::Lower, Touch::Down, place.0, place.1, now);
            app.touch(Screen::Lower, Touch::Move, place.0 + 40.0, place.1, now + 0.05);
            app.touch(Screen::Lower, Touch::Up, place.0 + 40.0, place.1, now + 0.1);
        }
        assert_eq!(app.view(), View::Playing);
    }
}

#[test]
fn a_page_that_stays_the_same_costs_nothing() {
    let (mut app, mut now) = metroid();
    let mut painter = Painter::new(Fonts::new(None));
    let page = pages().swap_remove(13);
    app.followed(Heard::Page(Box::new(page.clone())), now);
    now += 2.0;
    shapes(&mut app, &mut painter, now);
    let before = app.revision();
    for _ in 0..20 {
        now += 0.25;
        app.followed(Heard::Page(Box::new(page.clone())), now);
        assert!(app.next_frame(Screen::Lower, now).is_none_or(|next| next > now + 1.0));
    }
    assert_eq!(app.revision(), before);
    // A number that changes shines for a moment, and then it is quiet again.
    let mut more = page;
    more.gauges[2].now -= 1;
    app.followed(Heard::Page(Box::new(more)), now);
    assert_ne!(app.revision(), before);
    assert!(app.next_frame(Screen::Lower, now).is_some_and(|next| next <= now + 0.05 + 1e-6));
    now += 1.0;
    assert!(app.next_frame(Screen::Lower, now).is_none_or(|next| next > now + 1.0));
}

#[test]
fn cartigan_remembers_the_way_where_the_game_does_not() {
    let (mut app, mut now) = metroid();
    let mut painter = Painter::new(Fonts::new(None));
    let page = |key, x| {
        let chart = Chart { key, size: (16, 16), at: (x, 4.5), ..Chart::default() };
        Heard::Page(Box::new(Page { chart: Some(chart), ..Page::default() }))
    };
    let mut seen = |app: &mut App, heard, now: &mut f64| {
        app.followed(heard, *now);
        *now += 1.0;
        shapes(app, &mut painter, *now)
    };
    let one = seen(&mut app, page(1, 2.5), &mut now);
    seen(&mut app, page(1, 5.5), &mut now);
    let three = seen(&mut app, page(1, 8.5), &mut now);
    assert!(three > one, "squares that were left are still there");
    seen(&mut app, page(2, 2.5), &mut now);
    // Back on the first map, all of them are.
    assert_eq!(seen(&mut app, page(1, 8.5), &mut now), three);
}

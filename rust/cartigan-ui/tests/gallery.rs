//! The page with screenshots, the way a player goes through it, without a screen.

use cartigan_core::game::Game;
use cartigan_ui::app::{Panel, Status, Tab, View};
use cartigan_ui::art::Image;
use cartigan_ui::charge::Port;
use cartigan_ui::gallery::{Order, Reach, Shot};
use cartigan_ui::prefs::Prefs;
use cartigan_ui::text::Fonts;
use cartigan_ui::{App, AppEntry, Button, Effect, Painter, Screen, Touch};

/// Christmas Eve 2026.
const TODAY: i64 = 20_811;
const THOR: [(f32, f32); 2] = [(1920.0, 1080.0), (1240.0, 1080.0)];
/// A phone, a television, handhelds with 3:2, 4:3, 31:27 and a square, and a phone that stands.
const WINDOWS: [(f32, f32); 8] = [
    (2400.0, 1080.0),
    (1920.0, 1080.0),
    (960.0, 640.0),
    (1280.0, 960.0),
    (640.0, 480.0),
    (1240.0, 1080.0),
    (720.0, 720.0),
    (1080.0, 2400.0),
];

fn app(prefs: Prefs) -> App {
    let mut app = App::new(prefs, Fonts::new(None));
    let player = AppEntry { package: "com.retroarch.aarch64".into(), ..AppEntry::default() };
    app.set_apps(vec![player], 0.0);
    let game = |i: usize| Game {
        id: format!("id-{i}"),
        title: format!("Game {i}"),
        system: "SNES".into(),
        uri: format!("uri-{i}"),
        path: format!("SNES/Game {i} (Europe).sfc"),
        ..Game::default()
    };
    app.set_games((0..4).map(game).collect(), 0.0);
    app.resize(Screen::Upper, THOR[0].0, THOR[0].1);
    app.resize(Screen::Lower, THOR[1].0, THOR[1].1);
    clock(&mut app, 15 * 60, 0.0);
    app
}

fn clock(app: &mut App, minute: u32, now: f64) {
    let status = Status {
        clock: "3:00 PM".into(),
        date: "Thu, Dec 24".into(),
        battery: Some(80),
        day: TODAY,
        minute,
        ..Status::default()
    };
    app.set_status(status, Port::default(), now);
}

fn press(app: &mut App, button: Button, now: f64) {
    app.button(button, now);
    app.button_up(button, now);
    app.finish_bounce(now);
}

fn open(app: &mut App, now: f64) {
    press(app, Button::X, now);
    (0..2).for_each(|_| press(app, Button::Down, now));
    (0..4).for_each(|_| press(app, Button::Right, now));
    press(app, Button::A, now);
    assert_eq!(app.panel(), Panel::Gallery);
}

fn shot(name: &str, size: (u32, u32)) -> Shot {
    Shot {
        uri: format!("content://{name}"),
        path: "Pictures/Screenshots/".into(),
        name: name.into(),
        at: TODAY * 1440,
        width: size.0,
        height: size.1,
    }
}

/// Twelve pictures of one screen, a minute apart, and the newest one has both.
fn many() -> Vec<Shot> {
    let one = |i: usize| {
        let size = if i == 11 { (1920, 2160) } else { (1920, 1080) };
        shot(&format!("Screenshot_20261224-14{:02}00.png", i + 10), size)
    };
    (0..12).map(one).collect()
}

fn orders(app: &mut App) -> Vec<Order> {
    let all = app.take_effects().into_iter();
    all.filter_map(|effect| if let Effect::Shots(order) = effect { Some(order) } else { None })
        .collect()
}

/// Draws both screens until this time, and answers every question for a picture.
fn look(app: &mut App, painters: &mut [Painter; 2], from: f64, seconds: f64) -> f64 {
    let steps = (seconds * 60.0).round() as usize;
    for step in 0..=steps {
        let now = from + step as f64 / 60.0;
        app.tick(now);
        for (screen, painter) in [Screen::Upper, Screen::Lower].into_iter().zip(painters.iter_mut())
        {
            app.draw(screen, painter, now);
            painter.uploads.clear();
        }
        while let Some(request) = app.next_picture() {
            let image = Image::new(32, 18, [90, 120, 150, 255].repeat(32 * 18));
            app.art.put(&request, image);
        }
    }
    from + seconds
}

fn painters() -> [Painter; 2] {
    [Painter::new(Fonts::new(None)), Painter::new(Fonts::new(None))]
}

/// What stands on a screen, as far as a player can read it.
fn chosen(app: &mut App, now: f64) -> String {
    press(app, Button::X, now);
    match orders(app).pop() {
        Some(Order::Share(uri)) => uri.trim_start_matches("content://").to_owned(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn android_only_looks_while_the_page_is_open() {
    let mut app = app(Prefs::default());
    app.tick(0.5);
    assert_eq!(orders(&mut app), []);
    open(&mut app, 1.0);
    assert_eq!(orders(&mut app), [Order::Look]);
    app.set_shots(Reach::All, many(), 1.2);
    app.behind();
    app.tick(2.0);
    assert_eq!(orders(&mut app), [Order::Rest]);
    app.returned(3.0);
    app.tick(3.0);
    assert_eq!(orders(&mut app), [Order::Look], "what the player allows can have changed");
    app.rebuilt(4.0);
    app.tick(4.0);
    assert_eq!(orders(&mut app), [Order::Look], "the new window knows nothing of the old one");
    press(&mut app, Button::B, 5.0);
    app.tick(5.0);
    assert_eq!((app.panel(), app.view()), (Panel::Closed, View::Tab(Tab::Home)));
    assert_eq!(orders(&mut app), [Order::Rest]);
}

#[test]
fn access_is_asked_for_on_the_page_and_only_after_a_press() {
    let mut app = app(Prefs::default());
    open(&mut app, 1.0);
    app.set_shots(Reach::Nothing, Vec::new(), 1.1);
    look(&mut app, &mut painters(), 1.1, 0.5);
    assert_eq!(orders(&mut app), [Order::Look]);
    press(&mut app, Button::A, 2.0);
    assert_eq!(orders(&mut app), [Order::Ask]);
    // Only some of them: there is a way to more.
    app.set_shots(Reach::Some, many()[..2].to_vec(), 3.0);
    press(&mut app, Button::Down, 3.1);
    press(&mut app, Button::A, 3.2);
    assert_eq!(orders(&mut app), [Order::Ask]);
    // Without any, nothing can be shared or deleted.
    app.set_shots(Reach::All, Vec::new(), 4.0);
    look(&mut app, &mut painters(), 4.0, 0.3);
    for button in [Button::X, Button::Y, Button::L1, Button::Right, Button::Down] {
        press(&mut app, button, 5.0);
    }
    assert_eq!(orders(&mut app), []);
    press(&mut app, Button::A, 6.0);
    assert_eq!(app.panel(), Panel::Closed, "only Back is left");
}

#[test]
fn the_buttons_reach_every_picture_and_the_choice_stays_with_its_picture() {
    let mut app = app(Prefs::default());
    open(&mut app, 1.0);
    app.set_shots(Reach::All, many(), 1.1);
    assert_eq!(chosen(&mut app, 1.2), "Screenshot_20261224-142100.png", "the newest comes first");
    press(&mut app, Button::Left, 1.3);
    press(&mut app, Button::Up, 1.3);
    assert_eq!(chosen(&mut app, 1.4), "Screenshot_20261224-142100.png");
    (0..3).for_each(|_| press(&mut app, Button::Down, 1.5));
    (0..5).for_each(|_| press(&mut app, Button::Right, 1.5));
    assert_eq!(chosen(&mut app, 1.6), "Screenshot_20261224-141000.png", "the oldest is the last");
    press(&mut app, Button::Up, 1.7);
    assert_eq!(chosen(&mut app, 1.8), "Screenshot_20261224-141300.png");
    // A new picture comes in front of all others.
    let mut more = many();
    more.push(shot("Screenshot_20261224-150000.png", (1920, 1080)));
    app.set_shots(Reach::All, more.clone(), 2.0);
    assert_eq!(chosen(&mut app, 2.1), "Screenshot_20261224-141300.png");
    // The chosen one goes, and the next one takes its place.
    press(&mut app, Button::Y, 2.2);
    let gone = "content://Screenshot_20261224-141300.png";
    assert_eq!(orders(&mut app), [Order::Drop(gone.into())]);
    more.retain(|shot| shot.uri != gone);
    app.set_shots(Reach::All, more, 3.0);
    assert_eq!(chosen(&mut app, 3.1), "Screenshot_20261224-141200.png");
    app.set_shots(Reach::All, many()[..1].to_vec(), 4.0);
    assert_eq!(chosen(&mut app, 4.1), "Screenshot_20261224-141000.png");
}

#[test]
fn a_picture_finds_its_game_by_name_or_by_what_ran() {
    let mut app = app(Prefs::default());
    // The second game runs from 15:00 to 15:30 and pauses for a while.
    press(&mut app, Button::A, 0.0);
    press(&mut app, Button::Right, 1.0);
    app.prefs.ritual = cartigan_ui::prefs::Ritual::Off;
    press(&mut app, Button::A, 2.0);
    for _ in 0..2 {
        for effect in app.take_effects() {
            match effect {
                Effect::Check { launch, .. } => app.checked(launch, None, 2.0),
                Effect::Launch { launch, .. } => app.started(launch),
                _ => {}
            }
        }
    }
    assert!(matches!(app.view(), View::Playing), "{:?} {:?}", app.view(), app.toast());
    // The clock at the top is from the start of the game. The time since then counts too.
    app.home(1800.0);
    let ran = app.prefs.stretches.clone();
    let minute = TODAY * 1440 + 15 * 60;
    assert_eq!(ran.len(), 1);
    assert!((minute - 1..=minute).contains(&ran[0].from) && ran[0].to == minute + 30, "{ran:?}");
    press(&mut app, Button::B, 1801.0);
    let own = |name: &str, path: &str| Shot { path: path.into(), ..shot(name, (1920, 1080)) };
    let all = vec![
        own("Game 3 (Europe)-261220-120000.png", "RetroArch/screenshots/"),
        own("Screenshot_20261224-151000.png", "Pictures/Screenshots/"),
        own("Screenshot_20261224-190000.png", "Pictures/Screenshots/"),
        own("Game 9 (Europe)-261220-130000.png", "RetroArch/screenshots/"),
    ];
    press(&mut app, Button::B, 1804.0);
    while app.view() != View::Tab(Tab::Home) {
        press(&mut app, Button::B, 1805.0);
    }
    open(&mut app, 1806.0);
    app.set_shots(Reach::All, all, 1806.1);
    orders(&mut app);
    // All, the game that ran, the one that the name tells, and everything else.
    assert_eq!(chosen(&mut app, 1807.0), "Screenshot_20261224-190000.png");
    press(&mut app, Button::R1, 1808.0);
    assert_eq!(chosen(&mut app, 1808.1), "Screenshot_20261224-151000.png");
    press(&mut app, Button::R1, 1809.0);
    assert_eq!(chosen(&mut app, 1809.1), "Game 3 (Europe)-261220-120000.png");
    press(&mut app, Button::R1, 1810.0);
    assert_eq!(chosen(&mut app, 1810.1), "Screenshot_20261224-190000.png");
    press(&mut app, Button::Right, 1810.2);
    assert_eq!(chosen(&mut app, 1810.3), "Game 9 (Europe)-261220-130000.png");
    press(&mut app, Button::R1, 1811.0);
    press(&mut app, Button::Down, 1811.1);
    assert_eq!(chosen(&mut app, 1811.2), "Game 3 (Europe)-261220-120000.png", "all of them again");
}

#[test]
fn a_picture_of_both_screens_goes_back_to_both() {
    let mut app = app(Prefs::default());
    let mut painters = painters();
    open(&mut app, 1.0);
    app.set_shots(Reach::All, many(), 1.1);
    let now = look(&mut app, &mut painters, 1.1, 1.0);
    press(&mut app, Button::A, now);
    let now = look(&mut app, &mut painters, now, 1.0);
    // The whole lower screen belongs to it, so a finger anywhere leads back.
    let quads = painters.each_ref().map(|painter| painter.quads.len());
    assert!(quads.iter().all(|count| *count > 0), "{quads:?}");
    app.touch(Screen::Lower, Touch::Down, 1000.0, 60.0, now);
    app.touch(Screen::Lower, Touch::Up, 1000.0, 60.0, now + 0.05);
    let now = look(&mut app, &mut painters, now + 0.05, 1.0);
    assert_eq!(app.panel(), Panel::Gallery);
    assert_eq!(painters[1].quads.len(), 0, "the page is back");
    // The next one has only the upper screen, and the page stays below it.
    press(&mut app, Button::Right, now);
    press(&mut app, Button::A, now + 0.1);
    let now = look(&mut app, &mut painters, now + 0.1, 1.0);
    assert_eq!(painters[1].quads.len(), 0);
    press(&mut app, Button::B, now);
    assert_eq!(app.panel(), Panel::Gallery, "B leaves the whole screen first");
    press(&mut app, Button::B, now + 1.0);
    assert_eq!(app.panel(), Panel::Closed);
}

#[test]
fn a_finger_scrolls_the_page_and_turns_the_large_picture() {
    let mut app = app(Prefs::default());
    let mut painters = painters();
    open(&mut app, 1.0);
    app.set_shots(Reach::All, many(), 1.1);
    let mut now = look(&mut app, &mut painters, 1.1, 1.0);
    // Up by a third of the screen. No picture is chosen by that.
    app.touch(Screen::Lower, Touch::Down, 600.0, 800.0, now);
    for step in 1..=12 {
        now += 1.0 / 60.0;
        app.touch(Screen::Lower, Touch::Move, 600.0, 800.0 - 30.0 * step as f32, now);
    }
    app.touch(Screen::Lower, Touch::Up, 600.0, 440.0, now);
    now = look(&mut app, &mut painters, now, 1.2);
    assert_eq!(chosen(&mut app, now), "Screenshot_20261224-142100.png");
    // What is under a finger now is further down.
    app.touch(Screen::Lower, Touch::Down, 200.0, 780.0, now);
    app.touch(Screen::Lower, Touch::Up, 200.0, 780.0, now + 0.05);
    now = look(&mut app, &mut painters, now + 0.05, 0.6);
    assert_eq!(chosen(&mut app, now), "Screenshot_20261224-141200.png");
    // A flick on the upper screen turns one.
    let flick = |app: &mut App, way: f32, now: &mut f64| {
        app.touch(Screen::Upper, Touch::Down, 960.0, 500.0, *now);
        for step in 1..=5 {
            *now += 1.0 / 60.0;
            app.touch(Screen::Upper, Touch::Move, 960.0 + way * 40.0 * step as f32, 500.0, *now);
        }
        app.touch(Screen::Upper, Touch::Up, 960.0 + way * 200.0, 500.0, *now);
        *now += 1.0;
    };
    flick(&mut app, 1.0, &mut now);
    assert_eq!(chosen(&mut app, now), "Screenshot_20261224-141300.png");
    flick(&mut app, -1.0, &mut now);
    flick(&mut app, -1.0, &mut now);
    flick(&mut app, -1.0, &mut now);
    flick(&mut app, -1.0, &mut now);
    assert_eq!(chosen(&mut app, now), "Screenshot_20261224-141000.png", "the end holds");
    // One on its side is chosen by a tap, and one in the middle grows.
    now = look(&mut app, &mut painters, now, 0.6);
    app.touch(Screen::Upper, Touch::Down, 40.0, 500.0, now);
    app.touch(Screen::Upper, Touch::Up, 40.0, 500.0, now + 0.05);
    assert_eq!(chosen(&mut app, now + 0.1), "Screenshot_20261224-141100.png");
}

#[test]
fn a_full_picture_rests_and_asks_for_no_frames() {
    let mut app = app(Prefs { full_speed: 0, ..Prefs::default() });
    let mut painters = painters();
    open(&mut app, 1.0);
    app.set_shots(Reach::All, many(), 1.1);
    let now = look(&mut app, &mut painters, 1.1, 1.0);
    press(&mut app, Button::A, now);
    let now = look(&mut app, &mut painters, now, 2.0);
    for screen in [Screen::Upper, Screen::Lower] {
        assert!(app.next_frame(screen, now).is_none_or(|next| next > now + 0.2), "{screen:?}");
    }
    // The words go a little later, and that is the last thing that moves.
    let now = look(&mut app, &mut painters, now, 2.0);
    for screen in [Screen::Upper, Screen::Lower] {
        assert!(app.next_frame(screen, now).is_none_or(|next| next > now + 1.0), "{screen:?}");
    }
}

#[test]
fn every_window_shows_the_page_and_a_full_picture() {
    for (w, h) in WINDOWS {
        for reduced_motion in [false, true] {
            let mut app = app(Prefs { reduced_motion, ..Prefs::default() });
            let mut painters = painters();
            app.stand_alone(Some((w, h)));
            open(&mut app, 1.0);
            app.set_shots(Reach::All, many(), 1.1);
            let now = look(&mut app, &mut painters, 1.1, 1.0);
            let [_, page] = app.halves(now).expect("one window");
            assert!(page.x < w && page.y < h, "{w} x {h}");
            press(&mut app, Button::A, now);
            let now = look(&mut app, &mut painters, now, 1.0);
            let [_, page] = app.halves(now).expect("one window");
            assert!(page.x >= w || page.y >= h, "{w} x {h}: {page:?} is still in the way");
            // A finger anywhere leads back to the page.
            app.touch_alone(Touch::Down, w / 2.0, h / 2.0, now);
            app.touch_alone(Touch::Up, w / 2.0, h / 2.0, now + 0.05);
            let now = look(&mut app, &mut painters, now + 0.05, 1.0);
            let [_, page] = app.halves(now).expect("one window");
            assert!(page.x < w && page.y < h && app.panel() == Panel::Gallery, "{w} x {h}");
        }
    }
}

#[test]
fn thousands_of_pictures_cost_no_more_than_a_page() {
    let mut app = app(Prefs::default());
    let mut painters = painters();
    let drawn = |painters: &[Painter; 2]| {
        painters.each_ref().map(|p| (p.quads.len(), p.sprites.len())).map(|(a, b)| a + b)
    };
    // Every picture has a minute of its own, and some belong to a game.
    let shots: Vec<Shot> = (0..5_200)
        .map(|i| {
            let (day, hour, minute) = (i / 1440 + 1, i % 1440 / 60, i % 60);
            let name =
                if i % 3 == 0 { format!("Game {} (Europe)", i % 4) } else { "Screenshot".into() };
            let name = format!("{name}-2612{day:02}-{hour:02}{minute:02}00.png");
            shot(&name, (1920, 1080))
        })
        .collect();
    open(&mut app, 1.0);
    app.set_shots(Reach::All, shots[5_170..].to_vec(), 1.1);
    look(&mut app, &mut painters, 1.1, 1.0);
    let few = drawn(&painters);
    let since = std::time::Instant::now();
    app.set_shots(Reach::All, shots, 3.0);
    let sorted = since.elapsed();
    look(&mut app, &mut painters, 3.0, 1.0);
    let many = drawn(&painters);
    for (few, many) in few.into_iter().zip(many) {
        assert!(many <= few + 40, "{few} {many}");
    }
    // Down for a while, without an answer to any question for a picture.
    let mut slowest = std::time::Duration::ZERO;
    for step in 0..600 {
        let now = 5.0 + f64::from(step) / 60.0;
        if step % 4 == 0 {
            press(&mut app, Button::Down, now);
        }
        let since = std::time::Instant::now();
        app.tick(now);
        for (screen, painter) in [Screen::Upper, Screen::Lower].into_iter().zip(&mut painters) {
            app.draw(screen, painter, now);
            painter.uploads.clear();
        }
        slowest = slowest.max(since.elapsed());
    }
    println!("sorted in {sorted:?}, slowest frame {slowest:?}");
    let waiting = std::iter::from_fn(|| app.next_picture()).count();
    assert!(waiting <= 64, "{waiting} pictures wait");
}

//! Drives the whole interface the way a player does, without a screen.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use cartigan_core::game::Game;
use cartigan_ui::app::{Access, Any, Dock, LibraryState, Menu, Panel, Status, System, Tab, View};
use cartigan_ui::art::printed;
use cartigan_ui::audio::{Manner, Sound, render};
use cartigan_ui::avatar;
use cartigan_ui::charge::Port;
use cartigan_ui::clocks::Clocks;
use cartigan_ui::discord::Reach;
use cartigan_ui::finds::{Answer, Find, Reading};
use cartigan_ui::guest::{Guest, Order};
use cartigan_ui::haptics::Feel;
use cartigan_ui::mixer::Levels;
use cartigan_ui::notices::Notice;
use cartigan_ui::outfit::Outfit;
use cartigan_ui::power::Device;
use cartigan_ui::prefs::{
    Arrange, Face, Motion, NO_LIMIT, Prefs, Progress, Ritual, Rumble, Seat, Session,
};
use cartigan_ui::rest::Rest;
use cartigan_ui::scene::Wallpaper;
use cartigan_ui::surf::Web;
use cartigan_ui::text::Fonts;
use cartigan_ui::theme::{Theme, ThemeName};
use cartigan_ui::thor::{Knob, Thor};
use cartigan_ui::tones::Shape;
use cartigan_ui::trophies::{Account, Secret};
use cartigan_ui::{App, AppEntry, Button, Effect, Painter, Screen, Touch};

const SYSTEMS: [&str; 6] = ["SNES", "PS1", "3DS", "GBA", "Switch", "NES"];

fn game(i: usize) -> Game {
    Game {
        id: format!("id-{i}"),
        title: format!("Game {i:03}"),
        system: SYSTEMS[i % SYSTEMS.len()].into(),
        uri: format!("uri-{i}"),
        manual: (i % 3 == 0).then(|| format!("manual-{i}")),
        ..Game::default()
    }
}

/// Cartigan on its first page, with the folders.
fn home(prefs: Prefs, count: usize) -> App {
    let mut app = App::new(prefs, Fonts::new(None));
    let players = ["com.retroarch.aarch64", "org.azahar_emu.azahar", "dev.eden.eden_emulator"];
    app.set_apps(
        players
            .map(|p| AppEntry {
                package: p.into(),
                label: p.into(),
                media: false,
                category: -1,
                ..AppEntry::default()
            })
            .into(),
        0.0,
    );
    app.set_games((0..count).map(game).collect(), 0.0);
    app
}

/// Cartigan with the folder of all games open.
fn app(prefs: Prefs, count: usize) -> App {
    let mut app = home(prefs, count);
    if app.view() == View::Tab(Tab::Home) {
        press(&mut app, Button::A, 0.0);
        app.take_effects();
    }
    app
}

fn press(app: &mut App, button: Button, now: f64) {
    app.button(button, now);
    app.button_up(button, now);
    app.finish_bounce(now);
}

/// Answers every check with yes and returns what was launched.
fn launches(app: &mut App, now: f64) -> Vec<(String, bool)> {
    let mut found = Vec::new();
    loop {
        let effects = app.take_effects();
        if effects.is_empty() {
            return found;
        }
        for effect in effects {
            match effect {
                Effect::Check { launch, .. } => app.checked(launch, None, now),
                Effect::Launch { launch, uri, resume, .. } => {
                    assert!(app.wanted(launch));
                    app.started(launch);
                    found.push((uri, resume));
                }
                _ => {}
            }
        }
    }
}

fn number(app: &mut App) -> u32 {
    let mut numbers = app.take_effects().into_iter().filter_map(|effect| match effect {
        Effect::Check { launch, .. } | Effect::Launch { launch, .. } => Some(launch),
        _ => None,
    });
    numbers.next_back().expect("an attempt to launch")
}

/// Runs the clock in steps of a frame.
fn run(app: &mut App, from: f64, seconds: f64) -> f64 {
    for frame in 0..=(seconds * 120.0) as usize {
        app.tick(from + frame as f64 / 120.0);
    }
    from + seconds
}

#[test]
fn the_full_ritual_checks_the_game_first_and_then_launches_it_once() {
    let mut app = app(Prefs::default(), 20);
    press(&mut app, Button::Right, 1.0);
    app.take_effects();
    press(&mut app, Button::A, 2.0);
    let effects = app.take_effects();
    let check = effects.iter().find_map(|effect| match effect {
        Effect::Check { launch, uri, .. } if uri == "uri-1" => Some(*launch),
        _ => None,
    });
    run(&mut app, 2.0, 6.0);
    assert!(launches(&mut app, 8.0).is_empty(), "waits for the check");
    app.checked(check.unwrap(), None, 8.0);
    assert_eq!(launches(&mut app, 8.0), [("uri-1".to_owned(), false)]);
    assert_eq!(app.view(), View::Playing);
}

#[test]
fn any_button_skips_the_ritual_and_b_cancels_it_on_every_frame() {
    for frame in 0..(3.39 * 60.0) as usize {
        let time = 2.0 + frame as f64 / 60.0;
        for button in [Button::A, Button::Start, Button::B] {
            let mut app = app(Prefs::default(), 20);
            press(&mut app, Button::A, 2.0);
            app.tick(time);
            press(&mut app, button, time);
            let expected = usize::from(button != Button::B);
            assert_eq!(launches(&mut app, time).len(), expected, "{button:?} at {time}");
            run(&mut app, time, 4.0);
            assert_eq!(launches(&mut app, time + 4.0).len(), 0);
        }
    }
}

#[test]
fn the_machine_of_every_system_takes_its_game_on_every_window() {
    let mut painter = Painter::new(Fonts::new(None));
    for (number, system) in cartigan_core::systems::names().enumerate() {
        let mut app = match number % 3 {
            0 => app(Prefs { swap_screens: number % 2 == 0, ..Prefs::default() }, 0),
            _ => alone(WINDOWS[number % WINDOWS.len()], Prefs::default()),
        };
        app.set_games(vec![Game { system: system.into(), ..game(0) }], 1.0);
        if app.view() == View::Tab(Tab::Home) {
            press(&mut app, Button::A, 1.0);
        }
        app.take_effects();
        press(&mut app, Button::A, 2.0);
        for effect in app.take_effects() {
            if let Effect::Check { launch, .. } = effect {
                app.checked(launch, None, 2.0);
            }
        }
        for step in 0..20 {
            let now = 2.01 + 0.1 * f64::from(step);
            app.tick(now);
            for screen in [Screen::Upper, Screen::Lower] {
                app.draw(screen, &mut painter, now);
            }
            assert!(matches!(app.view(), View::Ritual { .. }), "{system} at {now}");
        }
        app.tick(4.2);
        assert_eq!(app.view(), View::Playing, "{system}");
    }
}

#[test]
fn a_quick_insert_stays_as_short_as_it_was() {
    let mut app = app(Prefs { ritual: Ritual::Quick, ..Prefs::default() }, 20);
    press(&mut app, Button::A, 2.0);
    let launch = number(&mut app);
    app.checked(launch, None, 2.0);
    app.tick(2.6);
    assert!(matches!(app.view(), View::Ritual { .. }));
    app.tick(2.75);
    assert_eq!(app.view(), View::Playing);
}

#[test]
fn a_missing_game_puts_the_cartridge_back() {
    let mut app = app(Prefs::default(), 20);
    press(&mut app, Button::A, 1.0);
    let launch = number(&mut app);
    app.checked(launch, Some("This game's file is missing."), 1.4);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    assert_eq!(app.toast(), Some("This game's file is missing."));
    run(&mut app, 1.4, 4.0);
    assert!(launches(&mut app, 5.4).is_empty());
    assert_eq!(app.prefs.session, None);
}

fn playing(prefs: Prefs) -> App {
    let mut app = app(Prefs { ritual: Ritual::Off, ..prefs }, 20);
    press(&mut app, Button::A, 10.0);
    assert_eq!(launches(&mut app, 10.0).len(), 1);
    app
}

fn inserted(app: &App) -> Option<&str> {
    app.prefs.session.as_ref().map(|session| session.id.as_str())
}

/// Pauses the first game and presses Play twice on the second one.
fn swapping() -> App {
    let mut app = playing(Prefs::default());
    app.home(20.0);
    press(&mut app, Button::B, 21.0);
    press(&mut app, Button::Right, 23.0);
    app.take_effects();
    press(&mut app, Button::A, 24.0);
    assert!(launches(&mut app, 24.0).is_empty());
    assert_eq!(app.toast(), Some("Game 000 is still inserted. Play again to swap it."));
    press(&mut app, Button::A, 25.0);
    app
}

#[test]
fn a_paused_game_survives_when_another_one_does_not_start() {
    // Its file is missing.
    let mut app = swapping();
    let launch = number(&mut app);
    app.checked(launch, Some("Missing"), 25.1);
    assert_eq!((app.view(), inserted(&app)), (View::Tab(Tab::Collection), Some("id-0")));
    // The emulator refuses it.
    let mut app = swapping();
    let launch = number(&mut app);
    app.checked(launch, None, 25.1);
    assert_eq!(inserted(&app), Some("id-1"));
    app.take_effects();
    app.launch_failed(launch, "Refused", 25.2);
    assert_eq!((app.view(), inserted(&app)), (View::Tab(Tab::Collection), Some("id-0")));
    assert!(
        app.take_effects().contains(&Effect::SavePrefs),
        "or it is gone when Android ends Cartigan"
    );
    // The game itself can't come back right now.
    app.home(26.0);
    press(&mut app, Button::A, 27.0);
    let launch = number(&mut app);
    app.launch_failed(launch, "Refused", 27.1);
    assert_eq!((app.view(), inserted(&app)), (View::Paused, Some("id-0")));
    press(&mut app, Button::A, 28.0);
    assert_eq!(launches(&mut app, 28.0), [("uri-0".to_owned(), true)]);
}

#[test]
fn home_right_before_the_emulator_opens_takes_the_launch_back() {
    let mut app = swapping();
    let launch = number(&mut app);
    app.checked(launch, None, 25.1);
    app.home(25.2);
    assert!(!app.wanted(launch));
    assert!(launches(&mut app, 25.2).is_empty());
    assert_eq!((app.view(), inserted(&app)), (View::Paused, Some("id-0")));
}

#[test]
fn a_card_that_never_answers_gives_the_game_back() {
    let mut app = swapping();
    app.take_effects();
    run(&mut app, 25.0, 11.0);
    assert_eq!((app.view(), inserted(&app)), (View::Tab(Tab::Collection), Some("id-0")));
    assert!(app.toast().is_some());
}

#[test]
fn a_late_answer_about_another_game_changes_nothing() {
    let mut app = app(Prefs::default(), 20);
    press(&mut app, Button::A, 1.0);
    let old = number(&mut app);
    press(&mut app, Button::B, 1.2);
    press(&mut app, Button::Right, 1.4);
    press(&mut app, Button::A, 1.6);
    let new = number(&mut app);
    app.checked(old, Some("Missing"), 1.7);
    assert!(matches!(app.view(), View::Ritual { .. }));
    app.checked(new, None, 1.8);
    press(&mut app, Button::A, 1.9);
    assert_eq!(app.view(), View::Playing);
    app.launch_failed(old, "Refused", 2.0);
    assert_eq!((app.view(), inserted(&app)), (View::Playing, Some("id-1")));
}

#[test]
fn a_rescan_during_the_ritual_never_starts_another_game() {
    let mut app = app(Prefs::default(), 20);
    press(&mut app, Button::Right, 0.5);
    press(&mut app, Button::A, 1.0);
    let launch = number(&mut app);
    app.set_games((5..20).map(game).collect(), 1.5);
    app.checked(launch, None, 1.6);
    run(&mut app, 1.6, 4.0);
    assert!(launches(&mut app, 5.6).is_empty());
    assert_eq!(app.view(), View::Tab(Tab::Collection));
}

#[test]
fn nothing_starts_before_the_emulators_are_known_but_resuming_works() {
    let mut app = App::new(Prefs::default(), Fonts::new(None));
    app.set_games((0..9).map(game).collect(), 0.0);
    press(&mut app, Button::A, 1.0);
    assert!(launches(&mut app, 1.0).is_empty());
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    let saved = playing(Prefs::default()).prefs;
    let mut app = App::new(saved, Fonts::new(None));
    app.set_games((0..9).map(game).collect(), 20.0);
    press(&mut app, Button::A, 21.0);
    let resumed = app.take_effects().into_iter().find_map(|effect| match effect {
        Effect::Launch { player, resume: true, .. } => player,
        _ => None,
    });
    assert_eq!(resumed.as_deref(), Some("com.retroarch.aarch64"));
}

#[test]
fn only_time_in_the_game_counts() {
    let mut app = playing(Prefs::default());
    app.sleep(true, 40.0);
    app.sleep(false, 30_000.0);
    app.home(30_020.0);
    assert_eq!(app.prefs.play_seconds["id-0"], 50);
    // A restart in between makes the saved start time meaningless.
    let mut prefs = playing(Prefs::default()).prefs;
    prefs.session.as_mut().unwrap().boot = 7;
    let mut app = App::new(prefs, Fonts::new(None));
    app.booted(8);
    app.set_games((0..9).map(game).collect(), 9000.0);
    assert_eq!(app.view(), View::Paused);
    assert_eq!(app.prefs.play_seconds.get("id-0").copied().unwrap_or(0), 0);
    // Nothing runs after a restart, so the game starts again instead of coming back.
    press(&mut app, Button::A, 9001.0);
    assert_eq!(launches(&mut app, 9001.0), [("uri-0".to_owned(), false)]);
}

#[test]
fn the_activity_log_knows_what_was_played_and_leads_to_the_game() {
    let mut app = playing(Prefs::default());
    app.status.day = 20_811;
    app.status.minute = 600;
    app.home(80.0);
    let seconds = app.prefs.play_seconds["id-0"];
    assert!(seconds > 0);
    assert_eq!(app.prefs.diary[&20_811]["id-0"], seconds);
    assert_eq!(app.prefs.starts["id-0"], 1);
    app.home(82.0);
    assert_eq!(app.view(), View::Tab(Tab::Home));
    room(&mut app, DIARY, 83.0);
    assert_eq!(app.panel(), Panel::Activity);
    press(&mut app, Button::A, 85.0);
    assert_eq!((app.panel(), app.view()), (Panel::Closed, View::Tab(Tab::Collection)));
}

#[test]
fn home_in_the_app_folder_never_points_past_the_first_folder() {
    let mut app =
        home(Prefs { folder_order: vec!["media".into(), "all".into()], ..Prefs::default() }, 3);
    let names = ["alarm", "atlas", "music", "notes", "paint", "radio"];
    app.set_apps(names.iter().map(app_entry).collect(), 0.0);
    press(&mut app, Button::Select, 1.0);
    for step in 0..4 {
        press(&mut app, Button::Right, 1.1 + 0.1 * f64::from(step));
    }
    app.home(2.0);
    press(&mut app, Button::A, 3.0);
    run(&mut app, 3.0, 1.0);
    let fonts = Fonts::new(None);
    app.draw(Screen::Lower, &mut Painter::new(fonts), 4.0);
}

#[test]
fn nothing_interrupts_or_outlives_an_eject() {
    let mut app = playing(Prefs::default());
    app.home(20.0);
    app.button(Button::A, 21.0);
    app.home(21.1);
    run(&mut app, 21.1, 2.0);
    assert_eq!(inserted(&app), Some("id-0"), "leaving the page lets go of A");
    app.home(24.0);
    app.button(Button::A, 24.5);
    app.let_go();
    app.button_up(Button::A, 24.6);
    assert!(launches(&mut app, 24.6).is_empty(), "a cancelled press does nothing");
    app.button(Button::A, 25.0);
    let now = run(&mut app, 25.0, 0.8);
    for (x, y) in [(200.0, 980.0), (620.0, 980.0), (1000.0, 980.0)] {
        app.touch(Screen::Lower, Touch::Down, x, y, now);
        app.touch(Screen::Lower, Touch::Up, x, y, now);
    }
    run(&mut app, now, 1.0);
    assert!(launches(&mut app, now + 1.0).is_empty());
    assert_eq!((app.view(), inserted(&app)), (View::Tab(Tab::Home), None));
}

#[test]
fn a_choice_from_a_newer_version_keeps_the_rest() {
    let mut prefs = Prefs { favorites: ["a".to_owned()].into(), ..Prefs::default() };
    let newer = prefs.to_json().replace("\"Full\"", "\"Hologram\"");
    assert_ne!(newer, prefs.to_json());
    prefs.ritual = Ritual::default();
    assert_eq!(Prefs::parse(&newer), Some(prefs));
}

#[test]
fn home_keeps_the_game_inserted_and_a_resumes_it() {
    let mut app = playing(Prefs::default());
    app.home(70.0);
    assert_eq!(app.view(), View::Paused);
    assert_eq!(app.prefs.play_seconds["id-0"], 60);
    app.button(Button::A, 80.0);
    run(&mut app, 80.0, 0.3);
    assert!(launches(&mut app, 80.3).is_empty(), "waits for the release");
    app.button_up(Button::A, 80.3);
    assert_eq!(launches(&mut app, 80.3), [("uri-0".to_owned(), true)]);
    // Only time in the game counts.
    app.home(110.3);
    assert_eq!(app.prefs.play_seconds["id-0"], 90);
}

#[test]
fn holding_a_ejects_without_launching() {
    let mut app = playing(Prefs::default());
    app.home(20.0);
    app.button(Button::A, 21.0);
    let now = run(&mut app, 21.0, 1.5);
    app.button_up(Button::A, now);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    assert_eq!(app.prefs.session, None);
    assert!(launches(&mut app, 34.0).is_empty());
}

#[test]
fn a_paused_game_stays_in_while_browsing() {
    let mut app = playing(Prefs::default());
    app.home(20.0);
    press(&mut app, Button::B, 21.0);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    assert!(app.prefs.session.is_some());
    // The game is still the chosen one, and A goes straight back in.
    assert_eq!(app.game_name(), "Game 000");
    press(&mut app, Button::A, 22.0);
    assert_eq!(launches(&mut app, 34.0), [("uri-0".to_owned(), true)]);
    // Another game takes its place.
    app.home(30.0);
    press(&mut app, Button::B, 31.0);
    press(&mut app, Button::Right, 33.0);
    press(&mut app, Button::A, 33.5);
    press(&mut app, Button::A, 34.0);
    assert_eq!(launches(&mut app, 34.0), [("uri-1".to_owned(), false)]);
    assert_eq!(app.prefs.session.as_ref().unwrap().id, "id-1");
}

#[test]
fn a_game_that_closes_by_itself_comes_out() {
    let mut app = playing(Prefs::default());
    app.returned(40.0);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    assert_eq!(app.prefs.session, None);
    assert_eq!(app.prefs.play_seconds["id-0"], 30);
}

#[test]
fn the_inserted_game_survives_android_closing_cartigan() {
    let session = |since| Prefs {
        session: Some(Session { id: "id-4".into(), since, played: 5.0, ..Session::default() }),
        ..Prefs::default()
    };
    let saved = |prefs: &Prefs| Prefs::parse(&prefs.to_json()).unwrap();
    let mut prefs = saved(&session(Some(100.0)));
    let mut restored = App::new(prefs.clone(), Fonts::new(None));
    restored.set_games((0..9).map(game).collect(), 160.0);
    assert_eq!(restored.view(), View::Paused);
    assert_eq!(restored.prefs.play_seconds["id-4"], 60);
    // After the device restarts, its clock is behind. Nothing is added or lost.
    let mut restarted = App::new(prefs.clone(), Fonts::new(None));
    restarted.set_games((0..9).map(game).collect(), 3.0);
    assert_eq!(restarted.view(), View::Paused);
    assert_eq!(restarted.prefs.play_seconds["id-4"], 0);
    // A game that is gone can't be inserted.
    prefs.session.as_mut().unwrap().id = "gone".into();
    let app = app(prefs, 9);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    assert_eq!(app.prefs.session, None);
}

#[test]
fn folders_open_in_place_and_home_goes_back_to_the_first_one() {
    let prefs = Prefs {
        recent: vec!["id-7".into(), "id-2".into()],
        favorites: ["id-1", "id-2", "id-9"].map(String::from).into(),
        face: Face::Together,
        ..Prefs::default()
    };
    let mut app = home(prefs, 20);
    assert_eq!((app.view(), app.shown_count()), (View::Tab(Tab::Home), 20));
    // The last game, all games, favorites, recent, and then the systems.
    for (step, count) in [20, 3, 2, 3].into_iter().enumerate() {
        press(&mut app, Button::Down, 1.0 + step as f64);
        assert_eq!((app.view(), app.shown_count()), (View::Tab(Tab::Home), count));
    }
    press(&mut app, Button::Up, 5.0);
    press(&mut app, Button::A, 6.0);
    assert_eq!((app.view(), app.game_name()), (View::Tab(Tab::Collection), "Game 007"));
    press(&mut app, Button::Right, 7.0);
    assert_eq!(app.game_name(), "Game 002");
    press(&mut app, Button::B, 8.0);
    assert_eq!((app.view(), app.shown_count()), (View::Tab(Tab::Home), 2));
    press(&mut app, Button::A, 9.0);
    app.home(10.0);
    assert_eq!((app.view(), app.shown_count()), (View::Tab(Tab::Home), 20));
}

#[test]
fn a_rescan_keeps_the_selected_game() {
    let mut app = app(Prefs::default(), 20);
    for (step, button) in
        [Button::Right, Button::Right, Button::Right, Button::Down].iter().enumerate()
    {
        press(&mut app, *button, step as f64);
    }
    assert_eq!(app.game_name(), "Game 007");
    app.set_games((3..90).map(game).collect(), 9.0);
    assert_eq!(app.game_name(), "Game 007");
}

#[test]
fn changing_the_density_keeps_the_selected_game() {
    let mut app = app(Prefs::default(), 200);
    for step in 0..60 {
        press(&mut app, Button::Right, f64::from(step));
    }
    // Four games to a line and three lines to a leaf, so this is the start of the 16th leaf.
    assert_eq!(app.game_name(), "Game 180");
    press(&mut app, Button::Start, 61.0);
    for _ in 0..13 {
        press(&mut app, Button::Down, 62.0);
    }
    let columns = app.prefs.columns;
    press(&mut app, Button::Right, 64.0);
    assert_ne!(app.prefs.columns, columns);
    press(&mut app, Button::B, 65.0);
    assert_eq!(app.game_name(), "Game 180");
}

#[test]
fn a_still_screen_asks_for_no_frames() {
    // With music it would wake up once, when the song is over.
    let still = Prefs { waves: false, motion: Motion::Still, music_on: false, ..Prefs::default() };
    let mut app = app(still, 40);
    let mut painter = Painter::new(Fonts::new(None));
    press(&mut app, Button::Right, 1.0);
    let now = run(&mut app, 1.0, 12.0);
    for screen in [Screen::Upper, Screen::Lower] {
        app.draw(screen, &mut painter, now - 1.0);
    }
    for screen in [Screen::Upper, Screen::Lower] {
        app.draw(screen, &mut painter, now);
        assert_eq!(app.next_frame(screen, now), None);
    }
    // A running game keeps the panel moving, but only as fast as it needs.
    app.prefs.ritual = Ritual::Off;
    press(&mut app, Button::A, now);
    assert_eq!(launches(&mut app, now).len(), 1);
    let wait = |app: &App, now: f64| app.next_frame(Screen::Lower, now).unwrap() - now;
    let clock = wait(&app, now + 5.0);
    assert!(clock > 0.0 && clock <= 1.0, "nothing but the clock moves: {clock}");
    app.prefs.motion = Motion::Sway;
    let pace = |app: &App, from: f64| {
        let next = app.next_frame(Screen::Lower, from).unwrap();
        app.next_frame(Screen::Lower, next + 0.001).unwrap() - next
    };
    assert!((pace(&app, now + 5.0) - 1.0 / 60.0).abs() < 1e-6);
    assert!((pace(&app, now + 60.0) - 1.0 / 30.0).abs() < 1e-6, "calmer in the dark");
    assert!((pace(&app, now + 300.0) - 1.0).abs() < 1e-6, "the game has the device to itself");
    app.prefs.motion = Motion::Still;
    assert!(wait(&app, now + 45.5) < 0.05, "it still goes dark");
    app.prefs.black_when_dim = true;
    assert!(app.next_frame(Screen::Lower, now + 60.0).is_none(), "black costs nothing");
}

#[test]
fn a_game_that_never_started_is_not_kept_as_inserted() {
    let mut app = app(Prefs { ritual: Ritual::Off, ..Prefs::default() }, 20);
    press(&mut app, Button::A, 10.0);
    for effect in app.take_effects() {
        if let Effect::Check { launch, .. } = effect {
            app.checked(launch, None, 10.0);
        }
    }
    assert_eq!(inserted(&app), Some("id-0"));
    app.take_effects();
    // Android never opened the emulator.
    app.home(11.0);
    assert_eq!(inserted(&app), None);
    assert!(app.take_effects().contains(&Effect::SavePrefs));
}

#[test]
fn the_panel_of_a_running_game_follows_fingers_and_celebrates_a_new_badge() {
    let mut app = playing(Prefs::default());
    let mut painter = Painter::new(Fonts::new(None));
    let mut look = |app: &mut App, now: f64| {
        app.tick(now);
        app.draw(Screen::Lower, &mut painter, now);
        (painter.sprites.len(), painter.bodies.len() + painter.quads.len())
    };
    let (_, pieces) = look(&mut app, 12.0);
    assert!(pieces > 0, "the game floats there");
    // Every bubble has something to do, and a tap beside them only makes rings.
    app.take_effects();
    tap(&mut app, 900.0, 300.0, 13.0);
    assert_eq!((app.panel(), app.view()), (Panel::Closed, View::Playing));
    tap(&mut app, 106.0, 980.0, 14.0);
    assert_eq!(app.panel(), Panel::Mixer);
    press(&mut app, Button::B, 15.0);
    // A finger on the game turns it, and it rolls on at the full rate.
    app.touch(Screen::Lower, Touch::Down, 290.0, 360.0, 20.0);
    app.touch(Screen::Lower, Touch::Move, 500.0, 360.0, 20.1);
    app.touch(Screen::Lower, Touch::Up, 500.0, 360.0, 20.12);
    assert_eq!(app.next_frame(Screen::Lower, 20.2), Some(20.2));

    // Without an account nothing is asked.
    assert!(asked(&mut app).is_empty());
    app.account = Some(Account { user: "moss".into(), key: "key".into() });
    app.tick(400.0);
    let name = app.game_name().to_owned();
    let list = format!(r#"[{{"GameID":7,"Title":"{name}","NumPossibleAchievements":2}}]"#);
    let question = asked(&mut app);
    app.answered(question[0].0, question[0].1, 200, r#"{"User":"moss"}"#, 400.1);
    let question = asked(&mut app);
    app.answered(question[0].0, question[0].1, 200, &list, 400.2);
    let page = |day: &str| {
        format!(
            r#"{{"ID":7,"Achievements":{{"1":{{"Title":"First","BadgeName":"11"{day}}},
                "2":{{"Title":"Second","BadgeName":"12"}}}}}}"#
        )
    };
    let question = asked(&mut app);
    let badges = question.iter().find(|question| question.2.contains("g=7&")).unwrap();
    app.answered(badges.0, badges.1, 200, &page(""), 400.5);
    let calm = look(&mut app, 401.0).0;
    app.tick(500.0);
    let question = asked(&mut app);
    let badges = question.iter().find(|question| question.2.contains("g=7&")).unwrap();
    assert_eq!(app.dim(500.0), 1.0);
    app.answered(badges.0, badges.1, 200, &page(r#","DateEarned":"2026-12-25 10:00:00""#), 500.2);
    assert_eq!(app.dim(500.3), 0.0, "the panel lights up for it");
    assert!(look(&mut app, 501.0).0 > calm + 30);
    // The first tap only ends the celebration.
    tap(&mut app, 1100.0, 980.0, 502.0);
    assert_eq!(app.view(), View::Playing);
    tap(&mut app, 1100.0, 980.0, 503.0);
    assert_ne!(app.view(), View::Playing);
}

#[test]
fn touch_acts_on_release_and_not_after_a_drag() {
    let mut app = app(Prefs { ritual: Ritual::Off, ..Prefs::default() }, 60);
    // The second game of the first row.
    let (x, y) = (440.0, 240.0);
    app.touch(Screen::Lower, Touch::Down, x, y, 1.0);
    assert_eq!(app.game_name(), "Game 000");
    app.touch(Screen::Lower, Touch::Up, x, y, 1.1);
    assert_eq!(app.game_name(), "Game 001");
    app.touch(Screen::Lower, Touch::Down, x, y, 2.0);
    app.touch(Screen::Lower, Touch::Move, x, y - 200.0, 2.1);
    app.touch(Screen::Lower, Touch::Up, x, y - 200.0, 2.2);
    assert_eq!(app.game_name(), "Game 001");
    assert!(launches(&mut app, 34.0).is_empty());
}

#[test]
fn the_first_touch_only_wakes_a_dimmed_panel() {
    let mut app = playing(Prefs::default());
    assert_eq!(app.dim(60.0), 1.0);
    app.touch(Screen::Lower, Touch::Down, 1100.0, 980.0, 60.0);
    app.touch(Screen::Lower, Touch::Up, 1100.0, 980.0, 60.1);
    assert_eq!(app.view(), View::Playing);
    assert_eq!(app.dim(60.2), 0.0);
}

#[test]
fn sounds_are_short_clean_and_follow_the_volume() {
    for sound in Sound::ALL {
        let samples = render(sound, Manner::default());
        assert!((4_000..300_000).contains(&samples.len()), "{sound:?} {}", samples.len());
        assert!(samples.iter().any(|v| v.abs() > 0.03), "{sound:?} is silent");
        // It ends quietly, so stopping doesn't click.
        assert!(samples[samples.len() - 40..].iter().all(|v| v.abs() < 0.01), "{sound:?}");
    }
    let mut app = app(Prefs { volume: 0, ..Prefs::default() }, 20);
    press(&mut app, Button::Right, 1.0);
    assert!(!app.take_effects().iter().any(|e| matches!(e, Effect::Sound(..))));
}

#[test]
fn a_sound_never_comes_twice_in_a_row_and_the_usual_ones_are_ready() {
    let mut app = app(Prefs::default(), 20);
    let ready = app.next_sounds();
    assert_eq!(ready.len(), 24);
    assert!(app.next_sounds().is_empty(), "nothing changed");
    let heard = [(); 4].map(|()| app.number(Sound::Move));
    assert!(heard.iter().all(|number| ready.contains(number)));
    assert!(heard.windows(2).all(|two| two[0] != two[1]));
    app.prefs.clicks = true;
    let clicks = app.next_sounds();
    assert!(clicks.len() == 24 && !clicks.iter().any(|number| ready.contains(number)));
}

/// Types on the keyboard that is showing.
fn write(app: &mut App, text: &str, now: f64) {
    text.chars().for_each(|c| app.type_char(c, now));
}

fn tap(app: &mut App, x: f32, y: f32, now: f64) {
    app.touch(Screen::Lower, Touch::Down, x, y, now);
    app.touch(Screen::Lower, Touch::Up, x, y, now);
    app.finish_bounce(now);
}

fn levels(media: u8) -> Levels {
    Levels { now: [media, 5, 6], min: [0; 3], max: [15, 7, 7], output: "Speakers".into() }
}

#[test]
fn the_volume_buttons_and_the_sliders_move_the_same_volume() {
    let level = |app: &mut App| {
        app.take_effects().into_iter().rev().find_map(|effect| match effect {
            Effect::Level { stream, level } => Some((stream, level)),
            _ => None,
        })
    };
    let mut app = home(Prefs::default(), 20);
    app.set_levels(levels(9), 1.0);
    app.rocker(1, 2.0);
    assert_eq!(level(&mut app), Some((0, 10)));
    // Mute remembers how loud it was.
    app.rocker(0, 3.0);
    assert_eq!(level(&mut app), Some((0, 0)));
    app.rocker(0, 4.0);
    assert_eq!(level(&mut app), Some((0, 10)));
    app.set_levels(levels(15), 5.0);
    app.rocker(1, 6.0);
    assert_eq!(level(&mut app), None);
    // On the page: the notifications are the fifth slider. A finger drags the first.
    app.set_ayn(true, 7.0);
    room(&mut app, QUICK, 7.0);
    app.button(Button::A, 8.0);
    assert_eq!(app.panel(), Panel::Mixer);
    (0..4).for_each(|_| app.button(Button::Down, 9.0));
    app.button(Button::Left, 9.0);
    assert_eq!(level(&mut app), Some((1, 4)));
    app.touch(Screen::Lower, Touch::Down, 700.0, 250.0, 10.0);
    app.touch(Screen::Lower, Touch::Move, 20.0, 700.0, 10.1);
    app.touch(Screen::Lower, Touch::Up, 20.0, 700.0, 10.2);
    assert_eq!(level(&mut app), Some((0, 0)));
    app.button(Button::B, 11.0);
    assert_eq!(app.panel(), Panel::Closed);
}

/// Somebody who turned it all the way down may have headphones on.
#[test]
fn sound_that_was_turned_down_comes_back_quietly() {
    let mut app = home(Prefs::default(), 20);
    let now = |app: &mut App| {
        app.take_effects().into_iter().rev().find_map(|effect| match effect {
            Effect::Level { stream: 0, level } => Some(level),
            _ => None,
        })
    };
    app.set_levels(levels(14), 1.0);
    app.rocker(0, 2.0);
    app.rocker(0, 3.0);
    assert_eq!(now(&mut app), Some(14), "muted and back, nothing between");
    for _ in 0..14 {
        app.rocker(-1, 4.0);
        app.release_volume();
    }
    assert_eq!(now(&mut app), Some(0));
    app.rocker(0, 5.0);
    assert_eq!(now(&mut app), Some(3));
    // The same when another app did it.
    app.set_levels(levels(14), 6.0);
    app.rocker(0, 7.0);
    app.set_levels(levels(1), 8.0);
    app.set_levels(levels(0), 9.0);
    app.rocker(0, 10.0);
    assert_eq!(now(&mut app), Some(3));
}

/// Whether the bar with the volume shows on the lower screen.
fn bar_shows(app: &mut App, now: f64) -> bool {
    let sprites = |app: &mut App| {
        let mut painter = Painter::new(Fonts::new(None));
        painter.begin(1240.0, 1080.0);
        app.draw(Screen::Lower, &mut painter, now);
        painter.sprites.len()
    };
    let with = sprites(app);
    app.volume_above(now);
    with > sprites(app)
}

#[test]
fn a_press_that_shows_above_needs_no_second_bar_below() {
    let mut app = playing(Prefs::default());
    app.set_levels(levels(9), 20.0);
    app.set_levels(levels(10), 30.0);
    assert!(bar_shows(&mut app, 30.5), "Android's own slider moved it");
    // From now on, the slider on top of the app above shows it.
    app.set_levels(levels(11), 31.0);
    assert!(!bar_shows(&mut app, 31.5));
    app.set_levels(levels(12), 50.0);
    assert!(bar_shows(&mut app, 50.5), "much later, it is somebody else again");
}

#[test]
fn the_slider_in_every_app_waits_for_android_and_can_be_turned_off() {
    let mut app = home(Prefs::default(), 20);
    assert!(app.prefs.volume_everywhere, "it is there once Android allows it");
    room(&mut app, SETTINGS, 1.0);
    press(&mut app, Button::R1, 1.1);
    press(&mut app, Button::R1, 1.2);
    (0..3).for_each(|_| press(&mut app, Button::Down, 1.3));
    app.take_effects();
    press(&mut app, Button::Right, 1.4);
    assert!(!app.take_effects().contains(&Effect::SavePrefs), "nothing to choose yet");
    assert!(app.prefs.volume_everywhere);
    press(&mut app, Button::A, 1.5);
    assert!(app.take_effects().contains(&Effect::Allow(Access::Ayn)));
    app.set_ayn(true, 2.0);
    press(&mut app, Button::A, 2.1);
    assert!(!app.prefs.volume_everywhere);
    assert!(app.take_effects().contains(&Effect::SavePrefs));
    press(&mut app, Button::Left, 2.2);
    assert!(app.prefs.volume_everywhere);
}

#[test]
fn an_app_can_keep_the_volume_buttons() {
    let mut app = home(Prefs::default(), 20);
    app.set_apps(vec![app_entry(&"reader"), app_entry(&"video")], 1.0);
    let second = |app: &mut App, now: f64| {
        press(app, Button::Y, now);
        assert_eq!(app.panel(), Panel::Menu(Menu::App));
        press(app, Button::Down, now);
        app.take_effects();
        press(app, Button::A, now);
        let effects = app.take_effects();
        if app.panel() != Panel::Closed {
            press(app, Button::B, now);
        }
        effects
    };
    press(&mut app, Button::Select, 2.0);
    // Without the slider there is nothing to keep, and the information about the app comes next.
    assert!(second(&mut app, 3.0).contains(&Effect::AppInfo("reader".into())));
    app.set_ayn(true, 4.0);
    assert!(!second(&mut app, 5.0).contains(&Effect::AppInfo("reader".into())));
    assert!(app.prefs.own_buttons.contains("reader"));
    let saved = Prefs::parse(&app.prefs.to_json()).unwrap();
    assert_eq!(saved.own_buttons, app.prefs.own_buttons);
    let over: serde_json::Value = serde_json::from_str(&cartigan_ui::over::text(&saved)).unwrap();
    assert_eq!(over["volume"]["apart"], serde_json::json!(["reader"]));
    second(&mut app, 6.0);
    assert!(app.prefs.own_buttons.is_empty());
}

#[test]
fn a_volume_with_a_floor_goes_down_to_it_and_no_further() {
    let mut app = home(Prefs::default(), 20);
    app.set_levels(Levels { min: [0, 0, 1], ..levels(9) }, 1.0);
    app.set_ayn(true, 1.0);
    room(&mut app, QUICK, 7.0);
    app.button(Button::A, 8.0);
    (0..5).for_each(|_| app.button(Button::Down, 9.0));
    app.take_effects();
    (0..20).for_each(|_| app.button(Button::Left, 9.5));
    let lowest = app.take_effects().into_iter().rev().find_map(|effect| match effect {
        Effect::Level { stream: 2, level } => Some(level),
        _ => None,
    });
    assert_eq!(lowest, Some(1));
}

#[test]
fn what_an_update_turned_off_comes_back_or_leads_to_its_switch() {
    let without = |keys| Device { keys, build: 32, ..device() };
    let working = || {
        let mut app = home(Prefs::default(), 20);
        app.set_ayn(true, 1.0);
        app.set_device(Device { build: 31, ..without(2) }, 1.0);
        app.take_effects();
        app
    };
    // With the AYN button on, the keyboard comes back without a page.
    let mut app = home(working().prefs.clone(), 20);
    app.set_ayn(true, 1.0);
    app.set_device(without(0), 1.0);
    assert!(app.take_effects().contains(&Effect::Mend));
    app.set_device(without(2), 2.0);
    app.set_device(without(2), 14.0);
    assert_eq!(app.panel(), Panel::Closed);
    assert!(!app.take_effects().contains(&Effect::Mend));

    // Without it, the page with the switch opens once.
    let mut app = home(working().prefs.clone(), 20);
    app.set_device(without(2), 1.0);
    assert_eq!(app.panel(), Panel::Closed, "its service may still be starting");
    app.set_device(without(2), 14.0);
    assert_eq!(app.panel(), Panel::Menu(Menu::Access));
    press(&mut app, Button::A, 14.5);
    assert!(app.take_effects().contains(&Effect::Allow(Access::Ayn)));
    press(&mut app, Button::B, 15.0);
    app.set_device(without(2), 40.0);
    assert_eq!(app.panel(), Panel::Closed, "it doesn't nag");

    // Another keyboard that the player chose stays, and nothing happens before the first use.
    let mut app = working();
    app.set_device(without(1), 5.0);
    app.set_device(without(1), 30.0);
    let mut fresh = home(Prefs::default(), 20);
    fresh.set_device(without(0), 1.0);
    fresh.set_device(without(0), 30.0);
    for app in [&mut app, &mut fresh] {
        assert_eq!(app.panel(), Panel::Closed);
        assert!(!app.take_effects().contains(&Effect::Mend));
    }
}

#[test]
fn turning_the_keyboard_on_leads_straight_to_choosing_it() {
    let with = |keys| Device { keys, ..device() };
    let asked = |app: &mut App| app.take_effects().contains(&Effect::Allow(Access::Keys));
    // The page opens by itself only for a keyboard that an update turned off, so that leads there.
    let mut app = home(Prefs { used_keys: true, ..Prefs::default() }, 20);
    app.set_device(Device { build: 32, ..with(0) }, 1.0);
    app.set_device(Device { build: 32, ..with(0) }, 14.0);
    assert_eq!(app.panel(), Panel::Menu(Menu::Access));
    press(&mut app, Button::A, 15.0);
    assert!(asked(&mut app), "Android's list with the switch");
    // Still off. Then the switch is on, but Android goes on with the keyboard from before.
    app.set_device(with(0), 20.0);
    assert!(!asked(&mut app));
    app.set_device(with(1), 25.0);
    assert!(asked(&mut app), "Android's question which one to use, without another press");
    app.set_device(with(1), 30.0);
    assert!(!asked(&mut app), "it asks once");
    app.set_device(with(2), 35.0);
    assert!(app.prefs.used_keys);
}

#[test]
fn cartigan_never_takes_the_keyboard_back_from_the_player() {
    let with = |keys, build| Device { keys, build, ..device() };
    let mends = |app: &mut App| app.take_effects().contains(&Effect::Mend);
    let start = |prefs: Prefs| {
        let mut app = home(prefs, 20);
        app.set_ayn(true, 1.0);
        app
    };
    let in_use = || {
        let mut app = start(Prefs::default());
        app.set_device(with(2, 31), 1.0);
        app.take_effects();
        app
    };
    // Switched off in Android's list, or another one chosen, while Cartigan runs or while it is closed.
    for keys in [0, 1] {
        for closed in [false, true] {
            let mut app = in_use();
            if closed {
                app = start(Prefs::parse(&app.prefs.to_json()).unwrap());
            }
            for at in [9.0, 13.0, 22.0, 40.0] {
                app.set_device(with(keys, 31), at);
                assert!(!mends(&mut app), "{keys}, closed {closed}, at {at}");
                assert_eq!(app.panel(), Panel::Closed);
            }
            // The next update doesn't bring it back either.
            let mut app = start(app.prefs.clone());
            app.set_device(with(keys, 32), 1.0);
            assert!(!mends(&mut app));
        }
    }
    // From a version that didn't write this down it asks, and changes nothing by itself.
    let mut app = start(Prefs { keys_build: 0, ..in_use().prefs.clone() });
    app.set_device(with(0, 32), 1.0);
    app.set_device(with(0, 32), 14.0);
    assert!(!mends(&mut app));
    assert_eq!(app.panel(), Panel::Menu(Menu::Access));
}

#[test]
fn the_ayn_button_opens_its_strip_over_everything_and_changes_nothing_below() {
    let mut app = app(Prefs::default(), 20);
    app.set_levels(levels(9), 1.0);
    app.ayn(2.0);
    app.take_effects();
    // It starts on the volume, with the brightness and the keys below, and the page keeps still.
    app.button(Button::Right, 2.5);
    assert!(app.take_effects().contains(&Effect::Level { stream: 0, level: 10 }));
    app.set_device(device(), 2.6);
    app.button(Button::Down, 2.7);
    app.button(Button::Left, 2.8);
    assert!(app.take_effects().contains(&Effect::Light(228)));
    app.button(Button::Down, 3.0);
    (0..4).for_each(|_| app.button(Button::Right, 3.0));
    app.button(Button::A, 3.5);
    assert!(app.take_effects().contains(&Effect::System(System::Screenshot)));
    assert_eq!((app.view(), app.panel()), (View::Tab(Tab::Collection), Panel::Closed));
    // Now it is closed, so the same press moves in the folder again.
    let before = app.game_name().to_owned();
    app.button(Button::Right, 5.0);
    assert_ne!(app.game_name(), before);
    // The button closes what it opened.
    app.ayn(6.0);
    app.ayn(7.0);
    app.button(Button::B, 8.0);
    assert_eq!(app.view(), View::Tab(Tab::Home));
}

#[test]
fn the_strip_can_pause_and_skip_what_another_app_plays() {
    let orders = |app: &mut App| -> Vec<Order> {
        let order = |effect| if let Effect::Guest(order) = effect { Some(order) } else { None };
        app.take_effects().into_iter().filter_map(order).collect()
    };
    let guest = Guest {
        app: "Tunes".into(),
        title: "Lanterns".into(),
        plays: true,
        next: true,
        length: 100.0,
        speed: 1.0,
        ..Guest::default()
    };
    let mut app = home(Prefs::default(), 20);
    // Without anything that plays, the keys are the last row.
    app.ayn(1.0);
    (0..4).for_each(|_| app.button(Button::Down, 1.5));
    app.button(Button::A, 1.5);
    assert_eq!(orders(&mut app), []);
    app.ayn(3.0);
    app.set_guest(Some(guest.clone()), 3.5);
    (0..3).for_each(|_| app.button(Button::Down, 4.0));
    app.button(Button::A, 4.0);
    assert_eq!(orders(&mut app), [Order::Toggle]);
    // It can't go back, so the choice jumps over that button to the track itself.
    app.button(Button::Right, 4.1);
    app.button(Button::A, 4.1);
    app.button(Button::Right, 4.2);
    app.button(Button::Left, 4.3);
    app.button(Button::Left, 4.4);
    app.button(Button::A, 4.4);
    assert_eq!(orders(&mut app), [Order::Next, Order::Open]);
    // When the other app ends, its row leaves, and the choice is on the keys again.
    app.ayn(6.0);
    (0..3).for_each(|_| app.button(Button::Down, 6.5));
    app.set_guest(None, 7.0);
    // A press that was still meant for it does nothing. It would have gone Home.
    app.button(Button::A, 7.2);
    app.button(Button::Right, 7.8);
    app.button(Button::A, 7.9);
    assert!(app.take_effects().contains(&Effect::System(System::Wifi)));
    // Odd numbers of another app do no harm.
    app.set_guest(Some(Guest { length: f64::NAN, place: f64::INFINITY, ..guest }), 8.0);
    app.ayn(9.0);
    let mut painter = Painter::new(Fonts::new(None));
    app.draw(Screen::Upper, &mut painter, 9.5);
}

#[test]
fn one_brightness_counts_for_both_screens_and_never_ends_in_the_dark() {
    let lights = |app: &mut App| -> Vec<u8> {
        let light = |effect| if let Effect::Light(level) = effect { Some(level) } else { None };
        app.take_effects().into_iter().filter_map(light).collect()
    };
    let mut app = home(Prefs::default(), 20);
    assert!(app.take_effects().contains(&Effect::SameLight(true)), "Android hears it once");
    // Without Android's permission a slide asks once. The upper screen takes no other way.
    app.set_levels(levels(9), 0.5);
    app.set_device(Device { may_change: false, ..device() }, 1.0);
    app.set_ayn(true, 1.0);
    room(&mut app, QUICK, 1.0);
    app.button(Button::A, 2.0);
    app.set_ayn(false, 2.0);
    app.button(Button::Down, 3.0);
    app.take_effects();
    app.button(Button::Left, 3.0);
    app.button(Button::Left, 3.1);
    let effects = app.take_effects();
    let asks = effects.iter().filter(|e| **e == Effect::Allow(Access::Change)).count();
    assert_eq!(asks, 1);
    app.set_device(device(), 4.0);
    (0..60).for_each(|step| app.button(Button::Left, 4.0 + f64::from(step) / 100.0));
    let dark = lights(&mut app);
    assert!(
        dark.windows(2).all(|pair| pair[1] < pair[0]) && *dark.last().unwrap() >= 1,
        "{dark:?}"
    );
    // The first steps up are small, and none of them is lost.
    (0..4).for_each(|_| app.button(Button::Right, 5.0));
    let up = lights(&mut app);
    assert!(up.len() == 4 && up.windows(2).all(|pair| pair[1] > pair[0]), "{up:?}");
    (0..9).for_each(|_| app.button(Button::Left, 5.5));
    app.take_effects();
    // A makes it bright again from there.
    app.button(Button::A, 6.0);
    assert!(lights(&mut app)[0] > 100);
    app.button(Button::A, 7.0);
    app.button(Button::A, 8.0);
    let two = lights(&mut app);
    assert!(two[0] < 5 && two[1] > 100, "{two:?}");
    // Someone moves Android's own slider.
    app.set_device(Device { brightness: Some(40), ..device() }, 20.0);
    app.button(Button::Right, 21.0);
    assert!((41..70).contains(&lights(&mut app)[0]));
}

#[test]
fn only_apps_that_can_go_offer_to_be_uninstalled() {
    let mut app = home(Prefs::default(), 20);
    let entry = |label: &str, built_in| AppEntry {
        package: label.into(),
        label: label.into(),
        built_in,
        ..AppEntry::default()
    };
    app.set_apps(vec![entry("Added", false), entry("Built in", true)], 1.0);
    let ask = |app: &mut App, now: f64| {
        app.button(Button::Y, now);
        assert_eq!(app.panel(), Panel::Menu(Menu::App));
        app.button(Button::Down, now);
        app.button(Button::Down, now);
        app.button(Button::A, now);
        app.take_effects().into_iter().find_map(|effect| match effect {
            Effect::Uninstall(package) => Some(package),
            _ => None,
        })
    };
    app.button(Button::Select, 2.0);
    app.button_up(Button::Select, 2.0);
    assert_eq!(ask(&mut app, 4.0), Some("Added".into()));
    app.button(Button::Right, 5.0);
    assert_eq!(ask(&mut app, 6.0), None);
}

#[test]
fn the_tour_comes_by_itself_only_once() {
    let mut app = home(Prefs::default(), 0);
    app.welcome(1.0);
    assert_eq!(app.panel(), Panel::Closed, "first the folders");
    let mut app = home(Prefs::default(), 20);
    app.welcome(1.0);
    assert_eq!(app.panel(), Panel::Guide);
    for page in 0..6 {
        // One of the pages asks for something first.
        app.button(Button::Down, 2.0 + f64::from(page));
        app.button(Button::A, 2.0 + f64::from(page));
    }
    assert_eq!(app.panel(), Panel::Closed);
    app.welcome(10.0);
    assert_eq!(app.panel(), Panel::Closed);
    assert!(Prefs::parse(&app.prefs.to_json()).unwrap().guided);
}

#[test]
fn the_calm_wallpaper_takes_over_once_and_a_new_choice_stays() {
    let old = Prefs::parse(r#"{"wallpaper":"Bubbles","columns":5}"#).unwrap();
    assert_eq!((old.wallpaper, old.columns), (Wallpaper::Waves, 5));
    let chosen = Prefs { wallpaper: Wallpaper::Bubbles, ..old };
    assert_eq!(Prefs::parse(&chosen.to_json()).unwrap().wallpaper, Wallpaper::Bubbles);
}

#[test]
fn a_look_goes_into_a_file_without_private_names_and_comes_back() {
    let mut one = App::new(Prefs::default(), Fonts::new(None));
    one.prefs.theme = ThemeName::Dark;
    one.set_paper(Screen::Upper, "paper-1.webp", 1.0);
    one.prefs.folder_colors = [("system:nes".into(), 3), ("shelf:My secret".into(), 4)].into();
    let file = one.look_file();
    assert!(!file.contains("secret") && file.contains("paper-1.webp"));

    let mut other = App::new(Prefs::default(), Fonts::new(None));
    other.prefs.folder_colors = [("shelf:Mine".into(), 2), ("system:nes".into(), 1)].into();
    let before = other.prefs.to_json();
    for wrong in ["", "[]", "{}", r#"{"cartigan":1,"choices":{}}"#, r#"{"cartiganLook":1}"#] {
        assert!(!other.open_look(wrong, [None, None], 2.0), "{wrong}");
        assert_eq!(other.prefs.to_json(), before);
    }
    // The name comes from the platform, and never from the file.
    assert!(other.open_look(&file, [Some("paper-9.webp".into()), None], 2.0));
    assert_eq!(other.prefs.theme, ThemeName::Dark);
    assert_eq!(other.prefs.wallpaper, Wallpaper::Picture);
    assert_eq!(other.prefs.papers, [Some("paper-9.webp".into()), None]);
    let colors = [("shelf:Mine".into(), 2), ("system:nes".into(), 3)].into();
    assert_eq!(other.prefs.folder_colors, colors);
    assert!(other.used_art().contains("paper-9.webp"));

    // The look before survives a restart, with its pictures and with its place in the settings.
    let again = Prefs::parse(&other.prefs.to_json()).unwrap();
    assert_eq!(again, other.prefs);
    let mut third = App::new(again, Fonts::new(None));
    third.set_paper(Screen::Upper, "paper-5.webp", 1.0);
    assert!(third.open_look(&file, [None, None], 2.0));
    assert!(third.used_art().contains("paper-5.webp"));

    // Without its picture there is still a wallpaper.
    assert!(other.open_look(&file, [None, Some("../x".into())], 3.0));
    assert_eq!(other.prefs.wallpaper, Wallpaper::Waves);
    let odd = r#"{"cartiganLook":1,"look":{"theme":"Pink","columns":99,"folderColors":7}}"#;
    assert!(other.open_look(odd, [None, None], 4.0));
    assert_eq!((other.prefs.theme, other.prefs.columns), (ThemeName::Light, 6));
}

#[test]
fn a_wallpaper_must_be_a_file_that_cartigan_saved() {
    let mut app = App::new(Prefs::default(), Fonts::new(None));
    app.set_paper(Screen::Lower, "../library.json", 1.0);
    assert_eq!(app.prefs.papers, [None, None]);
    let text = r#"{"lookVersion":9,"papers":["paper-1.webp","../../x.webp"]}"#;
    assert_eq!(Prefs::parse(text).unwrap().papers, [Some("paper-1.webp".into()), None]);
}

fn notice(key: &str) -> Notice {
    Notice { key: key.into(), title: key.into(), ..Notice::default() }
}

#[test]
fn notifications_open_go_away_and_only_new_ones_are_news() {
    let mut app = home(Prefs::default(), 20);
    let asked = |app: &mut App| {
        app.take_effects().into_iter().find_map(|effect| match effect {
            Effect::Notice { key, open } => Some((key, open)),
            _ => None,
        })
    };
    let rings = |app: &mut App| {
        app.take_effects().iter().any(|e| matches!(e, Effect::Sound(Sound::Favorite, _)))
    };
    app.take_effects();
    // What was there before Cartigan looked makes no noise.
    app.set_notices(true, vec![notice("b"), notice("c")], 1.0);
    assert!(!rings(&mut app));
    app.set_notices(true, vec![notice("a"), notice("b"), notice("c")], 2.0);
    assert!(rings(&mut app));
    let quiet = Notice { silent: true, ..notice("q") };
    app.set_notices(true, vec![quiet, notice("a"), notice("b"), notice("c")], 3.0);
    assert!(!rings(&mut app));
    app.set_notices(true, vec![notice("a"), notice("b"), notice("c")], 4.0);
    room(&mut app, NOTICES, 5.0);
    assert_eq!(app.panel(), Panel::Notices);
    app.button(Button::Down, 6.0);
    app.button(Button::X, 6.0);
    assert_eq!(asked(&mut app), Some(("b".into(), false)));
    app.button(Button::A, 7.0);
    assert_eq!(asked(&mut app), Some(("c".into(), true)));
    assert_eq!(app.panel(), Panel::Closed);
    // Turned off in Android while the page is open: nothing of them stays.
    app.set_notices(false, Vec::new(), 8.0);
    assert!(app.notices().is_empty());
}

#[test]
fn the_cursor_moves_and_a_held_delete_keeps_going() {
    let mut app = home(Prefs::default(), 20);
    room(&mut app, SEARCH, 1.0);
    write(&mut app, "gmae", 2.0);
    // Back behind the m, delete it, and put it where it belongs.
    app.button(Button::L1, 3.0);
    app.button(Button::L1, 3.0);
    app.button(Button::X, 3.0);
    app.button_up(Button::X, 3.1);
    app.button(Button::R1, 3.2);
    write(&mut app, "m", 3.3);
    assert_eq!(app.query, "game");
    app.button(Button::R1, 3.4);
    app.button(Button::X, 4.0);
    assert!(app.next_frame(Screen::Lower, 4.0) == Some(4.0), "a held key needs frames");
    (1..40).for_each(|step| app.tick(4.0 + f64::from(step) * 0.05));
    app.button_up(Button::X, 6.0);
    assert_eq!(app.query, "");
}

#[test]
fn a_note_written_during_a_game_stays_with_that_game() {
    let mut app = playing(Prefs::default());
    // The lower screen is touched, because the game has the controller. Six buttons in a row,
    // with Notes in the third place.
    tap(&mut app, 436.0, 980.0, 11.0);
    assert_eq!(app.panel(), Panel::Notes { writing: true });
    write(&mut app, "the key is under the boat. ask mira", 12.0);
    assert_eq!(app.prefs.notes["id-0"], "The key is under the boat. Ask mira");
    app.home(20.0);
    assert_eq!((app.view(), app.panel()), (View::Paused, Panel::Closed));
    // It opens for reading, and an emptied note is forgotten.
    app.button(Button::Right, 21.0);
    app.button(Button::Right, 21.0);
    app.button(Button::Right, 21.0);
    app.button(Button::A, 21.0);
    assert_eq!(app.panel(), Panel::Notes { writing: false });
    app.button(Button::A, 22.0);
    write(&mut app, &"\u{8}".repeat(40), 23.0);
    app.button(Button::B, 24.0);
    assert_eq!((app.panel(), app.prefs.notes.len()), (Panel::Closed, 0));
    assert_eq!(inserted(&app), Some("id-0"));
}

#[test]
fn a_manual_opens_below_a_running_game_on_the_page_it_was_left_on() {
    let mut app = playing(Prefs::default());
    let open = |app: &mut App, now: f64| {
        tap(app, 271.0, 980.0, now);
        assert!(app.take_effects().iter().any(|e| matches!(e, Effect::OpenManual(_))));
        app.manual_opened(9, now);
    };
    open(&mut app, 11.0);
    assert_eq!(app.panel(), Panel::Manual { page: 0, count: 9 });
    tap(&mut app, 1100.0, 1040.0, 12.0);
    tap(&mut app, 1100.0, 1040.0, 13.0);
    // Reading takes longer than a glance at the clock.
    assert_eq!(app.dim(60.0), 0.0);
    tap(&mut app, 620.0, 1040.0, 60.0);
    assert_eq!((app.panel(), app.view()), (Panel::Closed, View::Playing));
    open(&mut app, 61.0);
    assert_eq!(app.panel(), Panel::Manual { page: 2, count: 9 });
    // An answer that comes after the game went away opens nothing.
    app.home(62.0);
    app.manual_opened(9, 63.0);
    assert_eq!(app.panel(), Panel::Closed);
}

#[test]
fn a_shelf_holds_games_and_goes_away_when_it_is_empty() {
    let mut app = app(Prefs::default(), 20);
    let toggle = |app: &mut App, now: f64| {
        press(app, Button::Y, now);
        for _ in 0..2 {
            press(app, Button::Down, now);
        }
        press(app, Button::A, now);
        assert_eq!(app.panel(), Panel::Shelves);
        // Behind Playing, Finished and Someday.
        (0..3).for_each(|_| press(app, Button::Down, now));
        press(app, Button::A, now);
    };
    toggle(&mut app, 1.0);
    assert_eq!(app.panel(), Panel::Name);
    write(&mut app, "couch games\n", 2.0);
    assert_eq!(app.panel(), Panel::Shelves);
    press(&mut app, Button::B, 3.0);
    press(&mut app, Button::B, 3.0);
    assert!(app.prefs.shelves["Couch Games"].contains("id-0"));
    // All games, then the shelf.
    press(&mut app, Button::R1, 4.0);
    assert_eq!((app.shown_count(), app.game_name()), (1, "Game 000"));
    toggle(&mut app, 5.0);
    assert_eq!(app.game_name(), "Game 000", "stays in the player's hand");
    press(&mut app, Button::B, 6.0);
    press(&mut app, Button::B, 6.0);
    assert!(app.prefs.shelves.is_empty());
    assert_eq!(app.shown_count(), 20);
}

/// Saved choices of someone who had the old screen saver on, or off with 0. Everything that moves
/// by itself is off, so a frame that anything asks for has another reason.
fn saved_with_a_saver(minutes: u32) -> Prefs {
    let text = format!(
        r#"{{"lookVersion":5,"saverMinutes":{minutes},"waves":false,"motion":"Still",
        "musicOn":false,"dimWhilePlaying":true,"columns":6,"favorites":["id-3"],"notes":{{"id-3":"Hello"}},
        "guestbook":[{{"name":"Max","id":"id-2","style":3,"note":2}}],
        "session":{{"id":"id-4","seconds":61}}}}"#
    );
    Prefs::parse(&text).expect("an older file opens")
}

#[test]
fn an_old_screen_saver_choice_is_forgotten_and_every_other_choice_stays() {
    for minutes in [0, 1, 3, 10, 999] {
        let prefs = saved_with_a_saver(minutes);
        assert_eq!((prefs.columns, prefs.waves, prefs.music_on), (6, false, false));
        assert!(prefs.favorites.contains("id-3") && prefs.notes["id-3"] == "Hello");
        assert_eq!(prefs.guestbook.len(), 1);
        // The game that was in the console still is.
        let mut app = home(prefs, 20);
        assert_eq!(inserted(&app), Some("id-4"));
        app.tick(700.0);
        let text = serde_json::to_string(&app.prefs).unwrap();
        assert!(!text.contains("saverMinutes"), "{text}");
        assert_eq!(app.prefs.saver, 0, "the new one is off until it is chosen");
        assert_eq!(Prefs::parse(&text).unwrap(), app.prefs, "after {minutes} minutes");
    }
}

#[test]
fn nobody_there_changes_nothing_and_the_first_press_counts() {
    let fresh = Prefs {
        waves: false,
        motion: Motion::Still,
        music_on: false,
        prints: false,
        ..Prefs::default()
    };
    let old =
        [0, 1, 3, 10].map(|m| Prefs { session: None, prints: false, ..saved_with_a_saver(m) });
    // Buttons that lead to a page, what it is, and which game the next step to the right reaches.
    let pages: [(&[Button], View); 3] = [
        (&[Button::B], View::Tab(Tab::Home)),
        (&[Button::Right], View::Tab(Tab::Collection)),
        (&[Button::Right, Button::Y], View::Inspect),
    ];
    for prefs in [fresh].into_iter().chain(old) {
        for (way, view) in pages {
            let mut app = app(prefs.clone(), 40);
            let mut painter = Painter::new(Fonts::new(None));
            way.iter().for_each(|button| press(&mut app, *button, 1.0));
            assert_eq!(app.view(), view);
            let now = run(&mut app, 1.0, 12.0);
            let mut look = |app: &mut App, now: f64| {
                [Screen::Upper, Screen::Lower].map(|screen| {
                    app.draw(screen, &mut painter, now);
                    painter.sprites.clone()
                })
            };
            // The first picture of a page leaves things to do for the next one.
            look(&mut app, now);
            let (game, before) = (app.game_name().to_owned(), look(&mut app, now));
            app.take_effects();
            for later in [61.0, 181.0, 601.0, 7200.0] {
                app.tick(now + later);
                assert!(look(&mut app, now + later) == before, "{view:?} after {later} seconds");
                for screen in [Screen::Upper, Screen::Lower] {
                    assert_eq!(app.next_frame(screen, now + later), None);
                }
                assert_eq!((app.view(), app.game_name()), (view, &*game));
                assert_eq!(app.take_effects(), []);
            }
            // The same press after a moment and after two hours.
            let mut quick = home(prefs.clone(), 40);
            press(&mut quick, Button::A, 0.0);
            way.iter().for_each(|button| press(&mut quick, *button, 1.0));
            press(&mut quick, Button::Right, 2.0);
            press(&mut app, Button::Right, 7300.0);
            assert_eq!((app.view(), app.game_name()), (quick.view(), quick.game_name()));
            let moved = look(&mut app, 7302.0);
            assert!(moved != before, "{view:?}: the first step moves");
        }
    }
}

#[test]
fn a_long_pause_keeps_the_game_in_the_console_and_a_folder_without_games() {
    let mut app = playing(Prefs::default());
    app.home(20.0);
    assert_eq!(app.view(), View::Paused);
    app.tick(7200.0);
    assert_eq!((app.view(), inserted(&app)), (View::Paused, Some("id-0")));
    launches(&mut app, 7200.0);
    press(&mut app, Button::A, 7201.0);
    assert_eq!(launches(&mut app, 7201.0), [("uri-0".to_owned(), true)], "one press resumes it");
    // The folder with the apps at the end has no games. One press opens the menu from there.
    let mut app = self::app(Prefs { waves: false, ..Prefs::default() }, 40);
    let mut painter = Painter::new(Fonts::new(None));
    app.home(0.5);
    (0..9).for_each(|_| press(&mut app, Button::R1, 1.0));
    assert_eq!(app.shown_count(), 0);
    app.tick(601.0);
    app.draw(Screen::Lower, &mut painter, 602.0);
    assert!(painter.sprites.iter().any(|s| s.top[..3] != [0.0; 3]), "never black");
    press(&mut app, Button::X, 603.0);
    assert_ne!(app.panel(), Panel::Closed, "one press opens the menu");
}

#[test]
fn a_dark_panel_during_a_game_stays_dark_until_someone_wakes_it() {
    let mut app = playing(Prefs { black_when_dim: true, ..Prefs::default() });
    let mut painter = Painter::new(Fonts::new(None));
    app.tick(500.0);
    assert_eq!(app.view(), View::Playing);
    assert!(app.dim(500.0) >= 1.0);
    app.draw(Screen::Lower, &mut painter, 500.0);
    assert!(painter.sprites.iter().all(|s| s.top[..3] == [0.0; 3]));
    // A black panel has nothing to update.
    assert_eq!(app.next_frame(Screen::Lower, 500.0), None);
    // The first touch only brings the light back.
    tap(&mut app, 620.0, 540.0, 501.0);
    assert_eq!((app.view(), app.panel()), (View::Playing, Panel::Closed));
    assert!(app.dim(501.0) < 1.0);
    app.tick(502.0);
    app.draw(Screen::Lower, &mut painter, 502.0);
    assert!(painter.sprites.iter().any(|s| s.top[..3] != [0.0; 3]));
}

#[test]
fn a_quick_screen_calms_down_while_nobody_touches_it() {
    let mut app = app(Prefs::default(), 9);
    app.hertz = [120.0, 60.0];
    press(&mut app, Button::Right, 50.0);
    assert_eq!(app.next_frame(Screen::Upper, 109.0), Some(109.0));
    let next = app.next_frame(Screen::Upper, 111.0).unwrap();
    assert!((0.003..0.02).contains(&(next - 111.0)), "{next}");
    let after = app.next_frame(Screen::Upper, next + 0.001).unwrap();
    assert!((after - next - 1.0 / 60.0).abs() < 1e-6, "every other refresh");
    assert_eq!(app.next_frame(Screen::Lower, 111.0), Some(111.0), "this one is slow already");
    press(&mut app, Button::Right, 120.0);
    assert_eq!(app.next_frame(Screen::Upper, 121.0), Some(121.0), "at full speed again");
}

#[test]
fn the_waves_move_only_where_someone_can_see_them() {
    let mut app = app(Prefs::default(), 9);
    press(&mut app, Button::Right, 1.0);
    assert_eq!(app.next_frame(Screen::Upper, 60.0), Some(60.0));
    assert_eq!(app.next_frame(Screen::Lower, 60.0), Some(60.0));
    app.behind();
    assert_eq!(app.next_frame(Screen::Upper, 60.0), None);
    app.returned(61.0);
    app.sleep(true, 62.0);
    assert_eq!(app.next_frame(Screen::Lower, 70.0), None);
    let quiet = Prefs { reduced_motion: true, ..Prefs::default() };
    let app = home(quiet, 9);
    assert_eq!(app.next_frame(Screen::Upper, 60.0), None);
    assert_eq!(app.next_frame(Screen::Lower, 60.0), None);
}

#[test]
fn a_backup_brings_everything_back_except_the_game_in_the_console() {
    let mut old = playing(Prefs { columns: 6, ..Prefs::default() });
    old.prefs.notes.insert("id-3".into(), "Hello \"there\"".into());
    old.prefs.favorites.insert("id-3".into());
    let backup = old.backup();
    let mut app = app(Prefs::default(), 20);
    assert!(!app.restore("{\"columns\":3}", 1.0));
    assert!(!app.restore("nonsense", 1.0));
    assert_eq!(app.prefs, Prefs::default());
    assert!(app.restore(&backup, 2.0));
    assert_eq!(app.prefs, Prefs { session: None, ..old.prefs.clone() });
}

#[test]
fn a_note_never_moves_to_another_game_when_the_library_changes() {
    let prefs = Prefs { favorites: ["id-3", "id-7"].map(String::from).into(), ..Prefs::default() };
    let mut app = app(prefs, 20);
    press(&mut app, Button::R1, 0.5);
    press(&mut app, Button::Right, 1.0);
    press(&mut app, Button::Y, 2.0);
    // It leaves the page of favorites while it is in the player's hand.
    press(&mut app, Button::X, 3.0);
    for button in [Button::Down, Button::Down, Button::Right, Button::A] {
        press(&mut app, button, 4.0);
    }
    write(&mut app, "boss is", 5.0);
    app.set_games((0..20).map(game).collect(), 6.0);
    write(&mut app, " weak", 7.0);
    assert_eq!(app.prefs.notes, [("id-7".to_owned(), "Boss is weak".to_owned())].into());
    app.set_games((8..20).map(game).collect(), 8.0);
    assert_eq!((app.panel(), app.view()), (Panel::Closed, View::Tab(Tab::Collection)));
    assert_eq!(app.prefs.notes.len(), 1);
}

#[test]
fn play_time_counts_when_a_scan_loses_the_game() {
    let mut app = playing(Prefs::default());
    app.set_games((5..20).map(game).collect(), 70.0);
    assert_eq!((inserted(&app), app.prefs.play_seconds["id-0"]), (None, 60));
}

#[test]
fn coming_back_from_another_app_takes_the_first_press() {
    let mut app = app(Prefs::default(), 20);
    app.behind();
    app.tick(500.0);
    assert_eq!(app.next_frame(Screen::Lower, 500.0), None);
    app.returned(501.0);
    app.tick(501.0);
    press(&mut app, Button::Right, 502.0);
    assert_eq!(app.game_name(), "Game 001");
}

fn app_entry(name: &&str) -> AppEntry {
    AppEntry {
        package: (*name).into(),
        label: (*name).into(),
        media: **name > *"b",
        category: -1,
        ..AppEntry::default()
    }
}

/// The upper and the lower screen of handhelds with two of them: Retroid Pocket Duo, AYANEO Pocket DS,
/// Anbernic RG DDS, Anbernic RG DS and ONEXSUGAR Sugar 1.
const HANDHELDS: [[(f32, f32); 2]; 5] = [
    [(1920.0, 1080.0), (1280.0, 960.0)],
    [(1920.0, 1080.0), (1024.0, 768.0)],
    [(1200.0, 720.0), (960.0, 720.0)],
    [(640.0, 480.0), (640.0, 480.0)],
    [(2160.0, 1080.0), (1240.0, 1080.0)],
];

/// Presses and touches at random for a long time. Cartigan is the Home screen, so nothing a player
/// does may ever stop it.
#[test]
fn random_input_never_breaks_anything() {
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = move |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 20) as usize % below
    };
    use Button::*;
    const BUTTONS: [Button; 14] =
        [Up, Down, Left, Right, A, B, X, Y, L1, R1, L2, R2, Start, Select];
    let mut painters = [Painter::new(Fonts::new(None)), Painter::new(Fonts::new(None))];
    for round in 0..60 {
        let count = [0, 1, 3, 37, 400][random(5)];
        let mut app = app(Prefs::default(), count);
        if round % 2 == 1 {
            let [upper, lower] = HANDHELDS[round / 2 % HANDHELDS.len()];
            app.resize(Screen::Upper, upper.0, upper.1);
            app.resize(Screen::Lower, lower.0, lower.1);
        }
        app.library = [LibraryState::Missing, LibraryState::Ready][random(2)];
        let (mut now, mut last) = (1.0, 0);
        for step in 0..250 {
            now += [0.0, 0.004, 0.1, 0.9, 12.0][random(5)];
            let screen = [Screen::Upper, Screen::Lower][random(2)];
            let (x, y) = (random(1920) as f32, random(1080) as f32);
            match random(35) {
                0..=11 => app.button(BUTTONS[random(14)], now),
                12 | 13 => app.button_up(BUTTONS[random(14)], now),
                14..=18 => {
                    let touch = [Touch::Down, Touch::Move, Touch::Up, Touch::Cancel][random(4)];
                    app.touch(screen, touch, x, y, now);
                }
                19 => app.home(now),
                20 => app.returned(now),
                21 => app.set_games((random(9)..count.max(9)).map(game).collect(), now),
                22 => app.type_char(['a', '0', 'é', '\u{8}'][random(4)], now),
                23 => app.manual_opened(random(4), now),
                24 => app.sleep(random(2) == 0, now),
                25 => app.launch_failed(last, "No", now),
                26 => app.stick(0.5, -0.5, now),
                27 => {
                    app.restore(&app.backup(), now);
                }
                28 => app.booted(random(3) as i64),
                30 => app.ayn(now),
                31 => app.set_ayn(random(2) == 0, now),
                32 => app.welcome(now),
                33 => {
                    let names = ["a", "b", "c", "d", "e", "f"];
                    app.set_notices(
                        true,
                        names[random(6)..].iter().map(|n| notice(n)).collect(),
                        now,
                    );
                }
                29 => app.set_apps(
                    ["a", "b", "c", "d"][..random(5)].iter().map(app_entry).collect(),
                    now,
                ),
                _ => app.checked(last, (random(3) == 0).then_some("No"), now),
            }
            app.tick(now);
            for request in std::iter::from_fn(|| app.art.next_request()).collect::<Vec<_>>() {
                app.art.put(&request, None);
            }
            for effect in app.take_effects() {
                if let Effect::Check { launch, .. } | Effect::Launch { launch, .. } = effect {
                    last = launch;
                }
            }
            if matches!(app.view(), View::Playing | View::Paused) {
                assert!(app.prefs.session.is_some(), "round {round} step {step}");
            }
            for (painter, screen) in painters.iter_mut().zip([Screen::Upper, Screen::Lower]) {
                app.draw(screen, painter, now);
                let finite = painter.sprites.iter().all(|s| s.rect.iter().all(|v| v.is_finite()));
                assert!(finite, "round {round} step {step}");
            }
        }
        assert_eq!(Prefs::parse(&app.prefs.to_json()), Some(app.prefs));
    }
}

#[test]
fn a_double_tap_on_a_folder_never_starts_a_game() {
    let mut app = home(Prefs { ritual: Ritual::Off, ..Prefs::default() }, 20);
    press(&mut app, Button::A, 1.0);
    press(&mut app, Button::A, 1.1);
    assert!(launches(&mut app, 1.2).is_empty());
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    press(&mut app, Button::A, 2.0);
    assert_eq!(launches(&mut app, 2.0).len(), 1);
}

#[test]
fn a_finished_rescan_leaves_the_player_where_they_are() {
    let mut app = playing(Prefs::default());
    app.home(20.0);
    press(&mut app, Button::B, 21.0);
    press(&mut app, Button::Select, 22.0);
    press(&mut app, Button::Down, 23.0);
    app.set_games((0..20).map(game).collect(), 24.0);
    assert_eq!((app.view(), inserted(&app)), (View::Tab(Tab::Apps), Some("id-0")));
    press(&mut app, Button::A, 25.0);
}

#[test]
fn the_back_button_of_a_game_in_hand_can_be_tapped() {
    let mut app = app(Prefs::default(), 20);
    press(&mut app, Button::Y, 1.0);
    tap(&mut app, 20.0, 20.0, 2.0);
    assert_eq!(app.view(), View::Inspect);
    tap(&mut app, 1190.0, 50.0, 3.0);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
}

#[test]
fn the_empty_first_page_has_no_hidden_buttons() {
    let mut app = App::new(Prefs::default(), Fonts::new(None));
    for x in (20..1240).step_by(60) {
        tap(&mut app, x as f32, 1000.0, 1.0);
    }
    assert_eq!((app.view(), app.panel()), (View::Tab(Tab::Home), Panel::Closed));
    app.library = LibraryState::Scanning;
    app.take_effects();
    press(&mut app, Button::A, 2.0);
    assert!(!app.take_effects().contains(&Effect::PickRomFolder));
}

#[test]
fn the_first_start_can_skip_the_folders_and_stays_skipped() {
    let mut app = App::new(Prefs::default(), Fonts::new(None));
    press(&mut app, Button::Down, 1.0);
    press(&mut app, Button::Down, 1.1);
    press(&mut app, Button::Down, 1.2);
    press(&mut app, Button::A, 1.3);
    let effects = app.take_effects();
    assert!(
        !effects.contains(&Effect::PickRomFolder) && !effects.contains(&Effect::PickEsDeFolder)
    );
    assert!(app.prefs.skipped_setup);
    // An empty library takes every button.
    use Button::*;
    for (step, button) in [Up, Down, Left, Right, A, B, X, Y, L1, R1, L2, R2, Select, R3, L3, B, B]
        .into_iter()
        .enumerate()
    {
        press(&mut app, button, 2.0 + step as f64 * 0.3);
    }
    // After a restart the folders aren't asked for again.
    let mut again = App::new(app.prefs.clone(), Fonts::new(None));
    press(&mut again, Button::A, 1.0);
    assert!(!again.take_effects().contains(&Effect::PickRomFolder));
    // Games came from a folder, so removing them all later asks for the folders again.
    again.set_games((0..3).map(game).collect(), 2.0);
    assert!(!again.prefs.skipped_setup);
}
#[test]
fn shoulder_buttons_go_through_every_folder() {
    let mut app = app(Prefs::default(), 20);
    app.set_apps(["a", "b", "c", "d"].iter().map(app_entry).collect(), 1.0);
    let mut seen = Vec::new();
    // All games, media, six systems and the apps.
    for step in 0..9 {
        press(&mut app, Button::R1, 2.0 + f64::from(step));
        seen.push(app.view());
    }
    let apps = seen.iter().filter(|view| **view == View::Tab(Tab::Apps)).count();
    assert_eq!((apps, app.shown_count()), (2, 20));
}

#[test]
fn a_window_rebuilt_during_the_ritual_gives_the_page_back() {
    let mut app = app(Prefs::default(), 20);
    press(&mut app, Button::A, 1.0);
    app.rebuilt(1.5);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    assert!(launches(&mut app, 2.0).is_empty());
}

#[test]
fn a_new_folder_joins_its_usual_neighbors_after_others_moved() {
    let mut app = home(Prefs::default(), 20);
    // The second folder moves behind the third.
    press(&mut app, Button::Down, 1.0);
    press(&mut app, Button::Y, 2.0);
    for _ in 0..8 {
        press(&mut app, Button::Down, 2.1);
    }
    press(&mut app, Button::A, 2.3);
    press(&mut app, Button::B, 2.4);
    app.home(3.0);
    assert!(!app.prefs.folder_order.is_empty());
    press(&mut app, Button::A, 4.0);
    press(&mut app, Button::X, 5.0);
    (0..3).for_each(|_| press(&mut app, Button::Down, 5.1));
    press(&mut app, Button::A, 5.2);
    app.home(6.0);
    press(&mut app, Button::Down, 7.0);
    assert_eq!(app.shown_count(), 1, "favorites come right after all games");
}

/// Opens one of the rooms behind Menu, by its place on that page.
fn room(app: &mut App, place: usize, now: f64) {
    press(app, Button::X, now);
    assert_eq!(app.panel(), Panel::Hub);
    (0..place / 5).for_each(|_| press(app, Button::Down, now));
    (0..place % 5).for_each(|_| press(app, Button::Right, now));
    press(app, Button::A, now);
}
const TRAY: usize = 0;
const SEARCH: usize = 1;
const AVATAR: usize = 2;
const MUSIC: usize = 3;
const TROPHIES: usize = 5;
const DIARY: usize = 6;
const NOTICES: usize = 7;
const PULL: usize = 8;
const WIDGETS: usize = 9;
const QUICK: usize = 10;
const POWER: usize = 11;
const SETTINGS: usize = 12;
const GALLERY: usize = 14;

/// Whether music plays after everything that the interface asked for, or `None` without news.
fn music(app: &mut App) -> Option<bool> {
    let effects = app.take_effects();
    let mut asked = effects.into_iter().filter_map(|effect| match effect {
        Effect::Music { tune, .. } => Some(tune.is_some()),
        _ => None,
    });
    asked.next_back()
}

#[test]
fn music_plays_while_browsing_and_leaves_the_speakers_to_games() {
    let mut app = home(Prefs { ritual: Ritual::Off, ..Prefs::default() }, 20);
    let mut now = run(&mut app, 0.0, 2.0);
    press(&mut app, Button::A, now);
    press(&mut app, Button::B, now + 1.0);
    now = run(&mut app, now, 3.0);
    assert_eq!(music(&mut app), Some(true), "it plays from the start");

    room(&mut app, MUSIC, now);
    assert_eq!(app.panel(), Panel::Music);
    press(&mut app, Button::A, now + 0.5);
    assert_eq!(music(&mut app), Some(false), "it can be turned off");
    assert!(!app.prefs.music_on);
    press(&mut app, Button::A, now + 1.0);
    assert_eq!(music(&mut app), Some(true));
    press(&mut app, Button::B, now + 2.0);
    assert_eq!((app.panel(), music(&mut app)), (Panel::Closed, None), "it goes on outside");

    app.behind();
    assert_eq!(music(&mut app), Some(false), "another app has the screens");
    app.returned(now + 4.0);
    app.tick(now + 4.0);
    assert_eq!(music(&mut app), Some(true));
    app.music_lost(now + 4.5);
    assert_eq!(music(&mut app), Some(false), "another app plays from now on");
    app.tick(now + 4.6);
    assert_eq!(music(&mut app), None);
    room(&mut app, MUSIC, now + 4.7);
    press(&mut app, Button::A, now + 4.8);
    press(&mut app, Button::B, now + 4.9);
    assert_eq!(music(&mut app), Some(true));
    app.sleep(true, now + 5.0);
    assert_eq!(music(&mut app), Some(false));
    app.sleep(false, now + 6.0);
    assert_eq!(music(&mut app), Some(true));

    press(&mut app, Button::B, now + 6.5);
    press(&mut app, Button::A, now + 7.0);
    press(&mut app, Button::A, now + 8.0);
    app.tick(now + 8.0);
    assert_eq!(music(&mut app), Some(false), "a game starts");
}

/// The last news about the music: whether it plays, and whether it leaves the speakers to others.
fn tune(app: &mut App) -> Option<(bool, bool)> {
    let effects = app.take_effects().into_iter();
    let mut asked = effects.filter_map(|effect| match effect {
        Effect::Music { tune, polite, .. } => Some((tune.is_some(), polite)),
        _ => None,
    });
    asked.next_back()
}

/// Every way out of a game, on two screens and on one. Between the steps the game still sounds, so
/// the music gives up. Returns the app right after the game came out.
fn ways_out(prefs: &Prefs, step: impl Fn(&mut App, f64)) -> Vec<(String, App)> {
    let mut all = Vec::new();
    for one in [false, true] {
        for way in ["hold", "home", "browse", "itself", "playing"] {
            let mut app = playing(prefs.clone());
            if one {
                app.stand_alone(Some((1080.0, 2400.0)));
                app.set_device(Device { home: true, ..device() }, 10.5);
            }
            app.tick(11.0);
            app.behind();
            app.tick(20.0);
            assert_ne!(tune(&mut app).map(|(on, _)| on), Some(true), "{way}: a game runs");
            match way {
                "itself" => app.returned(30.0),
                "playing" => {
                    // The page next to a running game. Its last button is the way out.
                    (0..9).for_each(|_| press(&mut app, Button::Right, 29.0));
                    press(&mut app, Button::A, 29.5);
                    assert_eq!(app.view(), View::Paused);
                    app.returned(29.6);
                    app.tick(29.7);
                }
                _ => {
                    app.home(24.0);
                    app.tick(24.1);
                    assert_eq!(app.view(), View::Paused);
                    step(&mut app, 27.0);
                    if way == "browse" {
                        press(&mut app, Button::B, 27.5);
                        app.home(28.0);
                    }
                    app.button(Button::A, 29.0);
                }
            }
            run(&mut app, 29.7, 1.3);
            app.button_up(Button::A, 31.0);
            assert_eq!((inserted(&app), app.view()), (None, View::Tab(Tab::Collection)), "{way}");
            all.push((format!("{way}, one screen: {one}"), app));
        }
    }
    all
}

#[test]
fn music_comes_back_after_every_way_out_of_a_game() {
    let held = |app: &mut App, now: f64| {
        app.music_held(false, now);
        assert_eq!(tune(app), Some((false, true)), "the game still sounds");
        app.tick(now + 0.1);
        assert_eq!(tune(app), None);
    };
    for (way, mut app) in ways_out(&Prefs::default(), held) {
        assert_eq!(tune(&mut app), Some((true, true)), "{way}");
        // The emulator still holds the speakers. The music waits, and asks nobody meanwhile.
        app.music_held(false, 34.0);
        assert_eq!(tune(&mut app), Some((false, true)), "{way}");
        run(&mut app, 34.0, 3.0);
        assert_eq!(tune(&mut app), None, "{way}");
        app.music_free(90.0);
        assert_eq!(tune(&mut app), Some((true, true)), "{way}");
    }
}

#[test]
fn music_takes_the_speakers_from_an_ejected_game_if_nobody_else_plays() {
    for (way, mut app) in ways_out(&Prefs::default(), |_, _| {}) {
        app.take_effects();
        app.music_held(true, 34.0);
        assert_eq!(tune(&mut app), Some((true, false)), "{way}");
        // A video that starts later still gets them.
        app.music_lost(40.0);
        assert_eq!(tune(&mut app).map(|(on, _)| on), Some(false), "{way}");
        app.music_free(50.0);
        app.tick(51.0);
        assert_eq!(tune(&mut app), None, "{way}");
    }
}

#[test]
fn an_eject_brings_no_music_that_was_off_or_belongs_to_others() {
    let off = Prefs { music_on: false, ..Prefs::default() };
    for (way, mut app) in ways_out(&off, |app, now| app.music_held(false, now)) {
        app.music_free(35.0);
        app.tick(36.0);
        assert_eq!(tune(&mut app), None, "{way}: the player switched it off");
    }
    // Another app took the speakers before the game, or while it waited.
    let mut before = app(Prefs { ritual: Ritual::Off, ..Prefs::default() }, 20);
    before.tick(1.0);
    before.music_held(true, 4.0);
    before.music_free(5.0);
    assert_eq!(tune(&mut before), Some((false, true)), "no game was in the way");
    press(&mut before, Button::A, 10.0);
    launches(&mut before, 10.0);
    before.behind();
    before.returned(40.0);
    before.tick(41.0);
    assert_eq!(inserted(&before), None);
    assert_eq!(tune(&mut before), None);

    // After the eject the player opens another app, and it may be a player.
    let mut left = playing(Prefs::default());
    left.behind();
    left.returned(40.0);
    left.tick(40.0);
    left.music_held(false, 43.0);
    left.behind();
    left.returned(60.0);
    left.music_free(61.0);
    left.tick(62.0);
    assert_eq!(tune(&mut left).map(|(on, _)| on), Some(false));
}

#[test]
fn news_about_the_speakers_never_starts_music_over_a_game() {
    let mut app = playing(Prefs::default());
    app.behind();
    app.home(24.0);
    app.tick(24.1);
    app.music_held(false, 27.0);
    assert_eq!(tune(&mut app), Some((false, true)));
    press(&mut app, Button::A, 28.0);
    assert_eq!(app.view(), View::Playing);
    // All of it was on its way when the game went on.
    app.music_free(28.1);
    app.music_held(true, 28.2);
    app.tick(28.3);
    assert_eq!(tune(&mut app), None);
    app.behind();
    app.music_free(29.0);
    app.tick(29.1);
    assert_eq!(tune(&mut app), None);
    app.home(60.0);
    app.tick(60.1);
    assert_eq!(tune(&mut app), Some((true, true)));
}

#[test]
fn a_game_that_takes_the_speakers_early_gives_them_back() {
    let mut app = playing(Prefs::default());
    app.music_lost(10.1);
    app.behind();
    app.returned(40.0);
    app.tick(40.1);
    assert_eq!(tune(&mut app), Some((true, true)));
}

#[test]
fn the_character_and_the_name_are_kept() {
    let mut app = home(Prefs::default(), 20);
    room(&mut app, AVATAR, 1.0);
    assert_eq!(app.panel(), Panel::Passport);
    press(&mut app, Button::A, 3.1);
    assert_eq!(app.panel(), Panel::Name);
    app.paste("Moss", 3.2);
    press(&mut app, Button::Start, 3.3);
    assert_eq!((app.prefs.nickname.as_str(), app.panel()), ("Moss", Panel::Passport));

    // The second page has clothes. The first ones are right below the tabs, and are worn already.
    press(&mut app, Button::R1, 4.0);
    press(&mut app, Button::Down, 4.1);
    press(&mut app, Button::Right, 4.15);
    press(&mut app, Button::A, 4.2);
    let wanted = app.prefs.look;
    assert_ne!(wanted, avatar::START);
    let kept = App::read_backup(&app.backup()).unwrap();
    assert_eq!((kept.nickname.as_str(), kept.look), ("Moss", wanted));
}

#[test]
fn a_notice_lies_in_front_of_the_characters() {
    let mut app = home(Prefs::default(), 20);
    room(&mut app, AVATAR, 1.0);
    app.say("Found 140 games", 2.0);
    let mut p = Painter::new(Fonts::new(None));
    p.begin(1240.0, 1080.0);
    app.draw(Screen::Lower, &mut p, 2.5);
    assert!(!p.figures.is_empty());
    assert!(p.over < p.sprites.len());
}

#[test]
fn choices_from_an_older_version_or_a_damaged_file_still_open() {
    let old: Prefs =
        serde_json::from_str(r#"{"nickname":"Moss","portrait":[1,2,3,0,0,1]}"#).unwrap();
    assert_eq!((old.nickname.as_str(), old.look), ("Moss", avatar::START));
    for look in ["[]", "[250,1]", "\"x\"", "null", "[-1,3.5,900]", "{}"] {
        let text = format!(r#"{{"nickname":"Moss","look":{look}}}"#);
        let read: Prefs = serde_json::from_str(&text).unwrap();
        assert_eq!(read.nickname, "Moss", "{look}");
        assert_eq!(read.look, avatar::sane(&read.look), "{look}");
    }
}

#[test]
fn every_layout_keeps_the_selected_game() {
    let mut app = app(Prefs::default(), 200);
    let mut seen = Vec::new();
    for step in 0..5 {
        let now = 70.0 + f64::from(step);
        for _ in 0..7 {
            press(&mut app, Button::Down, now);
            press(&mut app, Button::Right, now);
        }
        let own = app.game_name().to_owned();
        // Layout stands behind the favorite, below three rows of rooms.
        app.open_hub(now + 0.1);
        (0..3).for_each(|_| press(&mut app, Button::Down, now + 0.1));
        press(&mut app, Button::Right, now + 0.1);
        press(&mut app, Button::A, now + 0.1);
        assert_eq!(app.game_name(), own);
        app.set_games((0..200).map(game).collect(), now + 0.2);
        assert_eq!(app.game_name(), own);
        seen.push(app.prefs.folder_views.values().next().copied().unwrap_or_default());
    }
    use Arrange::{Categories, Grid, List, Physical, Shelf};
    assert_eq!(seen, [Shelf, List, Categories, Physical, Grid]);
}

/// The parts of RetroAchievements that were asked for.
fn asked(app: &mut App) -> Vec<(u32, usize, String)> {
    let found = app.take_effects().into_iter().filter_map(|effect| match effect {
        Effect::Ask { round, part, url } => Some((round, part, url.0)),
        _ => None,
    });
    found.collect()
}

#[test]
fn retroachievements_hears_nothing_before_an_account_and_after_it() {
    let mut app = home(Prefs::default(), 20);
    room(&mut app, TROPHIES, 1.0);
    run(&mut app, 1.0, 1.0);
    assert!(asked(&mut app).is_empty());

    press(&mut app, Button::A, 3.0);
    app.paste("moss", 3.1);
    press(&mut app, Button::Start, 3.2);
    assert!(asked(&mut app).is_empty(), "a name alone is no account");
    app.paste(" k&y ", 3.3);
    press(&mut app, Button::Start, 3.4);
    let first = asked(&mut app);
    assert_eq!(first.len(), 1);
    assert!(first[0].2.starts_with("https://retroachievements.org/API/"));
    assert!(first[0].2.ends_with("u=moss&y=k%26y"));

    // Neither the backup nor the choices know the key.
    assert!(!app.backup().contains("k&y") && !app.backup().contains("moss"));
    let account = app.account.clone().unwrap();
    assert!(!format!("{account:?}").contains("moss"));

    app.answered(first[0].0, 0, 401, "", 4.0);
    assert!(asked(&mut app).is_empty(), "a refused key is not tried again");
    // Look again, and next to it the account.
    press(&mut app, Button::Right, 4.5);
    press(&mut app, Button::A, 4.6);
    assert_eq!(app.panel(), Panel::Menu(Menu::Trophies));
    for _ in 0..12 {
        press(&mut app, Button::Down, 5.0);
    }
    press(&mut app, Button::A, 5.1);
    press(&mut app, Button::A, 5.2);
    assert_eq!(app.account, None);
    app.answered(first[0].0, 0, 200, r#"{"User":"moss","TotalPoints":1}"#, 6.0);
    assert!(asked(&mut app).is_empty(), "a late answer changes nothing");
}

#[test]
fn badges_stand_on_the_shelf_and_open_the_game_they_belong_to() {
    let mut app = home(Prefs::default(), 20);
    app.account = Some(Account { user: "moss".into(), key: "key".into() });
    room(&mut app, TROPHIES, 1.0);
    let answers = [
        r#"{"User":"moss","TotalPoints":9}"#,
        r#"[{"GameID":7,"Title":"Harbor","ImageIcon":"/Images/07.png","NumAchieved":1,"NumPossibleAchievements":3},
            {"GameID":8,"Title":"Tide","NumAchieved":0,"NumPossibleAchievements":3}]"#,
        r#"[{"Title":"First","BadgeName":"11","GameID":7}]"#,
    ];
    let mut kept = Vec::new();
    for answer in answers {
        let (asks, rest): (Vec<_>, Vec<_>) =
            app.take_effects().into_iter().partition(|effect| matches!(effect, Effect::Ask { .. }));
        kept.extend(rest);
        let Effect::Ask { round, part, .. } = asks[0] else { unreachable!() };
        app.answered(round, part, 200, answer, 2.0);
    }
    kept.extend(app.take_effects());
    // The pictures come from one place, and the key never goes there.
    let pictures = |effects: Vec<Effect>| -> Vec<(u32, String)> {
        let found = effects.into_iter().filter_map(|effect| match effect {
            Effect::Fetch { id, url, key, .. } => {
                assert!(key.is_none());
                Some((id, url))
            }
            _ => None,
        });
        found.collect()
    };
    let mut all = pictures(kept);
    all.sort_by(|a, b| a.1.cmp(&b.1));
    let server = "https://media.retroachievements.org/";
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].1, format!("{server}Badge/11.png"));
    assert_eq!(all[1].1, format!("{server}Images/07.png"));
    app.fetched(all[0].0, Answer::Saved, 2.5);
    app.fetched(all[1].0, Answer::Failed(404), 2.5);

    press(&mut app, Button::A, 3.0);
    let question = asked(&mut app);
    assert!(question.len() == 1 && question[0].2.contains("g=7&"), "{question:?}");
    let body = r#"{"ID":7,"NumDistinctPlayers":10,"Achievements":{
        "1":{"Title":"First","BadgeName":"11","DateEarned":"2024-01-01 00:00:00"},
        "2":{"Title":"Second","BadgeName":"12","NumAwarded":3},
        "3":{"Title":"Third","BadgeName":"13","NumAwarded":5}}}"#;
    app.answered(question[0].0, question[0].1, 200, body, 3.5);
    let all = pictures(app.take_effects());
    assert_eq!(all[0].1, format!("{server}Badge/13_lock.png"), "the easiest first");
    assert!(all.iter().all(|(_, url)| !url.ends_with("/11.png")), "that one is there");
    press(&mut app, Button::Right, 4.0);
    press(&mut app, Button::X, 4.1);
    assert_eq!(asked(&mut app).len(), 1, "looks again for this game");

    // Back to the list, and from there to the games. A late answer changes nothing.
    press(&mut app, Button::B, 4.5);
    assert_eq!(app.panel(), Panel::Trophies);
    press(&mut app, Button::Down, 4.6);
    press(&mut app, Button::A, 4.7);
    assert!(asked(&mut app)[0].2.contains("g=8&"));
    press(&mut app, Button::B, 4.8);
    press(&mut app, Button::B, 4.9);
    assert_eq!(app.panel(), Panel::Closed);
}

#[test]
fn a_kept_account_connects_only_when_its_page_opens() {
    let mut app = home(Prefs::default(), 20);
    app.account = Some(Account { user: "moss".into(), key: "key".into() });
    let now = run(&mut app, 0.0, 3.0);
    press(&mut app, Button::A, now);
    press(&mut app, Button::B, now + 1.0);
    assert!(asked(&mut app).is_empty());
    room(&mut app, TROPHIES, now + 2.0);
    assert_eq!(asked(&mut app).len(), 1);
}

#[test]
fn the_folder_studio_changes_nothing_until_it_is_saved() {
    let mut app = home(Prefs::default(), 20);
    let paint = |app: &mut App, now: f64| {
        press(app, Button::Y, now);
        press(app, Button::Down, now + 0.1);
        press(app, Button::A, now + 0.2);
        assert_eq!(app.panel(), Panel::Studio);
        press(app, Button::Right, now + 0.3);
        press(app, Button::A, now + 0.4);
        assert_eq!(app.prefs.folder_tints.len(), 1);
    };
    paint(&mut app, 1.0);
    app.home(2.0);
    assert!(app.prefs.folder_tints.is_empty());
    paint(&mut app, 3.0);
    press(&mut app, Button::B, 4.0);
    assert!(app.prefs.folder_tints.is_empty());
    paint(&mut app, 5.0);
    for _ in 0..5 {
        press(&mut app, Button::Down, 6.0);
    }
    press(&mut app, Button::A, 6.1);
    app.home(7.0);
    assert_eq!((app.panel(), app.prefs.folder_tints.len()), (Panel::Closed, 1));
}

#[test]
fn a_lost_answer_never_blocks_the_next_question() {
    let mut app = home(Prefs::default(), 20);
    app.account = Some(Account { user: "moss".into(), key: "key".into() });
    room(&mut app, TROPHIES, 1.0);
    let old = asked(&mut app);
    // The first of the rows looks again.
    press(&mut app, Button::A, 2.0);
    let new = asked(&mut app);
    assert_eq!((old.len(), new.len()), (1, 1));
    assert_ne!(old[0].0, new[0].0);
}

/// Every button and every place on the lower screen, on each of the three first pages. Nothing may
/// be dead: a press changes the page, the choice, or asks the device for something.
#[test]
fn every_control_below_works_by_touch_and_by_buttons() {
    let far = |app: &mut App, now: f64| {
        let mut painter = Painter::new(Fonts::new(None));
        app.draw(Screen::Lower, &mut painter, now);
    };
    for face in Face::ALL {
        let fresh = || {
            let mut app = home(Prefs { face, ritual: Ritual::Off, ..Prefs::default() }, 60);
            app.set_apps(["a", "b", "c", "d"].iter().map(app_entry).collect(), 0.5);
            app.take_effects();
            app
        };
        let c = 1240.0 / 418.0;
        let left = if face == Face::Together { 76.0 } else { 0.0 };
        let (first, step) = if face == Face::Together { (29.5, 41.0) } else { (34.0, 46.0) };
        // The bubbles.
        let at = |index: usize| (left + first + step * index as f32) * c;
        for (index, panel) in
            [(0, Panel::Menu(Menu::Store)), (1, Panel::Music), (3, Panel::Menu(Menu::Trophies))]
        {
            let mut app = fresh();
            tap(&mut app, at(index), 985.0, 1.0);
            assert_eq!(app.panel(), panel, "{face:?} by touch");
            let mut app = fresh();
            // Up from the first folder leads to them.

            press(&mut app, Button::Up, 1.0);
            (0..index).for_each(|_| press(&mut app, Button::Right, 1.0));
            press(&mut app, Button::A, 1.1);
            assert_eq!(app.panel(), panel, "{face:?} by buttons");
        }
        let mut app = fresh();
        tap(&mut app, at(2), 985.0, 1.0);
        assert_eq!(app.panel(), Panel::Surf);
        press(&mut app, Button::B, 1.5);
        tap(&mut app, at(4), 985.0, 2.0);
        assert_eq!(app.view(), View::Tab(Tab::Settings));
        // The keys at the top and the large one below.
        for (x, button, panel) in
            [(375.0, Button::X, Panel::Hub), (300.0, Button::Y, Panel::Menu(Menu::Folder))]
        {
            let mut app = fresh();
            tap(&mut app, x * c, 25.0 * c, 1.0);
            assert_eq!(app.panel(), panel, "{face:?} {button:?} by touch");
            let mut app = fresh();
            press(&mut app, button, 1.0);
            assert_eq!(app.panel(), panel, "{face:?} {button:?}");
        }
        let mut app = fresh();
        tap(&mut app, 355.0 * c, 985.0, 1.0);
        assert_eq!(app.view(), View::Tab(Tab::Collection), "{face:?}");
        tap(&mut app, 300.0 * c, 25.0 * c, 2.0);
        assert_eq!(app.view(), View::Inspect, "{face:?}");
        press(&mut app, Button::B, 3.0);
        tap(&mut app, 355.0 * c, 985.0, 4.0);
        assert_eq!(launches(&mut app, 4.1).len(), 1, "{face:?}");
        // Another folder, and a game.
        let mut app = fresh();
        let (x, y) = match face {
            Face::Together => (38.0, 93.0),
            Face::Tiles => (70.0, 240.0),
            Face::Carousel | Face::Own => (313.0, 110.0),
        };
        far(&mut app, 1.0);
        tap(&mut app, x * c, y * c, 1.0);
        assert_ne!(app.shown_count(), 60, "{face:?}");
        press(&mut app, Button::B, 2.0);
        assert_eq!(app.shown_count(), 60, "{face:?}");
        if face != Face::Tiles {
            let (x, y) = if face == Face::Together { (253.0, 90.0) } else { (242.0, 270.0) };
            tap(&mut app, x * c, y * c, 5.0);
            assert_eq!(app.view(), View::Tab(Tab::Collection), "{face:?}");
            assert_ne!(app.game_name(), "Game 000", "{face:?}");
        }
    }
}

#[test]
fn a_held_volume_goes_on_and_stops_when_it_is_let_go() {
    let mut app = home(Prefs::default(), 20);
    app.set_levels(levels(3), 1.0);
    app.take_effects();
    let last = |app: &mut App| {
        app.take_effects().into_iter().rev().find_map(|effect| match effect {
            Effect::Level { level, .. } => Some(level),
            _ => None,
        })
    };
    app.rocker(1, 2.0);
    assert_eq!(last(&mut app), Some(4));
    assert!(app.next_frame(Screen::Lower, 2.3).is_some(), "a held button needs frames");
    (0..60).for_each(|step| app.tick(2.0 + f64::from(step) / 60.0));
    let after = last(&mut app).unwrap();
    assert!((8..=15).contains(&after), "{after}");
    app.release_volume();
    (0..60).for_each(|step| app.tick(3.1 + f64::from(step) / 60.0));
    assert_eq!(last(&mut app), None);
    // A finger on the key at the end of the slider does the same.
    app.set_levels(levels(3), 5.0);
    app.ayn(5.0);
    let c = 1.14 * 1920.0 / 701.0;
    let x = 960.0 + (194.0 - 78.0) * c;
    app.touch(Screen::Upper, Touch::Down, x, 37.0 * c, 6.0);
    (0..60).for_each(|step| app.tick(6.0 + f64::from(step) / 60.0));
    app.touch(Screen::Upper, Touch::Up, x, 37.0 * c, 7.0);
    let after = last(&mut app).unwrap();
    assert!(after > 7, "{after}");
    (0..60).for_each(|step| app.tick(7.0 + f64::from(step) / 60.0));
    assert_eq!(last(&mut app), None);
}

#[test]
fn what_the_screen_shows_is_what_opens() {
    // The apps come back where they were, whatever was open over them.
    let mut app = home(Prefs::default(), 20);
    let many: Vec<_> = (0..40).map(|i| app_entry(&format!("app{i:02}").as_str())).collect();
    app.set_apps(many, 0.5);
    press(&mut app, Button::Select, 1.0);
    (0..9).for_each(|_| press(&mut app, Button::Right, 1.1));
    let sprites = |app: &mut App, now: f64| {
        let mut painter = Painter::new(Fonts::new(None));
        painter.begin(1240.0, 1080.0);
        app.draw(Screen::Lower, &mut painter, now);
        painter.sprites.len()
    };
    sprites(&mut app, 2.0);
    let before = sprites(&mut app, 3.0);
    press(&mut app, Button::Start, 4.0);
    press(&mut app, Button::B, 5.0);
    sprites(&mut app, 6.0);
    assert_eq!(sprites(&mut app, 7.0), before);
    // The large key opens the bubble that it stands for, not the game behind it.
    let mut app = app_with_games();
    press(&mut app, Button::Up, 1.0);
    tap(&mut app, 1050.0, 985.0, 2.0);
    assert!(launches(&mut app, 3.0).is_empty());
    assert_eq!(app.panel(), Panel::Menu(Menu::Store));
    // Y and Start work from the bubbles too.
    let mut app = app_with_games();
    press(&mut app, Button::Up, 1.0);
    press(&mut app, Button::Y, 2.0);
    assert_eq!(app.view(), View::Inspect);
    // "All apps" means all of them.
    let mut app = home(Prefs::default(), 20);
    press(&mut app, Button::Select, 1.0);
    let all = app.shown_count();
    press(&mut app, Button::R2, 2.0);
    press(&mut app, Button::B, 3.0);
    press(&mut app, Button::Select, 4.0);
    assert_eq!(app.shown_count(), all);
}

fn app_with_games() -> App {
    app(Prefs { ritual: Ritual::Off, ..Prefs::default() }, 20)
}

/// Answers every question of a search until it ends. Returns the addresses.
fn answer_all(app: &mut App, reply: impl Fn(&str) -> (u16, String)) -> Vec<String> {
    let mut asked = Vec::new();
    let mut open = VecDeque::new();
    for step in 0..500 {
        let effects = app.take_effects();
        open.extend(effects.into_iter().filter_map(|effect| match effect {
            Effect::Fetch { id, url, key, reading, .. } => {
                // Every key goes to its own site and nowhere else.
                let site = |start: &str| url.starts_with(start);
                let own = match key.as_ref().map(|key| key.0.as_str()) {
                    None => ![
                        "https://www.steamgriddb.com/",
                        "https://retroachievements.org/",
                        "https://id.twitch.tv/",
                        "https://api.igdb.com/",
                    ]
                    .into_iter()
                    .any(site),
                    Some("medal") => site("https://retroachievements.org/API/"),
                    Some("id:secret") => url == "https://id.twitch.tv/oauth2/token",
                    Some("id:pass1" | "id:pass2") => site("https://api.igdb.com/v4/games?"),
                    Some(_) => site("https://www.steamgriddb.com/api/v2/"),
                };
                assert!(own, "{url}");
                assert!(!url.contains("medal") && !url.contains("secret"));
                Some((id, url, reading))
            }
            _ => None,
        }));
        assert!(open.len() <= 16, "too many at once");
        let Some((id, url, reading)) = open.pop_front() else { break };
        let (status, body) = reply(&url);
        asked.push(url);
        app.fetched(id, reading.read(status, &body), 2.0 + f64::from(step) * 0.1);
    }
    asked
}

fn open_search(app: &mut App) {
    press(app, Button::Start, 1.0);
    press(app, Button::R1, 1.1);
    (0..3).for_each(|_| press(app, Button::Down, 1.2));
    press(app, Button::A, 1.3);
    assert_eq!(app.panel(), Panel::Finds);
}

fn two_games() -> App {
    let mut app =
        App::new(Prefs { ritual: Ritual::Off, guided: true, ..Prefs::default() }, Fonts::new(None));
    let game = |system: &str, title: &str| Game {
        id: format!("{system}/{title}"),
        title: title.into(),
        system: system.into(),
        uri: format!("content://{title}"),
        path: format!("{system}/{title} (Europe).rom"),
        ..Game::default()
    };
    app.set_apps(vec![app_entry(&"com.retroarch")], 0.0);
    app.set_games(vec![game("GBA", "Harbor Lights"), game("Switch", "Night Ferry")], 0.0);
    app.resize(Screen::Upper, 1920.0, 1080.0);
    app.resize(Screen::Lower, 1240.0, 1080.0);
    app
}

fn server(url: &str) -> (u16, String) {
    let body = if url.ends_with("/metadat/no-intro/Nintendo%20-%20Game%20Boy%20Advance.dat") {
        "game (\nname \"Harbor Lights (Europe)\"\n)\ngame (\nname \"Harbor Lights (USA)\"\n)"
    } else if url.contains("/genre/") {
        "game (\ncomment \"Harbor Lights (USA)\"\ngenre \"Puzzle\"\n)"
    } else if url.contains("autocomplete") {
        r#"{"data": [{"id": 7, "name": "Night Ferry 2"}, {"id": 8, "name": "Night Ferry"}]}"#
    } else if url.contains("grids/game/8") {
        r#"{"data": [{"url": "https://evil.example/a.png"},
            {"url": "https://cdn2.steamgriddb.com/grid/a.png", "thumb": "https://cdn2.steamgriddb.com/thumb/a.png"}]}"#
    } else if url.contains(".png") && !url.contains("Europe") {
        ""
    } else {
        return (404, String::new());
    };
    (200, body.into())
}

#[test]
fn a_search_finds_covers_and_facts() {
    let mut app = two_games();
    app.take_effects();
    open_search(&mut app);
    // Nothing goes online before the player starts it.
    assert!(!app.take_effects().iter().any(|e| matches!(e, Effect::Fetch { .. })));
    press(&mut app, Button::A, 1.5);
    let asked = answer_all(&mut app, server);
    // The game's own release has no picture there, so another one steps in.
    let boxes = "https://raw.githubusercontent.com/libretro-thumbnails/\
        Nintendo_-_Game_Boy_Advance/master/Named_Boxarts/Harbor%20Lights";
    let covers: Vec<&String> = asked.iter().filter(|url| url.contains("/Named_Boxarts/")).collect();
    assert_eq!(
        covers,
        [&format!("{boxes}%20%28Europe%29.png"), &format!("{boxes}%20%28USA%29.png")]
    );
    assert!(!asked.iter().any(|url| url.contains("steamgriddb")), "there is no key");
    let find = &app.finds["GBA/Harbor Lights"];
    assert!(find.cover.is_some() && !find.chosen);
    assert_eq!(find.genre.as_deref(), Some("Puzzle"));
    assert!(!app.finds.contains_key("Switch/Night Ferry"));

    // With a key, SteamGridDB has the rest, and only from its own servers.
    let mut app = two_games();
    app.grid_key = Some(Secret("mine".into()));
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    let asked = answer_all(&mut app, server);
    assert!(asked.iter().any(|url| url == "https://cdn2.steamgriddb.com/grid/a.png"));
    assert!(!asked.iter().any(|url| url.contains("evil")));
    assert!(app.finds["Switch/Night Ferry"].cover.is_some());
}

/// What the servers of a search for one Game Boy Advance game know besides its cover.
fn library_server(url: &str) -> (u16, String) {
    let list = "game (\nname \"Harbor Lights (USA)\"\n)";
    let facts = r#"{"results": {"bindings": [{"name": {"value": "Harbor Lights"},
        "players": {"value": "4"},
        "article": {"value": "https://en.wikipedia.org/wiki/Harbor_Lights_(game)"}}]}}"#;
    let article = r#"{"type": "standard",
        "extract": "Harbor Lights is a puzzle game about a town that lost its lighthouse."}"#;
    let body = match url {
        _ if url.contains("metadat/no-intro") => list,
        _ if url.contains("query.wikidata.org") => facts,
        _ if url == "https://en.wikipedia.org/api/rest_v1/page/summary/Harbor_Lights_(game)" => {
            article
        }
        _ if url.contains("/Named_") && url.ends_with(".png") => "",
        _ => return NO,
    };
    (200, body.into())
}

#[test]
fn a_search_brings_descriptions_and_pictures_too() {
    let mut app = shelf_of("GBA", &["Harbor Lights"]);
    let asked = answer_all(&mut app, library_server);
    let more = app.finds["Harbor Lights"].more.clone();
    assert!(more.about.as_ref().is_some_and(|text| text.contains("lighthouse")), "{asked:?}");
    assert_eq!(more.from.as_deref(), Some("Wikipedia"));
    assert_eq!(more.players.as_deref(), Some("1 to 4 players"));
    assert_eq!((more.shots.len(), more.logo.is_some(), more.clip), (2, true, None));
    let files: BTreeSet<&String> = more.shots.iter().chain(&more.logo).collect();
    assert_eq!(files.len(), 3, "every picture has a file of its own");

    // Everybody was asked, so another search has no reason to go online for it again.
    press(&mut app, Button::A, 60.0);
    let again = answer_all(&mut app, library_server);
    let repeated = |url: &&String| url.contains("Named_") || url.contains("wikipedia.org/api");
    assert_eq!(again.iter().filter(repeated).count(), 0, "{again:?}");

    // What the player already has is never asked for, and always comes first.
    let mut app = two_games();
    let own = Game {
        id: "own".into(),
        title: "Harbor Lights".into(),
        system: "GBA".into(),
        path: "gba/Harbor Lights.zip".into(),
        description: Some("My own words.".into()),
        logo: Some("content://logo".into()),
        shots: vec!["content://1".into(), "content://2".into()],
        ..Game::default()
    };
    app.set_games(vec![own], 0.5);
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    let asked = answer_all(&mut app, library_server);
    let extra = ["Named_Snaps", "Named_Titles", "Named_Logos", "wikipedia.org/api"];
    assert!(!asked.iter().any(|url| extra.iter().any(|part| url.contains(part))), "{asked:?}");
    assert_eq!(app.finds["own"].more.about, None);
}

#[test]
fn wikipedia_gets_a_rest_when_it_is_asked_too_often() {
    let busy = |url: &str| {
        if url.contains("wikipedia.org/api") { (429, String::new()) } else { library_server(url) }
    };
    let articles =
        |asked: &[String]| asked.iter().filter(|url| url.contains("wikipedia.org/api")).count();
    let mut app = shelf_of("GBA", &["Harbor Lights"]);
    assert_eq!(articles(&answer_all(&mut app, busy)), 1);
    assert!(app.finds["Harbor Lights"].more.shots.len() == 2, "the rest goes on");
    app.prefs.reduced_motion = true;
    let wake = app.next_frame(Screen::Lower, 30.0).expect("it wakes up by itself");
    assert!((60.0..70.0).contains(&wake), "{wake}");
    app.tick(wake);
    answer_all(&mut app, library_server);
    let more = &app.finds["Harbor Lights"].more;
    assert!(more.about.is_some() && more.looked > 0);
    // It isn't asked forever.
    let mut app = shelf_of("GBA", &["Harbor Lights"]);
    let mut count = articles(&answer_all(&mut app, busy));
    for step in 1..20 {
        let now = 100.0 * f64::from(step);
        app.tick(now);
        for effect in app.take_effects() {
            if let Effect::Fetch { id, url, reading, .. } = effect {
                count += articles(&[url]);
                app.fetched(id, reading.read(429, ""), now + 1.0);
            }
        }
    }
    assert_eq!(count, 4);
    assert_eq!(app.finds["Harbor Lights"].more.looked, 0, "the next search asks again");
}

#[test]
fn a_question_that_got_lost_is_asked_again_next_time() {
    let mut app = shelf_of("GBA", &["Harbor Lights"]);
    let lost = |url: &str| {
        if url.contains("wikidata") { (500, String::new()) } else { library_server(url) }
    };
    answer_all(&mut app, lost);
    assert_eq!(app.finds["Harbor Lights"].more.looked, 0);
    press(&mut app, Button::A, 60.0);
    answer_all(&mut app, library_server);
    let more = &app.finds["Harbor Lights"].more;
    assert!(more.about.is_some() && more.looked > 0);
}

#[test]
fn a_busy_picture_server_gets_a_rest_too() {
    let mut app = shelf_of("GBA", &["Harbor Lights"]);
    let busy = |url: &str| {
        if url.contains("/Named_Snaps/") { (429, String::new()) } else { library_server(url) }
    };
    answer_all(&mut app, busy);
    assert!(app.finds["Harbor Lights"].more.about.is_some(), "the others go on");
    app.tick(100.0);
    answer_all(&mut app, library_server);
    assert_eq!(app.finds["Harbor Lights"].more.shots.len(), 2);
}

/// Answers everything, with a book from LaunchBox about Harbor Lights.
fn answer_with_book(
    app: &mut App,
    status: u16,
    reply: impl Fn(&str) -> (u16, String),
) -> Vec<String> {
    let text = include_bytes!("../../cartigan-core/tests/data/book.xml");
    let mut asked = Vec::new();
    for step in 0..400 {
        for effect in app.take_effects() {
            let Effect::Fetch { id, url, reading, .. } = effect else { continue };
            let answer = if reading == Reading::Book {
                let mut book = app.book.take().expect("a book to read into");
                if status == 200 && book.read(text) {
                    Answer::Book(book.close())
                } else {
                    Answer::Failed(status)
                }
            } else {
                let (status, body) = reply(&url);
                reading.read(status, &body)
            };
            asked.push(url);
            app.fetched(id, answer, 2.0 + 0.1 * f64::from(step));
        }
    }
    asked
}

#[test]
fn the_book_of_launchbox_has_everything() {
    let pictures = |url: &str| {
        if url.starts_with("https://images.launchbox-app.com/") { (200, String::new()) } else { NO }
    };
    let books = |asked: &[String]| asked.iter().filter(|url| url.ends_with(".zip")).count();
    let mut app = shelf_of("GBA", &["Harbor Lights (USA)"]);
    let asked = answer_with_book(&mut app, 200, pictures);
    let find = app.finds["Harbor Lights (USA)"].clone();
    assert!(find.cover.is_some() && find.more.logo.is_some(), "{asked:?}");
    assert!(asked.iter().any(|url| url.ends_with("/us.jpg")));
    assert_eq!(find.more.shots.len(), 2);
    assert_eq!(find.more.from.as_deref(), Some("LaunchBox"));
    assert_eq!((find.genre.as_deref(), find.year.as_deref()), (Some("Puzzle"), Some("2001")));
    assert!(!asked.iter().any(|url| url.contains("wikidata")), "nothing is left to ask: {asked:?}");
    // It is large, so it is only read again for games that it wasn't asked about.
    press(&mut app, Button::A, 100.0);
    assert_eq!((books(&asked), books(&answer_with_book(&mut app, 200, pictures))), (1, 0));

    // The smaller pictures of the others come first.
    let mut app = shelf_of("GBA", &["Harbor Lights"]);
    let asked = answer_with_book(&mut app, 200, library_server);
    assert!(!asked.iter().any(|url| url.contains("images.launchbox")), "{asked:?}");

    // Without it the search goes on, and the next one tries again.
    for status in [0, 412, 500] {
        let mut app = shelf_of("GBA", &["Harbor Lights"]);
        let asked = answer_with_book(&mut app, status, library_server);
        assert!(app.finds["Harbor Lights"].cover.is_some(), "{asked:?}");
        assert!(asked.iter().any(|url| url.contains("wikidata")));
        press(&mut app, Button::A, 100.0);
        assert_eq!(books(&answer_with_book(&mut app, status, library_server)), 1);
    }
}

#[test]
fn the_book_waits_while_a_game_runs() {
    let mut app = shelf_of("GBA", &["Harbor Lights"]);
    let asks = |app: &mut App| {
        app.take_effects().into_iter().find_map(|effect| match effect {
            Effect::Fetch { id, reading: Reading::Book, .. } => Some(id),
            _ => None,
        })
    };
    let id = asks(&mut app).expect("the book comes first");
    let mut book = app.book.take().unwrap();
    assert!(book.read(b"<LaunchBox>"));
    app.behind();
    assert!(!book.read(b"<LaunchBox>"), "nothing is read behind another app");
    app.fetched(id, Answer::Failed(499), 3.0);
    assert_eq!(asks(&mut app), None);
    app.returned(4.0);
    app.tick(4.0);
    assert!(asks(&mut app).is_some_and(|new| new != id), "it begins again");
}

#[test]
fn arcade_games_get_their_story_and_video() {
    let cabinet = r#"{"release": 6, "result": [{"game_name": "hpatrol", "manufacturer": "Tidewater",
        "genre": "Shooter / Flying", "players": 2, "year": "1984",
        "history": "Arcade game:\r\n\r\nHarbor Patrol (c) 1984 Tidewater.\r\n\r\nKeep the harbor safe from smugglers through sixteen long nights.\r\n\r\n- TECHNICAL -\r\nBoard",
        "url_image_ingame": "https://adb.arcadeitalia.net/media/mame/machines/hpatrol/ingame",
        "url_image_title": "https://elsewhere.example/title",
        "url_image_flyer": "https://adb.arcadeitalia.net/media/mame/machines/hpatrol/flyer",
        "url_video_shortplay": "https://adb.arcadeitalia.net/media/mame/machines/hpatrol/video"}]}"#;
    let mut app = shelf_of("Arcade", &["hpatrol"]);
    let asked = answer_all(&mut app, |url| match url {
        _ if url.ends_with("&game_name=hpatrol") => (200, cabinet.into()),
        _ if url.contains("/machines/hpatrol/") => (200, String::new()),
        _ => NO,
    });
    let find = &app.finds["hpatrol"];
    assert!(find.cover.is_some() && find.more.clip.is_some(), "{asked:?}");
    let about = "Keep the harbor safe from smugglers through sixteen long nights.";
    assert_eq!(find.more.about.as_deref(), Some(about));
    assert_eq!((find.more.shots.len(), find.genre.as_deref()), (1, Some("Shooter")));
    assert!(!asked.iter().any(|url| url.contains("elsewhere")));
}

#[test]
fn a_book_that_cant_be_read_is_put_away() {
    let mut app = shelf_of("GBA", &["Harbor Lights"]);
    // The platform stopped, but nobody told it to.
    let asked = answer_with_book(&mut app, 499, library_server);
    assert_eq!(asked.iter().filter(|url| url.ends_with(".zip")).count(), 1);
    assert!(app.finds["Harbor Lights"].cover.is_some());
}

#[test]
fn a_server_for_extras_that_is_away_ends_nothing() {
    let files: Vec<String> = (0..60).map(|n| format!("patrol{n}")).collect();
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    let mut app = shelf_of("Arcade", &files);
    let asked = answer_all(&mut app, |url| match url {
        _ if url.contains("arcadeitalia") => (0, String::new()),
        _ => NO,
    });
    assert_eq!(asked.iter().filter(|url| url.contains("arcadeitalia")).count(), 3);

    // The pictures of LaunchBox come last, when nobody else answers any more.
    let mut app = shelf_of("GBA", &["Harbor Lights (USA)"]);
    let text = |url: &str| {
        if url.contains("images.launchbox") { (0, String::new()) } else { library_server(url) }
    };
    let books = |asked: &[String]| asked.iter().filter(|url| url.ends_with(".zip")).count();
    answer_with_book(&mut app, 200, text);
    // Another search may fetch what got lost.
    press(&mut app, Button::A, 100.0);
    assert!(books(&answer_with_book(&mut app, 200, text)) <= 1);
}

#[test]
fn several_lists_with_an_old_pass_get_a_new_one_together() {
    let igdb = r#"[{"name": "Harbor Lights", "cover": {"image_id": "co7"}}]"#;
    let passes = std::cell::Cell::new(0);
    let old = std::cell::Cell::new(3);
    let mut app = with_accounts("GBA", &["Harbor Lights"]);
    let games = ["GBA", "SNES", "NES"].map(|system| Game {
        id: system.into(),
        title: "Harbor Lights".into(),
        system: system.into(),
        path: format!("{system}/Harbor Lights.zip"),
        ..Game::default()
    });
    press(&mut app, Button::A, 1.6);
    app.set_games(games.into(), 1.7);
    app.take_effects();
    press(&mut app, Button::A, 1.8);
    let asked = answer_all(&mut app, |url| match url {
        _ if url.contains("twitch") => {
            passes.set(passes.get() + 1);
            (200, format!(r#"{{"access_token": "pass{}"}}"#, passes.get().min(2)))
        }
        _ if url.contains("api.igdb.com") && old.get() > 0 => {
            old.set(old.get() - 1);
            (401, String::new())
        }
        _ if url.contains("api.igdb.com") => (200, igdb.into()),
        _ if url.contains("images.igdb.com") => (200, String::new()),
        _ => NO,
    });
    assert_eq!(passes.get(), 2, "{asked:?}");
    assert_eq!(app.finds.values().filter(|find| find.cover.is_some()).count(), 3, "{asked:?}");
}

/// How long a search takes with servers that need their usual time, and the most questions that
/// each server had to answer at once.
fn time_search(app: &mut App) -> (f64, BTreeMap<String, usize>) {
    let (mut now, mut busy) = (1.5, BTreeMap::new());
    let (mut coming, mut most) = (Vec::<(f64, u32, String, Reading)>::new(), BTreeMap::new());
    loop {
        for effect in app.take_effects() {
            let Effect::Fetch { id, url, reading, .. } = effect else { continue };
            let host = url.split('/').nth(2).unwrap().to_owned();
            let takes = match host.as_str() {
                "query.wikidata.org" => 12.0,
                "raw.githubusercontent.com" => 0.25,
                "en.wikipedia.org" => 0.2,
                _ => 0.6,
            };
            let there = busy.entry(host.clone()).or_insert(0);
            *there += 1;
            let top = most.entry(host).or_insert(0);
            *top = (*there).max(*top);
            coming.push((now + takes, id, url, reading));
        }
        let Some(next) = (0..coming.len()).min_by(|a, b| coming[*a].0.total_cmp(&coming[*b].0))
        else {
            return (now - 1.5, most);
        };
        let (at, id, url, reading) = coming.swap_remove(next);
        now = at;
        *busy.get_mut(url.split('/').nth(2).unwrap()).unwrap() -= 1;
        let (status, body) = if url.contains("query.wikidata.org") {
            let rows: Vec<String> = (0..60)
                .map(|n| {
                    format!(
                        r#"{{"name": {{"value": "Harbor {n}"}}, "article": {{"value": "https://en.wikipedia.org/wiki/Harbor_{n}"}}}}"#
                    )
                })
                .collect();
            (200, format!(r#"{{"results": {{"bindings": [{}]}}}}"#, rows.join(",")))
        } else if url.contains("/no-intro") {
            let rows: Vec<String> =
                (0..60).map(|n| format!("game (\nname \"Harbor {n} (USA)\"\n)\n")).collect();
            (200, rows.concat())
        } else if url.contains("wikipedia.org/api") {
            (200, r#"{"type": "standard", "extract": "A puzzle game about a harbor and its lights at night."}"#.into())
        } else if url.contains("/Named_") && url.ends_with(".png") {
            (200, String::new())
        } else {
            NO
        };
        app.fetched(id, reading.read(status, &body), now);
    }
}

#[test]
fn a_search_asks_several_servers_at_the_same_time() {
    let mut app = two_games();
    let games = ["GBA", "SNES", "NES", "N64", "Genesis"].iter().flat_map(|system| {
        (0..60).map(move |n| Game {
            id: format!("{system}/{n}"),
            title: format!("Harbor {n}"),
            system: (*system).into(),
            path: format!("{system}/Harbor {n}.zip"),
            ..Game::default()
        })
    });
    app.set_games(games.collect(), 0.5);
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    let (took, most) = time_search(&mut app);
    let full = |find: &&Find| find.cover.is_some() && find.more.shots.len() > 1;
    let full = |find: &&Find| full(find) && find.more.about.is_some() && find.more.looked > 0;
    assert_eq!(app.finds.values().filter(full).count(), 300);
    // Six questions at once, whoever they were for, took 90 seconds.
    assert!(took < 70.0, "{took}");
    let width = |host: &str| most[host];
    assert_eq!(width("raw.githubusercontent.com"), 8);
    assert_eq!((width("query.wikidata.org"), width("en.wikipedia.org")), (2, 3), "{most:?}");
}

/// Steam's store with one game that has everything.
fn store_server(url: &str) -> (u16, String) {
    let item = r#"{"response": {"store_items": [{"appid": 620, "success": 1,
        "assets": {"asset_url_format": "steam/apps/620/${FILENAME}?t=1",
                   "library_hero": "library_hero.jpg"},
        "basic_info": {"short_description": "Row from pier to pier and light the lamps again."},
        "categories": {"supported_player_categoryids": [2, 9]},
        "reviews": {"summary_filtered": {"review_count": 90, "percent_positive": 91}},
        "release": {"steam_release_date": 1303171200},
        "screenshots": {"all_ages_screenshots": [
            {"filename": "steam/apps/620/one.jpg"}, {"filename": "steam/apps/620/two.jpg"},
            {"filename": "../../elsewhere.jpg"}]},
        "trailers": {"highlights": [{"all_ages": true, "microtrailer": [
            {"filename": "620/1/film.webm", "type": "video/webm"},
            {"filename": "620/1/film.mp4", "type": "video/mp4"}]}]}}]}}"#;
    match url {
        _ if url.contains("GetItems") => (200, item.into()),
        _ if url.contains("steamstatic.com") && !url.contains("elsewhere") => (200, String::new()),
        _ => NO,
    }
}

fn steam_game() -> Game {
    Game {
        id: "steam:620".into(),
        title: "Harbor Lights".into(),
        system: "Steam".into(),
        uri: cartigan_core::systems::pc_link("steam", "620").expect("a link"),
        path: "Steam/Harbor Lights.steam".into(),
        ..Game::default()
    }
}

const FILM: &str = "https://video.akamai.steamstatic.com/store_trailers/620/1/film.mp4";

#[test]
fn a_game_on_steam_gets_everything_and_videos_stay_in_their_room() {
    let start = || {
        let mut app = two_games();
        app.set_games(vec![steam_game()], 0.5);
        open_search(&mut app);
        press(&mut app, Button::A, 1.5);
        app
    };
    let mut app = start();
    let asked = answer_all(&mut app, store_server);
    assert!(asked.iter().any(|url| url == FILM), "{asked:?}");
    assert!(!asked.iter().any(|url| url.contains("elsewhere")));
    let more = app.finds["steam:620"].more.clone();
    assert_eq!(more.from.as_deref(), Some("Steam"));
    assert_eq!((more.shots.len(), more.rating, more.day), (2, Some(91), Some(15083)));
    assert!(more.logo.is_some() && more.backdrop.is_some());
    assert!(more.clip.as_ref().is_some_and(|file| file.ends_with(".mp4")));

    // Android says when there is no room left. The rest of the search goes on.
    let mut app = start();
    answer_all(&mut app, |url| if url == FILM { (409, String::new()) } else { store_server(url) });
    let more = &app.finds["steam:620"].more;
    assert!(more.clip.is_none() && more.backdrop.is_some());
    // Another search doesn't try the same again.
    press(&mut app, Button::A, 60.0);
    assert!(!answer_all(&mut app, store_server).iter().any(|url| url == FILM));
    // One file that is too large says nothing about the others.
    let mut app = start();
    answer_all(&mut app, |url| if url == FILM { (413, String::new()) } else { store_server(url) });
    press(&mut app, Button::A, 60.0);
    assert!(app.finds["steam:620"].more.looked > 0);

    // The first search by itself leaves the videos to the player.
    let mut first = App::new(Prefs::default(), Fonts::new(None));
    first.set_games(vec![steam_game()], 0.0);
    first.take_effects();
    assert!(first.search_first(1.0));
    let asked = answer_all(&mut first, store_server);
    assert!(!asked.iter().any(|url| url.contains("video.akamai")), "{asked:?}");
    assert!(first.finds["steam:620"].more.backdrop.is_some());
}

/// The last video that Android was told to play, or to stop.
fn films(app: &mut App) -> Vec<Option<cartigan_ui::about::Film>> {
    let effects = app.take_effects().into_iter();
    effects
        .filter_map(|effect| if let Effect::Film(film) = effect { Some(film) } else { None })
        .collect()
}

/// Draws both screens for a while, and answers for their pictures.
fn watch(app: &mut App, from: f64, to: f64) {
    let mut painter = Painter::new(Fonts::new(None));
    let mut now = from;
    while now < to {
        app.tick(now);
        for (screen, size) in [(Screen::Upper, (1920.0, 1080.0)), (Screen::Lower, (1240.0, 1080.0))]
        {
            painter.begin(size.0, size.1);
            app.draw(screen, &mut painter, now);
        }
        while let Some(request) = app.art.next_request() {
            let pixels = [90, 120, 150, 255].repeat(32 * 18);
            app.art.put(&request, cartigan_ui::art::Image::new(32, 18, pixels));
        }
        now += 0.1;
    }
}

fn filmed(prefs: Prefs) -> App {
    let mut app = home(Prefs { guided: true, ..prefs }, 1);
    let one = Game {
        video: Some("content://film.mp4".into()),
        shots: vec!["content://1.png".into(), "content://2.png".into()],
        ..game(0)
    };
    app.set_games(vec![one, game(1)], 0.0);
    press(&mut app, Button::A, 1.0);
    app.take_effects();
    app
}

#[test]
fn a_video_plays_beside_a_game_that_rests_and_stops_when_something_happens() {
    let mut app = filmed(Prefs::default());
    watch(&mut app, 1.1, 2.0);
    assert!(films(&mut app).is_empty(), "not while the player goes through the games");
    watch(&mut app, 2.0, 5.0);
    let told = films(&mut app);
    let [Some(film)] = &told[..] else { panic!("{told:?}") };
    assert_eq!(film.uri, "content://film.mp4");
    let [x, y, w, h] = film.place;
    assert!(x > 0.6 && x + w < 1.0 && y > 0.0 && y + h < 1.0, "right of the game: {film:?}");
    press(&mut app, Button::Right, 5.1);
    watch(&mut app, 5.1, 5.3);
    assert_eq!(films(&mut app), [None], "the next game has none");
    press(&mut app, Button::Left, 6.0);
    watch(&mut app, 6.0, 9.5);
    assert_eq!(films(&mut app).len(), 1);
    app.behind();
    app.tick(9.6);
    assert_eq!(films(&mut app), [None], "another app is in front");
    app.home(20.0);
    app.sleep(true, 21.0);
    films(&mut app);
    // Without the pictures there is no place for it, and calm screens stay calm.
    for prefs in [
        Prefs { prints: false, ..Prefs::default() },
        Prefs { reduced_motion: true, ..Prefs::default() },
    ] {
        let mut app = filmed(prefs);
        watch(&mut app, 1.1, 6.0);
        assert!(films(&mut app).is_empty());
    }
}

#[test]
fn the_page_about_a_game_shows_its_video_and_pictures() {
    let mut app = filmed(Prefs::default());
    press(&mut app, Button::Y, 2.0);
    (0..4).for_each(|_| press(&mut app, Button::Down, 2.1));
    press(&mut app, Button::Right, 2.1);
    press(&mut app, Button::A, 2.2);
    assert_eq!(app.panel(), Panel::About);
    watch(&mut app, 2.3, 4.0);
    let told = films(&mut app);
    assert!(matches!(&told[..], [Some(film)] if film.place[2] > 0.5), "large: {told:?}");
    press(&mut app, Button::R1, 4.1);
    watch(&mut app, 4.1, 5.0);
    assert_eq!(films(&mut app), [None], "a picture is next");
    // Pressed again, the picture takes the whole screen, and the video does the same.
    press(&mut app, Button::A, 5.0);
    press(&mut app, Button::L1, 5.1);
    watch(&mut app, 5.1, 6.0);
    let told = films(&mut app);
    assert!(matches!(&told[..], [Some(film)] if film.place[2] > 0.99 && film.round == 0.0));
    press(&mut app, Button::A, 6.1);
    watch(&mut app, 6.1, 7.0);
    let told = films(&mut app);
    assert!(matches!(&told[..], [Some(film)] if film.place[2] < 0.8), "back: {told:?}");
    // The story is above the pictures, and the way down leads back to the one that shows.
    press(&mut app, Button::R1, 7.1);
    press(&mut app, Button::Up, 7.2);
    press(&mut app, Button::Down, 7.3);
    watch(&mut app, 7.3, 8.0);
    assert_eq!(films(&mut app), [None], "the picture still shows");
    // The end of the strip looks for more about this one game.
    (0..8).for_each(|_| press(&mut app, Button::Right, 8.1));
    press(&mut app, Button::A, 8.2);
    let effects = app.take_effects();
    assert!(effects.iter().any(|effect| matches!(effect, Effect::Fetch { .. })));
    press(&mut app, Button::B, 9.0);
    assert_eq!((app.view(), app.panel()), (View::Inspect, Panel::Closed));
}

#[test]
fn the_strip_of_pictures_stays_on_the_page_and_keeps_what_was_chosen() {
    let mut app = filmed(Prefs::default());
    let text = "Keep the harbor safe from smugglers through sixteen long nights. ".repeat(30);
    let one = Game { description: Some(text), ..game(0) };
    let open = |app: &mut App, one: Game| {
        app.set_games(vec![one, game(1)], 1.0);
        press(app, Button::Y, 2.0);
        (0..4).for_each(|_| press(app, Button::Down, 2.1));
        press(app, Button::Right, 2.1);
        press(app, Button::A, 2.2);
        assert_eq!(app.panel(), Panel::About);
    };
    // With a long story and no pictures, "Find more" is still on the screen and can be touched.
    open(&mut app, one.clone());
    watch(&mut app, 2.3, 3.0);
    app.take_effects();
    tap(&mut app, 100.0, 1000.0, 3.0);
    assert!(app.take_effects().iter().any(|effect| matches!(effect, Effect::Fetch { .. })));

    // A video that arrives later comes first, but the chosen picture stays.
    let mut app = filmed(Prefs::default());
    let shots: Vec<String> = (1..5).map(|number| format!("content://{number}.png")).collect();
    let one = Game { shots, ..one };
    open(&mut app, one.clone());
    watch(&mut app, 2.3, 3.0);
    films(&mut app);
    app.set_games(vec![Game { video: Some("content://film.mp4".into()), ..one }, game(1)], 3.0);
    watch(&mut app, 3.0, 5.0);
    assert_eq!(app.panel(), Panel::About);
    assert!(films(&mut app).iter().all(Option::is_none), "nobody asked for the video");
    press(&mut app, Button::Left, 5.1);
    watch(&mut app, 5.1, 6.0);
    assert!(matches!(&films(&mut app)[..], [Some(_)]), "it is to the left");
}

#[test]
fn the_left_print_turns_through_all_pictures_once() {
    let mut app = home(Prefs { guided: true, waves: false, ..Prefs::default() }, 1);
    let shots = (1..5).map(|number| format!("content://{number}.png")).collect();
    app.set_games(vec![Game { shots, ..game(0) }, game(1)], 0.0);
    press(&mut app, Button::A, 1.0);
    let mut painter = Painter::new(Fonts::new(None));
    let mut asked = std::collections::BTreeSet::new();
    let mut look = |app: &mut App, from: f64, to: f64| {
        let mut now = from;
        while now < to {
            app.tick(now);
            painter.begin(1920.0, 1080.0);
            app.draw(Screen::Upper, &mut painter, now);
            while let Some(request) = app.art.next_request() {
                if request.max.0 == 640 {
                    asked.insert(format!("{:?}", request.source));
                }
                let pixels = [90, 120, 150, 255].repeat(32 * 18);
                app.art.put(&request, cartigan_ui::art::Image::new(32, 18, pixels));
            }
            now += 0.1;
        }
        asked.len()
    };
    assert_eq!(look(&mut app, 1.1, 4.0), 3, "two that show, and the next one");
    assert_eq!(look(&mut app, 4.0, 30.0), 4);
}

#[test]
fn turning_videos_or_pictures_off_removes_what_was_found() {
    let drops = |app: &mut App| {
        let effects = app.take_effects().into_iter();
        effects
            .filter_map(|e| if let Effect::DropArt(f) = e { Some(f) } else { None })
            .flatten()
            .collect::<Vec<_>>()
    };
    for (up, file) in [(4, "a-1.mp4"), (5, "a-2.webp")] {
        let mut app = two_games();
        let mut find = Find::default();
        find.more.clip = Some("a-1.mp4".into());
        find.more.shots = vec!["a-2.webp".into()];
        app.finds.insert("GBA/Harbor Lights".into(), find);
        open_search(&mut app);
        (0..up).for_each(|_| press(&mut app, Button::Up, 1.4));
        let size = |app: &App| if up == 4 { app.prefs.clips } else { app.prefs.stills };
        while size(&app) != 0 {
            press(&mut app, Button::A, 2.0);
        }
        assert!(drops(&mut app).is_empty(), "Off may only be on the way to another size");
        press(&mut app, Button::B, 3.0);
        assert_eq!(drops(&mut app), [file]);
    }
}

#[test]
fn pictures_have_no_limit_until_the_player_sets_one() {
    let mut app = shelf_of("GBA", &["Harbor Lights", "Tide Pool"]);
    let mut pictures = 0;
    for step in 0..60 {
        for effect in app.take_effects() {
            let Effect::Fetch { id, url, reading, room, .. } = effect else { continue };
            assert_eq!(room, 0, "{url}");
            pictures += u32::from(url.contains("/Named_") && !url.contains("Named_Boxarts"));
            let (status, body) = library_server(&url);
            app.fetched(id, reading.read(status, &body), 2.0 + 0.1 * f64::from(step));
        }
    }
    assert!(pictures > 0);

    // The limit that 0.15.0 came with goes away once. A choice stays, also the same one made later.
    let stills = |text: &str| Prefs::parse(text).unwrap().stills;
    assert_eq!(stills(r#"{"lookVersion": 4, "stills": 1000}"#), NO_LIMIT);
    assert_eq!(stills(r#"{"lookVersion": 4}"#), NO_LIMIT);
    assert_eq!(stills(r#"{"lookVersion": 4, "stills": 0}"#), 0);
    assert_eq!(stills(r#"{"lookVersion": 4, "stills": 250}"#), 250);
    assert_eq!(stills(&Prefs { stills: 1000, ..Prefs::default() }.to_json()), 1000);
}

#[test]
fn pictures_stay_in_their_room_but_covers_always_come_in() {
    let mut app = two_games();
    app.prefs.stills = 1000;
    let mut app = shelf(app, "GBA", &["Harbor Lights", "Tide Pool"]);
    let mut rooms = Vec::new();
    for step in 0..60 {
        for effect in app.take_effects() {
            let Effect::Fetch { id, url, reading, room, .. } = effect else { continue };
            let picture = url.contains("/Named_");
            if picture && url.ends_with(".png") {
                assert_eq!(room > 0, !url.contains("Named_Boxarts"), "{url}");
                rooms.push(room);
            }
            let (status, body) = if room > 0 { (409, String::new()) } else { library_server(&url) };
            app.fetched(id, reading.read(status, &body), 2.0 + 0.1 * f64::from(step));
        }
    }
    let find = &app.finds["Harbor Lights"];
    assert!(rooms.contains(&1000) && find.cover.is_some() && find.more.about.is_some());
    assert!(find.more.shots.is_empty());
    assert_eq!(find.more.looked, 0, "with more room, it is looked for again");
}

/// Games of one system, with a search that is about to start.
fn shelf_of(system: &str, files: &[&str]) -> App {
    shelf(two_games(), system, files)
}

fn shelf(mut app: App, system: &str, files: &[&str]) -> App {
    let game = |file: &&str| Game {
        id: (*file).into(),
        title: (*file).into(),
        system: system.into(),
        path: format!("roms/{file}.zip"),
        ..Game::default()
    };
    app.set_games(files.iter().map(game).collect(), 0.5);
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    app
}

#[test]
fn a_search_only_asks_for_pictures_that_are_there() {
    let list = "game (\nname \"Harbor Lights (Europe)\"\n)\ngame (\nname \"Tide Pool (USA)\"\n)";
    let folder = r#"{"tree": [{"path": "Harbor Lights (USA).png"},
        {"path": "Night Ferry II - Low Water (Homebrew).png"}]}"#;
    let reply = |there: bool| {
        move |url: &str| match url {
            _ if url.starts_with("https://api.github.com/") => {
                assert!(
                    url.ends_with("Nintendo_-_Game_Boy_Advance/git/trees/master:Named_Boxarts")
                );
                if there { (200, folder.to_owned()) } else { (403, String::new()) }
            }
            _ if url.contains("no-intro") => (200, list.to_owned()),
            _ if url.contains("(Europe)") || url.contains("Europe%29.png") => (404, String::new()),
            _ if url.contains("/Named_Boxarts/Harbor") => (200, String::new()),
            _ if url.contains("/Named_Boxarts/Night") => (200, String::new()),
            _ if url.contains("/Named_Snaps/Tide") => (200, String::new()),
            _ => (404, String::new()),
        }
    };
    let files = ["Harbor Lights (Europe)", "Night Ferry 2 Low Water", "Tide Pool"];
    let mut app = shelf_of("GBA", &files);
    let asked = answer_all(&mut app, reply(true));
    let boxes: Vec<&String> =
        asked.iter().filter(|url| url.contains("/master/Named_Boxarts/")).collect();
    assert_eq!(boxes.len(), 2, "one for each game that has a box: {boxes:?}");
    let find = |app: &App, id: &str| app.finds.get(id).cloned().unwrap_or_default();
    assert!(files[..2].iter().all(|id| find(&app, id).cover.is_some() && !find(&app, id).screen));
    // Nobody has the third box, so its screen steps in.
    assert!(find(&app, files[2]).cover.is_some() && find(&app, files[2]).screen);

    // GitHub answers only so many times an hour. The search does without it then.
    let mut app = shelf_of("GBA", &files);
    answer_all(&mut app, reply(false));
    assert!(find(&app, files[0]).cover.is_none(), "the list only knows the one that is missing");
    assert!(find(&app, files[2]).screen);
}

#[test]
fn a_search_goes_on_when_one_server_is_out_of_reach() {
    let mut app = two_games();
    let systems = ["GBA", "SNES", "NES", "N64", "GB"];
    let game = |system: &&str| Game {
        id: (*system).into(),
        title: "Harbor Lights (USA)".into(),
        system: (*system).into(),
        path: format!("roms/{system}/Harbor Lights (USA).zip"),
        ..Game::default()
    };
    app.set_games(systems.iter().map(game).collect(), 0.5);
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    let asked = answer_all(&mut app, |url| match url {
        _ if url.starts_with("https://api.github.com/") => (0, String::new()),
        _ if url.contains("/metadat/no-intro/") => {
            (200, "game (\nname \"Harbor Lights (USA)\"\n)".into())
        }
        _ if url.contains("/Named_Boxarts/Harbor") => (200, String::new()),
        _ => (404, String::new()),
    });
    let covered = |id: &str| app.finds.get(id).is_some_and(|find| find.cover.is_some());
    assert!(systems.iter().all(|id| covered(id)), "{asked:?}");
}

#[test]
fn a_running_search_is_saved_now_and_then() {
    let mut app = two_games();
    open_search(&mut app);
    press(&mut app, Button::A, 20.0);
    let saves = |effects: &[Effect]| effects.iter().filter(|e| **e == Effect::SaveFinds).count();
    let mut now = 20.0;
    let mut saved = 0;
    let mut open = std::collections::VecDeque::new();
    loop {
        let effects = app.take_effects();
        saved += saves(&effects);
        open.extend(effects.into_iter().filter_map(|effect| match effect {
            Effect::Fetch { id, url, reading, .. } => Some((id, url, reading)),
            _ => None,
        }));
        // Another app comes in front in the middle of it, and Android may close Cartigan then.
        if now > 21.0 {
            app.behind();
            assert_eq!(saves(&app.take_effects()), 1);
            // The answers that were still on their way are kept too.
            let (id, url, reading) = open.pop_front().expect("one is still on its way");
            let (status, body) = server(&url);
            app.fetched(id, reading.read(status, &body), now + 0.1);
            assert_eq!(saves(&app.take_effects()), 1);
            break;
        }
        let (id, url, reading) = open.pop_front().expect("it still runs");
        let (status, body) = server(&url);
        now += 0.3;
        app.fetched(id, reading.read(status, &body), now);
    }
    assert_eq!(saved, 1, "not after every answer");
}

#[test]
fn a_box_takes_the_place_of_a_screen() {
    let folder = r#"{"tree": [{"path": "Tide Pool (USA).png"}]}"#;
    let mut app = shelf_of("GBA", &["Tide Pool"]);
    let old =
        Find { cover: Some("old-7.webp".into()), screen: true, sharp: true, ..Find::default() };
    app.finds.insert("Tide Pool".into(), old.clone());
    answer_all(&mut app, |_| (404, String::new()));
    assert_eq!(app.finds["Tide Pool"].cover, old.cover, "it stays while there is no box");
    press(&mut app, Button::A, 90.0);
    answer_all(&mut app, |url| match url {
        _ if url.starts_with("https://api.github.com/") => (200, folder.into()),
        _ if url.contains("/Named_Boxarts/Tide") => (200, String::new()),
        _ => (404, String::new()),
    });
    let find = &app.finds["Tide Pool"];
    assert!(find.cover.is_some() && find.cover != old.cover && !find.screen);
}

/// A search in which only RetroAchievements and IGDB can help.
fn with_accounts(system: &str, files: &[&str]) -> App {
    let mut app = shelf_of(system, &[]);
    let account = |user: &str, key: &str| Account { user: user.into(), key: key.into() };
    app.account = Some(account("moss", "medal"));
    app.igdb = Some(account("id", "secret"));
    let game = |file: &&str| Game {
        id: (*file).into(),
        title: (*file).into(),
        system: system.into(),
        path: format!("roms/{file}.zip"),
        ..Game::default()
    };
    app.set_games(files.iter().map(game).collect(), 1.6);
    press(&mut app, Button::A, 1.7);
    app
}

const NO: (u16, String) = (404, String::new());

#[test]
fn other_sites_have_what_the_free_ones_lack() {
    let reply = |url: &str| match url {
        _ if url.contains("API_GetGameList.php?i=5") => {
            let list =
                r#"[{"Title": "Harbor Lights", "ID": 12}, {"Title": "Low Water", "ID": 13}]"#;
            (200, list.into())
        }
        _ if url.ends_with("API_GetGame.php?i=12") => {
            (200, r#"{"ImageBoxArt": "/Images/051872.png"}"#.into())
        }
        // Nobody added this box, and what is there instead is no cover.
        _ if url.ends_with("API_GetGame.php?i=13") => {
            (200, r#"{"ImageBoxArt": "/Images/000002.png"}"#.into())
        }
        _ if url.contains("twitch") => (200, r#"{"access_token": "pass1"}"#.into()),
        _ if url.contains("offset 0;") => {
            assert!(url.contains("platforms = (24)"));
            let game = r#"{"name": "Tide Pool", "cover": {"image_id": "co7"}}"#;
            // A full page, so there is another one.
            (200, format!("[{}]", vec![game; 500].join(",")))
        }
        _ if url.contains("offset 500;") => {
            let game = r#"{"name": "Night Ferry", "cover": {"image_id": "co8"}}"#;
            (200, format!("[{game}]"))
        }
        _ if url == "https://media.retroachievements.org/Images/051872.png" => (200, String::new()),
        _ if url.starts_with("https://images.igdb.com/") => (200, String::new()),
        _ => NO,
    };
    let files = ["Harbor Lights", "Tide Pool", "Night Ferry", "Low Water"];
    let mut app = with_accounts("GBA", &files);
    let asked = answer_all(&mut app, reply);
    let has = |id: &str| app.finds.get(id).is_some_and(|find| find.cover.is_some());
    assert_eq!(files.map(has), [true, true, true, false], "{asked:?}");
    let count = |part: &str| asked.iter().filter(|url| url.contains(part)).count();
    assert_eq!((count("GetGameList"), count("twitch"), count("api.igdb.com")), (1, 1, 2));
    assert!(!asked.iter().any(|url| url.contains("steam")));
}

#[test]
fn a_site_that_fails_stops_nobody_else() {
    let igdb = r#"[{"name": "Harbor Lights", "cover": {"image_id": "co7"}}]"#;
    // RetroAchievements doesn't take the key, and the pass for IGDB is an old one.
    let old = std::cell::Cell::new(true);
    let reply = |url: &str| match url {
        _ if url.contains("retroachievements") => (401, String::new()),
        _ if url.contains("twitch") => {
            (200, format!(r#"{{"access_token": "pass{}"}}"#, if old.get() { 1 } else { 2 }))
        }
        _ if url.contains("api.igdb.com") && old.replace(false) => (401, String::new()),
        _ if url.contains("api.igdb.com") => (200, igdb.into()),
        _ if url.contains("images.igdb.com") => (200, String::new()),
        _ => NO,
    };
    let mut app = with_accounts("GBA", &["Harbor Lights", "Tide Pool"]);
    let asked = answer_all(&mut app, reply);
    assert!(app.finds["Harbor Lights"].cover.is_some(), "{asked:?}");
    assert_eq!(asked.iter().filter(|url| url.contains("retroachievements")).count(), 1);

    // Too many questions, a wrong secret or no connection to one site end nothing else.
    for status in [0, 400, 403, 429, 503] {
        let mut app = with_accounts("Wii", &["Harbor Lights"]);
        let asked = answer_all(&mut app, |url| match url {
            _ if url.contains("retroachievements") || url.contains("twitch") => {
                (status, String::new())
            }
            _ if url.contains("wiitdb") => (200, "RHLE01 = Harbor Lights\n".into()),
            _ if url.ends_with("/wii/cover/US/RHLE01.png") => (200, String::new()),
            _ => NO,
        });
        assert!(app.finds["Harbor Lights"].cover.is_some(), "{status}: {asked:?}");
    }
}

#[test]
fn games_that_are_on_steam_too_get_its_cover() {
    let store = r#"{"response": {"store_items": [{"success": 1, "appid": 70, "assets": {
        "asset_url_format": "steam/apps/70/${FILENAME}?t=1",
        "library_capsule_2x": "ab/library_600x900_2x.jpg"}}]}}"#;
    let mut app = shelf_of("Switch", &["Harbor Lights", "Tide Pool"]);
    let asked = answer_all(&mut app, |url| match url {
        _ if url.contains("storesearch") && url.ends_with("Harbor%20Lights") => {
            let found = r#"{"items": [{"id": 71, "name": "Harbor Lights - Soundtrack"},
                {"id": 70, "name": "Harbor Lights™"}]}"#;
            (200, found.into())
        }
        _ if url.contains("storesearch") => (200, r#"{"items": []}"#.into()),
        _ if url.contains("GetItems") => (200, store.into()),
        _ if url.contains("library_600x900") => (200, String::new()),
        _ => NO,
    });
    assert!(app.finds["Harbor Lights"].cover.is_some(), "{asked:?}");
    assert!(app.finds.get("Tide Pool").is_none_or(|find| find.cover.is_none()));
    // A cartridge from long ago isn't in that store, so it never hears of it.
    let mut app = shelf_of("GBA", &["Harbor Lights"]);
    assert!(!answer_all(&mut app, |_| NO).iter().any(|url| url.contains("steam")));
}

#[test]
fn a_disc_of_the_ps3_goes_by_its_number() {
    let mut app = shelf_of("PS3", &["Night Ferry", "Whatever [BLES00932]"]);
    let asked = answer_all(&mut app, |url| match url {
        _ if url.contains("ps3tdb.txt") => (200, "BLJM60001 = Night Ferry\n".into()),
        _ if url.ends_with("/ps3/coverM/JA/BLJM60001.jpg") => (200, String::new()),
        _ if url.ends_with("/ps3/coverHQ/EN/BLES00932.jpg") => (200, String::new()),
        _ => (404, String::new()),
    });
    assert_eq!(app.finds.values().filter(|find| find.cover.is_some()).count(), 2, "{asked:?}");
}

#[test]
fn a_found_cover_is_on_the_cartridge() {
    for system in ["Switch", "3DS", "NDS"] {
        let mut app = home(Prefs { guided: true, ..Prefs::default() }, 1);
        let one = Game { id: "one".into(), title: "One".into(), system: system.into(), ..game(0) };
        app.set_games(vec![one], 0.0);
        app.art_root = "file:///art/".into();
        let find = Find { cover: Some("one-1.webp".into()), sharp: true, ..Find::default() };
        app.finds.insert("one".into(), find);
        press(&mut app, Button::A, 1.0);
        let mut painter = Painter::new(Fonts::new(None));
        let art = |app: &mut App, painter: &mut Painter, now: f64| {
            let mut asked = Vec::new();
            for step in 0..4 {
                app.draw(Screen::Upper, painter, now + f64::from(step));
                while let Some(request) = app.art.next_request() {
                    let pixels =
                        (0..64 * 80).flat_map(|i| [(i % 251) as u8, 90, 20, 255]).collect();
                    app.art.put(&request, cartigan_ui::art::Image::new(64, 80, pixels));
                    asked.push(request.source);
                }
            }
            asked
        };
        let asked = art(&mut app, &mut painter, 3.0);
        let cover = cartigan_ui::art::Source::Uri("file:///art/one-1.webp".into());
        assert!(asked.contains(&cover), "{system}: {asked:?}");
        assert!(!painter.quads.is_empty());
    }
}

#[test]
fn every_key_has_a_link_to_its_website() {
    let opened = |app: &mut App| {
        let all = app.take_effects().into_iter();
        all.filter_map(|e| if let Effect::OpenAny(any) = e { Some(any) } else { None }).collect()
    };
    let tap = |app: &mut App, part: f32, now: f64| {
        // The keys below the keyboard: Cancel, Get key, Paste.
        app.touch(Screen::Lower, Touch::Down, 1240.0 * part, 1050.0, now);
        app.touch(Screen::Lower, Touch::Up, 1240.0 * part, 1050.0, now + 0.05);
    };
    let mut app = two_games();
    app.take_effects();
    open_search(&mut app);
    press(&mut app, Button::Up, 1.4);
    press(&mut app, Button::A, 1.5);
    assert_eq!(app.panel(), Panel::Name);
    tap(&mut app, 0.5, 2.0);
    let all: Vec<Any> = opened(&mut app);
    assert_eq!(all, [Any::GridKey]);
    // Home leads back to the keyboard once, so the key can be pasted.
    app.behind();
    app.home(9.0);
    assert_eq!(app.panel(), Panel::Name);
    app.home(10.0);
    assert_eq!(app.panel(), Panel::Closed);

    // IGDB has two parts, and both come from the same page.
    let mut app = two_games();
    open_search(&mut app);
    press(&mut app, Button::Up, 1.4);
    press(&mut app, Button::Up, 1.5);
    press(&mut app, Button::A, 1.6);
    app.take_effects();
    for part in ["id", "secret"] {
        tap(&mut app, 0.5, 2.0);
        let all: Vec<Any> = opened(&mut app);
        assert_eq!(all, [Any::IgdbKey]);
        app.paste(part, 2.5);
        press(&mut app, Button::Start, 2.6);
    }
    assert_eq!(app.panel(), Panel::Finds);
    assert_eq!(app.igdb, Some(Account { user: "id".into(), key: "secret".into() }));

    let mut app = home(Prefs::default(), 3);
    app.resize(Screen::Lower, 1240.0, 1080.0);
    room(&mut app, TROPHIES, 1.0);
    press(&mut app, Button::A, 3.0);
    app.paste("moss", 3.1);
    press(&mut app, Button::Start, 3.2);
    app.take_effects();
    tap(&mut app, 0.5, 4.0);
    let all: Vec<Any> = opened(&mut app);
    assert_eq!(all, [Any::TrophyKey]);
}

#[test]
fn free_sources_cover_switch_and_facts() {
    let wiki = r#"{"results": {"bindings": [{"name": {"value": "Night Ferry"},
        "genre": {"value": "puzzle video game"}, "developer": {"value": "Tidewater"},
        "year": {"value": "2019"}}]}}"#;
    let reply = |url: &str| {
        let body = if url.contains("switchtdb.txt") {
            "AAACA = Night Ferry"
        } else if url.contains("Q19610114") {
            wiki
        } else if url.contains("Q188642") {
            // One busy server doesn't stop the others.
            return (429, String::new());
        } else if !url.ends_with("/switch/coverHQ/EN/AAACA.jpg") {
            return (404, String::new());
        } else {
            ""
        };
        (200, body.to_owned())
    };
    let mut app = two_games();
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    let asked = answer_all(&mut app, reply);
    assert!(!asked.iter().any(|url| url.contains("steamgriddb")));
    assert!(app.finds["Switch/Night Ferry"].cover.is_some(), "it needn't wait for Wikidata");
    app.tick(100.0);
    answer_all(&mut app, reply);
    let find = &app.finds["Switch/Night Ferry"];
    assert!(find.cover.is_some());
    assert_eq!(find.genre.as_deref(), Some("Puzzle"));
    assert_eq!(find.developer.as_deref(), Some("Tidewater"));
    assert_eq!(find.year.as_deref(), Some("2019"));
}

#[test]
fn arcade_games_learn_their_titles() {
    let list = "game (\nname \"Harbor Patrol (World)\"\nyear \"1984\"\n\
        rom ( name hpatrol.zip size 1 )\n)";
    let mut app = two_games();
    let file = Game {
        id: "a".into(),
        title: "hpatrol".into(),
        system: "Arcade".into(),
        path: "arcade/hpatrol.zip".into(),
        ..Game::default()
    };
    app.set_games(vec![file.clone()], 0.5);
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    answer_all(&mut app, |url| match url.ends_with("MAME.dat") {
        true => (200, list.into()),
        false => (404, String::new()),
    });
    assert_eq!(app.finds["a"].title.as_deref(), Some("Harbor Patrol"));
    assert_eq!(app.finds["a"].year.as_deref(), Some("1984"));
    app.set_games(vec![file.clone()], 90.0);
    assert_eq!(app.game_name(), "Harbor Patrol");
    // A name from ES-DE comes first.
    app.set_games(vec![Game { title: "Patrol!".into(), ..file.clone() }], 91.0);
    assert_eq!(app.game_name(), "Patrol!");
    // The found title also counts for the order.
    let other = Game { id: "b".into(), title: "Harbor Zone".into(), ..Game::default() };
    let short = Game { title: "hpatrol".into(), ..file };
    app.set_games(vec![other, short], 92.0);
    let order: Vec<&str> = app.games().iter().map(|game| game.id.as_str()).collect();
    assert_eq!(order, ["a", "b"]);
}

fn dropped(effects: &[Effect], file: &str) -> bool {
    effects.iter().any(|e| matches!(e, Effect::DropArt(files) if files.iter().any(|f| f == file)))
}

fn pick_cover(app: &mut App) {
    press(app, Button::A, 0.9);
    press(app, Button::Y, 1.0);
    (0..3).for_each(|_| press(app, Button::Down, 1.1));
    press(app, Button::A, 1.2);
    answer_all(app, server);
    press(app, Button::A, 80.0);
}

#[test]
fn a_new_cover_after_a_restart_stays() {
    let mut app = two_games();
    pick_cover(&mut app);
    answer_all(&mut app, server);
    let first = app.finds["GBA/Harbor Lights"].cover.clone().unwrap();
    // The same steps in a new process lead to another file, and only the old one goes.
    let mut next = two_games();
    next.set_finds(app.finds.clone(), |_| true);
    pick_cover(&mut next);
    let Some(Effect::Fetch { id, .. }) =
        next.take_effects().into_iter().find(|e| matches!(e, Effect::Fetch { .. }))
    else {
        panic!("nothing asked");
    };
    next.fetched(id, Answer::Saved, 81.0);
    let second = next.finds["GBA/Harbor Lights"].cover.clone().unwrap();
    assert_ne!(first, second);
    let effects = next.take_effects();
    assert!(dropped(&effects, &first) && !dropped(&effects, &second));
    // A file that went missing doesn't count as a cover.
    next.set_finds(app.finds.clone(), |_| false);
    assert_eq!(next.finds["GBA/Harbor Lights"].cover, None);
}

#[test]
fn a_search_survives_a_new_window_and_waits_behind_other_apps() {
    let mut app = two_games();
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    let fetches = |app: &mut App| {
        let effects = app.take_effects().into_iter();
        let ask = |e| if let Effect::Fetch { id, url, .. } = e { Some((id, url)) } else { None };
        effects.filter_map(ask).collect::<Vec<_>>()
    };
    let lost = fetches(&mut app);
    assert!(!lost.is_empty());
    // Another app is in front, so an answer leads to no new question.
    app.behind();
    app.fetched(lost[0].0, Answer::Failed(404), 2.0);
    app.tick(3.0);
    assert!(fetches(&mut app).is_empty());
    // The window that would have carried the others is gone. They are asked once more.
    app.rebuilt(4.0);
    app.tick(4.1);
    let again = fetches(&mut app);
    assert!(lost[1..].iter().all(|(_, url)| again.iter().any(|(_, new)| new == url)));
    // A picture that nobody waits for any more doesn't stay on the device.
    let mut app = two_games();
    pick_cover(&mut app);
    let effects = app.take_effects();
    let Some(Effect::Fetch { id, file: Some(file), .. }) =
        effects.into_iter().find(|e| matches!(e, Effect::Fetch { file: Some(_), .. }))
    else {
        panic!("nothing asked");
    };
    press(&mut app, Button::B, 81.0);
    app.fetched(id, Answer::Saved, 82.0);
    assert!(dropped(&app.take_effects(), &file));
    assert!(app.finds.is_empty());
}

#[test]
fn a_refused_key_leaves_the_free_sources_alone() {
    let mut app = two_games();
    app.grid_key = Some(Secret("old".into()));
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    answer_all(&mut app, |url| match url.contains("www.steamgriddb.com") {
        true => (401, String::new()),
        false => server(url),
    });
    assert!(app.finds["GBA/Harbor Lights"].cover.is_some());
}

#[test]
fn a_search_gives_up_and_waits() {
    // Without a connection it stops soon.
    let mut app = two_games();
    app.grid_key = Some(Secret("mine".into()));
    open_search(&mut app);
    press(&mut app, Button::A, 1.5);
    assert!(answer_all(&mut app, |_| (0, String::new())).len() <= 18);
    // A second press stops it, and a late answer changes nothing.
    press(&mut app, Button::A, 100.0);
    let late: Vec<_> = app.take_effects();
    press(&mut app, Button::A, 101.0);
    for effect in late {
        if let Effect::Fetch { id, url, reading, .. } = effect {
            let (status, body) = server(&url);
            app.fetched(id, reading.read(status, &body), 102.0);
        }
    }
    assert!(app.finds.is_empty());
    // Nothing is asked while a game runs, and it goes on after that.
    press(&mut app, Button::A, 103.0);
    let waiting = app.take_effects();
    press(&mut app, Button::B, 104.0);
    press(&mut app, Button::B, 104.1);
    press(&mut app, Button::A, 104.5);
    press(&mut app, Button::A, 105.0);
    launches(&mut app, 105.0);
    assert_eq!(app.view(), View::Playing);
    app.take_effects();
    for effect in waiting {
        if let Effect::Fetch { id, url, reading, .. } = effect {
            let (status, body) = server(&url);
            app.fetched(id, reading.read(status, &body), 106.0);
        }
    }
    app.tick(107.0);
    assert!(!app.take_effects().iter().any(|e| matches!(e, Effect::Fetch { .. })));
    app.returned(108.0);
    app.tick(108.1);
    assert!(app.take_effects().iter().any(|e| matches!(e, Effect::Fetch { .. })));
}

#[test]
fn one_game_gets_the_cover_that_the_player_picks() {
    let mut app = two_games();
    press(&mut app, Button::A, 0.9);
    press(&mut app, Button::Y, 1.0);
    (0..3).for_each(|_| press(&mut app, Button::Down, 1.1));
    press(&mut app, Button::A, 1.2);
    assert_eq!(app.panel(), Panel::Picker);
    answer_all(&mut app, server);
    press(&mut app, Button::A, 80.0);
    answer_all(&mut app, server);
    assert_eq!(app.panel(), Panel::Closed);
    let find = &app.finds["GBA/Harbor Lights"];
    assert!(find.chosen && find.cover.is_some());
    // And back again.
    press(&mut app, Button::A, 90.0);
    answer_all(&mut app, |_| (404, String::new()));
    press(&mut app, Button::Down, 91.0);
    press(&mut app, Button::A, 92.0);
    assert_eq!(app.finds["GBA/Harbor Lights"].cover, None);
}

/// What gets launched when A is pressed now, as player and core.
fn opened_with(app: &mut App, now: f64) -> (String, Option<String>) {
    app.prefs.ritual = Ritual::Off;
    press(app, Button::A, now);
    let launch = number(app);
    app.checked(launch, None, now);
    let started = app.take_effects().into_iter().find_map(|effect| match effect {
        Effect::Launch { player, core, .. } => Some((player.expect("an emulator"), core)),
        _ => None,
    });
    started.expect("a launch")
}

#[test]
fn a_game_opens_in_the_core_chosen_for_its_system_or_for_itself() {
    const RETROARCH: &str = "com.retroarch.aarch64";
    let with = |prefs: Prefs| opened_with(&mut app(prefs, 1), 1.0);
    let owned = |core: &str| (RETROARCH.to_owned(), Some(core.to_owned()));
    // The first one on the list, by its name in RetroArch.
    assert_eq!(with(Prefs::default()), owned("snes9x"));
    let choice = |core: &str| format!("{RETROARCH}#{core}");
    let mut prefs = Prefs::default();
    prefs.players.insert("SNES".into(), choice("bsnes"));
    assert_eq!(with(prefs.clone()), owned("bsnes"));
    prefs.game_players.insert("id-0".into(), choice("mesen-s"));
    assert_eq!(with(prefs.clone()), owned("mesen-s"));
    // One that was removed from the device gives way.
    prefs.game_players.insert("id-0".into(), "com.example.gone".into());
    assert_eq!(with(prefs), owned("bsnes"));
}

#[test]
fn a_game_opens_on_the_screen_chosen_for_its_system_or_for_itself() {
    let with = |prefs: Prefs, system: &str| {
        let mut app = app(prefs, 1);
        let mut game = app.games()[0].clone();
        game.system = system.into();
        app.set_games(vec![game], 0.5);
        app.prefs.ritual = Ritual::Off;
        press(&mut app, Button::A, 1.0);
        let launch = number(&mut app);
        app.checked(launch, None, 1.0);
        let found = app.take_effects().into_iter().find_map(|effect| match effect {
            Effect::Launch { seat, .. } => Some(seat),
            _ => None,
        });
        found.expect("a launch")
    };
    assert_eq!(with(Prefs::default(), "SNES"), Seat::Upper);
    assert_eq!(with(Prefs::default(), "NDS"), Seat::Both, "it has two screens itself");
    let mut prefs = Prefs::default();
    prefs.seats.insert("SNES".into(), Seat::Lower);
    prefs.seats.insert("NDS".into(), Seat::Upper);
    assert_eq!(with(prefs.clone(), "SNES"), Seat::Lower);
    assert_eq!(with(prefs.clone(), "NDS"), Seat::Upper);
    prefs.game_seats.insert("id-0".into(), Seat::Both);
    assert_eq!(with(prefs, "SNES"), Seat::Both);
}

#[test]
fn the_screen_is_the_last_line_below_the_emulators() {
    let mut app = app(Prefs::default(), 1);
    press(&mut app, Button::Y, 1.0);
    for step in 0..12 {
        (0..step).for_each(|_| press(&mut app, Button::Right, 1.1));
        press(&mut app, Button::A, 1.2);
        if app.panel() == Panel::Menu(Menu::Runs) {
            break;
        }
        app.home(1.3);
        press(&mut app, Button::A, 1.4);
        press(&mut app, Button::Y, 1.5);
    }
    assert_eq!(app.panel(), Panel::Menu(Menu::Runs));
    (0..40).for_each(|_| press(&mut app, Button::Down, 2.0));
    press(&mut app, Button::Right, 2.1);
    press(&mut app, Button::Right, 2.2);
    assert_eq!(app.panel(), Panel::Menu(Menu::Runs), "it stays open");
    assert_eq!(app.prefs.game_seats["id-0"], Seat::Lower);
    assert!(app.prefs.seats.is_empty() && app.prefs.game_players.is_empty());
    // Back to what all games of the system do.
    press(&mut app, Button::Left, 2.3);
    press(&mut app, Button::Left, 2.4);
    assert!(app.prefs.game_seats.is_empty());
}

#[test]
fn the_list_of_cores_opens_from_a_game_and_from_the_settings() {
    let mut app = app(Prefs::default(), 1);
    press(&mut app, Button::Y, 1.0);
    for step in 0..12 {
        if app.panel() == Panel::Menu(Menu::Runs) {
            break;
        }
        assert_eq!(app.view(), View::Inspect);
        // From tool to tool, until the one that names the emulator.
        for _ in 0..step {
            press(&mut app, Button::Right, 1.1);
        }
        press(&mut app, Button::A, 1.2);
        if app.panel() != Panel::Menu(Menu::Runs) {
            app.home(1.3);
            press(&mut app, Button::A, 1.4);
            press(&mut app, Button::Y, 1.5);
        }
    }
    assert_eq!(app.panel(), Panel::Menu(Menu::Runs));
    // Like all games of the system, and then every core.
    press(&mut app, Button::Down, 2.0);
    press(&mut app, Button::Down, 2.1);
    press(&mut app, Button::A, 2.2);
    assert_eq!(app.prefs.game_players["id-0"], "com.retroarch.aarch64#snes9x2010");
    assert_eq!(app.panel(), Panel::Closed);
    assert!(app.prefs.players.is_empty(), "only this game changes");
}

fn switch(id: &str, path: &str) -> Game {
    let title = path.rsplit('/').next().unwrap_or(path).rsplit_once('.').map_or(path, |p| p.0);
    Game {
        id: id.into(),
        title: title.into(),
        system: if path.ends_with("nup") { "Peanuts Native" } else { "Switch" }.into(),
        uri: format!("uri:{path}"),
        path: path.into(),
        ..Game::default()
    }
}

#[test]
fn switch_games_open_in_eden_or_in_peanuts_native() {
    const EDEN: &str = "dev.eden.eden_emulator";
    const PEANUTS: &str = "dev.nxnative.android.peanuts";
    let apps = [EDEN, PEANUTS].map(|package| AppEntry {
        package: package.into(),
        label: package.into(),
        category: -1,
        ..AppEntry::default()
    });
    let open = |player: Option<&str>, down: usize| {
        let mut prefs = Prefs { ritual: Ritual::Off, face: Face::Together, ..Prefs::default() };
        prefs.players.extend(player.map(|player| ("Switch".to_owned(), player.to_owned())));
        let mut app = App::new(prefs, Fonts::new(None));
        app.set_apps(apps.clone().into(), 0.0);
        app.set_games(
            vec![
                switch("a", "switch/Amber Road.nsp"),
                switch("b", "peanuts/Amber Road [0100F43008C44000].nup"),
                switch("c", "peanuts/Blue Harbor.nup"),
            ],
            0.0,
        );
        assert_eq!(app.shown_count(), 2, "the same game is there once");
        press(&mut app, Button::A, 1.0);
        for _ in 0..down {
            press(&mut app, Button::Right, 1.5);
        }
        press(&mut app, Button::A, 2.0);
        let launch = number(&mut app);
        app.checked(launch, None, 2.0);
        let effects = app.take_effects().into_iter();
        let mut started = effects.filter_map(|effect| match effect {
            Effect::Launch { player, uri, system, .. } => Some((player?, uri, system)),
            _ => None,
        });
        started.next_back().expect("a launch")
    };
    let expect = |player: &str, uri: &str| (player.to_owned(), uri.to_owned(), "Switch".to_owned());
    assert_eq!(open(None, 0), expect(EDEN, "uri:switch/Amber Road.nsp"));
    let prepared = "uri:peanuts/Amber Road [0100F43008C44000].nup";
    assert_eq!(open(Some(PEANUTS), 0), expect(PEANUTS, prepared));
    // One that only Peanuts Native can read opens there, whatever the others use.
    assert_eq!(open(Some(EDEN), 1), expect(PEANUTS, "uri:peanuts/Blue Harbor.nup"));
}

#[test]
fn the_first_scan_looks_for_art_by_itself_and_later_ones_do_not() {
    let fetches = |app: &mut App| {
        let effects = app.take_effects().into_iter();
        effects.filter(|effect| matches!(effect, Effect::Fetch { .. })).count()
    };
    let mut first = home(Prefs::default(), 12);
    first.take_effects();
    assert!(first.search_first(1.0) && fetches(&mut first) > 0);
    assert!(!first.search_first(2.0));
    let mut later = home(first.prefs.clone(), 12);
    later.take_effects();
    assert!(!later.search_first(1.0) && fetches(&mut later) == 0);
    assert!(!App::new(Prefs::default(), Fonts::new(None)).search_first(1.0), "without games");
}

#[test]
fn an_older_choice_of_the_first_page_moves_to_the_home_menu_once() {
    let face = |text: &str| Prefs::parse(text).expect("preferences").face;
    assert_eq!(face(r#"{"lookVersion":2,"face":"Together"}"#), Face::Tiles);
    assert_eq!(face(r#"{"lookVersion":3,"face":"Together"}"#), Face::Together);
}

fn prepared(id: &str, path: &str) -> Game {
    Game { system: "Peanuts Native".into(), ..switch(id, path) }
}

#[test]
fn what_was_written_down_about_a_prepared_game_goes_to_its_twin() {
    let mut prefs = Prefs { face: Face::Together, ..Prefs::default() };
    prefs.favorites.insert("b".into());
    prefs.recent = vec!["b".into(), "a".into()];
    prefs.play_seconds = [("a".to_owned(), 60), ("b".to_owned(), 600)].into();
    prefs.starts = [("a".to_owned(), 1), ("b".to_owned(), 4)].into();
    prefs.diary = [(5, [("a".to_owned(), 60), ("b".to_owned(), 600)].into())].into();
    prefs.notes.insert("b".into(), "Second gate".into());
    prefs.shelves.insert("Trips".into(), ["b".to_owned()].into());
    prefs.session = Some(Session { id: "b".into(), played: 12.0, ..Session::default() });
    let mut app = App::new(prefs, Fonts::new(None));
    app.set_finds([("b".to_owned(), Find::default())].into(), |_| true);
    let games = vec![
        switch("a", "switch/Amber Road.nsp"),
        prepared("b", "peanuts/Amber Road [0100F43008C44000].nutshell"),
    ];
    for _ in 0..2 {
        app.set_games(games.clone(), 0.0);
        let all = &app.prefs;
        assert_eq!(all.favorites, ["a".to_owned()].into());
        assert_eq!(all.recent, ["a"]);
        assert_eq!(all.play_seconds, [("a".to_owned(), 660)].into());
        assert_eq!(all.starts, [("a".to_owned(), 5)].into());
        assert_eq!(all.diary[&5], [("a".to_owned(), 660)].into());
        assert_eq!(all.notes["a"], "Second gate");
        assert_eq!(all.shelves["Trips"], ["a".to_owned()].into());
        assert_eq!(all.session.as_ref().map(|session| session.id.as_str()), Some("a"));
        assert!(app.finds.contains_key("a") && app.finds.len() == 1);
        // It was played in Peanuts Native, so it stays there.
        assert_eq!(all.game_players["a"], "dev.nxnative.android.peanuts");
    }
}

#[test]
fn prepared_games_only_join_a_file_that_is_surely_the_same_game() {
    let count = |games: &[(&str, &str)]| {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        let id = |index: usize| format!("id-{index}");
        let games = games.iter().enumerate().map(|(index, (path, system))| Game {
            system: (*system).into(),
            ..switch(&id(index), path)
        });
        app.set_games(games.collect(), 0.0);
        app.games().len()
    };
    const FILE: &str = "Switch";
    const NUT: &str = "Peanuts Native";
    // By number, whatever the names say, and not when the numbers differ.
    assert_eq!(
        count(&[("s/A [0100000000010000].nsp", FILE), ("p/B [0100000000010000].nutshell", NUT)]),
        1
    );
    assert_eq!(
        count(&[("s/A [0100000000010000].nsp", FILE), ("p/A [0100000000020000].nutshell", NUT)]),
        2
    );
    // By title only if it is there once on each side.
    assert_eq!(count(&[("s/A.nsp", FILE), ("p/A [0100000000020000].nutshell", NUT)]), 1);
    assert_eq!(count(&[("s/A.nsp", FILE), ("s/x/A.xci", FILE), ("p/A.nutshell", NUT)]), 3);
    assert_eq!(count(&[("s/A.nsp", FILE), ("p/A.nutshell", NUT), ("p/x/A.nutshell", NUT)]), 3);
    // A name without any letters says nothing.
    assert_eq!(count(&[("s/!!.nsp", FILE), ("p/??.nutshell", NUT)]), 2);
}

#[test]
fn a_prepared_game_follows_the_version_of_peanuts_native_that_was_chosen() {
    const PLUS: &str = "dev.nxnative.android.peanuts.plus";
    let apps = ["dev.eden.eden_emulator", "dev.nxnative.android.peanuts", PLUS];
    let with = |system: &str, choice: &str| {
        let mut prefs = Prefs::default();
        prefs.players.insert(system.into(), choice.into());
        let mut app = App::new(prefs, Fonts::new(None));
        let entry = |package: &str| AppEntry { package: package.into(), ..AppEntry::default() };
        app.set_apps(apps.map(entry).into(), 0.0);
        app.set_games(vec![prepared("c", "peanuts/Blue Harbor.nutshell")], 0.0);
        app.player_of(&app.games()[0]).expect("a player")
    };
    assert_eq!(with("Switch", PLUS), PLUS);
    assert_eq!(with("Peanuts Native", PLUS), PLUS, "the choice from before 0.7.1");
    assert_eq!(with("Switch", apps[0]), apps[1]);
}

#[test]
fn nothing_goes_online_by_itself_for_an_older_library_or_during_a_game() {
    let mut older = home(Prefs::default(), 12);
    older.settled();
    assert!(!older.search_first(1.0));
    let session = Session { id: "id-0".into(), ..Session::default() };
    let mut playing = home(Prefs { session: Some(session), ..Prefs::default() }, 12);
    assert!(!playing.search_first(1.0));
}

#[test]
fn covers_from_an_older_version_get_sharper() {
    let list = "game (\nname \"Tide Pool (Europe)\"\nserial \"CTR-P-AXCP\"\n)";
    let scan = "https://art.gametdb.com/3ds/coverHQ/EN/AXCP.jpg";
    let search = |status: u16| {
        let mut app = two_games();
        let game = |name: &str| Game {
            id: name.into(),
            title: name.into(),
            system: "3DS".into(),
            path: format!("3ds/{name} (Europe).3ds"),
            ..Game::default()
        };
        app.set_games(vec![game("Tide Pool"), game("Other")], 0.5);
        for (id, chosen) in [("Tide Pool", false), ("Other", true)] {
            let old = Find { cover: Some("old.webp".into()), chosen, ..Find::default() };
            app.finds.insert(id.into(), old);
        }
        open_search(&mut app);
        press(&mut app, Button::A, 1.5);
        let asked = answer_all(&mut app, |url| match url {
            _ if url.contains("no-intro") => (200, list.into()),
            _ if url == scan => (status, String::new()),
            _ => (404, String::new()),
        });
        assert!(asked.iter().any(|url| url == scan));
        assert!(!asked.iter().any(|url| url.contains("/Named_Boxarts/")), "it has the small one");
        assert_eq!(app.finds["Other"].cover.as_deref(), Some("old.webp"), "the player's pick");
        let find = app.finds["Tide Pool"].clone();
        (find.cover.expect("a cover") == "old.webp", find.sharp)
    };
    assert_eq!(search(200), (false, true));
    assert_eq!(search(404), (true, true), "nobody has to look twice");
    assert_eq!(search(503), (true, false), "a busy server gets another chance");
}

#[test]
fn a_cartridge_shows_its_title_until_its_picture_is_there() {
    let quads = |pictures: bool| {
        let mut app = home(Prefs::default(), 0);
        // A cover fills the label of this one, with no room for a title beside it.
        app.set_games(vec![Game { system: "GB".into(), ..game(0) }], 0.5);
        press(&mut app, Button::A, 1.0);
        let mut painter = Painter::new(Fonts::new(None));
        for step in 0..4 {
            app.draw(Screen::Upper, &mut painter, 1.6 + 0.2 * f64::from(step));
            while let Some(request) = app.art.next_request().filter(|_| pictures) {
                let image = printed(&Fonts::new(None), &request.source, request.max);
                app.art.put(&request, image);
            }
        }
        painter.quads.len()
    };
    // "Game 000" has seven letters that show, and the picture itself is one plane.
    assert_eq!(quads(false), quads(true) + 7 - 1);
}

#[test]
fn the_tray_swaps_a_game_with_two_presses() {
    let recent = ["id-3", "id-5", "gone", "id-7"].map(String::from).to_vec();
    let mut app = home(Prefs { recent, ..Prefs::default() }, 20);
    room(&mut app, TRAY, 1.0);
    assert_eq!(app.panel(), Panel::Tray);
    press(&mut app, Button::Right, 2.0);
    press(&mut app, Button::A, 3.0);
    let launch = number(&mut app);
    app.checked(launch, None, 3.1);
    run(&mut app, 3.1, 5.0);
    assert_eq!((app.view(), inserted(&app)), (View::Playing, Some("id-5")));
    app.started(launch);

    // From the pause, the tray opens on the one before it.
    app.home(20.0);
    app.take_effects();
    (0..2).for_each(|_| press(&mut app, Button::Right, 21.0));
    press(&mut app, Button::A, 21.0);
    assert_eq!(app.panel(), Panel::Tray);
    press(&mut app, Button::A, 22.0);
    assert_eq!((app.panel(), inserted(&app)), (Panel::Tray, Some("id-5")), "not at once");
    // Too late counts as the first press again.
    press(&mut app, Button::A, 40.0);
    assert_eq!(app.panel(), Panel::Tray);
    press(&mut app, Button::A, 41.0);
    assert!(matches!(app.view(), View::Ritual { .. }));
    let launch = number(&mut app);
    app.checked(launch, None, 41.1);
    run(&mut app, 41.1, 5.0);
    assert_eq!(inserted(&app), Some("id-3"));
    app.started(launch);

    // Leaving it changes nothing.
    app.home(60.0);
    (0..2).for_each(|_| press(&mut app, Button::Right, 61.0));
    press(&mut app, Button::A, 61.0);
    press(&mut app, Button::B, 62.0);
    assert_eq!(
        (app.view(), app.panel(), inserted(&app)),
        (View::Paused, Panel::Closed, Some("id-3"))
    );
}

#[test]
fn pulled_games_were_never_started_and_do_not_come_right_back() {
    let names = |from: usize, to: usize| (from..to).map(|i| format!("id-{i}"));
    let starts = names(0, 10).map(|id| (id, 1)).collect();
    let mut prefs = Prefs { starts, ..Prefs::default() };
    prefs.progress.insert("id-12".into(), Progress::Someday);
    prefs.progress.insert("id-13".into(), Progress::Finished);
    let mut app = home(prefs, 20);
    room(&mut app, PULL, 1.0);
    let pulled = |app: &mut App, now: f64| -> BTreeSet<String> {
        (0..3)
            .map(|place| {
                if place > 0 {
                    press(app, Button::Right, now);
                }
                app.tray_choice().expect("a game").id.clone()
            })
            .collect()
    };
    let first = pulled(&mut app, 2.0);
    assert!(first.len() == 3 && first.contains("id-12"), "someday comes first");
    press(&mut app, Button::X, 3.0);
    let second = pulled(&mut app, 4.0);
    assert!(first.is_disjoint(&second));
    let fresh: BTreeSet<String> = names(10, 20).filter(|id| id != "id-13").collect();
    assert!(first.is_subset(&fresh) && second.is_subset(&fresh));
    // Y leads to the game itself.
    let own = app.tray_choice().map(|game| game.title.clone());
    press(&mut app, Button::Y, 5.0);
    assert_eq!((app.view(), Some(app.game_name().to_owned())), (View::Inspect, own));

    // With one game there is no choice, and without any nothing opens.
    let mut one = home(Prefs::default(), 1);
    room(&mut one, PULL, 1.0);
    assert_eq!(one.tray_choice().map(|game| game.id.as_str()), Some("id-0"));
    press(&mut one, Button::X, 2.0);
    assert!(one.tray_choice().is_some());
}

#[test]
fn a_game_stands_on_one_of_the_three_shelves_and_someday_turns_into_playing() {
    let mut app = app(Prefs::default(), 20);
    let stage = |app: &App| app.prefs.progress.get("id-0").copied();
    press(&mut app, Button::Y, 1.0);
    (0..2).for_each(|_| press(&mut app, Button::Down, 1.0));
    press(&mut app, Button::A, 1.0);
    press(&mut app, Button::A, 2.0);
    assert_eq!(stage(&app), Some(Progress::Playing));
    (0..2).for_each(|_| press(&mut app, Button::Down, 3.0));
    press(&mut app, Button::A, 3.0);
    assert_eq!(stage(&app), Some(Progress::Someday));
    press(&mut app, Button::A, 3.1);
    assert_eq!(stage(&app), None);
    press(&mut app, Button::A, 3.2);
    (0..2).for_each(|_| press(&mut app, Button::B, 4.0));
    // All games, then the new folder.
    press(&mut app, Button::R1, 5.0);
    assert_eq!((app.shown_count(), app.game_name()), (1, "Game 000"));
    press(&mut app, Button::A, 6.0);
    let launch = number(&mut app);
    app.checked(launch, None, 6.1);
    run(&mut app, 6.1, 5.0);
    assert_eq!(stage(&app), Some(Progress::Playing));
    assert_eq!(Prefs::parse(&app.prefs.to_json()), Some(app.prefs.clone()));
}

#[test]
fn the_discs_of_a_game_share_a_case() {
    let disc = |id: &str, path: &str| Game {
        id: id.into(),
        title: path.rsplit('/').next().unwrap_or(path).into(),
        system: "PS1".into(),
        uri: format!("uri:{id}"),
        path: format!("psx/{path}.cue"),
        ..Game::default()
    };
    let games = vec![
        disc("b", "Far Shore (USA) (Disc 2)"),
        disc("a", "Far Shore (USA) (Disc 1)"),
        disc("c", "Far Shore (Europe) (Disc 1)"),
        // Two versions of one disc, so nobody can tell what belongs together.
        disc("d", "Night Rail (Disc 1)"),
        disc("e", "Night Rail (disc 1)"),
        disc("f", "Night Rail (Disc 2)"),
    ];
    let session = Session { id: "b".into(), ..Session::default() };
    let mut prefs = Prefs { session: Some(session), ..Prefs::default() };
    prefs.play_seconds = [("a".to_owned(), 60), ("b".to_owned(), 40)].into();
    let mut app = App::new(prefs, Fonts::new(None));
    app.set_apps(vec![app_entry(&"com.retroarch")], 0.0);
    app.set_games(games.clone(), 0.0);
    let ids: BTreeSet<&str> = app.games().iter().map(|game| game.id.as_str()).collect();
    assert_eq!(ids, ["a", "c", "d", "e", "f"].into());
    assert_eq!((inserted(&app), app.prefs.play_seconds["a"]), (Some("a"), 100));
    assert!(!app.prefs.game_players.contains_key("a"));
    // The second disc was in, so it goes in again.
    app.booted(1);
    app.resize(Screen::Upper, 1920.0, 1080.0);
    app.resize(Screen::Lower, 1240.0, 1080.0);
    press(&mut app, Button::A, 1.0);
    app.button_up(Button::A, 1.1);
    assert_eq!(launches(&mut app, 1.1)[0].0, "uri:b");
    // Another scan finds the same.
    app.set_games(games.clone(), 90.0);
    assert_eq!((app.games().len(), app.prefs.discs["a"].as_str()), (5, "b"));

    // Choices from before they shared a case know nothing of that.
    let mut old = Prefs { favorites: ["b".to_owned()].into(), ..Prefs::default() };
    old.play_seconds = [("a".to_owned(), 60), ("b".to_owned(), 40)].into();
    app.home(91.0);
    app.go_back(old, false, 92.0);
    assert!(app.prefs.favorites.contains("a") && app.prefs.play_seconds["a"] == 100);
    press(&mut app, Button::A, 94.0);
    app.button_up(Button::A, 94.1);
    assert_eq!(launches(&mut app, 94.1)[0].0, "uri:b", "the one in the console stays");
}

/// Discs 1 to 3 of a game, without those in `gone`.
fn case(gone: &[usize]) -> Vec<Game> {
    let left = (1..=3).filter(|number| !gone.contains(number));
    let game = |number: usize| Game {
        id: format!("d{number}"),
        title: "Tide".into(),
        system: "PS1".into(),
        uri: format!("uri:{number}"),
        path: format!("psx/Tide (Disc {number}).cue"),
        ..Game::default()
    };
    left.map(game).collect()
}

#[test]
fn another_disc_only_replaces_a_running_one_on_a_second_press() {
    let mut app = App::new(Prefs { mark: false, ..Prefs::default() }, Fonts::new(None));
    app.booted(1);
    app.set_apps(vec![app_entry(&"com.retroarch")], 0.0);
    app.set_games(case(&[]), 0.0);
    app.resize(Screen::Upper, 1920.0, 1080.0);
    app.resize(Screen::Lower, 1240.0, 1080.0);
    app.prefs.discs.insert("d1".into(), "d2".into());
    let begin = |app: &mut App, now: f64| {
        let mut asked = Vec::new();
        for step in 0..100 {
            let now = now + f64::from(step) * 0.05;
            app.tick(now);
            asked.extend(launches(app, now));
        }
        assert_eq!(asked.len(), 1);
        asked.remove(0).0
    };
    press(&mut app, Button::A, 1.0);
    press(&mut app, Button::A, 2.0);
    assert_eq!(begin(&mut app, 3.1), "uri:2");
    // Paused, and another disc chosen on its page.
    app.home(20.0);
    app.prefs.discs.insert("d1".into(), "d3".into());
    press(&mut app, Button::B, 21.0);
    press(&mut app, Button::A, 22.0);
    app.take_effects();
    press(&mut app, Button::A, 23.0);
    assert!(
        app.toast().is_some_and(|text| text.starts_with("Disc 2 is still")),
        "{:?}",
        app.view()
    );
    press(&mut app, Button::A, 24.0);
    assert!(matches!(app.view(), View::Ritual { .. }));
    assert_eq!(begin(&mut app, 24.1), "uri:3");
    // A missing disc moves no other, and neither does a new first one.
    for gone in [&[2][..], &[1, 2], &[]] {
        app.set_games(case(gone), 50.0);
    }
    app.home(60.0);
    app.prefs.discs.clear();
    press(&mut app, Button::A, 61.0);
    app.button_up(Button::A, 61.1);
    assert_eq!(launches(&mut app, 61.1).last().map(|launch| launch.0.as_str()), Some("uri:3"));
}

#[test]
fn a_scan_under_the_open_tray_keeps_the_choice() {
    let recent = ["id-3", "id-5", "id-7"].map(String::from).to_vec();
    let mut app = home(Prefs { recent, ..Prefs::default() }, 20);
    room(&mut app, TRAY, 1.0);
    (0..2).for_each(|_| press(&mut app, Button::Right, 2.0));
    let games = app.games().to_vec();
    let without = |gone: &[&str]| {
        games.iter().filter(|game| !gone.contains(&&*game.id)).cloned().collect::<Vec<_>>()
    };
    let chosen = |app: &App| app.tray_choice().map(|game| game.id.clone());
    app.set_games(without(&["id-3"]), 3.0);
    assert_eq!(chosen(&app).as_deref(), Some("id-7"));
    app.set_games(without(&["id-7"]), 4.0);
    assert_eq!(chosen(&app).as_deref(), Some("id-5"));
}

#[test]
fn going_back_to_before_the_update_can_be_undone() {
    let mut app = home(Prefs { columns: 6, ..Prefs::default() }, 20);
    app.kept = Some(20_000);
    // The last row of the last page in Settings.
    room(&mut app, SETTINGS, 1.0);
    assert_eq!(app.view(), View::Tab(Tab::Settings));
    press(&mut app, Button::L1, 1.1);
    press(&mut app, Button::L1, 1.15);
    let last = |app: &mut App, now: f64| {
        (0..8).for_each(|_| press(app, Button::Down, now));
        app.take_effects();
        press(app, Button::A, now);
        app.take_effects()
    };
    assert_eq!(last(&mut app, 1.2), [Effect::GoBack { undo: false }]);
    let newer = app.prefs.clone();
    app.go_back(Prefs { columns: 3, ..Prefs::default() }, false, 2.0);
    assert_eq!(app.prefs.columns, 3);
    assert!(app.take_effects().contains(&Effect::SavePrefs));
    assert_eq!(last(&mut app, 3.0), [Effect::GoBack { undo: true }]);
    app.go_back(newer, true, 4.0);
    assert_eq!(app.prefs.columns, 6);
    assert_eq!(last(&mut app, 5.0), [Effect::GoBack { undo: false }]);
}

/// What Android was asked to do to all sound last. `None` without news.
fn tone(app: &mut App) -> Option<Option<Shape>> {
    app.take_effects().into_iter().rev().find_map(|effect| match effect {
        Effect::Tone(shape) => Some(shape),
        _ => None,
    })
}

#[test]
fn the_equalizer_keeps_one_choice_for_the_speakers_and_one_for_headphones() {
    let mut app = home(Prefs::default(), 20);
    app.set_levels(levels(9), 1.0);
    room(&mut app, QUICK, 1.0);
    (0..2).for_each(|_| app.button(Button::Down, 2.0));
    app.button(Button::A, 2.0);
    assert_eq!(app.panel(), Panel::Equalizer);
    assert_eq!(tone(&mut app), None, "looking at it changes nothing");
    // The second band goes up by three.
    app.button(Button::Right, 3.0);
    (0..3).for_each(|_| app.button(Button::Up, 3.0));
    let shape = tone(&mut app).flatten().expect("it turns on by itself");
    let most = shape.bands.iter().map(|(_, gain)| *gain).fold(0.0, f32::max);
    assert!((most - 3.0).abs() < 0.2 && (shape.gain + 3.0).abs() < 0.01, "{shape:?}");
    assert_eq!(app.prefs.tones[0].bands[..3], [0, 3, 0]);
    // Headphones have their own, and nobody changed that yet.
    app.set_levels(Levels { output: "Headphones".into(), ..levels(9) }, 4.0);
    assert_eq!(tone(&mut app), Some(None));
    app.button(Button::X, 5.0);
    app.button(Button::R1, 5.0);
    assert_eq!((app.prefs.tones[1].bands[1], app.prefs.tones[1].boost), (6, 1));
    assert_eq!(app.prefs.tones[0].bands[1], 3);
    app.set_levels(levels(9), 6.0);
    assert_eq!(tone(&mut app), Some(Some(shape)));
    // A new window has to hear about it again.
    app.rebuilt(6.5);
    assert!(matches!(tone(&mut app), Some(Some(_))));
}

#[test]
fn the_speaker_fix_is_for_the_speakers_only() {
    let mut app = home(Prefs::default(), 20);
    app.set_levels(levels(9), 1.0);
    room(&mut app, QUICK, 1.0);
    (0..3).for_each(|_| app.button(Button::Down, 2.0));
    app.button(Button::A, 2.0);
    let clearer = tone(&mut app).flatten().expect("Android hears about it");
    assert_eq!((app.prefs.speaker_fix, clearer.presses.len()), (1, 4));
    app.button(Button::Right, 3.0);
    let fuller = tone(&mut app).flatten().expect("and about the next one");
    assert_ne!(clearer, fuller);
    app.button(Button::Right, 3.5);
    assert_eq!((app.prefs.speaker_fix, tone(&mut app)), (2, None), "there is no more");
    for output in ["Headphones", "HDMI", "Buds"] {
        app.set_levels(Levels { output: output.into(), ..levels(9) }, 4.0);
        assert_eq!(app.prefs.speaker_fix, 2);
        assert_eq!(tone(&mut app), (output == "Headphones").then_some(None), "{output}");
    }
    app.set_levels(levels(9), 5.0);
    assert_eq!(tone(&mut app), Some(Some(fuller)));
    app.button(Button::A, 6.0);
    assert_eq!((app.prefs.speaker_fix, tone(&mut app)), (0, Some(None)), "A goes around");
}

#[test]
fn jamesdsp_takes_the_sound_over_and_gives_it_back() {
    let mut app = home(Prefs::default(), 20);
    app.set_levels(levels(9), 1.0);
    let equalizer = |app: &mut App, now: f64| {
        room(app, QUICK, now);
        (0..2).for_each(|_| app.button(Button::Down, now));
        app.button(Button::A, now);
    };
    equalizer(&mut app, 1.0);
    app.button(Button::Up, 2.0);
    let shape = tone(&mut app).flatten().expect("Cartigan's own");
    // Without the app there is only the way to get it.
    app.button(Button::Start, 3.0);
    assert_eq!(app.panel(), Panel::Menu(Menu::Dsp));
    app.button(Button::A, 3.1);
    assert!(app.take_effects().contains(&Effect::OpenAny(Any::JamesDsp)));
    assert!(!app.prefs.james_dsp);
    let james = "me.timschneeberger.rootlessjamesdsp";
    app.set_apps(vec![app_entry(&james)], 4.0);
    assert_eq!(tone(&mut app), None, "it is there, but nobody chose it");
    app.button(Button::A, 5.0);
    let effects = app.take_effects();
    assert!(effects.contains(&Effect::Tone(None)));
    assert!(effects.contains(&Effect::OpenApp(james.into())));
    // While it does the sound, the way to the equalizer leads to its switch.
    app.button(Button::B, 6.0);
    assert_eq!(app.panel(), Panel::Closed);
    equalizer(&mut app, 7.0);
    assert_eq!(app.panel(), Panel::Menu(Menu::Dsp));
    app.button(Button::A, 8.0);
    assert_eq!(tone(&mut app), Some(Some(shape.clone())));
    app.button(Button::A, 9.0);
    app.take_effects();
    // Whoever removes the app hears Cartigan's equalizer again.
    app.set_apps(vec![app_entry(&"com.retroarch")], 10.0);
    assert_eq!(tone(&mut app), Some(Some(shape)));
}

#[test]
fn a_finger_drags_a_band_and_y_turns_the_equalizer_off() {
    let mut app = home(Prefs::default(), 20);
    app.set_levels(levels(9), 1.0);
    room(&mut app, QUICK, 1.0);
    (0..2).for_each(|_| app.button(Button::Down, 2.0));
    app.button(Button::A, 2.0);
    let c = 1240.0 / 418.0;
    let (x, top) = ((12.0 + 39.4 * 4.5) * c, 60.0);
    app.touch(Screen::Lower, Touch::Down, x, top + 154.0 * c, 3.0);
    app.touch(Screen::Lower, Touch::Move, x + 300.0, 0.0, 3.1);
    app.touch(Screen::Lower, Touch::Up, x + 300.0, 0.0, 3.2);
    assert_eq!(app.prefs.tones[0].bands, [0, 0, 0, 0, 12, 0, 0, 0, 0, 0], "it stays on its band");
    assert!(app.prefs.tones[0].on);
    app.take_effects();
    app.button(Button::Y, 4.0);
    assert_eq!(tone(&mut app), Some(None));
    app.toned(false, 5.0);
    app.button(Button::B, 6.0);
    assert_eq!(app.panel(), Panel::Closed);
}

fn device() -> Device {
    Device { timeout: 60, brightness: Some(255), may_change: true, ..Device::default() }
}

#[test]
fn the_thors_own_settings_turn_and_never_run_hot_with_a_slow_fan() {
    let knobs = |app: &mut App| -> Vec<(Knob, u32)> {
        let all = app.take_effects().into_iter();
        all.filter_map(|effect| match effect {
            Effect::Knob(knob, value) => Some((knob, value)),
            _ => None,
        })
        .collect()
    };
    let mut app = home(Prefs::default(), 20);
    let thor = Thor { state: 2, fan: Some(1), sticks: Some(false), ..Thor::default() };
    app.set_device(Device { thor: Thor { state: 1, ..Thor::default() }, ..device() }, 1.0);
    room(&mut app, POWER, 1.0);
    // Without the helper there is only the way to it.
    app.button(Button::A, 2.0);
    let effects = app.take_effects();
    assert!(effects.contains(&Effect::Allow(Access::Below)));
    assert!(!effects.iter().any(|effect| matches!(effect, Effect::Knob(..))));
    // The rows that come with it leave the choice where it was.
    app.button(Button::Down, 2.5);
    app.set_device(Device { thor, ..device() }, 3.0);
    app.button(Button::Left, 3.5);
    assert!(app.take_effects().iter().any(|effect| matches!(effect, Effect::Light(_))));
    app.button(Button::Up, 3.6);
    app.button(Button::Up, 3.7);
    app.button(Button::Left, 4.0);
    assert_eq!(knobs(&mut app), [], "nothing is slower than standard");
    app.button(Button::Right, 4.1);
    app.button(Button::Right, 4.2);
    app.button(Button::Right, 4.3);
    assert_eq!(knobs(&mut app), [(Knob::Speed, 1), (Knob::Speed, 2)]);
    // The quiet fan gave way to the smart one, and only the louder one is left.
    app.button(Button::Down, 5.0);
    app.button(Button::Left, 5.1);
    assert_eq!(knobs(&mut app), []);
    app.button(Button::A, 5.2);
    app.button(Button::A, 5.3);
    assert_eq!(knobs(&mut app), [(Knob::Fan, 5), (Knob::Fan, 4)]);
    // An answer from before the change doesn't undo it on the page.
    app.set_device(Device { thor: Thor { state: 2, ..Thor::default() }, ..device() }, 5.4);
    app.button(Button::A, 5.5);
    assert_eq!(knobs(&mut app), [(Knob::Fan, 5)]);
    // On any other device nothing of it is there.
    app.set_device(device(), 20.0);
    app.button(Button::Up, 21.0);
    app.button(Button::Up, 21.1);
    app.button(Button::Left, 21.2);
    assert!(app.take_effects().iter().any(|effect| matches!(effect, Effect::Light(_))));
}

#[test]
fn deep_rest_is_told_once_and_goes_off_where_the_device_refuses() {
    let told = |app: &mut App| -> Vec<bool> {
        let all = app.take_effects().into_iter();
        all.filter_map(|effect| match effect {
            Effect::DeepRest(on) => Some(on),
            _ => None,
        })
        .collect()
    };
    let rest =
        |refused| Device { rest: Rest { there: true, refused, lost: 3, minutes: 500 }, ..device() };
    let mut app = home(Prefs { deep_rest: true, ..Prefs::default() }, 20);
    app.set_device(device(), 1.0);
    assert!(told(&mut app).is_empty(), "there is no way to do it");
    app.set_device(rest(false), 2.0);
    assert_eq!(told(&mut app), [true]);
    assert!(told(&mut app).is_empty());
    app.set_device(rest(true), 3.0);
    assert_eq!((told(&mut app), app.prefs.deep_rest), (vec![false], false));
    assert!(app.toast().unwrap().contains("Deep rest is off"));
}

#[test]
fn underclock_is_told_to_the_device_again_when_it_may_have_forgotten() {
    let told = |app: &mut App| -> Vec<u8> {
        let all = app.take_effects().into_iter();
        all.filter_map(|effect| match effect {
            Effect::Underclock(level) => Some(level),
            _ => None,
        })
        .collect()
    };
    let clocks = |refused| Device {
        clocks: Clocks { there: true, refused, now: 3187, full: 3187 },
        ..device()
    };
    // A device without a way to do it shows nothing, and hears nothing.
    let mut app = home(Prefs { underclock: 2, ..Prefs::default() }, 20);
    app.set_device(device(), 1.0);
    assert!(told(&mut app).is_empty());
    // The choice from before counts as soon as the device can.
    app.set_device(clocks(0), 2.0);
    assert_eq!(told(&mut app), [2]);
    assert!(told(&mut app).is_empty());
    app.sleep(true, 3.0);
    app.sleep(false, 4.0);
    assert_eq!(told(&mut app), [2]);
    room(&mut app, POWER, 5.0);
    app.button(Button::Right, 6.0);
    assert_eq!((told(&mut app), app.prefs.underclock), (vec![3], 3));
    app.button(Button::Right, 6.1);
    assert!(told(&mut app).is_empty(), "there is nothing after the last one");
    app.button(Button::A, 6.2);
    assert_eq!((told(&mut app), app.prefs.underclock), (vec![0], 0));
    // Off is not told again.
    app.sleep(true, 7.0);
    app.sleep(false, 8.0);
    assert!(told(&mut app).is_empty());
    // What the device didn't take goes off, and is undone where it half worked.
    app.button(Button::Right, 9.0);
    assert_eq!(told(&mut app), [1]);
    app.set_device(clocks(1), 10.0);
    assert_eq!((told(&mut app), app.prefs.underclock), (vec![0], 0));
    assert!(app.toast().unwrap().contains("Underclock is off"));
}

#[test]
fn brightness_and_sleep_need_the_player_first_and_then_follow_the_buttons() {
    let mut app = home(Prefs::default(), 20);
    app.set_device(Device { may_change: false, ..device() }, 1.0);
    room(&mut app, POWER, 1.0);
    assert_eq!(app.panel(), Panel::Menu(Menu::Power));
    // The page asks for fresh numbers, but not all the time.
    for (now, asks) in [(1.1, true), (2.0, false), (7.0, true)] {
        app.tick(now);
        assert_eq!(app.take_effects().contains(&Effect::Device), asks, "at {now}");
    }
    // The battery is unknown here, so the brightness comes first.
    app.button(Button::A, 7.1);
    assert!(app.take_effects().contains(&Effect::Allow(Access::Change)));
    app.set_device(device(), 8.0);
    app.button(Button::Left, 9.0);
    let light = app.take_effects().into_iter().find_map(|effect| match effect {
        Effect::Light(level) => Some(level),
        _ => None,
    });
    // One step of 5% as the eye sees it.
    assert_eq!(light, Some(228));
    // An older report doesn't take it back.
    app.set_device(device(), 9.2);
    app.button(Button::Left, 9.3);
    assert!(app.take_effects().iter().any(|e| matches!(e, Effect::Light(level) if *level < 228)));
    (0..40).for_each(|_| app.button(Button::Left, 9.4));
    app.take_effects();
    app.button(Button::Left, 9.5);
    assert!(!app.take_effects().iter().any(|e| matches!(e, Effect::Light(_))), "never all dark");
    // The lower screen only gets its own when both aren't the same.
    app.button(Button::Down, 10.0);
    app.button(Button::A, 10.0);
    assert!(app.take_effects().contains(&Effect::SameLight(false)));
    app.button(Button::Down, 10.5);
    app.button(Button::Left, 10.5);
    assert_eq!(app.prefs.lower_light, 90);
    app.button(Button::Down, 11.0);
    app.button(Button::Right, 11.0);
    assert!(app.take_effects().contains(&Effect::Timeout(120)));
    (0..3).for_each(|_| app.button(Button::Down, 12.0));
    app.button(Button::A, 12.0);
    assert!(app.take_effects().contains(&Effect::Allow(Access::Ayn)));
    app.set_ayn(true, 13.0);
    app.button(Button::A, 13.0);
    assert!(app.take_effects().contains(&Effect::System(System::Sleep)));
}

#[test]
fn a_game_only_counts_what_it_took_from_the_battery_itself() {
    let status = |battery: u8, charging: bool| Status {
        battery: Some(battery),
        charging,
        ..Status::default()
    };
    let mut app = app(Prefs { ritual: Ritual::Off, ..Prefs::default() }, 20);
    app.set_status(status(80, false), Port::Bottom, 1.0);
    press(&mut app, Button::A, 2.0);
    launches(&mut app, 2.0);
    let id = inserted(&app).expect("a game runs").to_owned();
    app.set_status(status(74, false), Port::Bottom, 1800.0);
    app.home(1802.0);
    let drain = app.prefs.drain[&id];
    assert_eq!((drain.percent, drain.seconds / 60), (6, 30));
    // Plugged in for a while: that stretch says nothing.
    app.button(Button::A, 1900.0);
    launches(&mut app, 1901.0);
    app.set_status(status(76, true), Port::Bottom, 1902.0);
    app.set_status(status(70, false), Port::Bottom, 3900.0);
    app.home(4000.0);
    assert_eq!(app.prefs.drain[&id], drain);
}

#[test]
fn the_bands_follow_whatever_the_sound_comes_out_of() {
    let mut app = home(Prefs::default(), 20);
    app.prefs.tones[0].bands[4] = 9;
    app.set_levels(levels(9), 1.0);
    room(&mut app, QUICK, 1.0);
    (0..2).for_each(|_| app.button(Button::Down, 2.0));
    app.button(Button::A, 2.0);
    let before = app.revision();
    app.set_levels(Levels { output: "Headphones".into(), ..levels(9) }, 4.0);
    assert!(app.revision() > before);
    assert!(app.next_frame(Screen::Lower, 4.1).is_some_and(|next| next <= 4.1), "they glide over");
}

#[test]
fn steam_games_get_covers_from_the_store() {
    let store = r#"{"response": {"store_items": [
        {"appid": 620, "success": 1,
         "assets": {"asset_url_format": "steam/apps/620/${FILENAME}?t=1",
                    "library_capsule_2x": "ab/library_600x900_2x.jpg"},
         "release": {"steam_release_date": 1303171200},
         "basic_info": {"developers": [{"name": "Tidewater"}]}}]}}"#;
    let reply = |url: &str| {
        if url.contains("IStoreBrowseService") {
            (200, store.to_owned())
        } else if url.contains("ab/library_600x900_2x.jpg") {
            (200, String::new())
        } else if url.contains("grids/steam/70") {
            (200, r#"{"data": [{"url": "https://cdn2.steamgriddb.com/grid/k.png"}]}"#.to_owned())
        } else if url.ends_with("k.png") {
            (200, String::new())
        } else {
            (404, String::new())
        }
    };
    for key in [None, Some(Secret("mine".into()))] {
        let mut app = home(Prefs { guided: true, ..Prefs::default() }, 1);
        let games = [(620, "Amber Road"), (70, "Kiln")].map(|(number, title)| Game {
            id: format!("steam:{number}"),
            title: title.into(),
            system: "Steam".into(),
            uri: format!("gamenative://run?appid={number}&gamesource=STEAM"),
            ..Game::default()
        });
        app.set_games(games.into(), 5.0);
        app.grid_key.clone_from(&key);
        open_search(&mut app);
        press(&mut app, Button::A, 5.5);
        answer_all(&mut app, reply);
        let find = &app.finds["steam:620"];
        assert!(find.cover.is_some());
        assert_eq!(find.developer.as_deref(), Some("Tidewater"));
        assert_eq!(find.year.as_deref(), Some("2011"));
        let other = app.finds.get("steam:70").is_some_and(|find| find.cover.is_some());
        assert_eq!(other, key.is_some());
    }
}

#[test]
fn an_app_opens_below_the_game_and_the_button_brings_the_clock_back() {
    let mut app = playing(Prefs::default());
    app.set_apps(["discord", "guide"].iter().map(app_entry).collect(), 10.5);
    // The fourth of six keys.
    tap(&mut app, 601.0, 980.0, 11.0);
    assert_eq!(app.panel(), Panel::Menu(Menu::Beside));
    press(&mut app, Button::A, 12.0);
    let opened = app.take_effects().into_iter().find_map(|effect| match effect {
        Effect::OpenBeside(package) => Some(package),
        _ => None,
    });
    let opened = opened.expect("an app opens");
    assert_eq!(app.prefs.beside, [opened]);
    assert_eq!((app.view(), app.panel()), (View::Playing, Panel::Closed));
    app.beside_over(70.0);
    assert_eq!(app.view(), View::Playing);
}

fn widget_places(app: &mut App) -> Vec<Option<[f32; 4]>> {
    let effects = app.take_effects().into_iter();
    effects
        .filter_map(|e| if let Effect::Widgets(place) = e { Some(place) } else { None })
        .collect()
}

#[test]
fn widgets_stand_only_on_their_open_page() {
    let mut app = home(Prefs::default(), 20);
    app.take_effects();
    app.set_widgets(vec!["Clock".into(), "Weather".into()], 0.5);
    assert!(widget_places(&mut app).is_empty(), "nothing shows before the page opens");
    room(&mut app, WIDGETS, 1.0);
    assert_eq!(app.panel(), Panel::Widgets);
    let places = widget_places(&mut app);
    let [Some([left, top, wide, high])] = places[..] else { panic!("{places:?}") };
    assert!(left > 0.0 && top > 0.0 && left + wide < 1.0 && top + high < 1.0);
    assert!(widget_places(&mut app).is_empty(), "it is said once");

    // The list of offers takes the place, and leads back.
    press(&mut app, Button::Left, 2.0);
    press(&mut app, Button::A, 2.1);
    assert_eq!(app.panel(), Panel::Menu(Menu::WidgetAdd));
    let effects = app.take_effects();
    assert!(effects.contains(&Effect::WidgetOffers) && effects.contains(&Effect::Widgets(None)));
    press(&mut app, Button::B, 2.5);
    assert_eq!(app.panel(), Panel::Widgets);
    assert!(matches!(widget_places(&mut app)[..], [Some(_)]));

    press(&mut app, Button::Left, 3.0);
    press(&mut app, Button::A, 3.1);
    let offer = |n: usize| cartigan_ui::widgets::Offer {
        key: format!("key-{n}"),
        label: format!("Widget {n}"),
        app: "App".into(),
        package: "app".into(),
    };
    app.set_widget_offers((0..3).map(offer).collect(), 3.2);
    press(&mut app, Button::Down, 3.3);
    press(&mut app, Button::A, 3.4);
    assert!(app.take_effects().contains(&Effect::AddWidget("key-1".into())));
    assert_eq!(app.panel(), Panel::Widgets);

    // Removing one says which.
    press(&mut app, Button::Left, 4.0);
    press(&mut app, Button::Left, 4.1);
    press(&mut app, Button::A, 4.2);
    assert_eq!(app.panel(), Panel::Menu(Menu::WidgetEdit));
    press(&mut app, Button::Down, 4.3);
    press(&mut app, Button::A, 4.4);
    assert!(app.take_effects().contains(&Effect::RemoveWidget(1)));

    // A new window starts without them.
    app.rebuilt(4.6);
    assert!(matches!(widget_places(&mut app)[..], [Some(_)]));
    press(&mut app, Button::B, 5.0);
    assert_eq!(widget_places(&mut app), [None]);
}

#[test]
fn what_the_old_steam_library_knew_goes_to_a_file_of_the_same_game() {
    let old = r#"{"favorites":["steam:620"],"playSeconds":{"steam:620":60},"steamLibrary":true,
        "session":{"id":"steam:70"}}"#;
    let prefs = Prefs::parse(old).expect("the choices of 0.37");
    let mut app = home(prefs, 3);
    assert_eq!(app.games().len(), 3);
    assert!(inserted(&app).is_none(), "a game that is gone doesn't stay in the console");
    let file = Game {
        id: "file".into(),
        title: "Amber Road".into(),
        system: "Steam".into(),
        uri: "gamenative://run?appid=620&gamesource=STEAM".into(),
        ..Game::default()
    };
    app.set_games(vec![game(1), file], 30.0);
    assert!(app.prefs.favorites.contains("file"));
    assert_eq!(app.prefs.play_seconds.get("file"), Some(&60));
}

#[test]
fn a_paused_game_has_a_button_for_every_way_out() {
    let after = |button| {
        let mut app = playing(Prefs::default());
        app.home(100.0);
        app.take_effects();
        app.button(button, 101.0);
        app
    };
    assert!(matches!(after(Button::B).view(), View::Tab(_)));
    let mut out = after(Button::Y);
    assert!(out.take_effects().iter().any(|e| matches!(e, Effect::Sound(Sound::Eject, _))));
}

/// Windows of devices with one screen: phones held both ways, handhelds and a foldable.
const WINDOWS: [(f32, f32); 9] = [
    (2400.0, 1080.0),
    (1080.0, 2400.0),
    (1920.0, 1080.0),
    (640.0, 480.0),
    (720.0, 720.0),
    (1812.0, 2176.0),
    (1240.0, 1080.0),
    (1280.0, 960.0),
    (960.0, 640.0),
];

/// Cartigan with the folder of all games open, on a device with one screen.
fn alone(window: (f32, f32), prefs: Prefs) -> App {
    let mut app = app(prefs, 60);
    app.library = LibraryState::Ready;
    app.stand_alone(Some(window));
    app
}

fn tap_alone(app: &mut App, (x, y): (f32, f32), now: f64) {
    app.touch_alone(Touch::Down, x, y, now);
    app.touch_alone(Touch::Up, x, y, now + 0.05);
}

#[test]
fn on_one_screen_a_game_starts_with_a_finger_and_comes_back() {
    for window in WINDOWS {
        let (w, h) = window;
        let mut app = alone(window, Prefs::default());
        let mut now = run(&mut app, 1.0, 1.0);
        let lower = app.halves(now).expect("halves")[1];
        // The large button in the corner. In a wide window it opens the folder first.
        let wide = w >= 0.95 * h;
        let high = if wide { 0.07 * h } else { 0.08 * w };
        let start = (0.88 * w, h - high);
        if matches!(app.view(), View::Tab(Tab::Home)) {
            tap_alone(&mut app, start, now);
            now = run(&mut app, now + 0.1, 0.5);
        }
        tap_alone(&mut app, start, now);
        assert!(matches!(app.view(), View::Ritual { .. }), "{window:?}");
        assert_eq!(launches(&mut app, now + 0.1).len(), 0);
        now = run(&mut app, now + 0.1, 0.8);
        let [upper, front] = app.halves(now).expect("halves");
        assert_eq!((upper.w, upper.h), window);
        assert!(front.x >= w, "nothing is in front of the slot: {front:?}");
        now = run(&mut app, now, 3.0);
        assert_eq!(launches(&mut app, now).len(), 1, "{window:?}");
        run(&mut app, now, 1.0);
        app.behind();
        app.home(60.0);
        assert_eq!(app.view(), View::Paused);
        now = run(&mut app, 60.0, 1.0);
        let card = app.halves(now).expect("halves")[1];
        assert!(card.x + card.w <= w && card.y + card.h <= h, "{window:?}: {card:?}");
        press(&mut app, Button::B, now);
        now = run(&mut app, now, 1.0);
        assert_eq!(app.halves(now).expect("halves")[1], lower, "{window:?}");
    }
}

#[test]
fn a_finger_stays_with_the_half_where_it_went_down() {
    let mut app = alone((1920.0, 1080.0), Prefs::default());
    run(&mut app, 1.0, 0.5);
    let game = app.game_name().to_owned();
    // From the large game down to the row.
    app.touch_alone(Touch::Down, 1400.0, 300.0, 2.0);
    app.touch_alone(Touch::Move, 900.0, 740.0, 2.1);
    app.touch_alone(Touch::Up, 900.0, 740.0, 2.2);
    assert!(matches!(app.view(), View::Tab(Tab::Collection)));
    assert_eq!(app.game_name(), game);
    // The same place chooses a game when the finger goes down there.
    tap_alone(&mut app, (900.0, 740.0), 3.0);
    assert_ne!(app.game_name(), game);
}

#[test]
fn a_game_is_not_put_away_when_cartigan_is_not_the_home_app() {
    for (home, view) in [(false, View::Paused), (true, View::Tab(Tab::Collection))] {
        let mut app = playing(Prefs::default());
        app.stand_alone(Some((1080.0, 2400.0)));
        app.set_device(Device { home, ..device() }, 50.0);
        app.behind();
        app.returned(60.0);
        assert_eq!(app.view(), view);
        assert_eq!(inserted(&app).is_some(), !home);
    }
}

#[test]
fn nothing_on_one_screen_needs_a_second_one() {
    let mut app = alone((1080.0, 2400.0), Prefs { guided: false, ..Prefs::default() });
    app.home(1.0);
    app.welcome(1.0);
    assert_eq!(app.panel(), Panel::Guide);
    let mut pages = 1;
    while app.panel() == Panel::Guide {
        press(&mut app, Button::A, 1.0 + f64::from(pages));
        pages += 1;
        assert!(pages < 20);
    }
    let effects = app.take_effects();
    assert!(!effects.contains(&Effect::Allow(Access::Ayn)), "the tour leaves out the AYN button");
    // With two screens the same page asks for a permission, so it is one longer.
    assert_eq!(pages, 6);
}

#[test]
fn only_a_handheld_from_ayn_hears_of_its_button() {
    for no_ayn in [false, true] {
        let mut app = app(Prefs { guided: false, ..Prefs::default() }, 3);
        app.set_device(Device { no_ayn, ..device() }, 0.5);
        app.home(1.0);
        app.welcome(1.0);
        // Where the page is there, A asks Android instead of going on.
        let mut asked = false;
        for page in 1..20 {
            press(&mut app, Button::A, 1.0 + f64::from(page));
            asked |= app.take_effects().contains(&Effect::Allow(Access::Ayn));
        }
        assert_eq!(asked, !no_ayn);
    }
}

#[test]
fn widgets_stay_within_the_lower_half() {
    for window in WINDOWS {
        let mut app = alone(window, Prefs::default());
        app.home(0.5);
        app.set_widgets(vec!["Clock".into()], 0.5);
        run(&mut app, 0.5, 0.5);
        app.take_effects();
        room(&mut app, WIDGETS, 1.0);
        assert!(widget_places(&mut app).is_empty(), "they wait until the card has arrived");
        run(&mut app, 1.0, 0.5);
        let places = widget_places(&mut app);
        let [Some([left, top, wide, high])] = places[..] else { panic!("{places:?}") };
        let half = app.halves(1.5).expect("halves")[1];
        assert!(left * window.0 >= half.x && top * window.1 >= half.y, "{window:?}");
        assert!((left + wide) * window.0 <= half.x + half.w + 0.5, "{window:?}");
        assert!((top + high) * window.1 <= half.y + half.h + 0.5, "{window:?}");
    }
}

#[test]
fn a_second_screen_can_come_and_go_at_any_time() {
    let mut random = {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        move |below: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 20) as usize % below
        }
    };
    use Button::*;
    const BUTTONS: [Button; 16] =
        [Up, Down, Left, Right, A, B, X, Y, L1, R1, L2, R2, Start, Select, R3, L3];
    let mut painters = [Painter::new(Fonts::new(None)), Painter::new(Fonts::new(None))];
    for round in 0..30 {
        let swap_screens = round % 2 == 1;
        let mut app = alone(WINDOWS[round % 6], Prefs { swap_screens, ..Prefs::default() });
        let (mut now, mut last) = (1.0, 0);
        for _ in 0..200 {
            now += [0.0, 0.004, 0.1, 0.9, 70.0][random(5)];
            let (x, y) = (random(2400) as f32, random(2400) as f32);
            match random(24) {
                0..=11 => app.button(BUTTONS[random(16)], now),
                12..=18 => {
                    let touch = [Touch::Down, Touch::Move, Touch::Up, Touch::Cancel][random(4)];
                    app.touch_alone(touch, x, y, now);
                }
                19 => app.stand_alone(Some(WINDOWS[random(WINDOWS.len())])),
                20 => app.stand_alone(None),
                21 => app.home(now),
                22 => app.returned(now),
                _ => app.checked(last, None, now),
            }
            for effect in app.take_effects() {
                if let Effect::Check { launch, .. } = effect {
                    last = launch;
                }
            }
            app.tick(now);
            app.draw(Screen::Upper, &mut painters[0], now);
            app.draw(Screen::Lower, &mut painters[1], now);
            if let Some(halves) = app.halves(now) {
                assert!(halves.iter().all(|half| half.w >= 1.0 && half.h >= 1.0), "{halves:?}");
            }
        }
    }
}

#[test]
fn a_tap_counts_while_a_card_slides_in() {
    let mut app = alone((1920.0, 1080.0), Prefs::default());
    let now = run(&mut app, 1.0, 0.5);
    press(&mut app, Button::Start, now);
    app.tick(now + 0.02);
    let card = app.halves(now + 0.12).expect("halves")[1];
    // The row with the theme at night.
    let spot = (card.x + 0.3 * card.w, card.y + 0.66 * card.h);
    app.touch_alone(Touch::Down, spot.0, spot.1, now + 0.12);
    app.touch_alone(Touch::Move, spot.0, spot.1, now + 0.2);
    let later = app.halves(now + 0.2).expect("halves")[1];
    assert!(later.x < card.x - 20.0, "{card:?} {later:?}");
    app.touch_alone(Touch::Up, spot.0, spot.1, now + 0.22);
    assert_eq!(app.prefs.nightfall, Some(ThemeName::Dark));
}

#[test]
fn the_card_comes_back_when_a_game_leaves_cartigan_on_screen() {
    let mut app = alone((1920.0, 1080.0), Prefs::default());
    let now = run(&mut app, 1.0, 0.5);
    press(&mut app, Button::A, now);
    let now = run(&mut app, now, 0.5);
    press(&mut app, Button::A, now);
    let now = run(&mut app, now, 4.0);
    assert_eq!(launches(&mut app, now).len(), 1);
    let now = run(&mut app, now, 0.5);
    assert_eq!(app.view(), View::Playing);
    assert!(app.halves(now).expect("halves")[1].x >= 1920.0);
    let now = run(&mut app, now, 5.0);
    let card = app.halves(now).expect("halves")[1];
    assert!(card.x + card.w <= 1920.0, "{card:?}");
}

#[test]
fn a_finger_jumps_back_into_the_game_that_waits() {
    let mut app = playing(Prefs::default());
    app.stand_alone(Some((1920.0, 1080.0)));
    app.behind();
    app.home(60.0);
    press(&mut app, Button::B, 60.5);
    let now = run(&mut app, 60.5, 1.0);
    assert!(matches!(app.view(), View::Tab(_)));
    app.take_effects();
    tap_alone(&mut app, (900.0, 1005.0), now);
    assert_eq!(app.view(), View::Playing);
    assert!(launches(&mut app, now + 0.1).iter().any(|(_, resume)| *resume));
}

#[test]
fn a_list_ends_with_its_last_row_after_the_phone_turns() {
    // What is on the page after turning has to be the same as after scrolling to the end there.
    let end = |app: &mut App, now: f64| {
        app.touch_alone(Touch::Down, 1700.0, 900.0, now);
        app.touch_alone(Touch::Move, 1700.0, -90000.0, now + 0.1);
        app.touch_alone(Touch::Cancel, 1700.0, -90000.0, now + 0.2);
    };
    let picture = |app: &mut App| {
        let mut painter = Painter::new(Fonts::new(None));
        app.draw(Screen::Lower, &mut painter, 20.0);
        painter.quads.len()
    };
    let mut app = alone((2400.0, 1080.0), Prefs::default());
    app.set_apps((0..80).map(|i| app_entry(&&*format!("App {i:02}"))).collect(), 0.5);
    press(&mut app, Button::Select, 1.0);
    let now = run(&mut app, 1.0, 0.5);
    end(&mut app, now);
    app.stand_alone(Some((1080.0, 2400.0)));
    run(&mut app, 10.0, 1.0);
    let turned = picture(&mut app);
    app.touch_alone(Touch::Down, 500.0, 2000.0, 12.0);
    app.touch_alone(Touch::Move, 500.0, 1900.0, 12.1);
    app.touch_alone(Touch::Cancel, 500.0, 1900.0, 12.2);
    run(&mut app, 12.2, 1.0);
    assert_eq!(turned, picture(&mut app));
}

/// Opens the manual of the chosen game from its page.
fn open_manual(app: &mut App, now: f64) {
    press(app, Button::Y, now);
    assert_eq!(app.view(), View::Inspect);
    // The ninth of the keys, in two columns.
    (0..4).for_each(|_| press(app, Button::Down, now));
    press(app, Button::A, now);
    assert!(app.take_effects().iter().any(|e| matches!(e, Effect::OpenManual(_))));
    app.manual_opened(9, now);
}

#[test]
fn a_manual_is_on_the_card_where_nothing_covers_it() {
    let open = Panel::Manual { page: 0, count: 9 };
    for window in WINDOWS {
        let mut app = alone(window, Prefs::default());
        open_manual(&mut app, 2.0);
        assert_eq!((app.view(), app.panel()), (View::Inspect, open));
        press(&mut app, Button::B, 20.0);
        assert_eq!((app.view(), app.panel()), (View::Inspect, Panel::Closed));
    }
    // The other screen went away while the player was reading.
    let mut app = app(Prefs::default(), 60);
    open_manual(&mut app, 2.0);
    assert_eq!(app.view(), View::Manual { page: 0, count: 9 });
    app.stand_alone(Some(WINDOWS[0]));
    assert_eq!((app.view(), app.panel()), (View::Inspect, open));
}

#[test]
fn a_video_on_one_screen_never_covers_what_is_in_front_of_the_scene() {
    let watch = |app: &mut App, from: f64, seconds: f64| {
        let mut painter = Painter::new(Fonts::new(None));
        for step in 0..(seconds * 10.0) as usize {
            let now = from + 0.1 * step as f64;
            app.tick(now);
            for screen in [Screen::Upper, Screen::Lower] {
                app.draw(screen, &mut painter, now);
            }
            while let Some(request) = app.art.next_request() {
                let pixels = [90, 120, 150, 255].repeat(32 * 18);
                app.art.put(&request, cartigan_ui::art::Image::new(32, 18, pixels));
            }
        }
    };
    for window in WINDOWS {
        let mut app = filmed(Prefs::default());
        app.stand_alone(Some(window));
        let inside = |app: &App, film: &cartigan_ui::about::Film, now: f64| {
            let ([x, y, w, h], half) = (film.place, app.halves(now).expect("halves")[1]);
            let (right, below) = ((x + w) * window.0, (y + h) * window.1);
            assert!(x >= 0.0 && y >= 0.0 && right <= window.0, "{window:?} {film:?}");
            assert!(right <= half.x || below <= half.y, "{window:?} {film:?} {half:?}");
        };
        watch(&mut app, 1.1, 5.0);
        let told = films(&mut app);
        if window.0 > 0.95 * window.1 {
            assert!(told.is_empty(), "the row has no room for it: {window:?} {told:?}");
        }
        told.iter().flatten().for_each(|film| inside(&app, film, 6.1));
        press(&mut app, Button::Y, 7.0);
        (0..4).for_each(|_| press(&mut app, Button::Down, 7.1));
        press(&mut app, Button::Right, 7.1);
        press(&mut app, Button::A, 7.2);
        assert_eq!(app.panel(), Panel::About);
        watch(&mut app, 7.3, 2.0);
        let told = films(&mut app);
        let Some(Some(film)) = told.last() else { panic!("{window:?} {told:?}") };
        inside(&app, film, 9.3);
    }
}

#[test]
fn discord_sees_a_game_only_while_it_runs_and_only_if_the_player_wants() {
    let shown = |app: &mut App| -> Vec<Option<(String, f64)>> {
        let all = app.take_effects().into_iter();
        all.filter_map(|effect| match effect {
            Effect::Presence(shown) => Some(shown.map(|shown| (shown.game, shown.played))),
            _ => None,
        })
        .collect()
    };
    for (wants, reach) in [(false, Reach::Ready), (true, Reach::NoApp), (true, Reach::Never)] {
        let mut app = playing(Prefs { discord: wants, ..Prefs::default() });
        app.set_device(Device { discord: reach, ..device() }, 11.0);
        app.tick(12.0);
        assert!(shown(&mut app).iter().all(Option::is_none), "{wants} {reach:?}");
    }

    let mut app = playing(Prefs { discord: true, ..Prefs::default() });
    app.tick(40.0);
    app.set_device(Device { discord: Reach::Ready, ..device() }, 40.0);
    let game = app.game_name().to_owned();
    let told = shown(&mut app);
    assert!(matches!(&told[..], [Some((name, played))] if *name == game && *played > 20.0));
    app.tick(50.0);
    assert_eq!(shown(&mut app), [], "nothing new to tell");

    // Sleep, a pause and the end take it away. It comes back with the time that was played.
    app.sleep(true, 60.0);
    assert_eq!(shown(&mut app), [None]);
    app.sleep(false, 1000.0);
    app.tick(1001.0);
    assert!(matches!(&shown(&mut app)[..], [Some((_, played))] if *played < 60.0));
    app.home(1010.0);
    assert_eq!(shown(&mut app), [None]);
    // A new window tells it again, in case something was left over.
    app.rebuilt(1020.0);
    assert_eq!(shown(&mut app), [None]);
}

#[test]
fn a_game_brings_its_own_performance_mode_and_the_thor_goes_back_afterwards() {
    let knobs = |app: &mut App| -> Vec<(Knob, u32)> {
        let all = app.take_effects().into_iter();
        all.filter_map(|effect| match effect {
            Effect::Knob(knob, value) => Some((knob, value)),
            _ => None,
        })
        .collect()
    };
    let thor = |speed, fan| Device {
        thor: Thor { state: 2, speed, fan: Some(fan), ..Thor::default() },
        ..device()
    };
    let id = {
        let app = playing(Prefs::default());
        inserted(&app).unwrap().to_owned()
    };
    let wants = |speed| Prefs { game_speeds: [(id.clone(), speed)].into(), ..Prefs::default() };

    // High performance doesn't run with a quiet fan, so both change and both go back.
    let mut app = playing(wants(2));
    assert_eq!(knobs(&mut app), [], "nothing is known about the Thor yet");
    app.set_device(thor(0, 1), 11.0);
    assert_eq!(knobs(&mut app), [(Knob::Speed, 2)]);
    app.tick(20.0);
    app.set_device(thor(2, 4), 20.0);
    assert_eq!(knobs(&mut app), []);
    app.home(30.0);
    assert_eq!(knobs(&mut app), [(Knob::Speed, 0), (Knob::Fan, 1)]);
    assert_eq!(app.prefs.usual_speed, None);
    // Once more with the next resume.
    press(&mut app, Button::A, 40.0);
    assert_eq!(knobs(&mut app), [(Knob::Speed, 2)]);

    // Android closed Cartigan during the game. The next start puts it right.
    let kept = app.prefs.clone();
    let mut app = home(kept, 20);
    assert_eq!(knobs(&mut app), []);
    app.set_device(thor(2, 4), 1.0);
    assert_eq!(knobs(&mut app), [(Knob::Speed, 0), (Knob::Fan, 1)]);

    // What the player chooses during the game stays, during it and after it.
    let mut app = playing(wants(2));
    app.set_device(thor(0, 4), 11.0);
    assert_eq!(knobs(&mut app), [(Knob::Speed, 2)]);
    app.set_device(thor(1, 4), 20.0);
    app.tick(21.0);
    assert_eq!(knobs(&mut app), []);
    app.home(30.0);
    assert_eq!(knobs(&mut app), []);
    assert_eq!(app.prefs.usual_speed, None);

    // That choice isn't about the fan, which had to change for the game.
    let mut app = playing(wants(2));
    app.set_device(thor(0, 1), 11.0);
    knobs(&mut app);
    app.set_device(thor(0, 4), 20.0);
    app.home(30.0);
    assert_eq!(knobs(&mut app), [(Knob::Fan, 1)]);

    // If the Thor refuses to go back, that isn't forgotten, and isn't tried all the time either.
    let mut app = playing(wants(2));
    app.set_device(thor(0, 4), 11.0);
    assert_eq!(knobs(&mut app), [(Knob::Speed, 2)]);
    app.home(30.0);
    assert_eq!(knobs(&mut app), [(Knob::Speed, 0)]);
    app.refused(30.5);
    app.set_device(thor(2, 4), 31.0);
    app.tick(40.0);
    assert_eq!(knobs(&mut app), []);
    app.set_device(Device { thor: Thor { state: 1, ..Thor::default() }, ..device() }, 41.0);
    app.set_device(thor(2, 4), 50.0);
    assert_eq!(knobs(&mut app), [(Knob::Speed, 0)]);

    // A game that wants what the Thor does anyway changes nothing, and neither does one without a
    // choice or with a number that nobody knows.
    for prefs in [wants(1), wants(7), Prefs::default()] {
        let mut app = playing(prefs);
        app.set_device(thor(1, 4), 11.0);
        app.home(30.0);
        assert_eq!(knobs(&mut app), []);
    }
}

#[test]
fn the_page_of_a_game_offers_its_performance_mode_only_on_a_thor() {
    let choose = |state, presses: usize| {
        let mut app = app(Prefs::default(), 20);
        app.set_device(Device { thor: Thor { state, ..Thor::default() }, ..device() }, 5.0);
        press(&mut app, Button::Y, 10.0);
        // The eleventh of the keys, in two columns.
        (0..5).for_each(|_| press(&mut app, Button::Down, 11.0));
        app.take_effects();
        (0..presses).for_each(|_| press(&mut app, Button::A, 12.0));
        let asked = app.take_effects().contains(&Effect::Allow(Access::Below));
        (app.prefs.game_speeds.values().next().copied(), asked)
    };
    for (presses, speed) in [(1, Some(0)), (2, Some(1)), (3, Some(2)), (4, None)] {
        assert_eq!(choose(2, presses), (speed, false));
    }
    assert_eq!(choose(1, 1), (None, true), "the helper comes first");
    assert_eq!(choose(0, 1), (None, false));
}

#[test]
fn on_one_screen_a_folder_and_its_games_trade_places_in_front_of_the_scene() {
    for window in WINDOWS {
        let prefs = Prefs { face: Face::Tiles, ..Prefs::default() };
        let mut app = alone(window, prefs);
        let mut painters = [Painter::new(Fonts::new(None)), Painter::new(Fonts::new(None))];
        // Whether each half is on its way from one page to another.
        let mut passes = |app: &mut App, now: f64| {
            app.tick(now);
            let halves = [Screen::Upper, Screen::Lower];
            for (screen, painter) in halves.into_iter().zip(&mut painters) {
                app.draw(screen, painter, now);
            }
            let lower = &painters[1];
            assert!(!lower.has_wallpaper(), "it would cover the scene");
            [painters[0].passage.is_some(), lower.passage.is_some()]
        };
        assert_eq!(passes(&mut app, 1.0), [false, false]);
        // Out of the open folder, in again, and on to the next one.
        for (at, button) in [(2.0, Button::B), (3.0, Button::A), (4.0, Button::R1)] {
            press(&mut app, button, at);
            assert_eq!(passes(&mut app, at), [false, true], "{window:?}, {button:?}");
            assert_eq!(passes(&mut app, at + 0.1), [false, true], "{window:?}, {button:?}");
            assert_eq!(app.next_alone(at + 0.1), Some(at + 0.1), "it goes on");
            assert_eq!(passes(&mut app, at + 0.6), [false, false], "{window:?}, {button:?}");
        }
        // A card comes in by itself, even when a folder is still on its way.
        press(&mut app, Button::B, 5.0);
        assert_eq!(passes(&mut app, 5.0), [false, true], "{window:?}");
        press(&mut app, Button::X, 5.1);
        assert_eq!(passes(&mut app, 5.1), [false, false], "{window:?}");
        assert_eq!(passes(&mut app, 5.15), [false, false], "{window:?}");
    }
}

#[test]
fn a_round_button_bounces_before_its_page_opens_and_sounds_like_itself() {
    let mut app = app(Prefs::default(), 20);
    let sounds = |app: &mut App| -> Vec<Sound> {
        let effects = app.take_effects().into_iter();
        effects
            .filter_map(|e| if let Effect::Sound(sound, _) = e { Some(sound) } else { None })
            .collect()
    };
    // The music button, with a finger.
    let (x, y) = (235.0, 987.0);
    app.touch(Screen::Lower, Touch::Down, x, y, 1.0);
    app.touch(Screen::Lower, Touch::Up, x, y, 1.05);
    app.tick(1.1);
    assert_eq!(app.panel(), Panel::Closed);
    assert_eq!(sounds(&mut app), [Sound::Bubble]);
    app.tick(1.2);
    assert_eq!(app.panel(), Panel::Music);
    assert_eq!(sounds(&mut app), []);
    // Whoever is faster than the bounce loses nothing.
    app.button(Button::B, 2.0);
    app.touch(Screen::Lower, Touch::Down, x, y, 3.0);
    app.touch(Screen::Lower, Touch::Up, x, y, 3.05);
    app.button(Button::B, 3.06);
    assert_eq!(app.panel(), Panel::Closed);
    app.tick(3.5);
    assert_eq!(app.panel(), Panel::Closed);
    // Home means home.
    app.touch(Screen::Lower, Touch::Down, x, y, 4.0);
    app.touch(Screen::Lower, Touch::Up, x, y, 4.05);
    app.home(4.06);
    app.tick(4.5);
    assert_eq!(app.panel(), Panel::Closed);
}

#[test]
fn a_button_can_land_between_frames_without_running_twice() {
    for reduced_motion in [false, true] {
        let mut app = app(Prefs { reduced_motion, ..Prefs::default() }, 20);
        assert_eq!(app.button_deadline(), None);
        app.touch(Screen::Lower, Touch::Down, 235., 987., 1.);
        app.touch(Screen::Lower, Touch::Up, 235., 987., 1.05);
        if !reduced_motion {
            let due = app.button_deadline().unwrap();
            app.settle_button(due - 0.001);
            assert_eq!(app.panel(), Panel::Closed);
            app.settle_button(due);
        }
        assert_eq!(app.panel(), Panel::Music);
        assert_eq!(app.button_deadline(), None);
        let revision = app.revision();
        app.settle_button(1.5);
        assert_eq!(app.revision(), revision);
        app.tick(2.6);
        assert_eq!(app.panel(), Panel::Music);
    }
}

#[test]
fn a_bounce_never_lands_on_another_page() {
    let mut app = app(Prefs::default(), 20);
    let (x, y) = (235.0, 987.0);
    let tap = |app: &mut App, now: f64| {
        app.touch(Screen::Lower, Touch::Down, x, y, now);
        app.touch(Screen::Lower, Touch::Up, x, y, now + 0.05);
    };
    // It opens before the strip, which changes nothing below it.
    tap(&mut app, 1.0);
    app.ayn(1.06);
    assert_eq!(app.panel(), Panel::Music);
    app.home(2.0);
    // The screen was off for a while.
    tap(&mut app, 3.0);
    app.tick(5.0);
    assert_eq!(app.panel(), Panel::Closed);
    // Two presses in a row both count.
    tap(&mut app, 6.0);
    let gear = 643.0;
    app.touch(Screen::Lower, Touch::Down, gear, y, 6.08);
    assert_eq!(app.panel(), Panel::Music);
}

#[test]
fn the_character_notices_what_happens_and_then_the_screen_is_still_again() {
    let quiet = Prefs { waves: false, music_on: false, ..Prefs::default() };
    let status = |charging: bool| Status {
        clock: "3:13 PM".into(),
        battery: Some(50),
        charging,
        minute: 913,
        ..Status::default()
    };
    // With motion the charger gets a reaction. Without it nothing asks for a frame.
    for (motion, reduced, reacts) in
        [(Motion::Turn, false, true), (Motion::Still, false, false), (Motion::Turn, true, false)]
    {
        let mut app = app(Prefs { motion, reduced_motion: reduced, ..quiet.clone() }, 20);
        app.status = status(false);
        let mut now = run(&mut app, 0.0, 10.0);
        let mut p = Painter::new(Fonts::new(None));
        let mut bones = |app: &mut App, now: f64| {
            p.begin(1920.0, 1080.0);
            app.draw(Screen::Upper, &mut p, now);
            p.figures[0].bones
        };
        let calm = bones(&mut app, now);
        app.status = status(true);
        app.tick(now);
        app.tick(now + 0.35);
        let moved = bones(&mut app, now + 0.35);
        assert_eq!(calm != moved, reacts, "{motion:?}, reduced {reduced}");
        if !reacts {
            assert_eq!(app.next_frame(Screen::Upper, now + 0.4), None);
        }
        // It was charging before, so that is no news.
        now += 20.0;
        app.status = status(true);
        app.tick(now);
        if !reacts {
            assert_eq!(app.next_frame(Screen::Upper, now), None);
        }
    }
}

/// The bones of the character that fills the upper screen, or of the profile picture on its page.
fn bones(app: &mut App, screen: Screen, now: f64) -> [cartigan_ui::geometry::Mat4; avatar::BONES] {
    let size = if screen == Screen::Upper { (1920.0, 1080.0) } else { (1240.0, 1080.0) };
    let mut p = Painter::new(Fonts::new(None));
    p.begin(size.0, size.1);
    app.tick(now);
    app.draw(screen, &mut p, now);
    if screen == Screen::Lower {
        return p.figures[0].bones;
    }
    // The profile picture in the corner is the small one.
    let large = p.figures.iter().max_by(|a, b| a.area.h.total_cmp(&b.area.h));
    large.expect("a character").bones
}

#[test]
fn the_character_answers_a_finger_and_the_buttons() {
    for (motion, reduced) in [(Motion::Turn, false), (Motion::Still, false), (Motion::Turn, true)] {
        let prefs = Prefs { motion, reduced_motion: reduced, waves: false, ..Prefs::default() };
        // The same app twice. Only one of them is touched, so every difference comes from that.
        let open = || {
            let mut app = home(prefs.clone(), 20);
            room(&mut app, AVATAR, 1.0);
            bones(&mut app, Screen::Upper, 3.0);
            bones(&mut app, Screen::Lower, 3.0);
            app
        };
        for screen in [Screen::Upper, Screen::Lower] {
            let (x, head, chest) =
                if screen == Screen::Upper { (960.0, 330.0, 700.0) } else { (332.0, 270.0, 385.0) };
            // A poke on the head, and one on the chest.
            for y in [head, chest] {
                let (mut calm, mut own) = (open(), open());
                own.take_effects();
                own.touch(screen, Touch::Down, x, y, 3.0);
                own.touch(screen, Touch::Up, x, y, 3.05);
                assert!(own.take_effects().iter().any(|e| matches!(e, Effect::Haptic(_))));
                assert_ne!(bones(&mut calm, screen, 3.3), bones(&mut own, screen, 3.3), "{y}");
                assert!(own.next_frame(screen, 3.3).is_some());
                assert_eq!(own.panel(), Panel::Passport, "a poke opens and closes nothing");
            }
        }
        // Y goes through the gestures.
        let (mut calm, mut own) = (open(), open());
        press(&mut own, Button::Y, 3.0);
        assert_ne!(bones(&mut calm, Screen::Upper, 3.4), bones(&mut own, Screen::Upper, 3.4));
    }
}

#[test]
fn a_turned_character_faces_the_player_again() {
    let mut app = home(Prefs { waves: false, motion: Motion::Still, ..Prefs::default() }, 20);
    room(&mut app, AVATAR, 1.0);
    let front = bones(&mut app, Screen::Upper, 3.0);
    app.touch(Screen::Upper, Touch::Down, 960.0, 560.0, 3.0);
    for step in 1..=10 {
        let to = 960.0 + 25.0 * step as f32;
        app.touch(Screen::Upper, Touch::Move, to, 560.0, 3.0 + 0.016 * f64::from(step));
    }
    assert_ne!(bones(&mut app, Screen::Upper, 3.17), front);
    app.touch(Screen::Upper, Touch::Up, 1210.0, 560.0, 3.17);
    let rest = bones(&mut app, Screen::Upper, 20.0);
    let away = front.iter().zip(&rest).flat_map(|(a, b)| a.0.iter().zip(b.0));
    assert!(away.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max) < 0.01);

    // The stick sends it around until it is dizzy, and that ends too.
    for frame in 0..180 {
        app.stick(1.0, 0.0, 21.0 + f64::from(frame) / 60.0);
        app.tick(21.0 + f64::from(frame) / 60.0);
    }
    assert_ne!(bones(&mut app, Screen::Upper, 24.0), rest);
    let sways = (0..100).any(|step| {
        let body = bones(&mut app, Screen::Upper, 24.0 + 0.1 * f64::from(step))[0];
        body.0[4].abs() > 0.01
    });
    assert!(sways, "it staggers");
    bones(&mut app, Screen::Upper, 60.0);
    let rest = bones(&mut app, Screen::Upper, 90.0);
    let away = front.iter().zip(&rest).flat_map(|(a, b)| a.0.iter().zip(b.0));
    assert!(away.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max) < 0.01);
}

fn feels(app: &mut App) -> Vec<Feel> {
    let effects = app.take_effects().into_iter();
    effects.filter_map(|e| if let Effect::Haptic(feel) = e { Some(feel) } else { None }).collect()
}

#[test]
fn a_press_is_felt_once_like_its_sound_even_without_sound() {
    for volume in [0, 2] {
        let mut app = app(Prefs { volume, ..Prefs::default() }, 20);
        feels(&mut app);
        app.button(Button::Right, 1.0);
        let own = Feel::new(Sound::Move, false).scaled(Rumble::Medium);
        assert_eq!(feels(&mut app), [own], "{volume}");
    }
    let mut app = app(Prefs { haptics: false, ..Prefs::default() }, 20);
    app.button(Button::Right, 1.0);
    assert_eq!(feels(&mut app), []);
}

#[test]
fn a_held_direction_ticks_lightly_and_meets_the_end_once() {
    let mut app = home(Prefs::default(), 20);
    // Into a folder, where the end of the list is an end.
    press(&mut app, Button::A, 1.0);
    app.tick(3.0);
    feels(&mut app);
    let mut felt = Vec::new();
    let mut now = 4.0;
    for step in 0..60 {
        now += if step == 1 { 0.32 } else { 0.085 };
        app.button(Button::Right, now);
        felt.push(feels(&mut app));
    }
    let edge = Feel::new(Sound::Edge, false).scaled(Rumble::Medium);
    assert!(felt.iter().filter(|now| now.contains(&edge)).count() == 1, "{felt:?}");
    let step = Feel::new(Sound::Move, false).scaled(Rumble::Medium);
    assert_eq!(felt[..2], [[step.clone()], [step.clone()]], "one by one");
    assert!((felt[2][0].peak() - 0.6 * step.peak()).abs() < 0.001, "held");
    assert!(felt[40..].iter().all(Vec::is_empty), "{felt:?}");
}

#[test]
fn holding_a_to_eject_is_felt_until_it_ends() {
    let hold = Feel::hold(0.65).scaled(Rumble::Medium);
    let mut app = playing(Prefs::default());
    app.home(20.0);
    feels(&mut app);
    // Let go early: it stops.
    app.button(Button::A, 21.0);
    assert_eq!(feels(&mut app), std::slice::from_ref(&hold));
    app.button_up(Button::A, 21.2);
    assert_eq!(feels(&mut app)[0], Feel::default());
    // Held to the end: it stops first, then the game springs out.
    app.home(30.0);
    feels(&mut app);
    app.button(Button::A, 31.0);
    assert_eq!(feels(&mut app), [hold]);
    app.tick(31.7);
    let eject = Feel::new(Sound::Eject, false).scaled(Rumble::Medium);
    assert_eq!(feels(&mut app), [Feel::default(), eject]);
}

/// What a game of this system feels like on its way in, up to `end` seconds after the press.
fn insert_feels(system: &str, end: f64) -> (App, Vec<Feel>) {
    let mut app = app(Prefs::default(), 20);
    app.set_games(vec![Game { id: "a".into(), system: system.into(), ..Game::default() }], 0.0);
    app.tick(2.0);
    feels(&mut app);
    app.button(Button::A, 10.0);
    assert_eq!(feels(&mut app).len(), 1, "the press itself");
    let mut felt = Vec::new();
    for step in 1..(end * 100.0) as u32 {
        app.tick(10.0 + f64::from(step) / 100.0);
        felt.extend(feels(&mut app));
    }
    (app, felt)
}

#[test]
fn an_insert_asks_for_every_frame_on_both_screens_and_counts_them() {
    let mut app = app(Prefs { show_rate: true, ..Prefs::default() }, 20);
    app.hertz = [120.0; 2];
    app.tick(9.9);
    app.button(Button::A, 10.0);
    let mut painter = Painter::new(Fonts::new(None));
    for step in 1..240 {
        let now = 10.0 + f64::from(step) / 120.0;
        // One refresh in twenty stays without a new picture.
        app.totals = [(step - step / 20, step / 20); 2];
        app.tick(now);
        for screen in [Screen::Upper, Screen::Lower] {
            assert_eq!(app.next_frame(screen, now), Some(now), "{screen:?} at {step}");
            painter.begin(1240.0, 1080.0);
            app.draw(screen, &mut painter, now);
        }
    }
}

/// Whether consoles got simpler during an insert. `missed` says how many refreshes in a row went by
/// without a new picture before each one.
fn gets_simpler(missed: fn(u32) -> u32) -> bool {
    let mut app = app(Prefs::default(), 20);
    app.hertz = [120.0; 2];
    app.tick(9.9);
    app.button(Button::A, 10.0);
    let (mut late, mut frames) = (0, 0);
    let mut painter = Painter::new(Fonts::new(None));
    while frames + late < 200 {
        (frames, late) = (frames + 1, late + missed(frames));
        app.totals = [(frames, 0), (frames, late)];
        app.tick(10.0 + f64::from(frames + late) / 120.0);
    }
    painter.begin(1240.0, 1080.0);
    app.draw(Screen::Upper, &mut painter, 11.0);
    let [replica] = painter.replicas[..] else { panic!("no console") };
    assert_eq!((replica.lite, replica.mirror == 0.0), (app.eases.lite, app.eases.lite));
    app.eases.lite
}

#[test]
fn consoles_get_simpler_only_where_pictures_are_late_again_and_again() {
    assert!(!gets_simpler(|_| 0), "all on time");
    assert!(gets_simpler(|_| 1), "every other refresh");
    assert!(gets_simpler(|frame| u32::from(frame % 5 == 0)), "one in five");
    assert!(!gets_simpler(|frame| u32::from(frame % 12 == 0)), "one in twelve");
    assert!(!gets_simpler(|frame| if frame == 30 { 40 } else { 0 }), "one long wait");
    assert!(!gets_simpler(|frame| u32::from(frame < 15)), "only while it arrives");
}

/// Goes through an insert and counts the frames that each screen asks for between two moments.
fn frames_between(app: &mut App, from: f64, to: f64) -> [u32; 2] {
    let mut counts = [0; 2];
    let mut due = [0.0; 2];
    for step in 1..252 {
        let since = f64::from(step) / 120.0;
        let now = 10.0 + since;
        app.tick(now);
        for (i, screen) in [Screen::Upper, Screen::Lower].into_iter().enumerate() {
            // A screen shows a picture at its refreshes only, a little early or late.
            if now + 0.002 < due[i] {
                continue;
            }
            due[i] = app.next_frame(screen, now).unwrap_or(f64::INFINITY);
            counts[i] += u32::from((from..to).contains(&since));
        }
    }
    counts
}

#[test]
fn a_handheld_that_cannot_keep_up_rests_below_while_a_game_goes_in() {
    for (simpler, below) in [(0, 60), (40, 30)] {
        let mut app = app(Prefs { simpler, ..Prefs::default() }, 20);
        app.hertz = [120.0; 2];
        app.tick(9.9);
        app.button(Button::A, 10.0);
        let [upper, lower] = frames_between(&mut app, 1.0, 1.5);
        assert!(upper >= 59, "all of them above: {upper}");
        assert!(lower.abs_diff(below) <= 1, "{lower} below");
    }
    // Whatever is pressed is answered at once.
    let mut app = app(Prefs { simpler: 40, ..Prefs::default() }, 20);
    app.hertz = [120.0; 2];
    app.tick(9.9);
    app.button(Button::A, 10.0);
    app.tick(11.0);
    assert_ne!(app.next_frame(Screen::Lower, 11.0), Some(11.0));
    app.say("A message slides in.", 11.0);
    assert_eq!(app.next_frame(Screen::Lower, 11.0), Some(11.0));
    app.button(Button::B, 11.5);
    assert_eq!(app.next_frame(Screen::Lower, 11.5), Some(11.5));
}

#[test]
fn a_handheld_that_cannot_keep_up_is_remembered_for_a_while() {
    let mut app = app(Prefs::default(), 20);
    app.hertz = [120.0; 2];
    app.tick(9.9);
    app.button(Button::A, 10.0);
    for frame in 1..100 {
        app.totals = [(frame, frame); 2];
        app.tick(10.0 + f64::from(frame) / 60.0);
    }
    assert!(app.eases.lite);
    // Android ended Cartigan during the game, and it starts again with what was saved.
    let saved = serde_json::to_string(&app.prefs).unwrap();
    let mut again = home(Prefs::parse(&saved).unwrap(), 20);
    assert!(again.eases.lite, "from the first picture on");
    press(&mut again, Button::A, 0.0);
    let mut inserts = 0;
    while again.eases.lite {
        let now = 10.0 * f64::from(inserts + 1);
        again.tick(now);
        press(&mut again, Button::A, now + 1.0);
        assert!(matches!(again.view(), View::Ritual { .. }));
        again.tick(now + 1.5);
        press(&mut again, Button::B, now + 2.0);
        inserts += 1;
        assert!(inserts < 100, "it gets another chance");
    }
    assert_eq!(inserts, 40);
}

#[test]
fn a_machine_is_felt_for_as_long_as_it_is_there() {
    let strongest = |felt: &[Feel]| felt.iter().map(Feel::peak).fold(0.0, f32::max);
    let (_, console) = insert_feels("SNES", 2.0);
    let (_, handheld) = insert_feels("Switch", 2.0);
    let (_, disc) = insert_feels("PS1", 2.0);
    assert_eq!((console.len(), handheld.len(), disc.len()), (3, 4, 3));
    assert!(strongest(&console) > strongest(&handheld) + 0.1);
    // The last thing is the lid.
    let shut = &disc[2].0;
    assert_eq!((shut.len(), shut[0].at), (1, 60));
    // Skipped: it stops at once. So does it when B takes the game out again.
    for button in [Button::A, Button::B] {
        let (mut app, _) = insert_feels("PS1", 1.6);
        app.button(button, 11.6);
        assert_eq!(feels(&mut app)[0], Feel::default(), "{button:?}");
        // Even if the platform hasn't taken the last vibration yet.
        let (mut app, _) = insert_feels("PS1", 1.27);
        app.tick(11.3);
        app.button(button, 11.3);
        let back =
            (button == Button::B).then(|| Feel::new(Sound::Back, false).scaled(Rumble::Medium));
        let left: Vec<Feel> = std::iter::once(Feel::default()).chain(back).collect();
        assert_eq!(feels(&mut app), left, "{button:?}");
    }
}

#[test]
fn size_goes_from_one_by_one_to_five_by_five_and_around() {
    let mut app = home(Prefs::default(), 60);
    let (looks, folder) = (app.prefs.columns, app.game_name().to_owned());
    let mut sizes = Vec::new();
    for step in 0..6 {
        size_from_menu(&mut app, 2.0 + f64::from(step));
        sizes.push(app.prefs.folder_rows);
    }
    assert_eq!(sizes, [3, 4, 5, 1, 2, 3]);
    press(&mut app, Button::A, 10.0);
    (0..7).for_each(|_| press(&mut app, Button::Right, 11.0));
    let own = app.game_name().to_owned();
    sizes.clear();
    for step in 0..6 {
        size_from_menu(&mut app, 12.0 + f64::from(step));
        assert_eq!(app.game_name(), own, "the choice stays");
        sizes.push(app.prefs.grid);
    }
    assert_eq!(sizes, [4, 5, 1, 2, 3, 4]);
    assert_eq!(app.prefs.columns, looks);
    assert_ne!(own, folder);
}

#[test]
fn another_size_moves_everything_without_a_picture_of_the_old_page() {
    let mut app = app(Prefs::default(), 60);
    let mut painter = Painter::new(Fonts::new(None));
    let mut frame = |app: &mut App, now: f64| {
        app.tick(now);
        app.draw(Screen::Lower, &mut painter, now);
        (painter.passage.is_some(), painter.bodies.len())
    };
    frame(&mut app, 2.9);
    let (_, before) = frame(&mut app, 3.0);
    size_from_menu(&mut app, 3.0);
    for step in 0..60 {
        let (passes, count) = frame(&mut app, 3.0 + f64::from(step) / 120.0);
        assert!(!passes && count >= before, "{step}: {count}");
    }
}

#[test]
fn size_brings_a_list_back_to_the_grid_first() {
    let mut app = app(Prefs { arrange: Arrange::List, ..Prefs::default() }, 60);
    let own = app.game_name().to_owned();
    size_from_menu(&mut app, 2.0);
    assert_eq!(app.prefs.folder_views.values().next(), Some(&Arrange::Grid));
    assert_eq!((app.prefs.grid, app.game_name()), (0, own.as_str()));
    size_from_menu(&mut app, 3.0);
    assert_eq!(app.prefs.grid, 4);
}

#[test]
fn the_left_stick_opens_the_details_and_closes_them() {
    let mut app = app(Prefs::default(), 20);
    let view = app.view();
    press(&mut app, Button::L3, 2.0);
    assert_eq!(app.panel(), Panel::About);
    press(&mut app, Button::L3, 3.0);
    assert_eq!((app.panel(), app.view()), (Panel::Closed, view));
    // No game is chosen among the folders, so it finds one there.
    press(&mut app, Button::B, 4.0);
    press(&mut app, Button::L3, 5.0);
    assert_eq!(app.view(), View::Tab(Tab::Search));
}

#[test]
fn a_game_that_was_found_is_one_press_away() {
    let mut app = home(Prefs::default(), 60);
    press(&mut app, Button::L3, 2.0);
    "game 04".chars().for_each(|c| app.type_char(c, 2.1));
    // "Game 004" has both words too, behind those that start with them.
    assert_eq!(app.shown_count(), 11);
    // Up from the first row of keys to the second game.
    (0..3).for_each(|_| press(&mut app, Button::Up, 3.0));
    press(&mut app, Button::Left, 3.1);
    press(&mut app, Button::Left, 3.1);
    press(&mut app, Button::Right, 3.1);
    press(&mut app, Button::A, 3.2);
    assert_eq!((app.view(), app.game_name()), (View::Tab(Tab::Collection), "Game 041"));
}

#[test]
fn a_search_takes_the_words_in_any_order_and_knows_systems() {
    let named = |name: &str, system: &str, index: usize| Game {
        title: name.into(),
        system: system.into(),
        ..game(index)
    };
    let mut app = home(Prefs::default(), 1);
    let games = [("Kart Racer", "SNES"), ("Super Kart", "N64"), ("Kart Racer", "N64")];
    let games = games.into_iter().enumerate();
    app.set_games(games.map(|(at, (name, system))| named(name, system, at)).collect(), 1.0);
    let mut find = |text: &str| {
        press(&mut app, Button::L3, 2.0);
        text.chars().for_each(|c| app.type_char(c, 2.1));
        let found = (app.shown_count(), app.game_name().to_owned());
        press(&mut app, Button::B, 3.0);
        found
    };
    assert_eq!(find("racer kart"), (2, "Kart Racer".into()));
    assert_eq!(find("kart n64"), (2, "Kart Racer".into()));
    assert_eq!(find("kart"), (3, "Kart Racer".into()));
    assert_eq!(find("super"), (1, "Super Kart".into()));
    let games = [("Kart Racer", "Wii U"), ("Kart Racer", "PC-88"), ("Kart Racer", "SNES")];
    let games = games.into_iter().enumerate();
    app.set_games(games.map(|(at, (name, system))| named(name, system, at)).collect(), 4.0);
    for (text, count) in [("wii u", 1), ("kart wii", 1), ("pc-88", 1), ("racer", 3)] {
        press(&mut app, Button::L3, 5.0);
        text.chars().for_each(|c| app.type_char(c, 5.1));
        assert_eq!(app.shown_count(), count, "{text}");
        press(&mut app, Button::B, 6.0);
    }
}

#[test]
fn a_charger_is_silent_during_a_game_and_while_cartigan_is_away() {
    let status = |charging| Status { battery: Some(40), charging, ..Status::default() };
    for away in [false, true] {
        let mut app = if away { home(Prefs::default(), 20) } else { playing(Prefs::default()) };
        if away {
            app.behind();
        }
        app.set_status(status(false), Port::Bottom, 71.0);
        app.take_effects();
        app.set_status(status(true), Port::Bottom, 72.0);
        let heard = app.take_effects();
        assert!(!heard.iter().any(|effect| matches!(effect, Effect::Sound(Sound::Charge, _))));
    }
}

#[test]
fn the_charger_shows_once_when_it_goes_in() {
    let status = |charging| Status { battery: Some(40), charging, ..Status::default() };
    let still = Prefs { waves: false, motion: Motion::Still, ..Prefs::default() };
    let charged = |app: &mut App| {
        let charge = |effect: &Effect| matches!(effect, Effect::Sound(Sound::Charge, _));
        app.take_effects().iter().filter(|effect| charge(effect)).count()
    };
    // Cartigan starts with the charger in, and nothing went in.
    let mut app = home(still.clone(), 20);
    app.set_status(status(true), Port::Bottom, 20.0);
    assert_eq!(charged(&mut app), 0);
    app.set_status(status(false), Port::Bottom, 30.0);
    app.set_status(status(true), Port::Bottom, 40.0);
    assert_eq!(charged(&mut app), 1);
    for screen in [Screen::Upper, Screen::Lower] {
        assert!(app.next_frame(screen, 41.0).is_some_and(|next| next <= 41.0));
    }
    // A loose plug doesn't start it again and again.
    app.set_status(status(false), Port::Bottom, 41.0);
    app.set_status(status(true), Port::Bottom, 42.0);
    assert_eq!(charged(&mut app), 0);
    app.prefs.charge_show = false;
    app.set_status(status(false), Port::Bottom, 50.0);
    app.set_status(status(true), Port::Bottom, 60.0);
    assert_eq!(charged(&mut app), 0);
}

#[test]
fn the_round_buttons_are_five_different_ones_of_your_choice() {
    let mut app = home(Prefs::default(), 20);
    press(&mut app, Button::Start, 1.0);
    (0..17).for_each(|_| press(&mut app, Button::Down, 1.1));
    press(&mut app, Button::A, 1.2);
    assert_eq!(app.panel(), Panel::Menu(Menu::Bubbles));
    let mut seen = BTreeSet::new();
    for step in 0..12 {
        press(&mut app, Button::Right, 2.0 + f64::from(step));
        let own = &app.prefs.bubbles;
        assert!(
            own.is_empty() || own.iter().enumerate().all(|(at, item)| !own[..at].contains(item))
        );
        seen.insert(own.first().map_or("Store", |item| item.label()));
    }
    // Eleven rooms aren't at the bottom yet, and the twelfth step comes back to the first.
    assert_eq!((seen.len(), app.prefs.bubbles.len()), (12, 0));
    press(&mut app, Button::Right, 20.0);
    let first = app.prefs.bubbles[0];
    assert_ne!(first, Dock::Store);
    // It survives a restart, and a file with one of them twice counts as the usual ones.
    let text = serde_json::to_string(&app.prefs).unwrap();
    assert_eq!(Prefs::parse(&text).unwrap().bubbles[0], first);
    let twice = r#"{"bubbles":["music","music","power","tray","quick"]}"#;
    assert!(Prefs::parse(twice).unwrap().bubbles.is_empty());
    // Steam had a room up to 0.37. The other four stay where they are, and the button for an app has
    // its place.
    let gone = r#"{"bubbles":["tray","profile","music","steam","power"]}"#;
    assert_eq!(
        Prefs::parse(gone).unwrap().bubbles,
        [Dock::Tray, Dock::Profile, Dock::Music, Dock::Store, Dock::Power]
    );
    let strange = r#"{"bubbles":["music","nothing"],"accent":99}"#;
    assert_eq!(
        (Prefs::parse(strange).unwrap().bubbles.len(), Prefs::parse(strange).unwrap().accent),
        (0, 12)
    );
}

/// The first of the round buttons, below the folders.
fn press_first_bubble(app: &mut App, now: f64) {
    let mut painter = Painter::new(Fonts::new(None));
    app.tick(now);
    app.draw(Screen::Lower, &mut painter, now);
    let (w, h) = painter.size;
    tap(app, 0.05 * w, 0.95 * h, now);
}

fn opened_app(app: &mut App) -> Option<String> {
    app.take_effects().into_iter().find_map(|effect| match effect {
        Effect::OpenApp(package) => Some(package),
        _ => None,
    })
}

#[test]
fn the_store_button_asks_for_an_app_once_and_then_opens_it() {
    let mut app = home(Prefs::default(), 20);
    app.set_apps(["reader", "com.android.vending"].iter().map(app_entry).collect(), 0.5);
    app.take_effects();
    press_first_bubble(&mut app, 1.0);
    assert_eq!((app.panel(), opened_app(&mut app)), (Panel::Menu(Menu::Store), None));
    // Stores come first, but any app will do.
    press(&mut app, Button::Down, 2.0);
    press(&mut app, Button::A, 2.5);
    assert_eq!((app.panel(), app.prefs.store.as_deref()), (Panel::Closed, Some("reader")));
    let text = serde_json::to_string(&app.prefs).unwrap();
    assert_eq!(Prefs::parse(&text).unwrap().store.as_deref(), Some("reader"));
    app.take_effects();
    // The button grows over the screens first. B calls it off, and anything else waits.
    press_first_bubble(&mut app, 4.0);
    app.tick(4.3);
    press(&mut app, Button::B, 4.4);
    app.tick(4.8);
    assert_eq!((app.panel(), opened_app(&mut app)), (Panel::Closed, None));
    press_first_bubble(&mut app, 6.0);
    press(&mut app, Button::X, 6.2);
    assert_eq!((app.panel(), opened_app(&mut app)), (Panel::Closed, None));
    app.tick(6.7);
    assert_eq!(opened_app(&mut app).as_deref(), Some("reader"));
    app.tick(8.0);
    assert_eq!((app.panel(), opened_app(&mut app)), (Panel::Closed, None));
    // Home calls it off too, and with less motion it opens at once.
    press_first_bubble(&mut app, 8.1);
    app.home(8.3);
    app.tick(9.0);
    assert_eq!(opened_app(&mut app), None);
    app.prefs.reduced_motion = true;
    press_first_bubble(&mut app, 9.5);
    assert_eq!(opened_app(&mut app).as_deref(), Some("reader"));
    app.prefs.reduced_motion = false;
    // Another one from the settings: the first of the list is the store.
    press(&mut app, Button::Start, 15.0);
    (0..18).for_each(|_| press(&mut app, Button::Down, 15.1));
    press(&mut app, Button::A, 15.5);
    assert_eq!(app.panel(), Panel::Menu(Menu::Store));
    press(&mut app, Button::Up, 15.6);
    press(&mut app, Button::A, 15.7);
    assert_eq!(app.prefs.store.as_deref(), Some("com.android.vending"));
    // Below it is the avatar.
    press(&mut app, Button::Down, 16.0);
    press(&mut app, Button::A, 16.5);
    assert_eq!(app.panel(), Panel::Passport);
    // An app that is gone makes it ask again, and it is still the choice when it comes back.
    app.home(18.0);
    app.set_apps(vec![app_entry(&"reader")], 19.0);
    app.take_effects();
    press_first_bubble(&mut app, 20.0);
    assert_eq!((app.panel(), opened_app(&mut app)), (Panel::Menu(Menu::Store), None));
    assert_eq!(app.prefs.store.as_deref(), Some("com.android.vending"));
}

#[test]
fn the_store_button_takes_the_place_of_the_avatar_once() {
    let first = |text: &str| Prefs::parse(text).unwrap().bubbles;
    let own = r#""bubbles":["tray","profile","music","power","quick"]"#;
    let now = [Dock::Tray, Dock::Store, Dock::Music, Dock::Power, Dock::Quick];
    assert_eq!(first(&format!(r#"{{"lookVersion":5,{own}}}"#)), now);
    // Whoever puts it back keeps it.
    assert_eq!(first(&format!(r#"{{"lookVersion":6,{own}}}"#))[1], Dock::Profile);
}

#[test]
fn another_size_in_the_settings_keeps_what_is_chosen_in_sight() {
    // One folder at a time, and the last of them is chosen.
    let mut app = home(Prefs { folder_rows: 1, ..Prefs::default() }, 20);
    (0..9).for_each(|_| press(&mut app, Button::Down, 1.0));
    press(&mut app, Button::Start, 2.0);
    (0..15).for_each(|_| press(&mut app, Button::Down, 2.1));
    (0..2).for_each(|_| press(&mut app, Button::Left, 2.2));
    assert_eq!(app.prefs.folder_rows, 5);
    press(&mut app, Button::B, 3.0);
    let mut painter = Painter::new(Fonts::new(None));
    app.tick(5.0);
    app.draw(Screen::Lower, &mut painter, 5.0);
    let dense = painter.quads.len();
    let mut fresh = home(Prefs { folder_rows: 5, ..Prefs::default() }, 20);
    fresh.tick(5.0);
    fresh.draw(Screen::Lower, &mut painter, 5.0);
    assert!(dense * 10 > painter.quads.len() * 8, "{dense} of {}", painter.quads.len());
}

#[test]
fn a_finger_on_the_character_leaves_the_other_screen_alone() {
    let mut app = home(Prefs::default(), 20);
    let mut painter = Painter::new(Fonts::new(None));
    app.tick(1.0);
    app.draw(Screen::Upper, &mut painter, 1.0);
    app.touch(Screen::Upper, Touch::Down, 80.0, 62.0, 2.0);
    // Start is the large key at the lower right.
    tap(&mut app, 1050.0, 985.0, 2.2);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    app.touch(Screen::Upper, Touch::Up, 80.0, 62.0, 3.0);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
}

#[test]
fn a_card_that_came_back_is_read_after_a_game_that_closed_itself() {
    let mut app = app(Prefs::default(), 3);
    app.set_cards(vec![("1A2B-3C4D".to_owned(), false)], 0.0);
    press(&mut app, Button::A, 0.0);
    press(&mut app, Button::A, 0.5);
    let now = run(&mut app, 0.5, 2.2);
    assert_eq!(launches(&mut app, now).len(), 1);
    app.set_cards(vec![("1A2B-3C4D".to_owned(), true)], now);
    assert!(!app.take_effects().contains(&Effect::Rescan));
    app.returned(now + 60.0);
    run(&mut app, now + 60.0, 2.0);
    assert!(app.take_effects().contains(&Effect::Rescan));
}

#[test]
fn a_game_on_a_card_that_is_out_waits() {
    let on_card = |i: usize| Game {
        file: (i % 2 == 0).then(|| format!("content://x/tree/1A2B-3C4D%3AROMs/document/{i}")),
        ..game(i)
    };
    let mut app = app(Prefs::default(), 0);
    app.set_games((0..6).map(on_card).collect(), 0.0);
    press(&mut app, Button::A, 0.0);
    let card = |inside| vec![("1A2B-3C4D".to_owned(), inside)];
    // How things are at the start is no news.
    app.set_cards(card(false), 1.0);
    assert_eq!(app.toast(), None);
    app.take_effects();
    press(&mut app, Button::A, 1.0);
    assert!(app.toast().is_some_and(|text| text.contains("card that is out")), "{:?}", app.toast());
    assert!(launches(&mut app, 1.0).is_empty());
    // One that isn't on it still starts.
    press(&mut app, Button::Right, 2.0);
    press(&mut app, Button::A, 2.5);
    let now = run(&mut app, 2.5, 2.2);
    assert_eq!(launches(&mut app, now), [("uri-1".to_owned(), false)]);
    // The card comes back during the game. Nothing disturbs that, and its games come after it.
    app.set_cards(card(true), now);
    assert!(!app.take_effects().contains(&Effect::Rescan));
    app.home(now + 1.0);
    assert!(app.take_effects().contains(&Effect::Rescan));
    // Taken out again, it says how much is on it.
    app.set_cards(card(false), now + 2.0);
    assert!(app.toast().is_some_and(|text| text.contains("3 games")), "{:?}", app.toast());
    // A folder that isn't used any more is no card that came back.
    app.take_effects();
    app.set_cards(Vec::new(), now + 3.0);
    assert!(!app.take_effects().contains(&Effect::Rescan));
}

/// What the website on the upper screen was told.
fn webs(app: &mut App) -> Vec<Web> {
    let effects = app.take_effects().into_iter();
    effects.filter_map(|e| if let Effect::Web(web) = e { Some(web) } else { None }).collect()
}

const WEB: usize = 4;

/// The page is only on the upper screen.
fn on_the_pad() -> Prefs {
    let mut prefs = Prefs::default();
    prefs.sites.lens = false;
    prefs
}

#[test]
fn the_close_up_of_a_page_has_its_own_touches_and_gives_way_to_the_pad() {
    let mut app = home(Prefs::default(), 20);
    room(&mut app, WEB, 1.0);
    press(&mut app, Button::A, 1.1);
    let sent = webs(&mut app);
    let Some(Web::Lens(Some((place, _)))) = sent.get(1) else { panic!("{sent:?}") };
    let (x, y) = place.center();
    let (w, h) = app.size(Screen::Lower);
    assert!(place.x > 0.0 && place.y > 0.0 && place.x + place.w < w && place.y + place.h < h);
    app.web_state("https://example.org", "", 100, (false, false), 1.2);
    run(&mut app, 1.2, 0.6);
    app.take_effects();
    // Whatever Android's own view lets through does nothing.
    app.touch(Screen::Lower, Touch::Down, x, y, 2.0);
    app.touch(Screen::Lower, Touch::Move, x + 200.0, y, 2.1);
    app.touch(Screen::Lower, Touch::Up, x + 200.0, y, 2.2);
    tap(&mut app, x, y, 2.5);
    assert!(webs(&mut app).is_empty());
    app.web_touch(true, 2.6);
    assert!(app.take_effects().iter().any(|effect| matches!(effect, Effect::Sound(..))));
    // A button changes to the pad and back.
    press(&mut app, Button::Select, 3.0);
    assert_eq!((webs(&mut app), app.prefs.sites.lens), (vec![Web::Lens(None)], false));
    press(&mut app, Button::Select, 3.5);
    assert!(matches!(webs(&mut app)[..], [Web::Lens(Some(_))]));
    // On a device that can't do it, the pad comes by itself, and the choice stays for another one.
    app.web_flat(4.0);
    assert_eq!((webs(&mut app), app.prefs.sites.lens), (vec![Web::Lens(None)], true));
    app.web_flat(4.1);
    press(&mut app, Button::Select, 4.2);
    assert!(webs(&mut app).is_empty());
}

#[test]
fn the_web_opens_only_when_asked_and_leaves_nothing_behind() {
    let mut app = home(on_the_pad(), 20);
    room(&mut app, WEB, 1.0);
    assert_eq!(app.panel(), Panel::Surf);
    assert_eq!(webs(&mut app), [Web::Ready], "the kept websites are only names");

    press(&mut app, Button::X, 1.2);
    assert_eq!(app.panel(), Panel::Name);
    write(&mut app, "example.org/a guide", 1.3);
    press(&mut app, Button::Start, 1.4);
    assert_eq!(app.panel(), Panel::Surf);
    let there = "https://duckduckgo.com/?q=example.org%2Fa+guide";
    assert_eq!(
        webs(&mut app),
        [
            Web::Lens(None),
            Web::Open { url: Secret(there.into()), wide: false },
            Web::Show { shown: true, pointer: true }
        ],
        "text with a space is a search"
    );
    app.web_state("https://www.example.org/x", "A guide", 100, (true, false), 1.5);
    press(&mut app, Button::A, 1.6);
    press(&mut app, Button::B, 1.7);
    assert_eq!(webs(&mut app), [Web::Click, Web::Past]);

    // Nothing of it ends up in what is saved.
    assert!(!serde_json::to_string(&app.prefs).expect("prefs").contains("example.org"));
    press(&mut app, Button::Y, 1.8);
    assert!(app.prefs.sites.kept.iter().any(|site| site.url == "https://www.example.org/x"));
    press(&mut app, Button::Y, 1.9);
    assert!(!serde_json::to_string(&app.prefs).expect("prefs").contains("example.org"));

    // On its first page B leads out, and the page ends.
    app.web_state("https://www.example.org/x", "A guide", 100, (false, false), 2.0);
    app.take_effects();
    press(&mut app, Button::B, 2.1);
    assert_eq!((app.panel(), app.view()), (Panel::Closed, View::Tab(Tab::Home)));
    assert_eq!(webs(&mut app), [Web::Close]);
    app.web_field("text", "late", 2.2);
    app.web_state("https://late.example", "Late", 100, (true, true), 2.2);
    assert!(webs(&mut app).is_empty());
}

#[test]
fn a_field_of_a_website_gets_its_text_from_the_keyboard() {
    let mut app = home(Prefs::default(), 20);
    room(&mut app, WEB, 1.0);
    press(&mut app, Button::A, 1.1);
    assert!(matches!(
        webs(&mut app)[..],
        [Web::Ready, Web::Lens(Some(_)), Web::Open { .. }, Web::Show { .. }]
    ));
    app.web_field("password", "old", 1.2);
    assert_eq!(app.panel(), Panel::Name);
    assert_eq!(webs(&mut app), [Web::Show { shown: true, pointer: false }]);
    write(&mut app, "er 1", 1.3);
    press(&mut app, Button::Start, 1.4);
    let text = Secret("older 1".to_owned());
    assert_eq!(
        webs(&mut app),
        [Web::Write { text, enter: true }, Web::Show { shown: true, pointer: true }]
    );
    // Several lines stay in the page, and new text comes to them.
    app.web_field("area", "one\ntwo", 1.5);
    write(&mut app, "three", 1.6);
    press(&mut app, Button::Start, 1.7);
    assert!(webs(&mut app).contains(&Web::Write { text: Secret("three".into()), enter: false }));
    // B keeps the page and writes nothing.
    app.web_field("text", "", 1.8);
    press(&mut app, Button::B, 1.9);
    assert_eq!(app.panel(), Panel::Surf);
    assert!(!webs(&mut app).iter().any(|web| matches!(web, Web::Write { .. } | Web::Close)));
}

#[test]
fn a_finger_below_moves_the_pointer_above() {
    let mut app = home(on_the_pad(), 20);
    room(&mut app, WEB, 1.0);
    press(&mut app, Button::A, 1.1);
    app.web_state("https://example.org", "", 100, (false, false), 1.2);
    run(&mut app, 1.2, 0.6);
    app.take_effects();
    app.touch(Screen::Lower, Touch::Down, 500.0, 500.0, 2.0);
    app.touch(Screen::Lower, Touch::Move, 600.0, 540.0, 2.05);
    app.touch(Screen::Lower, Touch::Move, 620.0, 540.0, 2.10);
    app.touch(Screen::Lower, Touch::Up, 620.0, 540.0, 2.12);
    let sent = webs(&mut app);
    assert!(!sent.is_empty() && sent.iter().all(|web| matches!(web, Web::Move(x, _) if *x > 0.0)));
    tap(&mut app, 500.0, 500.0, 3.0);
    assert_eq!(webs(&mut app), [Web::Click]);
    app.touch(Screen::Lower, Touch::Down, 1180.0, 300.0, 4.0);
    app.touch(Screen::Lower, Touch::Move, 1180.0, 400.0, 4.05);
    app.touch(Screen::Lower, Touch::Up, 1180.0, 400.0, 4.1);
    assert!(matches!(webs(&mut app)[..], [Web::Scroll(by)] if by > 0.0));
}

#[test]
fn clearing_the_web_asks_first_and_one_screen_uses_the_other_browser() {
    let mut app = home(Prefs::default(), 20);
    room(&mut app, WEB, 1.0);
    for _ in 0..4 {
        press(&mut app, Button::Down, 1.1);
    }
    press(&mut app, Button::Right, 1.1);
    press(&mut app, Button::A, 1.2);
    assert_eq!(webs(&mut app), [Web::Ready]);
    press(&mut app, Button::A, 1.4);
    assert_eq!(webs(&mut app), [Web::Forget]);

    let mut app = alone(WINDOWS[0], Prefs::default());
    app.home(0.5);
    run(&mut app, 0.5, 0.5);
    room(&mut app, WEB, 1.0);
    assert!(app.take_effects().contains(&Effect::OpenAny(Any::Browser)));
}

#[test]
fn typed_text_never_reaches_another_page() {
    let mut app = home(Prefs::default(), 20);
    room(&mut app, WEB, 1.0);
    press(&mut app, Button::A, 1.1);
    app.web_state("https://bank.example/in", "", 100, (false, false), 1.2);
    app.web_field("password", "", 1.3);
    write(&mut app, "hidden", 1.4);
    // The same website may move within itself, and another one ends the typing.
    app.web_state("https://bank.example/in?again", "", 100, (false, false), 1.5);
    assert_eq!(app.panel(), Panel::Name);
    app.web_state("https://other.example/", "", 100, (false, false), 1.6);
    assert_eq!(app.panel(), Panel::Surf);
    assert!(!webs(&mut app).iter().any(|web| matches!(web, Web::Write { .. })));
    // It isn't in a log either.
    app.web_field("password", "hidden", 1.7);
    press(&mut app, Button::Start, 1.8);
    let effects = app.take_effects();
    assert!(effects.iter().any(|effect| matches!(effect, Effect::Web(Web::Write { .. }))));
    assert!(!format!("{effects:?}").contains("hidden"));

    // A long address still says whose it is.
    let long = format!("https://evil.example/{}", "x".repeat(3000));
    app.web_state(&long, "Bank", 100, (false, false), 1.9);
    press(&mut app, Button::Y, 2.0);
    assert_eq!(app.prefs.sites.kept.last().expect("kept").url, "https://evil.example/");
}

#[test]
fn a_newer_build_comes_only_when_the_player_asks() {
    let mut app = home(Prefs::default(), 20);
    let updates = |app: &mut App| -> Vec<bool> {
        let effects = app.take_effects().into_iter();
        effects
            .filter_map(|e| if let Effect::Update { get } = e { Some(get) } else { None })
            .collect()
    };
    room(&mut app, SETTINGS, 1.0);
    press(&mut app, Button::L1, 1.1);
    press(&mut app, Button::L1, 1.2);
    // Android can't bring up something that nobody asked for.
    app.update_found("9.9.9", 18, 1.3);
    assert!(updates(&mut app).is_empty());
    press(&mut app, Button::A, 1.4);
    press(&mut app, Button::A, 1.5);
    assert_eq!(updates(&mut app), [false], "one question at a time");
    app.update_found("9.9.9", 18, 2.0);
    press(&mut app, Button::A, 2.1);
    app.update_loads(50, 2.2);
    press(&mut app, Button::A, 2.3);
    assert_eq!(updates(&mut app), [true]);
    app.update_loads(100, 2.4);
    press(&mut app, Button::A, 2.5);
    assert_eq!(updates(&mut app), [true], "the question can come up again");
    app.update_failed("The file wasn't whole, so it is gone again.", 3.0);
    press(&mut app, Button::A, 3.1);
    app.update_found("", 0, 3.2);
    press(&mut app, Button::A, 3.3);
    assert_eq!(updates(&mut app), [false, false]);
}

/// The theme store, opened from Settings at 2.2 s. The light is on its first aisle.
fn store(prefs: Prefs) -> App {
    let mut app = home(prefs, 20);
    press(&mut app, Button::Start, 1.0);
    assert_eq!(app.view(), View::Tab(Tab::Settings));
    press(&mut app, Button::Down, 2.1);
    press(&mut app, Button::A, 2.2);
    app
}

/// What everything on screen is drawn with after a frame.
fn worn(app: &mut App, now: f64) -> (Theme, Wallpaper) {
    let mut painter = Painter::new(Fonts::new(None));
    app.draw(Screen::Lower, &mut painter, now);
    app.draw(Screen::Upper, &mut painter, now + 2.0);
    (app.theme(), painter.scene.expect("wallpaper").wallpaper)
}

#[test]
fn a_theme_is_tried_on_and_only_a_keeps_it() {
    let mut app = store(Prefs { guided: true, face: Face::Together, ..Prefs::default() });
    let first = app.prefs.clone();
    assert_eq!(worn(&mut app, 3.0).0.outfit, Outfit::Classic);
    // Channels, and beside it Crossbar.
    press(&mut app, Button::Down, 6.0);
    assert_eq!(app.prefs, first, "looking around changes nothing");
    let seen = worn(&mut app, 6.1);
    assert_eq!((seen.0.outfit, seen.1), (Outfit::Channel, Wallpaper::Stripes));
    press(&mut app, Button::Right, 9.0);
    assert_eq!(worn(&mut app, 9.1).0.outfit, Outfit::Crossbar);
    // The aisle of big changes still has Nightdrive, and beside it Pixel Quest.
    press(&mut app, Button::R1, 9.5);
    press(&mut app, Button::Down, 9.8);
    press(&mut app, Button::Left, 10.0);
    let seen = worn(&mut app, 10.1);
    assert_eq!((seen.0.outfit, seen.1), (Outfit::Nightdrive, Wallpaper::Sunset));
    press(&mut app, Button::Right, 10.5);
    assert_eq!(worn(&mut app, 10.6).0.outfit, Outfit::Pixel);
    press(&mut app, Button::B, 12.0);
    assert_eq!(app.prefs, first);
    let seen = worn(&mut app, 12.1);
    assert_eq!((seen.0.outfit, seen.1), (Outfit::Classic, Wallpaper::Waves));
}

#[test]
fn an_outfit_brings_its_layout_and_gives_the_old_one_back() {
    let own = Prefs {
        guided: true,
        face: Face::Together,
        arrange: Arrange::Grid,
        nightfall: Some(ThemeName::Dark),
        ..Prefs::default()
    };
    let mut app = store(own.clone());
    press(&mut app, Button::Down, 3.0);
    press(&mut app, Button::A, 3.1);
    assert_eq!((app.prefs.outfit, app.prefs.face), (Outfit::Channel, Face::Own));
    assert_eq!((app.prefs.wallpaper, app.prefs.arrange), (Wallpaper::Stripes, Arrange::Grid));
    let again = Prefs::parse(&app.prefs.to_json()).unwrap();
    assert_eq!(again, app.prefs);
    // From one outfit to the next, the layout that waits is still the player's own.
    press(&mut app, Button::Right, 4.0);
    press(&mut app, Button::A, 4.1);
    assert_eq!((app.prefs.outfit, app.prefs.face), (Outfit::Crossbar, Face::Own));
    // Someone else gets all of it from the file.
    let file = app.look_file();
    let mut other = home(Prefs::default(), 3);
    assert!(other.open_look(&file, [None, None], 1.0));
    assert_eq!((other.prefs.outfit, other.prefs.face), (Outfit::Crossbar, Face::Own));
    // Light is the first in the aisle of colors.
    press(&mut app, Button::R1, 4.9);
    press(&mut app, Button::R1, 5.0);
    press(&mut app, Button::Down, 5.1);
    press(&mut app, Button::Left, 5.2);
    press(&mut app, Button::Left, 5.3);
    press(&mut app, Button::A, 5.4);
    let now = (app.prefs.face, app.prefs.arrange, app.prefs.nightfall, app.prefs.wallpaper);
    assert_eq!(now, (own.face, own.arrange, own.nightfall, own.wallpaper));
    assert_eq!(app.prefs.plain_layout, None);
}

#[test]
fn a_save_from_before_the_store_looks_the_same() {
    let old = r#"{ "lookVersion": 3, "guided": true, "theme": "Amoled", "hue": 9, "accent": 4,
        "wallpaper": "Tiles", "face": "Carousel", "arrange": "Shelf", "nightfall": null,
        "looks": [{ "theme": "Dark", "hue": 6, "wallpaper": "Stars", "face": "Tiles" }] }"#;
    let prefs = Prefs::parse(old).unwrap();
    assert_eq!((prefs.outfit, prefs.plain_layout), (Outfit::Classic, None));
    assert_eq!((prefs.theme, prefs.hue, prefs.accent), (ThemeName::Amoled, 9, 4));
    assert_eq!((prefs.face, prefs.arrange), (Face::Carousel, Arrange::Shelf));
    assert!(prefs.looks[0].is_some());
    let mut app = store(prefs.clone());
    let seen = worn(&mut app, 3.0);
    assert_eq!((seen.0.name, seen.0.outfit, seen.1), {
        (ThemeName::Amoled, Outfit::Classic, Wallpaper::Tiles)
    });
    // Its own one is still there, in the last aisle.
    press(&mut app, Button::L1, 6.0);
    press(&mut app, Button::Down, 6.1);
    press(&mut app, Button::Left, 6.2);
    press(&mut app, Button::A, 6.3);
    assert_eq!((app.prefs.theme, app.prefs.wallpaper), (ThemeName::Dark, Wallpaper::Stars));
    press(&mut app, Button::Y, 6.4);
    assert_eq!((app.prefs.theme, app.prefs.face), (prefs.theme, prefs.face));
}

#[test]
fn themes_go_on_and_off_and_the_player_keeps_four() {
    let mut app = store(Prefs { guided: true, columns: 5, ..Prefs::default() });
    let first = app.prefs.clone();
    // The second row of the colors begins with Meadow.
    press(&mut app, Button::R1, 2.7);
    press(&mut app, Button::R1, 2.8);
    press(&mut app, Button::Down, 3.0);
    press(&mut app, Button::Left, 3.1);
    press(&mut app, Button::Left, 3.2);
    press(&mut app, Button::Right, 3.3);
    press(&mut app, Button::A, 3.4);
    assert_eq!((app.prefs.theme, app.prefs.columns), (ThemeName::Dark, 5));
    // Two after each other, and still one press back to the start.
    press(&mut app, Button::Left, 4.0);
    press(&mut app, Button::Down, 4.1);
    press(&mut app, Button::A, 4.2);
    let meadow = (app.prefs.hue, app.prefs.wallpaper);
    assert_eq!((app.prefs.theme, meadow.1), (ThemeName::Light, Wallpaper::Hills));
    // Kept, taken away and brought back.
    press(&mut app, Button::R1, 5.0);
    press(&mut app, Button::Down, 5.1);
    press(&mut app, Button::A, 5.2);
    let kept = app.prefs.looks.clone();
    assert_eq!(kept.iter().flatten().count(), 1);
    press(&mut app, Button::X, 5.3);
    assert_eq!(app.prefs.looks.iter().flatten().count(), 0);
    press(&mut app, Button::X, 5.4);
    assert_eq!(app.prefs.looks, kept);
    press(&mut app, Button::Y, 6.0);
    assert_eq!((app.prefs.hue, app.prefs.wallpaper), (first.hue, first.wallpaper));
    press(&mut app, Button::Down, 6.1);
    press(&mut app, Button::A, 6.2);
    assert_eq!((app.prefs.hue, app.prefs.wallpaper), meadow);
    // After going back and trying yet another one, the way back is still the first theme.
    press(&mut app, Button::Y, 6.3);
    press(&mut app, Button::L1, 6.4);
    press(&mut app, Button::Down, 6.5);
    press(&mut app, Button::Down, 6.6);
    press(&mut app, Button::A, 6.7);
    assert_ne!(app.prefs.wallpaper, first.wallpaper);
    press(&mut app, Button::Y, 6.8);
    assert_eq!((app.prefs.hue, app.prefs.wallpaper), (first.hue, first.wallpaper));
    let again = Prefs::parse(&app.prefs.to_json()).unwrap();
    assert_eq!(again, app.prefs);
    press(&mut app, Button::R1, 6.9);

    // Pictures and groups from after it was kept stay.
    app.set_paper(Screen::Upper, "paper-7.webp", 7.0);
    app.prefs.folder_colors.insert("shelf:Mine".into(), 4);
    press(&mut app, Button::Down, 7.1);
    press(&mut app, Button::A, 7.2);
    assert_eq!(app.prefs.wallpaper, meadow.1);
    assert_eq!(app.prefs.papers[0].as_deref(), Some("paper-7.webp"));
    assert_eq!(app.prefs.folder_colors.get("shelf:Mine"), Some(&4));

    // One that can't be read doesn't take the others with it.
    let mut file: serde_json::Value = serde_json::from_str(&app.prefs.to_json()).unwrap();
    let good = file["looks"].as_array().unwrap().iter().find(|look| !look.is_null()).cloned();
    file["looks"] = serde_json::json!([{ "hue": "red" }, good]);
    let looks = Prefs::parse(&file.to_string()).unwrap().looks;
    assert!(looks[0].is_none() && looks[1].is_some());
}

#[test]
fn a_wallpaper_that_is_interrupted_goes_on_from_where_it_was() {
    let mut app = home(Prefs::default(), 3);
    let mut painter = Painter::new(Fonts::new(None));
    // How much of each can be seen: one lies over the other.
    let mut shown = |app: &mut App, wallpaper: Wallpaper, now: f64| {
        app.prefs.wallpaper = wallpaper;
        app.draw(Screen::Upper, &mut painter, now);
        let of = |kind| {
            let mut seen = 0.0;
            for scene in painter.scene.iter().chain(painter.leaving.iter().flatten()) {
                let own = if scene.wallpaper == kind { scene.shown } else { 0.0 };
                seen = seen * (1.0 - scene.shown) + own;
            }
            seen
        };
        (of(Wallpaper::Stars), of(Wallpaper::Tiles))
    };
    let near = |(a, b): (f32, f32), (c, d): (f32, f32)| {
        assert!((a - c).abs() < 0.001 && (b - d).abs() < 0.001, "{a} {b} {c} {d}");
    };
    shown(&mut app, Wallpaper::Waves, 1.0);
    shown(&mut app, Wallpaper::Stars, 2.0);
    let (part, _) = shown(&mut app, Wallpaper::Stars, 2.2);
    assert!(part > 0.2 && part < 0.6);
    // Another one is chosen halfway, and nothing jumps.
    near(shown(&mut app, Wallpaper::Tiles, 2.2), (part, 0.0));
    near(shown(&mut app, Wallpaper::Tiles, 3.0), (0.0, 1.0));
    shown(&mut app, Wallpaper::Waves, 4.0);
    let (_, left) = shown(&mut app, Wallpaper::Waves, 4.2);
    near(shown(&mut app, Wallpaper::Tiles, 4.2), (0.0, left));
    near(shown(&mut app, Wallpaper::Tiles, 5.0), (0.0, 1.0));
}

#[test]
fn the_theme_follows_the_hour_and_fades() {
    let prefs = Prefs { nightfall: Some(ThemeName::Dark), ..Prefs::default() };
    let mut app = home(prefs, 3);
    let at = |app: &mut App, minute: u32, now: f64| {
        let status = Status { day: 20_000, minute, ..Status::default() };
        app.set_status(status, Port::default(), now);
        let mut painter = Painter::new(Fonts::new(None));
        app.draw(Screen::Upper, &mut painter, now);
        app.theme()
    };
    let day = at(&mut app, 18 * 60 + 59, 1.0);
    assert_eq!(day.name, ThemeName::Light);
    // Right after the change it looks as before, and then every step is a little darker.
    let mut last = day.panel.luminance();
    for step in 0..=10 {
        let now = at(&mut app, 19 * 60, 2.0 + 0.06 * f64::from(step)).panel.luminance();
        assert!(now <= last + 0.001 && (step > 0 || now > last - 0.02), "{step}: {last} {now}");
        last = now;
    }
    assert_eq!(at(&mut app, 19 * 60, 3.0).name, ThemeName::Dark);
    assert_eq!(at(&mut app, 6 * 60 + 59, 4.0).name, ThemeName::Dark);
    at(&mut app, 7 * 60, 5.0);
    assert_eq!(at(&mut app, 7 * 60, 6.0).panel, day.panel);
}

#[test]
fn stamps_come_between_games_and_stay() {
    let mut app = home(Prefs::default(), 20);
    let kept = |app: &App, key: &str| {
        app.prefs.stamps.as_ref().and_then(|kept| kept.get(key)).copied().unwrap_or(0)
    };
    app.tick(1.0);
    assert_eq!(app.prefs.stamps, None, "nobody did anything yet");
    let ids: Vec<String> = app.games().iter().map(|game| game.id.clone()).collect();
    // What was there before the book comes in quietly, all at once.
    app.prefs.play_seconds = ids[..3].iter().map(|id| (id.clone(), 4000)).collect();
    app.set_games(app.scanned().to_vec(), 2.0);
    app.take_effects();
    app.tick(2.1);
    assert_eq!((kept(&app, "hours"), kept(&app, "games")), (1, 1));
    let effects = app.take_effects();
    assert!(effects.contains(&Effect::SavePrefs));
    assert!(!effects.iter().any(|effect| matches!(effect, Effect::Sound(..))), "{effects:?}");
    // A new one is worth a sound, but not while a page is open.
    app.prefs.favorites = ids[..2].iter().cloned().collect();
    press(&mut app, Button::A, 3.0);
    app.tick(4.0);
    press(&mut app, Button::L3, 5.0);
    assert_eq!(app.panel(), Panel::About);
    let place = app.game().map(|game| game.id.clone()).unwrap();
    assert!(!place.is_empty());
    app.prefs.favorites = ids[..3].iter().cloned().collect();
    app.set_games(app.scanned().to_vec(), 5.1);
    app.tick(5.2);
    assert_eq!(kept(&app, "favorites"), 0, "the menu is open");
    press(&mut app, Button::B, 6.0);
    app.tick(6.1);
    assert_eq!(kept(&app, "favorites"), 1);
    // It stays without the favorites, and the file keeps it.
    app.prefs.favorites.clear();
    app.set_games(app.scanned().to_vec(), 7.0);
    app.tick(7.1);
    let prefs = Prefs::parse(&serde_json::to_string(&app.prefs).unwrap()).unwrap();
    assert_eq!(prefs.stamps, app.prefs.stamps);
    assert_eq!(kept(&app, "favorites"), 1);
}

/// The settings, open at the last group.
fn developer(prefs: Prefs) -> App {
    let mut app = home(prefs, 40);
    room(&mut app, SETTINGS, 1.0);
    press(&mut app, Button::L1, 1.2);
    app
}

/// Goes on in small steps, so that everything on the way happens.
fn pass_time(app: &mut App, from: f64, to: f64) {
    let steps = ((to - from) / 0.05) as usize;
    (1..=steps).for_each(|i| app.tick(from + i as f64 * 0.05));
}

#[test]
fn every_machine_can_be_watched_without_starting_a_game() {
    let mut app = developer(Prefs { waves: false, ..Prefs::default() });
    let mut systems: Vec<&str> = app.games().iter().map(|game| game.system.as_str()).collect();
    systems.sort_unstable();
    systems.dedup();
    let count = systems.len();
    assert!(count > 1);
    press(&mut app, Button::Down, 1.3);
    press(&mut app, Button::A, 1.4);
    assert!(matches!(app.view(), View::Ritual { .. }));
    let mut effects = app.take_effects();
    let first = app.game().map(|game| game.id.clone());
    pass_time(&mut app, 1.4, 4.0);
    assert!(matches!(app.view(), View::Ritual { .. }));
    assert_ne!(app.game().map(|game| game.id.clone()), first, "the next one follows");
    pass_time(&mut app, 4.0, 4.0 + 2.5 * count as f64);
    assert_eq!(app.view(), View::Tab(Tab::Settings));
    assert_eq!(app.settings_tab(), 5);
    effects.extend(app.take_effects());
    assert!(!effects.iter().any(|e| matches!(e, Effect::Launch { .. } | Effect::Check { .. })));
    assert!(app.prefs.session.is_none() && app.prefs.recent.is_empty());
}

#[test]
fn b_and_home_end_the_machines() {
    for home in [false, true] {
        let mut app = developer(Prefs::default());
        press(&mut app, Button::Down, 1.3);
        press(&mut app, Button::A, 1.4);
        pass_time(&mut app, 1.4, 1.8);
        // Any other button only goes on to the next one.
        press(&mut app, Button::A, 1.9);
        assert!(matches!(app.view(), View::Ritual { .. }));
        if home {
            app.home(2.0);
            assert_eq!(app.view(), View::Tab(Tab::Home));
        } else {
            press(&mut app, Button::B, 2.0);
            assert_eq!(app.view(), View::Tab(Tab::Settings));
        }
        let view = app.view();
        pass_time(&mut app, 2.0, 6.0);
        assert_eq!(app.view(), view);
    }
}

#[test]
fn the_machines_stop_when_nobody_sees_them() {
    let steps: [fn(&mut App); 3] =
        [App::behind, |app| app.sleep(true, 2.0), |app| app.rebuilt(2.0)];
    for step in steps {
        let mut app = developer(Prefs::default());
        press(&mut app, Button::Down, 1.3);
        press(&mut app, Button::A, 1.4);
        pass_time(&mut app, 1.4, 1.8);
        step(&mut app);
        assert_eq!(app.view(), View::Tab(Tab::Settings));
    }
}

#[test]
fn full_speed_lasts_as_long_as_it_was_chosen() {
    let mut app = developer(Prefs::default());
    app.hertz = [120.0, 120.0];
    let quick = |app: &App, now: f64| app.next_frame(Screen::Upper, now) == Some(now);
    assert!(quick(&app, 50.0) && !quick(&app, 70.0));
    app.prefs.full_speed = 0;
    assert!(quick(&app, 5000.0));
    app.prefs.full_speed = 10;
    assert!(quick(&app, 9.0) && !quick(&app, 20.0));
}

/// Lets time pass until then, as if a screen drew every tenth of a second.
fn left_alone(app: &mut App, from: f64, to: f64) {
    for step in 0..=((to - from) * 10.0) as u32 {
        app.tick(from + f64::from(step) / 10.0);
    }
}

/// Whether the page is gone and only games are there, on black.
fn is_saver(app: &mut App, now: f64) -> bool {
    let mut p = Painter::new(Fonts::new(None));
    app.draw(Screen::Upper, &mut p, now);
    p.scene.is_none() && p.sprites.first().is_some_and(|s| s.top == [0.0, 0.0, 0.0, 1.0])
}

#[test]
fn the_screensaver_comes_only_when_it_is_wanted_and_its_first_press_does_nothing_else() {
    // Off at first.
    let mut app = home(Prefs::default(), 20);
    left_alone(&mut app, 1000.0, 1400.0);
    assert!(!is_saver(&mut app, 1400.0));
    // Android's clock is far along when Cartigan starts, and that isn't a long rest.
    let mut app = home(Prefs { saver: 60, ..Prefs::default() }, 20);
    app.hertz = [120.0; 2];
    left_alone(&mut app, 1000.0, 1059.0);
    assert!(!is_saver(&mut app, 1059.0));
    left_alone(&mut app, 1059.0, 1062.0);
    assert!(is_saver(&mut app, 1062.0));
    for screen in [Screen::Upper, Screen::Lower] {
        let next = app.next_frame(screen, 1062.0).unwrap();
        assert!(next - 1062.0 <= 0.02, "it moves");
    }
    let view = app.view();
    press(&mut app, Button::A, 1062.0);
    assert_eq!(app.view(), view, "the first press only ends it");
    left_alone(&mut app, 1062.1, 1063.0);
    assert!(!is_saver(&mut app, 1063.0));
    press(&mut app, Button::A, 1063.0);
    assert_ne!(app.view(), view);
    // A finger, and the stick, end it in the same way.
    left_alone(&mut app, 1063.1, 1125.0);
    assert!(is_saver(&mut app, 1125.0));
    let view = app.view();
    app.touch(Screen::Lower, Touch::Down, 500.0, 400.0, 1125.0);
    app.touch(Screen::Lower, Touch::Up, 500.0, 400.0, 1125.05);
    app.tick(1126.0);
    assert!(!is_saver(&mut app, 1126.0) && app.view() == view);
    left_alone(&mut app, 1126.0, 1188.0);
    assert!(is_saver(&mut app, 1188.0));
    app.stick(1.0, 0.0, 1188.0);
    app.tick(1189.0);
    assert!(!is_saver(&mut app, 1189.0));
}

#[test]
fn the_screensaver_starts_on_the_page_with_screenshots_too() {
    let mut app = home(Prefs { saver: 60, ..Prefs::default() }, 20);
    room(&mut app, GALLERY, 1.0);
    assert_eq!(app.panel(), Panel::Gallery);
    left_alone(&mut app, 2.0, 65.0);
    assert!(is_saver(&mut app, 65.0));
}

#[test]
fn a_still_page_wakes_up_for_the_screensaver() {
    let prefs = Prefs { saver: 60, waves: false, motion: Motion::Still, ..Prefs::default() };
    let mut app = home(prefs, 20);
    let mut now = 1.0;
    app.tick(now);
    for _ in 0..2000 {
        let next = app.next_frame(Screen::Lower, now).expect("something is still to come");
        now = next.max(now + 1.0 / 120.0);
        app.tick(now);
        if now > 63.0 {
            break;
        }
    }
    assert!(is_saver(&mut app, now), "at {now}");
}

#[test]
fn the_screensaver_leaves_a_running_game_and_calm_eyes_alone() {
    let mut app = app(Prefs { saver: 60, ..Prefs::default() }, 20);
    app.tick(1.0);
    press(&mut app, Button::A, 1.0);
    app.tick(2.0);
    launches(&mut app, 2.0);
    pass_time(&mut app, 2.0, 12.0);
    assert_eq!(app.view(), View::Playing);
    left_alone(&mut app, 12.0, 200.0);
    assert!(!is_saver(&mut app, 200.0));
    let mut app = home(Prefs { saver: 60, reduced_motion: true, ..Prefs::default() }, 20);
    left_alone(&mut app, 0.0, 200.0);
    assert!(!is_saver(&mut app, 200.0));
}

#[test]
fn a_switch_feels_and_sounds_different_for_on_and_off() {
    let mut app = developer(Prefs { volume: 3, ..Prefs::default() });
    let sounds = |effects: &[Effect]| -> Vec<Sound> {
        let own = |e: &Effect| if let Effect::Sound(sound, _) = e { Some(*sound) } else { None };
        effects.iter().filter_map(own).collect()
    };
    for (now, on) in [(1.4, true), (1.8, false), (2.2, true)] {
        app.take_effects();
        press(&mut app, Button::A, now);
        assert_eq!(app.prefs.show_rate, on);
        let effects = app.take_effects();
        let own = if on { Sound::On } else { Sound::Off };
        assert_eq!(sounds(&effects), [own]);
        let felt = effects.iter().filter(|e| matches!(e, Effect::Haptic(_))).count();
        assert_eq!(felt, 1);
    }
    assert_ne!(Feel::new(Sound::On, false), Feel::new(Sound::Off, false));
    // Something that is no switch sounds as before.
    for step in 0..3 {
        press(&mut app, Button::Down, 3.0 + f64::from(step) * 0.2);
    }
    app.take_effects();
    let before = app.prefs.full_speed;
    press(&mut app, Button::A, 4.0);
    assert_ne!(app.prefs.full_speed, before);
    assert_eq!(sounds(&app.take_effects()).len(), 1);
}

#[test]
fn the_machine_that_missed_the_most_is_named() {
    let mut app = developer(Prefs { waves: false, ..Prefs::default() });
    press(&mut app, Button::Down, 1.3);
    press(&mut app, Button::A, 1.4);
    // The second machine is the only one that misses something.
    let mut systems = vec![app.game().expect("a game").system.clone()];
    let mut now = 1.4;
    while matches!(app.view(), View::Ritual { .. }) {
        now += 0.05;
        app.tick(now);
        let late = u32::from(systems.len() == 2);
        for all in &mut app.totals {
            *all = (all.0 + 6, all.1 + late);
        }
        if let (View::Ritual { .. }, Some(game)) = (app.view(), app.game()) {
            if systems.last() != Some(&game.system) {
                systems.push(game.system.clone());
            }
        }
    }
    let said = app.toast().expect("a result");
    assert!(said.contains(&format!("Most missed: {},", systems[1])), "{said}");
}

#[test]
fn the_quick_menu_draws_until_its_mark_has_moved() {
    let mut app = home(Prefs { waves: false, ..Prefs::default() }, 20);
    app.set_ayn(true, 1.0);
    app.ayn(1.0);
    pass_time(&mut app, 1.0, 9.0);
    press(&mut app, Button::Down, 9.0);
    app.tick(9.001);
    let screens = [Screen::Upper, Screen::Lower];
    assert!(screens.iter().any(|screen| app.next_frame(*screen, 9.1).is_some()));
    pass_time(&mut app, 9.0, 11.0);
}

/// Opens the page for a report of an issue from the settings.
fn issue(app: &mut App, now: f64) {
    press(app, Button::Start, now);
    assert_eq!(app.view(), View::Tab(Tab::Settings));
    for _ in 0..2 {
        press(app, Button::L1, now);
    }
    for _ in 0..12 {
        press(app, Button::Down, now);
    }
    press(app, Button::A, now);
    assert_eq!(app.panel(), Panel::Menu(Menu::Issue));
}

/// Draws both halves, so whatever is on them can be read.
fn seen(app: &mut App, now: f64) {
    let mut painter = Painter::new(Fonts::new(None));
    for screen in [Screen::Upper, Screen::Lower] {
        app.draw(screen, &mut painter, now);
    }
}

fn reports(app: &mut App) -> Vec<(String, String)> {
    let effects = app.take_effects().into_iter();
    effects
        .filter_map(|effect| match effect {
            Effect::Issue { title, body } => Some((title, body)),
            _ => None,
        })
        .collect()
}

fn issue_facts() -> cartigan_ui::issue::Facts {
    cartigan_ui::issue::Facts {
        device: "Anbernic RG DS".into(),
        android: "14".into(),
        firmware: "RGDS-1.0".into(),
        screens: "0 type 1 640 by 480 lower".into(),
        problem: "/home/someone/cartigan/rust/cartigan-ui/src/stage.rs:120".into(),
        crash: "IllegalStateException, Surf$Page.load(Surf.java:300)".into(),
        ended: "crash 2 times".into(),
    }
}

#[test]
fn a_report_takes_a_few_presses_and_is_never_sent_unread() {
    use Button::{A, Down, Left, Right, Up};
    let mut app = home(Prefs::default(), 5);
    issue(&mut app, 1.0);
    assert!(app.take_effects().contains(&Effect::IssueFacts));
    app.set_issue_facts(issue_facts(), 1.1);
    // Without what is wrong it goes back up to that row.
    for _ in 0..4 {
        press(&mut app, Down, 2.0);
    }
    press(&mut app, A, 2.0);
    assert!(reports(&mut app).is_empty());
    for _ in 0..3 {
        press(&mut app, Right, 3.0);
    }
    press(&mut app, Down, 3.0);
    press(&mut app, Left, 3.0);
    for _ in 0..3 {
        press(&mut app, Down, 4.0);
    }
    seen(&mut app, 4.0);
    press(&mut app, A, 4.0);
    let all = reports(&mut app);
    let [(title, body)] = &all[..] else { panic!("{all:?}") };
    assert_eq!(title, "Report: The keyboard, everywhere");
    for line in [
        "- **Wrong:** The keyboard",
        "- **How often:** Not said",
        "- **Device:** Anbernic RG DS",
        "- **Screens:** 1920 by 1080 at 60 Hz and 1240 by 1080 at 60 Hz",
        "- **Code stopped:** cartigan-ui/src/stage.rs:120",
        "- **Crashed at:** IllegalStateException, Surf.Page.load(Surf.java:300)",
        "- **Ended itself:** crash 2 times",
    ] {
        assert!(body.contains(line), "{line}\n{body}");
    }
    assert!(!body.contains("someone") && !body.contains("Words"), "{body}");
    // Any other answer has to be on the screen before it can go.
    press(&mut app, Up, 5.0);
    assert!(reports(&mut app).is_empty());
}

#[test]
fn a_finger_reads_the_report_before_github_opens() {
    let mut app = home(Prefs::default(), 5);
    issue(&mut app, 1.0);
    app.take_effects();
    press(&mut app, Button::A, 1.0);
    // The last row, by touch: the first tap shows the text, the second one opens GitHub.
    let mut painter = Painter::new(Fonts::new(None));
    app.draw(Screen::Lower, &mut painter, 2.0);
    let found = (0..1080).step_by(8).rev().find(|y| {
        tap(&mut app, 620.0, *y as f32, 3.0);
        app.toast().is_some_and(|text| text.starts_with("Read it first"))
    });
    let y = found.expect("the last row can be tapped") as f32;
    tap(&mut app, 620.0, y, 3.1);
    assert!(reports(&mut app).is_empty(), "nothing was drawn yet");
    seen(&mut app, 3.2);
    tap(&mut app, 620.0, y, 4.0);
    assert_eq!(reports(&mut app).len(), 1);
}

#[test]
fn on_a_small_screen_the_report_takes_the_room_of_the_menu() {
    for (w, h) in [(640.0, 480.0), (1280.0, 960.0), (1240.0, 1080.0), (720.0, 720.0)] {
        let mut app = home(Prefs::default(), 5);
        app.stand_alone(Some((w, h)));
        issue(&mut app, 1.0);
        app.take_effects();
        press(&mut app, Button::A, 1.0);
        let now = run(&mut app, 1.0, 1.0);
        let half = app.halves(now).expect("halves")[1];
        // Where the text is once the last row is chosen, there is no row to press. The row is below.
        let [text, row] = [0.6, 0.9].map(|down| (half.center().0, half.y + down * half.h));
        (0..4).for_each(|_| press(&mut app, Button::Down, now));
        let now = run(&mut app, now, 1.0);
        seen(&mut app, now);
        tap_alone(&mut app, text, now);
        assert!(reports(&mut app).is_empty());
        tap_alone(&mut app, row, now + 0.2);
        assert_eq!(reports(&mut app).len(), 1, "{w} x {h}");
        // The row before it brings the menu back, with its other rows where the text was.
        press(&mut app, Button::Up, now + 0.4);
        let now = run(&mut app, now + 0.4, 1.0);
        tap_alone(&mut app, text, now);
        assert_eq!(app.panel(), Panel::Menu(Menu::Issue));
        press(&mut app, Button::B, now);
        assert_eq!(app.panel(), Panel::Closed);
    }
}

#[test]
fn a_report_names_no_game_and_fits_into_an_address() {
    let mut prefs = Prefs { recent: vec!["id-1".into()], ..Prefs::default() };
    prefs.nickname = "Nobody".into();
    let mut app = home(prefs, 5);
    let long = "\u{ffff}é".repeat(300);
    let facts = cartigan_ui::issue::Facts {
        device: long.clone(),
        android: long.clone(),
        firmware: long.clone(),
        screens: long.clone(),
        problem: long.clone(),
        crash: long.clone(),
        ended: long,
    };
    app.chip = "é".repeat(300);
    app.set_issue_facts(facts, 0.5);
    issue(&mut app, 1.0);
    app.take_effects();
    for _ in 0..5 {
        press(&mut app, Button::Right, 1.0);
    }
    for _ in 0..3 {
        press(&mut app, Button::Down, 1.0);
    }
    press(&mut app, Button::A, 1.0);
    assert_eq!(app.panel(), Panel::Name);
    for _ in 0..400 {
        app.type_char('語', 2.0);
    }
    press(&mut app, Button::Start, 3.0);
    assert_eq!(app.panel(), Panel::Menu(Menu::Issue));
    press(&mut app, Button::Down, 4.0);
    seen(&mut app, 4.0);
    press(&mut app, Button::A, 4.0);
    let all = reports(&mut app);
    let [(title, body)] = &all[..] else { panic!("{all:?}") };
    assert_eq!(title, "Report: Starting a game");
    assert!(body.contains("- **Last game:** PS1, opens with"), "{body}");
    assert!(!body.contains("Game 001") && !body.contains("id-1") && !body.contains("Nobody"));
    // GitHub takes addresses up to about 8,000 letters.
    let encoded = |text: &str| -> usize {
        text.bytes().map(|b| if b.is_ascii_alphanumeric() { 1 } else { 3 }).sum()
    };
    let length = encoded(title) + encoded(body);
    assert!(length < 7_500, "{length}");
}

#[test]
fn a_report_that_changed_since_it_was_read_shows_again_first() {
    let mut app = home(Prefs::default(), 5);
    issue(&mut app, 1.0);
    press(&mut app, Button::Right, 1.0);
    (0..4).for_each(|_| press(&mut app, Button::Down, 1.0));
    app.take_effects();
    // Android's part comes when the text is on the screen already.
    seen(&mut app, 1.9);
    app.set_issue_facts(issue_facts(), 2.0);
    press(&mut app, Button::A, 2.1);
    assert!(reports(&mut app).is_empty());
    seen(&mut app, 2.2);
    press(&mut app, Button::A, 3.0);
    let all = reports(&mut app);
    assert!(all[0].1.contains("Anbernic RG DS"), "{all:?}");
    // One that was read some time ago is read again after the page opened once more.
    press(&mut app, Button::B, 4.0);
    press(&mut app, Button::A, 5.0);
    assert_eq!(app.panel(), Panel::Menu(Menu::Issue));
    press(&mut app, Button::Right, 5.0);
    let mut painter = Painter::new(Fonts::new(None));
    app.draw(Screen::Lower, &mut painter, 6.0);
    app.take_effects();
    let last = (0..1080).step_by(8).rev().find(|y| {
        tap(&mut app, 620.0, *y as f32, 6.0);
        app.toast().is_some_and(|text| text.starts_with("Read it first"))
            || !reports(&mut app).is_empty()
    });
    assert!(last.is_some() && reports(&mut app).is_empty());
}

/// Two screens with a report that has an answer. Returns where the last row is.
fn report_by_touch(app: &mut App) -> f32 {
    issue(app, 1.0);
    press(app, Button::Right, 1.0);
    seen(app, 1.5);
    let found = (0..1080).step_by(8).rev().find(|y| {
        tap(app, 620.0, *y as f32, 2.0);
        app.toast().is_some_and(|text| text.starts_with("Read it first"))
    });
    found.expect("the last row can be tapped") as f32
}

#[test]
fn a_report_behind_another_app_shows_where_the_buttons_are() {
    let mut app = home(Prefs::default(), 5);
    let y = report_by_touch(&mut app);
    seen(&mut app, 2.1);
    // Another app covers the upper screen now, also if it is GitHub after a first report.
    app.behind();
    app.take_effects();
    let mut painter = Painter::new(Fonts::new(None));
    app.draw(Screen::Upper, &mut painter, 3.0);
    tap(&mut app, 620.0, 1000.0, 3.1);
    assert!(reports(&mut app).is_empty(), "nobody can read what is behind it");
    assert!(app.toast().is_some_and(|text| text.starts_with("Read it first")), "the same row");
    // The lower screen has the text, and a finger on that does nothing.
    app.draw(Screen::Lower, &mut painter, 3.2);
    tap(&mut app, 620.0, 300.0, 3.3);
    assert!(reports(&mut app).is_empty() && app.panel() == Panel::Menu(Menu::Issue));
    tap(&mut app, 620.0, 1000.0, 3.4);
    assert_eq!(reports(&mut app).len(), 1);
    // With the upper screen back, the menu is whole again.
    app.returned(5.0);
    seen(&mut app, 5.1);
    tap(&mut app, 620.0, y, 5.2);
    assert_eq!(reports(&mut app).len(), 1);
}

#[test]
fn a_report_comes_to_the_buttons_if_the_upper_screen_never_shows_it() {
    // Another app can stand there without a word to Cartigan. Then only the lower one is drawn.
    let mut app = home(Prefs::default(), 5);
    let y = report_by_touch(&mut app);
    let mut painter = Painter::new(Fonts::new(None));
    app.draw(Screen::Lower, &mut painter, 3.0);
    tap(&mut app, 620.0, y, 3.5);
    assert!(reports(&mut app).is_empty());
    app.draw(Screen::Lower, &mut painter, 3.6);
    tap(&mut app, 620.0, 1000.0, 4.0);
    assert_eq!(reports(&mut app).len(), 1);
}

#[test]
fn all_answers_are_back_after_the_report_had_the_screen() {
    for (w, h) in [(1920.0, 1080.0), (1280.0, 960.0), (640.0, 480.0), (1080.0, 2400.0)] {
        let mut app = home(Prefs::default(), 5);
        app.stand_alone(Some((w, h)));
        issue(&mut app, 1.0);
        press(&mut app, Button::Right, 1.0);
        let now = run(&mut app, 1.0, 1.0);
        let half = app.halves(now).expect("halves")[1];
        let menu = |app: &mut App, now: f64| {
            let mut painter = Painter::new(Fonts::new(None));
            app.draw(Screen::Lower, &mut painter, now);
            painter.quads.clone()
        };
        (0..3).for_each(|_| press(&mut app, Button::Down, now));
        let now = run(&mut app, now, 1.0);
        let before = menu(&mut app, now);
        press(&mut app, Button::Down, now);
        let now = run(&mut app, now, 1.0);
        press(&mut app, Button::Up, now);
        let now = run(&mut app, now, 1.0);
        assert_eq!(app.halves(now).expect("halves")[1], half);
        assert!(menu(&mut app, now) == before, "{w} x {h}");
    }
}

#[test]
fn words_on_a_quiet_page_rest_on_their_pixels_and_ask_for_no_frame() {
    let rooms =
        [&[][..], &[Button::A], &[Button::A, Button::Y], &[Button::X], &[Button::X, Button::A]];
    for face in Face::ALL {
        for steps in rooms {
            let mut app = home(Prefs { face, ..Prefs::default() }, 30);
            app.resize(Screen::Upper, 1920.0, 1080.0);
            app.resize(Screen::Lower, 1240.0, 1080.0);
            let mut now = run(&mut app, 0.0, 2.0);
            for button in steps {
                press(&mut app, *button, now);
                now = run(&mut app, now, 6.0);
            }
            for screen in [Screen::Upper, Screen::Lower] {
                let mut p = Painter::new(Fonts::new(None));
                // Everything that comes with the page has come by then.
                for frame in 0..180 {
                    app.draw(screen, &mut p, now + f64::from(frame) / 60.0);
                    assert!(frame < 168 || !p.drifts(), "{face:?} {steps:?} {screen:?}");
                }
            }
        }
    }
}

#[test]
fn holding_select_swaps_the_screens_and_a_short_press_still_opens_the_apps() {
    let mut app = home(Prefs::default(), 3);
    app.take_effects();
    app.button(Button::Select, 10.0);
    for frame in 0..=90 {
        app.tick(10.0 + frame as f64 / 120.0);
    }
    app.button_up(Button::Select, 10.8);
    assert!(app.prefs.swap_screens, "held long enough");
    assert_eq!(app.view(), View::Tab(Tab::Home), "the apps stay closed");
    assert_eq!(app.toast(), Some("Screens swapped. Hold Select to swap them back."));
    assert!(app.take_effects().iter().any(|effect| matches!(effect, Effect::SavePrefs)));
    app.button(Button::Select, 20.0);
    app.tick(20.1);
    app.button_up(Button::Select, 20.1);
    assert!(app.prefs.swap_screens, "a short press doesn't swap");
    assert_eq!(app.view(), View::Tab(Tab::Apps));
}

#[test]
fn r3_takes_the_controller_to_the_upper_screen_and_b_brings_it_back() {
    let mut app = home(Prefs::default(), 9);
    let rows = app.prefs.folder_rows;
    press(&mut app, Button::R3, 10.0);
    assert!(app.upper_focused());
    assert_eq!(app.prefs.folder_rows, rows, "R3 no longer changes the size");
    press(&mut app, Button::Right, 10.2);
    press(&mut app, Button::Left, 10.4);
    assert!(app.upper_focused(), "the pad turns the piece");
    press(&mut app, Button::B, 10.6);
    assert!(!app.upper_focused());
    assert_eq!(app.view(), View::Tab(Tab::Home), "B only came back down");
    press(&mut app, Button::R3, 11.0);
    press(&mut app, Button::Down, 11.2);
    assert!(!app.upper_focused());
}

#[test]
fn r3_still_gives_a_letter_its_accent_while_typing() {
    let mut app = home(Prefs::default(), 20);
    room(&mut app, SEARCH, 1.0);
    write(&mut app, "cafe", 2.0);
    app.button(Button::R3, 3.0);
    assert!(!app.upper_focused());
    assert!(app.query.starts_with("caf") && app.query != "cafe", "got {}", app.query);
}
#[test]
fn up_past_the_top_row_goes_to_the_upper_screen_and_a_opens_the_page_about_it() {
    let mut app = home(Prefs::default(), 9);
    for at in 0..4 {
        press(&mut app, Button::Up, 10.0 + f64::from(at) * 0.2);
    }
    assert!(app.upper_focused());
    press(&mut app, Button::A, 12.0);
    assert!(!app.upper_focused());
    assert_eq!(app.panel(), Panel::About);
}

#[test]
fn another_button_on_the_upper_screen_comes_back_and_does_what_it_does_below() {
    let mut app = home(Prefs::default(), 9);
    press(&mut app, Button::R3, 10.0);
    press(&mut app, Button::Start, 10.2);
    assert!(!app.upper_focused());
    assert_eq!(app.view(), View::Tab(Tab::Settings));
}

#[test]
fn the_size_of_a_page_is_in_the_menu() {
    let mut app = home(Prefs::default(), 9);
    let rows = app.prefs.folder_rows;
    size_from_menu(&mut app, 10.0);
    assert_ne!(app.prefs.folder_rows, rows);
}

/// Size, the last one below the rooms in the menu.
fn size_from_menu(app: &mut App, now: f64) {
    if app.view() == View::Tab(Tab::Collection) {
        app.open_hub(now);
    } else {
        press(app, Button::X, now);
    }
    (0..3).for_each(|_| press(app, Button::Down, now));
    // Size is always last, however many come before it, and the end of the row holds.
    (0..6).for_each(|_| press(app, Button::Right, now));
    press(app, Button::A, now);
}

#[test]
fn x_on_a_game_in_a_folder_toggles_its_favorite_without_opening_the_menu() {
    let mut app = home(Prefs::default(), 20);
    press(&mut app, Button::A, 1.0);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    press(&mut app, Button::Right, 2.0);
    let id = app.game().expect("a game").id.clone();
    assert!(!app.is_favorite(&id));
    app.take_effects();

    press(&mut app, Button::X, 3.0);
    assert!(app.is_favorite(&id));
    assert_eq!(app.prefs.favorites.iter().collect::<Vec<_>>(), [&id]);
    let effects = app.take_effects();
    assert!(effects.iter().any(|e| matches!(e, Effect::Sound(Sound::Favorite, _))));
    assert!(effects.iter().any(|e| matches!(e, Effect::Haptic(feel) if !feel.0.is_empty())));
    assert_eq!(app.panel(), Panel::Closed);
    assert_eq!(app.view(), View::Tab(Tab::Collection));
    assert_eq!(app.game().map(|game| game.id.as_str()), Some(id.as_str()));

    press(&mut app, Button::X, 4.0);
    assert!(!app.is_favorite(&id));
    assert!(app.prefs.favorites.is_empty());
    let effects = app.take_effects();
    assert!(effects.iter().any(|e| matches!(e, Effect::Sound(Sound::Toggle, _))));
    assert_eq!(app.panel(), Panel::Closed);
    assert_eq!(app.view(), View::Tab(Tab::Collection));

    // Outside the folder X still opens the menu.
    press(&mut app, Button::B, 5.0);
    assert_eq!(app.view(), View::Tab(Tab::Home));
    press(&mut app, Button::X, 6.0);
    assert_eq!(app.panel(), Panel::Hub);
}

#[test]
fn x_in_a_folder_favorites_merged_copies_together_and_separate_copies_alone() {
    for merged in [true, false] {
        let copy = |id: &str, tree: &str, title: &str| Game {
            id: id.into(),
            title: title.into(),
            system: "SNES".into(),
            uri: format!("content://a/tree/{tree}/document/{id}"),
            path: format!("ROMs/snes/{title}.sfc"),
            ..Game::default()
        };
        let prefs = Prefs { merge_folders: merged, ..Prefs::default() };
        let mut app = App::new(prefs, Fonts::new(None));
        app.set_games(
            vec![
                copy("a", "primary%3AROMs", "Far Shore"),
                copy("c", "1234-ABCD%3AGames", "Far Shore"),
                copy("d", "1234-ABCD%3AGames", "Low Tide"),
            ],
            0.0,
        );
        press(&mut app, Button::A, 1.0);
        assert_eq!(app.view(), View::Tab(Tab::Collection));
        assert_eq!(app.shown_count(), if merged { 2 } else { 3 });
        let seek = |app: &mut App, id: &str, time: &mut f64| {
            for _ in 0..6 {
                if app.game().is_some_and(|game| game.id == id) {
                    return;
                }
                *time += 0.5;
                press(app, Button::Right, *time);
            }
            panic!("{id} is not in the folder");
        };
        let mut time = 2.0;
        seek(&mut app, "a", &mut time);
        time += 0.5;
        press(&mut app, Button::X, time);
        assert!(app.is_favorite("a"));
        assert_eq!(app.is_favorite("c"), merged);
        assert!(!app.is_favorite("d"));
        assert_eq!(app.panel(), Panel::Closed);
        time += 0.5;
        press(&mut app, Button::X, time);
        assert!(!app.is_favorite("a") && !app.is_favorite("c"));

        if !merged {
            time += 0.5;
            press(&mut app, Button::X, time);
            seek(&mut app, "c", &mut time);
            time += 0.5;
            press(&mut app, Button::X, time);
            assert!(app.is_favorite("a") && app.is_favorite("c"));
            time += 0.5;
            press(&mut app, Button::X, time);
            assert!(app.is_favorite("a") && !app.is_favorite("c"));
        }
    }
}

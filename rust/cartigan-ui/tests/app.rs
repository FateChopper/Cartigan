//! Drives the whole interface the way a player does, without a screen.

use cartigan_core::game::Game;
use cartigan_ui::app::{LibraryState, Tab, View};
use cartigan_ui::audio::{Sound, render};
use cartigan_ui::prefs::{Prefs, Ritual, Session};
use cartigan_ui::text::Fonts;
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

fn app(prefs: Prefs, count: usize) -> App {
    let mut app = App::new(prefs, Fonts::new(None));
    let players = ["com.retroarch.aarch64", "org.azahar_emu.azahar", "dev.eden.eden_emulator"];
    app.set_apps(players.map(|p| AppEntry { package: p.into(), label: p.into() }).into());
    app.set_games((0..count).map(game).collect(), 0.0);
    app
}

fn press(app: &mut App, button: Button, now: f64) {
    app.button(button, now);
    app.button_up(button, now);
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
    press(&mut app, Button::R1, 22.0);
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
    app.launch_failed(launch, "Refused", 25.2);
    assert_eq!((app.view(), inserted(&app)), (View::Tab(Tab::Collection), Some("id-0")));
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
    assert_eq!((app.view(), inserted(&app)), (View::Tab(Tab::Collection), None));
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
    // The first page starts with the game itself, and A goes straight back in.
    assert_eq!(app.game_name(), "Game 000");
    press(&mut app, Button::A, 22.0);
    assert_eq!(launches(&mut app, 34.0), [("uri-0".to_owned(), true)]);
    // Another game takes its place.
    app.home(30.0);
    press(&mut app, Button::B, 31.0);
    press(&mut app, Button::R1, 32.0);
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
fn home_opens_on_recent_games_and_then_favorites() {
    let prefs = Prefs {
        recent: vec!["id-7".into(), "id-2".into()],
        favorites: ["id-1", "id-2", "id-9"].map(String::from).into(),
        ..Prefs::default()
    };
    let mut app = app(prefs, 20);
    let mut seen = vec![app.game_name().to_owned()];
    for step in 1..4 {
        press(&mut app, Button::Right, f64::from(step));
        seen.push(app.game_name().to_owned());
    }
    assert_eq!(seen, ["Game 007", "Game 002", "Game 001", "Game 009"]);
    assert_eq!(app.shown_count(), 4);
    press(&mut app, Button::R1, 5.0);
    assert_eq!(app.shown_count(), 20);
    app.home(6.0);
    assert_eq!((app.shown_count(), app.game_name()), (4, "Game 007"));
}

#[test]
fn a_rescan_keeps_the_selected_game() {
    let mut app = app(Prefs::default(), 20);
    for step in 0..7 {
        press(&mut app, Button::Right, f64::from(step));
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
    press(&mut app, Button::Start, 61.0);
    press(&mut app, Button::Down, 62.0);
    press(&mut app, Button::Down, 63.0);
    let columns = app.prefs.columns;
    press(&mut app, Button::Right, 64.0);
    assert_ne!(app.prefs.columns, columns);
    press(&mut app, Button::B, 65.0);
    assert_eq!(app.game_name(), "Game 060");
}

#[test]
fn a_still_screen_asks_for_no_frames() {
    let mut app = app(Prefs::default(), 40);
    let mut painter = Painter::new(Fonts::new(None));
    press(&mut app, Button::Right, 1.0);
    let now = run(&mut app, 1.0, 12.0);
    for screen in [Screen::Upper, Screen::Lower] {
        app.draw(screen, &mut painter, now);
        assert_eq!(app.next_frame(screen, now), None);
    }
    // The clock on the Now Playing panel moves once a second, and once a minute when dimmed.
    app.prefs.ritual = Ritual::Off;
    press(&mut app, Button::A, now);
    assert_eq!(launches(&mut app, now).len(), 1);
    let wait = |app: &App, now: f64| app.next_frame(Screen::Lower, now).unwrap() - now;
    assert!(wait(&app, now + 2.0) > 0.4);
    assert!(wait(&app, now + 30.0) > 20.0);
}

#[test]
fn touch_acts_on_release_and_not_after_a_drag() {
    let mut app = app(Prefs { ritual: Ritual::Off, ..Prefs::default() }, 60);
    // The second game of the first row.
    let (x, y) = (460.0, 240.0);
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
    assert_eq!(app.dim(30.0), 1.0);
    app.touch(Screen::Lower, Touch::Down, 1100.0, 980.0, 30.0);
    app.touch(Screen::Lower, Touch::Up, 1100.0, 980.0, 30.1);
    assert_eq!(app.view(), View::Playing);
    assert_eq!(app.dim(30.2), 0.0);
}

#[test]
fn sounds_are_short_clean_and_follow_the_volume() {
    for sound in Sound::ALL {
        let samples = render(sound);
        assert!((400..70_000).contains(&samples.len()), "{sound:?} {}", samples.len());
        assert!(samples.iter().any(|v| v.abs() > 1500), "{sound:?} is silent");
        // It ends quietly, so stopping doesn't click.
        assert!(samples[samples.len() - 40..].iter().all(|v| v.abs() < 900), "{sound:?}");
    }
    let mut app = app(Prefs { volume: 0, ..Prefs::default() }, 20);
    press(&mut app, Button::Right, 1.0);
    assert!(!app.take_effects().iter().any(|e| matches!(e, Effect::Sound(..))));
}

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
        app.library = [LibraryState::Missing, LibraryState::Ready][random(2)];
        let (mut now, mut last) = (1.0, 0);
        for step in 0..250 {
            now += [0.0, 0.004, 0.1, 0.9, 12.0][random(5)];
            let screen = [Screen::Upper, Screen::Lower][random(2)];
            let (x, y) = (random(1920) as f32, random(1080) as f32);
            match random(27) {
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
                _ => app.checked(last, (random(3) == 0).then_some("No"), now),
            }
            app.tick(now);
            for request in std::iter::from_fn(|| app.art.next_request()).collect::<Vec<_>>() {
                app.art.put(request.key, None);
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

//! Several games can wait in their emulators, and the player can switch among them.

use cartigan_core::game::Game;
use cartigan_ui::app::{Tab, View};
use cartigan_ui::prefs::{Prefs, Ritual};
use cartigan_ui::text::Fonts;
use cartigan_ui::{App, AppEntry, Button, Effect};

const SYSTEMS: [&str; 6] = ["SNES", "PS1", "3DS", "GBA", "Switch", "NES"];

fn game(i: usize) -> Game {
    Game {
        id: format!("id-{i}"),
        title: format!("Game {i:03}"),
        system: SYSTEMS[i % SYSTEMS.len()].into(),
        uri: format!("uri-{i}"),
        ..Game::default()
    }
}

fn app() -> App {
    let mut app = App::new(Prefs { ritual: Ritual::Off, ..Prefs::default() }, Fonts::new(None));
    let players = [
        "com.retroarch.aarch64",
        "com.github.stenzek.duckstation",
        "org.azahar_emu.azahar",
        "dev.eden.eden_emulator",
    ];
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
    app.set_games((0..12).map(game).collect(), 0.0);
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

fn play_selected(app: &mut App, now: f64) {
    press(app, Button::A, now);
    if app.toast().is_some_and(|text| text.contains("Play again")) {
        press(app, Button::A, now + 0.4);
    }
    let started = launches(app, now + 0.5);
    assert_eq!(started.len(), 1, "the chosen game starts");
}

fn browse(app: &mut App, now: f64) {
    app.home(now);
    press(app, Button::B, now + 0.2);
}

fn browse_from_home(app: &mut App, now: f64) {
    press(app, Button::B, now);
    if app.view() == View::Tab(Tab::Home) {
        press(app, Button::A, now + 0.1);
    }
}

fn select(app: &mut App, index: usize, now: f64) {
    let want = format!("id-{index}");
    for _ in 0..24 {
        let Some(here) =
            app.game().and_then(|game| game.id.strip_prefix("id-")?.parse::<usize>().ok())
        else {
            break;
        };
        if here == index {
            return;
        }
        let button = if here / 4 < index / 4 {
            Button::Down
        } else if here / 4 > index / 4 {
            Button::Up
        } else if here < index {
            Button::Right
        } else {
            Button::Left
        };
        press(app, button, now);
    }
    panic!("could not choose {want}, now on {:?}", app.game().map(|game| game.id.as_str()));
}

fn hold_a(app: &mut App, now: f64) {
    app.button(Button::A, now);
    for frame in 0..=180 {
        app.tick(now + frame as f64 / 120.0);
    }
    app.button_up(Button::A, now + 1.5);
}

fn inserted(app: &App) -> Option<&str> {
    app.prefs.session.as_ref().map(|session| session.id.as_str())
}

#[test]
fn a_second_game_in_another_emulator_leaves_the_first_waiting() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    assert_eq!(inserted(&app), Some("id-2"));
    assert!(app.is_waiting("id-0"), "the SNES game stays in RetroArch");
    assert!(!app.is_waiting("id-2"));
}

#[test]
fn a_on_a_waiting_game_resumes_it_and_parks_the_one_in_the_slot() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    browse(&mut app, 30.0);
    select(&mut app, 0, 31.0);
    press(&mut app, Button::A, 32.0);
    assert_eq!(launches(&mut app, 32.0), [("uri-0".to_owned(), true)]);
    assert_eq!(inserted(&app), Some("id-0"));
    assert!(app.is_waiting("id-2"));
    assert!(!app.is_waiting("id-0"));
}

#[test]
fn holding_a_ejects_the_paused_game_and_leaves_the_others_waiting() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    app.home(30.0);
    hold_a(&mut app, 31.0);
    assert_eq!(app.prefs.session, None);
    assert!(app.is_waiting("id-0"));
    assert!(!app.is_waiting("id-2"));
}

#[test]
fn holding_a_on_a_waiting_game_in_the_folder_closes_it() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    browse(&mut app, 30.0);
    select(&mut app, 0, 31.0);
    hold_a(&mut app, 32.0);
    assert!(!app.is_waiting("id-0"));
    assert_eq!(inserted(&app), Some("id-2"));
    assert!(launches(&mut app, 34.0).is_empty());
}

#[test]
fn a_second_game_in_the_same_emulator_replaces_the_first() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 3, 21.0);
    play_selected(&mut app, 22.0);
    assert_eq!(inserted(&app), Some("id-3"));
    assert!(!app.is_waiting("id-0"), "RetroArch can keep only one game");
}

#[test]
fn a_killed_emulator_is_shown_as_no_longer_waiting() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    browse(&mut app, 30.0);
    let kept = app.prefs.suspended[0].kept;
    app.emulators_gone(&[("com.retroarch.aarch64".into(), kept)], 31.0);
    assert!(!app.is_waiting("id-0"));
    assert_eq!(inserted(&app), Some("id-2"));
    assert_eq!(app.toast(), Some("Game 000 is no longer waiting. Android closed its emulator."));
}

#[test]
fn a_fourth_waiting_game_asks_the_player_to_close_one() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    browse(&mut app, 30.0);
    select(&mut app, 4, 31.0);
    play_selected(&mut app, 32.0);
    browse(&mut app, 40.0);
    select(&mut app, 1, 41.0);
    press(&mut app, Button::A, 42.0);
    press(&mut app, Button::A, 42.4);
    assert!(launches(&mut app, 42.5).is_empty());
    assert_eq!(inserted(&app), Some("id-4"));
    assert!(app.is_waiting("id-0") && app.is_waiting("id-2"));
    assert_eq!(app.toast(), Some("Three games are already waiting. Hold A on one to close it."));
}

#[test]
fn waiting_games_survive_android_closing_cartigan() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    let saved = Prefs::parse(&app.prefs.to_json()).unwrap();
    let mut restored = App::new(saved, Fonts::new(None));
    restored.set_apps(app.apps.clone(), 40.0);
    restored.set_games((0..12).map(game).collect(), 40.0);
    restored.booted(0);
    assert_eq!(inserted(&restored), Some("id-2"));
    assert!(restored.is_waiting("id-0"));
}

#[test]
fn a_device_restart_drops_waiting_games() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    let saved = Prefs::parse(&app.prefs.to_json()).unwrap();
    let mut restored = App::new(saved, Fonts::new(None));
    restored.set_apps(app.apps.clone(), 40.0);
    restored.set_games((0..12).map(game).collect(), 40.0);
    restored.booted(1);
    assert!(!restored.is_waiting("id-0"));
}

#[test]
fn starting_retroarch_again_drops_a_waiting_snes_game_after_the_slot_is_empty() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    app.home(30.0);
    hold_a(&mut app, 31.0);
    assert_eq!(app.prefs.session, None);
    assert!(app.is_waiting("id-0"));
    browse_from_home(&mut app, 34.0);
    select(&mut app, 3, 35.0);
    play_selected(&mut app, 36.0);
    assert_eq!(inserted(&app), Some("id-3"));
    assert!(!app.is_waiting("id-0"), "RetroArch now holds the GBA game");
}

#[test]
fn starting_a_gba_game_drops_the_waiting_snes_game_while_3ds_stays() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    browse(&mut app, 30.0);
    select(&mut app, 3, 31.0);
    play_selected(&mut app, 32.0);
    assert_eq!(inserted(&app), Some("id-3"));
    assert!(!app.is_waiting("id-0"), "RetroArch now holds the GBA game");
    assert!(app.is_waiting("id-2"));
}

#[test]
fn a_stale_gone_report_does_not_drop_a_game_that_was_kept_again() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    let kept = app.prefs.suspended.iter().find(|session| session.id == "id-0").unwrap().kept;
    browse(&mut app, 30.0);
    select(&mut app, 0, 31.0);
    press(&mut app, Button::A, 32.0);
    assert_eq!(launches(&mut app, 32.0), [("uri-0".to_owned(), true)]);
    app.home(33.0);
    app.emulators_gone(&[("com.retroarch.aarch64".into(), kept)], 34.0);
    assert_eq!(inserted(&app), Some("id-0"));
}

#[test]
fn a_stale_gone_report_does_not_drop_a_game_parked_again() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    let kept = app.prefs.suspended.iter().find(|session| session.id == "id-0").unwrap().kept;
    browse(&mut app, 30.0);
    select(&mut app, 0, 31.0);
    press(&mut app, Button::A, 32.0);
    assert_eq!(launches(&mut app, 32.0), [("uri-0".to_owned(), true)]);
    browse(&mut app, 40.0);
    select(&mut app, 2, 41.0);
    press(&mut app, Button::A, 42.0);
    assert_eq!(launches(&mut app, 42.0), [("uri-2".to_owned(), true)]);
    if let Some(session) = app.prefs.suspended.iter_mut().find(|session| session.id == "id-0") {
        session.kept = kept + 1;
    }
    app.emulators_gone(&[("com.retroarch.aarch64".into(), kept)], 43.0);
    assert!(app.is_waiting("id-0"));
    assert_eq!(inserted(&app), Some("id-2"));
}

#[test]
fn play_waits_for_emulators_before_deciding_a_waiting_game_will_stay() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    let saved = Prefs::parse(&app.prefs.to_json()).unwrap();
    let mut restored = App::new(saved, Fonts::new(None));
    restored.set_games((0..12).map(game).collect(), 40.0);
    restored.booted(0);
    assert_eq!(restored.view(), View::Paused);
    press(&mut restored, Button::B, 41.0);
    press(&mut restored, Button::A, 41.2);
    select(&mut restored, 3, 42.0);
    press(&mut restored, Button::A, 43.0);
    assert_eq!(restored.toast(), Some("Still looking for your emulators. Try again in a moment."));
    restored.set_apps(app.apps.clone(), 44.0);
    press(&mut restored, Button::A, 45.0);
    assert!(launches(&mut restored, 45.0).is_empty());
    assert!(restored.is_waiting("id-0"));
    assert_eq!(restored.toast(), Some("Game 000 is still inserted. Play again to swap it."));
}

#[test]
fn one_paused_game_still_resumes_with_a_and_ejects_when_a_is_held() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    app.home(20.0);
    press(&mut app, Button::A, 21.0);
    assert_eq!(launches(&mut app, 21.0), [("uri-0".to_owned(), true)]);
    app.home(30.0);
    hold_a(&mut app, 31.0);
    assert_eq!(app.prefs.session, None);
    assert!(!app.is_waiting("id-0"));
}

/// Answers the checks of a start but leaves the emulator silent, and returns the launch.
fn launch_unanswered(app: &mut App, now: f64) -> u32 {
    loop {
        let effects = app.take_effects();
        assert!(!effects.is_empty(), "a launch was asked for");
        for effect in effects {
            match effect {
                Effect::Check { launch, .. } => app.checked(launch, None, now),
                Effect::Launch { launch, .. } => return launch,
                _ => {}
            }
        }
    }
}

fn start_unanswered(app: &mut App, index: usize, now: f64) -> u32 {
    browse(app, now);
    select(app, index, now + 1.0);
    press(app, Button::A, now + 2.0);
    if app.toast().is_some_and(|text| text.contains("Play again")) {
        press(app, Button::A, now + 2.4);
    }
    launch_unanswered(app, now + 2.5)
}

fn reopened(app: &App, boot: i64) -> App {
    let saved = Prefs::parse(&app.prefs.to_json()).unwrap();
    let mut restored = App::new(saved, Fonts::new(None));
    restored.set_apps(app.apps.clone(), 40.0);
    restored.set_games((0..12).map(game).collect(), 40.0);
    restored.booted(boot);
    restored
}

#[test]
fn a_game_left_for_another_emulator_waits_even_if_cartigan_closes_before_it_starts() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    start_unanswered(&mut app, 2, 20.0);
    let restored = reopened(&app, 0);
    assert_eq!(inserted(&restored), Some("id-2"));
    assert!(restored.is_waiting("id-0"), "RetroArch still holds the SNES game");
}

#[test]
fn a_game_left_in_the_same_emulator_is_let_go_after_cartigan_reopens() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    start_unanswered(&mut app, 3, 20.0);
    let restored = reopened(&app, 0);
    assert_eq!(inserted(&restored), Some("id-3"));
    assert!(!restored.is_waiting("id-0"), "RetroArch can keep only one game");
}

#[test]
fn a_start_that_fails_puts_the_old_game_back_in_the_slot() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    let launch = start_unanswered(&mut app, 2, 20.0);
    assert!(app.is_waiting("id-0"), "it waits while the new one starts");
    app.launch_failed(launch, "Azahar isn't installed.", 23.0);
    assert_eq!(inserted(&app), Some("id-0"));
    assert!(!app.is_waiting("id-0"));
}

#[test]
fn home_before_the_new_game_started_puts_the_old_one_back_and_resume_settles_it() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    start_unanswered(&mut app, 2, 20.0);
    app.home(24.0);
    assert_eq!(inserted(&app), Some("id-0"), "the start is taken back");
    assert!(!app.is_waiting("id-0"));
    press(&mut app, Button::A, 25.0);
    assert_eq!(launches(&mut app, 25.0), [("uri-0".to_owned(), true)]);
    assert_eq!(inserted(&app), Some("id-0"));
    assert!(app.prefs.suspended.is_empty());
}

#[test]
fn prefs_from_before_waiting_games_load_with_none_waiting() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    let mut json: serde_json::Value = serde_json::from_str(&app.prefs.to_json()).unwrap();
    json.as_object_mut().unwrap().remove("suspended");
    let restored = App::new(Prefs::parse(&json.to_string()).unwrap(), Fonts::new(None));
    assert_eq!(inserted(&restored), Some("id-0"));
    assert!(restored.prefs.suspended.is_empty());
}

#[test]
fn a_killed_emulator_during_a_resume_leaves_the_other_game_waiting() {
    let mut app = app();
    play_selected(&mut app, 10.0);
    browse(&mut app, 20.0);
    select(&mut app, 2, 21.0);
    play_selected(&mut app, 22.0);
    browse(&mut app, 30.0);
    select(&mut app, 0, 31.0);
    press(&mut app, Button::A, 32.0);
    let launch = launch_unanswered(&mut app, 32.0);
    app.launch_failed(launch, "RetroArch closed.", 33.0);
    // The next check finds RetroArch gone. Zero stands for the kept time of the game in the slot.
    app.emulators_gone(&[("com.retroarch.aarch64".into(), 0)], 33.5);
    assert!(!app.is_waiting("id-0"));
    assert_ne!(inserted(&app), Some("id-0"));
    assert!(
        app.is_waiting("id-2") || inserted(&app) == Some("id-2"),
        "Azahar still holds its game"
    );
}

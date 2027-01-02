//! RetroArch only shows a black screen when a core is missing. What Cartigan does and says then.

use cartigan_core::game::Game;
use cartigan_ui::app::{Tab, View};
use cartigan_ui::prefs::{Prefs, Ritual};
use cartigan_ui::text::Fonts;
use cartigan_ui::{App, AppEntry, Button, Effect};

fn press(app: &mut App, now: f64) {
    app.button(Button::A, now);
    app.button_up(Button::A, now);
    app.finish_bounce(now);
}

/// Two games for the SNES in the open folder, and games that start at once.
fn open() -> App {
    let mut app = App::new(Prefs { ritual: Ritual::Off, ..Prefs::default() }, Fonts::new(None));
    app.set_apps(vec![AppEntry { package: RETROARCH.into(), ..AppEntry::default() }], 0.0);
    let game = |i: usize| Game {
        id: format!("id-{i}"),
        title: format!("Game {i}"),
        system: "SNES".into(),
        uri: format!("uri-{i}"),
        ..Game::default()
    };
    app.set_games((0..2).map(game).collect(), 0.0);
    if app.view() == View::Tab(Tab::Home) {
        press(&mut app, 0.0);
    }
    app.take_effects();
    app
}

fn number(app: &mut App) -> u32 {
    let mut effects = app.take_effects().into_iter();
    let found = effects.find_map(|effect| match effect {
        Effect::Check { launch, .. } => Some(launch),
        _ => None,
    });
    found.expect("an attempt to launch")
}

const RETROARCH: &str = "com.retroarch.aarch64";

fn cores(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| format!("{name}_libretro_android.so")).collect()
}

/// Which core the only launch asked for.
fn core(app: &mut App) -> Option<String> {
    app.take_effects().into_iter().find_map(|effect| match effect {
        Effect::Launch { launch, core, .. } => {
            app.started(launch);
            core
        }
        _ => None,
    })
}

fn start(app: &mut App, now: f64) {
    let launch = number(app);
    app.checked(launch, None, now);
    assert_eq!(core(app).as_deref(), Some("snes9x"));
}

#[test]
fn a_game_whose_core_is_missing_says_so_or_takes_another_one() {
    // RetroArch has no core for the SNES.
    let mut app = open();
    press(&mut app, 2.0);
    let launch = number(&mut app);
    app.set_cores(RETROARCH, Some(&cores(&["mgba"])));
    app.checked(launch, None, 2.1);
    let said = "RetroArch needs the core Snes9x. Get it there: Load Core, Download a Core.";
    assert_eq!(
        (app.view(), app.problem.as_ref().map(|problem| problem.detail.as_str())),
        (View::Tab(Tab::Collection), Some(said))
    );
    assert_eq!(app.toast(), None);
    assert_eq!(core(&mut app), None);
    // It has another one for the same games, after the error screen is closed.
    assert!(app.problem.is_some());
    press(&mut app, 3.0);
    assert!(app.problem.is_none());
    press(&mut app, 4.0);
    let launch = number(&mut app);
    app.set_cores(RETROARCH, Some(&cores(&["mgba", "bsnes"])));
    app.checked(launch, None, 4.1);
    assert_eq!((app.view(), core(&mut app).as_deref()), (View::Playing, Some("bsnes")));
    // What the player chose stays chosen, also when it is missing.
    let mut app = open();
    app.prefs.players.insert("SNES".into(), "com.retroarch.aarch64#snes9x".into());
    press(&mut app, 2.0);
    let launch = number(&mut app);
    app.set_cores(RETROARCH, Some(&cores(&["bsnes"])));
    app.checked(launch, None, 2.1);
    assert_eq!(app.problem.as_ref().map(|problem| problem.detail.as_str()), Some(said));
    assert_eq!(app.toast(), None);
}

#[test]
fn a_retroarch_that_cannot_say_leaves_a_word_after_a_short_game() {
    let mut app = open();
    let word = "Stayed black? RetroArch may need the core Snes9x: Load Core, Download a Core.";
    press(&mut app, 10.0);
    start(&mut app, 10.0);
    app.home(30.0);
    assert_eq!((app.view(), app.toast()), (View::Paused, Some(word)));
    app.tick(45.0);
    // Once is enough. The game waits, so this one only brings it back.
    press(&mut app, 50.0);
    assert_eq!(core(&mut app).as_deref(), Some("snes9x"));
    app.home(60.0);
    assert_eq!(app.toast(), None);
}

#[test]
fn no_word_after_a_longer_game_or_when_the_core_is_there() {
    for (seconds, there) in [(300.0, None), (20.0, Some(cores(&["snes9x"])))] {
        let mut app = open();
        app.set_cores(RETROARCH, there.as_deref());
        press(&mut app, 10.0);
        start(&mut app, 10.0);
        app.home(10.0 + seconds);
        assert_eq!((app.view(), app.toast()), (View::Paused, None));
    }
}

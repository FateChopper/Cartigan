//! How long the processor needs for a frame of each page. Run with --release.
use std::time::Instant;

use cartigan_core::game::Game;
use cartigan_ui::app::Panel;
use cartigan_ui::prefs::Prefs;
use cartigan_ui::text::Fonts;
use cartigan_ui::{App, Button, Painter, Screen};

fn main() {
    let systems = ["nds", "n3ds", "switch", "psx", "gc", "snes", "gba", "psp"];
    let games = |count: usize| {
        (0..count)
            .map(|i| Game {
                id: format!("id-{i}"),
                title: format!("The Long Road {i:03}"),
                system: systems[i % 8].into(),
                uri: format!("uri-{i}"),
                ..Game::default()
            })
            .collect::<Vec<_>>()
    };
    let press = |app: &mut App, button| {
        app.button(button, 1.0);
        app.button_up(button, 1.0);
    };
    use Button::{A, Down, Select, Start, X, Y};
    let pages: [(&str, &[Button]); 9] = [
        ("folders", &[]),
        ("games", &[A]),
        ("details", &[A, Y]),
        ("menu", &[A, X]),
        ("settings", &[Start]),
        ("apps", &[Select]),
        ("sound and light", &[X, Down, Down, Button::Right, A, A]),
        ("log", &[X, Down, Button::Right, Button::Right, A]),
        ("folder menu", &[Y]),
    ];
    for (name, steps) in pages {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.set_games(games(1500), 0.0);
        app.resize(Screen::Upper, 1920.0, 1080.0);
        app.resize(Screen::Lower, 1240.0, 1080.0);
        steps.iter().for_each(|button| press(&mut app, *button));
        let _: Panel = app.panel();
        let mut line = format!("{name:16}");
        for screen in [Screen::Upper, Screen::Lower] {
            let mut painter = Painter::new(app.fonts.clone());
            let mut times: Vec<f64> = (0..260)
                .map(|frame| {
                    let start = Instant::now();
                    app.draw(screen, &mut painter, 3.0 + f64::from(frame) / 120.0);
                    start.elapsed().as_secs_f64() * 1000.0
                })
                .skip(20)
                .collect();
            times.sort_by(f64::total_cmp);
            line += &format!("  {screen:?} {:.3} ms, worst {:.3}", times[120], times[239]);
        }
        println!("{line}");
    }
}

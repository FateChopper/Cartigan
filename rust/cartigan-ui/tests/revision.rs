use std::sync::Mutex;
use std::sync::atomic::Ordering::Relaxed;

use cartigan_core::game::Game;
use cartigan_ui::prefs::Prefs;
use cartigan_ui::text::Fonts;
use cartigan_ui::{App, Button, Screen, Touch};

fn games(count: usize) -> Vec<Game> {
    (0..count)
        .map(|i| Game {
            id: format!("id-{i}"),
            title: format!("Game {i}"),
            system: "GBA".into(),
            uri: format!("uri-{i}"),
            ..Game::default()
        })
        .collect()
}

#[test]
fn every_change_reaches_the_shared_revision() {
    let mut app = App::new(Prefs::default(), Fonts::new(None));
    let shared = app.shared_revision();
    assert_eq!(shared.load(Relaxed), app.revision());

    type Action = Box<dyn FnMut(&mut App)>;
    let actions: Vec<(&str, Action)> = vec![
        ("games", Box::new(|app| app.set_games(games(12), 1.0))),
        ("apps", Box::new(|app| app.set_apps(Vec::new(), 1.1))),
        ("open a folder", Box::new(|app| app.button(Button::A, 2.0))),
        ("move", Box::new(|app| app.button(Button::Right, 3.0))),
        ("open the menu", Box::new(|app| app.button(Button::X, 4.0))),
        ("close the menu", Box::new(|app| app.button(Button::B, 5.0))),
        ("touch down", Box::new(|app| app.touch(Screen::Lower, Touch::Down, 10.0, 10.0, 6.0))),
        ("touch up", Box::new(|app| app.touch(Screen::Lower, Touch::Up, 10.0, 10.0, 6.1))),
        ("resize", Box::new(|app| app.resize(Screen::Lower, 1000.0, 900.0))),
        ("sleep", Box::new(|app| app.sleep(true, 7.0))),
        ("wake", Box::new(|app| app.sleep(false, 8.0))),
        ("explicit change", Box::new(|app| app.touch_state())),
    ];
    for (name, mut action) in actions {
        let before = shared.load(Relaxed);
        action(&mut app);
        let after = shared.load(Relaxed);
        assert!(after > before, "{name} did not change the shared revision");
        assert_eq!(after, app.revision(), "{name}");
        app.tick(after as f64 + 10.0);
        assert_eq!(shared.load(Relaxed), app.revision(), "tick after {name}");
    }
}

#[test]
fn the_shared_revision_is_read_while_the_app_is_locked() {
    let app = Mutex::new(App::new(Prefs::default(), Fonts::new(None)));
    let shared = app.lock().unwrap().shared_revision();
    let initial = shared.load(Relaxed);
    std::thread::scope(|scope| {
        let mut locked = app.lock().unwrap();
        locked.touch_state();
        let seen = scope.spawn(|| shared.load(Relaxed)).join().unwrap();
        assert_eq!(seen, initial + 1);

        scope.spawn(|| {
            let mut last = initial;
            for _ in 0..1000 {
                let now = shared.load(Relaxed);
                assert!(now >= last);
                last = now;
            }
        });
        for _ in 0..100 {
            locked.touch_state();
        }
        assert_eq!(shared.load(Relaxed), initial + 101);
        assert_eq!(shared.load(Relaxed), locked.revision());
    });
}

#[test]
fn every_revision_write_goes_through_touch_state() {
    fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    sources(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let mut writes = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for line in text.lines() {
            if line.contains("revision.fetch_")
                || line.contains("revision.store(")
                || line.contains("revision += ")
                || line.contains("revision = ")
            {
                writes.push((
                    file.file_name().unwrap().to_string_lossy().into_owned(),
                    line.trim().to_owned(),
                ));
            }
        }
    }
    assert_eq!(writes.len(), 1, "{writes:?}");
    assert_eq!(writes[0].0, "app.rs");
    assert!(writes[0].1.contains("self.revision.fetch_add(1,"), "{writes:?}");
}

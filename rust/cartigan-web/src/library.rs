//! A made-up library. None of these games exist.

use cartigan_core::game::Game;

pub const APPS: [(&str, &str); 12] = [
    ("com.retroarch.aarch64", "RetroArch"),
    ("org.azahar_emu.azahar", "Azahar"),
    ("me.magnum.melonds", "melonDS"),
    ("org.dolphinemu.dolphinemu", "Dolphin"),
    ("org.ppsspp.ppsspp", "PPSSPP"),
    ("com.example.browser", "Browser"),
    ("com.example.camera", "Camera"),
    ("com.example.files", "Files"),
    ("com.example.music", "Music"),
    ("com.example.settings", "Settings"),
    ("com.example.store", "Store"),
    ("com.example.video", "Video"),
];

const SYSTEMS: [&str; 18] = [
    "3DS",
    "Switch",
    "NDS",
    "GBA",
    "PS2",
    "Dreamcast",
    "SNES",
    "PS1",
    "N64",
    "GB",
    "Genesis",
    "PSP",
    "NES",
    "GameCube",
    "GBC",
    "Lynx",
    "PC Engine",
    "Atari 2600",
];
const FIRST: [&str; 16] = [
    "Lantern", "Copper", "Moss", "Orbit", "Velvet", "Thunder", "Paper", "Glass", "Marble",
    "Cinder", "Harbor", "Saffron", "Tin", "Midnight", "Juniper", "Echo",
];
const SECOND: [&str; 13] = [
    "Harbor",
    "Knights",
    "Courier",
    "Garden",
    "Rally",
    "Cartographer",
    "Tactics",
    "Runner",
    "Kingdom",
    "Detective",
    "Drift",
    "Chronicle of the Seventh Tide",
    "Brigade",
];
const GENRES: [&str; 5] = ["Role-playing", "Platformer", "Racing", "Puzzle", "Strategy"];

pub fn games(count: usize) -> Vec<Game> {
    (0..count)
        .map(|i| {
            // A small library has a few games of each system.
            let systems = if count > 12 { SYSTEMS.len() } else { 6 };
            let title = format!("{} {}", FIRST[i * 7 % 16], SECOND[i * 5 % 13]);
            Game {
                id: format!("demo-{i}"),
                uri: format!("demo:{i}"),
                path: format!("{title}.rom"),
                title,
                system: SYSTEMS[i % systems].into(),
                // Some have no facts, so that the search has something to do.
                genre: (i % 4 != 1).then(|| GENRES[i % 5].into()),
                developer: (i % 4 != 1).then(|| "Demo Works".into()),
                release_date: Some(format!("{}0412T000000", 1990 + i % 18)),
                time_to_beat_minutes: (i % 3 != 0).then_some(240 + i as u64 * 17),
                description: Some(
                    "A quiet town, a broken lighthouse and one long night to put it right. Follow the coast, \
                     trade with strangers and find out who has been moving the tide."
                        .into(),
                ),
                manual: (i % 2 == 0).then(|| format!("demo:manual:{i}")),
                ..Game::default()
            }
        })
        .collect()
}

/// What RetroAchievements could say about a made-up player called "a".
pub const ANSWERS: [&str; 3] = [
    r#"{"User":"a","TotalPoints":4820,"TotalSoftcorePoints":310}"#,
    r#"[{"Title":"Paper Kingdom","NumAchieved":31,"NumPossibleAchievements":54},{"Title":"Comet Rally","NumAchieved":12,"NumPossibleAchievements":40}]"#,
    r#"[{"Title":"First Light","GameTitle":"Paper Kingdom"}]"#,
];

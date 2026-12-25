//! A made-up library. None of these games exist.

use cartigan_core::game::Game;
use serde_json::json;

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

const ON_STEAM: [(&str, u32); 6] = [
    ("Northern Signal", 2610),
    ("Paper Fleet", 745),
    ("Static Garden", 0),
    ("Under the Glass Hill", 1320),
    ("Kiln", 95),
    ("Last Train to Amber", 0),
];

/// A made-up player who signed in to Steam before.
pub fn steam_kept() -> String {
    let games = ON_STEAM.iter().enumerate();
    let games = games
        .map(|(at, (name, minutes))| json!({"number": 10 + at, "name": name, "minutes": minutes}));
    json!({
        "account": {"user": "76561190000000001", "key": "made-up"},
        "games": games.collect::<Vec<_>>(),
    })
    .to_string()
}

/// What Steam could say about a made-up player and their friends.
pub fn steam_answer(part: usize) -> String {
    let people = [
        ("Mira", 1, "Northern Signal"),
        ("Jonah", 1, "Paper Fleet"),
        ("Tess", 1, ""),
        ("Okan", 3, ""),
        ("Lin", 0, ""),
    ];
    let id = |at: usize| format!("7656119000000{:04}", at + 1);
    let answer = match part {
        0 => json!({"response": {"steamid": id(0), "success": 1}}),
        1 => {
            let games = ON_STEAM.iter().enumerate().map(
                |(at, (name, minutes))| json!({"appid": 10 + at, "name": name, "playtime_forever": minutes}),
            );
            json!({"response": {"game_count": 6, "games": games.collect::<Vec<_>>()}})
        }
        2 => {
            let friends = (1..=people.len()).map(|at| json!({"steamid": id(at)}));
            json!({"friendslist": {"friends": friends.collect::<Vec<_>>()}})
        }
        _ => {
            let mut all = vec![json!({"steamid": id(0), "personaname": "Player One"})];
            all.extend(people.iter().enumerate().map(|(at, (name, state, game))| {
                json!({"steamid": id(at + 1), "personaname": name, "personastate": state,
                       "gameextrainfo": game})
            }));
            json!({"response": {"players": all}})
        }
    };
    answer.to_string()
}

/// What RetroAchievements could say about a made-up player called "a".
pub const ANSWERS: [&str; 3] = [
    r#"{"User":"a","TotalPoints":4820,"TotalSoftcorePoints":310}"#,
    r#"[{"Title":"Paper Kingdom","NumAchieved":31,"NumPossibleAchievements":54},{"Title":"Comet Rally","NumAchieved":12,"NumPossibleAchievements":40}]"#,
    r#"[{"Title":"First Light","GameTitle":"Paper Kingdom"}]"#,
];

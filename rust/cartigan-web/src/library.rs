//! A made-up library. None of these games exist.

use std::sync::atomic::{AtomicU32, Ordering};

use cartigan_core::game::Game;
use cartigan_ui::art::Image;
use cartigan_ui::songs::Tape;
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

/// The name of the made-up memory card. Every third game is on it.
pub const CARD: &str = "1A2B-3C4D";

pub fn games(count: usize) -> Vec<Game> {
    (0..count)
        .map(|i| {
            // A saved pick must keep its system when the shelf grows or shrinks.
            // The first twelve always fill the same six folders in the small demo.
            let systems = if i < 12 { 6 } else { SYSTEMS.len() };
            let title = format!("{} {}", FIRST[i * 7 % 16], SECOND[i * 5 % 13]);
            Game {
                id: format!("demo-{i}"),
                uri: format!("demo:{i}"),
                file: (i % 3 == 0)
                    .then(|| format!("demo:/tree/{CARD}%3AROMs/document/{CARD}%3AROMs%2F{i}.rom")),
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
                players: (i % 4 == 3).then(|| "1-4".into()),
                rating: (i % 4 == 3).then_some(88),
                // Most have pictures, as if ES-DE had them, and some a video.
                shots: (0..if i % 4 == 1 { 0 } else { 3 })
                    .map(|k| format!("demo:shot:{}", 5 * i + k))
                    .collect(),
                backdrop: (i % 4 != 1).then(|| format!("demo:wide:{i}")),
                video: (i % 4 == 3).then(|| format!("demo:film:{i}")),
                manual: (i % 2 == 0).then(|| format!("demo:manual:{i}")),
                ..Game::default()
            }
        })
        .collect()
}

/// A few games of one system.
pub fn games_of(system: &str) -> Vec<Game> {
    let own = |game| Game { system: system.into(), ..game };
    games(6).into_iter().map(own).collect()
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
/// Games with badges: name, system, how many are unlocked, in hardcore, and how many there are.
const WITH_BADGES: [(&str, &str, u32, u32, u32); 6] = [
    ("Harbor Rally", "SNES/Super Famicom", 31, 24, 54),
    ("Cinder Brigade", "GameCube", 37, 0, 40),
    ("Harbor of Glass", "Game Boy Advance", 28, 28, 28),
    ("Cinder Drift", "Atari Lynx", 12, 3, 61),
    ("Signal Peak", "PlayStation", 4, 4, 33),
    ("Tin Orchard", "Mega Drive", 0, 0, 25),
];
/// How often badges were asked for.
static ASKED: AtomicU32 = AtomicU32::new(0);
const FEATS: [(&str, &str); 14] = [
    ("First Light", "Reach the lighthouse before the first night ends."),
    ("No Lantern Needed", "Cross the marsh in the dark."),
    ("Old Friends", "Bring everyone back to the harbor."),
    ("Feather Step", "Finish the bell tower without waking the birds."),
    ("Paper Trail", "Find every letter in the first chapter."),
    ("Against the Tide", "Win the regatta with a broken sail."),
    ("Collector", "Own one of each shell."),
    ("Quiet Hands", "Open the vault without the key."),
    ("Long Way Round", "Reach the summit by the north ridge."),
    ("Perfect Pitch", "Repeat the whole song without a mistake."),
    ("Early Bird", "Beat the first boss in under a minute."),
    ("Untouched", "Clear the storm chapter without a scratch."),
    ("Good Neighbor", "Finish every favor in the village."),
    ("Last Page", "See the ending."),
];

/// What RetroAchievements could say about a made-up player.
pub fn trophy_answer(part: usize, url: &str) -> String {
    let feat = |at: usize| FEATS[at % FEATS.len()];
    let answer = match part {
        0 => json!({"User": "a", "TotalPoints": 4820, "TotalSoftcorePoints": 310}),
        1 => {
            let games = WITH_BADGES.iter().enumerate();
            json!(games.map(|(at, (title, system, got, hard, of))| json!({
                "GameID": at + 1, "Title": title, "ConsoleName": system,
                "ImageIcon": format!("/Images/{at:06}.png"),
                "LastPlayed": format!("2026-12-{:02} 18:00:00", 23 - 3 * at),
                "NumAchieved": got, "NumAchievedHardcore": hard, "NumPossibleAchievements": of,
            })).collect::<Vec<_>>())
        }
        2 => json!((0..8).map(|at| json!({
            "Title": feat(at).0, "Description": feat(at).1, "BadgeName": format!("{at:05}"),
            "Points": ([5, 10, 25, 3][at % 4]), "HardcoreMode": u8::from(at % 3 != 1),
            "GameID": ([1, 1, 2, 3][at % 4]), "GameTitle": WITH_BADGES[[0, 0, 1, 2][at % 4]].0,
            "Date": format!("2026-12-{:02} 20:00:00", 24 - at),
        })).collect::<Vec<_>>()),
        _ => {
            let number = url.split("g=").nth(1).and_then(|rest| rest.split('&').next());
            let id = number.and_then(|n| n.parse::<usize>().ok()).unwrap_or(1);
            let (title, _, got, hard, of) = WITH_BADGES[(id - 1) % WITH_BADGES.len()];
            // One more is unlocked each time, so that a game that runs has something to celebrate.
            let got = (got + ASKED.fetch_add(1, Ordering::Relaxed)).min(of);
            let badges = (0..of).map(|at| {
                let mut badge = json!({
                    "Title": feat(at as usize).0, "Description": feat(at as usize).1,
                    "BadgeName": format!("{:05}", at + 17 * (id as u32 - 1)),
                    "Points": ([5, 10, 25, 3, 50][at as usize % 5]), "NumAwarded": 900 - 16 * at,
                });
                if at < got {
                    badge["DateEarned"] =
                        json!(format!("2026-11-{:02} 20:00:00", 1 + at * 28 / of));
                }
                if at < hard {
                    badge["DateEarnedHardcore"] = badge["DateEarned"].clone();
                }
                (at.to_string(), badge)
            });
            json!({
                "ID": id, "Title": title, "NumDistinctPlayers": 1000,
                "Achievements": badges.collect::<serde_json::Map<_, _>>(),
            })
        }
    };
    answer.to_string()
}

/// A stand-in for a photo that somebody picked. `paper-white` and `paper-black` are the hard ones.
pub fn paper(uri: &str) -> Option<Image> {
    let name = uri.rsplit_once("paper-")?.1.strip_suffix(".webp")?;
    let plain = match name {
        "white" => 255.0,
        "black" => 0.0,
        name => return landscape(name.parse().ok()?, (1920, 1080)),
    };
    let (w, h) = (1200u32, 675u32);
    let pixels = (0..w * h).flat_map(|at| {
        // Fine stripes in one half, because letters are hardest to read on those.
        let striped = at % w > w / 2 && at / w / 6 % 2 == 0;
        let value = if striped { 255.0 - plain } else { plain } as u8;
        [value, value, value, 255]
    });
    Image::new(w, h, pixels.collect())
}

/// A made-up picture from a game: hills under a sky, in the large pixels of an old console, or
/// smooth and wide for behind it.
pub fn view(uri: &str, max: (u32, u32)) -> Option<Image> {
    let seed: u32 = uri.rsplit(':').next()?.parse().ok()?;
    let wide = uri.contains("wide");
    let (w, h) = match wide {
        true if max.0 > 900 => (960, 400),
        true => (400, 166),
        false => (256, 224),
    };
    landscape(seed, (w, h))
}

fn landscape(seed: u32, (w, h): (usize, usize)) -> Option<Image> {
    const SKIES: [[[f32; 3]; 2]; 4] = [
        [[42.0, 92.0, 160.0], [244.0, 196.0, 150.0]],
        [[24.0, 26.0, 74.0], [196.0, 92.0, 128.0]],
        [[92.0, 176.0, 214.0], [226.0, 240.0, 220.0]],
        [[60.0, 34.0, 82.0], [246.0, 150.0, 84.0]],
    ];
    let [high, low] = SKIES[seed as usize % 4];
    let sun = (0.2 + 0.13 * (seed % 5) as f32, 0.3 + 0.05 * (seed % 3) as f32);
    let mut pixels = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let mut color = [0, 1, 2].map(|i| high[i] + (low[i] - high[i]) * (v / 0.7).min(1.0));
            let far = ((u - sun.0) * w as f32 / h as f32).hypot(v - sun.1);
            if far < 0.08 {
                color = [255.0, 244.0, 208.0];
            }
            for layer in 0..4 {
                let layer = layer as f32;
                let turn = seed as f32 * 1.7 + layer * 2.3;
                let hill = ((u * (5.0 + 3.0 * layer) + turn).sin()
                    + 0.5 * (u * (13.0 + 5.0 * layer) + 2.0 * turn).sin())
                    * 0.07;
                if v > 0.48 + 0.13 * layer + hill {
                    color =
                        [0, 1, 2].map(|i| low[i] * (0.62 - 0.14 * layer) + [8.0, 26.0, 34.0][i]);
                }
            }
            pixels.extend(color.map(|c| c.clamp(0.0, 255.0) as u8));
            pixels.push(255);
        }
    }
    Image::new(w as u32, h as u32, pixels)
}

/// A made-up badge: a shape on a color, or gray while it is locked.
pub fn badge(name: &str) -> Option<Image> {
    const SIDE: usize = 128;
    let seed = name
        .bytes()
        .filter(u8::is_ascii_digit)
        .fold(7u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193).rotate_left(5));
    let colors = [
        [0x2f, 0x80, 0xc9],
        [0xc9, 0x4f, 0x4f],
        [0x3d, 0x9a, 0x68],
        [0x8a, 0x5b, 0xc4],
        [0xe0, 0x92, 0x2f],
        [0x22, 0x9d, 0xa6],
        [0xc7, 0x4a, 0x8e],
        [0x4b, 0x5a, 0x9e],
    ];
    let seed = (seed ^ (seed >> 13)).wrapping_mul(0x5bd1_e995) >> 9;
    let color: [i32; 3] = colors[seed as usize % 8];
    let points = 3 + (seed / 8 % 5) as i32;
    let inner = 0.45 + 0.1 * (seed / 64 % 5) as f32;
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (dx, dy) = (x as f32 / 63.5 - 1.0, y as f32 / 63.5 - 1.0);
            let (far, turn) = (dx.hypot(dy), dx.atan2(-dy));
            let wave = (turn * points as f32).cos() * 0.5 + 0.5;
            let edge = 0.72 * (inner + (1.0 - inner) * wave);
            let on = ((edge - far) * 30.0).clamp(0.0, 1.0);
            let core = ((0.2 - far) * 30.0).clamp(0.0, 1.0);
            let light = 1.16 - 0.36 * (dy * 0.5 + 0.5);
            let mut rgb = color.map(|v| {
                let ground = v as f32 * light;
                let shape = 255.0 - 0.12 * (255.0 - v as f32) * (1.0 + dy);
                (ground + (shape - ground) * on) * (1.0 - core) + v as f32 * 0.7 * core
            });
            if name.contains("_lock") {
                let gray = 0.5 * (0.3 * rgb[0] + 0.59 * rgb[1] + 0.11 * rgb[2]) + 34.0;
                rgb = [gray; 3];
            }
            pixels.extend(rgb.map(|v| v.clamp(0.0, 255.0) as u8));
            pixels.push(255);
        }
    }
    Image::new(SIDE as u32, SIDE as u32, pixels)
}

/// Albums that nobody ever recorded: who made them, their name and their songs.
type Album = (&'static str, &'static str, &'static [(&'static str, u16)]);

const ALBUMS: [Album; 5] = [
    (
        "Halogen Fields",
        "Night Bus Home",
        &[
            ("Last Stop, First Light", 214),
            ("Vending Machine Glow", 187),
            ("Window Seat", 241),
            ("Rain on Route 9", 203),
            ("Keys in the Door", 266),
        ],
    ),
    (
        "Mira Kestrel",
        "Paper Oceans",
        &[
            ("Folded Boats", 198),
            ("Salt Letters", 229),
            ("The Lighthouse Keeper's Very Long Summer", 312),
            ("Harbor Lights", 176),
        ],
    ),
    ("Owl & Oar", "Slow Weather", &[("Mild Front", 254), ("Cumulus", 221), ("Dew Point", 190)]),
    (
        "Pocket Arcade",
        "Insert Coin",
        &[
            ("Press Start", 131),
            ("Second Player", 158),
            ("High Score", 144),
            ("Game Over, Again", 172),
        ],
    ),
    ("Tin Parade", "Marching Home", &[("Brass Monday", 183), ("Streamers", 207)]),
];

/// A folder with music for the preview. One file says nothing about itself.
pub fn songs() -> Vec<Tape> {
    let mut all: Vec<Tape> = Vec::new();
    for (artist, album, songs) in ALBUMS {
        for (at, (title, seconds)) in songs.iter().enumerate() {
            all.push(Tape {
                uri: format!("demo:song:{album}/{at}"),
                title: (*title).into(),
                artist: artist.into(),
                album: album.into(),
                number: at as u32 + 1,
                seconds: f64::from(*seconds),
                ..Tape::default()
            });
        }
    }
    all.push(Tape {
        uri: "demo:song:voice".into(),
        file: "07 - voice_memo_from_the_train.m4a".into(),
        seconds: 74.0,
        ..Tape::default()
    });
    all
}

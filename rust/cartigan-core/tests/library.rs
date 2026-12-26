//! Scans an in-memory library that covers the cases R370 was tested with.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::io::{self, Read};

use cartigan_core::game::Game;
use cartigan_core::scan::{Document, Library, ScanError, scan};
use cartigan_core::user_systems::UserSystems;
use cartigan_core::{fingerprint, systems, titles};

const ROMM: &str = r#"[{"platform_fs_slug":"gba","fs_name":"North (US).gba","fs_path":"roms/gba",
    "full_path":"roms/gba/North (US).gba","name":"North","summary":"Read-only copy",
    "metadatum":{"genres":["Platformer","Sport"]},"hltb_metadata":{"main_story":3601},
    "path_cover_large":"https://example.invalid/private","has_file_on_disk":true}]"#;
const S3: &str = r#"{"Contents":[{"Key":"backup/ROMs/nds/Costume.nds","Size":8200,"ETag":"private"},
    {"Key":"backup/roms/gba/North (US).gba","Size":321}],"NextContinuationToken":"private"}"#;

/// Files by path. A document's ID is its path.
#[derive(Default)]
struct Memory {
    files: BTreeMap<String, String>,
    opened: RefCell<Vec<String>>,
    unreadable: Option<String>,
}

impl Memory {
    fn new(files: &[(&str, &str)]) -> Self {
        let files = files.iter().map(|(path, text)| (path.to_string(), text.to_string())).collect();
        Self { files, ..Self::default() }
    }
}

impl Library for Memory {
    fn authority(&self) -> &str {
        "memory"
    }
    fn root(&self) -> Document {
        Document { id: String::new(), name: "Library".into(), is_folder: true }
    }
    fn list(&self, folder: &str) -> io::Result<Vec<Document>> {
        if self.unreadable.as_deref() == Some(folder) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
        let mut rows: Vec<Document> = Vec::new();
        for path in self.files.keys() {
            let Some(rest) = path.strip_prefix(&prefix) else { continue };
            let (name, is_folder) = rest.split_once('/').map_or((rest, false), |(d, _)| (d, true));
            let id = format!("{prefix}{name}");
            if rows.iter().all(|row| row.id != id) {
                rows.push(Document { id, name: name.into(), is_folder });
            }
        }
        Ok(rows)
    }
    fn uri(&self, document: &str) -> String {
        format!("memory:{document}")
    }
    fn open(&self, uri: &str) -> io::Result<Box<dyn Read>> {
        self.opened.borrow_mut().push(uri.to_owned());
        let path = uri.strip_prefix("memory:").ok_or(io::ErrorKind::NotFound)?;
        let text = self.files.get(path).ok_or(io::ErrorKind::NotFound)?;
        Ok(Box::new(io::Cursor::new(text.clone().into_bytes())))
    }
}

fn index(library: &Memory) -> BTreeMap<String, Game> {
    let games = scan(library, &UserSystems::default(), &HashMap::new(), 7, &|| false).unwrap();
    games.into_iter().map(|game| (game.path.clone(), game)).collect()
}

#[test]
fn an_unpacked_game_is_called_like_its_folder() {
    let games = index(&Memory::new(&[
        ("xbox360/Tide Runner/default.xex", ""),
        ("xbox360/Tide Runner/launcher.xex", ""),
        ("xbox360/Night Ferry.xex", ""),
        ("psvita/Low Water.psvita", "PCSE00120"),
    ]));
    let titles: Vec<_> = games.values().map(|game| (&*game.title, &*game.system)).collect();
    let expected =
        [("Low Water", "PS Vita"), ("Night Ferry", "Xbox 360"), ("Tide Runner", "Xbox 360")];
    assert_eq!(titles, expected);
}

const PEGASUS: &str = "# Written by a scraper
collection: Nintendo 64
extension: z64
directory: more

game: Glass Harbor
file: Glass Harbor (USA).z64
developers:
  North Pier
  Low Tide
genre: Adventure
players: 1-4
release: 1998-11-21
rating: 80%
summary: Short.
description:
  A town of glass.
  It breaks at night.
  .
  Bring a lamp.
assets.boxFront: art/harbor.png
assets.video: art/harbor.mp4
assets.logo: ../../secret.png

game: Deep Field
file: /storage/ABCD-1234/ROMs/n64/more/deep.z64

game: Nowhere
file: ../../elsewhere.z64
";

#[test]
fn reads_what_pegasus_keeps_next_to_the_games() {
    let library = Memory::new(&[
        ("ROMs/n64/metadata.pegasus.txt", PEGASUS),
        ("ROMs/n64/Glass Harbor (USA).z64", ""),
        ("ROMs/n64/more/deep.z64", ""),
        ("ROMs/n64/Plain.z64", ""),
        ("ROMs/n64/art/harbor.png", ""),
        ("ROMs/n64/art/harbor.mp4", ""),
        ("ROMs/n64/media/Glass Harbor/box_back.jpg", ""),
        ("ROMs/n64/media/Plain/boxart2D.png", ""),
        ("ROMs/n64/media/Plain/cartridge.png", ""),
        ("ROMs/n64/media/Plain/screenshot2.png", ""),
        ("secret.png", ""),
    ]);
    let games = index(&library);
    assert_eq!(games.len(), 3);
    let game = &games["ROMs/n64/Glass Harbor (USA).z64"];
    assert_eq!(game.library_title.as_deref(), Some("Glass Harbor"));
    assert_eq!(game.developer.as_deref(), Some("North Pier, Low Tide"));
    assert_eq!((game.players.as_deref(), game.rating), (Some("1-4"), Some(80)));
    assert_eq!(game.release_date.as_deref(), Some("19981121T000000"));
    let story = "A town of glass. It breaks at night.\n\nBring a lamp.";
    assert_eq!(game.description.as_deref(), Some(story));
    let file = |path: &str| Some(format!("memory:ROMs/n64/{path}"));
    assert_eq!(game.adjacent, file("art/harbor.png"));
    assert_eq!(game.video, file("art/harbor.mp4"));
    assert_eq!(game.back_cover, file("media/Glass Harbor/box_back.jpg"));
    assert_eq!(game.logo, None, "a path never leaves the library");
    assert_eq!(games["ROMs/n64/more/deep.z64"].library_title.as_deref(), Some("Deep Field"));
    let plain = &games["ROMs/n64/Plain.z64"];
    assert_eq!(plain.adjacent, file("media/Plain/boxart2D.png"));
    assert_eq!(plain.media_image, file("media/Plain/cartridge.png"));
    assert_eq!(plain.shots, [file("media/Plain/screenshot2.png").unwrap()]);
}

#[test]
fn finds_the_media_that_other_emulationstations_name_in_the_list() {
    let library = Memory::new(&[
        (
            "ROMs/snes/gamelist.xml",
            "<gameList><game><path>./One.sfc</path><image>./images/One-image.png</image>\
             <thumbnail>./images/One-thumb.png</thumbnail><video>./videos/One.mp4</video>\
             <marquee>./images/One-marquee.png</marquee></game>\
             <game><path>./Two.sfc</path><image>~/../images/none.png</image></game>\
             <game><path>./Three.sfc</path><image>/recalbox/share/roms/snes/images/Three.png</image>\
             </game></gameList>",
        ),
        ("ROMs/snes/One.sfc", ""),
        ("ROMs/snes/Two.sfc", ""),
        ("ROMs/snes/Three.sfc", ""),
        ("ROMs/snes/images/One-image.png", ""),
        ("ROMs/snes/images/One-thumb.png", ""),
        ("ROMs/snes/images/One-marquee.png", ""),
        ("ROMs/snes/images/Three.png", ""),
        ("ROMs/snes/videos/One.mp4", ""),
    ]);
    let games = index(&library);
    let file = |path: &str| Some(format!("memory:ROMs/snes/{path}"));
    let one = &games["ROMs/snes/One.sfc"];
    assert_eq!(one.adjacent, file("images/One-thumb.png"));
    assert_eq!(one.shots, [file("images/One-image.png").unwrap()]);
    assert_eq!((&one.video, &one.logo), (&file("videos/One.mp4"), &file("images/One-marquee.png")));
    assert_eq!(games["ROMs/snes/Two.sfc"].adjacent, None);
    assert_eq!(games["ROMs/snes/Three.sfc"].adjacent, file("images/Three.png"), "one is the box");
}

#[test]
fn builds_an_index_from_local_files_and_exports() {
    let library = Memory::new(&[
        ("cartigan-romm.json", ROMM),
        ("cartigan-s3.json", S3),
        ("cartigan-covers/gba/North (US).webp", ""),
        ("profile.json", "{}"),
        ("ROMs/gba/North (US).gba", ""),
        ("ROMs/gba/.hidden.gba", ""),
        (
            "ROMs/gba/gamelist.xml",
            "<gameList><game><path>./North (US).gba</path><name>ES-DE name</name></game></gameList>",
        ),
        ("ROMs/nds/Costume.nds", ""),
        ("ROMs/nds/Costume.png", ""),
        ("ROMs/notes/readme.md", ""),
        ("ThorHomeV2/old.gba", ""),
    ]);
    let games = index(&library);
    assert_eq!(games.len(), 2);

    let north = &games["ROMs/gba/North (US).gba"];
    assert_eq!(north.system, "GBA");
    assert_eq!(north.title, "North (US)");
    assert_eq!(north.library_title.as_deref(), Some("ES-DE name"), "ES-DE wins over RomM");
    assert_eq!(north.description.as_deref(), Some("Read-only copy"));
    assert_eq!(north.genre.as_deref(), Some("Platformer"));
    assert_eq!(north.time_to_beat_minutes, Some(61));
    assert_eq!(north.offline_bytes, Some(321));
    assert_eq!(north.adjacent.as_deref(), Some("memory:cartigan-covers/gba/North (US).webp"));
    assert_eq!(north.added_at, 7);

    let costume = &games["ROMs/nds/Costume.nds"];
    assert_eq!(costume.offline_catalog.as_deref(), Some("S3"));
    assert_eq!(costume.adjacent.as_deref(), Some("memory:ROMs/nds/Costume.png"));

    let opened = library.opened.borrow();
    assert_eq!(opened.len(), 3, "only the three metadata files are read: {opened:?}");
    assert!(!serde_json::to_string(&games).unwrap().contains("private"));
}

#[test]
fn groups_discs_only_when_every_track_is_known() {
    for (playlist, expected) in [
        ("\u{feff}#EXTM3U\n./Disc1.chd\r\nDisc2.chd", 1),
        ("Disc1.chd\nDisc1.chd", 3),
        ("Disc1.chd\n../Outside.chd", 3),
        ("Disc1.chd\nMissing.chd", 3),
        ("Disc1.chd\nhttps://example.invalid/game", 3),
        ("", 3),
    ] {
        let library =
            Memory::new(&[("psx/Disc1.chd", ""), ("psx/Disc2.chd", ""), ("psx/Set.m3u", playlist)]);
        let games = index(&library);
        assert_eq!(games.len(), expected, "{playlist:?}");
        let discs = (expected == 1).then_some(2);
        assert_eq!(games["psx/Set.m3u"].disc_count, discs);
    }
}

#[test]
fn reads_an_es_de_folder_beside_the_roms() {
    let library = Memory::new(&[
        ("ROMs/psx/Set.chd", ""),
        (
            "ES-DE/gamelists/psx/gamelist.xml",
            "<?xml version=\"1.0\"?>\n<alternativeEmulator>\n<label>DuckStation</label>\n</alternativeEmulator>\n\
             <gameList><game><path>./Set.chd</path><name>The Set</name>\
             <players>1-4</players><rating>0.85</rating></game></gameList>",
        ),
        ("ES-DE/downloaded_media/psx/covers/Set.jpg", ""),
        ("ES-DE/downloaded_media/psx/backcovers/Set.jpg", ""),
        ("ES-DE/downloaded_media/psx/physicalmedia/Set.png", ""),
        ("ES-DE/downloaded_media/psx/manuals/Set.pdf", ""),
        ("ES-DE/downloaded_media/psx/videos/Set.mp4", ""),
        ("ES-DE/downloaded_media/psx/marquees/Set.png", ""),
        ("ES-DE/downloaded_media/psx/fanart/Set.jpg", ""),
        ("ES-DE/downloaded_media/psx/screenshots/Set.png", ""),
        ("ES-DE/downloaded_media/psx/titlescreens/Set.png", ""),
    ]);
    let games = index(&library);
    assert_eq!(games.len(), 1);
    let game = &games["ROMs/psx/Set.chd"];
    assert_eq!(game.library_title.as_deref(), Some("The Set"));
    let media = |kind| Some(format!("memory:ES-DE/downloaded_media/psx/{kind}"));
    assert_eq!(game.adjacent, media("covers/Set.jpg"));
    assert_eq!(game.back_cover, media("backcovers/Set.jpg"));
    assert_eq!(game.media_image, media("physicalmedia/Set.png"));
    assert_eq!(game.manual, media("manuals/Set.pdf"));
    assert_eq!(game.video, media("videos/Set.mp4"));
    assert_eq!(game.logo, media("marquees/Set.png"));
    assert_eq!(game.backdrop, media("fanart/Set.jpg"));
    let shots = ["screenshots/Set.png", "titlescreens/Set.png"].map(|kind| media(kind).unwrap());
    assert_eq!(game.shots, shots);
    assert_eq!((game.players.as_deref(), game.rating), (Some("1-4"), Some(85)));
}

#[test]
fn a_large_library_keeps_all_of_its_art_and_names() {
    const KINDS: [&str; 7] = [
        "covers",
        "miximages",
        "titlescreens",
        "screenshots",
        "physicalmedia",
        "backcovers",
        "manuals",
    ];
    let about = "What this game is about. ".repeat(240);
    let mut files = Vec::new();
    for system in ["gba", "nds", "psx", "snes"] {
        let mut list = String::from("<gameList>");
        for game in 0..800 {
            files.push((format!("ROMs/{system}/Game {game}.zip"), String::new()));
            for kind in KINDS {
                let end = if kind == "manuals" { "pdf" } else { "png" };
                let path = format!("ES-DE/downloaded_media/{system}/{kind}/Game {game}.{end}");
                files.push((path, String::new()));
            }
            list += &format!(
                "<game><path>./Game {game}.zip</path><name>Name {game}</name><desc>{about}</desc></game>"
            );
        }
        files.push((format!("ES-DE/gamelists/{system}/gamelist.xml"), list + "</gameList>"));
    }
    let library = Memory { files: files.into_iter().collect(), ..Memory::default() };
    let games = index(&library);
    assert_eq!(games.len(), 3200);
    for game in games.values() {
        assert!(game.library_title.is_some() && game.adjacent.is_some(), "{}", game.path);
        assert!(game.manual.is_some() && game.back_cover.is_some(), "{}", game.path);
    }
}

#[test]
fn damaged_metadata_never_hides_a_game() {
    let deep = format!("{}{}", "[".repeat(90), "]".repeat(90));
    let huge = format!("{ROMM}{}", " ".repeat(2 * 1024 * 1024));
    let twice = ROMM.replace("\"name\":", "\"name\":\"other\",\"name\":");
    for (path, text) in [
        ("cartigan-romm.json", "[{"),
        ("cartigan-romm.json", deep.as_str()),
        ("cartigan-romm.json", huge.as_str()),
        ("cartigan-romm.json", twice.as_str()),
        ("gba/gamelist.xml", "<gameList>"),
        ("gba/gamelist.xml", "<!DOCTYPE x [<!ENTITY a \"b\">]><gameList/>"),
    ] {
        let games = index(&Memory::new(&[(path, text), ("gba/North (US).gba", "")]));
        assert_eq!(games.len(), 1);
        assert_eq!(games["gba/North (US).gba"].library_title, None);
        assert_eq!(games["gba/North (US).gba"].offline_catalog, None);
    }
}

#[test]
fn a_failed_or_cancelled_scan_returns_no_partial_index() {
    let mut library = Memory::new(&[("gba/A.gba", ""), ("nds/B.nds", "")]);
    let checks = Cell::new(0);
    let cancel_at = |limit| {
        checks.set(0);
        let cancelled = || {
            checks.set(checks.get() + 1);
            checks.get() > limit
        };
        scan(&library, &UserSystems::default(), &HashMap::new(), 0, &cancelled)
    };
    assert!(cancel_at(usize::MAX).is_ok());
    for limit in 0..checks.get() {
        assert!(matches!(cancel_at(limit), Err(ScanError::Cancelled)), "check {limit}");
    }
    library.unreadable = Some("nds".into());
    let result = scan(&library, &UserSystems::default(), &HashMap::new(), 0, &|| false);
    assert!(matches!(result, Err(ScanError::Io(_))));
}

#[test]
fn imported_systems_add_games_without_changing_built_in_ones() {
    let rules = UserSystems::parse(
        r#"{"version":1,"systems":[{"name":"PICO-8","folders":["pico8"],"extensions":["p8"],
            "packages":["org.example.player"]}]}"#,
    )
    .unwrap();
    let library = Memory::new(&[("ROMs/pico8/Orbit.p8", ""), ("ROMs/pico8/Other.gba", "")]);
    let known = HashMap::from([(fingerprint::rom_id("memory", "ROMs/pico8/Orbit.p8"), 42)]);
    let games = scan(&library, &rules, &known, 7, &|| false).unwrap();
    let found: Vec<_> = games.iter().map(|g| (g.system.as_str(), g.added_at)).collect();
    assert_eq!(found, [("PICO-8", 42), ("GBA", 7)]);
    assert_eq!(rules.packages("PICO-8"), ["org.example.player"]);
}

#[test]
fn rejects_unsafe_system_definitions() {
    let file = |row: &str| format!(r#"{{"version":1,"systems":[{row}]}}"#);
    let row = r#"{"name":"PICO-8","folders":["pico8"],"extensions":["p8"]}"#;
    assert!(UserSystems::parse(&file(row)).is_ok());
    for bad in [
        file(""),
        file(&format!("{row},{row}")),
        file(&row.replace("pico8", "../roms")),
        file(&row.replace("pico8", "psx")),
        file(&row.replace("PICO-8", "constructor")),
        file(&row.replace("\"p8\"", "\"apk\"")),
        file(&row.replace("extensions", "command")),
        file(r#"{"name":"GBA","packages":["com.android.settings"]}"#),
        file(row).replace("1,", "1,\"version\":1,"),
        file(row) + " x",
        " ".repeat(24577),
    ] {
        assert!(UserSystems::parse(&bad).is_err(), "{}", &bad[..bad.len().min(120)]);
    }
}

#[test]
fn keeps_r370_titles_systems_and_ids() {
    assert_eq!(titles::clean("Legend, The - Dawn (USA) (Rev A)"), "The Legend - Dawn");
    assert_eq!(titles::key("Pokémon: Gold™ (En,Fr)"), "pokemon gold");
    assert_eq!(titles::clean("Quest (Beta) (USA)"), "Quest (Beta)");
    assert_eq!(systems::detect("roms/megadrive/readme.md"), None);
    assert_eq!(systems::detect("roms/megadrive/sonic.md"), Some("Genesis"));
    assert_eq!(systems::detect("downloads/archive.zip"), None);
    // UUID.nameUUIDFromBytes("library/Game") on the JDK.
    assert_eq!(fingerprint::rom_id("library", "Game"), "rom-6ae9558e-cca2-337b-9b57-ca19db93986c");
}

#[test]
fn hashes_only_complete_dumps() {
    let digest =
        |text: &'static str, size| fingerprint::digest(text.as_bytes(), size, &|| false).unwrap();
    let abc = Some("900150983cd24fb0d6963f7d28e17f72".to_owned());
    assert_eq!(digest("abc", Some(3)), abc);
    assert_eq!(digest("abc", None), abc);
    for (text, size) in [("abc", Some(2)), ("abc", Some(4)), ("", None), ("abc", Some(1 << 30))] {
        assert_eq!(digest(text, size), None);
    }
    assert_eq!(fingerprint::digest("abc".as_bytes(), None, &|| true).unwrap(), None);
}

#[test]
fn computer_games_start_by_the_number_in_their_file() {
    let library = Memory::new(&[
        ("steam/Amber Road.steam", "620\n"),
        ("pc/Blue Harbor.gog", "1207658924"),
        ("steam/Broken.steam", "not a number"),
        ("steam/Long.steam", &"1".repeat(80)),
        ("steam/Setup.zip", ""),
    ]);
    let games = scan(&library, &UserSystems::default(), &HashMap::new(), 0, &|| false).unwrap();
    let mut found: Vec<_> = games.iter().map(|g| (&*g.title, &*g.system, &*g.uri)).collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [
            ("Amber Road", "Steam", "gamenative://run?appid=620&gamesource=STEAM"),
            ("Blue Harbor", "PC", "gamenative://run?appid=1207658924&gamesource=GOG"),
        ]
    );
}

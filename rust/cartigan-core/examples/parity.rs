//! Answers the cases in `rust/parity` so they can be compared with the R370 Java sources.

use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, Read, Write};

use cartigan_core::companion::CompanionIndex;
use cartigan_core::covers::Covers;
use cartigan_core::game::Game;
use cartigan_core::offline_catalog::OfflineCatalog;
use cartigan_core::user_systems::UserSystems;
use cartigan_core::{fingerprint, systems, titles};
use serde_json::{Value, json};

fn strings(value: &Value) -> Vec<&str> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str).collect()
}

fn answer(case: &Value) -> Value {
    let text = |name: &str| case[name].as_str().unwrap_or_default();
    match text("op") {
        "title" => json!([titles::clean(text("name")), titles::key(text("name"))]),
        "system" => json!(systems::detect(text("path"))),
        "players" => {
            let installed: HashSet<String> =
                strings(&case["installed"]).into_iter().map(str::to_owned).collect();
            let players = |manual| systems::players(text("system"), &installed, manual);
            json!([players(false), players(true), systems::core_file(text("system"), text("core"))])
        }
        "cover" => {
            let mut covers = Covers::default();
            for name in strings(&case["files"]) {
                covers.add(name, &format!("uri:{name}"));
            }
            json!(covers.find(text("game")))
        }
        "id" => json!([
            fingerprint::name_uuid(text("name")),
            fingerprint::is_supported(text("system"), text("name"))
        ]),
        "user" => match UserSystems::parse(text("file")) {
            Err(_) => json!("invalid"),
            Ok(rules) => json!([
                rules.rules(),
                strings(&case["paths"])
                    .into_iter()
                    .map(|path| rules.detect(text("root"), path))
                    .collect::<Vec<_>>()
            ]),
        },
        "merge" => {
            let mut games: Vec<Game> =
                serde_json::from_value(case["games"].clone()).expect("valid games");
            let files: HashMap<&str, &str> = case["files"]
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(uri, text)| Some((uri.as_str(), text.as_str()?)))
                .collect();
            let open = |uri: &str| match files.get(uri) {
                Some(text) => {
                    Ok(Box::new(io::Cursor::new(text.as_bytes().to_vec())) as Box<dyn Read>)
                }
                None => Err(io::ErrorKind::NotFound.into()),
            };
            let (mut catalog, mut companion) =
                (OfflineCatalog::default(), CompanionIndex::default());
            let taken: Vec<bool> = strings(&case["offers"])
                .into_iter()
                .map(|path| catalog.offer(path, path) || companion.offer(path, path))
                .collect();
            games = companion.merge(games, &open, &|| false).expect("not cancelled");
            catalog.merge(&mut games, &open, &|| false, 3_000_000).expect("not cancelled");
            json!([taken, games])
        }
        other => panic!("unknown case {other}"),
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let case = serde_json::from_str(&line?).map_err(io::Error::other)?;
        writeln!(out, "{}", answer(&case))?;
    }
    out.flush()
}

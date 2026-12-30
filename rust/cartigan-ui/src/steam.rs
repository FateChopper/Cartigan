//! What Steam's store shows to everyone: covers, facts, pictures and trailers. It takes no account.

use std::collections::VecDeque;

use cartigan_core::scrape::{self, Details, escaped, printable, prose};
use serde_json::Value;

use crate::diary;

const SERVER: &str = "https://api.steampowered.com/";
/// Pictures of the store, for everyone.
const STORE_ART: &str = "https://shared.akamai.steamstatic.com/store_item_assets/";
const TRAILERS: &str = "https://video.akamai.steamstatic.com/store_trailers/";
/// Games that are looked up in the store with one question.
pub(crate) const BATCH: usize = 40;

fn plain(text: &Value) -> String {
    printable(text.as_str().unwrap_or(""), 100).trim().to_owned()
}

/// Asks the store about games. That takes no account.
pub(crate) fn store_question(numbers: &[u32]) -> String {
    let ids: Vec<Value> =
        numbers.iter().map(|number| serde_json::json!({ "appid": number })).collect();
    let question = serde_json::json!({
        "ids": ids,
        "context": { "language": "english", "country_code": "US" },
        "data_request": { "include_assets": true, "include_release": true, "include_basic_info": true,
            "include_screenshots": true, "include_trailers": true, "include_reviews": true },
    });
    format!(
        "{SERVER}IStoreBrowseService/GetItems/v1/?input_json={}",
        escaped(&question.to_string())
    )
}

/// What the store says about a game.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Item {
    pub number: u32,
    /// Upright covers, the sharpest first.
    pub covers: VecDeque<String>,
    /// The wide picture on its page.
    pub wide: Option<String>,
    pub developer: Option<String>,
    pub year: Option<String>,
    /// The rest, with whole addresses for its pictures.
    pub details: Details,
    /// The name of the game as a drawing.
    pub logo: String,
    /// A few seconds of its trailer.
    pub clip: Option<String>,
}

/// The year of a day, given in seconds since 1970.
fn year_of(seconds: i64) -> Option<String> {
    let (year, ..) = diary::date(seconds.div_euclid(86_400));
    (1980..=2100).contains(&year).then(|| year.to_string())
}

pub(crate) fn store_items(answer: &Value) -> Vec<Item> {
    let items = answer["response"]["store_items"].as_array().into_iter().flatten();
    items
        .filter(|item| item["success"].as_u64() == Some(1))
        .filter_map(|item| {
            let number = u32::try_from(item["appid"].as_u64()?).ok()?;
            let assets = &item["assets"];
            let form = assets["asset_url_format"].as_str().unwrap_or("");
            // The answer only names a place below the store's own.
            let safe = |text: &str| {
                text.bytes().all(|b| b.is_ascii_alphanumeric() || b"/_-.?=".contains(&b))
                    && !text.contains("..")
                    && !text.starts_with('/')
            };
            let link = |name: &str| {
                let file = assets[name].as_str().filter(|file| !file.is_empty())?;
                let (before, after) = form.split_once("${FILENAME}")?;
                let place = format!("{before}{file}{after}");
                safe(&place).then(|| format!("{STORE_ART}{place}"))
            };
            let covers = ["library_capsule_2x", "library_capsule"];
            // Only what the store shows to everybody.
            let shots = item["screenshots"]["all_ages_screenshots"].as_array();
            let shots = shots.into_iter().flatten().filter_map(|shot| shot["filename"].as_str());
            let shots = shots.filter(|file| safe(file)).map(|file| format!("{STORE_ART}{file}"));
            let trailers = item["trailers"]["highlights"].as_array().into_iter().flatten();
            let clip = trailers
                .filter(|trailer| trailer["all_ages"].as_bool() == Some(true))
                .flat_map(|trailer| trailer["microtrailer"].as_array().into_iter().flatten())
                .filter(|film| film["type"].as_str() == Some("video/mp4"))
                .filter_map(|film| film["filename"].as_str())
                .find(|file| safe(file))
                .map(|file| format!("{TRAILERS}{file}"));
            let kinds = item["categories"]["supported_player_categoryids"].as_array();
            let kinds: Vec<u64> =
                kinds.into_iter().flatten().filter_map(serde_json::Value::as_u64).collect();
            let liked = &item["reviews"]["summary_filtered"];
            let liked = liked["percent_positive"]
                .as_u64()
                .filter(|_| liked["review_count"].as_u64().is_some_and(|count| count >= 20));
            let released = item["release"]["steam_release_date"].as_i64();
            let maker = plain(&item["basic_info"]["developers"][0]["name"]);
            Some(Item {
                number,
                covers: covers.into_iter().filter_map(link).collect(),
                wide: link("header_2x").or_else(|| link("header")),
                developer: Some(maker).filter(|maker| !maker.is_empty()),
                year: released.filter(|day| *day > 0).and_then(year_of),
                details: Details {
                    about: item["basic_info"]["short_description"]
                        .as_str()
                        .and_then(|text| prose(text, scrape::ABOUT)),
                    players: scrape::players(kinds.contains(&2), kinds.iter().any(|k| *k != 2)),
                    rating: liked.and_then(|share| u8::try_from(share.min(100)).ok()),
                    day: released.filter(|day| *day > 0).map(|day| day.div_euclid(86_400)),
                    shots: shots.take(scrape::SHOTS).collect(),
                    backdrop: link("library_hero"),
                },
                logo: format!("{STORE_ART}steam/apps/{number}/logo.png"),
                clip,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_store_names_covers_and_facts() {
        let answer = serde_json::json!({ "response": { "store_items": [
            { "appid": 620, "success": 1, "name": "Amber Road",
              "assets": { "asset_url_format": "steam/apps/620/${FILENAME}?t=17",
                          "library_capsule": "ab12/library_600x900.jpg",
                          "library_capsule_2x": "library_600x900_2x.jpg", "header": "header.jpg" },
              "release": { "steam_release_date": 1_303_171_200 },
              "basic_info": { "developers": [{ "name": "Demo Works" }] } },
            { "appid": 5, "success": 1, "assets": {
              "asset_url_format": "../../${FILENAME}", "library_capsule": "x.jpg" } },
            { "appid": 6, "success": 15 },
        ] } });
        let items = store_items(&answer);
        assert_eq!(items.len(), 2);
        let base = "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/620/";
        assert_eq!(
            items[0].covers,
            [
                format!("{base}library_600x900_2x.jpg?t=17"),
                format!("{base}ab12/library_600x900.jpg?t=17")
            ]
        );
        assert_eq!(items[0].developer.as_deref(), Some("Demo Works"));
        assert_eq!(items[0].year.as_deref(), Some("2011"));
        assert!(items[1].covers.is_empty());
        assert!(store_question(&[620, 5]).contains("%22appid%22%3A620"));
    }

    #[test]
    fn years_change_on_new_years_day() {
        for (seconds, year) in [
            (1_293_839_999, "2010"),
            (1_293_840_000, "2011"),
            (1_703_980_800, "2023"),
            (1_704_067_200, "2024"),
            (1_735_603_200, "2024"),
            (1_735_689_600, "2025"),
        ] {
            assert_eq!(year_of(seconds).as_deref(), Some(year), "{seconds}");
        }
    }
}

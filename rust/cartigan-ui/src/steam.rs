//! The player's own Steam library and friends. Nothing is asked before the player entered a key of
//! their own, and nobody but Steam is asked. The library is kept on the device, so it is there
//! without a connection too.

use std::collections::{BTreeMap, VecDeque};

use cartigan_core::game::Game;
use cartigan_core::scrape::{self, Details, escaped, printable, prose};
use cartigan_core::systems::{self, STEAM};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::app::{App, Effect, LibraryState, Menu, Naming, Row, duration};
use crate::audio::Sound;
use crate::diary;
use crate::trophies::{Account, Secret, State};
use crate::tween::Tween;

const SERVER: &str = "https://api.steampowered.com/";
/// Pictures of the store, for everyone.
const STORE_ART: &str = "https://shared.akamai.steamstatic.com/store_item_assets/";
const TRAILERS: &str = "https://video.akamai.steamstatic.com/store_trailers/";
/// Games that are looked up in the store with one question.
pub(crate) const BATCH: usize = 40;
/// Steam's questions have numbers of their own, after those for RetroAchievements.
pub const FIRST: usize = 100;
const RESOLVE: usize = FIRST;
const GAMES: usize = FIRST + 1;
const FRIENDS: usize = FIRST + 2;
const PEOPLE: usize = FIRST + 3;
/// Steam answers about this many people at once. One of them is the player.
const MOST_FRIENDS: usize = 99;
/// Friends on the page.
const SHOWN: usize = 30;

/// A game that the player owns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owned {
    pub number: u32,
    pub name: String,
    /// Played anywhere, as Steam counts it.
    pub minutes: u32,
}

/// What stays on the device. It is in a file of its own, so it is never part of a backup.
#[derive(Clone, Serialize, Deserialize)]
pub struct Kept {
    pub account: Account,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub games: Vec<Owned>,
}

impl Kept {
    pub fn parse(text: &str) -> Option<Self> {
        let kept: Self = serde_json::from_str(text).ok()?;
        (!kept.account.user.is_empty() && !kept.account.key.is_empty()).then_some(kept)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Friend {
    pub name: String,
    /// Online, and not away.
    pub here: bool,
    pub away: bool,
    pub game: Option<String>,
}

impl Friend {
    fn text(&self) -> String {
        match &self.game {
            Some(game) => format!("Playing {game}"),
            None if self.here => "Online".into(),
            None if self.away => "Away".into(),
            None => "Offline".into(),
        }
    }

    /// Those who play first, then those who are there.
    fn rank(&self) -> u8 {
        match self {
            Self { game: Some(_), .. } => 0,
            Self { here: true, .. } => 1,
            Self { away: true, .. } => 2,
            _ => 3,
        }
    }
}

#[derive(Default)]
pub(crate) struct Steam {
    pub kept: Option<Kept>,
    pub state: State,
    pub friends: Vec<Friend>,
    /// The friends of the player are not for everyone, not even for their own key.
    hidden: bool,
    round: u32,
    /// Played minutes by the link of the game.
    minutes: BTreeMap<String, u32>,
}

fn number_id(user: &str) -> bool {
    user.len() == 17 && user.starts_with("7656") && user.bytes().all(|b| b.is_ascii_digit())
}

/// The name in the address of a profile, or its number, from whatever the player pasted.
fn profile_of(text: &str) -> &str {
    let text = text.trim().trim_end_matches('/');
    text.rsplit('/').next().unwrap_or(text)
}

fn plain(text: &Value) -> String {
    printable(text.as_str().unwrap_or(""), 100).trim().to_owned()
}

fn question(account: &Account, part: usize, friends: &[String]) -> Secret {
    let (user, key) = (escaped(&account.user), escaped(&account.key));
    Secret(match part {
        RESOLVE => {
            format!("{SERVER}ISteamUser/ResolveVanityURL/v1/?key={key}&vanityurl={user}")
        }
        GAMES => format!(
            "{SERVER}IPlayerService/GetOwnedGames/v1/?key={key}&steamid={user}\
             &include_appinfo=1&include_played_free_games=1"
        ),
        FRIENDS => {
            // Private lists stay private, also for the player's own key.
            format!(
                "{SERVER}ISteamUser/GetFriendList/v1/?key={key}&steamid={user}&relationship=friend"
            )
        }
        PEOPLE.. => {
            let all: Vec<&str> =
                std::iter::once(&*user).chain(friends.iter().map(String::as_str)).collect();
            format!(
                "{SERVER}ISteamUser/GetPlayerSummaries/v2/?key={key}&steamids={}",
                all.join(",")
            )
        }
        _ => String::new(),
    })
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

fn as_game(owned: &Owned) -> Option<Game> {
    let uri = systems::pc_link("steam", &owned.number.to_string())?;
    Some(Game {
        id: format!("steam:{}", owned.number),
        title: owned.name.clone(),
        // Its name is final, so nothing is cut from it.
        library_title: Some(owned.name.clone()),
        system: STEAM.into(),
        path: format!("Steam/{}.steam", owned.name.replace('/', " ")),
        uri,
        ..Game::default()
    })
}

impl App {
    /// Takes over what was kept on the device.
    pub fn set_steam(&mut self, kept: Option<Kept>) {
        self.steam.kept = kept;
        self.count_minutes();
    }

    /// What has to be kept on the device, or nothing.
    pub fn steam_kept(&self) -> Option<&Kept> {
        self.steam.kept.as_ref().filter(|kept| !kept.account.key.is_empty())
    }

    fn count_minutes(&mut self) {
        let games = self.steam.kept.iter().flat_map(|kept| &kept.games);
        let minutes = games.filter(|game| game.minutes > 0).filter_map(|game| {
            Some((systems::pc_link("steam", &game.number.to_string())?, game.minutes))
        });
        self.steam.minutes = minutes.collect();
    }

    /// The number of the owned game in the console.
    fn inserted_number(&self) -> Option<u32> {
        let id = &self.prefs.session.as_ref()?.id;
        match id.strip_prefix("steam:") {
            Some(number) => number.parse().ok(),
            // From a file.
            None => systems::steam_number(&self.games[self.index_of(id)?].uri),
        }
    }

    /// Entries of the same game: one that is owned, one from a file. What is written down about
    /// it stays, whichever of the two is there.
    pub(crate) fn same_on_steam(&self, files: &[Game], owned: &[Game]) -> Vec<(String, String)> {
        let files = files.iter().filter(|game| game.system == STEAM);
        let mut same: Vec<(String, String)> = files
            .filter_map(|game| {
                let number = systems::steam_number(&game.uri)?;
                Some((format!("steam:{number}"), game.id.clone()))
            })
            .collect();
        // Only the first of two files with the same number gets it.
        same.sort();
        same.dedup_by(|b, a| a.0 == b.0);
        let gone = self.games.iter().filter(|g| g.system == STEAM && !g.id.starts_with("steam:"));
        let there: BTreeMap<&str, &str> = owned.iter().map(|g| (&*g.uri, &*g.id)).collect();
        same.extend(
            gone.filter_map(|game| Some((game.id.clone(), (*there.get(&*game.uri)?).to_owned()))),
        );
        same
    }

    /// The games of the player's Steam library that aren't in a folder already. A hidden library
    /// still has the game in the console.
    pub(crate) fn steam_games(&self, there: &[Game]) -> Vec<Game> {
        let Some(kept) = self.steam_kept() else { return Vec::new() };
        let inserted = self.inserted_number();
        let had: std::collections::HashSet<&str> =
            there.iter().filter(|g| g.system == STEAM).map(|g| &*g.uri).collect();
        let shown = |game: &&Owned| self.prefs.steam_library || inserted == Some(game.number);
        let games = kept.games.iter().filter(shown).filter_map(as_game);
        games.filter(|game| !had.contains(&*game.uri)).collect()
    }

    /// How long a game was played, as Steam counts it.
    pub(crate) fn steam_seconds(&self, game: &Game) -> Option<u64> {
        self.steam.minutes.get(&game.uri).map(|minutes| u64::from(*minutes) * 60)
    }

    pub(crate) fn steam_time(&self, id: &str) -> Option<String> {
        if self.steam.minutes.is_empty() {
            return None;
        }
        duration(self.steam_seconds(&self.games[self.index_of(id)?])?)
    }

    pub(crate) fn ask_steam(&mut self, now: f64) {
        let Some(kept) = self.steam_kept() else { return };
        if self.steam.state == State::Asking {
            return;
        }
        let first = if number_id(&kept.account.user) { GAMES } else { RESOLVE };
        self.steam.round += 1;
        self.steam.state = State::Asking;
        self.ask_steam_part(first, &[]);
        self.animate(now, 0.05);
    }

    fn ask_steam_part(&mut self, part: usize, friends: &[String]) {
        let Some(kept) = &self.steam.kept else { return };
        let url = question(&kept.account, part, friends);
        self.effects.push(Effect::Ask { round: self.steam.round, part, url });
    }

    /// The window is new, and with the old one went the answer.
    pub(crate) fn forget_steam_question(&mut self) {
        if self.steam.state == State::Asking {
            self.steam.state = State::Unknown;
        }
    }

    pub(crate) fn steam_answered(
        &mut self,
        round: u32,
        part: usize,
        status: u16,
        body: &str,
        now: f64,
    ) {
        if round != self.steam.round || self.steam.state != State::Asking {
            return;
        }
        self.animate(now, 0.05);
        let inserted = self.inserted_number();
        let Some(kept) = &mut self.steam.kept else { return };
        let mut fail = |text| self.steam.state = State::Failed(text);
        let value: Value = match status {
            200 => serde_json::from_str(body).unwrap_or(Value::Null),
            // Who the friends are can be private. The rest works without them.
            401 | 403 | 404 if part == FRIENDS => Value::Null,
            0 => return fail("No connection. Your games stay as they are."),
            400 | 401 | 403 => return fail("Steam doesn't accept the key or the name."),
            429 => return fail("Asked too often. Try again later."),
            _ => return fail("Steam doesn't answer. Try again later."),
        };
        let mut friends = Vec::new();
        match part {
            RESOLVE => match value["response"]["steamid"].as_str().filter(|id| number_id(id)) {
                Some(id) => kept.account.user = id.to_owned(),
                None => return fail("Steam knows no profile with that name."),
            },
            GAMES => {
                let list = value["response"]["games"].as_array();
                let Some(list) = list else {
                    let hidden = value["response"].is_object();
                    return fail(if hidden {
                        "Steam hides your games. Make Game details public."
                    } else {
                        "Steam doesn't answer. Try again later."
                    });
                };
                let mut games: Vec<Owned> = list
                    .iter()
                    .filter_map(|game| {
                        let name = plain(&game["name"]);
                        Some(Owned {
                            number: u32::try_from(game["appid"].as_u64()?).ok()?,
                            name: Some(name).filter(|name| !name.is_empty())?,
                            minutes: game["playtime_forever"].as_u64().unwrap_or(0) as u32,
                        })
                    })
                    .collect();
                // Whatever Steam says, the game in the console stays in.
                let had = kept.games.iter().find(|game| Some(game.number) == inserted);
                if let Some(had) = had.filter(|had| games.iter().all(|g| g.number != had.number)) {
                    games.push(had.clone());
                }
                let names = |games: &[Owned]| -> Vec<(u32, String)> {
                    games.iter().map(|game| (game.number, game.name.clone())).collect()
                };
                // Only new games are worth sorting everything again.
                let changed = names(&games) != names(&kept.games);
                kept.games = games;
                self.count_minutes();
                if changed {
                    self.gather(now);
                }
            }
            FRIENDS => {
                let list = value["friendslist"]["friends"].as_array();
                self.steam.hidden = list.is_none();
                let list = list.into_iter().flatten();
                friends = list
                    .filter_map(|friend| friend["steamid"].as_str())
                    .filter(|id| number_id(id))
                    .take(MOST_FRIENDS)
                    .map(str::to_owned)
                    .collect();
            }
            _ => {
                let own = kept.account.user.clone();
                let mut all = Vec::new();
                for person in value["response"]["players"].as_array().into_iter().flatten() {
                    let name = plain(&person["personaname"]);
                    if person["steamid"].as_str() == Some(&own) {
                        kept.name = name;
                        continue;
                    }
                    let state = person["personastate"].as_u64().unwrap_or(0);
                    let game = plain(&person["gameextrainfo"]);
                    all.push(Friend {
                        name,
                        here: matches!(state, 1 | 2 | 5 | 6),
                        away: matches!(state, 3 | 4),
                        game: Some(game).filter(|game| !game.is_empty()),
                    });
                }
                all.sort_by_cached_key(|friend| (friend.rank(), friend.name.to_lowercase()));
                self.steam.friends = all;
                self.steam.state = State::Ready;
                return self.effects.push(Effect::SaveSteam);
            }
        }
        if part == GAMES {
            self.effects.push(Effect::SaveSteam);
        }
        self.ask_steam_part(part + 1, &friends);
    }

    /// Takes a name or a key from the keyboard. Returns what to ask next.
    pub(crate) fn steam_named(&mut self, naming: Naming, text: &str) -> Option<Naming> {
        if naming == Naming::SteamUser {
            // The key follows, and only both together are an account.
            let user = profile_of(text).to_owned();
            self.steam = Steam { round: self.steam.round + 1, ..Steam::default() };
            let account = Account { user, key: String::new() };
            self.steam.kept = Some(Kept { account, name: String::new(), games: Vec::new() });
            return Some(Naming::SteamKey);
        }
        if let Some(kept) = &mut self.steam.kept {
            kept.account.key = text.to_owned();
        }
        self.effects.push(Effect::SaveSteam);
        None
    }

    pub(crate) fn steam_line(&self) -> String {
        let Some(kept) = self.steam_kept() else {
            return "Optional. Nothing connects until you sign in.".into();
        };
        match &self.steam.state {
            State::Asking => "Asking Steam".into(),
            State::Failed(why) => (*why).into(),
            _ if kept.name.is_empty() => "Your library and your friends".into(),
            _ => kept.name.clone(),
        }
    }

    pub(crate) fn steam_rows(&self) -> Vec<Row> {
        let Some(kept) = self.steam_kept() else {
            return vec![Row::SteamSignIn, Row::SteamSite];
        };
        let friends = &self.steam.friends;
        let minutes: u64 = kept.games.iter().map(|game| u64::from(game.minutes)).sum();
        // First is something that a quick press can't change.
        let mut rows = vec![Row::Fact("Played on Steam", format!("{} h", minutes / 60))];
        if self.steam.state == State::Ready {
            let shown = friends.iter().take(SHOWN);
            rows.extend(shown.map(|friend| Row::Friend(friend.name.clone(), friend.text())));
            if self.steam.hidden {
                rows.push(Row::Fact("Friends", "Your friends list is private".into()));
            } else if friends.is_empty() {
                rows.push(Row::Fact("Friends", "None yet".into()));
            }
        }
        rows.extend([Row::SteamLibrary, Row::SteamRefresh, Row::SteamSignOut]);
        rows
    }

    pub(crate) fn steam_text(&self, row: &Row) -> (String, String) {
        let count = self.steam_kept().map_or(0, |kept| kept.games.len());
        let (label, value) = match row {
            Row::SteamLibrary if self.prefs.steam_library => (
                "Steam library in your collection",
                if count == 1 { "1 game".into() } else { format!("{count} games") },
            ),
            Row::SteamLibrary => ("Steam library in your collection", "Hidden".into()),
            Row::SteamSignIn => ("Sign in", "Profile and web API key".into()),
            Row::SteamSignOut => ("Remove the account", "From this device".into()),
            Row::SteamRefresh => ("Look again", String::new()),
            Row::SteamSite => ("Get your key", "In your browser".into()),
            _ => ("", String::new()),
        };
        (label.into(), value)
    }

    pub(crate) fn use_steam(&mut self, row: &Row, now: f64) {
        let leaves = matches!(row, Row::SteamSignIn | Row::SteamSignOut);
        if leaves && self.inserted_number().is_some() {
            return self.say("Eject the Steam game in the console first", now);
        }
        match row {
            Row::SteamSignIn => return self.ask_name(Naming::SteamUser, String::new(), now),
            Row::SteamSite => {
                self.effects.push(Effect::OpenAny(crate::app::Any::SteamKey));
                return self.sound(Sound::Select);
            }
            Row::SteamRefresh => self.ask_steam(now),
            Row::SteamLibrary => {
                self.prefs.steam_library = !self.prefs.steam_library;
                self.save();
                self.gather(now);
            }
            Row::SteamSignOut => {
                self.steam = Steam { round: self.steam.round + 1, ..Steam::default() };
                self.panel_row = 0;
                self.page_scroll = Tween::still(0.0);
                self.effects.push(Effect::SaveSteam);
                self.gather(now);
                self.say("Your Steam account is gone from this device", now);
            }
            _ => return,
        }
        self.sound(Sound::Select);
        self.animate(now, 0.05);
    }

    pub(crate) fn open_steam(&mut self, now: f64) {
        self.open_menu(Menu::Steam, now);
        self.ask_steam(now);
    }

    /// Puts the player's folders and their Steam library together.
    pub fn gather(&mut self, now: f64) {
        if self.library == LibraryState::Missing && self.steam_games(&[]).is_empty() {
            return;
        }
        let scanning = self.library == LibraryState::Scanning;
        self.arrange_games(now);
        if scanning {
            self.library = LibraryState::Scanning;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_asks_steam_and_hides_the_key() {
        let account = Account { user: "a b&c".into(), key: "s&x".into() };
        for part in RESOLVE..=PEOPLE {
            let url = question(&account, part, &["76561190000000001".into()]);
            assert!(url.0.starts_with(SERVER) && url.0.contains("key=s%26x"), "{}", url.0);
            assert!(!format!("{url:?}").contains('%'));
        }
        assert_eq!(profile_of(" https://steamcommunity.com/id/mira/ "), "mira");
        assert_eq!(profile_of("76561190000000001"), "76561190000000001");
    }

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

//! What RetroAchievements knows about the player. Nothing is asked before there is an account, and
//! nobody else is asked.

use std::fmt;

use cartigan_core::scrape::{escaped, printable};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const SERVER: &str = "https://retroachievements.org/API/";

/// Text that never shows up in a log.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(pub String);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("(secret)")
    }
}

/// Kept in a file of its own, so it is never part of a backup.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub user: String,
    pub key: String,
}

impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Account")
    }
}

/// The questions that Cartigan asks, in this order.
pub const PARTS: usize = 3;

impl Account {
    pub fn parse(text: &str) -> Option<Self> {
        let account: Self = serde_json::from_str(text).ok()?;
        (!account.user.is_empty() && !account.key.is_empty()).then_some(account)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn url(&self, part: usize) -> Secret {
        let question = [
            "API_GetUserProfile.php?",
            "API_GetUserRecentlyPlayedGames.php?c=12&",
            "API_GetUserRecentAchievements.php?m=43200&",
        ][part.min(PARTS - 1)];
        self.ask(question)
    }

    /// The question about one game and every badge in it.
    pub fn page_url(&self, game: u32) -> Secret {
        self.ask(&format!("API_GetGameInfoAndUserProgress.php?g={game}&"))
    }

    fn ask(&self, question: &str) -> Secret {
        Secret(format!("{SERVER}{question}u={}&y={}", escaped(&self.user), escaped(&self.key)))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Unknown,
    Asking,
    Ready,
    Failed(&'static str),
}

/// A game and how much of it is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub id: u32,
    pub title: String,
    pub console: String,
    /// Its icon on the picture server, without the end of the name.
    pub icon: Option<String>,
    pub got: u64,
    /// How many of them in hardcore.
    pub hard: u64,
    pub of: u64,
    /// The day it was played last.
    pub day: Option<i64>,
}

impl Progress {
    pub fn share(&self) -> f32 {
        if self.of == 0 { 0.0 } else { (self.got as f32 / self.of as f32).min(1.0) }
    }
}

/// One achievement.
#[derive(Debug, Clone, PartialEq)]
pub struct Badge {
    pub title: String,
    pub about: String,
    pub points: u64,
    /// Its picture on the picture server, without the end of the name. Gray until it is unlocked.
    pub picture: Option<String>,
    /// The day it was unlocked.
    pub day: Option<i64>,
    pub hard: bool,
    /// How many of the players have it, from 0 to 1.
    pub share: Option<f32>,
    pub game: u32,
    /// Empty on the page of that game.
    pub game_title: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trophies {
    pub state: State,
    pub points: u64,
    pub softcore: u64,
    pub games: Vec<Progress>,
    /// Achievements of the last month, newest first.
    pub latest: Vec<Badge>,
}

/// Numbers can come as text.
fn number(value: &Value, name: &str) -> u64 {
    match &value[name] {
        Value::String(text) => text.parse().unwrap_or(0),
        other => other.as_u64().unwrap_or(0),
    }
}

fn text(value: &Value, name: &str) -> String {
    printable(value[name].as_str().unwrap_or(""), 80)
}

fn small(value: &Value, name: &str) -> u32 {
    u32::try_from(number(value, name)).unwrap_or(0)
}

/// The day of a time such as `2024-05-01 18:20:00`.
fn day(value: &Value, name: &str) -> Option<i64> {
    let mut parts = value[name].as_str()?.get(..10)?.splitn(3, '-').map(|n| n.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if !(1970..3000).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Years start in March here, so a leap day comes last.
    let (year, month) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let before = 365 * year + year / 4 - year / 100 + year / 400 - 719_468;
    Some(before + (153 * month + 2) / 5 + day - 1)
}

/// A picture on the server, if its name is as plain as all of them are.
fn picture(folder: &str, name: &str, end: &str) -> Option<String> {
    let plain = (1..=24).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric());
    plain.then(|| format!("{folder}/{name}{end}"))
}

/// The icon of a game from a path such as `/Images/067895.png`.
fn icon(value: &Value) -> Option<String> {
    let path = value["ImageIcon"].as_str()?;
    picture("Images", path.strip_prefix("/Images/")?.strip_suffix(".png")?, "")
}

fn badge_name(value: &Value) -> String {
    match &value["BadgeName"] {
        Value::String(name) => name.clone(),
        other => other.as_u64().map(|name| name.to_string()).unwrap_or_default(),
    }
}

/// What a server said, or what to tell the player.
fn said(status: u16, body: &str) -> Result<Value, &'static str> {
    match status {
        200 => Ok(serde_json::from_str(body).unwrap_or(Value::Null)),
        0 => Err("No connection. Try again later."),
        401 | 403 | 404 | 422 => Err("Check the username and the web API key."),
        429 => Err("Asked too often. Try again later."),
        _ => Err("RetroAchievements doesn't answer. Try again later."),
    }
}

/// Every badge of a game. What is missing comes first, with what most players have in front, and
/// then what is unlocked, newest first.
pub fn page_of(game: u32, status: u16, body: &str) -> Result<Vec<Badge>, &'static str> {
    let value = said(status, body)?;
    if small(&value, "ID") != game {
        return Err("RetroAchievements doesn't answer. Try again later.");
    }
    let players =
        number(&value, "NumDistinctPlayers").max(number(&value, "NumDistinctPlayersCasual"));
    let list = value["Achievements"].as_object().into_iter().flat_map(|all| all.values());
    let mut badges: Vec<Badge> = list
        .map(|row| {
            let hard = day(row, "DateEarnedHardcore");
            let earned = hard.or_else(|| day(row, "DateEarned"));
            let end = if earned.is_some() { "" } else { "_lock" };
            Badge {
                title: text(row, "Title"),
                about: printable(row["Description"].as_str().unwrap_or(""), 240),
                points: number(row, "Points"),
                picture: picture("Badge", &badge_name(row), end),
                day: earned,
                hard: hard.is_some(),
                share: (players > 0)
                    .then(|| (number(row, "NumAwarded") as f32 / players as f32).min(1.0)),
                game,
                game_title: String::new(),
            }
        })
        .collect();
    badges.sort_by(|a, b| {
        let order = a.day.is_some().cmp(&b.day.is_some()).then(b.day.cmp(&a.day));
        order.then(b.share.unwrap_or(0.0).total_cmp(&a.share.unwrap_or(0.0)))
    });
    Ok(badges)
}

impl Trophies {
    /// Takes the answer to one question. `status` is the HTTP status, or 0 without a connection.
    pub fn answer(&mut self, account: &Account, part: usize, status: u16, body: &str) {
        let fail = |text| State::Failed(text);
        let value = match said(status, body) {
            Ok(value) => value,
            Err(why) => return self.state = fail(why),
        };
        let list = || value.as_array().into_iter().flatten().filter(|row| row.is_object());
        match part {
            0 if !text(&value, "User").eq_ignore_ascii_case(&account.user) => {
                self.state = fail("Check the username and the web API key.");
            }
            0 => {
                self.points = number(&value, "TotalPoints");
                self.softcore = number(&value, "TotalSoftcorePoints");
            }
            1 => {
                self.games = list()
                    .map(|row| Progress {
                        id: small(row, "GameID"),
                        title: text(row, "Title"),
                        console: text(row, "ConsoleName"),
                        icon: icon(row),
                        got: number(row, "NumAchieved"),
                        hard: number(row, "NumAchievedHardcore"),
                        day: day(row, "LastPlayed"),
                        of: number(row, "NumPossibleAchievements")
                            .max(number(row, "AchievementsTotal")),
                    })
                    .take(12)
                    .collect();
            }
            _ => {
                self.latest = list()
                    .map(|row| Badge {
                        title: text(row, "Title"),
                        about: printable(row["Description"].as_str().unwrap_or(""), 240),
                        points: number(row, "Points"),
                        picture: picture("Badge", &badge_name(row), ""),
                        day: day(row, "Date"),
                        hard: number(row, "HardcoreMode") > 0,
                        share: None,
                        game: small(row, "GameID"),
                        game_title: text(row, "GameTitle"),
                    })
                    .take(12)
                    .collect();
                if self.state == State::Asking {
                    self.state = State::Ready;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account() -> Account {
        Account { user: "Some One&u=x".into(), key: "k3y".into() }
    }

    #[test]
    fn only_asks_retroachievements_and_hides_the_key() {
        for part in 0..PARTS {
            let url = account().url(part);
            assert!(url.0.starts_with("https://retroachievements.org/API/"));
            assert!(url.0.ends_with("u=Some%20One%26u%3Dx&y=k3y"), "{}", url.0);
            assert_eq!(format!("{url:?} {:?}", account()), "(secret) Account");
        }
    }

    #[test]
    fn reads_the_answers() {
        let account = Account { user: "Max".into(), key: "k".into() };
        let mut trophies = Trophies { state: State::Asking, ..Trophies::default() };
        trophies.answer(
            &account,
            0,
            200,
            r#"{"User":"max","TotalPoints":"1200","TotalSoftcorePoints":30}"#,
        );
        trophies.answer(
            &account,
            1,
            200,
            r#"[{"GameID":7,"Title":"One","ConsoleName":"SNES","ImageIcon":"/Images/067895.png",
                "NumAchieved":3,"NumPossibleAchievements":9,"LastPlayed":"1970-01-03 10:00:00"},
                {"Title":"Two","ImageIcon":"/Images/../x.png"}]"#,
        );
        trophies.answer(
            &account,
            2,
            200,
            r#"[{"Title":"First","GameTitle":"One","GameID":7,"BadgeName":"66952","Points":5,
                "HardcoreMode":1,"Date":"2024-03-01 00:00:00"}, 7]"#,
        );
        assert_eq!((trophies.points, trophies.softcore), (1200, 30));
        let game = &trophies.games[0];
        assert_eq!((game.id, game.got, game.of, game.day), (7, 3, 9, Some(2)));
        assert_eq!(game.icon.as_deref(), Some("Images/067895"));
        assert_eq!(trophies.games[1].icon, None, "only plain names");
        assert_eq!(trophies.latest.len(), 1);
        let badge = &trophies.latest[0];
        assert_eq!(badge.picture.as_deref(), Some("Badge/66952"));
        assert_eq!((badge.game, badge.hard, badge.day), (7, true, Some(19_783)));
        assert_eq!(trophies.state, State::Ready);
    }

    #[test]
    fn the_easiest_missing_badge_comes_first() {
        let body = r#"{"ID":7,"NumDistinctPlayers":100,"Achievements":{
            "1":{"Title":"Rare","BadgeName":"1","NumAwarded":2},
            "2":{"Title":"Mine","BadgeName":"2","NumAwarded":90,"DateEarned":"2024-03-01 00:00:00"},
            "3":{"Title":"Common","BadgeName":"../3","NumAwarded":60}}}"#;
        let badges = page_of(7, 200, body).unwrap();
        let titles: Vec<&str> = badges.iter().map(|badge| &*badge.title).collect();
        assert_eq!(titles, ["Common", "Rare", "Mine"]);
        assert_eq!(badges[0].picture, None);
        assert_eq!(badges[1].picture.as_deref(), Some("Badge/1_lock"));
        assert_eq!(badges[2].picture.as_deref(), Some("Badge/2"));
        assert!(page_of(8, 200, body).is_err() && page_of(7, 401, "").is_err());
        // A game without any comes with an empty list instead.
        assert!(page_of(7, 200, r#"{"ID":7,"Achievements":[]}"#).unwrap().is_empty());
    }

    #[test]
    fn a_wrong_key_or_nonsense_fails() {
        let account = Account { user: "Max".into(), key: "k".into() };
        for (status, body) in [(401, ""), (200, "<html>"), (200, "[]"), (0, ""), (503, "")] {
            let mut trophies = Trophies { state: State::Asking, ..Trophies::default() };
            trophies.answer(&account, 0, status, body);
            assert!(matches!(trophies.state, State::Failed(_)), "{status} {body}");
        }
    }
}

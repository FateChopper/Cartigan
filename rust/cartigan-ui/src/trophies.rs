//! What RetroAchievements knows about the player. Nothing is asked before there is an account, and
//! nobody else is asked.

use std::fmt;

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
            "API_GetUserRecentlyPlayedGames.php?c=5&",
            "API_GetUserRecentAchievements.php?m=43200&",
        ][part.min(PARTS - 1)];
        Secret(format!("{SERVER}{question}u={}&y={}", escaped(&self.user), escaped(&self.key)))
    }
}

fn escaped(text: &str) -> String {
    use fmt::Write;
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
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
    pub title: String,
    pub got: u64,
    pub of: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trophies {
    pub state: State,
    pub points: u64,
    pub softcore: u64,
    pub games: Vec<Progress>,
    /// Achievements of the last month with the game they belong to, newest first.
    pub latest: Vec<(String, String)>,
}

/// Numbers can come as text.
fn number(value: &Value, name: &str) -> u64 {
    match &value[name] {
        Value::String(text) => text.parse().unwrap_or(0),
        other => other.as_u64().unwrap_or(0),
    }
}

fn text(value: &Value, name: &str) -> String {
    let text = value[name].as_str().unwrap_or("");
    text.chars().filter(|c| !c.is_control()).take(80).collect()
}

impl Trophies {
    /// Takes the answer to one question. `status` is the HTTP status, or 0 without a connection.
    pub fn answer(&mut self, account: &Account, part: usize, status: u16, body: &str) {
        let fail = |text| State::Failed(text);
        let value: Value = match status {
            200 => serde_json::from_str(body).unwrap_or(Value::Null),
            0 => return self.state = fail("No connection. Try again later."),
            401 | 403 | 404 | 422 => {
                return self.state = fail("Check the username and the web API key.");
            }
            429 => return self.state = fail("Asked too often. Try again later."),
            _ => return self.state = fail("RetroAchievements doesn't answer. Try again later."),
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
                        title: text(row, "Title"),
                        got: number(row, "NumAchieved"),
                        of: number(row, "NumPossibleAchievements")
                            .max(number(row, "AchievementsTotal")),
                    })
                    .take(5)
                    .collect();
            }
            _ => {
                self.latest = list()
                    .map(|row| (text(row, "Title"), text(row, "GameTitle")))
                    .take(5)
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
            r#"[{"Title":"One","NumAchieved":3,"NumPossibleAchievements":9}]"#,
        );
        trophies.answer(&account, 2, 200, r#"[{"Title":"First","GameTitle":"One"}, 7]"#);
        assert_eq!((trophies.points, trophies.softcore), (1200, 30));
        assert_eq!(trophies.games, [Progress { title: "One".into(), got: 3, of: 9 }]);
        assert_eq!(trophies.latest, [("First".to_owned(), "One".to_owned())]);
        assert_eq!(trophies.state, State::Ready);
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

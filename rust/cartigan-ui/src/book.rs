//! LaunchBox and ArcadeDB in a search. The first gives everything about all games in one file, the
//! second answers for one arcade game at a time.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cartigan_core::book::{Book, Page, shelves};
use cartigan_core::scrape::{ABOUT, Details, Wanted, prose};
use cartigan_core::systems;
use serde_json::Value;

use crate::app::App;
use crate::details::{BOOK, Kind};
use crate::finds::Task;
use crate::sources;

/// The whole database, about 110 MB. Its makers offer it to other apps, new every day.
const BOOK_LINK: &str = "https://gamesdb.launchbox-app.com/Metadata.zip";
/// The platform stopped reading because [`Shelf::stop`] said so.
const HELD: u16 = 499;
/// The connection costs money.
const METERED: u16 = 412;

/// Where the book is.
#[derive(Debug, Default)]
pub(crate) struct Shelf {
    state: State,
    /// Games whose cover waits for it.
    waiting: Vec<String>,
    /// Pictures for games, to use when nobody else has some.
    leaves: BTreeMap<String, Page>,
    stop: Arc<AtomicBool>,
    /// Games with a picture there that got lost.
    torn: BTreeSet<String>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum State {
    /// This search does without it.
    #[default]
    Closed,
    Open,
    Read,
}

impl Shelf {
    /// It is on its way, or will be soon.
    pub fn is_open(&self) -> bool {
        self.state == State::Open
    }

    pub fn tear(&mut self, game: &str) {
        self.torn.insert(game.to_owned());
    }

    pub fn hold(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl App {
    /// Whether the book may have a game. During a search only if this one reads it.
    pub(crate) fn in_book(&self, index: usize) -> bool {
        let there = !shelves(&self.games[index].system).is_empty()
            && systems::steam_number(&self.games[index].uri).is_none();
        there && (!self.scraper.running || self.scraper.book.state != State::Closed)
    }

    /// This search read the book, and nothing from it got lost for a game.
    pub(crate) fn was_in_book(&self, game: &str) -> bool {
        self.scraper.book.state == State::Read && !self.scraper.book.torn.contains(game)
    }

    /// The book comes along if it wasn't asked about some game yet. For a single game it is too
    /// large.
    pub(crate) fn open_book(&mut self, only: Option<usize>) {
        self.scraper.book.state = State::Open;
        let fresh = |index: usize| {
            let looked = self.finds.get(&self.games[index].id).map_or(0, |find| find.more.looked);
            looked & BOOK == 0 && self.in_book(index) && self.wants_more(index)
        };
        if only.is_some() || !(0..self.games.len()).any(fresh) {
            self.scraper.book.state = State::Closed;
        }
    }

    pub(crate) fn close_book(&mut self) {
        self.scraper.book.hold();
        self.scraper.book = Shelf::default();
        self.book = None;
    }

    /// Prepares the list of games that the platform's pieces are compared with.
    pub(crate) fn next_book(&mut self) -> String {
        let wants = |index: &usize| {
            let id = &self.games[*index].id;
            self.in_book(*index) && (self.scraper.more.contains(id) || !self.has_cover(*index))
        };
        let games = (0..self.games.len()).filter(wants).map(|index| {
            let game = &self.games[index];
            let wanted = Wanted::new(&game.path, &self.names[index]);
            (game.id.clone(), game.system.as_str(), wanted)
        });
        let stop = Arc::new(AtomicBool::new(false));
        let book = Book::new(games.collect(), stop.clone());
        self.book = Some(Box::new(book));
        self.scraper.book.stop = stop;
        BOOK_LINK.into()
    }

    /// A game asks for its cover. Returns whether it gets one, or waits.
    pub(crate) fn ask_book(&mut self, game: &str) -> bool {
        if self.scraper.book.is_open() {
            self.scraper.book.waiting.push(game.to_owned());
            return true;
        }
        let page = self.scraper.book.leaves.get_mut(game);
        let urls: VecDeque<String> =
            page.map(|page| std::mem::take(&mut page.covers).into()).unwrap_or_default();
        if urls.is_empty() {
            return false;
        }
        self.scraper.tasks.push_front(Task::Cover { game: game.to_owned(), urls });
        true
    }

    pub(crate) fn read_book(&mut self, pages: Vec<(String, Page)>) {
        self.scraper.book.state = State::Read;
        for (game, mut page) in pages {
            let Some(index) = self.index_of(&game) else { continue };
            for (field, fact) in std::mem::take(&mut page.facts).into_iter().enumerate() {
                if let Some(fact) = fact {
                    self.learn_fact(index, field, fact);
                }
            }
            self.learn_details(index, std::mem::take(&mut page.details), "LaunchBox");
            self.plan(index, Kind::Backdrop, std::mem::take(&mut page.backdrops).into());
            self.scraper.book.leaves.insert(game, page);
        }
        self.leave_book();
    }

    /// The games that waited for the book go on.
    fn leave_book(&mut self) {
        self.scraper.lists_through();
        for game in std::mem::take(&mut self.scraper.book.waiting) {
            if !self.ask_book(&game) {
                self.next_turn(game);
            }
        }
    }

    pub(crate) fn book_failed(&mut self, status: u16) {
        self.book = None;
        // It also stops when it can't be read, and then it wouldn't go better the next time.
        if status == HELD && self.scraper.book.stop.load(Ordering::Relaxed) {
            // It begins again when the player is back.
            return self.scraper.tasks.push_front(Task::Book);
        }
        if status == METERED {
            self.scraper.problem = Some("LaunchBox has 110 MB to read, so it waits for Wi-Fi.");
        }
        self.scraper.book.state = State::Closed;
        self.leave_book();
    }

    /// Whether Wikidata may still know something that nobody said.
    pub(crate) fn wants_wiki(&self, system: &str, articles: bool) -> bool {
        if articles {
            let silent =
                |index: usize| self.about_of(index).is_none() || self.players_of(index).is_none();
            return self.wanting(system).into_iter().any(silent);
        }
        (0..self.games.len()).any(|index| {
            self.games[index].system == system
                && (self.genre_of(index).is_none()
                    || self.developer_of(index).is_none()
                    || self.year_of(index).is_none())
        })
    }

    /// The smaller pictures of the others are here. The book has some for what is still without.
    /// Returns whether there is anything to ask.
    pub(crate) fn use_leaves(&mut self) -> bool {
        for (game, page) in std::mem::take(&mut self.scraper.book.leaves) {
            let Some(index) = self.index_of(&game) else { continue };
            if !page.covers.is_empty() && (!self.has_cover(index) || self.makes_do(index)) {
                self.scraper.tasks.push_back(Task::Cover { game, urls: page.covers.into() });
            }
            self.plan(index, Kind::Logo, page.logos.into());
            let there = self.sure_of(index, Kind::Shot);
            for shot in page.shots.into_iter().take(2_usize.saturating_sub(there)) {
                self.plan(index, Kind::Shot, [shot].into());
            }
        }
        !self.scraper.tasks.is_empty()
    }

    pub(crate) fn read_cabinet(&mut self, game: &str, found: &Value) {
        let Some(index) = self.index_of(game) else { return };
        let found = &found["result"][0];
        let text = |name: &str| found[name].as_str().map(str::trim).filter(|text| !text.is_empty());
        let link = |name: &str| {
            let home = format!("https://{}/media/", sources::CABINETS);
            text(name).filter(|url| url.starts_with(&home)).map(str::to_owned)
        };
        let genre = text("genre").and_then(|kind| kind.split(" / ").next());
        for (field, fact) in [genre, text("manufacturer"), text("year")].into_iter().enumerate() {
            if let Some(fact) = fact.and_then(|fact| cartigan_core::scrape::clean(field, fact)) {
                self.learn_fact(index, field, fact);
            }
        }
        let count = found["players"].as_u64().or_else(|| text("players")?.parse().ok());
        let details = Details {
            about: text("history").and_then(story),
            players: match count {
                Some(1) => Some("1 player".into()),
                Some(most @ 2..=16) => Some(format!("1 to {most} players")),
                _ => None,
            },
            ..Details::default()
        };
        self.learn_details(index, details, "ArcadeDB, arcade-history.com");
        self.plan(index, Kind::Clip, link("url_video_shortplay").into_iter().collect());
        let page = Page {
            covers: link("url_image_flyer").into_iter().collect(),
            shots: [link("url_image_ingame"), link("url_image_title")]
                .into_iter()
                .flatten()
                .collect(),
            logos: link("url_image_marquee").into_iter().collect(),
            ..Page::default()
        };
        self.scraper.book.leaves.insert(game.to_owned(), page);
    }
}

/// The part of a history that tells about the game. It comes after the line with its maker, and
/// before the first chapter such as `- TECHNICAL -`.
fn story(text: &str) -> Option<String> {
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let told: Vec<&str> = lines
        .skip_while(|line| !line.contains("(c)"))
        .skip(1)
        .take_while(|line| !(line.starts_with("- ") && line.ends_with(" -")))
        .collect();
    let told = told.join(" ");
    // Some only point to another version.
    prose(&told, ABOUT).filter(|told| told.len() > 60 && !told.contains("please see the"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_story_has_no_chapters() {
        let text = "Arcade Video game published 40 years ago:\r\n\r\nHarbor Patrol (c) 1984 Tidewater.\r\n\r\n\
            Keep the harbor safe from smugglers through sixteen long and foggy nights.\r\n\r\n\
            - TECHNICAL -\r\n\r\nBoard 12";
        let told = "Keep the harbor safe from smugglers through sixteen long and foggy nights.";
        assert_eq!(super::story(text).as_deref(), Some(told));
        assert_eq!(super::story("Only a line."), None);
    }
}

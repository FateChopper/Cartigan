//! What a search finds about a game besides its cover: a description, pictures from the game, its
//! logo, a wide picture for behind it, a short video, and how many can play. The player's own files
//! always come first, and everything found is only added where they have nothing.

use std::collections::VecDeque;

use cartigan_core::scrape::{self, Names, SHOTS, Wanted, libraries, prose};
use cartigan_core::systems;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::app::{App, Effect};
use crate::audio::Sound;
use crate::diary;
use crate::finds::{Task, by_id, file_name, grid_url, picture_link};
use crate::prefs::NO_LIMIT;
use crate::sources::{self, Site};
use crate::steam::{self, Item};

/// Megabytes that videos may take. The first one turns them off. Pictures other than covers have the
/// same choices, and no limit as the last one.
pub const SIZES: [u16; 7] = [0, 250, 500, 1000, 2000, 4000, NO_LIMIT];

// What was asked about a game already. A new source, or videos, are worth another look.
const FREE: u8 = 1;
const IGDB: u8 = 2;
const GRIDS: u8 = 4;
const FILMS: u8 = 8;
pub(crate) const BOOK: u8 = 16;
const CABINETS: u8 = 32;

/// Something for a game that is a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    Shot,
    Logo,
    Backdrop,
    Clip,
}

impl Kind {
    fn most(self) -> usize {
        if self == Self::Shot { SHOTS } else { 1 }
    }

    fn is_film(self) -> bool {
        self == Self::Clip
    }

    fn ending(self) -> &'static str {
        if self == Self::Clip { "mp4" } else { "webp" }
    }
}

/// The part of [`crate::finds::Find`] that isn't about the cover.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct More {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// Who wrote that.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub players: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    /// Days since 1970 when it came out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day: Option<i64>,
    /// Files in Cartigan's own folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shots: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip: Option<String>,
    /// The sources that were asked for it.
    pub looked: u8,
}

impl More {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn files(&self) -> impl Iterator<Item = &String> {
        self.logo.iter().chain(&self.backdrop).chain(&self.shots).chain(&self.clip)
    }

    /// Forgets the files that are gone, and that they were ever looked for.
    pub(crate) fn check(&mut self, there: impl Fn(&str) -> bool) {
        let had = self.files().count();
        for slot in [&mut self.logo, &mut self.backdrop, &mut self.clip] {
            slot.take_if(|file| !there(file));
        }
        self.shots.retain(|file| there(file));
        if self.files().count() < had {
            self.looked = 0;
        }
    }

    fn count(&self, kind: Kind) -> usize {
        match kind {
            Kind::Shot => self.shots.len(),
            Kind::Logo => usize::from(self.logo.is_some()),
            Kind::Backdrop => usize::from(self.backdrop.is_some()),
            Kind::Clip => usize::from(self.clip.is_some()),
        }
    }
}

/// A picture for the page of a game, and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Still {
    pub uri: String,
    pub wide: bool,
}

impl App {
    fn more_of(&self, index: usize) -> Option<&More> {
        self.find_of(index).map(|find| &find.more)
    }

    pub(crate) fn about_of(&self, index: usize) -> Option<&str> {
        let own = self.games[index].description.as_deref();
        own.or_else(|| self.more_of(index)?.about.as_deref())
    }

    /// Who wrote the description, if it was found online.
    pub(crate) fn author_of(&self, index: usize) -> Option<&str> {
        let own = self.games[index].description.is_some();
        self.more_of(index).filter(|_| !own)?.from.as_deref()
    }

    pub(crate) fn players_of(&self, index: usize) -> Option<String> {
        match self.games[index].players.as_deref().map(str::trim) {
            Some("1") => Some("1 player".into()),
            Some(count) => Some(format!("{} players", count.replace('-', " to "))),
            None => self.more_of(index)?.players.clone(),
        }
    }

    pub(crate) fn rating_of(&self, index: usize) -> Option<u8> {
        self.games[index].rating.or_else(|| self.more_of(index)?.rating)
    }

    /// The day that the game came out, or only the year.
    pub(crate) fn released(&self, index: usize) -> Option<String> {
        let own = self.games[index].release_date.as_deref();
        let own = own.and_then(|date| {
            let part = |from: usize, to: usize| date.get(from..to)?.parse::<usize>().ok();
            let (year, month, day) = (part(0, 4)?, part(4, 6)?, part(6, 8)?);
            // Some lists write the first of January when they only know the year.
            let whole =
                (1..=12).contains(&month) && (1..=31).contains(&day) && (month, day) != (1, 1);
            (whole && year > 0).then(|| format!("{} {day}, {year}", diary::MONTHS[month - 1]))
        });
        let year = self.year_of(index);
        own.or_else(|| {
            let day = self.more_of(index)?.day?;
            let text = format!("{}, {}", diary::date_text(day), diary::date(day).0);
            // Another date belongs to another release.
            year.is_none_or(|year| text.ends_with(year)).then_some(text)
        })
        .or_else(|| year.map(str::to_owned))
    }

    pub(crate) fn logo_of(&self, index: usize) -> Option<String> {
        let own = self.games[index].logo.clone();
        own.or_else(|| Some(self.art_uri(self.more_of(index)?.logo.as_ref()?)))
    }

    pub(crate) fn backdrop_of(&self, index: usize) -> Option<String> {
        let own = self.games[index].backdrop.clone();
        own.or_else(|| Some(self.art_uri(self.more_of(index)?.backdrop.as_ref()?)))
    }

    /// A video to play without sound. The switch only counts for those that were found.
    pub(crate) fn clip_of(&self, index: usize) -> Option<String> {
        let own = self.games[index].video.clone();
        own.or_else(|| Some(self.art_uri(self.more_of(index)?.clip.as_ref()?)))
    }

    /// Pictures from the game, the player's own first.
    pub(crate) fn shots_of(&self, index: usize) -> Vec<String> {
        let own = self.games[index].shots.iter().cloned();
        let found = self.more_of(index).into_iter().flat_map(|more| &more.shots);
        own.chain(found.map(|file| self.art_uri(file))).take(SHOTS).collect()
    }

    /// Everything for the page of a game: its pictures, and the wide one last.
    pub(crate) fn stills_of(&self, index: usize) -> Vec<Still> {
        let shots = self.shots_of(index).into_iter().map(|uri| Still { uri, wide: false });
        shots.chain(self.backdrop_of(index).map(|uri| Still { uri, wide: true })).collect()
    }

    // The search --------------------------------------------------------------------------------

    /// How many of a kind a game has or will get.
    pub(crate) fn sure_of(&self, index: usize, kind: Kind) -> usize {
        let game = &self.games[index];
        let own = match kind {
            // Whoever has some of their own needs no others, which would often be the same.
            Kind::Shot if game.shots.is_empty() => 0,
            Kind::Shot => SHOTS,
            Kind::Logo => usize::from(game.logo.is_some()),
            Kind::Backdrop => usize::from(game.backdrop.is_some()),
            Kind::Clip => usize::from(game.video.is_some()),
        };
        let found = self.more_of(index).map_or(0, |more| more.count(kind));
        // Between searches nothing waits, and then this is asked about every game.
        let planned = &self.scraper.planned;
        let waits = if planned.is_empty() { None } else { planned.get(&(game.id.clone(), kind)) };
        let waits = waits.copied().unwrap_or(0);
        own + found + waits
    }

    fn may_film(&self, index: usize) -> bool {
        let game = &self.games[index];
        let there = sources::on_steam(&game.system)
            || systems::steam_number(&game.uri).is_some()
            || sources::cabinet(&game.path).is_some() && sources::in_arcade(&game.system);
        let wanted = self.prefs.clips > 0 && !self.scraper.running && !self.scraper.full[1];
        there && (self.scraper.films || wanted)
    }

    /// Whether there is room for more pictures.
    fn may_picture(&self) -> bool {
        self.prefs.stills > 0 && !self.scraper.full[0]
    }

    fn lacks_pictures(&self, index: usize) -> bool {
        self.may_picture()
            && [Kind::Shot, Kind::Logo, Kind::Backdrop]
                .into_iter()
                .any(|kind| self.sure_of(index, kind) == 0)
    }

    /// The sources that can say something about a game now.
    fn sources_for(&self, index: usize) -> u8 {
        let system = &self.games[index].system;
        let igdb = self.site_works(Site::Igdb) && Site::Igdb.link(system, 0, false).is_some();
        FREE | if igdb { IGDB } else { 0 }
            | if self.grids_work() { GRIDS } else { 0 }
            | if self.may_film(index) { FILMS } else { 0 }
            | if self.in_book(index) { BOOK } else { 0 }
            | if sources::in_arcade(system) { CABINETS } else { 0 }
    }

    /// Whether something is missing that wasn't looked for yet.
    pub(crate) fn wants_more(&self, index: usize) -> bool {
        let looked = self.more_of(index).map_or(0, |more| more.looked);
        let missing = self.about_of(index).is_none()
            || self.lacks_pictures(index)
            || self.may_film(index) && self.sure_of(index, Kind::Clip) == 0;
        missing && self.sources_for(index) & !looked != 0
    }

    /// Games that a search can tell more about.
    pub(crate) fn plain(&self) -> usize {
        self.counts()[2]
    }

    /// The questions about a system whose games miss something. They come after its covers.
    pub(crate) fn plan_details(&mut self, system: &str) {
        if self.site_works(Site::Igdb) && Site::Igdb.link(system, 0, false).is_some() {
            // The covers wait for the same list.
            self.scraper.waiting.entry((Site::Igdb, system.to_owned())).or_default();
            let list = Task::List { site: Site::Igdb, system: system.to_owned(), page: 0 };
            self.scraper.tasks.push_front(list);
        }
        if !by_id(system) {
            for library in 0..libraries(system).len() {
                self.scraper.tasks.push_back(Task::Album { system: system.to_owned(), library });
            }
        }
        if sources::in_arcade(system) {
            for index in self.wanting(system) {
                let game = self.games[index].id.clone();
                self.scraper.tasks.push_back(Task::Cabinet { game });
            }
        }
        if sources::on_steam(system) {
            for index in self.wanting(system) {
                let game = self.games[index].id.clone();
                if systems::steam_number(&self.games[index].uri).is_none() {
                    self.scraper.tasks.push_back(Task::Sought { game });
                }
            }
        }
    }

    /// Games of a system that this search looks at.
    pub(crate) fn wanting(&self, system: &str) -> Vec<usize> {
        let wants = |index: &usize| {
            let game = &self.games[*index];
            game.system == system && self.scraper.more.contains(&game.id)
        };
        (0..self.games.len()).filter(wants).collect()
    }

    /// Everything else was asked. SteamGridDB has logos and wide art for what is still without.
    /// Returns whether there is anything to ask.
    pub(crate) fn last_round(&mut self) -> bool {
        if self.use_leaves() {
            return true;
        }
        if std::mem::replace(&mut self.scraper.dressed, true)
            || !self.grids_work()
            || !self.may_picture()
        {
            return false;
        }
        let games: Vec<String> = self.scraper.more.iter().cloned().collect();
        for game in games {
            if self.index_of(&game).is_some_and(|index| self.is_undressed(index)) {
                match self.steam_number_of(&game) {
                    Some(number) => self.ask_dresses(&game, &format!("steam/{number}")),
                    None => self.scraper.tasks.push_back(Task::Dress { game }),
                }
            }
        }
        !self.scraper.tasks.is_empty()
    }

    fn is_undressed(&self, index: usize) -> bool {
        [Kind::Logo, Kind::Backdrop].into_iter().any(|kind| self.sure_of(index, kind) == 0)
    }

    /// The search is through, so the same sources needn't be asked again about these games.
    pub(crate) fn end_details(&mut self) {
        for game in std::mem::take(&mut self.scraper.more) {
            let Some(index) = self.index_of(&game) else { continue };
            // Without room for its pictures, it isn't settled either.
            let short = self.scraper.full[0] && self.sure_of(index, Kind::Shot) == 0;
            if !short && !self.scraper.lost.contains(&game) && !self.scraper.unsure.contains(&game)
            {
                let asked = self.sources_for(index);
                self.finds.entry(game).or_default().more.looked |= asked;
            } else if self.was_in_book(&game) {
                // The others are asked again, but not for the whole book.
                self.finds.entry(game).or_default().more.looked |= BOOK;
            }
        }
    }

    /// Asks for the first of these pictures that is there, if the game still needs one.
    pub(crate) fn plan(&mut self, index: usize, kind: Kind, urls: VecDeque<String>) {
        let id = &self.games[index].id;
        let wanted = self.scraper.more.contains(id) && self.sure_of(index, kind) < kind.most();
        let room = if kind.is_film() { self.may_film(index) } else { self.may_picture() };
        if urls.is_empty() || !wanted || !room {
            return;
        }
        let game = id.clone();
        *self.scraper.planned.entry((game.clone(), kind)).or_default() += 1;
        self.scraper.tasks.push_back(Task::Media { game, kind, urls });
    }

    fn unplan(&mut self, game: &str, kind: Kind) {
        if let Some(count) = self.scraper.planned.get_mut(&(game.to_owned(), kind)) {
            *count = count.saturating_sub(1);
        }
    }

    /// The file for something that is asked for now.
    pub(crate) fn media_file(game: &str, kind: Kind, number: u32) -> String {
        // Android counts these apart from the covers.
        format!("more-{}", file_name(game, number).replace("webp", kind.ending()))
    }

    pub(crate) fn keep_media(&mut self, game: &str, kind: Kind, number: u32) {
        self.unplan(game, kind);
        let file = Self::media_file(game, kind, number);
        let more = &mut self.finds.entry(game.to_owned()).or_default().more;
        let slot = match kind {
            Kind::Shot => {
                more.shots.push(file);
                self.scraper.media += 1;
                return;
            }
            Kind::Logo => &mut more.logo,
            Kind::Backdrop => &mut more.backdrop,
            Kind::Clip => &mut more.clip,
        };
        let old = slot.replace(file);
        self.scraper.media += 1;
        self.effects.extend(old.map(|old| Effect::DropArt(vec![old])));
    }

    /// One picture isn't there, or no video fits any more.
    pub(crate) fn media_failed(
        &mut self,
        game: &str,
        kind: Kind,
        mut urls: VecDeque<String>,
        status: u16,
    ) {
        let last = urls.pop_front();
        if !matches!(status, 404 | 409 | 413 | 415) {
            if last.is_some_and(|url| url.starts_with(cartigan_core::book::PICTURES)) {
                self.scraper.book.tear(game);
            }
            self.scraper.lost.insert(game.to_owned());
        }
        if !urls.is_empty() {
            let task = Task::Media { game: game.to_owned(), kind, urls };
            return self.scraper.tasks.push_front(task);
        }
        self.unplan(game, kind);
    }

    /// The room for videos or for pictures is used up.
    pub(crate) fn space_full(&mut self, films: bool) {
        self.scraper.full[usize::from(films)] = true;
        self.scraper.films &= !films;
        self.scraper.problem = Some(if films {
            "The space for videos is full. The rest goes on without them."
        } else {
            "The space for pictures is full. The rest goes on without them."
        });
        let of_kind = |kind: Kind| kind.is_film() == films;
        self.scraper
            .tasks
            .retain(|task| !matches!(task, Task::Media { kind, .. } if of_kind(*kind)));
        self.scraper.planned.retain(|(_, kind), _| !of_kind(*kind));
    }

    /// Looks up the games of a system in a list of the libretro project, which has pictures of
    /// the screen and logos under the same names.
    pub(crate) fn fill_album(&mut self, system: &str, library: usize, names: &Names) {
        if by_id(system) || !self.scraper.albums.insert((system.to_owned(), library)) {
            return;
        }
        for index in self.wanting(system) {
            let wanted = Wanted::new(&self.games[index].path, &self.names[index]);
            let all = names.all(&wanted);
            let links = |kind: &str| -> VecDeque<String> {
                let files = all.iter().take(2);
                files.filter_map(|(file, _)| picture_link(system, library, kind, file)).collect()
            };
            let sets = [
                (Kind::Shot, links("Named_Snaps")),
                (Kind::Shot, links("Named_Titles")),
                (Kind::Logo, links("Named_Logos")),
            ];
            for (kind, urls) in sets {
                self.plan(index, kind, urls);
            }
        }
    }

    /// Whether a list has to be asked for, because some game lacks what goes with it.
    pub(crate) fn wants_album(&self, system: &str, library: usize) -> bool {
        self.may_picture()
            && !self.scraper.albums.contains(&(system.to_owned(), library))
            && self.wanting(system).into_iter().any(|index| {
                self.sure_of(index, Kind::Shot) < 2 || self.sure_of(index, Kind::Logo) == 0
            })
    }

    /// Writes down a description, if the game has none.
    fn describe(&mut self, index: usize, text: Option<String>, from: &str) {
        let Some(text) = text.filter(|_| self.about_of(index).is_none()) else { return };
        let id = self.games[index].id.clone();
        let more = &mut self.finds.entry(id.clone()).or_default().more;
        (more.about, more.from) = (Some(text), Some(from.into()));
        self.art.forget_back(&id);
        self.scraper.facts.insert(id);
    }

    pub(crate) fn learn_details(&mut self, index: usize, details: scrape::Details, from: &str) {
        let game = self.games[index].id.clone();
        if !self.scraper.more.contains(&game) {
            return;
        }
        self.describe(index, details.about, from);
        let more = &mut self.finds.entry(game.clone()).or_default().more;
        let added_players = more.players.is_none() && details.players.is_some();
        more.players = more.players.take().or(details.players);
        more.rating = more.rating.or(details.rating);
        more.day = more.day.or(details.day);
        if added_players && self.games[index].back_cover.is_none() {
            self.art.forget_back(&game);
        }
    }

    /// What IGDB's list of a system says about the games that miss something.
    pub(crate) fn learn_from_igdb(&mut self, system: &str) {
        let Some(pages) = self.scraper.tomes.remove(system) else { return };
        for index in self.wanting(system) {
            let mut wanted = Wanted::new(&self.games[index].path, &self.names[index]);
            let found = Site::Igdb.find(system, &pages, &mut wanted);
            let details = found.and_then(|text| serde_json::from_str(&text).ok());
            let Some(details): Option<scrape::Details> = details else { continue };
            for shot in &details.shots {
                self.plan(index, Kind::Shot, [sources::igdb_wide(shot)].into());
            }
            if let Some(art) = &details.backdrop {
                self.plan(index, Kind::Backdrop, [sources::igdb_wide(art)].into());
            }
            self.learn_details(index, details, "IGDB");
        }
    }

    /// The names of the articles about the games of a system, and how many can play.
    pub(crate) fn learn_articles(&mut self, system: &str, [articles, crowds]: &[Names; 2]) {
        for index in self.wanting(system) {
            let wanted = Wanted::new(&self.games[index].path, &self.names[index]);
            let game = self.games[index].id.clone();
            if let Some(count) = crowds.find(&wanted) {
                let more = &mut self.finds.entry(game.clone()).or_default().more;
                if more.players.is_none() {
                    more.players = Some(count.to_owned());
                    if self.games[index].back_cover.is_none() {
                        self.art.forget_back(&game);
                    }
                }
            }
            if let Some(name) = articles.find(&wanted) {
                let name = name.to_owned();
                self.scraper.tasks.push_back(Task::Article { game, name });
            }
        }
    }

    pub(crate) fn read_article(&mut self, game: &str, found: &Value) {
        let plain = found["type"].as_str() == Some("standard");
        let text = found["extract"].as_str().filter(|_| plain);
        if let Some(index) = self.index_of(game) {
            self.describe(index, text.and_then(|text| prose(text, scrape::ABOUT)), "Wikipedia");
        }
    }

    /// What Steam's store says about a game.
    pub(crate) fn learn_from_store(&mut self, index: usize, item: &Item) {
        for shot in &item.details.shots {
            self.plan(index, Kind::Shot, [shot.clone()].into());
        }
        self.plan(index, Kind::Logo, [item.logo.clone()].into());
        self.plan(index, Kind::Backdrop, item.details.backdrop.iter().cloned().collect());
        self.plan(index, Kind::Clip, item.clip.iter().cloned().collect());
        self.learn_details(index, item.details.clone(), "Steam");
    }

    /// The answer for a game of another system that was found in Steam's store.
    pub(crate) fn learn_known(&mut self, game: &str, found: &Value) {
        let item = steam::store_items(found).into_iter().next();
        if let (Some(index), Some(item)) = (self.index_of(game), item) {
            self.learn_from_store(index, &item);
        }
    }

    /// The first logo or wide picture in an answer from SteamGridDB.
    pub(crate) fn dress(&mut self, game: &str, kind: Kind, found: &Value) {
        let all = found["data"].as_array().into_iter().flatten();
        let urls: VecDeque<String> = all.filter_map(|one| grid_url(&one["url"])).take(2).collect();
        if let Some(index) = self.index_of(game) {
            self.plan(index, kind, urls);
        }
    }

    /// Asks for what is still missing of the two.
    pub(crate) fn ask_dresses(&mut self, game: &str, id: &str) {
        let Some(index) = self.index_of(game) else { return };
        for kind in [Kind::Logo, Kind::Backdrop] {
            if self.sure_of(index, kind) == 0 {
                let (game, id) = (game.to_owned(), id.to_owned());
                self.scraper.tasks.push_back(Task::Dresses { game, kind, id });
            }
        }
    }

    // The switches ------------------------------------------------------------------------------

    /// The next size that videos or pictures may have. Nothing is removed until the player leaves
    /// the page, because Off is only one of the sizes on the way.
    pub(crate) fn change_room(&mut self, films: bool, now: f64) {
        if self.scraper.running {
            return self.say("Stop the search first.", now);
        }
        let size = if films { &mut self.prefs.clips } else { &mut self.prefs.stills };
        let sizes = if films { &SIZES[..SIZES.len() - 1] } else { &SIZES[..] };
        let place = sizes.iter().position(|one| one == size).unwrap_or(0);
        *size = sizes[(place + 1) % sizes.len()];
        self.scraper.full[usize::from(films)] = false;
        self.save();
        self.sound(Sound::Toggle);
        self.animate(now, 0.05);
    }

    /// Removes what was found of a kind that is off now.
    pub(crate) fn clear_rooms(&mut self) {
        let (no_films, no_stills) = (self.prefs.clips == 0, self.prefs.stills == 0);
        let mut gone = Vec::new();
        for more in self.finds.values_mut().map(|find| &mut find.more) {
            if no_films {
                gone.extend(more.clip.take());
                more.looked &= !FILMS;
            }
            if no_stills {
                gone.extend(more.logo.take().into_iter().chain(more.backdrop.take()));
                gone.append(&mut more.shots);
                // Turned on again, all of them can be found again.
                more.looked &= FILMS;
            }
        }
        if !gone.is_empty() {
            self.effects.push(Effect::DropArt(gone));
            self.effects.push(Effect::SaveFinds);
        }
    }

    pub(crate) fn room_text(size: u16) -> String {
        match size {
            0 => "Off".into(),
            NO_LIMIT => "No limit".into(),
            size if size >= 1000 => format!("Up to {} GB", size / 1000),
            size => format!("Up to {size} MB"),
        }
    }
}

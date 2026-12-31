//! Split from `finds.rs` so this part can be read on its own.

use super::*;

impl App {
    /// Takes over what earlier searches found. A cover whose file is gone counts as missing.
    pub fn set_finds(&mut self, mut finds: Finds, there: impl Fn(&str) -> bool) {
        for find in finds.values_mut() {
            find.cover.take_if(|file| !there(file));
            find.chosen &= find.cover.is_some();
            find.more.check(&there);
            let number =
                |file: &String| file.rsplit_once('.')?.0.rsplit_once('-')?.1.parse::<u32>().ok();
            let last = find.files().filter_map(number).max();
            // New files must not get the name of one that is in use.
            self.scraper.next = self.scraper.next.max(last.unwrap_or(0));
        }
        self.finds = finds;
    }

    /// Android rebuilt the window, and with it went questions and files that were on their way.
    pub(crate) fn ask_again(&mut self) {
        let lost = std::mem::take(&mut self.scraper.flying);
        self.scraper.tasks = lost.into_values().chain(self.scraper.tasks.drain(..)).collect();
    }

    pub(crate) fn grids_work(&self) -> bool {
        self.grid_key.is_some() && !self.scraper.refused
    }

    /// The files in the art folder that belong to a game or are a wallpaper.
    pub fn used_art(&self) -> HashSet<&str> {
        let found = self.finds.values().flat_map(Find::files);
        found.chain(self.prefs.wallpaper_files()).map(String::as_str).collect()
    }

    pub(crate) fn find_of(&self, index: usize) -> Option<&Find> {
        self.finds.get(&self.games[index].id)
    }

    /// The cover: what the player picked, their own files, or what was found online.
    pub(crate) fn cover_uri(&self, index: usize) -> Option<String> {
        let find = self.find_of(index);
        let online = find.and_then(|find| find.cover.as_ref());
        let own = self.games[index].adjacent.clone();
        if find.is_some_and(|find| find.chosen) {
            return online.map(|file| self.art_uri(file)).or(own);
        }
        own.or_else(|| online.map(|file| self.art_uri(file)))
    }

    pub(crate) fn has_cover(&self, index: usize) -> bool {
        self.games[index].adjacent.is_some()
            || self.find_of(index).is_some_and(|find| find.cover.is_some())
    }

    pub(crate) fn art_uri(&self, file: &str) -> String {
        format!("{}{file}", self.art_root)
    }

    /// Where a sample for the open page is kept.
    pub(crate) fn sample_uri(&self, number: u32) -> String {
        self.art_uri(&sample_file(self.scraper.samples, number))
    }

    pub(crate) fn genre_of(&self, index: usize) -> Option<&str> {
        let own = self.games[index].genre.as_deref();
        own.or_else(|| self.find_of(index)?.genre.as_deref())
    }

    pub(crate) fn developer_of(&self, index: usize) -> Option<&str> {
        let own = self.games[index].developer.as_deref();
        own.or_else(|| self.find_of(index)?.developer.as_deref())
    }

    pub(crate) fn year_of(&self, index: usize) -> Option<&str> {
        let own = self.games[index].release_date.as_deref().and_then(|date| date.get(..4));
        own.filter(|year| *year != "0000").or_else(|| self.find_of(index)?.year.as_deref())
    }

    /// Games without any cover.
    pub(crate) fn bare(&self) -> usize {
        self.counts()[0]
    }

    /// Games without a cover, with one that may get sharper, and with more to find. The pages that
    /// show them are drawn all the time, so they are only counted when something changed.
    pub(crate) fn counts(&self) -> [usize; 3] {
        let state = [self.revision, self.games.len() as u64, self.finds.len() as u64];
        if let Some((_, counts)) = self.counted.get().filter(|(known, _)| *known == state) {
            return counts;
        }
        let count = |fits: &dyn Fn(usize) -> bool| {
            (0..self.games.len()).filter(|index| fits(*index)).count()
        };
        let counts = [
            count(&|index| !self.has_cover(index)),
            count(&|index| self.blurry(index)),
            count(&|index| self.wants_more(index)),
        ];
        self.counted.set(Some((state, counts)));
        counts
    }

    /// Its cover comes from an older version, which didn't know the large scans.
    pub(super) fn blurry(&self, index: usize) -> bool {
        let game = &self.games[index];
        SHARP.iter().any(|(system, _)| *system == game.system)
            && game.adjacent.is_none()
            && self
                .finds
                .get(&game.id)
                .is_some_and(|find| find.cover.is_some() && !find.chosen && !find.sharp)
    }

    /// Its cover is only a picture of the screen, so every search looks for the box again.
    pub(crate) fn makes_do(&self, index: usize) -> bool {
        let game = &self.games[index];
        let find = self.finds.get(&game.id);
        game.adjacent.is_none()
            && find.is_some_and(|find| find.cover.is_some() && find.screen && !find.chosen)
    }

    /// Games whose cover may be there in a sharper print.
    pub(crate) fn dull(&self) -> usize {
        self.counts()[1]
    }

    /// Every collection was asked, and the game keeps the cover that it has. Says if it has one.
    pub(super) fn keeps(&mut self, game: &str) -> bool {
        let sure = !self.scraper.unsure.contains(game);
        let find = self.finds.get_mut(game).filter(|find| find.cover.is_some());
        find.map(|find| find.sharp = sure).is_some()
    }

    /// Whether a game misses the genre, the maker or the year.
    pub(super) fn lacks(&self, index: usize, field: usize) -> bool {
        [self.genre_of(index), self.developer_of(index), self.year_of(index)][field].is_none()
    }

    pub(crate) fn open_finds(&mut self, now: f64) {
        self.scraper.problem = None;
        self.open_room(Panel::Finds, Spot::Scrape, now);
    }

    // The search --------------------------------------------------------------------------------

    pub(crate) fn toggle_search(&mut self, now: f64) {
        if self.scraper.running {
            self.stop_search(None, now);
            return self.sound(Sound::Back);
        }
        self.start_search(None, true, now);
    }

    /// The player had a library before this start, so nothing goes online by itself any more.
    pub fn settled(&mut self) {
        self.prefs.searched = true;
    }

    /// Looks for missing art after the very first scan, without being asked. Later it only does so
    /// when the player wants it.
    pub fn search_first(&mut self, now: f64) -> bool {
        let idle = self.prefs.session.is_none() && !self.scraper.running;
        if self.prefs.searched || self.games.is_empty() || !idle {
            return false;
        }
        self.prefs.searched = true;
        self.save();
        // Nobody said yet that videos may use that much of a connection.
        self.start_search(None, false, now);
        self.scraper.running
    }

    /// Looks for more about one game.
    pub(crate) fn search_for(&mut self, index: usize, now: f64) {
        if self.scraper.running {
            return self.say("A search is running. Stop it first, or wait for it.", now);
        }
        if let Some(find) = self.finds.get_mut(&self.games[index].id) {
            // The player asks, so everybody is asked again.
            find.more.looked &= BOOK;
        }
        self.start_search(Some(index), true, now);
        if !self.scraper.running {
            self.say("There is nothing left to look for.", now);
        }
    }

    /// Looks for what all games lack, or only one of them.
    pub(super) fn start_search(&mut self, only: Option<usize>, films: bool, now: f64) {
        self.drop_picker();
        let old = std::mem::take(&mut self.scraper);
        // Answers to an older search must not be taken for this one.
        self.scraper.next = old.next;
        self.scraper.samples = old.samples;
        self.scraper.files = old.files;
        self.scraper.pass = old.pass;
        self.scraper.full = old.full;
        self.scraper.films = films && self.prefs.clips > 0 && !old.full[1];
        self.scraper.running = true;
        self.open_book(only);
        let mut systems: BTreeMap<String, (bool, [bool; 3], bool)> = BTreeMap::new();
        let mut store = Vec::new();
        for index in only.map_or(0..self.games.len(), |only| only..only + 1) {
            let bare = !self.has_cover(index);
            let vague = [0, 1, 2].map(|field| self.lacks(index, field));
            let more = self.wants_more(index);
            if more {
                self.scraper.more.insert(self.games[index].id.clone());
            }
            let game = &self.games[index];
            let bare = bare || self.blurry(index) || self.makes_do(index);
            if bare {
                self.scraper.wanted.insert(game.id.clone());
            }
            if let Some(number) = systems::steam_number(&game.uri) {
                // Its store has everything but the genre.
                if bare || more || vague[1] || vague[2] {
                    store.push((game.id.clone(), number));
                }
                continue;
            }
            let system = systems.entry(game.system.clone()).or_default();
            system.0 |= bare;
            system.2 |= more;
            for (all, one) in system.1.iter_mut().zip(vague) {
                *all |= one;
            }
        }
        self.scraper.total = self.scraper.wanted.len();
        let store = store.chunks(steam::BATCH).map(|games| Task::Store { games: games.to_vec() });
        let mut facts: VecDeque<Task> = store.collect();
        // After the lists, so it only fills what they leave open.
        let mut wiki = VecDeque::new();
        for (system, (bare, vague, more)) in systems {
            if more {
                self.plan_details(&system);
            }
            if bare {
                self.next_shelf(&system, 0);
            }
            if scrape::platform(&system).is_some() {
                for (wanted, articles) in [(vague.contains(&true), false), (more, true)] {
                    if wanted {
                        wiki.push_back(Task::Wiki { system: system.clone(), articles });
                    }
                }
            }
            for (library, name) in libraries(&system).iter().enumerate() {
                let fields: Vec<Option<usize>> = match scrape::facts_of(name) {
                    Facts::Nowhere => Vec::new(),
                    Facts::Together(_) if vague.contains(&true) => vec![None],
                    Facts::Together(_) => Vec::new(),
                    Facts::Apart(fields) => {
                        fields.iter().filter(|field| vague[**field]).copied().map(Some).collect()
                    }
                };
                for field in fields {
                    facts.push_back(Task::Facts { system: system.clone(), library, field });
                }
            }
        }
        if self.scraper.book.is_open() {
            facts.push_front(Task::Book);
        }
        facts.append(&mut wiki);
        self.scraper.lists.0 = facts.len();
        self.scraper.tasks.append(&mut facts);
        if self.scraper.tasks.is_empty() {
            self.scraper.running = false;
            self.scraper.wanted.clear();
            self.scraper.more.clear();
            self.scraper.problem = Some("Nothing is missing that Cartigan could look for.");
            return self.sound(Sound::Edge);
        }
        self.sound(Sound::Open);
        self.pump(now);
        self.animate(now, 0.3);
    }

    /// What the last search found, in a sentence.
    pub(super) fn outcome(&self) -> String {
        let count = |count: usize, one: &str, many: &str| {
            format!("{count} {}", if count == 1 { one } else { many })
        };
        let Scraper { covers, facts, media, .. } = &self.scraper;
        let mut parts = Vec::new();
        for (many, one, more) in
            [(*covers, "cover", "covers"), (*media, "other picture", "other pictures")]
        {
            if many > 0 {
                parts.push(count(many, one, more));
            }
        }
        let found =
            if parts.is_empty() { None } else { Some(format!("{} found", parts.join(" and "))) };
        let known = (!facts.is_empty())
            .then(|| format!("{} filled in", count(facts.len(), "game", "games")));
        match (found, known) {
            (None, None) => "Nothing new was found.".into(),
            (Some(found), Some(known)) => format!("{found}, {known}."),
            (Some(one), None) | (None, Some(one)) => format!("{one}."),
        }
    }

    pub(super) fn stop_search(&mut self, problem: Option<&'static str>, now: f64) {
        self.scraper.running = false;
        self.scraper.tasks.clear();
        self.scraper.stock.clear();
        self.scraper.screens.clear();
        self.scraper.turns.clear();
        self.scraper.books.clear();
        self.scraper.waiting.clear();
        self.scraper.more.clear();
        self.scraper.planned.clear();
        self.scraper.albums.clear();
        self.scraper.tomes.clear();
        self.scraper.flying.clear();
        self.close_book();
        self.scraper.problem = problem.or(self.scraper.problem);
        self.effects.push(Effect::SaveFinds);
        self.animate(now, 0.3);
    }

    /// Asks for the next list of covers, or searches for what is still missing.
    pub(super) fn next_shelf(&mut self, system: &str, library: usize) {
        let wanted = |app: &Self, game: &Game| {
            game.system == system && app.scraper.wanted.contains(&game.id)
        };
        if !self.games.iter().any(|game| wanted(self, game)) {
            return;
        }
        if library < libraries(system).len() {
            // Covers before facts, because they are what the player sees.
            let system = system.to_owned();
            self.scraper.tasks.push_front(if by_id(&system) || self.scraper.boxes_shut {
                Task::Shelf { system, library }
            } else {
                Task::Stock { system, library }
            });
            return;
        }
        let rest: Vec<String> = self
            .games
            .iter()
            .filter(|game| wanted(self, game))
            .map(|game| game.id.clone())
            .collect();
        for game in rest {
            self.nobody_has(game);
        }
    }

    /// The free collections have no box for a game, so the other places get their turns.
    pub(super) fn nobody_has(&mut self, game: String) {
        self.scraper.wanted.remove(&game);
        let keeps = self.keeps(&game);
        let screen = self.finds.get(&game).is_some_and(|find| find.screen);
        if !keeps || screen {
            self.next_turn(game);
        }
    }

    /// Asks the next place for a game, until one has it.
    pub(crate) fn next_turn(&mut self, game: String) {
        let Some(index) = self.index_of(&game) else {
            self.scraper.turns.remove(&game);
            return;
        };
        let system = self.games[index].system.clone();
        loop {
            let place = self.scraper.turns.entry(game.clone()).or_default();
            let turn = TURNS.get(*place).copied().unwrap_or(Turn::Screen);
            *place += 1;
            match turn {
                Turn::Listed(site) => {
                    if self.wait_for_list(site, &system, &game) || self.take_from(site, index) {
                        return;
                    }
                }
                Turn::Book => {
                    if self.ask_book(&game) {
                        return;
                    }
                }
                Turn::Grids if self.grids_work() => return self.search_grids(game),
                Turn::Store if sources::on_steam(&system) && !self.scraper.store_shut => {
                    return self.scraper.tasks.push_front(Task::Named { game });
                }
                Turn::Grids | Turn::Store => {}
                Turn::Screen => return self.show_screen(game),
            }
        }
    }

    /// Asks for the list of a system if it isn't there yet. The game goes on once it is.
    pub(super) fn wait_for_list(&mut self, site: Site, system: &str, game: &str) -> bool {
        let key = (site, system.to_owned());
        if let Some(games) = self.scraper.waiting.get_mut(&key) {
            games.push(game.to_owned());
            return true;
        }
        let there = self.scraper.books.contains_key(&key);
        if there || !self.site_works(site) || site.link(system, 0, false).is_none() {
            return false;
        }
        self.scraper.tasks.push_front(Task::List { site, system: system.to_owned(), page: 0 });
        self.scraper.waiting.insert(key, vec![game.to_owned()]);
        true
    }

    /// Looks a game up in a list that is there, and asks for its cover.
    pub(super) fn take_from(&mut self, site: Site, index: usize) -> bool {
        let Game { id, system, path, .. } = &self.games[index];
        if self.scraper.closed.contains(&site) && site == Site::Medals {
            // It would have to be asked for the cover.
            return false;
        }
        let Some(pages) = self.scraper.books.get(&(site, system.clone())) else { return false };
        let mut wanted = Wanted::new(path, &self.names[index]);
        let Some(found) = site.find(system, pages, &mut wanted) else { return false };
        let game = id.clone();
        self.scraper.tasks.push_front(match site {
            Site::Medals => Task::Medal { game, number: found },
            Site::Igdb => Task::Cover { game, urls: [sources::igdb_cover(&found)].into() },
            Site::Small => Task::Cover { game, urls: [sources::small_cover(&found)].into() },
        });
        true
    }

    /// A list is through, or as much of it as came. The games that waited for it go on.
    pub(super) fn end_list(&mut self, site: Site, system: &str) {
        let key = (site, system.to_owned());
        self.scraper.books.entry(key.clone()).or_default();
        if site == Site::Igdb {
            self.learn_from_igdb(system);
        }
        for game in self.scraper.waiting.remove(&key).unwrap_or_default() {
            let index = self.index_of(&game);
            if !index.is_some_and(|index| self.take_from(site, index)) {
                self.next_turn(game);
            }
        }
    }

    /// A site isn't asked any more. What waited for it goes on without it.
    pub(super) fn give_up(&mut self, site: Site) {
        self.scraper.closed.insert(site);
        let of_site = |task: &Task| task.site() == Some(site);
        let (gone, rest): (VecDeque<Task>, _) =
            self.scraper.tasks.drain(..).partition(|task| of_site(task));
        self.scraper.tasks = rest;
        let lists: Vec<String> = self
            .scraper
            .waiting
            .keys()
            .filter(|(of, _)| *of == site)
            .map(|(_, system)| system.clone())
            .collect();
        for system in lists {
            self.doubt(&system);
            self.end_list(site, &system);
        }
        for task in gone {
            if let Task::Medal { game, .. } = task {
                self.next_turn(game);
            }
        }
    }

    /// The last resort for a game without any cover: a picture of its screen, if there is one.
    pub(super) fn show_screen(&mut self, game: String) {
        self.scraper.wanted.remove(&game);
        self.scraper.turns.remove(&game);
        let urls = self.scraper.screens.remove(&game).unwrap_or_default();
        if !urls.is_empty() && !self.keeps(&game) {
            self.scraper.tasks.push_front(Task::Cover { game, urls });
        }
    }

    /// Looks for a cover at SteamGridDB, which knows the games of Steam by their number.
    pub(super) fn search_grids(&mut self, game: String) {
        let task = match self.steam_number_of(&game) {
            Some(number) => Task::Grids { game, id: format!("steam/{number}") },
            None => Task::Search { game },
        };
        self.scraper.tasks.push_front(task);
    }

    pub(crate) fn steam_number_of(&self, id: &str) -> Option<u32> {
        systems::steam_number(&self.games[self.index_of(id)?].uri)
    }

    /// The store had its turn. Games without a cover there are looked for elsewhere.
    pub(super) fn after_store(&mut self, games: Vec<(String, u32)>) {
        self.scraper.lists.1 += 1;
        for (game, _) in games {
            if self.scraper.wanted.contains(&game) {
                self.nobody_has(game);
            }
        }
    }

    /// The place of the first question that can go now. The others wait for their server, while
    /// the rest of them are asked.
    pub(super) fn next_task(&self) -> Option<usize> {
        let mut busy: BTreeMap<&str, usize> = BTreeMap::new();
        for task in self.scraper.flying.values() {
            *busy.entry(task.host()).or_default() += 1;
        }
        let rests = self.scraper.rests.iter().filter(|(_, rest)| self.clock < rest.0);
        busy.extend(rests.map(|(host, _)| (host.as_str(), usize::MAX)));
        // The questions of IGDB wait for their pass.
        let no_pass = self.scraper.pass.is_none() && busy.contains_key(host_of(sources::PASS));
        self.scraper.tasks.iter().position(|task| {
            let host = task.host();
            busy.get(host).is_none_or(|count| *count < width(host))
                && !(no_pass && host == host_of(sources::IGDB))
                // The book may answer what they would ask.
                && !(self.scraper.book.is_open() && matches!(task, Task::Wiki { .. }))
        })
    }

    /// The key that goes along with a question. Everyone only gets their own.
    pub(super) fn key_for(&self, url: &str) -> Option<Secret> {
        let pair = |one: &str, two: &str| Secret(format!("{one}:{two}"));
        match url {
            _ if url.starts_with(GRIDS) => self.grid_key.clone(),
            _ if url.starts_with(sources::MEDALS) => {
                self.account.as_ref().map(|account| Secret(account.key.clone()))
            }
            sources::PASS => self.igdb.as_ref().map(|igdb| pair(&igdb.user, &igdb.key)),
            _ if url.starts_with(sources::IGDB) => {
                Some(pair(&self.igdb.as_ref()?.user, &self.scraper.pass.as_ref()?.0))
            }
            _ => None,
        }
    }

    /// Sends the next questions. Nothing is asked while a game or another app is in front.
    pub(crate) fn pump(&mut self, now: f64) {
        if self.view == View::Playing || self.is_away() {
            return;
        }
        self.clock = now;
        while self.scraper.flying.len() < LANES {
            let Some(mut task) =
                self.next_task().and_then(|place| self.scraper.tasks.remove(place))
            else {
                break;
            };
            if task.host() == host_of(sources::IGDB) && self.scraper.pass.is_none() {
                self.scraper.tasks.push_front(std::mem::replace(&mut task, Task::Pass));
            }
            let Some((url, reading, file)) = self.question(&task) else { continue };
            self.scraper.next += 1;
            let id = self.scraper.next;
            self.scraper.flying.insert(id, task);
            self.scraper.files.extend(file.clone().map(|file| (id, file)));
            let key = self.key_for(&url);
            let room = match self.scraper.flying.get(&id) {
                Some(Task::Media { kind: Kind::Clip, .. }) => self.prefs.clips,
                Some(Task::Media { .. }) if self.prefs.stills != NO_LIMIT => self.prefs.stills,
                _ => 0,
            };
            self.effects.push(Effect::Fetch { id, url, key, reading, file, room });
        }
        let through = self.scraper.flying.is_empty() && self.scraper.tasks.is_empty();
        if self.scraper.running && through && self.last_round() {
            return self.pump(now);
        }
        if self.scraper.running && self.scraper.flying.is_empty() && self.scraper.tasks.is_empty() {
            self.scraper.wanted.clear();
            self.end_details();
            self.stop_search(None, now);
            self.scraper.bar.go(now, 1.0, 0.4);
            self.scraper.done = true;
            self.sound(Sound::Favorite);
            if self.panel != Panel::Finds {
                let text = self.outcome();
                self.say(&text, now);
            }
        }
    }

    /// The name to show for a game: its own, or the found one if it only has a short file name.
    pub(crate) fn name_for(&self, game: &Game) -> String {
        let own = display_name(game);
        let title = self.finds.get(&game.id).and_then(|find| find.title.as_ref());
        match title {
            Some(title) if scrape::stem(&game.path) == own.to_lowercase() => title.clone(),
            _ => own,
        }
    }

    /// Gives arcade games their titles. Their places stay until the library is read again.
    pub(super) fn learn_titles(&mut self, system: &str, names: &Names) {
        for index in 0..self.games.len() {
            let game = &self.games[index];
            if game.system != system {
                continue;
            }
            let Some(title) = names.arcade_title(&game.path) else { continue };
            if scrape::stem(&game.path) != self.names[index].to_lowercase() {
                continue;
            }
            self.finds.entry(game.id.clone()).or_default().title = Some(title.to_owned());
            let id = game.id.clone();
            self.names[index] = self.name_for(&self.games[index]);
            self.keys[index] = cartigan_core::titles::key(&self.names[index]);
            self.art.forget(&id);
        }
    }

    /// Writes down a fact in the order of [`scrape::FIELDS`], if the game doesn't have it yet.
    pub(crate) fn learn_fact(&mut self, index: usize, field: usize, value: String) {
        if !self.lacks(index, field) {
            return;
        }
        let id = &self.games[index].id;
        let find = self.finds.entry(id.clone()).or_default();
        *[&mut find.genre, &mut find.developer, &mut find.year][field] = Some(value);
        self.scraper.facts.insert(id.clone());
    }

    pub(super) fn title_of(&self, id: &str) -> Option<String> {
        let index = self.index_of(id)?;
        let name = cartigan_core::titles::clean(&self.names[index]);
        Some(if name.is_empty() { self.names[index].clone() } else { name })
    }

    /// The address for a task, how to read the answer, and the file for a picture.
    pub(super) fn question(&mut self, task: &Task) -> Option<(String, Reading, Option<String>)> {
        let search = |title: String| format!("{GRIDS}search/autocomplete/{}", escaped(&title));
        let covers = |id: &String| format!("{GRIDS}grids/{id}{UPRIGHT}");
        let gone = self.scraper.silent.get(task.host()).is_some_and(|count| *count >= PATIENCE);
        if let Task::Media { game, .. } | Task::Cabinet { game } = task
            && gone
        {
            if let Task::Media { kind, urls, .. } = task {
                self.media_failed(game, *kind, urls.clone(), 0);
            } else {
                self.scraper.lost.insert(game.clone());
            }
            return None;
        }
        Some(match task {
            Task::Stock { system, library } => {
                (stock_link(system, *library)?, Reading::Folder, None)
            }
            Task::Stocks { library } => {
                let index = self.picked_game()?;
                (stock_link(&self.games[index].system, *library)?, Reading::Folder, None)
            }
            Task::Shelf { system, library } => list_link(system, *library)?,
            Task::List { site, system, page } => {
                let reading = match site {
                    Site::Medals => Reading::Medals,
                    Site::Igdb => Reading::Covers,
                    Site::Small => Reading::Ids,
                };
                (site.link(system, *page, true)?, reading, None)
            }
            Task::Medal { number, .. } => (sources::medal_question(number), Reading::Json, None),
            Task::Pass => (sources::PASS.into(), Reading::Json, None),
            Task::Album { system, library } => {
                if !self.wants_album(system, *library) {
                    return None;
                }
                list_link(system, *library)?
            }
            Task::Article { game, name } => {
                if self.about_of(self.index_of(game)?).is_some() {
                    return None;
                }
                (sources::article(name), Reading::Json, None)
            }
            Task::Sought { game } if self.scraper.store_shut => {
                self.scraper.lost.insert(game.clone());
                return None;
            }
            Task::Sought { game } => {
                (sources::store_search(&self.title_of(game)?), Reading::Json, None)
            }
            Task::Known { number, .. } => (steam::store_question(&[*number]), Reading::Json, None),
            Task::Dress { game } => (search(self.title_of(game)?), Reading::Json, None),
            Task::Dresses { kind, id, .. } => {
                let shelf = if *kind == Kind::Logo { "logos" } else { "heroes" };
                (format!("{GRIDS}{shelf}/{id}{STATIC}"), Reading::Json, None)
            }
            Task::Media { game, kind, urls } => {
                let file = Self::media_file(game, *kind, self.scraper.next + 1);
                (urls.front()?.clone(), Reading::File, Some(file))
            }
            Task::Named { game } => {
                (sources::store_search(&self.title_of(game)?), Reading::Json, None)
            }
            Task::Shop => {
                let game = self.scraper.picker.game.clone();
                (sources::store_search(&self.title_of(&game)?), Reading::Json, None)
            }
            Task::Cases => {
                let index = self.picked_game()?;
                let title = self.title_of(&self.games[index].id.clone())?;
                (sources::igdb_search(&self.games[index].system, &title)?, Reading::Json, None)
            }
            Task::Book => (self.next_book(), Reading::Book, None),
            Task::Cabinet { game } => {
                (sources::cabinet(&self.games[self.index_of(game)?].path)?, Reading::Json, None)
            }
            Task::Wiki { system, articles } => {
                if !self.wants_wiki(system, *articles) {
                    self.scraper.lists.1 += 1;
                    return None;
                }
                let platform = scrape::platform(system)?;
                let ask = if *articles { scrape::article_question } else { scrape::question };
                let question = ask(platform);
                (format!("{WIKI}{}", escaped(&question)), Reading::Wiki, None)
            }
            Task::Facts { system, library, field } => {
                let name = libraries(system).get(*library)?;
                let folder = match (field, scrape::facts_of(name)) {
                    (Some(field), _) => format!("metadat/{}", scrape::FIELDS[*field]),
                    (None, Facts::Together(folder)) => folder.to_owned(),
                    _ => return None,
                };
                (format!("{LISTS}{folder}/{}.dat", escaped(name)), Reading::Facts, None)
            }
            Task::Search { game } => (search(self.title_of(game)?), Reading::Json, None),
            Task::Grids { id, .. } | Task::Offers { id } => (covers(id), Reading::Json, None),
            Task::Cover { game, urls } => {
                (urls.front()?.clone(), Reading::File, Some(file_name(game, self.scraper.next + 1)))
            }
            Task::Take { url } => {
                let file = file_name(&self.scraper.picker.game, self.scraper.next + 1);
                (url.clone(), Reading::File, Some(file))
            }
            Task::Shelves { library } => {
                let index = self.picked_game()?;
                list_link(&self.games[index].system, *library)?
            }
            Task::Store { games } => {
                let numbers: Vec<u32> = games.iter().map(|(_, number)| *number).collect();
                (steam::store_question(&numbers), Reading::Json, None)
            }
            Task::StoreItem { number } | Task::Boxed { number, .. } => {
                (steam::store_question(&[*number]), Reading::Json, None)
            }
            Task::Lookup => {
                let game = self.scraper.picker.game.clone();
                (search(self.title_of(&game)?), Reading::Json, None)
            }
            Task::Sample { small, .. } => {
                let number = self.scraper.next + 1;
                let file = sample_file(self.scraper.samples, number);
                (small.clone(), Reading::File, Some(file))
            }
        })
    }

    /// The number of the next picture or list that is asked for.
    pub(crate) fn next_question(&mut self) -> u32 {
        self.scraper.next += 1;
        self.scraper.next
    }

    /// Takes the answer to [`Effect::Fetch`].
    pub fn fetched(&mut self, id: u32, answer: Answer, now: f64) {
        if self.badge_fetched(id, &answer, now) {
            return;
        }
        let file = self.scraper.files.remove(&id);
        let Some(task) = self.scraper.flying.remove(&id) else {
            // Nobody waits for this picture any more.
            if let (Answer::Saved, Some(file)) = (answer, file) {
                self.effects.push(Effect::DropArt(vec![file]));
            }
            return;
        };
        if let Answer::Failed(status) = answer {
            if status != 0 {
                self.scraper.failures = 0;
            }
            self.fetch_failed(&task, status, now);
        } else {
            self.scraper.failures = 0;
            self.scraper.silent.remove(task.host());
            if let Some(rest) = self.scraper.rests.get_mut(task.host()) {
                rest.1 = 0;
            }
            self.take_answer(id, task, answer, now);
        }
        self.pump(now);
        // A search can take minutes, and the device may turn off before its end. Behind another app
        // only the last few answers still come, and Android may close Cartigan right after them.
        let due = !(0.0..SAVES).contains(&(now - self.scraper.saved));
        if self.scraper.running && (due || self.absent()) {
            self.save_finds(now);
        }
        let share = self.scraper.share();
        // What it finds can add questions, but the bar never goes back.
        if share > self.scraper.bar.target() {
            self.scraper.bar.go(now, share, 0.4);
        }
        self.animate(now, 0.5);
    }

    pub(super) fn save_finds(&mut self, now: f64) {
        self.scraper.saved = now;
        self.effects.push(Effect::SaveFinds);
    }

    /// Keeps what a search found so far, when Android may close Cartigan soon.
    pub(crate) fn keep_finds(&mut self, now: f64) {
        if self.scraper.running {
            self.save_finds(now);
        }
    }

    /// One of the other sites didn't answer. The search goes on without it.
    pub(super) fn site_failed(&mut self, task: &Task, site: Site, status: u16) {
        // A pass gets old. A new one costs a single question.
        if site == Site::Igdb && status == 401 && *task != Task::Pass && !self.scraper.renewed {
            self.scraper.renewed = true;
            self.scraper.pass = None;
            // Others are on their way with the same old one.
            let old =
                self.scraper.flying.values().filter(|task| task.host() == host_of(sources::IGDB));
            self.scraper.stale = old.count();
            return self.scraper.tasks.push_front(task.clone());
        }
        if site == Site::Igdb && status == 401 && self.scraper.stale > 0 && *task != Task::Pass {
            self.scraper.stale -= 1;
            return self.scraper.tasks.push_front(task.clone());
        }
        // One game or one system that a site can't tell something about says nothing about others.
        if matches!(status, 404 | 500) && *task != Task::Pass {
            match task {
                Task::List { system, .. } => {
                    if status != 404 {
                        self.lose(system);
                    }
                    self.end_list(site, system);
                }
                Task::Medal { game, .. } => self.next_turn(game.clone()),
                _ => {}
            }
            return;
        }
        let denied = matches!(status, 401 | 403) || (*task == Task::Pass && status == 400);
        if denied {
            self.scraper.problem = match site {
                Site::Medals => Some("RetroAchievements doesn't accept the key. Check it."),
                Site::Igdb => Some("IGDB doesn't accept the ID or the secret. Check both."),
                Site::Small => None,
            };
        }
        self.scraper.tasks.push_front(task.clone());
        self.give_up(site);
    }

    /// Some servers only answer so many questions a minute. The rest of the search goes on
    /// meanwhile. Returns false if that happened too often.
    pub(super) fn give_rest(&mut self, task: &Task, now: f64) -> bool {
        if !task.is_patient() {
            return false;
        }
        let host = task.host().to_owned();
        let rest = self.scraper.rests.entry(host.clone()).or_default();
        if now >= rest.0 {
            // Others were on their way already, and say nothing new.
            *rest = (now + REST * f64::from(1_u32 << rest.1.min(RESTS)), rest.1 + 1);
        }
        if rest.1 <= RESTS {
            self.scraper.tasks.push_back(task.clone());
            return true;
        }
        // The next search can ask about these.
        for task in std::mem::take(&mut self.scraper.tasks) {
            match &task {
                Task::Article { game, .. } | Task::Media { game, .. } | Task::Cabinet { game }
                    if task.host() == host =>
                {
                    self.scraper.lost.insert(game.clone());
                }
                _ => self.scraper.tasks.push_back(task),
            }
        }
        false
    }

    /// When the search goes on, if all it has left waits for a server.
    pub(crate) fn search_wake(&self, now: f64) -> Option<f64> {
        if !self.scraper.running || !self.scraper.flying.is_empty() {
            return None;
        }
        let rests = self.scraper.rests.values().map(|rest| rest.0 + 0.01);
        rests.filter(|at| now < *at).min_by(f64::total_cmp)
    }

    pub(super) fn fetch_failed(&mut self, task: &Task, status: u16, now: f64) {
        let of_grids = |task: &Task| {
            matches!(
                task,
                Task::Search { .. }
                    | Task::Lookup
                    | Task::Grids { .. }
                    | Task::Offers { .. }
                    | Task::Dress { .. }
                    | Task::Dresses { .. }
            )
        };
        let on_grids = of_grids(task);
        // The slowest of the sources, and the search does well without it.
        let extra = matches!(task, Task::Wiki { .. })
            // GitHub counts these lists, and the search also works without them.
            || matches!(task, Task::Stock { .. } | Task::Stocks { .. })
            || status != 0 && (task.site().is_some() || task.host() == "store.steampowered.com" || matches!(task, Task::Article { .. }))
            || matches!(task, Task::Boxed { .. }) && status != 0
            || task.is_extra() && status == 0
            || matches!(task, Task::Cabinet { .. })
            // The same goes for a picture that somebody else has.
            || matches!(task, Task::Cover { game, .. } if self.scraper.turns.contains_key(game))
                && status == 429;
        if *task == Task::Book {
            return self.book_failed(status);
        }
        if task.is_extra() {
            if status == 0 || status >= 500 && status != 507 {
                *self.scraper.silent.entry(task.host().to_owned()).or_default() += 1;
            } else {
                self.scraper.silent.remove(task.host());
            }
        }
        if status == 429 && self.give_rest(task, now) {
            return;
        }
        if let Task::Media { game, kind, .. } = task
            && status == NO_ROOM
        {
            let game = game.clone();
            self.space_full(*kind == Kind::Clip);
            self.scraper.lost.insert(game);
            return;
        }
        // A busy server only keeps its own share back.
        let small = status == 429
            && matches!(task, Task::Media { .. } | Task::Known { .. } | Task::Dress { .. })
            || status == 429 && matches!(task, Task::Dresses { .. } | Task::Album { .. });
        let extra = extra || small;
        let problem = match status {
            _ if extra => None,
            0 => {
                self.scraper.failures += 1;
                (self.scraper.failures >= PATIENCE)
                    .then_some("No connection. What was found so far stays.")
            }
            429 => Some("Asked too often. Try again in a few minutes."),
            401 | 403 if on_grids => {
                // The free sources go on without it.
                self.scraper.refused = true;
                let all = self.scraper.tasks.drain(..);
                let (gone, rest): (VecDeque<Task>, _) = all.partition(|task| of_grids(task));
                self.scraper.tasks = rest;
                for task in gone {
                    if let Task::Search { game } | Task::Grids { game, .. } = task {
                        self.next_turn(game);
                    }
                }
                self.scraper.problem =
                    Some("SteamGridDB doesn't accept the key. Check it and try again.");
                None
            }
            507 => Some("The storage is full. Free up some space and try again."),
            _ => None,
        };
        if problem.is_some() {
            if let Some(place) = self.scraper.picker.taking.take() {
                self.spot = Spot::Offer(place);
            }
            return self.stop_search(problem, now);
        }
        if let Some(site) = task.site() {
            return self.site_failed(task, site, status);
        }
        match task {
            Task::Named { game } => {
                self.scraper.store_shut |= status != 404;
                self.next_turn(game.clone());
            }
            Task::Sought { game } => {
                self.scraper.store_shut |= status != 404;
                self.scraper.lost.insert(game.clone());
            }
            Task::Article { game, .. }
            | Task::Cabinet { game }
            | Task::Known { game, .. }
            | Task::Dress { game }
            | Task::Dresses { game, .. } => {
                if status != 404 {
                    self.scraper.lost.insert(game.clone());
                }
            }
            Task::Album { system, .. } if status != 404 => self.lose(&system.clone()),
            Task::Media { game, kind, urls } => {
                self.media_failed(&game.clone(), *kind, urls.clone(), status);
            }
            Task::Boxed { game, .. } => self.next_turn(game.clone()),
            Task::Stock { system, library } => {
                let (system, library) = (system.clone(), *library);
                if status == 0 {
                    // The other systems needn't wait for the same silence.
                    self.scraper.failures += u32::from(!self.scraper.boxes_shut);
                    self.scraper.boxes_shut = true;
                    for task in &mut self.scraper.tasks {
                        if let Task::Stock { system, library } = task {
                            *task = Task::Shelf { system: system.clone(), library: *library };
                        }
                    }
                }
                self.scraper.tasks.push_front(Task::Shelf { system, library });
            }
            Task::Stocks { library } => {
                self.scraper.tasks.push_front(Task::Shelves { library: *library });
            }
            Task::Shelves { library } => self.offer_boxes(*library, &Names::default()),
            // A system without a list there, or a list that got lost. The names of the pictures
            // are often enough.
            Task::Shelf { system, library } if self.has_stock(system, *library) => {
                if status != 404 {
                    self.doubt(system);
                }
                self.fill_shelf(system, *library, &Names::default());
            }
            Task::Shelf { system, library } => {
                if status != 404 {
                    self.doubt(system);
                }
                self.next_shelf(system, library + 1);
            }
            Task::Wiki { system, articles } => {
                self.scraper.lists.1 += 1;
                if *articles && status != 404 {
                    self.lose(system);
                }
            }
            Task::Facts { .. } => self.scraper.lists.1 += 1,
            Task::Store { games } => {
                self.scraper.unsure.extend(games.iter().map(|(game, _)| game.clone()));
                self.after_store(games.clone());
            }
            Task::Cover { game, urls } => {
                let mut urls = urls.clone();
                let last = urls.pop_front().unwrap_or_default();
                let game = game.clone();
                if status != 404 {
                    self.scraper.unsure.insert(game.clone());
                }
                if !urls.is_empty() {
                    self.scraper.tasks.push_front(Task::Cover { game, urls });
                } else if is_screen(&last) {
                    self.keeps(&game);
                } else if self.scraper.turns.contains_key(&game) {
                    self.next_turn(game);
                } else {
                    self.nobody_has(game);
                }
            }
            Task::Search { game } | Task::Grids { game, .. } => self.next_turn(game.clone()),
            // The small print of the same cover.
            Task::Sample { from, url, .. } if url.contains("/coverHQ/") => {
                let system = self.picked_game().map(|index| self.games[index].system.as_str());
                if system.is_some() {
                    let url = url.replace("/coverHQ/", "/coverM/");
                    self.scraper.tasks.push_front(Task::Sample { from, small: url.clone(), url });
                }
            }
            Task::Take { .. } => {
                self.scraper.picker.taking = None;
                self.say("That picture didn't arrive. Try another one.", now);
            }
            _ => {}
        }
    }

    pub(super) fn take_answer(&mut self, id: u32, task: Task, answer: Answer, now: f64) {
        match (task, answer) {
            (Task::Stock { system, library }, Answer::Names(names)) => {
                // An answer that nobody can read is as good as none.
                if let Some(name) = libraries(&system).get(library).filter(|_| !names.is_empty()) {
                    self.scraper.stock.insert(name, *names);
                }
                self.scraper.tasks.push_front(Task::Shelf { system, library });
            }
            (Task::Stocks { library }, Answer::Names(names)) => {
                let index = self.picked_game();
                let system = index.map_or("", |index| self.games[index].system.as_str());
                if let Some(name) = libraries(system).get(library).filter(|_| !names.is_empty()) {
                    self.scraper.stock.insert(name, *names);
                }
                self.scraper.tasks.push_front(Task::Shelves { library });
            }
            (Task::Album { system, library }, Answer::Names(names)) => {
                self.learn_titles(&system, &names);
                self.fill_album(&system, library, &names);
            }
            (Task::Article { game, .. }, Answer::Json(found)) => {
                self.read_article(&game, &found);
            }
            (Task::Sought { game }, Answer::Json(found)) => {
                let title = self.title_of(&game).unwrap_or_default();
                if let Some(number) = sources::store_match(&found, &title) {
                    self.scraper.tasks.push_front(Task::Known { game, number });
                }
            }
            (Task::Known { game, .. }, Answer::Json(found)) => self.learn_known(&game, &found),
            (Task::Book, Answer::Book(pages)) => self.read_book(pages),
            (Task::Cabinet { game }, Answer::Json(found)) => self.read_cabinet(&game, &found),
            (Task::Dress { game }, Answer::Json(found)) => {
                let title = self.title_of(&game).unwrap_or_default();
                if let Some(id) = best_match(&found, &title) {
                    self.ask_dresses(&game, &format!("game/{id}"));
                }
            }
            (Task::Dresses { game, kind, .. }, Answer::Json(found)) => {
                self.dress(&game, kind, &found);
            }
            (Task::Media { game, kind, .. }, Answer::Saved) => self.keep_media(&game, kind, id),
            (Task::Shelf { system, library }, Answer::Names(names)) => {
                self.learn_titles(&system, &names);
                self.fill_album(&system, library, &names);
                self.fill_shelf(&system, library, &names);
            }
            (Task::Wiki { system, articles }, Answer::Wiki(all)) => {
                let (lists, others) = *all;
                if articles {
                    self.learn_articles(&system, &others);
                }
                let answer = Answer::Facts(Box::new(lists));
                self.take_answer(id, Task::Facts { system, library: 0, field: None }, answer, now);
            }
            (Task::Facts { system, .. }, Answer::Facts(lists)) => {
                self.scraper.lists.1 += 1;
                self.learn_titles(&system, &lists[1]);
                for index in 0..self.games.len() {
                    if self.games[index].system != system
                        || !(0..3).any(|field| self.lacks(index, field))
                    {
                        continue;
                    }
                    let wanted = Wanted::new(&self.games[index].path, &self.names[index]);
                    for (field, names) in lists.iter().enumerate() {
                        if let Some(value) = names.find(&wanted) {
                            self.learn_fact(index, field, value.to_owned());
                        }
                    }
                }
            }
            (Task::List { site, system, page }, answer) => {
                let (names, full) = match answer {
                    Answer::Names(names) => (*names, false),
                    Answer::Page(both, full) => {
                        let [names, details] = *both;
                        self.scraper.tomes.entry(system.clone()).or_default().push(details);
                        (names, full)
                    }
                    _ => return self.end_list(site, &system),
                };
                self.scraper.books.entry((site, system.clone())).or_default().push(names);
                if site.link(&system, page + 1, full).is_some() {
                    self.scraper.tasks.push_front(Task::List { site, system, page: page + 1 });
                } else {
                    self.end_list(site, &system);
                }
            }
            (Task::Medal { game, .. }, Answer::Json(found)) => match sources::medal_cover(&found) {
                Some(url) => {
                    self.scraper.tasks.push_front(Task::Cover { game, urls: [url].into() });
                }
                None => self.next_turn(game),
            },
            (Task::Pass, Answer::Json(found)) => match sources::pass_in(&found) {
                Some(pass) => self.scraper.pass = Some(Secret(pass)),
                None => self.give_up(Site::Igdb),
            },
            (Task::Named { game }, Answer::Json(found)) => {
                let title = self.title_of(&game).unwrap_or_default();
                match sources::store_match(&found, &title) {
                    Some(number) => {
                        self.scraper.tasks.push_front(Task::Boxed { game, number });
                    }
                    None => self.next_turn(game),
                }
            }
            (Task::Boxed { game, .. }, Answer::Json(found)) => {
                let item = steam::store_items(&found).into_iter().next();
                let urls = item.map(|item| item.covers).unwrap_or_default();
                if urls.is_empty() {
                    self.next_turn(game);
                } else {
                    self.scraper.tasks.push_front(Task::Cover { game, urls });
                }
            }
            (Task::Shop, Answer::Json(found)) => {
                let title = self.title_of(&self.scraper.picker.game).unwrap_or_default();
                if let Some(number) = sources::store_match(&found, &title) {
                    self.scraper.tasks.push_front(Task::StoreItem { number });
                }
            }
            (Task::Cases, Answer::Json(found)) => {
                for game in found.as_array().into_iter().flatten().take(SOME) {
                    let one = Value::Array(vec![game.clone()]);
                    if let Some(picture) = Names::covers(&one).0.first() {
                        let url = sources::igdb_cover(picture);
                        self.offer("IGDB", url.clone(), url);
                    }
                }
            }
            (Task::Store { games }, Answer::Json(found)) => {
                let mut items = steam::store_items(&found);
                for (game, number) in &games {
                    let Some(item) = items.iter_mut().find(|item| item.number == *number) else {
                        continue;
                    };
                    let Some(index) = self.index_of(game) else {
                        continue;
                    };
                    self.learn_from_store(index, item);
                    let facts = [None, item.developer.take(), item.year.take()];
                    for (field, value) in facts.into_iter().enumerate() {
                        if let Some(value) = value {
                            self.learn_fact(index, field, value);
                        }
                    }
                    let urls = std::mem::take(&mut item.covers);
                    if !urls.is_empty() && self.scraper.wanted.remove(game) {
                        self.scraper.tasks.push_front(Task::Cover { game: game.clone(), urls });
                    }
                }
                self.after_store(games);
            }
            (Task::StoreItem { .. }, Answer::Json(found)) => {
                for item in steam::store_items(&found) {
                    for url in item.covers.into_iter().take(1).chain(item.wide) {
                        self.offer("Steam", url.clone(), url);
                    }
                }
            }
            (Task::Search { game }, Answer::Json(found)) => {
                let title = self.title_of(&game).unwrap_or_default();
                match best_match(&found, &title) {
                    Some(id) => {
                        let id = format!("game/{id}");
                        self.scraper.tasks.push_front(Task::Grids { game, id });
                    }
                    None => self.next_turn(game),
                }
            }
            (Task::Grids { game, .. }, Answer::Json(found)) => {
                let first = found["data"]
                    .as_array()
                    .and_then(|all| all.iter().find_map(|one| grid_url(&one["url"])));
                match first {
                    Some(url) => {
                        self.scraper.tasks.push_front(Task::Cover { game, urls: [url].into() });
                    }
                    None => self.next_turn(game),
                }
            }
            (Task::Cover { game, urls }, Answer::Saved) => {
                self.keep_cover(&game, id, false);
                let screen = urls.front().is_some_and(|url| is_screen(url));
                self.scraper.screens.remove(&game);
                self.scraper.wanted.remove(&game);
                self.scraper.turns.remove(&game);
                self.finds.entry(game.clone()).or_default().screen = screen;
                self.scraper.covers += 1;
                self.scraper.latest.push((game, now));
                if self.scraper.latest.len() > 7 {
                    self.scraper.latest.remove(0);
                }
                if self.scraper.covers % KEEP_EVERY == 0 {
                    self.effects.push(Effect::SaveFinds);
                }
            }
            (Task::Shelves { library }, Answer::Names(names)) => {
                self.offer_boxes(library, &names);
            }
            (Task::Lookup, Answer::Json(found)) => {
                let title = self.title_of(&self.scraper.picker.game).unwrap_or_default();
                if let Some(id) = best_match(&found, &title) {
                    self.scraper.tasks.push_front(Task::Offers { id: format!("game/{id}") });
                }
            }
            (Task::Offers { .. }, Answer::Json(found)) => {
                for one in found["data"].as_array().into_iter().flatten().take(CHOICES) {
                    if let Some(url) = grid_url(&one["url"]) {
                        let small = grid_url(&one["thumb"]).unwrap_or_else(|| url.clone());
                        self.offer("SteamGridDB", url, small);
                    }
                }
            }
            (Task::Sample { from, url, .. }, Answer::Saved) => {
                if self.scraper.picker.offers.len() >= CHOICES {
                    let file = sample_file(self.scraper.samples, id);
                    return self.effects.push(Effect::DropArt(vec![file]));
                }
                self.scraper.picker.offers.push(Offer { from, url, number: id });
                let first = self.scraper.picker.offers.len() == 1;
                if first && self.panel == Panel::Picker && self.spot == Spot::Back {
                    self.spot = Spot::Offer(0);
                }
            }
            (Task::Take { .. }, Answer::Saved) => {
                let game = self.scraper.picker.game.clone();
                self.keep_cover(&game, id, true);
                self.effects.push(Effect::SaveFinds);
                self.leave_room(now);
                self.sound(Sound::Favorite);
            }
            _ => {}
        }
    }

    /// An answer about more than the covers of a system got lost, so a later search looks again.
    pub(super) fn lose(&mut self, system: &str) {
        let games = self.games.iter().filter(|game| game.system == system);
        self.scraper.lost.extend(games.map(|game| game.id.clone()));
    }

    /// The same for its covers.
    pub(super) fn doubt(&mut self, system: &str) {
        let games = self.games.iter().filter(|game| game.system == system);
        self.scraper.unsure.extend(games.map(|game| game.id.clone()));
    }

    pub(super) fn has_stock(&self, system: &str, library: usize) -> bool {
        libraries(system).get(library).is_some_and(|name| self.scraper.stock.contains_key(name))
    }

    /// Looks up the games of a system in one library, and asks for the pictures that it has.
    pub(super) fn fill_shelf(&mut self, system: &str, library: usize, names: &Names) {
        let stock = libraries(system).get(library).and_then(|name| self.scraper.stock.remove(name));
        let mut covers = VecDeque::new();
        for (index, game) in self.games.iter().enumerate() {
            if game.system != system || !self.scraper.wanted.contains(&game.id) {
                continue;
            }
            let mut wanted = Wanted::new(&game.path, &self.names[index]);
            let mut urls = cover_links(system, library, &mut wanted, names, stock.as_ref());
            let old = self.finds.get(&game.id).filter(|find| find.cover.is_some());
            if old.is_some_and(|find| !find.screen) {
                // It has the small print already.
                urls.retain(|url| url.contains("/coverHQ/"));
            }
            if old.is_none() && !self.scraper.screens.contains_key(&game.id) {
                let screens = screen_links(system, library, &names.all(&wanted));
                if !screens.is_empty() {
                    self.scraper.screens.insert(game.id.clone(), screens);
                }
            }
            if !urls.is_empty() {
                covers.push_back(Task::Cover { game: game.id.clone(), urls });
            }
        }
        for cover in &covers {
            if let Task::Cover { game, .. } = cover {
                self.scraper.wanted.remove(game);
            }
        }
        self.next_shelf(system, library + 1);
        covers.append(&mut self.scraper.tasks);
        self.scraper.tasks = covers;
    }

    /// `number` is the one in the name of the file.
    pub(super) fn keep_cover(&mut self, game: &str, number: u32, chosen: bool) {
        let find = self.finds.entry(game.to_owned()).or_default();
        let file = file_name(game, number);
        let old = find.cover.replace(file.clone()).filter(|old| *old != file);
        find.chosen = chosen;
        find.screen = false;
        find.sharp = !self.scraper.unsure.contains(game);
        self.effects.extend(old.map(|old| Effect::DropArt(vec![old])));
        self.art.forget(game);
    }

    // One game ----------------------------------------------------------------------------------

    pub(super) fn picked_game(&self) -> Option<usize> {
        self.index_of(&self.scraper.picker.game)
    }

    pub(crate) fn open_picker(&mut self, now: f64) {
        let Some(index) = self.subject() else { return self.sound(Sound::Edge) };
        if self.scraper.running {
            return self.say("A search is running. Stop it first, or wait for it.", now);
        }
        self.drop_picker();
        self.scraper.samples += 1;
        self.scraper.problem = None;
        self.scraper.failures = 0;
        self.scraper.refused = false;
        self.scraper.closed.clear();
        let game = &self.games[index];
        self.scraper.picker.game.clone_from(&game.id);
        let number = systems::steam_number(&game.uri);
        self.scraper.tasks.extend(number.map(|number| Task::StoreItem { number }));
        if self.site_works(Site::Igdb) && sources::igdb_search(&game.system, "").is_some() {
            self.scraper.tasks.push_back(Task::Cases);
        }
        if sources::on_steam(&game.system) {
            self.scraper.tasks.push_back(Task::Shop);
        }
        if self.grid_key.is_some() {
            self.scraper.tasks.push_back(match number {
                Some(number) => Task::Offers { id: format!("steam/{number}") },
                None => Task::Lookup,
            });
        }
        for library in 0..libraries(&game.system).len() {
            self.scraper.tasks.push_back(if by_id(&game.system) {
                Task::Shelves { library }
            } else {
                Task::Stocks { library }
            });
        }
        self.open_room(Panel::Picker, Spot::Back, now);
        self.pump(now);
    }

    /// Offers what a library has for the open page.
    pub(super) fn offer_boxes(&mut self, library: usize, names: &Names) {
        let Some(index) = self.picked_game() else { return };
        let game = &self.games[index];
        let system = game.system.clone();
        let stock =
            libraries(&system).get(library).and_then(|name| self.scraper.stock.remove(name));
        let mut wanted = Wanted::new(&game.path, &self.names[index]);
        let links = cover_links(&system, library, &mut wanted, names, stock.as_ref());
        // A small print is only asked for when the large scan isn't there.
        let small = |url: &String| url.contains("/coverM/") || url.contains("/ps3/cover/");
        for url in links.into_iter().filter(|url| !small(url)) {
            self.offer("Box", url.clone(), url);
        }
        let releases = names.all(&wanted);
        for url in screen_links(&system, library, &releases[..releases.len().min(1)]) {
            let from = if url.contains("/Named_Titles/") { "Title screen" } else { "In the game" };
            self.offer(from, url.clone(), url);
        }
    }

    /// Forgets the page and the samples that were made for it.
    pub(crate) fn drop_picker(&mut self) {
        if self.scraper.picker.game.is_empty() {
            return;
        }
        let sample = self.scraper.samples;
        let offers = &self.scraper.picker.offers;
        if !offers.is_empty() {
            let name = |offer: &Offer| sample_file(sample, offer.number);
            self.effects.push(Effect::DropArt(offers.iter().map(name).collect()));
        }
        self.scraper.picker = Picker::default();
        self.scraper.stock.clear();
        if !self.scraper.running {
            self.scraper.tasks.clear();
            self.scraper.flying.clear();
        }
    }

    /// Asks for a small picture. It shows up on the page once it's there.
    pub(super) fn offer(&mut self, from: &'static str, url: String, small: String) {
        let picker = &mut self.scraper.picker;
        // More than fit, because not all of them are there.
        if picker.asked < 2 * CHOICES {
            self.scraper.tasks.push_back(Task::Sample { from, url, small });
            picker.asked += 1;
        }
    }

    pub(crate) fn picker_waits(&self) -> bool {
        !(self.scraper.tasks.is_empty() && self.scraper.flying.is_empty())
    }

    pub(crate) fn use_offer(&mut self, place: usize, now: f64) {
        let Some(offer) = self.scraper.picker.offers.get(place) else { return };
        if self.scraper.picker.taking.is_some() {
            return self.sound(Sound::Edge);
        }
        let url = offer.url.clone();
        self.scraper.picker.taking = Some(place);
        self.scraper.tasks.push_front(Task::Take { url });
        self.sound(Sound::Select);
        self.pump(now);
        self.animate(now, 0.2);
    }

    /// Goes back to the cover in the player's own files, or to a printed one.
    pub(crate) fn use_own_cover(&mut self, now: f64) {
        let game = self.scraper.picker.game.clone();
        if let Some(find) = self.finds.get_mut(&game) {
            find.chosen = false;
            if let Some(old) = find.cover.take() {
                self.effects.push(Effect::DropArt(vec![old]));
            }
            self.art.forget(&game);
            self.effects.push(Effect::SaveFinds);
        }
        self.sound(Sound::Toggle);
        self.leave_room(now);
    }

    /// What the player entered as their key, or an empty text to forget it.
    pub(crate) fn set_grid_key(&mut self, key: &str) {
        self.grid_key = (!key.is_empty()).then(|| Secret(key.to_owned()));
        self.scraper.problem = None;
        self.effects.push(Effect::SaveKeys);
    }

    /// The ID for IGDB, or an empty text to forget the account there. The secret follows.
    /// Remembers the ID until its secret is there too, so that a change that is given up keeps the
    /// old pair. Returns whether the secret is needed.
    pub(crate) fn set_igdb_id(&mut self, id: &str) -> bool {
        self.scraper.igdb_id = (!id.is_empty()).then(|| id.to_owned());
        if id.is_empty() {
            self.igdb = None;
            self.scraper.pass = None;
            self.scraper.problem = None;
            self.effects.push(Effect::SaveKeys);
        }
        !id.is_empty()
    }

    pub(crate) fn set_igdb_secret(&mut self, secret: &str) {
        let Some(user) = self.scraper.igdb_id.take() else { return };
        self.igdb = (!secret.is_empty()).then(|| Account { user, key: secret.to_owned() });
        self.scraper.pass = None;
        self.scraper.problem = None;
        self.effects.push(Effect::SaveKeys);
    }

    /// What the page says about the account at IGDB.
    pub(crate) fn igdb_ready(&self) -> bool {
        self.igdb.as_ref().is_some_and(|igdb| !igdb.key.is_empty())
    }
}

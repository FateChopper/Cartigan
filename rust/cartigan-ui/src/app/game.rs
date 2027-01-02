//! One game: its emulator, disc, color, tools, manual and pictures.

use std::sync::Arc;

use cartigan_core::game::Game;
use cartigan_core::systems;

use super::change::next_of;
use super::library::is_prepared;
use super::{App, Disc, Effect, Menu, Panel, Row, Tool, View};
use crate::art::{self, Image, Source};
use crate::audio::Sound;
use crate::media::{FINISHES, die};
use crate::paint::ART_CELL;
use crate::prefs::Seat;
use crate::stage::Piece;
use crate::tween::Tween;

/// The largest a cover gets: enough for a cartridge that fills the upper screen.
const LARGE: (u32, u32) = (1024, 1024);

/// Seconds. Whoever is back this soon may have seen nothing of the game.
const DOUBT: f64 = 60.0;

/// The name of a core as RetroArch shows it.
fn core_label<'a>(system: &str, core: &'a str) -> &'a str {
    let known = systems::cores(system).iter().find(|(file, _)| *file == core);
    known.map_or(core, |(_, name)| name)
}

impl App {
    /// The emulator for a system: the player's choice if it is still installed, or the best match.
    /// See [`systems::split`].
    pub fn player(&self, system: &str) -> Option<String> {
        let chosen = self.prefs.players.get(system).filter(|choice| self.can_use(choice));
        chosen.cloned().or_else(|| systems::usual(system, &self.installed, &self.cores))
    }

    fn can_use(&self, choice: &str) -> bool {
        self.installed.contains(systems::split(choice).0)
    }

    /// The emulator for one game.
    pub fn player_of(&self, game: &Game) -> Option<String> {
        let own = self.prefs.game_players.get(&game.id);
        let native = own.map_or(is_prepared(game), |choice| systems::is_peanuts(choice));
        let own = own.filter(|choice| self.can_use(choice));
        if is_prepared(game) {
            let own = own.filter(|choice| systems::is_peanuts(choice));
            return own.cloned().or_else(|| self.usual_player(&game.system, true));
        }
        // Another version of Peanuts Native is still nearer than another emulator.
        let near = || self.usual_player(&game.system, true).filter(|_| native);
        own.cloned().or_else(near).or_else(|| self.player(&game.system))
    }

    /// The emulator of a system, for its own files or for what Peanuts Native prepared.
    pub(super) fn usual_player(&self, system: &str, prepared: bool) -> Option<String> {
        if !prepared {
            return self.player(system);
        }
        // Before 0.7.1 these games had a line of their own in the settings.
        let mut chosen = [system, systems::PEANUTS]
            .into_iter()
            .filter_map(|system| self.prefs.players.get(system))
            .filter(|choice| systems::is_peanuts(choice) && self.can_use(choice));
        chosen.next().cloned().or_else(|| {
            let all = systems::choices(system, &self.installed);
            all.into_iter().find(|choice| systems::is_peanuts(choice))
        })
    }

    /// Whether the open list of emulators is about a game that only Peanuts Native can open.
    pub(super) fn runs_prepared(&self) -> bool {
        let id = self.runs.1.as_ref();
        id.is_some_and(|id| self.games.iter().any(|game| game.id == *id && is_prepared(game)))
    }

    /// What to hand to the emulator. Peanuts Native gets the game that it prepared itself.
    pub(super) fn hand_over(&self, game: &Game, player: Option<&str>) -> String {
        let nut = self.prepared.get(&game.id).filter(|_| player.is_some_and(systems::is_peanuts));
        // The one in the console, which is the chosen one unless that changed since.
        let inserted = self.prefs.session.as_ref().is_some_and(|session| session.id == game.id);
        let disc = if inserted { self.disc_in() } else { self.disc_of(&game.id) };
        nut.or(disc.map(|disc| &disc.uri)).unwrap_or(&game.uri).clone()
    }

    /// The disc of a game that goes in. Nothing if it has only one.
    pub(super) fn disc_of(&self, id: &str) -> Option<&Disc> {
        self.disc(id, self.prefs.discs.get(id))
    }

    /// The disc that is in the console.
    pub(super) fn disc_in(&self) -> Option<&Disc> {
        let session = self.prefs.session.as_ref()?;
        self.disc(&session.id, session.disc.as_ref())
    }

    pub(super) fn disc(&self, game: &str, own: Option<&String>) -> Option<&Disc> {
        let all = self.discs.get(game)?;
        all.iter().find(|disc| Some(&disc.id) == own).or_else(|| all.first())
    }

    fn next_disc(&mut self, now: f64) {
        let Some(id) = self.game().map(|game| game.id.clone()) else { return };
        let (Some(all), Some(own)) = (self.discs.get(&id), self.disc_of(&id)) else { return };
        let mut after = all.iter().skip_while(|disc| disc.id != own.id).skip(1);
        let next = after.next().or_else(|| all.first()).map(|disc| disc.id.clone());
        self.prefs.discs.extend(next.map(|next| (id, next)));
        self.save();
        self.sound(Sound::Slide);
        self.animate(now, 0.05);
    }

    /// An emulator and its core as text.
    pub(crate) fn player_label(&self, system: &str, choice: &str) -> String {
        let (package, core) = systems::split(choice);
        let name = match self.app_label(package) {
            name if name != package => name,
            _ if systems::is_peanuts(package) => systems::PEANUTS.into(),
            name => name,
        };
        let Some(core) = core else { return name };
        let core = core_label(system, core);
        // Two installed versions of RetroArch would look the same.
        let twin = match package {
            "com.retroarch.aarch64" if self.installed.contains("com.retroarch") => " (64-bit)",
            "com.retroarch.ra32" => " (32-bit)",
            _ => "",
        };
        format!("RetroArch{twin}, {core}")
    }

    /// What a RetroArch has, or nothing if it didn't say. See [`systems::Cores`].
    pub fn set_cores(&mut self, package: &str, files: Option<&[String]>) {
        self.cores.set(package, files);
        self.touch_state();
    }

    /// Why RetroArch would only show a black screen, if it says that it lacks the core.
    pub(super) fn core_missing(&self, system: &str, choice: &str) -> Option<String> {
        let core = systems::split(choice).1.filter(|_| self.cores.has(choice) == Some(false))?;
        let core = core_label(system, core);
        Some(format!("RetroArch needs the core {core}. Get it there: Load Core, Download a Core."))
    }

    /// After a game that was over at once: which core may be missing, if RetroArch can't say. Once
    /// for each core, and never for a game that already ran for a while.
    pub(super) fn stayed_black(&mut self, now: f64) -> Option<String> {
        let session = self.prefs.session.as_ref().filter(|_| self.begun && !self.resuming)?;
        let short = session.since.is_some_and(|since| (0.0..DOUBT).contains(&(now - since)));
        let ran =
            self.prefs.play_seconds.get(&session.id).is_some_and(|all| *all >= 2 * DOUBT as u64);
        let choice = session.player.clone().filter(|_| short && !ran)?;
        let core = systems::split(&choice).1.filter(|_| self.cores.has(&choice).is_none())?;
        let system = &self.games[self.index_of(&session.id)?].system;
        let core = core_label(system, core).to_owned();
        self.doubted.insert(choice).then(|| {
            format!("Stayed black? RetroArch may need the core {core}: Load Core, Download a Core.")
        })
    }

    pub(crate) fn tools(&self) -> Vec<Tool> {
        let mut tools = vec![
            Tool::Play,
            Tool::Flip,
            Tool::Finish,
            Tool::Favorite,
            Tool::Shelves,
            Tool::Notes,
            Tool::Cover,
            Tool::Runs,
        ];
        if self.game().is_some_and(|game| self.discs.contains_key(&game.id)) {
            tools.push(Tool::Disc);
        }
        if self.game().is_some_and(|game| game.manual.is_some()) {
            tools.push(Tool::Manual);
        }
        // Last, so the ones that were always there keep their places.
        tools.push(Tool::About);
        if self.power.device.thor.state > 0 {
            tools.push(Tool::Speed);
        }
        // After the ones that were always there, so they keep their places.
        tools.push(Tool::Pin);
        tools
    }

    pub(crate) fn tool_label(&self, tool: Tool) -> String {
        match tool {
            Tool::Play => "Play".into(),
            Tool::Flip => "Turn over".into(),
            Tool::Finish => format!("Color: {}", FINISHES[self.finish()].0),
            Tool::Favorite if self.game().is_some_and(|game| self.is_favorite(&game.id)) => {
                "Remove favorite".into()
            }
            Tool::Favorite => "Add to favorites".into(),
            Tool::Pin
                if self.game().is_some_and(|game| self.prefs.pinned.as_ref() == Some(&game.id)) =>
            {
                "Unpin from Home".into()
            }
            Tool::Pin => "Pin to Home".into(),
            Tool::Shelves => match (self.shelves_of_game(), self.progress()) {
                (1, Some(stage)) => format!("Shelf: {}", stage.label()),
                (0, _) => "Put on a shelf".into(),
                (1, _) => "On 1 shelf".into(),
                (count, _) => format!("On {count} shelves"),
            },
            Tool::Notes if self.note().is_empty() => "Write a note".into(),
            Tool::Notes => "Read your note".into(),
            Tool::Cover => "Change cover".into(),
            Tool::Runs => {
                let game = self.game();
                game.and_then(|game| Some(self.player_label(&game.system, &self.player_of(game)?)))
                    .unwrap_or_else(|| "No emulator".into())
            }
            Tool::Disc => self.game().map_or_else(String::new, |game| {
                let last = self.discs.get(&game.id).and_then(|all| all.last());
                let number = |disc: Option<&Disc>| disc.map_or(1, |disc| disc.number);
                format!("Disc {} of {}", number(self.disc_of(&game.id)), number(last))
            }),
            Tool::Manual => "Read manual".into(),
            Tool::About => "Story and pictures".into(),
            Tool::Speed => self.game_speed_label().into(),
        }
    }

    pub(crate) fn finish(&self) -> usize {
        self.shown.get(self.selected).map_or(0, |index| self.finish_of(*index))
    }

    pub(crate) fn finish_of(&self, index: usize) -> usize {
        self.prefs
            .finishes
            .get(&self.games[index].id)
            .copied()
            .filter(|index| *index < FINISHES.len())
            .unwrap_or(0)
    }

    pub(super) fn change_finish(&mut self, step: usize, now: f64) {
        let Some(id) = self.game().map(|game| game.id.clone()) else { return };
        let finish = (self.finish() + step) % FINISHES.len();
        if finish == 0 {
            self.prefs.finishes.remove(&id);
        } else {
            self.prefs.finishes.insert(id, finish);
        }
        self.save();
        self.sound(Sound::Select);
        self.animate(now, 0.05);
    }

    /// Whether the large piece on the upper screen can be turned by hand.
    pub(super) fn turns(&self) -> bool {
        let pages = matches!(self.view, View::Tab(_) | View::Inspect);
        pages && matches!(self.piece, Piece::Folder(_) | Piece::Game(_))
    }

    pub(super) fn turn_piece(&mut self, by: f32, now: f64) {
        self.spin.flip(by, now);
        self.animate_upper(now, 1.0);
    }

    pub(super) fn use_tool(&mut self, tool: Tool, now: f64) {
        let before = self.voice.replace(Sound::Key);
        self.use_tool_now(tool, now);
        self.voice = before;
    }

    fn use_tool_now(&mut self, tool: Tool, now: f64) {
        match tool {
            Tool::Play => self.play(now),
            Tool::Flip => {
                self.turn_piece(std::f32::consts::PI, now);
                self.sound(Sound::Move);
            }
            Tool::Finish => self.change_finish(1, now),
            Tool::Favorite => self.toggle_favorite(now),
            Tool::Pin => match self.game().map(|game| game.id.clone()) {
                Some(id) => self.toggle_pin(id, now),
                None => self.sound(Sound::Edge),
            },
            Tool::Shelves => self.open_panel(Panel::Shelves, now),
            Tool::Notes => self.open_notes(now),
            Tool::Cover => self.open_picker(now),
            Tool::Runs => self.open_runs(None, now),
            Tool::Disc => self.next_disc(now),
            Tool::Manual => self.open_manual(),
            Tool::About => self.open_about(now),
            Tool::Speed => self.next_game_speed(now),
        }
    }

    /// Lists the emulators and cores for a system, or for the chosen game.
    pub(super) fn open_runs(&mut self, system: Option<&str>, now: f64) {
        self.runs = match (system, self.game()) {
            (Some(system), _) => (system.to_owned(), None),
            (None, Some(game)) => (game.system.clone(), Some(game.id.clone())),
            _ => return self.sound(Sound::Edge),
        };
        self.open_menu(Menu::Runs, now);
        let rows = self.menu_rows(Menu::Runs);
        self.panel_row = rows.iter().position(|row| self.is_running_with(row)).unwrap_or(0);
        self.follow_menu(now);
    }

    /// Whether a row of that list is the choice right now.
    pub(crate) fn is_running_with(&self, row: &Row) -> bool {
        let Row::Runs(choice) = row else { return false };
        let (system, game) = &self.runs;
        match game {
            Some(game) => self.prefs.game_players.get(game) == choice.as_ref(),
            None => self.prefs.players.get(system) == choice.as_ref(),
        }
    }

    /// The screen for a system, or for one of its games.
    pub(crate) fn seat(&self, system: &str, game: Option<&str>) -> Seat {
        let own = game.and_then(|id| self.prefs.game_seats.get(id));
        own.or_else(|| self.prefs.seats.get(system)).copied().unwrap_or(Seat::usual(system))
    }

    /// Whether the running game has the lower screen, so that Cartigan is on the upper one.
    pub(crate) fn plays_below(&self) -> bool {
        let game = self.session_game().map(|index| &self.games[index]);
        self.view == View::Playing
            && !self.is_alone()
            && !self.covered
            && game.is_some_and(|game| self.seat(&game.system, Some(&game.id)) == Seat::Lower)
    }

    /// What the player chose in the list that is open, or nothing.
    pub(crate) fn chosen_seat(&self) -> Option<Seat> {
        let (system, game) = &self.runs;
        match game {
            Some(game) => self.prefs.game_seats.get(game),
            None => self.prefs.seats.get(system),
        }
        .copied()
    }

    pub(super) fn change_seat(&mut self, forward: bool) {
        let mut all = vec![None];
        all.extend(Seat::ALL.map(Some));
        let next = next_of(&all, self.chosen_seat(), forward);
        let (system, game) = self.runs.clone();
        let (map, key) = match game {
            Some(game) => (&mut self.prefs.game_seats, game),
            None => (&mut self.prefs.seats, system),
        };
        match next {
            Some(seat) => map.insert(key, seat),
            None => map.remove(&key),
        };
    }

    pub(super) fn open_manual(&mut self) {
        let Some(game) = self.subject().map(|index| &self.games[index]) else { return };
        if let Some(uri) = game.manual.clone() {
            self.reading = Some(game.id.clone());
            self.effects.push(Effect::OpenManual(uri));
            self.sound(Sound::Select);
        }
    }

    /// The platform counted a manual's pages, or couldn't open it.
    pub fn manual_opened(&mut self, count: usize, now: f64) {
        let id = self.subject().map(|index| self.games[index].id.clone());
        let Some(id) = self.reading.take().filter(|asked| Some(asked) == id.as_ref()) else {
            return;
        };
        let over_game = matches!(self.view, View::Playing | View::Paused);
        if !over_game && self.view != View::Inspect {
            return;
        }
        if count == 0 {
            self.say("This manual can't be opened. Check the PDF in your ES-DE folder.", now);
            return;
        }
        // It opens where the player left it.
        let page = self.prefs.pages.get(&id).copied().unwrap_or(0).min(count - 1);
        // On the only screen the page belongs on the card, because that covers the large piece.
        if over_game || self.is_alone() {
            self.panel = Panel::Manual { page, count };
        } else {
            self.panel = Panel::Closed;
            self.view = View::Manual { page, count };
        }
        self.page_scroll = Tween::still(0.0);
        self.animate(now, 0.05);
    }

    pub(super) fn turn_page(&mut self, forward: bool, now: f64) {
        let (page, count) = match (&mut self.view, &mut self.panel) {
            (View::Manual { page, count }, _) | (_, Panel::Manual { page, count }) => (page, count),
            _ => return,
        };
        let next = if forward { *page + 1 } else { page.wrapping_sub(1) };
        if next < *count {
            *page = next;
            self.page_scroll = Tween::still(0.0);
            if let Some(index) = self.subject() {
                self.prefs.pages.insert(self.games[index].id.clone(), next);
                self.save();
            }
            self.sound(Sound::Move);
        } else {
            self.sound(Sound::Edge);
        }
        self.animate(now, 0.05);
    }

    pub(super) fn scroll_page(&mut self, down: bool, now: f64) {
        let to = self.page_scroll.target() + if down { 0.34 } else { -0.34 };
        let time = self.seconds(0.2);
        self.page_scroll.go(now, to.clamp(0.0, 1.0), time);
        self.animate(now, 0.22);
    }

    fn app_label(&self, package: &str) -> String {
        self.apps
            .iter()
            .find(|app| app.package == package)
            .map_or(package, |app| &app.label)
            .to_owned()
    }

    pub(crate) fn cover(&mut self, index: usize, large: bool) -> Option<Arc<Image>> {
        let own = self.cover_uri(index);
        let game = &self.games[index];
        let key = if large { format!("large:{}", game.id) } else { art::small(&game.id) };
        self.art.get(&key, || {
            let max = if large { LARGE } else { ART_CELL };
            let printed = Source::Label {
                title: self.names[index].clone(),
                system: game.system.clone(),
                on_disc: false,
            };
            match own {
                Some(uri) => (Source::Uri(uri), Some(printed), max),
                None => (printed, None, max),
            }
        })
    }

    /// Whether what Cartigan prints on a game has to fit a disc.
    pub(crate) fn prints_round(&self, index: usize) -> bool {
        die(&self.games[index].system).is_disc()
    }

    /// The picture on the front of the cartridge or disc: its own scan, or else the cover.
    pub(crate) fn label_art(&mut self, index: usize, large: bool) -> Option<Arc<Image>> {
        let own = self.cover_uri(index);
        let on_disc = self.prints_round(index);
        let game = &self.games[index];
        let scan = match (&game.media_image, &own) {
            // Cartridges have a label, and a photo of a whole cartridge doesn't belong on it.
            (Some(scan), own) if on_disc || own.is_none() => Some(scan.clone()),
            // Printed for its round shape.
            (None, None) if on_disc => None,
            _ => return self.cover(index, large),
        };
        let key = format!("{}:label:{}", if large { "large" } else { "small" }, game.id);
        self.art.get(&key, || {
            let max = if large { LARGE } else { ART_CELL };
            let printed = Source::Label {
                title: self.names[index].clone(),
                system: game.system.clone(),
                on_disc,
            };
            match scan {
                Some(scan) => (Source::Uri(scan), Some(printed), max),
                None => (printed, None, max),
            }
        })
    }

    pub(crate) fn app_icon(&mut self, index: usize) -> Option<Arc<Image>> {
        let package = self.apps[index].package.clone();
        self.package_icon(&package)
    }

    /// The icon for a cartridge that fills the screen, or the small one until that is there.
    pub(crate) fn app_art(&mut self, index: usize, small: bool) -> Option<Arc<Image>> {
        let icon = self.app_icon(index);
        if small {
            return icon;
        }
        let package = &self.apps[index].package;
        let source = || (Source::App(package.clone()), None, (768, 768));
        self.art.get(&format!("large:app:{package}"), source).or(icon)
    }

    pub(crate) fn package_icon(&mut self, package: &str) -> Option<Arc<Image>> {
        let source = || (Source::App(package.to_owned()), None, (384, 384));
        self.art.get(&format!("app:{package}"), source)
    }

    pub(crate) fn back_cover(&mut self, index: usize, (w, h): (f32, f32)) -> Option<Arc<Image>> {
        let game = &self.games[index];
        let own = game.back_cover.clone();
        let key = format!("large:back:{}", game.id);
        let title = self.names[index].clone();
        let text = self.about_of(index).unwrap_or_default().to_owned();
        self.art.get(&key, || {
            let found = self.finds.get(&game.id);
            let year = game
                .release_date
                .as_deref()
                .and_then(|date| date.get(..4))
                .filter(|year| *year != "0000")
                .or_else(|| found?.year.as_deref());
            let players = match game.players.as_deref().map(str::trim) {
                Some("1") => Some("1 player".to_owned()),
                Some(count) => Some(format!("{} players", count.replace('-', " to "))),
                None => found.and_then(|found| found.more.players.clone()),
            };
            let facts = [Some(game.system.clone()), year.map(str::to_owned), players]
                .into_iter()
                .flatten()
                .map(|fact| fact.trim().to_owned())
                .filter(|fact| !fact.is_empty())
                .collect::<Vec<_>>()
                .join(" / ");
            let one_line = matches!(
                crate::media::die(&game.system),
                crate::media::Die::Card | crate::media::Die::Ds
            );
            let printed = Source::Back { title, text, facts, one_line };
            match own {
                Some(uri) => (Source::Uri(uri), Some(printed), LARGE),
                None => {
                    let long = 1408.0 / w.max(h);
                    let size = ((w * long).round() as u32, (h * long).round() as u32);
                    (printed, None, size)
                }
            }
        })
    }
}

//! The pages over the lower screen: notes, shelves, names and accounts.

use super::{Any, App, Button, Effect, Menu, Naming, Panel, Tab, View};
use crate::audio::Sound;
use crate::cabinet;
use crate::layout;
use crate::prefs::Progress;
use crate::profile::MAX_NICKNAME;
use crate::rooms::{self, Spot};
use crate::steam::{self};
use crate::trophies::{Account, PARTS, State, Trophies};
use crate::tween::Tween;

const MAX_NOTE: usize = 2000;
const MAX_SHELVES: usize = 40;
const MAX_SHELF_NAME: usize = 20;
const MAX_FOLDER_NAME: usize = 32;
/// Characters of an account name or key.
const MAX_KEY: usize = 64;
const MAX_WEB: usize = 1000;

impl App {
    /// The game that a page is about: the one in the console, or the one taken out.
    pub(crate) fn subject(&self) -> Option<usize> {
        match self.view {
            View::Playing | View::Paused => self.session_game(),
            _ => self.shown.get(self.selected).copied(),
        }
    }

    pub(crate) fn note(&self) -> &str {
        let note = self.subject().and_then(|index| self.prefs.notes.get(&self.games[index].id));
        note.map_or("", String::as_str)
    }

    /// Whether the game stands on a shelf.
    pub(crate) fn on_shelf(&self, name: &str) -> bool {
        let Some(id) = self.subject().map(|index| &self.games[index].id) else { return false };
        self.prefs.shelves.get(name).is_some_and(|games| games.contains(id))
    }

    pub(super) fn shelves_of_game(&self) -> usize {
        let own = self.prefs.shelves.keys().filter(|name| self.on_shelf(name)).count();
        own + usize::from(self.progress().is_some())
    }

    /// How far the player got with the game.
    pub(crate) fn progress(&self) -> Option<Progress> {
        let id = &self.games[self.subject()?].id;
        self.prefs.progress.get(id).copied()
    }

    /// Rows on the page of shelves: how far the player got, every shelf, then a new one.
    pub(crate) fn shelf_rows(&self) -> usize {
        Progress::ALL.len() + self.prefs.shelves.len() + 1
    }

    pub(crate) fn open_panel(&mut self, panel: Panel, now: f64) {
        self.panel = panel;
        self.panel_row = 0;
        self.begin_typing();
        self.page_scroll = Tween::still(0.0);
        self.sound(Sound::Open);
        self.unfold(now);
    }

    pub(super) fn open_notes(&mut self, now: f64) {
        let writing = self.note().is_empty();
        self.open_panel(Panel::Notes { writing }, now);
    }

    pub(crate) fn open_menu(&mut self, menu: Menu, now: f64) {
        self.open_panel(Panel::Menu(menu), now);
        self.dock = None;
        if menu == Menu::Folders {
            self.panel_row = self.filter;
            self.follow_menu(now);
        }
    }

    pub(crate) fn close_panel(&mut self, now: f64) {
        if self.in_guestbook() {
            self.release_guest_press(now);
        }
        self.music.trial = None;
        self.drop_draft();
        match std::mem::replace(&mut self.panel, Panel::Closed) {
            Panel::Closed => return,
            Panel::Finds => {
                self.clear_rooms();
                self.show(now);
            }
            Panel::Picker => {
                self.drop_picker();
                self.show(now);
            }
            Panel::Shelves | Panel::Name => {
                // A shelf disappears when its last game is taken off.
                self.prefs.shelves.retain(|_, games| !games.is_empty());
                self.stamps.due = true;
                self.rebuild_filters();
            }
            Panel::Notes { .. } => {
                self.stamps.due = true;
                if let Some(id) = self.subject().map(|index| self.games[index].id.clone()) {
                    if self.note().trim().is_empty() {
                        self.prefs.notes.remove(&id);
                    }
                }
            }
            Panel::Manual { .. } => self.art.keep_page(None),
            _ => self.show(now),
        }
        // The list below a menu shares its place with the menu.
        if self.view == View::Tab(Tab::Settings) {
            self.follow_page(now);
        }
        self.save();
        self.animate(now, 0.05);
    }

    /// Labels of the buttons below a page.
    pub(crate) fn bar(&self) -> &'static [&'static str] {
        match self.panel {
            Panel::Notes { writing: false } => &["Close", "Write"],
            Panel::Notes { writing: true } => &["Done"],
            Panel::Shelves => &["Done"],
            Panel::Name => match self.naming {
                Naming::User
                | Naming::Key
                | Naming::GridKey
                | Naming::IgdbId
                | Naming::IgdbSecret
                | Naming::SteamUser
                | Naming::SteamKey
                | Naming::Address
                | Naming::Field => {
                    if self.key_page().is_some() {
                        &["Cancel", "Get key", "Paste"]
                    } else {
                        &["Cancel", "Paste"]
                    }
                }
                _ => &["Cancel"],
            },
            Panel::Manual { .. } => &["Previous", "Close", "Next"],
            _ => &[],
        }
    }

    /// The website that has the key that the keyboard asks for.
    fn key_page(&self) -> Option<Any> {
        match self.naming {
            Naming::Key => Some(Any::TrophyKey),
            Naming::GridKey => Some(Any::GridKey),
            Naming::IgdbId | Naming::IgdbSecret => Some(Any::IgdbKey),
            Naming::SteamKey => Some(Any::SteamKey),
            _ => None,
        }
    }

    pub(super) fn use_bar(&mut self, index: usize, now: f64) {
        let before = self.voice.replace(Sound::Key);
        self.use_bar_now(index, now);
        self.voice = before;
    }

    fn use_bar_now(&mut self, index: usize, now: f64) {
        match (self.panel, index) {
            (Panel::Notes { writing: false }, 1) => {
                self.panel = Panel::Notes { writing: true };
                self.begin_typing();
                self.sound(Sound::Select);
                self.animate(now, 0.05);
            }
            (Panel::Name, 0) => {
                self.named(now);
                self.sound(Sound::Back);
            }
            (Panel::Name, 1) if self.key_page().is_some() => {
                self.effects.extend(self.key_page().map(Effect::OpenAny));
                self.errand = true;
                self.sound(Sound::Select);
            }
            (Panel::Name, _) => self.effects.push(Effect::Paste),
            (Panel::Manual { .. }, 0) => self.turn_page(false, now),
            (Panel::Manual { .. }, 2) => self.turn_page(true, now),
            _ => {
                self.close_panel(now);
                self.sound(Sound::Back);
            }
        }
    }

    pub(super) fn use_shelf(&mut self, row: usize, now: f64) {
        let Some(id) = self.subject().map(|index| self.games[index].id.clone()) else { return };
        self.panel_row = row;
        if let Some(stage) = Progress::ALL.get(row) {
            // A game stands on one of the three at most.
            if self.prefs.progress.remove(&id) != Some(*stage) {
                self.prefs.progress.insert(id, *stage);
            }
            self.save();
            self.sound(Sound::Select);
            return self.animate(now, 0.05);
        }
        let row = row - Progress::ALL.len();
        if let Some((_, games)) = self.prefs.shelves.iter_mut().nth(row) {
            if !games.remove(&id) {
                games.insert(id);
            }
            self.save();
            self.sound(Sound::Select);
            self.animate(now, 0.05);
        } else if row >= MAX_SHELVES {
            self.say("That's as many shelves as fit.", now);
            self.sound(Sound::Edge);
        } else {
            self.ask_name(Naming::Shelf, String::new(), now);
        }
    }

    /// Opens the keyboard for a short text that starts out as `draft`.
    pub(crate) fn ask_name(&mut self, naming: Naming, draft: String, now: f64) {
        self.naming = naming;
        self.draft = draft;
        self.open_panel(Panel::Name, now);
    }

    /// Leaves the keyboard for the page that opened it.
    fn named(&mut self, now: f64) {
        self.draft.clear();
        match self.naming {
            Naming::Shelf => self.open_panel(Panel::Shelves, now),
            Naming::Folder => self.open_menu(Menu::Folder, now),
            Naming::Nickname => self.open_room(Panel::Passport, Spot::Nickname, now),
            Naming::Visitor => {
                self.open_room(Panel::Guestbook, Spot::Guest(crate::guestbook::Key::Name), now)
            }
            Naming::Color => self.open_room(Panel::Studio, Spot::Custom, now),
            Naming::User | Naming::Key => self.open_cabinet(now),
            Naming::GridKey => self.open_room(Panel::Finds, Spot::GridKey, now),
            Naming::IgdbId | Naming::IgdbSecret => {
                self.open_room(Panel::Finds, Spot::IgdbKey, now);
            }
            Naming::SteamUser | Naming::SteamKey => self.open_menu(Menu::Steam, now),
            Naming::Address | Naming::Field => self.open_surf(now),
            Naming::Issue => self.issue_named(now),
        }
    }

    /// Takes the text from the keyboard. What isn't right yet stays there.
    pub(crate) fn finish_name(&mut self, now: f64) {
        let text = self.draft.trim().to_owned();
        match self.naming {
            Naming::Shelf => {
                let game = self.subject().map(|index| self.games[index].id.clone());
                let Some(id) = game.filter(|_| !text.is_empty()) else {
                    return self.sound(Sound::Edge);
                };
                self.prefs.shelves.entry(text).or_default().insert(id);
            }
            Naming::Folder => {
                let Some(key) = self.folder_key() else { return self.named(now) };
                if text.is_empty() || text == self.usual_label(self.filter) {
                    self.prefs.folder_names.remove(&key);
                } else {
                    self.prefs.folder_names.insert(key, text);
                }
            }
            Naming::Nickname => self.prefs.nickname = text,
            Naming::Visitor => {
                self.set_guest_name(text);
                return self.named(now);
            }
            Naming::Issue => {
                self.set_issue_words(&text);
                return self.named(now);
            }
            Naming::Address => return self.finish_address(&text, now),
            Naming::Field => return self.finish_field(now),
            Naming::Color => {
                let digits = text.trim_start_matches('#');
                match u32::from_str_radix(digits, 16) {
                    Ok(color) if digits.len() == 6 => self.tint_folder(Some(color)),
                    _ => {
                        self.say("Enter a color such as 359ACC", now);
                        return self.sound(Sound::Edge);
                    }
                }
            }
            Naming::GridKey => {
                self.set_grid_key(&text);
                return self.named(now);
            }
            Naming::IgdbId => {
                if self.set_igdb_id(&text) {
                    self.sound(Sound::Select);
                    return self.ask_name(Naming::IgdbSecret, String::new(), now);
                }
                return self.named(now);
            }
            Naming::User
            | Naming::Key
            | Naming::IgdbSecret
            | Naming::SteamUser
            | Naming::SteamKey
                if text.is_empty() =>
            {
                return self.sound(Sound::Edge);
            }
            Naming::IgdbSecret => {
                self.set_igdb_secret(&text);
                return self.named(now);
            }
            Naming::SteamUser | Naming::SteamKey => {
                if let Some(next) = self.steam_named(self.naming, &text) {
                    self.sound(Sound::Select);
                    return self.ask_name(next, String::new(), now);
                }
                self.named(now);
                return self.ask_steam(now);
            }
            Naming::User => {
                // The key follows, and only both together are an account.
                self.trophies = Trophies::default();
                self.account = Some(Account { user: text, key: String::new() });
                return self.ask_name(Naming::Key, String::new(), now);
            }
            Naming::Key => {
                if let Some(account) = &mut self.account {
                    account.key = text;
                }
                self.effects.push(Effect::SaveAccount);
                return self.named(now);
            }
        }
        self.save();
        self.named(now);
    }

    /// Types into the note, or the name that was asked for.
    /// How many letters fit into the text that is open.
    pub(crate) fn typing_limit(&self) -> usize {
        match (self.panel, self.naming) {
            (Panel::Closed, _) => 40,
            (Panel::Name, Naming::Shelf) => MAX_SHELF_NAME,
            (Panel::Name, Naming::Folder) => MAX_FOLDER_NAME,
            (Panel::Name, Naming::Nickname | Naming::Visitor) => MAX_NICKNAME,
            (Panel::Name, Naming::Color) => 7,
            (Panel::Name, Naming::Address | Naming::Field) => MAX_WEB,
            (Panel::Name, Naming::Issue) => crate::issue::LONGEST,
            (Panel::Name, _) => MAX_KEY,
            _ => MAX_NOTE,
        }
    }

    /// Adds what was on the clipboard to the open text.
    pub fn paste(&mut self, text: &str, now: f64) {
        if self.panel != Panel::Name {
            return;
        }
        let room = self.typing_limit().min(MAX_WEB).saturating_sub(self.draft.chars().count());
        let words = matches!(self.naming, Naming::Address | Naming::Field | Naming::Issue);
        let fits = |c: &char| !c.is_control() && (words || !c.is_whitespace());
        let text = text.trim().chars().filter(fits);
        self.draft.extend(text.take(room));
        self.typing.behind = 0;
        self.sound(Sound::Move);
        self.animate(now, 0.05);
    }

    /// Whether there is a whole account. Without one, nobody is asked anything.
    pub(crate) fn signed_in(&self) -> bool {
        self.account.as_ref().is_some_and(|account| !account.key.is_empty())
    }

    pub(crate) fn ask_trophies(&mut self, now: f64) {
        if !self.signed_in() || self.trophies.state == State::Asking {
            return;
        }
        self.round += 1;
        self.empty_cabinet(false);
        self.trophies.state = State::Asking;
        self.ask_part(0);
        self.animate(now, 0.05);
    }

    fn ask_part(&mut self, part: usize) {
        if let Some(account) = &self.account {
            let url = account.url(part);
            self.effects.push(Effect::Ask { round: self.round, part, url });
        }
    }

    /// Takes an answer from RetroAchievements. `status` is the HTTP status, or 0 if there was no
    /// connection.
    pub fn answered(&mut self, round: u32, part: usize, status: u16, body: &str, now: f64) {
        if part >= steam::FIRST {
            return self.steam_answered(round, part, status, body, now);
        }
        if part == cabinet::PAGE {
            return self.badges_answered(round, status, body, now);
        }
        let Some(account) = self.account.as_ref().filter(|_| round == self.round) else { return };
        if self.trophies.state != State::Asking {
            return;
        }
        self.trophies.answer(account, part, status, body);
        if self.trophies.state == State::Asking && part + 1 < PARTS {
            self.ask_part(part + 1);
        }
        self.trophies_came(now);
        self.animate(now, 0.05);
    }

    pub(super) fn sign_out(&mut self, now: f64) {
        self.round += 1;
        self.account = None;
        self.trophies = Trophies::default();
        self.empty_cabinet(true);
        self.panel_row = 0;
        self.page_scroll = Tween::still(0.0);
        self.effects.push(Effect::SaveAccount);
        self.say("Your account is gone from this device", now);
    }

    pub(super) fn panel_button(&mut self, button: Button, now: f64) {
        use Button::{A, B, Down, L1, Left, R1, Right, Start, Up, Y};
        if rooms::is_room(self.panel) {
            return self.room_button(button, now);
        }
        match (self.panel, button) {
            (Panel::Closed, _) => {}
            (Panel::Manual { .. }, Left | L1) => self.turn_page(false, now),
            (Panel::Manual { .. }, Right | R1 | A) => self.turn_page(true, now),
            (Panel::Manual { .. }, Up | Down) => self.scroll_page(button == Down, now),
            (Panel::Notes { writing: false }, Up | Down) => self.scroll_page(button == Down, now),
            (Panel::Notes { writing: false }, A | Y) => self.use_bar(1, now),
            (Panel::Shelves, Up | Down) => {
                match Self::step(self.panel_row, self.shelf_rows(), 1, button) {
                    Some(next) => {
                        self.panel_row = next;
                        let page = layout::shelves(self);
                        let row = next as f32;
                        let top = (row + 1.0 - page.visible).max(0.0);
                        let time = self.seconds(0.18);
                        self.page_scroll.go(now, self.page_scroll.target().clamp(top, row), time);
                        self.sound(Sound::Move);
                        self.animate(now, 0.2);
                    }
                    None => self.sound(Sound::Edge),
                }
            }
            (Panel::Menu(menu), Up | Down | Left | Right | A) => {
                let rows = self.menu_rows(menu);
                match (button, Self::step(self.panel_row, rows.len(), 1, button)) {
                    (Up | Down, Some(next)) => {
                        self.panel_row = next;
                        self.follow_menu(now);
                        self.sound(Sound::Move);
                    }
                    (Up | Down, None) => self.sound(Sound::Edge),
                    _ => self.use_row(&rows[self.panel_row.min(rows.len() - 1)], button, now),
                }
            }
            (Panel::Shelves, A) => self.use_shelf(self.panel_row, now),
            (Panel::Name, B) => self.use_bar(0, now),
            (_, B) => {
                self.sound(Sound::Back);
                // These belong to a page, and lead back to it.
                match self.panel {
                    Panel::Menu(Menu::Fit) => self.open_tones(now),
                    Panel::Menu(Menu::Dsp) if !self.dsp_on() => self.open_tones(now),
                    Panel::Menu(Menu::WidgetAdd | Menu::WidgetEdit) => self.open_widgets(now),
                    _ => self.close_panel(now),
                }
            }
            (Panel::Notes { writing: true }, Start) => self.use_bar(0, now),
            (Panel::Name, Start) => self.write(layout::DONE, now),
            (Panel::Name, Button::Select) if self.bar().len() > 1 => self.use_bar(1, now),
            (Panel::Notes { writing: true } | Panel::Name, _)
                if self.typing_button(button, now) => {}
            _ => self.sound(Sound::Edge),
        }
    }
}

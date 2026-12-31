//! What the rows of the menus and Settings do.

use cartigan_core::systems;

use super::{Access, Any, App, Button, Effect, Menu, NIGHTS, Naming, Row, Tab};
use crate::audio::Sound;
use crate::developer::FULL_SPEEDS;
use crate::haptics::Feel;
use crate::hub::BUBBLES;
use crate::mixer::Fader;
use crate::prefs::{Arrange, Face, Motion, Ritual, Rumble, SIZES, Sort, Tv, VOLUMES};
use crate::saver::SAVERS;
use crate::theme::FOLDERS;
use crate::trophies::State;
use crate::tween::Tween;
use crate::typing::Letters;

/// The choice after or before one, around the end.
pub(crate) fn next_of<T: Clone + PartialEq>(options: &[T], own: T, forward: bool) -> T {
    let at = options.iter().position(|option| *option == own).unwrap_or(0);
    options[(at + if forward { 1 } else { options.len() - 1 }) % options.len()].clone()
}

/// Whether left and right change a row.
pub(crate) fn is_choice(row: &Row) -> bool {
    matches!(
        row,
        Row::Wear
            | Row::Night
            | Row::Hue
            | Row::Wallpaper
            | Row::Waves
            | Row::Prints
            | Row::ShowRate
            | Row::FullSpeed
            | Row::Saver
            | Row::Discord
            | Row::Columns
            | Row::Grid
            | Row::FolderRows
            | Row::Accent
            | Row::Bubble(_)
            | Row::ChargeShow
            | Row::Face
            | Row::Ritual
            | Row::Quick
            | Row::MusicOn
            | Row::Clicks
            | Row::Sounds
            | Row::Haptics
            | Row::Motion
            | Row::ReducedMotion
            | Row::Mark
            | Row::Dim
            | Row::Follow
            | Row::Swap
            | Row::Tv
            | Row::Player(_)
            | Row::Seat
            | Row::FolderSort
            | Row::FolderView
            | Row::Arrange
            | Row::Mixer
            | Row::Rocker
            | Row::Buttons
            | Row::Letters
            | Row::Light
            | Row::LowerLight
            | Row::Knob(_)
            | Row::Underclock
            | Row::DeepRest
            | Row::SpeakerFix
            | Row::SameLight
            | Row::Timeout
            | Row::IssueWhat
            | Row::IssuePlace
            | Row::IssueOften
    )
}

impl App {
    /// Presses a row with A, or moves its choice with left and right.
    pub(super) fn use_row(&mut self, row: &Row, button: Button, now: f64) {
        let before = self.voice.replace(Sound::Row);
        let was = self.switched(row);
        self.withheld = was.map(|_| None);
        self.use_row_now(row, button, now);
        let withheld = self.withheld.take().flatten();
        match self.switched(row) {
            // Up for on and down for off, so nobody has to look.
            Some(on) if was == Some(!on) => {
                self.flip_switch(row, now);
                self.sound(if on { Sound::On } else { Sound::Off });
            }
            _ => withheld.into_iter().for_each(|sound| self.sound(sound)),
        }
        self.voice = before;
    }

    fn use_row_now(&mut self, row: &Row, button: Button, now: f64) {
        let choice = is_choice(row);
        match (row, button) {
            (Row::Mixer, Button::A) => return self.open_mixer(now),
            // Nothing to choose until Android lets Cartigan do it.
            (Row::Rocker, Button::Left | Button::Right) if !self.strip.allowed => {
                return self.sound(Sound::Edge);
            }
            (Row::Player(system), Button::A) => return self.open_runs(Some(system), now),
            _ => {}
        }
        if choice || button == Button::A {
            if self.use_power(row, button != Button::Left, button == Button::A, now) {
                return;
            }
            self.change_row(row, button != Button::Left, now);
        } else {
            self.sound(Sound::Edge);
        }
    }

    fn change_row(&mut self, row: &Row, forward: bool, now: f64) {
        let key = self.folder_key();
        let papers = self.wallpapers();
        let prefs = &mut self.prefs;
        match row {
            Row::Wear => prefs.wear = !prefs.wear,
            Row::Night => prefs.nightfall = next_of(&NIGHTS, prefs.nightfall, forward),
            Row::Hue => {
                let step = if forward { 1 } else { FOLDERS.len() };
                prefs.hue = (prefs.hue + step) % (FOLDERS.len() + 1);
            }
            Row::Looks => return self.open_looks(now),
            Row::Wallpaper => prefs.wallpaper = next_of(&papers, prefs.wallpaper, forward),
            Row::Waves => prefs.waves = !prefs.waves,
            Row::Prints => prefs.prints = !prefs.prints,
            Row::ChargeShow => prefs.charge_show = !prefs.charge_show,
            Row::ShowRate => {
                prefs.show_rate = !prefs.show_rate;
                self.picture_run = self.picture_run.wrapping_add(1);
                self.picture_stats = [None; 2];
            }
            Row::Rehearse => return self.rehearse(now),
            Row::FullSpeed => {
                prefs.full_speed = next_of(&FULL_SPEEDS, prefs.full_speed, forward);
            }
            Row::Saver => prefs.saver = next_of(&SAVERS, prefs.saver, forward),
            Row::SaverNow if prefs.reduced_motion => {
                return self.say("It needs motion. Turn off Reduce motion first.", now);
            }
            Row::SaverNow => return self.start_saver(now),
            Row::Reload => return self.load_again(now),
            Row::AndroidDeveloper => {
                return self.effects.push(Effect::OpenAny(Any::Developer));
            }
            Row::Discord => prefs.discord = !prefs.discord,
            Row::Columns => {
                prefs.columns = 3 + (prefs.columns - 3 + if forward { 1 } else { 3 }) % 4;
                prefs.grid = 0;
            }
            Row::Grid => {
                prefs.grid = (prefs.grid + if forward { 1 } else { SIZES }) % (SIZES + 1);
            }
            Row::FolderRows => {
                let step = if forward { 1 } else { SIZES };
                prefs.folder_rows = (prefs.folder_rows + step) % (SIZES + 1);
            }
            Row::Accent => {
                let step = if forward { 1 } else { FOLDERS.len() };
                prefs.accent = (prefs.accent + step) % (FOLDERS.len() + 1);
            }
            Row::Bubbles => return self.open_menu(Menu::Bubbles, now),
            Row::Bubble(place) => {
                let (mut all, choices) = (self.bubbles(), self.bubble_choices(*place));
                let Some(own) = all.get_mut(*place) else { return };
                *own = next_of(&choices, *own, forward);
                self.prefs.bubbles = if all == BUBBLES { Vec::new() } else { all };
            }
            Row::Quick => prefs.quick_resume = !prefs.quick_resume,
            Row::Ritual => {
                const ORDER: [Ritual; 3] = [Ritual::Full, Ritual::Quick, Ritual::Off];
                prefs.ritual = next_of(&ORDER, prefs.ritual, forward);
            }
            Row::MusicOn => {
                prefs.music_on = !prefs.music_on;
                if prefs.music_on && prefs.music_volume == 0 {
                    prefs.music_volume = 65;
                }
                (self.music.on, self.music.asked) = (prefs.music_on, prefs.music_on);
                self.music.blocked = false;
            }
            Row::Clicks => prefs.clicks = !prefs.clicks,
            Row::Sounds => {
                let step = if forward { 1 } else { VOLUMES };
                prefs.volume = (prefs.volume + step) % (VOLUMES + 1);
            }
            Row::Haptics => {
                const ORDER: [Option<Rumble>; 4] =
                    [None, Some(Rumble::Light), Some(Rumble::Medium), Some(Rumble::Strong)];
                let own = prefs.haptics.then_some(prefs.rumble);
                let next = next_of(&ORDER, own, forward);
                prefs.haptics = next.is_some();
                prefs.rumble = next.unwrap_or_default();
                // A sample of how strong it is now.
                self.haptic(Feel::new(Sound::Insert, false));
            }
            Row::ReducedMotion => prefs.reduced_motion = !prefs.reduced_motion,
            Row::Mark => prefs.mark = !prefs.mark,
            Row::Motion => {
                const ORDER: [Motion; 3] = [Motion::Sway, Motion::Turn, Motion::Still];
                prefs.motion = next_of(&ORDER, prefs.motion, forward);
            }
            Row::Dim => {
                const ORDER: [(bool, bool); 3] = [(true, false), (true, true), (false, false)];
                let dims = prefs.dim_while_playing;
                let own = (dims, dims && prefs.black_when_dim);
                (prefs.dim_while_playing, prefs.black_when_dim) = next_of(&ORDER, own, forward);
            }
            Row::Follow => {
                prefs.follow = !prefs.follow;
                // Whoever turns it on again wants to know how.
                prefs.follow_tips = 0;
            }
            Row::Tv => prefs.tv = next_of(&Tv::ALL, prefs.tv, forward),
            Row::Swap => prefs.swap_screens = !prefs.swap_screens,
            Row::Letters => prefs.letters = next_of(&Letters::ALL, prefs.letters, forward),
            Row::Mixer => return self.nudge(Fader::Media, forward, now),
            Row::Rocker => return self.turn_rocker(now),
            Row::Buttons => return self.turn_buttons(now),
            Row::FolderName => {
                let own = self.folder_key().and_then(|key| self.prefs.folder_names.get(&key));
                let name = own.cloned().unwrap_or_default();
                return self.ask_name(Naming::Folder, name, now);
            }
            Row::FolderStudio => return self.open_studio(now),
            Row::FolderMusic => {
                return self.open_folder_music(now);
            }
            Row::FolderSort => {
                let Some(key) = self.folder_key() else { return };
                let own = self.sort_of(&self.filters[self.filter]);
                let next = next_of(&Sort::ALL, own, forward);
                self.prefs.folder_sorts.insert(key, next);
                self.rearrange(now);
            }
            Row::FolderView => {
                let Some(key) = key else { return };
                let mut options = vec![None];
                options.extend(Arrange::ALL.map(Some));
                let own = prefs.folder_views.get(&key).copied();
                match next_of(&options, own, forward) {
                    Some(view) => prefs.folder_views.insert(key, view),
                    None => prefs.folder_views.remove(&key),
                };
                self.rearrange(now);
            }
            Row::Face => {
                prefs.face = next_of(&Face::ALL, prefs.face, forward);
                self.follow_folder(now, true);
                self.follow_selection(now, true);
            }
            Row::Arrange => {
                prefs.arrange = next_of(&Arrange::ALL, prefs.arrange, forward);
                self.rearrange(now);
            }
            Row::Guide => return self.open_guide(now),
            Row::MusicRoom => return self.open_music(now),
            Row::FitOpen | Row::FitSite | Row::FitRemove => return self.use_fit(row, now),
            Row::DspUse | Row::DspOpen | Row::DspSite => return self.use_dsp(row, now),
            Row::WidgetAdd(_) | Row::WidgetRemove(_) => return self.use_widget(row, now),
            Row::Store => return self.choose_store(now),
            Row::StoreChoice(index) => return self.use_store_choice(*index, now),
            Row::Avatar => return self.open_passport(now),
            Row::Beside(index) => return self.use_beside(*index, now),
            Row::SignIn => return self.ask_name(Naming::User, String::new(), now),
            Row::SignOut => self.sign_out(now),
            Row::Refresh => {
                self.panel_row = 0;
                self.page_scroll = Tween::still(0.0);
                self.trophies.state = State::Unknown;
                self.ask_trophies(now);
            }
            Row::FolderEarlier | Row::FolderLater => {
                return self.move_folder(*row == Row::FolderLater, now);
            }
            Row::Folder(index) => {
                self.close_panel(now);
                return self.change_folder(*index, now);
            }
            Row::AllApps => {
                self.close_panel(now);
                return self.open_apps(now);
            }
            Row::AllSettings => {
                self.close_panel(now);
                return self.open_tab(Tab::Settings, now);
            }
            Row::DeviceSettings => {
                return self.effects.push(Effect::OpenAny(Any::DeviceSettings));
            }
            Row::Achievements => return self.effects.push(Effect::OpenAny(Any::Achievements)),
            Row::Ayn => return self.effects.push(Effect::Allow(Access::Ayn)),
            Row::OpenApp | Row::AppInfo | Row::Uninstall => {
                let Some(app) = self.chosen_app().cloned() else { return };
                self.close_panel(now);
                self.sound(Sound::Select);
                return self.effects.push(match row {
                    Row::OpenApp => Effect::OpenApp(app.package),
                    Row::AppInfo => Effect::AppInfo(app.package),
                    _ => Effect::Uninstall(app.package),
                });
            }
            // They went to [`App::use_power`].
            Row::Fact(..)
            | Row::Equalizer
            | Row::Power
            | Row::Light
            | Row::LowerLight
            | Row::Knob(_)
            | Row::Underclock
            | Row::DeepRest
            | Row::SpeakerFix
            | Row::SameLight
            | Row::Timeout
            | Row::SleepNow
            | Row::BatterySaver
            | Row::Access
            | Row::MayChange
            | Row::Below
            | Row::MayRead
            | Row::Keys
            | Row::Report => return,
            Row::Runs(choice) => {
                let inserted = self.session_game();
                let before = inserted.and_then(|index| self.player_of(&self.games[index]));
                let (system, game) = self.runs.clone();
                let prefs = &mut self.prefs;
                let (map, key) = match game {
                    Some(game) => (&mut prefs.game_players, game),
                    None => (&mut prefs.players, system),
                };
                match choice {
                    Some(choice) => map.insert(key, choice.clone()),
                    None => map.remove(&key),
                };
                let after = inserted.and_then(|index| self.player_of(&self.games[index]));
                if before != after && !self.fresh() {
                    let text = "The game in the console changes over after you take it out.";
                    self.say(text, now);
                }
                self.close_panel(now);
            }
            Row::Seat => self.change_seat(forward),
            Row::RomFolder => return self.effects.push(Effect::PickRomFolder),
            Row::AddRomFolder => return self.effects.push(Effect::AddRomFolder),
            Row::EsDeFolder => return self.effects.push(Effect::PickEsDeFolder),
            Row::SaveSync => prefs.save_sync = !prefs.save_sync,
            Row::SavesFolder => return self.effects.push(Effect::PickSaveFolder { sync: false }),
            Row::SyncFolder => return self.effects.push(Effect::PickSaveFolder { sync: true }),
            Row::SyncNow => {
                if self.prefs.session.is_some() {
                    return self
                        .say("Take the game out first. Saves stay still while it is in.", now);
                }
                if !self.prefs.save_sync {
                    return self.say("Turn on carrying saves first.", now);
                }
                return self.effects.push(Effect::SyncSaves {
                    pull: true,
                    push: true,
                    system: String::new(),
                    path: String::new(),
                });
            }
            Row::Backup => return self.effects.push(Effect::Backup),
            Row::Update => return self.use_update(),
            Row::Issue
            | Row::IssueWhat
            | Row::IssuePlace
            | Row::IssueOften
            | Row::IssueWords
            | Row::IssueSend => return self.use_issue(row, forward, now),
            Row::Restore => return self.effects.push(Effect::Restore),
            Row::Paper(_) | Row::OnePaper => return self.use_paper(row, now),
            Row::SaveLook => return self.effects.push(Effect::SaveLook),
            Row::OpenLook => return self.effects.push(Effect::OpenLook),
            Row::UndoLook => return self.undo_look(now),
            Row::GoBack => return self.effects.push(Effect::GoBack { undo: self.returned }),
            Row::Rescan => return self.effects.push(Effect::Rescan),
            Row::Scrape => return self.open_finds(now),
            Row::HomeApp => return self.effects.push(Effect::ChooseHomeApp),
            Row::Player(system) => {
                let options = systems::choices(system, &self.installed);
                if options.is_empty() {
                    return self.say("Install an emulator for these games first.", now);
                }
                let own = self.player(system);
                let next = next_of(&options, own.unwrap_or_default(), forward);
                self.prefs.players.insert(system.clone(), next);
            }
        }
        self.follow_pages(now);
        self.save();
        self.sound(Sound::Toggle);
        self.animate(now, 0.05);
    }
}

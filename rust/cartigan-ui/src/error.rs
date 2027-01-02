//! The friendly screen after a game didn't start, or its emulator closed right away.
//! The cartridge goes back first, through the usual way back, and the upper screen says what
//! happened in plain words. The lower screen stays the library.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::app::{App, Button, Screen};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::hub;
use crate::layout;
use crate::paint::{Align, Painter};
use crate::theme::{Color, ThemeName};

/// Seconds after a launch in which the emulator coming back counts as closing right away.
pub(crate) const QUICK_EXIT: f64 = 5.0;

static PANICKED: AtomicBool = AtomicBool::new(false);

/// Remembers that something in Cartigan panicked, so the next frame can say so.
pub fn note_panic() {
    PANICKED.store(true, Ordering::SeqCst);
}

/// What went wrong, as the player hears it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    NoEmulator,
    CantOpen,
    MissingFile,
    NoAccess,
    MissingCore,
    Interrupted,
    ClosedEarly,
    Internal,
    Other,
}

impl Failure {
    /// Sorts the reason the platform gave.
    pub fn of(reason: &str) -> Self {
        let lower = reason.to_lowercase();
        if lower.contains("no emulator") || lower.contains("install gamenative") {
            Self::NoEmulator
        } else if lower.contains("can't open games from cartigan") {
            Self::CantOpen
        } else if lower.contains("file is missing") {
            Self::MissingFile
        } else if lower.contains("blocked access") || lower.contains("may not open your games") {
            Self::NoAccess
        } else if lower.contains("needs the core") {
            Self::MissingCore
        } else if lower.contains("another app came in front") {
            Self::Interrupted
        } else {
            Self::Other
        }
    }

    /// A short title, and one line of what to try.
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::NoEmulator => (
                "This game's emulator isn't installed",
                "Install one, or pick another in Settings.",
            ),
            Self::CantOpen => (
                "This game's emulator can't open it from Cartigan",
                "Pick another emulator in Settings.",
            ),
            Self::MissingFile => {
                ("The game file couldn't be opened", "Check the card, or scan again in Settings.")
            }
            Self::NoAccess => (
                "The game file couldn't be opened",
                "Android blocked access. Choose your ROMs folder again in Settings.",
            ),
            Self::MissingCore => (
                "The emulator is missing this game's core",
                "In RetroArch: Load Core, Download a Core.",
            ),
            Self::Interrupted => ("The game didn't start", "Another app came in front. Try again."),
            Self::ClosedEarly => (
                "The emulator closed right after starting",
                "It closed right away. If that wasn't you, check the emulator.",
            ),
            Self::Internal => {
                ("Something went wrong in Cartigan", "Back to the library, then try again.")
            }
            Self::Other => ("The game didn't start", "Try again, or check the emulator."),
        }
    }
}

/// The error screen that shows.
#[derive(Debug, Clone)]
pub struct Problem {
    pub failure: Failure,
    /// What the platform said, for the technical detail.
    pub detail: String,
    pub expanded: bool,
}

/// Whether an emulator that came back at now closed right after its launch at since.
pub fn closed_early(since: Option<f64>, now: f64) -> bool {
    since.is_some_and(|since| (0.0..QUICK_EXIT).contains(&(now - since)))
}

impl App {
    /// Shows the error screen. The caller has already put the cartridge back.
    pub(crate) fn show_problem(&mut self, failure: Failure, detail: impl Into<String>, now: f64) {
        self.problem = Some(Problem { failure, detail: detail.into(), expanded: false });
        // A press that was held before must not resume a game when it is let go.
        self.hold = None;
        self.animate(now, 0.2);
    }

    /// Shows the friendly screen if something panicked since the last frame.
    pub(crate) fn check_panic(&mut self, now: f64) {
        // Later panics are only logged, so a panic on every frame doesn't bring the screen back.
        if PANICKED.swap(false, Ordering::SeqCst) && !self.panic_shown {
            self.panic_shown = true;
            self.close_panel(now);
            self.show_problem(Failure::Internal, "Cartigan ran into an internal problem.", now);
        }
    }

    /// Keys on the error screen: A or B goes back to the library, Down or Up shows the detail.
    pub(crate) fn problem_button(&mut self, button: Button, now: f64) {
        match button {
            Button::A | Button::B => {
                self.problem = None;
                self.sound(Sound::Back);
                self.animate(now, 0.2);
            }
            Button::Down | Button::Up | Button::X => {
                if let Some(problem) = &mut self.problem {
                    problem.expanded = !problem.expanded;
                    self.sound(Sound::Select);
                    self.animate(now, 0.2);
                }
            }
            _ => self.sound(Sound::Edge),
        }
    }
}

const TITLE_LINE: f32 = 34.0;
const HINT_LINE: f32 = 24.0;
const DETAIL_LINE: f32 = 22.0;
/// From the top of a detail row to the baseline of its text.
const DETAIL_BASELINE: f32 = DETAIL_LINE / 2.0 + 13.0 * 0.34;

/// The error screen on the upper screen, in the active theme's glass.
pub(crate) fn upper(app: &mut App, p: &mut Painter, now: f64) {
    if app.problem.is_none() {
        return;
    }
    let (w, h) = p.size;
    let u = layout::upper(app);
    let t = app.theme();
    p.wear(&t);
    app.wallpaper_in(p, Screen::Upper, &t, false, now);
    p.foreground();
    let Some(problem) = &app.problem else { return };
    let (title, hint) = problem.failure.words();
    let width = (w * 0.7).min(620.0 * u);
    let inner_w = width - 56.0 * u;
    // Title and hint wrap, so a long line is never cut with an ellipsis.
    let titles = p.fonts.wrap((26.0 * u).round().clamp(6.0, 600.0), title, inner_w, 4);
    let hints = p.fonts.wrap((17.0 * u).round().clamp(6.0, 600.0), hint, inner_w, 4);
    let details = if problem.expanded {
        p.fonts.wrap((13.0 * u).round().clamp(6.0, 600.0), &problem.detail, inner_w, 6)
    } else {
        Vec::new()
    };
    let extra_title = titles.len().saturating_sub(1) as f32;
    let extra_hint = hints.len().saturating_sub(1) as f32;
    let height = (150.0
        + TITLE_LINE * extra_title
        + HINT_LINE * extra_hint
        + DETAIL_LINE * details.len() as f32)
        * u;
    let rect = Rect::new((w - width) / 2.0, (h - height) / 2.0, width, height);
    let (plate, ink) = match t.name {
        ThemeName::Light => (t.ink, t.panel),
        _ => (t.panel.mix(Color::WHITE, 0.2), t.ink),
    };
    hub::glass(p, u, rect, 22.0 * u, plate, 0.0);
    let inner = rect.inset(28.0 * u);
    #[cfg(test)]
    tests::CARD.with(|card| card.set(Some(inner)));
    let middle = inner.x + inner.w / 2.0;
    for (row, line) in titles.iter().enumerate() {
        let y = rect.y + (26.0 + 18.0 + 26.0 * 0.34 + TITLE_LINE * row as f32) * u;
        p.text(26.0 * u, middle, y, Align::Center, ink, line);
    }
    let hint_top = 68.0 + TITLE_LINE * extra_title;
    for (row, line) in hints.iter().enumerate() {
        let y = rect.y + (hint_top + 13.0 + 17.0 * 0.34 + HINT_LINE * row as f32) * u;
        p.text(17.0 * u, middle, y, Align::Center, ink, line);
    }
    let detail_top = 100.0 + TITLE_LINE * extra_title + HINT_LINE * extra_hint;
    for (row, line) in details.iter().enumerate() {
        let y = rect.y + (detail_top + DETAIL_LINE * row as f32 + DETAIL_BASELINE) * u;
        p.text(13.0 * u, middle, y, Align::Center, ink, line);
    }
    let action = Rect::new(inner.x, rect.y + rect.h - 44.0 * u, inner.w, 26.0 * u);
    let words = if problem.expanded {
        "A: Back to library"
    } else {
        "A: Back to library      Down: details"
    };
    p.text_fit(16.0 * u, action, Align::Center, ink, words);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::View;
    use crate::prefs::Ritual;
    use crate::text::Fonts;

    fn library() -> App {
        let mut app = App::new(
            crate::prefs::Prefs { ritual: Ritual::Off, ..Default::default() },
            Fonts::new(None),
        );
        let games = (0..3)
            .map(|i| cartigan_core::game::Game {
                id: format!("id-{i}"),
                title: format!("Game {i}"),
                system: "SNES".into(),
                uri: format!("uri-{i}"),
                ..Default::default()
            })
            .collect();
        app.set_apps(
            vec![crate::AppEntry { package: "com.retroarch.aarch64".into(), ..Default::default() }],
            0.0,
        );
        app.set_games(games, 0.0);
        if app.view == View::Tab(crate::app::Tab::Home) {
            app.button(Button::A, 0.0);
            app.button_up(Button::A, 0.0);
        }
        app
    }

    fn press(app: &mut App, button: Button, now: f64) {
        app.button(button, now);
        app.button_up(button, now);
        app.finish_bounce(now);
    }

    /// Starts the chosen game and answers its check. Returns the launch number.
    fn launch(app: &mut App, now: f64) -> u32 {
        app.take_effects();
        press(app, Button::A, now);
        let launch = app
            .take_effects()
            .into_iter()
            .find_map(|effect| match effect {
                crate::Effect::Check { launch, .. } => Some(launch),
                _ => None,
            })
            .expect("a check");
        app.checked(launch, None, now);
        for effect in app.take_effects() {
            if let crate::Effect::Launch { launch, .. } = effect {
                app.started(launch);
            }
        }
        launch
    }

    #[test]
    fn every_failure_gets_plain_words() {
        let cases = [
            ("No emulator for SNES is installed. Pick one in Settings.", Failure::NoEmulator),
            ("This is a computer game. Install GameNative to play it here.", Failure::NoEmulator),
            (
                "This emulator can't open games from Cartigan. Pick another one in Settings.",
                Failure::CantOpen,
            ),
            (
                "This game's file is missing. Check the card, or scan again in Settings.",
                Failure::MissingFile,
            ),
            (
                "Android blocked access to this game. Choose your ROMs folder again in Settings.",
                Failure::NoAccess,
            ),
            (
                "RetroArch may not open your games yet. Open it once by itself and allow it.",
                Failure::NoAccess,
            ),
            (
                "RetroArch needs the core Snes9x. Get it there: Load Core, Download a Core.",
                Failure::MissingCore,
            ),
            ("Another app came in front, so the game didn't start.", Failure::Interrupted),
            ("The emulator didn't start. Open it once by itself, then try again.", Failure::Other),
            ("This file needs the game's title ID in it, like PCSE00120.", Failure::Other),
        ];
        for (reason, failure) in cases {
            assert_eq!(Failure::of(reason), failure, "{reason}");
        }
        assert_eq!(Failure::NoEmulator.words().0, "This game's emulator isn't installed");
        assert_eq!(Failure::MissingFile.words().0, "The game file couldn't be opened");
        assert_eq!(Failure::NoAccess.words().0, "The game file couldn't be opened");
        assert_eq!(
            Failure::ClosedEarly.words(),
            (
                "The emulator closed right after starting",
                "It closed right away. If that wasn't you, check the emulator."
            )
        );
        for failure in [
            Failure::NoEmulator,
            Failure::CantOpen,
            Failure::MissingFile,
            Failure::NoAccess,
            Failure::MissingCore,
            Failure::Interrupted,
            Failure::ClosedEarly,
            Failure::Internal,
            Failure::Other,
        ] {
            let (title, hint) = failure.words();
            assert!(!title.is_empty() && !hint.is_empty(), "{failure:?}");
        }
    }

    #[test]
    fn only_a_return_within_five_seconds_counts_as_closing_early() {
        assert!(closed_early(Some(10.0), 10.5));
        assert!(closed_early(Some(10.0), 14.99));
        assert!(!closed_early(Some(10.0), 15.0));
        assert!(!closed_early(Some(10.0), 40.0));
        assert!(!closed_early(None, 10.5), "paused, or from an earlier start of the device");
        assert!(!closed_early(Some(10.0), 9.0), "a clock that went backwards");
    }

    #[test]
    fn a_game_that_does_not_start_goes_back_and_shows_why() {
        let mut app = library();
        let launch = launch(&mut app, 1.0);
        assert_eq!(app.view, View::Playing);
        app.launch_failed(launch, "No emulator for SNES is installed. Pick one in Settings.", 1.2);
        assert_eq!(app.prefs.session, None, "the cartridge is back out");
        assert_ne!(app.view, View::Playing);
        let problem = app.problem.as_ref().expect("the error screen");
        assert_eq!(problem.failure, Failure::NoEmulator);
        assert!(problem.detail.contains("No emulator"));
        assert_eq!(app.toast(), None, "the error screen says it, so no toast repeats it");
        press(&mut app, Button::Down, 1.4);
        assert!(app.problem.as_ref().unwrap().expanded);
        press(&mut app, Button::A, 1.6);
        assert!(app.problem.is_none(), "back to the library");
    }

    #[test]
    fn an_emulator_that_closes_right_away_shows_the_soft_message() {
        let mut app = library();
        launch(&mut app, 1.0);
        app.behind();
        app.returned(3.0);
        assert_eq!(app.prefs.session, None, "ejected as usual");
        assert_eq!(app.problem.as_ref().map(|p| p.failure), Some(Failure::ClosedEarly));

        let mut app = library();
        launch(&mut app, 1.0);
        app.behind();
        app.returned(30.0);
        assert_eq!(app.prefs.session, None);
        assert!(app.problem.is_none(), "a normal quit later says nothing");

        let mut app = library();
        launch(&mut app, 1.0);
        app.behind();
        app.home(2.0);
        assert!(app.problem.is_none(), "pressing Home is the player leaving");
    }

    #[test]
    fn a_panic_shows_the_friendly_screen_on_the_next_frame() {
        let _guard = PANIC_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = library();
        note_panic();
        app.tick(5.0);
        assert_eq!(app.problem.as_ref().map(|p| p.failure), Some(Failure::Internal));
        press(&mut app, Button::B, 5.2);
        app.tick(5.3);
        assert!(app.problem.is_none(), "shown once");
    }

    static PANIC_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn a_panic_that_repeats_shows_the_friendly_screen_only_once() {
        let _guard = PANIC_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = library();
        note_panic();
        app.tick(5.0);
        assert_eq!(app.problem.as_ref().map(|p| p.failure), Some(Failure::Internal));
        press(&mut app, Button::A, 5.2);
        for frame in 0..5 {
            note_panic();
            app.tick(5.3 + frame as f64 / 60.0);
            assert!(app.problem.is_none(), "a later panic is only logged");
        }
        assert!(!PANICKED.load(Ordering::SeqCst));
    }

    #[test]
    fn a_resume_that_fails_takes_the_cartridge_out_and_goes_back_to_the_library() {
        let mut app = library();
        launch(&mut app, 1.0);
        app.home(10.0);
        assert_eq!(app.view, View::Paused);
        app.resume(11.0);
        assert_eq!(app.view, View::Playing);
        let resume = app
            .take_effects()
            .into_iter()
            .find_map(|effect| match effect {
                crate::Effect::Launch { launch, .. } => Some(launch),
                _ => None,
            })
            .expect("a resume");
        app.launch_failed(resume, "The emulator didn't start.", 11.2);
        assert!(app.problem.is_some());
        assert_eq!(app.prefs.session, None, "the cartridge comes out before the error shows");
        press(&mut app, Button::A, 11.5);
        assert!(app.problem.is_none());
        assert!(matches!(app.view, View::Tab(crate::app::Tab::Collection | crate::app::Tab::Home)));
        assert_eq!(app.prefs.session, None);
    }

    thread_local! {
        pub(super) static CARD: std::cell::Cell<Option<Rect>> = const { std::cell::Cell::new(None) };
    }

    #[test]
    fn every_card_shows_its_words_in_full_on_the_thor() {
        let size = (1920.0, 1080.0);
        let failures = [
            Failure::NoEmulator,
            Failure::CantOpen,
            Failure::MissingFile,
            Failure::NoAccess,
            Failure::MissingCore,
            Failure::Interrupted,
            Failure::ClosedEarly,
            Failure::Internal,
            Failure::Other,
        ];
        let details = [
            "No emulator for SNES is installed. Pick one in Settings.",
            "This game's file is missing. Check the card, or scan again in Settings.",
            "The emulator came back 3.6 s after the launch.",
            "Cartigan ran into an internal problem.",
        ];
        let mut app = library();
        app.resize(Screen::Upper, size.0, size.1);
        let mut painter = Painter::new(Fonts::new(None));
        for outfit in crate::outfit::Outfit::ALL {
            app.prefs.outfit = outfit;
            let cases = failures
                .iter()
                .flat_map(|&failure| [(failure, details[0], false), (failure, details[0], true)])
                .chain(details.iter().map(|&detail| (Failure::Other, detail, true)));
            for (failure, detail, expanded) in cases {
                app.problem = Some(Problem { failure, detail: detail.to_owned(), expanded });
                painter.begin(size.0, size.1);
                CARD.with(|card| card.set(None));
                crate::paint::WRITTEN.with(|written| *written.borrow_mut() = Some(Vec::new()));
                upper(&mut app, &mut painter, 1.0);
                let drawn = crate::paint::WRITTEN
                    .with(|written| written.borrow_mut().take())
                    .unwrap_or_default();
                let inner = CARD.with(|card| card.take()).expect("the error card");
                let (title, hint) = failure.words();
                let action = drawn.last().expect("the way back");
                let text = &drawn[..drawn.len() - 1];
                let expected = if expanded {
                    format!("{title} {hint} {detail}")
                } else {
                    format!("{title} {hint}")
                };
                let joined =
                    text.iter().map(|line| line.text.as_str()).collect::<Vec<_>>().join(" ");
                assert_eq!(joined, expected, "{outfit:?} {failure:?}");
                assert!(!action.text.contains('…'), "{outfit:?} {failure:?}: {}", action.text);
                for line in text {
                    assert!(!line.text.contains('…'), "{outfit:?} {failure:?}: {}", line.text);
                    assert!(
                        line.width <= inner.w + 2.0,
                        "{outfit:?} {failure:?}: {} is {} wide, room is {}",
                        line.text,
                        line.width,
                        inner.w
                    );
                    assert!(
                        line.x - line.width / 2.0 >= inner.x - 2.0
                            && line.x + line.width / 2.0 <= inner.x + inner.w + 2.0
                            && line.y >= inner.y
                            && line.y < action.y,
                        "{outfit:?} {failure:?}: {} at {}, {}",
                        line.text,
                        line.x,
                        line.y
                    );
                }
            }
        }
    }
}

//! Reporting an issue. A few choices make a text, the upper screen shows all of it, and then GitHub
//! opens with it filled in. Cartigan sends nothing: the player presses Submit there.
//!
//! A report is public. Nothing goes in that says who the player is or which games they have.

use cartigan_core::systems;
use serde::Deserialize;

use crate::app::{App, Effect, Menu, Naming, Panel, Row, Screen, change::next_of};
use crate::audio::Sound;
use crate::draw::side_room;
use crate::geometry::Rect;
use crate::paint::{Align, Painter};
use crate::stage;
use crate::theme::{Color, Theme};

/// Counts the changes of this form, so whoever reads the reports knows what to expect.
const FORM: u32 = 1;
/// Letters of the player's own words. The whole report has to fit into an address.
pub(crate) const LONGEST: usize = 280;
/// Seconds after which the text must have been drawn, if the upper screen can be seen.
const UNSEEN: f64 = 0.4;
/// Bytes of one thing that Android says.
const FACT: usize = 120;

/// What can be wrong. LOOP.md in the handoff says where to look for each of them.
pub(crate) const WHAT: [&str; 11] = [
    "Something looks wrong",
    "Buttons or touch",
    "The keyboard",
    "The second screen",
    "Starting a game",
    "Covers or game info",
    "Sound or music",
    "Slow or not smooth",
    "Battery or heat",
    "It closed by itself",
    "Something else",
];
const SECOND_SCREEN: usize = 3;
const STARTING: usize = 4;
pub(crate) const PLACES: [&str; 7] = [
    "On Home",
    "In an open folder",
    "While a game starts",
    "While a game runs",
    "In another app",
    "In a menu or Settings",
    "Everywhere",
];
const GAME_STARTS: usize = 2;
const GAME_RUNS: usize = 3;
pub(crate) const OFTEN: [&str; 3] = ["Every time", "Now and then", "Once"];
pub(crate) const OPEN: &str = "Not said";
pub(crate) const CHOOSE: &str = "Choose";

/// What only Android knows, see `Reports.java`. Everything can be missing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Facts {
    pub device: String,
    pub android: String,
    pub firmware: String,
    /// Every screen as Android sees it.
    pub screens: String,
    /// Where Cartigan's own code stopped last since this version came: a file and a line.
    pub problem: String,
    /// The same for the Java part.
    pub crash: String,
    /// How often Cartigan ended by itself since then, and how.
    pub ended: String,
}

/// The answers so far. They last until Cartigan closes, or until the next report after one.
#[derive(Debug, Clone, Default)]
pub(crate) struct Issue {
    what: Option<usize>,
    place: Option<usize>,
    often: Option<usize>,
    pub(crate) words: String,
    facts: Facts,
    /// The text as it was last drawn as a whole, on a screen that can be seen. Only that one may go
    /// to GitHub, because Android's part comes later, and the screens or the last game can change.
    read: Option<(String, String)>,
    /// When the last row was pressed without that.
    asked: Option<f64>,
    /// The upper screen didn't show it after that, so it goes where the buttons are.
    below: bool,
    sent: bool,
}

/// Only what a name or a version is made of, so nothing in it can turn into something else on GitHub.
fn plain(text: &str) -> String {
    let fits = |c: &char| c.is_alphanumeric() || " .,:;-_()/+".contains(*c);
    let mut room = FACT;
    // GitHub turns an address into a link, even a bare one.
    let text = text.replace('$', ".").replace("://", " ").replace("www.", "www ");
    let short = text.chars().filter(fits).take_while(|c| {
        let left = room.checked_sub(c.len_utf8());
        room = left.unwrap_or(0);
        left.is_some()
    });
    short.collect::<String>().trim().to_owned()
}

/// A place in the code without the folders of the computer that built it.
fn place_in_code(text: &str) -> String {
    let text = plain(text);
    let parts: Vec<&str> = text.split('/').collect();
    let own = parts.iter().rposition(|part| part.starts_with("cartigan-"));
    parts[own.unwrap_or(parts.len().saturating_sub(3))..].join("/")
}

fn one_of(options: &[&'static str], own: Option<usize>) -> Option<&'static str> {
    own.and_then(|own| options.get(own).copied())
}

/// The next answer. `none` says whether it can go back to no answer.
fn turn(count: usize, own: Option<usize>, none: bool, forward: bool) -> Option<usize> {
    let mut options: Vec<Option<usize>> = Vec::new();
    if none {
        options.push(None);
    }
    options.extend((0..count).map(Some));
    match own {
        None if !none => Some(if forward { 0 } else { count - 1 }),
        _ => next_of(&options, own, forward),
    }
}

impl App {
    pub(crate) fn open_issue(&mut self, now: f64) {
        if self.issue.sent {
            let facts = std::mem::take(&mut self.issue.facts);
            self.issue = Issue { facts, ..Issue::default() };
        }
        self.unread_issue();
        self.effects.push(Effect::IssueFacts);
        self.open_menu(Menu::Issue, now);
    }

    /// What Android knows about the device and about Cartigan's last crash.
    pub fn set_issue_facts(&mut self, facts: Facts, now: f64) {
        self.issue.facts = facts;
        self.touch_state();
        self.animate(now, 0.05);
    }

    pub(crate) fn issue_text(&self, row: &Row) -> (String, String) {
        let issue = &self.issue;
        let (label, value) = match row {
            Row::Issue => ("Report an issue", "On GitHub"),
            Row::IssueWhat => ("What is wrong", one_of(&WHAT, issue.what).unwrap_or(CHOOSE)),
            Row::IssuePlace => ("Where", one_of(&PLACES, issue.place).unwrap_or(OPEN)),
            Row::IssueOften => ("How often", one_of(&OFTEN, issue.often).unwrap_or(OPEN)),
            Row::IssueWords if issue.words.is_empty() => ("In your words", "Add, if you like"),
            Row::IssueWords => ("In your words", &*issue.words),
            _ => ("Read it, then send it", "Open GitHub"),
        };
        (label.into(), value.into())
    }

    pub(crate) fn issue_options(&self, row: &Row) -> Vec<String> {
        let (first, options): (Option<&str>, &[&str]) = match row {
            Row::IssueWhat => (self.issue.what.is_none().then_some(CHOOSE), &WHAT),
            Row::IssuePlace => (Some(OPEN), &PLACES),
            _ => (Some(OPEN), &OFTEN),
        };
        first.iter().chain(options).map(|option| (*option).to_owned()).collect()
    }

    pub(crate) fn use_issue(&mut self, row: &Row, forward: bool, now: f64) {
        let issue = &mut self.issue;
        match row {
            Row::IssueWhat => issue.what = turn(WHAT.len(), issue.what, false, forward),
            Row::IssuePlace => issue.place = turn(PLACES.len(), issue.place, true, forward),
            Row::IssueOften => issue.often = turn(OFTEN.len(), issue.often, true, forward),
            Row::IssueWords => {
                let words = issue.words.clone();
                return self.ask_name(Naming::Issue, words, now);
            }
            Row::IssueSend => return self.send_issue(now),
            _ => return self.open_issue(now),
        }
        self.sound(Sound::Toggle);
        self.touch_state();
        self.animate(now, 0.05);
    }

    /// Back from the keyboard, on the row that opened it.
    pub(crate) fn issue_named(&mut self, now: f64) {
        self.open_menu(Menu::Issue, now);
        self.choose_issue_row(&Row::IssueWords, now);
    }

    pub(crate) fn set_issue_words(&mut self, text: &str) {
        let text: String = text.chars().filter(|c| !c.is_control()).take(LONGEST).collect();
        self.issue.words = text.trim().to_owned();
    }

    fn choose_issue_row(&mut self, row: &Row, now: f64) {
        let place = self.menu_rows(Menu::Issue).iter().position(|other| other == row);
        self.panel_row = place.unwrap_or(0);
        self.follow_menu(now);
    }

    /// Whether the last row is the chosen one, which shows the text.
    fn is_reading_issue(&self) -> bool {
        self.panel == Panel::Menu(Menu::Issue)
            && self.menu_rows(Menu::Issue).get(self.panel_row) == Some(&Row::IssueSend)
    }

    /// The text was just drawn on this screen, all of it if it `fits`.
    pub(crate) fn drew_issue(&mut self, screen: Screen, fits: bool) {
        // Behind another app nobody can read it.
        let hidden = screen == Screen::Upper && !self.is_alone() && self.is_away();
        if fits && !hidden && self.is_reading_issue() {
            self.issue.read = Some((self.issue_title(), self.issue_body()));
            self.issue.asked = None;
        }
    }

    /// It has to be on a screen again before it can go.
    pub(crate) fn unread_issue(&mut self) {
        (self.issue.read, self.issue.asked, self.issue.below) = (None, None, false);
    }

    fn send_issue(&mut self, now: f64) {
        if self.issue.what.is_none() {
            self.choose_issue_row(&Row::IssueWhat, now);
            self.say("Choose what is wrong first.", now);
            return self.sound(Sound::Edge);
        }
        let text = (self.issue_title(), self.issue_body());
        if self.issue.read.as_ref() != Some(&text) {
            // A finger goes straight here, before the text was on the screen. Or something in it is
            // another one since then.
            self.issue.below |= self.issue.asked.is_some_and(|asked| now - asked > UNSEEN);
            self.issue.asked.get_or_insert(now);
            self.follow_menu(now);
            self.touch_state();
            self.say("Read it first. Press again to open GitHub.", now);
            self.animate(now, 0.3);
            return self.sound(Sound::Select);
        }
        self.issue.sent = true;
        self.sound(Sound::Select);
        let (title, body) = text;
        self.effects.push(Effect::Issue { title, body });
    }

    // The text ----------------------------------------------------------------------------------

    fn issue_title(&self) -> String {
        let what = one_of(&WHAT, self.issue.what).unwrap_or("Something else");
        let mut title = format!("Report: {what}");
        if let Some(place) = one_of(&PLACES, self.issue.place) {
            title += &format!(", {}", place.to_lowercase().replace("settings", "Settings"));
        }
        title
    }

    /// The answers, and then what Cartigan adds. This is everything: both the upper screen and the
    /// text for GitHub are made from it.
    fn issue_parts(&self) -> [Vec<(&'static str, String)>; 2] {
        let issue = &self.issue;
        let answer = |options, own| one_of(options, own).unwrap_or(OPEN).to_owned();
        let mut own = vec![
            ("Wrong", answer(&WHAT, issue.what)),
            ("Where", answer(&PLACES, issue.place)),
            ("How often", answer(&OFTEN, issue.often)),
        ];
        // While they are typed, they show as they will be.
        let typed = self.panel == Panel::Name && self.naming == Naming::Issue;
        let words = if typed { self.draft.trim() } else { &issue.words };
        if !words.is_empty() {
            own.push(("Words", words.to_owned()));
        }
        let facts = &issue.facts;
        let device = &self.power.device;
        let version = crate::VERSION.unwrap_or("Preview");
        let screen = |screen: Screen| {
            let ((w, h), hertz) = (self.size(screen), self.hertz[screen as usize]);
            format!("{w:.0} by {h:.0} at {hertz:.0} Hz")
        };
        let screens = match self.is_alone() {
            true => format!("one, {}", screen(Screen::Upper)),
            false => format!("{} and {}", screen(Screen::Upper), screen(Screen::Lower)),
        };
        let keys = ["keyboard off", "keyboard on but not chosen", "keyboard in use"];
        let mut setup = vec![
            if device.home { "Home app" } else { "not the Home app" },
            if self.strip.allowed { "helper on" } else { "helper off" },
            keys[usize::from(device.keys.min(2))],
        ];
        setup.extend(self.prefs.swap_screens.then_some("screens swapped"));
        setup.extend(self.docked.then_some("on a TV"));
        setup.extend(self.prefs.reduced_motion.then_some("less motion"));
        let mut added = vec![
            ("Cartigan", format!("{}, build {}", plain(version), device.build)),
            ("Device", plain(&facts.device)),
            ("Android", plain(&facts.android)),
            ("Firmware", plain(&facts.firmware)),
            ("Screens", screens),
            ("Graphics", plain(&self.chip)),
            ("Setup", setup.join(", ")),
        ];
        if issue.what == Some(SECOND_SCREEN) {
            added.push(("Android says", plain(&facts.screens)));
        }
        let about_game =
            issue.what == Some(STARTING) || matches!(issue.place, Some(GAME_STARTS | GAME_RUNS));
        if about_game {
            added.push(("Last game", self.issue_game()));
        }
        added.extend([
            ("Code stopped", place_in_code(&facts.problem)),
            ("Crashed at", plain(&facts.crash)),
            ("Ended itself", plain(&facts.ended)),
            ("Form", FORM.to_string()),
        ]);
        added.retain(|(_, value)| !value.is_empty());
        [own, added]
    }

    /// The system of the last game and what opens it. Never which game it was.
    fn issue_game(&self) -> String {
        let last = self.prefs.recent.first().and_then(|id| self.index_of(id));
        let Some(index) = self.session_game().or(last) else { return String::new() };
        let game = &self.games[index];
        let player = self.player_of(game).map(|own| self.player_label(&game.system, &own));
        let player = player.unwrap_or_else(|| "nothing".into());
        // One that the player added has a name of their own.
        let known = systems::is_built_in_system(&game.system);
        let system = if known { &*game.system } else { "a system of their own" };
        plain(&format!("{system}, opens with {player}"))
    }

    fn issue_body(&self) -> String {
        let [own, added] = self.issue_parts();
        let lines = |parts: Vec<(&str, String)>| {
            let lines = parts.into_iter().map(|(label, value)| format!("- **{label}:** {value}"));
            lines.collect::<Vec<_>>().join("\n")
        };
        format!("{}\n\nAdded by Cartigan:\n\n{}\n", lines(own), lines(added))
    }

    /// Whether the text of the report takes all of the screen with the menu, but for the last row.
    /// Beside the menu on an only screen its letters would be too small to read. On two screens that
    /// is only so while another app hides the upper one.
    pub(crate) fn issue_covers(&self) -> bool {
        (self.is_alone() || self.is_away() || self.issue.below) && self.is_reading_issue()
    }

    /// Whether the upper screen shows the text of the report.
    pub(crate) fn shows_issue(&self) -> bool {
        match self.panel {
            Panel::Menu(Menu::Issue) => {
                let rows = self.menu_rows(Menu::Issue);
                matches!(rows.get(self.panel_row), Some(Row::IssueWords | Row::IssueSend))
            }
            Panel::Name => self.naming == Naming::Issue,
            _ => false,
        }
    }
}

/// One line of the text: how far down it is, the label if it begins with one, and the words.
type Line = (f32, Option<&'static str>, String);

/// Breaks the parts into lines for a column of this width. Also returns where each part ends.
fn lines(
    p: &Painter,
    parts: &[(&'static str, String)],
    px: f32,
    wide: f32,
) -> (Vec<Line>, Vec<f32>) {
    let (mut all, mut ends, mut y) = (Vec::new(), Vec::new(), 0.0);
    for (name, value) in parts {
        let own = p.fonts.wrap(px, value, wide - NAMES * px, usize::MAX);
        for (index, line) in own.into_iter().enumerate() {
            all.push((y, (index == 0).then_some(*name), line));
            y += 1.3 * px;
        }
        y += 0.3 * px;
        ends.push(y);
    }
    (all, ends)
}

/// Letters never get smaller than this, in pixels.
const LEAST: f32 = 6.0;
/// Room for the names in front of the lines, for the size of the letters.
const NAMES: f32 = 7.2;
/// What pressing the last row does, and doesn't do.
const AFTER: &str = "Nothing is sent yet. On GitHub you can change it, and you press Submit.";

/// The upper screen: everything that goes to GitHub, before it opens.
///
/// `place` is where it goes when it has the only screen for itself. Returns how large its letters
/// are, or `None` if some of it had no room even with the smallest ones.
pub(crate) fn draw(
    app: &App,
    p: &mut Painter,
    t: &Theme,
    u: f32,
    place: Option<Rect>,
) -> Option<f32> {
    // Each of them fits on one line, which leaves the room for the text.
    const BEFORE: &str = "This is all of it, for everyone to read. Leave out names and passwords.";
    let stage = p.stage;
    let (_, top) = stage::corner(p, u);
    let narrow = place.is_none() && stage.w < 560.0 * u;
    let wide = side_room(p, u, 72.0).min(660.0 * u);
    let sheet = if let Some(place) = place {
        place
    } else if narrow {
        // Beside the menu there is room to the bottom of the screen.
        let clock = 58.0 * stage.h / 460.0;
        let high = stage.h - clock - 12.0 * u;
        Rect::new(stage.x + (stage.w - wide) / 2.0, stage.y + clock, wide, high)
    } else {
        Rect::new((stage.w - wide) / 2.0, (top + 58.0) * u, wide, 318.0 * u)
    };
    let round = 18.0 * u;
    p.soft(sheet.offset(0.0, 5.0 * u), round, 16.0 * u, Color::BLACK.alpha(0.24));
    p.fill(sheet, round, t.panel);
    let inner = sheet.inset(if narrow { 14.0 } else { 18.0 } * u);
    let inner = if place.is_some() { sheet.inset(12.0 * u) } else { inner };
    // The frame of it: the title and a warning above, and what happens next below.
    let small = (if narrow { 13.0 } else { 11.6 } * u).round();
    let long = p.fonts.width(small, BEFORE).max(p.fonts.width(small, AFTER));
    let small = if narrow { small } else { (small * (inner.w / long).clamp(0.75, 1.0)).floor() };
    let wrap = |p: &Painter, px: f32, text: &str| p.fonts.wrap(px, text, inner.w, usize::MAX);
    let mut y = inner.y;
    for line in wrap(p, (18.0 * u).round(), &app.issue_title()) {
        p.text((18.0 * u).round(), inner.x, y + 17.0 * u, Align::Left, t.ink, &line);
        y += 23.0 * u;
    }
    for line in wrap(p, small, BEFORE) {
        p.quiet(small, inner.x, y + small, Align::Left, t.muted, &line);
        y += 1.3 * small;
    }
    p.fill(Rect::new(inner.x, y + 5.0 * u, inner.w, u), 0.0, t.edge);
    let after = wrap(p, small, AFTER);
    let mut end = inner.y + inner.h - 1.3 * small * after.len() as f32;
    p.fill(Rect::new(inner.x, end - 6.0 * u, inner.w, u), 0.0, t.edge);
    let room = Rect::new(inner.x, y + 13.0 * u, inner.w, end - y - 24.0 * u);
    for line in after {
        p.quiet(small, inner.x, end + small, Align::Left, t.muted, &line);
        end += 1.3 * small;
    }
    let parts = app.issue_parts().concat();
    // Two columns, or one where the window stands or there is no room for two. The letters get
    // smaller until everything fits, because all of it has to be there to read.
    let narrow = narrow || place.is_some() && room.w < 1.2 * room.h;
    let gap = 22.0 * u;
    let wide = if narrow { room.w } else { (room.w - gap) / 2.0 };
    // Letters are drawn in whole pixels, so they are measured like that too.
    let mut px = (15.0 * u).round().max(LEAST);
    let (all, next, fits) = loop {
        let (all, ends) = lines(p, &parts, px, wide);
        let high = ends.last().copied().unwrap_or(0.0);
        // Columns of about the same height leave the most room for letters.
        let most = |end: f32| end.max(high - end);
        let next = if narrow {
            high
        } else {
            ends.into_iter().min_by(|a, b| most(*a).total_cmp(&most(*b))).unwrap_or(high)
        };
        let fits = most(next) <= room.h;
        if fits || px <= LEAST {
            break (all, next, fits);
        }
        px -= 1.0;
    };
    for (y, name, text) in all {
        // Whatever begins below the end of the first column is in the second one.
        let (x, y) = if y < next { (room.x, y) } else { (room.x + wide + gap, y - next) };
        let y = room.y + y + px;
        if let Some(name) = name {
            p.quiet(px, x, y, Align::Left, t.muted, name);
        }
        p.text(px, x + NAMES * px, y, Align::Left, t.ink, &text);
    }
    fits.then_some(px)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Tab, View};
    use crate::layout;

    #[test]
    fn what_android_says_stays_plain() {
        assert_eq!(plain("AYN Thor"), "AYN Thor");
        assert_eq!(plain("<img src=x> @someone #12 `a`\n[b]"), "img srcx someone 12 ab");
        assert_eq!(
            plain("dev.thor.Surf$Page.load(Surf.java:3)"),
            "dev.thor.Surf.Page.load(Surf.java:3)"
        );
        assert_eq!(
            plain("https://example.com www.example.com"),
            "https example.com www example.com"
        );
        assert_eq!(plain(&"é".repeat(900)).len(), FACT);
    }

    #[test]
    fn a_place_in_the_code_never_names_the_computer_that_built_it() {
        assert_eq!(place_in_code("cartigan-ui/src/stage.rs:120"), "cartigan-ui/src/stage.rs:120");
        let far = "/home/someone/cartigan/rust/cartigan-gl/src/lib.rs:7";
        assert_eq!(place_in_code(far), "cartigan-gl/src/lib.rs:7");
        let library = "/home/someone/.cargo/registry/src/x/glow-0.16/src/native.rs:9";
        assert_eq!(place_in_code(library), "glow-0.16/src/native.rs:9");
        assert_eq!(place_in_code(""), "");
    }

    /// Cartigan on two screens or on one, on the last row of the page.
    fn at_the_end((w, h): (f32, f32), lower: Option<(f32, f32)>) -> App {
        let mut app = App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
        app.library = crate::app::LibraryState::Ready;
        match lower {
            Some((wide, high)) => {
                app.resize(Screen::Upper, w, h);
                app.resize(Screen::Lower, wide, high);
            }
            None => app.stand_alone(Some((w, h))),
        }
        app.view = View::Tab(Tab::Settings);
        app.open_issue(1.0);
        [1.0, 3.0].into_iter().for_each(|now| app.arrange_halves(now));
        app.choose_issue_row(&Row::IssueSend, 3.0);
        app.arrange_halves(4.0);
        app.issue.what = Some(SECOND_SCREEN);
        app.issue.place = Some(GAME_RUNS);
        app.issue.often = Some(0);
        app.issue.words = "Long word ".repeat(LONGEST / 10);
        app.chip = "Adreno (TM) 740".into();
        app
    }

    #[test]
    fn all_of_a_report_can_be_read_on_every_screen() {
        let usual = Facts {
            device: "AYN AYN Thor".into(),
            android: "13".into(),
            firmware: "TKQ1.230110.001 release-keys".into(),
            screens: "0 type 1 1920 by 1080 upper, 4 type 1 1240 by 1080 lower".into(),
            problem: "cartigan-ui/src/stage.rs:120".into(),
            crash: "IllegalStateException, Surf.Page.load(Surf.java:300)".into(),
            ended: "crash 2 times, stopped answering 1 time".into(),
        };
        let most = "Long word ".repeat(FACT / 10);
        let longest = Facts {
            device: most.clone(),
            android: most.clone(),
            firmware: most.clone(),
            screens: most.clone(),
            problem: most.clone(),
            crash: most.clone(),
            ended: most,
        };
        let hd = (1920.0, 1080.0);
        // On two screens, the lower one has it while another app covers the upper one.
        let (thor, small) = (Some((1240.0, 1080.0)), Some((640.0, 480.0)));
        for (size, lower, hidden) in [
            (hd, thor, false),
            (hd, thor, true),
            ((640.0, 480.0), small, false),
            ((640.0, 480.0), small, true),
            (hd, None, false),
            ((1280.0, 720.0), None, false),
            ((1280.0, 960.0), None, false),
            ((640.0, 480.0), None, false),
            ((1240.0, 1080.0), None, false),
            ((720.0, 720.0), None, false),
            ((1080.0, 2400.0), None, false),
            ((1812.0, 2176.0), None, false),
        ] {
            let mut app = at_the_end(size, lower);
            if hidden {
                app.behind();
            }
            let covers = hidden || lower.is_none();
            let size = if hidden { app.size(Screen::Lower) } else { size };
            let mut p = Painter::new(crate::text::Fonts::new(None));
            // With two screens there is one more line to read, so the letters are a pixel smaller.
            let least = if hidden { 0.018 } else { 0.019 };
            for (facts, share) in [(&usual, least), (&longest, 0.0)] {
                app.issue.facts = facts.clone();
                let (screen, u) = match covers {
                    false => (Screen::Upper, layout::upper(&app)),
                    true => (Screen::Lower, layout::lower(&app)),
                };
                // Sets the painter up for that screen.
                app.draw(screen, &mut p, 5.0);
                assert_eq!(app.issue_covers(), covers, "{size:?}");
                let place = covers.then(|| layout::report(&app));
                let theme = app.theme();
                let px = draw(&app, &mut p, &theme, u, place);
                let px = px.unwrap_or_else(|| panic!("{size:?} has no room for all of it"));
                assert!(px >= share * size.0.min(size.1), "{size:?}: {px}");
            }
        }
    }

    #[test]
    fn answers_go_around() {
        assert_eq!(turn(3, None, false, true), Some(0));
        assert_eq!(turn(3, None, false, false), Some(2));
        assert_eq!(turn(3, Some(2), false, true), Some(0));
        assert_eq!(turn(3, Some(2), true, true), None);
        assert_eq!(turn(3, None, true, true), Some(0));
    }
}

//! The web on both screens: the page is on the upper one, and this is the deck for it on the lower
//! one. Android draws the page, see `Surf.java`. What is visited is not written down anywhere here.

use serde::{Deserialize, Serialize};

use crate::app::{App, Effect, Naming, Panel, Screen};
use crate::audio::Sound;
use crate::geometry::Rect;
use crate::paint::{Align, Painter};
use crate::prefs::lenient;
use crate::rooms::{self, Spot};
use crate::sheets::Desk;
use crate::skin_data as data;
use crate::theme::{Color, SHADOW};
use crate::trophies::Secret;

/// Where a finger moves the pointer, in units of the page, and where it scrolls.
const PAD: (f32, f32, f32, f32) = (10.0, 56.0, 362.0, 246.0);
const RAIL: (f32, f32, f32, f32) = (378.0, 56.0, 30.0, 246.0);
/// Where the close-up of the page is instead of both, and how round it is.
const LENS: (f32, f32, f32, f32) = (13.0, 57.0, 392.0, 247.0);
const LENS_ROUND: f32 = 14.0;
/// Websites that fit on the first page.
const MOST: usize = 8;
/// The colors of their buttons.
const BALLS: [u32; MOST] =
    [0xe5484d, 0x2f8fe0, 0x3aa76d, 0xf0a030, 0x8a63d2, 0x12a5a5, 0xe0649a, 0x6b7a90];
/// Longest address that is worth keeping.
const LONGEST: usize = 2048;
const HTTPS: &str = "https://";

/// A website that the player kept.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Site {
    pub name: String,
    pub url: String,
}

/// Who answers when the text is no address.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Seeker {
    #[default]
    DuckDuckGo,
    Google,
    Bing,
}

impl Seeker {
    fn name(self) -> &'static str {
        match self {
            Self::DuckDuckGo => "DuckDuckGo",
            Self::Google => "Google",
            Self::Bing => "Bing",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::DuckDuckGo => Self::Google,
            Self::Google => Self::Bing,
            Self::Bing => Self::DuckDuckGo,
        }
    }

    fn url(self, words: &str) -> String {
        let start = match self {
            Self::DuckDuckGo => "https://duckduckgo.com/?q=",
            Self::Google => "https://www.google.com/search?q=",
            Self::Bing => "https://www.bing.com/search?q=",
        };
        let mut url = start.to_owned();
        for byte in words.bytes() {
            match byte {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    url.push(char::from(byte));
                }
                b' ' => url.push('+'),
                _ => url.push_str(&format!("%{byte:02X}")),
            }
        }
        url
    }
}

/// The choices about the web.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sites {
    #[serde(deserialize_with = "lenient")]
    pub seeker: Seeker,
    /// The lower screen shows a part of the page close up, like on a DS.
    pub lens: bool,
    pub kept: Vec<Site>,
}

impl Default for Sites {
    fn default() -> Self {
        let site = |name: &str, url: &str| Site { name: name.into(), url: url.into() };
        Self {
            seeker: Seeker::default(),
            lens: true,
            kept: vec![
                site("YouTube", "https://m.youtube.com/"),
                site("HowLongToBeat", "https://howlongtobeat.com/"),
                site("StrategyWiki", "https://strategywiki.org/"),
                site("GameFAQs", "https://gamefaqs.gamespot.com/"),
            ],
        }
    }
}

/// A key of the deck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebKey {
    Address,
    Past,
    Ahead,
    Reload,
    /// Keeps the website, or lets it go.
    Keep,
    /// Back to the kept ones.
    Sites,
    /// The page for computers instead of the one for phones.
    Wide,
    /// The close-up instead of the pad.
    Lens,
    /// Opens the page in the player's own browser.
    Outside,
    Seeker,
    /// Signs out everywhere.
    Forget,
    Site(usize),
}

/// What Android does with the page.
#[derive(Debug, Clone, PartialEq)]
pub enum Web {
    /// A page will probably come soon, so Android can load what it takes.
    Ready,
    /// The address, and whether it is the page for computers.
    Open {
        url: Secret,
        wide: bool,
    },
    Past,
    Ahead,
    Reload,
    Wide(bool),
    /// Where the lower screen shows the page close up, in pixels, and how round it is there.
    Lens(Option<(Rect, f32)>),
    /// Whether the page is in sight, and whether the sticks belong to it.
    Show {
        shown: bool,
        pointer: bool,
    },
    /// The pointer, in heights of the lower screen.
    Move(f32, f32),
    /// The page goes down by this many heights of its screen.
    Scroll(f32),
    Click,
    /// Text for the field that is chosen, and whether that was all.
    Write {
        text: Secret,
        enter: bool,
    },
    Outside(Secret),
    /// Cookies and everything else that websites left behind.
    Forget,
    Close,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Surf {
    /// The address of the page, or nothing while the kept ones show.
    url: String,
    title: String,
    /// From 0 to 100.
    progress: u8,
    past: bool,
    ahead: bool,
    wide: bool,
    /// The kept ones show although a page is open.
    choosing: bool,
    /// The keyboard writes a password.
    secret: bool,
    /// The field has several lines, so Done doesn't send anything.
    long: bool,
    /// Forget was pressed once, until this time.
    sure: f64,
    /// Android can't show the page on both screens.
    flat: bool,
    told: Option<(bool, bool)>,
}

/// The address behind a text, or a search for it.
fn address(text: &str, seeker: Seeker) -> String {
    let text = text.trim();
    let lower = text.to_ascii_lowercase();
    let rest = match lower.find("://") {
        Some(3 | 4) if lower.starts_with("https") || lower.starts_with("http") => {
            text.split_once("://").map_or(text, |(_, rest)| rest)
        }
        Some(5) if lower.starts_with("https") => {
            text.split_once("://").map_or(text, |(_, rest)| rest)
        }
        Some(_) => return seeker.url(text),
        None => text,
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let name = host.split(':').next().unwrap_or_default();
    let end = name.rsplit('.').next().unwrap_or_default();
    let plain = !name.is_empty()
        && !rest.contains(char::is_whitespace)
        && !host.contains('@')
        && name.contains('.')
        && !name.starts_with('.')
        && !name.contains("..")
        // A version like 1.2 is a search. A whole number address in the network is none.
        && (end.len() >= 2 && end.chars().all(char::is_alphabetic)
            || name.parse::<std::net::Ipv4Addr>().is_ok());
    if plain { format!("https://{rest}") } else { seeker.url(text) }
}

/// The computer in an address, with everything that belongs to its name.
fn place(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    host.rsplit('@').next().unwrap_or_default()
}

/// The name of the computer in an address.
fn host(url: &str) -> &str {
    let host = place(url);
    host.strip_prefix("www.").unwrap_or(host)
}

/// Every place on the page that can be pressed. The pad and the rail are not among them.
pub fn spots(app: &App, at: impl Fn(f32, f32, f32, f32) -> Rect) -> Vec<(Rect, Spot)> {
    let key = |key: WebKey| Spot::Web(key);
    let mut all = vec![
        (at(326.0, 10.0, 82.0, 36.0), Spot::Back),
        (at(10.0, 10.0, 308.0, 36.0), key(WebKey::Address)),
    ];
    if app.is_on_page() {
        let row = [
            WebKey::Past,
            WebKey::Ahead,
            WebKey::Reload,
            WebKey::Keep,
            WebKey::Sites,
            WebKey::Wide,
            WebKey::Lens,
            WebKey::Outside,
        ];
        let step = 398.0 / row.len() as f32;
        for (index, own) in row.into_iter().enumerate() {
            all.push((at(12.5 + index as f32 * step, 312.0, step - 5.0, 40.0), key(own)));
        }
        return all;
    }
    for index in 0..app.prefs.sites.kept.len().min(MOST) {
        let (column, row) = ((index % 2) as f32, (index / 2) as f32);
        let place = at(10.0 + 202.0 * column, 58.0 + 62.0 * row, 196.0, 54.0);
        all.push((place, key(WebKey::Site(index))));
    }
    all.push((at(10.0, 312.0, 196.0, 40.0), key(WebKey::Seeker)));
    all.push((at(212.0, 312.0, 196.0, 40.0), key(WebKey::Forget)));
    all
}

/// What a finger is on, beside the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glass {
    Pointer,
    Rail,
}

pub(crate) fn glass(app: &App, x: f32, y: f32) -> Option<Glass> {
    // The close-up takes its touches itself.
    if !app.is_on_page() || app.has_lens() {
        return None;
    }
    let (c, left, top) = rooms::origin(app);
    let within = |(l, t, w, h): (f32, f32, f32, f32)| {
        Rect::new(left + l * c, top + t * c, w * c, h * c).contains(x, y)
    };
    if within(PAD) { Some(Glass::Pointer) } else { within(RAIL).then_some(Glass::Rail) }
}

impl App {
    fn is_surfing(&self) -> bool {
        self.panel == Panel::Surf
            || self.panel == Panel::Name && matches!(self.naming, Naming::Address | Naming::Field)
    }

    /// A page is open, and the deck has its keys.
    pub(crate) fn is_on_page(&self) -> bool {
        !self.surf.url.is_empty() && !self.surf.choosing
    }

    pub(crate) fn has_lens(&self) -> bool {
        self.prefs.sites.lens && !self.surf.flat
    }

    /// Tells Android which way the next page shows.
    fn send_lens(&mut self) {
        let (c, left, top) = rooms::origin(self);
        let (x, y, w, h) = LENS;
        let place = Rect::new(left + x * c, top + y * c, w * c, h * c);
        let lens = self.has_lens().then_some((place, LENS_ROUND * c));
        self.web(Web::Lens(lens));
    }

    /// Android found out that it can't show the page on both screens.
    pub fn web_flat(&mut self, now: f64) {
        if self.surf.url.is_empty() || self.surf.flat {
            return;
        }
        self.surf.flat = true;
        self.send_lens();
        self.say("There is no close-up on this device, so here is the pad.", now);
        self.animate(now, 0.3);
    }

    /// A finger on the close-up, and whether it pressed on the page.
    pub fn web_touch(&mut self, pressed: bool, now: f64) {
        self.wake(now);
        if pressed && self.is_on_page() {
            self.sound(Sound::Key);
        }
    }

    /// The page may have a sound of its own.
    pub(crate) fn hears_page(&self) -> bool {
        !self.surf.url.is_empty() && self.is_surfing()
    }

    /// Whether the text on the keyboard is a password.
    pub(crate) fn is_secret(&self) -> bool {
        self.panel == Panel::Name && self.naming == Naming::Field && self.surf.secret
    }

    pub(crate) fn open_surf(&mut self, now: f64) {
        // Nothing that was typed stays.
        self.draft.clear();
        if self.surf.url.is_empty() {
            self.web(Web::Ready);
        }
        let spot = if self.is_on_page() {
            // A belongs to the page, so no key looks as if it were the chosen one.
            Spot::Web(WebKey::Seeker)
        } else if self.prefs.sites.kept.is_empty() {
            Spot::Web(WebKey::Address)
        } else {
            Spot::Web(WebKey::Site(0))
        };
        self.open_room(Panel::Surf, spot, now);
    }

    fn web(&mut self, web: Web) {
        self.effects.push(Effect::Web(web));
    }

    fn visit(&mut self, url: String, now: f64) {
        if self.is_alone() {
            return self.web(Web::Outside(Secret(url)));
        }
        self.surf.url.clone_from(&url);
        self.surf.title.clear();
        self.surf.progress = 0;
        self.surf.choosing = false;
        self.send_lens();
        self.web(Web::Open { url: Secret(url), wide: self.surf.wide });
        self.open_surf(now);
    }

    /// Where the page is now. Android calls this with every step of loading it.
    pub fn web_state(
        &mut self,
        url: &str,
        title: &str,
        progress: u8,
        (past, ahead): (bool, bool),
        now: f64,
    ) {
        if self.surf.url.is_empty() || !self.is_surfing() {
            return;
        }
        // Whatever is in sight, its real place shows.
        let there = match url.starts_with(HTTPS) {
            _ if url.is_empty() => self.surf.url.clone(),
            true if url.len() <= LONGEST => url.to_owned(),
            true => format!("{HTTPS}{}/", place(url)),
            false => url.chars().take(40).collect(),
        };
        let moved = place(&there) != place(&self.surf.url);
        self.surf.url = there;
        if moved && self.panel == Panel::Name && self.naming == Naming::Field {
            // The text was meant for the page before.
            self.open_surf(now);
            self.say("The page changed, so nothing was typed.", now);
        }
        self.surf.title = title.chars().filter(|c| !c.is_control()).take(120).collect();
        self.surf.progress = progress.min(100);
        (self.surf.past, self.surf.ahead) = (past, ahead);
        self.touch_state();
        self.animate(now, 0.05);
    }

    /// The player chose a field of the page. The keyboard comes up with what is in it.
    pub fn web_field(&mut self, kind: &str, value: &str, now: f64) {
        if self.panel != Panel::Surf || !self.is_on_page() {
            return;
        }
        self.surf.secret = kind == "password";
        self.surf.long = kind == "area";
        // Text with several lines stays as it is, and the new one goes where the cursor is.
        let old = if self.surf.long { "" } else { value };
        let draft = old.chars().filter(|c| !c.is_control()).collect();
        self.ask_name(Naming::Field, draft, now);
    }

    /// The page can't go on, for example because it needed too much memory.
    pub fn web_ended(&mut self, reason: &str, now: f64) {
        if self.surf.url.is_empty() {
            return;
        }
        self.surf = Surf { told: self.surf.told, wide: self.surf.wide, ..Surf::default() };
        if self.is_surfing() {
            self.open_surf(now);
        }
        self.say(reason.to_owned(), now);
    }

    /// The window with the page went away. It comes back with the next one.
    pub fn forget_surf(&mut self) {
        self.surf.told = None;
        // The other screen may be back, with everything it can do.
        self.surf.flat = false;
        if !self.surf.url.is_empty() && !self.is_alone() {
            self.send_lens();
            self.web(Web::Open { url: Secret(self.surf.url.clone()), wide: self.surf.wide });
        }
    }

    /// Tells Android whether the page is in sight, or that nobody needs it any more.
    pub(crate) fn sync_surf(&mut self) {
        if self.surf.url.is_empty() {
            if self.surf.told.take().is_some() {
                self.web(Web::Close);
            }
            return;
        }
        if !self.is_surfing() || self.is_alone() {
            self.surf = Surf { wide: self.surf.wide, flat: self.surf.flat, ..Surf::default() };
            return self.web(Web::Close);
        }
        let shown = !self.absent() && !self.strip_open() && !self.surf.choosing;
        let told = (shown, shown && self.panel == Panel::Surf);
        if self.surf.told != Some(told) {
            self.surf.told = Some(told);
            self.web(Web::Show { shown: told.0, pointer: told.1 });
        }
    }

    /// The name in the upper corner of the deck, and what is below it.
    pub(crate) fn web_lines(&self) -> (String, String) {
        if self.surf.url.is_empty() {
            return ("Web".into(), String::new());
        }
        let host = host(&self.surf.url).to_owned();
        if self.surf.title.is_empty() {
            (host, String::new())
        } else {
            (self.surf.title.clone(), host)
        }
    }

    pub(crate) fn finish_address(&mut self, text: &str, now: f64) {
        if text.is_empty() {
            return self.sound(Sound::Edge);
        }
        let url = address(text, self.prefs.sites.seeker);
        self.draft.clear();
        self.sound(Sound::Select);
        self.visit(url, now);
    }

    pub(crate) fn finish_field(&mut self, now: f64) {
        let text = std::mem::take(&mut self.draft);
        let enter = !self.surf.long;
        self.web(Web::Write { text: Secret(text), enter });
        self.surf.secret = false;
        self.open_surf(now);
        self.sound(Sound::Select);
    }

    fn kept(&self) -> Option<usize> {
        self.prefs.sites.kept.iter().position(|site| site.url == self.surf.url)
    }

    pub(crate) fn use_web_key(&mut self, key: WebKey, now: f64) {
        self.sound(Sound::Select);
        match key {
            WebKey::Address => {
                let draft = if self.is_on_page() { self.surf.url.clone() } else { String::new() };
                self.ask_name(Naming::Address, draft, now);
            }
            WebKey::Past if self.surf.past => self.web(Web::Past),
            WebKey::Ahead if self.surf.ahead => self.web(Web::Ahead),
            WebKey::Past | WebKey::Ahead => self.sound(Sound::Edge),
            WebKey::Reload => self.web(Web::Reload),
            WebKey::Keep if !self.surf.url.starts_with(HTTPS) => self.sound(Sound::Edge),
            WebKey::Keep => {
                if let Some(index) = self.kept() {
                    self.prefs.sites.kept.remove(index);
                    self.say("Taken off your websites.", now);
                } else if self.prefs.sites.kept.len() >= MOST {
                    self.say("That's as many websites as fit. Take one off first.", now);
                } else {
                    let url = self.surf.url.clone();
                    let title: String = self.surf.title.chars().take(40).collect();
                    let name = if title.is_empty() { host(&url).to_owned() } else { title };
                    self.prefs.sites.kept.push(Site { name, url });
                    self.say("Kept with your websites.", now);
                }
                self.save();
            }
            WebKey::Sites => {
                self.surf.choosing = true;
                self.open_surf(now);
            }
            WebKey::Wide => {
                self.surf.wide = !self.surf.wide;
                self.web(Web::Wide(self.surf.wide));
                let kind = if self.surf.wide { "computers" } else { "phones" };
                self.say(format!("Pages for {kind}"), now);
            }
            WebKey::Lens if self.surf.flat => self.sound(Sound::Edge),
            WebKey::Lens => {
                self.prefs.sites.lens = !self.prefs.sites.lens;
                self.send_lens();
                self.save();
                let on = self.prefs.sites.lens;
                self.say(if on { "Close-up of the page" } else { "Pad for the pointer" }, now);
            }
            WebKey::Outside if self.surf.url.starts_with(HTTPS) => {
                self.web(Web::Outside(Secret(self.surf.url.clone())));
            }
            WebKey::Outside => self.sound(Sound::Edge),
            WebKey::Seeker => {
                self.prefs.sites.seeker = self.prefs.sites.seeker.next();
                self.save();
            }
            WebKey::Forget if now < self.surf.sure => {
                self.surf.sure = 0.0;
                self.web(Web::Forget);
                self.say("Signed out everywhere, and nothing is left of the visits.", now);
            }
            WebKey::Forget => {
                self.surf.sure = now + 4.0;
                self.say("Press again to sign out of every website.", now);
            }
            WebKey::Site(index) => {
                if let Some(site) = self.prefs.sites.kept.get(index) {
                    self.visit(address(&site.url, self.prefs.sites.seeker), now);
                }
            }
        }
        self.animate(now, 0.05);
    }

    /// The buttons while a page is open. The left stick has the pointer, and the right one scrolls.
    pub(crate) fn web_button(&mut self, button: crate::app::Button, now: f64) -> bool {
        use crate::app::Button::{A, B, Down, L1, L2, L3, R1, R2, R3, Select, Start, Up, X, Y};
        if !self.is_on_page() {
            return match button {
                X => {
                    self.use_web_key(WebKey::Address, now);
                    true
                }
                // From the kept ones back to the page that is still open.
                B if self.surf.choosing => {
                    self.surf.choosing = false;
                    self.sound(Sound::Back);
                    self.animate(now, 0.05);
                    true
                }
                _ => false,
            };
        }
        match button {
            A => {
                self.sound(Sound::Key);
                self.web(Web::Click);
            }
            B if self.surf.past => self.use_web_key(WebKey::Past, now),
            X => self.use_web_key(WebKey::Address, now),
            Y => self.use_web_key(WebKey::Keep, now),
            L1 => self.use_web_key(WebKey::Past, now),
            R1 => self.use_web_key(WebKey::Ahead, now),
            L3 => self.use_web_key(WebKey::Reload, now),
            R3 => self.use_web_key(WebKey::Wide, now),
            Start => self.use_web_key(WebKey::Sites, now),
            Select => self.use_web_key(WebKey::Lens, now),
            Up => self.web(Web::Scroll(-0.2)),
            Down => self.web(Web::Scroll(0.2)),
            L2 => self.web(Web::Scroll(-0.8)),
            R2 => self.web(Web::Scroll(0.8)),
            _ => return false,
        }
        true
    }

    /// A finger on the pad or the rail moved by this many pixels in `elapsed` seconds.
    pub(crate) fn slide_glass(&mut self, glass: Glass, dx: f32, dy: f32, elapsed: f64) {
        let (_, high) = self.size(Screen::Lower);
        match glass {
            Glass::Pointer => {
                // A quick finger goes far, and a slow one is exact.
                let speed = dx.hypot(dy) / high / (elapsed as f32).max(0.004);
                let far = 1.1 + (speed * 0.7).min(1.9);
                self.web(Web::Move(dx / high * far, dy / high * far));
            }
            Glass::Rail => self.web(Web::Scroll(dy / high * 2.2)),
        }
    }

    pub(crate) fn tap_glass(&mut self, glass: Glass) {
        if glass == Glass::Pointer {
            self.sound(Sound::Key);
            self.web(Web::Click);
        }
    }
}

/// A name that is too long loses its start, because its end says whose it is.
fn ending(p: &Painter, size: f32, host: &str, wide: f32) -> String {
    let size = size.round();
    if p.fonts.width(size, host) <= wide {
        return host.to_owned();
    }
    let mut rest = host.chars();
    loop {
        rest.next();
        let text = format!("\u{2026}{}", rest.as_str());
        if rest.as_str().is_empty() || p.fonts.width(size, &text) <= wide {
            return text;
        }
    }
}

pub(crate) fn draw(
    app: &App,
    p: &mut Painter,
    desk: &Desk,
    (x, y): (f32, f32),
    spots: &[(Rect, Spot)],
) {
    use Align::{Center, Left};
    let (t, c) = (desk.t, desk.c);
    let surf = &app.surf;
    let place =
        |(l, top, w, h): (f32, f32, f32, f32)| Rect::new(x + l * c, y + top * c, w * c, h * c);
    if app.is_on_page() && app.has_lens() {
        // Android puts the close-up in here. Until it comes, this says what will.
        let (glass, round) = (place(LENS), LENS_ROUND * c);
        p.soft(glass.offset(0.0, 1.5 * c), round, 5.0 * c, SHADOW.alpha(0.3));
        p.fill(glass.inset(-3.0 * c), round + 3.0 * c, t.accent);
        p.fill(glass, round, t.panel);
        let (title, below) = app.web_lines();
        let line = Rect::new(
            glass.x + 20.0 * c,
            glass.center().1 - 22.0 * c,
            glass.w - 40.0 * c,
            22.0 * c,
        );
        p.text_fit(15.0 * c, line, Center, t.ink, &title);
        let line = line.offset(0.0, 21.0 * c);
        let below = ending(p, 11.5 * c, &below, line.w);
        let help = "Drag, pinch and tap the page here";
        p.quiet_fit(11.5 * c, line, Center, t.muted, if below.is_empty() { help } else { &below });
    } else if app.is_on_page() {
        let pad = place(PAD);
        p.fill(pad, 16.0 * c, t.panel.mix(t.back, 0.5));
        p.stroke(pad, 16.0 * c, c, t.edge);
        // The dots of a 3DS, so a finger sees that it moves.
        let step = 18.1 * c;
        for row in 1..(pad.h / step) as usize {
            for column in 1..(pad.w / step) as usize {
                let (dx, dy) = (column as f32 * step, row as f32 * step);
                let dot = Rect::new(pad.x + dx - 1.1 * c, pad.y + dy - 1.1 * c, 2.2 * c, 2.2 * c);
                p.fill(dot, 1.1 * c, t.edge);
            }
        }
        let card =
            Rect::new(pad.x + 40.0 * c, pad.center().1 - 25.0 * c, pad.w - 80.0 * c, 50.0 * c);
        p.fill(card, 14.0 * c, t.panel.mix(t.back, 0.5));
        let (title, below) = app.web_lines();
        let line = Rect::new(card.x + 8.0 * c, card.y + 4.0 * c, card.w - 16.0 * c, 22.0 * c);
        p.text_fit(15.0 * c, line, Center, t.ink, &title);
        let line = line.offset(0.0, 21.0 * c);
        let below = ending(p, 11.5 * c, &below, line.w);
        let help = "Slide and tap, or use the sticks and A";
        p.quiet_fit(11.5 * c, line, Center, t.muted, if below.is_empty() { help } else { &below });
        let rail = place(RAIL);
        p.fill(rail, 15.0 * c, t.row);
        p.stroke(rail, 15.0 * c, c, t.edge);
        let side = 15.0 * c;
        let middle = rail.center().0 - side / 2.0;
        p.icon(&data::LINE_UP, Rect::new(middle, rail.y + 9.0 * c, side, side), t.muted);
        let low = rail.y + rail.h - 9.0 * c - side;
        p.icon(&data::LINE_DOWN, Rect::new(middle, low, side, side), t.muted);
    }
    for (rect, spot) in spots {
        let key = match spot {
            Spot::Web(key) => *key,
            _ => {
                desk.back(p, *rect);
                continue;
            }
        };
        match key {
            WebKey::Address => {
                let ink = desk.key(p, *rect, *spot, false);
                let mark =
                    Rect::new(rect.x + 12.0 * c, rect.center().1 - 8.0 * c, 16.0 * c, 16.0 * c);
                p.icon(&data::LINE_SEARCH, mark, ink);
                let line = Rect::new(rect.x + 34.0 * c, rect.y, rect.w - 46.0 * c, rect.h);
                if app.is_on_page() {
                    let host = ending(p, 13.0 * c, host(&surf.url), line.w);
                    p.text_fit(13.0 * c, line, Left, ink, &host);
                    if surf.progress < 100 {
                        let long = (rect.w - 32.0 * c) * f32::from(surf.progress.max(6)) / 100.0;
                        let bar =
                            Rect::new(rect.x + 16.0 * c, rect.y + rect.h - 4.0 * c, long, 2.4 * c);
                        p.fill(bar, 1.2 * c, t.accent);
                    }
                } else {
                    p.quiet_fit(13.0 * c, line, Left, t.muted, "Search or type an address");
                }
            }
            WebKey::Seeker => {
                let ink = desk.key(p, *rect, *spot, false);
                let text = format!("Searches with {}", app.prefs.sites.seeker.name());
                p.text_fit(13.0 * c, rect.inset(6.0 * c), Center, ink, &text);
            }
            WebKey::Forget => {
                let ink = desk.key(p, *rect, *spot, false);
                p.text_fit(13.0 * c, rect.inset(6.0 * c), Center, ink, "Clear website data");
            }
            WebKey::Site(index) => {
                let Some(site) = app.prefs.sites.kept.get(index) else { continue };
                let ink = desk.key(p, *rect, *spot, false);
                let ball = Rect::new(rect.x + 9.0 * c, rect.y + 9.0 * c, 36.0 * c, 36.0 * c);
                let tint = Color::hex(BALLS[index % BALLS.len()]);
                p.fill(ball, 18.0 * c, tint);
                let first: String =
                    site.name.chars().find(|c| c.is_alphanumeric()).into_iter().collect();
                let letter = if tint.contrast(Color::WHITE) >= 3.0 {
                    Color::WHITE
                } else {
                    Color::hex(0x10151c)
                };
                p.text_fit(17.0 * c, ball, Center, letter, &first.to_uppercase());
                let line =
                    Rect::new(rect.x + 53.0 * c, rect.y + 8.0 * c, rect.w - 64.0 * c, 21.0 * c);
                p.text_fit(13.4 * c, line, Left, ink, &site.name);
                p.quiet_fit(10.4 * c, line.offset(0.0, 18.0 * c), Left, t.muted, host(&site.url));
            }
            key => {
                let on = match key {
                    WebKey::Keep => app.kept().is_some(),
                    WebKey::Wide => surf.wide,
                    WebKey::Lens => app.has_lens(),
                    _ => false,
                };
                let dead = match key {
                    WebKey::Past => !surf.past,
                    WebKey::Ahead => !surf.ahead,
                    WebKey::Lens => surf.flat,
                    _ => false,
                };
                let ink = desk.key(p, *rect, *spot, on);
                let icon = match key {
                    WebKey::Past => &data::LINE_PREV,
                    WebKey::Ahead => &data::LINE_NEXT,
                    WebKey::Reload => &data::LINE_FLIP,
                    WebKey::Keep => &data::LINE_HEART,
                    WebKey::Sites => &data::LINE_HOUSE,
                    WebKey::Wide => &data::LINE_WINDOWS,
                    WebKey::Lens => &data::LINE_SEARCH,
                    _ => &data::LINE_GLOBE,
                };
                desk.icon(p, *rect, icon, 19.0, if dead { ink.alpha(0.35) } else { ink });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Seeker, address, host};

    #[test]
    fn a_text_is_an_address_or_a_search() {
        let to = |text| address(text, Seeker::DuckDuckGo);
        assert_eq!(to("gamefaqs.com"), "https://gamefaqs.com");
        assert_eq!(to(" http://Example.org/a?b=1 "), "https://Example.org/a?b=1");
        assert_eq!(to("https://example.org"), "https://example.org");
        assert_eq!(to("192.168.1.4:8080/x"), "https://192.168.1.4:8080/x");
        assert_eq!(to("zelda heart pieces"), "https://duckduckgo.com/?q=zelda+heart+pieces");
        assert_eq!(to("version 1.2"), "https://duckduckgo.com/?q=version+1.2");
        assert_eq!(to("1.2"), "https://duckduckgo.com/?q=1.2");
        assert_eq!(
            address("ポケ", Seeker::Google),
            "https://www.google.com/search?q=%E3%83%9D%E3%82%B1"
        );
        // Only the web opens here, and no address hides where it goes.
        for text in [
            "file:///sdcard/a.b",
            "javascript:alert(1)",
            "intent://a.b/#x",
            "bank.com@evil.example",
        ] {
            assert!(to(text).starts_with("https://duckduckgo.com/?q="), "{text}");
        }
    }

    #[test]
    fn the_deck_shows_where_a_page_really_is() {
        assert_eq!(host("https://www.example.org/bank.com"), "example.org");
        assert_eq!(host("https://bank.com@evil.example/x"), "evil.example");
        assert_eq!(host("https://example.org:8443?q"), "example.org:8443");
    }
}

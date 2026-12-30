//! The main page: what moves on it, and when.

use crate::clips::Clips;
use crate::dom::{self, on};
use crate::folders::{Folders, WALL, Wall};
use crate::games;
use crate::land::Land;
use crate::live::{self, App, Live, Module};
use crate::pace::{APP, FOLDERS, LAND, Pace};
use js_sys::{Object, Reflect};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, Event, HtmlCanvasElement, HtmlDialogElement, HtmlElement, HtmlInputElement, HtmlVideoElement, MouseEvent, PointerEvent};

const FEATURES: [(&str, &str); 6] = [
    ("Your library, untouched", "Cartigan reads your ROM, ES\u{2011}DE and Pegasus folders and never writes to them. It looks up missing covers, and games on a memory card wait while it’s out."),
    ("Favorites", "Games you love get a folder of their own. Make shelves for the rest, or find any game with a few letters."),
    ("Power and lights", "On an AYN Thor, change the performance mode, the fan and the stick lights, also from a menu over any app. Each game can bring its own mode. Some handhelds can also run cooler with Underclock. Nobody has tried that on a real one yet."),
    ("Manuals and the web", "Read a PDF manual, write a note, or open a website. With two screens, the whole page is above and a close-up below."),
    ("Two-screen games", "With two screens, DS and 3DS games are set up to use both. Other games open on the screen you choose, with a chat, a guide or a video below."),
    ("One screen works too", "On a phone or handheld with one screen, everything fits on it. Connect a controller, and a TV shows it in one picture."),
];

/// Blocks that broke loose from the landscape: picture, left, top, size, and how far they move.
type Loose = (usize, &'static str, &'static str, i32, i32);
const LOOSE: [(&str, &[Loose]); 12] = [
    ("play", &[(0, "3%", "12%", 11, -9), (4, "87%", "8%", 13, 10), (2, "85%", "84%", 10, -14), (5, "4%", "80%", 14, 12)]),
    ("browse", &[(5, "55%", "5%", 9, -12), (1, "89%", "16%", 12, 10), (3, "78%", "78%", 13, -16), (0, "-3%", "76%", 12, 12)]),
    ("insert", &[(2, "37%", "4%", 9, -12), (4, "-2%", "12%", 13, 11), (5, "17%", "80%", 12, -15), (6, "92%", "80%", 11, 14)]),
    ("giants", &[(4, "84%", "7%", 14, 14), (1, "76%", "40%", 9, -12), (6, "3%", "55%", 15, 12), (2, "12%", "90%", 9, -9)]),
    ("grid", &[(0, "37%", "4%", 9, -12), (3, "-2%", "12%", 13, 11), (1, "17%", "80%", 12, -15), (5, "92%", "80%", 11, 14)]),
    ("charge", &[(4, "55%", "5%", 9, -12), (1, "89%", "15%", 12, 11), (6, "79%", "79%", 12, -15), (2, "-3%", "76%", 12, 12)]),
    ("story", &[(1, "37%", "4%", 9, -12), (6, "-2%", "13%", 13, 11), (3, "17%", "81%", 12, -15), (4, "91%", "79%", 11, 14)]),
    ("pause", &[(3, "56%", "4%", 9, -12), (2, "88%", "13%", 13, 12), (0, "66%", "82%", 11, -14), (6, "-3%", "78%", 12, 10)]),
    ("you", &[(6, "55%", "5%", 9, -12), (0, "89%", "14%", 12, 11), (3, "78%", "80%", 12, -15), (1, "-3%", "74%", 12, 12)]),
    ("shots", &[(4, "55%", "5%", 9, -12), (2, "89%", "13%", 12, 11), (5, "80%", "80%", 12, -15), (0, "-3%", "76%", 12, 12)]),
    ("more", &[(3, "37%", "4%", 9, -12), (0, "-2%", "13%", 13, 11), (2, "18%", "81%", 12, -15), (5, "91%", "79%", 11, 14)]),
    ("inside", &[(3, "2%", "3%", 11, 10), (5, "85%", "2%", 12, -10)]),
];

pub struct Page {
    /// Set in the page's head for phones and tablets.
    pub lite: bool,
    pub paused: Cell<bool>,
    pub look: RefCell<String>,
    pub live: RefCell<Option<Live>>,
    pub broken: Cell<bool>,
    /// Whether the live app is in view.
    pub seen: Cell<bool>,
    pub pace: RefCell<Pace>,
    clips: Rc<Clips>,
    canvas: HtmlCanvasElement,
    folders: RefCell<Option<Folders>>,
    homes: [HtmlElement; 2],
    /// In which of the two sections the folders are, for how long, and whether that is in view.
    home: Cell<usize>,
    age: Cell<f32>,
    showing: Cell<bool>,
    wall: RefCell<Option<Rc<RefCell<Wall>>>>,
    land: RefCell<Option<Rc<RefCell<Land>>>>,
    /// Draws the landscapes once in full after a pause, so that scrolling shows no edge.
    settle: Cell<bool>,
    /// What the last frame drew.
    active: Cell<[bool; 3]>,
    /// The app gets a new size before it is drawn again.
    pub app_size: Cell<bool>,
    scrolled: Cell<f64>,
    last: Cell<f64>,
    /// Frames in the last second, and when that second began.
    count: Cell<(u32, f64)>,
    rate: Cell<f64>,
    meter: Option<HtmlElement>,
}

impl Page {
    pub fn set_look(&self, name: &str) {
        let name = if ["Light", "Dark", "AMOLED"].contains(&name) { name } else { "Light" };
        *self.look.borrow_mut() = name.into();
        dom::attr(&dom::root(), "data-look", name);
        for input in dom::all::<HtmlInputElement>("[name=look]") {
            input.set_checked(input.value() == name);
        }
        if let Ok(Some(store)) = dom::window().local_storage() {
            let _ = store.set_item("cartigan-look", name);
        }
        if let Some(land) = &*self.land.borrow() {
            land.borrow_mut().theme(self.theme(), self.paused.get());
        }
        self.settle.set(true);
        stills(name);
    }

    /// The theme as a number, as the landscapes count them.
    fn theme(&self) -> usize {
        match self.look.borrow().as_str() {
            "Dark" => 1,
            "AMOLED" => 2,
            _ => 0,
        }
    }

    pub fn pause(&self, on: bool) {
        self.paused.set(on);
        self.settle.set(on);
        dom::attr(&dom::get::<HtmlElement>("motion"), "aria-pressed", &on.to_string());
        dom::class(&dom::root(), "still", on);
        self.clips.pause(on);
    }

    fn move_folders(&self, home: usize) {
        self.home.set(home);
        self.age.set(0.);
        if let Ok(Some(world)) = self.homes[home].query_selector(".world") {
            let _ = world.after_with_node_1(&self.canvas);
        }
    }

    fn fit(&self) {
        if let Some(folders) = &mut *self.folders.borrow_mut() {
            folders.resize(self.pace.borrow().detail[FOLDERS]);
        }
    }

    /// Everything that moves gets one step for each time the screen shows a new picture. Nothing here waits longer.
    fn frame(self: &Rc<Self>, now: f64) {
        let whole = now - self.last.replace(now);
        let passed = (whole / 1000.).min(0.1) as f32;
        if passed <= 0. {
            return;
        }
        self.measure(now, whole);
        if self.paused.get() {
            if self.settle.replace(false) && let Some(land) = &*self.land.borrow() {
                land.borrow_mut().draw(0., self.pace.borrow().detail[LAND], true);
            }
            return;
        }
        if self.pace.borrow_mut().frame(whole, self.active.get()) {
            self.app_size.set(true);
        }
        let calm = dom::calm();
        let mut active = [false; 3];
        if self.showing.get() && let Some(folders) = &mut *self.folders.borrow_mut() {
            let area = self.canvas.get_bounding_client_rect();
            self.age.set(self.age.get() + passed);
            let leave = if self.home.get() == 0 { (-area.top() / area.height()).clamp(0., 1.) } else { 0. };
            // Another size empties a canvas. So it only gets one right before it is drawn, or the screen would show nothing for a moment.
            folders.resize(self.pace.borrow().detail[FOLDERS]);
            folders.draw(self.age.get(), passed, leave as f32, calm);
            active[FOLDERS] = true;
        }
        if let Some(wall) = &*self.wall.borrow() {
            wall.borrow_mut().draw(passed, calm);
        }
        if let Some(land) = &*self.land.borrow() {
            let mut land = land.borrow_mut();
            land.draw(passed, self.pace.borrow().detail[LAND], false);
            active[LAND] = land.active();
        }
        // On phones the app waits while a finger moves the page, so that the page gets the whole graphics chip.
        let waits = self.lite && now - self.scrolled.get() < 150.;
        if self.live.borrow().is_some() && !self.broken.get() && self.seen.get() && !waits {
            if self.app_size.replace(false) {
                live::size(self, self.pace.borrow().detail[APP]);
            }
            active[APP] = live::frame(self, passed.into());
        }
        self.active.set(active);
        let pace = self.pace.borrow();
        // A chip that needs this long even for few pixels should not draw landscapes at all.
        if active[LAND] && !self.forced() && (pace.middle > 60. || pace.middle > 40. && pace.detail[LAND] < 0.55)
            && let Some(land) = &*self.land.borrow()
        {
            land.borrow_mut().give_up();
        }
    }

    fn forced(&self) -> bool {
        asks("land")
    }

    fn measure(&self, now: f64, whole: f64) {
        let (frames, from) = self.count.get();
        if whole > 250. {
            return self.count.set((0, now));
        }
        self.count.set((frames + 1, from));
        if now - from < 1000. {
            return;
        }
        self.rate.set(f64::from(frames + 1) * 1000. / (now - from));
        self.count.set((0, now));
        if let Some(meter) = &self.meter {
            let pace = self.pace.borrow();
            let [land, folders, app] = pace.detail.map(|d| (d * 100.).round());
            meter.set_text_content(Some(&format!(
                "{:.0} frames a second. This screen allows about {:.0}. Slowest lately: {:.1} ms. Sharpness: landscape {land}%, folders {folders}%, app {app}%.",
                self.rate.get(), 1000. / pace.goal, pace.slowest,
            )));
        }
    }

    /// Kept for the tests in check.js.
    pub fn for_tests(self: &Rc<Self>, app: &App) {
        let out = Object::new();
        let _ = Reflect::set(&out, &"app".into(), app);
        self.add_test(&out, "land", |page, set| {
            let Some(land) = &*page.land.borrow() else { return false };
            let land = land.borrow();
            set("on", land.shows().is_some().into());
            set("world", land.shows().into());
            set("gone", land.is_gone().into());
            true
        });
        self.add_test(&out, "state", |page, set| {
            let live = page.live.borrow();
            let Some(live) = &*live else { return false };
            set("look", page.look.borrow().as_str().into());
            set("paused", page.paused.get().into());
            set("sound", live.sound.into());
            set("mine", live.mine.into());
            set("script", live.script.len().into());
            set("app", live.app.state().into());
            set("time", live.time.into());
            set("rate", page.rate.get().into());
            set("goal", page.pace.borrow().goal.into());
            set("detail", page.pace.borrow().detail.iter().map(|d| JsValue::from(*d)).collect::<js_sys::Array>().into());
            let wall = page.wall.borrow().as_ref().map(|w| w.borrow().openness()).unwrap_or_default();
            set("wall", wall.iter().map(|d| JsValue::from(*d)).collect::<js_sys::Array>().into());
            true
        });
        let _ = Reflect::set(&dom::window(), &"cartigan".into(), &out);
    }

    fn add_test(self: &Rc<Self>, out: &Object, name: &str, fill: impl Fn(&Self, &dyn Fn(&str, JsValue)) -> bool + 'static) {
        let page = self.clone();
        let run = Closure::<dyn Fn() -> JsValue>::new(move || {
            let answer = Object::new();
            let set = |name: &str, value: JsValue| drop(Reflect::set(&answer, &name.into(), &value));
            if fill(&page, &set) { answer.clone().into() } else { JsValue::NULL }
        });
        let _ = Reflect::set(out, &name.into(), &run.into_js_value());
    }
}

/// Whether the address of the page asks for something, as in `?fps`.
fn asks(what: &str) -> bool {
    let search = dom::window().location().search().unwrap_or_default();
    web_sys::UrlSearchParams::new_with_str(&search).is_ok_and(|p| p.has(what))
}

/// Gives every section the still picture of its landscape by day or by night. The one before stays until the new one
/// is there. `data-air` says which one shows, so that style.css doesn't make a night picture darker once more.
fn stills(look: &str) {
    let end = match look {
        "Dark" => "-dark",
        "AMOLED" => "-black",
        _ => "",
    };
    for world in dom::all::<HtmlElement>("[data-world]:not([data-world=neon]) > .world") {
        for (el, name) in dom::within::<Element>(&world, "source").iter().map(|e| (e, "srcset")).chain(dom::within::<Element>(&world, "img").iter().map(|e| (e, "src"))) {
            let Some(old) = el.get_attribute(name) else { continue };
            let new = format!("{}{end}.webp", old.trim_end_matches(".webp").trim_end_matches("-dark").trim_end_matches("-black"));
            if new != old {
                dom::attr(el, name, &new);
            }
        }
    }
}

/// Notes which still picture a section shows.
fn note_stills() {
    for world in dom::all::<HtmlElement>("[data-world] > .world") {
        for img in dom::within::<web_sys::HtmlImageElement>(&world, "img") {
            let (world, own) = (world.clone(), img.clone());
            on(&img, "load", move |_: Event| {
                let from = own.current_src();
                let air = ["dark", "black"].into_iter().find(|air| from.contains(&format!("-{air}.webp")));
                dom::attr(&world, "data-air", air.unwrap_or("day"));
            });
        }
    }
}

fn features(lite: bool) -> Vec<HtmlElement> {
    let tiles: Element = dom::get("tiles");
    tiles.set_inner_html(&FEATURES.map(|(name, text)| format!("<li><div class=\"folder\"></div><h3>{name}</h3><p>{text}</p></li>")).concat());
    let folders = dom::within::<HtmlElement>(&tiles, ".folder");
    for (i, folder) in folders.iter().enumerate() {
        let name = games::file(&format!("{}folder-{i}.webp", if lite { "phone/" } else { "worlds/" }));
        dom::attr(folder, "data-from", &name);
    }
    folders
}

fn loose_blocks(sections: &[HtmlElement], lite: bool) {
    for section in sections {
        let name = [Some(section.id()), section.get_attribute("data-clip"), Some(section.class_name())];
        let name = name.into_iter().flatten().find(|n| !n.is_empty()).unwrap_or_default();
        let Some((_, blocks)) = LOOSE.iter().find(|l| l.0 == name) else { continue };
        for &(i, x, y, size, far) in *blocks {
            let block: Element = dom::make("div", "loose");
            dom::attr(&block, "aria-hidden", "true");
            dom::attr(&block, "style", &format!("left:{x};top:{y};--s:{size}vw;--far:{far}vw;--t:{:.1}s", 3. + i as f64 * 0.4));
            let from = games::file(&format!("{}loose-{i}.webp", if lite { "phone/" } else { "worlds/" }));
            block.set_inner_html(&format!("<img src=\"{from}\" alt=\"\" loading=\"lazy\" width=\"560\" height=\"560\">"));
            let _ = section.append_child(&block);
        }
    }
}

/// Everything moves a little as it passes. Most browsers do that by themselves, in step with the scrolling
/// (see "passes" in style.css). This does it for the others.
fn drift(sections: &[HtmlElement], lite: bool) {
    let own = web_sys::window().and_then(|w| Reflect::get(&w, &"CSS".into()).ok()).and_then(|css| {
        let supports: js_sys::Function = Reflect::get(&css, &"supports".into()).ok()?.dyn_into().ok()?;
        supports.call1(&css, &"(animation-timeline: --passing)".into()).ok()?.as_bool()
    });
    if own == Some(true) || lite {
        return;
    }
    let mut movers = sections.to_vec();
    movers.extend(dom::all::<HtmlElement>(".giant"));
    let waiting = Rc::new(Cell::new(false));
    let run = Rc::new(move || {
        if dom::calm() {
            return;
        }
        let view = dom::inner_height();
        let spots: Vec<_> = movers.iter().map(|el| el.get_bounding_client_rect()).collect();
        for (el, spot) in movers.iter().zip(spots) {
            if spot.bottom() < -200. || spot.top() > view + 200. {
                continue;
            }
            let half = spot.height() / 2.;
            let p = ((view / 2. - spot.top() - half) / (view / 2. + half)).clamp(-1., 1.);
            dom::style(el, "--p", &format!("{p:.4}"));
        }
    });
    run();
    for kind in ["scroll", "resize"] {
        let (waiting, run) = (waiting.clone(), run.clone());
        dom::on_passive(&dom::window(), kind, move || {
            if !waiting.replace(true) {
                let (waiting, run) = (waiting.clone(), run.clone());
                dom::next_frame(move |_| {
                    waiting.set(false);
                    run();
                });
            }
        });
    }
}

/// The wall of features. Its folders open under the mouse, or as they come into view where there is none.
fn wall(page: &Rc<Page>, folders: Vec<HtmlElement>) {
    let own = page.clone();
    let watcher = Rc::new(RefCell::new(None::<web_sys::IntersectionObserver>));
    let ends = watcher.clone();
    // The pictures wait until the wall comes near.
    let near = dom::watch("150%", &[0.], move |_, seen, _| {
        let Some(once) = ends.borrow_mut().take_if(|_| seen) else { return };
        once.disconnect();
        for folder in &folders {
            let from = folder.get_attribute("data-from").unwrap_or_default();
            dom::style(folder, "background-image", &format!("url({from})"));
        }
        if own.lite {
            return;
        }
        let (own, folders) = (own.clone(), folders.clone());
        wasm_bindgen_futures::spawn_local(async move {
            match Wall::new(folders.clone()).await {
                Ok(wall) => {
                    open_wall(&folders, &wall);
                    *own.wall.borrow_mut() = Some(wall);
                }
                // The still folders stay.
                Err(error) => dom::warn(&error.into()),
            }
        });
    });
    near.observe(&dom::get("inside"));
    *watcher.borrow_mut() = Some(near);
}

fn open_wall(folders: &[HtmlElement], wall: &Rc<RefCell<Wall>>) {
    let cards: Vec<Element> = folders.iter().filter_map(|f| f.parent_element()).collect();
    debug_assert_eq!(cards.len(), WALL.len());
    if dom::says("(hover: none)") {
        let (own, all) = (wall.clone(), cards.clone());
        let watcher = dom::watch("-30% 0px -30%", &[0.], move |el, seen, _| {
            if let Some(i) = all.iter().position(|c| c.is_same_node(Some(&el))) {
                own.borrow_mut().open(i, seen);
            }
        });
        cards.iter().for_each(|card| watcher.observe(card));
        std::mem::forget(watcher);
    }
    for (i, card) in cards.iter().enumerate() {
        for (kind, open) in [("pointerenter", true), ("pointerleave", false)] {
            let own = wall.clone();
            on(card, kind, move |e: PointerEvent| {
                if e.pointer_type() == "mouse" {
                    own.borrow_mut().open(i, open);
                }
            });
        }
    }
    let own = wall.clone();
    dom::on_resize(&folders[0], move || own.borrow_mut().refresh());
}

/// The 3D folders, first in the hero and then again at the end.
fn hero(page: &Rc<Page>) {
    let own = page.clone();
    let first = dom::watch("0px", &[0.], move |_, seen, _| {
        if seen && own.home.get() != 0 {
            own.move_folders(0);
        }
        if own.home.get() == 0 {
            own.showing.set(seen);
        }
    });
    let own = page.clone();
    let last = dom::watch("0px", &[0.], move |_, seen, _| {
        if seen {
            if own.home.get() == 0 {
                own.move_folders(1);
            }
            own.showing.set(true);
        } else if own.home.get() == 1 {
            own.showing.set(false);
        }
    });
    first.observe(&page.homes[0]);
    last.observe(&page.homes[1]);
    std::mem::forget((first, last));
    for home in page.homes.clone() {
        let (own, el) = (page.clone(), home.clone());
        let at = Rc::new(move |x: i32, y: i32| {
            let area = el.get_bounding_client_rect();
            let spot = [(f64::from(x) - area.x()) / area.width() * 2. - 1., 1. - (f64::from(y) - area.y()) / area.height() * 2.];
            own.folders.borrow_mut().as_mut().is_some_and(|f| f.point(Some(spot.map(|x| x as f32))))
        });
        let on_link = |e: &Event| {
            let target = e.target().and_then(|t| t.dyn_into::<Element>().ok());
            target.is_some_and(|t| t.closest("a, button").ok().flatten().is_some())
        };
        let (over, el) = (at.clone(), home.clone());
        on(&home, "pointermove", move |e: PointerEvent| {
            let hit = over(e.client_x(), e.client_y()) && !on_link(&e);
            dom::style(&el, "cursor", if hit { "pointer" } else { "" });
        });
        let own = page.clone();
        on(&home, "pointerleave", move |_: PointerEvent| {
            if let Some(folders) = own.folders.borrow_mut().as_mut() {
                folders.point(None);
            }
        });
        let own = page.clone();
        on(&home, "click", move |e: MouseEvent| {
            if !on_link(&e) {
                at(e.client_x(), e.client_y());
                if let Some(folders) = own.folders.borrow_mut().as_mut() {
                    folders.press();
                }
            }
        });
    }
    let own = page.clone();
    wasm_bindgen_futures::spawn_local(async move {
        match Folders::new(own.canvas.clone(), own.lite).await {
            Ok(folders) => {
                *own.folders.borrow_mut() = Some(folders);
                let page = own.clone();
                dom::on_resize(&own.canvas, move || {
                    page.fit();
                    // A new size empties the canvas, so it is drawn at once.
                    if let Some(folders) = page.folders.borrow_mut().as_mut() {
                        folders.draw(page.age.get(), 0., 0., dom::calm() || page.age.get() > 2. && page.paused.get());
                    }
                });
            }
            Err(error) => {
                dom::warn(&error.into());
                own.canvas.remove();
            }
        }
    });
}

/// The landscapes. The one behind the live app stays still, so the app gets the whole graphics chip.
fn landscapes(page: &Rc<Page>, sections: Vec<HtmlElement>) {
    let page = page.clone();
    if dom::calm() || page.lite {
        return;
    }
    dom::after(600, move || {
        let land = Land::new(&sections, "play", page.forced(), page.theme());
        *page.land.borrow_mut() = land.clone();
        if let Some(land) = land {
            prepare(land);
        }
    });
}

/// Builds the landscapes one by one while the page rests between two frames.
fn prepare(land: Rc<RefCell<Land>>) {
    dom::after(120, move || {
        let done = land.borrow_mut().prepare();
        if !done {
            prepare(land);
        }
    });
}

fn film() {
    let film: HtmlDialogElement = dom::get("film");
    let reel: HtmlVideoElement = film.query_selector("video").ok().flatten().expect("the trailer").unchecked_into();
    let (own, video) = (film.clone(), reel.clone());
    on(&dom::get::<HtmlElement>("watch"), "click", move |_: Event| {
        let _ = own.show_modal();
        if let Ok(wait) = video.play() {
            wasm_bindgen_futures::spawn_local(async move { drop(wasm_bindgen_futures::JsFuture::from(wait).await) });
        }
    });
    on(&film, "close", move |_: Event| drop(reel.pause()));
    let own = film.clone();
    on(&film, "click", move |e: MouseEvent| {
        if e.target().is_some_and(|t| t.dyn_ref::<Element>().is_some_and(|t| t.is_same_node(Some(&own)))) {
            own.close();
        }
    });
}

fn run(page: Rc<Page>) {
    dom::next_frame(move |now| {
        run(page.clone());
        page.frame(now);
    });
}

/// Starts the page. `app` is the file of the live app, `folder` is where the site's files are.
#[wasm_bindgen]
pub fn start(app: Module, folder: &str, version: &str) {
    std::panic::set_hook(Box::new(|what| web_sys::console::error_1(&what.to_string().into())));
    games::settle(folder, version);
    let lite = dom::root().class_list().contains("lite");
    dom::class(&dom::root(), "js", true);
    let sections = dom::all::<HtmlElement>("main > section");
    let folders = features(lite);
    loose_blocks(&sections, lite);
    drift(&sections, lite);
    let meter = asks("fps").then(|| {
        let meter: HtmlElement = dom::make("p", "meter");
        let _ = dom::document().body().map(|b| b.append_child(&meter));
        meter
    });
    let page = Rc::new(Page {
        lite,
        paused: Cell::new(false),
        look: RefCell::default(),
        live: RefCell::default(),
        broken: Cell::new(false),
        seen: Cell::new(false),
        pace: RefCell::default(),
        clips: Clips::new(lite),
        canvas: dom::get("folders"),
        folders: RefCell::default(),
        homes: [dom::get("hero"), dom::get("get")],
        home: Cell::new(0),
        age: Cell::new(0.),
        showing: Cell::new(false),
        wall: RefCell::default(),
        land: RefCell::default(),
        settle: Cell::new(false),
        active: Cell::new([false; 3]),
        app_size: Cell::new(false),
        scrolled: Cell::new(-1000.),
        last: Cell::new(dom::now()),
        count: Cell::new((0, dom::now())),
        rate: Cell::new(0.),
        meter,
    });
    let saved = dom::window().local_storage().ok().flatten().and_then(|s| s.get_item("cartigan-look").ok().flatten());
    note_stills();
    page.set_look(&saved.unwrap_or_default());
    let own = page.clone();
    dom::on_passive(&dom::window(), "scroll", move || own.scrolled.set(dom::now()));
    wall(&page, folders);
    hero(&page);
    landscapes(&page, sections);
    film();
    let own = page.clone();
    on(&dom::get::<HtmlElement>("motion"), "click", move |_: Event| own.pause(!own.paused.get()));
    for input in dom::all::<HtmlInputElement>("[name=look]") {
        let (own, el) = (page.clone(), input.clone());
        // A click also counts on the one that is on: it takes a big theme off the app again.
        on(&input, "click", move |_: Event| {
            own.set_look(&el.value());
            if let Some(live) = &*own.live.borrow() {
                live.app.theme(&el.value());
            }
        });
    }
    run(page.clone());

    // The app is large, so the top of the page comes first. With data saver on, the app waits until it is in view.
    let begun = Cell::new(false);
    let begin = Rc::new(move || {
        if !begun.replace(true) {
            wasm_bindgen_futures::spawn_local(live::load(page.clone(), app.clone()));
        }
    });
    let own = begin.clone();
    let watcher = dom::watch("0px", &[0.], move |_, seen, _| {
        if seen {
            own();
        }
    });
    watcher.observe(&dom::get("live"));
    std::mem::forget(watcher);
    let saves = Reflect::get(&dom::window().navigator(), &"connection".into())
        .and_then(|c| Reflect::get(&c, &"saveData".into()))
        .is_ok_and(|s| s.is_truthy());
    if !saves {
        if dom::document().ready_state() == "complete" {
            begin();
        } else {
            on(&dom::window(), "load", move |_: Event| begin());
        }
    }
}

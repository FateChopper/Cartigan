//! The page with the development log. It reads log.json again every minute.

use crate::dom::{self, attr, get, make, on};
use js_sys::{Array, Date, Object, Reflect};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Element, Event, FocusOptions, HtmlElement, HtmlInputElement, RequestCache, RequestInit, Response};

const STATES: [&str; 3] = ["Built", "Part", "Open"];

/// One build. R370 and older can be played on a page of their own, `preview`.
#[derive(Clone)]
struct Revision {
    id: String,
    tag: String,
    date: String,
    title: String,
    summary: String,
    preview: String,
}

impl Revision {
    /// R370 and older keep their first file names: 370top.webp, not R370top.webp.
    fn picture(&self, screen: &str) -> String {
        format!("{}{screen}.webp", self.id.replace('R', ""))
    }
}

#[derive(Clone)]
struct Item {
    id: String,
    title: String,
    text: String,
    state: String,
}

struct Log {
    updated: String,
    pending: String,
    revisions: Vec<Revision>,
    changes: Vec<[String; 3]>,
    items: Vec<Item>,
}

fn field(of: &JsValue, name: &str) -> JsValue {
    Reflect::get(of, &name.into()).unwrap_or(JsValue::UNDEFINED)
}
fn words(of: &JsValue, name: &str) -> String {
    let value = field(of, name);
    value.as_string().or_else(|| value.as_f64().map(|n| n.to_string())).unwrap_or_default()
}
fn list(of: &JsValue, name: &str) -> Vec<JsValue> {
    field(of, name).dyn_into::<Array>().map(|a| a.to_vec()).unwrap_or_default()
}

impl Log {
    /// Nothing when a part is missing or looks wrong.
    fn read(from: &JsValue) -> Option<Self> {
        let revisions: Vec<Revision> = list(from, "revisions").iter().map(|r| Revision {
            id: words(r, "id"), tag: words(r, "tag"), date: words(r, "date"), title: words(r, "title"), summary: words(r, "summary"),
            preview: words(r, "preview"),
        }).collect();
        let items: Vec<Item> = list(from, "items").iter().map(|i| Item {
            id: words(i, "id"), title: words(i, "title"), text: words(i, "text"), state: words(i, "state"),
        }).collect();
        let changes = list(from, "changes").into_iter().filter_map(|c| c.dyn_into::<Array>().ok()).map(|c| {
            [0, 1, 2].map(|i| c.get(i).as_string().unwrap_or_default())
        }).collect();
        let fits = |r: &Revision| is_version(&r.id) && (r.preview.is_empty() || is_preview(&r.preview));
        if revisions.is_empty() || items.is_empty() || !revisions.iter().all(fits) {
            return None;
        }
        Some(Self { updated: words(from, "updated"), pending: words(from, "pending"), revisions, changes, items })
    }
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}
/// Such as "R370" or "0.34.0".
fn is_version(id: &str) -> bool {
    match id.strip_prefix('R') {
        Some(number) => number.len() == 3 && digits(number),
        None => id.split('.').count() == 3 && id.split('.').all(digits),
    }
}
/// Such as "./r370.html" or "./r370.html?rev=370".
fn is_preview(address: &str) -> bool {
    let Some(rest) = address.strip_prefix("./r").filter(|r| r.is_char_boundary(3) && digits(&r[..3])) else { return false };
    match rest[3..].strip_prefix(".html") {
        Some("") => true,
        Some(more) => more.strip_prefix('?').is_some_and(|m| {
            !m.is_empty() && m.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'=')
        }),
        None => false,
    }
}

fn node(parent: &Element, tag: &str, text: Option<&str>, class: &str) -> HtmlElement {
    let el: HtmlElement = make(tag, class);
    if text.is_some() {
        el.set_text_content(text);
    }
    let _ = parent.append_child(&el);
    el
}

/// A time in the visitor's own words and zone.
fn stamp(iso: &str) -> String {
    let how = Object::new();
    for (name, value) in [("month", "short"), ("day", "numeric"), ("hour", "numeric"), ("minute", "2-digit"), ("timeZoneName", "short")] {
        let _ = Reflect::set(&how, &name.into(), &value.into());
    }
    let format = js_sys::Intl::DateTimeFormat::new(&Array::new(), &how);
    let text = format.format().call1(&JsValue::UNDEFINED, &Date::new(&iso.into()));
    text.ok().and_then(|t| t.as_string()).unwrap_or_default()
}

fn text(id: &str, words: &str) {
    get::<HtmlElement>(id).set_text_content(Some(words));
}

fn focus(el: &HtmlElement) {
    let still = FocusOptions::new();
    still.set_prevent_scroll(true);
    let _ = el.focus_with_options(&still);
}

struct Page {
    log: RefCell<Option<Log>>,
    chosen: RefCell<Option<String>>,
    view: RefCell<String>,
    filter: RefCell<String>,
    search: RefCell<String>,
    busy: Cell<bool>,
    tabs: Vec<HtmlElement>,
}

impl Page {
    fn report(&self) {
        let log = self.log.borrow();
        let Some(log) = &*log else { return };
        let newest = &log.revisions[0];
        let chosen = self.chosen.borrow();
        let rev = log.revisions.iter().find(|r| Some(&r.id) == chosen.as_ref()).unwrap_or(newest);
        let is_newest = rev.id == newest.id;
        text("rev", &rev.id);
        let tag = if rev.date.is_empty() || is_newest { rev.tag.clone() } else { format!("{}, {}", rev.tag, stamp(&rev.date)) };
        text("state", &tag);
        text("intro", &rev.title);
        text("summary", &rev.summary);
        text("caption", &format!("{}{}", if rev.preview.is_empty() { "Cartigan " } else { "Classic · " }, rev.id));
        for (id, name) in [("top", "Upper"), ("lower", "Lower")] {
            let image = get::<Element>(id);
            attr(&image, "src", &rev.picture(id));
            attr(&image, "alt", &format!("{name} screen of Cartigan {}", rev.id));
        }
        text("updated", &format!("Log updated {}", stamp(&log.updated)));
        // Only the newest build and the R builds can be played in the browser.
        let preview: HtmlElement = get("preview");
        preview.set_hidden(rev.preview.is_empty() && !is_newest);
        attr(&preview, "href", if rev.preview.is_empty() { "../#play" } else { &rev.preview });
        preview.set_text_content(Some(&if is_newest { "Try the newest version ↗".into() } else { format!("Try {} ↗", rev.id) }));
        get::<HtmlElement>("apk").set_hidden(!is_newest);
        get::<HtmlElement>("back").set_hidden(is_newest);
        text("back", &format!("Back to {}", newest.id));
        let count = |state: &str| log.items.iter().filter(|i| i.state == state).count();
        let all: usize = STATES.iter().map(|s| count(s)).sum();
        let number: Element = get("count");
        if let (Some(first), Some(last)) = (number.first_child(), number.last_child()) {
            first.set_text_content(Some(&format!("{} ", count("Built"))));
            last.set_text_content(Some(&format!("of {all} built")));
        }
        for state in STATES {
            text(&state.to_lowercase(), &count(state).to_string());
        }
        for (id, state) in [("bar", "Built"), ("half", "Part")] {
            dom::style(&get::<Element>(id), "width", &format!("{}%", count(state) as f64 * 100. / all.max(1) as f64));
        }
        text("pending", &log.pending);
    }

    fn wall(self: &Rc<Self>, feed: &Element, revisions: Vec<Revision>, newest: &str) {
        let wall = node(feed, "div", None, "history");
        for rev in revisions {
            let button = node(&wall, "button", None, "");
            let image = node(&button, "img", None, "");
            attr(&image, "alt", "");
            attr(&image, "loading", "lazy");
            attr(&image, "src", &rev.picture("top"));
            node(&button, "b", Some(&rev.id), "");
            node(&button, "small", Some(&rev.title), "");
            let (own, id) = (self.clone(), (rev.id != newest).then_some(rev.id));
            on(&button, "click", move |_: Event| {
                *own.chosen.borrow_mut() = id.clone();
                own.report();
                dom::window().scroll_to_with_x_and_y(0., 0.);
                focus(&get("compare"));
            });
        }
    }

    fn show(self: &Rc<Self>, view: &str, scroll: bool) {
        *self.view.borrow_mut() = view.into();
        for tab in &self.tabs {
            attr(tab, "aria-pressed", if tab.get_attribute("data-page").as_deref() == Some(view) { "true" } else { "false" });
        }
        let feed: Element = get("feed");
        feed.set_text_content(None);
        let log = self.log.borrow();
        if let Some(log) = &*log {
            match view {
                "changes" => {
                    for [title, build, description] in &log.changes {
                        let entry = node(&feed, "article", None, "entry");
                        let line = node(&entry, "div", None, "row");
                        node(&line, "h3", Some(title), "");
                        node(&line, "span", Some(build), "stamp");
                        node(&entry, "p", Some(description), "");
                    }
                }
                "history" => {
                    let (old, new): (Vec<_>, Vec<_>) = log.revisions.iter().cloned().partition(|r| !r.preview.is_empty());
                    let newest = &log.revisions[0].id;
                    self.wall(&feed, new, newest);
                    node(&feed, "h2", Some("Before the rebuild"), "earlier");
                    let more = node(&feed, "p", Some("These can still be played in the browser. "), "note");
                    attr(&node(&more, "a", Some("Open the R370 page"), ""), "href", "./r370/");
                    self.wall(&feed, old, newest);
                }
                _ => self.checklist(&feed),
            }
        }
        drop(log);
        if view == "list" {
            self.refill();
        }
        if scroll {
            get::<Element>("activity").scroll_into_view();
        }
    }

    fn checklist(self: &Rc<Self>, feed: &Element) {
        let input: HtmlInputElement = node(feed, "input", None, "").unchecked_into();
        input.set_type("search");
        attr(&input, "aria-label", "Search the checklist");
        input.set_placeholder("Search the checklist");
        input.set_value(&self.search.borrow());
        let controls = node(feed, "div", None, "filter");
        attr(&node(feed, "small", None, ""), "role", "status");
        node(feed, "div", None, "rows");
        for (state, label) in [("All", "All"), ("Built", "Built"), ("Part", "Part"), ("Open", "Open"), ("R370", "Checked up to R370")] {
            let button = node(&controls, "button", Some(label), "");
            attr(&button, "data-state", state);
            let own = self.clone();
            on(&button, "click", move |_: Event| {
                *own.filter.borrow_mut() = state.into();
                own.refill();
            });
        }
        let (own, field) = (self.clone(), input.clone());
        on(&input, "input", move |_: Event| {
            *own.search.borrow_mut() = field.value().trim().into();
            own.refill();
        });
    }

    /// Fills the rows of the checklist. What is open stays open, and the focus stays where it is.
    fn refill(&self) {
        let one = |selector: &str| dom::all::<HtmlElement>(&format!("#feed > {selector}")).into_iter().next();
        let (Some(rows), Some(total), Some(input)) = (one(".rows"), one("small"), one("input")) else { return };
        let key = |el: &Element| el.get_attribute("data-key").unwrap_or_default();
        let open: Vec<String> = dom::within::<Element>(&rows, "details[open]").iter().map(key).collect();
        let focused = dom::document().active_element().filter(|el| rows.contains(Some(el)));
        let focused = focused.map(|el| el.closest("details").ok().flatten().as_ref().map(key).unwrap_or_default());
        let mut target = None;
        rows.set_text_content(None);
        let (log, filter, search) = (self.log.borrow(), self.filter.borrow(), self.search.borrow().to_lowercase());
        let Some(log) = &*log else { return };
        let mut count = 0;
        for item in &log.items {
            let hidden = if *filter == "All" { item.state == "R370" } else { item.state != *filter };
            if hidden || !format!("{} {}", item.title, item.text).to_lowercase().contains(&search) {
                continue;
            }
            count += 1;
            let row = node(&rows, "details", None, "");
            let heading = node(&row, "summary", Some(&item.title), "");
            attr(&row, "data-key", &item.id);
            if open.contains(&item.id) {
                attr(&row, "open", "");
            }
            if focused.as_ref() == Some(&item.id) {
                target = Some(heading.clone());
            }
            let state = if item.state == "R370" { "Checked up to R370" } else { &item.state };
            node(&heading, "small", Some(state), &format!("is{}", item.state));
            node(&row, "p", Some(&item.text), "");
        }
        if focused.is_some() {
            focus(target.as_ref().unwrap_or(&input));
        }
        total.set_text_content(Some(&format!("{count} {}", if count == 1 { "result" } else { "results" })));
        for button in dom::all::<Element>("#feed > .filter button") {
            attr(&button, "aria-pressed", if button.get_attribute("data-state").as_deref() == Some(&filter) { "true" } else { "false" });
        }
    }

    async fn poll(self: Rc<Self>) {
        if self.busy.get() || dom::document().hidden() {
            return;
        }
        self.busy.set(true);
        if fetch().await.map(|log| self.take(log)).is_none() {
            let words = match &*self.log.borrow() {
                Some(log) => format!("Offline · Last update {}", stamp(&log.updated)),
                None => "Couldn’t load the log. Retrying in one minute.".into(),
            };
            text("updated", &words);
        }
        self.busy.set(false);
    }

    fn take(self: &Rc<Self>, log: Log) {
        let same = self.log.borrow().as_ref().is_some_and(|old| old.updated == log.updated);
        if same {
            return text("updated", &format!("Log updated {}", stamp(&log.updated)));
        }
        let first = self.log.replace(Some(log)).is_none();
        self.report();
        let view = self.view.borrow().clone();
        if view == "list" && !first {
            self.refill();
        } else {
            self.show(&view, false);
        }
    }
}

async fn fetch() -> Option<Log> {
    let options = RequestInit::new();
    options.set_cache(RequestCache::NoStore);
    let address = format!("./log.json?t={}", (Date::now() / 60000.).floor());
    let response: Response = JsFuture::from(dom::window().fetch_with_str_and_init(&address, &options)).await.ok()?.dyn_into().ok()?;
    if !response.ok() {
        return None;
    }
    Log::read(&JsFuture::from(response.json().ok()?).await.ok()?)
}

#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|what| web_sys::console::error_1(&what.to_string().into())));
    let page = Rc::new(Page {
        log: RefCell::default(),
        chosen: RefCell::default(),
        view: RefCell::new("changes".into()),
        filter: RefCell::new("All".into()),
        search: RefCell::default(),
        busy: Cell::new(false),
        tabs: dom::all("[data-page]"),
    });
    for tab in &page.tabs {
        let (own, view) = (page.clone(), tab.get_attribute("data-page").unwrap_or_default());
        on(tab, "click", move |_: Event| own.show(&view, false));
    }
    let own = page.clone();
    on(&get::<Element>("compare"), "click", move |_: Event| {
        if own.log.borrow().is_some() {
            own.show("history", true);
            focus(&own.tabs[1]);
        }
    });
    let own = page.clone();
    on(&get::<Element>("back"), "click", move |_: Event| {
        *own.chosen.borrow_mut() = None;
        own.report();
        focus(&get("compare"));
    });
    let poll = move || wasm_bindgen_futures::spawn_local(page.clone().poll());
    poll();
    let own = poll.clone();
    on(&dom::document(), "visibilitychange", move |_: Event| own());
    dom::every(60000, poll);
}

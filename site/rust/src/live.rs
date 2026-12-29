//! The live app: the real Cartigan, which is a WebAssembly file of its own. Times are in seconds.

use crate::dom::{self, on};
use crate::folders::pen;
use crate::games::{self, GAMES, drawn, file, picture, pixels};
use crate::icons::ICONS;
use crate::page::Page;
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    AudioBuffer, AudioContext, AudioContextState, Event, HtmlButtonElement, HtmlCanvasElement, HtmlElement, KeyboardEvent,
    MouseEvent, PointerEvent, Response,
};

#[wasm_bindgen]
extern "C" {
    /// The app's own file, app/cartigan_web.js.
    #[derive(Clone)]
    pub type Module;
    #[wasm_bindgen(method, structural, js_name = default, catch)]
    fn init(this: &Module, options: &JsValue) -> Result<Promise, JsValue>;
    #[wasm_bindgen(method, structural)]
    fn sample_rate(this: &Module) -> u32;
    #[wasm_bindgen(method, structural)]
    fn sound_samples(this: &Module, number: usize) -> Vec<f32>;

    #[derive(Clone)]
    pub type App;
    #[wasm_bindgen(method, structural)]
    fn cover(this: &App, name: &str, width: u32, height: u32, pixels: Vec<u8>);
    #[wasm_bindgen(method, structural)]
    fn status(this: &App, clock: &str, date: &str, battery: u8, day: i32);
    #[wasm_bindgen(method, structural)]
    fn reset(this: &App, prefs: &str, count: usize, now: f64);
    #[wasm_bindgen(method, structural)]
    pub fn theme(this: &App, name: &str);
    #[wasm_bindgen(method, structural)]
    pub fn shown_theme(this: &App) -> String;
    #[wasm_bindgen(method, structural)]
    fn redraw(this: &App);
    #[wasm_bindgen(method, structural)]
    fn selected(this: &App) -> Option<String>;
    #[wasm_bindgen(method, structural)]
    fn button(this: &App, name: &str, down: bool, now: f64);
    #[wasm_bindgen(method, structural)]
    fn touch(this: &App, lower: bool, phase: u8, x: f64, y: f64, now: f64);
    #[wasm_bindgen(method, structural)]
    fn home(this: &App, now: f64);
    #[wasm_bindgen(method, structural, catch)]
    fn frame(this: &App, now: f64) -> Result<u32, JsValue>;
    #[wasm_bindgen(method, structural)]
    fn sounds(this: &App) -> Vec<f32>;
    #[wasm_bindgen(method, structural)]
    fn music(this: &App, pairs: u32) -> Vec<f32>;
    #[wasm_bindgen(method, structural)]
    fn log(this: &App) -> String;
    #[wasm_bindgen(method, structural)]
    pub fn state(this: &App) -> String;
}

/// What the app shows of itself until someone takes over.
const TOUR: [(f64, &str); 16] = [
    (1.2, "Right"), (1.9, "Right"), (2.6, "Down"), (3.3, "Left"), (4., "Left"), (4.6, "Up"), (5.5, "A"), (7.2, "Right"),
    (8.4, "Y"), (10., "Y"), (12., "B"), (13., "Down"), (14., "A"), (20., "Home"), (24., "B"), (26., "B"),
];
const PAD: [&str; 16] = [
    "A", "B", "X", "Y", "L1", "R1", "L2", "R2", "Select", "Start", "L3", "R3", "Up", "Down", "Left", "Right",
];

pub struct Live {
    pub app: App,
    module: Module,
    pub time: f64,
    pub mine: bool,
    pub script: VecDeque<(f64, &'static str, bool)>,
    tour_end: f64,
    held: HashSet<usize>,
    said: String,
    audio: Option<AudioContext>,
    pub sound: bool,
    buffers: HashMap<usize, AudioBuffer>,
    /// How far the music is made already.
    ahead: f64,
}

fn screens() -> [HtmlCanvasElement; 2] {
    [dom::get("upper"), dom::get("lower")]
}

fn prefs(look: &str) -> String {
    let calm = dom::calm();
    let theme = if look == "AMOLED" { "Amoled" } else { look };
    format!(
        r#"{{"theme":"{theme}","saverMinutes":0,"reducedMotion":{calm},"waves":{},"favorites":["demo-2","demo-5"],"recent":["demo-6","demo-0","demo-4"],"stamps":{{"hours":2,"games":1,"devoted":1,"systems":2,"row":1,"days":1,"weekends":1,"mix":1}}}}"#,
        !calm
    )
}

/// Leaves the last picture on top and fades it out, so starting over never jumps.
fn fade() {
    for screen in screens() {
        let Some(glass) = screen.parent_element() else { continue };
        for old in dom::within::<HtmlElement>(&glass, ".old") {
            old.remove();
        }
        let old: HtmlCanvasElement = dom::make("canvas", "old");
        old.set_width(screen.width());
        old.set_height(screen.height());
        if let Some(pen) = pen(&old) {
            let _ = pen.draw_image_with_html_canvas_element(&screen, 0., 0.);
        }
        let _ = screen.after_with_node_1(&old);
        let gone = old.clone();
        dom::next_frame(move |_| dom::next_frame(move |_| dom::class(&gone, "gone", true)));
        dom::after(450, move || old.remove());
    }
}

impl Live {
    fn press(&self, name: &str, down: bool) {
        if name != "Home" {
            self.app.button(name, down, self.time);
        } else if down {
            self.app.home(self.time);
        }
    }

    /// Shows the app around until the visitor takes over. With less movement they start everything.
    fn tour(&mut self, look: &str) {
        self.mine = false;
        fade();
        self.app.reset(&prefs(look), GAMES, self.time);
        self.app.sounds();
        self.script.clear();
        if !dom::calm() {
            for (at, key) in TOUR {
                self.script.push_back((self.time + at, key, true));
                if key != "Home" {
                    self.script.push_back((self.time + at + 0.09, key, false));
                }
            }
        }
        self.tour_end = self.time + 29.;
    }

    /// `data` holds pairs of left and right.
    fn stereo(&self, data: &[f32]) -> Option<AudioBuffer> {
        let audio = self.audio.as_ref()?;
        let buffer = audio.create_buffer(2, (data.len() / 2) as u32, self.module.sample_rate() as f32).ok()?;
        for side in 0..2 {
            let one: Vec<f32> = data.iter().skip(side).step_by(2).copied().collect();
            buffer.copy_to_channel(&one, side as i32).ok()?;
        }
        Some(buffer)
    }

    fn hear(&mut self, number: usize, loudness: f32) -> Option<()> {
        if !self.sound || self.audio.is_none() {
            return None;
        }
        if !self.buffers.contains_key(&number) {
            let samples = self.module.sound_samples(number);
            if samples.is_empty() {
                return None;
            }
            self.buffers.insert(number, self.stereo(&samples)?);
        }
        let audio = self.audio.as_ref()?;
        let (source, gain) = (audio.create_buffer_source().ok()?, audio.create_gain().ok()?);
        source.set_buffer(self.buffers.get(&number));
        gain.gain().set_value(loudness);
        source.connect_with_audio_node(&gain).ok()?;
        gain.connect_with_audio_node(&audio.destination()).ok()?;
        source.start().ok()
    }

    /// The app makes its music while it plays, a little ahead.
    fn music(&mut self) -> Option<()> {
        let audio = self.audio.clone().filter(|a| self.sound && a.state() == AudioContextState::Running)?;
        while self.ahead < audio.current_time() + 0.6 {
            let source = audio.create_buffer_source().ok()?;
            source.set_buffer(self.stereo(&self.app.music(self.module.sample_rate() / 5)).as_ref());
            source.connect_with_audio_node(&audio.destination()).ok()?;
            self.ahead = self.ahead.max(audio.current_time() + 0.05);
            source.start_with_when(self.ahead).ok()?;
            self.ahead += 0.2;
        }
        Some(())
    }

    /// Says what is chosen, for screen readers.
    fn tell(&mut self) {
        let name = self.app.selected().unwrap_or_default();
        if !name.is_empty() && name != self.said {
            dom::get::<HtmlElement>("said").set_text_content(Some(&name));
            self.said = name;
        }
    }
}

/// Sharp up to 4K, and less sharp when the device can't keep up. The app's text needs a few pixels.
pub fn size(page: &Page, detail: f64) {
    let ratio = dom::window().device_pixel_ratio().min(if page.lite { 2. } else { 3. }) * detail;
    let shapes = [(9. / 16., if page.lite { 720. } else { 960. }, 3840.), (1080. / 1240., if page.lite { 620. } else { 720. }, 2480.)];
    for (screen, (shape, least, most)) in screens().iter().zip(shapes) {
        let shown = f64::from(screen.client_width());
        let width = ((shown * ratio).max(least).min(most) / 2.).round() * 2.;
        if shown > 0. && screen.width() != width as u32 {
            screen.set_width(width as u32);
            screen.set_height((width * shape).round() as u32);
            if let Some(live) = &*page.live.borrow() {
                live.app.redraw();
            }
        }
    }
}

/// One frame of the app. False when it can't go on.
pub fn frame(page: &Rc<Page>, passed: f64) -> bool {
    let mut held = page.live.borrow_mut();
    let Some(live) = held.as_mut() else { return true };
    live.time += passed;
    if !live.mine && !dom::calm() && live.time > live.tour_end {
        start_over(page, live);
    }
    while live.script.front().is_some_and(|s| s.0 <= live.time) {
        if let Some((_, name, down)) = live.script.pop_front() {
            live.press(name, down);
        }
    }
    pads(live);
    if let Err(error) = live.app.frame(live.time) {
        drop(held);
        fail(page, &error);
        return false;
    }
    for sound in live.app.sounds().chunks_exact(2) {
        live.hear(sound[0] as usize, sound[1]);
    }
    live.app.log();
    // The theme can also be changed inside the app.
    let shown = live.app.shown_theme();
    if *page.look.borrow() != shown {
        page.set_look(&shown);
    }
    true
}

fn start_over(page: &Page, live: &mut Live) {
    let shown = live.app.shown_theme();
    if *page.look.borrow() != shown {
        page.set_look(&shown);
    }
    let look = page.look.borrow().clone();
    live.tour(&look);
}

fn pads(live: &mut Live) {
    let Ok(all) = dom::window().navigator().get_gamepads() else { return };
    for pad in all.iter().filter_map(|p| p.dyn_into::<web_sys::Gamepad>().ok()) {
        for (i, button) in pad.buttons().iter().enumerate().take(PAD.len()) {
            let down = button.unchecked_into::<web_sys::GamepadButton>().pressed();
            if down != live.held.contains(&i) {
                if down { live.held.insert(i) } else { live.held.remove(&i) };
                live.mine = true;
                live.script.clear();
                live.press(PAD[i], down);
            }
        }
    }
}

/// The visitor takes over from the tour.
fn take(page: &Page) {
    if let Some(live) = page.live.borrow_mut().as_mut() {
        live.mine = true;
        for (_, name, down) in std::mem::take(&mut live.script) {
            if !down {
                live.press(name, false);
            }
        }
    }
    if page.paused.get() {
        page.pause(false);
    }
}

fn press(page: &Page, name: &str, down: bool) {
    if let Some(live) = &*page.live.borrow() {
        live.press(name, down);
    }
}

fn tell_soon(page: &Rc<Page>) {
    let page = page.clone();
    dom::after(350, move || {
        if let Some(live) = page.live.borrow_mut().as_mut() {
            live.tell();
        }
    });
}

fn key(event: &KeyboardEvent) -> Option<&'static str> {
    Some(match event.key().as_str() {
        "ArrowUp" => "Up",
        "ArrowDown" => "Down",
        "ArrowLeft" => "Left",
        "ArrowRight" => "Right",
        "Enter" | " " => "A",
        "Backspace" | "Escape" => "B",
        "x" | "X" => "X",
        "y" | "Y" => "Y",
        "q" | "Q" => "L1",
        "e" | "E" => "R1",
        "1" => "L2",
        "3" => "R2",
        "l" | "L" => "L3",
        "r" | "R" => "R3",
        "h" | "H" => "Home",
        _ => return None,
    })
}

fn controls(page: &Rc<Page>) {
    let [upper, lower] = screens();
    for kind in ["keydown", "keyup"] {
        let page = page.clone();
        on(&lower, kind, move |event: KeyboardEvent| {
            let Some(name) = key(&event) else { return };
            if event.ctrl_key() || event.meta_key() || event.alt_key() {
                return;
            }
            event.prevent_default();
            if event.repeat() && !["Up", "Down", "Left", "Right"].contains(&name) {
                return;
            }
            take(&page);
            press(&page, name, kind == "keydown");
            if kind == "keyup" {
                tell_soon(&page);
            }
        });
    }
    let own = page.clone();
    on(&lower, "blur", move |_: Event| {
        for name in ["A", "Up", "Down", "Left", "Right"] {
            press(&own, name, false);
        }
    });
    for (is_lower, screen) in [(false, upper), (true, lower)] {
        for (phase, kind) in ["pointerdown", "pointermove", "pointerup", "pointercancel"].into_iter().enumerate() {
            let (page, own) = (page.clone(), screen.clone());
            on(&screen, kind, move |event: PointerEvent| {
                if phase == 1 && event.buttons() == 0 {
                    return;
                }
                if phase == 0 {
                    take(&page);
                    let _ = own.set_pointer_capture(event.pointer_id());
                }
                let at = own.get_bounding_client_rect();
                let x = (f64::from(event.client_x()) - at.x()) / at.width() * f64::from(own.width());
                let y = (f64::from(event.client_y()) - at.y()) / at.height() * f64::from(own.height());
                if let Some(live) = &*page.live.borrow() {
                    live.app.touch(is_lower, phase as u8, x, y, live.time);
                }
            });
        }
    }
    for button in dom::all::<HtmlElement>("[data-key]") {
        let name: &'static str = match button.get_attribute("data-key").as_deref() {
            Some("Home") => "Home",
            Some(name) => PAD.iter().find(|p| **p == name).copied().unwrap_or("A"),
            None => continue,
        };
        let (own, el) = (page.clone(), button.clone());
        on(&button, "pointerdown", move |event: PointerEvent| {
            dom::class(&el, "on", true);
            let _ = el.set_pointer_capture(event.pointer_id());
            take(&own);
            press(&own, name, true);
        });
        for kind in ["pointerup", "pointercancel"] {
            let (own, el) = (page.clone(), button.clone());
            on(&button, kind, move |_: PointerEvent| {
                if el.class_list().contains("on") {
                    dom::class(&el, "on", false);
                    press(&own, name, false);
                }
            });
        }
        let own = page.clone();
        // A keyboard or a screen reader clicks without a pointer.
        on(&button, "click", move |event: MouseEvent| {
            if event.detail() == 0 {
                take(&own);
                press(&own, name, true);
                press(&own, name, false);
                tell_soon(&own);
            }
        });
        on(&button, "contextmenu", |event: Event| event.prevent_default());
    }
    let own = page.clone();
    on(&dom::get::<HtmlElement>("again"), "click", move |_: Event| {
        if own.paused.get() {
            own.pause(false);
        }
        if let Some(live) = own.live.borrow_mut().as_mut() {
            start_over(&own, live);
        }
    });
    let own = page.clone();
    on(&dom::get::<HtmlElement>("sound"), "click", move |_: Event| {
        if let Some(live) = own.live.borrow_mut().as_mut() {
            live.sound = !live.sound;
            if live.sound {
                if live.audio.is_none() {
                    live.audio = AudioContext::new().ok();
                }
                let _ = live.audio.as_ref().map(AudioContext::resume);
            }
            dom::attr(&dom::get::<HtmlElement>("sound"), "aria-pressed", &live.sound.to_string());
        }
    });
}

/// The time, the date and the charge at the top of the app.
fn clock(page: &Page) {
    let now = js_sys::Date::new_0();
    let words = |options: [(&str, &str); 3], what: &str| -> String {
        let how = Object::new();
        for (name, value) in options.iter().filter(|o| !o.0.is_empty()) {
            let _ = Reflect::set(&how, &(*name).into(), &(*value).into());
        }
        let call = Reflect::get(&now, &what.into()).ok().and_then(|f| f.dyn_into::<Function>().ok());
        call.and_then(|f| f.call2(&now, &"en-US".into(), &how).ok()).and_then(|s| s.as_string()).unwrap_or_default()
    };
    let time = words([("hour", "numeric"), ("minute", "2-digit"), ("", "")], "toLocaleTimeString");
    let date = words([("weekday", "short"), ("month", "short"), ("day", "numeric")], "toLocaleDateString");
    let day = ((now.get_time() - now.get_timezone_offset() * 60000.) / 86_400_000.).floor() as i32;
    if let Some(live) = &*page.live.borrow() {
        live.app.status(&time, &date, 86, day);
    }
}

fn icon(colors: [&str; 2], shape: &str) -> Option<Vec<u8>> {
    let sheet: HtmlCanvasElement = dom::make("canvas", "");
    sheet.set_width(384);
    sheet.set_height(384);
    let pen = pen(&sheet)?;
    let fill = pen.create_linear_gradient(0., 0., 0., 384.);
    fill.add_color_stop(0., colors[0]).ok()?;
    fill.add_color_stop(1., colors[1]).ok()?;
    pen.set_fill_style_canvas_gradient(&fill);
    pen.fill_rect(0., 0., 384., 384.);
    pen.translate(192., 192.).ok()?;
    pen.scale(3.1, 3.1).ok()?;
    pen.set_fill_style_str("#fff");
    let path = web_sys::Path2d::new_with_path_string(shape).ok()?;
    pen.fill_with_path_2d_and_winding(&path, web_sys::CanvasWindingRule::Evenodd);
    pixels(&sheet)
}

pub async fn load(page: Rc<Page>, module: Module) {
    if let Err(error) = try_load(&page, module).await {
        fail(&page, &error);
    }
}

async fn try_load(page: &Rc<Page>, module: Module) -> Result<(), JsValue> {
    let note: HtmlElement = dom::get("note");
    // The covers and the stills come together with the app. One that is missing only leaves its place empty.
    let names = games::names();
    let pictures: Array = names.iter().map(|(_, file)| {
        let file = file.clone();
        wasm_bindgen_futures::future_to_promise(async move { Ok(picture(&file).await.map_or(JsValue::NULL, JsValue::from)) })
    }).collect();
    let pictures = JsFuture::from(Promise::all(&pictures));
    let response: Response = JsFuture::from(dom::window().fetch_with_str(&file("app/cartigan_web_bg.wasm"))).await?.dyn_into()?;
    if !response.ok() {
        return Err(format!("The app didn't load: {}", response.status()).into());
    }
    let reader: web_sys::ReadableStreamDefaultReader = response.body().ok_or("Empty")?.get_reader().dyn_into()?;
    let (mut parts, mut got) = (Vec::new(), 0);
    loop {
        let one = JsFuture::from(reader.read()).await?;
        if Reflect::get(&one, &"done".into())?.is_truthy() {
            break;
        }
        let part: Uint8Array = Reflect::get(&one, &"value".into())?.dyn_into()?;
        got += part.length();
        parts.push(part);
        note.set_text_content(Some(&format!("Loading the app, {:.1} MB", f64::from(got) / 1e6)));
    }
    // A screen reader hears that the app is ready, but not every step on the way.
    dom::attr(&note, "aria-live", "polite");
    let whole = Uint8Array::new_with_length(got);
    let mut at = 0;
    for part in parts {
        whole.set(&part, at);
        at += part.length();
    }
    let options = Object::new();
    Reflect::set(&options, &"module_or_path".into(), &whole.buffer())?;
    JsFuture::from(module.init(&options)?).await?;
    size(page, 1.);
    let [upper, lower] = screens();
    let look = page.look.borrow().clone();
    let make: Function = Reflect::get(&module, &"Preview".into())?.dyn_into()?;
    let app: App = Reflect::construct(&make, &Array::of3(&upper, &lower, &prefs(&look).into()))?.unchecked_into();
    let arts: Array = pictures.await?.dyn_into()?;
    for ((name, _), art) in names.iter().zip(arts.iter()) {
        if let Ok(art) = art.dyn_into::<web_sys::HtmlImageElement>()
            && let Some(sheet) = drawn(&art)
            && let Some(data) = pixels(&sheet)
        {
            app.cover(name, sheet.width(), sheet.height(), data);
        }
    }
    for (name, top, bottom, shape) in ICONS {
        if let Some(data) = icon([top, bottom], shape) {
            app.cover(name, 384, 384, data);
        }
    }
    *page.live.borrow_mut() = Some(Live {
        app: app.clone(), module, time: 0., mine: false, script: VecDeque::new(), tour_end: 0., held: HashSet::new(), said: String::new(),
        audio: None, sound: false, buffers: HashMap::new(), ahead: 0.,
    });
    clock(page);
    let own = page.clone();
    dom::every(20000, move || clock(&own));
    app.reset(&prefs(&look), GAMES, 0.);
    app.frame(0.)?;
    let live: HtmlElement = dom::get("live");
    let own = page.clone();
    dom::on_resize(&live, move || size(&own, own.pace.borrow().detail[crate::pace::APP]));
    let own = page.clone();
    let watcher = dom::watch("0px", &[0.], move |_, seen, _| own.seen.set(seen));
    watcher.observe(&live);
    for screen in [&upper, &lower] {
        let own = page.clone();
        on(screen, "webglcontextlost", move |_: Event| fail(&own, &JsValue::NULL));
    }
    controls(page);
    let own = page.clone();
    dom::every(100, move || {
        if own.seen.get() && !own.paused.get() && !own.broken.get() && !dom::document().hidden()
            && let Some(live) = own.live.borrow_mut().as_mut()
        {
            live.music();
        }
    });
    dom::class(&live, "on", true);
    note.set_text_content(Some(if dom::says("(hover: hover)") {
        "This is the real app. Click it, or use your arrow keys."
    } else {
        "This is the real app. Tap a folder to open it."
    }));
    if let Some(live) = page.live.borrow_mut().as_mut() {
        start_over(page, live);
    }
    page.for_tests(&app);
    Ok(())
}

fn fail(page: &Page, error: &JsValue) {
    if !error.is_null() {
        dom::warn(error);
    }
    page.broken.set(true);
    let note: HtmlElement = dom::get("note");
    dom::attr(&note, "aria-live", "polite");
    dom::class(&dom::get::<HtmlElement>("live"), "on", false);
    note.set_text_content(Some("The live app can’t run in this browser. Scroll on to see it recorded."));
    for button in dom::all::<HtmlButtonElement>(".keys button") {
        button.set_disabled(true);
    }
}

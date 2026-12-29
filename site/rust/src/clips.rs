//! The recordings of the app. Both screens of a scene start together and stay together.

use crate::dom::{self, on};
use crate::games::file;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use web_sys::{Element, Event, HtmlElement, HtmlVideoElement};

struct Scene {
    el: HtmlElement,
    videos: Vec<HtmlVideoElement>,
    on: Cell<bool>,
    timer: Cell<i32>,
    share: Cell<f64>,
}

fn play(video: &HtmlVideoElement) {
    if let Ok(wait) = video.play() {
        // A browser may refuse, and then the still picture stays.
        let quiet = wasm_bindgen::closure::Closure::once(|_| {});
        let _ = wait.catch(&quiet);
        quiet.forget();
    }
}

impl Scene {
    fn load(&self) {
        for v in self.videos.iter().filter(|v| !v.has_attribute("src")) {
            v.set_preload("auto");
            v.set_src(&v.dataset_from());
        }
    }
    /// A video holds on to its decoder and its pictures until its address is gone. Phones have few of either.
    fn unload(&self) {
        for v in self.videos.iter().filter(|v| v.has_attribute("src")) {
            let _ = v.pause();
            let _ = v.remove_attribute("src");
            v.load();
        }
    }
    fn stop_timer(&self) {
        dom::window().clear_timeout_with_handle(self.timer.get());
    }
    /// Both screens begin together, once both have a picture. Some phones load nothing before play, so the wait has an end.
    fn start(self: &Rc<Self>) {
        self.stop_timer();
        self.load();
        for v in self.videos.iter().filter(|v| v.current_time() != 0.) {
            v.set_current_time(0.);
        }
        self.go(dom::now() + 1500.);
    }
    fn go(self: &Rc<Self>, end: f64) {
        if self.videos.iter().any(|v| v.ready_state() < 3 || v.seeking()) && dom::now() < end {
            let own = self.clone();
            self.timer.set(dom::after(50, move || own.go(end)));
        } else {
            self.videos.iter().for_each(play);
        }
    }
}

trait From {
    fn dataset_from(&self) -> String;
}
impl From for HtmlVideoElement {
    fn dataset_from(&self) -> String {
        self.get_attribute("data-from").unwrap_or_default()
    }
}

pub struct Clips {
    scenes: Vec<Rc<Scene>>,
    lite: bool,
    paused: Cell<bool>,
    watchers: RefCell<Vec<web_sys::IntersectionObserver>>,
}

impl Clips {
    pub fn new(lite: bool) -> Rc<Self> {
        let scenes = dom::all::<HtmlElement>("[data-clip]").into_iter().map(|el| Rc::new(Self::scene(el, lite))).collect();
        let clips = Rc::new(Self { scenes, lite, paused: Cell::new(false), watchers: RefCell::default() });
        for scene in &clips.scenes {
            clips.follow(scene);
        }
        clips.watch();
        clips
    }

    fn scene(el: HtmlElement, lite: bool) -> Scene {
        let name = el.get_attribute("data-clip").unwrap_or_default();
        let frame = el.query_selector(".tilt").ok().flatten().expect("a frame for a recording");
        let sides: &[&str] = if frame.class_list().contains("duo") { &["upper", "lower"] } else { &["upper"] };
        let videos = sides.iter().map(|side| {
            let slab: Element = dom::make("div", &format!("slab {side}"));
            let glass: Element = dom::make("div", "glass");
            let video: HtmlVideoElement = dom::make("video", "");
            video.set_muted(true);
            let _ = js_sys::Reflect::set(&video, &"playsInline".into(), &true.into());
            video.set_preload("none");
            dom::attr(&video, "data-still", &file(&format!("phone/{name}-{side}.webp")));
            dom::attr(&video, "data-from", &file(&format!("{}/{name}-{side}.mp4", if lite { "phone" } else { "clips" })));
            dom::attr(&video, "aria-hidden", "true");
            video.set_tab_index(-1);
            let _ = glass.append_child(&video);
            let _ = slab.append_child(&glass);
            let _ = frame.append_child(&slab);
            video
        }).collect();
        Scene { el, videos, on: Cell::new(false), timer: Cell::new(0), share: Cell::new(0.) }
    }

    fn follow(self: &Rc<Self>, scene: &Rc<Scene>) {
        // The lower screen runs a little faster or slower when it is not where the upper one is.
        if let [upper, lower] = &scene.videos[..] {
            let (upper, own) = (upper.clone(), lower.clone());
            on(lower, "timeupdate", move |_: Event| {
                let behind = if upper.ended() { 0. } else { upper.current_time() - own.current_time() };
                own.set_playback_rate(if behind.abs() < 0.06 { 1. } else { (1. + behind).clamp(0.5, 2.) });
            });
        }
        let (own, again) = (self.clone(), scene.clone());
        on(&scene.videos[0], "ended", move |_: Event| {
            let (own, next) = (own.clone(), again.clone());
            again.timer.set(dom::after(900, move || {
                if next.on.get() && !own.paused.get() {
                    next.start();
                }
            }));
        });
        for v in &scene.videos {
            let own = v.clone();
            // With less movement one still picture is enough.
            on(v, "loadedmetadata", move |_: Event| {
                if dom::calm() {
                    own.set_current_time(2.4);
                }
            });
        }
    }

    fn find(&self, el: &Element) -> Option<&Rc<Scene>> {
        self.scenes.iter().find(|s| s.el.is_same_node(Some(el)))
    }

    fn watch(self: &Rc<Self>) {
        let own = self.clone();
        // The still pictures come a little before the recordings.
        let soon = dom::watch("200%", &[0.], move |el, seen, _| {
            if let Some(scene) = own.find(&el).filter(|_| seen) {
                for v in scene.videos.iter().filter(|v| v.poster().is_empty()) {
                    v.set_poster(&v.get_attribute("data-still").unwrap_or_default());
                }
            }
        });
        let own = self.clone();
        let near = dom::watch(if self.lite { "35%" } else { "100%" }, &[0.], move |el, seen, _| {
            if let Some(scene) = own.find(&el) {
                if seen { scene.load() } else { scene.unload() }
            }
        });
        let own = self.clone();
        let view = dom::watch("0px", &[0., 0.3, 0.5, 0.7, 0.9], move |el, _, share| {
            if let Some(scene) = own.find(&el) {
                scene.share.set(share);
                if share >= 0.3 {
                    dom::class(&el, "seen", true);
                }
            }
            own.choose();
        });
        for scene in &self.scenes {
            for watcher in [&soon, &near, &view] {
                watcher.observe(&scene.el);
            }
        }
        self.watchers.borrow_mut().extend([soon, near, view]);
    }

    /// Plays what is in view. Phones play only the scene that shows the most.
    fn choose(&self) {
        let most = self.scenes.iter().map(|s| s.share.get()).fold(0., f64::max);
        let mut chosen = false;
        for scene in &self.scenes {
            let share = scene.share.get();
            let now = share >= 0.3 && (!self.lite || share == most && !chosen);
            chosen |= now;
            if scene.on.replace(now) == now {
                continue;
            }
            if !now {
                scene.stop_timer();
                scene.videos.iter().for_each(|v| drop(v.pause()));
            } else if !self.paused.get() && !dom::calm() {
                scene.start();
            }
        }
    }

    pub fn pause(&self, on: bool) {
        self.paused.set(on);
        for scene in &self.scenes {
            scene.stop_timer();
            for v in &scene.videos {
                if on {
                    let _ = v.pause();
                } else if scene.on.get() && !dom::calm() {
                    play(v);
                }
            }
        }
    }
}

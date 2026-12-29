//! Short names for what the browser offers.

use js_sys::{Array, Function};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::convert::FromWasmAbi;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{AddEventListenerOptions, Document, Element, EventTarget, HtmlElement, Window};

pub fn window() -> Window {
    web_sys::window().expect("a page")
}
pub fn document() -> Document {
    window().document().expect("a page")
}
pub fn root() -> HtmlElement {
    document().document_element().expect("a page").unchecked_into()
}
/// Milliseconds since the page began to load.
pub fn now() -> f64 {
    window().performance().map_or(0., |p| p.now())
}

/// An element of the page that is known to be there.
pub fn get<T: JsCast>(id: &str) -> T {
    document().get_element_by_id(id).unwrap_or_else(|| panic!("no #{id}")).unchecked_into()
}
pub fn all<T: JsCast>(selector: &str) -> Vec<T> {
    list(document().query_selector_all(selector).ok())
}
pub fn within<T: JsCast>(el: &Element, selector: &str) -> Vec<T> {
    list(el.query_selector_all(selector).ok())
}
fn list<T: JsCast>(nodes: Option<web_sys::NodeList>) -> Vec<T> {
    nodes.map_or_else(Vec::new, |n| (0..n.length()).filter_map(|i| n.item(i)).map(JsCast::unchecked_into).collect())
}
pub fn make<T: JsCast>(tag: &str, class: &str) -> T {
    let el = document().create_element(tag).expect("a known tag");
    if !class.is_empty() {
        el.set_class_name(class);
    }
    el.unchecked_into()
}

/// Calls `run` for every event, for as long as the page lives.
pub fn on<E: FromWasmAbi + 'static>(target: &EventTarget, kind: &str, run: impl FnMut(E) + 'static) {
    let run = Closure::<dyn FnMut(E)>::new(run).into_js_value();
    let _ = target.add_event_listener_with_callback(kind, run.unchecked_ref());
}
/// The same for events that must never hold up scrolling.
pub fn on_passive(target: &EventTarget, kind: &str, mut run: impl FnMut() + 'static) {
    let run = Closure::<dyn FnMut()>::new(move || run()).into_js_value();
    let options = AddEventListenerOptions::new();
    options.set_passive(true);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(kind, run.unchecked_ref(), &options);
}

/// Runs once after some milliseconds. The number can stop it.
pub fn after(ms: i32, run: impl FnOnce() + 'static) -> i32 {
    let run: Function = Closure::once_into_js(run).unchecked_into();
    window().set_timeout_with_callback_and_timeout_and_arguments_0(&run, ms).unwrap_or(0)
}
pub fn every(ms: i32, run: impl FnMut() + 'static) {
    let run = Closure::<dyn FnMut()>::new(run).into_js_value();
    let _ = window().set_interval_with_callback_and_timeout_and_arguments_0(run.unchecked_ref(), ms);
}
pub fn next_frame(run: impl FnOnce(f64) + 'static) {
    let run: Function = Closure::once_into_js(run).unchecked_into();
    let _ = window().request_animation_frame(&run);
}

pub fn says(query: &str) -> bool {
    window().match_media(query).ok().flatten().is_some_and(|m| m.matches())
}
/// Whether the visitor asked for less movement.
pub fn calm() -> bool {
    says("(prefers-reduced-motion: reduce)")
}

pub fn style(el: &Element, name: &str, value: &str) {
    let _ = el.unchecked_ref::<HtmlElement>().style().set_property(name, value);
}
pub fn attr(el: &Element, name: &str, value: &str) {
    let _ = el.set_attribute(name, value);
}
pub fn class(el: &Element, name: &str, on: bool) {
    let _ = el.class_list().toggle_with_force(name, on);
}
pub fn inner_height() -> f64 {
    window().inner_height().ok().and_then(|h| h.as_f64()).unwrap_or(0.)
}
pub fn warn(what: &JsValue) {
    web_sys::console::warn_1(what);
}

/// Watches elements come into view and leave it, within `margin` around the view.
pub fn watch(margin: &str, steps: &[f64], mut run: impl FnMut(Element, bool, f64) + 'static) -> web_sys::IntersectionObserver {
    let run = Closure::<dyn FnMut(Array)>::new(move |seen: Array| {
        for one in seen.iter() {
            let one: web_sys::IntersectionObserverEntry = one.unchecked_into();
            run(one.target(), one.is_intersecting(), one.intersection_ratio());
        }
    }).into_js_value();
    let options = web_sys::IntersectionObserverInit::new();
    options.set_root_margin(margin);
    options.set_threshold(&steps.iter().map(|x| JsValue::from(*x)).collect::<Array>());
    web_sys::IntersectionObserver::new_with_options(run.unchecked_ref(), &options).expect("an observer")
}
pub fn on_resize(el: &Element, run: impl FnMut() + 'static) {
    let run = Closure::<dyn FnMut()>::new(run).into_js_value();
    if let Ok(observer) = web_sys::ResizeObserver::new(run.unchecked_ref()) {
        observer.observe(el);
    }
}

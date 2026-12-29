//! The games in the pictures. Their names, covers and stills belong to their owners.

use crate::dom;
use std::cell::RefCell;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, HtmlImageElement};

pub const GAMES: usize = 12;
/// These two have no title screen and no moment of play.
const NO_STILLS: [usize; 2] = [1, 7];

thread_local! {
    /// The folder of the site, and the mark that makes browsers load new files.
    static HERE: RefCell<(String, String)> = RefCell::default();
}
pub fn settle(folder: &str, version: &str) {
    HERE.with(|here| *here.borrow_mut() = (folder.into(), version.into()));
}
/// The address of a file of this site.
pub fn file(name: &str) -> String {
    HERE.with(|here| {
        let (folder, version) = &*here.borrow();
        format!("{folder}{name}?v={version}")
    })
}

/// Loads one picture, such as "4" for a cover or "4-1" for a still.
pub async fn picture(name: &str) -> Result<HtmlImageElement, JsValue> {
    let image: HtmlImageElement = dom::make("img", "");
    image.set_src(&file(&format!("games/{name}.webp")));
    JsFuture::from(image.decode()).await?;
    Ok(image)
}

/// What the app calls each picture, and its file.
pub fn names() -> Vec<(String, String)> {
    let covers = (0..GAMES).map(|i| (format!("cover:{i}"), i.to_string()));
    let stills = (0..GAMES).filter(|i| !NO_STILLS.contains(i)).flat_map(|i| [1, 2].map(|n| (format!("cover:{i}:{n}"), format!("{i}-{n}"))));
    covers.chain(stills).collect()
}

/// The pixels of a sheet, as the app wants them.
pub fn pixels(sheet: &HtmlCanvasElement) -> Option<Vec<u8>> {
    let pen = crate::folders::pen(sheet)?;
    Some(pen.get_image_data(0., 0., sheet.width().into(), sheet.height().into()).ok()?.data().0)
}

pub fn drawn(art: &HtmlImageElement) -> Option<HtmlCanvasElement> {
    let sheet: HtmlCanvasElement = dom::make("canvas", "");
    sheet.set_width(art.natural_width());
    sheet.set_height(art.natural_height());
    crate::folders::pen(&sheet)?.draw_image_with_html_image_element(art, 0., 0.).ok()?;
    Some(sheet)
}

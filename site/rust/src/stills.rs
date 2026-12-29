//! Draws the still pictures in worlds/, for tools/stills.js.

use crate::{folders, games, land};
use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::HtmlCanvasElement;

#[wasm_bindgen]
pub async fn still(kind: String, number: usize, name: String, size: u32, folder: String, version: String) -> Result<HtmlCanvasElement, String> {
    games::settle(&folder, &version);
    match kind.as_str() {
        "world" => land::still(&name, size, number),
        "folder" => folders::still_folder(number, size).await,
        _ => folders::still_block(number),
    }
}

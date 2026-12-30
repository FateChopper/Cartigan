//! The code of the Cartigan website. The page itself is HTML and CSS, and a few lines of JavaScript load this.

#[cfg(feature = "page")]
pub mod math;
#[cfg(feature = "page")]
pub mod pace;
#[cfg(feature = "page")]
pub mod shape;
#[cfg(feature = "page")]
pub mod swing;

#[cfg(target_arch = "wasm32")]
#[cfg_attr(feature = "progress", allow(dead_code))]
mod dom;
#[cfg(all(target_arch = "wasm32", feature = "progress"))]
mod progress;

#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod clips;
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod folders;
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod games;
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod gl;
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod icons;
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod land;
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod live;
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod page;
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod stills;

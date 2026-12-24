//! Both Cartigan screens: state, input, layout and 3D scenes.
//!
//! [`App`] holds everything the two screens share. Each screen owns a [`Painter`], which turns the
//! state into sprites and models that any GPU backend can draw. Nothing here touches the platform.

pub mod app;
pub mod art;
pub mod audio;
mod draw;
pub mod geometry;
mod layout;
pub mod media;
pub mod mesh;
pub mod paint;
pub mod prefs;
mod stage;
pub mod text;
pub mod theme;
pub mod tween;

pub use app::{App, AppEntry, Button, Effect, Screen, Touch};
pub use paint::Painter;

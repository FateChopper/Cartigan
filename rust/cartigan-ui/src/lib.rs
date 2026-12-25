//! Both Cartigan screens: state, input, layout and scenes.
//!
//! [`App`] holds everything the two screens share. Each screen owns a [`Painter`], which turns the
//! state into sprites and planes that any GPU backend can draw. Nothing here touches the platform.

pub mod app;
pub mod art;
pub mod audio;
pub mod avatar;
mod diary;
mod draw;
pub mod geometry;
mod home;
pub mod kinds;
mod layout;
pub mod media;
pub mod music;
pub mod pace;
pub mod paint;
pub mod passage;
pub mod prefs;
pub mod profile;
pub mod room;
mod rooms;
pub mod scene;
mod sheets;
pub mod skin;
// Generated, and not every piece has a use yet.
#[allow(dead_code, clippy::approx_constant)]
mod skin_data;
mod stage;
pub mod text;
pub mod theme;
pub mod trophies;
pub mod tween;
pub mod wave;

pub use app::{App, AppEntry, Button, Effect, Screen, Touch};
pub use paint::Painter;

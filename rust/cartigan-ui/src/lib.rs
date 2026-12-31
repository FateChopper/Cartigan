//! Both Cartigan screens: state, input, layout and scenes.
//!
//! [`App`] holds everything the two screens share. Each screen owns a [`Painter`], which turns the
//! state into sprites and planes that any GPU backend can draw. Nothing here touches the platform.

pub mod about;
mod alone;
pub mod app;
pub mod art;
pub mod audio;
pub mod avatar;
pub mod ayn;
mod band;
mod beside;
mod book;
mod cabinet;
mod cards;
pub mod charge;
pub mod clocks;
mod companion;
pub mod details;
mod developer;
mod diary;
pub mod discord;
mod draw;
mod dress;
mod dsp;
mod entry;
pub mod finds;
pub mod fit;
mod follow;
pub mod gallery;
pub mod geometry;
pub mod guest;
pub mod guestbook;
mod guide;
pub mod haptics;
mod home;
mod hub;
mod instruments;
pub mod issue;
pub mod kinds;
mod layout;
mod lively;
mod loading;
mod looks;
pub(crate) mod machines;
mod maker;
pub mod media;
pub mod mixer;
pub mod music;
pub mod notices;
pub mod outfit;
pub mod over;
pub mod pace;
pub mod paint;
pub mod paper;
mod papercraft;
pub mod passage;
mod plaza;
pub mod power;
pub mod prefs;
pub mod profile;
mod quick;
pub(crate) mod regrid;
pub mod replica;
pub mod rest;
mod rocker;
pub mod room;
mod rooms;
mod saver;
pub mod scene;
mod scores;
mod sheets;
mod shelf;
pub mod skin;
pub mod speaker;
pub mod suspend;
// Generated, and not every piece has a use yet.
#[allow(dead_code, clippy::approx_constant)]
mod skin_data;
mod sleeves;
pub mod songs;
mod sources;
mod spin;
mod stage;
mod stamps;
pub mod steam;
mod store;
mod strikes;
mod style;
pub mod surf;
pub mod text;
pub mod theme;
pub mod thor;
pub mod tones;
mod tray;
pub mod trophies;
pub mod tween;
pub mod typing;
mod update;
mod water;
pub mod widgets;

pub use app::{App, AppEntry, Button, Effect, Screen, Touch};
pub use paint::Painter;

/// The version that this is part of, from `build.sh`.
pub const VERSION: Option<&str> = option_env!("VERSION_NAME");

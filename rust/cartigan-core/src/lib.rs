//! Library logic for Cartigan, independent of Android and of any user interface.
//!
//! Nothing here opens a path or URI taken from an imported file. Callers pass in the documents
//! they already enumerated, and every imported file is size limited before it is parsed.

pub mod albums;
pub mod book;
mod collections;
pub mod companion;
pub mod covers;
pub mod fingerprint;
pub mod game;
pub mod health;
pub mod live;
pub mod offline_catalog;
pub mod scan;
pub mod scrape;
pub mod systems;
mod text;
pub mod titles;
pub mod user_systems;
pub mod words;

use std::io::{self, Read};

/// Opens a document that the platform already enumerated.
pub type Open<'a> = dyn Fn(&str) -> io::Result<Box<dyn Read>> + 'a;

/// The user cancelled the scan or switched profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("cancelled")
    }
}

impl std::error::Error for Cancelled {}

fn check(cancelled: &dyn Fn() -> bool) -> Result<(), Cancelled> {
    if cancelled() { Err(Cancelled) } else { Ok(()) }
}

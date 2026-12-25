//! Connects the Android activity to the shared Rust code.
//!
//! Java owns the windows, the folder permissions and the intents. Everything else is Rust. The
//! functions here are the whole surface between the two, declared in `Native.java`.

pub mod files;
pub mod tree;
pub mod trial;

#[cfg(target_os = "android")]
mod bridge;

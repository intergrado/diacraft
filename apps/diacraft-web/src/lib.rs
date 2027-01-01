//! The parts of DiaCraft's web build that do not need a browser, and the browser shell that does.
//!
//! Each part decides what it can without a browser and builds for every target, so the tests run it on the desktop: [`files`], [`assets`],
//! [`stencils`], [`my_shapes`], [`prefs`], [`browser_store`], [`recovery_store`], [`canvas_size`], [`clipboard`], [`scroll_lock`], [`stopped`] and [`page`]. Each has a `web` module, on
//! `wasm32` only, that meets the browser. [`page::new_app`] is the one place the shell makes the window, and the shell itself (`start`,
//! `wasm32` only) is what `cargo xtask wasm` compiles.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss, reason = "pixel sizes are clamped and reported byte counts are bounded")]

pub mod assets;
pub mod browser_store;
pub mod canvas_size;
pub mod clipboard;
pub mod files;
pub mod my_shapes;
pub mod page;
pub mod prefs;
pub mod recovery_store;
pub mod scroll_lock;
pub mod stencils;
pub mod stopped;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
mod web_touch;

#[cfg(target_arch = "wasm32")]
pub use web::start;

#[cfg(kani)]
#[path = "../../../kani-tests/apps/diacraft-web/src/lib/kani_proofs.rs"]
mod kani_proofs;

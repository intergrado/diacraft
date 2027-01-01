//! The DiaCraft desktop app, as a library so its parts can be tested without a window.
//!
//! The start: [`args`], [`logging`], [`sentinel`], [`startup`] and, on Windows and Linux, `single_instance`, which gives a file to the window that runs. The window's graphics: [`graphics`], the tries of [`fallback`], the
//! [`marker`] of tests that never returned, and [`failure`] when every try fails. The desktop's services the window uses: [`control_server`],
//! [`dialogs`], [`less_movement`], [`open_file`], [`open_link`], [`printing`], [`scroll_lock`], [`system_answers`], [`system_bin`] and [`system_clipboard`], and, on the Mac, [`mac_defaults`], which keeps the app's preference store
//! as a run with settings of its own found it.
//!
//! `main.rs` wires them to `eframe`: it starts the logger, reads the command line, starts the control server if asked, and opens the window
//! of `diacraft-ui-egui`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod args;
pub mod control_server;
pub mod dialogs;
pub mod edit_menu;
pub mod failure;
pub mod fallback;
pub mod graphics;
pub mod less_movement;
pub mod logging;
pub mod mac_defaults;
pub mod marker;
pub mod open_file;
pub mod open_link;
pub mod printing;
pub mod scroll_lock;
pub mod sentinel;
#[cfg(not(target_os = "macos"))]
pub mod single_instance;
pub mod startup;
pub mod system_answers;
#[cfg(not(target_arch = "wasm32"))]
pub mod system_bin;
pub mod system_clipboard;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/apps/diacraft/test_support.rs"]
pub mod test_support;

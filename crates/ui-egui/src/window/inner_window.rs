//! A window that floats over the drawing: where it stands, how its title moves it, and the frame that draws it.
//!
//! The Shapes window and every task pane but Help share this one frame. [`Place`] holds a window's corner and size and keeps it whole inside the program's
//! window; [`Floats`] holds the windows that float and where each last stood; [`show`] draws the window over the drawing, with edges that size it. A drag of a title is
//! `panes/dock/title_drag.rs`. A new kind of window is a variant of [`Window`] with its word, title and least size, drawn by `float_frame`.
//! A floating window that is let go beyond the edge of the program's window stands outside it, in a window of the system (`outside.rs`).

mod frame;
mod glue;
pub(crate) mod outside;
mod place;
mod windows;

pub use place::{Edges, Place};
pub use windows::{Floats, Window};

pub(crate) use frame::show;
pub(crate) use glue::FloatAsk;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/inner_window/tests.rs"]
mod tests;

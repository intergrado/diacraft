//! A floating window that has left the program's window: a window of the system beside it, on another screen too, with the same pane in it.
//!
//! [`Stand`] is where such a window stands on the desktop, [`Desk`] turns points of a window into places on the desktop and back, and [`Screens`] says where there are screens.
//! `frame` shows the window, `pass` draws what is in it and follows it when the system moves it, `leave` takes a window out and brings it back, and `keyboard` shares the keys
//! and the focus with the program's window. The window is drawn inside the program's own frame, so the pane keeps its state, its names and its commands.

mod channel;
mod desk;
mod frame;
mod given;
mod ground;
mod hand;
mod handed;
mod holder;
mod keyboard;
mod leave;
mod pass;
mod pointer;
mod screens;
mod stand;
mod state;

pub(crate) use stand::Stand;
pub(crate) use state::OutsideState;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/inner_window/outside/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/inner_window/outside/seams.rs"]
mod seams;

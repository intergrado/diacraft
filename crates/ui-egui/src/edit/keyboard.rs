//! The keyboard on the drawing: the keys that act on the selection (the arrows on guides selected alone, `guide_keys.rs`), and the menu that
//! Shift+F10 and the Menu key open, and Tab and Enter from shape to shape (`shape_focus.rs`).

mod guide_keys;
pub(crate) mod keyboard_menu;
pub(super) mod keys;
pub(super) mod shape_focus;

use egui::{Context, Event};

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The keys of the drawing that are read before egui reads them: the vertex editor's, then the walk from shape to shape (`shape_focus.rs`).
    pub(crate) fn keyboard_input(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        self.points_input(ctx, events);
        self.shape_focus_input(ctx, events);
    }
}

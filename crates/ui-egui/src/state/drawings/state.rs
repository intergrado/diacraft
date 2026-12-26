//! What the window's state says of the open drawings.

use serde_json::{Value, json};

use super::id::DrawingId;
use super::tab::{Tab, tabs};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The window's `drawings` for `window.state`: the one in front, and each in the order of the row with its name, whether it has changes that are not saved, and its views.
    pub(crate) fn drawings_state(&self) -> Value {
        let list: Vec<Value> = self.drawings.order().ids().iter().map(|id| self.listed_drawing(*id)).collect();
        json!({"active": self.drawings.front().map(|id| id.0.get()), "list": list})
    }

    /// One drawing of the state. The name and the changes are the drawing's own, whichever of its documents is active: a master window has neither. A save that the browser has not taken is no save.
    fn listed_drawing(&self, id: DrawingId) -> Value {
        let (title, unsaved) = match self.drawings.parked(id) {
            Some(parked) => (parked.name(), parked.is_unsaved()),
            None => (self.drawing_name(), self.session.drawing_is_dirty() || self.save_is_not_handed_over()),
        };
        json!({"drawing": id.0.get(), "title": title, "unsaved": unsaved, "views": self.views_of(id)})
    }

    /// The ids of the views of the drawing `id`, in the order they were opened.
    fn views_of(&self, id: DrawingId) -> Vec<u32> {
        let ui = self.drawings.parked(id).map_or(&self.ui, |parked| &*parked.ui);
        ui.drawing_views.ids().collect()
    }

    /// Whether the key of the command `id` closes the tab in front: the desktop's close key does, and Ctrl+W (Command+W) in a page of a browser when the row has several
    /// tabs. With one tab the browser version's key closes the page's window (`app.closeWindow`), as the page's own Ctrl+W did.
    pub(crate) fn key_closes_a_tab(&self, id: &str) -> bool {
        id == "window.closeView" || (id == "app.closeWindow" && self.all_tabs().len() > 1)
    }

    /// The windows of every drawing, in the order of the row.
    pub(crate) fn all_tabs(&self) -> Vec<Tab> {
        let order = self.drawings.order();
        let windows: Vec<Tab> =
            order.ids().iter().flat_map(|drawing| self.views_of(*drawing).into_iter().map(|view| Tab { drawing: *drawing, view })).collect();
        tabs(order, &windows)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/state/tests.rs"]
mod tests;

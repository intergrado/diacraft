//! The rows of the Switch Windows menu, which the ribbon and the status bar both list: one for each window of each drawing in the order of the row of tabs, the one in front ticked.

use super::{DiacraftApp, ViewId};

/// A row of the menu.
pub(crate) struct Row {
    pub id: ViewId,
    /// The window's name: the drawing's name, with the folder that tells it apart and the number of the window where needed.
    pub title: String,
    /// The view is in front.
    pub active: bool,
}

impl DiacraftApp {
    /// The rows of the menu: every window of every drawing, in the order of the row of tabs.
    pub(crate) fn view_rows(&self) -> Vec<Row> {
        let active = self.ui.drawing_views.active();
        self.window_names()
            .into_iter()
            .map(|window| Row { id: window.tab.view, title: format!("{}{}", window.name, window.suffix), active: window.tab.view == active })
            .collect()
    }

    /// Brings the view `id` of a row to the front, and says in the status bar why it could not be.
    pub(crate) fn show_view_of_row(&mut self, id: ViewId) {
        if let Err(error) = self.execute("window.showView", &serde_json::json!({"view": id})) {
            self.say_failure(&error);
        }
    }
}

//! Where the words selected in the open box stand on the screen, as its last frame laid them out: what the mini toolbar keeps off (`ribbon/mini_toolbar/selection.rs`).

use egui::Rect;
use egui::text::CCursor;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The rows of the open box that hold the characters selected, as one rectangle on the screen, from the first selected character's side to the last's. `None` with nothing
    /// selected or no drawn box.
    pub(crate) fn box_selected_rows(&self) -> Option<Rect> {
        let editing = self.ui.edit.text.as_ref()?;
        let (from, to) = editing.selection.filter(|(from, to)| from < to)?;
        let shown = editing.shown.as_ref()?;
        let first = shown.galley.pos_from_cursor(CCursor::new(from));
        let last = shown.galley.pos_from_cursor(CCursor::new(to));
        Some(first.union(last).translate(shown.at.to_vec2())).filter(|rows| rows.is_finite())
    }
}

//! Opening the words of the shape selected from the keyboard: F2, and a character typed on it.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Opens the box on the text of the shape selected, for F2 or a character typed on it; **with several selected it is the first's**, and the
    /// others stay as they are and leave the selection, as a double click has it. A first shape that may not be edited says why and nothing opens: the selection
    /// stays, and the second is not tried. `typed` is only a sign that the box is opened by typing: the box sees the same key event this frame and takes it.
    pub(in crate::edit) fn edit_selected_text(&mut self, typed: Option<String>) {
        let Some(page) = self.current_page() else { return };
        let Some(&first) = self.ui.edit.selection.first() else { return };
        let several = self.ui.edit.selection.len() > 1;
        self.start_text(page, first);
        // No box is open when the words may not be edited.
        let Some(editing) = self.ui.edit.text.as_mut() else { return };
        editing.armed = typed.is_some();
        if several {
            self.set_selection(page, vec![first]);
        }
    }
}

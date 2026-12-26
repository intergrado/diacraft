//! The name of the handle that sizes a docked panel, in the language of the window.

use egui::Ui;

/// Names the handle at the edge of the panel `panel` that was just shown in `ui`, for assistive technology. egui makes it and calls each one "Resize panel", in English in every
/// language and with nothing that tells one from another. Does nothing where there is no handle, or while no assistive technology asked for the tree.
pub(crate) fn name_resize_handle(ui: &Ui, panel: &str, words: &str) {
    // The id egui gives the handle: of the panel in the part of the window it is shown in.
    let handle = ui.scope_id().with(panel).with("__resize");
    if ui.ctx().has_accesskit_node(handle) {
        ui.ctx().accesskit_node_builder(handle, |node| node.set_label(words));
    }
}

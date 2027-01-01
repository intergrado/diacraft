//! What the tests of the layer dialogs read and set in the open drafts, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The text OK was refused with, while a layers dialog is open: the New Layer dialog's when it is on view.
    pub fn layers_dialog_error(&self) -> Option<&str> {
        if let Some(new) = self.new_layer() {
            return new.error.as_deref();
        }
        self.ui
            .layers
            .properties
            .as_ref()
            .and_then(|d| d.error.as_deref())
            .or_else(|| self.ui.layers.assign.as_ref().and_then(|d| d.error.as_deref()))
    }

    /// Sets the box `column` (`visible` or `active`) of row `at` of the Layer Properties draft, as a press of it does. The list lays out the rows in
    /// view alone, so a test cannot press the boxes of hundreds of layers.
    pub fn set_layer_draft_box(&mut self, at: usize, column: &str, on: bool) {
        let Some(row) = self.ui.layers.properties.as_mut().and_then(|d| d.rows.get_mut(at)) else { return };
        match column {
            "visible" => row.visible = on,
            "active" => row.active = on,
            _ => {}
        }
    }

    /// Makes a layer of each name in the open Assign to Layer draft, as New... does.
    pub fn add_layers_in_assign_draft(&mut self, names: &[String]) {
        if let Some(d) = self.ui.layers.assign.as_mut() {
            for name in names {
                d.add(name.clone(), false);
            }
        }
    }
}

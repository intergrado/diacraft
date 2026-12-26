//! Asking for the name of a file that a save writes: the desktop's dialog, or the page's.

use diacraft_i18n::tl;
use egui::Context;

use crate::app::DiacraftApp;
use crate::files::file_dialog::FileDialog;
use crate::files::save_kinds::SaveRequest;
use crate::host::file_host::Purpose;

impl DiacraftApp {
    /// Save As for a save that something waits on, as a close does. When nothing could ask for the name, no answer comes, and nothing waits any more. The window's own card for a name is a dialog as
    /// any other: its answer is waited for.
    pub(crate) fn save_as_waited_on(&mut self, ctx: &Context) {
        self.save_as(ctx);
        if !self.save_dialog_open() && !self.name_card_for(Purpose::Save) {
            self.saving.after = None;
        }
    }

    /// Whether there is a way to ask for the name of a file to save: a dialog of the desktop's, or the page's.
    pub(crate) fn can_choose_a_file(&self) -> bool {
        self.saving.picker.is_some() || self.has_file_host()
    }

    /// Asks for the file a save writes: the desktop's dialog on a thread of its own, or, with a host (the browser), the page's dialog or the window's own card (`file_host.rs`).
    pub(super) fn choose_file_to_save(&mut self, ctx: &Context, request: SaveRequest, purpose: Purpose) {
        self.saving.suggested.clone_from(&request.name);
        if self.has_file_host() {
            if let Some(chooser) = self.ask_for_name(ctx, purpose, request) {
                self.saving.pick = Some(chooser);
            }
            return;
        }
        let Some(picker) = self.saving.picker.clone() else {
            self.set_notice(tl!("Saving to a new file needs a file dialog, which this build does not have."));
            return;
        };
        match self.start_chooser(ctx, FileDialog::Save, "diacraft-save-dialog", move || picker(request)) {
            Ok(chooser) => self.saving.pick = Some(chooser.of_purpose(purpose)),
            Err(words) => self.set_notice(&words),
        }
    }
}

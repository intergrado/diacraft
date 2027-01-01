//! The group of the Save page of the Options dialog for exported pictures: the box "Open a picture after exporting it" (`window.openExported`). The desktop program alone has it, as
//! only it can start a program. OK sends the command when the box was changed.

use diacraft_i18n::{n_, text};
use egui::{RichText, Ui};
use serde_json::json;

use super::{OptionsDialog, check_row_width, row};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::text_width;

/// The name of the group.
// i18n: A group of the Save page of Options: what happens to a picture that is exported.
const GROUP: &str = n_!("Exported pictures");

/// The words of the check box.
// i18n: A check box of Options, Save: after an export to a picture file, the system's program for its type opens it.
const CAPTION: &str = n_!("Open a picture after exporting it");

/// What the box shows, and what the window had when the dialog opened.
pub(super) struct ExportedDraft {
    /// The window can open a picture it wrote: without that (the browser) there is no box.
    offered: bool,
    start: bool,
    open: bool,
}

impl ExportedDraft {
    pub(super) fn of(offered: bool, open: bool) -> ExportedDraft {
        ExportedDraft { offered, start: open, open }
    }
}

impl DiacraftApp {
    /// What OK does with the box: the value to send when it changed.
    pub(super) fn exported_choice(&self) -> Option<bool> {
        let draft = &self.ui.options_dialog.as_ref()?.exported;
        (draft.open != draft.start).then_some(draft.open)
    }

    /// Sends what OK chose of the box: one `window.openExported` when it changed.
    pub(super) fn send_exported_choice(&mut self, choice: Option<bool>) {
        if let Some(on) = choice
            && let Err(error) = self.execute("window.openExported", &json!({"on": on}))
        {
            self.say_failure(&error);
        }
    }
}

/// The group on the Save page, under the recovery copies.
pub(super) fn exported_group(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let draft = &mut dialog.exported;
    if !draft.offered {
        return;
    }
    ui.add_space(8.0);
    ui.label(RichText::new(text(GROUP)).font(theme::font(size::LABEL)).color(t.text_dim));
    let caption = text(CAPTION);
    let width = 26.0 + text_width(ui, caption, &theme::font(size::LABEL));
    if check_row_width(ui, t, row(caption, draft.open, true, "options.openExported".to_owned(), ""), width, seen) {
        draft.open = !draft.open;
    }
}

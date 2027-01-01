//! The box Enable transitions of the Advanced page (`window.transitions`).

use diacraft_i18n::tl;
use egui::{Rect, Ui};
use serde_json::{Value, json};

use super::{check_row, row, row_note};
use crate::app::DiacraftApp;
use crate::window::theme::Tokens;

/// The box Enable transitions: as the dialog opened with it, and as it shows it now.
pub(super) struct TransitionsDraft {
    start: bool,
    now: bool,
}

impl TransitionsDraft {
    pub(super) fn of(app: &DiacraftApp) -> TransitionsDraft {
        TransitionsDraft { start: app.transitions(), now: app.transitions() }
    }

    pub(super) fn draw(&mut self, ui: &mut Ui, t: &Tokens, seen: &mut Vec<(String, Rect, bool)>) {
        if check_row(ui, t, row(tl!("Enable transitions"), self.now, true, "options.transitions".to_owned(), ""), seen) {
            self.now = !self.now;
        }
        // i18n: The note under "Enable transitions". Pan & Zoom is the pane of that name. "Your system" is the operating system, whose accessibility settings can ask programs for less movement.
        let note = tl!("Shapes glide when a layout moves them, and so does the view from Pan & Zoom, unless your system asks for less motion.");
        row_note(ui, t, note, "transitions", seen);
    }

    /// The window command OK sends, if the box was changed.
    pub(super) fn change(&self) -> Option<(&'static str, Value)> {
        (self.now != self.start).then(|| ("window.transitions", json!({ "on": self.now })))
    }
}

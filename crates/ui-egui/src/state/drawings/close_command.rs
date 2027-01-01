//! `window.closeDrawing {drawing?, discard?}`: a program closes a drawing.

use diacraft_engine::{EngineError, Result};
use serde_json::{Map, Value};

use super::id::DrawingId;
use crate::app::DiacraftApp;
use crate::commands::{bad, flag, optional_whole};
use crate::files::save::Then;
use crate::files::save::close::Subject;
use crate::files::save::job::save_under_way;

/// The command's id.
const ID: &str = "window.closeDrawing";

impl DiacraftApp {
    /// Closes the drawing named, or the one in front. A program is asked nothing: changes that are not saved are refused in words, unless `discard` is true.
    pub(crate) fn close_drawing_command(&mut self, params: &Map<String, Value>) -> Result<()> {
        let refused = |reason: String| EngineError::Disabled { cmd: ID.to_owned(), reason };
        let discard = flag(ID, params, "discard")?.unwrap_or(false);
        let id = match optional_whole(ID, params, "drawing")? {
            Some(number) => self.drawing_numbered(number).ok_or_else(|| bad(ID, no_such_drawing(number)))?,
            None => self.drawings.front().ok_or_else(|| refused("no document open".to_owned()))?,
        };
        // The place of the last drawing that was closed is in the row, with no document.
        if self.drawings.front() == Some(id) {
            self.close_drawing_verdict().map_err(refused)?;
        }
        self.switch_verdict().map_err(refused)?;
        if self.is_saving(id) {
            return Err(refused(save_under_way()));
        }
        // No question is up: an answer that is left was given to a close that was called off, and lets nothing go now.
        self.forget_close_answers();
        if !discard && let Some(what) = self.unsaved_in(id) {
            return Err(refused(format!("{what} has changes that are not saved: save it first, or send `discard`: true to let them go.")));
        }
        if discard {
            self.in_drawing(id, |app| app.saving.closing.say_dont_save());
        }
        self.close_drawing(id).map_err(refused)
    }

    /// The open drawing that the window's state lists under `number`.
    fn drawing_numbered(&self, number: u32) -> Option<DrawingId> {
        self.drawings.order().ids().iter().copied().find(|id| id.0.get() == number)
    }

    /// The name of what a close of the drawing `id` would lose changes of first: a master window, the drawing or a stencil. `None` when it would lose nothing.
    fn unsaved_in(&self, id: DrawingId) -> Option<String> {
        let (subject, name) = match self.drawings.parked(id) {
            Some(parked) => (parked.unsaved_work().next_question(), parked.name()),
            // Text in an open box is a change too, though the drawing does not have it yet.
            None => (self.lost_by(&Then::CloseDrawing(id)).or_else(|| self.has_unsent_text().then_some(Subject::Drawing)), self.drawing_name()),
        };
        Some(match subject? {
            Subject::Drawing => name,
            Subject::Master { title, .. } | Subject::Stencil { title, .. } => title,
        })
    }
}

/// What is said of a number that names no open drawing.
fn no_such_drawing(number: u32) -> String {
    format!("No drawing {number} is open: the window's state lists them under drawings.")
}

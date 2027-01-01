//! How far Auto Size had carried the drawing where a step of the history stands: a step whose edit carried some keeps the figure of its document, and an Undo or a
//! Redo puts it back with the document, so that the views of a page follow the drawing.

use std::sync::Arc;

use super::History;
use crate::session::carried::Tally;

impl History {
    /// Holds `was`, the figure from before an edit, for the step that is put in next, when the edit changed it (`now`). The first edit of an undo group holds it for the group's one step.
    pub(in crate::session) fn hold_carried(&mut self, was: &Tally, now: &Tally) {
        if !Arc::ptr_eq(was, now) {
            self.pending.get_or_insert_with(|| Arc::clone(was));
        }
    }

    /// Before an Undo (`undo`) or a Redo takes the newest step of its direction: the step's figure becomes `now`, and the step keeps the figure of the document that is left.
    pub(in crate::session) fn swap_carried(&mut self, undo: bool, now: &mut Tally) {
        let steps = if undo { &mut self.undo } else { &mut self.redo };
        if let Some(kept) = steps.last_mut().and_then(|step| step.carried.as_mut()) {
            std::mem::swap(kept, now);
        }
    }
}

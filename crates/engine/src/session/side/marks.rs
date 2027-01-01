//! The edits of a stencil open for editing as steps of the drawing's one history: the step the drawing gets for each, the stencil's half of an undo and a redo, and the steps that
//! go from both lists.
//!
//! The stencil keeps the documents of its steps in a history of its own, under the limits of a side document, and the drawing's history holds a mark for each (`history/stencil_mark.rs`). The marks
//! of a stencil and its steps are always as many, in each direction. Whatever takes steps from one of the two lists ends in [`Session::settle_stencil_marks`], which takes the same from the other.

use std::sync::Arc;

use super::{DocId, DocKind, Side};
use crate::error::Result;
use crate::history::{History, surplus};
use crate::session::{Session, State};

/// What the steps are that a run makes in the document of a stencil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Marking {
    /// Steps of the drawing's history, each one of its own.
    Own,
    /// The first is part of the newest step of the drawing, which the same command made, and any more are steps of their own.
    WithNewest,
    /// No steps of the drawing: the document is only a way to write a file, and is closed before the command ends.
    Unmarked,
}

impl Side {
    /// The state of the document `id`, active or parked, `active` being the session's own state.
    pub(in crate::session) fn state_mut<'a>(&'a mut self, id: &DocId, active: &'a mut Option<State>) -> Option<&'a mut State> {
        if id == &self.active { active.as_mut() } else { self.slot_mut(id).and_then(|slot| slot.state.as_mut()) }
    }
}

impl Session {
    /// [`Session::in_document`] for the second half of a command whose first half made the newest step of the drawing, which is active: the step that `f` makes in a stencil is part of that one,
    /// so that one Undo takes both back. In front of a master window, whose steps are its own, it is a step of the drawing by itself.
    pub(crate) fn in_document_joined<T>(&mut self, cmd: &str, id: &DocId, f: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
        let marking = if self.side.active == DocId::Drawing { Marking::WithNewest } else { Marking::Own };
        self.in_document_marked(cmd, id, marking, f)
    }

    /// [`Session::in_document`] for a stencil that is a document only to write a file with, and is closed before the command ends: what `f` changes in it is no step of the drawing.
    pub(crate) fn in_document_unmarked<T>(&mut self, cmd: &str, id: &DocId, f: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
        self.in_document_marked(cmd, id, Marking::Unmarked, f)
    }

    /// How many steps were ever made in the history of the document `id`.
    pub(super) fn steps_made(&self, id: &DocId) -> u64 {
        self.state_of(id).map_or(0, |state| state.history.made())
    }

    /// Records in the drawing's history a step for each step made in the document `id` since [`Session::steps_made`] was `made`, when that is a stencil's: the same name, and a mark. The drawing is
    /// active or parked, and it stays the very document it is. It is asked before the earlier document is active again, whatever the run answered: a step that was made has its mark.
    pub(super) fn mark_steps(&mut self, id: &DocId, made: u64, marking: Marking) {
        let DocId::Stencil(stencil) = id else { return };
        let labels = self.state_of(id).map(|state| state.history.labels_since(made)).unwrap_or_default();
        if labels.is_empty() || marking == Marking::Unmarked {
            return;
        }
        let stencil: Arc<str> = Arc::from(stencil.as_str());
        let newest = self.drawing_state().and_then(|state| state.history.newest());
        let mut newest = newest.filter(|_| marking == Marking::WithNewest);
        for label in labels {
            let joined = newest.take().is_some_and(|number| {
                self.side.state_mut(&DocId::Drawing, &mut self.state).is_some_and(|state| state.history.mark_step(number, &stencil))
            });
            if !joined {
                self.record_unchanged_step(&DocId::Drawing, |history, now| history.record_mark(label, now, &stencil));
            }
        }
    }

    /// Takes back (`undo`) or puts again the newest step of the stencil `stencil`: its half of a step of the drawing that stands for it. The listing is made again.
    pub(in crate::session) fn step_stencil(&mut self, cmd: &str, stencil: &str, undo: bool) -> Result<()> {
        self.in_document(cmd, &DocId::Stencil(stencil.to_owned()), |s| s.step_history(cmd, undo)).map(drop)
    }

    /// **Makes the marks of each stencil in the drawing's history and the stencil's own steps as many again**, in each direction. What one of the two let go of were its oldest steps (the farthest
    /// of the redo steps), or every step there was: a new edit ends the redo steps, a stencil that is closed takes its history with it, and another drawing has no marks. So the same number of the
    /// oldest goes from the other, and what that frees is taken from its count. A document that was only marked stays as it is, and so does the unsaved mark of a stencil.
    ///
    /// While a stencil's document is active its newest steps have no marks yet, and nothing is done: the end of the run in it asks again.
    pub(in crate::session) fn settle_stencil_marks(&mut self) {
        if self.side.active.kind() == DocKind::Stencil {
            return;
        }
        let Some(drawing) = self.drawing_state() else { return };
        let mut stencils = drawing.history.marks();
        for slot in &self.side.slots {
            if let DocId::Stencil(id) = &slot.id {
                stencils.entry(Arc::from(id.as_str())).or_default();
            }
        }
        for (stencil, (undo_marks, redo_marks)) in stencils {
            let id = DocId::Stencil(stencil.to_string());
            let (undo_steps, redo_steps) = self.state_of(&id).map_or((0, 0), |state| (state.history.undo_len(), state.history.redo_len()));
            let (undo, redo) = (surplus(undo_marks, undo_steps), surplus(redo_marks, redo_steps));
            if undo.0 > 0 || redo.0 > 0 {
                self.let_steps_go(&DocId::Drawing, |history| history.let_go_of_marks(&stencil, undo.0, redo.0));
            }
            if undo.1 > 0 || redo.1 > 0 {
                self.let_steps_go(&id, |history| history.let_go_of_oldest(undo.1, redo.1));
            }
        }
    }

    /// Lets go of steps of the history of the document `id` by `letting_go`, and takes from its count what they free. The running command's snapshot holds them until the command ends, and the count
    /// is exact from then on.
    fn let_steps_go(&mut self, id: &DocId, letting_go: impl FnOnce(&mut History)) {
        let Some(state) = self.side.state_mut(id, &mut self.state) else { return };
        letting_go(&mut state.history);
        let cut = state.history.take_cut();
        Session::credit_history_cut(state, None, &None, cut, false);
        // A cache parked with a stencil may still hold parts of what went, which the count then keeps.
        state.held.drifted |= id.kind() == DocKind::Stencil;
        self.publish_held();
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/side/marks/tests.rs"]
mod tests;

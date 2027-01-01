//! Taking a step of the history back or putting it again: the document, and the stencil that a step stands for.

use std::sync::Arc;

use super::Selected;
use crate::error::{Result, failed};
use crate::session::Session;

impl Session {
    /// Takes back (`undo`) or puts again the newest step of the history → its name and, for a step that keeps it, what was selected before it or just after it.
    ///
    /// A step of the drawing that stands for one of a stencil open for editing takes that one back, or puts it again, in the stencil. One that holds no change of the drawing leaves
    /// the drawing the very document it is. A Redo of Master Changes closes the master's window that its Undo opened again.
    pub(crate) fn step_history(&mut self, cmd: &str, undo: bool) -> Result<(Arc<str>, Option<Selected>)> {
        if self.group.is_some() {
            return Err(failed(cmd, format!("`{cmd}` cannot run inside a batch or other undo group")));
        }
        let state = self.state.as_mut().ok_or_else(|| failed(cmd, "no document open"))?;
        let current = Arc::clone(&state.doc);
        // The View settings are no step of the history: the document gone back to or on to is made with the windows part, the AutoConnect box and the Snap &
        // Glue options the drawing holds now.
        let settings = crate::view::HeldSettings::of(&current);
        let (changes, stencil) = (state.history.next_changes_drawing(undo), state.history.next_mark(undo).cloned());
        // What the step that takes the place of the one taken holds: the version being left, less what the one gone back to shares with it.
        let target = if undo { state.history.next_undo_document() } else { state.history.next_redo_document() };
        let bytes = target.filter(|_| changes).map_or(0, |target| crate::odgfile::hold::unshared_bytes(&current, target));
        let selected = if undo { state.history.next_undo_selected() } else { state.history.next_redo_selected() }.cloned();
        // The figure of Auto Size's carries goes with the document, so that the views of a page follow.
        state.history.swap_carried(undo, &mut state.carried);
        let stepped = if undo { state.history.undo(current, bytes) } else { state.history.redo(current, bytes) };
        let (label, doc) = stepped.ok_or_else(|| failed(cmd, if undo { state.history.undo_refusal() } else { state.history.redo_refusal() }))?;
        if changes {
            state.doc = self.judged.carried(doc, |doc| crate::view::carry_settings(doc, &settings));
        }
        // The history's limit of bytes may have let a step go as it took the other direction's: what that frees is taken from the count.
        let cut = state.history.take_cut();
        Session::credit_history_cut(state, None, &self.shadow, cut, false);
        // The routing scenes are put right with the document gone back to or on to, and the edit after it is not told of what the step did.
        self.route_scenes.sync(&state.doc);
        self.revision = self.revision.saturating_add(1);
        // The stencil's half comes second, so that the marks and the steps are as many again when the run in the stencil ends.
        if let Some(stencil) = stencil {
            self.step_stencil(cmd, &stencil, undo)?;
        }
        self.settle_stencil_marks();
        if !undo {
            self.close_redone_window(cmd)?;
        }
        // The documents the session holds are the same after an undo and a redo, and the count with them: told to the process all the same, at each of them.
        self.publish_held();
        Ok((label, selected))
    }
}

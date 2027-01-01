//! The window of a master that an Update closed, kept with the step of the Update, Master Changes, for the Undo of the step to open again.

use std::fmt;
use std::sync::Arc;

use diacraft_doc::MasterMark;

use super::History;
use crate::memory::Hold;
use crate::session::{DocId, State};

/// A master window as it was when an Update closed it: its page with the changes, and its own steps.
pub(crate) struct ClosedWindow {
    /// The document the master belongs to, the drawing or a stencil open for editing.
    pub(crate) owner: DocId,
    pub(crate) master: u32,
    /// Which master it is: the window opens again for that one and for no other that has its `ID`.
    pub(crate) mark: MasterMark,
    /// The name the window showed.
    pub(in crate::session) title: String,
    pub(in crate::session) state: State,
    /// What the window's page and its steps hold that the master's owner does not: what the step that keeps the window is charged for it.
    pub(in crate::session) bytes: u64,
    /// Those bytes in the count of what the process holds, for as long as a history has the step.
    pub(in crate::session) _memory: Hold,
}

impl ClosedWindow {
    /// Whether `state` is that of the window with nothing changed since it was opened again: it holds the very page.
    pub(in crate::session) fn is_as_closed(&self, state: &State) -> bool {
        Arc::ptr_eq(&self.state.doc, &state.doc)
    }
}

impl History {
    /// Keeps `window` with the undo step `number`, which is charged for it: the oldest steps past the bytes allowed go. Nothing happens when no step has the number.
    pub(in crate::session) fn keep_window(&mut self, number: u64, window: Arc<ClosedWindow>) {
        let Some(step) = self.undo.iter_mut().rev().find(|step| step.number == number) else { return };
        step.bytes = step.bytes.saturating_add(window.bytes);
        self.undo_bytes = self.undo_bytes.saturating_add(window.bytes);
        step.window = Some(window);
        self.trim();
    }

    /// The window kept with the step that an undo took back last.
    pub(in crate::session) fn window_undone(&self) -> Option<&Arc<ClosedWindow>> {
        self.redo.last().and_then(|step| step.window.as_ref())
    }

    /// The window kept with the newest undo step, the one that a redo put again last.
    pub(in crate::session) fn window_redone(&self) -> Option<&Arc<ClosedWindow>> {
        self.undo.last().and_then(|step| step.window.as_ref())
    }
}

impl fmt::Debug for ClosedWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClosedWindow").field("owner", &self.owner).field("master", &self.master).field("bytes", &self.bytes).finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/history/closed_window/tests.rs"]
mod tests;

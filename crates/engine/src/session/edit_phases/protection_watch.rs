//! A command is judged against Protect Document as a whole: the drawing as it was before its first edit against the drawing it leaves (`draw/protect/guard.rs`).
//! Undo and Redo edit nothing by this road, and what opening or making a drawing does is no edit.

use std::sync::Arc;

use diacraft_doc::Document;

use crate::draw::protect::guard;
use crate::error::Result;
use crate::session::{Session, Snapshot};

/// The commands that give the session another drawing: what they do to it on the way is no edit of a person's.
const REPLACES_THE_DRAWING: [&str; 2] = ["file.new", "file.open"];

impl Session {
    /// Keeps the drawing as it was before the first edit of the running command, when a box is on. A call to `Session::edit` outside a command is judged at once instead
    /// ([`Session::refuse_protected`]).
    pub(super) fn watch_protected(&mut self, before: &Arc<Document>) {
        if self.depth == 0 || !guard::watches(before) {
            return;
        }
        if let Some(state) = self.state.as_mut() {
            state.watch.get_or_insert_with(|| Arc::clone(before));
        }
    }

    /// Refuses the edit that made `next` from `before` when it is not part of a command or of an undo group and a box stops it.
    pub(super) fn refuse_protected(&self, label: &str, before: &Document, next: &Document) -> Result<()> {
        if self.depth > 0 || self.group.is_some() || !guard::watches(before) {
            return Ok(());
        }
        guard::judge(before, next).map_err(|problem| problem.into_engine(label))
    }

    /// The end of a top-level command that ran well: it is judged against each document it edited, and a refusal puts the session back.
    pub(in crate::session) fn end_of_command<T>(&mut self, cmd: &str, value: T, snapshot: Option<Snapshot>) -> Result<T> {
        let watched = self.take_watched();
        if REPLACES_THE_DRAWING.contains(&cmd) {
            return Ok(value);
        }
        for (before, after) in &watched {
            if let Err(problem) = guard::judge(before, after) {
                if let Some(snapshot) = snapshot {
                    self.restore(snapshot);
                }
                return Err(problem.into_engine(cmd));
            }
        }
        Ok(value)
    }

    /// Each document that the command edited while a box was on, as it was and as it is, with the watch taken off.
    fn take_watched(&mut self) -> Vec<(Arc<Document>, Arc<Document>)> {
        let mut watched = Vec::new();
        for state in self.state.iter_mut().chain(self.side.states_mut()) {
            if let Some(before) = state.watch.take() {
                watched.push((before, Arc::clone(&state.doc)));
            }
        }
        watched
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/edit_phases/protection_watch/tests.rs"]
mod tests;

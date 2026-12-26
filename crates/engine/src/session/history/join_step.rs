//! Folding the newest undo step into the one under it: the drop of a shape and the command its dialog runs are one step for the person.

use std::sync::Arc;

use diacraft_doc::Document;

use crate::session::Session;

impl Session {
    /// Folds the newest undo step into the one under it, when the newest step's document is `before_newest` (the one [`Session::document_version`] gave before the command that made it).
    /// The step under keeps its name and its document and takes the bytes, so that one Undo gives the drawing from before both. It is no command, and the journal says nothing of it.
    /// `false`, with nothing changed, when the document is another, when there is one step only, and inside an undo group.
    pub fn join_newest_step(&mut self, before_newest: &Arc<Document>) -> bool {
        if self.group.is_some() {
            return false;
        }
        let Some(state) = self.state.as_mut() else { return false };
        if !state.history.join_newest(before_newest) {
            return false;
        }
        let cut = state.history.take_cut();
        Session::credit_history_cut(state, None, &self.shadow, cut, false);
        self.publish_held();
        true
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/history/join_step/tests.rs"]
mod tests;

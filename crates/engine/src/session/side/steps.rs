//! The undo steps of the drawing, and the most that are kept: a setting of the person.

use std::sync::Arc;

use super::DocId;
use crate::history::History;
use crate::session::Session;

impl Session {
    /// The open document's undo history.
    pub fn history(&self) -> Option<&History> {
        self.state.as_ref().map(|s| &s.history)
    }

    /// The most undo steps each drawing keeps (`History::DEFAULT_LIMIT`, 1000, unless the person chose another).
    pub fn max_undos(&self) -> usize {
        self.max_undos
    }

    /// Sets the most undo steps each drawing keeps, 0 to `History::DEFAULT_LIMIT`, and applies it now to the drawing that is open: the oldest steps go at once, and
    /// the memory limit stays as it is. A setting of the person: no undo step, and the drawing is not changed.
    pub fn set_max_undos(&mut self, steps: usize) {
        self.max_undos = steps.min(History::DEFAULT_LIMIT);
        self.apply_max_undos();
    }

    /// Applies the session's maximum number of undo steps to the drawing's history, active or parked, keeping its memory limit: the oldest steps past the
    /// new number go at once and what they free is credited. The stencils' steps go with them, all of them where the drawing is a new one.
    pub(in crate::session) fn apply_max_undos(&mut self) {
        let group_start = self.group.as_ref().map(|group| Arc::clone(&group.start));
        if let Some(state) = self.side.state_mut(&DocId::Drawing, &mut self.state) {
            state.history.set_step_limit(self.max_undos);
            let cut = state.history.take_cut();
            Session::credit_history_cut(state, group_start.as_ref(), &self.shadow, cut, false);
        }
        self.settle_stencil_marks();
        self.publish_held();
    }
}

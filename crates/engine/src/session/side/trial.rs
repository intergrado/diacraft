//! A trial of a command on a copy of the session, for a recovery copy that holds what a window has and has not sent yet: the words of an open text box.

use super::{DocId, Session, Side, Slot, State, caches::Caches};

impl Session {
    /// The stencil whose master window is the active document: none when the drawing is active, or a master window of the drawing. What a command changes on the active document is in the
    /// recovery copy of this stencil, or else in the drawing's.
    pub fn recovery_stencil_of_active(&self) -> Option<&str> {
        let owner = match &self.side.active {
            DocId::Master(_) => self.side.slot(&self.side.active)?.info.owner.as_ref()?,
            other => other,
        };
        match owner {
            DocId::Stencil(id) => Some(id),
            _ => None,
        }
    }

    /// A working copy of the session with each of its documents, the same one active, to try a command on: nothing of this session moves, and the documents are shared until the command changes one.
    /// It has no undo steps and no clipboard. **`None`** with no document.
    pub fn recovery_trial(&self) -> Option<Session> {
        let mut copy = self.preview_copy(self.state.as_ref()?);
        // The page indexes of the parked documents hold on the budget of the copy.
        let budget = copy.budget.clone();
        let _budget = budget.enter();
        copy.side = self.side.trial_copy();
        // The guard of an edit counts the parked documents beside the active one, which the copy holds again though they are shared.
        copy.model_most = copy.model_most.saturating_add(copy.side.parked_models());
        Some(copy)
    }
}

impl Side {
    /// The documents of a trial copy: the same, with no undo steps, clipboard or caches to share.
    fn trial_copy(&self) -> Side {
        let slots = self.slots.iter().map(|slot| Slot {
            id: slot.id.clone(),
            info: slot.info.clone(),
            state: slot.state.as_ref().map(State::trial_copy),
            caches: slot.state.as_ref().map(|_| Caches::fresh()),
        });
        Side { active: self.active.clone(), master_count: self.master_count, slots: slots.collect() }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/side/trial/tests.rs"]
mod tests;

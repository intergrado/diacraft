//! Which drawing a close asks about next.
//!
//! **A drawing is asked about while it is on view.** A close of the program asks about the one in front, then brings each of the others that has something unsaved to the front, in the order of the
//! row. Nothing is closed before the last answer: an answer is kept with its drawing, and Cancel forgets them all.

use super::id::DrawingId;
use crate::app::DiacraftApp;
use crate::files::save::Then;

impl DiacraftApp {
    /// The drawing behind that `then` has to ask about next: of a close of the program the first in the order of the row, once the one in front has nothing left to ask about, and of a close of one
    /// drawing, or of the window of one of its masters, that one.
    pub(crate) fn asked_behind(&self, then: &Then) -> Option<DrawingId> {
        match then {
            Then::Close if self.lost_by(then).is_none() => self.first_asked_behind(),
            Then::CloseDrawing(id) => Some(*id).filter(|id| self.drawings.asks_behind(*id)),
            Then::CloseMaster(id, master) => {
                let parked = self.drawings.parked(*id).filter(|parked| parked.unsaved_work().question_about(*master).is_some());
                parked.map(|_| *id)
            }
            _ => None,
        }
    }

    /// Brings the drawing that `then` asks about next to the front, and away from under the File view, which would hide it. Nothing happens when that is the one in front. The `Err` says in words why
    /// it stays behind: nothing is asked then.
    pub(crate) fn bring_the_drawing_asked_about(&mut self, then: &Then) -> Result<(), String> {
        // What holds back a drawing behind is said before the one in front is asked about, so that no answer is given in vain.
        if *then == Then::Close && self.first_asked_behind().is_some() {
            self.switch_verdict()?;
        }
        let Some(id) = self.asked_behind(then) else { return Ok(()) };
        self.switch_drawing(id)?;
        self.ui.backstage = None;
        Ok(())
    }

    /// The first drawing behind, in the order of the row, that a close has something to ask about.
    fn first_asked_behind(&self) -> Option<DrawingId> {
        self.drawings.order().ids().iter().copied().find(|id| self.drawings.asks_behind(*id))
    }

    /// The revision of each open drawing, in the order of the row: a list that differs from an earlier one says that a drawing was edited, opened or closed since.
    pub(crate) fn drawing_revisions(&self) -> Vec<(DrawingId, u64)> {
        let revision = |id: DrawingId| self.drawings.parked(id).map_or(&self.session, |parked| &parked.session).revision();
        self.drawings.order().ids().iter().map(|id| (*id, revision(*id))).collect()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/close_order/tests.rs"]
mod tests;

//! What the window keeps of saving that goes with a drawing when another comes to the front.

use diacraft_engine::Session;

use super::{Answers, UnsavedWork};
use crate::files::save::{DiagramOrigin, Saving};
use crate::files::save_note::SaveNote;

/// What the window keeps of saving that goes with a drawing: the diagram it came from, the card of its last save and what the person answered about it. The questions
/// and the Save dialog stay with the window, as no drawing is switched while one is up.
#[derive(Default)]
pub(crate) struct SavingOfDrawing {
    diagram: Option<DiagramOrigin>,
    note: Option<SaveNote>,
    delivery_failed: bool,
    answers: Answers,
}

impl SavingOfDrawing {
    /// What is not saved of the parked drawing whose session is `session`. No file of it is being handed over: a drawing does not go to the back meanwhile.
    pub(crate) fn unsaved_work<'a>(&'a self, session: &'a Session) -> UnsavedWork<'a> {
        UnsavedWork { session, answers: &self.answers, delivery_failed: self.delivery_failed, delivering: None }
    }

    /// Forgets the Don't Save answers given about the parked drawing.
    pub(crate) fn forget_answers(&mut self) {
        self.answers.forget();
    }

    /// Whether the last save was not handed over, so that the drawing is not saved.
    pub(crate) fn delivery_failed(&self) -> bool {
        self.delivery_failed
    }

    /// Whether the person said Don't Save to the drawing.
    pub(crate) fn drawing_is_discarded(&self) -> bool {
        self.answers.drawing_discarded
    }
}

impl Saving {
    /// Swaps what is of the drawing in the window with what is kept in `parked`.
    pub(crate) fn swap_drawing(&mut self, parked: &mut SavingOfDrawing) {
        std::mem::swap(&mut self.diagram, &mut parked.diagram);
        std::mem::swap(&mut self.note, &mut parked.note);
        std::mem::swap(&mut self.delivery_failed, &mut parked.delivery_failed);
        std::mem::swap(&mut self.closing.answers, &mut parked.answers);
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/files/save/close/saving_of_drawing/seams.rs"]
mod seams;

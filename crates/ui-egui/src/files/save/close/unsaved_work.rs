//! What is not saved of one drawing.

use diacraft_engine::{EditableStencil, MasterWindow, Session, shown};

use super::{Answers, Subject, TITLE_SHOWN};

/// What is not saved of one drawing, the one in the window's fields or a parked one: the changes of its master windows, its own, and those of the stencils open for editing in it.
pub(crate) struct UnsavedWork<'a> {
    pub(super) session: &'a Session,
    pub(super) answers: &'a Answers,
    /// The browser failed to hand the drawing's file over: it is unsaved, though the engine wrote it.
    pub(super) delivery_failed: bool,
    /// The stencil whose file the browser is handing over now.
    pub(super) delivering: Option<&'a str>,
}

impl<'a> UnsavedWork<'a> {
    /// Whether a close would lose anything, whatever the person has answered.
    pub(crate) fn any(&self) -> bool {
        self.windows().next().is_some() || self.drawing() || self.stencils().next().is_some()
    }

    /// What the next question of a close is about: a master window's changes, then the drawing's, then a stencil's. `None` when nothing is lost, and when the person has said Don't Save to what
    /// would be.
    pub(crate) fn next_question(&self) -> Option<Subject> {
        if let Some(window) = self.windows().find(|window| !self.answers.discards(&window.id)) {
            return Some(Subject::Master { title: shown(window.title, TITLE_SHOWN), id: window.id });
        }
        if self.drawing() && !self.answers.drawing_discarded {
            return Some(Subject::Drawing);
        }
        self.stencils()
            .find(|stencil| !self.answers.discards(stencil.id))
            .map(|stencil| Subject::Stencil { id: stencil.id.to_owned(), title: shown(stencil.title, TITLE_SHOWN) })
    }

    /// The master windows with unsaved changes, in front or behind: those of the drawing, and those of a stencil open for editing.
    fn windows(&self) -> impl Iterator<Item = MasterWindow<'a>> + use<'a> {
        self.session.master_windows().filter(|window| window.unsaved)
    }

    /// Whether the drawing's own changes are not in a file, whichever of its documents is in front.
    fn drawing(&self) -> bool {
        self.session.drawing_is_dirty() || self.delivery_failed
    }

    /// The stencils with unsaved changes, and those whose file the browser has not handed over.
    pub(super) fn stencils(&self) -> impl Iterator<Item = EditableStencil<'a>> + use<'a> {
        let (answers, delivering) = (self.answers, self.delivering);
        self.session
            .editable_stencils()
            .filter(move |stencil| stencil.unsaved || answers.undelivered.iter().any(|id| id == stencil.id) || delivering == Some(stencil.id))
    }
}

//! The state of an open drawing that is not in front: its session and what the window keeps of it.

use diacraft_engine::Session;

use super::copy_name::CopyName;
use super::owners;
use super::title::{kept_title_of, title_of};
use crate::app::DiacraftApp;
use crate::canvas::picture::Pictures;
use crate::files::file_open::OpeningOfDrawing;
use crate::files::recovery::{DrawingCopy, StencilCopies};
use crate::files::save::close::{SavingOfDrawing, UnsavedWork};
use crate::state::UiState;
use crate::window::drawing_views::{DrawingViews, ViewBoxes, ViewId};

/// The state of an open drawing that is not in front. What it holds is what goes with a drawing: a dialog, a job under way and every setting of the person stay
/// with the window.
pub(crate) struct ParkedDrawing {
    pub(super) session: Session,
    pub(super) ui: Box<UiState>,
    /// The recovery copy of the drawing.
    pub(super) copy: DrawingCopy,
    /// The recovery copies of the stencils open for editing in it.
    stencil_copies: StencilCopies,
    /// The number in its name (`Drawing2`).
    pub(super) number: u32,
    saving: SavingOfDrawing,
    opening: OpeningOfDrawing,
    /// What a drawing that is a copy of a file or a recovered drawing is named after.
    pub(super) copy_name: Option<CopyName>,
    /// When it went to the back, by the window's count (`Drawings::next_stamp`): the image of the drawing hidden longest goes first.
    hidden_at: u64,
}

impl ParkedDrawing {
    /// A drawing that was never in front.
    pub(super) fn new(session: Session, ui: UiState, number: u32) -> ParkedDrawing {
        ParkedDrawing {
            session,
            ui: Box::new(ui),
            copy: DrawingCopy::default(),
            stencil_copies: StencilCopies::default(),
            number,
            saving: SavingOfDrawing::default(),
            opening: OpeningOfDrawing::default(),
            copy_name: None,
            hidden_at: 0,
        }
    }

    pub(crate) fn session(&self) -> &Session {
        &self.session
    }

    /// The page of the view whose state is held with the drawing's.
    pub(crate) fn page(&self) -> Option<u32> {
        self.ui.page
    }

    /// The views of the drawing.
    pub(crate) fn views(&self) -> &DrawingViews {
        &self.ui.drawing_views
    }

    /// The boxes of its window `view`.
    pub(crate) fn boxes_of(&self, view: ViewId) -> ViewBoxes {
        self.ui.drawing_views.boxes_of(view, &self.ui)
    }

    /// When it went to the back, by the window's count.
    pub(crate) fn hidden_at(&self) -> u64 {
        self.hidden_at
    }

    /// The recovery copy of the drawing.
    pub(crate) fn copy(&self) -> &DrawingCopy {
        &self.copy
    }

    /// The session of the drawing beside its recovery copy, which is brought in line with it.
    pub(crate) fn session_and_copy(&mut self) -> (&Session, &mut DrawingCopy) {
        (&self.session, &mut self.copy)
    }

    /// The recovery copies of the stencils open for editing in the drawing.
    pub(crate) fn stencil_copies(&self) -> &StencilCopies {
        &self.stencil_copies
    }

    pub(crate) fn stencil_copies_mut(&mut self) -> &mut StencilCopies {
        &mut self.stencil_copies
    }

    /// The recovery copies of the drawing and of its stencils.
    pub(super) fn recovery_copies(&mut self) -> impl Iterator<Item = &mut DrawingCopy> {
        std::iter::once(&mut self.copy).chain(self.stencil_copies.iter_mut())
    }

    /// Whether the person said Don't Save to the drawing.
    pub(crate) fn is_discarded(&self) -> bool {
        self.saving.drawing_is_discarded()
    }

    /// Whether nothing is left to ask about it: the person has answered for every change that is not saved.
    pub(crate) fn is_answered_for(&self) -> bool {
        self.unsaved_work().next_question().is_none()
    }

    /// Swaps this drawing with the one in the window's fields. What belongs to the window stays where it is.
    pub(super) fn swap_with(&mut self, app: &mut DiacraftApp) {
        std::mem::swap(&mut self.session, &mut app.session);
        owners::swap(&mut self.ui, &mut app.ui);
        app.recovery.swap_copies(&mut self.copy, &mut self.stencil_copies);
        std::mem::swap(&mut self.number, &mut app.drawings.number);
        app.saving.swap_drawing(&mut self.saving);
        app.opening.swap_drawing(&mut self.opening);
        app.recent_menu.swap_copy_name(&mut self.copy_name);
    }

    /// Its name, whichever of its documents is active: a master window has none.
    pub(crate) fn name(&self) -> String {
        title_of(self.session.drawing_source(), self.session.drawing_document(), self.copy_name.as_ref(), self.number)
    }

    /// Its name as a recovery copy keeps it ([`kept_title_of`]).
    pub(crate) fn kept_name(&self) -> String {
        kept_title_of(self.session.drawing_source(), self.session.drawing_document(), self.copy_name.as_ref(), self.number)
    }

    /// What is not saved of it.
    pub(super) fn unsaved_work(&self) -> UnsavedWork<'_> {
        self.saving.unsaved_work(&self.session)
    }

    /// Forgets the Don't Save answers given about it.
    pub(super) fn forget_close_answers(&mut self) {
        self.saving.forget_answers();
    }

    /// It went to the back at the count `now`, and lets go of what a drawing that is not shown does not need: its workers, the sessions its tiles are drawn in and what the
    /// engine makes again. The last image stays.
    pub(super) fn go_to_rest(&mut self, now: u64) {
        self.hidden_at = now;
        self.copy.drawing_was_hidden(&self.session.drawing_recovery_version());
        self.stencil_copies.drawing_was_hidden(&self.session);
        self.session.rest();
        self.ui.pictures.rest();
        self.ui.stencils.forget_scratch();
    }

    /// Whether it has changes that are not saved: its drawing's, or a save the browser has not handed over.
    pub(crate) fn is_unsaved(&self) -> bool {
        self.session.drawing_is_dirty() || self.saving.delivery_failed()
    }

    /// The pictures of its views, the one it shows when it comes to the front among them, each with when it was hidden.
    pub(super) fn hidden_pictures(&mut self) -> impl Iterator<Item = (u64, &mut Pictures)> {
        let ui = &mut *self.ui;
        std::iter::once((self.hidden_at, &mut ui.pictures)).chain(ui.drawing_views.hidden_pictures())
    }
}

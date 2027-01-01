//! A window that is not in front, put in the window's fields for a moment, to be read and painted as if it were.

use crate::app::DiacraftApp;
use crate::state::drawings::Tab;
use crate::window::drawing_views::{ParkedView, ViewId};

impl DiacraftApp {
    /// Runs `f` with the state of the window `tab` in the window's fields, and puts back what was there. Nothing is typed, sent or let go by it, and the order of the windows stays. `None`,
    /// and `f` is not run, when no window is `tab` or another drawing is worked on already.
    ///
    /// Who catches a panic of `f` ends the loan ([`DiacraftApp::end_visit`]).
    pub(super) fn in_window<T>(&mut self, tab: Tab, f: impl FnOnce(&mut DiacraftApp) -> T) -> Option<T> {
        self.in_drawing(tab.drawing, |app| app.in_view(tab.view, f)).flatten()
    }

    /// Runs `f` with the state of the view `view` of the drawing in the window's fields, and puts back what was there. `None`, and `f` is not run, when the window has no such view
    /// or lends one already.
    pub(crate) fn in_view<T>(&mut self, view: ViewId, f: impl FnOnce(&mut DiacraftApp) -> T) -> Option<T> {
        if !self.lend(view) {
            return None;
        }
        let made = f(self);
        self.end_loan();
        Some(made)
    }

    /// Puts the view `view` of the drawing in the window's fields there, and the state of the drawing's front view in its place. → whether it is there now.
    fn lend(&mut self, view: ViewId) -> bool {
        let views = &self.ui.drawing_views;
        if views.lent.is_some() || views.active() == view {
            return views.lent.is_none();
        }
        let lent = self.swap_with_parked(view);
        self.ui.drawing_views.lent = lent.then_some(view);
        lent
    }

    /// Puts the view in front of the drawing back into the window's fields, when another was lent to them. Nothing happens otherwise.
    pub(crate) fn end_loan(&mut self) {
        if let Some(view) = self.ui.drawing_views.lent.take() {
            self.swap_with_parked(view);
        }
    }

    /// Swaps the state in the window's fields with the one kept in the place of `view`. What belongs to the window and not to a view stays in the fields. → whether a state was kept there.
    fn swap_with_parked(&mut self, view: ViewId) -> bool {
        let views = &self.ui.drawing_views;
        let draw_the_same = views.document_of(view) == views.document_of(views.active());
        let Some(mut parked) = self.ui.drawing_views.take_parked(view) else { return false };
        self.ui.edit.hand_over(&mut parked.edit);
        if draw_the_same {
            self.share_copy(&mut parked);
        }
        parked.swap_with(&mut self.ui);
        self.ui.drawing_views.put_parked(view, parked);
        true
    }

    /// Both views draw the same document: the copy of it that the pictures of one were made from serves the other too, and is not made twice.
    fn share_copy(&mut self, parked: &mut ParkedView) {
        let revision = self.session.revision();
        self.ui.pictures.share_copy(&mut parked.pictures, revision);
    }
}

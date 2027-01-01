//! The work of a program in a drawing that is not in front: what the window keeps for all its drawings goes in with it and comes out again.
//!
//! The person's settings and the newest copy are the window's, whichever drawing they were changed or made in. The words in the status bar are about what the person looks at, so
//! those of a drawing nobody sees are not shown.

use diacraft_engine::Result;

use super::id::DrawingId;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Runs `f` in the open drawing `id`, which does not come to the front ([`DiacraftApp::in_drawing`]). It has the person's settings as they are now, and what `f` changes of them or
    /// copies is there for the drawing in front. `proofing` says that `f` reads or changes the settings of the spelling check, which take longer to hand over. `None`, and `f` is not
    /// run, when no drawing has this id or another is worked on already.
    ///
    /// The notice of the drawing in front stays, but for the words of a bug that was caught.
    pub(crate) fn work_behind<T>(&mut self, id: DrawingId, proofing: bool, f: impl FnOnce(&mut DiacraftApp) -> T) -> Option<T> {
        let mut notice = self.notice.take();
        // The places of the titles in the Shapes window are the person's: a stencil closed there may be open in the drawing in front.
        let titles = self.ui.stencils.order.clone();
        let worked = self.in_drawing(id, |app| {
            if let Some(front) = app.drawings.front().and_then(|front| app.drawings.parked(front)) {
                app.session.take_person_settings_from(&front.session);
            }
            if proofing {
                app.give_proofing_settings();
            }
            let (copies, bugs) = (app.session.copy_serial(), app.session.panics_caught());
            let made = f(app);
            if app.session.panics_caught() == bugs {
                app.notice = notice.take();
            }
            if proofing {
                app.keep_session_settings();
            }
            (made, app.session.copy_serial() != copies)
        });
        let Some((made, copied)) = worked else {
            self.notice = notice;
            return None;
        };
        self.ui.stencils.order = titles;
        if let Some(behind) = self.drawings.parked(id) {
            self.session.take_person_settings_from(&behind.session);
            if copied {
                // A copy that cannot leave its drawing stays there, and a paste that would take it says why (`take_newest_copy`).
                let _ = self.session.take_copy_from(&behind.session);
            }
        }
        if proofing {
            self.give_proofing_settings();
            // It names the preferred language for a drawing that states none.
            self.ui.status_language = None;
        }
        Some(made)
    }

    /// The newest copy of the window, whichever drawing it was made in.
    pub(crate) fn newest_copy(&self) -> Option<&diacraft_engine::draw::Clipboard> {
        let newest = |newest, other| if diacraft_engine::Session::has_newer_copy_than(other, newest) { other } else { newest };
        self.drawings.other_sessions().fold(&self.session, newest).clipboard()
    }

    /// Gives the drawing in the window's fields the newest copy of the window, whichever drawing it was made in. The `Err` says why that copy cannot leave the drawing it was made in.
    pub(crate) fn take_newest_copy(&mut self) -> Result<()> {
        let newest = self.drawings.other_sessions().reduce(|newest, other| if other.has_newer_copy_than(newest) { other } else { newest });
        if let Some(newest) = newest.filter(|newest| newest.has_newer_copy_than(&self.session)) {
            self.session.take_copy_from(newest)?;
        }
        Ok(())
    }
}

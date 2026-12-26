//! The session a file was read into takes the place of the window's or comes beside it, or that of another drawing comes to the front: what is the person's and not the drawing's goes over to it.

use std::sync::Arc;

use diacraft_engine::Session;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Puts `session`, which a file was read into and which has the stencils open for editing already, in the place of the window's. What is the person's goes over to it.
    pub(super) fn replace_session(&mut self, mut session: Session) {
        self.keep_session_settings();
        std::mem::swap(&mut self.session, &mut session);
        self.give_what_is_the_persons(&session);
        // The drawing that is gone leaves its room to the stencils that are read again.
        drop(session);
        self.stencils_after_open();
    }

    /// Puts `session`, which a file was read into, in a tab of its own and in front. The stencil files of the drawing that was in front were opened again in it: the window finds them by their
    /// files, and shows the one it showed. **The stencil files that were chosen up to the row `last_choice` and are not open yet go into it too**; one chosen since was chosen for
    /// the drawing that was in front, and waits there. The `Err` says in words why no tab can be added.
    pub(super) fn add_read_session(&mut self, session: Session, last_choice: u32) -> Result<(), String> {
        let (files, shown) = (self.ui.stencils.files.clone(), self.ui.stencils.current.clone());
        let later = self.ui.stencils.reads.split_off_after(last_choice);
        let mut reads = std::mem::replace(&mut self.ui.stencils.reads, later);
        let added = self.add_drawing(session);
        if added.is_err() {
            // The drawing that was in front is there still, with all its files.
            reads.take_back(std::mem::take(&mut self.ui.stencils.reads));
        }
        self.ui.stencils.reads = reads;
        added?;
        (self.ui.stencils.files, self.ui.stencils.current) = (files, shown);
        self.stencils_after_open();
        Ok(())
    }

    /// Gives the session in the window what is the person's: the settings that `before`, the session that was there, holds (the author of comments, Apply Theme to New Shapes, the editing
    /// languages and the data files said to be read), the files of My Shapes, the proofing settings and the dictionaries that a host fetches.
    pub(crate) fn give_what_is_the_persons(&mut self, before: &Session) {
        self.session.take_person_settings_from(before);
        if let Some(store) = &self.my_shapes {
            self.session.set_my_shapes_store(Arc::clone(store));
        }
        self.give_proofing_settings();
        self.offer_fetched_dictionaries();
    }
}

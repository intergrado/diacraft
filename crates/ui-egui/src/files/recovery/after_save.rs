//! What a save of the drawing means for its recovery copy.

use serde_json::Value;

use crate::app::DiacraftApp;
use crate::files::save::unconfirmed::is_unconfirmed;

impl DiacraftApp {
    /// A save worked, and `done` is its answer. A safe save retires the copy where nothing is unsaved. One whose file the system did not confirm keeps the copy, and
    /// writes one at once, until a later save is safe, the drawing is closed or the program ends.
    ///
    /// In a page nothing is safe yet: the file is in the page's memory, and the browser still has to take it. The copy goes when it has (`page_store/writing.rs`).
    pub(crate) fn recovery_after_save(&mut self, done: &Value) {
        if self.keeps_copies_in_a_page() {
            return;
        }
        if is_unconfirmed(done) && self.keeps_recovery_copies() {
            // Noted, so that the frame that writes does not take the interval as new and start its wait again.
            self.recovery.interval = self.recovery_interval();
            self.recovery.copy.keep_unconfirmed();
            return;
        }
        self.recovery.copy.confirmed();
        // The changes of a master window are in the drawing's copy until they are in the drawing, and so are the words of a box that was opened while the save was made.
        let typed = self.drawings.held().is_some_and(|id| self.has_words_in_the_box(&id.into()));
        if !self.session.drawing_needs_recovery() && !typed {
            self.retire_recovery();
        }
    }

    /// Whether the window writes recovery copies: it has a store for them, and an interval that is not 0.
    pub(crate) fn keeps_recovery_copies(&self) -> bool {
        self.recovery.place.is_some() && self.recovery_interval() > 0
    }
}

//! What the person answered about a drawing, set by a test, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Notes Don't Save as the answer about the drawing in front, as the question's button does. For tests.
    pub fn note_dont_save(&mut self) {
        self.saving.closing.answers.drawing_discarded = true;
    }

    /// Notes Don't Save as the answer about the master window or the stencil `id` of the drawing in front. For tests.
    pub fn note_dont_save_to(&mut self, id: &str) {
        self.saving.closing.answers.discarded.push(id.to_owned());
    }
}

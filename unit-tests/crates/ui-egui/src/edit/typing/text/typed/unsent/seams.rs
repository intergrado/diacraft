//! Words put in the open box without a frame, for the tests of what a recovery copy does with them.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Puts `words` in the box that is open, as typing them would.
    pub(crate) fn type_in_the_open_box(&mut self, words: &str) {
        let editing = self.ui.edit.text.as_mut().expect("the box is open");
        editing.text = words.to_owned();
        editing.typed.follow(words, None);
    }
}

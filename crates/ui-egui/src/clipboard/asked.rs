//! What a question about the shapes selected keeps of the moment it was raised, so that an answer given after a program changed the drawing or the selection is told
//! apart.

use crate::app::DiacraftApp;

/// The shapes selected when a question was raised, and the drawing's revision then.
#[derive(Clone, Debug)]
pub(crate) struct Asked {
    ids: Vec<u32>,
    revision: u64,
}

impl DiacraftApp {
    /// What a question about the shapes selected keeps of this moment: the whole selection, also what the command leaves alone.
    pub(crate) fn asked_now(&self) -> Asked {
        Asked { ids: self.ui.edit.selection().to_vec(), revision: self.session.revision() }
    }

    /// Whether the drawing and the selection are still those of the question that kept `asked`.
    pub(crate) fn still_as_asked(&self, asked: &Asked) -> bool {
        asked.revision == self.session.revision() && self.ui.edit.selection() == asked.ids.as_slice()
    }
}

//! The drawing that was in front when the reading of a file began.

use std::sync::Weak;

use diacraft_engine::doc::Document;

use crate::app::DiacraftApp;

/// The drawing that was in front when the reading of a file began.
pub(super) struct Outgoing {
    /// What it held: a file with [`Place::Front`](crate::state::drawings::Place::Front) replaces it only while it holds that. Its history and contents can still be released while the file is
    /// being read.
    pub(super) held: Weak<Document>,
    /// The row of the last stencil file that was chosen in it: the files chosen until then go into the drawing that opens, and one chosen since stays with this one.
    pub(super) last_choice: u32,
}

impl DiacraftApp {
    /// The drawing in front, as it is now.
    pub(super) fn outgoing(&self) -> Outgoing {
        Outgoing { held: self.session.document_version(), last_choice: self.ui.stencils.reads.last_row() }
    }
}

//! A copy whose item is made and not yet on the system clipboard. It holds all that the clipboard is given, so that what becomes of its drawing's tab while it
//! waits for the handwriting face changes nothing in it. Its pictures are drawn when the clipboard asks for them: after the face has come.

use diacraft_clipboard::Item;

use super::Sent;

/// The item of a copy, with how the copy goes on once the system clipboard has answered.
pub(crate) struct ReadyCopy {
    pub(super) item: Item,
    pub(super) sent: Sent,
    /// The window's count of drawings (`UiState::generation`) of the drawing it was made in: each drawing counts its copies for itself.
    pub(super) generation: u64,
}

impl ReadyCopy {
    /// Whether it holds the shapes of the session's copy, which a paste takes meanwhile.
    pub(crate) fn holds_shapes(&self) -> bool {
        self.sent.shapes
    }
}

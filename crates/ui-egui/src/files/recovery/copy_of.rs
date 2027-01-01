//! What a recovery copy of the window is of.

use crate::state::drawings::DrawingId;

/// What a recovery copy of the window is of: an open drawing, or a stencil that is open for editing in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CopyOf {
    pub(super) drawing: DrawingId,
    /// The stencil's id in `stencil.list`, none for the drawing itself.
    pub(super) stencil: Option<String>,
}

impl CopyOf {
    pub(super) fn stencil(drawing: DrawingId, id: String) -> CopyOf {
        CopyOf { drawing, stencil: Some(id) }
    }
}

impl From<DrawingId> for CopyOf {
    fn from(drawing: DrawingId) -> CopyOf {
        CopyOf { drawing, stencil: None }
    }
}

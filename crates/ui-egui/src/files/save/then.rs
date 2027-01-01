//! What a person asks the window for that is about whole drawings: a New or an Open by any control, or a close.

use std::path::PathBuf;

use diacraft_i18n::tl;
use serde_json::Value;

use crate::state::drawings::DrawingId;
use crate::window::drawing_views::ViewDocument;

/// What a person asks the window for that is about whole drawings. A New and an Open put their drawing in a tab of its own (`state/drawings/open.rs`), so they lose nothing and ask nothing; a close
/// asks first about changes that are not saved.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Then {
    /// A new, empty drawing.
    New,
    /// A new drawing made from the built-in template with this id (`file.new {template}`; File > New's tiles), in these units and, where the template has variants and another than its
    /// own drawing was marked, that variant.
    Template(String, diacraft_engine::stencil::Units, Option<String>),
    /// A new drawing made from the sample diagram with this id (`file.new {sample}`; File > New, Sample Diagrams).
    Sample(String),
    /// Finish the active File > New setup with its completed command parameters.
    FinishWizard(std::sync::Arc<Value>),
    /// Open this file.
    Open(PathBuf),
    /// Open this file from a row of the list of recent drawings: a file that is gone is told.
    OpenRecent(PathBuf),
    /// Open a copy of this file: a new drawing with no file (a recent drawing's row).
    OpenCopy(PathBuf),
    /// Close this drawing with all its windows. The program stays open.
    CloseDrawing(DrawingId),
    /// Close the window of this master of the drawing, which stays open.
    CloseMaster(DrawingId, ViewDocument),
    /// Close the stencil open for editing with this id.
    CloseStencil(String),
    /// Turn Edit Stencil off for the stencil with this id.
    EndEditing(String),
    /// Close the window, with every drawing.
    Close,
}

impl Then {
    /// Whether something with changes that could be lost is closed by it, which asks about them first: a drawing, the window of a master, or a stencil. Any other makes or opens a drawing and
    /// leaves what is open as it is.
    pub(super) fn closes(&self) -> bool {
        matches!(self, Then::Close | Then::CloseDrawing(_) | Then::CloseMaster(..) | Then::CloseStencil(_) | Then::EndEditing(_))
    }

    /// Why the question is asked: the first words under it. Only a close asks one, and that of a master's window needs no reason.
    pub(super) fn reason(&self) -> Option<&'static str> {
        match self {
            Then::CloseMaster(..) => None,
            Then::CloseDrawing(_) => Some(tl!("The drawing is closing.")),
            Then::CloseStencil(_) => Some(tl!("The stencil is closing.")),
            Then::EndEditing(_) => Some(tl!("Edit Stencil is being turned off.")),
            _ => Some(tl!("DiaCraft is closing.")),
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/save/then/seams.rs"]
mod seams;

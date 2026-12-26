//! What a person asks the window for that is about whole drawings: a New or an Open by any control, or a close.

use std::path::PathBuf;

use diacraft_i18n::tl;
use serde_json::Value;

use crate::state::drawings::DrawingId;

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
    /// Close the window, with every drawing.
    Close,
}

impl Then {
    /// Whether drawings are closed by it, which asks about their changes first. Any other makes or opens a drawing and leaves those that are open as they are.
    pub(super) fn closes(&self) -> bool {
        matches!(self, Then::Close | Then::CloseDrawing(_))
    }

    /// Why the question is asked: the first words under it. Only a close asks one.
    pub(super) fn reason(&self) -> &'static str {
        if matches!(self, Then::CloseDrawing(_)) { tl!("The drawing is closing.") } else { tl!("DiaCraft is closing.") }
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/save/then/seams.rs"]
mod seams;

//! What a dialog of the Org Chart tab was asked for.

use crate::files::file_dialog::FileDialog;

/// What a dialog of the tab was asked for.
pub(crate) enum Task {
    /// The name of the file the people are written to; the dialog starts with `suggestion`.
    People { suggestion: String },
    /// The folder of the pictures for the positions of `page` of the drawing of `generation`.
    Pictures { page: u32, generation: u64 },
}

impl Task {
    pub(super) fn dialog(&self) -> FileDialog {
        match self {
            Task::People { .. } => FileDialog::OrgPeople,
            Task::Pictures { .. } => FileDialog::PictureFolder,
        }
    }
}

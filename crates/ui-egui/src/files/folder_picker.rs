//! The desktop's chooser of a folder: Org Chart, Picture, Multiple Pictures asks it for the folder that holds the pictures.

use std::path::PathBuf;
use std::sync::Arc;

use crate::app::DiacraftApp;

/// What chooses a folder: the desktop app's native dialog. It blocks until the person chooses or cancels, and answers the path or `None`.
pub type FolderPicker = Arc<dyn Fn() -> Option<PathBuf> + Send + Sync>;

impl DiacraftApp {
    /// Gives the window a native dialog that chooses a folder. Without one, Multiple Pictures is greyed.
    pub fn with_folder_picker(mut self, picker: FolderPicker) -> DiacraftApp {
        self.ui.org_jobs.folder_picker = Some(picker);
        self
    }
}

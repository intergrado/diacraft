//! The files of the open drawings: a file that is open already is not read a second time, and its drawing comes to the front.

use std::path::{Path, PathBuf};

use diacraft_engine::Session;
use diacraft_engine::file::OpenFile;
use diacraft_engine::file_access::{Access, allow};

use super::id::DrawingId;
use super::parked_drawing::ParkedDrawing;
use crate::app::DiacraftApp;
use crate::host::system_bin::same_path;

/// The files of the open drawings, for the thread that opens another.
#[derive(Default)]
pub(crate) struct OpenFiles(Vec<(DrawingId, PathBuf)>);

impl OpenFiles {
    /// The drawing that is the file at `path`: by its path, or by where the two paths lead (a link, a `..`, another spelling). It asks the file system, which may take its time. **A program's path
    /// outside the folders it may read is not followed** to find that out: the reading that comes after refuses it.
    pub(crate) fn holding(&self, path: &Path) -> Option<DrawingId> {
        if self.0.is_empty() {
            return None;
        }
        let allowed = allow(path, Access::Read).ok()?;
        let by_name = self.0.iter().find(|(_, own)| own == path);
        let real = || std::fs::canonicalize(allowed).ok();
        let found = by_name.or_else(|| {
            let real = real()?;
            self.0.iter().find(|(_, own)| std::fs::canonicalize(own).is_ok_and(|own| own == real))
        });
        found.map(|(id, _)| *id)
    }
}

impl DiacraftApp {
    /// The files of the open drawings that an Open goes to. A template that is open itself, to be changed, is none of them: opening its file makes a new drawing.
    pub(crate) fn open_files(&self) -> OpenFiles {
        let own = |id: DrawingId| {
            let file = self.session_of(id).drawing_source().filter(|file| file.is_named() && !is_a_template(file))?;
            Some((id, file.path().to_path_buf()))
        };
        OpenFiles(self.drawings.order().ids().iter().filter_map(|id| own(*id)).collect())
    }

    /// The open drawing whose file is called `path`, whichever tab it is in. The names are compared, and no file is looked at.
    pub(crate) fn drawing_of_file(&self, path: &Path) -> Option<DrawingId> {
        self.drawings.order().ids().iter().copied().find(|id| self.session_of(*id).drawing_path().is_some_and(|own| same_path(own, path)))
    }

    /// Whether the open drawing `id` has changes that are not saved.
    pub(crate) fn has_changes(&self, id: DrawingId) -> bool {
        self.drawings.parked(id).map_or_else(|| self.drawing_has_unsaved_work(), ParkedDrawing::is_unsaved)
    }

    /// The session of the open drawing `id`, in front or behind.
    pub(super) fn session_of(&self, id: DrawingId) -> &Session {
        self.drawings.parked(id).map_or(&self.session, |parked| &parked.session)
    }
}

/// Whether `file` is a template of a type that `file.open` makes a new drawing from.
fn is_a_template(file: &OpenFile) -> bool {
    matches!(file.extension(), Some("vstx" | "vstm" | "vtx" | "otg" | "diacraft-template"))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/already_open/tests.rs"]
mod tests;

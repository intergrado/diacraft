//! What a write of a recovery copy takes of its drawing or its stencil, as values: the drawing need not be the one in front.

use std::path::{Path, PathBuf};

use diacraft_engine::recovery::{Capture, Subject};
use jiff::Timestamp;

use super::store::{CopyKind, Snapshot};

/// What one write keeps of a drawing or a stencil.
pub(super) struct ToKeep {
    /// The documents as they are now, and their version: the copy remembers it once it is written.
    pub(super) capture: Capture,
    /// The name of the drawing or the stencil that the copy keeps: the window's, without the word that a recovered drawing was recovered.
    pub(super) title: String,
    /// The name as the window says it, for what a person is told of this write.
    pub(super) name: String,
    /// The file of the drawing or the stencil, none for one never saved.
    pub(super) original: Option<PathBuf>,
    /// The time of the copy in seconds since 1970, none for the machine's time.
    pub(super) time: Option<i64>,
    /// The drawing is saved, and the system did not confirm that its file is on the disk.
    pub(super) unconfirmed: bool,
}

impl ToKeep {
    /// What the store keeps beside the copy for the card: the name and the file cut to what it shows, the time, and what the copy is of. The masters it adds are named by the write.
    pub(super) fn snapshot(&self) -> Snapshot {
        Snapshot {
            title: diacraft_engine::shown(&self.title, 128),
            original: self.original.as_deref().and_then(Path::to_str).map(|name| diacraft_engine::shown(name, 2048)),
            saved: self.time.and_then(|seconds| Timestamp::from_second(seconds).ok()).unwrap_or_else(machine_time).to_string(),
            unconfirmed: self.unconfirmed,
            kind: match self.capture.subject() {
                Subject::Drawing => CopyKind::Drawing,
                Subject::Stencil { .. } => CopyKind::Stencil,
            },
            masters: Vec::new(),
        }
    }

    /// [`ToKeep::snapshot`] as the text that a page's store keeps beside the drawing, whose copy holds the changes of master windows in `masters`. A page knows no folder: the file is its name
    /// alone.
    pub(super) fn page_info(&self, masters: &[String]) -> String {
        let name = self.original.as_deref().and_then(Path::file_name).map(|name| diacraft_engine::shown(&name.to_string_lossy(), 2048));
        let mut snapshot = Snapshot { original: name, ..self.snapshot() };
        snapshot.name_masters(masters);
        serde_json::to_string(&snapshot).unwrap_or_default()
    }
}

/// The time of the machine's clock, which the build for the browser cannot read here: what is kept in a page has its time from the window.
fn machine_time() -> Timestamp {
    if cfg!(target_arch = "wasm32") { Timestamp::UNIX_EPOCH } else { Timestamp::now() }
}

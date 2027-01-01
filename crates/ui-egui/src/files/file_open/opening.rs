//! What the window keeps of opening files.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

use diacraft_engine::Session;
use serde_json::json;

use super::{Failure, FilePicker, OpenJob, Opened};
use crate::files::chooser::Chooser;
use crate::window::findings::{self, Finding};

/// What the window keeps of opening files.
pub(crate) struct Opening {
    pub(super) reader: Reader,
    pub(super) job: Option<OpenJob>,
    /// The open dialog, running on its own thread.
    pub(super) pick: Option<Chooser>,
    pub(crate) picker: Option<FilePicker>,
    /// A file to open when the first frame is drawn (`diacraft FILE`).
    pub(super) start: Option<PathBuf>,
    /// The native window's pending document requests, including any received during startup.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) desktop: Option<crate::DocumentOpens>,
    /// The window's way to the front, after another start handed files over.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) front: Option<crate::files::document_opens::front::ToTheFront>,
    /// The message of the last file that could not be opened, until it is dismissed.
    pub(crate) banner: Option<String>,
    /// The message of a recent drawing that is gone, and its path as the list keeps it: while the banner shows that message it has a Remove from list button.
    pub(crate) banner_recent: Option<(String, String)>,
    /// A file a program asked to open with `window.recent`, opened in the next frame (the window's commands run with no frame at hand).
    pub(crate) queued: Option<(PathBuf, diacraft_engine::file_access::ScopeHandle)>,
    /// What the reader said of the file that is open: its notes as they came and how many there were, so that one that is no longer true can be taken out (a stencil that
    /// was not loaded and now is). The lines of the list are made from them when they are read (`reading_lines`), in the window's language then.
    pub(super) read_notes: (Vec<String>, u64),
    /// How many reading threads are alive, the ones whose opening was cancelled included.
    pub(super) readers: Arc<AtomicUsize>,
    /// The card of an import over the drawing, and the folder its diagram came from (`open_note.rs`).
    pub(crate) imports: crate::files::open_note::Imports,
}

/// What the open said of a drawing, which goes with the drawing when another comes to the front ([`Opening::swap_drawing`]).
#[derive(Default)]
pub(crate) struct OpeningOfDrawing {
    read_notes: (Vec<String>, u64),
    imports: crate::files::open_note::Imports,
}

/// What reads a file into a session. The real one is [`read_in_new_session`]; a test of a reader that panics sets its own.
pub(super) type Reader = fn(&Path, bool) -> Result<Opened, Failure>;

impl Opening {
    /// Forgets what the open said of the file, as a new drawing does.
    pub(crate) fn forget_reading(&mut self) {
        self.read_notes = (Vec::new(), 0);
    }

    /// Swaps what the open said of the drawing in the window with what is kept in `parked`. The file being read, its messages and the queue stay with the window.
    pub(crate) fn swap_drawing(&mut self, parked: &mut OpeningOfDrawing) {
        std::mem::swap(&mut self.read_notes, &mut parked.read_notes);
        std::mem::swap(&mut self.imports, &mut parked.imports);
    }

    /// Takes `sentence` out of what the open said of the file: it is no longer true (a stencil that was not loaded has been opened).
    pub(crate) fn forget_note(&mut self, sentence: &str) {
        let (notes, total) = &mut self.read_notes;
        findings::forget_sentence(notes, total, sentence);
    }

    /// The lines for what the reader said of the file, in the window's language now.
    pub(crate) fn reading_lines(&self) -> Vec<Finding> {
        findings::from_reading(&self.read_notes.0, self.read_notes.1)
    }
}

impl Default for Opening {
    fn default() -> Opening {
        Opening {
            reader: read_in_new_session,
            job: None,
            pick: None,
            picker: None,
            start: None,
            #[cfg(not(target_arch = "wasm32"))]
            desktop: None,
            #[cfg(not(target_arch = "wasm32"))]
            front: None,
            banner: None,
            banner_recent: None,
            queued: None,
            read_notes: (Vec::new(), 0),
            readers: Arc::new(AtomicUsize::new(0)),
            imports: crate::files::open_note::Imports::default(),
        }
    }
}

/// Reads the file at `path` in a session of its own. `edit_template` is `file.open`'s own flag: true opens a template file itself, to be changed.
fn read_in_new_session(path: &Path, edit_template: bool) -> Result<Opened, Failure> {
    let text = path.to_str().ok_or(Failure::NotText)?;
    let mut session = Session::new();
    // False and left out are the engine's same thing, so a normal open sends the params it always did.
    let params = if edit_template { json!({ "path": text, "edit_template": true }) } else { json!({ "path": text }) };
    let result = session.execute("file.open", &params).map_err(Failure::Refused)?;
    Ok(Opened { session, result, stencil_notes: Vec::new() })
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/file_open/opening/seams.rs"]
mod seams;

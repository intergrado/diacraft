//! **A save made in memory and not yet written**: the bytes of the file, what the save will answer, and what the session is told once the file is on the disk.

use std::path::Path;
use std::sync::Arc;

use diacraft_prefs::Landed;
use serde_json::{Value, json};

use crate::Session;
use crate::file::{FileFormat, FileStamp, OpenFile, land_target};
use crate::session::saving::SavedFile;
use crate::session::{Recorded, Restamp};

use super::{WARNINGS_SHOWN, Writer};

/// **A save made in memory and not yet written**: the bytes of the file, what the save will answer, and what the session is told once the file is on the disk.
///
/// It is made of what the save took out of its session ([`crate::session::saving::SaveInputs`]) and holds no session, so it may be made on another thread. Making it writes no file and changes no
/// state: the drawing, its history, the working file, the dirty flag, the identifier ledger and every baseline are as they were. (The one thing it may fill is a cache that the next save fills the
/// same way: the pending content stamp, worked out when a model writer asks whether the drawing is as it was read.) Once the file is written ([`Made::written`]) the session takes what it is
/// told, for the drawing that was saved: the working file, the dirty flag, the model the file reads as, the ledger and the baselines ([`super::SaveJob`]).
pub(crate) struct Made {
    writer: Writer,
    format: FileFormat,
    /// What the save answers: `{bytes, variant, dirty: false, carried, checked, warnings, warning_count, ..}`, as its command gives it.
    result: Value,
    pub(super) bytes: Vec<u8>,
    /// The path the caller named, which becomes the drawing's own, and the file that is written (the file a link led to).
    path: std::path::PathBuf,
    pub(super) target: std::path::PathBuf,
    settle: Settle,
    /// What a check of this save says of the drawing besides.
    notes: Vec<String>,
    /// What the drawing records once the file is on the disk ([`save_time`](crate::cmd::file::save_time)).
    recorded: Recorded,
}

/// Makes what the session is told once the file is written, of the file as the drawing then stands on it (its path, stamp and link set).
pub(super) type Settle = Box<dyn FnOnce(OpenFile) -> SavedFile + Send>;

impl Made {
    pub(super) fn new(
        writer: Writer,
        format: FileFormat,
        result: Value,
        bytes: Vec<u8>,
        path: &Path,
        target: std::path::PathBuf,
        settle: Settle,
    ) -> Made {
        crate::file::note_save_made();
        crate::test_support::saves::made();
        Made { writer, format, result, bytes, path: path.to_path_buf(), target, settle, notes: Vec::new(), recorded: Recorded::default() }
    }

    /// The save records `at` as the drawing's modified time, and takes the content stamp again as `restamp` says.
    pub(super) fn records(mut self, at: Option<Arc<str>>, restamp: Option<Restamp>) -> Made {
        self.recorded = Recorded { at, restamp };
        self
    }

    /// The check of this save says `notes` ([`Made::answer`]).
    pub(super) fn noting(mut self, notes: Vec<String>) -> Made {
        self.notes = notes;
        self
    }

    /// Puts `words` before the warnings of the answer ([`say_first`]).
    pub(super) fn say_first(&mut self, words: &str) {
        say_first(&mut self.result, words);
    }

    /// **What `file.check_compatibility` answers** (plan PL8): `{writer, format, variant, carried, checked, bytes}`, the fields of the save's own result that a person is asked about, and the writer that made the file. For a BPMN file `written` too, and the `notes` when there are any.
    pub(crate) fn answer(&self) -> Value {
        let field = |name: &str| self.result.get(name).cloned().unwrap_or(Value::Null);
        let mut answer = json!({
            "writer": self.writer.word(),
            "format": self.format.word(),
            "variant": field("variant"),
            "carried": field("carried"),
            "checked": field("checked"),
            "bytes": field("bytes"),
        });
        // A BPMN file is asked about for what it cannot hold.
        if self.writer == Writer::BpmnModel {
            answer["written"] = field("written");
        }
        if !self.notes.is_empty() {
            answer["notes"] = json!(self.notes);
        }
        answer
    }

    /// The file was written as `landed` says, and looks as `stamp` says: the answer of the save, and what its session takes for the drawing. The answer has `flushed: false` when the file is in place
    /// and the system did not confirm that its folder is on the disk.
    pub(super) fn written(self, landed: Landed, stamp: Option<FileStamp>) -> (Value, SavedFile) {
        let Made { format, mut result, bytes, path, target, settle, recorded, .. } = self;
        if landed == Landed::Unconfirmed
            && let Some(fields) = result.as_object_mut()
        {
            fields.insert("flushed".to_owned(), Value::Bool(false));
        }
        // Where the path led: the next save compares the file there with the stamp, and writes there.
        let led_to = (target != path).then_some(target);
        // **No byte of a draw.io file, a scene or a BPMN file is kept**: every save writes it whole from the model, so nothing is spliced into it. Their digest is kept for the next save.
        let file = if matches!(format, FileFormat::Drawio | FileFormat::Excalidraw | FileFormat::Bpmn) {
            OpenFile::new(&path, Vec::new()).with_digest_of(&bytes)
        } else {
            OpenFile::new(&path, bytes)
        };
        (result, settle(file.with_stamp(stamp).with_target(led_to)).recording(recorded))
    }
}

/// Puts `words` before the warnings of `answer`, which shows no more of them than it did.
pub(super) fn say_first(answer: &mut Value, words: &str) {
    if let Some(warnings) = answer.get_mut("warnings").and_then(Value::as_array_mut) {
        warnings.insert(0, Value::from(words));
        warnings.truncate(WARNINGS_SHOWN);
    }
    let count = answer.get("warning_count").and_then(Value::as_u64).unwrap_or(0);
    answer["warning_count"] = Value::from(count.saturating_add(1));
}

/// Writes the file a save made: through the session's store for a file of My Shapes, else to the disk as [`land_target`] does. → whether the system confirmed the
/// write, or the words of a refusal. The store of My Shapes is the person's own, and takes a write whose file is in place as done.
pub(super) fn write_file(s: &Session, target: &Path, bytes: &[u8]) -> std::result::Result<Landed, String> {
    match super::super::my_shapes::place::name_of(target) {
        Some(name) => {
            super::super::my_shapes::place::permit(s, Some(&name), crate::file_access::Access::Write)
                .map_err(|e| format!("the stencil could not be saved: {e}"))?;
            s.my_shapes_store().write(&name, bytes).map_err(|e| format!("the stencil could not be saved: {e}"))?;
            Ok(Landed::Safe)
        }
        None => land_target(target, bytes).map_err(|e| format!("the drawing could not be saved: {e}")),
    }
}

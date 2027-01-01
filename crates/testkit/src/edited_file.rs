//! A drawing file that a session opened, edits by its commands and saves again, in the memory of the test's thread.

use std::path::{Path, PathBuf};

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::memfs::{self, Keep};
use serde_json::Value;

use crate::door::pipeline::{Memory, place};

/// The file and the session that opened it. **One at a time on a thread**: the files in memory are the thread's.
pub struct EditedFile {
    session: Session,
    path: PathBuf,
    _memory: Memory,
}

impl EditedFile {
    /// Opens `bytes`, a file of the kind `extension`.
    pub fn open(bytes: &[u8], extension: &str) -> Result<EditedFile, String> {
        let memory = Memory::on();
        let path = place(&format!("edited.{extension}"));
        put(&path, bytes)?;
        let mut file = EditedFile { session: Session::isolated(), path, _memory: memory };
        file.run("file.open", &serde_json::json!({ "path": file.path.to_string_lossy() }))?;
        Ok(file)
    }

    /// Runs a command. The error is its words.
    pub fn run(&mut self, command: &str, params: &Value) -> Result<Value, String> {
        self.session.execute(command, params).map_err(|e| format!("{command}: {e}"))
    }

    /// The drawing as the session has it.
    pub fn document(&self) -> Result<&Document, String> {
        self.session.document().ok_or_else(|| "the session has no drawing".to_owned())
    }

    /// The file as it stands: what was opened, or what the last save wrote.
    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        let bytes = memfs::take(&self.path).ok_or("the file is gone")?;
        put(&self.path, &bytes)?;
        Ok(bytes)
    }
}

/// Puts the file there for every read of it.
fn put(path: &Path, bytes: &[u8]) -> Result<(), String> {
    memfs::put_copy(path, bytes, Keep::Held).map_err(|e| format!("the file could not be put in memory: {e:?}"))
}

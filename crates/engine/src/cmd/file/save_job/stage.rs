//! How far a save is.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_prefs::Landed;
use serde_json::Value;

use crate::cmd::file::Made;
use crate::error::{Result, failed};
use crate::file::FileStamp;
use crate::session::let_go::LetGo;
use crate::session::saving::SavedFile;

/// How far a save is.
pub(super) enum Stage {
    /// There is no room for the save until the session lets go of this, which the last call does before it makes the file.
    Short(LetGo),
    /// The file is in memory. The drawing is the one that was saved.
    Made(Box<Made>, Arc<Document>),
    /// The file is on the disk, or where the session keeps it.
    Written(Told),
    /// The file was written, and a fault of the program kept what is told of it from being made.
    Lost,
}

/// What is told of a file that was written.
pub(super) struct Told {
    /// The answer of the command.
    pub answer: Value,
    /// What the session takes for its drawing.
    pub saved: Box<SavedFile>,
    /// The drawing that was saved.
    pub doc: Arc<Document>,
}

impl Stage {
    /// Writes the file that is in memory with `put`, which says whether the system confirmed the write and how the file looks then. Does nothing at any other stage, and leaves the file in memory when `put` fails.
    pub(super) fn write(&mut self, put: impl FnOnce(&Made) -> Result<(Landed, Option<FileStamp>)>) -> Result<()> {
        let Stage::Made(made, _) = &*self else { return Ok(()) };
        let (landed, stamp) = put(made)?;
        if let Stage::Made(made, doc) = std::mem::replace(self, Stage::Lost) {
            let (answer, saved) = made.written(landed, stamp);
            *self = Stage::Written(Told { answer, saved: Box::new(saved), doc });
        }
        Ok(())
    }

    /// What is told of the file, or the refusal of `cmd` for one that was not written.
    pub(super) fn told(self, cmd: &str) -> Result<Told> {
        let words = match self {
            Stage::Written(told) => return Ok(told),
            Stage::Short(_) => crate::said!("the drawing was closed or replaced before there was the room to save it, so no file was written"),
            Stage::Made(..) => crate::said!("the file was not written, so there is no save to finish"),
            Stage::Lost => crate::said!("the file was written, but the drawing could not be told of it, so it stays unsaved"),
        };
        Err(failed(cmd, words))
    }
}

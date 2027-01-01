//! What a thread is given to read a file into a session of its own.

use std::path::{Path, PathBuf};

use diacraft_engine::{Session, guard};
use serde_json::json;

use super::opening::Reader;
use super::{Failure, OpenKind, OpenRequest, Opened};
use crate::app::DiacraftApp;
use crate::state::drawings::{OpenFiles, Place};
use crate::stencils::stencil_files::{OpenFile, reopen};

/// What a thread is given to read a file into a session of its own.
pub(super) struct ToRead {
    path: PathBuf,
    kind: OpenKind,
    reader: Reader,
    /// The stencil files that are opened again beside the drawing.
    stencils: Vec<OpenFile>,
    /// The files of the open drawings: one of them is not read a second time.
    open: OpenFiles,
    /// Why no tab can be added for the drawing, in words, so that nothing is read in vain.
    no_tab: Option<String>,
}

impl ToRead {
    /// Reads the file, on whichever thread calls. A panic is caught, and is an answer.
    pub(super) fn read(self) -> Result<Opened, Failure> {
        guard::catch_panic(|| self.read_it()).unwrap_or_else(|msg| Err(Failure::Panicked(msg)))
    }

    fn read_it(self) -> Result<Opened, Failure> {
        if let Some(open) = self.open.holding(&self.path) {
            return Err(Failure::OpenAlready(open));
        }
        if let Some(why) = self.no_tab {
            return Err(Failure::NoTab(why));
        }
        let mut opened = match self.kind {
            OpenKind::Open { edit_template } => (self.reader)(&self.path, edit_template),
            OpenKind::NewFromTemplate => new_from_template_in_new_session(&self.path),
            OpenKind::Copy { edit_template } => read_copy_in_new_session(&self.path, edit_template),
        }?;
        opened.stencil_notes = reopen(&mut opened.session, &self.stencils);
        // A program that waits on the control channel is told too: the answer of the open lists the stencils that were left out.
        if !opened.stencil_notes.is_empty()
            && let Some(answer) = opened.result.as_object_mut()
        {
            answer.insert("stencil_notes".to_owned(), json!(opened.stencil_notes));
        }
        Ok(opened)
    }
}

impl DiacraftApp {
    /// What the thread that reads the file of `request` is given, as the window is now. The stencils the window has open are opened again in the session the thread makes, as the window holds them
    /// where their files are as they were (`stencil_files.rs`).
    pub(super) fn to_read(&self, request: &OpenRequest) -> ToRead {
        let beside = request.place == Place::Tab && !self.gives_way();
        // A copy and a new drawing made from a template file are drawings of their own, however often the file is open.
        let once = request.place == Place::Tab && matches!(request.kind, OpenKind::Open { .. });
        ToRead {
            path: request.path.clone(),
            kind: request.kind,
            reader: self.opening.reader,
            stencils: self.stencil_paths(beside),
            open: if once { self.open_files() } else { OpenFiles::default() },
            no_tab: if beside { self.room_for_another().err() } else { None },
        }
    }
}

/// Reads the file at `path` as a copy, a new drawing with no file, in a session of its own (Open a copy).
fn read_copy_in_new_session(path: &Path, edit_template: bool) -> Result<Opened, Failure> {
    let text = path.to_str().ok_or(Failure::NotText)?;
    let mut session = Session::new();
    let result = session.execute("file.open", &json!({ "path": text, "as_copy": true, "edit_template": edit_template })).map_err(Failure::Refused)?;
    Ok(Opened { session, result, stencil_notes: Vec::new() })
}

/// Makes a new drawing from the template file at `path` in a session of its own (`file.new {template}`): the file is read here, off the window's thread.
fn new_from_template_in_new_session(path: &Path) -> Result<Opened, Failure> {
    let text = path.to_str().ok_or(Failure::NotText)?;
    let mut session = Session::new();
    let result = session.execute("file.new", &json!({ "template": text })).map_err(Failure::Refused)?;
    Ok(Opened { session, result, stencil_notes: Vec::new() })
}

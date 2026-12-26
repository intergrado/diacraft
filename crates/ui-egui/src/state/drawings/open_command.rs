//! `window.openDrawing {path | template | sample}`: a program opens a drawing in a tab of its own.

use std::path::PathBuf;
use std::sync::mpsc::Sender;

use diacraft_engine::{EngineError, Result, shown, template};
use egui::Context;
use serde_json::{Map, Value, json};

use super::Place;
use crate::app::DiacraftApp;
use crate::commands::{bad, optional_text};
use crate::files::file_open::{OpenKind, OpenRequest, Origin};
use crate::host::control::ControlReply;

/// The command's id.
pub(crate) const ID: &str = "window.openDrawing";

/// Its parameters: a request names one of them.
const KEYS: [&str; 3] = ["path", "template", "sample"];

/// What a request asks for.
enum Wanted {
    /// A file: a drawing, or a template that a new drawing is made from.
    File(PathBuf, OpenKind),
    /// A built-in template or a sample, by the parameters of `file.new`.
    New(Value),
}

impl DiacraftApp {
    /// The command on the control channel. A file is read on a thread, and `reply` is answered when the reading ends. → whether that is so; `false` for a drawing that is made at once, which
    /// [`DiacraftApp::open_drawing_command`] does.
    pub(crate) fn control_open_drawing(&mut self, ctx: &Context, params: &Value, reply: &Sender<ControlReply>) -> std::result::Result<bool, String> {
        let given = params.as_object().ok_or_else(|| bad(ID, "parameters must be a JSON object").to_string())?;
        if let Some(key) = given.keys().find(|key| !KEYS.contains(&key.as_str())) {
            return Err(bad(ID, format!("unknown parameter `{}`; the command takes: {}", shown(key, 64), KEYS.join(", "))).to_string());
        }
        let Wanted::File(path, kind) = wanted(given).map_err(|error| error.to_string())? else { return Ok(false) };
        if !self.gives_way() {
            self.switch_verdict().map_err(|reason| refused(reason).to_string())?;
        }
        self.start_request(ctx, OpenRequest { path, kind, place: Place::Tab, origin: Origin::Program, reply: Some(reply.clone()) })?;
        Ok(true)
    }

    /// The command where its caller waits for it. → the answer of `file.open` or `file.new`, and the number of the drawing.
    pub(crate) fn open_drawing_command(&mut self, params: &Map<String, Value>) -> Result<Value> {
        let made = match wanted(params)? {
            Wanted::File(path, kind) => self.open_in_a_tab_now(&path, kind),
            Wanted::New(params) => self.new_in_a_tab(&params).map(|mut made| {
                self.name_the_drawing_in(&mut made);
                made
            }),
        };
        made.map_err(|error| if let EngineError::Disabled { reason, .. } = error { refused(reason) } else { error })
    }
}

fn refused(reason: String) -> EngineError {
    EngineError::Disabled { cmd: ID.to_owned(), reason }
}

/// What the request names: a file, a built-in template or a sample, one of them.
fn wanted(params: &Map<String, Value>) -> Result<Wanted> {
    let [path, template, sample] = KEYS.map(|key| optional_text(ID, params, key));
    match (path?, template?, sample?) {
        (Some(path), None, None) => Ok(Wanted::File(PathBuf::from(path), OpenKind::Open { edit_template: false })),
        // A template that is a file is read as a file to open is. Any other word is the engine's to know or to refuse.
        (None, Some(key), None) if template::find(key).is_none() && template::is_path(key) => {
            Ok(Wanted::File(PathBuf::from(key), OpenKind::NewFromTemplate))
        }
        (None, Some(key), None) => Ok(Wanted::New(json!({"template": key}))),
        (None, None, Some(id)) => Ok(Wanted::New(json!({"sample": id}))),
        _ => Err(bad(ID, "give one of `path`, `template` and `sample`")),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/open_command/tests.rs"]
mod tests;

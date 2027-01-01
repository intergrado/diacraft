//! The drawing a request names: an open drawing by its number in the window's state, which is worked on where it is and does not come to the front.
//!
//! A request that names none means the one in front. What a command does to a drawing goes through [`DiacraftApp::execute`] as it does in front, with its own undo steps and
//! revision. The window's own commands work on what is on the screen, so they are refused for a drawing that is not.

use diacraft_engine::EngineError;
use serde_json::{Map, Value};

use super::{ControlReply, ControlRequest};
use crate::app::{DiacraftApp, Stage};
use crate::commands::find_ui_command;
use crate::state::drawings::DrawingId;

/// The key of a request that names a drawing.
pub(super) const KEY: &str = "drawing";

/// The window's command that closes a drawing: its own parameters name the drawing, so it is not refused for one that is not in front.
const CLOSE: &str = "window.closeDrawing";

/// The commands that take the window's copy.
const PASTES: [&str; 2] = ["edit.paste", "master.paste"];

/// How the ids of the commands begin that read or change the settings of the spelling check.
const PROOFING: [&str; 4] = ["spelling.", "dictionary.", "proofing.", "language."];

/// Most levels of commands that hold commands (`command.batch`, `document.run`) that are looked into. The engine refuses a batch in a batch.
const MOST_LEVELS: usize = 8;

impl DiacraftApp {
    /// The open drawing that `value`, the `drawing` of a request, names: `None` for the one in front, which a request with no number means too.
    pub(super) fn drawing_behind(&self, value: Option<&Value>) -> Result<Option<DrawingId>, String> {
        let Some(value) = value.filter(|value| !value.is_null()) else { return Ok(None) };
        let number = value.as_u64().ok_or_else(|| "`drawing` must be a whole number: a number the window's state lists under drawings".to_owned())?;
        let id = self.drawings.open_with(number).ok_or_else(|| self.no_such_drawing(number))?;
        Ok((self.drawings.front() != Some(id)).then_some(id))
    }

    fn no_such_drawing(&self, number: u64) -> String {
        let open: Vec<String> = self.drawings.open_numbers().map(|open| open.to_string()).collect();
        format!("No drawing {number} is open: the window's state lists them under drawings, which are {} now.", open.join(", "))
    }

    /// Runs `command` for `request` in the drawing in front, as the window does. A paste takes the newest copy of the window.
    pub(super) fn execute_in_front(&mut self, request: &ControlRequest, command: &str, params: &Value) -> ControlReply {
        self.execute_with_newest_copy(command, params).map_err(|e| request.refused(&e))
    }

    /// Runs `command` for `request` in the open drawing `id`, which stays where it is. What only the drawing in front can do is refused in words, and changes nothing.
    pub(super) fn run_behind(&mut self, request: &ControlRequest, id: DrawingId, command: &str, params: &Value) -> ControlReply {
        if command == CLOSE {
            return self.execute_in_front(request, command, &naming(id, params)?);
        }
        if works_on_the_front(command) {
            let reason = format!("This works on the drawing in front: show drawing {} first (window.showView).", id.0);
            return Err(EngineError::Disabled { cmd: command.to_owned(), reason }.to_string());
        }
        let proofing = holds(command, params, MOST_LEVELS, |id| PROOFING.iter().any(|start| id.starts_with(start)));
        let done = self.work_behind(id, proofing, |app| {
            app.run_probe(Stage::Behind(command));
            app.execute_with_newest_copy(command, params)
        });
        // The number was looked up in this request, and no request runs inside another.
        done.unwrap_or_else(|| Err(EngineError::Internal { cmd: command.to_owned(), msg: "the drawing could not be worked on".to_owned() }))
            .map_err(|e| request.refused(&e))
    }

    fn execute_with_newest_copy(&mut self, command: &str, params: &Value) -> diacraft_engine::Result<Value> {
        if holds(command, params, MOST_LEVELS, |id| PASTES.contains(&id)) {
            self.take_newest_copy()?;
        }
        self.execute(command, params)
    }
}

/// The parameters of a request but for its `drawing`. The command they are for takes none, so the first that is left is enough for it to refuse, and its value is not copied.
pub(super) fn first_other_key(params: &Map<String, Value>) -> Value {
    Value::Object(params.keys().find(|key| *key != KEY).map(|key| (key.clone(), Value::Null)).into_iter().collect())
}

/// Whether `command` works on what is on the screen: every command of the window's own, and those that put another drawing in the place of the one in front.
fn works_on_the_front(command: &str) -> bool {
    matches!(command, "file.new" | "file.open") || find_ui_command(command).is_some()
}

/// The parameters of the command that closes a drawing, with the drawing `id` named in them. Refused when they name another one.
fn naming(id: DrawingId, params: &Value) -> Result<Value, String> {
    let mut named = params.clone();
    let Some(given) = named.as_object_mut() else { return Ok(named) };
    match given.get(KEY).filter(|value| !value.is_null()) {
        Some(other) if other.as_u64() != Some(u64::from(id.0.get())) => {
            Err(format!("`drawing` names drawing {}, and the parameters of `{CLOSE}` name another one: name the drawing once.", id.0))
        }
        _ => {
            given.insert(KEY.to_owned(), id.0.get().into());
            Ok(named)
        }
    }
}

/// Whether `command` with `params` is one that `is` says yes to, or holds such a command, looked for `levels` deep.
fn holds(command: &str, params: &Value, levels: usize, is: fn(&str) -> bool) -> bool {
    if is(command) {
        return true;
    }
    let Some(levels) = levels.checked_sub(1) else { return false };
    let of = |step: &Value| {
        let inner = step.get("params").unwrap_or(&Value::Null);
        step.get("command").and_then(Value::as_str).is_some_and(|command| holds(command, inner, levels, is))
    };
    match command {
        "command.batch" => params.get("commands").and_then(Value::as_array).is_some_and(|steps| steps.iter().any(of)),
        "document.run" => of(params),
        _ => false,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/host/control/in_drawing/tests.rs"]
mod tests;

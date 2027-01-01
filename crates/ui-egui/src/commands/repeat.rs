//! `edit.repeat`: F4, and Ctrl+Y and the button beside Undo while nothing is to be redone (`features/repeat.rs`).

use diacraft_engine::Result;
use egui::Key;
use serde_json::{Map, Value};

use super::UiCommand;
use crate::app::DiacraftApp;

pub(super) const REPEAT_ROWS: &[UiCommand] =
    &[UiCommand { id: "edit.repeat", label: "Repeat", menu: &["Edit"], shortcut: Some("F4"), params: "none" }];

impl DiacraftApp {
    /// Why Repeat cannot run: nothing was recorded for the step that is last, or something is to be redone.
    pub(super) fn repeat_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        (id == "edit.repeat").then(|| self.repeatable_step().map(|_| ()).ok_or_else(|| "there is nothing to repeat".to_owned()))
    }

    /// The command that the key `key` of the command `id` runs now: Ctrl+Y repeats once nothing is to be redone, where Ctrl+Shift+Z has nothing but Redo.
    pub(super) fn key_runs(&self, id: &'static str, key: Key) -> &'static str {
        let redo_left = || self.session().history().is_some_and(|h| h.next_redo_label().is_some());
        if id == "edit.redo" && key == Key::Y && !redo_left() { "edit.repeat" } else { id }
    }

    pub(super) fn repeat_command(&mut self, id: &str, _p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "edit.repeat" => self.repeat_again().map(Some),
            _ => Ok(None),
        }
    }
}

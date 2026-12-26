//! A save made and written beside the window's session, begun and finished by the window: what follows it is what follows the command.

use diacraft_engine::{MadeSave, Result, SaveJob};
use egui::Context;
use serde_json::Value;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Begins the save `command` of the drawing on view ([`diacraft_engine::Session::begin_save`]). A label being typed is sent first, as for the command itself.
    ///
    /// # Errors
    /// What the command answers for a save that can be refused before its file is made.
    pub fn begin_save(&mut self, command: &str, params: &Value) -> Result<SaveJob> {
        if crate::commands::ends_text_edit(command) && !self.acts_on_the_box_text(command) {
            self.commit_pending_text();
        }
        self.session.begin_save(command, params)
    }

    /// Finishes a save that was made and written, on whatever thread ([`diacraft_engine::Session::finish_save`]), and does what follows a save of the drawing by the command: the status bar says
    /// it, with the folder that does not confirm its files, the recovery copy goes or stays, and what waited on the save goes on. A save whose drawing was closed or replaced is nothing to the
    /// drawing on view, and is told in the engine's words.
    ///
    /// # Errors
    /// What the command answers for a file that was not written: the drawing is as it was, unsaved, and the caller tells it.
    pub fn finish_save(&mut self, ctx: &Context, made: MadeSave) -> Result<Value> {
        let is_of_the_drawing = made.call().is_some_and(|(command, _)| matches!(command, "file.save" | "file.save_as"));
        let result = self.finish_made(made);
        if let Ok(done) = &result
            && is_of_the_drawing
            && !drawing_is_gone(done)
        {
            self.after_save(ctx, done);
        }
        result
    }

    /// Finishes a save that was made and written, and does what follows its command, whoever asked for it.
    pub(super) fn finish_made(&mut self, made: MadeSave) -> Result<Value> {
        let called = made.call();
        let result = self.session.finish_save(made);
        if let Ok(done) = &result
            && drawing_is_gone(done)
        {
            let words = done.get("warnings").and_then(|said| said.get(0)).and_then(Value::as_str).unwrap_or_default();
            self.set_notice(words);
        } else if let Some((command, params)) = called {
            self.after_command(command, &params, &result);
        }
        result
    }
}

/// Whether `done`, the answer of a save, says that its drawing was closed or replaced meanwhile.
pub(super) fn drawing_is_gone(done: &Value) -> bool {
    done.get("drawing_gone").is_some()
}

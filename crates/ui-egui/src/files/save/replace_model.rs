//! The card Replace the Model?: it asks before a save or an export would take from a BPMN file what DiaCraft did not open.
//!
//! The words and the lines of the list are what the refusal gave. **Save Under Another Name...**, which Enter does, asks for a name again; **Replace** runs what was refused again with
//! `drop_unread`; **Cancel** and Escape write nothing and end what waited on the save.

use std::path::Path;

use diacraft_engine::EngineError;
use diacraft_engine::file_access::ScopeHandle;
use diacraft_i18n::tl;
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::window::theme::Tokens;

/// The question on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReplaceModel {
    /// The words over the list.
    pub(crate) words: String,
    /// What the save would take from the file, a line for each.
    pub(crate) lines: Vec<String>,
    /// What to run again.
    pub(crate) again: ModelSave,
}

/// What the refusal stopped: a Save As, or an export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ModelSave {
    SaveAs { path: String, force: bool, drop_macros: bool },
    Export { path: String, params: Value },
}

impl DiacraftApp {
    /// Raises the card. The roots in force are kept with it, as with the other questions of a save.
    pub(crate) fn ask_replace_model(&mut self, ctx: &Context, question: ReplaceModel) {
        self.saving.model = Some(question);
        self.saving.model_scope = ScopeHandle::capture();
        ctx.request_repaint();
    }

    /// What a Save As to `path` that did not work says: the card when the file holds what the save would remove, else the failure.
    pub(super) fn save_as_refused(&mut self, ctx: &Context, error: EngineError, path: &str, force: bool, drop_macros: bool) {
        match error {
            EngineError::RemovesUnread { words, lines, .. } => {
                let again = ModelSave::SaveAs { path: path.to_owned(), force, drop_macros };
                self.ask_replace_model(ctx, ReplaceModel { words, lines, again });
            }
            other => self.save_failed(&other),
        }
    }

    /// The outcome of an export to `path` with the parameters and roots `asked`, or none when it was refused for what the file holds: the card is raised for it. The card is answered under
    /// those roots, not under the ones of the frame that reads the outcome, which are the window's own.
    pub(crate) fn unless_asked_to_replace(
        &mut self,
        ctx: &Context,
        outcome: Result<Value, EngineError>,
        path: &Path,
        asked: (Value, ScopeHandle),
    ) -> Option<Result<Value, EngineError>> {
        let (params, scope) = asked;
        match outcome {
            Err(EngineError::RemovesUnread { words, lines, .. }) => {
                let again = ModelSave::Export { path: path.to_string_lossy().into_owned(), params };
                scope.run(|| self.ask_replace_model(ctx, ReplaceModel { words, lines, again }));
                None
            }
            other => Some(other),
        }
    }

    /// The card over the window, and what its buttons do.
    pub(crate) fn replace_model_prompt(&mut self, ctx: &Context, t: Tokens) {
        let Some(question) = self.saving.model.clone() else { return };
        let card = Card {
            id: "card_replace_model",
            heading: tl!("Replace the Model?"),
            detail: &question.words,
            buttons: &[
                (tl!("Save Under Another Name..."), "replace_model.save_as", true),
                (tl!("Replace"), "replace_model.replace", true),
                (tl!("Cancel"), "replace_model.cancel", true),
            ],
            cancel: 2,
        };
        let pressed = self.show_card_with_list(ctx, t, &card, Some(("replace_model.list", question.lines.as_slice())));
        let answer = pressed.or_else(|| crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open).then_some(0));
        let Some(answer) = answer else { return };
        self.saving.model = None;
        match answer {
            0 => self.save_under_another_name(ctx, &question.again),
            1 => self.replace_the_model(ctx, question.again),
            _ => self.saving.after = None,
        }
    }

    fn save_under_another_name(&mut self, ctx: &Context, again: &ModelSave) {
        match again {
            ModelSave::SaveAs { .. } => self.save_as_waited_on(ctx),
            ModelSave::Export { .. } => self.export_dialog(ctx),
        }
    }

    fn replace_the_model(&mut self, ctx: &Context, again: ModelSave) {
        match again {
            ModelSave::SaveAs { path, force, drop_macros } => self.save_text_dropping(ctx, &path, force, drop_macros, true),
            ModelSave::Export { path, params } => self.export_run(ctx, &path, dropping_unread(params), false),
        }
    }
}

/// `params` with `drop_unread`, which lets the run go on. Parameters that are no object stay as they were.
fn dropping_unread(mut params: Value) -> Value {
    if let Some(map) = params.as_object_mut() {
        map.insert("drop_unread".to_owned(), json!(true));
    }
    params
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/save/replace_model/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/save/replace_model/seams.rs"]
mod seams;

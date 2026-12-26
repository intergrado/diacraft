//! What the Replace the Model? card lets the tests do, behind the `test-support` feature: raise it with words and lines of their own.

use egui::Context;
use serde_json::json;

use super::{ModelSave, ReplaceModel};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Raises the card for a Save As to `path`, with these words and lines.
    pub fn ask_replace_model_for_test(&mut self, ctx: &Context, words: &str, lines: Vec<String>, path: &str) {
        let again = ModelSave::SaveAs { path: path.to_owned(), force: false, drop_macros: false };
        self.ask_replace_model(ctx, ReplaceModel { words: words.to_owned(), lines, again });
    }

    /// Raises the card for an export to `path`, with these words and lines.
    pub fn ask_replace_export_for_test(&mut self, ctx: &Context, words: &str, lines: Vec<String>, path: &str) {
        let again = ModelSave::Export { path: path.to_owned(), params: json!({ "path": path, "pages": "all" }) };
        self.ask_replace_model(ctx, ReplaceModel { words: words.to_owned(), lines, again });
    }
}

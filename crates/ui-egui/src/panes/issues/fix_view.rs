//! The one fix an issue offers (`process.issues`' `fix`).

use diacraft_i18n::n_;
use serde_json::Value;

/// The one fix an issue offers (`process.issues`' `fix`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FixView {
    pub action: String,
    pub command: String,
    pub params: Value,
}

impl FixView {
    /// The button's words in English, which the pane translates where it draws them; `None` for an action that this build does not know, whose issue has no button.
    pub(super) fn words(&self) -> Option<&'static str> {
        Some(match self.action.as_str() {
            "delete_connector" => n_!("Delete Connector"),
            "change_to_message_flow" => n_!("Change to Message Flow"),
            "change_to_sequence_flow" => n_!("Change to Sequence Flow"),
            "select_both" => n_!("Select Both"),
            "select_all" => n_!("Select All of Them"),
            "edit_text" => n_!("Edit Text"),
            "create_page" => n_!("Create Its Page"),
            _ => return None,
        })
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/issues/fix_view/tests.rs"]
mod tests;

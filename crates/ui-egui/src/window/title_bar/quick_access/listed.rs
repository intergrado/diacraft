//! The commands the arrow after the toolbar lists, and what Options offers first under Popular Commands.

/// New, Open, Save, Print, Undo, Redo, Spelling and Find, in the menu's order.
pub(crate) const LISTED: [Listed; 8] = [
    Listed { row: "QuickAccessNew", id: "file.new", remove: r#"{"remove":"file.new"}"# },
    Listed { row: "QuickAccessOpen", id: "window.openView", remove: r#"{"remove":"window.openView"}"# },
    Listed { row: "QuickAccessSave", id: "file.save", remove: r#"{"remove":"file.save"}"# },
    Listed { row: "QuickAccessPrint", id: "file.print", remove: r#"{"remove":"file.print"}"# },
    Listed { row: "QuickAccessUndo", id: "edit.undo", remove: r#"{"remove":"edit.undo"}"# },
    Listed { row: "QuickAccessRedo", id: "edit.redo", remove: r#"{"remove":"edit.redo"}"# },
    Listed { row: "QuickAccessSpelling", id: "Spelling", remove: r#"{"remove":"Spelling"}"# },
    Listed { row: "QuickAccessFind", id: "FindDialog", remove: r#"{"remove":"FindDialog"}"# },
];

/// One command of the list.
pub(crate) struct Listed {
    /// The id of its row in the arrow's menu.
    pub row: &'static str,
    /// The id the toolbar keeps: the control's, or the command's.
    pub id: &'static str,
    /// The parameters the row sends to `window.quickAccess` while the command stands on the toolbar.
    pub remove: &'static str,
}

/// The command of the arrow's row `row`, if it is one.
pub(super) fn listed(row: &str) -> Option<&'static Listed> {
    LISTED.iter().find(|listed| listed.row == row)
}

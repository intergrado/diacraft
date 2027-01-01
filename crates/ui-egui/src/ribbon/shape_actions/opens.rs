//! What a menu item that answers `opens` does in the window: the dialog that the shape's master declares for the row, else what the word of its command number names.

use diacraft_engine::draw::actions::{item, row_dialog};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::dialogs::page_setup::DialogTab;

/// The command of the window that opens what each word names, with its parameters; the Page Setup dialog is told the page too ([`open`]).
const COMMANDS: [(&str, &str, &str); 8] = [
    ("shape_data", "window.pane", r#"{"pane":"shape_data","shown":true}"#),
    ("document_properties", "window.backstage", r#"{"page":"Info"}"#),
    ("field", "window.field", "{}"),
    ("format_line", "format.options", r#"{"section":"Line"}"#),
    ("format_text", "window.textDialog", r#"{"tab":"Font"}"#),
    ("text_tool", "tool.text", "{}"),
    ("page_width", "view.fitWidth", "{}"),
    ("hyperlinks", "window.hyperlinks", "{}"),
];

/// Opens what the item of the row `row` of the shape `id` of `page`, or with no `id` of the page's own row, said it opens, with `word` the word it answered.
pub(super) fn open(app: &mut DiacraftApp, page: u32, id: Option<u32>, row: &str, word: &str) {
    // A dialog that the master declares for the row shares no word with a command number, which the engine says apart: the row is then the master's own.
    let declared = id.and_then(|id| {
        let doc = app.session.document().filter(|doc| item(doc, page, id, row).is_ok_and(|item| item.own.is_some()))?;
        row_dialog(doc, page, id, row).map(|dialog| (id, dialog))
    });
    if let Some((id, dialog)) = declared {
        app.open_shape_dialog(page, id, dialog);
        return;
    }
    if word == "group_window" {
        // The menu of a page's own rows greys the call: a page is no group.
        if let Some(id) = id {
            app.open_group_of_person(page, id);
        }
        return;
    }
    let called = if word == "page_setup" {
        Some(("window.pageSetup", json!({ "tab": DialogTab::PageSize.name(), "page": page })))
    } else {
        let found = COMMANDS.iter().find(|(known, ..)| *known == word);
        found.and_then(|(_, command, args)| Some((*command, serde_json::from_str::<Value>(args).ok()?)))
    };
    if let Some((command, params)) = called
        && let Err(e) = app.execute(command, &params)
    {
        app.say_failure(&e);
    }
}

//! The commands that act on the shape whose text is edited and leave its editor open, and Ctrl+Z in an editor nothing has been typed in:
//! what was typed is sent first, as its own step, the command makes its own, and the editor opens again where it was before a frame is drawn.

use serde_json::Value;

use super::reopen::Editor;
use crate::app::DiacraftApp;

/// The commands that end a text edit and yet run over an open editor, from their keys: each sends the text itself (`commands.rs`, `ends_text_edit`).
const SEND_THE_TEXT: [&str; 9] = [
    "window.presentation",
    "clipboard.duplicate",
    "window.nextView",
    "window.previousView",
    "window.closeView",
    "window.arrangeAll",
    "window.cascade",
    "window.maximizeView",
    "window.restoreView",
];

/// The editor open as a command begins, to open again where it was.
pub(crate) struct Kept {
    editor: Editor,
    /// The characters selected in it, or the caret.
    range: Option<(usize, usize)>,
}

impl DiacraftApp {
    /// Whether the key of the command `id` acts while a shape's text box holds the keyboard: the commands that send the text first, Ctrl+Z over a box nothing was typed in,
    /// and Format Painter, which works in the text.
    pub(crate) fn runs_over_the_editor(&self, id: &str) -> bool {
        SEND_THE_TEXT.contains(&id) || (id == "edit.undo" && self.editor_untouched()) || (id == "format.painter" && self.painter_fits_the_box())
    }

    /// The editor the command `id` with `params` leaves open: a quarter turn, a flip or an order command on the shape edited, as a person or a program runs it (not KeyTips, whose Alt ends
    /// the edit), and a person's Undo while nothing has been typed in the box. `None` for any other.
    pub(crate) fn editor_kept_open(&self, id: &str, params: &Value) -> Option<Kept> {
        let editor = self.editor_now()?;
        let by_keys = self.ui.step_selection.by_keytips && !self.in_control_request;
        let keeps = match id {
            "edit.undo" => !self.in_control_request && self.editor_untouched(),
            "shape.order" | "shape.flip" => !by_keys && acts_on(params, &editor),
            "shape.rotate" => !by_keys && quarter_turn(params) && acts_on(params, &editor),
            _ => false,
        };
        keeps.then(|| Kept { editor, range: self.box_selection() })
    }

    /// Opens the editor `kept` again where it was. It stays closed when the command took the shape away, locked its text or went to another page.
    pub(crate) fn open_editor_where_it_was(&mut self, kept: &Kept) {
        if self.ui.edit.text.is_none() && self.page_on_view() == Some(kept.editor.page) {
            self.open_editor_again(&kept.editor, kept.range);
        }
    }

    /// Whether a shape's editor is open with nothing typed in it since it opened.
    fn editor_untouched(&self) -> bool {
        self.ui.edit.text.as_ref().is_some_and(|editing| editing.new.is_none() && !editing.review && !editing.typed.touched())
    }
}

/// Whether `shape.order`, `shape.flip` or `shape.rotate` with `params` names the shape edited, or one selected round it, on its page.
fn acts_on(params: &Value, editor: &Editor) -> bool {
    let on_its_page = params.get("page").and_then(Value::as_u64).is_none_or(|page| page == u64::from(editor.page));
    let mut named = params.get("ids").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_u64);
    on_its_page && named.any(|id| id == u64::from(editor.shape) || editor.selected.iter().any(|selected| u64::from(*selected) == id))
}

/// Whether `shape.rotate` with `params` turns by a quarter turn either way, not to an angle.
fn quarter_turn(params: &Value) -> bool {
    params.get("angle").is_none_or(Value::is_null)
        && params.get("by").and_then(Value::as_f64).is_some_and(|by| (by.rem_euclid(180.0) - 90.0).abs() < 1e-9)
}

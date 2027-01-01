//! The window commands of the drawing's patterns: the dialog New Pattern and Pattern Properties, and Delete Pattern, which asks first and cuts one too.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, optional_text, optional_whole};
use crate::app::DiacraftApp;

/// The patterns of the drawing.
pub(super) const PATTERN_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.patternProperties",
        label: "New Pattern",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "kind: text, optional, fill (the default), line or line_end. New Pattern opens with this type chosen; pattern: whole number, optional, the id of a pattern of the \
                 drawing (pattern.list). Pattern Properties opens for it. OK sends one pattern.new, or one pattern.properties with what changed, and Cancel nothing; close: true to \
                 close the dialog without sending anything",
    },
    UiCommand {
        id: "window.deletePattern",
        label: "Delete Pattern",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pattern: whole number, the id of a pattern of the drawing (pattern.list). One that no shape has is deleted at once (pattern.delete), and for one that shapes have a \
                 card asks first. Its OK deletes the pattern and leaves the shapes as they are, drawn with a solid fill or line or no line end, and Cancel changes nothing; cut: true to \
                 cut the pattern in the same way (master.cut); close: true to close the card without deleting anything",
    },
];

impl DiacraftApp {
    /// Whether the pattern command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn patterns_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        matches!(id, "window.patternProperties" | "window.deletePattern").then(|| self.drawing_verdict())
    }

    /// Runs the pattern command `id`; `None` for an id of another area.
    pub(super) fn patterns_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        let closes = |p: &Map<String, Value>| flag(id, p, "close").map(|close| close.unwrap_or(false));
        match id {
            "window.patternProperties" if closes(p)? => self.close_pattern_dialog(),
            "window.patternProperties" => self.open_pattern_dialog(optional_text(id, p, "kind")?, optional_whole(id, p, "pattern")?)?,
            "window.deletePattern" if closes(p)? => self.ui.delete_pattern = None,
            "window.deletePattern" => {
                let pattern = optional_whole(id, p, "pattern")?.ok_or_else(|| bad(id, "missing `pattern`"))?;
                self.ask_delete_pattern(pattern, flag(id, p, "cut")?.unwrap_or(false))?;
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}

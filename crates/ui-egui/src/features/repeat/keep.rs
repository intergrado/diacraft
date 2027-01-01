//! Recording what a person did: from the commands the window runs, and from the words a person typed into a shape.

use diacraft_engine::draw::shown_text_view;
use serde_json::Value;

use super::{Action, Record};
use crate::app::DiacraftApp;

/// The window's commands that stand for one engine command, whose step is theirs.
const STAND_FOR: &[&str] =
    &["clipboard.duplicate", "clipboard.paste", "shapes.insertSelected", "window.insertPicture", "window.symbol", "window.symbols"];

impl DiacraftApp {
    /// The command `id` made a step: what it did is kept for Repeat when a person ran it and it can go again, once the outermost command has ended.
    pub(crate) fn repeat_saw(&mut self, id: &str, params: &Value, answer: &Value) {
        if !self.records_for_repeat() {
            return;
        }
        let Some((command, action)) = Action::of(id, params, answer, self.ui.repeat.typed) else { return };
        let Some((mark, label)) = self.session.newest_change() else { return };
        self.ui.repeat.pending = Some(Record { command, generation: self.ui.generation, mark, label, action });
    }

    /// The outermost command `id` has ended: what an inner command of it recorded is the record, when `id` is that command or stands for it.
    pub(crate) fn repeat_ended(&mut self, id: &str) {
        // A change of the selection is the same change whatever window command wrapped it (Ctrl+B, the Format pane, an arrow key).
        if let Some(pending) = self.ui.repeat.pending.take()
            && (pending.command == id || STAND_FOR.contains(&id) || matches!(pending.action, Action::Change { .. }))
        {
            self.ui.repeat.record = Some(pending);
        }
    }

    /// A person's typing made a step in the text of shape `id` of `page`: the words the shape now shows are kept. A shape with fields is not recorded, since a field's words
    /// are its own shape's, and neither is one with no words.
    pub(crate) fn repeat_words(&mut self, page: u32, id: u32) {
        if !self.records_for_repeat() {
            return;
        }
        let view = self.session.document().and_then(|doc| shown_text_view(doc, page, id));
        let Some(view) = view.filter(|view| view.fields.is_empty() && !view.chars.is_empty()) else { return };
        let Some((mark, label)) = self.session.newest_change() else { return };
        let record = Record { command: "shape.set_text", generation: self.ui.generation, mark, label, action: Action::Words(view.chars) };
        self.ui.repeat.record = Some(record);
    }

    /// A new text box made with its words was the last thing a person did: Repeat makes the same box again.
    pub(crate) fn repeat_text_box(&mut self, params: Value) {
        if !self.records_for_repeat() {
            return;
        }
        let Some((mark, label)) = self.session.newest_change() else { return };
        let record =
            Record { command: "text.box", generation: self.ui.generation, mark, label, action: Action::Make { command: "text.box", params } };
        self.ui.repeat.record = Some(record);
    }

    /// Runs `run`, a program's command that waited for a file: nothing it does is recorded.
    pub(crate) fn without_recording<T>(&mut self, run: impl FnOnce(&mut DiacraftApp) -> T) -> T {
        let was = std::mem::replace(&mut self.ui.repeat.muted, true);
        let out = run(self);
        self.ui.repeat.muted = was;
        out
    }

    /// Runs `run`, a value a person typed in the Size & Position pane: the turn it makes is repeated, where a turn by a key or by the handle is not.
    pub(crate) fn typed_in_the_pane<T>(&mut self, run: impl FnOnce(&mut DiacraftApp) -> T) -> T {
        let was = std::mem::replace(&mut self.ui.repeat.typed, true);
        let out = run(self);
        self.ui.repeat.typed = was;
        out
    }

    /// Whether what runs now is recorded: a person's, not a request of the control channel, and not a repeat's own.
    pub(super) fn records_for_repeat(&self) -> bool {
        !self.ui.repeat.muted && !self.in_control_request
    }
}

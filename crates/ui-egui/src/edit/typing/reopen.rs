//! The text editor a command closed, opened again when an Undo takes the command's step back (one Undo of a
//! Duplicate chosen while a shape's text was edited takes the copy away and opens the original's editor again).
//!
//! **No drawing file holds it, and it goes with the drawing whose steps it is about.** For a step that closed an editor the window keeps the editor (the page, the shape and what was selected) with a mark of
//! the state the step left: how many steps Undo could take back, the step's name, and every page as it then was. Before an Undo the mark of the drawing as it is
//! is looked up. **The pages are compared by identity, not by what they hold**: a Save and a View setting are no step and leave them as they are, any step that
//! changes a page makes a new one, and an Undo or a Redo gives back the very pages a step left. At most [`MOST_KEPT`] are kept, the oldest going first. Every command
//! that changes the drawing and closes an editor keeps it ([`crate::commands::reopens_editor_on_undo`]); the ones that leave it open are `kept_open.rs`'s.

mod closed_editors;
mod mark;

pub(in crate::edit) use closed_editors::ClosedEditors;
use mark::Mark;

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::text_edit_refusal;
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::edit::EditState;

/// An editor that was open, as much as opening it again needs.
#[derive(Clone)]
pub(crate) struct Editor {
    pub(super) page: u32,
    /// The shape whose text it edits: a member of the shape selected, when a group sends its text to one.
    pub(super) shape: u32,
    pub(super) selected: Vec<u32>,
}

impl DiacraftApp {
    /// The shape editor that is open, as much as opening it again needs: `None` with none, for a box not yet made and for the Spelling window's reading view.
    pub(crate) fn editor_now(&self) -> Option<Editor> {
        let editing = self.ui.edit.text.as_ref().filter(|editing| editing.new.is_none() && !editing.review)?;
        Some(Editor { page: editing.page, shape: editing.id, selected: self.ui.edit.selection().to_vec() })
    }

    /// Keeps `editor`, which a command closed, with the step that it made last, for the step's Undo to open it again.
    pub(crate) fn keep_closed_editor(&mut self, editor: Editor) {
        if let Some(mark) = Mark::of(&self.session) {
            self.ui.edit.closed_editors.keep(mark, editor);
        }
    }

    /// The editor to open again after the command `id`, read before it runs and **after the open text was sent** (it makes a step of its own): for an Undo, the one that the step it takes back closed.
    /// An Undo of several steps (`steps` above 1, the list beside Undo) opens none: an editor is kept with the pages its step left, so only the newest step's can be told before it runs.
    pub(crate) fn editor_to_reopen(&self, id: &str, params: &Value) -> Option<Editor> {
        if id != "edit.undo" || params.get("steps").and_then(Value::as_u64).is_some_and(|steps| steps > 1) {
            return None;
        }
        let now = Mark::of(&self.session)?;
        self.ui.edit.closed_editors.closed_by(&now).cloned()
    }

    /// Opens `editor` again: its page shown, what was selected selected, and `range` characters selected in it, or the caret at the end of the text (the reference application's place for it is not
    /// known). Nothing happens when the shape is not there, its text cannot be edited, the File view covers the drawing, or the simulation view keeps it as it is.
    pub(crate) fn open_editor_again(&mut self, editor: &Editor, range: Option<(usize, usize)>) {
        let editable = self.session.document().is_some_and(|doc| {
            doc.find_shape(Owner::Page(editor.page), editor.shape).is_some() && text_edit_refusal(doc, editor.page, editor.shape).is_none()
        });
        if !editable || self.ui.backstage.is_some() || self.is_drawing_locked() {
            return;
        }
        self.ui.page = Some(editor.page);
        self.ui.edit.gesture = None;
        // The outline of what the command made, which the Undo took away.
        self.ui.edit.after = None;
        self.select(&editor.selected);
        let end = self.text_chars(editor.page, editor.shape).unwrap_or(0);
        self.reopen_text(editor.page, editor.shape, Some(range.unwrap_or((end, end))));
    }
}

/// Moves the editors that steps of the history closed from the view in front to the one that comes there: they are of the drawing, whose steps every view of it shares, and
/// stay with it when another drawing comes to the front.
pub(crate) fn hand_over_closed_editors(from: &mut EditState, to: &mut EditState) {
    to.closed_editors = std::mem::take(&mut from.closed_editors);
}

//! The formats of a text box not yet made: they wait with its text (`typed/box_formats.rs`) and go with `text.box` when it is made, and nothing is sent while the
//! box is open. The controls show them from the drawing the picture of the box is made from.

use std::sync::Arc;

use diacraft_engine::cmd::{LETTER_KEYS, parse_text_format};
use diacraft_engine::doc::Document;
use diacraft_engine::{EngineError, Result};
use serde_json::{Map, Value, json};

use super::NewBox;
use super::typed::Changes;
use super::typed::outlet::make_new_box;
use crate::app::DiacraftApp;
use crate::edit::inch;
use crate::edit::typing::text_view::Source;

/// The drawing the picture of the new box that is open is made from.
pub(crate) struct BoxDrawing {
    pub doc: Arc<Document>,
    pub page: u32,
    /// The shape of `doc` the box will be.
    pub shape: u32,
    /// The characters selected in the box, `(start, end)`, and a caret `start == end`.
    pub range: (usize, usize),
}

impl DiacraftApp {
    /// Whether the text box that is open is a new one, which is no shape yet.
    pub(crate) fn new_box_open(&self) -> bool {
        self.ui.edit.text.as_ref().is_some_and(|editing| editing.new.is_some())
    }

    /// The text box that is open, the `ID` of its shape, and 0 (no shape's) for a new box.
    pub(crate) fn open_box_id(&self) -> Option<u32> {
        self.ui.edit.text.as_ref().map(|editing| editing.id)
    }

    /// The drawing that the picture of the new box that is open is made from, `None` when no new box is open or it cannot be laid out.
    pub(crate) fn new_box_drawing(&mut self) -> Option<BoxDrawing> {
        if !self.new_box_open() {
            return None;
        }
        self.open_box_drawing()
    }

    /// The drawing that the picture of the box that is open is made from, with what was typed and not yet sent; `None` when no box is open or it cannot be laid out.
    pub(crate) fn open_box_drawing(&mut self) -> Option<BoxDrawing> {
        let editing = self.ui.edit.text.as_ref()?;
        let (page, target, changes) = (editing.page, editing.target(), Arc::clone(editing.typed.changes()));
        let end = editing.text.chars().count();
        let range = editing.selection.unwrap_or((end, end));
        let source = Source { session: &self.session, fonts: self.ui.format.shared.as_ref(), generation: self.ui.generation };
        let placed = self.ui.edit.text_canvas.lay_out(&source, target, &changes)?;
        Some(BoxDrawing { doc: Arc::clone(&placed.doc), page, shape: placed.shape, range })
    }

    /// Formats the new box that is open with `params`, keys of `text.format`: the letters selected in it take the letter formats, and all its text, with what is typed
    /// next, the rest. Refused as `text.box` would refuse them, and then the box keeps what it had.
    pub(crate) fn format_new_box(&mut self, mut params: Map<String, Value>) -> Result<()> {
        const CMD: &str = "format.text";
        let refused = |msg: &str| EngineError::BadParams { cmd: CMD.to_owned(), msg: msg.to_owned() };
        // The name of the step is the box's own.
        params.remove("label");
        if params.is_empty() {
            return Err(refused("nothing to format"));
        }
        let Some(editing) = self.ui.edit.text.as_ref() else { return Ok(()) };
        let Some(new) = editing.new else { return Ok(()) };
        let mut typed = editing.typed.clone();
        if let Some((from, to)) = editing.selection.filter(|(from, to)| from < to) {
            let (letters, rest): (Map<String, Value>, Map<String, Value>) =
                params.into_iter().partition(|(key, _)| LETTER_KEYS.contains(&key.as_str()));
            if !letters.is_empty() {
                typed.format_letters(from, to, &parse_text_format(&Value::Object(letters))?);
            }
            params = rest;
        }
        if !params.is_empty() && !typed.format_all(params) {
            return Err(refused("the box holds too many formats: end it first"));
        }
        // The box is tried as it will be made: a value it cannot take is refused here and not lost when the box is made.
        self.preview_new_box(editing.page, new, typed.changes())?;
        if let Some(editing) = self.ui.edit.text.as_mut() {
            editing.typed = typed;
        }
        Ok(())
    }

    fn preview_new_box(&self, page: u32, new: NewBox, typed: &Changes) -> Result<()> {
        let formats = (typed.formats(), typed.box_formats());
        self.session.preview_text_box(page, (new.x, new.y), (new.width, new.height), &typed.whole_text(), new.vertical, formats).map(|_| ())
    }

    /// The edit of a new box ended: `text.box` with the characters typed and their formats, if there are any characters, and the box is selected. One command, one
    /// undo step. → the box made.
    pub(super) fn commit_new_text_box(&mut self, page: u32, new: NewBox, typed: &Changes) -> Option<u32> {
        let made = make_new_box(self, page, new, typed);
        if let Some(id) = made {
            self.select(&[id]);
            self.keep_preview(page, &[id]);
        }
        self.painter_box_made(page, made);
        made
    }
}

/// The parameters of the `text.box` that makes the box `new` with the characters typed and their formats: none with no characters.
pub(super) fn new_box_params(page: u32, new: NewBox, typed: &Changes) -> Option<Value> {
    if typed.text().is_empty() {
        return None;
    }
    let mut params = json!({"page": page, "x": inch(new.x), "y": inch(new.y), "text": typed.whole_text()});
    if let Some(object) = params.as_object_mut() {
        if let Some(width) = new.width {
            object.insert("width".to_owned(), inch(width));
        }
        if let Some(height) = new.height {
            object.insert("height".to_owned(), inch(height));
        }
        if new.vertical {
            object.insert("vertical".to_owned(), true.into());
        }
        if let Some(formats) = typed.formats_param() {
            object.insert("formats".to_owned(), formats);
        }
        if let Some(formats) = typed.paragraph_formats_param() {
            object.insert("paragraph_formats".to_owned(), formats);
        }
        if !typed.box_formats().is_empty() {
            object.insert("box_formats".to_owned(), typed.box_formats().into());
        }
    }
    Some(params)
}

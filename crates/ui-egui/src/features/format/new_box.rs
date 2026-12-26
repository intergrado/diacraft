//! What a new, open text box shows in the Font and Paragraph controls, and the names of the steps of the gestures made with the cursor in an open text.

use diacraft_engine::formatting::{look_of, look_of_range};
use serde_json::{Map, Value};

use super::{FormatView, fonts_ready};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// With a new text box open, the Font and Paragraph controls show its text, from the drawing its picture is made from (`edit/typing/text/box_format.rs`): the look
    /// of the box as the next shape's view, which no shape's view stands beside, and of the characters selected in it or before its caret. → whether a new box is open.
    pub(super) fn refresh_new_box_view(&mut self) -> bool {
        if !self.new_box_open() {
            return false;
        }
        (self.ui.format.view, self.ui.format.next, self.ui.format.range) = (None, None, None);
        let Some(boxed) = self.new_box_drawing() else { return true };
        let (generation, revision) = (self.ui.generation, self.session.revision());
        let (from, to) = boxed.range;
        // 0 is no shape's `ID`: this view is never taken for the next shape's.
        let key = (generation, revision, boxed.page, vec![0], fonts_ready(), true);
        let looks = look_of(&boxed.doc, boxed.page, &[boxed.shape]).unwrap_or_default();
        self.ui.format.next = Some(FormatView { key, looks });
        let range = look_of_range(&boxed.doc, boxed.page, &[boxed.shape], from, to).ok();
        self.ui.format.range = range.map(|look| ((generation, revision, boxed.page, 0, from, to, fonts_ready()), look));
        true
    }
}

/// The name of the step of the gesture `params` are of, made with the cursor in a shape's open text and nothing selected: Bold, and Align Left; `None` for every other.
pub(super) fn caret_step(params: &Map<String, Value>) -> Option<&'static str> {
    let mut keys = params.iter();
    let (key, value) = keys.next().filter(|_| keys.next().is_none())?;
    match (key.as_str(), value.as_str()) {
        ("bold", _) => Some("Bold"),
        ("align", Some("left")) => Some("Align Left"),
        _ => None,
    }
}

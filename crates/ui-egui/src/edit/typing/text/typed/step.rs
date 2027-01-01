//! A step of Undo that the edit of a text is sent as.

use serde_json::{Map, Value};

use super::changes::Changes;

/// A step of Undo that the edit of a text is sent as: something typed, or a correction of it.
pub(in crate::edit::typing::text) struct Step {
    /// What it changes in the text the step before it leaves.
    pub(in crate::edit::typing::text) changes: Changes,
    /// Whether it is a correction.
    pub(super) corrects: bool,
}

impl Step {
    /// The command that makes the step on a shape that shows the letters `shown`, and its parameters but for the shape itself. `None` where the shape shows others than the step begins with.
    pub(in crate::edit::typing::text) fn command(&self, shown: &str) -> Option<(&'static str, Map<String, Value>)> {
        if !self.changes.are_of(shown) {
            return None;
        }
        if self.corrects {
            Some(("text.autocorrect", self.changes.correction_params()))
        } else {
            Some(("shape.set_text", self.changes.params(shown)?))
        }
    }
}

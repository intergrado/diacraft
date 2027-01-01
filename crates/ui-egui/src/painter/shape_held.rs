//! What a shape looks like, as the Format Painter holds it.

use serde_json::{Map, Value};

/// The parameters of `shape.format` and of `text.format` that make a shape look as the source did, and the commands after those two.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ShapeHeld {
    pub(super) shape: Map<String, Value>,
    pub(super) text: Map<String, Value>,
    pub(super) extra: Vec<(&'static str, Map<String, Value>)>,
    pub(super) open_body: bool,
}

impl ShapeHeld {
    /// Whether there is nothing to paint with.
    pub(super) fn is_empty(&self) -> bool {
        self.shape.is_empty() && self.text.is_empty() && self.extra.is_empty()
    }
}

//! A `draw:layer` of an element of the file that a save may have to write, because the layer it names was renamed or removed.

use std::collections::HashSet;

use crate::read::document::layers::PRODUCER_LAYERS;

/// The layer names of one shape of the file, or of a group's own figure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LayerMove {
    /// The ordinal of the element.
    pub ord: u32,
    /// The name the first layer of its list had, when its `LayerMember` is as it was read.
    pub read_first: Option<String>,
    /// The name it is written with when its `draw:layer` is written: that of its first layer now, or `layout`.
    pub now: String,
}

impl LayerMove {
    /// Whether the save writes [`LayerMove::now`] over `held`, the `draw:layer` of the element: the element named the first layer the shape had, or one of the `gone` layers.
    pub(crate) fn writes_over(&self, held: &str, gone: &HashSet<String>) -> bool {
        held != self.now && !PRODUCER_LAYERS.contains(&held) && (self.read_first.as_deref() == Some(held) || gone.contains(held))
    }
}

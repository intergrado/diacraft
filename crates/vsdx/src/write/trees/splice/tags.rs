//! Where the tags of an element stand in the bytes of a part.

use std::ops::Range;

use diacraft_opc::xml::El;

/// An element of the part whose children are looked at one at a time: its name and attributes, and where its tags stand.
pub(super) struct Tags {
    /// The name and the attributes, with no children.
    pub(super) head: El,
    pub(super) start: Range<usize>,
    /// The end tag, or the empty range after the start tag of an element that is written empty (`<a/>`).
    pub(super) end: Range<usize>,
}

impl Tags {
    /// Whether the element is written empty: one tag, `<a/>`.
    pub(super) fn is_one_tag(&self) -> bool {
        self.end.is_empty()
    }
}

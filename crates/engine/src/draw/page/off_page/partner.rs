//! One of the two shapes of a pair, as the other one finds it.

use diacraft_doc::ShapeRef;

/// The other shape of a pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Partner {
    /// The `ID` of its page.
    pub(super) page: u32,
    pub(super) id: u32,
    /// Where it is.
    pub(super) at: ShapeRef,
}

impl Partner {
    /// Its page and its `ID`, as a pair of whole numbers names it.
    pub(super) fn key(&self) -> (u32, u32) {
        (self.page, self.id)
    }
}

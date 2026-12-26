//! One role or entity of a drawing.

use super::kind::Kind;

/// One resource of the drawing's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Resource {
    /// Given once in a drawing and not used again.
    pub(crate) number: u32,
    pub(crate) name: String,
    pub(crate) kind: Kind,
    /// Whether the drawing holds a row of this number. One that the joined row alone names gets its row with the next edit of the list.
    pub(crate) has_row: bool,
}

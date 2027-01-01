//! What a page's store says of a recovery copy in its list, without reading the drawing.

/// A recovery copy that a page's store keeps, as its list gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The copy's id in the store.
    pub id: String,
    /// The text that was written beside the copy: `None` where it cannot be read. The window takes nothing in it for granted.
    pub info: Option<String>,
    /// How many bytes the drawing has.
    pub bytes_long: u64,
}

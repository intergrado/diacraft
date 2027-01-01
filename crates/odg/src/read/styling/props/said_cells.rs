//! What the markup of a shape's automatic style says of the cells that have a fingerprint.

use diacraft_doc::{Cell, Sheet};

/// What the markup of a shape's automatic style says of the cells that have a fingerprint (`ext::fingerprint::is_fingerprinted_cell`), whatever its links give as well.
#[derive(Clone, Debug, Default)]
pub(crate) struct SaidCells {
    /// The cells that the whole chain of the style says.
    pub cells: Vec<(&'static str, Cell)>,
    /// The names of those that the style says itself, and not only one above it.
    pub own: Vec<&'static str>,
    /// The arrow cells whose marker is not one of DiaCraft's own, as [`Out::other_ends`](super::Out::other_ends) names those of the style itself.
    pub other_ends: Vec<&'static str>,
    /// The shadow that the style says itself, an attribute that a style above it says as well among it: the stamp of a shadow is of the attributes that the save wrote.
    pub shadow: Option<Sheet>,
}

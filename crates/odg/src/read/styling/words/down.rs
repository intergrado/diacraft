//! What a shape whose words run down takes from its own style and from the styles above it.

use super::{Along, Place, WordsSaid};

/// The two alignments of words that run down (items 2 and 3): the columns across the shape, and the block along them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Down {
    /// `VerticalAlign`: 0 with the first column at the right side, 1 in the middle, 2 with the last one at the left side.
    pub columns: u8,
    /// Where the block stands along its columns, `None` where nothing says it.
    pub along: Option<Along>,
}

impl Down {
    /// The alignments of a shape whose own style says `own`, and the styles above it, nearest first, `above`. One on the shape's own style stays as it is on the page. One that the shape inherits
    /// turns with the words, so the other attribute of the styles above takes its place; each of the two is looked up by itself.
    pub(crate) fn of(own: WordsSaid, above: WordsSaid) -> Down {
        let columns = own.place.map_or_else(|| above.height.map_or(0, |height| height.columns()), Place::columns);
        let along = match own.height {
            Some(height) => height.along(),
            None => above.place.and_then(Place::along),
        };
        Down { columns, along }
    }
}

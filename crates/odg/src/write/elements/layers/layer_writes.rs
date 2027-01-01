//! What a save writes for the layers of one page that were renamed or removed.

use std::collections::HashSet;

use super::{LayerMove, SetEdit};

/// The writes of one page.
#[derive(Clone, Debug, Default)]
pub(crate) struct LayerWrites {
    /// The edits of the page's own layer set (empty for a page that reads the document's set, whose edits are the whole save's).
    pub set: Vec<SetEdit>,
    /// The `draw:layer` of the elements of the file that may have to be written.
    pub moves: Vec<LayerMove>,
    /// The names of the layers the page had in the baseline and has no more.
    pub gone: HashSet<String>,
    /// Whether the page's rows are not as the drawing had them, so that a read after the save may number a name otherwise.
    pub rows_changed: bool,
}

impl LayerWrites {
    /// Whether anything is written for the elements the file holds.
    pub(crate) fn any(&self) -> bool {
        !self.moves.is_empty() || SetEdit::any(&self.set)
    }
}

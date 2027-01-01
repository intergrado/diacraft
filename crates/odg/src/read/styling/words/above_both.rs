//! What the style sheets of both drawings of a save say of the words of the shapes on them.

use super::WordsAbove;

/// What the style sheets say of the words of the shapes on them, of the two that a save compares.
#[derive(Clone, Debug, Default)]
pub(crate) struct AboveInBoth {
    /// Those of the drawing that is saved.
    pub drawing: WordsAbove,
    /// Those that the file holds, as it has them.
    pub file: WordsAbove,
}

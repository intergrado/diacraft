//! Characters of one format.

/// Characters of one format.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Piece {
    /// Its place in [`Rich::looks`].
    pub(super) look: usize,
    pub(super) text: String,
    /// The letters as initial capitals show them, for a writer that has no style for it; `None` where they are the stored ones.
    pub(super) shown: Option<String>,
}

impl Piece {
    /// A piece of stored letters.
    pub(super) fn new(look: usize, text: String) -> Piece {
        Piece { look, text, shown: None }
    }
}

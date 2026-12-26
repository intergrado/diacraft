//! Why a match is not replaced.

/// Why a match is not replaced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// It touches what a field shows.
    InField,
    /// The cell is worked out by a formula.
    Computed,
    /// The text it is in would be longer than the most a shape's text may be.
    TooLong,
    /// The result is not one that place can hold (an empty or too long name, a number in a cell of text, a control character).
    NotAllowed,
    /// The shape is on a locked layer, and a shape on a locked layer is not edited: a replace passes over it.
    Locked,
    /// The match is in the text of a shape whose text is locked. The lock is of the text alone: a replace goes on in
    /// the shape's other places.
    TextLocked,
}

impl Why {
    /// The words for a person.
    pub fn words(self) -> &'static str {
        match self {
            Why::InField => crate::said!("it is in a field, which is worked out and not typed over"),
            Why::Computed => crate::said!("its cell is worked out by a formula"),
            Why::TooLong => crate::said!("the text would be too long"),
            Why::NotAllowed => crate::said!("the result is not allowed there"),
            Why::Locked => crate::said!("its shape is on a locked layer, and a shape on a locked layer is not edited until the layer is unlocked"),
            Why::TextLocked => {
                crate::said!("its shape's text is locked (its LockTextEdit cell is on), and a locked text is not edited until the lock is taken off")
            }
        }
    }
}

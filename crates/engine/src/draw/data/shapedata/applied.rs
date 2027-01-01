//! What a call made of a shape's fields.

/// What a call made of the shape's fields, for the command's answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// Whether anything changed.
    pub changed: bool,
    /// How many values were set (for `shapedata.set`).
    pub values: usize,
    /// What a change of type left as it was, in words.
    pub notes: Vec<String>,
    /// The name of the row each entry of the list was written to, in the list's order: the rows it named and the rows it made.
    pub rows: Vec<String>,
    /// How many of the values given were longer than a value holds and were cut, which `notes` say in words.
    pub cut_values: usize,
}

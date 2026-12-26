//! The fields of a shape, in the order they are listed.

use super::Field;

/// The fields of a shape, in the order they are listed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// Every field, hidden or not, in the order listed.
    pub fields: Vec<Field>,
    /// The row names of the fields whose value was longer than a read keeps (`MAX_VALUE_CHARS`) and was cut.
    pub cut_values: Vec<String>,
}

impl Listed {
    /// How many of the fields are hidden.
    pub fn hidden(&self) -> usize {
        self.fields.iter().filter(|f| f.invisible).count()
    }
}

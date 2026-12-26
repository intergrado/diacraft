//! One row of the table of a user distribution, as typed.

/// One row of the table, as typed: a value and its share in percent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Row {
    pub value: String,
    pub share: String,
}

impl Row {
    pub(super) fn is_empty(&self) -> bool {
        self.value.trim().is_empty() && self.share.trim().is_empty()
    }
}

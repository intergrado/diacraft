//! What a read cost, counted.

/// What a read cost, for the tests that hold a cost to a count: a count does not move with the load on the machine, as a time does. The caller passes it and the read adds to it, so that
/// it also says what a refused script cost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Bytes gone over to find the words of the text, a byte once for each time.
    pub bytes: u64,
    /// Looks at a word or a mark of a statement, at a name of the tables, and at a column of a key.
    pub looks: u64,
}

impl Work {
    /// Counts what `other` cost too.
    pub(crate) fn add(&mut self, other: &Work) {
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.looks = self.looks.saturating_add(other.looks);
    }

    /// Counts `bytes` more bytes gone over.
    pub(crate) fn passed(&mut self, bytes: usize) {
        self.bytes = self.bytes.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
    }

    /// Counts `looks` more looks.
    pub(crate) fn looked(&mut self, looks: usize) {
        self.looks = self.looks.saturating_add(u64::try_from(looks).unwrap_or(u64::MAX));
    }
}

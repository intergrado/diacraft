//! The statements passed over, counted by kind.

/// The statements passed over, counted by kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Passed {
    pub insert: u64,
    pub copy: u64,
    pub view: u64,
    pub index: u64,
    pub routine: u64,
    pub other: u64,
}

impl Passed {
    /// The statements that hold the rows of a table.
    pub const fn data(self) -> u64 {
        self.insert.saturating_add(self.copy)
    }
}

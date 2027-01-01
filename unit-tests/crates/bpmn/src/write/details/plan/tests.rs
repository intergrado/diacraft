use super::*;

impl Plan<'_, '_> {
    /// How often the table of the references was asked or filled.
    pub(in crate::write) fn steps(&self) -> u64 {
        self.references.steps
    }
}

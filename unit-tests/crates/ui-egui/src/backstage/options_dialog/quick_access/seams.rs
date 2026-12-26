//! What the tests read of the page that the program does not.

use super::QuickAccessDraft;

impl QuickAccessDraft {
    /// The rows of the left list, as `(id, name)`.
    pub(in crate::backstage::options_dialog) fn listed(&self) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
        self.commands.iter().map(|row| (row.entry.id, row.name))
    }
}

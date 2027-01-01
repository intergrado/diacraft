//! What a statement is.

use crate::Passed;

/// What a statement is, as its first words say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum What {
    /// `CREATE TABLE`
    Table,
    /// `ALTER TABLE`
    Alter,
    /// `CREATE UNIQUE INDEX`
    UniqueIndex,
    /// `COMMENT ON TABLE` or `COMMENT ON COLUMN`
    Comment,
    /// `sp_addextendedproperty`
    Property,
    /// `DROP TABLE`
    DropTable,
    Use,
    View,
    Insert,
    Copy,
    /// An index that is not unique.
    Index,
    /// A statement that holds others.
    Routine,
    Other,
}

impl What {
    /// How many of its tokens are kept: `most` when all are read, a few when only its name is.
    pub(crate) fn tokens_kept(self, most: usize) -> usize {
        match self {
            What::Table | What::Alter | What::UniqueIndex | What::Comment | What::Property | What::DropTable | What::Use => most,
            What::View => 96,
            What::Insert | What::Copy | What::Index | What::Routine | What::Other => 0,
        }
    }

    /// Counts it among the statements passed over, when it is one.
    pub(crate) fn count(self, passed: &mut Passed) {
        let kind = match self {
            What::Table | What::Alter | What::UniqueIndex | What::Comment | What::Property | What::DropTable | What::Use => return,
            What::View => &mut passed.view,
            What::Insert => &mut passed.insert,
            What::Copy => &mut passed.copy,
            What::Index => &mut passed.index,
            What::Routine => &mut passed.routine,
            What::Other => &mut passed.other,
        };
        *kind = kind.saturating_add(1);
    }
}

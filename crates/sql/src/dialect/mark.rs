//! The marks that tell a dialect.

use crate::Dialect;

/// What a script of one dialect holds and one of another does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    DollarQuote,
    DoubleColon,
    CopyFromStdin,
    BackslashLine,
    AlterTableOnly,
    SerialType,
    Backtick,
    AutoIncrement,
    Engine,
    DelimiterLine,
    VersionedComment,
    Autoincrement,
    WithoutRowid,
    Pragma,
    PeriodLine,
    GoLine,
    BracketedTable,
    Identity,
    Clustered,
    QuotedIdentifier,
    ExtendedProperty,
    Nvarchar,
    Varchar2,
    NumberType,
    SlashLine,
    AlternativeQuote,
}

impl Mark {
    /// The dialect it tells.
    pub(super) const fn dialect(self) -> Dialect {
        match self {
            Mark::DollarQuote | Mark::DoubleColon | Mark::CopyFromStdin | Mark::BackslashLine | Mark::AlterTableOnly | Mark::SerialType => {
                Dialect::PostgreSql
            }
            Mark::Backtick | Mark::AutoIncrement | Mark::Engine | Mark::DelimiterLine | Mark::VersionedComment => Dialect::MySql,
            Mark::Autoincrement | Mark::WithoutRowid | Mark::Pragma | Mark::PeriodLine => Dialect::Sqlite,
            Mark::GoLine
            | Mark::BracketedTable
            | Mark::Identity
            | Mark::Clustered
            | Mark::QuotedIdentifier
            | Mark::ExtendedProperty
            | Mark::Nvarchar => Dialect::SqlServer,
            Mark::Varchar2 | Mark::NumberType | Mark::SlashLine | Mark::AlternativeQuote => Dialect::Oracle,
        }
    }
}

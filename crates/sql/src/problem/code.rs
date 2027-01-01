//! What a problem is.

use crate::notes::class;

/// What a problem is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemCode {
    /// A list has nothing between two commas, or before its first or after its last.
    EmptyElement,
    /// An element of a list, or a clause of `ALTER TABLE`, is neither a column nor a constraint that can be read.
    ElementNotRead,
    /// `CREATE TABLE` has no name.
    NoTableName,
    /// `CREATE TABLE` has a name and no list of columns.
    NoColumnList,
    /// The list of columns is not closed.
    ListNotClosed,
    /// A parenthesis of another statement is not closed when the next `CREATE TABLE` starts.
    ParenthesisNotClosed,
    /// A string stands where a name is due.
    StringForName,
    /// A second primary key of one table. The first stays.
    SecondPrimaryKey,
    /// The primary key names a column its table does not have.
    PrimaryKeyColumnUnknown,
    /// A unique constraint or index names a column its table does not have.
    UniqueColumnUnknown,
    /// A foreign key names a column its table does not have.
    ForeignKeyColumnUnknown,
    /// `NOT NULL`, `ALTER COLUMN`, `MODIFY`, `AFTER` or a default names a column its table does not have.
    ColumnUnknown,
    /// A second column of one name. The first stays.
    ColumnRepeated,
    /// A change to a table the script has not made.
    TableUnknown,
    /// `USING INDEX` names no unique index of the table.
    IndexUnknown,
    /// A quote that is never closed. The reader goes on at the next line.
    QuoteNotClosed,
    /// A comment that is never closed. The reader goes on at the next line.
    CommentNotClosed,
    /// A second quote or comment of one kind that is never closed: nothing is read from this line on.
    ReadingStopped,
    /// A routine is not ended when the script ends.
    RoutineNotEnded,
    /// The data after `COPY` is not ended when the script ends.
    CopyNotEnded,
    /// A table has more columns than are read. The rest are left out.
    TooManyColumns,
    /// A table has more key sets than are read. The rest are left out.
    TooManyKeys,
    /// A key has more columns than are read, and is left out.
    KeyTooLong,
    /// A table, or the script, has more foreign keys than are read. The rest are left out.
    TooManyForeignKeys,
    /// A statement is longer than is read. What stands before that place is kept.
    StatementTooLong,
}

impl ProblemCode {
    pub const ALL: [ProblemCode; 25] = [
        ProblemCode::EmptyElement,
        ProblemCode::ElementNotRead,
        ProblemCode::NoTableName,
        ProblemCode::NoColumnList,
        ProblemCode::ListNotClosed,
        ProblemCode::ParenthesisNotClosed,
        ProblemCode::StringForName,
        ProblemCode::SecondPrimaryKey,
        ProblemCode::PrimaryKeyColumnUnknown,
        ProblemCode::UniqueColumnUnknown,
        ProblemCode::ForeignKeyColumnUnknown,
        ProblemCode::ColumnUnknown,
        ProblemCode::ColumnRepeated,
        ProblemCode::TableUnknown,
        ProblemCode::IndexUnknown,
        ProblemCode::QuoteNotClosed,
        ProblemCode::CommentNotClosed,
        ProblemCode::ReadingStopped,
        ProblemCode::RoutineNotEnded,
        ProblemCode::CopyNotEnded,
        ProblemCode::TooManyColumns,
        ProblemCode::TooManyKeys,
        ProblemCode::KeyTooLong,
        ProblemCode::TooManyForeignKeys,
        ProblemCode::StatementTooLong,
    ];

    /// The name a command answers.
    pub const fn name(self) -> &'static str {
        match self {
            ProblemCode::EmptyElement => "empty_element",
            ProblemCode::ElementNotRead => "element_not_read",
            ProblemCode::NoTableName => "no_table_name",
            ProblemCode::NoColumnList => "no_column_list",
            ProblemCode::ListNotClosed => "list_not_closed",
            ProblemCode::ParenthesisNotClosed => "parenthesis_not_closed",
            ProblemCode::StringForName => "string_for_name",
            ProblemCode::SecondPrimaryKey => "second_primary_key",
            ProblemCode::PrimaryKeyColumnUnknown => "primary_key_column_unknown",
            ProblemCode::UniqueColumnUnknown => "unique_column_unknown",
            ProblemCode::ForeignKeyColumnUnknown => "foreign_key_column_unknown",
            ProblemCode::ColumnUnknown => "column_unknown",
            ProblemCode::ColumnRepeated => "column_repeated",
            ProblemCode::TableUnknown => "table_unknown",
            ProblemCode::IndexUnknown => "index_unknown",
            ProblemCode::QuoteNotClosed => "quote_not_closed",
            ProblemCode::CommentNotClosed => "comment_not_closed",
            ProblemCode::ReadingStopped => "reading_stopped",
            ProblemCode::RoutineNotEnded => "routine_not_ended",
            ProblemCode::CopyNotEnded => "copy_not_ended",
            ProblemCode::TooManyColumns => "too_many_columns",
            ProblemCode::TooManyKeys => "too_many_keys",
            ProblemCode::KeyTooLong => "key_too_long",
            ProblemCode::TooManyForeignKeys => "too_many_foreign_keys",
            ProblemCode::StatementTooLong => "statement_too_long",
        }
    }

    /// The class the notes count the problem under: its own, or that of the problems with none.
    pub const fn class(self) -> &'static str {
        match self {
            ProblemCode::PrimaryKeyColumnUnknown | ProblemCode::UniqueColumnUnknown | ProblemCode::ForeignKeyColumnUnknown => {
                class::KEY_COLUMN_UNKNOWN
            }
            ProblemCode::ColumnRepeated => class::COLUMN_REPEATED,
            ProblemCode::TableUnknown => class::TABLE_UNKNOWN,
            _ => class::PROBLEMS,
        }
    }
}

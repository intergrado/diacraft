//! What the reader tells the person of a script beside its tables: the classes of notes that a read can find, each with a count and the first cases.

pub use notes::{CASES_KEPT, Noted};

use diacraft_container::notes;

/// The classes of notes that a read finds, in the order in which the specification lists them. The drawing adds the others.
pub mod class {
    pub const DIALECT_USED: &str = "sql_dialect_used";
    pub const ENCODING_GUESSED: &str = "sql_encoding_guessed";
    pub const TEXT_NOT_VALID: &str = "sql_text_not_valid";
    pub const PROBLEMS: &str = "sql_problems";
    pub const TABLE_REPEATED: &str = "sql_table_repeated";
    pub const TABLE_UNKNOWN: &str = "sql_table_unknown";
    pub const COLUMN_REPEATED: &str = "sql_column_repeated";
    pub const KEY_COLUMN_UNKNOWN: &str = "sql_key_column_unknown";
    pub const PARENT_UNKNOWN: &str = "sql_parent_unknown";
    pub const PARENT_KEY_UNKNOWN: &str = "sql_parent_key_unknown";
    pub const COLUMNS_UNKNOWN: &str = "sql_columns_unknown";
    pub const TEMPORARY_PASSED: &str = "sql_temporary_passed";
    pub const PARTITIONS_PASSED: &str = "sql_partitions_passed";
    pub const VIEWS_PASSED: &str = "sql_views_passed";
    pub const CHANGE_NOT_FOLLOWED: &str = "sql_change_not_followed";
    pub const TEXT_CUT: &str = "sql_text_cut";

    /// Every class, in the order the card says them.
    pub const ALL: [&str; 16] = [
        DIALECT_USED,
        ENCODING_GUESSED,
        TEXT_NOT_VALID,
        PROBLEMS,
        TABLE_REPEATED,
        TABLE_UNKNOWN,
        COLUMN_REPEATED,
        KEY_COLUMN_UNKNOWN,
        PARENT_UNKNOWN,
        PARENT_KEY_UNKNOWN,
        COLUMNS_UNKNOWN,
        TEMPORARY_PASSED,
        PARTITIONS_PASSED,
        VIEWS_PASSED,
        CHANGE_NOT_FOLLOWED,
        TEXT_CUT,
    ];
}

/// The classes of a script, as the notes list them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classes;

/// What is told of a script beside its tables.
pub type Notes = notes::Notes<Classes>;

impl notes::Classes for Classes {
    const ALL: &'static [&'static str] = &class::ALL;
    const INVALID: &'static str = class::PROBLEMS;
}

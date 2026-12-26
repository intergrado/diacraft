//! What a script says of its tables, in plain values.

mod action;
mod passed;

pub use action::Action;
pub use passed::Passed;

use crate::notes::Notes;
use crate::{Dialect, Encoding, Problem};

/// A column of a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    /// The type as the script writes it, a run of white space in it one space. Empty when the script gives none.
    pub data_type: String,
    /// Whether the column holds no NULL: it says so, or it is in the primary key.
    pub required: bool,
    /// The default as the script writes it.
    pub default: Option<String>,
    pub comment: Option<String>,
}

/// A table, in the place of the script's `CREATE TABLE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// The line its `CREATE TABLE` starts on, from 1.
    pub line: usize,
    /// The first of three parts of its name.
    pub database: Option<String>,
    /// The part before its name. In MySQL that is the database.
    pub schema: Option<String>,
    pub name: String,
    /// The columns in the order of the script.
    pub columns: Vec<Column>,
    /// The places in `columns` of the primary key's columns, in the order of the key. Empty when the table has none.
    pub primary_key: Vec<usize>,
    /// The key sets of the unique constraints and the unique indexes, each as places in `columns`.
    pub unique_keys: Vec<Vec<usize>>,
    pub comment: Option<String>,
}

/// A foreign key, found once the whole script is read. One whose own columns the child does not have is not here: it is a problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForeignKey {
    /// The line it stands on, from 1.
    pub line: usize,
    /// The name of its constraint.
    pub name: Option<String>,
    /// The place in [`Schema::tables`] of the table that holds it.
    pub child: usize,
    /// The places of its columns in the child's, in the order of the key.
    pub columns: Vec<usize>,
    /// The place in [`Schema::tables`] of the table it refers to. `None` when the script has no such table: there is no relationship, and the columns are those of a foreign key all the
    /// same.
    pub parent: Option<usize>,
    /// The table it refers to, as the script writes it.
    pub parent_name: String,
    /// The names of the parent's columns: those the script gives, else those of the parent's primary key.
    pub parent_columns: Vec<String>,
    /// The places of the parent's columns, each for the one of `columns` at the same place. Empty when they are not known, or are not as many as the child's.
    pub parent_places: Vec<usize>,
    pub on_delete: Option<Action>,
    pub on_update: Option<Action>,
    /// Whether a row of the child may have no row of the parent: a column of the key may hold NULL, or with `MATCH FULL` each may.
    pub optional: bool,
    /// Whether one row of the parent has one row of the child at most: the key's columns hold a whole key set of the child.
    pub unique: bool,
    /// Whether every column of the key is in the child's primary key.
    pub identifying: bool,
}

/// What a script says of its tables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schema {
    /// The dialect the script was read in.
    pub dialect: Dialect,
    /// Whether the reader told the dialect from the script's marks.
    pub detected: bool,
    /// The encoding the script was read in.
    pub encoding: Encoding,
    /// The tables, in the order of the script.
    pub tables: Vec<Table>,
    /// The foreign keys, by child in the order of `tables`, those of one child in the order of the script.
    pub foreign_keys: Vec<ForeignKey>,
    /// The first problems, in the order of the script.
    pub problems: Vec<Problem>,
    /// All problems, those not kept included.
    pub problem_count: u64,
    /// The statements passed over.
    pub passed: Passed,
    pub notes: Notes,
}

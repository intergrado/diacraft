//! Why a script is refused, in words.

use std::fmt;

use crate::Schema;

/// Why a script is refused. The words hold no text of the script and leave its name to the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The file is larger than this many bytes.
    TooLarge { limit: usize },
    /// The text holds a NUL character: the file is an archive or a program, not a script.
    NotText,
    /// The script makes no table that can be drawn. What it holds beside is here: its problems, and the statements passed over.
    NoTables(Box<Schema>),
    /// The script makes more than this many tables.
    TooManyTables { limit: usize },
    /// The tables of the script have more than this many columns together.
    TooManyColumns { limit: usize },
    /// What the script holds does not fit in the memory the caller allows.
    OutOfMemory,
    /// The caller ended the read.
    Stopped,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::TooLarge { limit } => write!(out, "the script is larger than DiaCraft reads ({} MiB)", limit >> 20),
            Error::NotText => out.write_str("this is not a text file: it holds a NUL character"),
            Error::NoTables(schema) if schema.passed.data() > 0 => {
                out.write_str("the script has no CREATE TABLE statement that DiaCraft can read: it holds data only")
            }
            Error::NoTables(_) => out.write_str("the script has no CREATE TABLE statement that DiaCraft can read"),
            Error::TooManyTables { limit } => write!(out, "the script has too many tables: DiaCraft reads at most {limit}"),
            Error::TooManyColumns { limit } => write!(out, "the tables of the script have too many columns: DiaCraft reads at most {limit}"),
            Error::OutOfMemory => out.write_str("there is not enough memory left for this script"),
            Error::Stopped => out.write_str("the reading was stopped"),
        }
    }
}

impl std::error::Error for Error {}

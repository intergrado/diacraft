//! Why a report could not be laid out, in words.

use std::fmt;

/// The bytes of a mebibyte.
const MIB: usize = 1024 * 1024;

/// Why a report could not be laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProseError {
    /// The report takes more sheets than allowed.
    TooManySheets {
        /// The most allowed.
        most: usize,
    },
    /// The report holds more text than allowed.
    TooMuchText {
        /// The most bytes allowed.
        most: usize,
    },
    /// The caller asked for the work to end.
    Stopped,
}

impl fmt::Display for ProseError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManySheets { most } => write!(out, "the report takes more than {most} sheets of paper; leave out some of its pages or elements"),
            Self::TooMuchText { most } if *most >= MIB => {
                write!(out, "the report holds more than {} MiB of text; leave out some of its pages or elements", most / MIB)
            }
            Self::TooMuchText { most } => write!(out, "the report holds more than {most} bytes of text; leave out some of its pages or elements"),
            Self::Stopped => out.write_str("the report was stopped"),
        }
    }
}

impl std::error::Error for ProseError {}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/prose_error/tests.rs"]
mod tests;

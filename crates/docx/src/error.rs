//! Why a Word document was not written.

use std::fmt;

/// Why a file was not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The file would pass the most bytes the caller takes.
    TooLarge,
    /// The caller asked for the writing to end.
    Stopped,
    /// The caller could not give a picture, in its words.
    Picture(String),
    /// The Word writer or the document model refused, in its words.
    Word(String),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => out.write_str("the file would be larger than allowed"),
            Self::Stopped => out.write_str("the writing was stopped"),
            Self::Picture(why) => out.write_str(why),
            Self::Word(why) => write!(out, "the Word document could not be written: {why}"),
        }
    }
}

impl std::error::Error for Error {}

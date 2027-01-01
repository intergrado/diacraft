//! Why a report or a file of it could not be made.

use std::fmt;

use crate::limits::{MAX_BLOCKS, MAX_CELLS, MAX_COLUMNS, MAX_PICTURES, MAX_TEXT_BYTES};

/// Why a block was refused, or a file was not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// More than [`MAX_BLOCKS`](crate::limits::MAX_BLOCKS) blocks.
    TooManyBlocks,
    /// More than [`MAX_TEXT_BYTES`](crate::limits::MAX_TEXT_BYTES) bytes of text.
    TooMuchText,
    /// More than [`MAX_CELLS`](crate::limits::MAX_CELLS) table cells.
    TooManyCells,
    /// A table of more than [`MAX_COLUMNS`](crate::limits::MAX_COLUMNS) columns.
    TooManyColumns,
    /// A row with more cells than its table has columns.
    RowTooLong,
    /// More than [`MAX_PICTURES`](crate::limits::MAX_PICTURES) pictures.
    TooManyPictures,
    /// A heading level outside 1 to 9.
    HeadingLevel,
    /// A list level above 8.
    ListLevel,
    /// A picture whose width or height is not finite and above 0.
    PictureSize,
    /// The file would pass the most bytes the caller takes.
    TooLarge,
    /// The caller asked for the writing to end.
    Stopped,
    /// The caller could not give a picture, in its words.
    Picture(String),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyBlocks => write!(out, "a report holds at most {MAX_BLOCKS} blocks"),
            Self::TooMuchText => write!(out, "a report holds at most {} MiB of text", MAX_TEXT_BYTES / (1024 * 1024)),
            Self::TooManyCells => write!(out, "a report holds at most {MAX_CELLS} table cells"),
            Self::TooManyColumns => write!(out, "a table has at most {MAX_COLUMNS} columns"),
            Self::RowTooLong => out.write_str("a table row has more cells than the table has columns"),
            Self::TooManyPictures => write!(out, "a report holds at most {MAX_PICTURES} pictures"),
            Self::HeadingLevel => out.write_str("a heading level is 1 to 9"),
            Self::ListLevel => out.write_str("a list level is 0 to 8"),
            Self::PictureSize => out.write_str("a picture needs a width and a height above 0"),
            Self::TooLarge => out.write_str("the file would be larger than allowed"),
            Self::Stopped => out.write_str("the writing was stopped"),
            Self::Picture(why) => out.write_str(why),
        }
    }
}

impl std::error::Error for Error {}

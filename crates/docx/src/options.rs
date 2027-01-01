//! What bounds the writing of a Word document, and what it is laid out on.

use crate::error::Error;

/// The most bytes a file may have, whatever the caller takes.
pub const MAX_FILE_BYTES: usize = 256 * 1024 * 1024;

/// What the writing of a Word document is asked.
pub struct Options<'a> {
    /// The paper.
    pub paper: Paper,
    /// The most bytes of the file, at most [`MAX_FILE_BYTES`]; past it the writing fails.
    pub max_bytes: usize,
    /// Asked at the start, before each picture and before the file is written; `false` ends the writing.
    pub go_on: &'a dyn Fn() -> bool,
}

/// A size of paper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Paper {
    /// 210 by 297 millimetres.
    #[default]
    A4,
    /// 8.5 by 11 inches.
    Letter,
}

impl Options<'_> {
    /// The most bytes of the file, held to what any file may be.
    pub(crate) fn most_bytes(&self) -> usize {
        self.max_bytes.min(MAX_FILE_BYTES)
    }

    /// Fails when the caller asks to stop.
    pub(crate) fn check_go_on(&self) -> Result<(), Error> {
        if (self.go_on)() { Ok(()) } else { Err(Error::Stopped) }
    }
}

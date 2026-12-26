//! What bounds the writing of a web page.

use crate::error::Error;

/// What bounds the writing of a web page.
pub struct Options<'a> {
    /// The most bytes of the file; past it the writing fails.
    pub max_bytes: usize,
    /// Asked before each picture and after each 1,000 blocks; `false` ends the writing.
    pub go_on: &'a dyn Fn() -> bool,
}

impl Options<'_> {
    /// Fails when the caller asks to stop.
    pub(super) fn check_go_on(&self) -> Result<(), Error> {
        if (self.go_on)() { Ok(()) } else { Err(Error::Stopped) }
    }
}

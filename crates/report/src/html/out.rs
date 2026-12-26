//! The text being written, held to the most bytes the caller takes.

use super::escape::replacement;
use crate::error::Error;

/// A string that refuses to pass its cap.
pub(super) struct Out<'a> {
    text: &'a mut String,
    cap: usize,
}

impl<'a> Out<'a> {
    /// `text` may hold at most `cap` bytes.
    pub(super) fn new(text: &'a mut String, cap: usize) -> Out<'a> {
        Out { text, cap }
    }

    /// Appends `more`, or fails and appends nothing.
    pub(super) fn push(&mut self, more: &str) -> Result<(), Error> {
        if more.len() > self.room() {
            return Err(Error::TooLarge);
        }
        self.text.push_str(more);
        Ok(())
    }

    /// Appends `text` escaped for element content or an attribute value, piece by piece, so that a long text is not copied before the cap is seen.
    pub(super) fn escaped(&mut self, text: &str) -> Result<(), Error> {
        let mut from = 0;
        for (at, c) in text.char_indices() {
            if let Some(with) = replacement(c) {
                self.push(text.get(from..at).unwrap_or_default())?;
                self.push(with)?;
                from = at + c.len_utf8();
            }
        }
        self.push(text.get(from..).unwrap_or_default())
    }

    /// Starts a new line, unless the text is empty or ends with one.
    pub(super) fn fresh_line(&mut self) -> Result<(), Error> {
        if self.text.is_empty() || self.text.ends_with('\n') { Ok(()) } else { self.push("\n") }
    }

    /// The most bytes that still fit.
    pub(super) fn room(&self) -> usize {
        self.cap.saturating_sub(self.text.len())
    }
}

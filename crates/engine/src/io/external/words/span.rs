//! A stretch of pasted words that has a format.

use crate::formatting::TextFormat;

/// The characters `start..end` of the words, counted from 0, and what is set on them.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub format: TextFormat,
}

impl Span {
    /// The span that covers `start..end` with `format`.
    pub(crate) fn new(start: usize, end: usize, format: TextFormat) -> Span {
        Span { start, end, format }
    }
}

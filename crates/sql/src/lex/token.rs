//! A word, a quoted text or a mark of the script.

mod kind;

pub(crate) use kind::Kind;

/// A word, a quoted text or a mark of the script, with its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) kind: Kind,
    /// Whether it is the first of its line.
    pub(crate) first: bool,
    /// The line it starts on, from 1.
    pub(crate) line: usize,
    /// The bytes of the text it stands at.
    pub(crate) start: usize,
    pub(crate) end: usize,
}

impl Token {
    /// Whether nothing stands between it and `next`.
    pub(crate) fn touches(&self, next: &Token) -> bool {
        self.end == next.start
    }
}

//! What a token is.

use crate::lex::Quote;

/// What a token is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Letters, digits and the marks a name may hold, with no quotes: a word of the language or a name.
    Word,
    /// A word made of digits alone.
    Number,
    /// A string in single quotes, with its prefix. In PostgreSQL, those that go on after a line end are one.
    String,
    /// A string whose text stands as it is: between dollar tags, or Oracle's `q'[ … ]'`.
    Verbatim,
    /// A name in quotes.
    Name(Quote),
    Open,
    Close,
    Comma,
    Period,
    Equals,
    /// What ends a statement: `;`, or what a `DELIMITER` line set in its place.
    Delimiter,
    /// Any other character.
    Mark,
    /// A quote or a comment that is never closed. It goes on to the end of the text.
    Unclosed(Quote),
    /// The end of the text.
    End,
}

impl Kind {
    /// Whether it is a value in quotes.
    pub(crate) fn is_string(self) -> bool {
        matches!(self, Kind::String | Kind::Verbatim)
    }

    /// Whether it can be a name in every dialect.
    pub(crate) fn is_name(self) -> bool {
        matches!(self, Kind::Word | Kind::Name(_))
    }
}

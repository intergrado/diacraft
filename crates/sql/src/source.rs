//! The text of a script and the dialect it is read in.

use crate::Dialect;
use crate::lex::{Characters, Kind, Token};

/// The text of a script and the dialect it is read in, from which a token has its text.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Source<'a> {
    pub(crate) text: &'a str,
    pub(crate) dialect: Dialect,
}

impl<'a> Source<'a> {
    /// The text of `token` as it stands.
    pub(crate) fn raw(&self, token: &Token) -> &'a str {
        self.between(token.start, token.end)
    }

    /// The text from byte `start` to byte `end`.
    pub(crate) fn between(&self, start: usize, end: usize) -> &'a str {
        self.text.get(start..end).unwrap_or_default()
    }

    /// The text from byte `start` to the end of its line, or as much of it as a message quotes.
    pub(crate) fn line_from(&self, start: usize) -> &'a str {
        let rest = self.text.get(start..).unwrap_or_default();
        rest.split(['\n', '\r']).next().unwrap_or_default()
    }

    /// Whether `token` is this word of the language, in any letter case.
    pub(crate) fn is(&self, token: &Token, word: &str) -> bool {
        token.kind == Kind::Word && self.raw(token).eq_ignore_ascii_case(word)
    }

    /// The characters `token` stands for.
    pub(crate) fn characters(&self, token: &Token) -> Characters<'a> {
        Characters::of(self.text, token, self.dialect)
    }
}

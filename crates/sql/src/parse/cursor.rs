//! A place among the tokens of a statement.

use std::cell::Cell;

use super::Parts;
use crate::Limits;
use crate::clean;
use crate::lex::{Kind, Token};
use crate::path::Name;
use crate::source::Source;

/// A place among the tokens of a statement, or of a part of one.
#[derive(Clone, Copy)]
pub(crate) struct Cursor<'t> {
    pub(crate) source: Source<'t>,
    pub(crate) limits: &'t Limits,
    /// The tokens from this place on.
    pub(crate) tokens: &'t [Token],
    /// How often a token was looked at.
    looks: &'t Cell<usize>,
}

impl<'t> Cursor<'t> {
    pub(crate) fn new(source: Source<'t>, limits: &'t Limits, tokens: &'t [Token], looks: &'t Cell<usize>) -> Cursor<'t> {
        Cursor { source, limits, tokens, looks }
    }

    /// The same statement with other `tokens` of it.
    pub(crate) fn of(self, tokens: &'t [Token]) -> Cursor<'t> {
        Cursor { tokens, ..self }
    }

    pub(crate) fn looked(&self, times: usize) {
        self.looks.set(self.looks.get().saturating_add(times));
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// The token `ahead` of this place.
    pub(crate) fn token(&self, ahead: usize) -> Option<&'t Token> {
        self.looked(1);
        self.tokens.get(ahead)
    }

    pub(crate) fn kind(&self, ahead: usize) -> Option<Kind> {
        self.token(ahead).map(|token| token.kind)
    }

    /// Whether the token `ahead` is this word of the language.
    pub(crate) fn is(&self, ahead: usize, word: &str) -> bool {
        self.token(ahead).is_some_and(|token| self.source.is(token, word))
    }

    /// Whether the token `ahead` is one of these words.
    pub(crate) fn is_any(&self, ahead: usize, words: &[&str]) -> bool {
        self.token(ahead).is_some_and(|token| words.iter().any(|word| self.source.is(token, word)))
    }

    /// Whether these words come next.
    pub(crate) fn are(&self, words: &[&str]) -> bool {
        words.iter().enumerate().all(|(ahead, word)| self.is(ahead, word))
    }

    /// The place `count` tokens on.
    pub(crate) fn after(self, count: usize) -> Cursor<'t> {
        self.of(self.tokens.get(count..).unwrap_or_default())
    }

    pub(crate) fn skip(&mut self, count: usize) {
        *self = self.after(count);
    }

    /// Goes past these words when they come next.
    pub(crate) fn take(&mut self, words: &[&str]) -> bool {
        let taken = self.are(words);
        if taken {
            self.skip(words.len());
        }
        taken
    }

    /// Where the token at this place starts.
    pub(crate) fn start(&self) -> Option<usize> {
        self.tokens.first().map(|token| token.start)
    }

    /// The text of the script that the tokens from this place on stand in.
    pub(crate) fn text(&self) -> &'t str {
        match (self.tokens.first(), self.tokens.last()) {
            (Some(first), Some(last)) => self.source.between(first.start, last.end),
            _ => "",
        }
    }

    /// The name `token` is, cleaned and cut.
    pub(crate) fn name_of(&self, token: &Token) -> Name {
        let (text, cut) = clean::name(self.source.characters(token), self.limits.name_chars);
        Name { text, quoted: token.kind != Kind::Word, cut }
    }

    /// Whether the token `ahead` is a string.
    pub(crate) fn is_string(&self, ahead: usize) -> bool {
        self.kind(ahead).is_some_and(Kind::is_string)
    }

    /// Goes past the group in parentheses that opens at this place, with all it holds.
    pub(crate) fn skip_group(&mut self) {
        let mut depth = 0_usize;
        let length = self.tokens.iter().position(|token| {
            match token.kind {
                Kind::Open => depth = depth.saturating_add(1),
                Kind::Close => depth = depth.saturating_sub(1),
                _ => {}
            }
            depth == 0
        });
        let length = length.map_or(self.tokens.len(), |at| at.saturating_add(1));
        self.looked(length);
        self.skip(length);
    }

    /// The parts of the list in parentheses that opens at this place.
    pub(crate) fn list(self) -> Parts<'t> {
        Parts::new(self.after(1), true)
    }

    /// The parts that commas make of the tokens from this place on.
    pub(crate) fn parts(self) -> Parts<'t> {
        Parts::new(self, false)
    }
}

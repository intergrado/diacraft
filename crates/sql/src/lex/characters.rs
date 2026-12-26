//! The characters a quoted text stands for.

use std::iter::Peekable;
use std::str::Chars;

use super::{Kind, Quote, Token};
use crate::Dialect;

/// The characters a name or a string stands for, without its quotes. They are read one at a time, so that a text of megabytes costs no more than what is kept of it.
pub(crate) struct Characters<'a> {
    rest: Peekable<Chars<'a>>,
    /// The mark that stands for itself when it is written twice.
    close: Option<char>,
    /// Whether a backslash escapes the next character.
    escapes: bool,
}

impl<'a> Characters<'a> {
    /// Those of `token`, which stands in `text`.
    pub(crate) fn of(text: &'a str, token: &Token, dialect: Dialect) -> Characters<'a> {
        let raw = text.get(token.start..token.end).unwrap_or_default();
        let mysql = dialect == Dialect::MySql;
        let (inside, close, escapes) = match token.kind {
            Kind::String => (between(raw, '\'', '\''), Some('\''), mysql || (dialect == Dialect::PostgreSql && raw.starts_with(['e', 'E']))),
            Kind::Verbatim => (verbatim(raw), None, false),
            Kind::Name(Quote::Double) => (between(raw, '"', '"'), Some('"'), mysql),
            Kind::Name(Quote::Back) => (between(raw, '`', '`'), Some('`'), false),
            Kind::Name(Quote::Bracket) => (between(raw, '[', ']'), Some(']'), false),
            _ => (raw, None, false),
        };
        Characters { rest: inside.chars().peekable(), close, escapes }
    }
}

impl Iterator for Characters<'_> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        loop {
            let next = self.rest.next()?;
            if self.escapes && next == '\\' {
                return self.rest.next().map(|escaped| match escaped {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    other => other,
                });
            }
            if Some(next) != self.close || self.rest.next_if_eq(&next).is_some() {
                return Some(next);
            }
            // One string that goes on after a line end: the text between its two parts is white space.
            while self.rest.next_if(|c| *c != next).is_some() {}
            self.rest.next();
        }
    }
}

/// What stands between the first `open` of `raw` and the `close` at its end.
fn between(raw: &str, open: char, close: char) -> &str {
    let inside = raw.split_once(open).map_or("", |(_, inside)| inside);
    inside.strip_suffix(close).unwrap_or(inside)
}

/// What stands between two dollar tags, or in `q'[ … ]'`.
fn verbatim(raw: &str) -> &str {
    if let Some(tagged) = raw.strip_prefix('$') {
        let tag = tagged.find('$').map_or(0, |at| at.saturating_add(2));
        return raw.get(tag..raw.len().saturating_sub(tag)).unwrap_or_default();
    }
    let mut inside = between(raw, '\'', '\'').chars();
    inside.next();
    inside.next_back();
    inside.as_str()
}

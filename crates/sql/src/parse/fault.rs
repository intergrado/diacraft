//! A mistake found in a part of a statement, before its table is known.

use super::Cursor;
use crate::ProblemCode;
use crate::lex::Token;

/// A mistake found in a part of a statement. What reads the part does not know its table, so the one that does tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fault {
    pub(crate) code: ProblemCode,
    /// The bytes of the script that a message quotes. The first one is the place.
    pub(crate) start: usize,
    pub(crate) end: usize,
}

impl Fault {
    /// One at `token`.
    pub(crate) fn at(token: &Token, code: ProblemCode) -> Fault {
        Fault { code, start: token.start, end: token.end }
    }

    /// One over all of `cursor`, or at `otherwise` when that is empty.
    pub(crate) fn over(cursor: &Cursor<'_>, code: ProblemCode, otherwise: usize) -> Fault {
        match (cursor.tokens.first(), cursor.tokens.last()) {
            (Some(first), Some(last)) => Fault { code, start: first.start, end: last.end },
            _ => Fault { code, start: otherwise, end: otherwise },
        }
    }
}

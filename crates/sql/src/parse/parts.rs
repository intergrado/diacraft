//! The parts that commas make of a list.

use super::Cursor;
use crate::lex::{Kind, Token};

/// The parts that commas make of a list, or of the clauses of a statement. Commas in parentheses make none.
pub(crate) struct Parts<'t> {
    /// What is not read yet. Once the parts are through, what follows the list.
    pub(crate) rest: Cursor<'t>,
    /// Whether a closing parenthesis ends the list.
    closes: bool,
    begun: bool,
    /// Whether the list is through, and whether by its parenthesis.
    done: bool,
    pub(crate) closed: bool,
}

/// One part of a list.
pub(crate) struct Part<'t> {
    pub(crate) cursor: Cursor<'t>,
    /// The comma or the parenthesis after it. `None` when the tokens end first.
    pub(crate) end: Option<&'t Token>,
}

impl<'t> Parts<'t> {
    pub(super) fn new(rest: Cursor<'t>, closes: bool) -> Parts<'t> {
        Parts { rest, closes, begun: false, done: false, closed: false }
    }
}

impl<'t> Iterator for Parts<'t> {
    type Item = Part<'t>;

    /// The next part. An empty list has none, and neither has the end of the tokens after a comma.
    fn next(&mut self) -> Option<Part<'t>> {
        if self.done {
            return None;
        }
        let mut depth = 0_usize;
        let length = self.rest.tokens.iter().position(|token| {
            match token.kind {
                Kind::Open => depth = depth.saturating_add(1),
                Kind::Close if depth == 0 => return self.closes,
                Kind::Close => depth = depth.saturating_sub(1),
                Kind::Comma => return depth == 0,
                _ => {}
            }
            false
        });
        let tokens = self.rest.tokens;
        let (part, _) = tokens.split_at_checked(length.unwrap_or(tokens.len())).unwrap_or_default();
        let end = length.and_then(|at| tokens.get(at));
        let cursor = self.rest.of(part);
        self.rest.looked(part.len().saturating_add(1));
        self.rest.skip(part.len().saturating_add(1));
        self.closed = end.is_some_and(|end| end.kind == Kind::Close);
        self.done = end.is_none_or(|end| end.kind == Kind::Close);
        let first = !std::mem::replace(&mut self.begun, true);
        let nothing = part.is_empty() && (end.is_none() || (first && self.closed));
        (!nothing).then_some(Part { cursor, end })
    }
}

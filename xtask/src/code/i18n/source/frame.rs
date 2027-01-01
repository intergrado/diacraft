//! A bracket that is open where a token stands.

use super::{Token, callee_before, type_before};

/// A bracket that is open where a token stands: whose it is, which argument the token is in and where that argument begins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Frame {
    /// The bracket as it opens: `(`, `[` or `{`.
    pub(crate) open: char,
    /// Its place among the tokens.
    pub(crate) at: usize,
    /// The name it belongs to, as [`super::Call::callee`] has it.
    pub(crate) callee: Option<String>,
    /// The type or module before the `::` of that name.
    pub(crate) of: Option<String>,
    /// The argument the token is in, from 0.
    pub(crate) arg: usize,
    /// The place of that argument's first token.
    pub(crate) from: usize,
    /// Whether a `let` of this block is under way: what stands in it is a value of its own and not what the block gives.
    pub(crate) binds: bool,
}

impl Frame {
    /// Whether the bracket opens the fields of a struct: `Failed { cmd, msg: … }`, and not a block.
    pub(crate) fn has_fields(&self, tokens: &[Token]) -> bool {
        let is_type = self.callee.as_deref().is_some_and(|name| name.starts_with(char::is_uppercase));
        if self.open != '{' || !is_type {
            return false;
        }
        let first = self.at.saturating_add(1);
        is_mark(tokens, first, '.')
            || (word(tokens, first).is_some() && (is_field(tokens, first) || [',', '}'].iter().any(|c| is_mark(tokens, first + 1, *c))))
    }

    /// The field whose value the token is in, of a bracket that has fields.
    pub(crate) fn field<'a>(&self, tokens: &'a [Token]) -> Option<&'a str> {
        word(tokens, self.from)
    }
}

/// Whether the token at `at` is the mark `c`.
pub(crate) fn is_mark(tokens: &[Token], at: usize, c: char) -> bool {
    tokens.get(at) == Some(&Token::Punct(c))
}

/// The word at `at`, when the token there is one.
pub(crate) fn word(tokens: &[Token], at: usize) -> Option<&str> {
    match tokens.get(at) {
        Some(Token::Ident(name)) => Some(name),
        _ => None,
    }
}

/// Puts the token at `at` into the brackets that are `open` before it: they are then those around the token after it.
pub(crate) fn follow(open: &mut Vec<Frame>, tokens: &[Token], at: usize) {
    match tokens.get(at) {
        Some(&Token::Punct(bracket @ ('(' | '[' | '{'))) => open.push(Frame {
            open: bracket,
            at,
            callee: callee_before(tokens, at),
            of: type_before(tokens, at),
            arg: 0,
            from: at.saturating_add(1),
            binds: false,
        }),
        Some(Token::Punct(')' | ']' | '}')) => {
            open.pop();
        }
        Some(Token::Punct(',')) => {
            if let Some(frame) = open.last_mut() {
                frame.arg = frame.arg.saturating_add(1);
                frame.from = at.saturating_add(1);
            }
        }
        Some(Token::Punct(';')) => {
            if let Some(frame) = open.last_mut() {
                frame.binds = false;
            }
        }
        Some(Token::Ident(name)) if name == "let" => {
            // `if let` and `while let` bind no value of the block they stand in.
            let tests = at.checked_sub(1).is_some_and(|i| matches!(word(tokens, i), Some("if" | "while")) || is_mark(tokens, i, '&'));
            if let Some(frame) = open.last_mut().filter(|frame| frame.open == '{' && !tests) {
                frame.binds = true;
            }
        }
        _ => {}
    }
}

/// Whether the word at `at` is a field with its value after it: `name: …`, and not a path's `::`.
fn is_field(tokens: &[Token], at: usize) -> bool {
    is_mark(tokens, at + 1, ':') && !is_mark(tokens, at + 2, ':')
}

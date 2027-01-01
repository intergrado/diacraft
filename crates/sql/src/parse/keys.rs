//! The columns of a key.

use super::{Cursor, Fault, naming};
use crate::ProblemCode;
use crate::lex::{Kind, Token};
use crate::path::Name;

/// What a key is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum KeyOf {
    Columns(Vec<String>),
    /// The columns of a unique index made before.
    Index(Name),
    /// An expression, which makes no key set.
    Expression,
}

/// Reads what a primary key or a unique constraint is of, from after its words on, and goes past it.
///
/// # Errors
/// It has no list that can be read, or a list that is too long. `start` is where the constraint starts.
pub(crate) fn key_of(cursor: &mut Cursor<'_>, start: usize) -> Result<KeyOf, Fault> {
    let whole = *cursor;
    while let Some(kind) = cursor.kind(0) {
        if kind == Kind::Open {
            return columns(cursor, start);
        }
        if cursor.are(&["USING", "INDEX"]) {
            cursor.skip(2);
            return naming::name(cursor, ProblemCode::ElementNotRead, start).map(KeyOf::Index);
        }
        cursor.skip(1);
    }
    Err(Fault { start, ..Fault::over(&whole, ProblemCode::ElementNotRead, start) })
}

/// Reads the list of a key that opens at this place, and goes past it. A length, `ASC`, `DESC` and the other words after a name are passed over.
///
/// # Errors
/// A column has no name, or there are more than a key may have.
pub(crate) fn columns(cursor: &mut Cursor<'_>, start: usize) -> Result<KeyOf, Fault> {
    let mut parts = cursor.list();
    let mut names = Vec::new();
    let mut fault = None;
    let mut expression = false;
    let mut count = 0_usize;
    for part in parts.by_ref() {
        count = count.saturating_add(1);
        if count > cursor.limits.key_columns || expression || fault.is_some() {
            continue;
        }
        let mut column = part.cursor;
        if is_expression(&column) {
            expression = true;
            continue;
        }
        match naming::name(&mut column, ProblemCode::ElementNotRead, start) {
            Ok(name) => names.push(name.text),
            Err(found) => fault = Some(found),
        }
    }
    let whole = Fault {
        code: ProblemCode::ElementNotRead,
        start,
        end: parts.rest.start().unwrap_or_else(|| cursor.tokens.last().map_or(start, |last| last.end)),
    };
    *cursor = parts.rest;
    match fault {
        _ if count > cursor.limits.key_columns => Err(Fault { code: ProblemCode::KeyTooLong, ..whole }),
        Some(fault) => Err(fault),
        None if expression => Ok(KeyOf::Expression),
        None if names.is_empty() => Err(whole),
        None => Ok(KeyOf::Columns(names)),
    }
}

/// Whether a part of a key's list is more than a name with a length and words after it.
fn is_expression(column: &Cursor<'_>) -> bool {
    let is_length =
        |inside: &[Token]| matches!(inside, [open, length, close] if [open.kind, length.kind, close.kind] == [Kind::Open, Kind::Number, Kind::Close]);
    column.looked(column.tokens.len());
    match column.tokens {
        [] => false,
        // A string is no expression: it is a name in SQLite and a mistake elsewhere.
        [first, rest @ ..] if first.kind.is_name() || first.kind.is_string() => {
            let words = if rest.first().is_some_and(|token| token.kind == Kind::Open) {
                match rest.split_at_checked(3) {
                    Some((length, words)) if is_length(length) => words,
                    _ => return true,
                }
            } else {
                rest
            };
            // The name of a collation may have a schema.
            let collated = words.first().is_some_and(|word| column.source.is(word, "COLLATE"));
            words.iter().any(|token| !token.kind.is_name() && !(collated && token.kind == Kind::Period))
        }
        _ => true,
    }
}

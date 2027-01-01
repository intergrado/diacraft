//! Where a statement's first word and its text end: at a line end, at a `;`, or at a `#` that starts a comment.

use crate::cursor::Cursor;
use crate::label::take_text;

/// Takes the rest of the statement at `cursor`, up to its end. The end is not taken.
pub(crate) fn take<'a>(cursor: &mut Cursor<'a>) -> &'a str {
    take_text(cursor, |c| matches!(c, '\n' | ';' | '#'))
}

/// Whether a comment starts at `cursor`: a `#` that starts no entity code.
pub(crate) fn is_comment(cursor: Cursor<'_>) -> bool {
    let mut probe = cursor;
    cursor.peek() == Some('#') && take(&mut probe).is_empty()
}

/// The word `text` starts with: letters, digits and `_`, empty when it starts with another character.
pub(crate) fn word(text: &str) -> &str {
    let end = text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(text.len());
    text.get(..end).unwrap_or_default()
}

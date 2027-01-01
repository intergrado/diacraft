//! Where a statement of a class diagram ends: at a line end, or at a `%%` outside quotes, which starts a comment.

use crate::cursor::{Cursor, is_blank};
use crate::error::Refusal;

/// What the words of a refused body say.
const BRACE_IN_BODY: &str = "a brace in the body of a class is refused";

/// Passes the blanks, the `;` and the comment at `cursor`. Whether the statement ends there: at a line end, at the end of the text, or at the `}` of the namespace it stands in.
pub(super) fn is_over(cursor: &mut Cursor<'_>, is_in_namespace: bool) -> bool {
    cursor.take_while(|c| is_blank(c) || c == ';');
    skip_comment(cursor);
    matches!(cursor.peek(), None | Some('\n')) || (is_in_namespace && cursor.peek() == Some('}'))
}

/// Passes a comment to the end of its line.
pub(super) fn skip_comment(cursor: &mut Cursor<'_>) {
    if cursor.rest().starts_with("%%") {
        cursor.take_while(|c| c != '\n');
    }
}

/// The word `text` starts with: letters, digits and `_` of ASCII, empty when it starts with another character.
pub(super) fn word(text: &str) -> &str {
    let end = text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(text.len());
    text.get(..end).unwrap_or_default()
}

/// Takes the rest of the line: its text up to a comment, without the blanks and the `;` at its end. The comment is taken too. In a line of styles a `#` starts a colour and no entity code,
/// so `keeps_codes` is false there and every `;` at the end goes.
pub(super) fn rest_of_line<'a>(cursor: &mut Cursor<'a>, keeps_codes: bool) -> &'a str {
    let taken = cursor.take(end_of(cursor.rest(), |_, _| false));
    skip_comment(cursor);
    trimmed(taken, keeps_codes)
}

/// Takes one line of the body of a class, up to its end or to the `}` that closes the body, which is not taken. A comment is taken with it.
pub(super) fn body_line<'a>(cursor: &mut Cursor<'a>) -> Result<&'a str, Refusal> {
    let at = cursor.at;
    let taken = cursor.take(end_of(cursor.rest(), |c, is_quoted| !is_quoted && matches!(c, '{' | '}')));
    if cursor.peek() == Some('{') || taken.contains(['{', '}']) {
        return Err(Refusal::syntax(at, BRACE_IN_BODY));
    }
    skip_comment(cursor);
    Ok(trimmed(taken, true))
}

/// The byte of `raw` where its statement ends: at a line end, at a `%%` outside quotes, or at a character that `is_end` holds for, told whether it stands in quotes.
fn end_of(raw: &str, is_end: impl Fn(char, bool) -> bool) -> usize {
    let mut is_quoted = false;
    for (at, c) in raw.char_indices() {
        let is_comment = !is_quoted && c == '%' && raw.get(at..).is_some_and(|rest| rest.starts_with("%%"));
        if c == '\n' || is_comment || is_end(c, is_quoted) {
            return at;
        }
        is_quoted ^= c == '"';
    }
    raw.len()
}

/// `text` without the blanks and the `;` at its end. The `;` that closes an entity code stays where `keeps_codes` says so.
fn trimmed(text: &str, keeps_codes: bool) -> &str {
    let mut text = text.trim_matches(is_blank);
    while let Some(shorter) = text.strip_suffix(';') {
        let name = shorter.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '_');
        if keeps_codes && name.len() < shorter.len() && name.ends_with('#') {
            break;
        }
        text = shorter.trim_end_matches(is_blank);
    }
    text
}

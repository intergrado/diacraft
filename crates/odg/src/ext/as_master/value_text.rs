//! How the value of a cell is spelled in an item that says what of a shape is its master's.

use crate::ext::names;

/// What a cell with no value is written as.
pub(crate) const NO_VALUE: &str = "~";

/// Writes the text of a value at the end of `out`.
pub(crate) fn push(out: &mut String, text: &str) {
    for b in text.bytes() {
        if is_plain(b) { out.push(char::from(b)) } else { names::push_escaped(out, b) }
    }
}

/// The text of a value that `text` spells, or `None` for one that [`push`] does not write.
pub(crate) fn read(text: &str) -> Option<String> {
    names::unescape_with(text, is_plain)
}

/// Whether a byte of a value stands for itself: a letter, a digit, and the marks of a number and of a colour.
fn is_plain(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-' | b'#')
}

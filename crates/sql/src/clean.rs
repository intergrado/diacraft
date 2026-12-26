//! Text of a script made fit for a drawing or a message: characters that end a line or turn the text round are taken out, and what is too long is cut.

use diacraft_container::text::turns_text_round;

/// Most characters of the script that a problem quotes.
const FOUND_CHARS: usize = 40;

/// The first `most` characters of a name, and whether more were left out.
pub(crate) fn name(characters: impl Iterator<Item = char>, most: usize) -> (String, bool) {
    let mut kept = characters.filter(|c| is_kept(*c));
    let name: String = kept.by_ref().take(most).collect();
    (name, kept.next().is_some())
}

/// A comment of at most `most` bytes, its lines apart at line feeds, and whether more was left out.
pub(crate) fn comment(characters: impl Iterator<Item = char>, most: usize) -> (String, bool) {
    let mut comment = String::new();
    let mut returned = false;
    for c in characters {
        let after_return = std::mem::replace(&mut returned, c == '\r');
        let c = match c {
            '\n' if after_return => continue,
            '\n' | '\r' => '\n',
            '\t' => ' ',
            other if is_kept(other) => other,
            _ => continue,
        };
        if comment.len().saturating_add(c.len_utf8()) > most {
            return (comment, true);
        }
        comment.push(c);
    }
    (comment, false)
}

/// What a problem quotes of `raw`: a run of white space is one space.
pub(crate) fn found(raw: &str) -> String {
    words(raw, FOUND_CHARS)
}

/// The first `most` characters of `raw`, a run of white space in it one space.
pub(crate) fn words(raw: &str, most: usize) -> String {
    let mut text = String::new();
    let mut length = 0_usize;
    let mut space = false;
    for c in raw.trim_start().chars() {
        if c.is_whitespace() {
            space = true;
        } else if is_kept(c) {
            if std::mem::take(&mut space) {
                text.push(' ');
                length = length.saturating_add(1);
            }
            if length >= most {
                break;
            }
            text.push(c);
            length = length.saturating_add(1);
        }
    }
    text.truncate(text.trim_end().len());
    text
}

/// Whether a drawing keeps `c`.
pub(crate) fn is_kept(c: char) -> bool {
    !c.is_control() && !turns_text_round(c)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sql/src/clean/tests.rs"]
mod tests;

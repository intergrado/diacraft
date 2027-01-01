//! The places of a reason's row by their names: which value each takes, and when a row with few letters of its own may be a row.
//!
//! The window's matching (`catalogs`) and the check of the words (`cargo xtask i18n`) both read the names here, so that a row that the check allows is one that the window checks.

/// The fewest letters of its own that a row with places has, unless each of its places is checked: with fewer it fits texts that are another's.
pub const FEWEST_LETTERS: usize = 10;

/// The places whose value is a reason too, and is looked up in turn. Any other value is a person's or the file's, and stays as it is.
const REASONS: &[&str] = &["e", "error", "message", "msg", "problem", "reason", "why", "words"];

/// The places whose value is a number, in digits.
const NUMBERS: &[&str] = &["id", "index", "n", "number"];

/// The places whose value is the name of a cell, which is one word.
const CELLS: &[&str] = &["cell"];

/// The places that take nothing but their own kind of value in every row, however long it is, so that a row does not take the sentences after them into its place.
const STRICT: &[&str] = &["cell", "number"];

/// The name of a place without the number that tells two places of one row apart (`error2`).
fn name_of(place: &str) -> &str {
    place.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// Whether the value of `place` is a reason, and is looked up.
pub(crate) fn holds_a_reason(place: &str) -> bool {
    REASONS.contains(&name_of(place))
}

/// Whether the value of `place` is checked before a row takes it, so that a row may have it however few its letters are.
pub fn is_checked_place(place: &str) -> bool {
    let name = name_of(place);
    REASONS.contains(&name) || NUMBERS.contains(&name) || CELLS.contains(&name)
}

/// Whether `place` takes its own kind of value alone in every row.
pub(crate) fn is_strict(place: &str) -> bool {
    STRICT.contains(&name_of(place))
}

/// Whether `value`, which is no reason, is of the kind that `place` takes: digits for a number, one word with no full stop at its end for a cell. No for a place of another kind.
pub(crate) fn takes(place: &str, value: &str) -> bool {
    let name = name_of(place);
    if NUMBERS.contains(&name) {
        !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
    } else {
        CELLS.contains(&name) && !value.is_empty() && !value.contains(char::is_whitespace) && !value.ends_with('.')
    }
}

/// Whether `english`, the text of a row with places, has fewer than [`FEWEST_LETTERS`] letters of its own.
pub(crate) fn is_short(english: &str) -> bool {
    let mut letters = 0_usize;
    let mut chars = english.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' && chars.next_if_eq(&'{').is_none() {
            // A place: its name is not a letter of the row's own.
            chars.by_ref().find(|c| *c == '}');
        } else if c.is_alphabetic() {
            letters = letters.saturating_add(1);
        }
    }
    letters < FEWEST_LETTERS
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/i18n/src/places/tests.rs"]
mod tests;

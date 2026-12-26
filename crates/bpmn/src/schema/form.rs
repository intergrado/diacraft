//! The form that the schema asks of a value.

use super::Kind;
use crate::write::is_id;

/// The characters that XML calls blanks.
pub(crate) const BLANKS: [char; 4] = [' ', '\t', '\n', '\r'];

/// The form that the schema asks of the value of an attribute, or of the text of an element that is only a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Any text.
    Text,
    /// An address. Nothing is asked of it, and nothing is ever done with it.
    Address,
    /// `true` or `false`, `1` or `0`.
    Yes,
    /// A whole number of any size.
    Whole,
    /// A whole number of 32 bits.
    Int,
    /// One of these words.
    Word(&'static [&'static str]),
    /// The id of the element itself.
    Id,
    /// A closed reference that is the bare id of an element of the file.
    Bare(Kind),
    /// A closed reference that may have a prefix, which stands for the namespace of the file that has the element.
    Closed(Kind),
    /// A reference that may name something outside, and may name nothing. It is a word, unless it names an element of the file of the kind that is told here.
    Open(Option<Kind>),
}

impl Form {
    /// Whether `value` has this form. The schema passes over blanks round every value that is no text and no word of a list.
    pub fn fits(self, value: &str) -> bool {
        let trimmed = value.trim_matches(BLANKS);
        match self {
            Form::Text | Form::Address => true,
            Form::Yes => yes(trimmed).is_some(),
            Form::Whole => is_whole(trimmed),
            Form::Int => trimmed.parse::<i32>().is_ok(),
            Form::Word(words) => words.contains(&value),
            Form::Id | Form::Bare(_) => is_id(trimmed, usize::MAX),
            Form::Closed(_) | Form::Open(_) => {
                let (prefix, local) = trimmed.split_once(':').unwrap_or(("x", trimmed));
                is_id(prefix, usize::MAX) && is_id(local, usize::MAX)
            }
        }
    }

    /// Whether `value` and `other`, both of this form, say the same.
    pub fn says_the_same(self, value: &str, other: &str) -> bool {
        if matches!(self, Form::Text | Form::Word(_)) {
            return value == other;
        }
        let (value, other) = (value.trim_matches(BLANKS), other.trim_matches(BLANKS));
        match self {
            Form::Yes => yes(value).is_some() && yes(value) == yes(other),
            Form::Whole | Form::Int => is_whole(value) && is_whole(other) && number(value) == number(other),
            _ => value == other,
        }
    }

    /// What a closed reference leads to. `None` for any other form.
    pub fn leads_to(self) -> Option<Kind> {
        if let Form::Bare(kind) | Form::Closed(kind) = self { Some(kind) } else { None }
    }
}

/// Whether `value` says yes. `None` for one that says neither yes nor no.
fn yes(value: &str) -> Option<bool> {
    match value {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

/// Whether `value` is digits, with a sign before them or none.
fn is_whole(value: &str) -> bool {
    let digits = value.strip_prefix(['+', '-']).unwrap_or(value);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether the whole number `value` is below 0, and its digits from the first that counts.
fn number(value: &str) -> (bool, &str) {
    let digits = value.trim_start_matches(['+', '-']).trim_start_matches('0');
    (value.starts_with('-') && !digits.is_empty(), digits)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/schema/form/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/bpmn/src/schema/form/kani_proofs.rs"]
mod kani_proofs;

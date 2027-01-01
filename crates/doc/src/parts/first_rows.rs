//! The format rows that a text begins with.

use super::shape::TextPart;

/// The `Character` and `Paragraph` rows of the first character that `parts` show: those that the last markers before it name, and row 0 for a kind with no marker there.
/// **A marker holds from where it stands**, so one behind the first characters says nothing of them. A text that shows no character has the rows of its last markers, which a
/// character typed into it takes.
pub fn first_rows(parts: &[TextPart]) -> (u32, u32) {
    let (mut cp, mut pp) = (0, 0);
    for part in parts {
        match part {
            TextPart::Cp(ix) => cp = *ix,
            TextPart::Pp(ix) => pp = *ix,
            TextPart::Chars(shown) | TextPart::Fld { text: shown, .. } if !shown.is_empty() => break,
            _ => {}
        }
    }
    (cp, pp)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/parts/first_rows/tests.rs"]
mod tests;

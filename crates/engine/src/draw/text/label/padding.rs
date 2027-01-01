//! Whether blank space pads the words of a connector, which a white ground of DiaCraft's would cover.

use diacraft_doc::{Text, TextPart};

/// The fewest blanks at the begin or the end of a line that pad it. A tab there pads it by itself.
const PADDING: usize = 4;

/// Whether the words of `text` are pushed aside by blank space: the first or the last line holds nothing but blanks, or a line begins or ends with a tab
/// or [`PADDING`] blanks or more. A blank is a space, a no-break space or a tab. A line ends at a paragraph's end, a line break or the end of the words,
/// and a text with no characters pads nothing.
pub(super) fn padded(text: &Text) -> bool {
    let mut chars = text.parts.iter().flat_map(shown).peekable();
    if chars.peek().is_none() {
        return false;
    }
    // Of the line that is being walked: whether it has a word, and the blanks since its start or its last word.
    let (mut first, mut words, mut blanks, mut tab) = (true, false, 0_usize, false);
    for c in chars.map(Some).chain([None]) {
        match c {
            Some(' ' | '\u{a0}' | '\t') => (blanks, tab) = (blanks.saturating_add(1), tab || c == Some('\t')),
            Some('\n' | '\u{2028}') | None => {
                let pads = if words { tab || blanks >= PADDING } else { first || c.is_none() };
                if pads {
                    return true;
                }
                (first, words, blanks, tab) = (false, false, 0, false);
            }
            Some(_) => {
                if !words && (tab || blanks >= PADDING) {
                    return true;
                }
                (words, blanks, tab) = (true, 0, false);
            }
        }
    }
    false
}

/// The characters a part of a text shows.
fn shown(part: &TextPart) -> std::str::Chars<'_> {
    match part {
        TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => chars.chars(),
        _ => "".chars(),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/text/label/padding/tests.rs"]
mod tests;

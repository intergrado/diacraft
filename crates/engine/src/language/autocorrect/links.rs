//! Whether characters of a shape's text are inside a hyperlink.

use diacraft_doc::{Text, TextPart};
use diacraft_odg::LinkPlace;

/// Whether a link of `text` covers one of the characters `from..to`, counted as the text editor counts them: fields left out, line breaks in.
///
/// A link stands by the paragraph and by the characters of it, where the text of a field counts.
pub(super) fn covers(text: &Text, from: usize, to: usize) -> bool {
    let links: Vec<LinkPlace> = diacraft_odg::links_of(text, &mut 0).into_iter().map(|link| link.at).collect();
    if links.is_empty() || from >= to {
        return false;
    }
    let linked = |paragraph: usize, at: usize| links.iter().any(|link| link.paragraph == paragraph && (link.from..link.to).contains(&at));
    let (mut editor, mut paragraph, mut at, mut after_return) = (0_usize, 0_usize, 0_usize, false);
    for part in &text.parts {
        let (chars, typed) = match part {
            TextPart::Chars(chars) => (chars, true),
            TextPart::Fld { text, .. } => (text, false),
            _ => continue,
        };
        for c in chars.chars() {
            if typed {
                if editor >= to {
                    return false;
                }
                // A break is the end of a paragraph and no character of it, so no link covers it.
                if editor >= from && !matches!(c, '\n' | '\r') && linked(paragraph, at) {
                    return true;
                }
                editor = editor.saturating_add(1);
            }
            // A line feed after a carriage return is the rest of its break.
            if c == '\r' || (c == '\n' && !after_return) {
                paragraph = paragraph.saturating_add(1);
                at = 0;
            } else if c != '\n' {
                at = at.saturating_add(1);
            }
            after_return = c == '\r';
        }
    }
    false
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/language/autocorrect/links/tests.rs"]
mod tests;

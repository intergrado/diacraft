//! The simple HTML tags that mark words of a label, which the text of the label leaves out: `<b>`, `<i>`, `<strong>`, `<em>`, `<code>`, `<small>` and `<p>` with no attribute, `<span>` and `<font>`
//! with any, and their closing forms. Any other tag is text.

use crate::limits::MAX_TAG_BYTES;

/// The tags with no attribute that mark words, those with attributes that do, and the one that begins a line.
const BARE: [&str; 6] = ["b", "i", "strong", "em", "code", "small"];
const WITH_ATTRIBUTES: [&str; 2] = ["span", "font"];
const PARAGRAPH: &str = "p";

/// What a tag does to the text it is left out of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    /// Its words would look other than the rest, which a label does not keep.
    Format,
    /// `<p>`: a line begins.
    Paragraph,
    /// A closing tag: nothing.
    Nothing,
}

/// A tag that is left out: what it does, and how many bytes it takes, with the line end after a `<p>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Tag {
    pub(super) effect: Effect,
    pub(super) length: usize,
}

/// The tag that starts at byte `at` of `raw`, `None` for any text that is none of the tags left out. A tag is looked for within [`MAX_TAG_BYTES`], so that no run of openings is read again and again.
pub(super) fn tag_at(raw: &str, at: usize) -> Option<Tag> {
    let tag = raw.get(at..)?;
    let after = tag.strip_prefix('<')?;
    let (is_closing, after) = after.strip_prefix('/').map_or((false, after), |rest| (true, rest));
    let name_length = after.bytes().take_while(u8::is_ascii_alphanumeric).count();
    let (name, rest) = after.split_at_checked(name_length)?;
    let is = |names: &[&str]| names.iter().any(|known| name.eq_ignore_ascii_case(known));
    let takes_attributes = is(&WITH_ATTRIBUTES);
    if !(takes_attributes || is(&BARE) || name.eq_ignore_ascii_case(PARAGRAPH)) {
        return None;
    }
    let end = if takes_attributes {
        if !rest.starts_with(|c: char| c == '>' || c == '/' || c.is_ascii_whitespace()) {
            return None;
        }
        end_of_attributes(rest)?
    } else {
        let bare = rest.trim_start_matches(|c: char| c.is_ascii_whitespace());
        let bare = bare.strip_prefix('/').unwrap_or(bare);
        rest.len().checked_sub(bare.len())?.checked_add(1).filter(|_| bare.starts_with('>'))?
    };
    let mut length = tag.len().checked_sub(rest.len())?.checked_add(end)?;
    let effect = match (is_closing, name.eq_ignore_ascii_case(PARAGRAPH)) {
        (true, _) => Effect::Nothing,
        (false, true) => {
            length = length.checked_add(line_end_after(tag.get(length..)?))?;
            Effect::Paragraph
        }
        (false, false) => Effect::Format,
    };
    Some(Tag { effect, length })
}

/// How many bytes the blanks and the one line end at the start of `text` are, which belong to the line a tag ends.
pub(super) fn line_end_after(text: &str) -> usize {
    let rest = text.trim_start_matches([' ', '\t']);
    let rest = rest.strip_prefix('\n').unwrap_or(rest);
    text.len().saturating_sub(rest.len())
}

/// The length of the attributes and the `>` that ends them, at the start of `rest`. A quote after a `=` holds a `>` of its own. A `<` outside one ends the look, as does [`MAX_TAG_BYTES`].
fn end_of_attributes(rest: &str) -> Option<usize> {
    let mut quote = None;
    let mut is_after_equals = false;
    for (at, byte) in rest.bytes().enumerate().take(MAX_TAG_BYTES) {
        match (quote, byte) {
            (Some(open), _) if byte == open => quote = None,
            (Some(_), _) => {}
            (None, b'>') => return at.checked_add(1),
            (None, b'<') => return None,
            (None, b'"' | b'\'') if is_after_equals => quote = Some(byte),
            (None, _) => {}
        }
        if !byte.is_ascii_whitespace() {
            is_after_equals = byte == b'=' && quote.is_none();
        }
    }
    None
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/label/tag/tests.rs"]
mod tests;

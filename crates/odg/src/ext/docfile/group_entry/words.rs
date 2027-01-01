//! The own text of a group in its entry of the document file: that it is empty, where the group took the words of its master away, and the words the group hides, which its
//! face holds none of.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Shape, Text};

use crate::error::OdgError;
use crate::ext::docfile::{Gate, Steps};
use crate::ext::names::TEXT;
use crate::ext::payload::{self, Tier2};
use crate::read::Reader;
use crate::write::WriteError;
use crate::write::elements::groups::holds_text;
use crate::write::elements::hidden_text::hides_text;
use crate::write::splice::WORDS_XML_CHAR;

/// The attribute of a group's entry that says what became of the words of its master, and its one value: the group shows none, and has a text of its own that is empty.
const ATTR_WORDS: &str = "words";
const NO_WORDS: &str = "none";

/// What a character and a part of a text take of the memory a save holds while its attribute is made: the text, the tree of its markup, and the attribute.
const CHAR_BYTES: u64 = 4;
const PART_BYTES: u64 = 512;

/// The attribute that says the own text of the group `shape`, on the page with the `ID` `page`, where its face does not: [`TEXT`], the words the group hides as a shape's data holds a text, and
/// [`ATTR_WORDS`] for a group `linked` to a master that took the master's words away. `None` for a group that shows its words, and for one that has none of its own. A text that no attribute can
/// hold is refused in words, as that of a shape is.
pub(in crate::ext::docfile) fn attr(
    (shape, page): (&Shape, u32),
    linked: bool,
    steps: &mut Steps,
    gate: &mut Gate<'_>,
) -> Result<Option<(String, String)>, WriteError> {
    let Some(text) = shape.text.as_deref() else { return Ok(None) };
    if !holds_text(shape) {
        return Ok(linked.then(|| (ATTR_WORDS.to_owned(), NO_WORDS.to_owned())));
    }
    if !hides_text(shape, &gate.hidden_text, Some(page)) {
        return Ok(None);
    }
    let (parts, chars) = (text.parts.len() as u64, Tier2::text_bytes(text) as u64);
    // (A walk past its room stops, and the caller's check refuses the save.)
    if !steps.take(parts.saturating_add(chars / 64)) {
        return Ok(None);
    }
    gate.take(chars.saturating_mul(CHAR_BYTES).saturating_add(parts.saturating_mul(PART_BYTES)))?;
    let words = Tier2 { text: Some(text.clone()), ..Tier2::default() };
    let attrs = payload::encode(&words).map_err(WriteError::Unsupported)?.ok_or(WriteError::Unsupported(WORDS_XML_CHAR))?;
    Ok(attrs.into_iter().find(|(name, _)| name == TEXT))
}

/// Whether the attributes of an entry hold the words the group hides, which no markup of the file says.
pub(in crate::ext::docfile) fn hides(attrs: &[(String, String)]) -> bool {
    attrs.iter().any(|(name, _)| name == TEXT)
}

/// The own text that the entry `entry` gives its group: the words it hides, an empty text where it took its master's away, and `None` where the entry says nothing of it.
pub(in crate::ext::docfile) fn read(r: &mut Reader<'_>, entry: &El) -> Result<Option<Arc<Text>>, OdgError> {
    if let Some(said) = entry.attr(TEXT) {
        let text = payload::read_text_fragment(r, said)?;
        if text.is_none() {
            r.warn("diacraft_tier2_unreadable", || "the DiaCraft text of a group does not read, and is left out".to_owned());
        }
        return Ok(text.map(Arc::new));
    }
    Ok((entry.attr(ATTR_WORDS) == Some(NO_WORDS)).then(Arc::default))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/ext/docfile/group_entry/words/tests.rs"]
mod tests;

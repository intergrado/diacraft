//! The characters an old drawing writes for the control characters XML cannot hold.

use std::borrow::Cow;

/// Reads the private-use characters of an old drawing: a tab, a line feed and a carriage return as themselves, and the rest of the block left out.
pub(crate) fn decoded(text: Cow<'_, str>) -> Cow<'_, str> {
    let Some(at) = text.find(|c| matches!(c, '\u{E000}'..='\u{E01F}')) else {
        return text;
    };
    let mut restored = String::with_capacity(text.len());
    restored.push_str(text.get(..at).unwrap_or_default());
    for c in text.get(at..).unwrap_or_default().chars() {
        match c {
            '\u{E009}' => restored.push('\t'),
            '\u{E00A}' => restored.push('\n'),
            '\u{E00D}' => restored.push('\r'),
            '\u{E000}'..='\u{E01F}' => {}
            _ => restored.push(c),
        }
    }
    Cow::Owned(restored)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vdx/src/values/characters/tests.rs"]
mod tests;

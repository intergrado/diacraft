//! What a copy of a text keeps of the markup its paragraphs were read from.

use std::sync::Arc;

use super::{ELEMENT_IDS, OdfParagraph, OdfRun, OdfText, OdfTextStyle};
use crate::sheet::raw::{RawAttrs, RawElement, local_name};

/// The attributes of an element of a text that name styles, by their local names.
const STYLE_NAMES: [&str; 4] = ["style-name", "visited-style-name", "cond-style-name", "class-names"];

/// What a copy of a text keeps of `held`: **the elements round its characters that are no span** (a hyperlink, a field), each as `keep` gives it, at the places they had, with the stamp that
/// tells whether a paragraph still has the characters it was read with, and where the links stand when it has not. The copy names no style and is in no list: its look is its cells' to say.
pub fn copied_text(held: &OdfText, mut keep: impl FnMut(&RawElement) -> Option<RawElement>) -> OdfText {
    let mut copied = |run: &OdfRun| OdfRun {
        from: run.from,
        to: run.to,
        style: OdfTextStyle::default(),
        element: run.element.as_deref().filter(|_| run.style.stamp.is_none()).and_then(&mut keep).map(Arc::new),
    };
    let paragraphs = held.paragraphs.iter().map(|paragraph| OdfParagraph {
        characters: paragraph.characters,
        runs: paragraph.runs.iter().map(&mut copied).collect(),
        ..OdfParagraph::default()
    });
    OdfText { paragraphs: paragraphs.collect(), links: held.links.clone(), ..OdfText::default() }
}

/// The attributes `raw` of an element of a text without the names of the element ([`ELEMENT_IDS`]), and without the names of the styles that `holds` does not know.
pub fn without_names(raw: &RawAttrs, holds: impl Fn(&str) -> bool) -> RawAttrs {
    let stays = |name: &str, value: &str| {
        !ELEMENT_IDS.contains(&name) && (!STYLE_NAMES.contains(&local_name(name)) || value.split_ascii_whitespace().all(&holds))
    };
    RawAttrs::from_pairs(raw.iter().filter(|(name, value)| stays(name, value)))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/held/odf/copied_text/tests.rs"]
mod tests;

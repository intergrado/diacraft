//! Pasted Mermaid diagrams: a text that is claimed by its header is read as a file is, into a drawing of its own, and pasted as a copy of that drawing's
//! shapes.
//!
//! A flowchart is claimed by its header alone, a sequence diagram by a header that stands alone and a participant named after it, and a class diagram by a header that stands alone:
//! prose, a Markdown fence and another type of diagram are the text they are, and so is a header with no node, participant or class after it, which can be a word of a sentence. A
//! claimed text that the reader refuses is refused, and the paste ends there.

use diacraft_mermaid::Kind;

use super::{Read, first_page};
use crate::drawiofile::what_changed;
use crate::mermaidfile;

/// The shapes of the diagram `text` is. `None` for a text that is none, or draws nothing, which the caller takes as what it is.
pub(super) fn read(text: &str) -> Result<Option<Read>, String> {
    let what = match diacraft_mermaid::kind_of(text) {
        Some(Kind::Flowchart) => "flowchart",
        Some(Kind::Sequence) => "sequence diagram",
        Some(Kind::Class) => "class diagram",
        None => return Ok(None),
    };
    if let Some(waits) = super::waits_for_rows() {
        return Ok(Some(waits));
    }
    let reservation = crate::memory::reserve_read_brief();
    let (doc, imported) = mermaidfile::read(text.as_bytes(), "", reservation.bytes()).map_err(|refusal| refusal.said_of_a_paste())?;
    if doc.first_foreground_page().is_none_or(|page| page.shapes.is_empty()) {
        return Ok(None);
    }
    first_page::shapes(&doc, what_changed(&imported), what).map(Some)
}

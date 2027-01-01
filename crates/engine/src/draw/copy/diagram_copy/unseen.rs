//! The words of a shape that the page draws none of, so that a saved file shows none of them either, whatever the file does not say about a shape's cells.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, RowKey, TextPart};
use diacraft_render::OwnDrawing;

use super::shape::Node;
use super::text::{Label, number_at};
use crate::draw::read::Reader;
use crate::draw::shown_parts_with;

impl Label {
    /// Writes the label hidden where the layers of the page hide the words (`unseen`) and no other rule has.
    pub(super) fn unseen_by_layers(&mut self, unseen: bool) {
        if unseen && !self.style.iter().any(|(key, _)| *key == "noLabel") {
            self.style.push(("noLabel", "1".to_owned()));
        }
    }
}

/// Whether the page draws none of the words of the shape of `node`, by the renderer's rules: `HideText` of it or of its master, a `DisplayMode` that hides its own drawing, or
/// every character of no size or fully transparent. Layers are the layer table's to say (`layers.rs`).
pub(super) fn words_unseen(reader: &Reader<'_>, node: &Node) -> bool {
    let sheet = node.sheet();
    let n = |addr: &CellAddr| number_at(reader, &sheet, addr);
    if n(&CellAddr::direct("HideText")).is_some_and(|v| v != 0.0) {
        return true;
    }
    if OwnDrawing::of(n(&CellAddr::direct("DisplayMode")).unwrap_or(2.0)) == OwnDrawing::Hidden {
        return true;
    }
    // The `Character` rows that the shown characters use.
    let mut rows = BTreeSet::new();
    let mut row = 0;
    for part in shown_parts_with(reader.worked(), node.at()).iter() {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(chars) if chars.is_empty() => {}
            TextPart::Chars(_) | TextPart::Fld { .. } => {
                rows.insert(row);
            }
            _ => {}
        }
    }
    let cannot_be_seen = |ix: u32| {
        let cell = |name: &str| n(&CellAddr::in_row("Character", None, RowKey::Ix(ix), name));
        cell("Size").is_some_and(|size| size <= 0.0) || cell("ColorTrans").is_some_and(|trans| trans >= 1.0)
    };
    !rows.is_empty() && rows.into_iter().all(cannot_be_seen)
}

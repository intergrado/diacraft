//! Which HTML labels keep their own text beside their shape (M-KEEP): those with markup in them, as far as the limits of M-KEEP let them, counted over the drawing in the order of the
//! cells.

use super::walk;
use crate::error::DrawioError;
use crate::html::{Keep, keep_of};
use crate::limits::{MAX_KEPT_LABEL_BYTES, MAX_KEPT_LABELS_BYTES};
use crate::model::Builder;
use crate::read::cells::{CellId, Graph, Role};
use crate::report::{Reading, Unit, page_case, warn};
use crate::style::keys::parse_flag;

/// The bytes of the labels kept over the drawing, and which labels of the page being built are kept.
#[derive(Default)]
pub(in crate::model) struct KeptLabels {
    bytes: usize,
    /// A label was past the limit of the drawing: none after it is kept.
    full: bool,
    /// Whether the label of each cell of the page is kept, by the cell's index.
    kept: Vec<bool>,
}

impl KeptLabels {
    /// Takes the `len` bytes of a label when the limits of M-KEEP have room for them.
    fn take(&mut self, len: usize) -> bool {
        if len > MAX_KEPT_LABEL_BYTES || self.full {
            return false;
        }
        let Some(sum) = self.bytes.checked_add(len).filter(|sum| *sum <= MAX_KEPT_LABELS_BYTES) else {
            self.full = true;
            return false;
        };
        self.bytes = sum;
        true
    }

    /// Whether the label that the shape of cell `cid` has keeps its text.
    pub(in crate::model) fn keeps(&self, cid: CellId) -> bool {
        self.kept.get(cid.index()).copied().unwrap_or(false)
    }
}

impl Builder {
    /// Looks at the labels of a page in the order of its cells and decides which keep their text.
    ///
    /// # Errors
    /// The work of the labels is past the read's budget, or there is no memory for the page's cells.
    pub(in crate::model) fn plan_kept_labels(&mut self, reading: &mut Reading<'_>, graph: &Graph, walk: &walk::Walk) -> Result<(), DrawioError> {
        self.kept_labels.kept = walk::filled(graph.len(), false)?;
        for &id in &walk.order {
            let Some(cell) = graph.cell(id) else { continue };
            if !matches!(cell.role, Role::Shape | Role::Port | Role::Connector | Role::Label) {
                continue;
            }
            // The words of a group with a front cell are the front's.
            let words = walk.fronts.get(&id.index()).and_then(|front| graph.cell(front.cell)).unwrap_or(cell);
            let Some(raw) = words.label.as_deref().filter(|label| !label.is_empty() && says_html(&words.style)) else { continue };
            reading.charge(Unit::LabelSteps, u64::try_from(raw.len()).unwrap_or(u64::MAX))?;
            if keep_of(raw) != Keep::Markup {
                continue;
            }
            if !self.kept_labels.take(raw.len()) {
                let page = &self.label;
                reading.note_lazy(warn::LABEL_NOT_KEPT, || page_case(page, &words.id));
            } else if let Some(slot) = self.kept_labels.kept.get_mut(id.index()) {
                *slot = true;
            }
        }
        Ok(())
    }
}

/// Whether the style `text` asks for an HTML label: what its last `html=` says (S-R9). No named style sets it.
fn says_html(style: &str) -> bool {
    let last = style.split(';').rev().find_map(|piece| piece.split_once('=').filter(|(key, _)| *key == "html"));
    last.is_some_and(|(_, value)| value != "none" && parse_flag(value))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/passes/kept_labels/tests.rs"]
mod tests;

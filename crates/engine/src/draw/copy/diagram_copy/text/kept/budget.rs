//! What a write may still spend on kept labels (M-KEEP): the bytes it gives back, and the work of reading them to find out, for a label it does not give back too.

use std::cell::{Cell, OnceCell};

use diacraft_doc::Document;
use diacraft_mxfile::limits::MAX_KEPT_LABELS_BYTES;

use super::super::super::data;

/// The work the write may spend reading kept labels, in bytes ([`KeptBudget::reading_cost`]): four times the labels, for the four ways one set of keys is tried (with and without the
/// ground's key, and with `nl2Br=0`). A label that needs another row's keys, or one that was changed, takes a few such sets, and more of the work.
const READ_BYTES: usize = 4 * MAX_KEPT_LABELS_BYTES;

/// The budget of one write, shared by its pages.
pub(in crate::draw::copy::diagram_copy) struct KeptBudget {
    /// The bytes of kept labels the write may still give back.
    kept: Cell<usize>,
    /// The work it may still spend to find out.
    read: Cell<usize>,
    /// The drawing's own data, read once.
    vars: OnceCell<Vars>,
}

/// The drawing's own data, as the reader takes them, and the bytes of their names.
struct Vars {
    pairs: Vec<(String, String)>,
    names: usize,
}

impl KeptBudget {
    pub(in crate::draw::copy::diagram_copy) fn new() -> KeptBudget {
        KeptBudget { kept: Cell::new(MAX_KEPT_LABELS_BYTES), read: Cell::new(READ_BYTES), vars: OnceCell::new() }
    }

    /// Whether a label of `len` bytes may still be given back.
    pub(super) fn fits(&self, len: usize) -> bool {
        len <= self.kept.get()
    }

    /// Takes the bytes of a label that is given back.
    pub(super) fn give(&self, len: usize) {
        self.kept.set(self.kept.get().saturating_sub(len));
    }

    /// Takes the work of one reading of a label; `false` when less is left.
    pub(super) fn read(&self, cost: usize) -> bool {
        let Some(left) = self.read.get().checked_sub(cost) else { return false };
        self.read.set(left);
        true
    }

    /// What one reading of a label of `len` bytes costs: the label, the cell's properties, which each reading copies, and, with placeholders on, the names of the drawing's data, which
    /// each reading looks through.
    pub(super) fn reading_cost(&self, doc: &Document, len: usize, properties: &[(String, String)], placeholders: bool) -> usize {
        let held = properties.iter().map(|(name, value)| name.len().saturating_add(value.len()).saturating_add(1)).fold(len, usize::saturating_add);
        if placeholders { held.saturating_add(self.held(doc).names) } else { held }
    }

    /// The `vars` of `doc`, read for the first label that asks.
    pub(super) fn vars(&self, doc: &Document) -> &[(String, String)] {
        &self.held(doc).pairs
    }

    fn held(&self, doc: &Document) -> &Vars {
        self.vars.get_or_init(|| {
            let pairs = data::vars(doc);
            let names = pairs.iter().map(|(name, _)| name.len().saturating_add(1)).fold(0, usize::saturating_add);
            Vars { pairs, names }
        })
    }
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/text/kept/budget/tests.rs"]
mod tests;

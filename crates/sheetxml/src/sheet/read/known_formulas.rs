//! The formulas a reader has met, **each held once**: a document says few formulas, and says each in many cells.

mod known;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_formula::Formula;

use crate::sheet::price;
use known::Known;

/// Most formulas a reader keeps to share.
const KNOWN_MOST: usize = 4_096;

/// The longest formula, in bytes, that the table takes: one that many cells say is short.
const KNOWN_LONGEST: usize = 256;

/// The formulas that one reader has met, by their text.
///
/// **A formula that names a shape by its number is not kept** (`Sheet.12!Width`): it is of one shape or two, and thousands of those would leave no room for the ones that every shape says. Neither
/// is one that does not parse, which is counted for each cell that says it.
#[derive(Default)]
pub(super) struct KnownFormulas {
    table: HashSet<Known>,
    /// What the formulas of the table were charged, with their entries.
    bytes: u64,
}

impl KnownFormulas {
    /// The formula of the table that says `text`.
    pub(super) fn find(&self, text: &str) -> Option<&Arc<Formula>> {
        if text.len() > KNOWN_LONGEST {
            return None;
        }
        self.table.get(text).map(|known| &known.0)
    }

    pub(super) fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Whether the table takes `formula`, which it does not hold.
    pub(super) fn takes(&self, formula: &Formula) -> bool {
        self.table.len() < KNOWN_MOST
            && formula.source.len() <= KNOWN_LONGEST
            && formula.is_parsed()
            && !diacraft_formula::may_name_a_sheet(&formula.source)
    }

    /// Puts `formula`, a tree of `nodes` nodes, in the table, which takes it ([`KnownFormulas::takes`]).
    pub(super) fn keep(&mut self, formula: &Arc<Formula>, nodes: usize) {
        if self.takes(formula) && self.table.insert(Known(Arc::clone(formula))) {
            self.bytes = self.bytes.saturating_add(charged(formula.source.len(), nodes));
        }
    }
}

/// What a formula of `len` bytes and `nodes` nodes was charged, with its entry in the table.
fn charged(len: usize, nodes: usize) -> u64 {
    let tree = (nodes as u64).saturating_mul(price::FORMULA_NODE_BYTES);
    price::with_margin(price::formula_text_bytes(len).saturating_add(tree).saturating_add(price::FORMULA_ENTRY_BYTES))
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/sheetxml/src/sheet/read/known_formulas/kani_proofs.rs"]
mod kani_proofs;

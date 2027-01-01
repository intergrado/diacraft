//! The formula of a cell: parsed within the budgets of the document, and held once where the reader keeps the formulas that it has met.

use std::sync::Arc;

use diacraft_doc::FormulaSlot;

use super::SheetReader;
use super::known_formulas::KnownFormulas;
use crate::limits::LimitError;
use crate::sheet::diag::Diagnostics;
use crate::sheet::price::{self, FORMULA_NODE_BYTES};

impl SheetReader {
    /// This reader, **holding a formula once that the document says again**: the cells that say it share its text and its tree, and the first of them pays for both. A drawing of five thousand
    /// connectors says the formulas of their ends and of their words five thousand times. Which formulas are kept is [`KnownFormulas`]'s; every other one is the cell's own, and paid for by it.
    #[must_use]
    pub fn with_known_formulas(mut self) -> SheetReader {
        self.known_formulas = Some(KnownFormulas::default());
        self
    }

    /// The bytes that were charged for the formulas that the reader holds, with their entries. They were charged with the sheets that said them first, and outlive a sheet that is let go of.
    #[must_use]
    pub fn known_formula_bytes(&self) -> u64 {
        self.known_formulas.as_ref().map_or(0, KnownFormulas::bytes)
    }

    /// The bytes that were charged for **all that the reader keeps for the sheets to come**: the formulas ([`SheetReader::known_formula_bytes`]), the orders that cells were read in and the short words. The
    /// sheets that said them first paid for them, and they outlive a sheet that is let go of.
    #[must_use]
    pub fn kept_for_later_bytes(&self) -> u64 {
        self.known_formula_bytes().saturating_add(self.orders.bytes()).saturating_add(self.words.bytes())
    }

    /// Whether the reader holds the formula `text`: a cell that says it adds nothing to what the model holds.
    pub(super) fn holds_formula(&self, text: &str) -> bool {
        self.known_formulas.as_ref().is_some_and(|known| known.find(text).is_some())
    }

    /// What the attribute `F` of a cell says. A formula that the reader holds is that one again; any other is parsed, and its nodes are taken from the budgets.
    pub(super) fn read_formula<D: Diagnostics>(&mut self, notes: &mut D, f: &str) -> Result<FormulaSlot, LimitError> {
        if let Some(held) = self.known_formulas.as_ref().and_then(|known| known.find(f)) {
            self.formula_cells += 1;
            return Ok(FormulaSlot::Local(Arc::clone(held)));
        }
        // The nodes of the tree are charged to the byte budget once they are made, so the parser is given no more than the byte budget can pay for: a
        // formula it cannot afford is kept as text, as one past the node budget is.
        let node = price::formula_node_bytes();
        // The nodes are allocated by what the budget can pay. A formula has at most a node for each byte of its text, so the parse is held by neither the budget beside the memory of the work ahead
        // nor the one without it when that has the nodes for the text: otherwise the work ahead is over first, and the parse is held by what the budget has.
        let beside = usize::try_from(self.bytes_left / node).unwrap_or(usize::MAX);
        if self.lookahead > 0 && beside < self.formula_budget.min(f.len().saturating_add(1)) {
            self.settle_lookahead();
        }
        let affordable = usize::try_from(self.bytes_left / node).unwrap_or(usize::MAX);
        let before = self.formula_budget.min(affordable);
        let mut budget = before;
        let slot = FormulaSlot::read(f, &mut budget);
        let used = before.saturating_sub(budget);
        self.formula_budget = self.formula_budget.saturating_sub(used);
        self.formula_nodes_used = self.formula_nodes_used.saturating_add(used);
        self.take_bytes((used as u64).saturating_mul(FORMULA_NODE_BYTES))?;
        if let FormulaSlot::Local(formula) = &slot {
            self.formula_cells += 1;
            if let Err(error) = &formula.ast {
                notes.formula_error(error.kind.name());
            }
            if self.known_formulas.as_ref().is_some_and(|known| known.takes(formula)) {
                self.take_bytes(price::FORMULA_ENTRY_BYTES)?;
                if let Some(known) = &mut self.known_formulas {
                    known.keep(formula, used);
                }
            }
        }
        Ok(slot)
    }
}

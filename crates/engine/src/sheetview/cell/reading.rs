//! What a read of cells shares.

use diacraft_calc::{Budget, EvalCtx, EvalOptions, OperandMode};
use diacraft_doc::{Document, FormulaPages};

/// The most steps a read of cells (a window of up to 2,000 lines, or one cell) works the cells with no saved value out in: a themed call is 25, so the lines of a window
/// are far within it. Past them the cells that are left show as they did before, with the default of their kind.
pub(super) const READ_UNSAVED_STEPS: u64 = 1_000_000;

/// What a read of cells shares, one for as many cells and sheets as the read has: the state the evaluator works in, and the pages by the names formulas give them.
pub(crate) struct Reading<'d> {
    /// The cells a formula reads are worked out as well (a cell it reads may have no saved value either), and the steps are [`READ_UNSAVED_STEPS`].
    pub(super) eval: EvalCtx,
    pub(super) pages: FormulaPages<'d>,
}

impl<'d> Reading<'d> {
    /// For a read of cells of `doc`.
    pub(crate) fn new(doc: &'d Document) -> Reading<'d> {
        let options = EvalOptions { operands: OperandMode::Live, ..EvalOptions::default() };
        Reading { eval: EvalCtx::new(options, Budget::with_steps(READ_UNSAVED_STEPS)), pages: FormulaPages::new(doc) }
    }
}

//! One pass over a page in parts: what it works in, and what it has done so far.

use std::ops::Range;

use diacraft_doc::Document;

use crate::eval::calls::setf::SetfEffect;
use crate::eval::{Budget, EvalCtx, EvalOptions, Evaluator, OperandMode};
use crate::propagate::commit::{CommitReport, Pending, Scope, add_inherited, apply, charge, work_real};
use crate::propagate::commit_memory::CommitMemory;
use crate::recalc::for_each_formula_cell;

/// One pass over a page in parts. Its parts are worked out in one context, so that they share its steps, its random numbers and the `SETF` calls that wait for its end.
pub(super) struct PartPass {
    page: u32,
    ctx: EvalCtx,
    report: CommitReport,
    /// How many of the calls that wait are of cells the sheets hold: they stand before those of the cells the instances inherit, as in a pass over the page.
    held_calls: usize,
}

/// Which cells of a part are worked out.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Cells {
    /// The cells its sheets hold.
    Held,
    /// Those, and then the cells its instances inherit and do not hold.
    All,
    /// The cells its instances inherit, which it put off.
    Inherited,
}

impl PartPass {
    pub(super) fn new(page: u32, options: EvalOptions, budget: &Budget) -> PartPass {
        let options = EvalOptions { operands: OperandMode::Live, ..options };
        PartPass { page, ctx: EvalCtx::new(options, *budget), report: CommitReport::default(), held_calls: 0 }
    }

    /// Whether the steps or the memory ran out: nothing more is worked out.
    pub(super) fn is_over(&self) -> bool {
        self.ctx.stats.budget_exhausted
    }

    /// Ends the pass for want of memory.
    pub(super) fn end_for_memory(&mut self) {
        self.ctx.end_for_memory();
    }

    /// Works out the cells `cells` of the shapes at `places`, writes them and lets go of what they were worked out with. → `false` where [`Cells::All`] put the inherited cells off: one of them would
    /// have been the first of a loop, or drawn a random number, and in a pass over the page every cell the sheets hold comes before it, those of later parts too.
    pub(super) fn work_out(&mut self, doc: &mut Document, memory: &mut CommitMemory, places: &Range<usize>, cells: Cells) -> bool {
        let scope = Scope::Shapes { page: self.page, from: places.start, to: places.end };
        let mut pending: Vec<Pending> = Vec::new();
        let mut is_put_off = false;
        let snapshot: &Document = doc;
        let mut ev = Evaluator::new(snapshot, &mut self.ctx);
        if cells != Cells::Inherited {
            let first = ev.ctx.setf.len();
            let report = &mut self.report;
            scope.walk(snapshot, &mut |sheet, data| {
                for_each_formula_cell(data, |addr, _| {
                    work_real(&mut ev, snapshot, sheet, addr, report, &mut pending, false);
                });
            });
            let asked = ev.ctx.setf.len().saturating_sub(first);
            if let Some(later) = ev.ctx.setf.get_mut(self.held_calls..) {
                later.rotate_right(asked.min(later.len()));
            }
            self.held_calls = self.held_calls.saturating_add(asked);
        }
        let mut kept = ev.ctx.cells_by_turn();
        if cells != Cells::Held {
            let (report, writes, turns) = (self.report, pending.len(), ev.ctx.turns());
            let (calls, dropped) = (ev.ctx.setf.len(), ev.ctx.setf_dropped);
            add_inherited(&mut ev, snapshot, scope, &mut self.report, &mut pending, false, None);
            if cells == Cells::Inherited {
                kept = ev.ctx.cells_by_turn();
            } else if ev.ctx.turns() != turns {
                is_put_off = true;
                self.report = report;
                pending.truncate(writes);
                ev.ctx.setf.truncate(calls);
                ev.ctx.setf_dropped = dropped;
                ev.ctx.rand_state = turns.2;
            }
        }
        drop(ev);
        charge(memory, &pending, !self.ctx.setf.is_empty());
        apply(doc, pending, &mut self.report);
        self.ctx.next_part(kept);
        !is_put_off
    }

    /// What the pass did, and the `SETF` calls it leaves to be made.
    pub(super) fn end(mut self) -> (CommitReport, Vec<SetfEffect>) {
        self.report.stats = self.ctx.stats;
        self.report.budget_exhausted = self.ctx.stats.budget_exhausted;
        self.report.memory_exhausted = self.ctx.stats.memory_exhausted;
        self.report.setf_dropped = self.ctx.setf_dropped;
        crate::work::committed(self.report.stats.steps);
        (self.report, self.ctx.setf)
    }
}

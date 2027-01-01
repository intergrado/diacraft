//! The working out of a page in parts: some of its top-level shapes at a time, so that the evaluator remembers the cells of one part and not those of the page.
//!
//! **The page holds afterwards what one commit of it writes, cell for cell** (`docs/recalculation.md`, "A page in parts"). A part is worked out, written and let go of. A cell that reads
//! a shape of another part works that cell out for itself, as each reader does where nothing is remembered, and comes to what the other part writes. What goes by which cell was asked for
//! first is kept from part to part: the cells of a loop, those past the depth limit, and the random numbers.

mod part_pass;

use std::ops::Range;

use diacraft_doc::Document;

use crate::eval::calls::setf::{self, SetfEffect};
use crate::eval::{Budget, EvalOptions};
use crate::propagate::commit::{CommitReport, Scope, commit_in, commit_scratch_estimate};
use crate::propagate::commit_memory::CommitMemory;
use part_pass::{Cells, PartPass};

/// A part may be estimated at one in this many of the bytes there are for it. The estimate is kept under what the evaluator comes to hold ([`commit_scratch_estimate`]): it is 0.6 to 0.85 of it
/// for a page, and less for a part, which holds the cells it reads of other parts too (a connector reads the two shapes it is glued to).
const SHARE: u64 = 4;

/// A page cut into parts.
struct Cut {
    /// The places of the top-level shapes of each part, in the order of the page.
    parts: Vec<Range<usize>>,
    /// The estimate of the part that holds the most.
    largest: u64,
}

/// What a caller does when a part is written: it is given the document and the places of the shapes of the part. `false` says that there is no memory for more, and ends the commit.
type AfterPart<'a> = dyn FnMut(&mut Document, Range<usize>) -> bool + 'a;

/// [`commit_in`] of the page `page`, worked out in parts of as many top-level shapes as are estimated at `most` bytes together ([`commit_scratch_estimate`]), and of one at the least: a group is
/// never cut. `most` is held to a quarter of the budget's memory. A page of one part is worked out as [`commit_in`] does. The parts share the steps of `budget`, and `after` is called when each is
/// written. The cells hold what one commit of the page writes, whatever the parts are; formulas that read across them cost more steps.
pub fn commit_page_in_parts(
    doc: &mut Document,
    page: u32,
    budget: &Budget,
    options: EvalOptions,
    most: u64,
    after: &mut AfterPart<'_>,
) -> CommitReport {
    let parts = cut_page(doc, page, most.min(budget.bytes / SHARE)).parts;
    if let [whole] = parts.as_slice() {
        let mut report = commit_in(doc, budget, options, Scope::Page(page));
        if !after(doc, whole.clone()) {
            (report.budget_exhausted, report.memory_exhausted) = (true, true);
        }
        return report;
    }
    let mut memory = CommitMemory::new(budget.bytes);
    let (mut report, effects) = pass(doc, PartPass::new(page, options.clone(), budget), parts, Cells::All, &mut memory, after);
    // The `SETF` calls write when every part is worked out, as those of a page do, and the page is worked out again in parts.
    setf::settle(doc, budget, effects, &mut report, &mut memory, &mut |doc, left, memory, _| {
        let parts = cut_page(doc, page, most.min(left.bytes / SHARE)).parts;
        pass(doc, PartPass::new(page, options.clone(), left), parts, Cells::Held, memory, after)
    });
    report
}

/// The estimate ([`commit_scratch_estimate`]) of the largest part that [`commit_page_in_parts`] works out at once, for the same `most`: that of the page where it is no more than `most`, and else that of
/// the part that holds the most, which is one top-level shape where that alone is more.
pub fn largest_part_estimate(doc: &Document, page: u32, most: u64) -> u64 {
    cut_page(doc, page, most).largest
}

/// Works out the cells `cells` of each of `parts`, one after the other. Where a part puts off the cells its instances inherit, so does each part after it, and they come in order after the last part.
fn pass(
    doc: &mut Document,
    mut work: PartPass,
    parts: Vec<Range<usize>>,
    cells: Cells,
    memory: &mut CommitMemory,
    after: &mut AfterPart<'_>,
) -> (CommitReport, Vec<SetfEffect>) {
    let mut put_off: Vec<Range<usize>> = Vec::new();
    for places in parts {
        if work.is_over() {
            break;
        }
        let now = if put_off.is_empty() { cells } else { Cells::Held };
        if !work.work_out(doc, memory, &places, now) || !put_off.is_empty() {
            put_off.push(places.clone());
        }
        if !after(doc, places) {
            work.end_for_memory();
        }
    }
    for places in put_off {
        if work.is_over() {
            break;
        }
        work.work_out(doc, memory, &places, Cells::Inherited);
        if !after(doc, places) {
            work.end_for_memory();
        }
    }
    work.end()
}

/// The parts of `page` of `doc` that are estimated at `most` bytes each. A page that is not there is one part with nothing in it.
fn cut_page(doc: &Document, page: u32, most: u64) -> Cut {
    let count = doc.page(page).map_or(0, |found| found.shapes.len());
    let whole = commit_scratch_estimate(doc, Scope::Page(page));
    if whole <= most {
        let places = 0..count;
        return Cut { parts: vec![places], largest: whole };
    }
    let estimates: Vec<u64> = (0..count).map(|at| commit_scratch_estimate(doc, Scope::Shapes { page, from: at, to: at.saturating_add(1) })).collect();
    cut(&estimates, most)
}

/// Cuts shapes estimated at `estimates` into parts of `most` together: each shape is in one part, the parts are in order, and each but the last ends before the shape that would take it past `most`,
/// or holds the one shape that is more by itself.
fn cut(estimates: &[u64], most: u64) -> Cut {
    let mut parts: Vec<Range<usize>> = Vec::new();
    let (mut from, mut held, mut largest) = (0_usize, 0_u64, 0_u64);
    for (at, estimate) in estimates.iter().enumerate() {
        let with_it = held.saturating_add(*estimate);
        if at > from && with_it > most {
            parts.push(from..at);
            (from, held) = (at, *estimate);
        } else {
            held = with_it;
        }
        largest = largest.max(held);
    }
    parts.push(from..estimates.len());
    Cut { parts, largest }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/propagate/commit/parts/tests.rs"]
mod tests;

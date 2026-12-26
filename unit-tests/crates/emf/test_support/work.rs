//! Counts of the work the writer does on hostile input, for the tests that hold a cost to a count: a count does not move with the load on the
//! machine, as a time does.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that
//! bump one compile to nothing. The counts are of the calling thread, and the writer works on the thread that calls it.

use std::cell::Cell;

thread_local! {
    static DASH_STEPS: Cell<u64> = const { Cell::new(0) };
}

/// Starts every count over.
pub fn reset() {
    DASH_STEPS.with(|c| c.set(0));
}

/// The elements of dashes the writer has laid out, every pass over a line counted: the cost of a dashed line.
#[must_use]
pub fn dash_steps() -> u64 {
    DASH_STEPS.with(Cell::get)
}

pub(crate) fn dash_step() {
    DASH_STEPS.with(|c| c.set(c.get().saturating_add(1)));
}

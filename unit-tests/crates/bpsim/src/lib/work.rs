//! The tests' count of the steps that a look-up takes.

use std::cell::Cell;

thread_local! {
    static STEPS: Cell<u64> = const { Cell::new(0) };
}

/// Counts one step.
pub(crate) fn step() {
    STEPS.with(|steps| steps.set(steps.get() + 1));
}

/// How many steps `work` takes, and what it gives.
pub(crate) fn counted<T>(work: impl FnOnce() -> T) -> (u64, T) {
    let before = STEPS.with(Cell::get);
    let given = work();
    (STEPS.with(Cell::get) - before, given)
}

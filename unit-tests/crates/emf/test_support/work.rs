//! Counts of the work the writer does on hostile input, for the tests that hold a cost to a count: a count does not move with the load on the
//! machine, as a time does.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that
//! bump one compile to nothing. The counts are of the calling thread, and the writer works on the thread that calls it.

use std::cell::Cell;

thread_local! {
    static DASH_STEPS: Cell<u64> = const { Cell::new(0) };
    static GROUND_RENDERS: Cell<u64> = const { Cell::new(0) };
    static LOOK_ASKS: Cell<u64> = const { Cell::new(0) };
    static CUTS: Cell<u64> = const { Cell::new(0) };
    static CUT_ELEMENTS: Cell<u64> = const { Cell::new(0) };
    static CUT_CAP: Cell<u32> = const { Cell::new(u32::MAX) };
}

/// Starts every count over.
pub fn reset() {
    DASH_STEPS.with(|c| c.set(0));
    GROUND_RENDERS.with(|c| c.set(0));
    LOOK_ASKS.with(|c| c.set(0));
    CUTS.with(|c| c.set(0));
    CUT_ELEMENTS.with(|c| c.set(0));
}

/// The elements of dashes the writer has laid out, every pass over a line counted: the cost of a dashed line.
#[must_use]
pub fn dash_steps() -> u64 {
    DASH_STEPS.with(Cell::get)
}

/// The canvases the WMF writer has rendered for the ground under a picture, each render of the waiting paths counted.
#[must_use]
pub fn ground_renders() -> u64 {
    GROUND_RENDERS.with(Cell::get)
}

/// The boxes of later looking pictures the writer has asked whether a path meets, one for each asked.
#[must_use]
pub fn look_asks() -> u64 {
    LOOK_ASKS.with(Cell::get)
}

/// The booleans the see-through fills have asked of the path library, one for each asked.
#[must_use]
pub fn cuts() -> u64 {
    CUTS.with(Cell::get)
}

/// The path elements all those booleans have read, both paths of each together.
#[must_use]
pub fn cut_elements() -> u64 {
    CUT_ELEMENTS.with(Cell::get)
}

/// Lets a picture made on this thread spend at most `cuts` booleans, below the format's own cap, so that a fuzz target can bound the time of one input.
/// Past it a see-through fill is its stopgap, as past the format's cap. [`reset`] does not change it.
pub fn cap_cuts(cuts: u32) {
    CUT_CAP.with(|c| c.set(cuts));
}

pub(crate) fn cut_cap() -> u32 {
    CUT_CAP.with(Cell::get)
}

pub(crate) fn cut(elements: u64) {
    CUTS.with(|c| c.set(c.get().saturating_add(1)));
    CUT_ELEMENTS.with(|c| c.set(c.get().saturating_add(elements)));
}

pub(crate) fn dash_step() {
    DASH_STEPS.with(|c| c.set(c.get().saturating_add(1)));
}

pub(crate) fn ground_render() {
    GROUND_RENDERS.with(|c| c.set(c.get().saturating_add(1)));
}

pub(crate) fn look_asked() {
    LOOK_ASKS.with(|c| c.set(c.get().saturating_add(1)));
}

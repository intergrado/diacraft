//! Counts of the work the writer does on hostile input, for the tests that hold a cost to a count: a count does not move with the load on the
//! machine, as a time does.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that
//! bump one compile to nothing. The counts are of the calling thread, and the writer works on the thread that calls it.

pub(crate) fn dash_step() {}

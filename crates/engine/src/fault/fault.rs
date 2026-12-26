//! Faults a test asks for, as shipped: none.

/// Whether the next refit of a group fails, as a test asked: never in the program.
pub(crate) fn refit_fails() -> bool {
    false
}

/// An employee import has placed a position, which a test may act on: nothing in the program.
pub(crate) fn position_placed() {}

/// An employee import is about to lay a page out, which a test may act on: nothing in the program.
pub(crate) fn page_laying_out() {}

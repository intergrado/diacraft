//! What the saves of `.odg` files take, as shipped: nothing is kept.

/// An `.odg` was written, after a copy that took `steps`: nothing in the program.
pub(crate) fn written(_steps: u64, _written: &diacraft_odg::Written) {}

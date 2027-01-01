//! Which built-in stencils a new session has open.

use super::{catalogue, default_open_among};

/// The ids of the stencils a new session has open, in catalogue order: the shipped ones that are open by default, from the list `build.rs` writes. A test's synthetic
/// catalogue takes the place of the shipped one and opens the stencils it says are open by default.
pub(crate) fn default_open_ids() -> Vec<&'static str> {
    if let Some(installed) = crate::test_support::synthetic::installed() {
        return default_open_among(installed.stencils());
    }
    catalogue::index::OPEN_BY_DEFAULT.to_vec()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/open_by_default/tests.rs"]
mod tests;

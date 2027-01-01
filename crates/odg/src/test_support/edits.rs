//! The edits that the comparison of a save finds, as shipped: nothing keeps them.

use std::fmt::Debug;

/// Tells the tests the edits that one writing of a save found: nothing, in a build that ships.
pub(crate) fn note(_found: &impl Debug) {}

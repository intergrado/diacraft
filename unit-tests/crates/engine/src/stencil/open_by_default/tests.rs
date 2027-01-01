use super::*;
use crate::stencil::stencils;

/// The build's list of stencils open by default is what the whole catalogue says: guarded when a stencil is added that is open by default.
#[test]
fn the_default_open_ids_are_the_shipped_default_open_stencils_of_the_catalogue() {
    assert_eq!(default_open_ids(), default_open_among(stencils()));
}

//! How the figure of a dragged master is turned with its ghost (`turned_about`).
use super::*;

/// `turned_about` with no turn: **every** point stays where it is, to the last bit, about any centre, also one that is no number.
#[kani::proof]
fn a_ghost_that_is_not_turned_has_its_figure_as_it_is() {
    let (centre, at) = (pos2(kani::any(), kani::any()), pos2(kani::any(), kani::any()));
    let angle = if kani::any() { 0.0 } else { -0.0 };
    let found = turned_about(centre, angle)(at);
    assert!((found.x.to_bits() == at.x.to_bits()) & (found.y.to_bits() == at.y.to_bits()));
}

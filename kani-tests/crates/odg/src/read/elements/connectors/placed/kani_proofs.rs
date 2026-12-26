//! Kani proof of the ids of a shape's standard glue points ([`Placed::id`] and [`Placed::row`]), for **every** row, id, set of flips and quarter turns: each undoes
//! the other, so a connector's end comes back on the row it was glued to.

use super::super::*;

/// [`Placed::id`] and [`Placed::row`], for **every** row, every id, each of the eight flag sets and every number of quarter turns: each undoes the other, so an end comes back on the row it was
/// glued to; a standard row has a standard id, any other row is its own id, and four quarter turns are none.
#[kani::proof]
fn a_row_named_by_its_place_is_read_back_as_the_same_row() {
    let placed = Placed { beside: kani::any(), across: (kani::any(), kani::any()), quarters: kani::any() };
    let (row, id): (u32, u32) = (kani::any(), kani::any());
    let named = placed.id(row);
    assert!(placed.row(named) == row);
    assert!(placed.id(placed.row(id)) == id);
    assert!((named < 4) == (row < 4));
    if row >= 4 {
        assert!(named == row);
    }
    if placed.quarters.is_multiple_of(4) {
        assert!(named == Placed { quarters: 0, ..placed }.id(row));
    }
    kani::cover!(
        !placed.beside & placed.across.0 & (placed.quarters == 0) & (row == 1) & (named == 1),
        "the left side mirrored across is the right side's point"
    );
    kani::cover!(placed.beside & placed.across.1 & (placed.quarters == 0) & (row == 0) & (named == 2), "the top mirrored down is the bottom's point");
    kani::cover!(
        !placed.beside & (placed.across == (false, false)) & (placed.quarters == 1) & (row == 3) & (named == 0),
        "the right side turned a quarter counterclockwise is the top's point"
    );
    kani::cover!(
        !placed.beside & placed.across.0 & (placed.quarters == 3) & (row == 1) & (named == 2),
        "the left side mirrored across and turned clockwise faces down"
    );
    kani::cover!((row == u32::MAX) & (placed.quarters == u32::MAX), "the last row, and the most quarter turns");
}

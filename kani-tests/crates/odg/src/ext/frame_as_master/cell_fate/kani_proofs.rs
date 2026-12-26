//! A Kani proof of what a cell of a shape's frame is judged as ([`CellFate::of`]), for all that the data and the markup say of it.

use super::*;

/// [`CellFate::of`] for **every** state of a cell: what the data carries wins over all else, a cell that the item does not name is the markup's, and one that it names has the master's formula just where the item was written for
/// that master. Of an item for another master only a value that says more than the markup is left, as a number.
#[kani::proof]
fn a_cell_of_a_frame_has_the_masters_formula_just_where_a_good_item_names_it() {
    let (carried, named, good, placed): (bool, bool, bool, bool) = kani::any();
    let fate = CellFate::of(carried, named, good, placed);
    let is = |other: CellFate| fate == other;
    assert!(is(CellFate::Carried) == carried);
    assert!(!is(CellFate::Masters) | (named & good));
    assert!(!is(CellFate::Number) | (named & !good & placed));
    if !carried {
        assert!(named | is(CellFate::Markups));
        assert!(is(CellFate::Masters) == (named & good));
        assert!(is(CellFate::Number) == (named & !good & placed));
    }
    kani::cover!(is(CellFate::Carried) & named & good, "a cell that the data carries and the item names");
    kani::cover!(is(CellFate::Markups) & !named, "a cell that the item does not name");
    kani::cover!(is(CellFate::Markups) & named, "one that the item says no better than the markup");
    kani::cover!(is(CellFate::Masters) & !placed, "the master's formula beside no value");
    kani::cover!(is(CellFate::Number), "a value of an item for another master");
}

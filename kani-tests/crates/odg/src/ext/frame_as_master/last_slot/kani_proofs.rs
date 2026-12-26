//! A Kani proof of what stands in the place of a formula of the master once every shape of the instance is judged ([`LastSlot::of`]).

use super::*;

/// [`LastSlot::of`] for **every** state of the link, the names and the copy: a cell inherits just where its shape still stands for the master's and the formula names no shape that lost its link. It has the formula itself only where the
/// page may hold it, and else its value alone.
#[kani::proof]
fn a_cell_inherits_just_where_its_link_stands_and_its_formula_names_no_lost_shape() {
    let (linked, names_lost, copied): (bool, bool, bool) = kani::any();
    let slot = LastSlot::of(linked, names_lost, copied);
    let is = |other: LastSlot| slot == other;
    assert!(is(LastSlot::Inherited) == (linked & !names_lost));
    assert!(!is(LastSlot::Own) | copied);
    assert!(!is(LastSlot::Number) | !copied);
    // Whether the page may hold the formula is asked only of a cell that does not inherit, so the first answer stands.
    assert!(is(LastSlot::Inherited) == (LastSlot::of(linked, names_lost, !copied) == LastSlot::Inherited));
    kani::cover!(is(LastSlot::Inherited) & copied, "a cell that inherits though it could have a copy");
    kani::cover!(is(LastSlot::Own) & linked, "a formula that names a lost shape");
    kani::cover!(is(LastSlot::Own) & !linked, "a shape that lost its link");
    kani::cover!(is(LastSlot::Number), "a formula that the page may not hold");
}

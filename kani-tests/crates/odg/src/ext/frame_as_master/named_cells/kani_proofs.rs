//! Kani proofs of the set of the cells of a frame that an item names ([`NamedCells`]), for each of its 512 sets.

use super::*;

/// Any set: each has the cells whose places in [`FrameCell::ALL`] are the bits of a number below 512. All of them are made by [`NamedCells::then`], cell after cell.
fn any_set() -> NamedCells {
    let bits: u16 = kani::any();
    // The nine cells have the nine lowest bits.
    kani::assume(bits < 512);
    NamedCells(bits)
}

/// The place of any cell in [`FrameCell::ALL`].
fn any_place() -> usize {
    let place: usize = kani::any();
    // A frame has nine cells.
    kani::assume(place < FrameCell::ALL.len());
    place
}

/// [`NamedCells::then`] for **every** set and cell: it takes the cell just where that comes after all the cells of the set, and the new set holds the cells of the old one and this cell. So an item names each cell once at
/// the most, in one order, and no more cells than a frame has.
#[kani::proof]
#[kani::unwind(10)] // A frame has nine cells.
fn a_set_takes_a_cell_just_where_it_comes_after_all_that_it_holds() {
    let (named, place) = (any_set(), any_place());
    let mut comes_after = true;
    for (at, held) in FrameCell::ALL.into_iter().enumerate() {
        comes_after &= !named.holds(held) | (at < place);
    }
    let taken = named.then(FrameCell::ALL[place]);
    assert!(taken.is_some() == comes_after);
    if let Some(taken) = taken {
        // Any one cell stands for all nine.
        let at = any_place();
        assert!(taken.holds(FrameCell::ALL[at]) == (named.holds(FrameCell::ALL[at]) | (at == place)));
        assert!(taken.0 < 512);
        assert!(taken.then(FrameCell::ALL[place]).is_none());
        kani::cover!((named.0 == 255) & (place == 8), "the ninth cell of a frame");
        kani::cover!((named.0 == 0) & (place == 8), "the last cell alone");
    }
    kani::cover!(taken.is_none() & named.holds(FrameCell::ALL[place]), "a cell a second time");
    kani::cover!(taken.is_none() & !named.holds(FrameCell::ALL[place]), "a cell out of its order");
}

/// [`NamedCells::is_within`] for **every** two sets: true just where the other set holds each cell of this one.
#[kani::proof]
#[kani::unwind(10)] // A frame has nine cells.
fn a_set_is_within_another_just_where_that_holds_each_of_its_cells() {
    let (inner, outer) = (any_set(), any_set());
    let mut holds_each = true;
    for cell in FrameCell::ALL {
        holds_each &= !inner.holds(cell) | outer.holds(cell);
    }
    assert!(inner.is_within(outer) == holds_each);
    assert!(NamedCells::default().is_within(outer));
    kani::cover!(holds_each & (inner != outer) & (inner.0 != 0), "a set within a larger one");
    kani::cover!(!holds_each & outer.is_within(inner), "a set around the other");
}

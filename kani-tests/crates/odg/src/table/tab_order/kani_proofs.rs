//! Kani proofs of the way of Tab through the cells of a table ([`next`] and [`previous`]).

use super::*;

/// For **every** count of cells and every number: Tab goes one cell on and ends after the last, Shift+Tab goes one back and ends before the first, and each takes the other back. So a walk from the first cell passes each cell once.
#[kani::proof]
fn tab_goes_one_cell_on_and_ends_and_shift_tab_takes_it_back() {
    let (cells, at): (usize, usize) = (kani::any(), kani::any());
    let (on, back) = (next(cells, at), previous(cells, at));
    let is_a_cell = at < cells;
    assert!(on.is_some() == (is_a_cell && at != cells - 1));
    assert!(back.is_some() == (is_a_cell & (at != 0)));
    if let Some(on) = on {
        assert!((on > at) & (on - at == 1) & (on < cells));
        assert!(previous(cells, on) == Some(at));
    }
    if let Some(back) = back {
        assert!((back < at) & (at - back == 1));
        assert!(next(cells, back) == Some(at));
    }
    kani::cover!(on.is_some() & back.is_some(), "a cell between two");
    kani::cover!(on.is_none() & back.is_some(), "the last cell");
    kani::cover!(on.is_none() & back.is_none() & (cells == 1) & (at == 0), "the one cell");
    kani::cover!(!is_a_cell & (cells == 0), "no cell");
}

//! Where a dragged tab lands: in the row, and where it was when it is let go on its own place.

use super::drop_place;

/// The tabs of a harness: a dragged one with two neighbours on one side.
const TABS: usize = 4;

/// Four tabs with any middles, also some that are no number, and any pointer: the place is one of the row's, for the tab that is dragged is not counted. A number that no tab has counts them all,
/// which is the end of the row.
#[kani::proof]
#[kani::unwind(6)]
fn a_dropped_tab_lands_in_the_row() {
    let middles: [f32; TABS] = kani::any();
    let (dragged, pointer): (usize, f32) = (kani::any(), kani::any());
    let place = drop_place(&middles, dragged, pointer);
    assert!(place < TABS || (place == TABS && dragged >= TABS));
    kani::cover!((dragged < TABS) & (place == TABS - 1), "the last place");
    kani::cover!((dragged < TABS) & (place == 0), "the first place");
    kani::cover!(pointer.is_nan(), "a pointer that is no number");
    kani::cover!(dragged == usize::MAX, "a tab that is not there");
}

/// Four tabs that stand from the left to the right: a tab let go anywhere between the middles of its neighbours keeps its place, and one let go past the middle of the next one does not.
#[kani::proof]
#[kani::unwind(6)]
fn a_tab_dropped_on_its_own_place_does_not_move() {
    let middles: [f32; TABS] = kani::any();
    let (dragged, pointer): (usize, f32) = (kani::any(), kani::any());
    // The order of a row, which also leaves out what is no number.
    kani::assume(middles[0] < middles[1] && middles[1] < middles[2] && middles[2] < middles[3]);
    kani::assume(dragged < TABS && !pointer.is_nan()); // One of the tabs, and a pointer that is somewhere.
    let is_past_the_one_before = dragged == 0 || pointer > middles[dragged - 1];
    let is_before_the_next = dragged == TABS - 1 || pointer <= middles[dragged + 1];
    let place = drop_place(&middles, dragged, pointer);
    assert!((place == dragged) == (is_past_the_one_before && is_before_the_next));
    kani::cover!((place == dragged) & (dragged == 0), "the first tab stays");
    kani::cover!((place == dragged) & (dragged == TABS - 1), "the last tab stays");
    kani::cover!(place > dragged, "to the right");
    kani::cover!(place < dragged, "to the left");
}

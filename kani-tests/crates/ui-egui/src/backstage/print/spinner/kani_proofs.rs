//! The range of pages after a press of a button of one of the two spinners (`spin`).
use super::*;

/// `spin` for **any** range, one that runs backwards or past the last page included, and **any** number of pages, 0 included: no panic, and after the press the range runs from page 1 or
/// later to the last page or earlier, never backwards.
#[kani::proof]
fn a_press_leaves_a_range_of_pages_that_runs_forwards() {
    let (from, to, count): (u32, u32, u32) = (kani::any(), kani::any(), kani::any());
    let which = if kani::any() { Spinner::From } else { Spinner::To };
    let after = spin((from, to), count, which, kani::any());
    assert!((1 <= after.0) & (after.0 <= after.1) & (after.1 <= count.max(1)));
    kani::cover!((from > to) & (count > 3), "a range that ran backwards");
    kani::cover!((count == u32::MAX) & (after.1 == u32::MAX), "the most pages there are");
    kani::cover!(count == 0, "no page");
}

/// `spin` from a range that is right: the number turned goes one page the way the button says, but at an end, and takes the other with it only where the two would pass.
#[kani::proof]
fn a_press_moves_one_number_by_a_page_and_takes_the_other_along() {
    let (from, to, count): (u32, u32, u32) = (kani::any(), kani::any(), kani::any());
    kani::assume((1 <= from) & (from <= to) & (to <= count));
    let (which, up) = (if kani::any() { Spinner::From } else { Spinner::To }, kani::any::<bool>());
    let after = spin((from, to), count, which, up);
    let (turned, other, now, other_now) = if which == Spinner::From { (from, to, after.0, after.1) } else { (to, from, after.1, after.0) };
    let end = if up { count } else { 1 };
    assert!(if turned == end { now == turned } else { now.abs_diff(turned) == 1 });
    assert!((now == turned) | ((now > turned) == up));
    assert!((other_now == other) | (other_now == now));
    let passes = if which == Spinner::From { now > other } else { now < other };
    assert!((other_now != other) == passes);
    kani::cover!(passes & up, "Pages takes to along");
    kani::cover!(passes & !up, "to takes Pages along");
    kani::cover!((turned == end) & up, "the last page");
}

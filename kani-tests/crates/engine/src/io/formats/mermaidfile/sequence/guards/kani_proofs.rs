//! Kani harness of the place of a guard beside a lifeline, on a grid of quarters of an inch. A unit test goes over three lifelines.

use super::*;

fn any_quarters() -> f64 {
    f64::from(kani::any::<u8>() & 31) * 0.25
}

/// [`beside_lifeline`] of any guard and any two lifelines from left to right that do not overlap: a guard that is moved goes to the right, [`GUARD_ROOM`] from the lifeline it was too near to, and
/// neither lifeline is nearer than that to it; one that is not moved has no width, is clear of both, or does not fit.
#[kani::proof]
#[kani::unwind(4)]
fn a_guard_that_is_moved_is_clear_of_both_lifelines() {
    let columns = [(any_quarters(), any_quarters()), (any_quarters(), any_quarters())];
    kani::assume(columns[0].0 <= columns[0].1 && columns[0].1 < columns[1].0 && columns[1].0 <= columns[1].1);
    let (place, width) = (any_quarters(), any_quarters());
    let clear_at =
        |at: f64| columns.iter().all(|span| span.1 <= at - GUARD_ROOM + 2.0 * TOLERANCE || span.0 >= at + width + GUARD_ROOM - 2.0 * TOLERANCE);
    let got = beside_lifeline(place, width, &columns);
    if let Some(at) = got {
        assert!(width > 0.0 && clear_at(at) && !clear_at(place));
        assert!(at > place);
    }
    kani::cover!(got.is_some_and(|at| at > columns[1].1), "a guard moved past the second lifeline");
    kani::cover!(got.is_none() & (width > 0.0) & !clear_at(place), "a guard that does not fit and stays");
}

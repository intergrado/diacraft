//! One axis of the scrolling of a view (`Axis`).
//!
//! **Whose numbers these are.** `scroll_axis` hands over the part of the page that the drawing area shows, whose middle the view holds within 100,000 inches at 1 % and more, and the page,
//! whose sides are under 100,000 inches, or the box of a group. `Axis::of` takes any numbers for them, and the rest is proved for every axis it gives with its ends within a hundred times
//! that (`any_axis`). Past the largest numbers there are, its travel is no number that counts: such an axis comes only from a group whose members are 1E308 inches apart, and nothing panics
//! there.
//!
//! **What is not proved here:** the sum of a place and a step has no answer in 300 seconds, not even in whole eighths of an inch, nor has the sum that `Axis::start_at` makes at the end of
//! the track. That the view lies in the range after each, and at its end for a thumb at the end, is held by `a_view_stays_in_its_range_wherever_it_is_sent` of the unit tests.
use super::*;

/// Farther than any end of an axis lies, in inches.
const FARTHEST: f64 = 1.0e7;

/// Any axis that `Axis::of` gives (`an_axis_holds_the_view_for_any_numbers`) with its ends within [`FARTHEST`].
fn any_axis() -> Axis {
    let axis = Axis { view_start: kani::any(), view_length: kani::any(), low: kani::any(), high: kani::any() };
    kani::assume((-FARTHEST <= axis.low) & (axis.low <= axis.view_start) & (axis.view_start <= axis.high) & (axis.high <= FARTHEST));
    kani::assume((axis.view_length > 0.0) & (axis.view_length <= 2.0 * FARTHEST));
    kani::assume(axis.view_start + axis.view_length <= axis.high);
    axis
}

/// `Axis::of` for **any** five numbers, NaN and both infinities included: a range of finite numbers that begins at the view or before it and ends at the view's end or past it, with a view of some
/// length in it.
#[kani::proof]
#[kani::unwind(6)]
fn an_axis_holds_the_view_for_any_numbers() {
    let (start, length): (f64, f64) = (kani::any(), kani::any());
    let axis = Axis::of((start, length), (kani::any(), kani::any()), kani::any());
    assert!(axis.low.is_finite() & axis.high.is_finite() & (axis.low < axis.high));
    assert!(axis.view_start.is_finite() & axis.view_length.is_finite() & (axis.view_length > 0.0));
    assert!((axis.low <= axis.view_start) & (axis.view_start + axis.view_length <= axis.high));
    kani::cover!(start.is_nan(), "a view that is nowhere");
    kani::cover!((axis.low < axis.view_start) & (axis.view_start == start) & (axis.view_length == length), "a view in its range");
    kani::cover!((axis.low == start) & (start < -1.0), "a view that lies farther than the page");
}

/// `Axis::step` down or to the right for **any** move, NaN and the infinity included: a finite step that way, as long as asked or as long as what is left of the range, whichever is shorter.
/// A move of nothing, by no number or without end moves nothing.
#[kani::proof]
fn a_step_on_goes_as_far_as_asked_or_to_the_end_of_the_range() {
    let (axis, by) = (any_axis(), kani::any::<f64>());
    kani::assume(!(by < 0.0));
    let (step, left) = (axis.step(by), (axis.high - axis.view_start - axis.view_length).max(0.0));
    if by.is_finite() {
        assert!((0.0 <= step) & (step <= by) & (step <= left) & ((step == by) | (step == left)));
    } else {
        assert!(step == 0.0);
    }
    kani::cover!(by.is_nan(), "a move by no number");
    kani::cover!((step > 0.0) & (step < by), "a move that is cut");
    kani::cover!((step > 0.0) & (step == by), "a move that is not");
}

/// `Axis::step` up or to the left for **any** move, the infinity included: the same the other way.
#[kani::proof]
fn a_step_back_goes_as_far_as_asked_or_to_the_start_of_the_range() {
    let (axis, by) = (any_axis(), kani::any::<f64>());
    kani::assume(by < 0.0);
    let (step, left) = (axis.step(by), (axis.low - axis.view_start).min(0.0));
    if by.is_finite() {
        assert!((by <= step) & (step <= 0.0) & (left <= step) & ((step == by) | (step == left)));
    } else {
        assert!(step == 0.0);
    }
    kani::cover!((step < 0.0) & (step > by), "a move that is cut");
    kani::cover!((step < 0.0) & (step == by), "a move that is not");
}

/// `Axis::fraction`: from 0 to 1 for every axis, so that the thumb lies on its track and a screen reader is told 0 to 100.
#[kani::proof]
fn a_view_is_somewhere_from_the_start_of_its_travel_to_the_end() {
    let axis = any_axis();
    let found = axis.fraction();
    assert!((0.0 <= found) & (found <= 1.0));
    assert!((axis.view_start > axis.low) | (found == 0.0));
    kani::cover!(found == 1.0, "a view at the end");
    kani::cover!((0.0 < found) & (found < 1.0), "a view between");
}

/// `Axis::start_at` for a share of the travel that is no finite number, NaN or either infinity: the view goes to the start of the range.
#[kani::proof]
fn a_thumb_let_go_at_no_number_leaves_the_view_at_the_start() {
    let (axis, share) = (any_axis(), kani::any::<f64>());
    kani::assume(!share.is_finite());
    assert!(axis.start_at(share) == axis.low);
    kani::cover!(share.is_nan() & (axis.travel() > 0.0), "no number, and a view that can go somewhere");
}

/// `Axis::start_at` for a thumb let go a quarter of its travel before its track: the view goes to the start of the range.
#[kani::proof]
fn a_thumb_let_go_before_its_track_leaves_the_view_at_the_start() {
    let axis = any_axis();
    assert!(axis.start_at(-0.25) == axis.low);
    kani::cover!(axis.travel() > 0.0, "a view that can go somewhere");
}

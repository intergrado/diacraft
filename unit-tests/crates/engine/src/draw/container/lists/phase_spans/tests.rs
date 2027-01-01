//! The arithmetic of the phases along the lanes, on lanes from 1 to 10 whose titles end at 1.5, with lines at 4 and 7.

use super::*;

const LANES: (f64, f64) = (1.5, 10.0);
const LEAST: f64 = 0.4;

fn spans(edges: &[(f64, f64)]) -> Vec<Span> {
    edges.iter().map(|(near, far)| Span { near: *near, far: *far }).collect()
}

fn three() -> Vec<Span> {
    spans(&[(1.5, 4.0), (4.0, 7.0), (7.0, 10.0)])
}

/// The three phases with the phase `n` given the span from `near` to `far`.
fn given(n: usize, near: f64, far: f64) -> Vec<Span> {
    let mut old = three();
    old[n] = Span { near, far };
    old
}

#[track_caller]
fn assert_placed(placed: &Placed, edges: &[(f64, f64)], shifts: &[f64]) {
    let close = |a: f64, b: f64| (a - b).abs() < 1.0e-12;
    assert_eq!((placed.spans.len(), placed.shifts.len()), (edges.len(), shifts.len()), "{placed:?}");
    assert!(placed.spans.iter().zip(edges).all(|(span, (near, far))| close(span.near, *near) && close(span.far, *far)), "{placed:?}, not {edges:?}");
    assert!(placed.shifts.iter().zip(shifts).all(|(a, b)| close(*a, *b)), "{placed:?}, not moved by {shifts:?}");
    assert_eq!(placed.end.to_bits(), placed.spans.last().map_or(placed.end, |last| last.far).to_bits(), "the lanes end with the last phase");
}

#[test]
fn every_line_stays_and_the_last_phase_ends_with_the_lanes() {
    assert_placed(&place(&three(), LANES, Change::Keep, LEAST), &[(1.5, 4.0), (4.0, 7.0), (7.0, 10.0)], &[0.0; 3]);
    assert_placed(&place(&three(), (1.5, 13.0), Change::Keep, LEAST), &[(1.5, 4.0), (4.0, 7.0), (7.0, 13.0)], &[0.0; 3]);
    assert_placed(&place(&three(), (2.0, 10.0), Change::Keep, LEAST), &[(2.0, 4.0), (4.0, 7.0), (7.0, 10.0)], &[0.0; 3]);
}

#[test]
fn a_gap_goes_to_the_phase_after_it_and_one_at_the_end_to_the_phase_before_it() {
    assert_placed(&place(&spans(&[(4.0, 7.0), (7.0, 10.0)]), LANES, Change::Keep, LEAST), &[(1.5, 7.0), (7.0, 10.0)], &[0.0; 2]);
    assert_placed(&place(&spans(&[(1.5, 4.0), (7.0, 10.0)]), LANES, Change::Keep, LEAST), &[(1.5, 4.0), (4.0, 10.0)], &[0.0; 2]);
    assert_placed(&place(&spans(&[(1.5, 4.0), (4.0, 7.0)]), LANES, Change::Keep, LEAST), &[(1.5, 4.0), (4.0, 10.0)], &[0.0; 2]);
    assert_placed(&place(&spans(&[(7.0, 10.0)]), LANES, Change::Keep, LEAST), &[(1.5, 10.0)], &[0.0]);
}

#[test]
fn lanes_too_short_for_their_last_phase_get_as_long_as_it_needs() {
    assert_placed(&place(&three(), (1.5, 7.1), Change::Keep, LEAST), &[(1.5, 4.0), (4.0, 7.0), (7.0, 7.4)], &[0.0; 3]);
    assert_placed(&place(&three(), (1.5, 5.0), Change::Keep, LEAST), &[(1.5, 4.0), (4.0, 7.0), (7.0, 7.4)], &[0.0; 3]);
}

#[test]
fn a_far_edge_moved_takes_all_behind_it_along_with_their_widths() {
    let sized = |old: Vec<Span>, n| place(&old, LANES, Change::Sized(n), LEAST);
    assert_placed(&sized(given(0, 1.5, 5.0), 0), &[(1.5, 5.0), (5.0, 8.0), (8.0, 11.0)], &[0.0, 1.0, 1.0]);
    assert_placed(&sized(given(0, 1.5, 3.0), 0), &[(1.5, 3.0), (3.0, 6.0), (6.0, 9.0)], &[0.0, -1.0, -1.0]);
    assert_placed(&sized(given(1, 4.0, 6.0), 1), &[(1.5, 4.0), (4.0, 6.0), (6.0, 9.0)], &[0.0, 0.0, -1.0]);
    assert_placed(&sized(given(2, 7.0, 11.0), 2), &[(1.5, 4.0), (4.0, 7.0), (7.0, 11.0)], &[0.0; 3]);
}

#[test]
fn a_near_edge_moved_makes_the_phase_before_it_wider_and_takes_the_phase_along() {
    let sized = |old: Vec<Span>, n| place(&old, LANES, Change::Sized(n), LEAST);
    assert_placed(&sized(given(1, 5.0, 7.0), 1), &[(1.5, 5.0), (5.0, 8.0), (8.0, 11.0)], &[0.0, 1.0, 1.0]);
    assert_placed(&sized(given(2, 6.0, 10.0), 2), &[(1.5, 4.0), (4.0, 6.0), (6.0, 9.0)], &[0.0, 0.0, -1.0]);
    // Both edges moved: a width of its own, from where the phase began.
    assert_placed(&sized(given(1, 4.5, 6.5), 1), &[(1.5, 4.0), (4.0, 6.0), (6.0, 9.0)], &[0.0, 0.0, -1.0]);
}

#[test]
fn where_the_first_phase_begins_is_the_lanes_and_its_near_edge_moves_nothing() {
    for near in [0.5, 2.5, 3.9] {
        assert_placed(&place(&given(0, near, 4.0), LANES, Change::Sized(0), LEAST), &[(1.5, 4.0), (4.0, 7.0), (7.0, 10.0)], &[0.0; 3]);
    }
}

#[test]
fn a_phase_is_never_made_thinner_than_the_least_and_one_that_was_is_not_widened() {
    let least = place(&given(0, 1.5, 1.6), LANES, Change::Sized(0), LEAST);
    assert_placed(&least, &[(1.5, 1.9), (1.9, 4.9), (4.9, 7.9)], &[0.0, -2.1, -2.1]);
    // By the near edge of the next one, past the start.
    let least = place(&given(1, 0.5, 7.0), LANES, Change::Sized(1), LEAST);
    assert_placed(&least, &[(1.5, 1.9), (1.9, 4.9), (4.9, 7.9)], &[0.0, -2.1, -2.1]);
    // The second phase is 0.2 wide and stays so, beside the one that is sized and when it is asked for less.
    let thin = spans(&[(1.5, 5.0), (4.0, 4.2), (4.2, 10.0)]);
    assert_placed(&place(&thin, LANES, Change::Sized(0), LEAST), &[(1.5, 5.0), (5.0, 5.2), (5.2, 11.0)], &[0.0, 1.0, 1.0]);
    let thinner = spans(&[(1.5, 4.0), (4.0, 4.1), (4.2, 10.0)]);
    assert_placed(&place(&thinner, LANES, Change::Sized(1), LEAST), &[(1.5, 4.0), (4.0, 4.2), (4.2, 10.0)], &[0.0; 3]);
}

#[test]
fn a_last_phase_that_was_thin_is_not_widened_by_keep() {
    let old = spans(&[(0.0, 2.0), (2.0, 2.5)]);
    assert_placed(&place(&old, (0.0, 2.5), Change::Keep, 1.0), &[(0.0, 2.0), (2.0, 2.5)], &[0.0, 0.0]);
}

#[test]
fn a_last_phase_that_was_thin_is_not_widened_by_order() {
    let old = spans(&[(0.0, 2.0), (2.0, 2.5)]);
    assert_placed(&place(&old, (0.0, 2.5), Change::Order, 1.0), &[(0.0, 2.0), (2.0, 2.5)], &[0.0, 0.0]);
}

#[test]
fn phases_in_another_order_keep_their_widths_and_say_how_far_each_went() {
    // The first one put last.
    let old = spans(&[(4.0, 7.0), (7.0, 10.0), (1.5, 4.0)]);
    assert_placed(&place(&old, LANES, Change::Order, LEAST), &[(1.5, 4.5), (4.5, 7.5), (7.5, 10.0)], &[-2.5, -2.5, 6.0]);
}

#[test]
fn edges_that_do_not_rise_or_are_no_numbers_are_packed_and_finite() {
    let crossed = spans(&[(4.0, 7.0), (1.5, 4.0), (7.0, 10.0)]);
    assert_placed(&place(&crossed, LANES, Change::Keep, LEAST), &[(1.5, 4.5), (4.5, 7.0), (7.0, 10.0)], &[0.0; 3]);
    let nan = f64::NAN;
    for old in [
        spans(&[(nan, nan), (4.0, 7.0), (7.0, 10.0)]),
        spans(&[(1.5, 4.0), (4.0, f64::INFINITY), (7.0, 10.0)]),
        spans(&[(4.0, 1.5), (4.0, 7.0), (7.0, nan)]),
    ] {
        for change in [Change::Keep, Change::Order, Change::Sized(0), Change::Sized(1), Change::Sized(2), Change::Sized(9)] {
            let placed = place(&old, LANES, change, LEAST);
            assert_eq!(placed.spans.len(), 3);
            assert!(
                placed.spans.iter().all(|span| span.near.is_finite() && span.far > span.near && span.far.is_finite()),
                "{old:?} {change:?}: {placed:?}"
            );
            assert!(placed.spans.windows(2).all(|two| two[0].far.to_bits() == two[1].near.to_bits()), "{old:?} {change:?}: {placed:?}");
            assert!(placed.shifts.iter().all(|by| by.is_finite()), "{old:?} {change:?}: {placed:?}");
        }
    }
}

#[test]
fn no_phase_leaves_the_lanes_as_long_as_they_are() {
    for change in [Change::Keep, Change::Order, Change::Sized(0)] {
        assert_eq!(place(&[], LANES, change, LEAST), Placed { spans: Vec::new(), shifts: Vec::new(), end: 10.0 });
    }
}

#[test]
fn what_stood_in_a_phase_before_it_was_sized_is_told_by_its_neighbours() {
    assert_eq!(stood(&given(1, 5.0, 7.0), LANES, Change::Sized(1)), three());
    assert_eq!(stood(&given(1, 4.5, 6.0), LANES, Change::Sized(1)), three());
    assert_eq!(stood(&given(2, 7.0, 12.0), LANES, Change::Sized(2)), three());
    assert_eq!(stood(&given(0, 2.5, 4.0), LANES, Change::Sized(0)), three());
}

#[test]
fn a_place_is_in_the_phase_that_holds_it_and_on_a_line_in_the_later_one() {
    let at = |middle| phase_at(&three(), middle);
    assert_eq!((at(1.4), at(1.5), at(3.9), at(4.0)), (None, Some(0), Some(0), Some(1)));
    assert_eq!((at(7.0), at(10.0), at(12.0)), (Some(2), Some(2), Some(2)));
    // The arithmetic of a pin and a width may put a place a hair before the line it is on.
    assert_eq!((at(4.0 - 1.0e-12), at(4.0 - 1.0e-6)), (Some(1), Some(0)));
    assert_eq!((at(f64::NAN), phase_at(&[], 3.0)), (None, None));
    // By the place, whatever the order of the list.
    let old = spans(&[(4.0, 7.0), (7.0, 10.0), (1.5, 4.0)]);
    assert_eq!((phase_at(&old, 2.0), phase_at(&old, 5.0), phase_at(&old, 8.0)), (Some(2), Some(0), Some(1)));
}

use super::*;

/// A view of 10 in from the page's left edge over a Letter page 8.5 in wide goes from -8.5 to 7 in.
#[test]
fn the_range_goes_past_the_content_by_the_room_and_never_less_than_half_a_view() {
    let axis = Axis::of((0.0, 10.0), (0.0, 8.5), 8.5);
    assert_eq!((axis.low, axis.high), (-8.5, 17.0));
    assert_eq!(axis.travel(), 15.5);
    let wide = Axis::of((0.0, 40.0), (0.0, 8.5), 8.5);
    assert_eq!((wide.low, wide.high), (-20.0, 40.0), "half a view is more than a page width, and the view's end is kept");
}

#[test]
fn a_view_that_lies_farther_stays_in_the_range() {
    let axis = Axis::of((30.0, 10.0), (0.0, 8.5), 8.5);
    assert_eq!(axis.high, 40.0);
    assert_eq!(axis.step(1.0), 0.0, "no farther than it is");
    assert_eq!(axis.step(-1.0), -1.0, "but back");
    assert_eq!(axis.fraction(), 1.0);
}

#[test]
fn a_step_goes_up_to_the_end_of_the_range() {
    let axis = Axis::of((6.0, 10.0), (0.0, 8.5), 8.5);
    assert_eq!(axis.step(5.0), 1.0);
    assert_eq!(axis.step(-100.0), -14.5);
    assert_eq!(axis.step(f64::NAN), 0.0);
    assert_eq!(axis.start_at(0.0), -8.5);
    assert_eq!(axis.start_at(1.0), 7.0);
    assert_eq!(axis.start_at(f64::INFINITY), -8.5);
}

#[test]
fn numbers_that_are_none_give_nothing_to_scroll() {
    for axis in [
        Axis::of((f64::NAN, 10.0), (0.0, 1.0), 1.0),
        Axis::of((0.0, 0.0), (0.0, 1.0), 1.0),
        Axis::of((0.0, 1.0), (0.0, f64::INFINITY), 1.0),
        Axis::of((f64::MAX, f64::MAX), (0.0, 1.0), 1.0),
    ] {
        assert!(axis.travel().is_finite() && axis.fraction().is_finite(), "{axis:?}");
        assert!(axis.step(1.0).is_finite());
    }
}

/// Wherever a view stands over a page and however far a key, a bar or a thumb sends it, it stays between the ends of its range, to a millionth of a millionth of what the range spans. A step goes as far
/// as it was asked to but where the range ends, and a thumb at the end of its track is the end of the range.
#[test]
fn a_view_stays_in_its_range_wherever_it_is_sent() {
    const SIDES: [f64; 5] = [0.1, 8.5, 11.0, 387.3, 99_999.0];
    const LENGTHS: [f64; 5] = [0.004, 3.7, 10.0, 1_213.9, 88_000.0];
    const MOVES: [f64; 9] = [-1.0e9, -1_000.0, -8.5, -0.02, 0.0, 0.3, 11.0, 5_000.0, 1.0e300];
    for (side, length) in SIDES.into_iter().flat_map(|side| LENGTHS.map(|length| (side, length))) {
        for start in (-40..=40_i32).map(|at| f64::from(at) * (side + length) / 20.0) {
            let axis = Axis::of((start, length), (0.0, side), side);
            let hair = 1.0e-12 * (axis.high - axis.low);
            let what = || format!("{axis:?} over {side}");
            let is_in = |start: f64| axis.low - hair <= start && start + length <= axis.high + hair;
            for by in MOVES {
                let sent = start + axis.step(by);
                assert!(is_in(sent), "{} by {by}: {sent}", what());
                let ends = (sent - axis.low).abs() <= hair || (sent + length - axis.high).abs() <= hair;
                assert!(ends || axis.step(by) == by, "{} by {by}: {sent}", what());
            }
            for fraction in (-2..=34_i32).map(|part| f64::from(part) / 32.0) {
                assert!(is_in(axis.start_at(fraction)), "{} at {fraction}", what());
            }
            assert!((axis.start_at(1.0) + length - axis.high).abs() <= hair && axis.start_at(0.0) == axis.low, "{}", what());
        }
    }
}

use super::*;

#[test]
fn a_small_run_is_raised_or_lowered_by_where_it_stands() {
    // The ends of the two ranges, in a text of 20 units.
    for (below, pos) in [(1.0, 2), (7.0, 2), (7.1, 0), (0.9, 0), (0.0, 0), (-4.0, 1), (-13.0, 1), (-13.1, 0), (-3.9, 0)] {
        assert_eq!(position(13.0, 20.0, below), pos, "{below}");
    }
    // The ends of the sizes.
    for (size, pos) in [(10.0, 2), (16.0, 2), (9.9, 0), (16.1, 0), (20.0, 0)] {
        assert_eq!(position(size, 20.0, 2.8), pos, "{size}");
    }
}

#[test]
fn what_is_no_number_is_neither() {
    for (size, around, below) in [(0.0, 0.0, 0.0), (13.0, 0.0, 1.0), (13.0, 20.0, f64::NAN), (13.0, 20.0, f64::INFINITY), (f64::NAN, 20.0, 1.0)] {
        assert_eq!(position(size, around, below), 0, "{size} {around} {below}");
    }
}

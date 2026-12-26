use super::*;

/// The days 10 and 20, as an interval holds them.
const HELD: [Option<f64>; 2] = [Some(10.0), Some(20.0)];
const FREE: [bool; 2] = [false, false];

fn moved(ends: [f64; 2]) -> Drag {
    Drag { ends, has_moved: [true, true], is_whole: true }
}

fn drawn_out(ends: [f64; 2], has_moved: [bool; 2]) -> Drag {
    Drag { ends, has_moved, is_whole: false }
}

#[test]
fn a_date_changes_once_the_place_is_nearer_to_another_day() {
    for (day, date) in [(10.0, 10.0), (10.4, 10.0), (9.6, 10.0), (10.6, 11.0), (9.4, 9.0), (31.2, 31.0)] {
        assert_eq!(moved([day; 2]).date(Some(10.0)), date, "at {day}");
    }
    assert_eq!(moved([12.3; 2]).date(None), 12.0, "a milestone that held none");
    assert_eq!(moved([10.3; 2]).date(Some(10.25)), 10.25, "a date with a time of day is that of its place");
}

#[test]
fn an_interval_that_is_moved_whole_keeps_its_length() {
    assert_eq!(moved([15.3, 25.3]).dates(HELD, FREE), [Some(15.0), Some(25.0)]);
    assert_eq!(moved([10.2, 20.2]).dates(HELD, FREE), HELD);
    // Its width is not that of its dates: the first end says the day.
    assert_eq!(moved([15.0, 18.0]).dates(HELD, FREE), [Some(15.0), Some(25.0)]);
    for locked in [[true, false], [false, true], [true, true]] {
        assert_eq!(moved([15.0, 25.0]).dates(HELD, locked), HELD, "{locked:?}");
    }
}

#[test]
fn an_end_that_is_drawn_out_takes_its_day_and_the_other_one_stays() {
    assert_eq!(drawn_out([10.0, 26.2], [false, true]).dates(HELD, FREE), [Some(10.0), Some(26.0)]);
    assert_eq!(drawn_out([4.0, 20.0], [true, false]).dates(HELD, FREE), [Some(4.0), Some(20.0)]);
    assert_eq!(drawn_out([4.0, 26.0], [true, true]).dates(HELD, [true, false]), [Some(10.0), Some(26.0)]);
    // An end that did not move keeps a date that is not that of its place.
    assert_eq!(drawn_out([12.0, 26.0], [false, true]).dates(HELD, FREE), [Some(10.0), Some(26.0)]);
}

#[test]
fn the_finish_is_never_before_the_start() {
    assert_eq!(drawn_out([4.0, 6.0], [true, true]).dates(HELD, [true, false]), [Some(10.0), Some(10.0)]);
    assert_eq!(drawn_out([24.0, 26.0], [true, true]).dates(HELD, [false, true]), [Some(20.0), Some(20.0)]);
}

#[test]
fn an_interval_with_no_date_is_given_those_of_its_ends() {
    assert_eq!(moved([15.3, 25.3]).dates([None, None], FREE), [Some(15.0), Some(25.0)]);
}

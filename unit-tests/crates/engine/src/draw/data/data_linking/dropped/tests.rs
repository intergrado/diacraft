use super::*;

#[test]
fn a_name_is_the_data_sets_with_room_for_a_number() {
    assert_eq!(name_of("Parts"), "Data - Parts");
    assert_eq!(name_of(" Parts\tof\u{FFFE}2026 "), "Data - Parts of 2026");
    assert_eq!(name_of(""), "Data -");
    assert_eq!(name_of(&"n".repeat(900)).chars().count(), MAX_NAME_CHARS - NUMBER_CHARS);
}

#[test]
fn the_end_of_a_bar_is_the_greatest_value_rounded_up_to_one_leading_digit() {
    // The greatest value of a column, and where its bar ends. A value of one leading digit stays.
    for (greatest, end) in [
        (1.25, 2.0),
        (3.4, 4.0),
        (34.0, 40.0),
        (163.0, 200.0),
        (40.0, 40.0),
        (0.8, 0.8),
        (1.0, 1.0),
        (9.5, 10.0),
        (10.0, 10.0),
        (100.0, 100.0),
        (99.01, 100.0),
        (0.034, 0.04),
        (0.07, 0.07),
        (1e300, 1e300),
    ] {
        assert_eq!(rounded_end(greatest), Some(end), "{greatest}");
    }
}

#[test]
fn a_greatest_value_that_is_not_above_nought_or_has_no_end_rounds_to_none() {
    for greatest in [0.0, -0.0, -5.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.7e308] {
        assert_eq!(rounded_end(greatest), None, "{greatest}");
    }
}

use super::*;

#[test]
fn a_percentage_is_times_100_with_no_trailing_zeros_and_other_values_are_as_the_field_has_them() {
    assert_eq!(compared(Kind::Number, "0.5", "50%", true), "50");
    assert_eq!(compared(Kind::Number, "0.505", "50.5%", true), "50.5");
    assert_eq!(compared(Kind::Number, "0.29", "29%", true), "29");
    assert_eq!(compared(Kind::Number, "0.5", "0.5", false), "0.5");
    assert_eq!(compared(Kind::Number, "x", "x", true), "x", "a value that is no number stays");
    assert_eq!(compared(Kind::String, "a", "a units", true), "a", "a text is compared as it is held");
}

#[test]
fn a_date_is_its_day_and_a_truth_is_its_word() {
    assert_eq!(compared(Kind::Date, "2026-12-01T16:30:00", "12/1/2026", false), "2026-12-01");
    assert_eq!(compared(Kind::Date, "soon", "soon", false), "soon");
    assert_eq!(compared(Kind::Boolean, "1", "TRUE", false), "TRUE");
}

#[test]
fn numbers_come_first_by_value_and_texts_follow_with_letter_case_not_told_apart() {
    let given = ["100", "On", "21", "idle", "3", "Off"].map(str::to_owned).to_vec();
    assert_eq!(ascending(given), ["3", "21", "100", "idle", "Off", "On"]);
}

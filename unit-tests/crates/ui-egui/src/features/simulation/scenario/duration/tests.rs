use serde_json::json;

use super::{DurationDraft, unit_word};

fn draft(number: &str, unit: &'static str) -> DurationDraft {
    DurationDraft { number: number.to_owned(), unit }
}

#[test]
fn what_a_scenario_holds_fills_the_two_boxes_and_nothing_leaves_the_number_empty() {
    assert_eq!(DurationDraft::of(&json!({"constant": 8.0, "unit": "hour"}), "min"), draft("8", "hour"));
    assert_eq!(DurationDraft::of(&json!({"constant": 0.5, "unit": "day"}), "min"), draft("0.5", "day"));
    assert_eq!(DurationDraft::of(&json!(null), "min"), draft("", "min"));
    assert_eq!(unit_word("fortnight"), None);
}

#[test]
fn an_empty_box_is_no_time_and_a_number_below_zero_is_none_either() {
    assert_eq!(draft("  ", "min").param(), json!(null));
    assert_eq!(draft("8", "hour").param(), json!({"constant": 8.0, "unit": "hour"}));
    assert_eq!(draft("0", "min").constant(), Some(0.0));
    for refused in ["-1", "many", "inf", "NaN", "1,5"] {
        assert_eq!(draft(refused, "min").constant(), None, "{refused}");
    }
}

#[test]
fn times_of_different_units_compare_by_their_seconds() {
    assert_eq!(draft("1", "hour").seconds(), draft("60", "min").seconds());
    assert_eq!(draft("1", "day").seconds(), Some(86_400.0));
    assert_eq!(draft("1", "year").seconds(), Some(31_536_000.0));
    assert_eq!(draft("500", "ms").seconds(), Some(0.5));
    assert_eq!(draft("", "s").seconds(), None);
}

//! What a row says of a time, a cost, a probability and who does the work.

use diacraft_sim::{Distribution, TimeUnit, Timing};

use super::*;
use crate::draw::shapedata::{Field, Kind};

fn field(value: &str, unit: Option<&str>) -> Field {
    Field {
        row: String::new(),
        label: String::new(),
        kind: Kind::String,
        known: true,
        type_code: Some(0),
        format: String::new(),
        value: value.to_owned(),
        unit: unit.map(str::to_owned),
        formula: None,
        shown: String::new(),
        prompt: String::new(),
        sort_key: String::new(),
        invisible: false,
        ask: false,
        lang_id: None,
        calendar: None,
        items: Vec::new(),
    }
}

fn constant(value: f64, unit: TimeUnit) -> Said<Timing> {
    Said::Value(Timing { draw: Distribution::Constant(value), unit })
}

#[test]
fn a_time_with_an_elapsed_unit_is_that_time_and_a_plain_number_is_in_the_scenario_unit() {
    let read = |value, unit| time(&field(value, unit), TimeUnit::Second);
    assert_eq!(read("10", None), constant(10.0, TimeUnit::Second));
    assert_eq!(read("2", Some("ED")), constant(2.0, TimeUnit::Day));
    assert_eq!(read("0.5", Some("EH")), constant(12.0, TimeUnit::Hour));
    assert_eq!(read("1", Some("EM")), constant(1440.0, TimeUnit::Minute));
    assert_eq!(read("", None), Said::Nothing);
}

#[test]
fn a_time_that_was_typed_is_the_number_that_was_typed() {
    let units = [("EH", 24.0, TimeUnit::Hour), ("EM", 1_440.0, TimeUnit::Minute), ("ES", 86_400.0, TimeUnit::Second)];
    for (code, per_day, unit) in units {
        for typed in (1..=400).map(f64::from).chain([0.1, 0.25, 7.5, 12.345]) {
            let held = (typed / per_day).to_string();
            assert_eq!(time(&field(&held, Some(code)), TimeUnit::Day), constant(typed, unit), "{typed} {code}");
        }
    }
}

#[test]
fn a_row_that_holds_no_time_is_not_read() {
    for (value, unit) in [("about ten", None), ("-1", None), ("40000", Some("ED")), ("2", Some("IN")), ("0.4", Some("PER"))] {
        assert!(matches!(time(&field(value, unit), TimeUnit::Minute), Said::Unread(_)), "{value} {unit:?}");
    }
}

#[test]
fn a_probability_in_percent_counts_by_what_it_shows() {
    assert_eq!(probability(&field("40", None)), Said::Value(0.4));
    assert_eq!(probability(&field("0.4", Some("PER"))), Said::Value(0.4));
    assert_eq!(probability(&field("", None)), Said::Nothing);
    for value in ["101", "-1", "likely"] {
        assert!(matches!(probability(&field(value, None)), Said::Unread(_)), "{value}");
    }
}

#[test]
fn a_cost_is_a_number_of_0_or_more() {
    assert_eq!(cost(&field("4", None)), Said::Value(4.0));
    assert_eq!(cost(&field("", None)), Said::Nothing);
    for value in ["-1", "much"] {
        assert!(matches!(cost(&field(value, None)), Said::Unread(_)), "{value}");
    }
}

#[test]
fn a_joined_row_holds_at_most_32_names_and_blanks_are_left_out() {
    assert_eq!(names_in(" Clerk ; ;Finance "), ["Clerk", "Finance"]);
    let many = vec!["a"; 40].join(";");
    assert_eq!(names_in(&many).len(), 32);
}

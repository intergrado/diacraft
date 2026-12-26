//! The answers of the two queries as the pane and the page take them.

use diacraft_engine::simulation::Weight;
use serde_json::{Value, json};

use super::{Asked, Checked, Found, Listed};

fn asked(scenario: Option<&str>, level: Option<u8>) -> Asked {
    Asked { generation: 1, revision: 5, page: 1, scenario: scenario.map(str::to_owned), level }
}

fn scenarios() -> Value {
    json!({"scenarios": [
        {"scenario": "S1", "name": "Today", "output_of": null},
        {"scenario": "S2", "name": "Results of Today", "output_of": "S1"},
        {"scenario": "S3", "name": "Peak season", "output_of": null},
    ]})
}

fn listed(id: &str, name: &str) -> Listed {
    Listed { id: id.to_owned(), name: name.to_owned() }
}

#[test]
fn what_stops_a_run_comes_first_and_the_rest_keeps_its_order() {
    let answer = json!({"scenario": "S1", "level": 2, "findings": [
        {"weight": "warns", "page": 1, "id": 4, "words": "one"},
        {"weight": "missing", "page": 1, "id": 5, "words": "two"},
        {"weight": "stops", "words": "three"},
        {"weight": "missing", "page": 2, "id": 6, "words": "four"},
        {"weight": "stops", "page": 1, "id": 7, "words": "five"},
    ]});
    let checked = Checked::read(asked(None, None), &scenarios(), Ok(answer));
    let words: Vec<&str> = checked.found.iter().map(|found| found.words.as_str()).collect();
    assert_eq!(words, ["three", "five", "two", "four", "one"]);
    assert_eq!([Weight::Stops, Weight::Missing, Weight::Warns].map(|weight| checked.count(weight)), [2, 2, 1]);
    assert_eq!(checked.stop(), Some("three"), "the first of them is why there is no run");
    assert_eq!(checked.found[0], Found { weight: Weight::Stops, shape: None, words: "three".to_owned() });
    assert_eq!(checked.found[3].shape, Some((2, 6)));
    assert_eq!(checked.marked.len(), 4, "the whole process has no sign");
}

/// A scenario that holds the results of a run is none that a run can take.
#[test]
fn the_scenarios_are_those_that_a_run_can_take() {
    let checked = Checked::read(asked(None, None), &scenarios(), Ok(json!({"scenario": "S3", "level": 3, "findings": []})));
    assert_eq!(checked.scenarios, [listed("S1", "Today"), listed("S3", "Peak season")]);
    assert_eq!((checked.scenario.clone(), checked.level, checked.stop()), (Some(listed("S3", "Peak season")), 3, None));
}

#[test]
fn a_drawing_without_a_scenario_has_none_and_the_first_level() {
    let checked = Checked::read(asked(None, None), &json!({"scenarios": []}), Ok(json!({"scenario": null, "level": 1, "findings": []})));
    assert_eq!((checked.scenario.is_none(), checked.level, checked.scenarios.len()), (true, 1, 0));
}

/// A check that is refused says why, and there is no run.
#[test]
fn a_refused_check_is_why_there_is_no_run() {
    let checked = Checked::read(asked(Some("S1"), Some(2)), &scenarios(), Err("too large".to_owned()));
    assert_eq!((checked.stop(), checked.level), (Some("too large"), 2));
    assert_eq!(checked.scenario, Some(listed("S1", "Today")), "the scenario asked for is still named");
    assert!(checked.found.is_empty() && checked.marked.is_empty());
}

/// What is not as the engine answers it is passed over.
#[test]
fn a_finding_that_cannot_be_read_is_passed_over() {
    let answer = json!({"findings": [{"weight": "other", "words": "x"}, {"weight": "stops"}, 7, {"weight": "warns", "words": "kept"}]});
    let checked = Checked::read(asked(None, None), &Value::Null, Ok(answer));
    assert_eq!((checked.found.len(), checked.scenario.is_none()), (1, true));
}

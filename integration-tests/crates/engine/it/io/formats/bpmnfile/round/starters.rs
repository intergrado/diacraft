//! The finished BPMN processes that a person starts from, there and back.

use diacraft_engine::Session;
use serde_json::json;

use super::journey::Journey;
use crate::io::formats::bpmnfile::write::elements::Drawing;
use crate::run;

pub(super) const STARTERS: [&str; 5] =
    ["bpmn_purchase_request", "bpmn_employee_onboarding", "bpmn_help_desk_ticket", "bpmn_leave_request", "bpmn_customer_complaint"];

/// The starter `id` with its own content.
pub(super) fn made(id: &str) -> Drawing {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": id, "units": "us"}));
    Drawing::of(s)
}

/// Each starter with its own content.
pub(super) fn all() -> impl Iterator<Item = (&'static str, Drawing)> {
    diacraft_engine::measure::use_bundled_fonts();
    STARTERS.into_iter().map(|id| (id, made(id)))
}

/// Adds a second page with two steps, and a sub-process beside the pools that leads to it.
pub(super) fn with_a_second_page(d: &mut Drawing) {
    let first = d.doc().first_foreground_page().unwrap().id;
    let second = d.page("Details");
    let steps = ["Look", "Decide"].map(|name| d.drop(second, "task", name));
    d.flow(second, "sequence-flow", "then", steps);
    let inside = d.drop(first, "sub-process", "Look closer");
    d.lead(first, inside, "Details");
}

#[test]
fn v31_each_starter_goes_there_and_back() {
    let faults = all().map(|(id, mut d)| {
        let journey = Journey::of(&mut d);
        assert!(journey.count > 15, "{id}: {}", journey.count);
        (id, journey.faults())
    });
    let faults: Vec<_> = faults.filter(|(_, faults)| !faults.is_empty()).collect();
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn v31_each_starter_with_a_second_page_goes_there_and_back() {
    let faults = all().map(|(id, mut d)| {
        with_a_second_page(&mut d);
        (id, Journey::of(&mut d).faults())
    });
    let faults: Vec<_> = faults.filter(|(_, faults)| !faults.is_empty()).collect();
    assert!(faults.is_empty(), "{faults:#?}");
}

//! Where a value is found along the scenarios, and what ends the search.

use super::*;
use crate::solutions::process::simulation::fixtures::{data, drop_on, session, with};

/// An entry of the shape `shape` of the page 1 with a processing time of `value`.
fn time_of(shape: u32, value: u32) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="p1.s{shape}"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="{value}"/></bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters>"#
    )
}

/// The processing time of the one task of a new drawing under the scenario S1, whose scenarios are what `scenarios` makes of the task's `ID`.
fn time_in(scenarios: impl Fn(u32) -> String) -> Sourced<Timing> {
    let mut s = session();
    let task = drop_on(&mut s, 1, "task", 3.0, 3.0);
    let held = format!(r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{}</bpsim:BPSimData>"#, scenarios(task));
    let doc = with(s.document().unwrap().clone(), &data("1", &held));
    let graph = ProcessGraph::read(&doc, 1).unwrap();
    let found = resolve(&doc, Some("S1"), &[&graph], &mut Links::new(&doc)).unwrap();
    found.pages[0].elements[0].time.clone().unwrap()
}

fn minutes(value: f64) -> Timing {
    Timing { draw: Distribution::Constant(value), unit: TimeUnit::Minute }
}

#[test]
fn two_scenarios_that_inherit_each_other_end_at_the_default() {
    let loop_of_two = |_: u32| r#"<bpsim:Scenario id="S1" inherits="S2"/><bpsim:Scenario id="S2" inherits="S1"/>"#.to_owned();
    assert_eq!(time_in(loop_of_two), Sourced { value: minutes(0.0), from: Source::Default });
}

#[test]
fn a_chain_of_64_scenarios_hands_the_last_value_down() {
    let chain = |task: u32| {
        let inherits = |at: u32| format!(r#"<bpsim:Scenario id="S{at}" inherits="S{}"/>"#, at + 1);
        let mut scenarios: String = (1..64).map(inherits).collect();
        scenarios.push_str(&format!(r#"<bpsim:Scenario id="S64">{}</bpsim:Scenario>"#, time_of(task, 5)));
        scenarios
    };
    assert_eq!(time_in(chain), Sourced { value: minutes(5.0), from: Source::Inherited });
}

#[test]
fn the_scenarios_own_value_comes_before_the_one_it_inherits() {
    let own = |task: u32| {
        format!(
            r#"<bpsim:Scenario id="S1" inherits="S2">{}</bpsim:Scenario><bpsim:Scenario id="S2">{}</bpsim:Scenario>"#,
            time_of(task, 2),
            time_of(task, 5)
        )
    };
    assert_eq!(time_in(own), Sourced { value: minutes(2.0), from: Source::Scenario });
}

#[test]
fn a_scenario_the_drawing_does_not_have_is_refused() {
    let mut s = session();
    drop_on(&mut s, 1, "task", 3.0, 3.0);
    let doc = s.document().unwrap();
    let refused = resolve(doc, Some("S4"), &[], &mut Links::new(doc)).unwrap_err();
    assert_eq!(refused.message, "The drawing has no scenario S4.");
}

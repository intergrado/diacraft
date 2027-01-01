//! What a check says of a process that cannot run, or not as it is drawn, and what a run goes on without.

use serde_json::{Value as Json, json};

use super::{Drawn, minutes, words};
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::simulation::{element, simulate};

/// A start event with one arrival and `master` after it, called `X`, with the rows `rows` of its Shape Data. → the drawing and the shape.
fn after_a_start(master: &str, rows: &[(&str, Json)]) -> (Drawn, u32) {
    let mut d = Drawn::new();
    let (start, step) = (d.step("start-event", "Start", 1.0, 5.0), d.step(master, "X", 5.0, 5.0));
    d.join(start, step);
    for (row, value) in rows {
        d.say(step, row, value.clone());
    }
    d.set(&[start], json!({"arrivals": 1}));
    (d, step)
}

fn checked(d: &mut Drawn, params: Json) -> Json {
    run(&mut d.s, "simulation.check", params)
}

#[test]
fn each_kind_that_is_not_simulated_stops_the_run_and_is_named_with_its_shape() {
    let word = |row: &'static str, value: &str| (row, json!(value));
    let mark = |row: &'static str| (row, json!(true));
    for (master, row, kind, what) in [
        ("intermediate-event", word("BpmnTriggerOrResult", "Multiple"), "multiple_event", "an event with several triggers"),
        ("intermediate-event", word("BpmnTriggerOrResult", "Parallel Multiple"), "multiple_event", "an event with several triggers"),
        ("gateway", word("BpmnGatewayType", "Complex"), "complex_gateway", "a complex gateway"),
        ("gateway", word("BpmnGatewayType", "Exclusive Event (Instantiate)"), "starting_gateway", "an event-based gateway that starts a process"),
        ("task", word("BpmnLoopType", "Parallel MultiInstance"), "several_instances", "an activity with several instances"),
        ("sub-process", word("BpmnLoopType", "Sequential MultiInstance"), "several_instances", "an activity with several instances"),
        ("sub-process", word("BpmnBoundaryType", "Transaction"), "transaction", "a transaction"),
        ("expanded-sub-process", mark("BpmnIsATransaction"), "transaction", "a transaction"),
        ("sub-process", mark("BpmnAdHoc"), "ad_hoc", "an ad hoc sub-process"),
        ("expanded-sub-process", word("BpmnBoundaryType", "Event"), "event_sub_process", "an event sub-process"),
    ] {
        let (mut d, step) = after_a_start(master, &[row]);
        let told = checked(&mut d, json!({}));
        assert_eq!(told["can_run"], json!(false), "{master}, {kind}: {told}");
        let words = format!("X is {what}. The simulation cannot run it.");
        let finding = json!({"weight": "stops", "kind": format!("unsupported_{kind}"), "page": 1, "id": step, "resource": null, "words": words});
        assert_eq!(told["findings"], json!([finding]), "{master}, {kind}");
        let refused = d.s.execute("simulation.run", &json!({})).unwrap_err().to_string();
        assert!(refused.ends_with(&words), "{master}, {kind}: {refused}");
    }
}

#[test]
fn a_process_that_can_run_says_so_and_a_missing_time_is_no_hindrance() {
    let (mut d, step) = after_a_start("task", &[]);
    let told = checked(&mut d, json!({}));
    let all = json!({"scenario": "S1", "page": 1, "level": 1, "can_run": true, "findings": [], "notes": [], "diagram_issues": null});
    assert_eq!(told, all);
    let told = checked(&mut d, json!({"level": 2}));
    assert_eq!((&told["can_run"], &told["level"]), (&json!(true), &json!(2)));
    let missing = &told["findings"][0];
    assert_eq!((&missing["weight"], &missing["kind"], &missing["id"]), (&json!("missing"), &json!("no_time"), &json!(step)));
    d.set(&[step], json!({"time": minutes(5.0)}));
    assert_eq!(checked(&mut d, json!({"level": 2}))["findings"], json!([]));
}

#[test]
fn a_drawing_without_a_scenario_is_checked_with_what_its_shapes_say() {
    let mut d = Drawn::new();
    d.step("task", "A", 3.0, 5.0);
    let told = checked(&mut d, json!({}));
    assert_eq!((&told["scenario"], &told["level"], &told["can_run"]), (&Json::Null, &json!(1), &json!(false)));
    assert!(element(doc(&d.s)).is_none(), "a check makes no scenario");
}

#[test]
fn a_flow_with_a_loose_end_is_left_out_and_named() {
    let (mut d, step) = after_a_start("task", &[]);
    let loose = d.step("sequence-flow", "", 8.0, 1.0);
    run(&mut d.s, "connector.reconnect", json!({"id": loose, "end": "begin", "target": {"id": step}}));
    let note = json!({"kind": "flow_left_out", "page": 1, "id": loose, "resource": null, "words": "The flow from X leads nowhere."});
    assert_eq!(checked(&mut d, json!({}))["notes"], json!([note]));
    let told = run(&mut d.s, "simulation.run", json!({}));
    assert_eq!((&told["completed"], &told["notes"]), (&json!(1), &json!([note])));
}

#[test]
fn a_step_in_a_lane_without_a_pool_and_a_step_without_a_name_run_like_any_other() {
    let mut d = Drawn::new();
    let lane = d.step("lane", "", 5.0, 5.0);
    let steps = [("start-event", 2.0), ("intermediate-event", 4.0), ("end-event", 6.0)].map(|(master, x)| d.step(master, "", x, 5.0));
    for step in steps {
        run(&mut d.s, "container.add_member", json!({"ids": [step], "container": lane}));
    }
    d.row(&steps);
    d.set(&[steps[0]], json!({"arrivals": 3}));
    let told = run(&mut d.s, "simulation.run", json!({}));
    assert_eq!((&told["created"], &told["completed"], &told["notes"]), (&json!(3), &json!(3), &json!([])));
}

#[test]
fn an_event_without_a_name_is_told_by_what_it_is() {
    let mut d = Drawn::new();
    let start = d.step("start-event", "", 1.0, 5.0);
    let end = d.step("end-event", "", 5.0, 5.0);
    d.join(start, end);
    let told = checked(&mut d, json!({}));
    assert_eq!(told["findings"][0]["kind"], "no_arrivals");
    let bare = d.step("sequence-flow", "", 8.0, 1.0);
    run(&mut d.s, "connector.reconnect", json!({"id": bare, "end": "begin", "target": {"id": start}}));
    assert_eq!(words(&checked(&mut d, json!({}))["notes"]), ["The flow from a start event without a name leads nowhere."]);
}

/// What is not read is told by the level that would read it.
#[test]
fn a_broken_time_is_nobodys_matter_until_a_run_reads_times() {
    let mut d = Drawn::new();
    let (start, step) = (d.step("start-event", "Start", 1.0, 5.0), d.step("task", "X", 5.0, 5.0));
    d.join(start, step);
    simulate(
        &mut d.s,
        &format!(
            r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S1" name="Today"><bpsim:ElementParameters elementRef="p1.s{start}"><bpsim:ControlParameters><bpsim:TriggerCount><bpsim:NumericParameter value="1"/></bpsim:TriggerCount></bpsim:ControlParameters></bpsim:ElementParameters><bpsim:ElementParameters elementRef="p1.s{step}"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:ExpressionParameter value="a guess"/></bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters></bpsim:Scenario></bpsim:BPSimData>"#
        ),
    );
    let told = run(&mut d.s, "simulation.run", json!({"level": 1}));
    assert_eq!((&told["ended"], &told["notes"]), (&json!("done"), &json!([])));
    let note = json!({
        "kind": "not_read",
        "page": 1,
        "id": step,
        "resource": null,
        "parameter": "ProcessingTime",
        "words": "X, processing time: The value is an expression.",
    });
    assert_eq!(run(&mut d.s, "simulation.run", json!({"level": 2}))["notes"], json!([note]));
}

/// The two checks stand beside each other: what Check Diagram has open is counted and stops nothing.
#[test]
fn the_open_issues_of_the_diagram_are_counted_and_stop_no_run() {
    let (mut d, _) = after_a_start("task", &[]);
    run(&mut d.s, "process.check_diagram", json!({}));
    let told = checked(&mut d, json!({}));
    assert!(told["diagram_issues"].is_u64(), "{told}");
    assert_eq!(told["can_run"], json!(true));
}

#[test]
fn a_parameter_that_is_out_of_its_range_is_refused_in_words() {
    let (mut d, _) = after_a_start("task", &[]);
    for (command, params, words) in [
        ("simulation.run", json!({"events": 20_000_001}), "`events` must be a whole number from 0 to 20,000,000"),
        ("simulation.run", json!({"level": 4}), "`level` must be 1, 2 or 3"),
        ("simulation.check", json!({"level": 0}), "`level` must be 1, 2 or 3"),
        ("simulation.check", json!({"scenario": "S7"}), "The drawing has no scenario S7."),
        ("simulation.check", json!({"page": 9}), "page 9"),
    ] {
        let refused = d.s.execute(command, &params).unwrap_err().to_string();
        assert!(refused.contains(words), "{command} {params}: {refused}");
    }
    let told = run(&mut d.s, "simulation.run", json!({"events": 0}));
    assert_eq!((&told["ended"], &told["events"], &told["created"]), (&json!("stopped"), &json!(0), &json!(0)));
}

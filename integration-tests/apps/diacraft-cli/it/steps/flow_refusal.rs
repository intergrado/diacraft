//! `run` of a step that draws a flow which BPMN forbids: what a script reads of the refusal on standard error (`docs/cli.md`, `docs/commands/connectors.md`).

use serde_json::{Value, json};

use crate::{cli, json_lines, text};

/// The words come first, as for any step that fails. The fields are a line of their own under them, one JSON object.
#[test]
fn the_fields_of_a_flow_that_bpmn_forbids_are_a_line_under_the_words() {
    let put = json!({"master": "bpmn.end-event", "stencil": "bpmn", "page": 1, "x": 2, "y": 4}).to_string();
    let draw = json!({"from": {"id": 1}, "to": {"x": 6, "y": 4}, "page": 1, "context": "tool"}).to_string();
    let steps = ["run", "--cmd", "file.new", "--cmd", "shape.drop", "--params", &put, "--cmd", "connector.add", "--params", &draw];
    let out = cli(&steps, None);
    assert_eq!(out.status.code(), Some(1));
    let printed = json_lines(&out.stdout);
    assert_eq!(printed.len(), 2, "the steps before it printed their lines: {printed:?}");
    assert_eq!(printed[1]["result"]["id"], 1, "the end event is the shape that the flow leaves");
    let stderr = text(&out.stderr);
    let said: Vec<&str> = stderr.lines().collect();
    let [words, fields] = said[..] else { panic!("two lines: {stderr}") };
    assert!(words.contains("step 2 (connector.add)") && words.contains("No sequence flow leaves an end event."), "{words}");
    let fields: Value = serde_json::from_str(fields).expect("the second line is JSON");
    assert_eq!(fields, json!({"reason": "out_of_end", "kind": "sequence", "from": 1, "to": null}));
}

/// A script that knows better says so, and the step works.
#[test]
fn a_step_with_the_check_off_draws_the_flow() {
    let put = json!({"master": "bpmn.end-event", "stencil": "bpmn", "page": 1, "x": 2, "y": 4}).to_string();
    let draw = json!({"from": {"id": 1}, "to": {"x": 6, "y": 4}, "page": 1, "context": "tool", "bpmn_check": false}).to_string();
    let steps = ["run", "--cmd", "file.new", "--cmd", "shape.drop", "--params", &put, "--cmd", "connector.add", "--params", &draw];
    let out = cli(&steps, None);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let printed = json_lines(&out.stdout);
    let told = &printed[2]["result"];
    assert_eq!(told["flow"], "sequence", "{told}");
    assert!(told["notes"].as_array().is_some_and(|notes| !notes.is_empty()), "the answer says what BPMN has against it: {told}");
}

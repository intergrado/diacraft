use serde_json::json;

use super::*;
use crate::cmd::command_specs;

#[test]
fn every_command_of_the_lists_is_one_of_the_registry() {
    for id in MAKERS.iter().chain(&NOT_INSIDE).chain([&TRANSFER, &BATCH]) {
        assert!(find_command(id).is_some(), "{id}");
    }
}

#[test]
fn a_command_that_works_on_more_than_the_shapes_of_a_page_does_not_run_inside_a_group() {
    let mut inside = 0;
    for spec in command_specs() {
        let family = spec.id.split('.').next().unwrap_or_default();
        let runs = runs_inside(spec.id, &json!({}), 1);
        inside += usize::from(runs);
        if matches!(
            family,
            "file" | "page" | "theme" | "master" | "stencil" | "document" | "swimlane" | "timeline" | "orgchart" | "layer" | "guide" | "command"
        ) {
            assert!(!runs, "{}", spec.id);
        }
    }
    assert!(inside > 60, "the commands that work on the shapes of a page run there: {inside}");
}

#[test]
fn a_batch_runs_inside_a_group_when_each_of_its_steps_does() {
    let batch = |commands: &[&str]| {
        let steps: Vec<Value> = commands.iter().map(|command| json!({"command": command, "params": {}})).collect();
        runs_inside(BATCH, &json!({"commands": steps}), 1)
    };
    assert!(batch(&["shape.move", "connector.add"]));
    assert!(!batch(&["shape.move", "page.add"]) && !batch(&[BATCH]) && !batch(&["shape.move", ID]));
    assert!(!runs_inside(BATCH, &json!({}), 1) && !runs_inside(BATCH, &json!({"commands": [{}]}), 1));
}

/// A command that names another page runs on that page, in a batch too, and of the moves to a page only a copy to the page of the group runs inside it.
#[test]
fn a_command_that_names_another_page_does_not_run_inside_the_group() {
    let on = |page: u32| json!({"page": page, "x": 1.0, "y": 1.0});
    assert!(runs_inside("shape.drop", &on(1), 1) && !runs_inside("shape.drop", &on(2), 1));
    let batch = |page: u32| json!({"commands": [{"command": "shape.drop", "params": on(1)}, {"command": "shape.drop", "params": on(page)}]});
    assert!(runs_inside(BATCH, &batch(1), 1) && !runs_inside(BATCH, &batch(2), 1));
    let transfer = |to: u32, copy: bool| runs_inside(TRANSFER, &json!({"ids": [1], "page": 2, "to": to, "copy": copy}), 1);
    assert!(transfer(1, true) && !transfer(1, false) && !transfer(3, true));
}

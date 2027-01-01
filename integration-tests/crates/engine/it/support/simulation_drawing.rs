//! A drawing of a small process with two resources, made by the commands a person has.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::drop_shape;
use crate::support::simulation::add_resources;
use crate::{blank_session, run};

/// The shapes of the drawing on its page 1.
pub(crate) struct Process {
    pub(crate) s: Session,
    pub(crate) start: u32,
    pub(crate) task: u32,
    pub(crate) end: u32,
    /// The sequence flow out of the task.
    pub(crate) out: u32,
}

/// A start event, a task that Clerk is responsible for and an end event, joined by two sequence flows, with the resources 1 Clerk and 2 Finance.
pub(crate) fn process() -> Process {
    let mut s = blank_session();
    add_resources(&mut s);
    let start = drop_shape(&mut s, "bpmn.start-event", 1.0, 5.0);
    let task = drop_shape(&mut s, "bpmn.task", 3.5, 5.0);
    let end = drop_shape(&mut s, "bpmn.end-event", 6.0, 5.0);
    join(&mut s, start, task);
    let out = join(&mut s, task, end);
    add_row(&mut s, task, ("Responsible", "BpmnResponsible", "variable_list"), "Clerk");
    Process { s, start, task, end, out }
}

/// A sequence flow glued from `from` to `to`.
pub(crate) fn join(s: &mut Session, from: u32, to: u32) -> u32 {
    let flow = drop_shape(s, "bpmn.sequence-flow", 1.0, 1.0);
    for (end, id) in [("begin", from), ("end", to)] {
        run(s, "connector.reconnect", json!({"id": flow, "end": end, "target": {"id": id}}));
    }
    flow
}

/// Gives the shape `id` the Shape Data row (label, name, type) with `value`, and keeps the rows it has.
pub(crate) fn add_row(s: &mut Session, id: u32, (label, name, kind): (&str, &str, &str), value: &str) {
    let listed = run(s, "shapedata.list", json!({"id": id, "hidden": true}));
    let mut fields: Vec<Json> = listed["fields"].as_array().unwrap().iter().map(|field| json!({"row": field["row"]})).collect();
    fields.push(json!({"label": label, "name": name, "type": kind, "value": value}));
    run(s, "shapedata.define", json!({"id": id, "fields": fields}));
}

/// The answer of `simulation.values` for the shape `id` alone, under `scenario`.
pub(crate) fn values_of(s: &mut Session, scenario: &str, id: u32) -> Json {
    run(s, "simulation.values", json!({"scenario": scenario, "ids": [id]}))["values"][0].clone()
}

/// The words of the refusal of a call, which changes nothing and makes no step.
pub(crate) fn refused(s: &mut Session, command: &str, params: Json) -> String {
    let (before, steps, revision) = (s.document().unwrap().diacraft.clone(), s.history().unwrap().undo_len(), s.revision());
    let error = s.execute(command, &params).expect_err(command).to_string();
    let after = (s.document().unwrap().diacraft.clone(), s.history().unwrap().undo_len(), s.revision());
    assert_eq!(after, (before, steps, revision), "{command} {params}: {error}");
    error
}

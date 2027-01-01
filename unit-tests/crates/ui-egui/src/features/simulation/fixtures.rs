//! A small process with its values, and a run of it, for the tests of the parts of the view.

use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::simulation::{Level, Run, prepare};
use diacraft_testkit::fixtures::landscape_session;
use serde_json::{Value, json};

use super::running::Running;

/// A start event, a task and an end event in a row on the page 1: `arrivals` tokens come a minute apart, and each takes an hour of the work of one clerk.
pub(super) fn process(arrivals: u32) -> Session {
    let mut s = landscape_session();
    let [start, task, end] = [("start-event", 2.0), ("task", 4.5), ("end-event", 7.0)].map(|(master, x)| {
        let at = json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": 1, "x": x, "y": 6.0});
        call(&mut s, "shape.drop", at)["id"].clone()
    });
    for (from, to) in [(&start, &task), (&task, &end)] {
        let flow =
            call(&mut s, "shape.drop", json!({"master": "bpmn.sequence-flow", "stencil": "bpmn", "page": 1, "x": 1.0, "y": 1.0}))["id"].clone();
        for (side, id) in [("begin", from), ("end", to)] {
            call(&mut s, "connector.reconnect", json!({"id": flow, "page": 1, "end": side, "target": {"id": id}}));
        }
    }
    let clerk = call(&mut s, "bpmn.resource_add", json!({"name": "Clerk"}))["resource"].clone();
    call(&mut s, "simulation.set", json!({"ids": [start], "arrivals": arrivals, "interval": {"constant": 1.0, "unit": "min"}}));
    call(&mut s, "simulation.set", json!({"resource": clerk, "quantity": 1}));
    let needs = json!({"all": [{"resource": clerk, "quantity": 1}]});
    call(&mut s, "simulation.set", json!({"ids": [task], "time": {"constant": 60.0, "unit": "min"}, "needs": needs}));
    s
}

fn call(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"))
}

/// A run of the process of `s` at `level` that has not taken a step, told of at the time 0 of the window's clock.
pub(super) fn a_run(s: &Session, level: Level) -> Running {
    let prepared = prepare(s.document().unwrap(), 1, Some("S1"), level).unwrap();
    let run = Run::new(prepared.model.clone(), prepared.scenario.clone(), level).unwrap();
    Running::new(prepared, run, (1, level, s.revision()), None, Duration::ZERO)
}

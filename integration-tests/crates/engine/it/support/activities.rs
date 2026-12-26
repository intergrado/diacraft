//! Drawings with activities and a list of resources, for the tests of who does what.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;

/// The rows of the four roles, in their order.
pub(crate) const ROWS: [&str; 4] = ["BpmnResponsible", "BpmnAccountable", "BpmnConsulted", "BpmnInformed"];

/// A new drawing whose list holds `names`, each a role.
pub(crate) fn drawing(names: &[&str]) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    for name in names {
        run(&mut s, "bpmn.resource_add", json!({"name": name}));
    }
    s
}

/// Drops the BPMN master `master` on page 1. → its ID.
pub(crate) fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u64 {
    let told = run(s, "shape.drop", json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": 1, "x": x, "y": y}));
    told["id"].as_u64().unwrap_or_else(|| panic!("no id in {told}"))
}

/// Every Shape Data field of the shape `id`, hidden ones too.
pub(crate) fn fields(s: &mut Session, page: u64, id: u64) -> Vec<Value> {
    run(s, "shapedata.list", json!({"id": id, "page": page, "hidden": true}))["fields"].as_array().unwrap().clone()
}

/// The values of the four rows of the shape `id` of page 1, `None` for a row it does not have.
pub(crate) fn roles(s: &mut Session, id: u64) -> [Option<String>; 4] {
    let fields = fields(s, 1, id);
    ROWS.map(|row| fields.iter().find(|field| field["row"] == row).map(|field| field["value"].as_str().unwrap().to_owned()))
}

/// The four values of an activity that has the rows.
pub(crate) fn said(values: [&str; 4]) -> [Option<String>; 4] {
    values.map(|value| Some(value.to_owned()))
}

/// The value of the User row `row` of the drawing's own sheet.
pub(crate) fn user(s: &Session, row: &str) -> Option<String> {
    let section = s.document().unwrap().sheet.section(&diacraft_doc::SectionKey::new("User", None))?;
    let row = section.rows.iter().find(|held| !held.del && held.name.as_deref() == Some(row))?;
    Some(row.cells.get("Value")?.value.as_ref()?.text().to_owned())
}

/// The words in which `command` refuses `params`. The drawing and its history are as they were.
#[track_caller]
pub(crate) fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let (before, steps) = (s.document().cloned(), steps(s));
    let words = s.execute(command, &params).expect_err("a refusal").to_string();
    assert!(s.document() == before.as_ref(), "{command} {params} was refused and changed the drawing");
    assert_eq!(self::steps(s), steps, "{command} {params} was refused and made a step");
    words
}

pub(crate) fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// Runs `command`, which is to be one step called `label` that Undo takes back whole and Redo does again. → its answer.
#[track_caller]
pub(crate) fn one_step(s: &mut Session, label: &str, command: &str, params: Value) -> Value {
    let (before, count) = (s.document().cloned(), steps(s));
    let told = run(s, command, params);
    let after = s.document().cloned();
    assert_eq!((steps(s), s.history().unwrap().next_undo_label()), (count + 1, Some(label)), "{command}");
    run(s, "edit.undo", json!({}));
    assert!(s.document() == before.as_ref(), "Undo of {command}");
    run(s, "edit.redo", json!({}));
    assert!(s.document() == after.as_ref(), "Redo of {command}");
    told
}

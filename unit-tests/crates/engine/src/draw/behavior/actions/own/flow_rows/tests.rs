//! The menu rows of a flow that no master declares: those of the Sequence Flow, and none for a shape that is no flow.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey};
use serde_json::{Value, json};

use super::super::declared_rows_of;
use super::*;
use crate::Session;
use crate::draw::{require_shape, shape_mut};

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn drop_at(s: &mut Session, master: &str, x: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({ "master": master, "page": 1, "x": x, "y": 4 })))
}

/// A drawing with two tasks, and the connector the Connector tool draws between them.
fn joined_tasks() -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let (from, to) = (drop_at(&mut s, "bpmn.task", 2.0), drop_at(&mut s, "bpmn.task", 5.0));
    let flow = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to }, "context": "tool" })));
    (s, flow)
}

fn names(rows: &[RowBehaviour]) -> Vec<&'static str> {
    rows.iter().map(|row| row.row).collect()
}

#[test]
fn a_flow_with_no_master_declares_the_rows_of_the_sequence_flow() {
    let (mut s, flow) = joined_tasks();
    let master = id_of(&run(&mut s, "shape.drop", json!({ "master": "bpmn.sequence-flow", "stencil": "bpmn", "page": 1, "x": 4, "y": 7 })));
    let doc = s.document().unwrap();
    assert!(doc.shape(&require_shape(doc, 1, flow).unwrap()).unwrap().master.is_none());
    let rows = declared_rows_of(doc, 1, flow);
    assert!(rows.iter().any(|row| row.row == "MessageFlow"), "{rows:?}");
    assert_eq!(names(&rows), names(&declared_rows_of(doc, 1, master)));
}

#[test]
fn a_plain_connector_and_a_shape_with_the_row_of_a_flow_declare_none() {
    let (mut s, _) = joined_tasks();
    let plain = id_of(&run(&mut s, "connector.add", json!({ "from": { "x": 1, "y": 1 }, "to": { "x": 3, "y": 1 } })));
    let shape = drop_at(&mut s, "rectangle", 8.0);
    // The rows are written as a file holds them: a command that sets a cell makes no row.
    s.edit("the rows of a flow", |doc| {
        let at = require_shape(doc, 1, shape).unwrap();
        let sheet = Arc::make_mut(&mut shape_mut(doc, 1, &at.path).unwrap().sheet);
        for (section, row, word) in [("Property", "BpmnConnectingObjectType", "Association"), ("User", "msvShapeCategories", "Connecting Object")] {
            let addr = CellAddr::in_row(section, None, RowKey::name(row), "Value");
            sheet.set_cell(&addr, Cell::constant(diacraft_doc::Value::from_text(word))).unwrap();
        }
        Ok(())
    })
    .unwrap();
    let doc = s.document().unwrap();
    for id in [plain, shape] {
        assert!(rows_of(doc, &require_shape(doc, 1, id).unwrap()).is_empty(), "{id}");
    }
}

//! The menu rows that a part of a BPMN pool has by its role: the lane's, the frame's, and none on a cross-functional flowchart.

use serde_json::{Value, json};

use super::super::probes::declared_row_of;
use super::super::{Behaviour, Dialog, Local, row_dialog};
use super::*;
use crate::Session;
use crate::draw::require_shape;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s
}

/// The frame and the first lane of the page's structure.
fn parts(s: &mut Session) -> (u32, u32) {
    let told = run(s, "swimlane.info", json!({}))["structures"][0].clone();
    let id = |value: &Value| u32::try_from(value.as_u64().unwrap()).unwrap();
    (id(&told["frame"]), id(&told["lanes"][0]["id"]))
}

fn pool() -> (Session, u32, u32, u32) {
    let mut s = session();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "shape.drop", json!({ "master": "bpmn.pool", "stencil": "bpmn", "page": page, "x": 5.5, "y": 4.25 }));
    let (frame, lane) = parts(&mut s);
    (s, page, frame, lane)
}

#[test]
fn the_item_of_a_lane_with_no_master_turns_its_row_over() {
    let (s, page, _, lane) = pool();
    let doc = s.document().unwrap();
    assert!(doc.shape(&require_shape(doc, page, lane).unwrap()).unwrap().master.is_none());
    let row = declared_row_of(doc, page, lane, "row_1").unwrap();
    assert!(matches!(row.behaviour, Behaviour::Toggle { cell: Local::Prop("BpmnMultiInstance") }), "{row:?}");
}

/// The item of the frame asks for the frame's Shape Data, for the rows the Shape Data window shows of it, in that order.
#[test]
fn the_item_of_the_frame_opens_the_shape_data_it_shows() {
    let (mut s, page, frame, _) = pool();
    let shown: Vec<String> = run(&mut s, "shapedata.list", json!({ "id": frame }))["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|field| field["row"].as_str().unwrap().to_owned())
        .collect();
    let Some(Dialog::ShapeData(asked)) = row_dialog(s.document().unwrap(), page, frame, "Row_1") else {
        panic!("the frame's item opens no Shape Data")
    };
    assert_eq!(asked, shown);
    let answer = run(&mut s, "shape.run_action", json!({ "id": frame, "row": "Row_1" }));
    assert_eq!((&answer["effect"], &answer["opens"]), (&json!("ask_shape_data"), &json!("ask_shape_data")), "{answer}");
    let item = run(&mut s, "shape.actions", json!({ "id": frame }))["items"][0].clone();
    assert_eq!((&item["label"], &item["enabled"], &item["at_bottom"]), (&json!("BPMN Attributes..."), &json!(true), &json!(true)), "{item}");
}

#[test]
fn a_cross_functional_flowchart_has_neither_item() {
    let mut s = session();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "swimlane.create", json!({ "lanes": 2 }));
    let (frame, lane) = parts(&mut s);
    for id in [frame, lane] {
        assert!(rows_of(s.document().unwrap(), page, id).is_empty());
        assert!(run(&mut s, "shape.actions", json!({ "id": id }))["items"].as_array().unwrap().is_empty());
    }
}

/// A row whose cell holds a formula of the file's own is the file's, for a lane as for an instance of a master.
#[test]
fn a_formula_of_the_files_own_keeps_the_row() {
    let (mut s, _, _, lane) = pool();
    run(&mut s, "sheet.set_cell", json!({ "id": lane, "cell": "Actions.Row_1.Action", "formula": "SETF(GETREF(User.RTL),1)" }));
    let answer = run(&mut s, "shape.run_action", json!({ "id": lane, "row": "Row_1" }));
    assert_eq!(answer["effect"], json!("set_cells"), "{answer}");
    let row = run(&mut s, "sheet.cell", json!({ "id": lane, "cell": "Prop.BpmnMultiInstance" }));
    assert!(matches!(row["value"].as_f64(), Some(0.0)) || row["value"] == json!(false), "{row}");
}

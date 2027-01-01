//! The Document Stencil while a master's window is in front.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, Key, NewDataSet};
use diacraft_engine::Session;
use diacraft_engine::test_support::{active_id, is_open, side_document, side_undo_steps};
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of};
use crate::master_window::master_window::members_of;
use crate::stencil::store::stencil_open::{Dir, open, stencil_bytes};
use crate::{blank_session, check_session, run};

fn page_shapes(s: &Session) -> usize {
    s.document().and_then(|d| d.page(1)).map_or(0, |p| p.shapes.len())
}

fn master_shapes(s: &Session, name: &str) -> usize {
    doc(s).masters.iter().find(|m| m.name.as_deref() == Some(name)).map_or(0, |m| m.shapes.len())
}

/// A drawing with the masters Rectangle and Ellipse, one shape of Rectangle on the page. → the session and the shape's id.
fn two_masters() -> (Session, u32) {
    let mut s = blank_session();
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0})));
    let ellipse = id_of(&run(&mut s, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 6.0, "y": 4.0})));
    run(&mut s, "shape.delete", json!({"ids": [ellipse]}));
    (s, rectangle)
}

fn with_rows(s: &mut Session) -> u32 {
    let new = NewDataSet {
        name: "rows".to_owned(),
        source: None,
        columns: vec![Column::new("Key", "_VisDM_Key")],
        rows: vec![vec![Some(Box::from("a"))], vec![Some(Box::from("b"))]],
        key: Key::RowOrder,
        time_refreshed: None,
    };
    s.edit("test: rows", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

#[test]
fn a_masters_window_lists_the_drawings_document_stencil() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    run(&mut s, "master.edit", json!({"master": "Rectangle"}));
    let listed = run(&mut s, "stencil.list", json!({"document": true}));
    let document = listed["stencils"].as_array().unwrap().iter().find(|st| st["id"] == "document").unwrap();
    let masters = document["masters"].as_array().unwrap();
    assert_eq!(masters.len(), 1, "{document}");
    assert_eq!(masters[0]["name"], "Rectangle");
    assert_eq!(check_session(&s), Ok(()));
}

/// The page of a master's window is page 1 of its own document, which a drawing whose first page was deleted does not have.
#[test]
fn a_masters_window_lists_the_document_stencil_of_a_drawing_without_a_page_1() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    run(&mut s, "page.add", json!({}));
    run(&mut s, "page.delete", json!({"id": 1}));
    assert!(doc(&s).page(1).is_none(), "the drawing has no page 1");
    run(&mut s, "master.edit", json!({"master": "Rectangle"}));
    for command in ["stencil.list", "stencil.quick"] {
        run(&mut s, command, json!({"page": 1}));
    }
    let listed = run(&mut s, "stencil.list", json!({"document": true, "page": 1}));
    let document = listed["stencils"].as_array().unwrap().iter().find(|st| st["id"] == "document").unwrap();
    assert_eq!(document["masters"].as_array().unwrap().len(), 1, "{document}");
    assert!(s.execute("stencil.list", &json!({"page": 77})).is_err(), "a page of neither is refused");
}

#[test]
fn a_master_dropped_from_the_document_stencil_in_a_masters_window_reaches_its_instances() {
    let (mut s, rectangle) = two_masters();
    run(&mut s, "master.edit", json!({"master": "Rectangle"}));
    let window_steps = side_undo_steps(&s, "master:1").unwrap();
    let made = id_of(&run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Ellipse", "page": 1, "x": 4.0, "y": 4.0})));
    assert_eq!(page_shapes(&s), 2, "the master window holds the dropped shape");
    assert_eq!(side_undo_steps(&s, "master:1"), Some(window_steps + 1));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(page_shapes(&s), 1, "undo in the window takes the drop away");
    run(&mut s, "edit.redo", json!({}));
    assert!(s.document().unwrap().page(1).unwrap().shapes.iter().any(|shape| shape.id == made));
    let drawing_steps = side_undo_steps(&s, "drawing").unwrap();
    run(&mut s, "master.close", json!({"update": true}));
    assert!(!is_open(&s, "master:1").unwrap());
    assert_eq!(active_id(&s), "drawing");
    assert_eq!(master_shapes(&s, "Rectangle"), 2, "the dropped shape is in the master");
    assert_eq!(members_of(doc(&s), 1, rectangle).len(), 2, "the instances show it");
    assert_eq!(side_undo_steps(&s, "drawing"), Some(drawing_steps + 1));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(master_shapes(&s, "Rectangle"), 1, "undo in the drawing takes the update back");
    assert!(members_of(doc(&s), 1, rectangle).is_empty());
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_batch_of_drops_from_the_document_stencil_in_a_masters_window_drops_them_all() {
    let (mut s, _) = two_masters();
    run(&mut s, "master.edit", json!({"master": "Rectangle"}));
    let steps = json!({"commands": [
        {"command": "shape.drop", "params": {"stencil": "document", "master": "Ellipse", "page": 1, "x": 3.0, "y": 4.0}},
        {"command": "shape.drop", "params": {"stencil": "document", "master": "Ellipse", "page": 1, "x": 5.0, "y": 4.0}},
    ]});
    run(&mut s, "command.batch", steps);
    assert_eq!(page_shapes(&s), 3, "two shapes were dropped beside the master's own");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn data_shapes_from_the_document_stencil_in_a_masters_window_drop_many() {
    let (mut s, _) = two_masters();
    let set = with_rows(&mut s);
    run(&mut s, "master.edit", json!({"master": "Rectangle"}));
    let answer = run(&mut s, "data.create_shapes", json!({"set": set, "rows": [1, 2], "stencil": "document", "master": "Ellipse", "page": 1}));
    assert_eq!(answer["ids"].as_array().map_or(0, Vec::len), 2, "{answer}");
    assert_eq!(page_shapes(&s), 3);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connectors_master_from_the_document_stencil_in_a_masters_window_joins_two_shapes_there() {
    let mut s = blank_session();
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 4.0})));
    let line = id_of(&run(&mut s, "shape.drop", json!({"master": "uml-class.association", "page": 1, "x": 5.0, "y": 6.0})));
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    let drawing_masters = doc(&s).masters.len();
    run(&mut s, "master.edit", json!({"master": "Rectangle"}));
    let first = s.document().unwrap().page(1).unwrap().shapes.iter().next().expect("the master's shape").id;
    let other = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4.0, 4.0], [5.0, 5.0]]})));
    let made = run(
        &mut s,
        "connector.add",
        json!({"from": {"id": first}, "to": {"id": other}, "page": 1, "context": "tool", "stencil": "document", "master": "Association"}),
    );
    assert_eq!(page_shapes(&s), 3, "the connector is in the master window: {made}");
    run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(master_shapes(&s, "Rectangle"), 3);
    assert_eq!(members_of(doc(&s), 1, rectangle).len(), 3);
    assert_eq!(doc(&s).masters.len(), drawing_masters, "no master of the window came into the drawing");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_master_dropped_into_its_own_window_is_refused_and_changes_nothing() {
    let (mut s, _) = two_masters();
    run(&mut s, "master.edit", json!({"master": "Rectangle"}));
    let window = s.document().cloned();
    let drawing = side_document(&s, "drawing").unwrap();
    let steps = side_undo_steps(&s, "master:1");
    let error = s
        .execute("shape.drop", &json!({"stencil": "document", "master": "Rectangle", "page": 1, "x": 4.0, "y": 4.0}))
        .expect_err("a master is refused in its own window");
    assert!(error.to_string().contains("is open in a master window"), "{error}");
    assert_eq!(s.document().cloned(), window, "the window is as it was");
    assert_eq!(side_document(&s, "drawing").unwrap(), drawing);
    assert_eq!(side_undo_steps(&s, "master:1"), steps);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn with_a_stencils_master_window_in_front_document_is_the_drawing() {
    let dir = Dir::new();
    let path = dir.write("shapes.vssx", &stencil_bytes());
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let id = open(&mut s, &path)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    run(&mut s, "master.edit", json!({"stencil": id, "master": "Process"}));
    assert_eq!(active_id(&s), "master:1");
    let listed = run(&mut s, "stencil.list", json!({"document": true}));
    let document = listed["stencils"].as_array().unwrap().iter().find(|st| st["id"] == "document").unwrap();
    let names: Vec<&str> = document["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Rectangle"], "{document}");
    let made = id_of(&run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Rectangle", "page": 1, "x": 4.0, "y": 4.0})));
    assert!(
        s.document().unwrap().page(1).unwrap().shapes.iter().any(|shape| shape.id == made),
        "the drawing's master came into the stencil's window"
    );
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_copy_of_a_document_master_in_a_masters_window_copies_the_drawings_master() {
    let (mut s, _) = two_masters();
    run(&mut s, "master.edit", json!({"master": "Rectangle"}));
    let before = page_shapes(&s);
    run(&mut s, "stencil.copy", json!({"masters": [{"master": "Ellipse", "stencil": "document"}]}));
    assert_eq!(page_shapes(&s), before, "the copy changes nothing");
    let pasted = run(&mut s, "edit.paste", json!({"page": 1}));
    assert_eq!(pasted["ids"].as_array().map_or(0, Vec::len), 1, "{pasted}");
    assert_eq!(page_shapes(&s), before + 1);
    assert_eq!(check_session(&s), Ok(()));
}

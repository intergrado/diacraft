use std::sync::Arc;

use diacraft_doc::{Connects, Owner, Shape};
use serde_json::{Value, json};

use super::super::stand::near;
use super::*;
use crate::Session;
use crate::draw::attached::attached_to;
use crate::draw::page_mut;
use crate::draw::route::P;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let told = run(s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y}));
    u32::try_from(told["id"].as_u64().unwrap()).unwrap()
}

/// A drawing of a task at (4, 5) and an event attached to its bottom side, 0.3 from its left end.
fn pair() -> (Document, u32, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let (task, event) = (drop_at(&mut s, "bpmn.task", 4.0, 5.0), drop_at(&mut s, "bpmn.intermediate-event", 1.0, 1.0));
    run(&mut s, "container.attach_edge", json!({"id": event, "container": task, "edge": "bottom", "along": 0.3}));
    (s.document().unwrap().clone(), task, event)
}

fn sheet_of(doc: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap())
}

fn pin(doc: &Document, id: u32) -> P {
    let (reader, sheet) = (Reader::new(doc), sheet_of(doc, id));
    (reader.number(&sheet, "PinX"), reader.number(&sheet, "PinY"))
}

/// Writes the pin of a shape as an edit does before it is settled.
fn put_at(doc: &mut Document, id: u32, to: P) {
    let sheet = sheet_of(doc, id);
    write_length(doc, &sheet, "PinX", to.0).unwrap();
    write_length(doc, &sheet, "PinY", to.1).unwrap();
}

#[test]
fn a_move_on_a_page_of_2000_shapes_reads_each_connect_row_once() {
    let (mut doc, task, event) = pair();
    let page = page_mut(&mut doc, 1).unwrap();
    let mut rows: Vec<Connect> = page.connects.iter().cloned().collect();
    for id in 10_000..12_000 {
        page.shapes.push(Arc::new(Shape::new(id)));
        rows.push(Connect { from_sheet: id, from_cell: Some(Arc::from("BeginX")), to_sheet: task, ..Connect::default() });
    }
    let read = rows.len();
    page.connects = Connects::from_vec(rows);
    let before = doc.clone();
    let was = pin(&doc, event);
    put_at(&mut doc, task, (5.0, 4.0));
    crate::tally::draw::reset();
    assert_eq!(follow_attached(&mut doc, &before, 1, &[task]).unwrap(), [event]);
    assert_eq!(crate::tally::draw::attached_rows_read(), read, "one pass over the rows");
    let now = pin(&doc, event);
    assert!(near(now, (was.0 + 1.0, was.1 - 1.0)), "{was:?}, then {now:?}");
}

#[test]
fn an_edit_of_neither_the_event_nor_its_activity_writes_nothing() {
    let (mut doc, ..) = pair();
    page_mut(&mut doc, 1).unwrap().shapes.push(Arc::new(Shape::new(900)));
    let before = doc.clone();
    for touched in [&[][..], &[900], &[901]] {
        assert!(follow_attached(&mut doc, &before, 1, touched).unwrap().is_empty(), "{touched:?}");
        assert_eq!(doc, before, "{touched:?}");
    }
}

#[test]
fn an_event_that_the_edit_took_as_far_as_its_activity_is_not_taken_farther() {
    let (mut doc, task, event) = pair();
    let before = doc.clone();
    let was = pin(&doc, event);
    put_at(&mut doc, task, (5.0, 5.5));
    put_at(&mut doc, event, (was.0 + 1.0, was.1 + 0.5));
    assert!(follow_attached(&mut doc, &before, 1, &[task, event]).unwrap().is_empty(), "nothing is left to move");
    assert_eq!(attached_to(&doc, 1, event).map(|at| at.activity), Some(task));
}

#[test]
fn an_event_the_edit_moved_off_the_outline_loses_its_record_and_stays_there() {
    let (mut doc, task, event) = pair();
    let before = doc.clone();
    put_at(&mut doc, event, (1.0, 1.0));
    assert!(follow_attached(&mut doc, &before, 1, &[event]).unwrap().is_empty());
    assert_eq!((attached_to(&doc, 1, event), pin(&doc, event)), (None, (1.0, 1.0)));
    assert!(record::of_event(&doc, 1, event).is_none(), "no record to {task} is left");
}

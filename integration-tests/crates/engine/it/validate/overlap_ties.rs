//! The shapes that lie over each other on purpose are no overlap: an event and the activity it is attached to, and a shape glued by its pin and the
//! shape it is glued to. The tie the drawing holds says so, and not the place. With them, the rule of loose connectors finds what it is for.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::connect::attached_events::Held;
use crate::draw::connect::attached_events::files::glue_the_handle;
use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::validate::check_diagram::{issues, square};
use crate::validate::overlap_groups::{group, named};
use crate::validate::overlap_parts::overlapping;
use crate::{blank_session, run};

const NONE: [u32; 0] = [];

#[test]
fn an_event_attached_to_a_task_is_no_overlap_and_a_detached_one_is() {
    let mut held = Held::new("bpmn.task", "bottom", 0.5);
    assert_eq!(overlapping(doc(&held.s)), NONE, "attached");
    held.run("bpmn.detach_event", json!({"id": held.event}));
    assert_eq!(overlapping(doc(&held.s)), named(&[held.activity, held.event]), "it stands where it did, with no tie");
}

/// An event of a file may be glued by its text handle and not by its pin.
#[test]
fn an_event_attached_by_its_text_handle_is_no_overlap() {
    let held = Held::new("bpmn.task", "bottom", 0.5);
    let mut drawing = doc(&held.s).clone();
    glue_the_handle(&mut drawing, held.event, held.activity, ["LOC(#)", "LOC(#)"]);
    assert_eq!(overlapping(&drawing), NONE);
}

#[test]
fn an_event_on_the_edge_of_an_expanded_sub_process_is_no_overlap() {
    let held = Held::new("bpmn.expanded-sub-process", "bottom", 0.5);
    assert_eq!(overlapping(doc(&held.s)), NONE);
}

/// A square of one inch whose pin is glued to the first connection point of `target`, as an off-page mark on the border of a shape is.
fn glued_square(s: &mut Session, target: u32) -> u32 {
    let id = square(s, 8.0, 1.0);
    let point = format!("LOCTOPAR(PNT(Sheet.{target}!Connections.X1,Sheet.{target}!Connections.Y1),Sheet.{target}!EventXFMod,EventXFMod)");
    for (cell, pick) in [("PinX", "PNTX"), ("PinY", "PNTY")] {
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": format!("{pick}({point})+0DL")}));
    }
    id
}

/// Gives `id` the place it has as plain numbers: it stands where it did and is glued to nothing.
fn unglue(s: &mut Session, id: u32) {
    for cell in ["PinX", "PinY"] {
        let value = num(doc(s), id, cell);
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": format!("{value} in")}));
    }
}

#[test]
fn a_shape_glued_by_its_pin_to_a_point_of_another_is_no_overlap_with_it() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 4.0, 5.0);
    let mark = glued_square(&mut s, task);
    assert_eq!(overlapping(doc(&s)), NONE, "glued");
    unglue(&mut s, mark);
    assert_eq!(overlapping(doc(&s)), named(&[task, mark]), "where it was, with no tie");
}

#[test]
fn a_shape_glued_to_a_point_of_a_member_of_a_group_is_no_overlap_with_the_group() {
    let mut s = blank_session();
    let member = square(&mut s, 3.0, 4.0);
    let other = square(&mut s, 5.0, 4.0);
    let made = group(&mut s, &[member, other]);
    let mark = glued_square(&mut s, member);
    assert_eq!(overlapping(doc(&s)), NONE, "glued");
    unglue(&mut s, mark);
    assert_eq!(overlapping(doc(&s)), named(&[made, mark]), "where it was, with no tie");
}

/// The names of the rules of the DiaCraft Rule Set that raise an issue on the drawing of `s`, each with its shape.
fn raised(s: &mut Session) -> Vec<(String, u64)> {
    run(s, "process.import_rules", json!({"from": "diacraft"}));
    run(s, "process.check_diagram", json!({}));
    issues(s, false).iter().map(|i| (i["name_u"].as_str().unwrap().to_owned(), i["shape"].as_u64().unwrap())).collect()
}

#[test]
fn a_connector_that_is_not_glued_at_both_ends_is_a_loose_connector() {
    let mut s = blank_session();
    let shape = square(&mut s, 1.0, 1.0);
    let made = run(&mut s, "connector.add", json!({"from": {"id": shape}, "to": {"x": 5.0, "y": 1.5}}));
    let connector = made["id"].as_u64().unwrap();
    assert_eq!(raised(&mut s), [("LooseConnector".to_owned(), connector)]);
}

#[test]
fn a_connector_that_is_glued_at_both_ends_is_no_loose_connector() {
    let mut s = blank_session();
    let ends = [square(&mut s, 1.0, 1.0), square(&mut s, 5.0, 1.0)];
    run(&mut s, "connector.add", json!({"from": {"id": ends[0]}, "to": {"id": ends[1]}}));
    assert!(raised(&mut s).is_empty());
}

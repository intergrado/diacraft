//! The Interaction style radios of the Behavior dialog: which shape may be made a line or a box, what a mixed selection
//! shows, and that OK makes the shape over in one step with the other boxes.

use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use super::double_click::{dialog, doc, drawing, live, next_undo, ok, open, open_on, plain_box, select, steps};
use crate::support::{Rest, Window, press, run_command};

/// The cells a shape holds of its own that make it a line.
fn is_line(w: &Window, id: u32) -> bool {
    let d = doc(w);
    let shape = d.shape(&d.find_shape(diacraft_doc::Owner::Page(1), id).unwrap()).unwrap();
    shape.sheet.cells.get("BeginX").is_some()
}

fn corners(w: &Window, id: u32) -> [(f64, f64); 4] {
    shape_corners(doc(w), 1, id).unwrap()
}

fn same(a: [(f64, f64); 4], b: [(f64, f64); 4]) -> bool {
    a.iter().zip(b.iter()).all(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1) < 1.0e-6)
}

#[test]
fn a_box_made_a_line_in_the_dialog_is_one_step_with_the_other_boxes_and_looks_the_same() {
    let (mut w, _, _, _, d) = drawing();
    let (before, count) = (corners(&w, d), steps(&w));
    open_on(&mut w, &[d], "behavior");
    assert_eq!(dialog(&w)["choices"]["interaction"], json!("box"));
    assert!(live(&w, "behavior.line") && live(&w, "behavior.shape"));
    press(&mut w, "behavior.line");
    press(&mut w, "behavior.box.non_printing");
    ok(&mut w);
    assert!(is_line(&w, d), "it is a line");
    assert!(same(corners(&w, d), before), "and drawn as it was");
    assert_eq!((steps(&w), next_undo(&w).as_deref()), (count + 1, Some("Behavior Properties")));
    open_on(&mut w, &[d], "behavior");
    assert_eq!(dialog(&w)["choices"]["interaction"], json!("line"));
    ok(&mut w);
    assert_eq!(steps(&w), count + 1, "OK with nothing changed is no step");
    open_on(&mut w, &[d], "behavior");
    press(&mut w, "behavior.shape");
    ok(&mut w);
    assert!(!is_line(&w, d));
    assert!(same(corners(&w, d), before), "there and back gives the same picture");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_connector_has_both_choices_gray_with_line_marked() {
    let (mut w, _, _, c, _) = drawing();
    open_on(&mut w, &[c], "behavior");
    assert!(!live(&w, "behavior.line") && !live(&w, "behavior.shape"));
    assert_eq!(dialog(&w)["choices"]["interaction"], json!("line"));
    press(&mut w, "behavior.cancel");
}

#[test]
fn a_line_and_a_box_selected_show_neither_and_ok_leaves_both() {
    let (mut w, _, _, _, d) = drawing();
    let other = plain_box(&mut w, 8.0, 2.0);
    run_command(&mut w, "shape.set_behavior", json!({"ids": [other], "interaction": "line"}));
    let count = steps(&w);
    select(&mut w, &[d, other]);
    open(&mut w);
    assert_eq!(dialog(&w)["choices"]["interaction"], Json::Null);
    assert!(live(&w, "behavior.line"));
    ok(&mut w);
    assert_eq!(steps(&w), count);
    select(&mut w, &[d, other]);
    open(&mut w);
    press(&mut w, "behavior.shape");
    ok(&mut w);
    assert!(!is_line(&w, d) && !is_line(&w, other), "each made a box about itself");
    assert_eq!(steps(&w), count + 1);
}

/// A `GUARD` grays Line for a box and says nothing against Box; a stencil's line may become a box.
#[test]
fn a_guard_grays_line_alone_for_a_box_and_a_wall_may_become_a_box() {
    let (mut w, _, _, _, d) = drawing();
    run_command(&mut w, "sheet.set_cell", json!({"id": d, "cell": "Width", "formula": "GUARD(1.5 in)"}));
    open_on(&mut w, &[d], "behavior");
    assert!(!live(&w, "behavior.line") && live(&w, "behavior.shape"));
    assert_eq!(dialog(&w)["choices"]["interaction"], json!("box"));
    press(&mut w, "behavior.cancel");
    let made = w.state_mut().execute("shape.drop", &json!({"master": "walls-shell-structure.wall", "page": 1, "x": 4.0, "y": 8.0})).unwrap();
    w.rest();
    let wall = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let count = steps(&w);
    open_on(&mut w, &[wall], "behavior");
    assert!(live(&w, "behavior.line") && live(&w, "behavior.shape"));
    assert_eq!(dialog(&w)["choices"]["interaction"], json!("line"));
    press(&mut w, "behavior.shape");
    ok(&mut w);
    assert_eq!(steps(&w), count + 1);
    open_on(&mut w, &[wall], "behavior");
    assert_eq!(dialog(&w)["choices"]["interaction"], json!("box"));
    press(&mut w, "behavior.cancel");
    assert_eq!(w.state().ui_panics(), 0);
}

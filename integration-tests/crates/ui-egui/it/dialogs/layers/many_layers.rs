//! The layer dialogs on a page with more layers than a batch takes commands (256): OK sends one command, so all the changes are made in one undo
//! step.

use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, shape_ids};
use crate::support::{Rest, Window, press, run_command};

/// More than the 256 commands a batch holds.
const MANY: usize = 300;

/// A window on a drawing with one rectangle, selected, and `count` layers named `L000` on.
fn with_layers(count: usize) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    for n in 0..count {
        w.state_mut().execute("layer.add", &json!({"name": format!("L{n:03}")})).unwrap();
    }
    w.rest();
    w
}

fn layers(w: &mut Window) -> Vec<Value> {
    w.state_mut().execute("layer.list", &json!({})).unwrap()["layers"].as_array().unwrap().clone()
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().unwrap().next_undo_label().map(str::to_owned)
}

#[test]
fn ok_hides_three_hundred_layers_in_one_undo_step() {
    let mut w = with_layers(MANY);
    let before = undo_len(&w);
    run_command(&mut w, "window.layerProperties", json!({}));
    for at in 0..MANY {
        w.state_mut().set_layer_draft_box(at, "visible", false);
    }
    press(&mut w, "layers.ok");
    w.rest();
    assert!(!w.state().layer_properties_open(), "OK closes the dialog: {:?}", w.state().layers_dialog_error());
    assert!(layers(&mut w).iter().all(|l| l["visible"] == false), "every layer is hidden");
    assert_eq!(undo_len(&w), before + 1, "the whole dialog is one undo step");
    assert_eq!(undo_label(&w).as_deref(), Some("Layer Properties"));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(layers(&mut w).iter().all(|l| l["visible"] == true), "one Undo shows them all");
}

#[test]
fn ok_removes_three_hundred_layers_in_one_undo_step() {
    let mut w = with_layers(MANY);
    let before = undo_len(&w);
    run_command(&mut w, "window.layerProperties", json!({}));
    // The row that follows a removed one takes its place at the top, so the first row is always the one to press.
    for _ in 0..MANY {
        press(&mut w, "layers.row.0.name");
        press(&mut w, "layers.remove");
    }
    assert!(w.state().layer_properties_names().is_empty());
    press(&mut w, "layers.ok");
    w.rest();
    assert!(!w.state().layer_properties_open(), "OK closes the dialog: {:?}", w.state().layers_dialog_error());
    assert!(layers(&mut w).is_empty());
    assert_eq!(undo_len(&w), before + 1);
}

#[test]
fn a_refusal_at_the_last_of_three_hundred_changes_nothing_and_is_said_in_the_dialog() {
    let mut w = with_layers(MANY);
    run_command(&mut w, "window.layerProperties", json!({}));
    for at in 0..MANY {
        w.state_mut().set_layer_draft_box(at, "visible", false);
    }
    // The last layer is locked while the dialog is open, so the draft that makes it active is refused at its last change.
    w.state_mut().set_layer_draft_box(MANY - 1, "active", true);
    run_command(&mut w, "layer.set", json!({"layer": "L299", "lock": true}));
    let before = undo_len(&w);
    press(&mut w, "layers.ok");
    w.rest();
    assert!(w.state().layer_properties_open(), "the dialog stays open");
    let error = w.state().layers_dialog_error().unwrap_or_default().to_owned();
    assert!(error.contains("locked"), "the refusal is said in the dialog: {error}");
    assert!(layers(&mut w).iter().all(|l| l["visible"] == true), "no layer changed");
    assert_eq!(undo_len(&w), before);
}

#[test]
fn assign_to_layer_makes_three_hundred_layers_and_puts_the_shape_on_them_in_one_undo_step() {
    let mut w = with_layers(1);
    let before = undo_len(&w);
    run_command(&mut w, "window.assignLayer", json!({}));
    let names: Vec<String> = (0..MANY).map(|n| format!("New{n:03}")).collect();
    w.state_mut().add_layers_in_assign_draft(&names);
    assert_eq!(w.state().assign_layer_boxes().len(), MANY + 1);
    press(&mut w, "assign.ok");
    w.rest();
    assert!(!w.state().assign_layer_open(), "OK closes the dialog: {:?}", w.state().layers_dialog_error());
    let made = layers(&mut w);
    assert_eq!(made.len(), MANY + 1);
    assert_eq!(made.iter().filter(|l| l["shapes"] == 1).count(), MANY, "the shape is on each new layer");
    assert_eq!(undo_len(&w), before + 1);
    assert_eq!(undo_label(&w).as_deref(), Some("Assign to layer"));
}

//! The Document Stencil beside a master's window: its tiles and a drag into the window.

use serde_json::json;

use super::{SIZE, a_box, edit, with_box};
use crate::edit::text::editing::drag_tile_to;
use crate::support::{Rest, Window, drawing_window, run_command};

fn drop_shape(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    let answer = w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn shapes_on_view(w: &Window) -> usize {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.len()
}

#[test]
fn the_document_stencils_tile_is_drawn_while_a_masters_window_is_in_front() {
    let (mut w, master) = with_box();
    edit(&mut w, master);
    run_command(&mut w, "window.documentStencil", json!({"shown": true}));
    run_command(&mut w, "window.stencil", json!({"stencil": "document"}));
    assert_eq!(w.state().tile_art(Some("document"), &master.to_string()), Some("outline"), "the tile is drawn from the drawing's master");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_document_stencil_tile_dragged_into_a_masters_window_makes_a_shape_there() {
    let mut w = drawing_window(SIZE);
    let master = a_box(&mut w);
    let ellipse = drop_shape(&mut w, "ellipse", 6.0, 3.0);
    run_command(&mut w, "shape.delete", json!({"ids": [ellipse]}));
    edit(&mut w, master);
    run_command(&mut w, "window.documentStencil", json!({"shown": true}));
    run_command(&mut w, "window.stencil", json!({"stencil": "document"}));
    let before = shapes_on_view(&w);
    let middle = w.state().canvas_middle().expect("the drawing area");
    let (x, y) = w.state().page_point_at(middle).expect("the page under its middle");
    drag_tile_to(&mut w, "Ellipse", x, y);
    assert_eq!(shapes_on_view(&w), before + 1, "the drop made a shape in the window: {:?}", w.state().notice());
    run_command(&mut w, "master.close", json!({"update": true}));
    let doc = w.state().session().drawing_document().unwrap();
    let box_master = doc.masters.iter().find(|m| m.name.as_deref() == Some("Box")).expect("the master Box");
    assert_eq!(box_master.shapes.len(), 2, "the dropped master's shape is in Box");
    let instance = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.master == Some(box_master.id)).expect("an instance of Box");
    assert_eq!(instance.children.len(), 2, "the instances show it");
    assert_eq!(w.state().ui_panics(), 0);
}

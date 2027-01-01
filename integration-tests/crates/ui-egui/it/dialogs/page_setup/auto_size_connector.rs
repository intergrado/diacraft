//! A connector's end dragged past the page's left edge with Auto Size on: the page grows, and the view follows the drawing the engine carried.

use serde_json::{Value, json};

use crate::edit::guides::guides::{page_id, press_and_drag};
use crate::edit::text::editing::{at, edit_window, frame_of};
use crate::support::{Rest, Window, button, run_command};

fn setup(w: &mut Window) -> Value {
    w.state_mut().execute("page.setup", &json!({})).unwrap()
}

#[test]
fn a_connectors_end_dragged_past_the_edge_grows_the_page_and_the_view_follows() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "view.zoom", json!({"percent": 60}));
    run_command(&mut w, "page.auto_size", json!({"on": true}));
    let page = page_id(&w);
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 7.0, "y": 3.0})).unwrap();
    let rectangle = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let answer = w.state_mut().execute("connector.add", &json!({"page": page, "from": {"x": 3.0, "y": 6.0}, "to": {"x": 5.0, "y": 6.0}})).unwrap();
    let wire = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    w.rest();
    run_command(&mut w, "edit.select", json!({"ids": [wire]}));
    let width = setup(&mut w)["width"].as_f64().unwrap();
    let middle = |w: &Window| {
        let (x, y, width, height) = frame_of(w, rectangle);
        (x + width / 2.0, y + height / 2.0)
    };
    let (cx, cy) = middle(&w);
    let on_screen = at(&w, cx, cy);
    let from = w.state().connector_end_point(wire, false).expect("the connector has ends");
    let to = at(&w, -0.5, 6.0);
    press_and_drag(&mut w, from, to);
    button(&mut w, to, false);
    w.rest();
    assert!(setup(&mut w)["width"].as_f64().unwrap() > width + 1.0, "the end passed the left edge: {}", setup(&mut w)["width"]);
    let (nx, ny) = middle(&w);
    assert!(nx > cx + 1.0, "the engine carried the rectangle: {nx} against {cx}");
    let after = at(&w, nx, ny);
    assert!((after - on_screen).length() < 1.5, "and the view followed: {on_screen:?} then {after:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

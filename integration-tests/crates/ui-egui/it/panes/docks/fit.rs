//! AutoFit: a floating Size & Position or Shape Data window is as high as its rows and follows them. A person who sizes it by hand turns it off.

use egui::{Rect, vec2};
use serde_json::{Value, json};

use super::{SIZE, click_on, close_to, docked_at, drag_line, drawn, open, rect_of, refused, state};
use crate::edit::text::editing::{drag_tile_to, edit_window, shape_ids};
use crate::support::{Window, elements_named, run_command, scroll_bars};

fn float(w: &mut Window, pane: &str) -> Rect {
    run_command(w, "window.paneFloat", json!({"pane": pane, "floating": true}));
    rect_of(w, &format!("pane.{pane}"))
}

fn fits(w: &Window) -> Value {
    state(w, "paneAutoFit")
}

/// It is on at first for Size & Position. Docked it changes nothing, and floating the pane ends under its last row, with no scroll bar.
#[test]
fn size_and_position_floats_as_high_as_its_rows() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    open(&mut w, "size_position");
    assert_eq!(fits(&w), json!(["size_position"]));
    let docked = rect_of(&w, "pane.size_position");
    let pane = float(&mut w, "size_position");
    assert!(pane.height() < docked.height() - 100.0 && close_to(pane.width(), docked.width()), "{pane:?} after {docked:?}");
    let rows = elements_named(&w, "pane.size.");
    let last = rows.iter().map(|(_, rect, _)| rect.bottom()).fold(0.0, f32::max);
    assert!(last <= pane.bottom() && pane.bottom() - last < 60.0, "the last row at {last}, the pane {pane:?}");
    assert!(scroll_bars(&w, pane).is_empty());
    // The rows change with the selection: a line has others.
    let line = w.state_mut().execute("connector.add", &json!({"page": 1, "from": {"x": 1.0, "y": 1.0}, "to": {"x": 3.0, "y": 2.0}})).unwrap();
    let line = u32::try_from(line["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[line]);
    crate::support::Rest::rest(&mut w);
    let of_a_line = rect_of(&w, "pane.size_position");
    assert!((of_a_line.min - pane.min).length() < 1.0 && close_to(of_a_line.width(), pane.width()));
    assert!((of_a_line.height() - pane.height()).abs() > 4.0, "it follows the rows: {pane:?} {of_a_line:?}");
    w.state_mut().select(&[]);
    crate::support::Rest::rest(&mut w);
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": false}));
    assert_eq!(rect_of(&w, "pane.size_position"), docked, "docked it is what it was");
    assert_eq!(w.state().ui_panics(), 0);
}

/// An edge that changes the height turns it off, and one that changes the width does not. A command that gives a height turns it off too.
#[test]
fn a_height_given_by_hand_turns_it_off() {
    let mut w = docked_at("right");
    let pane = float(&mut w, "size_position");
    drag_line(&mut w, pane.right_center() - vec2(2.0, 0.0), vec2(60.0, 0.0));
    let wide = rect_of(&w, "pane.size_position");
    assert!(close_to(wide.width(), pane.width() + 60.0));
    assert_eq!(fits(&w), json!(["size_position"]), "the width is the person's");
    drag_line(&mut w, wide.center_bottom() - vec2(0.0, 2.0), vec2(0.0, 80.0));
    let high = rect_of(&w, "pane.size_position");
    assert!(close_to(high.height(), wide.height() + 80.0), "{wide:?} {high:?}");
    assert_eq!(fits(&w), json!([]));
    run_command(&mut w, "window.paneAutoFit", json!({"pane": "size_position"}));
    assert!(close_to(rect_of(&w, "pane.size_position").height(), wide.height()), "on again it is as high as its rows");
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true, "height": 420}));
    assert!(close_to(rect_of(&w, "pane.size_position").height(), 420.0));
    assert_eq!(fits(&w), json!([]));
}

/// The row stands after AutoHide in the menu of the two panes, with a check mark, and in no other menu. Shape Data has it off at first, and grows with its fields.
#[test]
fn the_row_of_the_menu_turns_it_on_for_shape_data() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let field = |label: &str| json!({"label": label, "value": "1"});
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [field("One")]}));
    open(&mut w, "shape_data");
    let high = float(&mut w, "shape_data").height();
    click_on(&mut w, "pane.shape_data.menu");
    let row = |w: &Window, name: &str| rect_of(w, &format!("pane.menu.{name}")).top();
    assert!(row(&w, "autohide") < row(&w, "autofit") && row(&w, "autofit") < row(&w, "link"));
    click_on(&mut w, "pane.menu.autofit");
    assert!(state(&w, "paneAutoFit").as_array().unwrap().contains(&json!("shape_data")));
    let one = rect_of(&w, "pane.shape_data").height();
    assert!(one < high, "as high as one field: {one} of {high}");
    let many: Vec<Value> = ["One", "Two", "Three", "Four", "Five", "Six"].map(field).to_vec();
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": many}));
    assert!(rect_of(&w, "pane.shape_data").height() > one + 60.0, "it grows with its fields");
    open(&mut w, "pan_zoom");
    click_on(&mut w, "pane.pan_zoom.menu");
    assert!(drawn(&w, "pane.menu.autohide") && !drawn(&w, "pane.menu.autofit"));
    let said = refused(&mut w, "window.paneAutoFit", json!({"pane": "pan_zoom"}));
    assert!(said.contains("has no AutoFit"), "{said}");
}

//! The ShapeSheet windows with a master in front: a sheet stays with its document, where a shape of the master and one of the page may have one `ID`.

use egui::Key;
use serde_json::{Value, json};

use super::{edit, with_box};
use crate::drawings::strip::{show, state};
use crate::edit::text::editing::{key, type_text};
use crate::support::{Window, run_command};

fn sheet(w: &Window) -> Value {
    state(w)["sheet"].clone()
}

/// The shape on the page of the document in front.
fn first_shape(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id
}

/// Draws rectangles in the drawing until one has the `ID` that the master's shape has. → that `ID`.
fn one_id_in_both(w: &mut Window, master: u32) -> u32 {
    edit(w, master);
    let inner = first_shape(w);
    show(w, 1);
    let has_it = |w: &Window| w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().any(|shape| shape.id == inner);
    for _ in 0..64 {
        if has_it(w) {
            return inner;
        }
        run_command(w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}));
    }
    panic!("no shape of the drawing took the ID {inner} of the master's shape");
}

/// The sheet of the drawing's shape is not on the screen while a master with a shape of that `ID` is in front, and is as it was left when the drawing is.
#[test]
fn a_sheet_of_the_drawing_shows_no_shape_of_the_master() {
    let (mut w, master) = with_box();
    let id = one_id_in_both(&mut w, master);
    run_command(&mut w, "window.shapesheet", json!({"of": "shape", "id": id, "page": 1}));
    let of_the_drawing = sheet(&w)["tabs"].clone();
    assert_eq!(of_the_drawing.as_array().unwrap().len(), 1);
    show(&mut w, 2);
    assert_eq!((&sheet(&w)["open"], sheet(&w)["tabs"].as_array().unwrap().len()), (&json!(false), 0));
    run_command(&mut w, "window.shapesheet", json!({"of": "shape", "id": id, "page": 1}));
    run_command(&mut w, "window.shapesheet", json!({"of": "page"}));
    assert_eq!(sheet(&w)["tabs"].as_array().unwrap().len(), 2, "the master has sheets of its own");
    show(&mut w, 1);
    assert_eq!(sheet(&w)["tabs"], of_the_drawing);
    show(&mut w, 2);
    assert_eq!((sheet(&w)["tabs"].as_array().unwrap().len(), &sheet(&w)["active"]), (2, &json!(1)), "and they are open again");
    run_command(&mut w, "master.close", json!({"update": false}));
    assert_eq!(sheet(&w)["tabs"], of_the_drawing);
}

/// A formula typed in the master's sheet goes to the master's shape.
#[test]
fn a_formula_goes_to_the_shape_of_the_sheets_own_document() {
    let (mut w, master) = with_box();
    let id = one_id_in_both(&mut w, master);
    let width = |w: &mut Window| w.state_mut().execute("sheet.cell", &json!({"id": id, "page": 1, "cell": "Width"})).unwrap()["shown"].clone();
    let before = width(&mut w);
    show(&mut w, 2);
    run_command(&mut w, "window.shapesheet", json!({"of": "shape", "id": id, "page": 1}));
    run_command(&mut w, "window.sheetSelect", json!({"cell": "Width"}));
    type_text(&mut w, "=2.5 in");
    key(&mut w, Key::Enter, egui::Modifiers::NONE);
    let changed = width(&mut w);
    assert!(changed.as_str().unwrap().contains("2.5"), "{changed}");
    show(&mut w, 1);
    assert_eq!(width(&mut w), before);
}

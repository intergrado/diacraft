//! The label of an arrow stays where the file puts it, by its arrow's end, when the arrow is moved or an end of it is dragged.
use crate::{run, support::native_common::Dir};
use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::{Value, json};

/// An arrow with two bends on a slant, its last point saved twice as a click that ends an arrow saves it, and its label 40 pixels past the end and 12 to the left.
fn scene() -> (Vec<u8>, (f64, f64)) {
    let points = [(0., 0.), (100., -30.), (137., 91.), (137., 91.)];
    let (end, from) = (points[3], points[1]);
    let (dx, dy) = (end.0 - from.0, end.1 - from.1);
    let len = f64::hypot(dx, dy);
    let (ux, uy) = (dx / len, dy / len);
    let middle = (end.0 + ux * 40. + uy * 12., end.1 + uy * 40. - ux * 12.);
    let mut arrow = rect("owner", 100., 100., 137., 121.);
    arrow["type"] = json!("arrow");
    arrow["points"] = Value::Array(points.iter().map(|p| json!([p.0, p.1])).collect());
    let mut label = rect("label", 100. + middle.0 - 20., 100. + middle.1 - 12., 40., 24.);
    label["type"] = json!("text");
    label["text"] = json!("past");
    label["containerId"] = json!("owner");
    (encoded(&[label, arrow]), middle)
}

fn number(doc: &Document, shape: u32, name: &str) -> f64 {
    let sheet = &doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == shape).unwrap().sheet;
    sheet.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap()
}

/// The label's middle from the arrow's end, along and across the last leg of the arrow's path.
fn beside_end(s: &Session, leg_from: (f64, f64)) -> (f64, f64) {
    let doc = s.document().unwrap();
    let (ex, ey) = (number(doc, 2, "EndX"), number(doc, 2, "EndY"));
    let (ux, uy) =
        ((ex - leg_from.0) / f64::hypot(ex - leg_from.0, ey - leg_from.1), (ey - leg_from.1) / f64::hypot(ex - leg_from.0, ey - leg_from.1));
    let (dx, dy) = (number(doc, 1, "PinX") - ex, number(doc, 1, "PinY") - ey);
    (dx * ux + dy * uy, dy * ux - dx * uy)
}

/// The page place of the point of the arrow's path `at`, from its geometry rows.
fn corner(s: &Session, at: usize) -> (f64, f64) {
    let doc = s.document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 2).unwrap();
    let geometry = shape.sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap();
    let cell = |name: &str| geometry.rows.get(at).unwrap().cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap();
    let (x, y) = (cell("X"), cell("Y"));
    let (sin, cos) = number(doc, 2, "Angle").sin_cos();
    (number(doc, 2, "BeginX") + x * cos - y * sin, number(doc, 2, "BeginY") + x * sin + y * cos)
}

/// Where the leg that ends the arrow's path begins: the last corner that is not one with the end.
fn leg_from(s: &Session) -> (f64, f64) {
    let doc = s.document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 2).unwrap();
    let rows = shape.sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap().rows.len();
    let (ex, ey) = (number(doc, 2, "EndX"), number(doc, 2, "EndY"));
    (0..rows).rev().map(|at| corner(s, at)).find(|p| f64::hypot(p.0 - ex, p.1 - ey) > 0.01).unwrap()
}

#[test]
fn the_label_of_an_arrow_keeps_its_place_by_the_end_when_the_arrow_moves_and_when_its_end_is_dragged() {
    let dir = Dir::new();
    let (bytes, middle) = scene();
    let path = dir.write("past.excalidraw", &bytes);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path":path}));
    // Where the file puts the middle of the label, from the arrow's begin: the first point, one inch to 96 pixels, y up.
    let (bx, by) = (number(s.document().unwrap(), 2, "BeginX"), number(s.document().unwrap(), 2, "BeginY"));
    let pin = (number(s.document().unwrap(), 1, "PinX"), number(s.document().unwrap(), 1, "PinY"));
    assert!((pin.0 - bx - middle.0 / 96.).abs() < 0.01 && (pin.1 - by + middle.1 / 96.).abs() < 0.01, "at the open: {pin:?}");
    let opened = beside_end(&s, leg_from(&s));
    assert!((opened.0 - 40. / 96.).abs() < 0.01 && (opened.1 - 12. / 96.).abs() < 0.01, "beside the end at the open: {opened:?}");
    run(&mut s, "shape.move", json!({"ids":[2],"dx":1.5,"dy":-0.75}));
    let moved = beside_end(&s, leg_from(&s));
    assert!((moved.0 - opened.0).abs() < 0.01 && (moved.1 - opened.1).abs() < 0.01, "after a move: {moved:?}, before {opened:?}");
    let (ex, ey) = (number(s.document().unwrap(), 2, "EndX"), number(s.document().unwrap(), 2, "EndY"));
    run(&mut s, "connector.reconnect", json!({"id":2,"end":"end","target":{"x":ex + 1.25,"y":ey - 0.5}}));
    let dragged = beside_end(&s, leg_from(&s));
    assert!((dragged.0 - opened.0).abs() < 0.01 && (dragged.1 - opened.1).abs() < 0.01, "after the end is dragged: {dragged:?}, before {opened:?}");
}

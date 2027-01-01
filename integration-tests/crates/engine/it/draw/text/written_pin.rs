//! A connector's label whose pin a person writes in the ShapeSheet stands where the pin says, as after a drag to that place (`docs/commands/connectors.md` "The label").

use diacraft_doc::{CellAddr, Document, Lookup, Owner, RowKey, Value};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run};

const PLACE: [&str; 2] = ["DiaCraftTextFraction", "DiaCraftTextLeft"];

/// Boxes A at (3, 4) and B at (9, 6), joined from A's top point to B's left point by a right-angle connector that says "Label". → (session, B, connector)
fn bent() -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 6.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 0}, "to": {"id": b, "point": 1}})));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    (s, b, c)
}

/// The middle of the label on the page.
fn pin(s: &mut Session, id: u32) -> (f64, f64) {
    let block = run(s, "text.block", json!({"id": id}));
    (block["pin"][0].as_f64().unwrap(), block["pin"][1].as_f64().unwrap())
}

fn number(d: &Document, id: u32, addr: &CellAddr) -> Option<f64> {
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    match shape.sheet.lookup(addr) {
        Lookup::Found(cell) => cell.value.as_ref().and_then(Value::number),
        _ => None,
    }
}

fn place(d: &Document, id: u32) -> [Option<f64>; 2] {
    PLACE.map(|row| number(d, id, &CellAddr::in_row("User", None, RowKey::name(row), "Value")))
}

#[track_caller]
fn assert_near(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!((got.0 - want.0).hypot(got.1 - want.1) < 1.0e-6, "{what}: {got:?}, want {want:?}");
}

/// A session of [`bent`] whose label was dragged to (4, 6.5), and the two cells of its pin as formulas.
fn dragged() -> (Session, u32, u32, [String; 2]) {
    let (mut s, b, c) = bent();
    let from = pin(&mut s, c);
    run(&mut s, "text.block_move", json!({"id": c, "dx": 4.0 - from.0, "dy": 6.5 - from.1}));
    let cells = ["TxtPinX", "TxtPinY"].map(|name| format!("{} in", number(doc(&s), c, &CellAddr::direct(name)).unwrap()));
    (s, b, c, cells)
}

#[test]
fn a_pin_written_in_two_cells_puts_the_label_where_a_drag_to_that_place_does() {
    let (mut by_hand, b, c, [x, y]) = dragged();
    let (mut written, b2, c2) = bent();
    run(&mut written, "sheet.set_cells", json!({"id": c2, "writes": [{"cell": "TxtPinX", "formula": x}, {"cell": "TxtPinY", "formula": y}]}));
    assert_near(pin(&mut written, c2), (4.0, 6.5), "the label is where the cells say");
    let (want, got) = (place(doc(&by_hand), c), place(doc(&written), c2));
    assert!(want.iter().zip(&got).all(|(want, got)| (want.unwrap() - got.unwrap()).abs() < 1.0e-6), "{want:?} {got:?}");
    // The next route carries both labels to the same place.
    for (s, target) in [(&mut by_hand, b), (&mut written, b2)] {
        run(s, "shape.move", json!({"ids": [target], "dx": 0.0, "dy": 1.0}));
    }
    let moved = pin(&mut by_hand, c);
    assert!((moved.1 - 6.5).abs() > 0.1, "the label goes with its line: {moved:?}");
    assert_near(pin(&mut written, c2), moved, "after the move of the shape");
    assert_eq!(check_session(&written), Ok(()));
}

#[test]
fn one_pin_cell_written_moves_the_label_and_an_undo_brings_it_back() {
    let (mut s, _, c) = bent();
    let was = pin(&mut s, c);
    let before = place(doc(&s), c);
    let x = number(doc(&s), c, &CellAddr::direct("TxtPinX")).unwrap();
    run(&mut s, "sheet.set_cell", json!({"id": c, "cell": "TxtPinX", "formula": format!("{} in", x - 0.5)}));
    let put = pin(&mut s, c);
    assert!(((put.0 - was.0).hypot(put.1 - was.1) - 0.5).abs() < 1.0e-6, "{was:?} {put:?}");
    run(&mut s, "edit.undo", json!({}));
    assert_near(pin(&mut s, c), was, "after the undo");
    assert_eq!(place(doc(&s), c), before);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_pin_with_a_formula_of_its_own_keeps_it_and_records_no_place() {
    let formula = |s: &Session, c: u32| {
        let d = doc(s);
        d.shape(&d.find_shape(Owner::Page(1), c).unwrap()).unwrap().sheet.cell("TxtPinX").and_then(|cell| cell.formula.text().map(str::to_owned))
    };
    let (mut s, b, c) = bent();
    run(&mut s, "sheet.set_cell", json!({"id": c, "cell": "TxtPinX", "formula": "Width*0.25"}));
    // The middle of the line is what any route records of a text that has no place yet. The place that the formula gives is not recorded.
    assert_eq!(place(doc(&s), c), [Some(0.5), Some(0.0)]);
    assert_eq!(formula(&s, c).as_deref(), Some("Width*0.25"));
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": 1.0}));
    assert_eq!(formula(&s, c).as_deref(), Some("Width*0.25"), "the next route leaves the formula in its cell");
    assert_eq!(check_session(&s), Ok(()));
}

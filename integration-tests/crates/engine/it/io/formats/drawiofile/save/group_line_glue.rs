//! A connector glued to a point of a one-dimensional group that is written as a group keeps its end at its place in a `.drawio` file.

use diacraft_doc::{Document, Value};
use diacraft_testkit::build::ShapeBuilder;

use crate::io::formats::drawiofile::drawio_save_group_1d::{arrow_group, connected, counted, glue};
use crate::io::formats::drawiofile::drawio_save_shapes::{cell, flag, key_of, letter, lines, one_page, reopen, save};

/// A straight line `id` from `begin` to `end`.
pub(crate) fn line(id: u32, begin: (f64, f64), end: (f64, f64)) -> ShapeBuilder {
    let (dx, dy) = (end.0 - begin.0, end.1 - begin.1);
    let shape = ShapeBuilder::new(id)
        .cell("BeginX", &begin.0.to_string())
        .cell("BeginY", &begin.1.to_string())
        .cell("EndX", &end.0.to_string())
        .cell("EndY", &end.1.to_string())
        .cell("Width", &dx.to_string())
        .cell("Height", &dy.to_string())
        .cell("PinX", &begin.0.to_string())
        .cell("PinY", &begin.1.to_string())
        .cell("LocPinX", "0")
        .cell("LocPinY", "0")
        .cell("ObjType", "2")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.01");
    flag(lines(shape, 0, &[(0.0, 0.0), (dx, dy)]), 0, "NoFill")
}

/// The end of the connector of `doc`, the one shape of the page with a `BeginX` cell.
fn end_of_connector(doc: &Document) -> (f64, f64) {
    let shapes = &doc.first_foreground_page().expect("a page").shapes;
    let connector = shapes.iter().find(|shape| shape.sheet.cells.contains_key("BeginX")).expect("a connector");
    let number = |name: &str| connector.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number).expect("a number");
    (number("EndX"), number("EndY"))
}

/// The connector is glued to point 1 of an arrow that is written as a group, which has no such row: the end is kept at the place it has, not dropped.
#[test]
fn a_point_of_a_group_written_as_a_group_is_kept_at_its_place() {
    let doc = connected(one_page(letter().shape(arrow_group(1, 2.0, 5.0)).shape(line(5, (1.0, 3.0), (2.5, 5.25)))), vec![glue(5, "EndX", 1, 101)]);
    let (xml, _) = save(&doc);
    let edge = cell(&xml, "s5");
    assert!(edge.contains(r#"target="s1""#), "the end is glued: {edge}");
    assert_eq!(key_of(&xml, "s5", "entryX").as_deref(), Some("0.75"), "{edge}");
    assert_eq!(key_of(&xml, "s5", "entryY").as_deref(), Some("0.25"), "{edge}");
    assert_eq!(counted(&doc, "drawio_write_glue_dropped"), 0);
    let (x, y) = end_of_connector(&reopen(&xml));
    assert!((x - 2.5).abs() < 0.001 && (y - 5.25).abs() < 0.001, "reopened at ({x}, {y})");
}

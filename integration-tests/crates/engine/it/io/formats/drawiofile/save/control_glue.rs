//! A glued control handle is no end of a connector saved as a `.drawio` file: the connector keeps the two ends it
//! has, the file has no place for the handle's glue, and the save counts it (M-OUT-WARN).

use diacraft_doc::RowKey;
use diacraft_testkit::build::ShapeBuilder;

use crate::io::formats::drawiofile::drawio_save_group_1d::{connected, counted, glue};
use crate::io::formats::drawiofile::drawio_save_shapes::{cell, flag, geometry_at, key_of, letter, lines, one_page, rect, save};

const DROPPED: &str = "drawio_write_glue_dropped";

/// A one-dimensional shape `id` from `begin` to `end`, with no path yet.
fn one_d(id: u32, begin: (f64, f64), end: (f64, f64)) -> ShapeBuilder {
    let (dx, dy) = (end.0 - begin.0, end.1 - begin.1);
    ShapeBuilder::new(id)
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
        .cell("LineWeight", "0.01")
}

/// A straight line `id` from `begin` to `end`.
fn line(id: u32, begin: (f64, f64), end: (f64, f64)) -> ShapeBuilder {
    let (dx, dy) = (end.0 - begin.0, end.1 - begin.1);
    flag(lines(one_d(id, begin, end), 0, &[(0.0, 0.0), (dx, dy)]), 0, "NoFill")
}

/// A box `id` at (`x`, `y`), 1 by 1 in, with one connection point in its middle, for a control handle to be glued to.
fn pointed(id: u32, x: f64, y: f64) -> ShapeBuilder {
    rect(id, x, y, 1.0, 1.0).row_cell("Connection", None, RowKey::Ix(0), "X", "0.5").row_cell("Connection", None, RowKey::Ix(0), "Y", "0.5")
}

/// A connector from A to B whose control handle is glued to C goes from A to B, and the handle's glue is counted.
#[test]
fn a_glued_control_handle_is_no_end_of_a_connector() {
    let doc = connected(
        one_page(letter().shape(rect(1, 1.5, 5.0, 1.0, 1.0)).shape(rect(2, 6.5, 5.0, 1.0, 1.0)).shape(pointed(3, 4.0, 8.0)).shape(line(
            5,
            (2.0, 5.0),
            (6.0, 5.0),
        ))),
        vec![glue(5, "BeginX", 1, 3), glue(5, "EndX", 2, 3), glue(5, "Controls.Row_1", 3, 100)],
    );
    let (xml, _) = save(&doc);
    let edge = cell(&xml, "s5");
    assert!(edge.contains(r#"source="s1""#) && edge.contains(r#"target="s2""#), "it goes from A to B: {edge}");
    assert_eq!(counted(&doc, DROPPED), 1, "the handle's glue is told");
}

/// A free curve whose control handle is glued is a vertex of its path, as a curve glued at no end is.
#[test]
fn a_free_curve_with_a_glued_control_handle_is_a_vertex() {
    let curve =
        geometry_at(one_d(5, (2.0, 2.0), (4.0, 2.0)), 0, &[("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("ArcTo", &[("X", 2.0), ("Y", 0.0), ("A", 0.5)])]);
    let doc = connected(one_page(letter().shape(pointed(3, 4.0, 8.0)).shape(flag(curve, 0, "NoFill"))), vec![glue(5, "Controls.Row_1", 3, 100)]);
    let (xml, _) = save(&doc);
    let element = cell(&xml, "s5");
    assert!(element.contains(r#"vertex="1""#) && !element.contains(r#"edge="1""#), "a vertex, not an edge: {element}");
    assert_eq!(counted(&doc, DROPPED), 1);
}

/// An end that holds on a line stays held when a control handle of the same shape is glued elsewhere.
#[test]
fn a_held_end_is_kept_when_a_control_handle_is_glued() {
    let connector = line(6, (2.0, 5.0), (3.0, 8.0)).formula("EndX", "Sheet.4!BeginX+(Sheet.4!EndX-Sheet.4!BeginX)*0.5", "3").formula(
        "EndY",
        "Sheet.4!BeginY+(Sheet.4!EndY-Sheet.4!BeginY)*0.5",
        "8",
    );
    let doc = connected(
        one_page(letter().shape(pointed(3, 6.0, 5.0)).shape(line(4, (1.0, 8.0), (5.0, 8.0))).shape(connector)),
        vec![glue(6, "Controls.Row_1", 3, 100)],
    );
    let (xml, _) = save(&doc);
    let edge = cell(&xml, "s6");
    assert!(edge.contains(r#"target="s4""#), "the end is held on the line: {edge}");
    assert_eq!(key_of(&xml, "s6", "entryX").as_deref(), Some("0.5"), "{edge}");
    assert_eq!(counted(&doc, DROPPED), 1);
}

/// The control handle of a two-dimensional shape that is glued is counted too: the file has no place for it on any shape.
#[test]
fn a_glued_control_handle_of_a_box_is_counted() {
    let doc = connected(one_page(letter().shape(rect(1, 1.5, 5.0, 1.0, 1.0)).shape(pointed(3, 4.0, 8.0))), vec![glue(1, "Controls.Row_1", 3, 100)]);
    assert_eq!(counted(&doc, DROPPED), 1);
}

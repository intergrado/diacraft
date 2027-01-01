use super::*;
use crate::write::elements::geometry::GlueFrame;
use crate::write::elements::geometry::tests::sheet;
use diacraft_doc::{Cell, CellName, Value};
use std::sync::Arc;

/// A row of `kind` whose cells hold `cells`.
fn row(kind: &str, cells: &[(&str, f64)]) -> Arc<Row> {
    let mut row = Row { row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, value) in cells {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*value).unwrap()));
    }
    Arc::new(row)
}

/// A triangle with its corners at the bottom left, a quarter along the top and the bottom right of its frame, 4 by 2.
fn triangle() -> Sheet {
    let mut made = sheet(vec![
        row("RelMoveTo", &[("X", 0.0), ("Y", 0.0)]),
        row("RelLineTo", &[("X", 0.25), ("Y", 1.0)]),
        row("RelLineTo", &[("X", 1.0), ("Y", 0.0)]),
    ]);
    for (name, value) in [("Width", 4.0), ("Height", 2.0)] {
        made.cells.insert(CellName::new(name), Cell::constant(Value::from_number(value).unwrap()));
    }
    made
}

/// The box of a turned triangle is the one round its three corners, not its frame's: a point at the middle of the box's right side is a quarter turn's own corner.
#[test]
fn the_box_of_a_turned_triangle_is_round_its_corners() {
    let turn = PageTurn { angle: 30.0_f64.to_radians(), ..PageTurn::NONE };
    let mut steps = 0;
    let frame = GlueFrame::of_element(&triangle(), turn, ("polygon", None), &mut steps).unwrap();
    assert_eq!(steps, 3, "each row is a step");
    let (s, c) = 30.0_f64.to_radians().sin_cos();
    let corners = [(-2.0, -1.0), (-1.0, 1.0), (2.0, -1.0)].map(|(x, y): (f64, f64)| (x * c - y * s, x * s + y * c));
    let (left, right) = (corners[1].0.min(corners[0].0), corners[2].0);
    let (bottom, top) = (corners[0].1, corners[1].1.max(corners[2].1));
    // The first corner of the frame, as a share of that box from its middle, y down.
    let share = frame.place.page_share((0.0, 0.0), frame.size).unwrap();
    let want = ((corners[0].0 - (left + right) / 2.0) / (right - left), -(corners[0].1 - (bottom + top) / 2.0) / (top - bottom));
    assert!((share.0 - want.0).abs() < 1e-12 && (share.1 - want.1).abs() < 1e-12, "{share:?}, {want:?} by hand");
}

/// An outline with an elliptical arc, or with a row no such element says, has no box that is known: its points are read in its own frame.
#[test]
fn an_outline_with_an_arc_or_a_row_of_another_form_has_no_box() {
    let turn = PageTurn::NONE;
    for kind in ["RelEllipticalArcTo", "LineTo"] {
        let made = sheet(vec![row("RelMoveTo", &[("X", 0.0), ("Y", 0.0)]), row(kind, &[("X", 1.0), ("Y", 1.0), ("A", 0.5), ("B", 0.9)])]);
        assert_eq!(outline_box(&made, turn, (4.0, 2.0), &mut 0), None, "{kind}");
        assert_eq!(GlueFrame::standing(&made, (turn, (4.0, 2.0)), ("path", None), &mut 0).place.boxed, Boxed::Own, "{kind}");
    }
}

/// An element moves with its shape's pose, and with a resize only where the box is not the old one stretched: a turned triangle's corners stay the outermost ones or not, an ellipse's box
/// does not grow as its frame does, and a rectangle's does.
#[test]
fn an_element_moves_when_its_box_does_and_not_with_a_box_that_stretches() {
    let turned = PageTurn { angle: 0.5, ..PageTurn::NONE };
    let at = |element: &str, turn: PageTurn, size: (f64, f64)| GlueFrame::standing(&triangle(), (turn, size), (element, None), &mut 0);
    for element in ["polygon", "ellipse", "rect", "frame", "custom-shape"] {
        let was = at(element, PageTurn::NONE, (4.0, 2.0));
        assert!(!was.moved_since(&was), "{element}");
        assert!(at(element, turned, (4.0, 2.0)).moved_since(&was), "a turn of a {element}");
        assert!(!at(element, PageTurn::NONE, (6.0, 1.0)).moved_since(&was), "a resize of an upright {element}");
    }
    let resized = |element: &str, size: (f64, f64)| at(element, turned, size).moved_since(&at(element, turned, (4.0, 2.0)));
    assert!(!resized("rect", (6.0, 1.0)) && !resized("frame", (6.0, 1.0)), "a turned frame's box stretches with it");
    assert!(resized("ellipse", (6.0, 1.0)) && !resized("ellipse", (8.0, 4.0)), "a turned ellipse's does only when it keeps its form");
    assert!(resized("polygon", (6.0, 1.0)), "other corners of the turned triangle are the outermost once it is wide");
    assert!(!resized("polygon", (1.0, 6.0)), "and the same ones when it is tall");
}

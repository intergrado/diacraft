use std::sync::Arc;

use super::*;
use crate::formula_glue::pin_record;
use crate::{Cell, CellAddr, RowKey};

/// The point 11 of the shape 5 as the pin of an event glued to it has it, `off` away.
fn pin(pick: &str, off: &str) -> String {
    format!("{pick}(LOCTOPAR(PNT(Sheet.5!Connections.X11,Sheet.5!Connections.Y11),Sheet.5!EventXFMod,EventXFMod)){off}")
}

/// The event 9 with these cells.
fn event(cells: &[(CellAddr, &str)]) -> Shape {
    let mut shape = Shape::new(9);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (addr, formula) in cells {
        sheet.set_cell(addr, Cell::with_formula(formula, None)).unwrap();
    }
    shape
}

fn pinned(x: &str, y: &str) -> Shape {
    event(&[(CellAddr::direct("PinX"), x), (CellAddr::direct("PinY"), y)])
}

fn handle(cell: &str) -> CellAddr {
    CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell)
}

#[test]
fn the_record_of_a_pin_is_held_while_both_cells_put_the_event_on_its_point() {
    let glue = EventGlue::of_connect(&pin_record(9, 5, 11)).unwrap();
    assert_eq!((glue.to, glue.row(), glue.is_by_pin()), (5, Some(11), true));
    for off in ["+0DL", "", "+0.2DL", "+-0.3DL", "-0.3DL"] {
        assert!(glue.holds(&pinned(&pin("PNTX", off), &pin("PNTY", off))), "{off:?} away");
    }
    let at = (pin("PNTX", "+0DL"), pin("PNTY", "+0DL"));
    let other_point = pin("PNTY", "+0DL").replace("11", "12");
    for (x, y) in [("3", at.1.as_str()), (at.0.as_str(), "4"), ("3", "4"), (at.0.as_str(), other_point.as_str())] {
        assert!(!glue.holds(&pinned(x, y)), "{x} and {y}");
    }
    assert!(!EventGlue::of_connect(&pin_record(9, 5, 12)).unwrap().holds(&pinned(&at.0, &at.1)), "another point");
    assert!(!EventGlue::of_connect(&pin_record(9, 6, 11)).unwrap().holds(&pinned(&at.0, &at.1)), "another shape");
}

#[test]
fn the_record_of_a_text_handle_is_held_by_the_handle_and_not_by_the_pin() {
    let glue = EventGlue::of_row("Controls.Row_1", 5, "Connections.X11").unwrap();
    assert_eq!((glue.to, glue.row(), glue.is_by_pin()), (5, Some(11), false));
    let point = "LOC(PNT(Sheet.5!Connections.X11,Sheet.5!Connections.Y11))";
    assert!(glue.holds(&event(&[(handle("X"), point), (handle("Y"), point)])));
    assert!(!glue.holds(&pinned(&pin("PNTX", "+0DL"), &pin("PNTY", "+0DL"))));
}

#[test]
fn a_row_of_an_end_or_to_no_connection_point_attaches_nothing() {
    let no_glue = [
        ("BeginX", "Connections.X1"),
        ("Angle", "Connections.X1"),
        ("PinX", "PinX"),
        ("PinX", "Connections.X0x"),
        ("Controls.Row_2", "Connections.X1"),
    ];
    for (from, to) in no_glue {
        assert_eq!(EventGlue::of_row(from, 5, to), None, "{from} to {to}");
    }
}

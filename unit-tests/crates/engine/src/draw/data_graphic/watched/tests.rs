//! Which writes a data graphic is told of: the drawing is copied for no other.

use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::{Cell, Owner, ShapeRef, Value};

use super::super::watch;
use super::*;
use crate::draw::page_mut;

const SAVED: &str = "IF(AND(Width>=2,Width<=10),THEME(RGB(191,64,64)),THEME(RGB(64,191,64)))";

/// A drawing of `count` shapes on page 1, each with a `User` row `row` of the formula given.
fn drawing(count: u32, row: &str, formula: &str) -> Document {
    let mut doc = Document::new_blank();
    let page = page_mut(&mut doc, 1).expect("a new drawing has page 1");
    for id in 1..=count {
        let mut shape = Shape::new(id);
        let sheet = Arc::make_mut(&mut shape.sheet);
        for name in ["PinX", "PinY", "Width"] {
            sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text("1"))).unwrap();
        }
        let cell = Cell::with_formula(formula, Some(Value::from_text("1")));
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell).unwrap();
        page.push_shape(Arc::new(shape));
    }
    doc
}

fn written(count: u32, cells: &[CellAddr]) -> Changes {
    let on = |at: u32| SheetRef::Shape(ShapeRef::top(Owner::Page(1), at));
    Changes { cells: (0..count).flat_map(|at| cells.iter().map(move |cell| (on(at), cell.clone()))).collect(), ..Changes::default() }
}

/// A move of 10,000 shapes with no data graphic keeps no copy of the drawing.
#[test]
fn a_move_of_ten_thousand_shapes_with_no_graphic_copies_nothing() {
    let doc = drawing(10_000, "Rank", "Width*2");
    let moved = written(10_000, &[CellAddr::direct("PinX"), CellAddr::direct("PinY"), CellAddr::direct("Width")]);
    assert!(watch(&doc, &moved).is_none());
}

#[test]
fn saved_colour_rows_are_told_of_the_cells_they_read_and_of_no_other() {
    let doc = drawing(1, FILL_ROW, SAVED);
    let asks = |cell: CellAddr| watch(&doc, &written(1, &[cell])).is_some();
    assert!(asks(CellAddr::direct("Width")));
    assert!(!asks(CellAddr::direct("PinX")), "a move");
    assert!(!asks(CellAddr::direct("Height")));
    assert!(asks(CellAddr::in_row("Property", None, RowKey::name("Cost"), "Value")), "Shape Data, as ever");
    // DiaCraft's own rows follow by their formulas.
    let own = drawing(1, FILL_ROW, "IF(AND(Width>=2,Width<=10),RGB(255,0,0),RGB(0,255,0))");
    assert!(watch(&own, &written(1, &[CellAddr::direct("Width")])).is_none());
}

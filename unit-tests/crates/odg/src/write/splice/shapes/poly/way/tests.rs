use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Value};

use super::*;

const BENT: [(f64, f64); 3] = [(0.0, 0.0), (1.5, 1.0), (3.0, 0.0)];
const CLOSED: [(f64, f64); 4] = [(0.0, 0.0), (1.5, 1.0), (3.0, 0.0), (0.0, 0.0)];

fn number(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap())
}

/// The line from (1, 2) to (4, 2) whose pen goes on through `rows`, with the cells `cells` beside those of its place. Its section says nothing of its fill.
fn line(rows: &[(f64, f64)], cells: &[(&str, f64)]) -> Sheet {
    let mut sheet = Sheet::default();
    let place = [("BeginX", 1.0), ("BeginY", 2.0), ("EndX", 4.0), ("EndY", 2.0), ("PinX", 2.5), ("PinY", 2.0), ("Width", 3.0), ("Height", 0.0)];
    for (name, value) in place.iter().chain(&[("LocPinX", 1.5), ("LocPinY", 0.0)]).chain(cells) {
        sheet.cells.insert(CellName::new(name), number(*value));
    }
    let mut section = Section::new("Geometry", Some(0));
    for (at, (x, y)) in rows.iter().enumerate() {
        let mut row = Row { row_type: Some(if at == 0 { "MoveTo" } else { "LineTo" }.into()), ix: Some(at as u32 + 1), ..Row::default() };
        row.cells.insert(CellName::new("X"), number(*x));
        row.cells.insert(CellName::new("Y"), number(*y));
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    sheet
}

fn fills(rows: &[(f64, f64)], cells: &[(&str, f64)]) -> bool {
    Way::of(&line(rows, cells), &Affine::IDENTITY, &mut 0).unwrap().fills
}

#[test]
fn an_open_way_fills_unless_the_shape_has_no_fill() {
    assert!(!fills(&BENT, &[("FillPattern", 0.0)]), "no fill: nothing to say");
    assert!(fills(&BENT, &[("FillPattern", 1.0)]));
    assert!(fills(&BENT, &[]), "a style may give it a fill");
}

/// A closed way has an area, which a fill that is given later shows.
#[test]
fn a_closed_way_fills_whatever_the_fill_is() {
    assert!(fills(&CLOSED, &[("FillPattern", 0.0)]) && fills(&CLOSED, &[]));
}

#[test]
fn the_way_of_an_open_line_that_fills_is_known_though_no_element_says_it() {
    let sheet = line(&BENT, &[]);
    let mut steps = 0;
    let way = way_of(&sheet, &Affine::IDENTITY, &mut steps).unwrap();
    assert_eq!((way.len(), steps), (3, 3));
    assert!(matches!(way[1], Seg::Line((x, y)) if (x - 2.5).hypot(y - 3.0) < 1e-9), "{:?}", way[1]);
    assert!(super::super::segs_of(&sheet, &Affine::IDENTITY, &mut 0).is_none());
}

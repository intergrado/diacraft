//! The places that follow a typed size, and those that do not.

use diacraft_doc::{Cell, CellName, FormulaSlot, Row, Section, Value};

use super::*;
use crate::Limits;

/// A cell with the formula `formula` and the value `value`.
fn formula(source: &str, value: f64) -> Cell {
    Cell {
        value: Some(Value::from_text(&value.to_string())),
        formula: FormulaSlot::Local(Arc::new(diacraft_formula::parse(source))),
        ..Cell::default()
    }
}

/// A sheet 7 wide and 2 high whose rows have these cells `X` and `Y`.
fn sheet(rows: &[(Cell, Cell)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in [("Width", "7"), ("Height", "2")] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    let mut section = Section::new("Connection", None);
    for (x, y) in rows {
        let mut row = Row::default();
        row.cells.insert(CellName::new("X"), x.clone());
        row.cells.insert(CellName::new("Y"), y.clone());
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    sheet
}

fn follow(sheet: &mut Sheet) {
    follow_the_size(&mut Reader::new(&Limits::default()), sheet).unwrap();
}

/// The numbers of the rows of `sheet`.
fn places(sheet: &Sheet) -> Vec<(f64, f64)> {
    let number = |row: &Row, name: &str| row.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap();
    sheet.sections.iter().flat_map(|section| section.rows.iter()).map(|row| (number(row, "X"), number(row, "Y"))).collect()
}

#[test]
fn a_share_of_a_side_is_worked_out_at_the_size_the_shape_has() {
    let mut held = sheet(&[
        (formula("Width*0.5", 3.0), formula("Height", 2.0)),
        (formula("Width", 6.0), formula("Height*0.5", 1.0)),
        (Cell::constant(Value::from_text("0")), Cell::constant(Value::from_text("0"))),
    ]);
    follow(&mut held);
    assert_eq!(places(&held), [(3.5, 2.0), (7.0, 1.0), (0.0, 0.0)]);
}

#[test]
fn a_place_that_is_no_share_of_a_side_stays() {
    let rows = [
        (Cell::constant(Value::from_text("3")), formula("Height*0.5+1 cm", 1.4)),
        (formula("Width-1", 5.0), formula("Width*0.5", 3.0)),
        (formula("Widths*2", 5.0), formula("Height*NaN", 1.0)),
    ];
    let mut held = sheet(&rows);
    follow(&mut held);
    assert_eq!(places(&held), [(3.0, 1.4), (5.0, 3.0), (5.0, 1.0)]);
}

#[test]
fn a_section_that_stands_where_it_should_is_still_shared() {
    let mut held = sheet(&[(formula("Width*0.5", 3.5), formula("Height", 2.0))]);
    let shared = Arc::clone(&held.sections[0]);
    follow(&mut held);
    assert!(Arc::ptr_eq(&shared, &held.sections[0]));
}

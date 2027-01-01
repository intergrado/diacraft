//! The kept element of a custom shape whose open paths got `NoFill` 1 in a VSDX file.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, RawAttrs, RawElement, Row, Section, Sheet, Value};

use super::with_no_fill;
use crate::read::HeldValue;

fn element(path: &str) -> RawElement {
    let attrs = [("draw:type", "mso-spt100"), ("draw:modifiers", "5400"), ("draw:enhanced-path", path)];
    RawElement { name: "draw:enhanced-geometry".into(), attrs: RawAttrs::from_pairs(attrs), children: Vec::new() }
}

/// The sheet of a shape with one path for each of `ends`: a line to it.
fn paths(ends: &[&str]) -> Sheet {
    let mut sheet = Sheet::default();
    for (ix, end) in (0..).zip(ends) {
        let mut section = Section::new("Geometry", Some(ix));
        for (kind, x) in [("RelMoveTo", "0"), ("RelLineTo", end)] {
            let mut row = Row { row_type: Some(kind.into()), ..Row::default() };
            row.cells.insert(CellName::new("X"), Cell::constant(Value::from_text(x)));
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
    }
    sheet
}

/// `sheet` with the cell `NoFill` in the section `ix`.
fn said(mut sheet: Sheet, ix: usize, cell: Cell) -> Sheet {
    Arc::make_mut(&mut sheet.sections[ix]).cells.insert(CellName::new("NoFill"), cell);
    sheet
}

fn one() -> Cell {
    Cell::constant(Value::from_text("1"))
}

/// The element is the file's with the letter in its path: its type and its modifiers stay.
#[test]
fn the_element_says_it_and_keeps_the_rest() {
    let read = paths(&["1", "0.5"]);
    let stamp = HeldValue::EnhancedGeometry.stamp(&read);
    let el = element("M 0 0 L 9 0 N M 0 9 L 5 9 N");
    let now = with_no_fill(&el, &said(read.clone(), 1, one()), stamp).unwrap();
    assert_eq!(now, element("M 0 0 L 9 0 N M 0 9 L 5 9 F N"));
    let both = with_no_fill(&el, &said(said(read, 1, one()), 0, one()), stamp).unwrap();
    assert_eq!(both, element("M 0 0 L 9 0 F N M 0 9 L 5 9 F N"));
}

/// A path that was changed as well is not the element's, and neither is one whose cell says another thing.
#[test]
fn any_other_change_is_no_element() {
    let read = paths(&["1"]);
    let stamp = HeldValue::EnhancedGeometry.stamp(&read);
    let el = element("M 0 0 L 9 0 N");
    assert!(with_no_fill(&el, &said(read.clone(), 0, one()), stamp).is_some(), "the premise");
    assert_eq!(with_no_fill(&el, &read, stamp), None, "nothing to say");
    assert_eq!(with_no_fill(&el, &said(paths(&["0.5"]), 0, one()), stamp), None, "a row was changed");
    assert_eq!(with_no_fill(&el, &said(read.clone(), 0, Cell::constant(Value::from_text("0"))), stamp), None, "it is filled");
    let worked_out = Cell::with_formula("1+0", Some(Value::from_text("1")));
    assert_eq!(with_no_fill(&el, &said(read.clone(), 0, worked_out), stamp), None, "a formula");
    assert_eq!(with_no_fill(&el, &said(read, 0, one()), None), None, "no stamp");
}

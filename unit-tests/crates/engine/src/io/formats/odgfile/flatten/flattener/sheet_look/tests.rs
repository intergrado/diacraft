//! Whether an outline has two ends, by the values of its rows.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet, Value};

use super::has_an_open_run;
use crate::io::formats::odgfile::flatten::Work;

/// The outline of these rows, each with its type and its place, in a shape 2 in wide and 3 in high: whether it has a run that is open.
fn is_open(rows: &[(&str, &str, &str)]) -> bool {
    let number = |text: &str| Cell::constant(Value::from_text(text));
    let mut section = Section::new("Geometry", Some(0));
    for (ix, (kind, x, y)) in (1u32..).zip(rows) {
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(*kind)), ..Row::default() };
        row.cells.insert(CellName::new("X"), number(x));
        row.cells.insert(CellName::new("Y"), number(y));
        section.rows.push(Arc::new(row));
    }
    let mut sheet = Sheet::default();
    for (name, side) in [("Width", "2"), ("Height", "3")] {
        sheet.cells.insert(CellName::new(name), number(side));
    }
    sheet.sections.push(Arc::new(section));
    has_an_open_run(&sheet, &mut Work::new(1_000, 1 << 20)).unwrap()
}

/// **A row whose place is a share of the shape's size and one whose place is a length are told apart**: the share (1, 1) is the corner at (2 in, 3 in), and not the place (1 in, 1 in).
#[test]
fn an_outline_of_shares_and_lengths_is_open_by_the_places_its_rows_come_to() {
    assert!(is_open(&[("RelMoveTo", "1", "1"), ("LineTo", "1", "1")]), "from (2, 3) to (1, 1)");
    assert!(is_open(&[("MoveTo", "0.5", "1"), ("RelLineTo", "0.5", "1")]), "from (0.5, 1) to (1, 3)");
    assert!(is_open(&[("RelMoveTo", "0", "0"), ("RelCubBezTo", "1", "0.5"), ("LineTo", "1", "0.5")]), "to (1, 0.5) after a curve");
}

/// An outline of both kinds that comes back to where it began is closed, though the numbers of its first and its last row differ.
#[test]
fn an_outline_of_shares_and_lengths_that_comes_back_is_closed() {
    assert!(!is_open(&[("RelMoveTo", "0.5", "1"), ("LineTo", "2", "0"), ("LineTo", "1", "3")]), "from (1, 3) back to it");
    assert!(!is_open(&[("MoveTo", "2", "3"), ("LineTo", "0", "0"), ("RelLineTo", "1", "1")]), "from (2, 3) back to it");
}

/// An outline of one kind of row alone is told as it was.
#[test]
fn an_outline_of_one_kind_of_row_is_open_when_its_ends_differ() {
    for kind in ["", "Rel"] {
        let (start, on) = (format!("{kind}MoveTo"), format!("{kind}LineTo"));
        assert!(is_open(&[(start.as_str(), "0", "0"), (on.as_str(), "1", "1")]), "{on}");
        assert!(!is_open(&[(start.as_str(), "0", "0"), (on.as_str(), "1", "1"), (on.as_str(), "0", "0")]), "{on}");
    }
}

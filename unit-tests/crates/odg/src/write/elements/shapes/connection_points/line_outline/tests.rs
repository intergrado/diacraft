//! Which outline is the plain line between the two ends of a shape.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet, Value};

use super::{is_line_outline, is_plain_line};

fn row(kind: &str, x: Cell) -> Arc<Row> {
    let mut row = Row { row_type: Some(kind.into()), ..Row::default() };
    row.cells.insert(CellName::new("X"), x);
    row.cells.insert(CellName::new("Y"), Cell::constant(Value::from_text("0")));
    Arc::new(row)
}

/// The outline the reader gives a `draw:line`, whose section holds `flags`.
fn line(flags: &[(&str, &str)]) -> Sheet {
    let mut section = Section::new("Geometry", Some(0));
    section.rows.push(row("MoveTo", Cell::constant(Value::from_text("0"))));
    section.rows.push(row("LineTo", Cell::with_formula("Width*1", Some(Value::from_text("2")))));
    for (name, value) in flags {
        section.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(section));
    sheet
}

/// A line has nothing to fill, so that `NoFill` 1 says nothing of it: it is a plain line, though not what the reader gives.
#[test]
fn a_line_that_says_it_has_no_fill_is_a_plain_line() {
    assert!(is_line_outline(&line(&[])) && is_plain_line(&line(&[])));
    let said = line(&[("NoFill", "1")]);
    assert!(!is_line_outline(&said) && is_plain_line(&said));
}

/// Every other flag, and another value of this one, is something the shape says of itself.
#[test]
fn a_line_that_says_anything_else_is_not_plain() {
    for flags in
        [&[("NoFill", "0")][..], &[("NoLine", "1")], &[("NoShow", "1")], &[("NoFill", "1"), ("NoLine", "1")], &[("NoFill", "1"), ("NoSnap", "0")]]
    {
        assert!(!is_plain_line(&line(flags)), "{flags:?}");
    }
}

/// A line with a row more, and one with a section more, is a figure, whatever is said of its fill.
#[test]
fn a_figure_that_says_it_has_no_fill_is_none() {
    let mut longer = line(&[("NoFill", "1")]);
    let more = longer.sections[0].rows[1].clone();
    Arc::make_mut(&mut longer.sections[0]).rows.push(more);
    assert!(!is_plain_line(&longer));
    let mut twice = line(&[("NoFill", "1")]);
    twice.sections.push(twice.sections[0].clone());
    assert!(!is_plain_line(&twice));
    assert!(!is_plain_line(&Sheet::default()));
}

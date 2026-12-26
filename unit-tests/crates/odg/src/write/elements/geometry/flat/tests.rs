use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Value};

use super::*;

/// The words of an outline with a row that no path holds.
const WORDS: &str = crate::write::save::refusal_place::OUTLINE_ROWS;

/// A shape of the size `w` by `h` that draws a stroke along its width, half an inch over its lower side, with a second row of the type `kind`.
fn stroke((w, h): (f64, f64), kind: &str) -> Sheet {
    let cell = |formula: Option<&str>, value: f64| Cell::read(formula, Some(&value.to_string()), None, None, &mut 1_000);
    let mut sheet = Sheet::default();
    for (name, value) in [("Width", w), ("Height", h)] {
        sheet.cells.insert(CellName::new(name), cell(None, value));
    }
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
    for (kind, formula, x) in [("MoveTo", "Width*0", 0.0), (kind, "Width*1", w)] {
        let mut row = Row { row_type: Some(kind.into()), ..Row::default() };
        row.cells.insert(CellName::new("X"), cell(Some(formula), x));
        row.cells.insert(CellName::new("Y"), cell(None, 0.5));
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    sheet
}

#[test]
fn a_shape_with_a_side_of_zero_is_flat() {
    assert!(is_flat(&stroke((2.0, 0.0), "LineTo")) && is_flat(&stroke((0.0, 1.0), "LineTo")));
    assert!(!is_flat(&stroke((2.0, 1.0), "LineTo")));
    assert!(!is_flat(&Sheet::default()), "a size that no cell says is not 0");
}

/// A flat shape has no share of its height for the stroke, so the file has the outline that stands for it, as the first save of the shape writes it.
#[test]
fn a_flat_shape_is_written_with_the_outline_that_stands_for_its_rows() {
    let flat = stroke((2.0, 0.0), "LineTo");
    assert_eq!(written_outline(&flat, None).unwrap_err(), WORDS);
    let written = outline_in_file(&flat, None).unwrap();
    assert_eq!((written.path.as_str(), written.subpaths, written.reader_form), (stand_in(&flat), 1, false));
}

/// Any other shape has its own path, or is refused for the row that no path holds.
#[test]
fn a_shape_with_a_size_is_written_with_its_own_path_or_refused_in_words() {
    let drawn = stroke((2.0, 1.0), "LineTo");
    let written = outline_in_file(&drawn, None).unwrap().path;
    assert_eq!(written, written_outline(&drawn, None).unwrap().path);
    assert_ne!(written, stand_in(&drawn));
    assert_eq!(outline_in_file(&stroke((2.0, 1.0), "Unheard"), None).unwrap_err(), WORDS);
    assert!(outline_in_file(&stroke((2.0, 0.0), "Unheard"), None).is_ok());
}

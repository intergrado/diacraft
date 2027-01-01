use diacraft_doc::{Cell, CellName, Row, Section};

use super::*;

/// A row of an outline: its type, and the name, the formula and the value of each of its cells.
type OutlineRow<'a> = (&'a str, &'a [(&'a str, &'a str, f64)]);

/// A row of an outline that is one place: its type, and its two cells.
type PlaceRow<'a> = (&'a str, [(&'a str, &'a str, f64); 2]);

/// A sheet of the size `w` by `h`.
fn sized(w: f64, h: f64) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in [("Width", w), ("Height", h)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(value).unwrap()));
    }
    sheet
}

/// The sheet with the constant `value` in the cell `name`.
fn with(mut sheet: Sheet, name: &str, value: f64) -> Sheet {
    sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(value).unwrap()));
    sheet
}

/// The sheet with the rows `rows` in its outline: a type, and the formula and the value of each cell.
fn drawing(mut sheet: Sheet, rows: &[OutlineRow<'_>]) -> Sheet {
    let mut section = Section::new("Geometry", Some(0));
    for (kind, cells) in rows {
        let mut row = Row { row_type: Some((*kind).into()), ..Row::default() };
        for (name, formula, value) in *cells {
            let formula = Some(*formula).filter(|f| !f.is_empty());
            row.cells.insert(CellName::new(name), Cell::read(formula, Some(&value.to_string()), None, None, &mut 1_000));
        }
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    sheet
}

/// A rectangle of the size `w` by `h` with corners at its own.
fn rectangle(w: f64, h: f64) -> Sheet {
    let corners = [("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("LineTo", 1.0, 1.0), ("LineTo", 0.0, 1.0), ("LineTo", 0.0, 0.0)];
    let cells = corners.map(|(kind, x, y)| {
        let (across, up) = (format!("Width*{x}"), format!("Height*{y}"));
        (kind, across, up, x * w, y * h)
    });
    let rows: Vec<PlaceRow<'_>> = cells.iter().map(|(kind, x, y, u, v)| (*kind, [("X", x.as_str(), *u), ("Y", y.as_str(), *v)])).collect();
    let rows: Vec<OutlineRow<'_>> = rows.iter().map(|(kind, cells)| (*kind, &cells[..])).collect();
    drawing(sized(w, h), &rows)
}

/// Whether a save writes a path for the change from `old` to `new`, and nothing else.
fn written(old: &Sheet, new: &Sheet) -> bool {
    resized_outline(old, &Arc::new(new.clone()), &mut 0).is_some_and(|edit| edit.outline && edit.modifiers.is_empty())
}

#[test]
fn a_path_is_one_while_its_commands_are_and_no_place_moves() {
    let path = "M 4320 0 L 17280 0 Z N";
    assert!(is_one_path(path, path) && is_one_path(path, "M 4320.000004 0  L 17280 0 Z N"), "a rounding is no move");
    for other in ["M 4320.02 0 L 17280 0 Z N", "M 4320 0 C 17280 0 Z N", "M 4320 0 L 17280 0 Z", "M 4320 0 L 17280 0 Z N F", ""] {
        assert!(!is_one_path(path, other) && !is_one_path(other, path), "{other}");
    }
}

#[test]
fn a_shape_is_resized_when_a_side_is_another_number() {
    assert!(is_resized(&sized(2.0, 1.0), &sized(3.0, 1.0)) && is_resized(&sized(2.0, 1.0), &sized(2.0, 0.5)));
    assert!(!is_resized(&sized(2.0, 1.0), &sized(2.0, 1.0)));
    assert!(!is_resized(&Sheet::default(), &sized(2.0, 1.0)), "a side that no cell says is not another one");
}

#[test]
fn corners_are_rounded_anew_when_the_radius_is_another_number() {
    let radius = |radius: f64| with(Sheet::default(), "Rounding", radius);
    assert!(
        is_rounded_anew(&Sheet::default(), &radius(0.1))
            && is_rounded_anew(&radius(0.1), &radius(0.2))
            && is_rounded_anew(&radius(0.1), &radius(0.0))
    );
    assert!(!is_rounded_anew(&Sheet::default(), &radius(0.0)) && !is_rounded_anew(&radius(0.1), &radius(0.1)));
}

/// Another rounding writes the path of a shape with corners, and none for a circle.
#[test]
fn a_rounding_writes_the_path_of_a_shape_with_corners_alone() {
    let (sharp, round) = (rectangle(4.0, 2.0), with(rectangle(4.0, 2.0), "Rounding", 0.1));
    assert!(written(&sharp, &round) && written(&round, &sharp));
    assert!(!written(&sharp, &sharp) && !written(&round, &round));
    let full: &[(&str, &str, f64)] = &[
        ("X", "Width*0.5", 1.0),
        ("Y", "Height*0.5", 1.0),
        ("A", "Width*1", 2.0),
        ("B", "Height*0.5", 1.0),
        ("C", "Width*0.5", 1.0),
        ("D", "Height*1", 2.0),
    ];
    let circle = drawing(sized(2.0, 2.0), &[("Ellipse", full)]);
    assert!(!written(&circle, &with(circle.clone(), "Rounding", 0.1)));
}

/// A stroke at a fixed height over the lower side has no path on a frame of no height, and has one as soon as the frame is given a height.
#[test]
fn a_flat_shape_is_written_anew_when_it_is_given_a_height() {
    let stroke = |h: f64| {
        drawing(sized(2.0, h), &[("MoveTo", &[("X", "Width*0", 0.0), ("Y", "", 0.5)]), ("LineTo", &[("X", "Width*1", 2.0), ("Y", "", 0.5)])])
    };
    assert!(written(&stroke(0.0), &stroke(1.0)) && written(&stroke(1.0), &stroke(0.0)));
    assert!(!written(&stroke(0.0), &with(stroke(0.0), "Width", 3.0)), "the outline that stands for the rows is of any width");
}

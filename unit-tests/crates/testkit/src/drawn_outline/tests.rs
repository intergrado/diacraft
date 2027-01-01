use std::sync::Arc;

use diacraft_doc::{Cell, CellName};

use super::*;

/// A page with one line from (1, 1) to (4, 5) inches, turned to its place by the cells that a line has, whose rows go through the middle `bow` inches to its left.
fn page_of_a_line(bow: f64) -> Document {
    let rows: [(&str, &[(&str, f64)]); 3] =
        [("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("LineTo", &[("X", 2.5), ("Y", bow)]), ("LineTo", &[("X", 5.0), ("Y", 0.0)])];
    page_of(&[("Width", 5.0), ("Angle", 4.0_f64.atan2(3.0)), ("PinX", 2.5), ("PinY", 3.0), ("LocPinX", 2.5)], &rows)
}

/// A page with the one shape 7, whose sheet has the cells `frame` and whose outline is `rows`, each a kind and its cells.
fn page_of(frame: &[(&str, f64)], rows: &[(&str, &[(&str, f64)])]) -> Document {
    let mut shape = Shape::new(7);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let number = |value: f64| Cell::constant(Value::from_number(value).unwrap());
    for (name, value) in frame {
        sheet.cells.insert(CellName::new(name), number(*value));
    }
    let mut section = Section::new("Geometry", Some(0));
    for (kind, cells) in rows {
        let mut row = Row { row_type: Some((*kind).into()), ..Row::default() };
        for (name, value) in *cells {
            row.cells.insert(CellName::new(name), number(*value));
        }
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    let mut page = diacraft_doc::Page::new(0, "Page-1");
    page.shapes.push(Arc::new(shape));
    let mut doc = Document::new_blank();
    doc.pages = Default::default();
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn a_line_stands_from_its_first_end_to_its_last_and_a_bow_takes_its_middle_off_it() {
    let straight = DrawnOutline::of(&page_of_a_line(0.0), 0, 7).unwrap();
    let near = |a: Point, x: f64, y: f64| (a.x - x * CENTIMETRES).hypot(a.y - y * CENTIMETRES) < 1e-9;
    assert!(near(straight.pieces.first().unwrap().p0, 1.0, 1.0) && near(straight.pieces.last().unwrap().p1, 4.0, 5.0), "{straight:?}");
    assert!(straight.fills && straight.apart_from(&straight) < 1e-9);
    let bowed = DrawnOutline::of(&page_of_a_line(0.5), 0, 7).unwrap();
    assert!((straight.apart_from(&bowed) - 0.5 * CENTIMETRES).abs() < 1e-9 && straight.apart_from(&bowed) == bowed.apart_from(&straight));
    assert_eq!(straight.apart_from(&DrawnOutline::default()), f64::INFINITY);
    assert!(DrawnOutline::of(&page_of_a_line(0.0), 0, 8).is_err());
}

/// A row in shares of the frame draws what the row in lengths does.
#[test]
fn a_row_in_shares_of_the_frame_stands_where_the_one_in_lengths_does() {
    const FRAME: [(&str, f64); 6] = [("Width", 4.0), ("Height", 2.0), ("PinX", 3.0), ("PinY", 5.0), ("LocPinX", 2.0), ("LocPinY", 1.0)];
    let of = |rows: &[(&str, &[(&str, f64)])]| DrawnOutline::of(&page_of(&FRAME, rows), 0, 7).unwrap();
    let start = ("MoveTo", &[("X", 1.0), ("Y", 0.5)][..]);
    let shares = ("RelMoveTo", &[("X", 0.25), ("Y", 0.25)][..]);
    let line = of(&[start, ("LineTo", &[("X", 4.0), ("Y", 2.0)])]);
    assert!(line.apart_from(&of(&[shares, ("RelLineTo", &[("X", 1.0), ("Y", 1.0)])])) < 1e-9);
    let arc = of(&[start, ("EllipticalArcTo", &[("X", 3.0), ("Y", 0.5), ("A", 2.0), ("B", 1.5), ("C", 0.0), ("D", 1.0)])]);
    let in_shares = of(&[shares, ("RelEllipticalArcTo", &[("X", 0.75), ("Y", 0.25), ("A", 0.5), ("B", 0.75), ("C", 0.0), ("D", 1.0)])]);
    assert!(arc.apart_from(&in_shares) < 1e-9 && arc.apart_from(&line) > 1.0, "{arc:?}");
    // A curve whose one control point is at (2, 2.5), and the same curve with two: each is two thirds of the way from an end to the one.
    let one = of(&[shares, ("RelQuadBezTo", &[("X", 0.75), ("Y", 0.25), ("A", 0.5), ("B", 1.25)])]);
    let sixth = 1.0 / 6.0;
    let two =
        of(&[shares, ("RelCubBezTo", &[("X", 0.75), ("Y", 0.25), ("A", 2.5 * sixth), ("B", 5.5 * sixth), ("C", 3.5 * sixth), ("D", 5.5 * sixth)])]);
    assert!(one.apart_from(&two) < 2.0 * FLAT_TO, "{}", one.apart_from(&two));
    assert!((one.pieces.iter().map(|piece| piece.p1.y).fold(f64::MIN, f64::max) - 5.5 * CENTIMETRES).abs() < 0.01, "{one:?}");
}

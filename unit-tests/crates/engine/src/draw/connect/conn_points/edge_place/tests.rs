use std::sync::Arc;

use diacraft_doc::{CellName, Document, Row, Section, Shape, ShapeList, Sheet, Value};

use super::*;
use crate::draw::rows::plain;

const BOX: [P; 5] = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0), (0.0, 0.0)];

/// The path of a triangle in the box, its point up in the middle of the top.
const TRIANGLE: [P; 4] = [(0.0, 0.0), (4.0, 0.0), (2.0, 2.0), (0.0, 0.0)];

/// A page with shape 1, `size` with its lower left corner at (1, 1), that draws the `sections`, each the flags it sets and the corners of its path.
fn page_with(size: P, sections: &[(&[&str], &[P])]) -> Document {
    let mut sheet = Sheet::default();
    let cells = [("PinX", 1.0), ("PinY", 1.0), ("LocPinX", 0.0), ("LocPinY", 0.0), ("Width", size.0), ("Height", size.1)];
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), length(value));
    }
    for (ix, (flags, path)) in (0..).zip(sections) {
        let mut section = Section::new("Geometry", Some(ix));
        for flag in *flags {
            section.cells.insert(CellName::new(flag), plain(1.0));
        }
        let rows = (1..).zip(*path).map(|(row, (x, y))| {
            let kind = if row == 1 { "MoveTo" } else { "LineTo" };
            Row::indexed(row, Some(kind), vec![("X", length(*x)), ("Y", length(*y))])
        });
        section.rows = rows.collect();
        sheet.sections.push(Arc::new(section));
    }
    let shape = Shape { sheet: Arc::new(sheet), ..Shape::new(1) };
    let mut doc = Document::new_blank();
    crate::draw::page_mut(&mut doc, 1).unwrap().shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    doc
}

fn nearest(doc: &Document, toward: P) -> Result<EdgePlace, Problem> {
    let reader = Reader::new(doc);
    EdgePlace::nearest(&reader, 1, 1, &reader.find(1, 1).unwrap(), toward)
}

fn formula(cell: &Cell) -> (Option<&str>, f64) {
    (cell.formula.text(), cell.value.as_ref().and_then(Value::number).unwrap())
}

#[test]
fn a_place_on_each_side_is_a_share_of_the_box_and_faces_in() {
    let doc = page_with((4.0, 2.0), &[(&[], &BOX)]);
    for (toward, at, x, y, into) in [
        ((2.0, 3.4), (2.0, 3.0), "Width*0.25", "Height*1", (0.0, -1.0)),
        ((6.0, 1.5), (5.0, 1.5), "Width*1", "Height*0.25", (-1.0, 0.0)),
        ((4.0, 1.1), (4.0, 1.0), "Width*0.75", "Height*0", (0.0, 1.0)),
        ((1.0, 2.0), (1.0, 2.0), "Width*0", "Height*0.5", (1.0, 0.0)),
    ] {
        let place = nearest(&doc, toward).unwrap();
        assert_eq!((place.at, place.point), (at, None));
        let made = place.made();
        assert_eq!((formula(&made.x).0, formula(&made.y).0), (Some(x), Some(y)));
        assert!((made.into.0 - into.0).abs() < 1.0e-12 && (made.into.1 - into.1).abs() < 1.0e-12, "{:?}", made.into);
    }
}

#[test]
fn a_path_that_turns_the_other_way_round_faces_in_too() {
    let mut turned = BOX;
    turned.reverse();
    let doc = page_with((4.0, 2.0), &[(&[], &turned)]);
    assert_eq!(nearest(&doc, (2.0, 3.0)).unwrap().made().into.1, -1.0);
}

#[test]
fn a_section_that_shows_nothing_or_takes_no_snap_gives_no_edge() {
    let inner = [(1.0, 1.0), (3.0, 1.0)];
    for flag in ["NoShow", "NoSnap"] {
        let doc = page_with((4.0, 2.0), &[(&[], &BOX), (&[flag], &inner)]);
        assert_eq!(nearest(&doc, (3.0, 2.1)).unwrap().at, (3.0, 3.0), "{flag}");
        let none = page_with((4.0, 2.0), &[(&[flag], &BOX)]);
        assert!(nearest(&none, (3.0, 3.0)).unwrap_err().message.contains("draws no edge"), "{flag}");
    }
    // An open line inside the shape is an edge that a person sees, and it has no inside to face.
    let doc = page_with((4.0, 2.0), &[(&[], &BOX), (&[], &inner)]);
    let place = nearest(&doc, (3.0, 2.1)).unwrap();
    assert_eq!((place.at, place.made().into), ((3.0, 2.0), (0.0, 0.0)));
}

#[test]
fn a_place_a_hair_from_a_corner_is_the_corner() {
    let doc = page_with((4.0, 2.0), &[(&[], &BOX)]);
    let place = nearest(&doc, (5.0 - 4.0e-7, 3.0 + 3.0e-7)).unwrap();
    assert_eq!(place.at, (5.0, 3.0));
    let made = place.made();
    assert_eq!((formula(&made.x).0, formula(&made.y).0), (Some("Width*1"), Some("Height*1")));
}

#[test]
fn a_vertex_is_where_a_piece_ends_and_is_looked_for_within_a_reach() {
    let vertex = |doc: &Document, toward: P, reach: f64| {
        let reader = Reader::new(doc);
        EdgePlace::vertex(&reader, 1, &reader.find(1, 1).unwrap(), toward, reach).unwrap()
    };
    let doc = page_with((4.0, 2.0), &[(&[], &BOX)]);
    assert_eq!(vertex(&doc, (5.05, 3.0), 0.1), Some((5.0, 3.0)));
    assert_eq!(vertex(&doc, (5.2, 3.0), 0.1), None);
    assert_eq!(vertex(&doc, (3.0, 3.0), 0.5), None, "the middle of a side is none");
    // An open path of two pieces in one line has its two ends and the place between the pieces.
    let doc = page_with((4.0, 2.0), &[(&[], &[(0.0, 0.0), (1.0, 0.0), (4.0, 0.0)])]);
    for x in [1.0, 2.0, 5.0] {
        assert_eq!(vertex(&doc, (x, 1.05), 0.1), Some((x, 1.0)));
    }
    assert_eq!(vertex(&page_with((4.0, 2.0), &[(&["NoSnap"], &BOX)]), (5.0, 3.0), 0.1), None);
}

#[test]
fn the_middle_handle_of_a_side_is_a_place_whether_the_path_passes_there_or_not() {
    let side_middle = |doc: &Document, toward: P| {
        let reader = Reader::new(doc);
        EdgePlace::side_middle(&reader, 1, &reader.find(1, 1).unwrap(), toward)
    };
    let on = |doc: &Document, toward: P| {
        let reader = Reader::new(doc);
        EdgePlace::on(&reader, 1, 1, &reader.find(1, 1).unwrap(), toward).unwrap()
    };
    let doc = page_with((4.0, 2.0), &[(&[], &TRIANGLE)]);
    for (handle, x, y, into) in [
        ((3.0, 1.0), "Width*0.5", "Height*0", (0.0, 1.0)),
        ((5.0, 2.0), "Width*1", "Height*0.5", (-1.0, 0.0)),
        ((3.0, 3.0), "Width*0.5", "Height*1", (0.0, -1.0)),
        ((1.0, 2.0), "Width*0", "Height*0.5", (1.0, 0.0)),
    ] {
        let place = side_middle(&doc, (handle.0 + 4.0e-7, handle.1)).unwrap();
        let made = place.made();
        assert_eq!((place.at, place.point, made.into), (handle, None, into));
        assert_eq!((formula(&made.x).0, formula(&made.y).0), (Some(x), Some(y)));
        assert_eq!(on(&doc, handle).at, handle, "an end goes there, on the path or off it");
    }
    // The corners are no such place, and beside a handle the end goes to the path.
    assert_eq!(side_middle(&doc, (5.0, 3.0)), None);
    assert_eq!(side_middle(&doc, (1.0, 2.1)), None);
    assert!((on(&doc, (1.0, 2.1)).at.0 - 1.0).abs() > 0.5);
    // Where the path passes the handle the point faces as the edge does.
    let doc = page_with((4.0, 2.0), &[(&[], &BOX)]);
    assert_eq!(on(&doc, (5.0, 2.0)).made().into, (-1.0, 0.0));
}

#[test]
fn a_share_is_written_in_twelve_places_and_a_box_of_no_size_has_a_length() {
    assert_eq!(share(1.0, 3.0), Some(0.333_333_333_333));
    assert_eq!(share(0.3, 3.0), Some(0.1), "with no noise of the division");
    assert_eq!(share(-0.0, 3.0).map(f64::to_bits), Some(0), "no negative zero");
    assert_eq!((share(1.0, 0.0), share(0.0, 0.0)), (None, None));
    assert_eq!(formula(&share_cell("Width", 1.5, 0.0)), (None, 1.5));
    assert_eq!(formula(&share_cell("Width", 0.5, 2.0)), (Some("Width*0.25"), 0.5));
    assert_eq!(on_share(1.0, 3.0), 0.333_333_333_333 * 3.0);
}

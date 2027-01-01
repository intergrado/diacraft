//! Where a `draw:path`, `draw:polyline` or `draw:polygon` stands: the size of the view box against the shape's size gives the scale, and the box of what the path
//! draws or moves to stands at the shape's corner, wherever it lies in the view box. A curve's box is that of its extremes, not of its control points.

use diacraft_doc::Shape;

use crate::support::drawing::{Drawing, cell, close, cm, num, only, row_cell};
use crate::write::plan::write_core::{Open, move_by, open_bytes, part, real};

/// A square path with its upper left corner at (200, 100) of the view box: it stands at the corner of the shape, and is half as wide and half as high as the shape.
const MARGIN_ROWS: [[f64; 2]; 3] = [[0.0, 1.0], [0.5, 1.0], [0.5, 0.5]];

/// A shape of kind `element` that is 2 cm on each side, with a view box `view_box` (1000 units on each side) and the outline attribute `outline`.
fn shape(element: &str, view_box: &str, outline: &str) -> String {
    format!(r#"<draw:{element} svg:width="2cm" svg:height="2cm" svg:viewBox="{view_box}" {outline}/>"#)
}

fn read_shape(text: &str) -> Shape {
    let (doc, report) = Drawing::a4().page(text).read();
    assert_eq!(report.warned("geometry_unreadable"), 0, "{text}");
    only(&doc).clone()
}

/// The cells `names` of the row `ix` of the first `Geometry` section.
fn at(shape: &Shape, ix: u32, names: &[&str]) -> Vec<f64> {
    names.iter().map(|name| num(row_cell(shape, "Geometry", Some(0), ix, name))).collect()
}

/// Holds that the rows from `IX` 1 have these values of `X` and `Y`.
fn holds(shape: &Shape, rows: &[[f64; 2]]) {
    for (ix, expected) in (1..).zip(rows) {
        let found = at(shape, ix, &["X", "Y"]);
        for (found, expected) in found.iter().zip(expected) {
            assert!((found - expected).abs() < 1e-9, "row {ix}: {found} is not {expected}");
        }
    }
}

#[test]
fn a_polygon_or_polyline_with_a_margin_in_its_view_box_stands_at_the_corner_of_the_shape() {
    for element in ["polygon", "polyline"] {
        let s = read_shape(&shape(element, "0 0 1000 1000", r#"draw:points="200,100 700,100 700,600""#));
        holds(&s, &MARGIN_ROWS);
    }
}

#[test]
fn the_origin_of_the_view_box_of_a_path_is_not_used() {
    let s = read_shape(&shape("path", "100 200 1000 1000", r#"svg:d="M 300 400 L 800 400 L 800 900""#));
    holds(&s, &MARGIN_ROWS);
    // The size of the view box is still the scale: a box twice as wide halves the shape's share.
    let s = read_shape(&shape("path", "100 200 2000 1000", r#"svg:d="M 300 400 L 800 400 L 800 900""#));
    holds(&s, &[[0.0, 1.0], [0.25, 1.0], [0.25, 0.5]]);
}

#[test]
fn a_path_that_fills_its_view_box_is_read_as_before() {
    let s = read_shape(&shape("path", "0 0 1000 1000", r#"svg:d="M 0 0 L 1000 0 L 1000 1000""#));
    holds(&s, &[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]);
}

#[test]
fn the_box_of_a_cubic_is_that_of_its_extremes_and_not_of_its_control_points() {
    // The curve rises to y = -100, its control points to y = -300.
    let s = read_shape(&shape("path", "0 0 1000 1000", r#"svg:d="M 0 500 C 0 -300 1000 -300 1000 500""#));
    holds(&s, &[[0.0, 0.4], [1.0, 0.4]]);
    let controls = at(&s, 2, &["A", "B", "C", "D"]);
    for (found, expected) in controls.iter().zip([0.0, 1.2, 1.0, 1.2]) {
        close(*found, expected);
    }
}

#[test]
fn the_box_of_a_quadratic_is_that_of_its_extremes_and_not_of_its_control_point() {
    // The curve reaches x = 100, its control point x = -300.
    let s = read_shape(&shape("path", "0 0 1000 1000", r#"svg:d="M 500 0 Q -300 500 500 1000""#));
    holds(&s, &[[0.4, 1.0], [0.4, 0.0]]);
    let control = at(&s, 2, &["A", "B"]);
    close(control[0], -0.4);
    close(control[1], 0.5);
}

#[test]
fn the_box_of_an_arc_is_that_of_the_arc() {
    // A half circle from (200, 600) over (500, 300) to (800, 600).
    let s = read_shape(&shape("path", "0 0 1000 1000", r#"svg:d="M 200 600 A 300 300 0 0 1 800 600""#));
    holds(&s, &[[0.0, 0.7], [0.6, 0.7]]);
    let middle = at(&s, 2, &["A", "B"]);
    close(middle[0], 0.3);
    close(middle[1], 1.0);
}

#[test]
fn a_last_move_with_nothing_behind_it_counts_with_its_point() {
    for data in ["M 200 200 L 700 200 L 700 700 M 100 100", "m 200 200 l 500 0 l 0 500 m -600 -600"] {
        let s = read_shape(&shape("path", "0 0 1000 1000", &format!(r#"svg:d="{data}""#)));
        holds(&s, &[[0.1, 0.9], [0.6, 0.9], [0.6, 0.4]]);
    }
}

#[test]
fn a_path_of_a_transformed_shape_stands_at_the_origin_of_its_transform() {
    for transform in ["translate (5cm 6cm)", "rotate (1.5707963267948966) translate (5cm 6cm)"] {
        let outline = format!(r#"draw:points="200,100 700,100 700,600" draw:transform="{transform}""#);
        let s = read_shape(&shape("polygon", "0 0 1000 1000", &outline));
        holds(&s, &MARGIN_ROWS);
        // The frame itself is where the transform puts it: its own corner at (5 cm, 6 cm), 2 cm on each side.
        close(num(cell(&s, "Width")), cm(2.0));
        close(num(cell(&s, "Height")), cm(2.0));
    }
}

/// The bytes of a drawing with one path that does not fill its view box, opened.
fn opened_with_margin() -> Open {
    open_bytes(Drawing::a4().page(&shape("path", "100 200 1000 1000", r#"svg:d="M 300 400 L 800 400 L 800 900""#)).bytes())
}

#[test]
fn a_save_with_no_change_keeps_the_bytes_of_a_path_with_a_margin() {
    let o = opened_with_margin();
    let written = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!written.edited);
    assert_eq!(written.bytes, o.bytes);
}

#[test]
fn a_moved_path_keeps_its_view_box_and_data_and_reads_back_at_the_same_place() {
    let mut o = opened_with_margin();
    let id = only(&o.doc).id;
    move_by(&mut o.doc, 0, id, 1.0, 1.0);
    let written = real(&o.doc, &o.bytes, &o.index).unwrap();
    let content = part(&written.bytes, "content.xml");
    assert!(content.contains(r#"svg:viewBox="100 200 1000 1000""#), "{content}");
    assert!(content.contains(r#"svg:d="M 300 400 L 800 400 L 800 900""#), "{content}");
    let (back, _) = diacraft_odg::read(&written.bytes, &diacraft_odg::Limits::default()).unwrap();
    let shape = only(&back);
    holds(shape, &MARGIN_ROWS);
    close(num(cell(shape, "PinX")), num(cell(only(&o.doc), "PinX")));
}

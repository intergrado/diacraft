//! A path, a polygon or a polyline whose `draw:transform` shears it. A cell holds no shear, so the outline is the sheared one, in the box of the sheared frame: the points stand where
//! LibreOffice draws them. The directions of `skewX`, `skewY` and `matrix`, and the order of the terms, are LibreOffice's, measured.

use diacraft_doc::{Shape, Value};

use crate::support::drawing::{Drawing, cell, num, row_cell, row_type, rows, shape};

/// The corners of the polyline of the vectors, in centimetres from the frame's top-left corner: 3 by 2.
const POINTS: [(f64, f64); 4] = [(0.0, 0.0), (3.0, 1.0), (1.0, 2.0), (2.0, 0.0)];

const FRAME: &str = r#"svg:width="3cm" svg:height="2cm" svg:viewBox="0 0 3000 2000""#;
const DRAWN: &str = r#"draw:points="0,0 3000,1000 1000,2000 2000,0""#;

/// One term of a transform, as measured: x runs right and y down.
#[derive(Clone, Copy)]
enum Term {
    SkewX(f64),
    SkewY(f64),
    Rotate(f64),
    Move(f64, f64),
    Scale(f64, f64),
    Matrix([f64; 6]),
}

/// The page place of the share (`sx`, `sy`) of the shape's frame, in centimetres from the page's top-left corner, y down, by the shape's cells.
pub(crate) fn page_point(s: &Shape, sx: f64, sy: f64) -> (f64, f64) {
    let has = |name: &str| cell(s, name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(0.0);
    let (w, h) = (num(cell(s, "Width")), num(cell(s, "Height")));
    let (mut x, mut y) = (sx * w - num(cell(s, "LocPinX")), sy * h - num(cell(s, "LocPinY")));
    if has("FlipX") == 1.0 {
        x = -x;
    }
    if has("FlipY") == 1.0 {
        y = -y;
    }
    let (sin, cos) = has("Angle").sin_cos();
    let (px, py) = (cos * x - sin * y + num(cell(s, "PinX")), sin * x + cos * y + num(cell(s, "PinY")));
    (px * 2.54, 29.7 - py * 2.54)
}

/// Where the points of the first `Geometry` section stand on the page.
pub(crate) fn page_points(s: &Shape) -> Vec<(f64, f64)> {
    let ixs = 1..=u32::try_from(rows(s, 0)).expect("few rows");
    let (w, h) = (num(cell(s, "Width")), num(cell(s, "Height")));
    ixs.map(|ix| {
        // A `Rel` row holds a share of the frame; a row of a shape written as a custom one reads as a length in it.
        let share = row_type(s, 0, ix).is_some_and(|kind| kind.starts_with("Rel"));
        let of = |name: &str, side: f64| num(row_cell(s, "Geometry", Some(0), ix, name)) / if share { 1.0 } else { side };
        page_point(s, of("X", w), of("Y", h))
    })
    .collect()
}

#[track_caller]
pub(crate) fn assert_points(got: &[(f64, f64)], expected: &[(f64, f64)], within: f64) {
    assert_eq!(got.len(), expected.len(), "{got:?} and {expected:?}");
    for ((x, y), (ex, ey)) in got.iter().zip(expected) {
        assert!((x - ex).abs() <= within && (y - ey).abs() <= within, "({x}, {y}) is not ({ex}, {ey}) in {got:?}");
    }
}

/// Where the point (`x`, `y`) stands after `terms`, applied from left to right.
fn placed((mut x, mut y): (f64, f64), terms: &[Term]) -> (f64, f64) {
    for term in terms {
        (x, y) = match *term {
            Term::SkewX(t) => (x - t.tan() * y, y),
            Term::SkewY(t) => (x, y - t.tan() * x),
            Term::Rotate(r) => (r.cos() * x + r.sin() * y, -r.sin() * x + r.cos() * y),
            Term::Move(dx, dy) => (x + dx, y + dy),
            Term::Scale(sx, sy) => (x * sx, y * sy),
            Term::Matrix([a, b, c, d, e, f]) => (a * x + c * y + e, b * x + d * y + f),
        };
    }
    (x, y)
}

fn polyline(transform: &str, place: &str) -> String {
    format!(r#"<draw:polyline draw:name="p" draw:transform="{transform}" {place} {FRAME} {DRAWN}/>"#)
}

#[test]
fn a_sheared_polyline_stands_where_libreoffice_draws_it() {
    // The second shape of the shear vector and what LibreOffice shows of it, measured.
    let body = r#"<draw:polyline draw:transform="skewX (0.4000294645571) rotate (0.500036830696375) translate (7cm 1cm)" svg:width="3cm" svg:height="2cm" svg:viewBox="0 0 3001 2001" draw:points="0,0 1501,2001 3001,0 3001,2001"/>"#;
    let (doc, report) = Drawing::a4().page(body).read();
    assert_eq!(report.warned("shear_left_out"), 0);
    assert_points(&page_points(shape(&doc, 0, 0)), &[(7.00, 1.00), (8.53, 2.44), (9.63, -0.44), (9.85, 1.72)], 0.02);
}

#[test]
fn every_form_of_shear_moves_the_points_as_measured() {
    use Term::{Matrix, Move, Rotate, Scale, SkewX, SkewY};
    let cases: [(&str, &[Term]); 9] = [
        ("skewX (0.4) translate (2cm 1cm)", &[SkewX(0.4), Move(2.0, 1.0)]),
        ("skewX (-0.4) translate (4cm 1cm)", &[SkewX(-0.4), Move(4.0, 1.0)]),
        ("skewY (0.4) translate (2cm 1cm)", &[SkewY(0.4), Move(2.0, 1.0)]),
        ("rotate (0.5) skewX (0.4) translate (7cm 1cm)", &[Rotate(0.5), SkewX(0.4), Move(7.0, 1.0)]),
        ("skewX (0.4) rotate (0.5) translate (7cm 1cm)", &[SkewX(0.4), Rotate(0.5), Move(7.0, 1.0)]),
        ("skewY (0.4) rotate (0.5) translate (7cm 1cm)", &[SkewY(0.4), Rotate(0.5), Move(7.0, 1.0)]),
        ("matrix (0.9 0.3 0.2 0.8 3cm 1cm)", &[Matrix([0.9, 0.3, 0.2, 0.8, 3.0, 1.0])]),
        ("matrix (1 0.42 0 1 2cm 1cm)", &[Matrix([1.0, 0.42, 0.0, 1.0, 2.0, 1.0])]),
        ("scale (-1 1) skewX (0.4) translate (7cm 1cm)", &[Scale(-1.0, 1.0), SkewX(0.4), Move(7.0, 1.0)]),
    ];
    for (transform, terms) in cases {
        let (doc, report) = Drawing::a4().page(&polyline(transform, "")).read();
        assert_eq!(report.warned("shear_left_out"), 0, "{transform}");
        let expected: Vec<_> = POINTS.iter().map(|&p| placed(p, terms)).collect();
        assert_points(&page_points(shape(&doc, 0, 0)), &expected, 1e-6);
    }
}

#[test]
fn a_place_beside_a_shear_is_added_before_the_map() {
    use Term::{Move, Rotate, SkewX};
    let (doc, _) = Drawing::a4().page(&polyline("skewX (0.4) rotate (0.5) translate (7cm 1cm)", r#"svg:x="1cm" svg:y="0.5cm""#)).read();
    let expected: Vec<_> = POINTS.iter().map(|&(u, v)| placed((u + 1.0, v + 0.5), &[SkewX(0.4), Rotate(0.5), Move(7.0, 1.0)])).collect();
    assert_points(&page_points(shape(&doc, 0, 0)), &expected, 1e-6);
}

#[test]
fn a_sheared_polygon_and_a_sheared_path_stand_in_the_same_places() {
    use Term::{Move, Rotate, SkewX};
    let terms = [SkewX(0.4), Rotate(0.5), Move(7.0, 1.0)];
    let turn = "skewX (0.4) rotate (0.5) translate (7cm 1cm)";
    let body = format!(
        r#"<draw:polygon draw:transform="{turn}" {FRAME} {DRAWN}/><draw:path draw:transform="{turn}" {FRAME} svg:d="M0 0L3000 1000L1000 2000L2000 0"/>"#
    );
    let (doc, report) = Drawing::a4().page(&body).read();
    assert_eq!(report.warned("shear_left_out"), 0);
    let expected: Vec<_> = POINTS.iter().map(|&p| placed(p, &terms)).collect();
    let mut closed = expected.clone();
    closed.push(expected[0]);
    assert_points(&page_points(shape(&doc, 0, 0)), &closed, 1e-6);
    assert_points(&page_points(shape(&doc, 0, 1)), &expected, 1e-6);
}

#[test]
fn a_curve_goes_through_the_shear_by_its_control_points() {
    use Term::{Move, SkewX};
    let body = r#"<draw:path draw:transform="skewX (0.4) translate (2cm 1cm)" svg:width="3cm" svg:height="2cm" svg:viewBox="0 0 3000 2000" svg:d="M0 0 C1000 0 2000 1000 3000 2000"/>"#;
    let (doc, _) = Drawing::a4().page(body).read();
    let s = shape(&doc, 0, 0);
    let pair = |x: &str, y: &str| page_point(s, num(row_cell(s, "Geometry", Some(0), 2, x)), num(row_cell(s, "Geometry", Some(0), 2, y)));
    let terms = [SkewX(0.4), Move(2.0, 1.0)];
    let got = [pair("A", "B"), pair("C", "D"), pair("X", "Y")];
    assert_points(&got, &[placed((1.0, 0.0), &terms), placed((2.0, 1.0), &terms), placed((3.0, 2.0), &terms)], 1e-6);
}

#[test]
fn an_arc_of_a_sheared_circle_is_an_arc_of_the_ellipse_it_becomes() {
    use Term::{Move, SkewX};
    let body = r#"<draw:path draw:transform="skewX (0.4) translate (2cm 1cm)" svg:width="2cm" svg:height="2cm" svg:viewBox="0 0 2000 2000" svg:d="M0 1000 A1000 1000 0 0 1 2000 1000"/>"#;
    let (doc, _) = Drawing::a4().page(body).read();
    let s = shape(&doc, 0, 0);
    let value = |ix: u32, name: &str| num(row_cell(s, "Geometry", Some(0), ix, name));
    let terms = [SkewX(0.4), Move(2.0, 1.0)];
    let start = page_point(s, value(1, "X"), value(1, "Y"));
    let end = page_point(s, value(2, "X"), value(2, "Y"));
    let mid = page_point(s, value(2, "A"), value(2, "B"));
    assert_points(&[start, end, mid], &[placed((0.0, 1.0), &terms), placed((2.0, 1.0), &terms), placed((1.0, 0.0), &terms)], 1e-6);
    // The circle of radius 1 cm, sheared along x by `t`: the long axis over the short one, and the long axis' turn from the x axis (counterclockwise as seen).
    let t = 0.4f64.tan();
    let ratio = (((t * t + 4.0).sqrt() + t) / 2.0).powi(2);
    let axis = 0.5 * (2.0 * t).atan2(t * t);
    assert!((value(2, "D") - ratio).abs() < 1e-6, "{} is not {ratio}", value(2, "D"));
    let off = (value(2, "C") - axis).rem_euclid(std::f64::consts::PI);
    assert!(off.min(std::f64::consts::PI - off) < 1e-6, "{} is not {axis}", value(2, "C"));
}

/// The angle and ratio of the two arc rows of the sheared circle path, with the arcs turned `turn` degrees.
fn turned_arc_axes(turn: f64) -> [(f64, f64); 2] {
    let body = format!(
        r#"<draw:path draw:transform="matrix(1 0 1 1 3cm 3cm)" svg:width="4cm" svg:height="4cm" svg:viewBox="0 0 100 100" svg:d="M100 50 A50 50 {turn} 0 1 0 50 A50 50 {turn} 0 1 100 50 Z"/>"#
    );
    let (doc, report) = Drawing::a4().page(&body).read();
    assert_eq!(report.warned("shear_left_out"), 0, "{turn}");
    let s = shape(&doc, 0, 0);
    [2, 3].map(|ix| (num(row_cell(s, "Geometry", Some(0), ix, "C")), num(row_cell(s, "Geometry", Some(0), ix, "D"))))
}

#[test]
fn turned_arcs_of_a_sheared_circle_have_the_axes_of_the_unturned_outline() {
    let base = turned_arc_axes(0.0);
    for turn in [45.0, 90.0] {
        let got = turned_arc_axes(turn);
        for (was, is) in base.iter().zip(&got) {
            assert!((was.0 - is.0).abs() < 1e-6, "{turn}: {} is not {}", is.0, was.0);
            assert!((was.1 - is.1).abs() < 1e-6, "{turn}: {} is not {}", is.1, was.1);
        }
    }
}

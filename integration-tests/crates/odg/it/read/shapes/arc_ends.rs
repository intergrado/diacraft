//! An arc of a circle or an ellipse (`draw:kind="arc"`) runs from its end angle back to its start angle, as LibreOffice draws it: the outline begins at the end angle, so `draw:marker-start` stands there and
//! `draw:marker-end` at the start angle (ODF 1.3 Part 3, 10.3.8).

use diacraft_doc::Shape;

use crate::support::drawing::{Drawing, cell, close, num, row_cell, row_type, shape, text};

const STYLE: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#000000" draw:marker-end="Arrow" draw:marker-end-width="0.4cm" draw:fill="none"/></style:style>"##;

/// An ellipse 4 cm by 2.5 cm at `x`, that keeps the arc from `start` to `end` degrees.
fn arc(x: &str, start: &str, end: &str, more: &str) -> String {
    format!(
        r#"<draw:ellipse draw:style-name="gr1" svg:width="4cm" svg:height="2.5cm" svg:x="{x}" svg:y="1cm" draw:kind="arc" draw:start-angle="{start}" draw:end-angle="{end}"{more}/>"#
    )
}

/// Where the angle `degrees` is on the outline of the shape's box, as shares of its width and height.
fn at(degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (0.5 + 0.5 * cos, 0.5 + 0.5 * sin)
}

/// The row the outline begins with and the point its arc ends at.
fn ends(shape: &Shape) -> ((f64, f64), (f64, f64)) {
    assert_eq!(row_type(shape, 0, 1).as_deref(), Some("RelMoveTo"));
    assert_eq!(row_type(shape, 0, 2).as_deref(), Some("RelEllipticalArcTo"));
    let point = |row| (num(row_cell(shape, "Geometry", Some(0), row, "X")), num(row_cell(shape, "Geometry", Some(0), row, "Y")));
    (point(1), point(2))
}

fn close_to(got: (f64, f64), want: (f64, f64)) {
    close(got.0, want.0);
    close(got.1, want.1);
}

#[test]
fn an_arc_runs_from_its_end_angle_back_to_its_start_angle() {
    let sweeps = [("0.5cm", 0.0, 90.0), ("5cm", 90.0, 0.0), ("9.5cm", 206.0, 151.83)];
    let shapes: String = sweeps.iter().map(|(x, start, end)| arc(x, &start.to_string(), &end.to_string(), "")).collect();
    let (doc, _) = Drawing::a4().auto(STYLE).page(&shapes).read();
    for (i, (_, start, end)) in sweeps.iter().enumerate() {
        let (from, to) = ends(shape(&doc, 0, i));
        close_to(from, at(*end));
        close_to(to, at(*start));
    }
}

#[test]
fn a_mirrored_and_a_turned_arc_run_the_same_way() {
    let shapes =
        arc("1cm", "0", "90", r#" draw:transform="scale (-1 1)""#) + &arc("8cm", "0", "90", r#" draw:transform="rotate (0.5) translate (8cm 4cm)""#);
    let (doc, _) = Drawing::a4().auto(STYLE).page(&shapes).read();
    for i in 0..2 {
        let (from, to) = ends(shape(&doc, 0, i));
        close_to(from, at(90.0));
        close_to(to, at(0.0));
    }
    // A mirror is read as a flip of the other axis with a half turn.
    let mirrored = shape(&doc, 0, 0);
    assert_eq!(text(cell(mirrored, "FlipY")), "1");
    assert!((num(cell(mirrored, "Angle")).abs() - std::f64::consts::PI).abs() < 1e-9);
    assert!((num(cell(shape(&doc, 0, 1), "Angle")) - 0.5).abs() < 1e-9);
}

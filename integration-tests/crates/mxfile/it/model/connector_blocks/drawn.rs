//! What the tests of the connectors that draw.io draws as wide arrows and as pairs of lines read of them (S-R44). Every place expected here is
//! worked out by hand, in the px of the file, from draw.io's rule: the body `width` wide, half the line's weight clear of the ends of the route, and a head three times its size and the
//! line's weight long.

use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{R, S, only, read_cells};

/// A place in the px of the file.
pub(crate) type P = (f64, f64);

/// A free connector of `style` through `points`, the first its begin and the last its end.
pub(crate) fn edge(style: &str, points: &[P]) -> String {
    let at = |p: &P, kind: &str| format!("<mxPoint x=\"{}\" y=\"{}\"{kind}/>", p.0, p.1);
    let (first, last) = (points[0], points[points.len() - 1]);
    let way: String = points[1..points.len() - 1].iter().map(|p| at(p, "")).collect();
    let way = if way.is_empty() { way } else { format!("<Array as=\"points\">{way}</Array>") };
    format!(
        "<mxCell id=\"e\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\">{}{}{way}</mxGeometry></mxCell>",
        at(&first, " as=\"sourcePoint\""),
        at(&last, " as=\"targetPoint\"")
    )
}

/// The connector of `style` through `points` as the reader makes it, with the read.
pub(crate) fn connector(style: &str, points: &[P]) -> (Arc<Shape>, Read) {
    let read = read_cells(&edge(style, points));
    (only(&read), read)
}

/// A place of the connector's frame on the page, in the px of the file: the page is 11 inches high.
pub(crate) fn px(shape: &Shape, (x, y): P) -> P {
    let s = S(shape);
    let (sin, cos) = s.n("Angle").sin_cos();
    let (dx, dy) = (x - s.n("LocPinX"), y - s.n("LocPinY"));
    ((s.n("PinX") + dx * cos - dy * sin) * 100.0, (11.0 - s.n("PinY") - dx * sin - dy * cos) * 100.0)
}

/// The rows of the outline, the second `Geometry` section.
pub(crate) fn outline(shape: &Shape) -> Vec<R> {
    let sections = S(shape).geo();
    assert_eq!(sections.len(), 2, "the route and the outline");
    sections[1].rows()
}

/// The type of each row of the outline and where it ends, in the px of the file.
pub(crate) fn drawn(shape: &Shape) -> Vec<(String, P)> {
    outline(shape).iter().map(|row| (row.kind.clone(), px(shape, (row.cells["X"], row.cells["Y"])))).collect()
}

/// `got` is the closed figure or the line through `want`, whose rows are a move and lines.
pub(crate) fn assert_lines(got: &[(String, P)], want: &[P], what: &str) {
    let kinds: Vec<&str> = got.iter().map(|(kind, _)| kind.as_str()).collect();
    let lines: Vec<&str> = (0..want.len()).map(|at| if at == 0 { "MoveTo" } else { "LineTo" }).collect();
    assert_eq!(kinds, lines, "{what}: {got:?}");
    for (at, ((_, got), want)) in got.iter().zip(want).enumerate() {
        assert_near(*got, *want, &format!("{what}: point {at}"));
    }
}

/// The two places are one, to a hundred-thousandth of a px.
pub(crate) fn assert_near(got: P, want: P, what: &str) {
    assert!((got.0 - want.0).abs() < 1e-5 && (got.1 - want.1).abs() < 1e-5, "{what}: {got:?} is not {want:?}");
}

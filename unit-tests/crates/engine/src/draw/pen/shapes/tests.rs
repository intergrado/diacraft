use kurbo::Point;

use super::arc_row;
use crate::draw::shapeops::CRow;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

#[test]
fn an_arc_of_a_bow_is_an_elliptical_arc_of_equal_axes_through_the_arcs_middle() {
    // A bow is positive to the right of the way the arc goes: going right it is below, going up it is to the right.
    for (from, to, bow, mid) in [
        (p(0.0, 0.0), p(4.0, 0.0), 1.0, p(2.0, -1.0)),
        (p(0.0, 0.0), p(4.0, 0.0), -1.0, p(2.0, 1.0)),
        (p(1.0, 1.0), p(1.0, 3.0), 0.5, p(1.5, 2.0)),
        (p(4.0, 0.0), p(0.0, 0.0), 1.0, p(2.0, 1.0)),
    ] {
        assert_eq!(arc_row(from, to, bow), CRow::EllipticalArc { to, mid, angle: 0.0, ratio: 1.0 }, "{from:?} to {to:?} bow {bow}");
    }
}

#[test]
fn a_bow_too_small_to_leave_the_chord_is_a_straight_segment() {
    let (from, to) = (p(0.0, 0.0), p(4.0, 0.0));
    for bow in [0.0, 1.0e-12, -1.0e-12, f64::NAN, f64::INFINITY] {
        assert_eq!(arc_row(from, to, bow), CRow::Line(to), "bow {bow}");
    }
    assert_eq!(arc_row(from, from, 1.0), CRow::Line(from), "no chord");
}

use kurbo::Point;

use super::turned;
use crate::draw::pen::freeform::nurbs_row;
use crate::draw::shapeops::CRow;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

/// The two cubics of a curve that runs from (0, 0) to (6, 0).
fn cubics() -> [[Point; 4]; 2] {
    [[p(0.0, 0.0), p(1.0, 2.0), p(2.0, 2.0), p(3.0, 0.0)], [p(3.0, 0.0), p(4.0, -2.0), p(5.0, -2.0), p(6.0, 0.0)]]
}

#[test]
fn a_line_and_an_arc_turn_round_with_the_far_end_first_and_the_bow_on_the_other_side_of_the_way() {
    let rows = [CRow::Line(p(2.0, 0.0)), CRow::Arc { to: p(2.0, 2.0), bow: 0.5 }];
    let want = vec![CRow::Move(p(2.0, 2.0)), CRow::Arc { to: p(2.0, 0.0), bow: -0.5 }, CRow::Line(p(0.0, 0.0))];
    assert_eq!(turned(p(0.0, 0.0), &rows), Some(want));
}

#[test]
fn an_elliptical_arc_turns_round_through_the_same_control_point() {
    let arc = |to, mid| CRow::EllipticalArc { to, mid, angle: 0.0, ratio: 1.0 };
    let rows = [CRow::Line(p(2.0, 0.0)), arc(p(2.0, 2.0), p(3.0, 1.0))];
    let want = vec![CRow::Move(p(2.0, 2.0)), arc(p(2.0, 0.0), p(3.0, 1.0)), CRow::Line(p(0.0, 0.0))];
    assert_eq!(turned(p(0.0, 0.0), &rows), Some(want));
}

#[test]
fn the_curve_of_the_freeform_tool_turns_into_the_chain_of_its_cubics_turned_round() {
    let forward = cubics();
    let backward = [[p(6.0, 0.0), p(5.0, -2.0), p(4.0, -2.0), p(3.0, 0.0)], [p(3.0, 0.0), p(2.0, 2.0), p(1.0, 2.0), p(0.0, 0.0)]];
    let row = nurbs_row(&forward).expect("a curve");
    let want = vec![CRow::Move(p(6.0, 0.0)), nurbs_row(&backward).expect("a curve")];
    assert_eq!(turned(p(0.0, 0.0), &[row]), Some(want));
}

#[test]
fn turning_twice_gives_the_stroke_back() {
    let curve = nurbs_row(&cubics()).expect("a curve");
    let stroke = [CRow::Line(p(1.0, 1.0)), CRow::Arc { to: p(3.0, 1.0), bow: -0.25 }, curve];
    let once = turned(p(0.0, 0.0), &stroke).expect("turned");
    let end = p(6.0, 0.0);
    assert_eq!(once.first(), Some(&CRow::Move(end)));
    let twice = turned(end, &once[1..]).expect("turned back");
    let mut want = vec![CRow::Move(p(0.0, 0.0))];
    want.extend(stroke);
    assert_eq!(twice, want);
}

#[test]
fn a_row_with_no_turned_form_is_refused() {
    let ellipse = CRow::Ellipse { centre: p(1.0, 1.0), first: p(2.0, 1.0), second: p(1.0, 2.0) };
    assert_eq!(turned(p(0.0, 0.0), &[ellipse]), None);
    assert_eq!(turned(p(0.0, 0.0), &[]), None, "no segment, nothing to turn");
    let cubic = CRow::Cubic { c1: p(1.0, 1.0), c2: p(2.0, 1.0), to: p(3.0, 0.0) };
    assert_eq!(turned(p(0.0, 0.0), &[CRow::Line(p(1.0, 0.0)), cubic]), None);
}

#[test]
fn a_nurbs_row_that_is_not_a_chain_of_cubics_of_weight_one_is_refused() {
    let Some(CRow::Nurbs { to, knots, last_knot, degree, points }) = nurbs_row(&cubics()) else { panic!("a curve") };
    let weighted: Vec<(Point, f64, f64)> = points.iter().map(|(at, knot, _)| (*at, *knot, 2.0)).collect();
    let heavy = CRow::Nurbs { to, knots, last_knot, degree, points: weighted };
    assert_eq!(turned(p(0.0, 0.0), &[heavy]), None, "a weight that is not 1");
    let quadratic = CRow::Nurbs { to, knots, last_knot, degree: 2.0, points: points.clone() };
    assert_eq!(turned(p(0.0, 0.0), &[quadratic]), None, "a degree that is not 3");
    let short = CRow::Nurbs { to, knots, last_knot, degree, points: points[..4].to_vec() };
    assert_eq!(turned(p(0.0, 0.0), &[short]), None, "a control polygon that is not whole cubics");
}

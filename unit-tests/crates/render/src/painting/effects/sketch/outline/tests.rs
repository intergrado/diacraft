use diacraft_geom::{GeomRow, Nurbs, NurbsPoint, Polyline};
use kurbo::{Point, Size};

use super::*;

fn move_to(x: f64, y: f64) -> GeomRow {
    GeomRow::MoveTo { x, y }
}

fn line_to(x: f64, y: f64) -> GeomRow {
    GeomRow::LineTo { x, y }
}

fn of(rows: &[GeomRow], rounding: f64, amount: u8) -> Vec<Run> {
    runs(rows, Size::new(4.0, 4.0), rounding, amount)
}

/// The points of a side, its two ends too.
fn points(side: &Side) -> Vec<Point> {
    (0..=side.steps).map(|i| side.point(i)).collect()
}

fn near(a: Point, b: (f64, f64)) -> bool {
    a.distance(Point::new(b.0, b.1)) < 1.0e-9
}

fn a_box() -> Vec<GeomRow> {
    vec![move_to(0.0, 0.0), line_to(3.0, 0.0), line_to(3.0, 2.0), line_to(0.0, 2.0), line_to(0.0, 0.0)]
}

#[test]
fn a_box_is_four_sides_of_equal_steps_and_closed() {
    let found = of(&a_box(), 0.0, 5);
    assert_eq!(found.len(), 1);
    assert!(found[0].closed);
    assert_eq!(found[0].sides.len(), 4);
    assert!(found[0].sides.iter().all(|s| s.steps == 6), "one step more than the amount");
    assert_eq!(points(&found[0].sides[0]), (0..=6).map(|i| Point::new(f64::from(i) * 0.5, 0.0)).collect::<Vec<_>>());
}

#[test]
fn an_open_line_of_three_sides_has_three_steps_at_least_and_is_open() {
    let rows = [move_to(0.0, 0.0), line_to(1.0, 0.0), line_to(1.0, 1.0), line_to(2.0, 1.0)];
    let found = of(&rows, 0.0, 0);
    assert_eq!((found[0].sides.len(), found[0].closed), (3, false));
    assert!(found[0].sides.iter().all(|s| points(s).len() == 4));
}

#[test]
fn each_piece_of_a_polyline_is_a_side() {
    let polyline = Polyline { x_is_share: false, y_is_share: false, points: vec![(1.0, 0.0), (1.0, 1.0)] };
    let found = of(&[move_to(0.0, 0.0), GeomRow::PolylineTo { x: 2.0, y: 1.0, polyline: Some(polyline) }], 0.0, 5);
    assert_eq!(found[0].sides.len(), 3);
}

#[test]
fn each_move_starts_a_path_of_its_own() {
    let rows = [move_to(0.0, 0.0), line_to(1.0, 0.0), move_to(0.0, 1.0), line_to(1.0, 1.0), line_to(1.0, 2.0)];
    let found = of(&rows, 0.0, 5);
    assert_eq!(found.iter().map(|r| r.sides.len()).collect::<Vec<_>>(), [1, 2]);
}

#[test]
fn an_arc_of_90_degrees_is_cut_at_equal_angles_into_six_points() {
    // About the origin, from (1, 0) to (0, 1): the bow is 1 less the cosine of 45 degrees.
    let bow = 1.0 - std::f64::consts::FRAC_1_SQRT_2;
    let found = of(&[move_to(1.0, 0.0), GeomRow::ArcTo { x: 0.0, y: 1.0, bow }], 0.0, 5);
    let side = &found[0].sides[0];
    let got = points(side);
    assert_eq!(got.len(), 6);
    for (i, p) in got.iter().enumerate() {
        let angle = (i as f64 * 18.0).to_radians();
        assert!(near(*p, (angle.cos(), angle.sin())), "point {i}: {p:?}");
    }
}

#[test]
fn a_straight_row_or_an_arc_of_no_chord_that_ends_where_it_began_is_no_side() {
    let arc = GeomRow::ArcTo { x: 1.0, y: 0.0, bow: 0.5 };
    let found = of(&[move_to(0.0, 0.0), line_to(1.0, 0.0), line_to(1.0, 0.0), arc, line_to(1.0, 1.0)], 0.0, 5);
    assert_eq!(found[0].sides.len(), 2);
    assert!(near(found[0].sides[1].point(0), (1.0, 0.0)) && near(found[0].sides[1].point(6), (1.0, 1.0)));
}

#[test]
fn a_box_rounded_by_half_its_height_has_two_edges_and_four_corners_and_only_the_lower_left_one_a_step_more() {
    let rows = [move_to(0.0, 0.0), line_to(0.75, 0.0), line_to(0.75, 0.5), line_to(0.0, 0.5), line_to(0.0, 0.0)];
    let found = of(&rows, 0.25, 3);
    let sides = &found[0].sides;
    // The lower edge, the two corners at the right, the upper edge, the upper left corner, the lower left corner.
    assert_eq!(sides.iter().map(|s| s.steps).collect::<Vec<_>>(), [4, 3, 3, 4, 3, 4]);
    assert!(near(sides[0].point(0), (0.25, 0.0)) && near(sides[2].point(0), (0.75, 0.25)));
    assert!(near(sides[5].point(0), (0.0, 0.25)) && near(sides[5].point(4), (0.25, 0.0)));
}

#[test]
fn a_square_rounded_into_a_circle_has_its_four_corners_alone() {
    let rows = [move_to(0.0, 0.0), line_to(0.5, 0.0), line_to(0.5, 0.5), line_to(0.0, 0.5), line_to(0.0, 0.0)];
    assert_eq!(of(&rows, 0.25, 3)[0].sides.iter().map(|s| s.steps).collect::<Vec<_>>(), [3, 3, 3, 4]);
}

#[test]
fn an_elliptical_arc_is_cut_at_equal_angles_of_its_own_parameter() {
    // The upper half of an ellipse of half-axes 2 and 1 about the origin, from its right end through its top.
    let row = GeomRow::EllipticalArcTo { x: -2.0, y: 0.0, mid_x: 0.0, mid_y: 1.0, angle: 0.0, ratio: 2.0 };
    let found = of(&[move_to(2.0, 0.0), row], 0.0, 5);
    let side = &found[0].sides[0];
    // 7 x 180 / 90 = 14, which counts as 13, less 1.
    assert_eq!(side.steps, 12);
    let at = |i: usize| (2.0 * (i as f64 * 15.0).to_radians().cos(), (i as f64 * 15.0).to_radians().sin());
    assert!((0..=12).all(|i| near(side.point(i), at(i))), "{:?}", points(side));
}

#[test]
fn a_whole_ellipse_is_one_closed_side_of_4a_plus_7_steps_from_its_right_end() {
    let row = GeomRow::Ellipse { x: 2.0, y: 1.0, first_x: 4.0, first_y: 1.0, second_x: 2.0, second_y: 2.0 };
    let found = of(&[row], 0.0, 5);
    assert_eq!((found.len(), found[0].sides.len(), found[0].closed), (1, 1, true));
    let side = &found[0].sides[0];
    assert_eq!(points(side).len(), 28);
    assert!(near(side.point(0), (4.0, 1.0)));
    assert!(side.point(1).y > 1.0, "counterclockwise: {:?}", side.point(1));
}

#[test]
fn a_nurbs_row_and_a_spline_have_three_steps_more_than_the_amount_in_each_span() {
    let inner = [(1.0, 1.0), (2.0, 1.0)].map(|(x, y)| NurbsPoint { x, y, knot: 0.0, weight: 1.0 });
    let nurbs = Nurbs { last_knot: 1.0, degree: 3.0, x_is_share: false, y_is_share: false, points: inner.to_vec() };
    let row = GeomRow::NurbsTo { x: 3.0, y: 0.0, second_last_knot: 0.0, last_weight: 1.0, first_knot: 0.0, first_weight: 1.0, nurbs: Some(nurbs) };
    let found = of(&[move_to(0.0, 0.0), row], 0.0, 5);
    let side = &found[0].sides[0];
    assert_eq!((found[0].sides.len(), side.steps), (1, 8));
    assert!(near(side.point(0), (0.0, 0.0)) && near(side.point(8), (3.0, 0.0)));
    assert!(near(side.point(4), (1.5, 0.75)), "{:?}", side.point(4));
}

#[test]
fn a_nurbs_row_or_a_spline_of_degree_1_is_one_side_however_many_straight_pieces_draw_it() {
    // Two spans and weights 1: the side is cut at 7 equal steps of the parameter, two a span more than the amount, and passes its bend
    // between two of its points.
    let bend = NurbsPoint { x: 1.0, y: 1.0, knot: 0.0, weight: 1.0 };
    let nurbs = Nurbs { last_knot: 2.0, degree: 1.0, x_is_share: false, y_is_share: false, points: vec![bend] };
    let nurbs_to =
        GeomRow::NurbsTo { x: 2.0, y: 0.0, second_last_knot: 1.0, last_weight: 1.0, first_knot: 0.0, first_weight: 1.0, nurbs: Some(nurbs) };
    let start = GeomRow::SplineStart { x: 1.0, y: 1.0, second_knot: 0.0, first_knot: 0.0, last_knot: 2.0, degree: 1.0 };
    let spline = vec![start, GeomRow::SplineKnot { x: 2.0, y: 0.0, knot: 1.0 }];
    for rows in [vec![nurbs_to], spline] {
        let found = of(&[vec![move_to(0.0, 0.0)], rows].concat(), 0.0, 5);
        assert_eq!(found[0].sides.iter().map(|s| s.steps).collect::<Vec<_>>(), [7]);
        let side = &found[0].sides[0];
        assert!(near(side.point(0), (0.0, 0.0)) && near(side.point(7), (2.0, 0.0)));
        assert!(points(side).iter().all(|p| !near(*p, (1.0, 1.0))), "the bend is between two points: {:?}", points(side));
    }
}

#[test]
fn a_rounded_box_runs_edge_then_corner_and_its_first_corner_comes_last() {
    let found = of(&a_box(), 0.5, 5);
    let sides = &found[0].sides;
    assert_eq!(sides.len(), 8);
    assert!(sides.iter().all(|s| s.steps == 6), "the corners of a box as drawn have the steps of a side");
    assert!(near(sides[0].point(0), (0.5, 0.0)) && near(sides[0].point(6), (2.5, 0.0)));
    assert!(near(sides[1].point(0), (2.5, 0.0)) && near(sides[1].point(6), (3.0, 0.5)));
    assert!(near(sides[1].point(3), (2.5 + 0.5 * std::f64::consts::FRAC_1_SQRT_2, 0.5 - 0.5 * std::f64::consts::FRAC_1_SQRT_2)));
    assert!(near(sides[7].point(0), (0.0, 0.5)) && near(sides[7].point(6), (0.5, 0.0)));
}

#[test]
fn the_corner_of_an_open_line_has_the_steps_of_an_arc_of_its_angle() {
    let rows = [move_to(0.0, 0.0), line_to(2.0, 0.0), line_to(2.0, 2.0)];
    let found = of(&rows, 0.5, 5);
    let sides = &found[0].sides;
    assert_eq!(sides.iter().map(|s| s.steps).collect::<Vec<_>>(), [6, 5, 6], "edge, corner of 90 degrees, edge");
    assert!(near(sides[0].point(0), (0.0, 0.0)) && near(sides[2].point(6), (2.0, 2.0)));
}

#[test]
fn a_corner_of_a_closed_outline_that_is_no_box_has_the_steps_of_an_arc() {
    let rows = [move_to(0.0, 0.0), line_to(4.0, 0.0), line_to(0.0, 4.0), line_to(0.0, 0.0)];
    let found = of(&rows, 0.25, 5);
    // The corners turn by 135, 135 and 90 degrees: 7 x 135 / 90 = 10.5, cut to 10, less 1. The last is the lower left quarter.
    assert_eq!(found[0].sides.iter().map(|s| s.steps).collect::<Vec<_>>(), [6, 9, 6, 9, 6, 6]);
}

#[test]
fn a_box_that_is_not_drawn_from_its_lower_left_corner_has_a_step_more_at_that_corner_only() {
    let rows = [move_to(3.0, 0.0), line_to(3.0, 2.0), line_to(0.0, 2.0), line_to(0.0, 0.0), line_to(3.0, 0.0)];
    // Corners at (3, 2), (0, 2), (0, 0) and then (3, 0).
    let found = of(&rows, 0.5, 5);
    let corners: Vec<usize> = found[0].sides.iter().skip(1).step_by(2).map(|s| s.steps).collect();
    assert_eq!(corners, [5, 5, 6, 5]);
}

#[test]
fn a_corner_beside_an_arc_is_a_side_of_its_own_and_the_arc_is_shorter() {
    // The arc bulges by half an inch to the right: a circle of radius 1.25 round (1.25, 1).
    let rows = [move_to(0.0, 0.0), line_to(2.0, 0.0), GeomRow::ArcTo { x: 2.0, y: 2.0, bow: 0.5 }, line_to(0.0, 2.0)];
    let found = of(&rows, 0.25, 5);
    let sides = &found[0].sides;
    assert_eq!(sides.len(), 5, "edge, corner, arc, corner, edge");
    for (one, next) in sides.iter().zip(&sides[1..]) {
        assert!(one.point(one.steps).distance(next.point(0)) < 1.0e-6, "each side begins where the one before it ends");
    }
    assert!(near(sides[0].point(0), (0.0, 0.0)) && near(sides[4].point(6), (0.0, 2.0)), "the ends of an open path stay");
    assert!(
        points(&sides[2]).iter().all(|at| (at.distance(Point::new(1.25, 1.0)) - 1.25).abs() < 1.0e-9),
        "what is left of the arc is on its circle"
    );
    // The middle of the first corner is 0.25 above the edge and 0.25 inside the circle of the arc.
    let middle = Point::new(1.25 + (1.0_f64 - 0.75 * 0.75).sqrt(), 0.25);
    assert!(points(&sides[1]).iter().all(|at| (at.distance(middle) - 0.25).abs() < 1.0e-6), "{:?}", points(&sides[1]));
}

#[test]
fn a_corner_beside_a_bezier_row_shortens_the_curve() {
    let rows = [
        move_to(0.0, 0.0),
        line_to(2.0, 0.0),
        GeomRow::RelCubBezTo { x: 0.5, y: 0.5, c1_x: 0.7, c1_y: 0.1, c2_x: 0.7, c2_y: 0.4 },
        line_to(0.0, 2.0),
    ];
    let found = of(&rows, 0.1, 5);
    let sides = &found[0].sides;
    assert_eq!(sides.len(), 5);
    assert!(sides.iter().zip(&sides[1..]).all(|(one, next)| one.point(one.steps).distance(next.point(0)) < 1.0e-9));
}

#[test]
fn a_corner_beside_a_nurbs_row_stays() {
    let nurbs = Nurbs {
        last_knot: 1.0,
        degree: 2.0,
        x_is_share: false,
        y_is_share: false,
        points: vec![NurbsPoint { x: 2.5, y: 1.0, knot: 0.0, weight: 1.0 }],
    };
    let row = GeomRow::NurbsTo { x: 2.0, y: 2.0, second_last_knot: 0.0, last_weight: 1.0, first_knot: 0.0, first_weight: 1.0, nurbs: Some(nurbs) };
    // The corner between the two lines at the end is rounded all the same.
    let rows = [move_to(0.0, 0.0), line_to(2.0, 0.0), row, line_to(0.0, 2.0), line_to(0.0, 1.0)];
    assert_eq!(of(&rows, 0.25, 5)[0].sides.len(), 5, "edge, curve, edge, corner, edge");
}

#[test]
fn a_corner_between_two_lines_is_a_side_of_its_own_in_a_path_with_a_curve() {
    // The lower edge runs on into half a circle, and that into the upper edge: the corners are the two at the left.
    let rows = [move_to(0.0, 0.0), line_to(2.0, 0.0), GeomRow::ArcTo { x: 2.0, y: 2.0, bow: 1.0 }, line_to(0.0, 2.0), line_to(0.0, 0.0)];
    let found = of(&rows, 0.5, 5);
    let sides = &found[0].sides;
    // The lower edge, the half circle, the upper edge, the corner at the upper left, the left edge, the corner at the lower left, which has a step more.
    assert_eq!(sides.iter().map(|s| s.steps).collect::<Vec<_>>(), [6, 12, 6, 5, 6, 6]);
    assert!(near(sides[0].point(0), (0.5, 0.0)) && near(sides[0].point(6), (2.0, 0.0)));
    assert!(near(sides[2].point(6), (0.5, 2.0)) && near(sides[3].point(5), (0.0, 1.5)));
    assert!(near(sides[4].point(6), (0.0, 0.5)) && near(sides[5].point(6), (0.5, 0.0)));
    assert!(found[0].closed);
}

#[test]
fn rows_that_draw_nothing_make_no_side() {
    assert!(of(&[line_to(1.0, 1.0)], 0.0, 5).is_empty(), "no pen");
    assert!(of(&[move_to(0.0, 0.0)], 0.0, 5).is_empty());
    assert!(of(&[], 0.0, 5).is_empty());
}

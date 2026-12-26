//! Wide arrows and pairs of lines along routes with bends.

use super::drawn::{P, assert_lines, assert_near, connector, drawn, outline, px};

/// Down and across four times: three bends, a right turn, a left one and a right one.
const STEPS: [P; 5] = [(100.0, 100.0), (200.0, 100.0), (200.0, 200.0), (300.0, 200.0), (300.0, 300.0)];

#[test]
fn one_bend_has_a_sharp_corner_at_each_side_where_the_corners_are_not_round() {
    let (shape, _) = connector("shape=flexArrow;endArrow=none;rounded=0;width=20;", &[(100.0, 100.0), (300.0, 100.0), (300.0, 300.0)]);
    let want = [
        (100.5, 100.0),
        (100.5, 90.0),
        (100.5, 90.0),
        (310.0, 90.0),
        (310.0, 299.5),
        (310.0, 299.5),
        (300.0, 299.5),
        (290.0, 299.5),
        (290.0, 299.5),
        (290.0, 110.0),
        (100.5, 110.0),
        (100.5, 110.0),
        (100.5, 100.0),
    ];
    assert_lines(&drawn(&shape), &want, "one bend");
}

#[test]
fn three_bends_and_two_heads_follow_the_route_on_both_sides() {
    let (shape, _) = connector("shape=flexArrow;startArrow=classic;endArrow=classic;rounded=0;width=20;", &STEPS);
    // Each head is 20 + 20 + 1 wide and 3 x 6 + 1 long.
    let want = [
        (100.5, 100.0),
        (119.5, 79.5),
        (119.5, 90.0),
        (210.0, 90.0),
        (210.0, 190.0),
        (310.0, 190.0),
        (310.0, 280.5),
        (320.5, 280.5),
        (300.0, 299.5),
        (279.5, 280.5),
        (290.0, 280.5),
        (290.0, 210.0),
        (190.0, 210.0),
        (190.0, 110.0),
        (119.5, 110.0),
        (119.5, 120.5),
        (100.5, 100.0),
    ];
    assert_lines(&drawn(&shape), &want, "three bends");
}

#[test]
fn a_slanted_bend_has_its_corners_on_the_line_that_halves_it() {
    // From level to 60 degrees down: the corner is half the width over the cosine of 30 degrees from the bend.
    let end = (300.0 + 200.0 * 60_f64.to_radians().cos(), 100.0 + 200.0 * 60_f64.to_radians().sin());
    let (shape, _) = connector("shape=flexArrow;endArrow=none;rounded=0;width=20;", &[(100.0, 100.0), (300.0, 100.0), end]);
    let points: Vec<P> = drawn(&shape).into_iter().map(|(_, p)| p).collect();
    let across = 10.0 / 30_f64.to_radians().cos();
    let (dx, dy) = (across * 30_f64.to_radians().sin(), across * 30_f64.to_radians().cos());
    assert_near(points[3], (300.0 + dx, 100.0 - dy), "the outer corner");
    assert_near(points[9], (300.0 - dx, 100.0 + dy), "the inner corner");
}

#[test]
fn round_corners_round_the_outer_side_of_a_bend_and_leave_the_inner_one_sharp() {
    // Round is what a connector is that does not say. The curve goes from straight across the inner corner of one leg to that of the next, and through the middle of draw.io's own, whose
    // control point is the outer corner.
    for style in ["shape=flexArrow;endArrow=none;width=20;", "shape=flexArrow;endArrow=none;width=20;rounded=1;arcSize=5;"] {
        let (shape, _) = connector(style, &[(100.0, 100.0), (300.0, 100.0), (300.0, 300.0)]);
        let rows = outline(&shape);
        let round = &rows[4];
        assert_eq!((rows[3].kind.as_str(), round.kind.as_str()), ("LineTo", "EllipticalArcTo"), "{style}");
        assert_near(px(&shape, (rows[3].cells["X"], rows[3].cells["Y"])), (290.0, 90.0), "the round begins");
        assert_near(px(&shape, (round.cells["X"], round.cells["Y"])), (310.0, 110.0), "and ends");
        assert_near(px(&shape, (round.cells["A"], round.cells["B"])), (305.0, 95.0), "through the middle of the curve");
        assert_eq!((round.cells["C"], round.cells["D"]), (0.0, 1.0), "a circle");
        assert_eq!(rows.iter().filter(|row| row.kind == "EllipticalArcTo").count(), 1, "{style}");
        let corner = rows.iter().any(|row| {
            let at = px(&shape, (row.cells["X"], row.cells["Y"]));
            (at.0 - 290.0).abs() < 1e-5 && (at.1 - 110.0).abs() < 1e-5
        });
        assert!(corner, "{style}: the inner corner is sharp");
    }
    // A turn to the left is round at the right side, which is drawn on the way back.
    let (shape, _) = connector("shape=flexArrow;endArrow=none;width=20;", &[(100.0, 300.0), (300.0, 300.0), (300.0, 100.0)]);
    let rows = outline(&shape);
    let at = rows.iter().position(|row| row.kind == "EllipticalArcTo").expect("a round corner");
    assert!(at > rows.len() / 2, "row {at}");
    assert_near(px(&shape, (rows[at].cells["X"], rows[at].cells["Y"])), (290.0, 310.0), "it ends on the first leg");
}

#[test]
fn a_pair_of_lines_bends_with_its_route() {
    let (shape, _) = connector("shape=link;rounded=0;width=20;", &STEPS);
    let rows = drawn(&shape);
    let want = [
        (100.0, 90.0),
        (210.0, 90.0),
        (210.0, 190.0),
        (310.0, 190.0),
        (310.0, 300.0),
        (290.0, 300.0),
        (290.0, 210.0),
        (190.0, 210.0),
        (190.0, 110.0),
        (100.0, 110.0),
    ];
    assert_eq!(rows.len(), want.len());
    for (at, ((_, got), want)) in rows.iter().zip(want).enumerate() {
        assert_near(*got, want, &format!("point {at}"));
    }
    assert_eq!((rows[4].0.as_str(), rows[5].0.as_str()), ("LineTo", "MoveTo"));
}

#[test]
fn a_route_that_turns_back_on_itself_has_no_endless_corner() {
    for style in ["rounded=0;", ""] {
        let (shape, _) = connector(&format!("shape=flexArrow;width=20;{style}"), &[(100.0, 100.0), (300.0, 100.0), (150.0, 100.5)]);
        for (_, p) in drawn(&shape) {
            assert!((p.0 - 300.0).abs() < 401.0 && (p.1 - 100.0).abs() < 201.0, "{style}: {p:?}");
        }
    }
}

#[test]
fn the_sides_of_a_curved_arrow_run_beside_its_curve() {
    let (shape, _) = connector("shape=flexArrow;curved=1;endArrow=none;width=20;", &[(100.0, 100.0), (300.0, 100.0), (300.0, 300.0), (500.0, 300.0)]);
    let rows = drawn(&shape);
    assert!(rows.len() > 40 && rows.len() < 200, "{} rows", rows.len());
    // The curve leaves its begin level and comes to its end level, half way up at half way across.
    // The flat end is square to the first line of the curve, which is an eighth of a piece long and all but level.
    let begin = rows[1].1;
    assert!((begin.0 - 100.5).abs() < 0.05 && (begin.1 - 90.0).abs() < 0.05, "the begin is square to the curve: {begin:?}");
    let last = rows.len() - 1;
    assert_near(rows[last].1, rows[0].1, "closed");
    let half = rows.len() / 2;
    assert!(rows[1..half].iter().zip(&rows[2..half]).all(|(a, b)| (a.1.0 - b.1.0).hypot(a.1.1 - b.1.1) < 25.0), "no leap along the left side");
    let near_middle = rows.iter().map(|(_, p)| (p.0 - 300.0).hypot(p.1 - 200.0)).fold(f64::INFINITY, f64::min);
    assert!((near_middle - 10.0).abs() < 0.8, "the sides are 10 px from the middle of the curve: {near_middle}");
}

#[test]
fn a_curve_is_cut_where_its_heads_begin_and_each_head_rides_on_the_line_from_there() {
    // The heads are 3 x 12 + 1 long, half a px from the ends. The curve comes to each end level.
    let style = "shape=flexArrow;curved=1;startArrow=classic;endArrow=classic;startSize=12;endSize=12;width=20;";
    let (shape, _) = connector(style, &[(100.0, 100.0), (300.0, 100.0), (300.0, 300.0), (500.0, 300.0)]);
    let points: Vec<P> = drawn(&shape).into_iter().map(|(_, p)| p).collect();
    let from = |p: P, end: P| (p.0 - end.0).hypot(p.1 - end.1);
    let (begin, end) = ((100.0, 100.0), (500.0, 300.0));
    assert!((from(points[0], begin) - 0.5).abs() < 1e-3, "the tip at the begin: {:?}", points[0]);
    let sides = (points.len() - 12) / 2;
    // Rows 1 and 2 are the first head's left side, and the sides of the curve follow: none of them is under a head.
    let left = &points[3..3 + sides];
    assert!(left.len() > 20, "{} places along one side", left.len());
    for p in left {
        assert!(from(*p, begin) > 36.0 && from(*p, end) > 36.0, "{p:?} is under a head");
    }
    // The base of the head stands on the curve: the two sides of the body there are 10 px from the place 37.5 px from the end.
    let base = ((points[2].0 + points[points.len() - 3].0) / 2.0, (points[2].1 + points[points.len() - 3].1) / 2.0);
    assert!((from(base, begin) - 37.5).abs() < 1e-3, "the base of the first head: {base:?}");
    assert!((from(points[2], base) - 10.0).abs() < 1e-3);
}

#[test]
fn a_curve_that_is_shorter_than_its_head_keeps_every_place_and_stays_finite() {
    let (shape, _) =
        connector("shape=flexArrow;curved=1;endArrow=classic;endSize=300;", &[(100.0, 100.0), (120.0, 100.0), (120.0, 120.0), (140.0, 120.0)]);
    assert!(drawn(&shape).iter().all(|(_, p)| p.0.is_finite() && p.1.is_finite()));
}

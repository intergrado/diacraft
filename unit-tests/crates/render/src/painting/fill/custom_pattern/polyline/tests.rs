use super::*;

const CLOSE: f64 = 1.0e-9;

fn path(points: &[(f64, f64)]) -> BezPath {
    let mut path = BezPath::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 { path.move_to(*p) } else { path.line_to(*p) }
    }
    path
}

fn only(path: &BezPath) -> Polyline {
    let mut lines = polylines(path, 0.001).unwrap();
    assert_eq!(lines.len(), 1);
    lines.remove(0)
}

/// Where a straight piece from `a` to `b` (length along the line, distance to its left) runs on paper.
fn laid(line: &Polyline, a: (f64, f64), b: (f64, f64)) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    line.lay(a.into(), b.into(), &mut |p| {
        if out.last().is_none_or(|last| last.distance(p) > CLOSE) {
            out.push(p);
        }
        Ok(())
    })
    .unwrap();
    out
}

#[track_caller]
fn assert_runs(found: &[Point], expected: &[(f64, f64)]) {
    assert!(found.len() == expected.len() && found.iter().zip(expected).all(|(p, e)| p.distance((*e).into()) < CLOSE), "{found:?}, not {expected:?}");
}

#[test]
fn a_turn_of_a_path_is_a_corner_and_the_flattened_pieces_of_a_curve_are_not() {
    let line = only(&path(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (1.0, 2.0)]));
    assert!(line.turns_within(0.5, 1.5) && !line.turns_within(1.0, 3.0) && !line.turns_within(0.0, 1.0));
    assert!(!line.turns_within(1.5, 2.5), "a point on a straight way");
    // A quarter circle that sets out along the line before it and leaves by the line after it.
    let mut curve = path(&[(0.0, 0.0), (1.0, 0.0)]);
    curve.curve_to((1.5523, 0.0), (2.0, 0.4477), (2.0, 1.0));
    curve.line_to((2.0, 2.0));
    let line = only(&curve);
    assert!(line.points.len() > 6 && !line.turns_within(0.0, line.length()));
    // One that sets out across the line is a corner where it begins.
    let mut across = path(&[(0.0, 0.0), (1.0, 0.0)]);
    across.quad_to((1.0, 1.0), (2.0, 1.0));
    assert!(only(&across).turns_within(0.9, 1.1));
}

#[test]
fn points_on_one_another_are_one_and_a_path_of_them_alone_is_no_line() {
    let line = only(&path(&[(0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (1.0, 1.0)]));
    assert_eq!(line.points.len(), 3);
    assert!(polylines(&path(&[(1.0, 1.0), (1.0, 1.0)]), 0.001).unwrap().is_empty());
}

#[test]
fn a_path_past_the_count_of_points_and_one_that_is_no_number_are_refused() {
    let long: Vec<(f64, f64)> = (0..=100_001).map(|i| (f64::from(i), 0.0)).collect();
    assert_eq!(polylines(&path(&long), 0.001).err(), Some(Why::TooMany));
    let mut curve = path(&[(0.0, 0.0)]);
    curve.curve_to((5.0e6, 5.0e6), (-5.0e6, 5.0e6), (0.0, 1.0));
    assert_eq!(polylines(&curve, 5.0e-7).err(), Some(Why::TooMany));
    assert_eq!(polylines(&path(&[(0.0, 0.0), (f64::NAN, 0.0)]), 0.001).err(), Some(Why::Unusable));
}

#[test]
fn a_piece_along_the_line_turns_its_corners() {
    let line = only(&path(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]));
    assert_runs(&laid(&line, (0.5, 0.0), (1.5, 0.0)), &[(0.5, 0.0), (1.0, 0.0), (1.0, 0.5)]);
    assert_runs(&laid(&line, (1.5, 0.0), (0.5, 0.0)), &[(1.0, 0.5), (1.0, 0.0), (0.5, 0.0)]);
    // To the left of a line that turns left it is the inside, and to the right the outside.
    assert_runs(&laid(&line, (0.5, 0.1), (1.5, 0.1)), &[(0.5, 0.1), (0.9, 0.1), (0.9, 0.5)]);
    assert_runs(&laid(&line, (0.5, -0.1), (1.5, -0.1)), &[(0.5, -0.1), (1.1, -0.1), (1.1, 0.5)]);
    // What reaches past an end of the line runs on the way the line runs there.
    assert_runs(&laid(&line, (-0.2, 0.0), (0.2, 0.0)), &[(-0.2, 0.0), (0.2, 0.0)]);
    assert_runs(&laid(&line, (1.9, 0.0), (2.3, 0.0)), &[(1.0, 0.9), (1.0, 1.3)]);
}

#[test]
fn a_piece_goes_round_a_closed_line_past_the_place_where_it_starts() {
    let mut square = path(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    square.close_path();
    let line = only(&square);
    assert!(line.closes() && (line.length() - 4.0).abs() < CLOSE);
    assert_runs(&laid(&line, (3.5, 0.0), (4.5, 0.0)), &[(0.0, 0.5), (0.0, 0.0), (0.5, 0.0)]);
    assert_runs(&laid(&line, (0.5, 0.0), (-0.5, 0.0)), &[(0.5, 0.0), (0.0, 0.0), (0.0, 0.5)]);
    assert_runs(&laid(&line, (-0.5, 0.1), (0.5, 0.1)), &[(0.1, 0.5), (0.1, 0.1), (0.5, 0.1)]);
}

#[test]
fn what_is_clear_of_the_turns_of_its_edge_is_straight() {
    let line = only(&path(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]));
    assert!(line.is_straight(0.0, 0.9, 0.1) && !line.is_straight(0.0, 0.95, 0.1) && !line.is_straight(0.5, 1.5, 0.0));
    assert!(line.is_straight(-0.5, 0.5, 0.1), "past an open end the line runs on");
    assert!(line.is_straight(1.1, 2.5, 0.1));
}

#[test]
fn the_places_and_the_ways_along_a_line_are_those_of_its_edges() {
    let line = only(&path(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]));
    assert!(line.at(0.25).distance(Point::new(0.25, 0.0)) < CLOSE && line.at(1.5).distance(Point::new(1.0, 0.5)) < CLOSE);
    assert_eq!((line.way_at(0.5), line.way_at(1.5)), (Some(Vec2::new(1.0, 0.0)), Some(Vec2::new(0.0, 1.0))));
    assert_eq!(line.way_at(1.0), Some(Vec2::new(0.0, 1.0)), "at a corner, the way on");
}

#[test]
fn a_line_that_reaches_past_what_a_target_draws_is_refused() {
    assert_eq!(polylines(&path(&[(0.0, 0.0), (1.0e8, 0.0)]), 0.001).err(), Some(Why::Unusable));
    let mut far = path(&[(0.0, 0.0)]);
    far.curve_to((1.0e200, 0.0), (0.0, 1.0e200), (1.0, 1.0));
    assert_eq!(polylines(&far, 0.001).err(), Some(Why::Unusable));
}

#[test]
fn the_first_corner_past_a_place_says_whether_a_share_turns() {
    // Corners at 1, 2 and 3.
    let line = only(&path(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0), (2.0, 2.0)]));
    for (from, to, turns) in
        [(0.0, 0.9, false), (0.5, 1.5, true), (1.0, 2.0, false), (1.1, 1.9, false), (1.5, 3.5, true), (2.5, 3.5, true), (3.0, 4.0, false)]
    {
        assert_eq!(line.turns_within(from, to), turns, "{from} to {to}");
    }
}

#[test]
fn a_leg_runs_from_corner_to_corner_and_round_a_closed_line() {
    let found = |line: &Polyline, s: f64| {
        let leg = line.leg_at(s);
        (leg.from, leg.to)
    };
    let open = only(&path(&[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (4.0, 2.0)]));
    for (s, leg) in
        [(-0.5, (f64::NEG_INFINITY, 1.0)), (0.5, (f64::NEG_INFINITY, 1.0)), (1.0, (1.0, 3.0)), (2.9, (1.0, 3.0)), (9.0, (3.0, f64::INFINITY))]
    {
        assert_eq!(found(&open, s), leg, "at {s}");
    }
    // A closed line that starts at a corner, and one that starts in the middle of a side.
    let mut square = path(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    square.close_path();
    let mut from_a_side = path(&[(0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]);
    from_a_side.close_path();
    for (line, first) in [(only(&square), 0.0), (only(&from_a_side), -0.5)] {
        for side in -4..6 {
            let from = first + f64::from(side);
            let leg = found(&line, from + 0.5);
            assert!((leg.0 - from).abs() < CLOSE && (leg.1 - from - 1.0).abs() < CLOSE, "{leg:?} at {from}");
        }
    }
    // A circle has none.
    assert_eq!(only(&kurbo::Shape::to_path(&kurbo::Circle::new((0.0, 0.0), 1.0), 1.0e-3)).leg_at(2.0), Leg::ALL);
}

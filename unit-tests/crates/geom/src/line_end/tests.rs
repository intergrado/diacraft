//! The outlines of the line ends with arcs, held to the table of points and circles.

use std::f64::consts::PI;

use kurbo::{BezPath, ParamCurveNearest as _, PathSeg, Point};

use super::*;

/// A number and its groups of points.
type Listed<'a> = (i64, &'a [&'a [(f64, f64)]]);

/// The circle through three points that are not on one line: its centre and radius.
fn circle_through(a: Point, b: Point, c: Point) -> (Point, f64) {
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    let (a2, b2, c2) = (a.x * a.x + a.y * a.y, b.x * b.x + b.y * b.y, c.x * c.x + c.y * c.y);
    let centre =
        Point::new((a2 * (b.y - c.y) + b2 * (c.y - a.y) + c2 * (a.y - b.y)) / d, (a2 * (c.x - b.x) + b2 * (a.x - c.x) + c2 * (b.x - a.x)) / d);
    (centre, centre.distance(a))
}

fn on_circle(centre: Point, radius: f64, angle: f64) -> Point {
    Point::new(centre.x + radius * angle.cos(), centre.y + radius * angle.sin())
}

fn distance_to(path: &BezPath, p: Point) -> f64 {
    path.segments().map(|s: PathSeg| s.nearest(p, 1.0e-9).distance_sq.sqrt()).fold(f64::MAX, f64::min)
}

/// The points that the outline of `number` passes through: the table's, and one more on each arc, worked out from its circle.
fn points_of(number: i64) -> Vec<Point> {
    let root5 = 5.0_f64.sqrt();
    let p = Point::new;
    // The back of 5, 17, 8 and 19, about (4, 0): the point a quarter of the way from the corner (2, 1) to the middle.
    let back = on_circle(p(4.0, 0.0), root5, f64::atan2(1.0, -2.0) + (PI - f64::atan2(1.0, -2.0)) / 2.0);
    // The back of 6 and 18, about (0, 0).
    let bulge = on_circle(p(0.0, 0.0), root5, f64::atan2(1.0, 2.0) / 2.0);
    // A side of 7 and 19, about (0, 2.5): a quarter of the way from the tip to the corner.
    let (from, to) = (-PI / 2.0, f64::atan2(-1.5, 2.0));
    let side = on_circle(p(0.0, 2.5), 2.5, from + (to - from) / 4.0);
    // A side of 8: the circle through its three points of the table.
    let (centre8, radius8) = circle_through(p(0.0, 0.0), p(1.103, 0.294), p(2.0, 1.0));
    let (a8, b8) = ((-centre8.y).atan2(-centre8.x), (1.0 - centre8.y).atan2(2.0 - centre8.x));
    let side8 = on_circle(centre8, radius8, a8 + (b8 - a8) / 4.0);
    let mirror = |q: Point| Point::new(q.x, -q.y);
    let corners = vec![p(0.0, 0.0), p(2.0, 1.0), p(2.0, -1.0)];
    let more = match number {
        5 | 17 => vec![p(1.764, 0.0), back, mirror(back), p(1.0, 0.5), p(1.0, -0.5)],
        6 | 18 => vec![p(2.236, 0.0), bulge, mirror(bulge), p(1.0, 0.5), p(1.0, -0.5)],
        7 => vec![p(1.118, 0.264), p(1.118, -0.264), side, mirror(side)],
        8 => vec![p(1.103, 0.294), p(1.103, -0.294), p(1.764, 0.0), side8, mirror(side8), back, mirror(back)],
        19 => vec![p(1.118, 0.264), p(1.118, -0.264), p(1.764, 0.0), side, mirror(side), back, mirror(back)],
        other => panic!("number {other}"),
    };
    corners.into_iter().chain(more).collect()
}

#[test]
fn the_seven_outlines_pass_through_the_points_of_the_table() {
    for number in [5, 6, 7, 8, 17, 18, 19] {
        let outline = line_end_outline(number).unwrap_or_else(|| panic!("{number} has no outline"));
        let path = outline.path();
        for point in points_of(number) {
            // The table's numbers have three places.
            assert!(distance_to(&path, point) < 1.0e-3, "{number}: {point:?} is {} off", distance_to(&path, point));
        }
        assert_eq!(outline.closed, number != 7, "{number}");
        assert_eq!(path.elements().iter().any(|e| matches!(e, kurbo::PathEl::ClosePath)), number != 7, "{number}");
        assert!(path.elements().iter().any(|e| matches!(e, kurbo::PathEl::CurveTo(..))), "{number}: no curve");
    }
}

#[test]
fn no_other_number_has_an_outline_with_arcs() {
    for number in (-1..=46).filter(|n| ![5, 6, 7, 8, 17, 18, 19].contains(n)) {
        assert_eq!(line_end_outline(number), None, "{number}");
    }
}

#[test]
fn the_arcs_have_the_centres_and_radii_of_the_table() {
    // (number, side, centre, radius)
    let root5 = 5.0_f64.sqrt();
    let table = [
        (5, 1, (4.0, 0.0), root5),
        (6, 1, (0.0, 0.0), root5),
        (7, 0, (0.0, 2.5), 2.5),
        (7, 1, (0.0, -2.5), 2.5),
        (8, 1, (4.0, 0.0), root5),
        (19, 0, (0.0, 2.5), 2.5),
        (19, 1, (4.0, 0.0), root5),
        (19, 2, (0.0, -2.5), 2.5),
    ];
    for (number, side, (x, y), r) in table {
        let curves = line_end_outline(number).expect("an outline").curves();
        let Some(LineEndCurve::Arc { centre, radius, .. }) = curves.get(side).copied() else { panic!("{number} side {side} is no arc: {curves:?}") };
        assert!(centre.distance(Point::new(x, y)) < 2.0e-3 && (radius - r).abs() < 2.0e-3, "{number} side {side}: {centre:?} {radius}");
    }
}

#[test]
fn a_side_moved_to_the_side_keeps_its_centre_and_changes_its_radius_by_the_distance() {
    // The outlines of the table run from the tip to (2, 1), over the back to (2, -1) and home: the inside is to the right of the way.
    let radius_of = |number: i64, side: usize, offset: f64| {
        let curve = line_end_outline(number).expect("an outline").curves()[side].parallel(offset);
        let LineEndCurve::Arc { radius, .. } = curve else { panic!("no arc") };
        radius
    };
    let root5 = 5.0_f64.sqrt();
    // The hollowed back of 5 is seen from the tip side of its circle, so moving inward makes it larger; the bulging back of 6 is seen from inside.
    assert!((radius_of(5, 1, -0.2) - (root5 + 0.2)).abs() < 2.0e-3);
    assert!((radius_of(6, 1, -0.2) - (root5 - 0.2)).abs() < 2.0e-3);
    assert!((radius_of(19, 0, -0.2) - 2.7).abs() < 2.0e-3);
    let curves = line_end_outline(5).expect("an outline").curves();
    let LineEndCurve::Line { from, to } = curves[0].parallel(-0.2) else { panic!("no line") };
    let along = (to - from).normalize();
    let off = Point::new(1.0, 0.0) - from;
    assert!((along.cross(off).abs() - (1.0 / 5.0_f64.sqrt() - 0.2).abs()).abs() < 1.0e-9, "{from:?} {to:?}");
}

#[test]
fn each_side_starts_where_the_one_before_ends() {
    for number in [5, 6, 7, 8, 17, 18, 19] {
        let outline = line_end_outline(number).expect("an outline");
        let mut pen = outline.start;
        for curve in outline.curves() {
            assert!(curve.point(0.0).distance(pen) < 1.0e-9, "{number}: {curve:?}");
            pen = curve.point(1.0);
        }
        if outline.closed {
            assert!(pen.distance(outline.start) < 1.0e-9, "{number}");
        }
    }
}

#[test]
fn the_points_of_an_outline_run_along_it_within_the_tolerance_asked() {
    use kurbo::{Line, ParamCurveNearest as _};
    for number in [5, 6, 7, 8, 17, 18, 19] {
        let outline = line_end_outline(number).expect("an outline");
        let points = outline.points(0.002);
        assert_eq!(points.first(), Some(&outline.start), "{number}");
        let end = if outline.closed { outline.start } else { Point::new(2.0, -1.0) };
        assert!(points.last().is_some_and(|p| p.distance(end) < 1.0e-9), "{number}: ends at {:?}", points.last());
        let path = outline.path();
        for point in &points {
            assert!(distance_to(&path, *point) < 2.0e-3, "{number}: {point:?} is off the outline");
        }
        for curve in outline.curves() {
            for step in 0..=32 {
                let p = curve.point(f64::from(step) / 32.0);
                let near = points.windows(2).map(|w| Line::new(w[0], w[1]).nearest(p, 1.0e-9).distance_sq.sqrt()).fold(f64::MAX, f64::min);
                assert!(near < 2.5e-3, "{number}: {p:?} is {near} from the polyline");
            }
        }
    }
}

/// The points of the seven outlines in points at `S` 19 points (1 point of weight at size class 6), each to 0.02 point, and their
/// mirrors below the line.
#[test]
fn the_outlines_pass_through_the_points_of_end_v23() {
    let sides_straight = [(19.0, 9.5), (28.5, 14.25)];
    let sides_slim = [(19.0, 3.966), (21.243, 5.015), (28.5, 9.5)];
    let sides_full = [(19.0, 4.660), (20.955, 5.589), (28.5, 10.171)];
    let hollowed = [(33.515, 0.0), (34.590, 9.5)];
    let bulging = [(42.485, 0.0), (41.410, 9.5)];
    let corners = [(0.0, 0.0), (38.0, 19.0)];
    let table: [Listed<'_>; 7] = [
        (5, &[&sides_straight, &hollowed, &corners]),
        (6, &[&sides_straight, &bulging, &corners]),
        (7, &[&sides_slim, &corners]),
        (8, &[&sides_full, &hollowed, &corners]),
        (17, &[&sides_straight, &hollowed, &corners]),
        (18, &[&sides_straight, &bulging, &corners]),
        (19, &[&sides_slim, &hollowed, &corners]),
    ];
    for (number, groups) in table {
        let path = line_end_outline(number).expect("an outline").path();
        for &(along, across) in groups.iter().flat_map(|group| group.iter()) {
            for across in [across, -across] {
                let point = Point::new(along / 19.0, across / 19.0);
                let off = distance_to(&path, point) * 19.0;
                assert!(off < 0.02, "{number}: ({along}, {across}) is {off} points off");
            }
        }
    }
}

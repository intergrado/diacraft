//! The B-spline against the formulas of the uniform cubic B-spline, by hand.

use kurbo::{BezPath, CubicBez, PathEl, Point};

use super::clamped;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

/// The cubics of a path that starts with a move.
fn cubics(path: &BezPath) -> Vec<CubicBez> {
    let mut last = Point::ZERO;
    path.elements()
        .iter()
        .filter_map(|el| match *el {
            PathEl::MoveTo(to) => {
                last = to;
                None
            }
            PathEl::CurveTo(a, b, to) => {
                let c = CubicBez::new(last, a, b, to);
                last = to;
                Some(c)
            }
            _ => None,
        })
        .collect()
}

fn spline(points: &[Point]) -> Vec<CubicBez> {
    let mut path = BezPath::new();
    path.move_to(points[0]);
    clamped(points, &mut path);
    cubics(&path)
}

/// `sum / by` of the weighted points.
fn mix(parts: &[(Point, f64)], by: f64) -> Point {
    (parts.iter().fold(kurbo::Vec2::ZERO, |sum, &(point, weight)| sum + point.to_vec2() * weight) / by).to_point()
}

#[track_caller]
fn same(got: &[CubicBez], want: &[[Point; 4]]) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        for (j, (a, b)) in [g.p0, g.p1, g.p2, g.p3].iter().zip(w).enumerate() {
            assert!(a.distance(*b) < 1.0e-9, "cubic {i}, point {j}: {a:?}, expected {b:?}");
        }
    }
}

#[test]
fn four_control_points_are_one_cubic_with_them() {
    let q = [p(0.0, 0.0), p(1.0, 2.0), p(3.0, -1.0), p(4.0, 0.0)];
    same(&spline(&q), &[q]);
}

#[test]
fn three_control_points_are_the_quadratic_curve() {
    let q = [p(0.0, 0.0), p(3.0, 6.0), p(6.0, 0.0)];
    same(&spline(&q), &[[q[0], p(2.0, 4.0), p(4.0, 4.0), q[2]]]);
}

#[test]
fn seven_control_points_by_hand() {
    let q = [p(0.0, 0.0), p(1.0, 4.0), p(3.0, -2.0), p(5.0, 3.0), p(6.0, -3.0), p(8.0, 1.0), p(9.0, 0.0)];
    let [a, b, c, d, e, f, g] = q;
    // Knots 0 0 0 0 1 2 3 4 4 4 4: the end spans are not uniform, the two in the middle are.
    let first = mix(&[(b, 3.0), (c, 7.0), (d, 2.0)], 12.0);
    let mid_one = mix(&[(c, 1.0), (d, 4.0), (e, 1.0)], 6.0);
    let mid_two = mix(&[(d, 2.0), (e, 7.0), (f, 3.0)], 12.0);
    let want = [
        [a, b, mix(&[(b, 1.0), (c, 1.0)], 2.0), first],
        [first, mix(&[(c, 2.0), (d, 1.0)], 3.0), mix(&[(c, 1.0), (d, 2.0)], 3.0), mid_one],
        [mid_one, mix(&[(d, 2.0), (e, 1.0)], 3.0), mix(&[(d, 1.0), (e, 2.0)], 3.0), mid_two],
        [mid_two, mix(&[(e, 1.0), (f, 1.0)], 2.0), f, g],
    ];
    same(&spline(&q), &want);
}

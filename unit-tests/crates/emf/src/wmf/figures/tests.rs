use kurbo::{BezPath, Circle, ParamCurve as _, ParamCurveNearest as _, Point, Shape as _};

use super::*;

fn path(points: &[(f64, f64)], closed: bool) -> BezPath {
    let mut out = BezPath::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 {
            out.move_to(*p);
        } else {
            out.line_to(*p);
        }
    }
    if closed {
        out.close_path();
    }
    out
}

/// How far `p` is from the closed polygon `points`.
fn off(points: &[Point], p: Point) -> f64 {
    let ring = path(&points.iter().map(|q| (q.x, q.y)).collect::<Vec<_>>(), true);
    ring.segments().map(|s| s.nearest(p, 1.0e-9).distance_sq).fold(f64::INFINITY, f64::min).sqrt()
}

#[test]
fn a_curve_is_flat_to_a_quarter_of_a_unit() {
    for radius in [3.0, 100.0, 1000.0, 30_000.0] {
        let circle = Circle::new((0.0, 0.0), radius).to_path(1.0e-6);
        let made = figures(&circle, 1 << 20).unwrap();
        assert_eq!(made.len(), 1);
        assert!(made[0].closed);
        for seg in circle.segments() {
            for i in 0..=200 {
                let p = seg.eval(f64::from(i) / 200.0);
                assert!(off(&made[0].points, p) <= 0.25, "radius {radius}: {} at {p:?}", off(&made[0].points, p));
            }
        }
    }
}

#[test]
fn a_figure_after_a_closed_one_starts_where_it_started() {
    let mut two = path(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)], true);
    two.line_to((0.0, 10.0));
    let made = figures(&two, 100).unwrap();
    assert_eq!(made.len(), 2);
    assert_eq!(made[1].points, [Point::new(0.0, 0.0), Point::new(0.0, 10.0)]);
    assert!(made[0].closed && !made[1].closed);
}

#[test]
fn a_point_that_is_no_number_is_left_out() {
    let made = figures(&path(&[(0.0, 0.0), (f64::NAN, 0.0), (f64::INFINITY, 1.0), (10.0, 10.0)], false), 100).unwrap();
    assert_eq!(made[0].points, [Point::new(0.0, 0.0), Point::new(10.0, 10.0)]);
}

#[test]
fn a_polygon_past_16_bits_is_cut_not_bent() {
    let ring = [Point::new(0.0, 0.0), Point::new(144_000.0, 0.0), Point::new(0.0, 1440.0)];
    let made = cut_polygon(&ring);
    assert!(made.iter().all(|p| p.x.abs() <= 32_767.0 && p.y.abs() <= 32_767.0), "{made:?}");
    let want = 1440.0 * (1.0 - 32_767.0 / 144_000.0);
    assert!(made.iter().any(|p| p.x == 32_767.0 && (p.y - want).abs() < 1.0e-6), "{made:?}");
    assert!(made.contains(&Point::new(0.0, 1440.0)));
}

#[test]
fn a_polygon_wholly_past_16_bits_is_nothing() {
    let ring = [Point::new(40_000.0, 0.0), Point::new(50_000.0, 0.0), Point::new(40_000.0, 10.0)];
    assert!(cut_polygon(&ring).is_empty());
}

#[test]
fn a_line_that_leaves_and_returns_is_cut_into_its_pieces() {
    let line = [Point::new(0.0, 0.0), Point::new(100_000.0, 0.0), Point::new(100_000.0, 10.0), Point::new(0.0, 10.0)];
    let made = cut_line(&line);
    assert_eq!(made, [vec![Point::new(0.0, 0.0), Point::new(32_767.0, 0.0)], vec![Point::new(32_767.0, 10.0), Point::new(0.0, 10.0)]]);
}

#[test]
fn points_are_whole_units_and_none_repeats_the_one_before() {
    let points = [Point::new(0.4, 0.0), Point::new(0.0, 0.4), Point::new(1.5, -1.5), Point::new(2.0, -2.0)];
    assert_eq!(whole(&points), [[0, 0], [2, -2]]);
}

#[test]
fn a_path_of_more_points_than_asked_for_is_not_held() {
    let line = path(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)], false);
    assert!(figures(&line, 4).is_some());
    assert!(figures(&line, 3).is_none());
}

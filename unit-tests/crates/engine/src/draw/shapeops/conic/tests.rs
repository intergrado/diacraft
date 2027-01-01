use std::f64::consts::{FRAC_PI_2, SQRT_2};

use super::super::runs::arc_cubics;
use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

/// The circle of radius 2 about the origin as one `Ellipse` row.
fn circle() -> Vec<Conic> {
    conics_of(&[CRow::Ellipse { centre: p(0.0, 0.0), first: p(2.0, 0.0), second: p(0.0, 2.0) }])
}

#[test]
fn a_point_is_held_by_an_arc_only_on_it_and_within_its_sweep() {
    // The upper half of the circle of radius 1, from (1, 0) to (-1, 0): a positive bow is to the right of the way.
    let upper = conics_of(&[CRow::Move(p(1.0, 0.0)), CRow::Arc { to: p(-1.0, 0.0), bow: 1.0 }]);
    assert_eq!(upper.len(), 1);
    assert!(upper[0].holds(p(0.0, 1.0)) && upper[0].holds(p(1.0, 0.0)) && upper[0].holds(p(-1.0, 0.0)));
    assert!(!upper[0].holds(p(0.0, -1.0)), "the other half of the circle");
    assert!(!upper[0].holds(p(0.0, 0.5)), "inside the circle");
    assert!(upper[0].holds(p(0.0, 1.0 + MERGE)), "an end that was moved onto another path");
}

#[test]
fn a_row_that_draws_its_chord_is_no_arc() {
    let flat = conics_of(&[CRow::Move(p(0.0, 0.0)), CRow::Arc { to: p(1.0, 0.0), bow: 0.0 }]);
    let in_a_line = conics_of(&[CRow::Move(p(0.0, 0.0)), CRow::EllipticalArc { to: p(2.0, 0.0), mid: p(1.0, 0.0), angle: 0.0, ratio: 1.0 }]);
    let squashed = conics_of(&[CRow::Ellipse { centre: p(0.0, 0.0), first: p(1.0, 0.0), second: p(2.0, 0.0) }]);
    assert!(flat.is_empty() && in_a_line.is_empty() && squashed.is_empty());
}

#[test]
fn the_axes_of_an_ellipse_are_read_off_any_two_conjugate_half_diameters() {
    assert_eq!(axes(Vec2::new(2.0, 0.0), Vec2::new(0.0, 2.0)), (0.0, 1.0), "a circle");
    // Wider than high, and higher than wide: the angle is that of the axis the ratio is measured from.
    let (angle, ratio) = axes(Vec2::new(2.0, 0.0), Vec2::new(0.0, 0.5));
    assert!(angle.abs() < 1.0e-12 && (ratio - 4.0).abs() < 1.0e-12, "{angle} {ratio}");
    let (angle, ratio) = axes(Vec2::new(0.5, 0.0), Vec2::new(0.0, 2.0));
    assert!((angle.abs() - FRAC_PI_2).abs() < 1.0e-12 && (ratio - 4.0).abs() < 1.0e-12, "{angle} {ratio}");
    // Two half-diameters that are not at right angles: the points they draw lie on the ellipse that the axes name.
    let (u, v) = (Vec2::new(2.0, 0.0), Vec2::new(1.0, 1.0));
    let (angle, ratio) = axes(u, v);
    let along = Vec2::new(angle.cos(), angle.sin());
    let across = Vec2::new(-angle.sin(), angle.cos());
    // The two axes of this ellipse: their squares add to those of the half-diameters, and their product is the area.
    let major = ((u.hypot2() + v.hypot2() + ((u.hypot2() + v.hypot2()).powi(2) - 4.0 * u.cross(v).powi(2)).sqrt()) / 2.0).sqrt();
    let minor = u.cross(v).abs() / major;
    assert!((ratio - major / minor).abs() < 1.0e-9, "{ratio}");
    for t in [0.0, 1.0, 2.5] {
        let point = u * f64::cos(t) + v * f64::sin(t);
        let out = (point.dot(along) / major).hypot(point.dot(across) / minor);
        assert!((out - 1.0).abs() < 1.0e-9, "{out}");
    }
}

/// The quarter of `circle()` from (2, 0) to (0, 2), as the cubics that draw an arc: it stands 2 less the root of 2 off its chord.
fn quarter() -> Run {
    let start = p(2.0, 0.0);
    let cubics = arc_cubics(start, p(0.0, 2.0), 2.0 - SQRT_2);
    Run { start, segs: cubics.iter().map(|c| Seg::Cubic(c.p1, c.p2, c.p3)).collect() }
}

#[test]
fn a_run_on_an_arc_gives_the_row_through_the_point_half_way_round_either_way() {
    for (run, end) in [(quarter(), p(0.0, 2.0)), (quarter().reversed(), p(2.0, 0.0))] {
        let Some(CRow::EllipticalArc { to, mid, angle, ratio }) = row_along(&run, &circle()) else { panic!("an arc") };
        assert_eq!((angle, ratio), (0.0, 1.0));
        assert!(to.distance(end) < 1.0e-9 && mid.distance(p(SQRT_2, SQRT_2)) < 1.0e-6, "{to:?} {mid:?}");
    }
}

#[test]
fn a_straight_a_closed_and_an_off_the_arc_run_give_no_row() {
    let on = circle();
    let straight = Run { start: p(2.0, 0.0), segs: vec![Seg::Line(p(0.0, 2.0))] };
    let off = Run { start: p(2.0, 0.0), segs: vec![Seg::Cubic(p(2.0, 2.0), p(2.0, 2.0), p(0.0, 2.0))] };
    let ring = Run { start: p(2.0, 0.0), segs: vec![Seg::Cubic(p(3.0, 3.0), p(1.0, 3.0), p(2.0, 0.0))] };
    for (what, run) in [("straight", straight), ("off the circle", off), ("closed", ring), ("nothing", Run { start: p(0.0, 0.0), segs: vec![] })] {
        assert!(row_along(&run, &on).is_none(), "{what}");
    }
}

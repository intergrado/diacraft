use super::*;

fn size() -> Size {
    Size::new(4.0, 2.0)
}

#[test]
fn a_line_splits_in_the_middle_and_its_nearest_point_is_the_foot() {
    let (a, b) = (Point::new(0.0, 0.0), Point::new(4.0, 0.0));
    let near = nearest_on(a, &CRow::Line(b), Point::new(1.0, 0.5), size()).unwrap();
    assert!((near.u - 0.25).abs() < 1e-12 && (near.dist - 0.5).abs() < 1e-12);
    let (first, second, at) = split(a, &CRow::Line(b), 0.25, size()).unwrap();
    assert_eq!((first, second), (CRow::Line(Point::new(1.0, 0.0)), CRow::Line(b)));
    assert_eq!(at, Point::new(1.0, 0.0));
    assert!(split(a, &CRow::Line(b), 0.0, size()).is_none() && split(a, &CRow::Line(b), 1.0, size()).is_none());
}

#[test]
fn an_arc_split_in_two_keeps_its_curve_and_its_sweep() {
    let (a, b) = (Point::new(0.0, 0.0), Point::new(2.0, 0.0));
    let arc = CRow::Arc { to: b, bow: 0.5 };
    let whole = circular_arc(a, b, 0.5, size()).unwrap();
    let (first, second, at) = split(a, &arc, 0.5, size()).unwrap();
    let (CRow::Arc { bow: x, .. }, CRow::Arc { bow: y, .. }) = (first, second) else { panic!("two arcs") };
    let parts = [circular_arc(a, at, x, size()).unwrap(), circular_arc(at, b, y, size()).unwrap()];
    assert!((parts[0].sweep + parts[1].sweep - whole.sweep).abs() < 1e-9);
    assert!((parts[0].radius - whole.radius).abs() < 1e-9 && (parts[0].center - whole.center).hypot() < 1e-9);
}

#[test]
fn a_bend_is_an_arc_through_the_point_wherever_it_is_and_a_line_keeps_only_its_own_middle() {
    let (a, b) = (Point::new(0.0, 0.0), Point::new(2.0, 0.0));
    let arc_at = |row: &CRow, p: Point| {
        let CRow::EllipticalArc { mid, ratio, angle, .. } = bend(a, row, p).unwrap() else { panic!("an arc") };
        (mid, ratio, angle)
    };
    for p in [Point::new(1.0, 0.02), Point::new(0.5, 0.0), Point::new(1.0, 0.5)] {
        assert_eq!(arc_at(&CRow::Line(b), p), (p, 1.0, 0.0), "`D` 1 and `C` 0, the shape's axes");
    }
    assert_eq!(bend(a, &CRow::Line(b), Point::new(1.0, 0.0)), Ok(CRow::Line(b)), "its own middle is where it is");
    let held = CRow::EllipticalArc { to: b, mid: Point::new(1.0, 0.5), angle: 0.3, ratio: 2.0 };
    assert_eq!(arc_at(&held, Point::new(1.0, 0.0)), (Point::new(1.0, 0.0), 2.0, 0.3), "an arc stays one and keeps its own");
    assert_eq!(bend(a, &CRow::Arc { to: b, bow: 0.5 }, Point::new(1.3, 0.0)), Ok(CRow::Arc { to: b, bow: 0.0 }));
    assert!(bend(a, &CRow::Line(a), Point::new(1.0, 0.5)).is_err());
}

#[test]
fn a_flat_arc_splits_into_two_flat_arcs() {
    let (a, b) = (Point::new(0.0, 0.0), Point::new(4.0, 0.0));
    let flat = CRow::EllipticalArc { to: b, mid: Point::new(1.0, 0.0), angle: 0.0, ratio: 1.0 };
    let (first, second, at) = split(a, &flat, 0.5, size()).unwrap();
    assert_eq!(at, Point::new(2.0, 0.0));
    assert_eq!(first, CRow::EllipticalArc { to: at, mid: Point::new(1.0, 0.0), angle: 0.0, ratio: 1.0 });
    assert_eq!(second, CRow::EllipticalArc { to: b, mid: Point::new(3.0, 0.0), angle: 0.0, ratio: 1.0 });
    let (first, second, _) = split(a, &CRow::Arc { to: b, bow: 0.0 }, 0.5, size()).unwrap();
    assert!(matches!((first, second), (CRow::Arc { .. }, CRow::Arc { .. })));
}

#[test]
fn an_elliptical_arc_follows_its_ends_as_the_whole_figure_would() {
    let row = CRow::EllipticalArc { to: Point::new(2.0, 0.0), mid: Point::new(1.0, 0.5), angle: 0.0, ratio: 2.0 };
    // The chord turns a quarter and doubles: the control point goes with it.
    let CRow::EllipticalArc { mid, angle, to, .. } =
        refit(&row, (Point::new(0.0, 0.0), Point::new(2.0, 0.0)), (Point::new(0.0, 0.0), Point::new(0.0, 4.0)))
    else {
        panic!("an arc")
    };
    assert!((mid - Point::new(-1.0, 2.0)).hypot() < 1e-9 && (angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12 && to == Point::new(0.0, 4.0));
}

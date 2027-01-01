use diacraft_geom::kurbo::ParamCurveNearest as _;

use super::*;

/// A box 2 wide and 1 high whose right side is an arc of this radius that bulges out.
fn box_with_an_arc(radius: f64) -> Vec<Step> {
    let sweep = 2.0 * (0.5 / radius).asin();
    let arc = Step::Arc { to: Point::new(2.0, 1.0), radii: Vec2::new(radius, radius), rotation: 0.0, sweep };
    vec![Step::Move(Point::ZERO), Step::Line(Point::new(2.0, 0.0)), arc, Step::Line(Point::new(0.0, 1.0)), Step::Close]
}

#[test]
fn an_arc_between_two_round_corners_stays_an_arc() {
    let steps = rounded(box_with_an_arc(0.625), 0.1);
    let arcs: Vec<(usize, Point, f64)> =
        steps.iter().enumerate().filter_map(|(i, s)| if let Step::Arc { to, sweep, .. } = *s { Some((i, to, sweep)) } else { None }).collect();
    let [(place, to, sweep)] = arcs[..] else { panic!("{} arcs", arcs.len()) };
    // The circles of the two corners lie within the arc: their middles are 0.4 above and below the arc's own and 0.525 from it.
    let half = (0.4_f64 / 0.525).asin();
    let middle = Point::new(2.0 - (0.625_f64 * 0.625 - 0.25).sqrt(), 0.5);
    assert!(to.distance(middle + Vec2::from_angle(half) * 0.625) < 1.0e-5, "{to:?}");
    assert!((sweep - 2.0 * half).abs() < 1.0e-2, "{sweep}");
    // The step before it ends where it begins.
    assert!(end_of(&steps[place - 1]).is_some_and(|from| from.distance(middle + Vec2::from_angle(-half) * 0.625) < 1.0e-5));
    assert!(matches!(steps.last(), Some(Step::Close)));
}

#[test]
fn a_run_with_a_curve_and_a_straight_corner_is_rounded_at_that_corner() {
    // The arc runs on from both long sides: two corners are left.
    let steps = rounded(box_with_an_arc(0.5), 0.1);
    assert_eq!(steps.iter().filter(|s| matches!(s, Step::Cubic(..))).count(), 2);
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::Arc { to, sweep, .. } if *to == Point::new(2.0, 1.0) && (sweep - std::f64::consts::PI).abs() < 1.0e-9))
    );
}

#[test]
fn a_run_with_no_corner_and_a_radius_of_none_leave_the_steps() {
    let open = |radius: f64| {
        let steps = vec![Step::Move(Point::ZERO), Step::Cubic(Point::new(1.0, 1.0), Point::new(2.0, 1.0), Point::new(3.0, 0.0))];
        rounded(steps, radius)
    };
    assert_eq!(open(0.1).len(), 2);
    assert_eq!(rounded(box_with_an_arc(0.625), 0.0).len(), 5);
    assert_eq!(rounded(box_with_an_arc(0.625), f64::NAN).len(), 5);
}

#[test]
fn the_middle_of_a_turned_ellipse_is_found_from_its_ends() {
    let (radii, rotation, center) = (Vec2::new(2.0, 1.0), 0.4_f64, Point::new(3.0, -1.0));
    for sweep in [0.5, 2.0, 4.0, -1.0, -5.0] {
        let arc = Arc::new(center, radii, 0.7, sweep, rotation);
        let at = |angle: f64| {
            let (x, y) = (radii.x * angle.cos(), radii.y * angle.sin());
            center + Vec2::new(x * rotation.cos() - y * rotation.sin(), x * rotation.sin() + y * rotation.cos())
        };
        let found = around(at(0.7), at(0.7 + sweep), radii, rotation, sweep);
        assert!(found.center.distance(arc.center) < 1.0e-9 && (found.start_angle - 0.7).abs() < 1.0e-9, "{found:?} for {sweep}");
    }
}

#[test]
fn an_arc_of_no_use_leaves_its_run_as_it_is_and_a_huge_one_ends() {
    let with = |radius: f64, sweep: f64| {
        let arc = Step::Arc { to: Point::new(2.0, 1.0), radii: Vec2::new(radius, radius), rotation: 0.0, sweep };
        rounded(vec![Step::Move(Point::ZERO), Step::Line(Point::new(2.0, 0.0)), arc, Step::Line(Point::new(0.0, 1.0)), Step::Close], 0.1)
    };
    for (radius, sweep) in [(f64::NAN, 1.0), (f64::INFINITY, 1.0), (0.0, 1.0), (1.0, 0.0)] {
        assert_eq!(with(radius, sweep).len(), 5, "{radius} {sweep}");
    }
    assert!(with(1.0e100, 1.0e-100).len() < 20);
}

#[test]
fn each_curve_of_a_run_is_shortened_on_its_own_line() {
    // Six bumps that meet in corners: the top of each, 0.375 high, is still on the curve of its own number.
    let mut steps = vec![Step::Move(Point::ZERO)];
    steps.extend((0..6).map(f64::from).map(|x| Step::Cubic(Point::new(x + 0.2, 0.5), Point::new(x + 0.8, 0.5), Point::new(x + 1.0, 0.0))));
    let (mut pen, mut tops) = (Point::ZERO, Vec::new());
    for step in rounded(steps, 0.05) {
        if let Step::Cubic(a, b, to) = step {
            let curve = CubicBez::new(pen, a, b, to);
            tops.extend((0..6).filter(|i| curve.nearest(Point::new(f64::from(*i) + 0.5, 0.375), 1.0e-9).distance_sq < 1.0e-9));
        }
        pen = end_of(&step).unwrap_or(pen);
    }
    assert_eq!(tops, [0, 1, 2, 3, 4, 5]);
}

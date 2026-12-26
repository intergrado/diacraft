//! The knots of a curved connector's cubic: a third of the distance between two control points three places apart, or a third along the control points between them when
//! those two are the same point.

use diacraft_geom::NurbsCurve;
use diacraft_geom::cubic::{SAME, knots};
use diacraft_geom::kurbo::Point;
use proptest::prelude::*;

#[test]
fn a_curve_that_closes_on_itself_adds_a_third_along_the_control_points_between_its_ends() {
    let control = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 0.0)];
    let listed = knots(&control);
    assert_eq!(listed.len(), 5);
    let last = listed[4];
    assert!(last > 0.0, "{listed:?}");
    let points = control.iter().map(|&(x, y)| Point::new(x, y)).collect();
    let curve = NurbsCurve::new(3.0, points, vec![1.0; 4], &listed).unwrap();
    let half = curve.eval(last / 2.0);
    assert!(half.distance(Point::new(0.0, 0.0)) > 1.0e-6, "{half:?}");
}

#[test]
fn a_closed_window_keeps_the_knots_from_falling() {
    let control = [(0.0, 0.0), (3.0, 0.0), (3.0, 4.0), (0.0, 0.0), (6.0, 0.0)];
    let listed = knots(&control);
    assert_eq!(listed, [0.0, 0.0, 0.0, 0.0, 4.0, 5.0]);
    assert!(listed.windows(2).all(|pair| pair[0] <= pair[1]), "{listed:?}");
}

#[test]
fn control_points_all_at_one_place_add_no_knot_and_no_non_number() {
    let listed = knots(&[(2.0, 2.0); 5]);
    assert_eq!(listed, [0.0; 6]);
    assert!(listed.iter().all(|knot| !knot.is_nan()));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn points_no_two_of_which_are_the_same_three_places_apart_keep_the_knots_of_the_old_rule(
        raw in prop::collection::vec((-1000i32..=1000, -1000i32..=1000), 4..=12),
    ) {
        let control: Vec<(f64, f64)> = raw.iter().map(|&(x, y)| (f64::from(x) / 4.0, f64::from(y) / 4.0)).collect();
        prop_assume!(control.windows(4).all(|four| {
            let (a, b) = (four[0], four[3]);
            (b.0 - a.0).hypot(b.1 - a.1) >= SAME
        }));
        let mut expected = vec![0.0; 4];
        let mut last = 0.0;
        for four in control.windows(4) {
            let (a, b) = (four[0], four[3]);
            last += (b.0 - a.0).hypot(b.1 - a.1) / 3.0;
            expected.push(last);
        }
        let given = knots(&control);
        prop_assert_eq!(given.len(), expected.len());
        prop_assert!(given.iter().zip(&expected).all(|(a, b)| a.to_bits() == b.to_bits()), "{given:?} against {expected:?}");
    }
}

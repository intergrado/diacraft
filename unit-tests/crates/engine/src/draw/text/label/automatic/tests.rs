use super::*;

/// Every route of `legs` legs, each across the one before, with its corners in the columns and on the rows of `lines`; the first leg level, and the first upright. Legs of no length and ones that run back
/// over the last are among them.
fn routes(lines: &[f64], legs: usize) -> Vec<Vec<P>> {
    let mut routes: Vec<Vec<P>> = lines.iter().flat_map(|x| lines.iter().map(|y| vec![(*x, *y)])).collect();
    let starts = routes.clone();
    for leg in 0..legs {
        let step = |route: &Vec<P>, to: f64| {
            let last = *route.last().unwrap();
            route.iter().copied().chain([if leg % 2 == 0 { (to, last.1) } else { (last.0, to) }]).collect()
        };
        routes = routes.iter().flat_map(|route| lines.iter().map(move |to| step(route, *to))).collect();
    }
    assert_eq!(routes.len(), starts.len() * lines.len().pow(u32::try_from(legs).unwrap()));
    let upright: Vec<Vec<P>> = routes.iter().map(|route| route.iter().map(|&(x, y)| (y, x)).collect()).collect();
    routes.into_iter().chain(upright).collect()
}

/// Whether `at` lies in the box round `corners`, `over` past it at the most.
fn is_in_the_box(at: P, corners: &[P], over: f64) -> bool {
    let (left, bottom, right, top) = crate::draw::route_clear::extent(corners);
    at.0 >= left - over && at.0 <= right + over && at.1 >= bottom - over && at.1 <= top + over
}

/// The length of the line through `corners` up to `at`, which lies on it.
fn length_to(at: P, corners: &[P]) -> Option<f64> {
    let mut walked = 0.0;
    for leg in corners.windows(2) {
        let (a, b) = (leg[0], leg[1]);
        let (whole, part, rest) = ((b.0 - a.0).hypot(b.1 - a.1), (at.0 - a.0).hypot(at.1 - a.1), (b.0 - at.0).hypot(b.1 - at.1));
        if (part + rest - whole).abs() < 1.0e-9 {
            return Some(walked + part);
        }
        walked += whole;
    }
    None
}

#[test]
fn half_way_along_every_small_route_is_on_the_route_in_the_box_round_its_corners() {
    let lines = [-3.0, -0.5, 0.0, 0.125, 2.75];
    let mut count = 0_u32;
    for route in (1..=4).flat_map(|legs| routes(&lines, legs)) {
        let at = half_way(&route, false).unwrap();
        assert!(is_in_the_box(at, &route, 0.0), "{route:?}: {at:?}");
        let whole: f64 = route.windows(2).map(|leg| (leg[1].0 - leg[0].0).hypot(leg[1].1 - leg[0].1)).sum();
        // The line may pass the place before it is half way along: the first time is no later.
        assert!(length_to(at, &route).is_some_and(|along| along <= whole / 2.0 + 1.0e-9), "{route:?}: {at:?}");
        count += 1;
    }
    assert!(count > 35_000, "{count}");
}

#[test]
fn half_way_along_the_curve_of_every_small_route_is_in_the_box_round_its_corners() {
    let lines = [-3.0, 0.0, 0.1, 2.75];
    let mut count = 0_u32;
    for route in (1..=3).flat_map(|legs| routes(&lines, legs)) {
        let at = half_way(&route, true).unwrap();
        assert!(is_in_the_box(at, &route, 1.0e-9), "{route:?}: {at:?}");
        count += 1;
    }
    assert!(count > 2_500, "{count}");
}

#[test]
fn half_way_along_a_line_far_out_or_with_hostile_numbers_is_a_place_or_none() {
    // The rounding of places a million units out is far below what a cell holds.
    for (from, to) in [((1.0e6, -1.0e6), (-999_999.9, 1.0e6)), ((1.0e6, 0.1), (1.0e6 + 1.0e-6, 0.3))] {
        let route = [from, (to.0, from.1), to];
        let at = half_way(&route, false).unwrap();
        assert!(is_in_the_box(at, &route, 1.0e-9), "{route:?}: {at:?}");
    }
    for bad in [f64::NAN, f64::INFINITY, -1.0e308, 1.0e-320] {
        for curved in [false, true] {
            let at = half_way(&[(0.0, 0.0), (bad, 0.0), (bad, 1.0e308)], curved);
            assert!(at.is_none_or(|at| at.0.is_finite() && at.1.is_finite()), "{bad} curved {curved}: {at:?}");
        }
    }
    assert_eq!(half_way(&[], false), None);
    assert_eq!(half_way(&[(2.0, 3.0)], false), Some((2.0, 3.0)));
    assert_eq!(half_way(&[(2.0, 3.0), (2.0, 3.0)], true), Some((2.0, 3.0)));
}

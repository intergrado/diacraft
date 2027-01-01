//! A connector with a path of its own whose two ends stand at one place draws a loop. The line between its ends has no direction, so the angle of its frame is that of the last
//! digits of two numbers, and another one once both are written a little further on. What carries the shapes together carries the loop as it is drawn.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::page::auto_size_routes::{auto_size, corners, drop_at, id_of, side, size};
use crate::{borderless_session, check_session, run};

type Route = Vec<(f64, f64)>;

/// Thirty pairs of rectangles, one above the other and each a little further right. A connector goes from the right side of the first of a pair to the left side of the second, by a path
/// edited by hand that is never routed again. Then every second one is moved to touch the first: both ends of its connector are at one place, and the path between them is the loop
/// that the corners in the middle, which stay, leave of it. The digits of so many places differ in every way. → the shapes and the connectors.
fn touching_pairs(s: &mut Session) -> (Vec<u32>, Vec<u32>) {
    let (mut firsts, mut seconds, mut wires) = (Vec::new(), Vec::new(), Vec::new());
    for n in 0..30 {
        let (x, y) = (2.0 + 0.137 * f64::from(n), 2.0 + 2.713 * f64::from(n));
        let (a, b) = (drop_at(s, x, y), drop_at(s, x + 6.0, y));
        let (from, to) = (side(s, a, true), side(s, b, false));
        let wire = id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": a, "point": from}, "to": {"id": b, "point": to}})));
        run(s, "connector.edit_path", json!({"id": wire, "leg": 0, "to": y - 1.0}));
        firsts.push(a);
        seconds.push(b);
        wires.push(wire);
    }
    run(s, "connector.reroute", json!({"ids": wires, "mode": "never"}));
    run(s, "shape.move", json!({"ids": seconds, "dx": -4.5, "dy": 0.0}));
    firsts.extend(seconds);
    (firsts, wires)
}

fn routes(s: &mut Session, wires: &[u32]) -> Vec<Route> {
    wires.iter().map(|id| corners(s, *id)).collect()
}

/// Whether the route begins and ends at one place and goes away from it between.
fn is_a_loop(route: &[(f64, f64)]) -> bool {
    let (first, last) = (route[0], route[route.len() - 1]);
    let far = route.iter().map(|p| (p.0 - first.0).hypot(p.1 - first.1)).fold(0.0, f64::max);
    (first.0 - last.0).hypot(first.1 - last.1) < 1e-6 && far > 0.1
}

fn assert_carried(before: &[Route], after: &[Route], by: (f64, f64)) {
    for (n, (was, now)) in before.iter().zip(after).enumerate() {
        assert!(is_a_loop(was), "pair {n}: {was:?}");
        let went = |(a, b): (&(f64, f64), &(f64, f64))| (a.0 + by.0 - b.0).abs() < 1e-6 && (a.1 + by.1 - b.1).abs() < 1e-6;
        let same = was.len() == now.len() && was.iter().zip(now).all(went);
        assert!(same, "pair {n} was {was:?}, and carried by {by:?} it is {now:?}");
    }
}

/// How far the begin of the first connector went, which is glued to a shape.
fn carried_by(before: &[Route], after: &[Route]) -> (f64, f64) {
    (after[0][0].0 - before[0][0].0, after[0][0].1 - before[0][0].1)
}

#[test]
fn a_page_that_grows_on_the_left_carries_the_loops_as_they_are_drawn() {
    let mut s = borderless_session();
    auto_size(&mut s, true);
    let (_, wires) = touching_pairs(&mut s);
    let (before, was) = (routes(&mut s, &wires), size(&mut s));
    drop_at(&mut s, -1.0, 1.0);
    // The sheet of this page is an upright 8.5 by 11 inches.
    assert_eq!(size(&mut s).0, was.0 + 8.5, "one sheet on the left");
    let after = routes(&mut s, &wires);
    assert_carried(&before, &after, (8.5, 0.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_page_fitted_to_its_drawing_carries_the_loops_as_they_are_drawn() {
    let mut s = borderless_session();
    let (_, wires) = touching_pairs(&mut s);
    let before = routes(&mut s, &wires);
    run(&mut s, "page.fit_to_drawing", json!({}));
    let after = routes(&mut s, &wires);
    let by = carried_by(&before, &after);
    assert!(by.0.hypot(by.1) > 0.1, "the drawing was carried: {by:?}");
    assert_carried(&before, &after, by);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_loop_that_is_never_routed_again_goes_with_the_two_shapes_it_joins() {
    let mut s = borderless_session();
    let (shapes, wires) = touching_pairs(&mut s);
    let before = routes(&mut s, &wires);
    run(&mut s, "shape.move", json!({"ids": shapes, "dx": 0.3, "dy": 0.0}));
    let after = routes(&mut s, &wires);
    assert_carried(&before, &after, (0.3, 0.0));
    assert_eq!(check_session(&s), Ok(()));
}

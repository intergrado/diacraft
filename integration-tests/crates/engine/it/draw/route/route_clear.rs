//! A connector glued to a connection point of a shape that was flipped or turned leaves the point in the direction the point
//! faces, and goes round the shape it is glued to, by the shorter way, and not through it.
//!
//! A flowchart shape flipped (Ctrl+H) has the connection point the connector is glued to moved from one side of the shape to the other, and the
//! route's fixed detour ("above or to the right") would carry the line across the shape. These tests use the built-in masters, the flips and turns
//! the commands make, and the connection points' own directions.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{blank_session, check_session, run};

type P = (f64, f64);

/// Whether `p` is inside the convex quadrilateral by more than `margin`.
fn strictly_inside(quad: &[P; 4], p: P, margin: f64) -> bool {
    let area: f64 = (0..4).map(|i| quad[i].0 * quad[(i + 1) % 4].1 - quad[(i + 1) % 4].0 * quad[i].1).sum();
    let sign = if area >= 0.0 { 1.0 } else { -1.0 };
    (0..4).all(|i| {
        let (a, b) = (quad[i], quad[(i + 1) % 4]);
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        let cross = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        sign * cross / length > margin
    })
}

/// A leg of the route that goes into the box, if one does: found by walking each leg in small steps, without the code under test.
fn enters(route: &[P], quad: &[P; 4]) -> Option<(P, P)> {
    for w in route.windows(2) {
        let (a, b) = (w[0], w[1]);
        let steps = 2000;
        for i in 0..=steps {
            let t = f64::from(i) / f64::from(steps);
            if strictly_inside(quad, (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), 1.0e-3) {
                return Some((a, b));
            }
        }
    }
    None
}

fn length(route: &[P]) -> f64 {
    route.windows(2).map(|w| (w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs()).sum()
}

/// The axis direction nearest a vector.
fn snap(v: P) -> P {
    if v.0.abs() >= v.1.abs() { (v.0.signum(), 0.0) } else { (0.0, v.1.signum()) }
}

fn unit(a: P, b: P) -> P {
    let d = (b.0 - a.0, b.1 - a.1);
    let n = d.0.hypot(d.1);
    (d.0 / n, d.1 / n)
}

fn same_way(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

fn corners_of(d: &Document, id: u32) -> [P; 4] {
    shape_corners(d, 1, id).unwrap()
}

/// The place of a point of a side and the way out of its shape there: the opposite of its direction, which is into the shape.
fn point_of(d: &Document, id: u32, index: u32) -> (P, P) {
    let p = connection_points(d, 1, id).into_iter().find(|p| p.index == index).unwrap();
    ((p.x, p.y), snap((0.0 - p.dir_x, 0.0 - p.dir_y)))
}

/// Two rectangles, A at (`a`) and B at (`b`), joined from A's point `p` to B's point `q`.
fn joined(a: P, b: P, p: u32, q: u32) -> (diacraft_engine::Session, u32, u32, u32) {
    let mut s = blank_session();
    let ia = drop_shape(&mut s, "legacy.rectangle", a.0, a.1);
    let ib = drop_shape(&mut s, "legacy.rectangle", b.0, b.1);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": ia, "point": p}, "to": {"id": ib, "point": q}})));
    (s, ia, ib, c)
}

/// What a route must be: from the begin point to the end point, out along the begin point's direction and in against the end point's, flat of
/// flaws, and not through the box of either shape.
fn assert_clear(d: &Document, a: u32, p: u32, b: u32, q: u32, c: u32, what: &str) {
    let r = route(d, c);
    let ((begin, begin_dir), (end, end_dir)) = (point_of(d, a, p), point_of(d, b, q));
    assert!(same_way(r[0], begin) && same_way(r[r.len() - 1], end), "{what}: the route {r:?} does not run from {begin:?} to {end:?}");
    assert!(same_way(snap(unit(r[0], r[1])), begin_dir), "{what}: the route {r:?} does not leave along {begin_dir:?}");
    let last = (r[r.len() - 2], r[r.len() - 1]);
    assert!(same_way(snap(unit(last.1, last.0)), end_dir), "{what}: the route {r:?} does not arrive along {end_dir:?}");
    for (id, name) in [(a, "the begin shape"), (b, "the end shape")] {
        if let Some(leg) = enters(&r, &corners_of(d, id)) {
            panic!("{what}: the route {r:?} goes through {name}, on the leg {leg:?}");
        }
    }
    for w in r.windows(2) {
        assert!((w[0].0 - w[1].0).abs() < 1.0e-6 || (w[0].1 - w[1].1).abs() < 1.0e-6, "{what}: a slanted leg in {r:?}");
        assert!(length(w) > 1.0e-6, "{what}: a zero-length leg in {r:?}");
    }
}

#[test]
fn a_new_right_angle_connector_avoids_an_unrelated_placeable_shape() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 4.0);
    let obstacle = drop_shape(&mut s, "legacy.rectangle", 6.0, 4.0);
    run(&mut s, "shape.set_behavior", json!({"ids": [obstacle], "placement": "route_around"}));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    let drawing = doc(&s);
    let points = route(drawing, c);
    assert_clear(drawing, a, 3, b, 1, c, "new connector");
    assert!(enters(&points, &corners_of(drawing, obstacle)).is_none(), "route crosses the unrelated shape: {points:?}");
}

#[test]
fn a_flipped_target_is_gone_round_and_not_through() {
    // A's right point (3.75, 4) to B's left point (8.25, 4); a flip carries B's left point to B's right side, (9.75, 4), facing right.
    let (mut s, a, b, c) = joined((3.0, 4.0), (9.0, 4.0), 3, 1);
    assert_eq!(route(doc(&s), c), vec![(3.75, 4.0), (8.25, 4.0)]);
    run(&mut s, "shape.flip", json!({"ids": [b], "axis": "horizontal"}));
    let r = route(doc(&s), c);
    assert_eq!(point_of(doc(&s), b, 1), ((9.75, 4.0), (1.0, 0.0)), "the flip moved the point to the far side, facing out of it");
    assert_clear(doc(&s), a, 3, b, 1, c, "after the flip");
    assert!(r.len() >= 5, "the route goes round: {r:?}");
    // Round the top or the bottom of B (level with it, so by a standoff past its edge), by one standoff past each end.
    assert!(r.iter().any(|p| (p.1 - 4.6875).abs() < 1.0e-6 || (p.1 - 3.3125).abs() < 1.0e-6), "{r:?}");
    assert!((length(&r) - 7.75).abs() < 1.0e-6, "the shortest way round is 7.75 inches long: {r:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_shorter_way_round_is_taken_whichever_side_it_is() {
    // The begin is a little above the middle of B's height, so the way over the top is shorter than the one under.
    let (mut s, a, b, c) = joined((3.0, 4.2), (9.0, 4.0), 3, 1);
    run(&mut s, "shape.flip", json!({"ids": [b], "axis": "horizontal"}));
    assert_clear(doc(&s), a, 3, b, 1, c, "over");
    let over = route(doc(&s), c);
    assert!(over.iter().any(|p| p.1 > 4.5), "it goes over B: {over:?}");
    // And lower than the middle, under it.
    let (mut s, a, b, c) = joined((3.0, 3.8), (9.0, 4.0), 3, 1);
    run(&mut s, "shape.flip", json!({"ids": [b], "axis": "horizontal"}));
    assert_clear(doc(&s), a, 3, b, 1, c, "under");
    let under = route(doc(&s), c);
    assert!(under.iter().any(|p| p.1 < 3.5), "it goes under B: {under:?}");
    assert!(length(&under) < 8.0 + 1.0e-6, "{under:?}");
}

#[test]
fn every_flip_and_turn_of_either_shape_leaves_by_the_point_and_goes_round_and_not_through() {
    let steps: [(&str, &[(&str, serde_json::Value)]); 9] = [
        ("flip horizontally", &[("shape.flip", json!({"axis": "horizontal"}))]),
        ("flip vertically", &[("shape.flip", json!({"axis": "vertical"}))]),
        ("turn 90", &[("shape.rotate", json!({"by": 90}))]),
        ("turn 180", &[("shape.rotate", json!({"by": 180}))]),
        ("turn 270", &[("shape.rotate", json!({"by": 270}))]),
        ("turn 90 and flip", &[("shape.rotate", json!({"by": 90})), ("shape.flip", json!({"axis": "horizontal"}))]),
        ("turn 180 and flip", &[("shape.rotate", json!({"by": 180})), ("shape.flip", json!({"axis": "vertical"}))]),
        ("flip both ways", &[("shape.flip", json!({"axis": "horizontal"})), ("shape.flip", json!({"axis": "vertical"}))]),
        ("turn 30", &[("shape.rotate", json!({"by": 30}))]),
    ];
    let mut checked = 0;
    for (what, commands) in steps {
        for (p, q) in [(3, 1), (3, 3), (1, 1), (0, 2), (2, 0), (3, 0)] {
            for (a_at, b_at) in [((3.0, 4.0), (9.0, 4.0)), ((3.0, 4.0), (9.0, 6.5)), ((3.0, 4.0), (9.0, 1.5)), ((9.0, 4.0), (3.0, 4.0))] {
                for turn_a in [false, true] {
                    let (mut s, a, b, c) = joined(a_at, b_at, p, q);
                    let who = if turn_a { a } else { b };
                    for (command, params) in commands {
                        let mut params = params.clone();
                        params["ids"] = json!([who]);
                        run(&mut s, command, params);
                    }
                    let d = doc(&s);
                    // A 30 degree turn leaves a direction between two axes, which the route snaps to one: only the end points are held to it.
                    if what != "turn 30" {
                        assert_clear(
                            d,
                            a,
                            p,
                            b,
                            q,
                            c,
                            &format!("{what} of {} (points {p}, {q}, at {a_at:?}, {b_at:?})", if turn_a { "A" } else { "B" }),
                        );
                    }
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 9 * 6 * 4 * 2);
}

/// The corners of connector `id` on the page.
fn corners(s: &mut Session, id: u32) -> Vec<P> {
    let path = run(s, "connector.path", json!({"id": id}));
    path["points"].as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect()
}

fn connector(s: &mut Session, from: Json, to: Json) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": from, "to": to})))
}

/// Whether a leg of the route runs back over the one before it.
fn runs_back(route: &[P]) -> bool {
    route.windows(3).any(|w| {
        let (a, b) = ((w[1].0 - w[0].0, w[1].1 - w[0].1), (w[2].0 - w[1].0, w[2].1 - w[1].1));
        (a.0 * b.1 - a.1 * b.0).abs() < 1.0e-6 && a.0 * b.0 + a.1 * b.1 < 0.0
    })
}

fn assert_corners(got: &[P], want: &[P], what: &str) {
    let is_same = got.len() == want.len() && got.iter().zip(want).all(|(p, q)| (p.0 - q.0).abs() < 1.0e-6 && (p.1 - q.1).abs() < 1.0e-6);
    assert!(is_same, "{what}: {got:?}, not {want:?}");
}

/// That a line from point `point` of a shape whose centre is at (4.5, 6) to the place `to` runs along `path`, told from the centre, and one drawn the other way the same way back.
fn assert_line(s: &mut Session, (shape, point): (u32, usize), to: &Json, path: &[P]) {
    let mut want: Vec<P> = path.iter().map(|(x, y)| (4.5 + x, 6.0 + y)).collect();
    let glued = json!({"id": shape, "point": point});
    let line = connector(s, glued.clone(), to.clone());
    assert_corners(&corners(s, line), &want, &format!("from point {point} to {to}"));
    want.reverse();
    let line = connector(s, to.clone(), glued);
    assert_corners(&corners(s, line), &want, &format!("from {to} to point {point}"));
}

#[test]
fn a_line_to_the_centre_of_its_own_shape_comes_in_from_below_round_the_shape_and_straight_from_the_bottom() {
    // A Rectangle is 1.5 by 1 in: its points are at the bottom, the right, the top, the left and the centre.
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 4.5, 6.0);
    let paths: [&[P]; 4] = [
        &[(0.0, -0.5), (0.0, 0.0)],
        &[(0.75, 0.0), (0.9375, 0.0), (0.9375, -0.6875), (0.0, -0.6875), (0.0, 0.0)],
        &[(0.0, 0.5), (0.0, 0.6875), (0.9375, 0.6875), (0.9375, -0.6875), (0.0, -0.6875), (0.0, 0.0)],
        &[(-0.75, 0.0), (-0.9375, 0.0), (-0.9375, -0.6875), (0.0, -0.6875), (0.0, 0.0)],
    ];
    for (point, path) in paths.into_iter().enumerate() {
        assert_line(&mut s, (shape, point), &json!({"id": shape, "point": 4}), path);
    }
    check_session(&s).unwrap();
}

#[test]
fn a_line_to_a_free_place_in_its_own_shape_comes_in_by_the_side_it_left_and_straight_where_the_two_are_in_line() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 4.5, 6.0);
    let paths: [(usize, &[P]); 13] = [
        (3, &[(-0.75, 0.0), (-0.875, 0.0), (-0.875, 0.3), (0.3, 0.3)]),
        (1, &[(0.75, 0.0), (0.875, 0.0), (0.875, 0.3), (-0.3, 0.3)]),
        (2, &[(0.0, 0.5), (0.0, 0.625), (-0.3, 0.625), (-0.3, 0.2)]),
        (0, &[(0.0, -0.5), (0.0, -0.625), (-0.3, -0.625), (-0.3, -0.2)]),
        (0, &[(0.0, -0.5), (0.0, -0.625), (0.5, -0.625), (0.5, 0.3)]),
        (3, &[(-0.75, 0.0), (0.3, 0.0)]),
        (1, &[(0.75, 0.0), (-0.3, 0.0)]),
        (2, &[(0.0, 0.5), (0.0, 0.2)]),
        (0, &[(0.0, -0.5), (0.0, -0.25)]),
        // The place in the middle, with no glue to the point there.
        (3, &[(-0.75, 0.0), (0.0, 0.0)]),
        (1, &[(0.75, 0.0), (0.0, 0.0)]),
        (2, &[(0.0, 0.5), (0.0, 0.0)]),
        (0, &[(0.0, -0.5), (0.0, 0.0)]),
    ];
    for (point, path) in paths {
        let (x, y) = path[path.len() - 1];
        assert_line(&mut s, (shape, point), &json!({"x": 4.5 + x, "y": 6.0 + y}), path);
    }
    check_session(&s).unwrap();
}

#[test]
fn a_line_into_its_own_shape_keeps_the_distances_of_the_page() {
    // To a free place by the Connector to shape, a third of the space between shapes at the most, and to the centre by half of that space, each axis by its own.
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 4.5, 6.0);
    run(&mut s, "page.set_routing", json!({"between_shapes": {"x": 0.75, "y": 0.75}, "connector_to_shape": {"x": 0.4, "y": 0.4}}));
    assert_line(&mut s, (shape, 3), &json!({"x": 4.8, "y": 6.3}), &[(-0.75, 0.0), (-1.0, 0.0), (-1.0, 0.3), (0.3, 0.3)]);
    run(&mut s, "page.set_routing", json!({"between_shapes": {"x": 0.75, "y": 0.375}, "connector_to_shape": {"x": 0.125, "y": 0.125}}));
    assert_line(&mut s, (shape, 3), &json!({"id": shape, "point": 4}), &[(-0.75, 0.0), (-1.125, 0.0), (-1.125, -0.6875), (0.0, -0.6875), (0.0, 0.0)]);
}

#[test]
fn a_line_to_the_centre_of_its_own_shape_never_runs_back_over_itself_where_the_shape_is_turned_or_in_a_group_on_its_side() {
    for by in [0, 30, 45, 90, 180, 270] {
        for is_in_group in [false, true] {
            for is_line_inside in [false, true] {
                let mut s = blank_session();
                let shape = drop_shape(&mut s, "rectangle", 4.0, 4.0);
                let mut members = vec![shape, drop_shape(&mut s, "ellipse", 7.0, 4.0)];
                let lines = |s: &mut Session| {
                    (0..4).map(|point| connector(s, json!({"id": shape, "point": point}), json!({"id": shape, "point": 4}))).collect()
                };
                let mut drawn: Vec<u32> = if is_line_inside { lines(&mut s) } else { Vec::new() };
                let turned = if is_in_group {
                    members.extend(&drawn);
                    id_of(&run(&mut s, "shape.group", json!({"ids": members})))
                } else {
                    shape
                };
                run(&mut s, "shape.rotate", json!({"ids": [turned], "by": by}));
                if !is_line_inside {
                    drawn = lines(&mut s);
                }
                let what = format!("turned by {by}, in a group {is_in_group}, the lines drawn before the turn {is_line_inside}");
                let paths: Vec<Vec<P>> = drawn.iter().map(|id| corners(&mut s, *id)).collect();
                assert!(paths.iter().all(|path| !runs_back(path)), "{what}: {paths:?}");
                if by % 90 == 0 {
                    // One of the four points stands straight under or over the centre on the page and its line is one upright leg, five corners join the two beside it and six the last.
                    let mut counts: Vec<usize> = paths.iter().map(Vec::len).collect();
                    counts.sort_unstable();
                    assert_eq!(counts, [2, 5, 5, 6], "{what}: {paths:?}");
                    let straight = paths.iter().find(|path| path.len() == 2).unwrap();
                    assert!((straight[0].0 - straight[1].0).abs() < 1.0e-6, "{what}: {paths:?}");
                    if !is_in_group {
                        assert!(paths.iter().all(|path| path[path.len() - 2].1 < path[path.len() - 1].1), "{what}, in from below: {paths:?}");
                    }
                }
                check_session(&s).unwrap();
            }
        }
    }
}

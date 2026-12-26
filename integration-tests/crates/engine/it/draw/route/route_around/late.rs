//! Where a connector turns that goes round a shape: half of the page's space between shapes before the shape it goes round and before
//! the shape it comes to, on a US drawing (`AvenueSize` 0.375 in, `LineToNode` 0.125 in). A and B are 2 by 1 in on one level, C is 1.5 by 1 in, set to go round.

use diacraft_engine::Session;
use serde_json::json;

use super::{box_of, enters};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{blank_session, check_session, run};

/// The first reading: B at (8.25, 6.5), C at (5.25, 6.9058).
const READ: Scene = Scene { b: 8.25, c: (5.25, 6.9058), between: None, node: None };

/// What a scene is made of: B's middle on y 6.5, C's middle, and the page's space between shapes and connector to shape distance where they are not a new drawing's.
#[derive(Clone, Copy)]
struct Scene {
    b: f64,
    c: P,
    between: Option<f64>,
    node: Option<f64>,
}

type P = (f64, f64);

/// The corners of the connector from A to B, or `back` from B to A, on a page with C on it.
fn way(scene: Scene, back: bool) -> Vec<P> {
    let mut s: Session = blank_session();
    let mut cells = json!({"split": false});
    if let Some(v) = scene.between {
        cells["between_shapes"] = json!({"x": v, "y": v});
    }
    if let Some(v) = scene.node {
        cells["connector_to_shape"] = json!({"x": v, "y": v});
    }
    run(&mut s, "page.set_routing", cells);
    let mut boxed = |master: &str, (x, y): P, width: f64| {
        let id = drop_shape(&mut s, master, x, y);
        run(&mut s, "shape.resize", json!({"id": id, "x": x - width / 2.0, "y": y - 0.5, "width": width, "height": 1.0}));
        id
    };
    let (a, b, c) = (boxed("legacy.rectangle", (2.25, 6.5), 2.0), boxed("legacy.rectangle", (scene.b, 6.5), 2.0), boxed("rectangle", scene.c, 1.5));
    run(&mut s, "shape.set_behavior", json!({"ids": [c], "placement": "route_around"}));
    let (from, to) = (json!({"id": a, "point": 3}), json!({"id": b, "point": 1}));
    let (from, to) = if back { (to, from) } else { (from, to) };
    let k = id_of(&run(&mut s, "connector.add", json!({"from": from, "to": to})));
    let way = route(doc(&s), k);
    assert!(enters(&way, box_of(doc(&s), c)).is_none(), "no leg in C: {way:?}");
    assert_eq!(check_session(&s), Ok(()));
    way
}

/// The detour under C between the ends at `ends`, its upright legs at `legs` and its level leg at `y`.
fn assert_under(way: &[P], ends: P, legs: P, y: f64) {
    let want = [(ends.0, 6.5), (legs.0, 6.5), (legs.0, y), (legs.1, y), (legs.1, 6.5), (ends.1, 6.5)];
    let same = way.len() == want.len() && way.iter().zip(want).all(|(p, q)| (p.0 - q.0).abs() < 1e-6 && (p.1 - q.1).abs() < 1e-6);
    assert!(same, "got {way:?}, wanted {want:?}");
}

#[test]
fn a_connector_turns_half_the_space_before_the_shape_and_before_its_end_whatever_the_connector_to_shape_distance() {
    for node in [None, Some(0.5)] {
        assert_under(&way(Scene { node, ..READ }, false), (3.25, 7.25), (4.3125, 7.0625), 6.2183);
    }
}

#[test]
fn a_connector_to_a_shape_farther_off_runs_on_and_turns_before_that_shape() {
    assert_under(&way(Scene { b: 10.25, ..READ }, false), (3.25, 9.25), (4.3125, 9.0625), 6.2183);
}

#[test]
fn a_connector_drawn_the_other_way_turns_before_the_shape_and_before_its_own_end() {
    assert_under(&way(READ, true), (7.25, 3.25), (6.1875, 3.4375), 6.2183);
}

#[test]
fn a_shape_a_quarter_inch_from_the_begin_halves_the_distance_of_the_whole_route() {
    assert_under(&way(Scene { c: (4.25, 6.9058), ..READ }, false), (3.25, 7.25), (3.40625, 7.15625), 6.31205);
}

#[test]
fn a_shape_an_eighth_of_an_inch_from_either_end_is_passed_at_a_quarter_of_the_distance() {
    for (x, first) in [(4.1268, 3.329_925), (4.3732, 3.576_325)] {
        assert_under(&way(Scene { b: 6.25, c: (x, 6.8768), ..READ }, false), (3.25, 5.25), (first, 5.203_125), 6.329_925);
    }
}

#[test]
fn a_room_too_narrow_for_any_distance_is_passed_along_the_edge_of_the_shape() {
    // `AvenueSize` 1 in: a quarter of the full distance, 0.125 in, would leave 0.0018 in of the room of 0.1268 in.
    assert_under(&way(Scene { b: 6.25, c: (4.1268, 6.8768), between: Some(1.0), ..READ }, false), (3.25, 5.25), (3.3134, 5.0634), 6.3768);
}

//! The route of a connector glued to the edge of a shape leaves straight out of that edge.

use diacraft_engine::draw::connector_path;
use serde_json::json;

use super::{connect, drawn};
use crate::draw::shapes::edit::id_of;
use crate::run;

type P = (f64, f64);

/// The last leg of the path of connector `id`, from the corner before its end to the end.
fn last_leg(s: &diacraft_engine::Session, id: u32) -> (P, P) {
    let path = connector_path(s.document().unwrap(), 1, id).unwrap().points;
    (path[path.len() - 2], path[path.len() - 1])
}

#[test]
fn the_route_meets_each_side_square_and_from_outside() {
    // For each side of the rectangle from (2, 4.5) to (4, 5.5): a place on it, and the way out of the shape there.
    for (place, out) in [((2.5, 5.5), (0.0, 1.0)), ((4.0, 4.75), (1.0, 0.0)), ((3.5, 4.5), (0.0, -1.0)), ((2.0, 5.25), (-1.0, 0.0))] {
        for from in [(1.0, 8.0), (8.0, 7.0), (8.0, 1.0), (0.5, 1.0)] {
            let (mut s, shape) = drawn();
            let line = id_of(&run(
                &mut s,
                "connector.add",
                json!({"page": 1, "from": {"x": from.0, "y": from.1}, "to": {"id": shape, "x": place.0, "y": place.1}}),
            ));
            let (corner, end) = last_leg(&s, line);
            let back = (corner.0 - end.0, corner.1 - end.1);
            let along = back.0 * out.0 + back.1 * out.1;
            let across = back.0 * out.1 - back.1 * out.0;
            assert!(along > 1.0e-3 && across.abs() < 1.0e-6, "to {place:?} from {from:?}: the last leg comes from {corner:?} to {end:?}");
        }
    }
}

#[test]
fn a_route_to_the_edge_of_a_turned_shape_follows_the_shape() {
    let (mut s, shape) = drawn();
    let line = connect(&mut s, 1.0, json!({"id": shape, "x": 2.5, "y": 5.5}));
    run(&mut s, "shape.rotate", json!({"page": 1, "ids": [shape], "angle": 90.0}));
    // The top of the shape faces left now, so the route comes in from the left, level.
    let (corner, end) = last_leg(&s, line);
    assert!((corner.1 - end.1).abs() < 1.0e-6 && corner.0 < end.0 - 1.0e-3, "from {corner:?} to {end:?}");
}

//! A connector between the connection points of two shapes that face each other, for tests of something else than what an end is glued to.

use diacraft_engine::Session;
use diacraft_engine::draw::{End, Which, facing_end, facing_ends};
use serde_json::{Value, json};

use crate::run;

/// `end` as the connector commands take it; it names a connection point.
fn named(end: End) -> Value {
    match end {
        End::Shape { id, point: Some(point) } => json!({"id": id, "point": point}),
        other => panic!("{other:?} names no connection point"),
    }
}

/// `end` as the connector commands take it: a connection point, or the whole of a shape that has none.
fn target(end: End) -> Value {
    match end {
        End::Shape { id, point: None } => json!({"id": id}),
        other => named(other),
    }
}

/// Glues the begin of connector `id` to shape `from` and then its end to shape `to`, each at the connection point nearest the connector's other end.
pub(crate) fn glue_points(s: &mut Session, page: u32, id: u32, shapes: (u32, u32)) {
    glue_both(s, page, id, shapes, true);
}

/// [`glue_points`] for a test of the glue alone: a flow is glued between shapes that BPMN allows it no place between, too.
pub(crate) fn glue_points_unchecked(s: &mut Session, page: u32, id: u32, shapes: (u32, u32)) {
    glue_both(s, page, id, shapes, false);
}

fn glue_both(s: &mut Session, page: u32, id: u32, (from, to): (u32, u32), bpmn_check: bool) {
    for (which, end, shape) in [(Which::Begin, "begin", from), (Which::End, "end", to)] {
        let target = named(facing_end(s.document().unwrap(), page, id, which, shape).unwrap());
        run(s, "connector.reconnect", json!({"page": page, "id": id, "end": end, "target": target, "bpmn_check": bpmn_check}));
    }
}

/// Adds a connector on `page` from shape `from` to shape `to`, each end at the point of the pair of their connection points with the least distance between them → the answer of
/// `connector.add`.
pub(crate) fn join_points(s: &mut Session, page: u32, from: u32, to: u32) -> Value {
    let (begin, end) = facing_ends(s.document().unwrap(), page, from, to).unwrap();
    run(s, "connector.add", json!({"page": page, "from": named(begin), "to": named(end)}))
}

/// [`join_points`] for shapes that may have no connection point: the end at one that has none is glued to the whole of it.
pub(crate) fn join_points_or_whole(s: &mut Session, page: u32, from: u32, to: u32) -> Value {
    let (begin, end) = facing_ends(s.document().unwrap(), page, from, to).unwrap();
    run(s, "connector.add", json!({"page": page, "from": target(begin), "to": target(end)}))
}

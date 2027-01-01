//! What the picture of a drag shows besides the shapes dragged: `drag_holds` and `copy_holds` name what the release then moves or copies, and no more. Each drawing is dragged and let
//! go, and what the drag said is held against what stands somewhere else afterwards.

use std::collections::BTreeMap;

use diacraft_engine::Session;
use diacraft_engine::draw::move_lock::{copy_holds, drag_holds};
use diacraft_engine::draw::{dragged_connectors, shape_corners};
use serde_json::{Value, json};

use crate::draw::connect::attached_events::attached;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run};

/// How far the drags go.
const BY: P = (0.5, -0.25);

type P = (f64, f64);

/// The middle of each top shape of page 1.
fn middles(s: &Session) -> BTreeMap<u32, P> {
    let middle = |id: u32| {
        let corners = shape_corners(doc(s), 1, id).unwrap();
        (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0)
    };
    doc(s).page(1).unwrap().shapes.iter().map(|shape| (shape.id, middle(shape.id))).collect()
}

fn rounded(p: P) -> (i64, i64) {
    ((p.0 * 1.0e6).round() as i64, (p.1 * 1.0e6).round() as i64)
}

/// The length of a side of each top shape of page 1 and of the side beside it.
fn sizes(s: &Session) -> BTreeMap<u32, (i64, i64)> {
    let size = |id: u32| {
        let [a, b, c, _] = shape_corners(doc(s), 1, id).unwrap();
        rounded(((b.0 - a.0).hypot(b.1 - a.1), (c.0 - b.0).hypot(c.1 - b.1)))
    };
    doc(s).page(1).unwrap().shapes.iter().map(|shape| (shape.id, size(shape.id))).collect()
}

/// Drags `ids` of `s` and lets them go: what the drag said goes along is what stood somewhere else then, each as far as it said. A shape that the release makes larger, such as the container of a
/// member that was dragged, and a connector that it lays anew go along with nothing. → what goes along.
#[track_caller]
fn assert_drag(what: &str, s: &mut Session, ids: &[u32]) -> Vec<u32> {
    let holds = drag_holds(doc(s), 1, ids).unwrap();
    let shown = [ids, holds.along()].concat();
    let connectors = dragged_connectors(doc(s), 1, &shown);
    let along = connectors.along.iter().filter(|(_, [begin, end])| holds.gone(*begin, BY) == holds.gone(*end, BY)).map(|(id, _)| *id);
    let said: BTreeMap<u32, (i64, i64)> =
        shown.iter().copied().chain(along).map(|id| (id, rounded(holds.gone(id, BY)))).filter(|(_, by)| *by != (0, 0)).collect();
    let (before, was_as_large) = (middles(s), sizes(s));
    run(s, "shape.move", json!({"page": 1, "ids": ids, "dx": BY.0, "dy": BY.1}));
    let (after, is_as_large) = (middles(s), sizes(s));
    let went = |(id, was): (&u32, &P)| after.get(id).map(|is| (*id, rounded((is.0 - was.0, is.1 - was.1))));
    let pulled = |id: &u32| connectors.pulled.iter().any(|(pulled, _)| pulled == id);
    let is_whole = |id: &u32| !pulled(id) && was_as_large.get(id) == is_as_large.get(id);
    let moved: BTreeMap<u32, (i64, i64)> = before.iter().filter_map(went).filter(|(id, by)| *by != (0, 0) && is_whole(id)).collect();
    assert_eq!(said, moved, "{what}");
    holds.along().to_vec()
}

/// Copies `ids` as a drag with Ctrl does: a copy of each shape that the drag showed, and of no other.
#[track_caller]
fn assert_copy(what: &str, s: &mut Session, ids: &[u32]) {
    let shown = [ids, copy_holds(doc(s), 1, ids).unwrap().along()].concat();
    let before = middles(s);
    let mut said: Vec<(i64, i64)> = shown.iter().map(|id| before[id]).map(|(x, y)| rounded((x + BY.0, y + BY.1))).collect();
    run(s, "shape.duplicate", json!({"page": 1, "ids": ids, "dx": BY.0, "dy": BY.1}));
    let mut made: Vec<(i64, i64)> = middles(s).iter().filter(|(id, _)| !before.contains_key(id)).map(|(_, at)| rounded(*at)).collect();
    said.sort_unstable();
    made.sort_unstable();
    assert_eq!(said, made, "{what}");
}

fn join(s: &mut Session, from: u32, to: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to}})))
}

/// A container round two joined boxes, one of them with a callout and joined to a box outside: the container, the two members, the callout and the box outside.
fn container(s: &mut Session) -> [u32; 5] {
    let (a, b, outside) = (drop_shape(s, "rectangle", 2.0, 6.0), drop_shape(s, "rectangle", 5.0, 6.0), drop_shape(s, "rectangle", 5.0, 2.0));
    join(s, a, b);
    join(s, b, outside);
    let holder = id_of(&run(s, "container.add", json!({"page": 1, "ids": [a, b]})));
    let callout = id_of(&run(s, "callout.insert", json!({"page": 1, "ids": [a]})));
    [holder, a, b, callout, outside]
}

#[test]
fn a_container_takes_its_members_and_their_callouts_and_a_shape_its_callout() {
    for copies in [false, true] {
        let mut s = blank_session();
        let [holder, a, b, callout, _] = container(&mut s);
        if copies {
            assert_copy("the container", &mut s, &[holder]);
            assert_copy("a member", &mut s, &[a]);
            continue;
        }
        let along = assert_drag("the container", &mut s, &[holder]);
        assert!([a, b, callout].iter().all(|id| along.contains(id)), "{along:?}");
        assert_eq!(assert_drag("a member", &mut s, &[a]), [callout]);
        assert_eq!(assert_drag("the callout alone", &mut s, &[callout]), [0_u32; 0]);
    }
}

#[test]
fn a_member_that_a_lock_holds_goes_only_where_it_lets_it() {
    let mut s = blank_session();
    let [holder, a, ..] = container(&mut s);
    run(&mut s, "shape.protect", json!({"page": 1, "ids": [a], "locks": {"move_x": true}}));
    assert_drag("the container of a member locked on x", &mut s, &[holder]);
    let holds = drag_holds(doc(&s), 1, &[holder]).unwrap();
    assert_eq!(holds.gone(a, (3.0, 2.0)), (0.0, 2.0));
}

#[test]
fn a_flowchart_takes_its_lanes_and_what_stands_in_them() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 7.5, "length": 6.0, "lanes": 2}));
    let frame = u32::try_from(made["frame"].as_u64().unwrap()).unwrap();
    let lanes: Vec<u32> = made["lanes"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect();
    let (x, y) = middles(&s)[&lanes[0]];
    let inside = drop_shape(&mut s, "rectangle", x, y);
    let along = assert_drag("the frame", &mut s, &[frame]);
    assert!(lanes.iter().chain([&inside]).all(|id| along.contains(id)), "its lanes {lanes:?} and the box {inside} in the first: {along:?}");
    assert_copy("a copy of the frame", &mut s, &[frame]);
}

#[test]
fn an_event_and_a_data_graphic_go_with_their_shape() {
    let mut s = blank_session();
    let host = drop_shape(&mut s, "rectangle", 3.0, 5.0);
    let field: Value = json!([{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]);
    run(&mut s, "shapedata.define", json!({"id": host, "fields": field}));
    let said = run(&mut s, "data_graphic.apply", json!({"design": "estuary-gauge", "ids": [host], "field": "Progress"}));
    let graphic = u32::try_from(said["graphics"][0]["graphic"].as_u64().unwrap()).unwrap();
    assert_eq!(assert_drag("a shape with a data graphic", &mut s, &[host]), [graphic]);
    assert_copy("a copy of it", &mut s, &[host]);
    assert_eq!(assert_drag("both chosen", &mut s, &[host, graphic]), [0_u32; 0]);
    let task = drop_shape(&mut s, "bpmn.task", 7.0, 5.0);
    let event = attached(&mut s, task, "right", 0.3);
    assert_eq!(assert_drag("an activity with an event", &mut s, &[task]), [event]);
    assert_copy("a copy of the two", &mut s, &[task]);
}

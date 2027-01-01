//! The route of an end glued to a point of a connector or a line: it comes straight in from the side of the line that is nearer, ends exactly on the point, and never runs
//! along the line.
//!
//! The other shape is a rectangle of 1.5 by 1 in, so its sides stand 0.75 in and 0.5 in from its middle.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, connector_path};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, check_session, run};

type P = (f64, f64);

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

fn free(at: P) -> Value {
    json!({"x": at.0, "y": at.1})
}

fn on(line: u32, at: P) -> Value {
    json!({"id": line, "x": at.0, "y": at.1})
}

fn whole(shape: u32) -> Value {
    json!({"id": shape})
}

fn join(s: &mut Session, from: &Value, to: &Value) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": from, "to": to})))
}

/// A connector with two free ends.
fn wire(s: &mut Session, from: P, to: P) -> u32 {
    join(s, &free(from), &free(to))
}

/// A connector with two free ends that runs straight at any length, as a level or an upright one of the Right-Angle style does not.
fn straight_wire(s: &mut Session, from: P, to: P) -> u32 {
    let id = wire(s, from, to);
    straighten(s, id);
    id
}

fn straighten(s: &mut Session, connector: u32) {
    run(s, "connector.style", json!({"ids": [connector], "style": "straight"}));
}

/// What the Line tool or the Arc tool draws from `from` to `to`.
fn drawn(s: &mut Session, tool: &str, from: P, to: P) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [[from.0, from.1], [to.0, to.1]]})))
}

fn rectangle(s: &mut Session, at: P) -> u32 {
    drop_shape(s, "legacy.rectangle", at.0, at.1)
}

fn move_by(s: &mut Session, id: u32, by: P) {
    run(s, "shape.move", json!({"ids": [id], "dx": by.0, "dy": by.1}));
}

fn path_of(s: &Session, id: u32) -> Vec<P> {
    connector_path(doc(s), 1, id).unwrap().points
}

fn end_of(d: &Document, id: u32, which: &str) -> P {
    (num(d, id, &format!("{which}X")), num(d, id, &format!("{which}Y")))
}

fn assert_path(s: &Session, id: u32, want: &[P], what: &str) {
    let path = path_of(s, id);
    assert!(path.len() == want.len() && path.iter().zip(want).all(|(a, b)| near(*a, *b)), "{what}: {path:?}, not {want:?}");
}

/// How much of the leg `a` lies on the leg `b`, for two legs of one level or one upright line.
fn shared(a: (P, P), b: (P, P)) -> f64 {
    let turned = |(p, q): (P, P)| ((p.1, p.0), (q.1, q.0));
    let level = |(p, q): (P, P)| (p.1 - q.1).abs() < 1.0e-6;
    let (a, b) = if level(a) { (a, b) } else { (turned(a), turned(b)) };
    if !level(a) || !level(b) || (a.0.1 - b.0.1).abs() > 1.0e-6 {
        return 0.0;
    }
    (a.0.0.max(a.1.0).min(b.0.0.max(b.1.0)) - a.0.0.min(a.1.0).max(b.0.0.min(b.1.0))).max(0.0)
}

/// The connector goes in level and upright legs to exactly `at`, with no more than `corners` corners, and no leg of it lies on the line `line`.
fn assert_meets(s: &Session, id: u32, line: u32, at: P, corners: usize, what: &str) {
    let path = path_of(s, id);
    let last = *path.last().unwrap();
    assert!(near(last, at) && near(end_of(doc(s), id, "End"), at), "{what}: ends at {last:?}, not {at:?}: {path:?}");
    assert!(path.len() <= corners + 2, "{what}: more than {corners} corners: {path:?}");
    let square = |leg: &[P]| (leg[0].0 - leg[1].0).abs() < 1.0e-6 || (leg[0].1 - leg[1].1).abs() < 1.0e-6;
    assert!(path.windows(2).all(square), "{what}: a slanted leg: {path:?}");
    let target = path_of(s, line);
    for leg in path.windows(2) {
        let along: f64 = target.windows(2).map(|other| shared((leg[0], leg[1]), (other[0], other[1]))).sum();
        assert!(along < 1.0e-6, "{what}: {leg:?} runs along the line: {path:?} on {target:?}");
    }
}

/// The path of a connector from a rectangle at `shape` to the place `at` of `line`.
fn assert_from(s: &mut Session, shape: P, (line, at): (u32, P), want: &[P], what: &str) {
    let shape = rectangle(s, shape);
    let id = join(s, &whole(shape), &on(line, at));
    assert_path(s, id, want, what);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ one line

#[test]
fn an_upright_line_is_met_from_the_side_the_other_shape_is_on() {
    let mut s = blank_session();
    let line = straight_wire(&mut s, (4.0, 1.0), (4.0, 7.0));
    assert_from(&mut s, (7.0, 4.0), (line, (4.0, 4.0)), &[(6.25, 4.0), (4.0, 4.0)], "from the right");
    assert_from(&mut s, (1.0, 4.0), (line, (4.0, 4.0)), &[(1.75, 4.0), (4.0, 4.0)], "from the left");
    for (shape, what) in [((4.0, 9.0), "in line above"), ((4.0, -1.0), "in line below")] {
        let shape = rectangle(&mut s, shape);
        let id = join(&mut s, &whole(shape), &on(line, (4.0, 4.0)));
        assert_meets(&s, id, line, (4.0, 4.0), 3, what);
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_level_line_is_met_from_the_side_the_other_shape_is_on() {
    let mut s = blank_session();
    let line = straight_wire(&mut s, (1.0, 4.0), (7.0, 4.0));
    assert_from(&mut s, (4.0, 7.0), (line, (4.0, 4.0)), &[(4.0, 6.5), (4.0, 4.0)], "from above");
    assert_from(&mut s, (4.0, 1.0), (line, (4.0, 4.0)), &[(4.0, 1.5), (4.0, 4.0)], "from below");
    for (shape, what) in [((9.0, 4.0), "in line on the right"), ((-1.0, 4.0), "in line on the left")] {
        let shape = rectangle(&mut s, shape);
        let id = join(&mut s, &whole(shape), &on(line, (4.0, 4.0)));
        assert_meets(&s, id, line, (4.0, 4.0), 3, what);
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The line rises 1 for every 2 along, so a level leg does not follow it.
#[test]
fn a_slanted_line_is_met_straight_from_each_of_the_four_sides() {
    let mut s = blank_session();
    let line = drawn(&mut s, "line", (1.0, 1.0), (9.0, 5.0));
    let at = (5.0, 3.0);
    assert_from(&mut s, (9.0, 3.0), (line, at), &[(8.25, 3.0), at], "from the right");
    assert_from(&mut s, (1.0, 3.0), (line, at), &[(1.75, 3.0), at], "from the left");
    assert_from(&mut s, (5.0, 6.0), (line, at), &[(5.0, 5.5), at], "from above");
    assert_from(&mut s, (5.0, 0.0), (line, at), &[(5.0, 0.5), at], "from below");
    assert_eq!(check_session(&s), Ok(()));
}

/// A leg that follows a line that is all but level is seen as a part of it.
#[test]
fn a_line_that_is_all_but_level_is_not_met_from_its_ends() {
    let mut s = blank_session();
    let line = drawn(&mut s, "line", (1.0, 3.6), (9.0, 4.4));
    let shape = rectangle(&mut s, (12.0, 4.0));
    let id = join(&mut s, &whole(shape), &on(line, (5.0, 4.0)));
    let path = path_of(&s, id);
    let [.., before, last] = path[..] else { panic!("{path:?}") };
    assert!(near(last, (5.0, 4.0)) && (before.0 - last.0).abs() < 1.0e-6, "the last leg is upright: {path:?}");
}

/// The connector goes from (1, 1) up to y 4 and level to (4, 4).
#[test]
fn a_right_angled_line_is_met_in_the_middle_of_a_leg_and_at_a_corner() {
    let mut s = blank_session();
    let line = wire(&mut s, (1.0, 1.0), (4.0, 4.0));
    assert_path(&s, line, &[(1.0, 1.0), (1.0, 4.0), (4.0, 4.0)], "the line");
    let middle = (1.0, 2.5);
    assert_from(&mut s, (6.0, 2.5), (line, middle), &[(5.25, 2.5), middle], "the middle, from the right");
    assert_from(&mut s, (-2.0, 2.5), (line, middle), &[(-1.25, 2.5), middle], "the middle, from the left");
    let corner = (1.0, 4.0);
    assert_from(&mut s, (1.0, 7.0), (line, corner), &[(1.0, 6.5), corner], "the corner, from above");
    assert_from(&mut s, (-2.0, 4.0), (line, corner), &[(-1.25, 4.0), corner], "the corner, from the left");
    for (shape, what) in [((7.0, 4.0), "the corner, in line with a leg"), ((1.0, -1.5), "the corner, in line with the other leg")] {
        let shape = rectangle(&mut s, shape);
        let id = join(&mut s, &whole(shape), &on(line, corner));
        assert_meets(&s, id, line, corner, 3, what);
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_arc_is_met_on_its_curve() {
    let mut s = blank_session();
    let arc = drawn(&mut s, "arc", (1.0, 1.0), (5.0, 4.0));
    for (shape, what) in [((9.0, 2.0), "from the right"), ((-2.0, 3.0), "from the left"), ((3.0, 8.0), "from above"), ((3.0, -3.0), "from below")] {
        let shape = rectangle(&mut s, shape);
        let id = join(&mut s, &whole(shape), &json!({"id": arc, "x": 3.0, "y": 2.5}));
        let at = end_of(doc(&s), id, "End");
        let path = path_of(&s, id);
        assert!(near(*path.last().unwrap(), at) && path.len() <= 4, "{what}: {path:?}, the end at {at:?}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// A point of a line that faces a way of its own is met from there, as the way is written, wherever the other shape is. An arc has a box with an area, and out of it the opposite way is the
/// shorter one for some of the ways: that is the rule of a shape's point and not of a line's.
#[test]
fn a_point_of_a_line_that_faces_a_way_is_met_from_that_way_wherever_the_shape_is() {
    let mut s = blank_session();
    let arc = drawn(&mut s, "arc", (1.0, 1.0), (5.0, 4.0));
    let ids = [(9.0, 2.0), (-3.0, 3.0)].map(|at| {
        let shape = rectangle(&mut s, at);
        join(&mut s, &whole(shape), &json!({"id": arc, "x": 3.0, "y": 2.5}))
    });
    assert_eq!(connection_points(doc(&s), 1, arc).len(), 1, "both are glued to one point");
    // The frame of an arc is turned along the line between its ends, and the cells of a point are of that frame.
    let (sin, cos) = num(doc(&s), arc, "Angle").sin_cos();
    for way in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let of_the_frame = (way.0 * cos + way.1 * sin, way.1 * cos - way.0 * sin);
        for (cell, value) in [("Connections.DirX1", of_the_frame.0), ("Connections.DirY1", of_the_frame.1)] {
            run(&mut s, "sheet.set_cell", json!({"page": 1, "id": arc, "cell": cell, "formula": value.to_string()}));
        }
        let (at, faces) = own_point(doc(&s), arc);
        assert!(near(faces, way), "the point faces {faces:?}, not {way:?}");
        for id in ids {
            run(&mut s, "connector.reset", json!({"ids": [id]}));
            let path = path_of(&s, id);
            let [.., before, last] = path[..] else { panic!("{path:?}") };
            let leg = (before.0 - last.0, before.1 - last.1);
            assert!(near(last, at), "{way:?}: {path:?} does not end at {at:?}");
            let (ahead, across) = (leg.0 * way.0 + leg.1 * way.1, leg.0 * way.1 - leg.1 * way.0);
            assert!(ahead > 1.0e-6 && across.abs() < 1.0e-6, "connector {id} comes in from {leg:?}, and the point faces {way:?}: {path:?}");
        }
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_free_begin_takes_the_way_with_the_fewest_corners() {
    let mut s = blank_session();
    let line = straight_wire(&mut s, (4.0, 1.0), (4.0, 7.0));
    let id = join(&mut s, &free((6.0, 5.5)), &on(line, (4.0, 4.0)));
    assert_path(&s, id, &[(6.0, 5.5), (6.0, 4.0), (4.0, 4.0)], "one corner");
}

#[test]
fn an_arrowhead_ends_on_the_point() {
    let mut s = blank_session();
    let line = straight_wire(&mut s, (4.0, 1.0), (4.0, 7.0));
    let shape = rectangle(&mut s, (7.0, 4.0));
    let id = join(&mut s, &whole(shape), &on(line, (4.0, 4.0)));
    for arrow in ["0", "4", "13"] {
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "EndArrow", "formula": arrow}));
        run(&mut s, "connector.reset", json!({"ids": [id]}));
        assert_path(&s, id, &[(6.25, 4.0), (4.0, 4.0)], arrow);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ what moves

#[test]
fn a_line_that_is_moved_is_still_met_straight() {
    let mut s = blank_session();
    let line = straight_wire(&mut s, (4.0, 1.0), (4.0, 7.0));
    let shape = rectangle(&mut s, (7.0, 4.0));
    let id = join(&mut s, &whole(shape), &on(line, (4.0, 4.0)));
    move_by(&mut s, line, (-1.0, 0.0));
    assert_path(&s, id, &[(6.25, 4.0), (3.0, 4.0)], "moved away");
    move_by(&mut s, line, (6.0, 0.0));
    assert_path(&s, id, &[(7.75, 4.0), (9.0, 4.0)], "moved to the other side of the shape");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_line_that_is_routed_again_is_still_met_beside_it() {
    let mut s = blank_session();
    // A line of this style turns half way between its shapes.
    run(&mut s, "page.set_routing", json!({"style": "simple", "direction": "left_to_right"}));
    let (a, b) = (rectangle(&mut s, (1.0, 6.0)), rectangle(&mut s, (7.0, 6.0)));
    let line = join(&mut s, &json!({"id": a, "point": 3}), &json!({"id": b, "point": 1}));
    let shape = rectangle(&mut s, (4.0, 2.0));
    let id = join(&mut s, &whole(shape), &on(line, (4.0, 6.0)));
    assert_path(&s, id, &[(4.0, 2.5), (4.0, 6.0)], "level");
    // The line now has an upright leg at x 4, and the point stands in the middle of it, right above the shape.
    move_by(&mut s, b, (0.0, 2.0));
    assert_path(&s, line, &[(1.75, 6.0), (4.0, 6.0), (4.0, 8.0), (6.25, 8.0)], "the line");
    assert_meets(&s, id, line, (4.0, 7.0), 3, "routed again");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn two_connectors_on_one_point_both_go_there_straight() {
    let mut s = blank_session();
    let line = straight_wire(&mut s, (4.0, 1.0), (4.0, 7.0));
    let (left, right) = (rectangle(&mut s, (1.0, 4.0)), rectangle(&mut s, (7.0, 4.0)));
    let ids = [left, right].map(|shape| join(&mut s, &whole(shape), &on(line, (4.0, 4.0))));
    move_by(&mut s, line, (0.5, 0.0));
    assert_path(&s, ids[0], &[(1.75, 4.0), (4.5, 4.0)], "from the left");
    assert_path(&s, ids[1], &[(6.25, 4.0), (4.5, 4.0)], "from the right");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ two lines

#[test]
fn a_connector_between_two_lines_leaves_the_one_and_meets_the_other_square() {
    let mut s = blank_session();
    let (left, right) = (straight_wire(&mut s, (2.0, 1.0), (2.0, 7.0)), straight_wire(&mut s, (6.0, 1.0), (6.0, 7.0)));
    let level = join(&mut s, &on(left, (2.0, 4.0)), &on(right, (6.0, 4.0)));
    assert_path(&s, level, &[(2.0, 4.0), (6.0, 4.0)], "on one height");
    let stepped = join(&mut s, &on(left, (2.0, 2.0)), &on(right, (6.0, 5.0)));
    assert_path(&s, stepped, &[(2.0, 2.0), (2.1875, 2.0), (2.1875, 5.0), (6.0, 5.0)], "on two heights");
    let own = join(&mut s, &on(left, (2.0, 3.0)), &on(left, (2.0, 6.0)));
    assert_meets(&s, own, left, (2.0, 6.0), 2, "both ends on one line");
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the flows of BPMN

/// The first connection point of a shape: where it is on the page, and the way it faces.
fn own_point(d: &Document, id: u32) -> (P, P) {
    let points = connection_points(d, 1, id);
    let point = points.first().unwrap();
    ((point.x, point.y), (point.dir_x, point.dir_y))
}

/// The formula of a cell of that point.
fn own_formula(d: &Document, id: u32, name: &str) -> String {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::in_row("Connection", None, RowKey::Ix(0), name)).unwrap();
    found.formula.cell.and_then(|cell| cell.formula.text()).unwrap_or_default().to_owned()
}

/// An upright message flow from (2, 3.5) to (2, 0.5), an envelope whose left side is at (3.425, 2), and an association from it to the flow's own point. → the flow, the envelope and the
/// association.
fn envelope_beside_a_flow(s: &mut Session) -> [u32; 3] {
    let flow = drop_shape(s, "bpmn.message-flow", 6.0, 6.0);
    for (end, at) in [("begin", (2.0, 3.5)), ("end", (2.0, 0.5))] {
        run(s, "connector.reconnect", json!({"id": flow, "end": end, "target": free(at)}));
    }
    straighten(s, flow);
    let envelope = drop_shape(s, "bpmn.message", 3.8, 2.0);
    let association = drop_shape(s, "bpmn.association", 6.0, 6.0);
    run(s, "connector.reconnect", json!({"id": association, "end": "begin", "target": whole(envelope)}));
    run(s, "connector.reconnect", json!({"id": association, "end": "end", "target": {"id": flow, "point": 0}}));
    [flow, envelope, association]
}

fn assert_level(s: &Session, association: u32, at: P, what: &str) {
    let path = path_of(s, association);
    assert!(path.len() == 2 && near(path[1], at) && (path[0].1 - at.1).abs() < 1.0e-6, "{what}: {path:?}, not one level leg to {at:?}");
}

#[test]
fn an_association_goes_straight_to_the_own_point_of_a_flow_and_ends_on_it() {
    let mut s = blank_session();
    let [flow, envelope, association] = envelope_beside_a_flow(&mut s);
    assert_level(&s, association, (2.0, 2.0), "glued");
    assert!(near(own_point(doc(&s), flow).0, (2.0, 2.0)), "{:?}", own_point(doc(&s), flow));
    assert!(near(own_point(doc(&s), flow).1, (0.0, 0.0)), "a line may come to it from any side");
    move_by(&mut s, flow, (0.5, 0.0));
    assert_level(&s, association, (2.5, 2.0), "the flow moved");
    move_by(&mut s, envelope, (-3.0, 0.0));
    assert_level(&s, association, (2.5, 2.0), "the envelope on the other side");
    assert_eq!(check_session(&s), Ok(()));
}

/// A flow that nothing is glued to keeps the point of its master, and gluing is one undo step with what it does to the flow.
#[test]
fn a_flow_holds_its_own_point_on_its_path_only_when_something_is_glued_to_it() {
    let mut s = blank_session();
    let flow = drop_shape(&mut s, "bpmn.sequence-flow", 4.0, 4.0);
    straighten(&mut s, flow);
    let task = drop_shape(&mut s, "bpmn.task", 4.0, 7.0);
    let held = |s: &Session| own_formula(doc(s), flow, "Y").contains("POINTALONGPATH");
    move_by(&mut s, flow, (0.0, 0.5));
    assert!(!held(&s), "nothing is glued to it");
    let before = doc(&s).clone();
    let association = join(&mut s, &whole(task), &json!({"id": flow, "point": 0}));
    assert!(held(&s));
    let begin = end_of(doc(&s), flow, "Begin");
    let end = end_of(doc(&s), flow, "End");
    assert!(near(end_of(doc(&s), association, "End"), ((begin.0 + end.0) / 2.0, (begin.1 + end.1) / 2.0)));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(*doc(&s), before, "one step takes both back");
}

/// A drawing saved while the flows kept their masters' points is put right by the next edit that moves one of the shapes.
#[test]
fn an_association_of_an_older_drawing_is_put_on_the_flow_when_a_shape_of_it_moves() {
    let mut s = blank_session();
    let [flow, envelope, association] = envelope_beside_a_flow(&mut s);
    let edited = s.edit("test: a drawing with the points of the masters", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == flow).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet);
        for name in ["X", "Y", "DirX", "DirY"] {
            sheet.remove_cell(&CellAddr::in_row("Connection", None, RowKey::Ix(0), name));
        }
        Ok(())
    });
    edited.unwrap();
    move_by(&mut s, envelope, (0.25, 0.0));
    assert_level(&s, association, (2.0, 2.0), "the envelope moved");
    assert_eq!(check_session(&s), Ok(()));
}

/// The own point of a flow that a person moved is theirs.
#[test]
fn an_own_point_that_was_moved_by_hand_stays_where_it_is() {
    let mut s = blank_session();
    let flow = drop_shape(&mut s, "bpmn.sequence-flow", 4.0, 4.0);
    let task = drop_shape(&mut s, "bpmn.task", 4.0, 7.0);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": flow, "cell": "Connections.X1", "formula": "Width*0.25"}));
    join(&mut s, &whole(task), &json!({"id": flow, "point": 0}));
    assert_eq!(own_formula(doc(&s), flow, "X"), "Width*0.25");
}

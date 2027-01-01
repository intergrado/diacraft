//! Shape geometry under Glue to glues the end of a line and that of a connector to a line and to a connector, as to the side of a rectangle:
//! by a connection point that is made at that place of the path and goes with its last end. At an end and at a bend of the path it glues nothing.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, connector_path, shape_corners};
use diacraft_engine::snap::OPTIONS;
use serde_json::{Map, Value as Json, json};

use super::{cell, formula, glued, own_rows, point_glue, points};
use crate::draw::protect::protect::set;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// A screen point in paper inches, at 100 %.
const PIXEL: f64 = 1.0 / 96.0;
/// The kinds of the shape that an end is let go on, and of the shape whose end it is.
const KINDS: [&str; 2] = ["line", "connector"];

type P = (f64, f64);

/// Snap and Glue on, and of the boxes under them those in `on` alone.
fn ticked(s: &mut Session, on: &[&str]) {
    let options: Map<String, Json> =
        OPTIONS.iter().map(|o| (o.name.to_owned(), json!(matches!(o.name, "snap" | "glue") || on.contains(&o.name)))).collect();
    run(s, "snap.set", Json::Object(options));
}

/// A line of the Line tool or a connector with free ends, between two places.
fn made(s: &mut Session, kind: &str, from: P, to: P) -> u32 {
    let answer = if kind == "line" {
        run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[from.0, from.1], [to.0, to.1]]}))
    } else {
        run(s, "connector.add", json!({"page": 1, "from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}}))
    };
    id_of(&answer)
}

/// [`made`], and a connector too is one straight leg, which a long one of the Right-Angle style is not.
fn laid(s: &mut Session, kind: &str, from: P, to: P) -> u32 {
    let id = made(s, kind, from, to);
    if kind == "connector" {
        run(s, "connector.style", json!({"ids": [id], "style": "straight"}));
    }
    id
}

/// A session with the boxes `on` ticked, a shape of the kind `under` from (2, 2) to (6, 2), and one of the kind `of` from (4, 5) to (7, 5). → the session and the two.
fn world(on: &[&str], under: &str, of: &str) -> (Session, u32, u32) {
    let mut s = blank_session();
    ticked(&mut s, on);
    let target = laid(&mut s, under, (2.0, 2.0), (6.0, 2.0));
    let dragged = made(&mut s, of, (4.0, 5.0), (7.0, 5.0));
    (s, target, dragged)
}

/// Lets the end of shape `id` go at `p` with the pull of the snap at 100 %. → what it is glued to.
fn let_go(s: &mut Session, id: u32, p: P) -> Json {
    let target = json!({"page": 1, "id": id, "end": "end", "target": {"x": p.0, "y": p.1}, "snap": {"zoom": 96.0}});
    run(s, "connector.reconnect", target)["end"].clone()
}

fn end_of(s: &Session, id: u32) -> P {
    (num(doc(s), id, "EndX"), num(doc(s), id, "EndY"))
}

fn is_at(a: P, b: P) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) < 2.0e-6
}

/// The formula and the number of the cell `name` of the first connection point of `id`.
fn of_point(s: &Session, id: u32, name: &str) -> (Option<String>, f64) {
    let addr = CellAddr::in_row("Connection", None, RowKey::Ix(0), name);
    let sheet = SheetRef::Shape(doc(s).find_shape(Owner::Page(1), id).unwrap());
    let number = Resolver::new(doc(s)).resolve(&sheet, &addr).and_then(|found| found.value.cell?.value.as_ref()?.number());
    (formula(doc(s), id, &addr), number.unwrap_or(f64::NAN))
}

/// The middle of the first leg of the path of `id`.
fn middle(s: &Session, id: u32) -> P {
    let legs = connector_path(doc(s), 1, id).unwrap().points;
    ((legs[0].0 + legs[1].0) / 2.0, (legs[0].1 + legs[1].1) / 2.0)
}

/// Four pixels beside the line and the connector, for the end of a line and of a connector: on it, glued to a new connection point, one step. The end follows and one undo takes all back.
#[test]
fn snap_line_v2_an_end_beside_a_line_or_a_connector_is_glued_to_a_new_point_of_it() {
    for under in KINDS {
        for of in KINDS {
            let (mut s, target, dragged) = world(&["snap_geometry", "glue_geometry"], under, of);
            let before = snapshot(&s);
            assert_eq!(let_go(&mut s, dragged, (4.5, 2.04)), json!({"id": target, "point": 0}), "{of} on {under}");
            assert!(is_at(end_of(&s, dragged), (4.5, 2.0)), "{of} on {under}: {:?}", end_of(&s, dragged));
            assert_eq!(glued(doc(&s), dragged, "End"), Some((target, 0)), "{of} on {under}");
            assert_eq!(doc(&s).page(1).unwrap().connects.len(), 1, "{of} on {under}");
            for name in ["EndX", "EndY"] {
                assert_eq!(formula(doc(&s), dragged, &cell(name)), point_glue(target, 1), "{of} on {under}");
            }
            // Plain values in the frame of the target, and the mark that glue made the point.
            assert_eq!(own_rows(doc(&s), target), Some(1), "{of} on {under}");
            let row = ["X", "Y", "DirX", "DirY", "Type", "AutoGen"].map(|name| of_point(&s, target, name).1);
            assert!(row.iter().zip([2.5, 0.0, 0.0, 0.0, 0.0, 1.0]).all(|(got, want)| (got - want).abs() < 2.0e-6), "{of} on {under}: {row:?}");
            assert_eq!(of_point(&s, target, "X").0, None, "{of} on {under}");
            // One step, whose undo takes the point too.
            assert_eq!(s.history().unwrap().next_undo_label(), Some("Size Object"));
            assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(snapshot(&s).document, before.document, "{of} on {under}");
            run(&mut s, "edit.redo", json!({}));
            run(&mut s, "shape.move", json!({"page": 1, "ids": [target], "dx": 0.0, "dy": -1.0}));
            assert!(is_at(end_of(&s, dragged), (4.5, 1.0)), "{of} on {under}: {:?}", end_of(&s, dragged));
            assert_eq!(check_session(&s), Ok(()));
        }
    }
}

#[test]
fn snap_line_v2_with_nothing_ticked_under_snap_to_an_end_let_go_right_on_it_is_glued() {
    for under in KINDS {
        for of in KINDS {
            let (mut s, target, dragged) = world(&["glue_geometry"], under, of);
            assert_eq!(let_go(&mut s, dragged, (4.5, 2.0)), json!({"id": target, "point": 0}), "{of} on {under}");
            assert!(is_at(end_of(&s, dragged), (4.5, 2.0)), "{of} on {under}");
            // As far as the strength of Geometry pulls, and no farther.
            assert_eq!(let_go(&mut s, dragged, (3.5, 2.0 + 9.0 * PIXEL)), Json::Null, "{of} on {under}");
            assert_eq!(own_rows(doc(&s), target), Some(0), "{of} on {under}: the point goes with the end");
        }
    }
}

#[test]
fn a_new_connector_and_a_drawn_line_are_glued_there_too() {
    for under in KINDS {
        let (mut s, target, _) = world(&["glue_geometry"], under, "line");
        let snap = json!({"page": 1, "from": {"x": 3.0, "y": 2.03}, "to": {"x": 4.5, "y": 4.0}, "snap": {"zoom": 96.0}});
        let added = run(&mut s, "connector.add", snap);
        assert_eq!((&added["begin"], &added["end"]), (&json!({"id": target, "point": 0}), &Json::Null), "{under}");
        let ends = json!({"page": 1, "tool": "line", "points": [[4.0, 4.5], [5.0, 2.0]], "end": {"id": target, "x": 5.0, "y": 2.0}});
        let drawn = run(&mut s, "shape.draw", ends);
        assert_eq!(drawn["end"], json!({"id": target, "point": 1}), "{under}");
        assert_eq!(s.history().unwrap().next_undo_label(), Some("Add 1-D Shape"));
        // What the snap says of the place, for a program that asks before.
        let asked = run(&mut s, "snap.at", json!({"page": 1, "x": 2.5, "y": 2.03, "connect": true, "zoom": 96.0}));
        assert_eq!((&asked["glue"]["kind"], &asked["glue"]["shape"]), (&json!("outline"), &json!(target)), "{under}: {asked}");
        let mark = asked["marks"].as_array().unwrap().iter().find(|mark| mark["mark"] == "place").unwrap_or_else(|| panic!("{asked}"));
        assert_eq!((&mark["target"], &mark["shape"]), (&json!("outline"), &json!(target)), "{under}: {asked}");
    }
}

/// Shape vertices under Snap to puts the end of a line exactly on the end of the other line, from beside it and from short of it, and it is free there.
#[test]
fn snap_line_v1_beside_the_end_of_a_line_shape_vertices_puts_the_end_of_a_line_on_it_free() {
    for on in [["snap_vertices", "glue_geometry"].as_slice(), &["snap_vertices", "snap_geometry", "glue_geometry"]] {
        for under in KINDS {
            let (mut s, target, line) = world(on, under, "line");
            for p in [(6.05, 2.0), (6.0 - 5.0 * PIXEL, 2.0), (6.0, 2.0 + 5.0 * PIXEL), (2.0 + 3.0 * PIXEL, 2.0 - 3.0 * PIXEL)] {
                assert_eq!(let_go(&mut s, line, p), Json::Null, "{on:?}, {under}, {p:?}");
                let at = (if p.0 > 4.0 { 6.0 } else { 2.0 }, 2.0);
                assert!(is_at(end_of(&s, line), at), "{on:?}, {under}: {p:?} goes to {:?}", end_of(&s, line));
            }
            assert_eq!(own_rows(doc(&s), target), None, "{on:?}, {under}");
            assert_eq!(let_go(&mut s, line, (4.5, 2.0)), json!({"id": target, "point": 0}), "{on:?}, {under}: away from its ends");
        }
    }
}

/// The end of a connector is glued to the path beside that end, as with Shape vertices clear. Where nothing glues it, on the end and past it, it goes onto the end as that of a line does, and it
/// is free there. Where Shape geometry is clear under Glue to the vertices pull it alone, and the path does not.
#[test]
fn a_connector_s_end_is_glued_to_the_path_before_it_goes_onto_the_end_of_it() {
    for under in KINDS {
        let (mut s, target, wire) = world(&["snap_vertices", "snap_geometry", "glue_geometry"], under, "connector");
        assert_eq!(let_go(&mut s, wire, (6.0 - 5.0 * PIXEL, 2.0)), json!({"id": target, "point": 0}), "{under}");
        assert!(is_at(end_of(&s, wire), (6.0 - 5.0 * PIXEL, 2.0)), "{under}: {:?}", end_of(&s, wire));
        for p in [(6.0, 2.0), (6.05, 2.0), (6.0 + 3.0 * PIXEL, 2.0 + 3.0 * PIXEL)] {
            assert_eq!(let_go(&mut s, wire, p), Json::Null, "{under}, {p:?}");
            assert!(is_at(end_of(&s, wire), (6.0, 2.0)), "{under}: {p:?} goes to {:?}", end_of(&s, wire));
        }
        assert_eq!(own_rows(doc(&s), target).unwrap_or(0), 0, "{under}: no point is left");
        ticked(&mut s, &["snap_vertices", "snap_geometry"]);
        for (p, at) in [((6.0 - 5.0 * PIXEL, 2.03), (6.0, 2.0)), ((4.5, 2.04), (4.5, 2.04)), ((6.0 + 11.0 * PIXEL, 2.0), (6.0 + 11.0 * PIXEL, 2.0))] {
            assert_eq!(let_go(&mut s, wire, p), Json::Null, "{under}, {p:?}");
            assert!(is_at(end_of(&s, wire), at), "{under}: {p:?} goes to {:?}", end_of(&s, wire));
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// What a shape takes of a connector's end goes before the end of a line that is nearer: its connection point, the whole of it at a corner, and its edge.
#[test]
fn a_shape_takes_a_connector_s_end_before_the_end_of_a_line_beside_it() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let point = connection_points(doc(&s), 1, shape).first().map(|point| (point.x, point.y)).unwrap();
    let corners = shape_corners(doc(&s), 1, shape).unwrap();
    let (corner, quarter) = (corners[0], corners[0].0 + (corners[2].0 - corners[0].0) / 4.0);
    for (on, near, takes) in [
        ("glue_connection_points", point, json!({"id": shape, "point": 0})),
        ("glue_guides", corner, json!({"id": shape, "point": null})),
        ("glue_geometry", (quarter, corner.1), json!(shape)),
    ] {
        ticked(&mut s, &["snap_vertices", on]);
        let line = made(&mut s, "line", (near.0 - 3.0 * PIXEL, near.1 - 3.0 * PIXEL), (near.0 - 1.0, near.1 - 3.0));
        let wire = made(&mut s, "connector", (1.0, 1.0), (2.0, 1.0));
        let glue = let_go(&mut s, wire, (near.0 - 2.0 * PIXEL, near.1 - 2.0 * PIXEL));
        assert_eq!(if on == "glue_geometry" { &glue["id"] } else { &glue }, &takes, "{on}: {glue}");
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [line, wire]}));
    }
}

/// At an end and at a bend Shape geometry glues nothing: the end stays there. A screen point along the path from there it does.
#[test]
fn at_an_end_and_at_a_bend_shape_geometry_glues_nothing() {
    for of in KINDS {
        let mut s = blank_session();
        ticked(&mut s, &["glue_geometry"]);
        let line = made(&mut s, "line", (2.0, 2.0), (6.0, 2.0));
        let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 1.0, "y": 4.0}, "to": {"x": 5.0, "y": 7.0}})));
        let legs = route(doc(&s), wire);
        assert!(legs.len() >= 3, "{legs:?}");
        let dragged = made(&mut s, of, (7.0, 5.0), (7.5, 5.5));
        for (id, corner) in [(line, (6.0, 2.0)), (line, (2.0, 2.0)), (wire, legs[0]), (wire, legs[1]), (wire, legs[2])] {
            assert_eq!(let_go(&mut s, dragged, corner), Json::Null, "{of}, at {corner:?}");
            assert!(is_at(end_of(&s, dragged), corner), "{of}, at {corner:?}: {:?}", end_of(&s, dragged));
            assert_eq!(own_rows(doc(&s), id).unwrap_or(0), 0, "{of}, at {corner:?}");
        }
        let short = |from: P, to: P| {
            let far = (to.0 - from.0).hypot(to.1 - from.1);
            (from.0 + (to.0 - from.0) * PIXEL / far, from.1 + (to.1 - from.1) * PIXEL / far)
        };
        assert_eq!(let_go(&mut s, dragged, short((6.0, 2.0), (2.0, 2.0)))["id"], json!(line), "{of}");
        assert_eq!(let_go(&mut s, dragged, short(legs[1], legs[0]))["id"], json!(wire), "{of}");
    }
}

#[test]
fn without_the_box_under_glue_to_the_end_of_a_line_is_free_on_it_and_that_of_a_connector_stays() {
    for under in KINDS {
        for (of, y) in [("line", 2.0), ("connector", 2.04)] {
            let (mut s, target, dragged) = world(&["snap_geometry", "snap_vertices"], under, of);
            assert_eq!(let_go(&mut s, dragged, (4.5, 2.04)), Json::Null, "{of} on {under}");
            assert!(is_at(end_of(&s, dragged), (4.5, y)), "{of} on {under}: {:?}", end_of(&s, dragged));
            assert_eq!(own_rows(doc(&s), target), None, "{of} on {under}");
            // With the Glue switch off the box under Glue to says nothing.
            run(&mut s, "snap.set", json!({"glue_geometry": true, "glue": false}));
            assert_eq!(let_go(&mut s, dragged, (4.5, 2.04)), Json::Null, "{of} on {under}");
        }
    }
}

/// No end is glued to its own line, nor to a line that hangs on it, directly or through another: it stays free, and the command makes no fault of it.
#[test]
fn an_end_is_not_glued_to_what_hangs_on_its_own_line() {
    for kind in KINDS {
        let mut s = blank_session();
        ticked(&mut s, &["glue_geometry", "snap_geometry"]);
        let first = laid(&mut s, kind, (1.0, 1.0), (6.0, 1.0));
        let second = made(&mut s, kind, (2.0, 4.0), (2.0, 6.0));
        assert_eq!(let_go(&mut s, second, (2.0, 1.0)), json!({"id": first, "point": 0}), "{kind}");
        let third = made(&mut s, kind, (6.0, 3.0), (6.0, 6.0));
        assert_eq!(let_go(&mut s, third, (2.0, 2.0)), json!({"id": second, "point": 0}), "{kind}");
        // On itself, on the one that hangs on it, and on the one that hangs on that.
        for p in [(3.0, 1.0), middle(&s, second), middle(&s, third)] {
            assert_eq!(let_go(&mut s, first, p), Json::Null, "{kind}, at {p:?}");
            assert!(is_at(end_of(&s, first), p), "{kind}, at {p:?}: {:?}", end_of(&s, first));
            run(&mut s, "edit.undo", json!({}));
        }
        // The last in the chain goes on the first.
        assert_eq!(let_go(&mut s, third, (5.0, 1.0)), json!({"id": first, "point": 1}), "{kind}");
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// The point goes with its last end, as on the edge of a shape. One that was there before the glue stays, and so does one made with Shape geometry clear.
#[test]
fn the_point_on_a_line_goes_with_its_last_end() {
    for under in KINDS {
        let (mut s, target, first) = world(&["glue_geometry"], under, "line");
        let second = made(&mut s, "connector", (3.0, 6.0), (5.0, 6.0));
        for id in [first, second] {
            assert_eq!(let_go(&mut s, id, (4.5, 2.0)), json!({"id": target, "point": 0}), "{under}: one point for both");
        }
        let third = made(&mut s, "connector", (1.0, 6.0), (2.0, 6.0));
        assert_eq!(let_go(&mut s, third, (3.0, 2.0)), json!({"id": target, "point": 1}), "{under}");
        run(&mut s, "shape.delete", json!({"ids": [first]}));
        assert_eq!(own_rows(doc(&s), target), Some(2), "{under}: the second still holds the point");
        assert_eq!(let_go(&mut s, second, (5.0, 6.0)), Json::Null);
        // The other point closes up, and the end on it stays.
        assert_eq!((own_rows(doc(&s), target), glued(doc(&s), third, "End")), (Some(1), Some((target, 0))), "{under}");
        assert!(is_at(end_of(&s, third), (3.0, 2.0)), "{under}: {:?}", end_of(&s, third));
        run(&mut s, "shape.delete", json!({"ids": [third]}));
        assert_eq!(own_rows(doc(&s), target), Some(0), "{under}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(own_rows(doc(&s), target), Some(1), "{under}");

        // By Connection points alone, which a program goes by here, the point stays.
        ticked(&mut s, &["glue_connection_points"]);
        run(&mut s, "connector.reconnect", json!({"page": 1, "id": second, "end": "end", "target": {"id": target, "x": 5.5, "y": 2.0}}));
        assert_eq!((own_rows(doc(&s), target), glued(doc(&s), second, "End")), (Some(2), Some((target, 1))), "{under}");
        run(&mut s, "shape.delete", json!({"ids": [second]}));
        assert_eq!(own_rows(doc(&s), target), Some(2), "{under}");
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// On a connector that is routed another way the point keeps its share of the length of the path, and the end stays on the path. It still goes with the end.
#[test]
fn on_a_connector_that_is_routed_another_way_the_point_keeps_its_share_of_the_path() {
    let mut s = blank_session();
    ticked(&mut s, &["glue_geometry"]);
    let (a, b) = (drop_shape(&mut s, "legacy.rectangle", 2.0, 2.0), drop_shape(&mut s, "legacy.rectangle", 6.0, 5.0));
    let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    let line = made(&mut s, "line", (1.0, 8.0), (2.0, 8.0));
    // A third of the way along the leg in the middle.
    let legs = route(doc(&s), wire);
    assert_eq!(legs.len(), 4, "{legs:?}");
    let on = (legs[1].0 + (legs[2].0 - legs[1].0) / 3.0, legs[1].1 + (legs[2].1 - legs[1].1) / 3.0);
    assert_eq!(let_go(&mut s, line, on), json!({"id": wire, "point": 0}));
    // The share of the length of the path at which the end stands, and how far off the path it is.
    let share = |s: &Session| {
        let (legs, p) = (connector_path(doc(s), 1, wire).unwrap().points, end_of(s, line));
        let (mut length, mut best) = (0.0, (f64::INFINITY, 0.0));
        for (from, to) in legs.iter().zip(legs.iter().skip(1)) {
            let way = (to.0 - from.0, to.1 - from.1);
            let whole = way.0.hypot(way.1);
            let along = if whole > 0.0 { (((p.0 - from.0) * way.0 + (p.1 - from.1) * way.1) / whole).clamp(0.0, whole) } else { 0.0 };
            let (x, y) = if whole > 0.0 { (from.0 + way.0 * along / whole, from.1 + way.1 * along / whole) } else { *from };
            let off = (p.0 - x).hypot(p.1 - y);
            if off < best.0 {
                best = (off, length + along);
            }
            length += whole;
        }
        (best.0, best.1 / length)
    };
    let was = share(&s);
    for (dx, dy) in [(0.0, 1.5), (1.0, -3.0), (-5.5, 0.0)] {
        run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": dx, "dy": dy}));
        let now = share(&s);
        assert!(now.0 < 1.0e-6 && (now.1 - was.1).abs() < 1.0e-6, "moved by ({dx}, {dy}): {now:?} for {was:?}");
        assert_eq!(glued(doc(&s), line, "End"), Some((wire, 0)));
    }
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    assert_eq!(own_rows(doc(&s), wire), Some(0));
    assert_eq!(check_session(&s), Ok(()));
}

/// A line that does not show, one whose layer lets nothing snap to it and one whose layer lets nothing glue to it take no end. On the last the end of a line comes, free.
#[test]
fn a_line_that_takes_no_glue_takes_no_end() {
    for of in KINDS {
        let (mut s, target, dragged) = world(&["snap_geometry", "glue_geometry"], "line", of);
        run(&mut s, "layer.add", json!({"name": "Bare", "glue": false}));
        run(&mut s, "layer.assign", json!({"ids": [target], "layers": ["Bare"]}));
        assert_eq!(let_go(&mut s, dragged, (4.5, 2.04)), Json::Null, "{of}");
        let y = if of == "line" { 2.0 } else { 2.04 };
        assert!(is_at(end_of(&s, dragged), (4.5, y)), "{of}: {:?}", end_of(&s, dragged));
        run(&mut s, "layer.set", json!({"layer": "Bare", "glue": true, "snap": false}));
        assert_eq!(let_go(&mut s, dragged, (4.5, 2.04)), Json::Null, "{of}");
        run(&mut s, "layer.set", json!({"layer": "Bare", "snap": true}));
        set(&mut s, target, "LinePattern", "0");
        assert_eq!(let_go(&mut s, dragged, (4.5, 2.04)), Json::Null, "{of}");
        set(&mut s, target, "LinePattern", "1");
        assert_eq!(let_go(&mut s, dragged, (4.5, 2.04)), json!({"id": target, "point": 0}), "{of}");
    }
}

#[test]
fn of_a_line_and_the_side_of_a_shape_the_nearer_takes_the_end() {
    for of in KINDS {
        let (mut s, target, dragged) = world(&["glue_geometry"], "line", of);
        let shape = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[3.0, 2.1], [5.0, 3.0]]})));
        assert_eq!(let_go(&mut s, dragged, (4.2, 2.04)), json!({"id": target, "point": 0}), "{of}");
        assert_eq!(let_go(&mut s, dragged, (4.2, 2.06)), json!({"id": shape, "point": 0}), "{of}");
        assert_eq!(own_rows(doc(&s), target), Some(0), "{of}");
    }
}

/// On a page drawn to a scale the place is that on paper, and the row is in the units of the drawing.
#[test]
fn on_a_page_drawn_to_a_scale_the_end_is_glued_at_the_place_on_paper() {
    let mut s = blank_session();
    ticked(&mut s, &["glue_geometry"]);
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "in", "drawing": 4, "drawing_unit": "ft"}));
    let target = made(&mut s, "line", (2.0, 2.0), (6.0, 2.0));
    let line = made(&mut s, "line", (4.0, 5.0), (7.0, 5.0));
    assert_eq!(let_go(&mut s, line, (4.5, 2.04)), json!({"id": target, "point": 0}));
    let at = end_of(&s, line);
    assert!((at.0 - 4.5 * 48.0).abs() < 1.0e-4 && (at.1 - 2.0 * 48.0).abs() < 1.0e-4, "{at:?}");
    assert_eq!(let_go(&mut s, line, (6.0, 2.0)), Json::Null, "at its end");
}

/// The glue and the mark on the point come back from a file, so the point still goes with the end.
#[test]
fn a_file_keeps_the_glue_to_a_line_and_the_point_still_goes_with_it() {
    for extension in ["vsdx", "diacraft", "odg"] {
        for under in KINDS {
            let (mut s, target, dragged) = world(&["glue_geometry"], under, "connector");
            assert_eq!(let_go(&mut s, dragged, (4.5, 2.0)), json!({"id": target, "point": 0}));
            let dir = Dir::new();
            let path = dir.path(&format!("drawing.{extension}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({"path": path}));
            assert_eq!(glued(doc(&back), dragged, "End"), Some((target, 0)), "{extension}, {under}");
            assert_eq!(points(doc(&back), target).len(), 1, "{extension}, {under}");
            run(&mut back, "shape.delete", json!({"ids": [dragged]}));
            assert_eq!(points(doc(&back), target).len(), 0, "{extension}, {under}: the program still knows that glue made the point");
            assert_eq!(check_session(&back), Ok(()));
        }
    }
}

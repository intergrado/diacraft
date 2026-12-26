//! An end that names a shape and no point of it is glued to the whole of the shape, whether the shape has connection points or not:
//! `connector.add`, `connector.reconnect` and AutoConnect. A container takes glue at its points only
//! and a raised bed takes none. An org chart's lines keep their points.

mod connect_figures;

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners, units_per_inch};
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_whole::{end_at, glue_rows, reopened};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, check_session, run, snapshot};

const POINTS_ONLY: &str = "takes glue at its connection points only: name one, or give a place";

/// How far a place may be from the one meant.
const NEAR: f64 = 1.0e-9;

type P = (f64, f64);

fn assert_at(what: &str, got: P, want: P) {
    assert!((got.0 - want.0).abs() < NEAR && (got.1 - want.1).abs() < NEAR, "{what}: at {got:?}, not at {want:?}");
}

/// The stencil's Rectangle, 1 by 1 in, with its middle at `at`.
fn square(s: &mut Session, at: P) -> u32 {
    let id = drop_shape(s, "rectangle", at.0, at.1);
    run(s, "shape.size", json!({"page": 1, "ids": [id], "width": 1.0, "height": 1.0}));
    id
}

/// Rectangle A at (2, 3) and rectangle B at (6, 6), each 1 by 1 in and each with connection points.
fn two_squares() -> (Session, u32, u32) {
    let mut s = blank_session();
    let (a, b) = (square(&mut s, (2.0, 3.0)), square(&mut s, (6.0, 6.0)));
    assert!([a, b].iter().all(|id| connection_points(doc(&s), 1, *id).len() > 3), "the stencil's Rectangle has connection points");
    (s, a, b)
}

/// The box of shape `id` of page `page`: its lower left and its upper right corner.
fn box_of(d: &Document, page: u32, id: u32) -> (P, P) {
    let corners = shape_corners(d, page, id).unwrap();
    corners.iter().fold(((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)), |(lo, hi), c| ((lo.0.min(c.0), lo.1.min(c.1)), (hi.0.max(c.0), hi.1.max(c.1))))
}

/// The number of the connection point of shape `id` that stands at `at`.
fn point_at(d: &Document, id: u32, at: P) -> u32 {
    connection_points(d, 1, id).into_iter().find(|p| (p.x - at.0).hypot(p.y - at.1) < NEAR).unwrap_or_else(|| panic!("no point at {at:?}")).index
}

/// What each end of connector `id` is glued to: the shape and the `ToPart` of its row, 3 for the whole of the shape and 100 and more for a point.
fn glue(d: &Document, id: u32) -> [Option<(u32, u32)>; 2] {
    let rows = glue_rows(d, id);
    ["BeginX", "EndX"].map(|cell| rows.iter().find(|row| row.0 == cell).map(|row| (row.2, row.3)))
}

/// Runs `command`, which is to be refused with words that hold `words`, and says that the drawing and its undo steps are as they were.
fn assert_refused(s: &mut Session, command: &str, params: &Value, words: &str) {
    let before = snapshot(s);
    let refused = s.execute(command, params).expect_err(&format!("{command} {params} is refused")).to_string();
    assert!(refused.contains(words), "{command} {params}: {refused}");
    let after = snapshot(s);
    assert_eq!((before.document, before.undo_steps), (after.document, after.undo_steps), "{command} {params}: the refusal changes nothing");
}

#[test]
fn a_connector_between_two_shapes_with_no_point_named_is_glued_to_the_whole_of_each() {
    let (mut s, a, b) = two_squares();
    let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}}));
    assert_eq!((&made["begin"], &made["end"]), (&json!({"id": a, "point": null}), &json!({"id": b, "point": null})), "{made}");
    let c = id_of(&made);
    assert_eq!(glue(doc(&s), c), [Some((a, 3)), Some((b, 3))]);
    // Two boxes on a slant: out of the middle of A's top, into the middle of B's left side.
    assert_at("the begin", end_at(doc(&s), c, true), (2.0, 3.5));
    assert_at("the end", end_at(doc(&s), c, false), (5.5, 6.0));
    // B goes under A's right: the ends take the sides that face each other now, as an end on a point does not.
    run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.0, "dy": -3.0}));
    assert_at("the begin after the move", end_at(doc(&s), c, true), (2.5, 3.0));
    assert_at("the end after the move", end_at(doc(&s), c, false), (5.5, 3.0));
    assert_eq!(glue(doc(&s), c), [Some((a, 3)), Some((b, 3))], "and stay whole");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_point_that_is_named_is_the_point_and_the_other_end_stays_whole() {
    let (mut s, a, b) = two_squares();
    let (right, left) = (point_at(doc(&s), a, (2.5, 3.0)), point_at(doc(&s), b, (5.5, 6.0)));
    let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a, "point": right}, "to": {"id": b, "point": left}}));
    assert_eq!((&made["begin"], &made["end"]), (&json!({"id": a, "point": right}), &json!({"id": b, "point": left})), "{made}");
    assert_eq!(glue(doc(&s), id_of(&made)), [Some((a, 100 + right)), Some((b, 100 + left))]);
    let half = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a, "point": right}, "to": {"id": b}}));
    assert_eq!((&half["begin"], &half["end"]), (&json!({"id": a, "point": right}), &json!({"id": b, "point": null})), "{half}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn reconnect_glues_an_end_as_a_new_connector_is_glued() {
    let (mut s, a, b) = two_squares();
    let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"x": 9.0, "y": 1.0}})));
    let first = run(&mut s, "connector.reconnect", json!({"page": 1, "id": c, "end": "begin", "target": {"id": a}}));
    assert_eq!((&first["begin"], &first["end"]), (&json!({"id": a, "point": null}), &Value::Null), "{first}");
    let second = run(&mut s, "connector.reconnect", json!({"page": 1, "id": c, "end": "end", "target": {"id": b}}));
    assert_eq!(second["end"], json!({"id": b, "point": null}), "{second}");
    assert_at("the begin", end_at(doc(&s), c, true), (2.0, 3.5));
    assert_at("the end", end_at(doc(&s), c, false), (5.5, 6.0));
    let bottom = point_at(doc(&s), b, (6.0, 5.5));
    let third = run(&mut s, "connector.reconnect", json!({"page": 1, "id": c, "end": "end", "target": {"id": b, "point": bottom}}));
    assert_eq!(third["end"], json!({"id": b, "point": bottom}), "{third}");
    assert_at("the end on its point", end_at(doc(&s), c, false), (6.0, 5.5));
    assert_eq!(glue(doc(&s), c), [Some((a, 3)), Some((b, 100 + bottom))]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_arrow_glues_both_ends_to_whole_shapes_to_a_copy_to_a_new_master_and_to_a_neighbour() {
    let mut s = blank_session();
    let a = square(&mut s, (2.0, 3.0));
    for (params, what) in [
        (json!({"from": a, "direction": "right"}), "a copy"),
        (json!({"from": a, "direction": "up", "master": "ellipse"}), "a new master"),
        (json!({"from": a, "direction": "down", "existing": true}), "a click with no neighbour"),
    ] {
        let made = run(&mut s, "connector.autoconnect", params);
        let (shape, c) = (id_of(&made), u32::try_from(made["connector"].as_u64().unwrap()).unwrap());
        assert_eq!(glue(doc(&s), c), [Some((a, 3)), Some((shape, 3))], "{what}: {made}");
        assert_eq!(made["begin"], json!({"id": a, "point": null}), "{what}");
    }
    let far = square(&mut s, (0.75, 3.1));
    let joined = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "left", "existing": true}));
    assert_eq!((&joined["created"], &joined["id"]), (&json!(false), &json!(far)), "{joined}");
    assert_eq!((&joined["begin"], &joined["end"]), (&json!({"id": a, "point": null}), &json!({"id": far, "point": null})), "{joined}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_drag_from_an_arrow_glues_the_begin_whole_and_the_end_whole_or_at_the_point_named() {
    let (mut s, a, b) = two_squares();
    let whole = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right", "to": b}));
    assert_eq!((&whole["begin"], &whole["end"]), (&json!({"id": a, "point": null}), &json!({"id": b, "point": null})), "{whole}");
    let left = point_at(doc(&s), b, (5.5, 6.0));
    let named = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right", "to": b, "to_point": left}));
    assert_eq!((&named["begin"], &named["end"]), (&json!({"id": a, "point": null}), &json!({"id": b, "point": left})), "{named}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_from_a_shape_to_itself_is_glued_to_the_whole_of_it_twice() {
    let (mut s, a, _) = two_squares();
    let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": a}})));
    assert_eq!(glue(doc(&s), c), [Some((a, 3)), Some((a, 3))]);
    assert_ne!(end_at(doc(&s), c, true), end_at(doc(&s), c, false), "the loop has a length");
    assert_eq!(check_session(&s), Ok(()));
}

/// `GlueType` 8 keeps every end off the whole of a shape. A lane of a cross-functional flowchart has no point to name; its frame and an expanded sub-process have.
#[test]
fn a_container_takes_glue_at_its_points_only_and_a_refusal_changes_nothing() {
    let mut s = blank_session();
    let lane = drop_shape(&mut s, "xfunc.swimlane", 5.0, 6.0);
    let info = run(&mut s, "swimlane.info", json!({"page": 1}));
    let frame = u32::try_from(info["structures"][0]["frame"]["id"].as_u64().or_else(|| info["structures"][0]["frame"].as_u64()).unwrap()).unwrap();
    let process = drop_shape(&mut s, "bpmn.expanded-sub-process", 5.0, 2.0);
    let a = square(&mut s, (9.5, 7.5));
    let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"x": 9.0, "y": 1.0}})));
    for held in [lane, frame, process] {
        let words = format!("shape {held} {POINTS_ONLY}");
        assert_refused(&mut s, "connector.add", &json!({"page": 1, "from": {"id": a}, "to": {"id": held}}), &words);
        assert_refused(&mut s, "connector.add", &json!({"page": 1, "from": {"id": held}, "to": {"id": a}}), &words);
        assert_refused(&mut s, "connector.reconnect", &json!({"page": 1, "id": c, "end": "end", "target": {"id": held}}), &words);
        assert_refused(&mut s, "connector.autoconnect", &json!({"page": 1, "from": a, "direction": "left", "to": held}), &words);
        assert_refused(&mut s, "connector.autoconnect", &json!({"page": 1, "from": held, "direction": "right"}), &words);
    }
    // One that an arrow would make is refused too, in words that name no shape that is not there.
    let made = json!({"page": 1, "from": a, "direction": "down", "master": "bpmn.expanded-sub-process"});
    assert_refused(&mut s, "connector.autoconnect", &made, "takes glue at its connection points only, and AutoConnect glues to the whole of a shape");
    for held in [frame, process] {
        let point = connection_points(doc(&s), 1, held).first().expect("a container has points").index;
        let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": held, "point": point}}));
        assert_eq!(glue(doc(&s), id_of(&made)), [Some((a, 3)), Some((held, 100 + point))], "{made}");
        let joined = run(&mut s, "connector.autoconnect", json!({"page": 1, "from": a, "direction": "left", "to": held, "to_point": point}));
        assert_eq!(joined["end"], json!({"id": held, "point": point}), "{joined}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// A Class of the stencil with its middle at `at`, and its rows: a Member, a Separator and a Member.
fn class_with_rows(s: &mut Session, at: P) -> (u32, Vec<u32>) {
    let class = drop_shape(s, "uml-class.class", at.0, at.1);
    let listed = run(s, "list.info", json!({"id": class}));
    let rows: Vec<u32> = listed["items"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect();
    assert_eq!(rows.len(), 3, "a Member, a Separator and a Member: {listed}");
    (class, rows)
}

/// Says that the row `row` has no connection point and holds the `GlueType` that keeps an end off the whole of a shape.
#[track_caller]
fn assert_a_row(s: &mut Session, row: u32) {
    let holds = run(s, "sheet.cell", json!({"page": 1, "id": row, "cell": "GlueType"}));
    assert_eq!((&holds["value"], connection_points(doc(s), 1, row).len()), (&json!(8.0), 0), "{holds}");
}

/// An end that names a row of a class, a Member or a Separator, is glued to the whole of the class that holds it, and the answer names the class. The class is the neighbour
/// of a click, never a row of it.
#[test]
fn an_end_on_a_row_of_a_class_is_glued_to_the_class() {
    let mut s = blank_session();
    let (a, b) = (square(&mut s, (1.0, 1.0)), square(&mut s, (1.0, 6.0)));
    let (class, rows) = class_with_rows(&mut s, (5.0, 6.0));
    let whole = json!({"id": class, "point": null});
    let found = run(&mut s, "connector.neighbour", json!({"page": 1, "from": b, "direction": "right"}));
    assert_eq!(found["neighbour"], json!(class), "{found}");
    for row in rows {
        assert_a_row(&mut s, row);
        let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": row}}));
        assert_eq!((&made["end"], glue(doc(&s), id_of(&made))), (&whole, [Some((a, 3)), Some((class, 3))]), "{made}");
        let begun = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": row}, "to": {"x": 9.0, "y": 1.0}}));
        assert_eq!((&begun["begin"], &begun["end"]), (&whole, &Value::Null), "{begun}");
        let free = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"x": 9.0, "y": 1.0}})));
        let moved = run(&mut s, "connector.reconnect", json!({"page": 1, "id": free, "end": "end", "target": {"id": row}}));
        assert_eq!(moved["end"], whole, "{moved}");
        let joined = run(&mut s, "connector.autoconnect", json!({"page": 1, "from": a, "direction": "right", "to": row}));
        assert_eq!((&joined["id"], &joined["end"]), (&json!(class), &whole), "{joined}");
        let back = run(&mut s, "connector.autoconnect", json!({"page": 1, "from": row, "direction": "left", "to": b}));
        assert_eq!((&back["from"], &back["begin"]), (&json!(class), &whole), "{back}");
        let asked = run(&mut s, "connector.neighbour", json!({"page": 1, "from": row, "direction": "down"}));
        assert_eq!(asked["from"], json!(class), "{asked}");
        let words = format!("shape {class} cannot be joined to itself");
        assert_refused(&mut s, "connector.autoconnect", &json!({"page": 1, "from": row, "direction": "right", "to": class}), &words);
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The shape an arrow of a row makes stands beside the class, clear of it, and is joined to the class.
#[test]
fn an_arrow_of_a_row_makes_its_shape_beside_the_class() {
    let mut s = blank_session();
    let (class, rows) = class_with_rows(&mut s, (5.0, 6.0));
    let made = run(&mut s, "connector.autoconnect", json!({"page": 1, "from": rows[0], "direction": "down", "master": "rectangle"}));
    assert_eq!((&made["from"], &made["begin"]), (&json!(class), &json!({"id": class, "point": null})), "{made}");
    let (lower, upper) = (box_of(doc(&s), 1, id_of(&made)), box_of(doc(&s), 1, class));
    assert!(lower.1.1 < upper.0.1, "the new shape {lower:?} is below the class {upper:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// A row on no class takes an end to the whole of itself (M7). **Glue that a row holds already stays on it** when the row is put in a class, when the class moves
/// and when the drawing is saved and opened.
#[test]
fn a_row_on_no_class_takes_the_end_and_keeps_it_in_a_class() {
    let mut s = blank_session();
    let mut held = Vec::new();
    for (master, y) in [("uml-class.member", 2.0), ("uml-class.separator", 1.0)] {
        let row = drop_shape(&mut s, master, 9.0, y);
        assert_a_row(&mut s, row);
        let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 1.0, "y": 7.5}, "to": {"id": row}}));
        assert_eq!(made["end"], json!({"id": row, "point": null}), "{made}");
        held.push((id_of(&made), row));
    }
    let (class, _) = class_with_rows(&mut s, (5.0, 6.0));
    let ids: Vec<u32> = held.iter().map(|(_, row)| *row).collect();
    let put = run(&mut s, "list.insert", json!({"page": 1, "list": class, "ids": ids}));
    assert_eq!(put["inserted"], json!(ids), "{put}");
    let places = |s: &Session| held.iter().map(|(c, _)| end_at(doc(s), *c, false)).collect::<Vec<P>>();
    let before = places(&s);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [class], "dx": 1.0, "dy": 0.0, "snap": false}));
    for (now, was) in places(&s).into_iter().zip(before) {
        assert_at("the end after the class moved", now, (was.0 + 1.0, was.1));
    }
    let dir = Dir::new();
    let path = dir.path("rows.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    for read in [&s, &reopened(&path)] {
        for (c, row) in &held {
            assert_eq!(glue(doc(read), *c), [None, Some((*row, 3))], "the end of {c} stays on row {row}");
        }
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// A click on an arrow glues to the whole of its neighbour, so a container is passed over, as a shape whose layers allow no glue is.
#[test]
fn a_container_is_no_neighbour_of_a_click() {
    let mut s = blank_session();
    let a = square(&mut s, (1.0, 5.0));
    let process = drop_shape(&mut s, "bpmn.expanded-sub-process", 4.5, 5.0);
    let b = square(&mut s, (9.0, 5.0));
    let found = run(&mut s, "connector.neighbour", json!({"page": 1, "from": a, "direction": "right"}));
    assert_eq!(found["neighbour"], json!(b), "the shape past the container: {found}");
    let none = run(&mut s, "connector.neighbour", json!({"page": 1, "from": process, "direction": "right"}));
    assert_eq!(none["neighbour"], Value::Null, "and it has no arrow of its own: {none}");
}

/// The `GlueType` that shape `id` of page 1 holds itself.
fn glue_type(d: &Document, id: u32) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    d.shape(&at).and_then(|shape| shape.sheet.cell("GlueType")).and_then(|cell| cell.value.as_ref().map(|v| v.text().to_owned()))
}

/// The frame of a new container takes glue at its points only, one shape or a design, and a change of look keeps it.
#[test]
fn a_new_container_takes_glue_at_its_points_only() {
    let mut s = blank_session();
    let a = square(&mut s, (9.5, 7.5));
    let design = diacraft_engine::draw::container::DESIGNS.first().expect("a design").id;
    let mut made = Vec::new();
    for (style, x) in [(None, 2.0), (Some(design), 6.0)] {
        let mut params = json!({"page": 1, "x": x, "y": 3.0, "width": 3.0, "height": 2.0});
        if let Some(style) = style {
            params["style"] = json!(style);
        }
        let k = id_of(&run(&mut s, "container.add", params));
        assert_eq!(glue_type(doc(&s), k), Some("8".to_owned()), "{style:?}");
        let words = format!("shape {k} {POINTS_ONLY}");
        assert_refused(&mut s, "connector.add", &json!({"page": 1, "from": {"id": a}, "to": {"id": k}}), &words);
        let joined = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": k, "point": 0}}));
        assert_eq!(joined["end"], json!({"id": k, "point": 0}), "a point takes it: {joined}");
        made.push(k);
    }
    run(&mut s, "container.style", json!({"page": 1, "ids": [made[0]], "style": design}));
    run(&mut s, "container.style", json!({"page": 1, "ids": [made[1]], "style": "strip"}));
    for k in made {
        assert_eq!(glue_type(doc(&s), k), Some("8".to_owned()), "a change of look keeps it: {k}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The raised-bed garden with a bed, its page and a rectangle to the right of the bed.
fn garden() -> (Session, u32, u32, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "raised_bed_garden", "units": "us"}));
    let page = doc(&s).pages.iter().next().unwrap().id;
    let bed = id_of(&run(&mut s, "shape.drop", json!({"master": "garden-planning.raised-bed", "page": page, "x": 5.0, "y": 4.0})));
    let rect = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 9.5, "y": 4.0})));
    (s, page, bed, rect)
}

/// No connector joins a bed, by its whole or by a point. A place over it is a free place, and what stands on it takes glue.
#[test]
fn a_raised_bed_takes_no_glue_and_what_stands_on_it_does() {
    let (mut s, page, bed, rect) = garden();
    let words = format!("shape {bed} is a Raised Bed, which no connector joins");
    let c = id_of(&run(&mut s, "connector.add", json!({"page": page, "from": {"id": rect}, "to": {"x": 9.0, "y": 7.0}})));
    for target in [json!({"id": bed}), json!({"id": bed, "point": 0})] {
        assert_refused(&mut s, "connector.add", &json!({"page": page, "from": {"id": rect}, "to": target}), &words);
        assert_refused(&mut s, "connector.reconnect", &json!({"page": page, "id": c, "end": "end", "target": target}), &words);
    }
    let over = run(&mut s, "connector.add", json!({"page": page, "from": {"id": rect}, "to": {"x": 5.0, "y": 4.0}}));
    assert_eq!((&over["begin"], &over["end"]), (&json!({"id": rect, "point": null}), &Value::Null), "a place over the bed is free: {over}");
    let on_it = id_of(&run(&mut s, "shape.drop", json!({"master": "ellipse", "page": page, "x": 5.0, "y": 4.0})));
    let joined = run(&mut s, "connector.add", json!({"page": page, "from": {"id": rect}, "to": {"id": on_it}}));
    assert_eq!(joined["end"], json!({"id": on_it, "point": null}), "{joined}");
    assert_eq!(check_session(&s), Ok(()));
}

/// A bed may hold a connection point of its own, and no end is glued to that either. An end let go within reach of it with `snap` is not pulled there and not refused: it is free.
#[test]
fn a_snapped_end_beside_a_raised_beds_own_point_is_free() {
    let (mut s, page, bed, rect) = garden();
    run(&mut s, "snap.set", json!({"snap": false}));
    run(&mut s, "sheet.add_row", json!({"page": page, "id": bed, "section": "Connection"}));
    for (cell, formula) in [("Connections.X1", "0"), ("Connections.Y1", "Height*0.5")] {
        run(&mut s, "sheet.set_cell", json!({"page": page, "id": bed, "cell": cell, "formula": formula}));
    }
    let k = units_per_inch(doc(&s), page);
    let [by_bed, by_rect] = [bed, rect].map(|id| {
        let points = connection_points(doc(&s), page, id);
        json!({"x": points[0].x / k + 0.02, "y": points[0].y / k})
    });
    let made = run(&mut s, "connector.add", json!({"page": page, "from": {"x": 9.0, "y": 7.0}, "to": by_bed, "snap": true}));
    assert_eq!((&made["end"], &made["snap"]["to"]["glue"]), (&Value::Null, &Value::Null), "beside the bed's point: {made}");
    let mut let_go = |target: &Value| {
        run(&mut s, "connector.reconnect", json!({"page": page, "id": id_of(&made), "end": "end", "target": target, "snap": true}))["end"].clone()
    };
    assert_eq!(let_go(&by_rect)["id"], json!(rect), "a rectangle's point takes the end");
    assert_eq!(let_go(&by_bed), Value::Null, "and the bed's does not");
    assert_eq!(check_session(&s), Ok(()));
}

/// A connector of an older drawing is glued to a bed: here to a box that is made a bed after it. The move of the bed carries the end.
#[test]
fn a_connector_that_is_glued_to_a_bed_already_stays_glued() {
    let (mut s, a, b) = two_squares();
    let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})));
    run(&mut s, "sheet.add_section", json!({"page": 1, "id": b, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"page": 1, "id": b, "section": "User", "name": "DiaCraftPart"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": b, "cell": "User.DiaCraftPart", "formula": "\"bed\""}));
    assert_refused(&mut s, "connector.add", &json!({"page": 1, "from": {"id": a}, "to": {"id": b}}), "which no connector joins");
    let before = end_at(doc(&s), c, false);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 1.0, "dy": 0.0}));
    assert_eq!(glue(doc(&s), c), [Some((a, 3)), Some((b, 3))], "the glue is kept");
    assert_at("the end goes with the bed", end_at(doc(&s), c, false), (before.0 + 1.0, before.1));
    assert_eq!(check_session(&s), Ok(()));
}

/// The lines of an org chart stand at connection points, at the bottom of the manager and the top of the report, though none is named.
#[test]
fn the_lines_of_an_org_chart_of_twenty_leave_the_manager_by_its_bottom_and_come_to_the_report_by_its_top() {
    let mut s = blank_session();
    let put = |s: &mut Session, master: &str, at: P| id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": at.0, "y": at.1})));
    let middle = |s: &Session, id: u32| {
        let (lo, hi) = box_of(doc(s), 1, id);
        ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0)
    };
    let boss = put(&mut s, "orgchart.executive", (5.5, 7.5));
    let mut under = Vec::new();
    for _ in 0..4 {
        let at = middle(&s, boss);
        under.push(put(&mut s, "orgchart.manager", at));
    }
    for n in 0..15 {
        let at = middle(&s, under[n % 4]);
        put(&mut s, "orgchart.position", at);
    }
    let d = doc(&s);
    let lines: Vec<u32> = d.page(1).unwrap().connects.iter().filter(|c| c.from_cell.as_deref() == Some("BeginX")).map(|c| c.from_sheet).collect();
    assert_eq!(lines.len(), 19, "one line for each report");
    for line in lines {
        let [Some((manager, out)), Some((report, into))] = glue(d, line) else { panic!("line {line} is not glued at both ends") };
        assert!(out >= 100 && into >= 100, "line {line} is glued to points: {out} and {into}");
        let ((lo, hi), (low, high)) = (box_of(d, 1, manager), box_of(d, 1, report));
        assert_at("the bottom of the manager", end_at(d, line, true), ((lo.0 + hi.0) / 2.0, lo.1));
        assert_at("the top of the report", end_at(d, line, false), ((low.0 + high.0) / 2.0, high.1));
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The points of shapes whose connection rows have names: both ends stand on the points named.
#[test]
fn a_connector_between_the_points_of_shapes_whose_rows_have_names_works_out_both_ends() {
    for (from, to) in [("conceptual-web-site.form", "conceptual-web-site.web-page"), ("workflow-stages-steps.start", "workflow-stages-steps.stage")] {
        let mut s = blank_session();
        let (a, b) = (drop_shape(&mut s, from, 2.0, 2.0), drop_shape(&mut s, to, 7.0, 6.0));
        let (first, second) = (connection_points(doc(&s), 1, a), connection_points(doc(&s), 1, b));
        assert!(!first.is_empty() && !second.is_empty(), "{from} and {to} have points");
        for p in &first {
            for q in &second {
                let ends = json!({"page": 1, "from": {"id": a, "point": p.index}, "to": {"id": b, "point": q.index}});
                let made = s.execute("connector.add", &ends).unwrap_or_else(|e| panic!("{from} to {to}, {ends}: {e}"));
                let c = id_of(&made);
                assert_at(from, end_at(doc(&s), c, true), (p.x, p.y));
                assert_at(to, end_at(doc(&s), c, false), (q.x, q.y));
                run(&mut s, "edit.undo", json!({}));
            }
        }
    }
}

#[test]
fn an_end_glued_to_the_whole_of_a_shape_with_points_comes_back_whole_from_each_format() {
    let dir = Dir::new();
    for format in ["vsdx", "odg", "diacraft"] {
        let (mut s, a, b) = two_squares();
        let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})));
        let path = dir.path(&format!("whole.{format}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let read = reopened(&path);
        let d = doc(&read);
        let page = d.pages.iter().next().unwrap();
        let rows: Vec<(Option<&str>, Option<u32>)> = page.connects.iter().map(|row| (row.from_cell.as_deref(), row.to_part)).collect();
        assert_eq!(rows, [(Some("BeginX"), Some(3)), (Some("EndX"), Some(3))], "{format}: both ends of connector {c} are whole");
        assert_eq!(check_session(&read), Ok(()), "{format}");
    }
}

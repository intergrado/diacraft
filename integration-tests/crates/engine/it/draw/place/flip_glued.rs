//! `shape.flip` of a connector or a line that is glued: a flip mirrors the two ends about the middle of the line and lets go of the glue, but a line whose glued
//! shapes are all flipped with it stays glued and follows them. Numbers are paper inches on a page of the default scale.

use diacraft_doc::{CellAddr, Document, Lookup, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::{Pose, connection_points};
use serde_json::{Value as Json, json};

use crate::draw::connect::connectors::connect_style;
use crate::draw::shapes::edit::{doc, drop_shape, geometry, id_of, num, route};
use crate::draw::shapes::edit_foreign::half_glued_drawing;
use crate::support::odg_build::Dir;
use crate::{Snapshot, blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-6;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < TOL
}

/// The ends of a line: `[BeginX, BeginY, EndX, EndY]`.
fn ends(d: &Document, id: u32) -> [f64; 4] {
    ["BeginX", "BeginY", "EndX", "EndY"].map(|n| num(d, id, n))
}

/// The number a flip cell of the shape reads: 0 for one that no sheet on the way holds, as a line's `FlipX` after a flip, which writes none.
fn flag(d: &Document, id: u32, cell: &str) -> f64 {
    connect_style::cell(d, id, cell).unwrap_or(0.0)
}

#[track_caller]
fn assert_ends(d: &Document, id: u32, want: [f64; 4], what: &str) {
    let got = ends(d, id);
    assert!(got.iter().zip(&want).all(|(g, w)| near(*g, *w)), "{what}: ends {got:?}, want {want:?}");
}

/// The `Connect` rows that start at connector `id`, as (from cell, to shape).
fn glue(d: &Document, id: u32) -> Vec<(String, u32)> {
    let page = d.page(1).unwrap();
    page.connects.iter().filter(|c| c.from_sheet == id).map(|c| (c.from_cell.as_deref().unwrap_or_default().to_owned(), c.to_sheet)).collect()
}

/// The formula a shape holds in a cell of its own, when it holds one.
fn formula(d: &Document, id: u32, cell: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    match d.shape(&at).unwrap().sheet.lookup(&CellAddr::direct(cell)) {
        Lookup::Found(c) => c.formula.text().map(str::to_owned),
        _ => None,
    }
}

/// An end that lost its glue holds a number, and no formula that reads the shape it was glued to.
#[track_caller]
fn assert_plain_numbers(d: &Document, id: u32) {
    for cell in ["BeginX", "BeginY", "EndX", "EndY"] {
        assert_eq!(formula(d, id, cell), None, "{cell} of {id}");
    }
}

fn flip(s: &mut Session, ids: &[u32], axis: &str) -> Json {
    run(s, "shape.flip", json!({"ids": ids, "axis": axis}))
}

fn notes(answer: &Json) -> Vec<String> {
    answer["notes"].as_array().map(|n| n.iter().filter_map(|w| w.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

/// Two boxes and their connector: A (right side at (2, 8)) and B (left side at (5.5, 6)). The connector is glued from the right of A to the left of B.
fn boxes() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 1.25, 8.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.25, 6.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    assert_ends(doc(&s), c, [2.0, 8.0, 5.5, 6.0], "set up");
    assert_eq!(glue(doc(&s), c).len(), 2, "glued at both ends");
    (s, a, b, c)
}

/// The route of a connector runs from its begin to its end.
#[track_caller]
fn assert_route_joins_ends(d: &Document, id: u32) {
    let r = route(d, id);
    let [bx, by, ex, ey] = ends(d, id);
    let (first, last) = (r[0], r[r.len() - 1]);
    assert!(near(first.0, bx) && near(first.1, by) && near(last.0, ex) && near(last.1, ey), "route {r:?} for ends {:?}", ends(d, id));
}

// ---- the readings of the reference application ------------------------------------------------------------------------------------

#[test]
fn a_free_connector_flipped_left_to_right_changes_its_ends_places_and_stays_free() {
    let mut s = blank_session();
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.625, "y": 3.0}, "to": {"x": 5.625, "y": 3.0}})));
    assert_eq!(flip(&mut s, &[c], "horizontal")["flipped"], 1);
    let d = doc(&s);
    assert_ends(d, c, [5.625, 3.0, 1.625, 3.0], "flipped");
    assert_eq!(flag(d, c, "FlipX"), 0.0);
    assert!(glue(d, c).is_empty(), "both ends stay free");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_glued_at_both_ends_flipped_left_to_right_swaps_its_ends_and_lets_go() {
    let (mut s, _, _, c) = boxes();
    let arrow = num(doc(&s), c, "EndArrow");
    let before = snapshot(&s);
    let answer = flip(&mut s, &[c], "horizontal");
    assert_eq!(answer["flipped"], 1, "{answer}");
    let d = doc(&s);
    assert_ends(d, c, [5.5, 8.0, 2.0, 6.0], "flipped");
    assert!(glue(d, c).is_empty(), "both ends lose their glue: {:?}", glue(d, c));
    assert_plain_numbers(d, c);
    assert_eq!(flag(d, c, "FlipX"), 0.0);
    assert_eq!(num(d, c, "EndArrow"), arrow, "the arrow stays at the end of the line");
    assert_route_joins_ends(d, c);
    let said = notes(&answer);
    assert_eq!(said.len(), 1, "{answer}");
    assert!(said[0].contains("glue"), "{said:?}");
    assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Flip Shape"), "one step");
    assert_eq!(s.history().map(|h| h.undo_len()), Some(before.undo_steps + 1));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "undo gives the glue back");
    assert_eq!(glue(doc(&s), c).len(), 2);
}

#[test]
fn a_connector_glued_at_both_ends_flipped_top_to_bottom_swaps_its_heights_and_lets_go() {
    let (mut s, _, _, c) = boxes();
    assert_eq!(flip(&mut s, &[c], "vertical")["flipped"], 1);
    let d = doc(&s);
    assert_ends(d, c, [2.0, 6.0, 5.5, 8.0], "flipped");
    assert!(glue(d, c).is_empty(), "{:?}", glue(d, c));
    assert_plain_numbers(d, c);
    assert_eq!(flag(d, c, "FlipX"), 0.0);
    assert_route_joins_ends(d, c);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_with_one_end_glued_has_both_ends_mirrored_and_lets_go() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 1.25, 8.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"x": 5.0, "y": 6.0}})));
    let answer = flip(&mut s, &[c], "horizontal");
    assert_eq!(answer["flipped"], 1);
    let d = doc(&s);
    assert_ends(d, c, [5.0, 8.0, 2.0, 6.0], "flipped");
    assert!(glue(d, c).is_empty(), "{:?}", glue(d, c));
    assert_plain_numbers(d, c);
    assert_eq!(notes(&answer).len(), 1, "{answer}");
    assert_eq!(check_session(&s), Ok(()));
}

/// A connector of a file, glued at its begin to the whole of a shape, which a turn or a move of the connector leaves where the file put it.
#[test]
fn a_files_connector_glued_to_the_whole_of_a_shape_has_both_ends_mirrored_and_lets_go() {
    for (axis, want) in [("horizontal", [6.0, 2.3, 3.0, 5.0]), ("vertical", [3.0, 5.0, 6.0, 2.3])] {
        let dir = Dir::new();
        let path = dir.path("half.vsdx");
        std::fs::write(&path, half_glued_drawing()).unwrap();
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        assert_ends(doc(&s), 24, [3.0, 2.3, 6.0, 5.0], "set up");
        assert_eq!(glue(doc(&s), 24).len(), 1, "set up");
        let answer = flip(&mut s, &[24], axis);
        assert_eq!(answer["flipped"], 1, "{axis}: {answer}");
        let d = doc(&s);
        assert_ends(d, 24, want, axis);
        assert!(glue(d, 24).is_empty(), "{axis}: {:?}", glue(d, 24));
        assert_plain_numbers(d, 24);
        assert_eq!(notes(&answer).len(), 1, "{axis}: {answer}");
        assert_eq!(check_session(&s), Ok(()), "{axis}");
    }
}

// ---- several shapes flipped together ------------------------------------------------------------------------------------------------

#[test]
fn a_connector_flipped_with_both_the_shapes_it_is_glued_to_stays_glued_and_follows_them() {
    let (mut s, a, b, c) = boxes();
    let was = glue(doc(&s), c);
    let answer = flip(&mut s, &[a, b, c], "horizontal");
    let d = doc(&s);
    assert_eq!(glue(d, c), was, "the glue stays");
    let at = |id: u32, point: u32| {
        let p = connection_points(d, 1, id).into_iter().find(|p| p.index == point).unwrap();
        (p.x, p.y)
    };
    let (begin, end) = (at(a, 3), at(b, 1));
    assert_ends(d, c, [begin.0, begin.1, end.0, end.1], "the ends follow the points");
    assert_eq!(notes(&answer), Vec::<String>::new(), "{answer}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_glued_to_a_shape_left_out_of_the_flip_is_mirrored_about_the_joint_box_and_lets_go() {
    let (mut s, a, b, c) = boxes();
    let answer = flip(&mut s, &[a, c], "horizontal");
    assert_eq!(answer["flipped"], 2, "{answer}");
    let d = doc(&s);
    // The joint box of A (from 0.5 to 2) and of the connector (from 2 to 5.5) has its middle at 3.
    assert_ends(d, c, [4.0, 8.0, 0.5, 6.0], "mirrored about the joint box");
    assert!(glue(d, c).is_empty(), "{:?}", glue(d, c));
    assert!(near(num(d, a, "PinX"), 4.75), "the box flips as it did: {}", num(d, a, "PinX"));
    assert!(near(num(d, b, "PinX"), 6.25), "the shape left out stays");
    assert_eq!(notes(&answer).len(), 1, "{answer}");
    assert_eq!(check_session(&s), Ok(()));
}

// ---- a route with a jump, a label and a corner --------------------------------------------------------------------------------------

/// Where the label of connector `id` is on the page: its `TxtPinX` and `TxtPinY` through the connector's frame.
fn label_at(d: &Document, id: u32) -> (f64, f64) {
    let pose = Pose {
        pin: (num(d, id, "PinX"), num(d, id, "PinY")),
        loc: (num(d, id, "LocPinX"), num(d, id, "LocPinY")),
        angle: num(d, id, "Angle"),
        flip_x: false,
        flip_y: false,
    };
    pose.up((num(d, id, "TxtPinX"), num(d, id, "TxtPinY")))
}

/// How far `p` is from the nearest leg of the route `r`.
fn distance_to_route(p: (f64, f64), r: &[(f64, f64)]) -> f64 {
    r.windows(2)
        .map(|leg| {
            let (a, b) = (leg[0], leg[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = dx * dx + dy * dy;
            let t = if len > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len).clamp(0.0, 1.0) } else { 0.0 };
            (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

fn has_jump(d: &Document, id: u32) -> bool {
    geometry(d, id).iter().any(|row| row.0 == "ArcTo")
}

#[test]
fn a_glued_connector_with_a_jump_a_label_and_a_corner_is_routed_again_and_its_label_placed() {
    let (mut s, _, _, c) = boxes();
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Order"}));
    // An upright connector across the whole height of the two ends, between the two boxes, which the level legs jump over.
    run(&mut s, "connector.add", json!({"from": {"x": 3.0, "y": 5.0}, "to": {"x": 3.0, "y": 8.4}}));
    let d = doc(&s);
    assert!(has_jump(d, c), "set up: {:?}", geometry(d, c));
    let corner = |d: &Document| {
        let r = route(d, c);
        r.iter().any(|p| near(p.1, 8.0)) && r.iter().any(|p| near(p.1, 6.0))
    };
    assert!(corner(d) && distance_to_route(label_at(d, c), &route(d, c)) < 0.05, "set up: {:?}", route(d, c));
    assert_eq!(flip(&mut s, &[c], "horizontal")["flipped"], 1);
    let d = doc(&s);
    assert_ends(d, c, [5.5, 8.0, 2.0, 6.0], "flipped");
    assert!(glue(d, c).is_empty(), "{:?}", glue(d, c));
    assert_route_joins_ends(d, c);
    assert!(corner(d), "a corner: {:?}", route(d, c));
    assert!(has_jump(d, c), "the jump is made again: {:?}", geometry(d, c));
    let label = label_at(d, c);
    assert!(distance_to_route(label, &route(d, c)) < 0.05, "the label {label:?} is on the route {:?}", route(d, c));
    assert_eq!(check_session(&s), Ok(()));
}

// ---- a saved file -----------------------------------------------------------------------------------------------------------------

#[test]
fn a_flipped_connector_saved_as_vsdx_and_opened_is_free_at_the_same_places() {
    let (mut s, _, _, c) = boxes();
    flip(&mut s, &[c], "horizontal");
    let dir = Dir::new();
    let path = dir.path("flipped.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut read = Session::isolated();
    run(&mut read, "file.open", json!({"path": path}));
    assert_eq!(check_session(&read), Ok(()));
    let d = doc(&read);
    assert_ends(d, c, [5.5, 8.0, 2.0, 6.0], "read again");
    assert!(glue(d, c).is_empty(), "{:?}", glue(d, c));
    assert_plain_numbers(d, c);
}

// ---- locks ------------------------------------------------------------------------------------------------------------------------

#[track_caller]
fn assert_refused(s: &mut Session, id: u32, axis: &str, word: &str) {
    let before = snapshot(s);
    let e = s.execute("shape.flip", &json!({"ids": [id], "axis": axis})).unwrap_err();
    assert!(e.to_string().contains(word), "{axis}: {e}");
    assert_same(s, &before);
}

#[track_caller]
fn assert_same(s: &Session, before: &Snapshot) {
    assert_eq!(snapshot(s).document, before.document, "nothing changed");
}

#[test]
fn a_lock_that_holds_an_end_keeps_the_connector_and_its_glue() {
    for (lock, axis, words) in [
        ("begin", "horizontal", "locked against moving its begin point"),
        ("end", "vertical", "locked against moving its end point"),
        ("move_x", "horizontal", "locked against moving left and right"),
        ("move_y", "vertical", "locked against moving up and down"),
    ] {
        let (mut s, _, _, c) = boxes();
        run(&mut s, "shape.protect", json!({"ids": [c], "locks": {lock: true}}));
        assert_refused(&mut s, c, axis, words);
        assert_eq!(glue(doc(&s), c).len(), 2, "{lock}: the glue stays");
    }
}

#[test]
fn a_move_lock_holds_only_the_flip_along_its_own_axis() {
    for (lock, axis) in [("move_x", "vertical"), ("move_y", "horizontal")] {
        let (mut s, _, _, c) = boxes();
        run(&mut s, "shape.protect", json!({"ids": [c], "locks": {lock: true}}));
        let answer = flip(&mut s, &[c], axis);
        assert_eq!(answer["flipped"], 1, "{lock} {axis}: {answer}");
        assert!(glue(doc(&s), c).is_empty(), "{lock} {axis}");
    }
}

#[test]
fn a_locked_connector_in_a_set_is_listed_and_the_others_flip() {
    let (mut s, a, _, c) = boxes();
    run(&mut s, "shape.protect", json!({"ids": [c], "locks": {"move_x": true}}));
    let answer = flip(&mut s, &[a, c], "horizontal");
    assert_eq!((answer["flipped"].as_u64(), answer["locked"].clone()), (Some(1), json!([c])), "{answer}");
    assert!(answer["says"].as_str().is_some_and(|w| w.contains("so it was not flipped")), "{answer}");
    assert_eq!(glue(doc(&s), c).len(), 2, "the locked connector keeps its glue");
}

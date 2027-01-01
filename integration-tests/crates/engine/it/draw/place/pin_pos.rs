//! Pin Pos moves the shape (`docs/commands/shapes.md` "The pin"; the vector): a named place keeps
//! `PinX` and `PinY` and the shape goes by the change of its local pin, with its connectors, containers, locks and page as after any move. A point,
//! and `shape_stays`, keep the shape where it is.

use diacraft_doc::{CellAddr, Lookup, Owner};
use diacraft_engine::draw::{connection_points, shape_corners};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::place::panels::{
    P, assert_unchanged, ends, error_of, file_box, group_with_members, near, near_p, open_page, pin, placement, shape_entry,
};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, check_session, run, sideways_session, snapshot};

/// A rectangle `width` by `height` whose middle, its pin, is at `at`.
fn rect(s: &mut Session, at: P, (width, height): P) -> u32 {
    let id = drop_shape(s, "rectangle", at.0, at.1);
    run(s, "shape.size", json!({"ids": [id], "width": width, "height": height}));
    id
}

/// The lower-left and upper-right corners of the box round a shape's four corners.
fn bounds(s: &Session, id: u32) -> (P, P) {
    let corners = shape_corners(doc(s), 1, id).unwrap();
    let fold = |pick: fn(f64, f64) -> f64, start: f64| (corners.iter().map(|c| c.0).fold(start, pick), corners.iter().map(|c| c.1).fold(start, pick));
    (fold(f64::min, f64::INFINITY), fold(f64::max, f64::NEG_INFINITY))
}

fn moved_by(was: (P, P), by: P) -> (P, P) {
    ((was.0.0 + by.0, was.0.1 + by.1), (was.1.0 + by.0, was.1.1 + by.1))
}

fn assert_box(s: &Session, id: u32, want: (P, P), what: &str) {
    let got = bounds(s, id);
    assert!(near_p(got.0, want.0) && near_p(got.1, want.1), "{what}: the box is {got:?}, want {want:?}");
}

/// The formula shape `id` holds in `cell`.
fn formula(s: &Session, id: u32, cell: &str) -> Option<String> {
    let shape = doc(s).shape(&doc(s).find_shape(Owner::Page(1), id).unwrap()).unwrap();
    match shape.sheet.lookup(&CellAddr::direct(cell)) {
        Lookup::Found(c) => c.formula.text().map(str::to_owned),
        _ => None,
    }
}

/// The connection point of `id` at `at` on the page: its row.
fn point_at(s: &Session, id: u32, at: P) -> u32 {
    let points = connection_points(doc(s), 1, id);
    points.iter().find(|p| near_p((p.x, p.y), at)).unwrap_or_else(|| panic!("shape {id} has no point at {at:?}")).index
}

fn last(s: &Session) -> &str {
    s.history().and_then(|h| h.next_undo_label()).expect("an undo step")
}

fn lock(s: &mut Session, id: u32, cell: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": "1"}));
}

fn pinned(s: &mut Session, ids: &[u32], at: &str) -> Json {
    run(s, "shape.pin", json!({"ids": ids, "at": at}))
}

#[test]
fn top_left_keeps_the_pin_and_moves_the_box_right_and_down_with_its_glued_end() {
    // The vector: R 2 by 1 in with its pin at (3, 5), a connector from R's right point to Q's left one.
    let mut s = blank_session();
    let r = rect(&mut s, (3.0, 5.0), (2.0, 1.0));
    let q = rect(&mut s, (6.5, 5.0), (0.5, 0.5));
    let (from, to) = (point_at(&s, r, (4.0, 5.0)), point_at(&s, q, (6.25, 5.0)));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": r, "point": from}, "to": {"id": q, "point": to}})));
    assert!(near_p(ends(doc(&s), c).0, (4.0, 5.0)));
    let before = doc(&s).clone();
    assert_eq!(pinned(&mut s, &[r], "top-left"), json!({"page": 1, "pinned": 1}));
    assert!(near_p(pin(doc(&s), r), (3.0, 5.0)), "PinX and PinY stay: {:?}", pin(doc(&s), r));
    assert_eq!((formula(&s, r, "LocPinX"), formula(&s, r, "LocPinY")), (Some("Width*0".to_owned()), Some("Height*1".to_owned())));
    assert!(near(num(doc(&s), r, "LocPinX"), 0.0) && near(num(doc(&s), r, "LocPinY"), 1.0));
    // 1 inch to the right and half an inch down.
    assert_box(&s, r, ((3.0, 4.0), (5.0, 5.0)), "R");
    assert!(near_p(ends(doc(&s), c).0, (5.0, 4.5)), "the glued end follows: {:?}", ends(doc(&s), c));
    assert_eq!(last(&s), "Size & Position 2-D");
    assert_eq!(shape_entry(&placement(&mut s, &[r]), r)["pin_at"], "top-left");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_turned_and_a_mirrored_shape_move_through_their_turn_and_their_flips() {
    // The local pin goes by (-1, 0.5). A quarter turn carries that to (-0.5, -1) in the page, and the shape moves the other way.
    for (cmd, params, by) in [
        ("shape.rotate", json!({"angle": 90.0}), (0.5, 1.0)),
        ("shape.flip", json!({"axis": "horizontal"}), (-1.0, -0.5)),
        ("shape.flip", json!({"axis": "vertical"}), (1.0, 0.5)),
    ] {
        let mut s = blank_session();
        let r = rect(&mut s, (3.0, 5.0), (2.0, 1.0));
        let mut turn = params.clone();
        turn["ids"] = json!([r]);
        run(&mut s, cmd, turn);
        let was = bounds(&s, r);
        pinned(&mut s, &[r], "top-left");
        assert_box(&s, r, moved_by(was, by), &format!("{cmd} {params}"));
        assert!(near_p(pin(doc(&s), r), (3.0, 5.0)), "{cmd} {params}: PinX and PinY stay");
    }
}

#[test]
fn a_group_is_pinned_as_a_shape_is_and_its_members_go_with_it() {
    let mut s = blank_session();
    let a = rect(&mut s, (2.0, 4.0), (1.0, 1.0));
    let b = rect(&mut s, (5.0, 6.0), (1.0, 1.0));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let (was, members, pin_was) = (bounds(&s, group), [bounds(&s, a), bounds(&s, b)], pin(doc(&s), group));
    let (width, height) = (num(doc(&s), group, "Width"), num(doc(&s), group, "Height"));
    pinned(&mut s, &[group], "top-left");
    let by = (width / 2.0, -height / 2.0);
    assert!(near_p(pin(doc(&s), group), pin_was), "the group's pin stays");
    assert_box(&s, group, moved_by(was, by), "group");
    assert_box(&s, a, moved_by(members[0], by), "member a");
    assert_box(&s, b, moved_by(members[1], by), "member b");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_member_of_a_turned_group_moves_about_its_own_pin_in_the_group() {
    let (mut s, _dir) = open_page(&group_with_members("1.5707963267949", ""), "");
    let was = bounds(&s, 11);
    let pin_was = shape_entry(&placement(&mut s, &[11]), 11).clone();
    pinned(&mut s, &[11], "top-left");
    // The member's local pin goes by (-0.5, 0.5), which its quarter-turned group carries to (-0.5, -0.5): the member goes the other way.
    assert_box(&s, 11, moved_by(was, (0.5, 0.5)), "member");
    let pin_now = shape_entry(&placement(&mut s, &[11]), 11).clone();
    assert!(near(pin_now["x"].as_f64().unwrap(), pin_was["x"].as_f64().unwrap()), "{pin_was} {pin_now}");
    assert!(near(pin_now["y"].as_f64().unwrap(), pin_was["y"].as_f64().unwrap()), "{pin_was} {pin_now}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_point_and_shape_stays_leave_every_corner_where_it_was() {
    let turned = r#"<Cell N="Angle" V="0.5235987755983" U="DEG" F="30 deg"/><Cell N="FlipX" V="1"/>"#;
    let (mut s, _dir) = open_page(&file_box(10, 4.0, 3.0, turned), "");
    let was = shape_corners(doc(&s), 1, 10).unwrap();
    let pin_was = pin(doc(&s), 10);
    for params in [json!({"ids": [10], "at": "top-left", "shape_stays": true}), json!({"ids": [10], "at": {"x": 1.5, "y": 0.75}})] {
        assert_eq!(run(&mut s, "shape.pin", params.clone())["pinned"], 1, "{params}");
        let now = shape_corners(doc(&s), 1, 10).unwrap();
        for (w, n) in was.iter().zip(&now) {
            assert!((w.0 - n.0).abs() < 1.0e-9 && (w.1 - n.1).abs() < 1.0e-9, "{params}: {was:?} and {now:?}");
        }
        assert!(!near_p(pin(doc(&s), 10), pin_was), "{params}: PinX and PinY follow");
        assert_eq!(last(&s), "Set pin position");
    }
}

#[test]
fn several_shapes_move_in_one_step() {
    let mut s = blank_session();
    let (a, b) = (rect(&mut s, (3.0, 3.0), (2.0, 1.0)), rect(&mut s, (7.0, 6.0), (1.0, 1.0)));
    let (was_a, was_b) = (bounds(&s, a), bounds(&s, b));
    let steps = s.history().unwrap().undo_len();
    assert_eq!(pinned(&mut s, &[a, b], "bottom-left")["pinned"], 2);
    assert_box(&s, a, moved_by(was_a, (1.0, 0.5)), "a");
    assert_box(&s, b, moved_by(was_b, (0.5, 0.5)), "b");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
}

#[test]
fn a_move_lock_holds_the_shape_and_says_so() {
    let mut s = blank_session();
    let (a, b) = (rect(&mut s, (3.0, 3.0), (2.0, 1.0)), rect(&mut s, (7.0, 6.0), (1.0, 1.0)));
    lock(&mut s, a, "LockMoveX");
    let before = snapshot(&s);
    let e = error_of(&mut s, "shape.pin", &json!({"ids": [a], "at": "top-left"}));
    assert!(matches!(e, EngineError::Failed { .. }) && e.to_string().contains("locked against moving left and right"), "{e}");
    assert_unchanged(&s, &before, "a locked shape alone");
    // With a free shape, that one is pinned and the locked one is told of.
    let was = bounds(&s, a);
    let answer = pinned(&mut s, &[a, b], "top-left");
    assert_eq!((answer["pinned"].clone(), answer["locked"].clone()), (json!(1), json!([a])), "{answer}");
    assert!(answer["says"].as_str().is_some_and(|says| says.contains("left and right")), "{answer}");
    assert_box(&s, a, was, "held");
    // A place that moves it up or down only is taken, and a pin that keeps the shape still moves nothing to hold.
    assert_eq!(pinned(&mut s, &[a], "top-center")["pinned"], 1);
    assert_box(&s, a, moved_by(was, (0.0, -0.5)), "up and down");
    assert_eq!(run(&mut s, "shape.pin", json!({"ids": [a], "at": "bottom-right", "shape_stays": true}))["pinned"], 1);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_that_its_pin_takes_into_a_container_joins_it() {
    let mut s = blank_session();
    let box_ = id_of(&run(&mut s, "container.add", json!({"x": 6.0, "y": 5.0, "width": 4.0, "height": 3.0})));
    let a = rect(&mut s, (3.6, 5.0), (1.0, 1.0));
    let members = |s: &mut Session| run(s, "container.info", json!({"ids": [box_]}))["containers"][0]["members"].clone();
    assert_eq!(members(&mut s), json!([]), "its middle is left of the container");
    // Middle-left takes the shape half an inch to the right, with its middle in the container.
    pinned(&mut s, &[a], "middle-left");
    assert_eq!(members(&mut s), json!([a]));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_page_with_auto_size_grows_when_the_pin_takes_a_shape_past_its_edge() {
    let mut s = sideways_session();
    let a = rect(&mut s, (10.0, 4.0), (2.0, 1.0));
    let width = |s: &mut Session| run(s, "page.setup", json!({}))["width"].as_f64().unwrap();
    run(&mut s, "page.auto_size", json!({"on": true}));
    assert!(near(width(&mut s), 11.0));
    let steps = s.history().unwrap().undo_len();
    pinned(&mut s, &[a], "bottom-left");
    assert!(width(&mut s) > 11.0, "the page grew");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "in the one undo step");
}

#[test]
fn a_shape_held_to_a_guide_is_let_go_as_it_leaves_the_guide() {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    let g = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0})));
    let a = rect(&mut s, (6.0, 1.5), (2.0, 1.0));
    let moved = run(&mut s, "shape.move", json!({"ids": [a], "dx": -1.96, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["held"], json!([a]), "{moved}");
    pinned(&mut s, &[a], "top-left");
    assert!(near_p(pin(doc(&s), a), (4.0, 1.5)), "PinX and PinY stay: {:?}", pin(doc(&s), a));
    assert_box(&s, a, ((4.0, 0.5), (6.0, 1.5)), "off the guide");
    assert!(doc(&s).page(1).unwrap().connects.iter().all(|c| c.from_sheet != a), "no row holds it");
    assert!(!formula(&s, a, "AlignLeft").is_some_and(|f| f.contains(&format!("Sheet.{g}!"))));
    assert_eq!(check_session(&s), Ok(()));
}

//! A member of a turned group and shapes outside it are sized as one, by the box turned as the first of them. `shape.resize` with `ids` and
//! `angle` takes that box: `x` and `y` are its lower-left corner on the page, `width` and `height` lie along its sides. Every expected place is worked out from
//! the corners on the page before the call, and for the vector from its own numbers. Lengths are paper inches, angles degrees.

use diacraft_engine::draw::{shape_corners, shape_frame};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::group::group::group;
use crate::draw::shapes::edit::{doc, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-6;

/// How far a number of the vector, written to five places with a factor of five places, may be from the one worked out.
const VECTOR: f64 = 5.0e-5;

type P = (f64, f64);

fn drawn(s: &mut Session, from: P, to: P) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[from.0, from.1], [to.0, to.1]]})))
}

fn corners(s: &Session, id: u32) -> [P; 4] {
    shape_corners(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"))
}

/// `p` turned counterclockwise about the page's corner by `degrees`.
fn turn(degrees: f64, p: P) -> P {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (p.0 * cos - p.1 * sin, p.0 * sin + p.1 * cos)
}

/// The box round the shapes `ids` in the axes turned by `degrees`: (low, high).
fn turned_box(s: &Session, ids: &[u32], degrees: f64) -> (P, P) {
    let points: Vec<P> = ids.iter().flat_map(|id| corners(s, *id)).map(|p| turn(-degrees, p)).collect();
    let low = points.iter().fold((f64::INFINITY, f64::INFINITY), |a, p| (a.0.min(p.0), a.1.min(p.1)));
    let high = points.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |a, p| (a.0.max(p.0), a.1.max(p.1)));
    (low, high)
}

/// The params that stretch the box of `ids` turned by `degrees` by (`sx`, `sy`) about its upper left corner.
fn about_the_upper_left(s: &Session, ids: &[u32], degrees: f64, (sx, sy): P) -> Value {
    let (low, high) = turned_box(s, ids, degrees);
    let (width, height) = ((high.0 - low.0) * sx, (high.1 - low.1) * sy);
    let corner = turn(degrees, (low.0, high.1 - height));
    json!({"ids": ids, "angle": degrees, "x": corner.0, "y": corner.1, "width": width, "height": height})
}

/// Where the stretch of [`about_the_upper_left`] puts the page point `p`, for a box read before the call.
fn stretched((low, high): (P, P), degrees: f64, (sx, sy): P, p: P) -> P {
    let q = turn(-degrees, p);
    turn(degrees, (low.0 + (q.0 - low.0) * sx, high.1 + (q.1 - high.1) * sy))
}

fn assert_near(what: &str, got: P, want: P, within: f64) {
    assert!((got.0 - want.0).abs() < within && (got.1 - want.1).abs() < within, "{what}: {got:?}, want {want:?}");
}

/// Every corner of `ids` after the call is where the stretch of the box read before it puts the corner before.
fn assert_stretched(what: &str, s: &Session, ids: &[u32], before: &[[P; 4]], bx: (P, P), degrees: f64, by: P) {
    for (id, was) in ids.iter().zip(before) {
        for (got, was) in corners(s, *id).into_iter().zip(was) {
            assert_near(&format!("{what}, shape {id}"), got, stretched(bx, degrees, by, *was), TOL);
        }
    }
}

/// The group of the vector: 4 by 1 in, its middle at (4, 5), two rectangles of 1.25 by 1 in at its two ends, the group turned by `degrees`; and a rectangle of
/// the same size outside, its middle at (7, 6.625). → (session, member, other, group, outside).
fn scene(degrees: f64) -> (Session, u32, u32, u32, u32) {
    let mut s = blank_session();
    let member = drawn(&mut s, (2.0, 4.5), (3.25, 5.5));
    let other = drawn(&mut s, (4.75, 4.5), (6.0, 5.5));
    let g = group(&mut s, &[member, other]);
    if degrees != 0.0 {
        run(&mut s, "shape.rotate", json!({"ids": [g], "angle": degrees}));
    }
    let outside = drawn(&mut s, (6.375, 6.125), (7.625, 7.125));
    (s, member, other, g, outside)
}

fn last_step(s: &Session) -> Option<String> {
    s.history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

#[test]
fn the_corner_of_the_turned_box_sizes_the_member_and_the_shape_outside_as_the_vector_says() {
    let (mut s, member, other, g, outside) = scene(30.0);
    let other_corners = corners(&s, other);
    let params = about_the_upper_left(&s, &[member, outside], 30.0, (1.244_37, 1.244_37));
    // The vector's box: its upper left corner at (1.9415, 4.5653), its lower right one at (8.0580, 6.375).
    let (low, high) = turned_box(&s, &[member, outside], 30.0);
    assert_near("upper left", turn(30.0, (low.0, high.1)), (1.9415, 4.5653), 1.0e-4);
    assert_near("lower right", turn(30.0, (high.0, low.1)), (8.0580, 6.375), 1.0e-4);
    run(&mut s, "shape.resize", params);
    let frame = |id: u32| shape_frame(doc(&s), 1, id).unwrap();
    let (m, o, gr) = (frame(member), frame(outside), frame(g));
    assert_near("the member's size", (m.width, m.height), (1.555_46, 1.244_37), VECTOR);
    assert_near("the outside size", (o.width, o.height), (1.555_46, 1.244_37), VECTOR);
    assert_near("the outside middle", (o.pin_x, o.pin_y), (8.236_13, 7.128_32), VECTOR);
    // The group fits itself round its members: the cells count from its new corner.
    assert_near("the group's size", (gr.width, gr.height), (4.0, 1.281_72), VECTOR);
    assert_near("the group's pin", (gr.pin_x, gr.pin_y), (4.070_43, 4.878_01), VECTOR);
    assert!((gr.angle.to_degrees() - 30.0).abs() < TOL, "the group's angle stays: {}", gr.angle);
    assert_near("the member in the group", (m.pin_x, m.pin_y), (0.777_73, 0.622_19), VECTOR);
    let kept = frame(other);
    assert_near("the other member in the group", (kept.pin_x, kept.pin_y), (3.375, 0.781_72), VECTOR);
    for (got, was) in corners(&s, other).into_iter().zip(other_corners) {
        assert_near("the other member stays on the page", got, was, TOL);
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_stretch_by_one_factor_keeps_the_picture_alike_whatever_the_box_is_turned_by() {
    let cases: [(&str, f64, f64, Option<&str>); 4] = [
        ("turned 90", 90.0, 90.0, None),
        ("turned 45", 45.0, 45.0, None),
        ("turned 30", 30.0, 30.0, None),
        ("turned 30 and flipped", 30.0, 30.0, Some("horizontal")),
    ];
    for (what, turned, angle, flip) in cases {
        let (mut s, member, _, g, outside) = scene(turned);
        if let Some(axis) = flip {
            run(&mut s, "shape.flip", json!({"ids": [g], "axis": axis}));
        }
        let ids = [member, outside];
        let before: Vec<[P; 4]> = ids.iter().map(|id| corners(&s, *id)).collect();
        let bx = turned_box(&s, &ids, angle);
        let params = about_the_upper_left(&s, &ids, angle, (1.6, 1.6));
        run(&mut s, "shape.resize", params);
        assert_stretched(what, &s, &ids, &before, bx, angle, (1.6, 1.6));
        assert_eq!(check_session(&s), Ok(()), "{what}");
    }
}

#[test]
fn a_side_stretch_goes_along_the_box_for_shapes_that_lie_along_it_or_square_to_it() {
    for outside_angle in [30.0, 120.0] {
        for by in [(1.5, 1.0), (1.0, 1.75)] {
            let what = format!("outside at {outside_angle}, {by:?}");
            let (mut s, member, _, _, outside) = scene(30.0);
            run(&mut s, "shape.rotate", json!({"ids": [outside], "angle": outside_angle}));
            let ids = [member, outside];
            let before: Vec<[P; 4]> = ids.iter().map(|id| corners(&s, *id)).collect();
            let bx = turned_box(&s, &ids, 30.0);
            let params = about_the_upper_left(&s, &ids, 30.0, by);
            run(&mut s, "shape.resize", params);
            assert_stretched(&what, &s, &ids, &before, bx, 30.0, by);
        }
    }
}

#[test]
fn three_shapes_grow_as_one_picture_and_the_step_is_one_named_size_objects() {
    let (mut s, member, _, _, outside) = scene(30.0);
    let third = drawn(&mut s, (1.0, 1.0), (2.0, 2.0));
    let ids = [member, outside, third];
    let before: Vec<[P; 4]> = ids.iter().map(|id| corners(&s, *id)).collect();
    let was = snapshot(&s);
    let bx = turned_box(&s, &ids, 30.0);
    let params = about_the_upper_left(&s, &ids, 30.0, (1.3, 1.3));
    run(&mut s, "shape.resize", params);
    assert_stretched("three", &s, &ids, &before, bx, 30.0, (1.3, 1.3));
    assert_eq!(last_step(&s).as_deref(), Some("Size Objects"));
    assert_eq!(snapshot(&s).undo_steps, was.undo_steps + 1, "one step");
    let made = snapshot(&s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, was.document, "one undo gives the drawing back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(snapshot(&s).document, made.document, "and one redo makes it again");
}

#[test]
fn two_shapes_of_the_page_sized_as_one_are_size_objects_and_one_is_size_object() {
    let mut s = blank_session();
    let a = drawn(&mut s, (1.0, 1.0), (2.0, 2.0));
    let b = drawn(&mut s, (3.0, 3.0), (4.0, 4.0));
    run(&mut s, "shape.resize", json!({"ids": [a, b], "x": 1.0, "y": 1.0, "width": 6.0, "height": 6.0}));
    assert_eq!(last_step(&s).as_deref(), Some("Size Objects"));
    run(&mut s, "shape.resize", json!({"ids": [a], "x": 1.0, "y": 1.0, "width": 3.0, "height": 3.0}));
    assert_eq!(last_step(&s).as_deref(), Some("Size Object"));
}

#[test]
fn a_member_named_with_its_group_counts_as_the_group() {
    let (mut s, member, _, g, _) = scene(30.0);
    let before = corners(&s, g);
    let bx = turned_box(&s, &[g], 30.0);
    let params = about_the_upper_left(&s, &[g], 30.0, (2.0, 2.0));
    let mut named = params.clone();
    named["ids"] = json!([g, member]);
    run(&mut s, "shape.resize", named);
    for (got, was) in corners(&s, g).into_iter().zip(before) {
        assert_near("the group", got, stretched(bx, 30.0, (2.0, 2.0), was), TOL);
    }
    assert_eq!(last_step(&s).as_deref(), Some("Size Object"), "one shape counts");
}

#[test]
fn a_drawing_saved_after_the_stretch_and_opened_again_has_the_shapes_where_they_were() {
    for name in ["mixed.vsdx", "mixed.odg"] {
        let (mut s, member, other, _, outside) = scene(30.0);
        let params = about_the_upper_left(&s, &[member, outside], 30.0, (1.244_37, 1.244_37));
        run(&mut s, "shape.resize", params);
        let mut want: Vec<[P; 4]> = [member, other, outside].iter().map(|id| corners(&s, *id)).collect();
        let dir = Dir::new();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        let page = doc(&again).pages.iter().next().unwrap().clone();
        let group_shape = page.shapes.iter().find(|shape| !shape.children.is_empty()).unwrap_or_else(|| panic!("{name}: no group"));
        let mut got: Vec<[P; 4]> = group_shape.children.iter().map(|c| corners_on(&again, page.id, c.id)).collect();
        got.extend(page.shapes.iter().filter(|shape| shape.children.is_empty()).map(|shape| corners_on(&again, page.id, shape.id)));
        assert_eq!(got.len(), want.len(), "{name}");
        sort_by_corner(&mut got);
        sort_by_corner(&mut want);
        for (got, want) in got.iter().zip(&want) {
            for (g, w) in got.iter().zip(want) {
                // A file holds places to some nine places of a unit of its own.
                assert_near(name, *g, *w, 1.0e-4);
            }
        }
    }
}

fn corners_on(s: &Session, page: u32, id: u32) -> [P; 4] {
    shape_corners(doc(s), page, id).unwrap()
}

fn sort_by_corner(list: &mut [[P; 4]]) {
    list.sort_by(|a, b| a[0].0.total_cmp(&b[0].0).then(a[0].1.total_cmp(&b[0].1)));
}

#[test]
fn a_connector_between_the_member_and_the_shape_outside_follows() {
    let (mut s, member, _, _, outside) = scene(30.0);
    let line = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": member}, "to": {"id": outside}})));
    let params = about_the_upper_left(&s, &[member, outside], 30.0, (1.5, 1.5));
    run(&mut s, "shape.resize", params);
    assert_eq!(check_session(&s), Ok(()));
    let connects = doc(&s).pages.iter().next().unwrap().connects.iter().filter(|c| c.from_sheet == line).count();
    assert_eq!(connects, 2, "both ends stay glued");
}

#[test]
fn a_shape_outside_that_is_locked_against_sizing_stays_as_in_any_set() {
    let (mut s, member, _, _, outside) = scene(30.0);
    for cell in ["LockWidth", "LockAspect"] {
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": outside, "cell": cell, "formula": "1"}));
    }
    let before = corners(&s, outside);
    let params = about_the_upper_left(&s, &[member, outside], 30.0, (1.5, 1.5));
    let out = run(&mut s, "shape.resize", params);
    assert_eq!(out["locked"], json!([outside]), "{out}");
    for (got, was) in corners(&s, outside).into_iter().zip(before) {
        assert_near("locked", got, was, TOL);
    }
}

#[test]
fn a_turned_box_takes_no_snap_and_an_angle_goes_with_ids() {
    let (mut s, member, _, _, outside) = scene(30.0);
    let mut params = about_the_upper_left(&s, &[member, outside], 30.0, (1.5, 1.5));
    params["snap"] = json!({"zoom": 96});
    let refused = s.execute("shape.resize", &params).unwrap_err();
    assert!(bad_params_msg(&refused).contains("`snap` takes a box square to the page"), "{refused}");
    let one = s.execute("shape.resize", &json!({"id": member, "angle": 30.0, "x": 1.0, "y": 1.0, "width": 1.0, "height": 1.0})).unwrap_err();
    assert!(bad_params_msg(&one).contains("`angle` goes with `ids`"), "{one}");
    let wrong: EngineError =
        s.execute("shape.resize", &json!({"ids": [member], "angle": "a", "x": 1.0, "y": 1.0, "width": 1.0, "height": 1.0})).unwrap_err();
    assert!(bad_params_msg(&wrong).contains("`angle` must be a number of degrees"), "{wrong}");
    // A box turned by whole turns is square to the page, and is snapped as ever.
    let (mut s, member, _, _, outside) = scene(30.0);
    let mut params = about_the_upper_left(&s, &[member, outside], 0.0, (1.5, 1.5));
    params["angle"] = json!(360.0);
    params["snap"] = json!({"zoom": 96});
    run(&mut s, "shape.resize", params);
    assert_eq!(check_session(&s), Ok(()));
}

//! A shape that a command puts somewhere joins or leaves its container as a drag does: X and Y of Size & Position,
//! Align, and Distribute, with and without guides.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{add_container, boxed, members, near};
use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::{Snapshot, blank_session, check_session, run, snapshot};

/// The middle of the box of shape `id` on page 1.
fn middle(s: &Session, id: u32) -> (f64, f64) {
    let (x0, y0, x1, y1) = boxed(doc(s), id);
    ((x0 + x1) / 2.0, (y0 + y1) / 2.0)
}

/// The pin of shape `id` on page 1.
fn pin_of(s: &Session, id: u32) -> (f64, f64) {
    (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"))
}

/// An empty container centred at (5, 5), 4 by 3, and the middle of its box.
fn container(s: &mut Session) -> (u32, (f64, f64)) {
    let c = add_container(s, json!({"x": 5.0, "y": 5.0, "width": 4.0, "height": 3.0}));
    let at = middle(s, c);
    (c, at)
}

/// A container and a rectangle dropped outside it to the right.
fn container_and_free() -> (Session, u32, u32, (f64, f64)) {
    let mut s = blank_session();
    let (c, at) = container(&mut s);
    let f = drop_shape(&mut s, "rectangle", at.0 + 4.0, at.1);
    assert!(!members(&mut s, c).contains(&f), "the shape is dropped outside");
    (s, c, f, at)
}

/// A container with one member at its middle, and a free rectangle beyond the member by `offset`.
fn container_member_and_free(offset: (f64, f64)) -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let (c, at) = container(&mut s);
    let m = drop_shape(&mut s, "rectangle", at.0, at.1);
    assert!(members(&mut s, c).contains(&m), "the shape dropped in the container is its member");
    let f = drop_shape(&mut s, "rectangle", at.0 + offset.0, at.1 + offset.1);
    assert!(!members(&mut s, c).contains(&f), "the shape dropped beyond is no member");
    (s, c, m, f)
}

/// A container with a member inside, and a free rectangle outside it, all on a locked layer.
fn frozen_container_and_member() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let (c, at) = container(&mut s);
    let a = drop_shape(&mut s, "rectangle", at.0, at.1);
    assert!(members(&mut s, c).contains(&a), "the member is inside");
    let d = drop_shape(&mut s, "rectangle", at.0 + 4.0, at.1);
    assert!(!members(&mut s, c).contains(&d), "the free shape is outside");
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [c], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    (s, c, a, d)
}

/// A container and three rectangles in a row, the middle one outside it: the middle one lands inside after distribution.
fn three_around_container() -> (Session, u32, Vec<u32>) {
    let mut s = blank_session();
    let (c, at) = container(&mut s);
    let (x0, _, x1, _) = boxed(doc(&s), c);
    let a = drop_shape(&mut s, "rectangle", x0 - 2.0, at.1);
    let b = drop_shape(&mut s, "rectangle", x0 - 1.0, at.1);
    let d = drop_shape(&mut s, "rectangle", x1 + 2.0, at.1);
    assert!(members(&mut s, c).is_empty(), "the three shapes are outside the container");
    (s, c, vec![a, b, d])
}

/// Whether the box of shape `id` moved by exactly `(dx, dy)` since `was`.
fn shifted(s: &Session, id: u32, was: (f64, f64, f64, f64), dx: f64, dy: f64) -> bool {
    let now = boxed(doc(s), id);
    near(now.0 - was.0, dx) && near(now.1 - was.1, dy) && near(now.2 - was.2, dx) && near(now.3 - was.3, dy)
}

/// The sorted members of each container named.
fn held_by(s: &mut Session, containers: &[u32]) -> Vec<Vec<u32>> {
    containers
        .iter()
        .map(|c| {
            let mut list = members(s, *c);
            list.sort_unstable();
            list
        })
        .collect()
}

/// The notes of an answer, joined.
fn notes(answer: &Json) -> String {
    answer["notes"].as_array().map(|n| n.iter().filter_map(Json::as_str).collect::<Vec<_>>().join(" | ")).unwrap_or_default()
}

/// Checks that the last command made one undo step that takes back its places and its membership, then redoes it.
fn assert_one_undo(s: &mut Session, before: &Snapshot, what: &str) {
    assert_eq!(snapshot(s).undo_steps, before.undo_steps + 1, "{what}: one undo step");
    let after = snapshot(s).document.clone();
    run(s, "edit.undo", json!({}));
    assert_eq!(snapshot(s).document, before.document, "{what}: Undo takes back the place and the membership together");
    run(s, "edit.redo", json!({}));
    assert_eq!(snapshot(s).document, after, "{what}: Redo returns the place and the membership");
    assert_eq!(check_session(s), Ok(()), "{what}: the session is valid");
}

/// Asserts a call left the document, the undo history and the revision as they were.
fn assert_unchanged(s: &Session, before: &Snapshot, what: &str) {
    let now = snapshot(s);
    assert_eq!(now.document, before.document, "{what}: the document");
    assert_eq!(now.undo_steps, before.undo_steps, "{what}: no undo step");
    assert_eq!(now.revision, before.revision, "{what}: no revision");
}

#[test]
fn a_shape_placed_inside_a_container_joins_it_and_goes_with_it() {
    let (mut s, c, f, at) = container_and_free();
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.place", json!({"ids": [f], "x": at.0, "y": at.1}));
    assert_eq!(answer["moved"], 1);
    let now = middle(&s, f);
    assert!(near(now.0, at.0) && near(now.1, at.1), "the shape is at the place asked for: {now:?}");
    assert_eq!(members(&mut s, c), vec![f], "the shape joins the container");
    assert_one_undo(&mut s, &before, "shape.place into a container");
    let was = boxed(doc(&s), f);
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 1.0, "dy": 0.5}));
    assert!(shifted(&s, f, was, 1.0, 0.5), "a member goes with its container");
    assert_eq!(check_session(&s), Ok(()));

    // The same end place by a move: the same members.
    let (mut twin, tc, tf, ta) = container_and_free();
    let start = middle(&twin, tf);
    run(&mut twin, "shape.move", json!({"ids": [tf], "dx": ta.0 - start.0, "dy": ta.1 - start.1}));
    assert_eq!(held_by(&mut s, &[c]), held_by(&mut twin, &[tc]), "the members match a move to the same place");
}

#[test]
fn aligning_onto_a_member_joins_the_container_and_the_shape_goes_with_it() {
    for (how, offset) in [("center", (4.0, 0.0)), ("middle", (0.0, 4.0))] {
        let (mut s, c, m, f) = container_member_and_free(offset);
        let before = snapshot(&s);
        let answer = run(&mut s, "shape.align", json!({"ids": [m, f], "how": how}));
        assert_eq!(answer["moved"], 1, "{how}");
        let at = middle(&s, m);
        let end = middle(&s, f);
        assert!(near(end.0, at.0) && near(end.1, at.1), "{how}: the shape is on the member: {end:?} vs {at:?}");
        assert_eq!(members(&mut s, c).len(), 2, "{how}: the shape joins the container");
        assert!(members(&mut s, c).contains(&f), "{how}: the shape is a member");
        assert_one_undo(&mut s, &before, &format!("shape.align {how}"));
        let was = boxed(doc(&s), f);
        run(&mut s, "shape.move", json!({"ids": [c], "dx": 1.0, "dy": 0.5}));
        assert!(shifted(&s, f, was, 1.0, 0.5), "{how}: a member goes with its container");

        // The same end place by a move: the same members.
        let (mut twin, tc, _tm, tf) = container_member_and_free(offset);
        let start = middle(&twin, tf);
        run(&mut twin, "shape.move", json!({"ids": [tf], "dx": end.0 - start.0, "dy": end.1 - start.1}));
        assert_eq!(held_by(&mut s, &[c]), held_by(&mut twin, &[tc]), "{how}: the members match a move to the same place");
    }
}

#[test]
fn a_member_placed_outside_its_container_leaves_it_and_stays_put_when_it_moves() {
    let mut s = blank_session();
    let (c, at) = container(&mut s);
    let m = drop_shape(&mut s, "rectangle", at.0, at.1);
    assert!(members(&mut s, c).contains(&m), "the member is inside");
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.place", json!({"ids": [m], "x": at.0 + 4.0}));
    assert_eq!(answer["moved"], 1);
    assert!(members(&mut s, c).is_empty(), "the member placed outside leaves the container");
    assert_one_undo(&mut s, &before, "shape.place out of a container");
    let was = boxed(doc(&s), m);
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 1.0, "dy": 0.5}));
    assert!(shifted(&s, m, was, 0.0, 0.0), "the shape left and stays where it is");
    assert_eq!(check_session(&s), Ok(()));

    // The same end place by a move: the same members.
    let mut twin = blank_session();
    let (tc, ta) = container(&mut twin);
    let tm = drop_shape(&mut twin, "rectangle", ta.0, ta.1);
    let start = middle(&twin, tm);
    let end = (at.0 + 4.0, at.1);
    run(&mut twin, "shape.move", json!({"ids": [tm], "dx": end.0 - start.0, "dy": end.1 - start.1}));
    assert_eq!(held_by(&mut s, &[c]), held_by(&mut twin, &[tc]), "the members match a move to the same place");
}

#[test]
fn distributing_puts_the_middle_shape_inside_the_container_and_it_joins() {
    for guides in [false, true] {
        let (mut s, c, ids) = three_around_container();
        let b = ids[1];
        let at = middle(&s, c);
        let before = snapshot(&s);
        let answer = run(&mut s, "shape.distribute", json!({"ids": ids, "how": "space_across", "guides": guides}));
        assert_eq!(answer["moved"], 1, "guides: {guides}");
        let end = middle(&s, b);
        assert!(near(end.0, at.0) && near(end.1, at.1), "guides: {guides}: the middle shape is at {end:?}");
        assert_eq!(members(&mut s, c), vec![b], "guides: {guides}: the middle shape joins the container");
        assert_one_undo(&mut s, &before, &format!("shape.distribute guides={guides}"));
        let was = boxed(doc(&s), b);
        run(&mut s, "shape.move", json!({"ids": [c], "dx": 1.0, "dy": 0.5}));
        assert!(shifted(&s, b, was, 1.0, 0.5), "guides: {guides}: the member goes with its container");

        // The same end place by a move: the same members.
        let (mut twin, tc, tids) = three_around_container();
        let tb = tids[1];
        let start = middle(&twin, tb);
        run(&mut twin, "shape.move", json!({"ids": [tb], "dx": end.0 - start.0, "dy": end.1 - start.1}));
        assert_eq!(held_by(&mut s, &[c]), held_by(&mut twin, &[tc]), "guides: {guides}: the members match a move to the same place");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_locked_container_takes_and_loses_no_member_and_the_answer_names_it_as_shape_move_does() {
    let (mut s, c, a, d) = frozen_container_and_member();
    let inside = middle(&s, a);
    let before = snapshot(&s);
    let placed_in = run(&mut s, "shape.place", json!({"ids": [d], "x": inside.0, "y": inside.1}));
    assert_eq!(placed_in["moved"], 1);
    assert_eq!(members(&mut s, c), vec![a], "a shape placed inside the locked container stays out");
    assert!(notes(&placed_in).contains(&format!("container {c} is on layer")), "{placed_in}");
    assert!(notes(&placed_in).contains("\"Frozen\""), "{placed_in}");
    assert_one_undo(&mut s, &before, "shape.place into a locked container");

    let was = middle(&s, a);
    let before = snapshot(&s);
    let placed_out = run(&mut s, "shape.place", json!({"ids": [a], "x": was.0 + 5.0}));
    assert_eq!(placed_out["moved"], 1);
    assert_eq!(members(&mut s, c), vec![a], "a member placed outside the locked container stays a member");
    assert!(notes(&placed_out).contains(&format!("container {c} is on layer")), "{placed_out}");
    assert!(notes(&placed_out).contains("\"Frozen\""), "{placed_out}");
    assert_one_undo(&mut s, &before, "shape.place out of a locked container");

    // The same end places by shape.move: the same notes and the same members.
    let (mut twin, tc, ta, td) = frozen_container_and_member();
    let t_inside = middle(&twin, ta);
    let d_start = middle(&twin, td);
    let moved_in = run(&mut twin, "shape.move", json!({"ids": [td], "dx": t_inside.0 - d_start.0, "dy": t_inside.1 - d_start.1}));
    assert_eq!(notes(&moved_in), notes(&placed_in), "the note of a shape moved in");
    let a_start = middle(&twin, ta);
    let moved_out = run(&mut twin, "shape.move", json!({"ids": [ta], "dx": was.0 + 5.0 - a_start.0, "dy": 0.0}));
    assert_eq!(notes(&moved_out), notes(&placed_out), "the note of a member moved out");
    assert_eq!(held_by(&mut s, &[c]), held_by(&mut twin, &[tc]));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_call_that_moves_nothing_changes_no_membership_and_makes_no_step() {
    // A shape inside a container that holds nothing, placed at the place it already has.
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 4.0, 4.0);
    let c = add_container(&mut s, json!({"x": 4.0, "y": 4.0, "width": 3.0, "height": 2.0}));
    assert!(members(&mut s, c).is_empty(), "a container added over shapes holds none of them");
    let (px, py) = pin_of(&s, a);
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.place", json!({"ids": [a], "x": px, "y": py}));
    assert_eq!(answer["moved"], 0);
    assert!(members(&mut s, c).is_empty(), "a shape that did not move joins nothing");
    assert_unchanged(&s, &before, "shape.place in place");

    // A shape inside a container that holds nothing, already in line with a shape outside it.
    let mut s = blank_session();
    let m = drop_shape(&mut s, "rectangle", 4.0, 4.0);
    let c = add_container(&mut s, json!({"x": 4.0, "y": 4.0, "width": 3.0, "height": 2.0}));
    let f = drop_shape(&mut s, "rectangle", 4.0, 9.0);
    assert!(members(&mut s, c).is_empty(), "the container over the shape holds none of it");
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.align", json!({"ids": [m, f], "how": "center"}));
    assert_eq!(answer["moved"], 0);
    assert!(members(&mut s, c).is_empty(), "a shape already in line joins nothing");
    assert_unchanged(&s, &before, "shape.align in line");

    // Three shapes already spaced evenly, the middle one inside a container that holds nothing.
    let mut s = blank_session();
    let ids = [2.0, 5.0, 8.0].map(|x| drop_shape(&mut s, "rectangle", x, 4.0));
    let c = add_container(&mut s, json!({"x": 5.0, "y": 4.0, "width": 2.0, "height": 2.0}));
    assert!(members(&mut s, c).is_empty(), "the container over the middle shape holds none of it");
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.distribute", json!({"ids": ids, "how": "space_across"}));
    assert_eq!(answer["moved"], 0);
    assert!(members(&mut s, c).is_empty(), "a shape already spaced joins nothing");
    assert_unchanged(&s, &before, "shape.distribute in place");
}

#[test]
fn an_expanding_container_grows_for_a_shape_that_joins_as_it_does_for_a_move() {
    let mut s = blank_session();
    let c = add_container(&mut s, json!({"x": 5.0, "y": 5.0, "width": 2.0, "height": 2.0}));
    let at = middle(&s, c);
    let f = drop_shape(&mut s, "rectangle", at.0 + 4.0, at.1);
    assert!(!members(&mut s, c).contains(&f), "the shape is outside");
    let was = boxed(doc(&s), c);
    let (left, _, right, _) = boxed(doc(&s), f);
    let end = (was.2 - (right - left) / 4.0, at.1);
    let answer = run(&mut s, "shape.place", json!({"ids": [f], "x": end.0, "y": end.1}));
    assert_eq!(answer["moved"], 1);
    assert_eq!(members(&mut s, c), vec![f], "the shape joins the expanding container");
    let grown = boxed(doc(&s), c);
    assert!(grown.2 > was.2 + 1.0e-6, "the container grows for the shape that joined: {grown:?} from {was:?}");

    let mut twin = blank_session();
    let tc = add_container(&mut twin, json!({"x": 5.0, "y": 5.0, "width": 2.0, "height": 2.0}));
    let tat = middle(&twin, tc);
    let tf = drop_shape(&mut twin, "rectangle", tat.0 + 4.0, tat.1);
    let start = middle(&twin, tf);
    run(&mut twin, "shape.move", json!({"ids": [tf], "dx": end.0 - start.0, "dy": end.1 - start.1}));
    assert_eq!(members(&mut twin, tc), vec![tf], "the moved shape joins the expanding container");
    let twin_grown = boxed(doc(&twin), tc);
    assert!(
        near(grown.0, twin_grown.0) && near(grown.1, twin_grown.1) && near(grown.2, twin_grown.2) && near(grown.3, twin_grown.3),
        "the grown container matches a move: {grown:?} vs {twin_grown:?}"
    );
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_member_placed_or_aligned_out_of_a_container_with_lock_container_on_stays_and_the_answer_says_so_as_a_move_does() {
    let locked = || {
        let mut s = blank_session();
        let (c, at) = container(&mut s);
        let a = drop_shape(&mut s, "rectangle", at.0, at.1);
        let far = drop_shape(&mut s, "rectangle", at.0 + 5.0, at.1);
        run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
        assert_eq!(members(&mut s, c), vec![a], "the member is inside and the other shape outside");
        (s, c, a, far)
    };
    let (mut twin, _, ta, tfar) = locked();
    let (from, to) = (middle(&twin, ta), middle(&twin, tfar));
    let moved = run(&mut twin, "shape.move", json!({"ids": [ta], "dx": to.0 - from.0, "dy": to.1 - from.1}));
    assert_eq!(moved["kept"], json!([ta]), "shape.move keeps it: {moved}");

    for (command, params) in [("shape.place", "place"), ("shape.align", "align")] {
        let (mut s, c, a, far) = locked();
        let end = middle(&s, far);
        let call = if params == "place" { json!({"ids": [a], "x": end.0, "y": end.1}) } else { json!({"ids": [far, a], "how": "center"}) };
        let answer = run(&mut s, command, call);
        assert_eq!(answer["moved"], 1, "{command}");
        assert_eq!(members(&mut s, c), vec![a], "{command}: the member stays a member");
        assert_eq!(answer["kept"], moved["kept"], "{command}: {answer}");
        assert_eq!(notes(&answer), notes(&moved), "{command}: the note of shape.move");
        assert_eq!(check_session(&s), Ok(()), "{command}");
    }
}

//! A container that goes with all it holds by one vector keeps its size, whatever its Automatic Resize says, and so does a container inside it (`docs/commands/containers.md`).
//! Lengths are inches.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::drawings::{all, frame, is_same, opened_frames, same_sizes, sizes};
use crate::draw::container::container::{add_container, members};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run, snapshot};

/// The ways that leave the shapes on the page.
const WAYS: [Way; 11] = [
    ("a move", |ids| vec![("shape.move", json!({"ids": ids, "dx": 0.01, "dy": 0.0}))]),
    ("a long move", |ids| vec![("shape.move", json!({"ids": ids, "dx": 0.37, "dy": -0.21}))]),
    ("an arrow key", |ids| vec![("shape.move", json!({"ids": ids, "dx": 0.0, "dy": 0.05, "keys": true}))]),
    ("a move that makes the page grow", |ids| {
        vec![("page.auto_size", json!({"on": true})), ("shape.move", json!({"ids": ids, "dx": -4.0, "dy": 0.0}))]
    }),
    ("a quarter turn", |ids| vec![("shape.rotate", json!({"ids": ids, "by": 90}))]),
    ("a turn all the way round", |ids| vec![("shape.rotate", json!({"ids": ids, "by": 180})), ("shape.rotate", json!({"ids": ids, "by": 180}))]),
    ("a turn and a move", |ids| vec![("shape.rotate", json!({"ids": ids, "by": 90})), ("shape.move", json!({"ids": ids, "dx": 0.01, "dy": 0.0}))]),
    ("a flip", |ids| vec![("shape.flip", json!({"ids": ids, "axis": "horizontal"}))]),
    ("two flips and a move", |ids| {
        let flip = || ("shape.flip", json!({"ids": ids, "axis": "vertical"}));
        vec![flip(), flip(), ("shape.move", json!({"ids": ids, "dx": 0.0, "dy": 0.01}))]
    }),
    ("Fit to Drawing", |_| vec![("page.fit_to_drawing", json!({}))]),
    ("a move there and back", |ids| {
        vec![("shape.move", json!({"ids": ids, "dx": 0.01, "dy": 0.0})), ("shape.move", json!({"ids": ids, "dx": -0.01, "dy": 0.0}))]
    }),
];

/// The ways that make other shapes of them.
const COPIES: [Way; 3] = [
    ("a duplicate", |ids| vec![("shape.duplicate", json!({"ids": ids}))]),
    ("a paste", |ids| vec![("edit.copy", json!({"ids": ids})), ("edit.paste", json!({}))]),
    ("a cut and a paste", |ids| vec![("edit.cut", json!({"ids": ids})), ("edit.paste", json!({}))]),
];

/// A way that all the shapes of a page go: its name and the commands of it, for the shapes given.
type Way = (&'static str, fn(&[u32]) -> Vec<(&'static str, Json)>);

/// A container set to `mode` with a shape in it that is no member, nearer to its sides than its margin. → the session, the shape and the container.
fn loose(mode: &str) -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let [w, h] = frame(doc(&s), 1, a).0;
    let c = add_container(&mut s, json!({"x": 3.0, "y": 4.0, "width": w + 0.1, "height": h + 0.06}));
    if members(&mut s, c).contains(&a) {
        run(&mut s, "container.remove_member", json!({"ids": [a]}));
    }
    run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": mode}));
    assert!(members(&mut s, c).is_empty(), "the shape is no member");
    assert!(is_same(frame(doc(&s), 1, c).0, [w + 0.1, h + 0.06]), "{:?}", frame(doc(&s), 1, c));
    (s, a, c)
}

/// The drawings: frames of a file, and a container made here with each setting.
fn drawings() -> Vec<(&'static str, Session)> {
    let mut out = vec![("frames of a file", opened_frames().0)];
    for mode in ["expand", "fit", "none"] {
        out.push((mode, loose(mode).0));
    }
    out
}

/// Runs `commands`, and checks that one Undo for each step gives the drawing back, and Redo what they made of it.
fn done_and_undone(what: &str, s: &mut Session, commands: Vec<(&'static str, Json)>, check: impl Fn(&Session)) {
    let before = snapshot(s);
    for (id, params) in commands {
        run(s, id, params);
    }
    check(s);
    assert_eq!(check_session(s), Ok(()), "{what}");
    let after = snapshot(s);
    for _ in before.undo_steps..after.undo_steps {
        run(s, "edit.undo", json!({}));
    }
    assert!(s.document().cloned() == before.document, "{what}: Undo gives the drawing back");
    for _ in before.undo_steps..after.undo_steps {
        run(s, "edit.redo", json!({}));
    }
    assert!(s.document().cloned() == after.document, "{what}: and Redo what was made of it");
}

#[test]
fn a_container_that_goes_with_all_it_holds_keeps_its_size() {
    for (way, commands) in WAYS {
        for (drawing, mut s) in drawings() {
            let (what, ids, was) = (format!("{way}, {drawing}"), all(doc(&s), 1), sizes(&s, 1));
            done_and_undone(&what, &mut s, commands(&ids), |s| same_sizes(&what, &sizes(s, 1), &was));
        }
    }
}

#[test]
fn the_copies_of_a_container_and_all_it_holds_are_as_large_as_they_are() {
    for (way, commands) in COPIES {
        for (drawing, mut s) in drawings() {
            let (what, ids, was) = (format!("{way}, {drawing}"), all(doc(&s), 1), sizes(&s, 1));
            done_and_undone(&what, &mut s, commands(&ids), |s| {
                let now = sizes(s, 1);
                let copies = now.len() - was.len();
                assert!(copies == 0 || copies == was.len(), "{what}");
                same_sizes(&what, &now[now.len() - was.len()..], &was);
                same_sizes(&what, &now[..was.len()], &was);
            });
        }
    }
}

#[test]
fn the_containers_of_a_copied_page_are_as_large_as_they_are() {
    for (drawing, mut s) in drawings() {
        let was = sizes(&s, 1);
        done_and_undone(drawing, &mut s, vec![("page.duplicate", json!({"id": 1}))], |s| {
            let copy = doc(s).pages.iter().map(|page| page.id).find(|page| *page != 1).unwrap();
            same_sizes(drawing, &sizes(s, copy), &was);
            same_sizes(drawing, &sizes(s, 1), &was);
        });
    }
}

/// A shape in a container that goes along joins it, as one that is dropped there does: the size alone stays.
#[test]
fn a_shape_that_goes_along_in_a_container_joins_it() {
    for mode in ["expand", "fit", "none"] {
        let (mut s, a, c) = loose(mode);
        let was = sizes(&s, 1);
        run(&mut s, "shape.move", json!({"ids": [a, c], "dx": 0.01, "dy": 0.0}));
        assert_eq!(members(&mut s, c), [a], "{mode}");
        same_sizes(mode, &sizes(&s, 1), &was);
        // Moved again, it is a member that goes with its container.
        run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.5, "dy": 0.5}));
        run(&mut s, "shape.move", json!({"ids": [a, c], "dx": 0.5, "dy": 0.5}));
        same_sizes(mode, &sizes(&s, 1), &was);
    }
}

/// Containers that Align and Distribute put somewhere are moved whole, each by its own way.
#[test]
fn align_and_distribute_move_a_container_whole() {
    for how in ["left", "bottom", "center"] {
        let mut s = blank_session();
        let mut containers = Vec::new();
        for (x, y) in [(2.0, 2.0), (5.0, 3.5), (9.0, 6.0)] {
            let a = drop_shape(&mut s, "rectangle", x, y);
            let [w, h] = frame(doc(&s), 1, a).0;
            let c = add_container(&mut s, json!({"ids": [a]}));
            // The member stands nearer to the side than the margin, as a file may have it.
            run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": "none"}));
            run(&mut s, "shape.size", json!({"ids": [c], "width": w + 0.08, "height": h + 0.5}));
            run(&mut s, "sheet.set_cell", json!({"id": c, "page": 1, "cell": "User.DiaCraftContainerResize", "formula": "1"}));
            containers.push(c);
        }
        let was = sizes(&s, 1);
        run(&mut s, "shape.align", json!({"ids": containers, "how": how}));
        same_sizes(how, &sizes(&s, 1), &was);
        run(&mut s, "shape.distribute", json!({"ids": containers, "how": "space_across"}));
        same_sizes(how, &sizes(&s, 1), &was);
    }
}

/// A member that is moved by itself, and one whose move locks let it go another way than its container, are fitted for.
#[test]
fn a_container_whose_member_goes_another_way_is_fitted() {
    let (mut s, a, c) = loose("expand");
    let was = frame(doc(&s), 1, c).0;
    let before = snapshot(&s);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.01, "dy": 0.0}));
    assert_eq!(members(&mut s, c), [a]);
    let grown = frame(doc(&s), 1, c).0;
    assert!(grown[0] > was[0] + 0.05 && grown[1] > was[1] + 0.05, "it grew to hold the shape and its margin: {was:?} to {grown:?}");
    run(&mut s, "edit.undo", json!({}));
    assert!(s.document().cloned() == before.document);

    run(&mut s, "sheet.set_cell", json!({"id": a, "page": 1, "cell": "LockMoveX", "formula": "1"}));
    run(&mut s, "shape.move", json!({"ids": [a, c], "dx": 0.05, "dy": 0.05}));
    assert_eq!(members(&mut s, c), [a]);
    let grown = frame(doc(&s), 1, c).0;
    assert!(grown[0] > was[0] + 0.05, "the shape stayed behind on one axis: {was:?} to {grown:?}");
}

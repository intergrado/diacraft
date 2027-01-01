//! A list that does not name a shape that names it (an item is tied both ways), as a file of another program may hold it: the shape is no item, so its own move locks hold it, and a
//! container so tied moves only what its members' locks let go (`docs/commands/shapes.md`). Lengths are inches.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::json;

use crate::draw::container::container::{members, two_in_a_container};
use crate::draw::protect::protect::put_ties;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{check_session, run};

/// Writes the ties of shape `id`: each code and the shapes it names.
fn tie(s: &mut Session, id: u32, calls: &[(u32, &[u32])]) {
    put_ties(s, id, &calls.iter().map(|(code, ids)| (*code, ids.to_vec())).collect());
}

fn place(s: &Session, id: u32) -> (f64, f64) {
    shape_corners(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"))[0]
}

/// Moves `c` by (1, 0.75) and asks that each of `want` went its way.
fn moved(s: &mut Session, what: &str, c: u32, want: &[(u32, (f64, f64))]) {
    let was: Vec<(f64, f64)> = want.iter().map(|(id, _)| place(s, *id)).collect();
    run(s, "shape.move", json!({"ids": [c], "dx": 1.0, "dy": 0.75, "page": 1}));
    for ((id, by), was) in want.iter().zip(was) {
        let now = place(s, *id);
        let way = (now.0 - was.0, now.1 - was.1);
        assert!((way.0 - by.0).abs() < 1.0e-6 && (way.1 - by.1).abs() < 1.0e-6, "{what}: shape {id} went {way:?}, want {by:?}");
    }
}

/// A container `c` of `a` and `b`, and a shape `list` that ties as a list does and names no item.
fn with_a_list() -> (Session, u32, u32, u32, u32) {
    let (mut s, a, b, c) = two_in_a_container();
    run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": "none"}));
    let list = drop_shape(&mut s, "rectangle", 4.5, 8.0);
    tie(&mut s, list, &[(2, &[])]);
    (s, a, b, c, list)
}

fn lock(s: &mut Session, id: u32, cell: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": "1"}));
}

#[test]
fn a_locked_member_that_names_a_list_that_does_not_name_it_stays_when_its_container_is_moved() {
    for (cell, want) in [("LockMoveX", (0.0, 0.75)), ("LockMoveY", (1.0, 0.0))] {
        let (mut s, a, b, c, list) = with_a_list();
        tie(&mut s, c, &[(1, &[a, b, list])]);
        tie(&mut s, list, &[(2, &[]), (4, &[c])]);
        tie(&mut s, a, &[(4, &[c]), (5, &[list])]);
        lock(&mut s, a, cell);
        moved(&mut s, cell, c, &[(c, (1.0, 0.75)), (b, (1.0, 0.75)), (list, (1.0, 0.75)), (a, want)]);
        assert_eq!(members(&mut s, c), [a, b, list], "{cell}");
        assert_eq!(check_session(&s), Ok(()), "{cell}");
    }
}

#[test]
fn a_container_that_names_a_list_that_does_not_name_it_moves_no_locked_member() {
    for (cell, want) in [("LockMoveX", (0.0, 0.75)), ("LockMoveY", (1.0, 0.0))] {
        let (mut s, a, b, c, list) = with_a_list();
        tie(&mut s, c, &[(1, &[a, b]), (5, &[list])]);
        lock(&mut s, a, cell);
        moved(&mut s, cell, c, &[(c, (1.0, 0.75)), (b, (1.0, 0.75)), (a, want)]);
        assert_eq!(members(&mut s, c), [a, b], "{cell}");
        assert_eq!(check_session(&s), Ok(()), "{cell}");
    }
}

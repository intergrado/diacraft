//! A reversed shape with a figure of its own, saved and opened again: the figure looks the same in each format, and its handles move it.

use diacraft_engine::Session;
use serde_json::json;

use super::{ID, P, block_in_frame, direction, handles, near, points, put_ends, same_box};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

fn all_near(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3)
}

/// Drops `master` with a word on it, reverses it, saves it as a drawing of the kind `ext` and opens that: the figure, its handles and the word are where they were, and the handle `row`
/// moves the figure.
fn looks_the_same_from_a_file(master: &str, row: &str, ext: &str) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, master, 5.0, 5.0);
    put_ends(&mut s, id, (2.0, 5.0), (6.0, 5.0));
    run(&mut s, "shape.set_text", json!({"id": id, "page": 1, "text": "Go"}));
    run(&mut s, ID, json!({"id": id, "page": 1}));
    let dir = Dir::new();
    let path = dir.path(&format!("reversed.{ext}"));
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    let (then, now) = (doc(&s), doc(&back));
    assert!(all_near(&points(now, id), &points(then, id)), "{master} from .{ext}: {:?} {:?}", points(now, id), points(then, id));
    let places = |d| handles(d, id).handles.iter().map(|h| h.at).collect::<Vec<P>>();
    assert!(all_near(&places(now), &places(then)), "{master} from .{ext}: the handles are at {:?}, and were at {:?}", places(now), places(then));
    assert!(near(direction(now, id), direction(then, id)), "{master} from .{ext}: the word runs {:?}", direction(now, id));
    let (block, was) = (block_in_frame(now, id), block_in_frame(then, id));
    assert!(same_box(&block, &was, 1.0e-3), "{master} from .{ext}: the word fills {block:?}, and filled {was:?}");
    let before = points(now, id);
    run(&mut back, "shape.move_control", json!({"id": id, "page": 1, "row": row, "dx": 0.1, "dy": 0.2}));
    assert!(!all_near(&points(doc(&back), id), &before), "{master} from .{ext}: the handle {row} moves the figure");
}

#[test]
fn a_reversed_tree_connector_looks_the_same_and_its_handle_works() {
    for ext in ["vsdx", "odg", "diacraft"] {
        looks_the_same_from_a_file("connectors.multi-tree-square", "B1", ext);
    }
}

#[test]
fn a_reversed_arrow_looks_the_same_and_its_handle_works() {
    for ext in ["vsdx", "odg", "diacraft"] {
        looks_the_same_from_a_file("arrows.modern", "Row_1", ext);
    }
}

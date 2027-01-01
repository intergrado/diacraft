//! A title given to a group with no name is written on the group's element, so the save needs no name for the group and refuses nothing.
//!
//! The words of the refusal for a group with no name that does hold data of its own are pinned beside the code that makes them (`odgfile/save`).

use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, rect};

/// A page of a group with no name that holds two rectangles, and a rectangle beside it.
fn drawing() -> Drawing {
    let [a, b, c] = [("A", 1.0), ("B", 4.0), ("C", 8.0)].map(|(name, x)| rect(name, (x, 1.0, 2.0, 1.0), ""));
    Drawing::new().page(&format!("<draw:g>{a}{b}</draw:g>{c}"))
}

/// **A first save, a second save, a save after another shape was moved and one after the undo of that move all pass**, and the title stays on the group's element.
#[test]
fn a_title_given_to_an_unnamed_group_is_written_and_every_save_after_it_passes() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &drawing().bytes());
    let id = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    run(&mut s, "shape.alt_text", json!({ "id": id, "title": "Pump set" }));
    let titles = || content_of(&dir.read("a.odg")).matches("<svg:title>Pump set</svg:title>").count();
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], true, "the first save");
    assert_eq!(titles(), 1);
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], false, "and again");
    let other = id_of(s.document().unwrap(), 0, "C");
    run(&mut s, "shape.move", json!({ "page": 0, "ids": [other], "dx": 0.5, "dy": 0.0 }));
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], true, "another shape moved");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], true, "the move undone");
    assert_eq!(titles(), 1);
}

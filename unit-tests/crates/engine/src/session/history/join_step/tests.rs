use std::sync::Arc;

use serde_json::json;

use crate::session::Session;
use crate::session::group::Group;

#[test]
fn inside_an_undo_group_nothing_is_joined() {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})).unwrap();
    let before = s.document_version().upgrade().unwrap();
    s.execute("shape.move", &json!({"ids": [1], "dx": 1, "dy": 0})).unwrap();
    let steps = s.history().map(|h| h.undo_len());
    let held = s.state.as_ref().unwrap().held;
    s.group = Some(Group::new(Arc::clone(&before), held));
    assert!(!s.join_newest_step(&before));
    assert_eq!(s.history().map(|h| h.undo_len()), steps);
    s.group = None;
    assert!(s.join_newest_step(&before), "out of the group it joins");
}

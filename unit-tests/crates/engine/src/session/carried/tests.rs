use serde_json::json;

use crate::Session;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("page.auto_size", &json!({"on": true})).unwrap();
    s
}

fn drop_at(s: &mut Session, x: f64) -> u64 {
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0})).unwrap()["id"].as_u64().unwrap()
}

#[test]
fn a_page_that_grew_and_shrank_at_its_left_says_how_far_it_was_carried_each_way() {
    let mut s = session();
    drop_at(&mut s, 4.0);
    let start = s.carried();
    let left = drop_at(&mut s, -2.0);
    let grown = s.carried();
    let by = grown.since(&start);
    assert!(matches!(by[..], [(1, (dx, dy))] if dx > 1.0 && dy == 0.0), "{by:?}");
    s.execute("shape.delete", &json!({"ids": [left]})).unwrap();
    let back = s.carried().since(&grown);
    assert_eq!(back, vec![(1, (-by[0].1.0, 0.0))]);
    assert!(s.carried().since(&start).is_empty(), "as far back as it went");
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(s.carried().since(&start).is_empty(), "an undo carries nothing that a view follows");
}

#[test]
fn nothing_was_carried_at_the_right_in_a_refused_command_or_in_another_document() {
    let mut s = session();
    let start = s.carried();
    let right = drop_at(&mut s, 14.0);
    s.execute("shape.delete", &json!({"ids": [right]})).unwrap();
    assert!(s.carried().since(&start).is_empty());
    let batch = json!({"commands": [
        {"command": "shape.drop", "params": {"master": "rectangle", "page": 1, "x": -2.0, "y": 4.0}},
        {"command": "shape.delete", "params": {"ids": [999]}},
    ]});
    assert!(s.execute("command.batch", &batch).is_err());
    assert!(s.carried().since(&start).is_empty(), "a batch that fails puts the figure back");
    drop_at(&mut s, -2.0);
    let first = s.carried();
    assert_eq!(first.since(&start).len(), 1);
    s.execute("file.new", &json!({})).unwrap();
    assert!(s.carried().since(&first).is_empty() && first.since(&s.carried()).is_empty(), "one document's figure says nothing of another");
}

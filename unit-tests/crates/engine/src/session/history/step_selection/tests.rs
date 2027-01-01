use serde_json::json;

use crate::session::Session;

fn drawing() -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s
}

#[test]
fn the_newest_change_is_the_newest_step_of_the_drawing_and_a_change_of_page_is_none() {
    let mut s = drawing();
    assert!(s.newest_change().is_none(), "nothing was done");
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})).unwrap();
    let dropped = s.newest_change().unwrap();
    assert_eq!(&*dropped.1, "Drop On Page");
    let page = s.execute("page.add", &json!({})).unwrap()["id"].as_u64().unwrap();
    let added = s.newest_change().unwrap();
    assert_ne!(added.0, dropped.0, "a page added is a change");
    s.note_page_shown(u32::try_from(page).unwrap(), 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Go To Page"), "the fixture: a step of the page on view");
    assert_eq!(s.newest_change().unwrap().0, added.0, "which changes nothing");
}

#[test]
fn there_is_no_newest_change_while_a_step_is_to_be_redone_and_it_is_back_after_the_redo() {
    let mut s = drawing();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})).unwrap();
    let dropped = s.newest_change().unwrap();
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(s.newest_change().is_none());
    s.execute("edit.redo", &json!({})).unwrap();
    assert_eq!(s.newest_change().unwrap(), dropped);
    s.execute("edit.undo", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4, "y": 2})).unwrap();
    assert_ne!(s.newest_change().unwrap().0, dropped.0, "a new step has a number of its own");
}

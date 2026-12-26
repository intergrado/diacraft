use serde_json::json;

use super::*;

#[test]
fn a_shapes_text_is_its_characters_without_markers() {
    let mut s = diacraft_engine::Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let id = s.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 3.0, "y": 3.0})).unwrap()["id"].as_u64().unwrap() as u32;
    assert_eq!(plain_text(s.document().unwrap(), page, id), "");
    s.execute("shape.set_text", &json!({"id": id, "text": "Start\nHere", "page": page})).unwrap();
    assert_eq!(plain_text(s.document().unwrap(), page, id), "Start\nHere");
    assert_eq!(plain_text(s.document().unwrap(), page, 999), "");
}

#[test]
fn what_a_file_cannot_carry_is_left_out_of_a_label_before_it_is_sent() {
    assert_eq!(storable("a\r\nb\u{1b}c\td\u{fffe}\u{ffff}"), "a\nbc\td");
    assert_eq!(storable("plain, \u{e9}\u{1f600}"), "plain, \u{e9}\u{1f600}");
}

use serde_json::json;

use super::*;
use crate::EngineError;
use crate::stencil::MAX_OPEN_STENCILS;

fn session() -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s
}

fn words(error: EngineError) -> String {
    match error {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg,
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

#[test]
fn a_new_stencil_has_the_next_title_and_the_next_id_and_no_unsaved_mark() {
    let mut s = session();
    let one = s.execute("stencil.new", &json!({"units": "metric"})).unwrap();
    let two = s.execute("stencil.new", &json!({})).unwrap();
    assert_eq!((one["name"].as_str(), two["name"].as_str()), (Some("Stencil1"), Some("Stencil2")));
    assert_eq!((one["id"].as_str(), two["id"].as_str()), (Some("file-1"), Some("file-2")));
    assert_eq!(one["document_id"], "stencil:file-1");
    assert_eq!(one["unsaved"], false);
    assert_eq!(one["save_type"], stencil::NEW_STENCIL_TYPE);
    assert_eq!(stencil::NEW_STENCIL_TYPE, "diacraft-stencil");
}

#[test]
fn no_more_than_the_most_stencils_are_made_and_the_words_name_the_way_out() {
    let mut s = session();
    for _ in 0..MAX_OPEN_STENCILS {
        s.execute("stencil.new", &json!({})).unwrap();
    }
    let said = words(s.execute("stencil.new", &json!({})).unwrap_err());
    assert!(said.contains("stencil.close"), "{said}");
}

#[test]
fn the_stencils_of_a_list_answer_are_marked_where_they_are_edited() {
    let mut s = session();
    s.execute("stencil.new", &json!({})).unwrap();
    let mut answer = json!({"stencils": [{"id": "basic"}, {"id": "file-1"}, {"id": "file-9"}]});
    mark_editable(&s, &mut answer);
    let list = answer["stencils"].as_array().unwrap();
    assert!(list[0].get("editable").is_none() && list[2].get("editable").is_none(), "{answer}");
    assert_eq!((list[1]["editable"].as_bool(), list[1]["unsaved"].as_bool()), (Some(true), Some(false)));
    assert_eq!(list[1]["document_id"], "stencil:file-1");
}

#[test]
fn a_stencil_that_is_not_edited_is_closed_without_a_word_about_unsaved_changes() {
    let mut s = session();
    assert!(close_editable(&mut s, "basic", false, "stencil.close").is_ok());
    assert!(close_editable(&mut s, "not an id: with spaces", false, "stencil.close").is_ok());
    s.execute("stencil.new", &json!({})).unwrap();
    assert!(close_editable(&mut s, "file-1", false, "stencil.close").is_ok());
    assert!(!s.side_is_open(&DocId::Stencil("file-1".to_owned())), "an edited stencil that holds no change leaves with its close");
}

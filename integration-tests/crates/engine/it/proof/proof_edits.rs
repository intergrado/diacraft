//! Change, Change All, Delete, Delete All, Ignore All and Add.

use diacraft_doc::{Owner, ShapeRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::proof::proof_common::*;
use crate::run;
use crate::support::native_common::Dir;
use diacraft_engine::draw::worked::Worked;

#[test]
fn change_all_corrects_every_shape_in_one_step() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat", "a teh dog"]));
    let done = run(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "the" }));
    assert_eq!((done["occurrences"].as_u64(), done["shapes"].as_u64(), done["locked"].as_u64()), (Some(2), Some(2), Some(0)), "V2");
    assert_eq!(done.get("says"), None);
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("the cat", "a the dog"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("teh cat", "a teh dog"));
    assert!(walk(&mut s, Value::Null).len() == 2);
}

#[test]
fn change_all_takes_the_case_of_what_it_replaces() {
    english();
    let (mut s, _dir) = drawing(&texts(&["Teh", "teh", "TEH"]));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["Teh", "teh"], "capitals are never a stop");
    run(&mut s, "spelling.change_all", json!({ "word": "Teh", "to": "the" }));
    assert_eq!([text_of(&s, 1, 1), text_of(&s, 1, 2), text_of(&s, 1, 3)], ["The", "the", "THE"], "RN");
}

#[test]
fn change_replaces_one_finding_and_is_refused_when_the_text_moved_under_it() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat teh"]));
    let done = run(&mut s, "spelling.change", json!({ "id": 1, "start": 8, "end": 11, "word": "teh", "to": "there" }));
    assert_eq!((done["changed"].as_bool(), done["start"].as_u64(), done["end"].as_u64()), (Some(true), Some(8), Some(13)));
    assert_eq!(text_of(&s, 1, 1), "teh cat there");
    let why = refused(&mut s, "spelling.change", json!({ "id": 1, "start": 4, "end": 7, "word": "teh", "to": "x" }));
    assert!(why.contains("changed under the word"), "{why}");
    assert_eq!(text_of(&s, 1, 1), "teh cat there");
    let same = run(&mut s, "spelling.change", json!({ "id": 1, "start": 0, "end": 3, "word": "teh", "to": "teh" }));
    assert_eq!(same["changed"], false);
    assert_eq!(s.history().unwrap().undo_len(), 1, "a change that writes nothing is no step");
}

#[test]
fn a_shape_that_shows_its_masters_text_takes_its_own_and_the_master_keeps_its() {
    english();
    let builder = VsdxBuilder::new()
        .master(MasterSpec::new(2, "Box").shapes(&shape(5, "", "teh cat")))
        .page(page(1, &[1, 2].map(|id| shape_with(id, r#" Type="Shape" Master="2""#, "")).concat()));
    let (mut s, _dir) = open(builder);
    assert_eq!(walk(&mut s, Value::Null).iter().map(|f| f.1).collect::<Vec<_>>(), [1, 2], "RN");
    run(&mut s, "spelling.change", json!({ "id": 1, "start": 0, "end": 3, "word": "teh", "to": "the" }));
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("the cat", "teh cat"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text_of(&s, 1, 1), "teh cat");
}

#[test]
fn a_field_splits_a_word_and_is_not_a_character_of_the_shape() {
    english();
    let text = r#"te<fld IX="0">h</fld> wrod"#;
    let (mut s, _dir) = drawing(&shape(1, r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="h" U="STR"/></Row></Section>"#, text));
    let found = walk(&mut s, Value::Null);
    assert_eq!(words(&found), ["te", "wrod"], "E2");
    let answer = run(&mut s, "spelling.next", json!({ "from": { "page": 1, "id": 1, "at": 2 } }));
    assert_eq!((answer["found"]["start"].as_u64(), answer["found"]["end"].as_u64()), (Some(3), Some(7)), "counted without the field: {answer}");
}

#[test]
fn delete_removes_the_second_word_and_the_space_before_it() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the the cat", "the the"]));
    let found = walk(&mut s, Value::Null);
    assert_eq!(found.len(), 2);
    let first = run(&mut s, "spelling.next", json!({}));
    assert_eq!((first["found"]["kind"].as_str(), first["found"]["suggestions"].clone()), (Some("repeated"), json!([])), "{first}");
    let done = run(&mut s, "spelling.delete", json!({ "id": 1, "start": 4, "end": 7, "word": "the" }));
    assert_eq!((done["changed"].as_bool(), done["start"].as_u64()), (Some(true), Some(3)), "V9");
    assert_eq!(text_of(&s, 1, 1), "the cat");
    let why = refused(&mut s, "spelling.delete", json!({ "id": 1, "start": 0, "end": 3, "word": "the" }));
    assert!(why.contains("not a repeated word"), "{why}");
}

#[test]
fn delete_all_removes_every_repeat_of_the_word_in_one_step() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the  the the", "a the the dog", "The The"]));
    let done = run(&mut s, "spelling.delete_all", json!({ "word": "the" }));
    assert_eq!((done["occurrences"].as_u64(), done["shapes"].as_u64()), (Some(4), Some(3)));
    assert_eq!([text_of(&s, 1, 1), text_of(&s, 1, 2), text_of(&s, 1, 3)], ["the", "a the dog", "The"]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text_of(&s, 1, 1), "the  the the");
}

#[test]
fn ignore_all_leaves_a_word_until_another_drawing_is_opened() {
    english();
    let (mut s, dir) = drawing(&texts(&["teh cat", "a teh dog"]));
    assert_eq!(walk(&mut s, Value::Null).len(), 2);
    run(&mut s, "spelling.ignore_all", json!({ "word": "Teh" }));
    assert!(walk(&mut s, Value::Null).is_empty(), "V3");
    assert_eq!(run(&mut s, "spelling.ignored", json!({}))["words"], json!(["Teh"]));
    assert_eq!(text_of(&s, 1, 1), "teh cat", "nothing is written");
    assert!(!s.is_dirty());
    run(&mut s, "file.open", json!({ "path": dir.path("a.vsdx") }));
    assert_eq!(walk(&mut s, Value::Null).len(), 2, "gone after a reopen");
    assert_eq!(run(&mut s, "spelling.ignored", json!({}))["words"], json!([]));
}

#[test]
fn a_change_of_a_shape_on_a_locked_layer_is_refused_and_change_all_leaves_it() {
    english();
    let layers = r#"<Section N="Layer"><Row IX="0"><Cell N="Name" V="L"/><Cell N="Lock" V="1"/></Row></Section>"#;
    let shapes = shape(1, r#"<Cell N="LayerMember" V="0"/>"#, "teh") + &shape(2, "", "teh");
    let (mut s, _dir) = open(VsdxBuilder::new().page(page(1, &shapes).sheet(&format!("{PAGE_SHEET}{layers}"))));
    assert_eq!(run(&mut s, "spelling.next", json!({}))["found"]["locked"], true);
    let why = refused(&mut s, "spelling.change", json!({ "id": 1, "start": 0, "end": 3, "word": "teh", "to": "the" }));
    assert!(why.contains("layer"), "{why}");
    let done = run(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "the" }));
    assert_eq!((done["occurrences"].as_u64(), done["locked"].as_u64()), (Some(1), Some(1)));
    assert_eq!(done["says"], "1 word on a locked layer was left as it is");
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("teh", "the"));
}

#[test]
fn change_all_in_one_language_leaves_the_others() {
    dictionary("en-US", ENGLISH);
    dictionary("de-DE", ENGLISH);
    let rows = |language: &str| format!(r#"<Section N="Character"><Row IX="0"><Cell N="LangID" V="{language}"/></Row></Section>"#);
    let shapes = shape(1, &rows("de-DE"), "teh") + &shape(2, &rows("en-US"), "teh");
    let (mut s, _dir) = drawing(&shapes);
    let done = run(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "the", "language": "de-DE" }));
    assert_eq!(done["occurrences"], 1);
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("the", "teh"));
    assert!(refused(&mut s, "spelling.change_all", json!({ "word": "two words", "to": "x" })).contains("one word"));
    assert!(refused(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "a\u{1}" })).contains("control"));
}

#[test]
fn every_refusal_is_in_words() {
    english();
    let mut s = Session::isolated();
    for id in ["spelling.next", "spelling.check", "spelling.change_all"] {
        assert!(refused(&mut s, id, json!({ "word": "a", "to": "b" })).len() > 3);
    }
}

#[test]
fn change_all_says_where_the_walk_goes_on_from_when_the_text_before_it_grew() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh teh teh cat", "a teh"]));
    let resume = json!({ "page": 1, "id": 1, "at": 7 });
    let until = json!({ "page": 1, "id": 2, "at": 0 });
    let done = run(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "there", "resume": resume, "until": until }));
    assert_eq!(text_of(&s, 1, 1), "there there there cat");
    assert_eq!((done["resume"]["at"].as_u64(), done["resume"]["id"].as_u64()), (Some(11), Some(1)), "after the second word: {done}");
    assert_eq!(done["until"]["at"].as_u64(), Some(0), "another shape's place does not move: {done}");
}

#[test]
fn delete_all_says_where_the_walk_goes_on_from_when_words_before_it_went() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the the cat the the dog the the"]));
    let done = run(&mut s, "spelling.delete_all", json!({ "word": "the", "resume": { "page": 1, "id": 1, "at": 19 } }));
    assert_eq!(text_of(&s, 1, 1), "the cat the dog the");
    assert_eq!(done["resume"]["at"].as_u64(), Some(11), "two repeats went before it: {done}");
}

/// The characters of each shape of page 1, back to front: the only way to read the second of two shapes that hold one `ID`.
fn page_texts(s: &Session) -> Vec<String> {
    let doc = s.document().unwrap();
    let worked = Worked::new(doc);
    let count = doc.shapes_of(Owner::Page(1)).map_or(0, |shapes| shapes.len());
    (0..u32::try_from(count).unwrap())
        .map(|at| {
            shown_parts_with(&worked, &ShapeRef::top(Owner::Page(1), at))
                .iter()
                .filter_map(|part| if let TextPart::Chars(c) = part { Some(c.to_string()) } else { None })
                .collect()
        })
        .collect()
}

/// A page with two shapes of `ID` 5, the first holding `first` and the second `second`, with their cells.
fn twins(first: (&str, &str), second: (&str, &str)) -> (Session, Dir) {
    drawing(&(shape(5, first.0, first.1) + &shape(5, second.0, second.1)))
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |history| history.undo_len())
}

#[test]
fn change_of_the_second_shape_of_an_id_changes_it_alone() {
    english();
    let (mut s, _dir) = twins(("", "good teh"), ("", "teh cat"));
    let findings = run(&mut s, "spelling.check", json!({}))["findings"].clone();
    let listed: Vec<(u64, u64, &str)> =
        findings.as_array().unwrap().iter().map(|f| (f["id"].as_u64().unwrap(), f["nth"].as_u64().unwrap(), f["word"].as_str().unwrap())).collect();
    assert_eq!(listed, [(5, 0, "good"), (5, 0, "teh"), (5, 1, "teh")], "the check tells the two apart");
    let done = run(&mut s, "spelling.change", json!({ "id": 5, "nth": 1, "start": 0, "end": 3, "word": "teh", "to": "the" }));
    assert_eq!((done["changed"].as_bool(), done["start"].as_u64(), done["end"].as_u64()), (Some(true), Some(0), Some(3)), "{done}");
    assert_eq!(page_texts(&s), ["good teh", "the cat"]);
    assert_eq!(undo_steps(&s), 1, "one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(page_texts(&s), ["good teh", "teh cat"]);
}

#[test]
fn delete_of_the_second_shape_of_an_id_deletes_in_it_alone() {
    english();
    let (mut s, _dir) = twins(("", "the the dog"), ("", "cat the the"));
    let done = run(&mut s, "spelling.delete", json!({ "id": 5, "nth": 1, "start": 8, "end": 11, "word": "the" }));
    assert_eq!((done["changed"].as_bool(), done["start"].as_u64()), (Some(true), Some(7)), "{done}");
    assert_eq!(page_texts(&s), ["the the dog", "cat the"]);
    assert_eq!(undo_steps(&s), 1, "one step");
}

#[test]
fn a_shape_past_the_last_of_an_id_is_refused_in_words() {
    english();
    let (mut s, _dir) = twins(("", "teh"), ("", "teh cat"));
    for id in ["spelling.change", "spelling.delete"] {
        let mut params = json!({ "id": 5, "nth": 2, "start": 0, "end": 3, "word": "teh" });
        if id == "spelling.change" {
            params["to"] = json!("the");
        }
        let why = refused(&mut s, id, params);
        assert!(why.contains("page 1 has no shape 5 with nth 2"), "{why}");
    }
    assert_eq!(page_texts(&s), ["teh", "teh cat"]);
    assert_eq!(undo_steps(&s), 0);
}

#[test]
fn without_nth_the_first_shape_of_an_id_is_changed() {
    english();
    let (mut s, _dir) = twins(("", "good teh"), ("", "teh cat"));
    run(&mut s, "spelling.change", json!({ "id": 5, "start": 5, "end": 8, "word": "teh", "to": "the" }));
    assert_eq!(page_texts(&s), ["good the", "teh cat"]);
}

#[test]
fn the_text_lock_of_the_shape_named_by_nth_is_the_one_that_counts() {
    english();
    let locked = r#"<Cell N="LockTextEdit" V="1"/>"#;
    let change = json!({ "id": 5, "nth": 1, "start": 0, "end": 3, "word": "teh", "to": "the" });
    let (mut s, _dir) = twins((locked, "teh dog"), ("", "teh cat"));
    run(&mut s, "spelling.change", change.clone());
    assert_eq!(page_texts(&s), ["teh dog", "the cat"], "the first shape's lock is not the second's");
    let (mut s, _dir) = twins(("", "teh dog"), (locked, "teh cat"));
    let why = refused(&mut s, "spelling.change", change);
    assert!(why.contains("LockTextEdit"), "{why}");
    assert_eq!(page_texts(&s), ["teh dog", "teh cat"]);
}

#[test]
fn the_layer_lock_of_the_shape_named_by_nth_is_the_one_that_counts() {
    english();
    let layers = r#"<Section N="Layer"><Row IX="0"><Cell N="Name" V="L"/><Cell N="Lock" V="1"/></Row></Section>"#;
    let locked = r#"<Cell N="LayerMember" V="0"/>"#;
    let open_twins = |first: &str, second: &str| {
        let shapes = shape(5, first, "teh dog") + &shape(5, second, "teh cat");
        open(VsdxBuilder::new().page(page(1, &shapes).sheet(&format!("{PAGE_SHEET}{layers}"))))
    };
    let change = json!({ "id": 5, "nth": 1, "start": 0, "end": 3, "word": "teh", "to": "the" });
    let (mut s, _dir) = open_twins(locked, "");
    run(&mut s, "spelling.change", change.clone());
    assert_eq!(page_texts(&s), ["teh dog", "the cat"], "the first shape's layer is not the second's");
    let (mut s, _dir) = open_twins("", locked);
    let why = refused(&mut s, "spelling.change", change);
    assert!(why.contains("locked layer") || why.contains("which is locked"), "{why}");
    assert_eq!(page_texts(&s), ["teh dog", "teh cat"], "a shape on a locked layer is not written");
}

#[test]
fn a_check_of_no_findings_is_refused_and_one_at_a_time_it_ends() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat teh", "the cat", "wrod", "the dog"]));
    let why = refused(&mut s, "spelling.check", json!({ "max": 0 }));
    assert!(why.contains("`max` must be a whole number from 1 to 10000"), "{why}");
    let whole = run(&mut s, "spelling.check", json!({ "suggestions": 0 }))["findings"].clone();
    let all = whole.as_array().unwrap();
    assert_eq!(all.len(), 3);
    let (mut from, mut found, mut calls) = (Value::Null, Vec::new(), 0);
    loop {
        calls += 1;
        assert!(calls <= all.len() + 1, "the calls do not end: {found:?}");
        let answer = run(&mut s, "spelling.check", json!({ "max": 1, "from": from, "suggestions": 0 }));
        found.extend(answer["findings"].as_array().unwrap().iter().cloned());
        if answer["more"] == json!(false) {
            break;
        }
        from = answer["resume"].clone();
    }
    assert_eq!(calls, all.len() + 1);
    assert_eq!(&found, all);
}

//! Replace and a shape whose text is locked (`LockTextEdit`): the matches in that text are left and counted,
//! those in the shape's other places are replaced, and Find still lists all of them.

use diacraft_doc::{CellAddr, Lookup, Owner, RowKey, TextPart};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::protect::move_lock::lock;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run, snapshot};

/// The words a locked text gives for a match left in it.
const LEFT: &str = "its shape's text is locked (its LockTextEdit cell is on), and a locked text is not edited until the lock is taken off";

/// Three rectangles that read `Quillet`, the middle one with its text locked in the Protection dialog's way. → their `ID`s, the locked one in the middle.
fn three_quillets(s: &mut Session) -> [u32; 3] {
    let ids = [1.0, 4.0, 7.0].map(|y| drop_shape(s, "rectangle", 2.0, y));
    for id in ids {
        run(s, "shape.set_text", json!({"id": id, "text": "Quillet"}));
    }
    run(s, "shape.protect", json!({"ids": [ids[1]], "locks": {"text_edit": true}}));
    ids
}

/// The parts of the text the shape holds: every byte of it.
fn parts(s: &Session, id: u32) -> Vec<TextPart> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().text.as_ref().map_or_else(Vec::new, |text| text.parts.clone())
}

fn chars(s: &Session, id: u32) -> String {
    diacraft_engine::draw::text_view(doc(s), 1, id).unwrap().chars
}

/// The `Value` of the row `name` of `section` of the shape, as it is saved.
fn value_of(s: &Session, id: u32, section: &str, name: &str) -> String {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    match shape.sheet.lookup(&CellAddr::in_row(section, None, RowKey::name(name), "Value")) {
        Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text().to_owned()).unwrap_or_default(),
        other => panic!("shape {id} {section}.{name}: {other:?}"),
    }
}

/// The counts of an answer: what was replaced, what was left in all, and of that how much for a locked layer and for a locked text.
fn counts(done: &Value) -> [Option<u64>; 4] {
    ["replaced", "skipped_total", "locked", "text_locked"].map(|key| done[key].as_u64())
}

fn why_and_id(done: &Value) -> Vec<(u64, &str)> {
    done["skipped"].as_array().unwrap().iter().map(|m| (m["id"].as_u64().unwrap(), m["why"].as_str().unwrap())).collect()
}

#[test]
fn replace_all_leaves_the_text_of_a_shape_whose_text_is_locked_and_counts_its_match() {
    let mut s = blank_session();
    let [first, locked, third] = three_quillets(&mut s);
    let before = parts(&s, locked);
    let steps = snapshot(&s).undo_steps;
    let done = run(&mut s, "edit.replace", json!({"what": "Quillet", "with": "Finch"}));
    assert_eq!(counts(&done), [Some(2), Some(1), Some(0), Some(1)], "{done}");
    assert_eq!(why_and_id(&done), [(u64::from(locked), LEFT)], "{done}");
    assert_eq!(done["shapes"], 2, "{done}");
    assert_eq!((chars(&s, first), chars(&s, third)), ("Finch".to_owned(), "Finch".to_owned()));
    assert_eq!(parts(&s, locked), before, "the locked text is the same to the byte");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((chars(&s, first), chars(&s, third)), ("Quillet".to_owned(), "Quillet".to_owned()));
}

#[test]
fn the_lock_is_of_the_text_only_and_the_shape_data_names_and_user_cells_of_the_shape_are_replaced() {
    let mut s = blank_session();
    let [_, locked, _] = three_quillets(&mut s);
    run(&mut s, "shapedata.define", json!({"id": locked, "fields": [{"label": "Note", "value": "Quillet"}]}));
    run(&mut s, "shape.rename", json!({"id": locked, "name": "Quillet box"}));
    run(&mut s, "sheet.add_section", json!({"id": locked, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": locked, "section": "User", "name": "Tag"}));
    run(&mut s, "sheet.set_cell", json!({"id": locked, "cell": "User.Tag", "formula": "\"Quillet\""}));
    let before = parts(&s, locked);
    let looks = json!({"what": "Quillet", "with": "Finch", "in": ["text", "shape_name", "shape_data", "user_cell"]});
    let done = run(&mut s, "edit.replace", looks);
    // Two shapes' texts, and the locked shape's name, Shape Data value and user cell.
    assert_eq!(counts(&done), [Some(5), Some(1), Some(0), Some(1)], "{done}");
    assert_eq!(done["skipped"][0]["place"], "text", "{done}");
    assert_eq!(value_of(&s, locked, "Property", "Note"), "Finch");
    assert_eq!(value_of(&s, locked, "User", "Tag"), "Finch");
    let name = doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), locked).unwrap()).unwrap().name.clone();
    assert_eq!(name.as_deref(), Some("Finch box"));
    assert_eq!(parts(&s, locked), before);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn replacing_one_match_of_a_locked_text_is_refused_in_the_words_of_the_lock_and_the_search_goes_on() {
    let mut s = blank_session();
    let [_, locked, third] = three_quillets(&mut s);
    // Find shows the match as it did before.
    let found = run(&mut s, "edit.find", json!({"what": "Quillet"}));
    let ids: Vec<u64> = found["matches"].as_array().unwrap().iter().map(|m| m["id"].as_u64().unwrap()).collect();
    assert_eq!(ids.len(), 3, "{found}");
    let at = found["matches"].as_array().unwrap().iter().find(|m| m["id"] == locked).unwrap().clone();
    let before = snapshot(&s);
    let refused = s.execute("edit.replace", &json!({"what": "Quillet", "with": "Finch", "at": at})).unwrap_err().to_string();
    let words = format!("the text of shape {locked} is locked (its LockTextEdit cell is on)");
    assert!(refused.contains(&words), "{refused}");
    assert_eq!(snapshot(&s), before, "nothing changed, and no undo step");
    let after = json!({"page": 1, "id": locked, "place": "text", "offset": at["end"]});
    let next = run(&mut s, "edit.find", json!({"what": "Quillet", "after": after, "limit": 1}));
    assert_eq!(next["matches"][0]["id"], third, "{next}");
}

#[test]
fn a_replace_all_that_only_locked_texts_would_take_is_refused_and_changes_nothing() {
    let mut s = blank_session();
    let ids = three_quillets(&mut s);
    run(&mut s, "shape.protect", json!({"ids": ids, "locks": {"text_edit": true}}));
    let before = snapshot(&s);
    let refused = s.execute("edit.replace", &json!({"what": "Quillet", "with": "Finch"})).unwrap_err().to_string();
    let words = "3 matches are in shapes whose text is locked, so nothing was replaced: take the text lock off first";
    assert!(refused.contains(words), "{refused}");
    assert_eq!(snapshot(&s), before, "nothing changed, and no undo step");
}

#[test]
fn a_locked_layer_and_a_locked_text_together_are_counted_apart_and_refuse_as_one() {
    let mut s = blank_session();
    let [first, locked, third] = three_quillets(&mut s);
    run(&mut s, "layer.add", json!({"page": 1, "name": "Frozen"}));
    // The locked text is on the locked layer too: the shape is left for its layer, once.
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [first, locked], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"page": 1, "layer": "Frozen", "lock": true}));
    let done = run(&mut s, "edit.replace", json!({"what": "Quillet", "with": "Finch"}));
    assert_eq!(counts(&done), [Some(1), Some(2), Some(2), Some(0)], "{done}");
    assert_eq!(chars(&s, third), "Finch");
    run(&mut s, "shape.protect", json!({"ids": [third], "locks": {"text_edit": true}}));
    let before = snapshot(&s);
    let refused = s.execute("edit.replace", &json!({"what": "Quillet", "with": "Sparrow"})).unwrap_err().to_string();
    assert!(refused.contains("2 matches are in shapes on a locked layer"), "{refused}");
    let both = "3 matches are in shapes on a locked layer or with a locked text, so nothing was replaced: unlock them first";
    let refused = s.execute("edit.replace", &json!({"what": "i", "with": "a"})).unwrap_err().to_string();
    assert!(refused.contains(both), "{refused}");
    assert_eq!(snapshot(&s), before, "nothing changed, and no undo step");
}

#[test]
fn a_member_of_a_group_is_judged_by_its_own_lock_and_a_formula_that_works_out_to_1_locks_it() {
    let mut s = blank_session();
    let [first, second] = [1.0, 4.0].map(|y| drop_shape(&mut s, "rectangle", 2.0, y));
    for id in [first, second] {
        run(&mut s, "shape.set_text", json!({"id": id, "text": "Quillet"}));
    }
    lock(&mut s, first, "LockTextEdit", "IF(Width>0,1,0)");
    run(&mut s, "shape.group", json!({"page": 1, "ids": [first, second]}));
    let done = run(&mut s, "edit.replace", json!({"what": "Quillet", "with": "Finch"}));
    assert_eq!(counts(&done), [Some(1), Some(1), Some(0), Some(1)], "{done}");
    assert_eq!(why_and_id(&done), [(u64::from(first), LEFT)], "{done}");
    assert_eq!((chars(&s, first), chars(&s, second)), ("Quillet".to_owned(), "Finch".to_owned()));
    assert_eq!(check_session(&s), Ok(()));
}

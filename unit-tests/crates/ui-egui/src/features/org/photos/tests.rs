//! The words of the status bar after Multiple Pictures.

use serde_json::{Value, json};

use super::pictures_words;

/// An answer with `given` pictures put on, the people of `without` having none and `passed` in the list of what was passed over.
fn answer(given: u64, without: &[&str], passed: &Value) -> Value {
    let count = passed.as_array().map_or(0, Vec::len);
    let positions = passed.as_array().map_or(0, |all| all.iter().filter(|one| one.get("id").is_some()).count());
    let files = count.saturating_sub(positions);
    json!({
        "given": given,
        "without_picture": {"count": without.len(), "first": without},
        "passed_over": {"count": count, "files": files, "positions": positions, "first": passed},
    })
}

#[test]
fn one_person_and_many_people() {
    assert_eq!(pictures_words(&answer(1, &[], &json!([]))), "1 person got a picture.");
    assert_eq!(pictures_words(&answer(12, &[], &json!([]))), "12 people got a picture.");
}

#[test]
fn at_most_three_of_those_without_a_picture_are_named() {
    let said = pictures_words(&answer(12, &["Ana Silva", "Rui Costa", "Eva Lima"], &json!([])));
    assert_eq!(said, "12 people got a picture. No picture for 3: Ana Silva, Rui Costa, Eva Lima.");
    let said = pictures_words(&answer(2, &["A", "B", "C", "D", "E"], &json!([])));
    assert_eq!(said, "2 people got a picture. No picture for 5: A, B, C and 2 more.");
}

#[test]
fn a_name_that_holds_a_mark_is_said_as_it_is() {
    let said = pictures_words(&answer(1, &["{n} {m}"], &json!([])));
    assert_eq!(said, "1 person got a picture. No picture for 1: {n} {m}.");
}

#[test]
fn a_folder_with_no_file_of_a_person_says_so() {
    let said = pictures_words(&answer(0, &["Ana Silva"], &json!([])));
    assert_eq!(said, "No file in this folder has the name of a person of this chart.");
}

#[test]
fn files_that_were_passed_over_are_counted_and_positions_that_refused_are_not() {
    let one = json!([{"file": "Eva Lima.png", "why": "not a picture"}]);
    assert_eq!(pictures_words(&answer(3, &["Eva Lima"], &one)), "3 people got a picture. No picture for 1: Eva Lima. 1 file could not be read.");
    let two = json!([{"file": "a.png", "why": "x"}, {"file": "b.png", "why": "x"}, {"id": 4, "why": "locked"}]);
    assert_eq!(pictures_words(&answer(0, &["Ana Silva"], &two)), "No picture for 1: Ana Silva. 2 files could not be read.");
}

#[test]
fn many_positions_passed_over_are_not_counted_as_files() {
    let first: Vec<Value> = (1..=50).map(|id| json!({"id": id, "why": "locked"})).collect();
    let answer = json!({
        "given": 0,
        "without_picture": {"count": 80, "first": ["A", "B", "C"]},
        "passed_over": {"count": 80, "files": 0, "positions": 80, "first": first},
    });
    assert_eq!(pictures_words(&answer), "No picture for 80: A, B, C and 77 more.");
}

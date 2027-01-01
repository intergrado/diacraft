//! One exception list as the Exceptions window holds it: DiaCraft's own entries and the person's.

use serde_json::json;

use super::ExceptionList;

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

/// The First Letter list with two entries of DiaCraft's and one of the person's.
fn first_letter() -> ExceptionList {
    ExceptionList::new(&words(&["vs.", "Zq.", "e.g."]), words(&["Zq."]), true)
}

#[test]
fn diacrafts_own_entries_stay_and_the_persons_go() {
    let mut list = first_letter();
    assert_eq!(list.shown(), ["Zq.", "e.g.", "vs."]);
    assert!(!list.is_own("e.g."));
    assert!(!list.delete("e.g."));
    assert!(list.is_own("Zq."));
    assert!(list.delete("Zq."));
    assert_eq!(list.shown(), ["e.g.", "vs."]);
}

#[test]
fn a_word_on_the_list_is_not_added_again() {
    let list = first_letter();
    assert!(!list.can_add("E.G."), "abbreviations are compared in small letters");
    assert!(!list.can_add("zq."));
    let caps = ExceptionList::new(&words(&["IDs"]), Vec::new(), false);
    assert!(!caps.can_add("IDs"));
    assert!(caps.can_add("Ids"), "INitial CAps words are told apart by their letters");
}

#[test]
fn add_takes_one_word_of_at_most_64_characters() {
    let mut list = first_letter();
    let long = "a".repeat(65);
    for word in ["", "two words", "tab\t.", long.as_str()] {
        assert!(!list.can_add(word), "{word:?}");
        assert!(!list.add(word));
    }
    assert!(list.add(&"a".repeat(64)));
}

#[test]
fn a_list_takes_at_most_1000_words_of_your_own() {
    let own: Vec<String> = (0..1000).map(|n| format!("w{n:04}")).collect();
    let list = ExceptionList::new(&own, own.clone(), false);
    assert!(!list.can_add("one-more"));
}

#[test]
fn ok_sends_the_words_taken_out_and_then_those_put_in() {
    let mut list = first_letter();
    assert!(list.delete("Zq."));
    assert!(list.add("zq."));
    assert!(list.add("cf."));
    let send = |key: &str, word: &str| ("autocorrect.exceptions", json!({"list": "first_letter", key: word}));
    assert_eq!(list.changes("first_letter"), [send("remove", "Zq."), send("add", "zq."), send("add", "cf.")]);
}

#[test]
fn a_word_taken_out_and_put_back_is_no_change() {
    let mut list = first_letter();
    assert!(list.delete("Zq."));
    assert!(list.add("Zq."));
    assert!(list.changes("first_letter").is_empty());
}

//! The replacement list of one language as the window holds it.

use serde_json::json;

use super::Pairs;

fn row(typed: &str, replacement: &str) -> (String, String) {
    (typed.to_owned(), replacement.to_owned())
}

/// Two rows, given out of order.
fn pairs() -> Pairs {
    Pairs::new(vec![row("teh", "the"), row("adn", "and")], None)
}

#[test]
fn the_rows_stand_in_the_order_of_the_typed_text() {
    let mut list = pairs();
    assert_eq!(list.rows(), [row("adn", "and"), row("teh", "the")]);
    assert_eq!(list.add("b4", "before"), Some(1));
    assert_eq!(list.add("teh", "then"), Some(2), "the row of that typed text is replaced");
    assert_eq!(list.rows(), [row("adn", "and"), row("b4", "before"), row("teh", "then")]);
    assert_eq!(list.add("Teh", "The"), Some(0), "typed texts are told apart letter for letter");
}

#[test]
fn add_takes_only_a_row_the_list_can_hold() {
    let mut list = pairs();
    let (long_typed, long) = ("a".repeat(65), "x".repeat(1025));
    for (typed, replacement) in [("", "x"), ("  ", "x"), ("a", ""), (long_typed.as_str(), "x"), ("a", long.as_str()), ("a\rb", "x"), ("teh", "the")] {
        assert!(!list.can_add(typed, replacement), "{typed:?} {replacement:?}");
        assert_eq!(list.add(typed, replacement), None);
    }
    assert!(list.add(&"a".repeat(64), &"x".repeat(1024)).is_some());
}

#[test]
fn a_full_list_takes_a_new_replacement_but_no_new_row() {
    let rows = (0..10_000).map(|n| row(&format!("w{n:05}"), "x")).collect();
    let mut list = Pairs::new(rows, None);
    assert!(!list.can_add("new", "x"));
    assert!(list.can_add("w00001", "y"));
    assert!(list.delete("w00001"));
    assert!(list.can_add("new", "x"));
}

#[test]
fn a_list_that_cannot_be_read_takes_no_change() {
    let mut list = Pairs::new(vec![row("teh", "the")], Some("line 1".to_owned()));
    assert_eq!(list.problem(), Some("line 1"));
    assert!(!list.can_add("a", "b"));
    assert!(!list.delete("teh"));
    assert!(list.changes("en").is_empty());
}

#[test]
fn ok_sends_the_rows_taken_out_and_then_those_put_in() {
    let mut list = pairs();
    assert!(list.delete("adn"));
    list.add("teh", "then");
    list.add("zz", "sleep");
    let set = |typed: &str, replacement: &str| ("autocorrect.set_entry", json!({"language": "de", "typed": typed, "replacement": replacement}));
    assert_eq!(list.changes("de"), [("autocorrect.remove_entry", json!({"language": "de", "typed": "adn"})), set("teh", "then"), set("zz", "sleep")]);
}

#[test]
fn a_row_taken_out_and_put_back_is_no_change() {
    let mut list = pairs();
    assert!(list.delete("teh"));
    assert!(!list.delete("teh"), "it is gone");
    list.add("teh", "the");
    assert!(list.changes("en").is_empty());
}

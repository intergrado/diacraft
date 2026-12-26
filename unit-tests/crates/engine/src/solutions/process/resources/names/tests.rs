use super::*;

#[test]
fn a_name_has_1_to_100_characters_without_the_blanks_at_its_ends() {
    assert_eq!(judged("  Case Clerk\u{a0} "), Ok("Case Clerk"));
    assert_eq!(judged(&"é".repeat(100)).map(|name| name.chars().count()), Ok(100));
    assert_eq!(judged(&"é".repeat(101)), Err(NameFault::Long));
    assert_eq!((judged(""), judged(" \t ")), (Err(NameFault::Empty), Err(NameFault::Empty)));
}

#[test]
fn a_name_holds_no_semicolon_and_no_control_character() {
    assert_eq!(judged("A;B"), Err(NameFault::Semicolon));
    for text in ["A\nB", "A\tB", "A\rB", "A\u{0}B", "A\u{85}B", "A\u{2028}B"] {
        assert_eq!(judged(text), Err(NameFault::Control), "{text:?}");
    }
}

#[test]
fn two_names_that_differ_in_letter_case_alone_are_one() {
    assert_eq!(key("ÉTUDE Clerk"), key(" étude clerk "));
    assert_ne!(key("Clerk"), key("Clerks"));
}

#[test]
fn a_value_is_read_without_the_blanks_beside_a_semicolon_and_without_what_is_empty() {
    assert_eq!(split(" Clerk ; ;Case Clerk;; ").collect::<Vec<_>>(), ["Clerk", "Case Clerk"]);
    assert_eq!(split("").count(), 0);
}

#[test]
fn a_value_holds_a_name_once_and_reads_as_what_it_was_made_of() {
    let value = joined(["Clerk", "Finance", "clerk"]);
    assert_eq!(value, "Clerk;Finance");
    assert_eq!(split(&value).collect::<Vec<_>>(), ["Clerk", "Finance"]);
    assert_eq!(joined([]), "");
}

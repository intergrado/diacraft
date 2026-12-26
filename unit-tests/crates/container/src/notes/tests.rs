use super::{CASE_CHARS, CASES_KEPT, Classes, Notes};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Two;

impl Classes for Two {
    const ALL: &'static [&'static str] = &["zeta", "alpha", "long"];
    const INVALID: &'static str = "alpha";

    fn case_chars(class: &str) -> usize {
        if class == "long" { 90 } else { CASE_CHARS }
    }
}

#[test]
fn a_class_counts_every_time_and_keeps_the_first_cases_once_each() {
    let mut notes = Notes::<Two>::default();
    for case in ["a", "b", "a", "", "c", "d", "e", "f"] {
        notes.add("zeta", case);
    }
    let noted = notes.get("zeta").unwrap();
    assert_eq!((noted.count, noted.cases.len()), (8, CASES_KEPT));
    assert_eq!(noted.cases, ["a", "b", "c", "d", "e"]);
    notes.count("alpha", 0);
    assert!(notes.get("alpha").is_none(), "nothing happened");
}

#[test]
fn a_class_whose_only_one_is_taken_back_did_not_apply() {
    let mut notes = Notes::<Two>::default();
    notes.take_back("zeta");
    notes.count("zeta", 2);
    notes.take_back("zeta");
    assert_eq!(notes.get("zeta").map(|noted| noted.count), Some(1));
    notes.take_back("zeta");
    assert_eq!((notes.get("zeta"), notes.iter().count()), (None, 0));
}

#[test]
fn a_case_is_cut_at_sixty_characters_whichever_part_is_long() {
    let long = "\u{e9}".repeat(1_000);
    for (attribute, value) in [("width", long.as_str()), (long.as_str(), "1")] {
        let mut notes = Notes::<Two>::default();
        notes.invalid(attribute, value);
        assert_eq!(notes.get("alpha").unwrap().cases[0].chars().count(), 60);
    }
}

#[test]
fn a_class_may_have_longer_cases_than_the_others() {
    let mut notes = Notes::<Two>::default();
    let long = "\u{e9}".repeat(1_000);
    for (class, most) in [("long", 90), ("zeta", CASE_CHARS)] {
        notes.add(class, &long);
        assert_eq!(notes.get(class).unwrap().cases[0].chars().count(), most, "{class}");
    }
}

#[test]
fn the_classes_come_in_the_order_the_reader_gives_them() {
    let mut notes = Notes::<Two>::default();
    notes.count("alpha", 1);
    notes.count("zeta", 2);
    assert_eq!(notes.iter().map(|(name, noted)| (name, noted.count)).collect::<Vec<_>>(), [("zeta", 2), ("alpha", 1)]);
}

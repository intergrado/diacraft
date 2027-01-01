use diacraft_proof::autocorrect::Replacements;

use super::*;

fn store(lists: &[(&str, &str)], unread: &[(&str, &str)]) -> AutoCorrectStore {
    let mut store = AutoCorrectStore::default();
    let owned = |pairs: &[(&str, &str)]| pairs.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect::<Vec<_>>();
    let lists = lists.iter().map(|(language, bytes)| ((*language).to_owned(), bytes.as_bytes().to_vec())).collect();
    store.set_up(AutoCorrectSetup { lists, unread: owned(unread), ..AutoCorrectSetup::default() });
    store
}

#[test]
fn a_language_with_no_file_has_the_list_diacraft_carries() {
    let mut store = store(&[], &[]);
    let english = store.list("en");
    assert_eq!((*english.list).clone(), Replacements::default_for("en"));
    assert!(english.problem.is_none());
    assert!(store.list("it").list.is_empty());
}

#[test]
fn a_file_stands_in_the_place_of_the_list_diacraft_carries() {
    let listed = store(&[("en", "zz\tz\n")], &[]).list("en");
    assert_eq!(listed.list.rows().collect::<Vec<_>>(), [("zz", "z")]);
}

#[test]
fn a_file_that_cannot_be_read_gives_the_carried_list_and_says_why() {
    for mut store in [store(&[("en", "a row with no tab\n")], &[]), store(&[], &[("en", "permission denied")])] {
        let listed = store.list("en");
        assert_eq!((*listed.list).clone(), Replacements::default_for("en"));
        assert!(listed.problem.is_some());
    }
}

#[test]
fn new_settings_are_read_again() {
    let mut store = store(&[("en", "a\tb\n")], &[]);
    assert_eq!(store.list("en").list.get("a"), Some("b"));
    store.set_up(AutoCorrectSetup { lists: vec![("en".to_owned(), b"a\tc\n".to_vec())], ..AutoCorrectSetup::default() });
    assert_eq!(store.list("en").list.get("a"), Some("c"));
}

#[test]
fn a_list_is_counted_once_whether_it_can_be_read_or_not() {
    let store = store(&[("de", "a\tb\n")], &[("de", "why"), ("fr", "why")]);
    assert_eq!(store.file_count(), 2);
    assert!(store.has_file("fr"));
    assert!(!store.has_file("it"));
}

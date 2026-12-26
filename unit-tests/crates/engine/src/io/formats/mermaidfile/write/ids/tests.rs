//! The ids: a name that a person or a text gave, or `n` and the number of the shape.

use super::Ids;

#[test]
fn a_given_plain_name_is_the_id_and_the_second_of_one_name_is_its_number() {
    let mut ids = Ids::default();
    assert_eq!(ids.take(Some("Start"), Some("Process"), 1), "Start");
    // The first on the page keeps the name.
    assert_eq!(ids.take(Some("Start"), Some("Process"), 2), "n2");
    assert_eq!(ids.take(Some("start"), Some("Process"), 3), "start");
}

#[test]
fn a_name_from_the_master_or_one_that_is_not_plain_gives_the_number() {
    let mut ids = Ids::default();
    let names = [
        None,
        Some("Process"),
        Some("Process.7"),
        Some("Sheet.3"),
        Some("end"),
        Some("Style"),
        Some("n5"),
        Some("7up"),
        Some("two words"),
        Some("restyled"),
        Some("classDefs"),
        Some("é"),
    ];
    for (i, name) in (1u32..).zip(names) {
        assert_eq!(ids.take(name, Some("Process"), i), format!("n{i}"), "{name:?}");
    }
}

#[test]
fn a_shape_of_no_master_keeps_any_plain_name() {
    let mut ids = Ids::default();
    assert_eq!(ids.take(Some("Process"), None, 4), "Process");
    assert_eq!(ids.take(Some(&"a".repeat(65)), None, 5), "n5");
}

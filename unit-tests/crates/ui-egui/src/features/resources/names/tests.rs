use serde_json::json;

use super::*;

#[test]
fn the_answer_of_the_engine_gives_the_rows_and_the_names_the_list_lacks() {
    let catalogue = Catalogue::of(&json!({
        "resources": [{"resource": 3, "name": "Clerk", "kind": "entity", "used": 2}],
        "unlisted": [{"name": "Auditor"}],
    }));
    let one = catalogue.find(3).unwrap();
    assert_eq!((one.name.as_str(), one.kind.as_str(), one.used), ("Clerk", "entity", 2));
    assert_eq!(catalogue.place_of(3), Some(0));
    assert_eq!(catalogue.unlisted, ["Auditor"]);
    assert!(catalogue.holds("clerk"));
    assert!(!catalogue.holds("Auditor"));
}

#[test]
fn a_value_of_a_row_parts_its_names_and_is_shown_parted() {
    let names = names_of_value("Clerk; Finance;;");
    assert_eq!(names, ["Clerk", "Finance"]);
    assert_eq!(parted(&names), "Clerk; Finance");
    assert_eq!(parted(&names_of_value("")), "");
}

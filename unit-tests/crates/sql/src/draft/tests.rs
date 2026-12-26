//! How a statement finds a table.

use super::*;

fn path(schema: Option<&str>, name: &str) -> Path {
    let part = |text: &str| Name { text: text.trim_matches('"').to_owned(), quoted: text.starts_with('"'), cut: false };
    Path { database: None, schema: schema.map(part), name: part(name) }
}

fn draft(paths: &[(Option<&str>, &str)]) -> Draft {
    let mut draft = Draft::default();
    for (schema, name) in paths {
        draft.add(Table { path: path(*schema, name), ..Table::default() });
    }
    draft
}

#[test]
fn a_table_is_found_in_its_schema_then_among_those_with_none_then_alone() {
    let draft = draft(&[(Some("s"), "a"), (Some("t"), "a"), (None, "b"), (Some("t"), "b"), (Some("t"), "c")]);
    let find = |schema, name| draft.find(&path(schema, name));
    assert_eq!((find(Some("t"), "a"), find(None, "a")), (Some(1), None), "two schemas have it");
    assert_eq!((find(None, "b"), find(Some("t"), "b"), find(Some("s"), "b")), (Some(2), Some(3), Some(2)));
    assert_eq!((find(None, "C"), find(Some("s"), "c")), (Some(4), None));
}

#[test]
fn a_definition_is_the_same_when_each_of_its_parts_is() {
    let draft = draft(&[(Some("\"S\""), "a"), (None, "\"B\"")]);
    let defined = |schema, name| draft.defined(&path(schema, name));
    assert_eq!((defined(Some("\"S\""), "A"), defined(Some("S"), "A"), defined(Some("s"), "a")), (Some(0), Some(0), None));
    assert_eq!((defined(None, "B"), defined(None, "b"), defined(None, "a")), (Some(1), None, None));
}

#[test]
fn a_table_that_is_forgotten_is_found_no_more_and_can_be_made_again() {
    let mut draft = draft(&[(None, "a"), (Some("s"), "a")]);
    draft.forget(0);
    assert_eq!((draft.find(&path(None, "a")), draft.defined(&path(None, "a"))), (Some(1), None));
    assert!(draft.tables[0].dropped);
    assert_eq!(draft.add(Table { path: path(None, "A"), ..Table::default() }), 2);
    assert_eq!((draft.find(&path(None, "a")), draft.defined(&path(None, "a"))), (Some(2), Some(2)));
}

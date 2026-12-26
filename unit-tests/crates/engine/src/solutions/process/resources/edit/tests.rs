use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Owner, ShapeRef, SheetRef, Value};
use proptest::prelude::*;

use super::super::fixtures::{drawing, rows_of, three_tasks, with_rows};
use super::super::role::Role;
use super::super::roles::Roles;
use super::*;
use crate::draw::Reader;

/// The value of `role` on the shape at `path` of the page `page`.
fn value(doc: &Document, page: u32, path: &[u32], role: Role) -> Option<String> {
    let at = ShapeRef { owner: Owner::Page(page), path: path.to_vec() };
    Roles::read(&Reader::new(doc), &SheetRef::Shape(at)).value(role).map(str::to_owned)
}

/// The refusal in words of an edit that must leave `doc` out of the matter: the caller drops the copy it edited.
fn refused<T>(result: Result<T, Problem>) -> String {
    result.err().map(|problem| problem.message).unwrap_or_default()
}

#[test]
fn a_rename_reaches_background_pages_and_members_of_groups_and_no_other_shape() {
    let mut doc = three_tasks();
    assert_eq!(set(&mut doc, 1, Some("Case Clerk"), None), Ok(Some(3)));
    assert_eq!(value(&doc, 0, &[0], Role::Responsible).as_deref(), Some("Case Clerk"));
    assert_eq!(value(&doc, 0, &[0], Role::Consulted).as_deref(), Some("Boss"));
    assert_eq!(value(&doc, 0, &[1, 0], Role::Informed).as_deref(), Some("Finance;Case Clerk"));
    assert_eq!(value(&doc, 4, &[0], Role::Accountable).as_deref(), Some("Case Clerk"));
    assert_eq!(value(&doc, 0, &[2], Role::Consulted).as_deref(), Some("Clerk"), "a shape that is no activity");
    // A rename makes no row.
    assert_eq!(value(&doc, 4, &[0], Role::Informed), None);
}

#[test]
fn a_change_of_kind_or_of_nothing_writes_no_activity() {
    let mut doc = three_tasks();
    assert_eq!(set(&mut doc, 1, Some(" Clerk "), Some(Kind::Role)), Ok(None));
    assert_eq!(set(&mut doc, 1, None, Some(Kind::Entity)), Ok(Some(0)));
    assert_eq!(List::read(&doc).items.first().map(|resource| resource.kind), Some(Kind::Entity));
    assert_eq!(refused(set(&mut doc, 9, None, Some(Kind::Role))), "The drawing has no resource with the number 9.");
}

#[test]
fn a_delete_of_a_resource_in_use_says_how_many_name_it() {
    let doc = three_tasks();
    assert_eq!(refused(delete(&mut doc.clone(), 1, false)), "Clerk is named by 3 activities. Remove it from them too?");
    assert_eq!(refused(delete(&mut doc.clone(), 2, false)), "Finance is named by 1 activity. Remove it from that activity too?");
    let mut cleared = doc.clone();
    assert_eq!(delete(&mut cleared, 1, true), Ok((3, 0)));
    assert_eq!(value(&cleared, 0, &[0], Role::Responsible).as_deref(), Some(""));
    assert_eq!(value(&cleared, 0, &[1, 0], Role::Informed).as_deref(), Some("Finance"));
    assert_eq!(List::read(&cleared).items.iter().map(|resource| resource.number).collect::<Vec<_>>(), [2]);
}

#[test]
fn a_delete_takes_every_row_of_the_resource_and_no_row_that_is_left_out() {
    let rows = [
        ("BpmnResources", "Clerk;Finance"),
        ("BpmnResource_1", "Clerk"),
        ("BpmnResource_2", "Finance"),
        ("BpmnResource_2_Kind", "Entity"),
        ("BpmnResource_2_Settings", "k2"),
        ("BpmnResource_3", "A;B"),
        ("Else", "x"),
    ];
    let mut doc = drawing(&rows);
    assert_eq!(delete(&mut doc, 2, false), Ok((0, 0)));
    let left = [
        ("BpmnResourceNext", "4"),
        ("BpmnResource_1", "Clerk"),
        ("BpmnResource_1_Kind", "Role"),
        ("BpmnResource_3", "A;B"),
        ("BpmnResources", "Clerk"),
        ("Else", "x"),
    ];
    assert_eq!(rows_of(&doc), left.map(|(row, value)| (row.to_owned(), value.to_owned())));
}

#[test]
fn an_activity_whose_shape_data_is_protected_refuses_the_whole_rename_with_its_name() {
    let mut doc = three_tasks();
    let back = doc.pages.iter().position(|page| page.id == 4).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(back).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    shape.name = Some(Arc::from("Check"));
    Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct("LockCustProp"), Cell::constant(Value::from_text("1"))).unwrap();
    let words = "The Shape Data of Check is protected against changes, so nothing was changed.";
    assert_eq!(refused(set(&mut doc.clone(), 1, Some("Case Clerk"), None)), words);
    assert_eq!(refused(delete(&mut doc.clone(), 1, true)), words);
    // Finance is on another activity.
    assert_eq!(set(&mut doc, 2, Some("Money"), None), Ok(Some(1)));
}

#[test]
fn a_list_of_256_takes_no_other() {
    let mut doc = drawing(&[]);
    for n in 1..=256 {
        assert_eq!(add(&mut doc, &format!("Resource {n}"), Kind::Role), Ok(n));
    }
    let before = rows_of(&doc);
    assert_eq!(refused(add(&mut doc, "One more", Kind::Role)), "The drawing has 256 resources, and its list holds no more.");
    assert_eq!(rows_of(&doc), before);
}

#[test]
fn an_add_never_takes_the_number_of_a_row_that_is_left_out() {
    let mut doc = with_rows(three_tasks(), &[("BpmnResource_3", "A;B")]);
    assert_eq!(add(&mut doc, "Auditor", Kind::Role), Ok(4));
    assert!(rows_of(&doc).contains(&("BpmnResource_3".to_owned(), "A;B".to_owned())));
    assert_eq!(refused(add(&mut doc, "auditor", Kind::Role)), "The drawing already has a resource named Auditor.");
}

/// One edit of a list: what it does, and a number that picks a name or a resource.
fn edits() -> impl Strategy<Value = Vec<(u8, usize)>> {
    prop::collection::vec((0_u8..3, 0_usize..12), 0..40)
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
    /// Whatever is added, renamed and deleted, the joined row and the numbered rows hold the same names, and no number is given twice.
    #[test]
    fn the_two_kinds_of_rows_stay_alike_and_no_number_comes_twice(edits in edits()) {
        let mut doc = drawing(&[]);
        let mut given = BTreeSet::new();
        for (what, pick) in edits {
            let numbers: Vec<u32> = List::read(&doc).items.iter().map(|resource| resource.number).collect();
            let picked = numbers.get(pick % numbers.len().max(1)).copied();
            match (what, picked) {
                (0, _) => {
                    if let Ok(number) = add(&mut doc, &format!("Name {pick}"), Kind::Entity) {
                        prop_assert!(given.insert(number), "{number} was given before");
                    }
                }
                (1, Some(number)) => {
                    // A name that another resource has is refused, and changes nothing.
                    let before = rows_of(&doc);
                    if set(&mut doc, number, Some(&format!("name {pick}")), None).is_err() {
                        prop_assert_eq!(rows_of(&doc), before);
                    }
                }
                (_, Some(number)) => prop_assert_eq!(delete(&mut doc, number, false), Ok((0, 0))),
                (_, None) => {}
            }
            let rows = rows_of(&doc);
            let joined = rows.iter().find(|(row, _)| row == "BpmnResources").map(|(_, names)| names.clone()).unwrap_or_default();
            let mut joined: Vec<&str> = joined.split(';').filter(|name| !name.is_empty()).collect();
            let numbered = |row: &str| row.strip_prefix("BpmnResource_").is_some_and(|rest| rest.bytes().all(|byte| byte.is_ascii_digit()));
            let mut names: Vec<&str> = rows.iter().filter(|(row, _)| numbered(row)).map(|(_, name)| name.as_str()).collect();
            joined.sort_unstable();
            names.sort_unstable();
            prop_assert_eq!(joined, names);
        }
    }
}

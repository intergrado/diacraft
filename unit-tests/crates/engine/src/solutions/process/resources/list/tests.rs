use super::super::fixtures::drawing;
use super::*;

/// The list of a drawing with `rows`, each resource as its number, its name and its kind.
fn told(rows: &[(&str, &str)]) -> (Vec<(u32, String, Kind)>, usize) {
    let list = List::read(&drawing(rows));
    (list.items.into_iter().map(|resource| (resource.number, resource.name, resource.kind)).collect(), list.left_out)
}

fn role(number: u32, name: &str) -> (u32, String, Kind) {
    (number, name.to_owned(), Kind::Role)
}

#[test]
fn the_joined_row_gives_the_order_and_the_numbered_rows_the_names() {
    let rows = [("BpmnResources", "finance;Clerk"), ("BpmnResource_1", "Clerk"), ("BpmnResource_2", "Finance"), ("BpmnResource_2_Kind", "entity")];
    assert_eq!(told(&rows), (vec![(2, "Finance".to_owned(), Kind::Entity), role(1, "Clerk")], 0));
}

#[test]
fn a_name_in_one_of_the_two_alone_is_a_resource_too() {
    let rows = [("BpmnResources", "Boss;Clerk;boss"), ("BpmnResource_1", "Clerk"), ("BpmnResource_7", "Auditor")];
    assert_eq!(told(&rows), (vec![role(8, "Boss"), role(1, "Clerk"), role(7, "Auditor")], 0));
    let list = List::read(&drawing(&rows));
    assert_eq!(list.items.iter().map(|resource| resource.has_row).collect::<Vec<_>>(), [false, true, true]);
}

#[test]
fn a_row_with_no_name_a_name_twice_or_a_number_too_high_is_left_out_and_counted() {
    let rows = [
        ("BpmnResource_1", "Clerk"),
        ("BpmnResource_2", "CLERK"),
        ("BpmnResource_3", "A;B"),
        ("BpmnResource_4", ""),
        ("BpmnResource_1000001", "High"),
        ("BpmnResource_1000000", "Highest"),
    ];
    assert_eq!(told(&rows), (vec![role(1, "Clerk"), role(1_000_000, "Highest")], 4));
}

#[test]
fn a_list_ends_at_256_and_keeps_the_names_past_it() {
    let rows: Vec<(String, String)> = (1..=300).map(|n| (format!("BpmnResource_{n}"), format!("Name {n}"))).collect();
    let mut rows: Vec<(&str, &str)> = rows.iter().map(|(row, name)| (row.as_str(), name.as_str())).collect();
    rows.push(("BpmnResources", "Name 2;Name 300;Name 1"));
    let list = List::read(&drawing(&rows));
    assert_eq!((list.items.len(), list.left_out), (256, 44));
    assert_eq!(list.items.iter().take(3).map(|resource| resource.number).collect::<Vec<_>>(), [2, 1, 3]);
    assert!(list.joined().starts_with("Name 2;Name 1;Name 3;") && list.joined().ends_with("Name 256;Name 300"), "{}", list.joined());
}

#[test]
fn a_name_that_the_list_lacks_is_refused_in_words() {
    let list = List::read(&drawing(&[("BpmnResource_1", "Clerk")]));
    assert_eq!(list.spelled(" clerk "), Ok("Clerk"));
    let refused = list.spelled("Lawyer").unwrap_err();
    assert_eq!(refused.message, "The drawing has no resource named Lawyer. Add it under Process › Resources.");
}
